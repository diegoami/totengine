//! Whole visits of a game on all maps (Midgard), exported for `tools/ai_visit_maps_check.py`: what
//! [`super::visits_live`] keeps of a game, with the tiles of every map, the ways between them, and each unit, city and
//! note on its own.
use super::land_whole::{export_rules, export_world, overlay, records};
use super::scenarios::installed;
use super::settler_whole::settler_overlays;
use super::visits_live::{self, visit_overlays, visit_rules, Visit};
use super::*;
use crate::human::{HumanSession, ScenarioInput};
use crate::several_maps::{ground_row, map_of, without_map, ROWS_APART};
use std::fs::File;
use std::io::{BufWriter, Write};

const SEEDS: [u32; 3] = [3, 4, 5];
/// Turns of the first game that the test plays again.
const TURNS: i16 = 60;
/// The probe's memory for the maps that are not the current one, and for what the civs know of them.
const TILES: u32 = 0x90_0000;
const KNOWN: u32 = 0x94_0000;

/// The world as the original has it while a unit of `map` is run: that map alone, everybody's places plain. Units of the
/// other maps are gone, cities keep the number of theirs.
fn seen_from(w: &WorldState, map: usize) -> WorldState {
    let mut p = w.clone();
    let n = w.map.surface();
    let here = map * n..(map + 1) * n;
    fn cut<T: Clone>(tiles: &mut Vec<T>, here: &std::ops::Range<usize>) {
        *tiles = tiles[here.clone()].to_vec();
    }
    let m = &mut p.map;
    m.resource_seed = w.map.seed(map);
    m.other_seeds.clear();
    for bytes in [
        &mut m.terrain,
        &mut m.landmass,
        &mut m.site_bits,
        &mut m.fertility,
        &mut m.improvements,
        &mut m.visible,
        &mut m.owner,
    ] {
        cut(bytes, &here);
    }
    for bits in [&mut m.special, &mut m.river, &mut m.road, &mut m.rail] {
        cut(bits, &here);
    }
    for known in &mut m.known_improvements {
        cut(known, &here);
    }
    for u in p.units.iter_mut().filter(|u| u.id != 0) {
        u.id *= u32::from(map_of(u.y) == map);
        u.y = without_map(u.y);
        u.goto = u.goto.map(|(x, y)| (x, without_map(y)));
    }
    for c in p.cities.iter_mut().filter(|c| c.city_id != 0) {
        c.map_id = map_of(c.y) as u16;
        c.y = without_map(c.y);
    }
    let ai = p.native_ai.as_mut().unwrap();
    let notes = (ai.tables.iter_mut()).flat_map(|t| &mut t.notes);
    for note in notes.chain(ai.plans.iter_mut().flat_map(|p| &mut p.notes)) {
        if let Ok(y) = u16::try_from(note.y) {
            (note.y, note.map) = (without_map(y) as i16, map_of(y) as i16);
        }
    }
    p
}

/// The Rules with the terrains of `map` as the only ones.
fn rules_on(rules: &Rules, map: usize) -> Rules {
    let mut its = rules.clone();
    let terrain = its.sections.get_mut("TERRAIN").unwrap();
    terrain.rows = terrain.rows[ground_row(map)..][..33].to_vec();
    its
}

/// The fields of `@UNITS_ADVANCED` about maps, the links, and where each leader begins.
fn ways(out: &mut impl Write, rules: &Rules) {
    for t in 0..rules.unit_names().len() {
        let base = 0x5f4700 + 40 * t as u32;
        overlay(out, base + 0x15, &[rules.unit_map_field(t, 1) as u8]);
        for (at, field) in [(0x1e, 3), (0x20, 4), (0x22, 5)] {
            overlay(
                out,
                base + at,
                &rules.unit_map_field(t, field).to_le_bytes(),
            );
        }
    }
    let links = rules.transport_relationships();
    let pairs: Vec<(i8, i8)> = links.iter().map(|&(a, b)| (a as i8, b as i8)).collect();
    for t in 0..rules.unit_names().len() {
        let word = crate::map_building::builds_from(rules.unit_map_field(t, 3), &pairs);
        overlay(out, 0x5f471c + 40 * t as u32, &word.to_le_bytes());
    }
    for (i, &(a, b)) in links.iter().enumerate() {
        overlay(out, 0x5f5380 + 3 * i as u32, &[a, b, 0]);
    }
    overlay(out, 0x5f5a94, &(links.len() as u32).to_le_bytes());
    let rows = &rules.section("INITIAL_SETTINGS").unwrap().rows;
    for (leader, row) in rows.iter().enumerate().take(21) {
        overlay(
            out,
            0x606f80 + 60 * leader as u32,
            &[row[0].trim().parse().unwrap()],
        );
    }
}

/// What the program has of several maps besides the current one.
fn other_maps(out: &mut impl Write, w: &WorldState, rules: &Rules, map: usize) {
    let maps = w.map.maps();
    let n = w.map.surface();
    overlay(out, 0x6762f8, &(map as u32).to_le_bytes());
    overlay(out, 0x6705ae, &(maps as u16 - 1).to_le_bytes());
    overlay(out, 0x607782, &[w.game_mode]);
    let huts = ((1u32 << maps) - 1) * u32::from(w.map.huts_enabled);
    overlay(out, 0x5f5ed6, &[huts as u8]);
    let sites = &w.transporters;
    for (i, site) in sites.iter().enumerate() {
        let end = |(x, y, map): (i16, i16, i8)| {
            [x.to_le_bytes(), y.to_le_bytes(), [map as u8, 0]].concat()
        };
        let mut record = [end(site.ends[0]), end(site.ends[1])].concat();
        record[11] = site.tag as u8;
        record.extend([0, 0]);
        overlay(out, 0x6031e8 + 14 * i as u32, &record);
    }
    overlay(out, 0x6031e8 + 14 * sites.len() as u32 + 11, &[0xff]);
    overlay(out, 0x5f5ee4, &(sites.len() as u32).to_le_bytes());
    for k in 0..maps {
        let its = rules_on(rules, k);
        let k4 = k as u32;
        overlay(out, 0x670518 + 36 * k4, &w.map.seed(k).to_le_bytes());
        let p = seen_from(w, k);
        let (tiles, units) = records(&p, &its);
        if k == 0 {
            overlay(out, 0x672860, &tiles.0[..6]);
        }
        let place = if k == map {
            0x20_0000
        } else {
            TILES + 0x1_0000 * k4
        };
        if k != map {
            overlay(out, place, &tiles.0);
        }
        overlay(out, 0x6762e8 + 4 * k4, &place.to_le_bytes());
        for civ in 1..8u32 {
            let known = if k == map {
                0x30_0000 + civ * n as u32
            } else {
                KNOWN + (8 * k4 + civ) * 0x3000
            };
            if k != map {
                overlay(out, known, &p.map.known_improvements[civ as usize - 1]);
            }
            overlay(out, 0x676318 + 32 * k4 + 4 * civ, &known.to_le_bytes());
        }
        for (slot, u) in w.units.iter().enumerate() {
            if u.id == 0 || map_of(u.y) != k {
                continue;
            }
            let base = 0x607c58 + 40 * slot as u32;
            if k != map {
                overlay(out, base, &units.0[40 * slot..40 * (slot + 1)]);
            }
            overlay(out, base + 4, &(k as u16).to_le_bytes());
            let sent = w.memory_of(slot).sent_on;
            overlay(out, base + 0x18, &sent.to_le_bytes());
            let aim = w.to_build.get(&slot).copied().unwrap_or(0);
            overlay(out, base + 0x26, &[aim]);
        }
    }
    let paths = &w.native_ai.as_ref().unwrap().paths;
    if let Some((_, y)) = paths.target() {
        let plain = if y >= 0 { y % ROWS_APART as i32 } else { y };
        overlay(out, 0x628bd8, &plain.to_le_bytes());
    }
}

/// The tables of terrain in the place where each map keeps its own (`0x66f8b0`, 33 rows of 24 bytes), as
/// [`export_rules`] and [`settler_overlays`] write them for the current one at `0x5d11e8`.
fn grounds(out: &mut impl Write, w: &WorldState, rules: &Rules) {
    for map in 0..w.map.maps() {
        let its = rules_on(rules, map);
        let mut text = Vec::new();
        export_rules(&mut text, &its);
        settler_overlays(&mut text, w, &its);
        for line in String::from_utf8(text).unwrap().lines() {
            let Some((at, bytes)) = line.split_once(' ') else {
                continue;
            };
            let at = u32::from_str_radix(at, 16).unwrap();
            let base = 792 * map as u32;
            let to = match at {
                0x5d11e8..0x5d1500 => at - 0x5d11e8 + 0x66f8b0 + base,
                0x66f8b0..0x66fbc8 => at + base,
                _ => continue,
            };
            writeln!(out, "{to:x} {bytes}").unwrap();
        }
    }
}

fn export(path: &str, seed: u32, rules: &Rules, kept: Vec<Visit>) {
    let mut out = BufWriter::new(File::create(format!("{path}.{seed}")).unwrap());
    let mut ours = String::new();
    visit_rules(&mut out, rules);
    ways(&mut out, rules);
    export_rules(&mut out, &rules_on(rules, 0));
    for visit in kept {
        let (w, unit) = visit.stands();
        let map = map_of(w.units[unit].y);
        let its = rules_on(rules, map);
        let p = seen_from(w, map);
        writeln!(out, "world {}", w.units.len()).unwrap();
        // The land's own numbers again: they hold the current map's terrains.
        let mut text = Vec::new();
        export_rules(&mut text, &its);
        let text = String::from_utf8(text).unwrap();
        out.write_all(text.strip_suffix("rules\n").unwrap().as_bytes())
            .unwrap();
        export_world(&mut out, &p, &its);
        settler_overlays(&mut out, w, &its);
        visit_overlays(&mut out, w, &its);
        // Last, for they lie over what a world of one map has there.
        grounds(&mut out, w, rules);
        ways(&mut out, rules);
        other_maps(&mut out, w, rules, map);
        visits_live::unit_line(&mut out, seed, w, unit);
        ours += &visit.line(w, rules);
    }
    out.flush().unwrap();
    std::fs::write(format!("{path}.{seed}.engine"), ours).unwrap();
}

/// The visits kept of one game that plays itself for so many turns, and its Rules.
fn play(seed: u32, turns: i16) -> Option<(Rules, Vec<Visit>)> {
    let s = installed("Midgard/Midgard.SCN")?;
    let input = ScenarioInput {
        path: &s.path,
        snapshot: &s.bytes,
        rules: s.rules.clone(),
        events: s.events.clone(),
    };
    let but = !crate::native_ai::EVERY_LAND_ROLE;
    let bot = AiPolicy::OriginalUnits1;
    let mut game = HumanSession::watch_on_all_maps(input, 1, bot, None, seed.into(), but).unwrap();
    let mut rules = None;
    // The file's units and cities stand on nobody's ground; with this their tiles are theirs, in this game alone.
    let owned = std::env::var_os("TOTENGINE_OWNED_GROUND").is_some();
    game.edit_world_for_tests(|w, r| {
        rules = Some(r.clone());
        let units = w.units.iter().filter(|u| u.id != 0);
        let units = units.map(|u| (u.x, u.y, u.owner));
        let cities = w.cities.iter().filter(|c| c.city_id != 0);
        let cities = cities.map(|c| (c.x, c.y, c.owner as u8 & 15));
        for (x, y, owner) in units.chain(cities).filter(|_| owned) {
            if let Some(i) = w.map.stored_index(x, y) {
                w.map.owner[i] = owner;
            }
        }
    });
    let rules = rules.unwrap();
    let last = game.view().observation.turn + turns;
    let kept = visits_live::watched(&rules, seed, 4, || {
        while game.view().observation.turn < last && game.advance(256) > 0 {}
    });
    Some((rules, kept))
}

#[test]
#[ignore = "native oracle input export, invoked by tools/ai_visit_maps_check.py"]
fn export_visits_maps() {
    let path = std::env::var("TOTENGINE_VISIT_EXPORT").expect("path to the scratch overlay file");
    let turns = std::env::var("TOTENGINE_LIVE_ROUNDS").map_or(120, |r| r.parse().unwrap());
    std::thread::scope(|scope| {
        for seed in SEEDS {
            let path = &path;
            scope.spawn(move || {
                let (rules, kept) = play(seed, turns).expect("CIVTOT_HOME with Midgard");
                export(path, seed, &rules, kept);
            });
        }
    });
}

/// The first turns of the first game again: every visit is the one that the original made as well, run by run and in
/// what it left elsewhere (the vectors hold a hash of each that `tools/ai_visit_maps_check.py` found equal).
#[test]
fn native_visits_on_every_map() {
    let vectors = include_str!("../../../../../docs/evidence/ai-visit-maps-vectors.txt");
    let vectors: std::collections::HashMap<_, _> = (vectors.lines())
        .filter(|l| !l.starts_with('#'))
        .map(|l| l.split_once(' ').unwrap())
        .collect();
    let Some((rules, kept)) = play(SEEDS[0], TURNS) else {
        eprintln!("skipping: Midgard not installed");
        return;
    };
    let mut across = 0;
    for visit in &kept {
        let (w, unit) = visit.stands();
        let key = visits_live::visit_key(SEEDS[0], w, unit);
        // The last span of turns is not over, so another visit may stand for it.
        let Some(native) = vectors.get(key.as_str()) else {
            assert!(i32::from(w.turn) >= i32::from(TURNS) - 4, "{key} is new");
            continue;
        };
        let ours = crate::player::fnv64(visit.line(w, &rules).trim_end().as_bytes());
        assert_eq!(*native, format!("{ours:016x}"), "{key}");
        across += usize::from(visit.crosses());
    }
    eprintln!("{} visits, {across} of them to another map", kept.len());
    assert!(kept.len() > 100 && across > 15);
}
