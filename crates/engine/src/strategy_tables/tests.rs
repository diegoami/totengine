//! The replay of `docs/evidence/strategy-tables-vectors.txt`: the same part of the pass on the same state, and the same bytes changed.
use super::*;
use std::collections::BTreeMap;

const W: usize = 12;
const H: usize = 12;
const CIV: u32 = 0x5f68a0;
const STRIDE: u32 = 3348;
const UNITS: u32 = 0x607c58;
const CITIES: u32 = 0x5fd150;
const FRAME: u32 = 0x10e000;

fn nums(field: &str) -> Vec<i64> {
    list(field, ',')
        .iter()
        .map(|v| v.parse().unwrap())
        .collect()
}

/// The entries of a field, none for `-`.
fn list(field: &str, sep: char) -> Vec<&str> {
    field.split(sep).filter(|v| *v != "-").collect()
}

struct Case {
    world: WorldState,
    rules: Rules,
    civ: usize,
    active: i32,
    expansion: i32,
    records: LandmassRecords,
    moves: Vec<i32>,
    tables: [CivTables; 8],
    marks: Vec<UnitMarks>,
    frame: Frame,
}

fn rules(types: &str, expiry: &[i64]) -> Rules {
    let mut text = String::from("@CIVILIZE\n");
    for id in tot_kit::ADVANCE_IDS.iter() {
        text += &format!("{id},0,0,nil,nil,0,0 ; {id}\n");
    }
    text += "\n@ENDWONDER\n";
    for &tech in expiry {
        let id = usize::try_from(tech).map_or("nil", |t| tot_kit::ADVANCE_IDS[t]);
        text += &format!("{id}\n");
    }
    text += "\n@UNITS\n";
    let mut advanced = String::from("\n@UNITS_ADVANCED\n");
    for row in list(types, '+') {
        let v = nums(row);
        text += &format!(
            "T,nil,{},1.,0,{}a,{}d,{}h,1f,1,0,{},nil,000000000000000\n",
            v[0], v[1], v[2], v[3], v[4]
        );
        advanced += &format!("11111111,0,0,0,0,0,{:08b}\n", v[5]);
    }
    tot_kit::parse_rules(&(text + &advanced))
}

fn case(base: &WorldState, f: &[&str]) -> Case {
    assert_eq!(f.len(), 16);
    let g = nums(f[1]);
    let civ = g[0] as usize;
    let mut w = base.clone();
    let n = W / 2 * H;
    w.human_mask = g[1] as u8;
    w.game_flags = g[3] as u16;
    w.research_settings.flags = g[4] as u16;
    w.ai_state = tot_kit::SavedAiState {
        scenario_flags: Some(g[5] as u16),
        ..Default::default()
    };
    w.turn = g[6] as i16;
    w.difficulty = g[7] as u8;
    w.power_order[7] = g[8] as u8;
    w.city_counts = [0; 8];

    let tile = |i: usize, a: usize, b: usize| {
        u8::from_str_radix(&f[2][7 * i..7 * (i + 1)][a..b], 16).unwrap()
    };
    let column = |a: usize, b: usize| (0..n).map(|i| tile(i, a, b)).collect::<Vec<u8>>();
    let m = &mut w.map;
    (m.stored_w, m.stored_h) = (W / 2, H);
    m.terrain = column(0, 2).iter().map(|b| b & 0xf).collect();
    (m.improvements, m.landmass, m.owner) = (column(2, 4), column(4, 6), column(6, 7));
    for bits in [&mut m.site_bits, &mut m.fertility, &mut m.visible] {
        *bits = vec![0; n];
    }
    for bits in [&mut m.special, &mut m.river, &mut m.road, &mut m.rail] {
        *bits = vec![false; n];
    }

    let template = w.units[0].clone();
    let (mut marks, mut moves) = (Vec::new(), Vec::new());
    w.units.clear();
    for (i, u) in list(f[4], '+').into_iter().enumerate() {
        let v = nums(u);
        let mut unit = template.clone();
        (unit.type_id, unit.owner) = (v[0] as u8, v[1] as u8);
        (unit.x, unit.y) = (v[2] as i16 as u16, v[3] as i16 as u16);
        unit.id = if v[4] != 0 { 100 + i as u32 } else { 0 };
        (unit.damage, unit.orders, unit.home) =
            (v[7] as u8, v[8] as u8, crate::home_of_byte(v[9] as u8));
        (unit.carrier, unit.goto) = (None, None);
        if v[10] >= 0 {
            if v[11] < 0 {
                unit.carrier = Some(v[10] as u16);
            } else {
                unit.goto = Some((v[10] as u16, v[11] as u16));
            }
        }
        marks.push(UnitMarks {
            flags: v[5] as u16,
            seen: v[6] as u8,
        });
        moves.push(v[12] as i32);
        w.units.push(unit);
    }
    let template = w.cities[0].clone();
    w.cities.clear();
    for (i, c) in list(f[5], '+').into_iter().enumerate() {
        let v = nums(c);
        let mut city = template.clone();
        (city.x, city.y) = (v[0] as i16 as u16, v[1] as i16 as u16);
        (city.owner, city.size, city.map_id) = (v[2] as u16, v[3] as u16, 0);
        city.city_id = if v[4] != 0 { 901 + i as u32 } else { 0 };
        (city.flags, city.known_to) = (v[5] as u32, v[6] as u8);
        city.buildings = [0, v[7] as u8, 0, 0, 0];
        city.building = v[8] as i8;
        w.cities.push(city);
    }

    for (k, row) in w.diplomacy.iter_mut().enumerate() {
        *row = std::array::from_fn(|j| if (k + j) & 1 != 0 { 0x2000 } else { 8 });
        w.ai_state.attitudes[k] = std::array::from_fn(|j| 100 * ((k + j) & 1) as u8);
    }
    for (j, v) in f[6].split(',').enumerate() {
        w.diplomacy[civ][j] = u32::from_str_radix(v, 16).unwrap();
    }
    for (j, v) in nums(f[7]).into_iter().enumerate() {
        w.ai_state.attitudes[civ][j] = v as u8;
    }
    for (k, v) in nums(f[8]).into_iter().enumerate() {
        w.governments[k] = v as u8;
    }
    w.techs = [[0; 13]; 8];
    for t in list(f[9], ',') {
        let (at, v) = t.split_once('=').unwrap();
        let (k, i) = at.split_once(':').unwrap();
        w.techs[k.parse::<usize>().unwrap()][i.parse::<usize>().unwrap()] = v.parse().unwrap();
    }
    w.wonders = nums(f[10])
        .iter()
        .map(|&v| v as i16)
        .collect::<Vec<_>>()
        .try_into()
        .unwrap();

    let mut tables: [CivTables; 8] = std::array::from_fn(|_| CivTables {
        policy: [0; 256],
        ..CivTables::default()
    });
    tables[civ].units = g[11] as u32;
    for note in list(f[12], '+') {
        let v = nums(note);
        tables[civ].notes[v[0] as usize] = AiSlot {
            x: v[1] as i16,
            y: v[2] as i16,
            map: v[3] as i16,
            kind: v[4] as i8,
            value: v[5] as i8,
        };
    }
    let mut records = LandmassRecords {
        size: [0; 256],
        open: [0; 256],
    };
    for r in list(f[13], '+') {
        let v = nums(r);
        records.size[v[0] as usize] = v[1] as i16;
        records.open[v[0] as usize] = v[2] as i16;
    }
    for t in list(f[14], '+') {
        let p: Vec<&str> = t.split(':').collect();
        let k: usize = p[1].parse().unwrap();
        for entry in p[2].split(',') {
            let (at, v) = entry.split_once('=').unwrap();
            let (first, last) = at.split_once('-').unwrap_or((at, at));
            let v: u16 = v.parse().unwrap();
            for i in first.parse::<usize>().unwrap()..=last.parse().unwrap() {
                let t = &mut tables[k];
                match p[0] {
                    "wonders" => t.wonders[i] = v as u8,
                    "military_units" => t.military_units = v,
                    "ships" => t.ships = v,
                    "attack" => t.attack = v,
                    "attack_defence" => t.attack_defence = v,
                    "types" => t.types[i] = v as u8,
                    "building" => t.building[i] = v as u8,
                    "military" => t.military[i] = v,
                    "strength" => t.strength[i] = v,
                    "sizes" => t.sizes[i] = v as u8,
                    "caravans" => t.caravans[i] = v as u8,
                    "policy" => t.policy[i] = v as u8,
                    "counts" => w.ai_state.city_landmasses[k][i] = v as u8,
                    "marks" => w.ai_state.landmass_flags[k][i] = v as u8,
                    "cities" => w.city_counts[k] = v as i16,
                    "population" => w.ai_state.population[k] = v as i16,
                    "civ_flags" => w.ai_state.civ_flags[k] = v,
                    other => panic!("{other}"),
                }
            }
        }
    }
    let p: Vec<&str> = f[15].split(';').collect();
    let per_land = |field: &str| {
        let mut out = [0; 256];
        for e in list(field, ',') {
            let (land, v) = e.split_once('=').unwrap();
            out[land.parse::<usize>().unwrap()] = v.parse().unwrap();
        }
        out
    };
    Case {
        rules: rules(f[3], &nums(f[11])),
        civ,
        active: g[2] as i32,
        expansion: g[10] as i32,
        records,
        moves,
        tables,
        marks,
        frame: Frame {
            settlers: p[0].parse().unwrap(),
            land_cities: p[1].parse().unwrap(),
            founders: per_land(p[2]),
            sites: per_land(p[3]),
        },
        world: w,
    }
}

/// The start of the image's globals; the frame's bytes come before them.
const GLOBALS: u32 = 0x5f5a98;
const FRAME_BYTES: u32 = 0x850;

/// Everything the pass may write, as the original's bytes: the frame variables, then the globals.
fn image(w: &WorldState, tables: &[CivTables; 8], marks: &[UnitMarks], f: &Frame) -> Vec<u8> {
    let mut out = vec![0u8; (FRAME_BYTES + UNITS + 40 * 32 - GLOBALS) as usize];
    let mut put = |at: u32, bytes: &[u8]| {
        let at = if at < FRAME {
            at + FRAME_BYTES - FRAME
        } else {
            at - GLOBALS + FRAME_BYTES
        } as usize;
        out[at..at + bytes.len()].copy_from_slice(bytes);
    };
    let words = |v: &[u16]| v.iter().flat_map(|w| w.to_le_bytes()).collect::<Vec<u8>>();
    let longs = |v: &[i32]| v.iter().flat_map(|w| w.to_le_bytes()).collect::<Vec<u8>>();
    for (k, t) in tables.iter().enumerate() {
        let b = CIV + STRIDE * k as u32;
        put(0x5f5a98 + 4 * k as u32, &t.units.to_le_bytes());
        put(b, &w.ai_state.civ_flags[k].to_le_bytes());
        put(b + 0x1f, &t.wonders);
        put(b + 0x6e, &t.military_units.to_le_bytes());
        put(b + 0x70, &w.city_counts[k].to_le_bytes());
        put(b + 0x72, &t.ships.to_le_bytes());
        put(b + 0x74, &w.ai_state.population[k].to_le_bytes());
        put(b + 0x76, &t.attack_defence.to_le_bytes());
        put(b + 0x78, &t.attack.to_le_bytes());
        put(b + 0xe0, &t.types);
        put(b + 0x180, &t.building);
        put(b + 0x1d0, &words(&t.military));
        put(b + 0x3d0, &words(&t.strength));
        put(b + 0x5d0, &w.ai_state.city_landmasses[k]);
        put(b + 0x6d0, &t.sizes);
        put(b + 0x7d0, &t.caravans);
        put(b + 0x8d0, &w.ai_state.landmass_flags[k]);
        put(b + 0x9d0, &t.policy);
        for (i, n) in t.notes.iter().enumerate() {
            let at = b + 0xb12 + 8 * i as u32;
            put(at, &words(&[n.x as u16, n.y as u16, n.map as u16]));
            put(at + 6, &[n.kind as u8, n.value as u8]);
        }
    }
    for (i, u) in w.units.iter().enumerate() {
        let b = UNITS + 40 * i as u32;
        put(b + 6, &marks[i].flags.to_le_bytes());
        put(b + 0x11, &[u.orders]);
        // Word `+0x14` is the go-to's x or the sleeper's ship.
        let x = u.goto.map(|g| g.0).or(u.carrier).unwrap_or(0xffff);
        put(b + 0x14, &x.to_le_bytes());
        put(b + 0x16, &u.goto.map_or(0xffff, |g| g.1).to_le_bytes());
        put(b, &words(&[u.x, u.y]));
        put(b + 8, &[u.type_id, u.owner]);
        put(b + 0x0c, &[u.damage]);
        put(b + 0x12, &[u.home as u8]);
    }
    for (i, c) in w.cities.iter().enumerate() {
        put(CITIES + 92 * i as u32 + 6, &c.flags.to_le_bytes());
    }
    put(FRAME - 0x444, &longs(&[f.settlers]));
    put(FRAME - 0x850, &longs(&f.founders));
    put(FRAME - 0x440, &longs(&f.sites));
    put(FRAME - 0x18, &longs(&[f.land_cities]));
    out
}

/// The bytes that differ. The y of a go-to that sleep dropped is left out: the original's record keeps it, unread.
fn changed(before: &[u8], after: &[u8], w: &WorldState) -> BTreeMap<u32, u8> {
    let mut out = BTreeMap::new();
    for (i, (a, b)) in before.iter().zip(after).enumerate() {
        if a != b {
            let i = i as u32;
            let at = if i < FRAME_BYTES {
                i + FRAME - FRAME_BYTES
            } else {
                i - FRAME_BYTES + GLOBALS
            };
            out.insert(at, *b);
        }
    }
    drop_stale_y(&mut out, w);
    out
}

fn drop_stale_y(bytes: &mut BTreeMap<u32, u8>, w: &WorldState) {
    for (i, _) in w.units.iter().enumerate().filter(|u| u.1.goto.is_none()) {
        for at in [0x16, 0x17] {
            bytes.remove(&(UNITS + 40 * i as u32 + at));
        }
    }
}

fn wanted(field: &str) -> BTreeMap<u32, u8> {
    let mut out = BTreeMap::new();
    for run in list(field, '+') {
        let (at, bytes) = run.split_once(':').unwrap();
        let at = u32::from_str_radix(at, 16).unwrap();
        for i in 0..bytes.len() / 2 {
            let b = u8::from_str_radix(&bytes[2 * i..2 * i + 2], 16).unwrap();
            out.insert(at + i as u32, b);
        }
    }
    out
}

fn lines() -> impl Iterator<Item = &'static str> {
    include_str!("../../../../docs/evidence/strategy-tables-vectors.txt")
        .lines()
        .filter(|l| !l.starts_with('#'))
}

fn replay(part: &str) {
    let base = crate::boot(&crate::tests_support::synthetic_save(), 1);
    let (mut cases, mut sent, mut asks) = (0, 0, 0);
    for line in lines().filter(|l| l.split(' ').next() == Some(part)) {
        let (given, outcome) = line.split_once(" -> ").unwrap();
        let mut c = case(&base, &given.split(' ').collect::<Vec<_>>());
        let before = image(&c.world, &c.tables, &c.marks, &c.frame);
        let inputs = StrategyInputs {
            civ: c.civ,
            active: c.active,
            expansion: c.expansion,
            landmasses: &c.records,
            moves_left: &c.moves,
        };
        let (report, frame) = {
            let mut p = Pass::new(&mut c.world, &c.rules, inputs, &mut c.tables, &mut c.marks);
            p.f = c.frame.clone();
            match part {
                "clear" => p.clear(),
                "founders" => p.founders(),
                "units" => p.units(),
                "cities" => p.cities(),
                "lands" => p.lands(),
                _ => {
                    p.clear();
                    p.founders();
                    p.units();
                    p.cities();
                    p.lands();
                }
            }
            (p.report, p.f)
        };
        let after = image(&c.world, &c.tables, &c.marks, &frame);
        let changed = changed(&before, &after, &c.world);
        // One word of the original's record holds both.
        for unit in &c.world.units {
            assert!(unit.goto.is_none() || unit.carrier.is_none(), "{given}");
        }
        let (bytes, asked) = outcome.split_once(' ').unwrap();
        let mut want = wanted(bytes);
        drop_stale_y(&mut want, &c.world);
        if changed != want {
            let hex = |m: &BTreeMap<u32, u8>, o: &BTreeMap<u32, u8>| {
                m.iter()
                    .filter(|(at, v)| o.get(at) != Some(v))
                    .map(|(at, v)| format!("{at:x}={v:x}"))
                    .collect::<Vec<_>>()
            };
            panic!(
                "case {cases}: ours {:?}\nnative {:?}\n{given}",
                hex(&changed, &want),
                hex(&want, &changed)
            );
        }
        let ours: Vec<String> = report
            .asks
            .iter()
            .map(|(land, city)| format!("{land}:{city}"))
            .collect();
        assert_eq!(ours, list(asked, '+'), "case {cases}: {given}");
        cases += 1;
        sent += report.sent.len();
        asks += report.asks.len();
    }
    assert_eq!(cases, 1000, "{part}");
    assert_eq!(sent != 0, matches!(part, "units" | "whole"));
    assert_eq!(asks != 0, matches!(part, "lands" | "whole"));
}

#[test]
fn native_strategy_clear() {
    replay("clear");
}

#[test]
fn native_strategy_founders() {
    replay("founders");
}

#[test]
fn native_strategy_units() {
    replay("units");
}

#[test]
fn native_strategy_cities() {
    replay("cities");
}

#[test]
fn native_strategy_lands() {
    replay("lands");
}

#[test]
fn native_strategy_whole() {
    replay("whole");
}

/// The public entry is the five parts in order, from an empty frame.
#[test]
fn strategy_tables_runs_the_parts() {
    let base = crate::boot(&crate::tests_support::synthetic_save(), 1);
    for line in lines().filter(|l| l.starts_with("whole ")).take(50) {
        let (given, outcome) = line.split_once(" -> ").unwrap();
        let mut c = case(&base, &given.split(' ').collect::<Vec<_>>());
        let settlers = c.frame.settlers;
        let before = image(&c.world, &c.tables, &c.marks, &c.frame);
        let inputs = StrategyInputs {
            civ: c.civ,
            active: c.active,
            expansion: c.expansion,
            landmasses: &c.records,
            moves_left: &c.moves,
        };
        let report = c
            .world
            .strategy_tables(&c.rules, inputs, &mut c.tables, &mut c.marks);
        let after = image(&c.world, &c.tables, &c.marks, &c.frame);
        let changed = changed(&before, &after, &c.world);
        let mut want = wanted(outcome.split(' ').next().unwrap());
        drop_stale_y(&mut want, &c.world);
        let native = (0..4).fold(0, |n, i| {
            let old = settlers.to_le_bytes()[i as usize];
            n | i32::from(*want.get(&(FRAME - 0x444 + i)).unwrap_or(&old)) << (8 * i)
        });
        // The vectors enter with a count of settlers from before; the public entry starts at 0, as `0x505dfd` does.
        assert_eq!(report.settlers, native - settlers);
        want.retain(|at, _| *at > FRAME);
        assert_eq!(changed, want);
    }
}

#[test]
fn native_strategy_round() {
    let mut cases = 0;
    for line in lines().filter(|l| l.starts_with("round ")) {
        let f: Vec<&str> = line.split(' ').collect();
        let bytes = |s: &str| {
            (0..s.len() / 2)
                .map(|i| u8::from_str_radix(&s[2 * i..2 * i + 2], 16).unwrap())
                .collect::<Vec<u8>>()
        };
        let all = bytes(f[2]);
        let wonders = std::array::from_fn(|k| std::array::from_fn(|g| all[4 * k + g]));
        let (fewest, most) = human_wonder_range(f[1].parse().unwrap(), &wonders);
        assert_eq!(fewest.to_vec(), bytes(f[4]), "{line}");
        assert_eq!(most.to_vec(), bytes(f[5]), "{line}");
        cases += 1;
    }
    assert_eq!(cases, 1000);
}
