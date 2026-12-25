//! The policy `original-units-1`: its rules against the native contexts, its driver against the ported
//! kernels, its campaigns, and what it may not change or tell.

use super::frame::Bytes;
use super::run::{run_weight, village_beside, RUN_LIMIT};
use super::*;
use crate::ai_ferry::dispatch::{dispatch, DispatchInputs};
use crate::ai_ferry::units_loop::{Effect, LoopInputs, LoopUnit};
use crate::campaign::{AiPolicy, Campaign};
use crate::human::{Command, Decision, HumanSession, HumanView, Phase, Request};
use crate::newgame::NewGameConfig;
use crate::player::{fnv64, Game};
use crate::unit_orders::{FORTIFYING, NONE, SENTRY};
use crate::worldgen::WorldConfig;

fn rules_text() -> String {
    format!(
        "{}\n{}",
        include_str!("../../tests/fixtures/campaign-rules.txt"),
        include_str!("../../tests/fixtures/builtin-settings.txt")
    )
}

pub(super) fn rules() -> Rules {
    tot_kit::parse_rules(&rules_text())
}

/// A small world: four civs on 40 x 30, so that they meet early.
pub(super) fn config(seed: u32) -> NewGameConfig {
    NewGameConfig {
        gameplay_seed: seed,
        civilizations: 4,
        world: WorldConfig {
            seed,
            width: 40,
            height: 30,
            ..Default::default()
        },
        ..Default::default()
    }
}

pub(super) fn campaign(seed: u32, rounds: u32) -> Campaign {
    let mut c =
        Campaign::with_policy(config(seed), rules(), AiPolicy::OriginalUnits1).expect("a campaign");
    c.advance(rounds).expect("rounds");
    c
}

pub(super) fn tally(c: &Campaign) -> Tally {
    c.game.world.native_ai.as_ref().expect("the block").tally
}

/// Every dispatcher run of every test is held against the ported dispatcher `0x51b2bf`
/// ([`dispatch`]): what it calls, given the same unit and the same answers.
pub(super) struct DispatcherCheck(DispatchInputs);

impl DispatcherCheck {
    pub(super) fn before(w: &WorldState, rules: &Rules, unit: usize) -> Self {
        let u = &w.units[unit];
        let (allowance, spent) = w.movement_spent(rules, unit);
        let t = usize::from(u.type_id);
        DispatcherCheck(DispatchInputs {
            slot: unit as i32,
            at: (i32::from(u.x), i32::from(u.y)),
            owner: i32::from(u.owner),
            spent,
            orders: u.orders,
            hold: rules.unit_hold(t).unwrap_or(0) as i8,
            role: rules.unit_role(t).unwrap_or(0) as i8,
            ai: 0,
            site: 0,
            job: 0,
            allowance,
            moves: 0,
        })
    }

    pub(super) fn agrees(
        mut self,
        w: &WorldState,
        unit: usize,
        id: u32,
        ai: Option<i32>,
        works: bool,
    ) {
        if w.units[unit].id != id {
            return;
        }
        // The orders `0x4a399a` works on (its table `0x4a3a46`).
        let job = matches!(w.units[unit].orders, 1 | 4..=0x0b | 0x0c | 0x1c);
        self.0.ai = ai.unwrap_or(0);
        self.0.moves = w.units[unit].moves_left as i32;
        self.0.job = i32::from(job);
        let native = dispatch(&self.0).calls;
        let mut ours = vec!["view".to_string()];
        if ai.is_some() {
            ours.push("ai".into());
        }
        if works {
            ours.push(format!("job:{unit}"));
            if !job {
                ours.push(format!("spend:{unit}"));
            }
        }
        assert_eq!(ours, native, "the dispatcher for {:?}", self.0);
    }
}

fn records(field: &str) -> Vec<Vec<i64>> {
    if matches!(field, "-" | "*") {
        return Vec::new();
    }
    field
        .split('+')
        .map(|r| r.split(',').map(|v| v.parse().unwrap()).collect())
        .collect()
}

/// The world of a line of `movement-step-vectors.txt` (`tools/movement_step_check.py`), the mover
/// unit 0, with its Rules.
fn step_world(base: &WorldState, f: &[&str]) -> (WorldState, Rules) {
    let t = records(f[3]).remove(0);
    let mut text = String::from("@COSMIC\n3\n\n@UNITS\n");
    for i in 0..24 {
        text += &match i {
            20 => format!(
                "Mover, nil, {}, {}., {}, 2a, 2d, {}h, 1f, 4, 0, {}, nil, {:015b}\n",
                t[0], t[1], t[4], t[2], t[5], t[3]
            ),
            22 => "Ship, nil, 2, 3., 0, 2a, 2d, 1h, 1f, 4, 2, 4, nil, 000000000000000\n".into(),
            23 => "Plane, nil, 1, 6., 2, 2a, 2d, 1h, 1f, 4, 0, 3, nil, 000000000000000\n".into(),
            _ => "Land, nil, 0, 1., 0, 2a, 2d, 1h, 1f, 4, 0, 1, nil, 000000000000000\n".into(),
        };
    }
    text += "\n@TERRAIN\n";
    for cost in [1, 1, 1, 2, 2, 3, 1, 2, 2, 2, 1] {
        text += &format!("Ground, {cost}, 2, 1, 1, 1\n");
    }
    let rules = tot_kit::parse_rules(&text);
    let n = 20 * 24;
    let mut w = base.clone();
    (w.map.stored_w, w.map.stored_h) = (20, 24);
    (w.map.terrain, w.map.landmass) = (vec![2; n], vec![1; n]);
    (w.map.improvements, w.map.owner) = (vec![0; n], vec![0x0f; n]);
    for bits in [
        &mut w.map.site_bits,
        &mut w.map.fertility,
        &mut w.map.visible,
    ] {
        *bits = vec![0; n];
    }
    for ways in [
        &mut w.map.special,
        &mut w.map.river,
        &mut w.map.road,
        &mut w.map.rail,
    ] {
        *ways = vec![false; n];
    }
    w.map.known_improvements = std::array::from_fn(|_| vec![0; n]);
    w.map.huts_enabled = false;
    for r in records(f[8]) {
        let i = w.map.stored_index(r[0] as u16, r[1] as u16).unwrap();
        (w.map.terrain[i], w.map.river[i]) = (r[2] as u8, r[3] != 0);
        w.map.improvements[i] = r[4] as u8;
        (w.map.road[i], w.map.rail[i]) = (r[4] & 0x10 != 0, r[4] & 0x20 != 0);
    }
    let civ: u8 = f[1].parse().unwrap();
    w.turn_begun = 0xff;
    w.human_mask = 1 << 1;
    w.game_flags = 0x10 | if f[2] == "1" { 0x8000 } else { 0 };
    w.techs = [[0; 13]; 8];
    w.wonders = [-1; 28];
    w.diplomacy = [[0x2001; 8]; 8];
    for (other, ours, theirs) in [
        (4usize, 0x2009, 0x2009),
        (5, 0x2005, 0x2005),
        (6, 0x2001, 0x2009),
        (7, 0x2009, 0x2001),
    ] {
        w.diplomacy[usize::from(civ)][other] = ours;
        w.diplomacy[other][usize::from(civ)] = theirs;
    }
    let city = w.cities[0].clone();
    w.cities.clear();
    for (k, r) in records(f[10]).iter().enumerate() {
        let i = w.map.stored_index(r[0] as u16, r[1] as u16).unwrap();
        w.map.owner[i] = r[2] as u8;
        w.cities.push(crate::City {
            x: r[0] as u16,
            y: r[1] as u16,
            owner: r[2] as u16,
            size: 3,
            map_id: 0,
            city_id: 900 + k as u32,
            ..city.clone()
        });
    }
    let blank = w.units[0].clone();
    w.units.clear();
    let at = records(f[7]).remove(0);
    let mut units = vec![vec![at[0], at[1], i64::from(civ), 20]];
    units.extend(records(f[9]));
    for (i, r) in units.iter().enumerate() {
        let (x, y) = (r[0] as u16, r[1] as u16);
        let stack_pos = w.units.iter().filter(|u| (u.x, u.y) == (x, y)).count() as u16;
        let tile = w.map.stored_index(x, y).unwrap();
        w.map.owner[tile] = r[2] as u8;
        w.units.push(crate::Unit {
            type_id: r[3] as u8,
            owner: r[2] as u8,
            x,
            y,
            id: 100 + i as u32,
            damage: 0,
            orders: NONE,
            goto: None,
            carrier: None,
            home: 255,
            stack_pos,
            moved: false,
            veteran: false,
            paradropped: false,
            ..blank.clone()
        });
    }
    w.units[0].damage = f[4].parse().unwrap();
    w.units[0].moves_left = w
        .movement_allowance(&rules, 20, civ, w.units[0].damage)
        .saturating_sub(f[5].parse().unwrap());
    w.combat_rng = crate::combat::CrtRand::new(f[11].parse().unwrap());
    (w, rules)
}

/// Every step of a computer civ's unit in the native contexts of `0x54c69b`, taken by the executor:
/// where the unit is, its movement, its orders, the draws, the refusal counter. Among them the refusals
/// only a computer meets, which the ordinary step does not have: straight back, crowded, the twentieth.
#[test]
fn native_computer_steps() {
    let base = crate::boot(&crate::tests_support::synthetic_save(), 1);
    let mut seen = std::collections::BTreeMap::<&str, usize>::new();
    for line in include_str!("../../../../docs/evidence/movement-step-vectors.txt")
        .lines()
        .filter(|l| !l.starts_with('#') && !l.is_empty())
    {
        let f: Vec<&str> = line.split_whitespace().collect();
        // The capture is replaced in the probe; the entry is `movement`'s own replay.
        if f[1] != "2" || f[0] == "capture" {
            continue;
        }
        let (mut w, rules) = step_world(&base, &f);
        if w.units[0].moves_left == 0 {
            *seen.entry("nothing left").or_default() += 1;
            continue;
        }
        let extra: Vec<&str> = f[12].split(',').collect();
        *w.memory_mut(0) = UnitMemory {
            id: 100,
            flags: 0,
            step: u8::from_str_radix(extra[0], 16).unwrap(),
            mission: 0,
            wait: extra[1].parse().unwrap(),
        };
        let direction = records(f[7])[0][2] as u8;
        let fought = w.take_step(&rules, None, 2, 0, direction);
        let (u, memory) = (&w.units[0], w.memory_of(0));
        assert!(!fought, "{line}");
        assert_eq!(format!("{},{}", u.x, u.y), f[15], "tile: {line}");
        assert_eq!(u.moves_left.to_string(), f[17], "movement: {line}");
        assert_eq!(w.combat_rng.draws().to_string(), f[19], "draws: {line}");
        assert_eq!(w.combat_rng.state().to_string(), f[20], "CRT: {line}");
        assert_eq!(memory.wait.to_string(), f[24], "refusals: {line}");
        if f[14] != "moved" {
            // Orders written on arrival are the sighting's, not the step's.
            assert_eq!(format!("{:x}", u.orders), f[18], "orders: {line}");
        }
        let kept = extra[0].to_string();
        let step = if f[14] == "moved" {
            format!("{direction:x}")
        } else {
            kept
        };
        assert_eq!(format!("{:x}", memory.step), step, "last step: {line}");
        *seen.entry(f[14]).or_default() += 1;
    }
    let total: usize = seen.values().sum();
    eprintln!("{seen:?}");
    assert!(
        seen["straight-back"] == 26 && seen["crowded"] == 9,
        "{seen:?}"
    );
    assert!(
        total > 900 && seen["zone"] > 100 && seen["roll-failed"] > 80,
        "{seen:?}"
    );
}

/// The order of the slots and the number of runs, held against the ported loop `0x51b414`
/// ([`WorldState::units_loop`]).
#[test]
fn the_loop_visits_units_as_the_original_does() {
    let rules = rules();
    let mut w = campaign(3, 60).game.world;
    w.start_turn(&rules);
    let civ = w.living_civs()[0];
    // More units of the civ, some in slots others left.
    let first = w.units.iter().position(|u| u.id != 0 && u.owner == civ);
    let copy = w.units[first.unwrap()].clone();
    w.units.extend(vec![copy; 8]);
    let own: Vec<usize> = (0..w.units.len())
        .filter(|&i| w.units[i].id != 0 && w.units[i].owner == civ)
        .collect();
    assert!(own.len() > 6, "{} units", own.len());
    // Only covered kinds, one asleep and one spent.
    let fighter = own
        .iter()
        .map(|&i| w.units[i].type_id)
        .find(|&t| WorldState::native_kind(&rules, t))
        .unwrap();
    for &i in &own {
        (w.units[i].type_id, w.units[i].damage) = (fighter, 0);
        w.units[i].orders = NONE;
    }
    w.start_turn(&rules);
    w.units[own[1]].orders = SENTRY;
    w.units[own[2]].moves_left = 0;
    let units = |w: &WorldState| -> Vec<LoopUnit> {
        w.units
            .iter()
            .enumerate()
            .map(|(i, u)| {
                let (allowance, spent) = w.movement_spent(&rules, i);
                LoopUnit {
                    alive: u.id != 0,
                    spent,
                    flags_b: 0,
                    orders: u.orders,
                    map: 0,
                    allowance,
                }
            })
            .collect()
    };
    let inputs = |w: &WorldState, script: Vec<Effect>| LoopInputs {
        civ: i32::from(civ),
        count: w.units.len() as i32,
        b652: 0,
        b65bbf8: 0,
        b65bbe5: 0,
        present: 0,
        special: false,
        types: (0..=255).map(|t| (t, (0, 0))).collect(),
        units: units(w),
        script,
        sites: Vec::new(),
    };
    let native: Vec<String> = w.units_loop(&rules, &inputs(&w, vec![Effect::Spend])).calls;
    let mut ours = Vec::new();
    let mut run = w.clone();
    run.begin_native_units(&rules, civ);
    while let Some(slot) = run.next_native_unit(&rules, civ) {
        ours.push(format!("dispatch:{slot}"));
        run.units[slot].moves_left = 0;
    }
    assert_eq!(ours, native);
    assert_eq!(ours.len(), own.len() - 2);

    // A unit that never comes to an end: the runs until the loop spends it.
    for orders in [NONE, crate::goto::GOTO] {
        let mut one = w.clone();
        for &i in &own[1..] {
            one.units[i].moves_left = 0;
        }
        one.units[own[0]].orders = orders;
        let calls = one
            .units_loop(&rules, &inputs(&one, vec![Effect::None]))
            .calls;
        let native = calls.iter().filter(|c| c.starts_with("dispatch")).count();
        let (mut counted, mut runs) = (0, 0);
        while counted <= RUN_LIMIT {
            counted += run_weight(orders);
            runs += 1;
        }
        assert_eq!(runs, native, "orders {orders:x}");
    }
}

/// `SiteInputs::hut` is one answer for the ring; the original asks each tile. A village on one or two
/// of the eight tiles draws the unit there and nowhere else.
#[test]
fn a_unit_goes_to_the_tile_that_has_the_village() {
    let rules = rules();
    let mut tried = 0;
    let mut directions = std::collections::BTreeSet::new();
    for seed in 1..40 {
        let mut w = crate::newgame::generate(config(seed), &rules).unwrap();
        // One land without anyone's claim, so that only the seed pattern makes villages.
        w.map.terrain.fill(2);
        w.map.landmass.fill(1);
        w.map.owner.fill(0x0f);
        w.map.fertility.fill(9);
        w.map.site_bits.fill(0);
        w.map.improvements.fill(0);
        w.map.resource_seed = seed as u16;
        w.map.huts_enabled = true;
        let fighter = (0..rules.unit_names().len() as u8)
            .find(|&t| WorldState::native_kind(&rules, t))
            .unwrap();
        let mut u = w.units[0].clone();
        w.units.clear();
        (u.type_id, u.owner, u.orders, u.goto) = (fighter, 1, NONE, None);
        for (x, y) in [(10, 10), (13, 11), (20, 14), (25, 17), (30, 8), (8, 20)] {
            let huts: Vec<usize> = (0..8)
                .filter(|&d| {
                    let (dx, dy) = crate::movement::NEIGHBOURS[d];
                    w.offset_tile(x, y, dx, dy)
                        .is_some_and(|(a, b)| w.map.hut_at(a, b))
                })
                .collect();
            if huts.is_empty() {
                continue;
            }
            let mut w = w.clone();
            (u.x, u.y) = (x, y);
            w.units.push(u.clone());
            w.start_turn(&rules);
            w.begin_native_units(&rules, 1);
            assert_eq!(village_beside(&w, &rules, 0, 1), Some(huts[0]));
            let to = {
                let (dx, dy) = crate::movement::NEIGHBOURS[huts[0]];
                w.offset_tile(x, y, dx, dy).unwrap()
            };
            let bytes = Bytes::of(&rules);
            w.run_native_ai(&rules, None, 1, 0, &bytes);
            assert_eq!(w.units[0].goto, Some(to), "seed {seed} at {x},{y}");
            assert_eq!(w.units[0].orders, 0x1c);
            assert_eq!(w.memory_of(0).mission, 0x55);
            tried += 1;
            directions.insert(huts[0]);
        }
    }
    assert!(
        tried >= 10 && directions.len() >= 4,
        "{tried} {directions:?}"
    );
}

/// Stale unit bits on the map change nothing, and asking leaves them as they were: the live units
/// answer (decision 0010, hazard 1).
#[test]
fn live_units_answer_for_the_tile_bit() {
    let rules = rules();
    let world = campaign(3, 110).game.world;
    let native = |civ: u8| {
        let kinds = world.units.iter().filter(|u| u.id != 0 && u.owner == civ);
        kinds
            .filter(|u| WorldState::native_kind(&rules, u.type_id))
            .count()
    };
    let civ = (1..8).max_by_key(|&c| native(c)).unwrap();
    let mut truthful = world.clone();
    let kept = world.map.improvements.clone();
    for bits in &mut truthful.map.improvements {
        *bits &= !1;
    }
    let mut occupied = 0;
    for u in world.units.iter().filter(|u| u.id != 0) {
        let tile = world.map.stored_index(u.x, u.y).unwrap();
        truthful.map.improvements[tile] |= 1;
        occupied += usize::from(kept[tile] & 1 == 0);
        // The owner the readers take from the tile is the units'.
        assert_eq!(world.map.owner[tile], u.owner, "tile owner of {u:?}");
    }
    assert!(occupied > 5, "the stored bits are stale: {occupied}");
    let mut inverted = world.clone();
    for bits in &mut inverted.map.improvements {
        *bits ^= 1;
    }
    let play = |w: &WorldState| {
        let mut w = w.clone();
        w.start_turn(&rules);
        let before = w.map.improvements.clone();
        let mut results = Vec::new();
        loop {
            match w.run_unit_ai(&rules, None, civ) {
                OrderResult::UnitAiDone => break,
                r => results.push(r),
            }
        }
        let same_bits = before
            .iter()
            .zip(&w.map.improvements)
            .all(|(a, b)| a & 1 == b & 1);
        let units: Vec<_> = w.units.iter().map(|u| (u.id, u.x, u.y, u.orders)).collect();
        (results, units, same_bits)
    };
    let (a, b, c) = (play(&world), play(&truthful), play(&inverted));
    assert!(a.0.len() > 2, "{} visits", a.0.len());
    assert_eq!((&a.0, &a.1), (&b.0, &b.1));
    assert_eq!((&a.0, &a.1), (&c.0, &c.1));
    assert!(a.2 && b.2 && c.2, "no visit writes a unit bit");
}

#[test]
fn a_checkpoint_resumes_the_same_game() {
    let full = campaign(6, 60);
    let part = campaign(6, 23);
    let saved = part.checkpoint();
    assert!(saved.contains("\npolicy original-units-1\n"));
    let mut resumed = Campaign::restore(rules(), &saved).unwrap();
    assert_eq!(resumed.policy(), AiPolicy::OriginalUnits1);
    resumed.advance(37).unwrap();
    assert_eq!(resumed.checkpoint(), full.checkpoint());
    let other = saved.replace("policy original-units-1", "policy builtin-1");
    assert!(Campaign::restore(rules(), &other).is_err());
    let line = saved
        .lines()
        .find(|l| l.contains(" unit-ai = unit-ai "))
        .unwrap();
    assert!(
        Campaign::restore(rules(), &saved.replacen(line, &format!("{line} fought"), 1)).is_err()
    );
}

/// The golden of the policy: seventy rounds of a small world with four fights, byte for byte
/// (`docs/evidence/original-units-campaign-v1.json` says how it is made again).
#[test]
fn a_small_campaign_matches_its_golden() {
    let golden = include_str!("../../../../docs/evidence/original-units-campaign-v1.ctc");
    assert_eq!(golden.matches(" fought\n").count(), 4);
    assert!(
        campaign(7, 70).checkpoint() == golden,
        "the campaign differs from its golden"
    );
}

/// `builtin-1` and `ai-v1` play byte for byte as on `main` before this policy (`1246dbf`): the
/// fingerprints of the order log and of the world, from a build of that commit.
#[test]
fn the_other_policies_play_as_before() {
    let games: Vec<_> = BEFORE
        .into_iter()
        .map(|(policy, seed, log, world)| {
            std::thread::spawn(move || {
                let policy = AiPolicy::parse(policy).unwrap();
                let mut c = Campaign::with_policy(config(seed), rules(), policy).unwrap();
                c.advance(100).unwrap();
                assert!(c.game.world.native_ai.is_none());
                let got = (fnv64(c.game.log().as_bytes()), c.game.world.checksum());
                assert_eq!(got, (log, world), "{policy:?} seed {seed}");
            })
        })
        .collect();
    games.into_iter().for_each(|g| g.join().unwrap());
}

const BEFORE: [(&str, u32, u64, u64); 6] = [
    ("builtin-1", 1, 0x495730d31a6f1c1e, 0x3e52d04c3e2d7e60),
    ("builtin-1", 2, 0x5636849dc08e0ffd, 0xf8e45c17be678497),
    ("builtin-1", 3, 0x54091b0e940c16aa, 0x6b206ba7e4b938ff),
    ("ai-v1", 1, 0x4e16e94f287f17f1, 0x1971678128e59174),
    ("ai-v1", 2, 0x784973264903dd90, 0x7fd03e14a3491863),
    ("ai-v1", 3, 0x4dc0b43652067663, 0x6eee657a449d48a7),
];

#[test]
fn the_policy_is_a_choice_and_refuses_what_it_cannot_play() {
    // Never a default.
    let c = Campaign::new(config(1), rules()).unwrap();
    assert_eq!(c.policy(), AiPolicy::AiV1);
    let session = HumanSession::generated(config(1), rules(), 1).unwrap();
    assert!(session.checkpoint("").contains("builtin-1"));
    assert!(!session.checkpoint("").contains(OriginalUnits::POLICY));
    assert_eq!(
        AiPolicy::parse("original-units-1"),
        Ok(AiPolicy::OriginalUnits1)
    );
    assert_eq!(AiPolicy::OriginalUnits1.id(), "original-units-1");
    // Movement is counted in thirds; the original counts road steps.
    let other = rules_text().replacen("@COSMIC\n3\n", "@COSMIC\n4 ; Road movement multiplier\n", 1);
    let other = tot_kit::parse_rules(&other);
    assert_eq!(other.road_multiplier(), Some(4));
    let refused = Campaign::with_policy(config(1), other.clone(), AiPolicy::OriginalUnits1);
    assert_eq!(refused.err().unwrap(), ROAD_MULTIPLIER);
    let mut w = crate::newgame::generate(config(1), &rules()).unwrap();
    w.start_turn(&rules());
    assert_eq!(
        w.apply_order(&other, None, 1, Order::UnitAi),
        OrderResult::Rejected(ROAD_MULTIPLIER)
    );
    // A person's units never run by themselves, nor the barbarians'.
    w.human_mask = 1 << 1;
    for civ in [0, 1] {
        let result = w.apply_order(&rules(), None, civ, Order::UnitAi);
        assert!(matches!(result, OrderResult::Rejected(_)), "{result:?}");
    }
    assert!(w.native_ai.is_none(), "a refused order makes no state");
    assert!(matches!(
        w.apply_order(&rules(), None, 2, Order::UnitAi),
        OrderResult::UnitAi { .. } | OrderResult::UnitAiDone
    ));
    assert!(w.native_ai.is_some());
}

/// The turn-start order pass leaves these units to the dispatcher: a job would be worked twice, and
/// Fortifying would become Fortified, which the original's computer civs do not do there.
#[test]
fn the_order_pass_skips_the_units_the_dispatcher_runs() {
    let rules = rules();
    let mut w = campaign(3, 40).game.world;
    let civ = w.living_civs()[0];
    let native = (0..w.units.len())
        .find(|&i| {
            w.units[i].id != 0
                && w.units[i].owner == civ
                && WorldState::native_kind(&rules, w.units[i].type_id)
        })
        .unwrap();
    let settler = (0..rules.unit_names().len() as u8)
        .find(|&t| rules.unit_role(usize::from(t)) == Some(5))
        .unwrap();
    let mut other = w.units[native].clone();
    other.type_id = settler;
    (other.id, w.next_unit_id) = (w.next_unit_id, w.next_unit_id + 1);
    w.units.push(other);
    let last = w.units.len() - 1;
    for i in [native, last] {
        w.units[i].orders = FORTIFYING;
    }
    let mut old = w.clone();
    old.native_ai = None;
    for w in [&mut w, &mut old] {
        w.turn_begun = 0;
        w.begin_civ_turn(&rules, civ);
    }
    assert_eq!((w.units[native].orders, w.units[last].orders), (1, 2));
    assert_eq!((old.units[native].orders, old.units[last].orders), (2, 2));
}

/// Nothing the policy's unit AI sees or keeps reaches another civ's view, a person's session or the
/// order log.
#[test]
fn what_the_unit_ai_sees_stays_with_it() {
    let rules = rules();
    let c = campaign(2, 80);
    let w = &c.game.world;
    // The block could hold anything: no observation tells.
    let mut other = w.clone();
    let ai = other.native_ai.as_mut().unwrap();
    for t in ai.tables.iter_mut() {
        t.policy = [1; 256];
        t.notes
            .iter_mut()
            .for_each(|n| (n.x, n.kind, n.value) = (7, 1, 3));
    }
    for m in &mut ai.units {
        (m.flags, m.step, m.mission, m.wait) = (0x388, 3, 0x46, 9);
    }
    other.native_ai.as_mut().unwrap().tally = Tally::default();
    let mut none = w.clone();
    none.native_ai = None;
    for civ in 1..8 {
        let seen = w.observe(&rules, civ, None);
        assert_eq!(seen, other.observe(&rules, civ, None), "civ {civ}");
        assert_eq!(seen, none.observe(&rules, civ, None), "civ {civ}");
    }
    // But play depends on it, so the fingerprint does.
    assert_ne!(w.checksum(), other.checksum());
    assert_ne!(w.checksum(), none.checksum());
    // A line of the log names the civ's own unit, and whether it attacked: no tile, no rival.
    let mut lines = 0;
    for line in c.game.log().lines().filter(|l| l.contains("unit-ai")) {
        let f: Vec<&str> = line.split(' ').collect();
        let shape = match f.as_slice() {
            ["T", _, "C", _, "unit-ai", "=", "unit-ai-done"] => true,
            ["T", _, "C", _, "unit-ai", "=", "unit-ai", unit]
            | ["T", _, "C", _, "unit-ai", "=", "unit-ai", unit, "fought"] => {
                unit.parse::<usize>().is_ok()
            }
            _ => false,
        };
        assert!(shape, "{line}");
        lines += 1;
    }
    assert!(lines > 100);
}

/// A person against opponents of this policy: the whole view follows from the world without the
/// opponents' block, turn after turn, and the session is restored from its checkpoint.
#[test]
fn a_person_is_told_nothing_of_the_opponents_block() {
    let seen = |s: &HumanSession| {
        let view = HumanView {
            revision: 0,
            ..s.view()
        };
        format!("{view:?}")
    };
    let mut session =
        HumanSession::generated_with_policy(config(4), rules(), 1, AiPolicy::OriginalUnits1)
            .unwrap();
    let (mut turns, mut ran) = (0, 0);
    while turns < 30 && matches!(session.phase(), Phase::Human | Phase::Opponents) {
        if session.phase() == Phase::Opponents {
            assert!(session.advance(256) > 0);
            continue;
        }
        let view = session.view();
        let command = match view.decision {
            Some(Decision::Research { id, available, .. }) => Command::Research {
                decision: id,
                advance: available[0],
            },
            None => Command::EndTurn,
            other => panic!("{other:?}"),
        };
        if command == Command::EndTurn {
            turns += 1;
            // Another block, or none: the same view.
            let before = seen(&session);
            let mut kept = None;
            session.edit_world_for_tests(|w, _| {
                kept = w.native_ai.take();
                if let Some(ai) = &kept {
                    ran += ai.tally.visits;
                    let mut other = ai.clone();
                    for m in &mut other.units {
                        (m.flags, m.step, m.mission, m.wait) = (0x388, 3, 0x46, 9);
                    }
                    for t in other.tables.iter_mut() {
                        t.policy = [1; 256];
                    }
                    w.native_ai = Some(other);
                }
            });
            assert_eq!(seen(&session), before);
            session.edit_world_for_tests(|w, _| w.native_ai = None);
            assert_eq!(seen(&session), before);
            session.edit_world_for_tests(|w, _| w.native_ai = kept);
        }
        let request = Request {
            civ: 1,
            revision: session.view().revision,
            id: session.next_request_id().unwrap(),
            command,
        };
        session.submit(request).unwrap();
    }
    assert!(turns >= 20 && ran > 0, "{turns} turns, {ran} visits");
}

/// The same session untouched: its checkpoint replays the opponents' visits.
#[test]
fn a_session_against_the_policy_is_restored() {
    let mut session =
        HumanSession::generated_with_policy(config(4), rules(), 1, AiPolicy::OriginalUnits1)
            .unwrap();
    for _ in 0..60 {
        let command = match (session.phase(), session.view().decision) {
            (Phase::Opponents, _) => {
                session.advance(256);
                continue;
            }
            (Phase::Human, Some(Decision::Research { id, available, .. })) => Command::Research {
                decision: id,
                advance: available[0],
            },
            (Phase::Human, None) => Command::EndTurn,
            other => panic!("{other:?}"),
        };
        let request = Request {
            civ: 1,
            revision: session.view().revision,
            id: session.next_request_id().unwrap(),
            command,
        };
        session.submit(request).unwrap();
    }
    let text = session.checkpoint("res");
    assert!(text.contains("original-units-1"));
    let restored = HumanSession::restore(rules(), "res", &text).unwrap();
    assert_eq!(restored.view(), session.view());
    assert_eq!(restored.checkpoint("res"), text);
}

/// Every way into a game the policy does not support answers with an error, and none panics: starts,
/// checkpoints (one edited by hand to name the policy among them), order logs, unknown names.
#[test]
fn unsupported_games_are_refused_with_a_reason() {
    let policy = AiPolicy::OriginalUnits1;
    let edited = |text: &str| {
        assert!(text.contains("\npolicy builtin-1\n"));
        text.replacen("\npolicy builtin-1\n", "\npolicy original-units-1\n", 1)
    };
    for name in ["original-units-2", "original-units", "", "Original-Units-1"] {
        let why = AiPolicy::parse(name).unwrap_err();
        assert!(why.contains("unsupported campaign AI policy"), "{why}");
    }

    // Rules whose road multiplier is not 3.
    let four = rules_text().replacen("@COSMIC\n3\n", "@COSMIC\n4 ; Road movement multiplier\n", 1);
    let four = || tot_kit::parse_rules(&four);
    let start = Campaign::with_policy(config(2), four(), policy);
    assert_eq!(start.err().unwrap(), ROAD_MULTIPLIER);
    let start = HumanSession::generated_with_policy(config(2), four(), 1, policy);
    assert_eq!(start.err().unwrap(), ROAD_MULTIPLIER);
    let mut old = Campaign::with_policy(config(2), four(), AiPolicy::BuiltIn1).unwrap();
    old.advance(4).unwrap();
    let why = Campaign::restore(four(), &edited(&old.checkpoint())).err();
    assert_eq!(why.unwrap(), ROAD_MULTIPLIER);
    let session = HumanSession::generated(config(2), four(), 1).unwrap();
    let why = HumanSession::restore(four(), "", &edited(&session.checkpoint(""))).err();
    assert_eq!(why.unwrap(), ROAD_MULTIPLIER);
    // An order log with the order, under Rules that cannot play it.
    let line = "T 1 C 1 unit-ai = unit-ai-done\n";
    let log = format!(
        "{}{line}",
        Game::generated(config(2), four()).unwrap().log()
    );
    let why = Game::replay_generated(config(2), four(), &log)
        .err()
        .unwrap();
    assert!(why.contains("rejected"), "{why}");

    // Supported Rules, another policy's game: the replay differs and says so.
    let mut old = Campaign::with_policy(config(2), rules(), AiPolicy::BuiltIn1).unwrap();
    old.advance(4).unwrap();
    let why = Campaign::restore(rules(), &edited(&old.checkpoint()))
        .err()
        .unwrap();
    assert!(
        why.contains("differs from deterministic campaign playback"),
        "{why}"
    );
    let first = Campaign::new(config(2), rules()).unwrap().checkpoint();
    let named = first
        .replacen("totengine-campaign 1\n", "totengine-campaign 2\n", 1)
        .replacen("\nsetup ", "\npolicy original-units-1\nsetup ", 1);
    // No round played: every policy's game starts the same, so this one is what it says.
    assert_eq!(Campaign::restore(rules(), &named).unwrap().policy(), policy);

    // Scenario starts, with and without a recorded recipe, keep `builtin-1` until the saved tables are
    // taken over (slice E11); so does the staged code, which is reached through them only.
    let bytes = crate::tests_support::synthetic_peace_save(50);
    let start = |policy| HumanSession::scenario("peace.sav", &bytes, rules(), None, 1, policy, 7);
    let refused = "original-units-1 plays generated games only";
    assert_eq!(start(policy).err().unwrap(), refused);
    let text = start(AiPolicy::BuiltIn1).unwrap().checkpoint("");
    let given = Some((bytes.as_slice(), None));
    let why = HumanSession::restore_with(rules(), "", &edited(&text), given);
    assert_eq!(why.err().unwrap(), refused);
}

/// A tribe restarted in a civ's slot starts with a new civ's tables, and the others forget the old one.
#[test]
fn a_new_tribe_starts_with_new_tables() {
    let rules = rules();
    let mut w = campaign(3, 30).game.world;
    let civ = w.living_civs()[1];
    let c = usize::from(civ);
    let dirty = |w: &mut WorldState| {
        let ai = w.native_ai.as_mut().unwrap();
        ai.tables[c].policy[3] = 1;
        ai.plans[c].pair[2] = 4;
        ai.plans[7 - c].pair[c] = 6;
        ai.plans[7 - c].stamps[c] = 12;
    };
    let read = |w: &WorldState| {
        let ai = w.native_ai.as_ref().unwrap();
        let (own, other) = (&ai.plans[c], &ai.plans[7 - c]);
        (
            ai.tables[c].policy[3],
            own.pair[2],
            other.pair[c],
            other.stamps[c],
        )
    };
    // The next turn (the campaign stands at its start): kept.
    dirty(&mut w);
    w.begin_native_units(&rules, civ);
    assert_eq!(read(&w), (1, 4, 6, 12));
    // A turn missed: the slot was dead in between.
    w.turn += 2;
    w.begin_native_units(&rules, civ);
    assert_eq!(read(&w), (5, 0, 0, -1));
    // Another leader the very next turn.
    dirty(&mut w);
    w.turn += 1;
    w.ai_state.leader_ids[c] += 1;
    w.begin_native_units(&rules, civ);
    assert_eq!(read(&w), (5, 0, 0, -1));
}

/// An open field of the native step contexts: the mover (type 20: two moves, attack 2) of civ 2 at
/// (10, 10) with full movement, and `others` as `(x, y, owner)`.
fn field(others: &[(u16, u16, u8)], moves: u32) -> (WorldState, Rules) {
    // Domain, moves, hit points, flags, range, role.
    field_for(others, &format!("0,{moves},1,0,0,0"))
}

fn field_for(others: &[(u16, u16, u8)], mover: &str) -> (WorldState, Rules) {
    let base = crate::boot(&crate::tests_support::synthetic_save(), 1);
    let units: Vec<String> = others
        .iter()
        .map(|(x, y, owner)| format!("{x},{y},{owner},21"))
        .collect();
    let units = if units.is_empty() {
        "-".to_string()
    } else {
        units.join("+")
    };
    let line = format!("plain 2 0 {mover} 0 0 ff 10,10,1 - {units} - 5 ff,0,0");
    let f: Vec<&str> = line.split(' ').collect();
    step_world(&base, &f)
}

fn city_at(w: &mut WorldState, (x, y): (u16, u16), owner: u8) {
    let base = crate::boot(&crate::tests_support::synthetic_save(), 1);
    let tile = w.map.stored_index(x, y).unwrap();
    (w.map.improvements[tile], w.map.owner[tile]) = (2, owner);
    w.cities.push(crate::City {
        x,
        y,
        owner: u16::from(owner),
        size: 4,
        map_id: 0,
        city_id: 900,
        buildings: [0; 5],
        ..base.cities[0].clone()
    });
}

const EAST: u8 = 1;

#[test]
fn a_journey_goes_on_until_it_arrives() {
    let (mut w, rules) = field(&[], 2);
    (w.units[0].orders, w.units[0].goto) = (crate::goto::GOTO, Some((14, 10)));
    w.memory_mut(0).flags = ARRIVED | FORTIFY;
    assert!(!w.native_step(&rules, None, 2, 0));
    // One step a call; on its way the marks are gone and the orders stay.
    let at = |w: &WorldState| (w.units[0].x, w.units[0].y);
    assert_eq!(
        (at(&w), w.units[0].orders, w.units[0].moves_left),
        ((12, 10), 0x0c, 3)
    );
    assert_eq!((w.memory_of(0).flags, w.memory_of(0).step), (0, EAST));
    w.native_step(&rules, None, 2, 0);
    assert_eq!((at(&w), w.units[0].orders), ((14, 10), NONE));
    assert_eq!(w.memory_of(0).flags, ARRIVED);
    // At its goal, or with none, the finder gives up and the orders go.
    w.units[0].moves_left = 3;
    w.units[0].orders = crate::goto::GOTO;
    w.native_step(&rules, None, 2, 0);
    assert_eq!(
        (at(&w), w.units[0].orders, w.units[0].moves_left),
        ((14, 10), NONE, 3)
    );

    // Arriving ends the turn of a unit refused ten times this turn, unless a rival stands by.
    for (wait, rival, left) in [(9, false, 3), (10, false, 0), (10, true, 3)] {
        let others: &[(u16, u16, u8)] = if rival { &[(14, 10, 3)] } else { &[] };
        let (mut w, rules) = field(others, 2);
        (w.units[0].orders, w.units[0].goto) = (crate::goto::GOTO, Some((12, 10)));
        w.memory_mut(0).wait = wait;
        w.native_step(&rules, None, 2, 0);
        assert_eq!(
            (at(&w), w.units[0].moves_left),
            ((12, 10), left),
            "{wait} {rival}"
        );
    }

    // A step the unit AI chose (`0x1c`) is no journey: nothing arrives.
    let (mut w, rules) = field(&[], 2);
    (w.units[0].orders, w.units[0].goto) = (0x1c, Some((12, 10)));
    w.native_step(&rules, None, 2, 0);
    assert_eq!(
        (at(&w), w.units[0].orders, w.memory_of(0).flags),
        ((12, 10), 0x1c, 0)
    );
}

#[test]
fn a_turned_back_unit_waits_or_stands_fortified() {
    // Rivals on both sides: the zone of control refuses the step east.
    let others = [(9, 9, 3), (13, 9, 3)];
    for (flags, orders) in [(0, NONE), (FORTIFY, 2)] {
        let (mut w, rules) = field(&others, 2);
        w.memory_mut(0).flags = flags;
        w.units[0].orders = 0x1c;
        assert!(!w.take_step(&rules, None, 2, 0, EAST));
        let u = &w.units[0];
        assert_eq!((u.x, u.y, u.orders, u.moves_left), (10, 10, orders, 6));
        assert_eq!((w.memory_of(0).wait, w.memory_of(0).step), (1, 0xff));
        // The twentieth in a row.
        w.memory_mut(0).wait = 18;
        w.take_step(&rules, None, 2, 0, EAST);
        assert_eq!((w.memory_of(0).wait, w.units[0].moves_left), (19, 6));
        w.take_step(&rules, None, 2, 0, EAST);
        assert_eq!((w.memory_of(0).wait, w.units[0].moves_left), (0, 0));
    }
}

#[test]
fn an_attack_is_the_ordinary_one_and_told_by_its_victim() {
    let (mut won, mut lost) = (0, 0);
    for seed in 0..40 {
        for owner in [3, 0] {
            let (mut w, rules) = field(&[(12, 10, owner)], 2);
            w.combat_rng = crate::combat::CrtRand::new(seed * 7919);
            w.memory_mut(0).flags = FORTIFY;
            w.units[0].orders = 0x1c;
            let mut plain = w.clone();
            let fought = w.take_step(&rules, None, 2, 0, EAST);
            let order = Order::Move {
                unit: 0,
                to: (12, 10),
            };
            let result = plain.apply_order(&rules, None, 2, order);
            assert!(matches!(result, OrderResult::Attacked { .. }));
            assert_eq!(fought, owner != 0, "the barbarians are no civilization");
            assert_eq!(w.combat_rng, plain.combat_rng);
            assert_eq!(w.units[1], plain.units[1]);
            if w.units[0].id == 0 {
                lost += 1;
                continue;
            }
            won += 1;
            let (u, memory) = (&w.units[0], w.memory_of(0));
            assert_eq!(
                (u.x, u.y, u.moves_left),
                (10, 10, plain.units[0].moves_left)
            );
            assert_eq!((u.orders, memory.wait, memory.flags), (NONE, 1, 0));
        }
    }
    assert!(won > 5 && lost > 5, "{won} {lost}");
    // Less than two thirds of a move left: no attack.
    let (mut w, rules) = field(&[(12, 10, 3)], 2);
    w.units[0].moves_left = 1;
    assert!(!w.take_step(&rules, None, 2, 0, EAST));
    assert_eq!(
        (w.combat_rng.draws(), w.memory_of(0).wait, w.units[1].id),
        (0, 1, 101)
    );
}

#[test]
fn an_empty_rival_city_is_taken() {
    let (mut w, rules) = field(&[], 2);
    city_at(&mut w, (12, 10), 3);
    city_at(&mut w, (30, 10), 3);
    w.units[0].orders = 0x1c;
    assert!(!w.take_step(&rules, None, 2, 0, EAST));
    assert_eq!((w.cities[0].owner, w.units[0].x, w.units[0].y), (2, 12, 10));
}

/// A unit blocked on every side: the finder gives up, clears the orders and spends the movement of a
/// computer civ's unit; and it does not turn straight back.
#[test]
fn giving_up_spends_the_unit() {
    let (mut w, rules) = field(&[], 2);
    // An island of one tile.
    for t in &mut w.map.terrain {
        *t = 10;
    }
    let here = w.map.stored_index(10, 10).unwrap();
    w.map.terrain[here] = 2;
    (w.units[0].orders, w.units[0].goto) = (crate::goto::GOTO, Some((20, 10)));
    w.native_step(&rules, None, 2, 0);
    assert_eq!((w.units[0].orders, w.units[0].moves_left), (NONE, 0));
}

/// The route of a journey goes round a rival, and a unit does not turn back to the tile it came
/// from: what the step tells the finder.
#[test]
fn the_finder_knows_the_rivals_and_the_last_step() {
    // A type no zone of control holds (flag `0x02`).
    let (mut w, rules) = field_for(&[(12, 10, 3)], "0,2,1,2,0,0");
    (w.units[0].orders, w.units[0].goto) = (crate::goto::GOTO, Some((18, 10)));
    assert!(!w.native_step(&rules, None, 2, 0));
    let u = &w.units[0];
    assert_ne!((u.x, u.y), (10, 10), "it goes on");
    assert_eq!(
        (w.units[1].id, w.combat_rng.draws()),
        (101, 0),
        "and attacks nobody"
    );
    // The single step the unit AI chose does attack.
    let (mut w, rules) = field(&[(12, 10, 3)], 2);
    (w.units[0].orders, w.units[0].goto) = (0x1c, Some((12, 10)));
    assert!(w.native_step(&rules, None, 2, 0));

    // Two tiles of land, a goal across the sea: no route, so the finder heads for the nearer tile; but a
    // unit that has just come from there gives up instead.
    for (last, spent, tile, left) in [
        (0xff, 1, (12, 10), 2),
        (5, 0, (12, 10), 3),
        (5, 1, (10, 10), 0),
    ] {
        let (mut w, rules) = field(&[], 2);
        w.map.terrain.fill(10);
        for x in [10, 12] {
            let land = w.map.stored_index(x, 10).unwrap();
            w.map.terrain[land] = 2;
        }
        (w.units[0].orders, w.units[0].goto) = (crate::goto::GOTO, Some((24, 10)));
        w.units[0].moves_left -= spent;
        w.memory_mut(0).step = last;
        w.native_step(&rules, None, 2, 0);
        let u = &w.units[0];
        assert_eq!(((u.x, u.y), u.moves_left), (tile, left), "{last} {spent}");
    }
}

/// Straight back is refused only after a move, only on the ground, only to a small stack.
#[test]
fn a_unit_may_turn_back_before_it_moves() {
    const WEST: u8 = 5;
    for (mover, spent, mates, moved) in [
        ("0,2,1,0,0,0", 1, 0, false),
        ("0,2,1,0,0,0", 0, 0, true),
        ("0,2,1,0,0,0", 1, 1, false),
        ("0,2,1,0,0,0", 1, 2, true),
        ("1,4,1,0,2,3", 3, 0, true),
    ] {
        let others = vec![(10, 10, 2); mates];
        let (mut w, rules) = field_for(&others, mover);
        w.units[0].moves_left -= spent;
        w.memory_mut(0).step = WEST;
        let left = w.units[0].moves_left;
        w.take_step(&rules, None, 2, 0, EAST);
        let u = &w.units[0];
        assert_eq!(u.x == 12, moved, "{mover} {spent} {mates}");
        assert_eq!(u.moves_left, if moved { left - 3 } else { 0 });
    }
}

/// Four own units make a tile in the open too crowded, never a city.
#[test]
fn a_city_is_never_too_crowded() {
    for city in [false, true] {
        let (mut w, rules) = field(&[(12, 10, 2); 4], 2);
        if city {
            city_at(&mut w, (12, 10), 2);
        }
        w.take_step(&rules, None, 2, 0, EAST);
        assert_eq!(w.units[0].x == 12, city);
    }
}
