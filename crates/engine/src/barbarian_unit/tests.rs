use super::*;
use std::collections::{BTreeMap, VecDeque};

/// `(domain, moves, attack, defence, hold, role, type byte +0x24)` as the probe has them.
const KINDS: [(usize, [i32; 7]); 12] = [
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
];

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

/// One position, both answers (`0x50abe4..0x50b074`): who is asked, for how much, and what the gold,
/// the barbarian stacks and the unit are afterwards. The capture that follows a refusal has its own
/// evidence (`crate::capture`).
#[test]
fn native_ransom_pairs() {
    let mut lines = include_str!("../../../../docs/evidence/barbarian-ransom-vectors.txt")
        .lines()
        .filter(|l| !l.starts_with('#'));
    let (mut positions, mut removed) = (0, 0);
    while let (Some(refused), Some(paid)) = (lines.next(), lines.next()) {
        let (r, p): (Vec<&str>, Vec<&str>) =
            (refused.split(' ').collect(), paid.split(' ').collect());
        assert_eq!(r[..7], p[..7], "the same position");
        let env: Vec<i32> = numbers(r[7]);
        let mover = rows(r[1])[0].clone();
        let memory = Memory {
            last: mover[5] as i8,
            wait: mover[6] as u8,
        };
        let mut oracle = Recorded {
            draws: numbers::<i32>(r[9]).into(),
            more: 0,
            way: env[5] as i8,
            reach: env[7] as u8,
        };
        let w = world(&r);
        let plan = w.barbarian_plan(&rules(r[8]), 0, memory, &mut oracle);
        let End::Ransom(ransom) = plan.end else {
            panic!("{:?}\n{refused}", plan);
        };
        let logged = |f: &[&str], name: &str| -> Vec<i32> {
            let events = f[13].split('+').filter_map(|e| e.strip_prefix(name));
            events.map(|n| n.parse().unwrap()).collect()
        };
        assert_eq!(logged(&r, "amount:"), [ransom.gold], "{refused}");
        // Refused: the step into that city, and nothing else.
        let c = &w.cities[ransom.city];
        assert_eq!((plan.orders, plan.goto), (ORDERS_STEP, Some((c.x, c.y))));
        assert_eq!(numbers::<i32>(r[12])[5..], [i32::from(c.x), i32::from(c.y)]);
        assert_eq!(numbers::<i32>(r[14]), w.treasury);
        // Paid: the gold and the stacks go.
        let mut after = w.clone();
        after.pay_ransom(ransom);
        assert_eq!(numbers::<i32>(p[14]), after.treasury, "{paid}");
        let place = |i: usize| (w.units[i].x, w.units[i].y);
        let gone: Vec<_> = logged(&p, "stack:")
            .iter()
            .map(|&head| place(head as usize))
            .collect();
        for i in 0..w.units.len() {
            let bought = gone.contains(&place(i));
            assert_eq!(after.units[i].id == 0, bought, "unit {i}\n{paid}");
            removed += usize::from(bought);
        }
        positions += 1;
    }
    assert_eq!(positions, 1000);
    assert!(removed > 1000, "{removed}");
}
