use super::*;
use std::collections::{BTreeMap, VecDeque};

/// `(domain, moves, attack, defence, hold, role, type byte +0x24)` as the probe has them.
const KINDS: [(usize, [i32; 7]); 20] = [
    (2, [0, 1, 1, 1, 0, 1, 0]),
    (3, [0, 1, 1, 2, 0, 1, 0]),
    (4, [0, 1, 4, 1, 0, 0, 0]),
    (9, [0, 1, 4, 4, 0, 0, 0]),
    (15, [0, 2, 2, 1, 0, 0, 0]),
    (19, [0, 2, 6, 3, 0, 0, 0]),
    (23, [0, 2, 5, 1, 0, 0, 8]),
    (24, [0, 2, 5, 1, 0, 0, 0x40]),
    (46, [0, 2, 0, 0, 0, 6, 0]),
    (32, [2, 3, 1, 1, 2, 4, 0]),
    (35, [2, 5, 2, 2, 4, 4, 0]),
    (36, [2, 5, 4, 2, 0, 2, 0]),
    (26, [1, 6, 8, 2, 0, 0, 0]),
    (27, [1, 10, 4, 3, 0, 3, 0]),
    (28, [1, 8, 12, 1, 0, 0, 0]),
    (29, [1, 6, 10, 3, 0, 0, 0]),
    (44, [1, 12, 18, 0, 0, 0, 0]),
    (45, [1, 16, 99, 0, 0, 0, 0]),
    (40, [2, 3, 10, 2, 0, 2, 0]),
    (42, [2, 5, 1, 9, 8, 4, 0]),
];

/// `(range, hit points, firepower, price)` of `tools/barbarian_prowl_check.py`; others have none, 1, 1 and 3.
const MORE: [(usize, [i32; 4]); 13] = [
    (26, [1, 2, 1, 8]),
    (27, [1, 2, 2, 6]),
    (28, [2, 2, 2, 12]),
    (29, [0, 2, 2, 10]),
    (44, [1, 1, 3, 6]),
    (45, [1, 1, 1, 16]),
    (36, [0, 3, 1, 6]),
    (40, [0, 3, 2, 6]),
    (42, [0, 4, 2, 16]),
    (32, [0, 1, 1, 4]),
    (35, [0, 3, 1, 5]),
    (19, [0, 2, 1, 5]),
    (9, [0, 2, 1, 5]),
];

/// The probe's rules for the prowlers.
fn prowl_rules(barred: &str) -> Rules {
    const COVER: [i32; 11] = [2, 2, 2, 4, 6, 2, 2, 3, 3, 3, 2];
    let mut rules = rules(barred);
    for (id, row) in rules
        .sections
        .get_mut("UNITS")
        .unwrap()
        .rows
        .iter_mut()
        .enumerate()
    {
        let [range, hits, fire, price] = MORE
            .iter()
            .find(|m| m.0 == id)
            .map_or([0, 1, 1, 3], |m| m.1);
        (row[4], row[9]) = (range.to_string(), price.to_string());
        (row[7], row[8]) = (format!("{hits}h"), format!("{fire}f"));
        match id {
            44 | 45 => row[13] = "001000000000000".into(),
            40 => row[13] = "000000000001000".into(),
            _ => {}
        }
    }
    let grounds = &mut rules.sections.get_mut("TERRAIN").unwrap().rows;
    for (row, cover) in grounds.iter_mut().zip(COVER) {
        row[2] = cover.to_string();
    }
    rules
}

/// The probe's rules; `barred` are the terrains nobody may enter.
fn rules(barred: &str) -> Rules {
    let mut text = String::from("@COSMIC\n3 ; Road movement multiplier\n\n@UNITS\n");
    let mut advanced = String::from("@UNITS_ADVANCED\n");
    for id in 0..50 {
        let k = KINDS.iter().find(|k| k.0 == id).map_or([0; 7], |k| k.1);
        let [domain, moves, attack, defence, hold, role, more] = k;
        // The probe's types 4 and 19 ignore zones of control.
        let zones = u8::from(matches!(id, 4 | 19));
        text += &format!(
            "Unit{id},nil,{domain},{moves},0,{attack}a,{defence}d,1h,1f,1,{hold},{role},nil,0000000000000{zones}0\n"
        );
        advanced += &format!("11111111,0,0,0,0,0,{more:08b}\n");
    }
    text += "\n@TERRAIN\n";
    let barred: Vec<usize> = barred.split(',').filter_map(|t| t.parse().ok()).collect();
    for (t, cost) in COSTS.iter().enumerate() {
        let shut = if barred.contains(&t) { "yes" } else { "no" };
        text += &format!("T,{cost},1,0,0,0,no,0,0,0,no,0,0,0,no,{shut}\n");
    }
    tot_kit::parse_rules(&format!("{text}\n{advanced}"))
}

const COSTS: [i32; 11] = [1, 1, 1, 2, 2, 3, 1, 2, 2, 2, 1];

struct Recorded {
    draws: VecDeque<i32>,
    /// Draws beyond the original's.
    more: usize,
    way: i8,
    reach: u8,
}

impl Oracle for Recorded {
    fn draw(&mut self, low: i32, high: i32) -> i32 {
        let Some(value) = self.draws.pop_front() else {
            self.more += 1;
            return low;
        };
        assert!((low..=high).contains(&value));
        value
    }

    fn way(&mut self, _: &WorldState, _: usize, _: (u16, u16)) -> i8 {
        self.way
    }

    fn touches(&mut self, _: &WorldState, landmass: u8, water: u8) -> bool {
        landmass < 8 && self.reach & (1 << (water & 7)) != 0
    }
}

fn numbers<T: std::str::FromStr>(text: &str) -> Vec<T> {
    text.split(',').filter_map(|n| n.parse().ok()).collect()
}

fn rows(text: &str) -> Vec<Vec<i32>> {
    text.split('+').filter(|r| *r != "-").map(numbers).collect()
}

fn world(f: &[&str]) -> WorldState {
    let mut w = crate::boot(&crate::tests_support::synthetic_save(), 0);
    let n = 200;
    let digit = |t: &str, a: usize, b: usize| u8::from_str_radix(&t[a..b], 16).unwrap();
    let tiles: Vec<&str> = f[0].split(',').collect();
    let read = |a, b| tiles.iter().map(|t| digit(t, a, b)).collect::<Vec<u8>>();
    w.map = crate::MapState {
        stored_w: 10,
        stored_h: 20,
        terrain: read(0, 1),
        landmass: read(3, 4),
        landmass_values: vec![0i16; 256],
        landmass_sizes: Vec::new(),
        fertile_land: Vec::new(),
        site_bits: vec![0; n],
        fertility: vec![0; n],
        special: vec![false; n],
        river: vec![false; n],
        road: vec![false; n],
        rail: vec![false; n],
        improvements: read(1, 3),
        visible: vec![0; n],
        known_improvements: std::array::from_fn(|_| vec![0; n]),
        owner: read(4, 5),
        resource_seed: 0,
        huts_enabled: false,
        other_seeds: Vec::new(),
    };
    let (city, unit) = (w.cities[0].clone(), w.units[0].clone());
    w.cities = rows(f[2])
        .iter()
        .enumerate()
        .map(|(i, v)| {
            let mut c = city.clone();
            (c.x, c.y, c.owner, c.size) = (v[0] as u16, v[1] as u16, v[2] as u16, v[3] as u16);
            (c.map_id, c.city_id) = (0, 500 + i as u32);
            c
        })
        .collect();
    let mut depth = BTreeMap::new();
    w.units = rows(f[1])
        .iter()
        .enumerate()
        .map(|(i, v)| {
            let mut u = unit.clone();
            (u.type_id, u.owner, u.x, u.y) = (v[0] as u8, v[1] as u8, v[2] as u16, v[3] as u16);
            (u.id, u.orders, u.goto, u.damage) = (100 + i as u32, v[7] as u8, Some((0, 0)), 0);
            let moves = KINDS.iter().find(|k| k.0 == v[0] as usize).unwrap().1[1];
            u.moves_left = (3 * moves - v[4]).max(0) as u32;
            let place = depth.entry((v[2], v[3])).or_insert(0u16);
            u.stack_pos = *place;
            *place += 1;
            u
        })
        .collect();
    let env: Vec<i32> = numbers(f[7]);
    w.treasury = numbers::<i32>(f[3]).try_into().unwrap();
    w.ai_state.power_ranks = numbers::<u8>(f[4]).try_into().unwrap();
    w.city_counts = numbers::<i16>(f[5]).try_into().unwrap();
    w.ai_state.population = numbers::<i16>(f[6]).try_into().unwrap();
    (w.human_mask, w.year, w.turn) = (env[0] as u8, env[2] as i16, env[3] as i16);
    w.game_flags = env[4] as u16;
    w.diplomacy = [[0; 8]; 8];
    w
}

/// Aircraft, missiles and warships without a hold: whole visits, with every draw (`tools/barbarian_prowl_check.py`).
#[test]
fn native_barbarian_prowl_vectors() {
    let mut seen = BTreeMap::<String, usize>::new();
    let text = include_str!("../../../../docs/evidence/barbarian-prowl-vectors.txt");
    for line in text.lines().filter(|l| !l.starts_with('#')) {
        let f: Vec<&str> = line.split(' ').collect();
        let env: Vec<i32> = numbers(f[7]);
        let mut w = world(&f);
        let mover = rows(f[1])[0].clone();
        w.units[0].work = mover[6] as u8;
        w.corrections = PROWLERS;
        for (u, v) in w.units.iter_mut().zip(f[16].bytes()) {
            u.veteran = v == b'1';
        }
        w.difficulty = f[17].parse().unwrap();
        let memory = Memory {
            last: mover[5] as i8,
            wait: mover[6] as u8,
        };
        let mut oracle = Recorded {
            draws: numbers::<i32>(f[9]).into(),
            more: 0,
            way: env[5] as i8,
            reach: env[7] as u8,
        };
        let plan = w.barbarian_plan(&prowl_rules(f[8]), 0, memory, &mut oracle);
        assert_eq!(
            (oracle.draws.len(), oracle.more),
            (0, 0),
            "{plan:?}\n{line}"
        );
        let (answer, unit, log) = (f[11], numbers::<i32>(f[12]), f[13]);
        let named = |name: &str| log.split('+').any(|e| e.split(':').next() == Some(name));
        let end = match plan.end {
            End::Removed { .. } => "disband",
            End::Pillage => "pillage",
            End::Home => "home",
            End::Orders => "orders",
            End::Ransom(_) if env[1] != 0 => "orders",
            End::Ransom(_) => "ransom",
            End::Land { .. } | End::Cross { .. } => unreachable!("neither ship nor way"),
        };
        for name in ["disband", "pillage", "ransom", "home"] {
            assert_eq!(end == name, named(name), "{name} {plan:?}\n{line}");
        }
        let hunts = plan.orders == ORDERS_GOTO && mover[7] != 0xC;
        *seen
            .entry(format!(
                "{} {end}{}",
                mover[0],
                if hunts { " hunts" } else { "" }
            ))
            .or_default() += 1;
        if end == "disband" || end == "ransom" && answer == "1" {
            continue;
        }
        let to = plan.goto.unwrap();
        let whole = 3 * KINDS.iter().find(|k| k.0 == mover[0] as usize).unwrap().1[1];
        assert_eq!(
            unit[1] >= whole,
            plan.spent || mover[4] >= whole,
            "{plan:?}\n{line}"
        );
        let ours = [
            i32::from(plan.orders),
            i32::from(plan.memory.last),
            i32::from(to.0 as i16),
            i32::from(to.1 as i16),
        ];
        assert_eq!(
            ours,
            [unit[0], unit[2], unit[5], unit[6]],
            "{plan:?}\n{line}"
        );
    }
    eprintln!("{seen:?}");
    assert!(
        seen["28 orders hunts"] > 10 && seen["40 orders hunts"] > 200,
        "{seen:?}"
    );
}

#[test]
fn native_barbarian_unit_vectors() {
    let mut seen = BTreeMap::<String, usize>::new();
    for line in include_str!("../../../../docs/evidence/barbarian-unit-vectors.txt")
        .lines()
        .filter(|l| !l.starts_with('#'))
    {
        let f: Vec<&str> = line.split(' ').collect();
        let env: Vec<i32> = numbers(f[7]);
        // A network game asks nobody; the engine has none.
        let network = env[1] != 0;
        let w = world(&f);
        let mover = rows(f[1])[0].clone();
        let memory = Memory {
            last: mover[5] as i8,
            wait: mover[6] as u8,
        };
        let mut oracle = Recorded {
            draws: numbers::<i32>(f[9]).into(),
            more: 0,
            way: env[5] as i8,
            reach: env[7] as u8,
        };
        let plan = w.barbarian_plan(&rules(f[8]), 0, memory, &mut oracle);
        assert_eq!(
            (oracle.draws.len(), oracle.more),
            (0, 0),
            "{:?}\n{line}",
            plan.end
        );
        let (answer, unit, log) = (f[11], numbers::<i32>(f[12]), f[13]);
        let named = |name: &str| log.split('+').any(|e| e.split(':').next() == Some(name));
        let end = match plan.end {
            End::Removed { edge: true } => "remove",
            End::Removed { edge: false } => "disband",
            End::Pillage => "pillage",
            End::Land { .. } => "land",
            End::Cross { .. } => unreachable!("one map"),
            End::Home => unreachable!("nobody flies"),
            End::Orders => "orders",
            End::Ransom(_) if network => "orders",
            End::Ransom(_) => "ransom",
        };
        for name in ["remove", "disband", "pillage", "ransom"] {
            assert_eq!(end == name, named(name), "{name}\n{line}");
        }
        assert_eq!(unit[3] == 0x55, end == "land", "{line}");
        *seen.entry(end.into()).or_default() += 1;
        if matches!(end, "remove" | "disband") {
            assert_eq!(answer, "1");
            continue;
        }
        let paid = end == "ransom" && env[6] == 1;
        assert_eq!(answer == "1", paid, "{line}");
        if let End::Ransom(ransom) = plan.end {
            let asked = log
                .split('+')
                .find_map(|e| e.strip_prefix("amount:"))
                .unwrap();
            assert_eq!(asked, ransom.gold.to_string(), "{line}");
        }
        if paid {
            *seen.entry("paid".into()).or_default() += 1;
            continue;
        }
        let to = plan.goto.unwrap();
        // `0x56cddc` spends the allowance, which holds more than the type's own moves for a ship.
        let moves = KINDS.iter().find(|k| k.0 == mover[0] as usize).unwrap().1[1];
        if plan.spent {
            assert!(unit[1] >= 3 * moves, "{line}");
        } else {
            assert_eq!(unit[1], mover[4], "{line}");
        }
        assert_eq!(
            [
                i32::from(plan.orders),
                i32::from(plan.memory.last),
                i32::from(plan.memory.wait),
                i32::from(to.0),
                i32::from(to.1)
            ],
            [unit[0], unit[2], unit[4], unit[5], unit[6]],
            "{end}\n{line}"
        );
    }
    eprintln!("{seen:?}");
    assert!(seen["paid"] > 100 && seen["land"] > 40, "{seen:?}");
}

/// The same positions played on in the engine: a turn of the unit ends, it goes to its prey, fights or flies home, and
/// without the correction it rests.
#[test]
fn prowlers_act_in_play() {
    let text = include_str!("../../../../docs/evidence/barbarian-prowl-vectors.txt");
    let (mut moved, mut fought, mut landed) = (0, 0, 0);
    for line in text.lines().filter(|l| !l.starts_with('#')).step_by(2) {
        let f: Vec<&str> = line.split(' ').collect();
        let rules = prowl_rules(f[8]);
        for corrections in [0, PROWLERS] {
            let mut w = world(&f);
            (w.corrections, w.units[0].orders) = (corrections, ORDERS_NONE);
            w.units[0].work = 0;
            let start = (w.units[0].x, w.units[0].y);
            let foes = |w: &WorldState| {
                let foes = w.units.iter().filter(|u| u.id != 0 && u.owner != 0);
                (
                    foes.clone().count(),
                    foes.map(|u| u32::from(u.damage)).sum::<u32>(),
                )
            };
            let before = foes(&w);
            let mut visits = 0;
            while w.units[0].id == 100 && w.units[0].moves_left > 0 {
                visits += 1;
                assert!(visits < 60, "it never ends: {line}");
                if w.visit_barbarian(&rules, None, 0) == crate::barbarian_turn::Visit::Asks {
                    break;
                }
            }
            let u = &w.units[0];
            let there = u.id == 100;
            if corrections == 0 {
                assert!(!there || (u.x, u.y) == start, "{line}");
                assert_eq!(foes(&w), before);
                continue;
            }
            moved += usize::from(there && (u.x, u.y) != start);
            fought += usize::from(foes(&w) != before || !there);
            let own = w.city_at(u.x, u.y).is_some_and(|c| w.cities[c].owner == 0);
            landed += usize::from(there && own && (u.x, u.y) != start);
        }
    }
    eprintln!("{moved} moved, {fought} fought or fell, {landed} came home");
    assert!(moved > 100 && fought > 100 && landed > 5);
}

/// Both answers from one position: what the payment takes, and which barbarians it removes.
#[test]
fn native_barbarian_unit_ransom_pairs() {
    let lines: Vec<&str> = include_str!("../../../../docs/evidence/barbarian-ransom-pairs.txt")
        .lines()
        .filter(|l| !l.starts_with('#'))
        .collect();
    let (mut asked, mut gone) = (0, 0);
    for pair in lines.chunks(2) {
        let mut plans = Vec::new();
        for (line, pays) in pair.iter().zip([0, 1]) {
            let f: Vec<&str> = line.split(' ').collect();
            let env: Vec<i32> = numbers(f[7]);
            assert_eq!(env[6], pays);
            let mut w = world(&f);
            let mover = rows(f[1])[0].clone();
            let memory = Memory {
                last: mover[5] as i8,
                wait: mover[6] as u8,
            };
            let mut oracle = Recorded {
                draws: numbers::<i32>(f[9]).into(),
                more: 0,
                way: env[5] as i8,
                reach: env[7] as u8,
            };
            let plan = w.barbarian_plan(&rules(f[8]), 0, memory, &mut oracle);
            let End::Ransom(ransom) = plan.end else {
                panic!("no ransom: {line}");
            };
            // The original names the head of each stack it removes.
            let mut spared: Vec<bool> = w.units.iter().map(|_| true).collect();
            for slot in f[13].split('+').filter_map(|e| e.strip_prefix("stack:")) {
                let head = &w.units[slot.parse::<usize>().unwrap()];
                let at = (head.x, head.y);
                for (kept, u) in spared.iter_mut().zip(&w.units) {
                    *kept &= (u.x, u.y) != at;
                }
            }
            if pays == 1 {
                w.pay_ransom(ransom);
            }
            let native: Vec<i32> = numbers(f[14]);
            assert_eq!(w.treasury.to_vec(), native, "{line}");
            let left: Vec<bool> = w.units.iter().map(|u| u.id != 0).collect();
            assert_eq!(left, spared, "{line}");
            assert_eq!(left.iter().all(|&l| l), pays == 0);
            gone += left.iter().filter(|&&l| !l).count();
            plans.push(plan);
        }
        assert_eq!(plans[0], plans[1]);
        asked += 1;
    }
    eprintln!("{asked} positions, {gone} units removed");
    assert!(asked > 200 && gone > asked, "{asked} {gone}");
}
