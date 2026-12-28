//! The replay of `docs/evidence/strategy-missions-vectors.txt`: the same part of the pass on the same state, the same bytes changed,
//! the same calls, draws and moves left.
use super::*;
use crate::native_ai::strategy::PassInputs;
use crate::strategy_tables::LandmassRecords;
use std::collections::BTreeMap;

const CIV: u32 = 0x5f68a0;
const STRIDE: u32 = 3348;
const UNITS: u32 = 0x607c58;
const CITIES: u32 = 0x5fd150;
const TILES: u32 = 0x200000;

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

/// A record whose entries at their default are left empty, or out at the end.
fn short<const N: usize>(field: &str, defaults: [i64; N]) -> [i64; N] {
    let given: Vec<&str> = field.split(',').collect();
    std::array::from_fn(|i| match given.get(i) {
        None | Some(&"") => defaults[i],
        Some(v) => v.parse().unwrap(),
    })
}

const GENERAL: [i64; 17] = [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 10, 1];
const UNIT: [i64; 15] = [0, 0, 0, 0, 1, 0, 0, 0, 255, 255, -1, -1, 0, 0, 0];
const CITY: [i64; 10] = [0, 0, 0, 3, 1, 0, 0, 0, 0, 0];
const TYPE: [i64; 14] = [0, 0, 3, 1, 0, 0, 1, 1, 0, 0, -1, -1, 255, 0];

struct Case {
    world: WorldState,
    rules: Rules,
    inputs: MissionInputs,
    expansion: i32,
    records: LandmassRecords,
    tables: [CivTables; 8],
    plan: [AiSlot; 16],
    marks: Vec<UnitMarks>,
    missions: Vec<u8>,
    governments: [i16; 7],
    frame: Frame,
    draws: Vec<i32>,
}

fn advance(tech: i64) -> &'static str {
    match tech {
        -1 => "nil",
        -2 => "no",
        t => tot_kit::ADVANCE_IDS[t as usize],
    }
}

fn rules(f: &BTreeMap<&str, &str>, g: &[i64]) -> Rules {
    let mut text = String::from("@COSMIC\n");
    for row in 0..20 {
        let value = match row {
            0 => 3,
            4 => g[15],
            19 => g[14],
            _ => 10,
        };
        text += &format!("{value} ; row {row}\n");
    }
    text += "\n@CIVILIZE\n";
    for (i, id) in tot_kit::ADVANCE_IDS.iter().enumerate() {
        // `Fun` counts as enabled when its first prerequisite is an advance.
        let first = if i == 31 && g[16] != 0 { "AFl" } else { "nil" };
        text += &format!("{id},0,0,{first},nil,0,0 ; {id}\n");
    }
    text += "\n@ENDWONDER\n";
    let mut expiry = [-1; 28];
    for (i, v) in pairs(f, "x") {
        expiry[i] = v;
    }
    for tech in expiry {
        text += &format!("{}\n", advance(tech));
    }
    text += "\n@UNITS\n";
    let mut advanced = String::from("\n@UNITS_ADVANCED\n");
    let given: BTreeMap<i64, [i64; 14]> = list(get(f, "t"), '+')
        .into_iter()
        .map(|row| short(row, TYPE))
        .map(|row| (row[0], row))
        .collect();
    for id in 0..=given.keys().last().copied().unwrap_or(0) {
        let Some(v) = given.get(&id) else {
            text += "T,no,0,0.,0,0a,0d,0h,1f,0,0,0,no,000000000000000\n";
            advanced += "00000000,0,0,0,0,0,00000000\n";
            continue;
        };
        text += &format!(
            "T,{},{},{}.,{},{}a,{}d,{}h,1f,{},0,{},{},{:015b}\n",
            advance(v[10]),
            v[1],
            v[2] / 3,
            v[3],
            v[4],
            v[5],
            v[6],
            v[7],
            v[8],
            advance(v[11]),
            v[9]
        );
        advanced += &format!("{:08b},0,0,0,0,0,{:08b}\n", v[12], v[13]);
    }
    tot_kit::parse_rules(&(text + &advanced))
}

fn get<'a>(f: &BTreeMap<&str, &'a str>, key: &str) -> &'a str {
    f.get(key).copied().unwrap_or("-")
}

/// `index:value` entries.
fn pairs(f: &BTreeMap<&str, &str>, key: &str) -> Vec<(usize, i64)> {
    list(get(f, key), ',')
        .iter()
        .map(|e| e.split_once(':').unwrap())
        .map(|(i, v)| (i.parse().unwrap(), v.parse().unwrap()))
        .collect()
}

fn array<const N: usize>(f: &BTreeMap<&str, &str>, key: &str) -> [i64; N] {
    match f.get(key) {
        Some(row) => nums(row).try_into().unwrap(),
        None => [0; N],
    }
}

fn notes<const N: usize>(field: &str) -> [AiSlot; N] {
    let mut out = [AiSlot {
        x: 0,
        y: 0,
        map: 0,
        kind: -1,
        value: 0,
    }; N];
    for note in list(field, '+') {
        let v = short(note, [0; 6]);
        out[v[0] as usize] = AiSlot {
            x: v[1] as i16,
            y: v[2] as i16,
            map: v[3] as i16,
            kind: v[4] as i8,
            value: v[5] as i8,
        };
    }
    out
}

/// The weights: `base`, twice that for a note of kind 0, but for those listed.
fn loads(base: i32, notes: &[AiSlot; 48], field: &str) -> [i32; 48] {
    let mut out = notes.map(|n| if n.kind == 0 { 2 * base } else { base });
    for e in list(field, ',') {
        let (i, v) = e.split_once(':').unwrap();
        out[i.parse::<usize>().unwrap()] = v.parse().unwrap();
    }
    out
}

fn map(w: &mut WorldState, field: &str) {
    let p: Vec<&str> = field.split(';').collect();
    let size = nums(p[0]);
    let palette: Vec<u32> = (0..p[1].len() / 7)
        .map(|i| u32::from_str_radix(&p[1][7 * i..7 * i + 7], 16).unwrap())
        .collect();
    let mut tiles = Vec::new();
    let mut rest = p[2];
    while let Some(letter) = rest.chars().next() {
        let kind = match letter {
            'a'..='z' => letter as usize - 'a' as usize,
            _ => 26 + letter as usize - 'A' as usize,
        };
        rest = &rest[1..];
        let digits = rest.chars().take_while(char::is_ascii_digit).count();
        let n = rest[..digits].parse().unwrap_or(1);
        rest = &rest[digits..];
        tiles.extend(std::iter::repeat_n(palette[kind], n));
    }
    let n = tiles.len();
    assert_eq!(n as i64, size[0] / 2 * size[1]);
    let m = &mut w.map;
    (m.stored_w, m.stored_h) = (size[0] as usize / 2, size[1] as usize);
    m.terrain = tiles.iter().map(|t| (t >> 20 & 0xf) as u8).collect();
    m.improvements = tiles.iter().map(|t| (t >> 12) as u8).collect();
    m.landmass = tiles.iter().map(|t| (t >> 4) as u8).collect();
    m.owner = tiles.iter().map(|t| (t & 0xf) as u8).collect();
    for bits in [&mut m.site_bits, &mut m.fertility, &mut m.visible] {
        *bits = vec![0; n];
    }
    for bits in [&mut m.special, &mut m.river, &mut m.road, &mut m.rail] {
        *bits = vec![false; n];
    }
}

fn case(base: &WorldState, given: &str) -> Case {
    let f: BTreeMap<&str, &str> = given
        .split(' ')
        .skip(1)
        .map(|field| field.split_once('=').unwrap())
        .collect();
    let g = short(f["g"], GENERAL);
    let civ = g[0] as usize;
    let mut w = base.clone();
    w.human_mask = g[1] as u8;
    w.game_flags = g[3] as u16;
    w.research_settings.flags = g[4] as u16;
    w.ai_state = tot_kit::SavedAiState {
        scenario_flags: Some(g[5] as u16),
        power_ranks: array(&f, "h").map(|v| v as u8),
        ..Default::default()
    };
    w.turn = g[6] as i16;
    w.difficulty = g[7] as u8;
    w.power_order[7] = g[8] as u8;
    w.city_counts = [0; 8];
    for (k, v) in array::<8>(&f, "q").into_iter().enumerate() {
        w.research[k].acquired = v as u8;
    }
    map(&mut w, f["m"]);

    for (k, row) in w.diplomacy.iter_mut().enumerate() {
        *row = std::array::from_fn(|j| if (k + j) & 1 != 0 { 0x2000 } else { 8 });
        w.ai_state.attitudes[k] = std::array::from_fn(|j| 100 * ((k + j) & 1) as u8);
    }
    w.diplomacy[civ] = [0; 8];
    for (j, v) in list(get(&f, "w"), ',').into_iter().enumerate() {
        w.diplomacy[civ][j] = u32::from_str_radix(v, 16).unwrap();
    }
    w.ai_state.attitudes[civ] = array(&f, "a").map(|v| v as u8);
    w.governments = array(&f, "v").map(|v| v as u8);
    w.techs = [[0; 13]; 8];
    for t in list(get(&f, "k"), ',') {
        let v: Vec<usize> = t.split(':').map(|v| v.parse().unwrap()).collect();
        w.techs[v[0]][v[1]] = v[2] as u8;
    }
    w.wonders = [-1; 28];
    for (i, v) in pairs(&f, "n") {
        w.wonders[i] = v as i16;
    }

    let template = w.cities[0].clone();
    w.cities.clear();
    for (i, c) in list(get(&f, "c"), '+').into_iter().enumerate() {
        let v = short(c, CITY);
        let mut city = template.clone();
        (city.x, city.y) = (v[0] as i16 as u16, v[1] as i16 as u16);
        (city.owner, city.size, city.map_id) = (v[2] as u16, v[3] as u16, 0);
        city.city_id = if v[4] != 0 { 901 + i as u32 } else { 0 };
        (city.flags, city.known_to) = (v[5] as u32, v[6] as u8);
        city.buildings = [0, v[7] as u8, 0, 0, 0];
        (city.building, city.shield_box) = (v[8] as i8, v[9] as u16);
        w.cities.push(city);
    }
    let template = w.units[0].clone();
    let (mut marks, mut missions) = (Vec::new(), Vec::new());
    w.units.clear();
    for (i, u) in list(get(&f, "u"), '+').into_iter().enumerate() {
        let v = short(u, UNIT);
        let mut unit = template.clone();
        (unit.type_id, unit.owner) = (v[0] as u8, v[1] as u8);
        (unit.x, unit.y) = (v[2] as i16 as u16, v[3] as i16 as u16);
        unit.id = if v[4] != 0 { 100 + i as u32 } else { 0 };
        let flags = v[5] as u16;
        (unit.veteran, unit.automated) = (flags & 0x2000 != 0, flags & 0x8000 != 0);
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
        (unit.stack_pos, unit.moves_left) = (v[13] as u16, v[14] as u32);
        marks.push(UnitMarks {
            flags: flags & !0xA000,
            seen: v[6] as u8,
        });
        missions.push(v[12] as u8);
        // What the original's placement does to the tile.
        if unit.id != 0 {
            if let Some(t) = w.map.stored_index(unit.x, unit.y) {
                w.map.improvements[t] |= 1;
                w.map.owner[t] = unit.owner;
            }
        }
        w.units.push(unit);
    }

    let mut tables: [CivTables; 8] = std::array::from_fn(|_| CivTables {
        policy: [0; 256],
        ..CivTables::default()
    });
    tables[civ].units = g[11] as u32;
    tables[civ].notes = notes(get(&f, "o"));
    let mut records = LandmassRecords {
        size: [0; 256],
        open: [0; 256],
    };
    for r in list(get(&f, "r"), '+') {
        let v = nums(r);
        records.size[v[0] as usize] = v[1] as i16;
        records.open[v[0] as usize] = v[2] as i16;
    }
    for t in list(get(&f, "b"), '+') {
        let (table, entries) = t.split_once(':').unwrap();
        let k: usize = table[1..].parse().unwrap();
        for entry in entries.split(',') {
            let (at, v) = entry.split_once('=').unwrap();
            let (first, last) = at.split_once('-').unwrap_or((at, at));
            let v: u16 = v.parse().unwrap();
            for i in first.parse::<usize>().unwrap()..=last.parse().unwrap() {
                let t = &mut tables[k];
                match &table[..1] {
                    "w" => t.wonders[i] = v as u8,
                    "m" => t.military_units = v,
                    "s" => t.ships = v,
                    "a" => t.attack = v,
                    "d" => t.attack_defence = v,
                    "t" => t.types[i] = v as u8,
                    "b" => t.building[i] = v as u8,
                    "y" => t.military[i] = v,
                    "r" => t.strength[i] = v,
                    "z" => t.sizes[i] = v as u8,
                    "c" => t.caravans[i] = v as u8,
                    "p" => t.policy[i] = v as u8,
                    "n" => w.ai_state.city_landmasses[k][i] = v as u8,
                    "q" => w.ai_state.landmass_flags[k][i] = v as u8,
                    "e" => w.city_counts[k] = v as i16,
                    "u" => w.ai_state.population[k] = v as i16,
                    "f" => w.ai_state.civ_flags[k] = v,
                    other => panic!("{other}"),
                }
            }
        }
    }
    let frame: Vec<&str> = f.get("f").unwrap_or(&"0;0;-").split(';').collect();
    let base = frame[0].parse().unwrap();
    Case {
        rules: rules(&f, &g),
        inputs: MissionInputs {
            civ,
            active: g[2] as i32,
            viewer: g[12] as usize,
            player: g[13] as usize,
            settlers: f.get("s").map_or(0, |v| v.parse().unwrap()),
        },
        expansion: g[10] as i32,
        records,
        plan: notes(get(&f, "p")),
        marks,
        missions,
        governments: array(&f, "l").map(|v| v as i16),
        frame: Frame {
            human: w.is_human(civ as u8),
            base,
            loads: loads(base, &tables[civ].notes, frame[2]),
            scenario: frame[1] == "1",
        },
        tables,
        draws: f
            .get("d")
            .map_or(vec![0], |d| nums(d).iter().map(|&v| v as i32).collect()),
        world: w,
    }
}

/// Everything the pass may write, as the original's bytes, in pieces: two images of a case have the same pieces.
fn image(c: &Case) -> Vec<(u32, Vec<u8>)> {
    let mut out = Vec::new();
    let mut put = |at: u32, bytes: &[u8]| out.push((at, bytes.to_vec()));
    let words = |v: &[u16]| v.iter().flat_map(|w| w.to_le_bytes()).collect::<Vec<u8>>();
    let slots = |v: &[AiSlot]| {
        v.iter()
            .flat_map(|n| {
                let mut b = words(&[n.x as u16, n.y as u16, n.map as u16]);
                b.extend([n.kind as u8, n.value as u8]);
                b
            })
            .collect::<Vec<u8>>()
    };
    let w = &c.world;
    let civ = c.inputs.civ;
    for (k, t) in c.tables.iter().enumerate() {
        let b = CIV + STRIDE * k as u32;
        put(0x5f5a98 + 4 * k as u32, &t.units.to_le_bytes());
        put(b, &w.ai_state.civ_flags[k].to_le_bytes());
        put(b + 0x1d, &[w.governments[k]]);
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
        put(b + 0xb12, &slots(&t.notes));
    }
    let b = CIV + STRIDE * civ as u32;
    put(b + 0xad2, &words(&c.governments.map(|v| v as u16)));
    put(b + 0xc92, &slots(&c.plan));
    for (i, u) in w.units.iter().enumerate() {
        let b = UNITS + 40 * i as u32;
        let flags = c.marks[i].flags | u16::from(u.veteran) << 13 | u16::from(u.automated) << 15;
        put(b, &words(&[u.x, u.y, 0, flags]));
        put(b + 8, &[u.type_id, u.owner]);
        put(b + 0x0b, &[c.marks[i].seen, u.damage]);
        put(b + 0x0e, &[c.missions[i]]);
        put(b + 0x11, &[u.orders, u.home as u8]);
        // Word `+0x14` is the go-to's x or the sleeper's ship.
        assert!(u.goto.is_none() || u.carrier.is_none());
        let x = u.goto.map(|g| g.0).or(u.carrier).unwrap_or(0xffff);
        put(b + 0x14, &words(&[x, u.goto.map_or(0xffff, |g| g.1)]));
        let stack = if u.id == 0 || w.map.stored_index(u.x, u.y).is_none() {
            vec![i]
        } else {
            w.stack_chain(i)
        };
        let at = stack.iter().position(|&s| s == i).unwrap();
        let link = |k: Option<usize>| k.and_then(|k| stack.get(k)).map_or(0xffff, |&s| s as u16);
        put(
            b + 0x1a,
            &words(&[link(at.checked_sub(1)), link(Some(at + 1))]),
        );
        put(b + 0x1e, &u.id.to_le_bytes());
    }
    for (i, city) in w.cities.iter().enumerate() {
        put(CITIES + 92 * i as u32 + 6, &city.flags.to_le_bytes());
        put(
            CITIES + 92 * i as u32 + 0x1e,
            &city.shield_box.to_le_bytes(),
        );
    }
    // The tiles' bits and owners, whose bytes lie 6 apart.
    put(TILES + 1, &w.map.improvements);
    put(
        TILES + 5,
        &w.map.owner.iter().map(|o| o << 4).collect::<Vec<u8>>(),
    );
    out
}

fn wanted(field: &str) -> BTreeMap<u32, u8> {
    let mut out = BTreeMap::new();
    let mut at = 0;
    for run in list(field, '+') {
        let (step, mut bytes) = run.split_once(':').unwrap();
        at += u32::from_str_radix(step, 16).unwrap();
        let mut i = at;
        while !bytes.is_empty() {
            let (byte, n, rest) = match bytes.strip_prefix('(') {
                Some(repeat) => {
                    let (repeat, rest) = repeat.split_once(')').unwrap();
                    let (byte, n) = repeat.split_once('*').unwrap();
                    (byte, n.parse().unwrap(), rest)
                }
                None => (&bytes[..2], 1, &bytes[2..]),
            };
            for _ in 0..n {
                out.insert(i, u8::from_str_radix(byte, 16).unwrap());
                i += 1;
            }
            bytes = rest;
        }
    }
    out
}

/// Words the original leaves behind and nobody reads: the y of a go-to that sleep dropped, the ship of a sleeper that woke because the
/// ship was disbanded, and the place `-100 * (owner + 1)` of a unit that is gone. The engine drops the first two and keeps the last place.
fn drop_stale(bytes: &mut BTreeMap<u32, u8>, w: &WorldState, woken: &[usize]) {
    for (i, u) in w.units.iter().enumerate() {
        let b = UNITS + 40 * i as u32;
        if u.goto.is_none() {
            bytes.remove(&(b + 0x16));
            bytes.remove(&(b + 0x17));
        }
        if u.id == 0 {
            bytes.retain(|at, _| !(b..b + 6).contains(at));
        }
        if woken.contains(&i) {
            bytes.remove(&(b + 0x14));
            bytes.remove(&(b + 0x15));
        }
    }
}

fn lines() -> impl Iterator<Item = &'static str> {
    include_str!("../../../../docs/evidence/strategy-missions-vectors.txt")
        .lines()
        .filter(|l| !l.starts_with('#'))
}

/// What a replay did, for the totals each test asks for.
#[derive(Debug, Default)]
pub(crate) struct Seen {
    pub cases: usize,
    pub moved: usize,
    pub sent: usize,
    disbanded: usize,
    upgraded: usize,
    destroyed: usize,
    governments: usize,
    draws: usize,
}

fn joined(values: Vec<String>, sep: &str) -> String {
    if values.is_empty() {
        "-".into()
    } else {
        values.join(sep)
    }
}

pub(crate) fn replay(part: &str) -> Seen {
    let base = crate::boot(&crate::tests_support::synthetic_save(), 1);
    let mut seen = Seen::default();
    for line in lines().filter(|l| l.split(' ').next() == Some(part)) {
        let (given, outcome) = line.split_once(" -> ").unwrap();
        let want: Vec<&str> = outcome.split(' ').collect();
        let mut c = case(&base, given);
        let before = image(&c);
        let units: Vec<(u32, u8, Option<u16>)> = c
            .world
            .units
            .iter()
            .map(|u| (u.moves_left, u.orders, u.carrier))
            .collect();
        let civ = c.inputs.civ;
        let (mut calls, mut asks, mut drawn) = (Vec::new(), Vec::new(), 0);
        let mut report = MissionReport::default();
        let mut frame = "-".to_string();
        if part == "drops" {
            let count = c.tables[civ].types[13];
            let moved = c.world.strategy_drops(&c.rules, civ, count, &mut c.marks);
            seen.moved += moved.len();
        }
        if part != "drops" {
            let mut state = MissionState {
                tables: &mut c.tables,
                plan: &mut c.plan,
                marks: &mut c.marks,
                missions: &mut c.missions,
                governments: &mut c.governments,
            };
            let draws = &c.draws;
            let mut rand = || {
                drawn += 1;
                draws[(drawn - 1) % draws.len()]
            };
            let mut note = |_: &mut WorldState, _: &mut MissionState, call: MissionCall| {
                calls.push(match call {
                    MissionCall::Destroyed { by } => format!("d{by}"),
                    MissionCall::Government(g) => format!("g{g}"),
                })
            };
            if part == "whole" {
                // The engine's own call (`crate::native_ai`).
                let inputs = PassInputs {
                    civ,
                    active: c.inputs.active,
                    viewer: c.inputs.viewer,
                    player: c.inputs.player,
                    expansion: c.expansion,
                    landmasses: &c.records,
                };
                let did = c
                    .world
                    .whole_pass(&c.rules, inputs, &mut state, &mut rand, &mut note);
                seen.moved += did.dropped.len();
                asks = did
                    .tables
                    .asks
                    .iter()
                    .map(|(land, city)| format!("{land}:{city}"))
                    .collect();
                report = did.missions;
            } else {
                let mut p = Pass::new(
                    &mut c.world,
                    &c.rules,
                    c.inputs,
                    &mut state,
                    &mut rand,
                    &mut note,
                );
                if part == "missions" {
                    p.f = c.frame.clone();
                }
                match part {
                    "stance" => p.stance(),
                    "missions" => p.missions(),
                    _ => p.close(),
                }
                if part != "close" {
                    let old = match part {
                        "missions" => c.frame.loads,
                        _ => [p.f.base; 48],
                    };
                    let odd = p.f.loads.iter().enumerate();
                    let odd = odd.filter(|(i, v)| old[*i] != **v);
                    frame = format!(
                        "{};{};{};{}",
                        p.f.base,
                        u8::from(p.f.human),
                        u8::from(p.f.scenario),
                        joined(odd.map(|(i, v)| format!("{i}:{v}")).collect(), ",")
                    );
                }
                report = p.report;
            }
        }
        let woken: Vec<usize> = (0..units.len())
            .filter(|&i| {
                units[i].1 == SLEEP
                    && units[i].2.is_some()
                    && c.world.units[i].carrier.is_none()
                    && report.disbanded.contains(&usize::from(units[i].2.unwrap()))
            })
            .collect();
        let after = image(&c);
        let mut changed = BTreeMap::new();
        for ((at, old), (_, new)) in before.iter().zip(&after).filter(|(a, b)| a != b) {
            let step = if *at < TILES + 6 { 6 } else { 1 };
            for (i, (_, b)) in old.iter().zip(new).enumerate().filter(|(_, (a, b))| a != b) {
                changed.insert(at + step * i as u32, *b);
            }
        }
        let mut native = wanted(want[0]);
        drop_stale(&mut changed, &c.world, &woken);
        drop_stale(&mut native, &c.world, &woken);
        if changed != native {
            let hex = |m: &BTreeMap<u32, u8>, o: &BTreeMap<u32, u8>| {
                m.iter()
                    .filter(|(at, v)| o.get(at) != Some(v))
                    .map(|(at, v)| match *at {
                        at if at >= UNITS => {
                            format!("unit{}+{:x}={v:x}", (at - UNITS) / 40, (at - UNITS) % 40)
                        }
                        at => format!("{at:x}={v:x}"),
                    })
                    .collect::<Vec<_>>()
            };
            panic!(
                "{part} {}: ours {:?}\nnative {:?}\n{given}",
                seen.cases,
                hex(&changed, &native),
                hex(&native, &changed)
            );
        }
        let at = format!("{part} {}: {given}", seen.cases);
        assert_eq!(joined(calls.clone(), ","), want[1], "calls, {at}");
        assert_eq!(joined(asks, "+"), want[2], "asks, {at}");
        assert_eq!(drawn.to_string(), want[3], "draws, {at}");
        assert_eq!(frame, want[4], "frame, {at}");
        let moves = c.world.units.iter().enumerate();
        let moves = moves
            .filter(|(i, u)| u.id != 0 && u.moves_left != units[*i].0)
            .map(|(i, u)| format!("{i}:{}", u.moves_left));
        assert_eq!(joined(moves.collect(), ","), want[5], "moves left, {at}");
        seen.cases += 1;
        seen.sent += report.sent.len();
        seen.disbanded += report.disbanded.len();
        seen.upgraded += report.upgraded.len();
        seen.destroyed += calls.iter().filter(|c| c.starts_with('d')).count();
        seen.governments += calls.iter().filter(|c| c.starts_with('g')).count();
        seen.draws += drawn;
    }
    seen
}

#[test]
fn native_mission_drops() {
    let seen = replay("drops");
    assert_eq!(seen.cases, 1000);
    assert!(seen.moved > 100, "{seen:?}");
}

#[test]
fn native_mission_stance() {
    let seen = replay("stance");
    assert_eq!(seen.cases, 1000);
    assert!(seen.destroyed > 100 && seen.governments > 100, "{seen:?}");
}

#[test]
fn native_mission_units() {
    let seen = replay("missions");
    assert_eq!(seen.cases, 2000);
    assert!(
        seen.sent > 1000 && seen.disbanded > 100 && seen.upgraded > 20 && seen.draws > 20,
        "{seen:?}"
    );
    assert!(seen.destroyed > 0, "{seen:?}");
}

#[test]
fn native_mission_close() {
    let seen = replay("close");
    assert_eq!(seen.cases, 1000);
    assert!(seen.sent > 20, "{seen:?}");
}

#[test]
fn native_mission_whole() {
    let seen = replay("whole");
    assert_eq!(seen.cases, 1000);
    assert!(
        seen.moved > 10 && seen.sent > 200 && seen.disbanded > 10 && seen.governments > 20,
        "{seen:?}"
    );
}

/// ToTPP has more than the original's 80 unit types, and a civ's record counts 80. The units that the original disbands
/// go as well when their type has a number past the table; they brought the pass down once.
#[test]
fn a_unit_of_a_type_past_the_table_is_disbanded_too() {
    const NEW: &str = "82";
    let base = crate::boot(&crate::tests_support::synthetic_save(), 1);
    let run = |given: &str| {
        let mut c = case(&base, given);
        let civ = c.inputs.civ;
        let new = (c.world.units.iter())
            .filter(|u| u.id != 0 && usize::from(u.owner) == civ && u.type_id == 82);
        c.tables[civ].types[82] = new.count() as u8;
        let mut state = MissionState {
            tables: &mut c.tables,
            plan: &mut c.plan,
            marks: &mut c.marks,
            missions: &mut c.missions,
            governments: &mut c.governments,
        };
        let (draws, mut drawn) = (&c.draws, 0);
        let mut rand = || {
            drawn += 1;
            draws[(drawn - 1) % draws.len()]
        };
        let mut destroyed = false;
        let mut note = |_: &mut WorldState, _: &mut MissionState, call: MissionCall| {
            destroyed |= matches!(call, MissionCall::Destroyed { .. });
        };
        let kinds: Vec<u8> = c.world.units.iter().map(|u| u.type_id).collect();
        let mut p = Pass::new(
            &mut c.world,
            &c.rules,
            c.inputs,
            &mut state,
            &mut rand,
            &mut note,
        );
        p.f = c.frame.clone();
        p.missions();
        let gone = p.report.disbanded.clone();
        let left = |kind: u8| {
            let mut own = c.world.units.iter().filter(|u| usize::from(u.owner) == civ);
            own.any(|u| u.id != 0 && u.type_id == kind)
        };
        let last = gone.iter().any(|&u| {
            let role = c.rules.unit_role(usize::from(kinds[u]));
            role == Some(SETTLER as u8) && !left(kinds[u])
        });
        let homeless = c.world.city_counts[civ] == 0;
        (gone, kinds, destroyed, last && homeless)
    };
    let (mut cases, mut settlers) = (0, 0);
    for line in lines().filter(|l| l.starts_with("missions ")) {
        let (given, _) = line.split_once(" -> ").unwrap();
        let (gone, kinds, ..) = run(given);
        let Some(&first) = gone.first() else { continue };
        // The types that the original knows by their number stay as they are.
        let known = [1, WARRIORS, 10, PARATROOPERS as u8, 22, BOMBER as u8];
        if known.contains(&kinds[first]) {
            continue;
        }
        let old = kinds[first].to_string();
        // The rows of the type and of its units, by their first number; none is 0.
        let renamed: Vec<String> = (given.split(' '))
            .map(|field| match field.split_once('=') {
                Some((key @ ("t" | "u"), rows)) => {
                    let rows = rows.split('+').map(|row| {
                        let (kind, rest) = row.split_once(',').unwrap_or((row, ""));
                        let same = kind == old || kind.is_empty() && old == "0";
                        format!("{},{rest}", if same { NEW } else { kind })
                    });
                    format!("{key}={}", rows.collect::<Vec<_>>().join("+"))
                }
                _ => field.to_string(),
            })
            .collect();
        let (now, kinds, destroyed, last) = run(&renamed.join(" "));
        assert_eq!(kinds[first], 82, "{given}");
        assert_eq!(now, gone, "{given}");
        // At the pass's end none is left; on the way one may still have been, and been upgraded.
        assert!(last || !destroyed, "{given}");
        (cases, settlers) = (
            cases + 1,
            settlers + usize::from(destroyed && now.len() == 1),
        );
    }
    assert!(cases > 100 && settlers > 0, "{cases} {settlers}");
}
