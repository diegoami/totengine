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
use std::cell::Cell;

mod caravan_whole;
mod diplomat_whole;
pub(super) mod land_whole;
mod noticed;
mod porter_whole;
pub(super) mod production_live;
pub(super) mod scenarios;
pub(super) mod settler_live;
mod settler_whole;
mod visits_automated;
pub(crate) mod visits_live;
mod visits_maps;
mod visits_staged;

pub(crate) fn rules_text() -> String {
    format!(
        "{}\n{}",
        include_str!("../../tests/fixtures/campaign-rules.txt"),
        include_str!("../../tests/fixtures/builtin-settings.txt")
    )
}

pub(crate) fn rules() -> Rules {
    tot_kit::parse_rules(&rules_text())
}

/// [`rules`] with so many unit types; the last is the best that anybody can build, the others past the 80th nobody's.
pub(crate) fn with_types(count: usize) -> Rules {
    let text = rules_text();
    let (before, rest) = text.split_once("@UNITS\n").unwrap();
    let (rows, after) = rest.split_once('@').unwrap();
    let mut units: Vec<String> = (rows.lines().filter(|l| !l.trim().is_empty()))
        .map(String::from)
        .collect();
    let row = |name: &str, prerequisite: &str| {
        format!("{name}, nil, 0, 1., 0, 3a, 3d, 1h, 1f, 1, 0, 1, {prerequisite}, 000000000000000")
    };
    while units.len() < count {
        units.push(row("Nobody's", "no"));
    }
    units[count - 1] = row("Best", "nil");
    let text = format!("{before}@UNITS\n{}\n\n@{after}", units.join("\n"));
    let rules = tot_kit::parse_rules(&text);
    assert_eq!(rules.section("UNITS").unwrap().rows.len(), count);
    rules
}

/// [`rules`] with a Diplomat, and its type: a unit of the sixth role.
pub(crate) fn with_envoy() -> (Rules, u8) {
    let text = rules_text();
    let (before, rest) = text.split_once("@UNITS\n").unwrap();
    let (rows, after) = rest.split_once('@').unwrap();
    let row = "Envoy, nil, 0, 2., 0, 0a, 0d, 1h, 1f, 3, 0, 6, nil, 000000000000000";
    let units = format!("{}\n{row}", rows.trim());
    let rules = tot_kit::parse_rules(&format!("{before}@UNITS\n{units}\n\n@{after}"));
    let kind = units.lines().filter(|l| !l.trim().is_empty()).count() - 1;
    assert_eq!(rules.unit_role(kind), Some(6));
    (rules, kind as u8)
}

/// [`rules`] with one unit type in the air.
fn airborne(kind: u8) -> Rules {
    let text = rules_text();
    let mut units = None;
    let lines = text.lines().map(|line| {
        if line.trim() == "@UNITS" {
            units = Some(0);
            return line.to_string();
        }
        let Some(row) = units.as_mut() else {
            return line.to_string();
        };
        *row += 1;
        let mut fields: Vec<&str> = line.split(',').collect();
        if *row != usize::from(kind) + 1 || fields.len() < 4 {
            return line.to_string();
        }
        fields[2] = " 1";
        fields.join(",")
    });
    tot_kit::parse_rules(&lines.collect::<Vec<_>>().join("\n"))
}

/// A small world: four civs on 40 x 30, so that they meet early.
pub(crate) fn config(seed: u32) -> NewGameConfig {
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

pub(crate) fn campaign(seed: u32, rounds: u32) -> Campaign {
    let mut c =
        Campaign::with_policy(config(seed), rules(), AiPolicy::OriginalUnits1).expect("a campaign");
    c.advance(rounds).expect("rounds");
    c
}

/// [`WorldState::begin_native_units_for`] in a staged world whose native records are older than the civs'
/// talks: what those do at the start of a turn (draws, attitudes, treaty words) is put back.
pub(super) fn begin_untalked(
    w: &mut WorldState,
    rules: &Rules,
    civ: u8,
    runs: impl Fn(u8) -> bool,
) {
    let (words, attitudes) = (w.diplomacy, w.ai_state.attitudes);
    let rng = match &w.native_ai {
        Some(ai) => ai.rng.clone(),
        None => NativeAi::new(w.rng_seed as u32).rng,
    };
    w.begin_native_units_for(rules, civ, runs);
    (w.diplomacy, w.ai_state.attitudes) = (words, attitudes);
    w.native_ai.as_mut().unwrap().rng = rng;
}

pub(super) fn tally(c: &Campaign) -> Tally {
    c.game.world.native_ai.as_ref().expect("the block").tally
}

fn place_envoy_next_to_city(w: &mut WorldState, unit: usize, city: usize) -> u8 {
    let c = &w.cities[city];
    let to = (c.x, c.y);
    let (direction, from) = crate::movement::NEIGHBOURS
        .iter()
        .enumerate()
        .find_map(|(direction, &(dx, dy))| {
            let from = w.offset_tile(to.0, to.1, -dx, -dy)?;
            let terrain = w.map.terrain_at(from.0, from.1)?;
            (terrain != crate::movement::OCEAN_TERRAIN).then_some((direction, from))
        })
        .expect("a land tile next to the destination");
    let u = &mut w.units[unit];
    (u.x, u.y) = from;
    u.goto = Some(to);
    u.orders = crate::goto::GOTO;
    direction as u8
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
        site: Option<bool>,
    ) {
        if w.units[unit].id != id {
            return;
        }
        // The orders `0x4a399a` works on (its table `0x4a3a46`).
        let job = matches!(w.units[unit].orders, 1 | 4..=0x0b | 0x0c | 0x1c);
        self.0.ai = ai.unwrap_or(0);
        self.0.site = i32::from(site.unwrap_or(false));
        self.0.moves = w.units[unit].moves_left as i32;
        self.0.job = i32::from(job);
        let native = dispatch(&self.0).calls;
        let mut ours = vec!["view".to_string()];
        if site.is_some() {
            let (x, y) = self.0.at;
            ours.push(format!("site:{x}:{y}:{}", self.0.owner));
        }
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
    w.techs = [[0; 32]; 8];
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
            home: crate::NO_HOME,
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
            noticed: w.watchers(&rules, 0),
            sent_on: -1,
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

/// The original has 100 advances: what a file lists after them is not read.
#[test]
fn rows_after_the_hundredth_advance_count_for_nothing() {
    use crate::ai_research::ValueRules;
    let text = rules_text();
    let (before, rest) = text.split_once("@CIVILIZE\n").unwrap();
    let rows: Vec<&str> = rest.lines().take_while(|l| !l.is_empty()).collect();
    let after = rest.lines().skip(rows.len()).collect::<Vec<_>>().join("\n");
    let with = |more: usize| {
        let more = vec!["Beyond, 99, 9, nil, nil, 0, 0"; more];
        let all = [rows.as_slice(), &more].concat().join("\n");
        let rules = tot_kit::parse_rules(&format!("{before}@CIVILIZE\n{all}\n{after}"));
        format!("{:?}", ValueRules::from_rules(&rules).unwrap().advances)
    };
    assert!(rows.len() <= 100, "{}", rows.len());
    let full = 100 - rows.len();
    assert_eq!(with(full + 1), with(full));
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
    // The strategy pass at the loop's start gives orders of its own and wakes sleepers.
    w.begin_native_units(&rules, civ);
    for &i in &own {
        w.units[i].orders = NONE;
    }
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
            counted += run_weight(orders, false);
            runs += 1;
        }
        assert_eq!(runs, native, "orders {orders:x}");
    }

    // The first turn of the civ that a scenario with the option 0x8000 is about: aircraft go first.
    // These Rules have none, so one that is not in play takes to the air.
    let plane = (0..rules.unit_names().len() as u8)
        .rev()
        .find(|&t| t != fighter)
        .unwrap();
    let rules = airborne(plane);
    assert!(WorldState::native_kind(&rules, plane));
    let mut staged = w.clone();
    for &i in [own[0], own[3], own[4]].iter() {
        staged.units[i].type_id = plane;
        staged.units[i].moves_left = 1;
    }
    staged.turn = 1;
    staged.research_settings.flags |= 0x80;
    staged.ai_state.scenario_flags = Some(0x8000);
    let objectives = |civ: u8| {
        Some(tot_kit::ScenarioObjectives {
            protagonist_word: civ.into(),
            decisive_victory: 4,
            marginal_victory: 3,
            marginal_defeat: 2,
            decisive_defeat: 1,
        })
    };
    staged.scenario_objectives = objectives(civ);
    let order = |w: &WorldState| {
        let mut run = w.clone();
        let mut out = Vec::new();
        while let Some(slot) = run.next_native_unit(&rules, civ) {
            out.push(format!("dispatch:{slot}"));
            run.units[slot].moves_left = 0;
        }
        out
    };
    let mut special = inputs(&staged, vec![Effect::Spend]);
    special.types.insert(plane, (1, 0));
    let plain = staged.units_loop(&rules, &special).calls;
    special.special = true;
    let native = staged.units_loop(&rules, &special).calls;
    assert_ne!(native, plain);
    assert_eq!(order(&staged), native);
    let others: [&dyn Fn(&mut WorldState); 4] = [
        &|w| w.turn = 2,
        &|w| w.research_settings.flags &= !0x80,
        &|w| w.ai_state.scenario_flags = Some(0x7fff),
        &|w| w.scenario_objectives = objectives(civ % 7 + 1),
    ];
    for change in others {
        let mut other = staged.clone();
        change(&mut other);
        assert_eq!(order(&other), plain);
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
            .find(|&t| WorldState::native_kind(&rules, t) && rules.unit_role(t.into()) == Some(1))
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
        let placed: Vec<(u32, usize)> = (w.units.iter().filter(|u| u.id != 0))
            .filter_map(|u| Some((u.id, w.map.stored_index(u.x, u.y)?)))
            .collect();
        let mut results = Vec::new();
        loop {
            match w.run_unit_ai(&rules, None, civ) {
                OrderResult::UnitAiDone => break,
                r => results.push(r),
            }
        }
        // Only the end of a unit clears its tile's bit, as in the original's removal.
        let ended: Vec<_> = placed
            .iter()
            .filter(|(id, _)| !w.units.iter().any(|u| u.id == *id))
            .map(|&(_, tile)| tile)
            .collect();
        let same_bits = before
            .iter()
            .zip(&w.map.improvements)
            .enumerate()
            .all(|(i, (a, b))| a & 1 == b & 1 || b & 1 == 0 && ended.contains(&i));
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

/// The golden of the policy: seventy rounds of a small world with four fighting visits, byte for byte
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

/// `builtin-1` and `ai-v1` do not feel this policy: the fingerprints of the order log and of the world. They
/// were those of `main` before it (`1246dbf`) until new worlds got the original's site values and leaders
/// (goal row 3), and until civs started with the original's advances (row 22) and Philosophy and the Palace
/// followed its rules (rows 16 and 17): changes for every policy.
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
    ("builtin-1", 1, 0x160fd085e6b016d3, 0xdda7209d6cb851e8),
    ("builtin-1", 2, 0x015e60134561fa4d, 0xfaa8b4e2a659dd07),
    ("builtin-1", 3, 0xa1b006a0ac62de70, 0x79fa9d6c041d6633),
    ("ai-v1", 1, 0x253830276093d57a, 0x072f5ff547fdf7fe),
    ("ai-v1", 2, 0x33aba0daa54d77b1, 0x0e940c1748dd1834),
    ("ai-v1", 3, 0x87c99d1481f3bed7, 0x4617230737172da0),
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
    let civ = 2;
    let (mut w, rules) = stage(&[
        (GUARD, civ, 20, 10),
        (SETTLER, civ, 22, 10),
        (MISSILE, civ, 24, 10),
        (FALLBACK, civ, 26, 10),
    ]);
    w.begin_native_units(&rules, civ);
    let slots = [0, 1, 2, 3];
    for i in slots {
        w.units[i].orders = FORTIFYING;
    }
    let mut old = w.clone();
    old.native_ai = None;
    for w in [&mut w, &mut old] {
        w.turn_begun = 0;
        w.begin_civ_turn(&rules, civ);
    }
    assert_eq!(slots.map(|i| w.units[i].orders), [1, 1, 1, 2]);
    assert_eq!(slots.map(|i| old.units[i].orders), [2, 2, 2, 2]);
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

    // Only a scenario begins with this policy (`scenarios` has the rest). A saved game of none does not, with
    // or without a recorded recipe, nor does the staged code, which is reached through saved games only.
    let bytes = crate::tests_support::synthetic_peace_save(50);
    let start = |policy| HumanSession::scenario("peace.sav", &bytes, rules(), None, 1, policy, 7);
    let refused = "original-units-1 cannot play this scenario: it is a saved game without a scenario, which nobody \
                   has checked";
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
        // A note a pass has read stays, worth nothing, until the next one drops it.
        ai.tables[c].notes[47] = AiSlot {
            x: 3,
            y: 3,
            map: 0,
            kind: 7,
            value: 1,
        };
        ai.plans[c].pair[2] = 4;
        ai.plans[7 - c].pair[c] = 6;
        ai.plans[7 - c].stamps[c] = 12;
    };
    let read = |w: &WorldState| {
        let ai = w.native_ai.as_ref().unwrap();
        let (own, other) = (&ai.plans[c], &ai.plans[7 - c]);
        (
            ai.tables[c].notes[47].kind,
            own.pair[2],
            other.pair[c],
            other.stamps[c],
        )
    };
    // The next turn (the campaign stands at its start): kept.
    dirty(&mut w);
    w.begin_native_units(&rules, civ);
    assert_eq!(read(&w), (7, 4, 6, 12));
    // A turn missed: the slot was dead in between.
    dirty(&mut w);
    w.turn += 2;
    w.begin_native_units(&rules, civ);
    assert_eq!(read(&w), (-1, 0, 0, -1));
    // Another leader the very next turn.
    dirty(&mut w);
    w.turn += 1;
    w.ai_state.leader_ids[c] += 1;
    w.begin_native_units(&rules, civ);
    assert_eq!(read(&w), (-1, 0, 0, -1));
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

pub(super) fn city_at(w: &mut WorldState, (x, y): (u16, u16), owner: u8) {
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
fn native_flight_returns_a_fighter_to_its_city() {
    let (mut w, rules) = field_for(&[], "1,6,1,0,2,3");
    city_at(&mut w, (14, 10), 2);
    w.units[0].work = 1;

    assert!(matches!(
        w.apply_order(&rules, None, 2, Order::UnitAi),
        OrderResult::UnitAi { unit: 0, .. }
    ));
    let tally = w.native_ai.as_ref().unwrap().tally;
    assert!(tally.aircraft_decisions > 0, "{tally:?}");
    assert_eq!(tally.missing, 0, "{tally:?}");
    assert_eq!((w.units[0].x, w.units[0].y), (14, 10));
    assert_eq!(w.units[0].work, 0, "arrival refuels the fighter");
}

#[test]
fn native_flight_cruise_missile_attacks_a_defended_city() {
    let (mut w, mut rules) = field_for(&[(14, 10, 3)], "1,8,1,4096,1,0");
    rules.sections.get_mut("UNITS").unwrap().rows[20][5] = "18a".into();
    rules.sections.get_mut("UNITS").unwrap().rows[21][9] = "20".into();
    city_at(&mut w, (6, 10), 2);
    city_at(&mut w, (14, 10), 3);
    w.units[0].work = 0;
    w.diplomacy[2][3] = 0x2000;
    assert!(matches!(
        w.apply_order(&rules, None, 2, Order::UnitAi),
        OrderResult::UnitAi { unit: 0, .. }
    ));
    let tally = w.native_ai.as_ref().unwrap().tally;
    assert!(
        tally.aircraft_decisions > 0 && tally.attacks == 1,
        "{tally:?}"
    );
    assert_eq!(
        (tally.missing, tally.missile_decisions),
        (0, 0),
        "{tally:?}"
    );
    assert_eq!(w.units[0].id, 0, "the missile was spent in combat");
}

fn nuclear_flight(defended: bool) {
    let (mut w, mut rules) = field_for(&[(14, 10, 3), (10, 10, 2)], "1,8,1,4096,1,0");
    rules.sections.get_mut("UNITS").unwrap().rows[20][5] = "99a".into();
    city_at(&mut w, (10, 10), 2);
    city_at(&mut w, (14, 10), 3);
    w.cities[1].size = 16;
    if !defended {
        w.units[1].id = 0;
    }
    w.diplomacy[2][3] = 0x2100;
    let missile = 2;
    (w.units[0].type_id, w.units[0].moves_left) = (20, 0);
    (w.units[missile].type_id, w.units[missile].moves_left) = (20, 24);
    w.begin_native_units(&rules, 2);
    let ai = w.native_ai.as_mut().unwrap();
    ai.tables[2].types[20] = 2;
    ai.tables[2].attack_defence = 4;
    ai.tables[3].attack_defence = 32;

    // Launched, it stands beside its goal, and who had noticed it at home counts no more (`0x52a4d1`).
    let mut launched = w.clone();
    launched.set_noticed(missile, 1 << 3);
    launched.run_native_ai(&rules, None, 2, missile, &Bytes::of(&rules));
    assert_ne!(tile_of(&launched, missile), tile_of(&w, missile));
    assert_eq!(launched.noticed_by(&rules, missile), 0);

    assert!(matches!(
        w.apply_order(&rules, None, 2, Order::UnitAi),
        OrderResult::UnitAi { unit: 2, .. }
    ));
    let tally = w.native_ai.as_ref().unwrap().tally;
    assert_eq!(
        (
            tally.aircraft_decisions,
            tally.missile_decisions,
            tally.missile_launches
        ),
        (1, 1, 1),
        "{tally:?}"
    );
    assert_eq!(tally.missing, 0, "{tally:?}");
    assert_eq!(
        w.units[missile].id, 0,
        "the missile was spent in the strike"
    );
    assert!(
        w.cities[1].size < 16,
        "the ordinary strike reached the city"
    );
}

#[test]
fn native_flight_launches_a_nuclear_missile() {
    nuclear_flight(true);
    nuclear_flight(false);
}

#[test]
fn native_ship_crosses_with_passengers() {
    let (mut w, rules) = field_for(&[(10, 10, 2), (10, 10, 2)], "0,3,1,0,0,5");
    for (tile, terrain) in w.map.terrain.iter_mut().enumerate() {
        let y = tile / w.map.stored_w;
        let x = 2 * (tile % w.map.stored_w) + (y & 1);
        let (kind, region) = match x {
            0..=10 => (2, 1),
            11..=17 => (crate::movement::OCEAN_TERRAIN, 3),
            _ => (2, 2),
        };
        *terrain = kind;
        w.map.landmass[tile] = region;
    }
    w.map.landmass_values = vec![100; 256];
    city_at(&mut w, (10, 10), 2);
    city_at(&mut w, (18, 10), 2);
    for city in &mut w.cities {
        city.flags |= 0x80;
    }
    // Continue an established ferry crossing. The stack pass wakes the
    // Settler before the transport's next sailing step names it again.
    let ship = 2;
    (w.units[ship].type_id, w.units[ship].moves_left) = (22, 9);
    w.units[ship].x = 14;
    w.units[ship].orders = crate::goto::GOTO;
    w.units[ship].goto = Some((18, 10));
    (w.units[0].x, w.units[0].moves_left) = (14, 0);
    (w.units[0].orders, w.units[0].carrier) = (SENTRY, Some(ship as u16));
    w.units[1].moves_left = 0;
    w.units[1].orders = crate::unit_orders::FORTIFIED;
    w.begin_native_units(&rules, 2);
    w.memory_mut(ship).mission = 0x41;
    assert_eq!(
        w.apply_order(&rules, None, 2, Order::UnitAi),
        OrderResult::UnitAi {
            unit: ship,
            fought: false
        },
    );
    let tallied = w.native_ai.as_ref().unwrap().tally;
    assert_eq!(tallied.missing, 0, "{tallied:?}");
    assert!(
        tallied.ship_decisions > 0 && tallied.loaded_water_steps > 0,
        "{tallied:?} ship {:?} and passenger {:?}",
        w.units[ship],
        w.units[0]
    );
    assert_eq!(
        (w.units[ship].x, w.units[ship].y),
        (w.units[0].x, w.units[0].y)
    );
    assert_eq!(w.units[0].carrier, Some(ship as u16));
    assert_eq!((w.units[1].x, w.units[1].y), (10, 10));
}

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
            // A won attack leaves as a step does (`0x54e40a`): the orders stay, the direction is written.
            assert_eq!((u.orders, memory.wait, memory.flags), (0x1c, 0, 0));
            assert_eq!(memory.step, EAST);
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
    w.map.terrain.fill(10);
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
    // unit that has just come from there gives up instead (in a stack of three, which the step's own
    // rule against turning back lets go).
    for (last, spent, tile, left) in [
        (0xff, 1, (12, 10), 2),
        (5, 0, (12, 10), 3),
        (5, 1, (10, 10), 0),
    ] {
        let (mut w, rules) = field(&[(10, 10, 2); 2], 2);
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

thread_local! {
    /// Leaves out the locals the driver supplies, so that a run reads one nothing has written.
    pub(super) static STALE_LEFT_OUT: Cell<bool> = const { Cell::new(false) };
}

// The types of the staged worlds, over rows of the fixture's Rules.
pub(super) const PARTISANS: u8 = 9;
/// Two moves, attack 4, defence 1.
pub(super) const RIDER: u8 = 10;
/// One move, attack 1, defence 2, role 1.
pub(super) const GUARD: u8 = 11;
pub(super) const DROPPER: u8 = 12;
/// A rider that advance 3 makes obsolete.
pub(super) const VETERAN_RIDER: u8 = 13;
pub(super) const SETTLER: u8 = 14;
/// One move, attack 4.
const FOOT: u8 = 15;
/// Defence 9, role 1.
pub(super) const WALL: u8 = 16;
pub(super) const MISSILE: u8 = 17;
/// A custom land-domain type with an air role.
const FALLBACK: u8 = 18;

pub(super) fn stage_rules() -> Rules {
    let mut rules = rules();
    let none = "000000000000000";
    let rows = [
        (PARTISANS, "nil", 0, 1, "4a", "4d", 0, none),
        (RIDER, "nil", 0, 2, "4a", "1d", 0, none),
        (GUARD, "nil", 0, 1, "1a", "2d", 1, none),
        (DROPPER, "nil", 0, 1, "6a", "4d", 0, "000000100000000"),
        (VETERAN_RIDER, "T03", 0, 2, "4a", "1d", 0, none),
        (SETTLER, "nil", 0, 1, "0a", "1d", 5, none),
        (FOOT, "nil", 0, 1, "4a", "1d", 0, none),
        (WALL, "nil", 0, 1, "1a", "9d", 1, none),
        (MISSILE, "nil", 0, 1, "99a", "1d", 0, none),
        (FALLBACK, "nil", 0, 1, "2a", "1d", 3, none),
    ];
    let units = rules.sections.get_mut("UNITS").unwrap();
    for (id, until, domain, moves, attack, defense, role, flags) in rows {
        units.rows[usize::from(id)] = [
            format!("Kind {id}"),
            until.into(),
            domain.to_string(),
            format!("{moves}."),
            "0".into(),
            attack.into(),
            defense.into(),
            "2h".into(),
            "1f".into(),
            "4".into(),
            "0".into(),
            role.to_string(),
            "nil".into(),
            flags.into(),
        ]
        .to_vec();
    }
    // Hills cost two and defend at two; mountains at three.
    let ground = rules.sections.get_mut("TERRAIN").unwrap();
    (ground.rows[4][1], ground.rows[4][2]) = ("2".into(), "4".into());
    rules
}

/// Bare grassland, one landmass, everybody at war (word `0x2001`), and `units` as
/// `(type, owner, x, y)`. Civ 2 is run; nobody is a person.
pub(super) fn stage(units: &[(u8, u8, u16, u16)]) -> (WorldState, Rules) {
    let rules = stage_rules();
    let mut w = crate::newgame::generate(config(1), &rules).unwrap();
    w.map.terrain.fill(2);
    w.map.landmass.fill(1);
    w.map.owner.fill(0x0f);
    for bytes in [
        &mut w.map.fertility,
        &mut w.map.site_bits,
        &mut w.map.improvements,
    ] {
        bytes.fill(0);
    }
    w.map.visible.fill(0xff);
    for ways in [&mut w.map.river, &mut w.map.road, &mut w.map.rail] {
        ways.fill(false);
    }
    w.map.huts_enabled = false;
    w.diplomacy = [[0x2001; 8]; 8];
    w.techs = [[0; 32]; 8];
    (w.human_mask, w.turn_begun, w.turn) = (0, 0xff, 21);
    w.ai_state.reputation = [0; 8];
    let blank = w.units[0].clone();
    w.units.clear();
    for (i, &(type_id, owner, x, y)) in units.iter().enumerate() {
        let tile = w.map.stored_index(x, y).unwrap();
        w.map.owner[tile] = owner;
        let stack_pos = w.units.iter().filter(|u| (u.x, u.y) == (x, y)).count() as u16;
        w.units.push(crate::Unit {
            type_id,
            owner,
            x,
            y,
            stack_pos,
            id: 100 + i as u32,
            orders: NONE,
            goto: None,
            carrier: None,
            home: crate::NO_HOME,
            damage: 0,
            ..blank.clone()
        });
    }
    w.next_unit_id = 500;
    w.start_turn(&rules);
    (w, rules)
}

pub(super) fn improve(w: &mut WorldState, (x, y): (u16, u16), bits: u8) {
    let tile = w.map.stored_index(x, y).unwrap();
    w.map.improvements[tile] |= bits;
    w.map.road[tile] = w.map.improvements[tile] & 0x10 != 0;
}

/// Civ 2's units take their turn.
pub(super) fn turn(w: &mut WorldState, rules: &Rules) -> Tally {
    while let OrderResult::UnitAi { .. } = w.run_unit_ai(rules, None, 2) {}
    w.native_ai.as_ref().unwrap().tally
}

fn tile_of(w: &WorldState, unit: usize) -> (u16, u16) {
    (w.units[unit].x, w.units[unit].y)
}

fn block<'a>(w: &'a mut WorldState, rules: &Rules) -> &'a mut NativeAi {
    w.begin_native_units(rules, 2);
    w.native_ai.as_mut().unwrap()
}

#[test]
fn damage_sends_a_unit_to_rest_or_home() {
    // Hit points 20. In the open with nobody near: it heals where it stands (parts D, `51b297`).
    let (mut w, rules) = stage(&[(RIDER, 2, 10, 10)]);
    city_at(&mut w, (30, 10), 2);
    w.units[0].damage = 15;
    turn(&mut w, &rules);
    assert_eq!((tile_of(&w, 0), w.units[0].orders), ((10, 10), FORTIFYING));
    assert_eq!(w.memory_of(0).mission, 100);

    // Beside its own city: into it (part B, mission 100).
    let (mut w, rules) = stage(&[(RIDER, 2, 28, 10)]);
    city_at(&mut w, (30, 10), 2);
    w.units[0].damage = 3;
    block(&mut w, &rules);
    let bytes = Bytes::of(&rules);
    w.run_native_ai(&rules, None, 2, 0, &bytes);
    let u = &w.units[0];
    assert_eq!((u.orders, u.goto), (crate::goto::GOTO, Some((30, 10))));
    assert_eq!(w.memory_of(0).mission, 100);

    // Beside a rival, badly hurt: on defensible ground it stays, on open ground it goes home
    // (part E, `51b288` and `51b27e`). Hills cost two moves and defend at four halves.
    for (terrain, orders) in [(4, FORTIFYING), (2, crate::goto::GOTO)] {
        let (mut w, rules) = stage(&[(GUARD, 2, 24, 10), (WALL, 3, 22, 10)]);
        city_at(&mut w, (30, 10), 2);
        let here = w.map.stored_index(24, 10).unwrap();
        w.map.terrain[here] = terrain;
        w.units[0].damage = 15;
        block(&mut w, &rules);
        w.run_native_ai(&rules, None, 2, 0, &bytes);
        let u = &w.units[0];
        assert_eq!(
            (u.orders, w.memory_of(0).mission),
            (orders, 0x44),
            "{terrain}"
        );
        assert_eq!(u.goto == Some((30, 10)), terrain == 2);
    }
}

/// `0x54ed2a..0x54ee4b`, with nobody near: a strong attacker's go-to stops a square off its goal when the
/// step would use up the turn. The staged visits of kinds 5 and 6 have the original's.
#[test]
fn a_strong_attacker_waits_a_square_off_its_goal() {
    let rider = visits_staged::RIDER;
    let mut rules = visits_staged::staged_rules();
    let mut refused = |defence: &str, goal: (u16, u16), left: u32| {
        rules.sections.get_mut("UNITS").unwrap().rows[usize::from(rider)][6] = defence.into();
        let (mut w, _) = stage(&[(rider, 2, 10, 10)]);
        (w.units[0].orders, w.units[0].goto) = (crate::goto::GOTO, Some(goal));
        w.units[0].moves_left = left;
        let refused = w.computer_refuses(&rules, 0, EAST, (12, 10));
        assert!(!refused || w.units[0].moves_left == left - 3);
        refused
    };
    // Four attack: more than twice a defence of 1, and just twice one of 2.
    assert!(refused("1d", (14, 10), 3));
    assert!(!refused("2d", (14, 10), 3));
    // Farther to go, and a turn not yet begun.
    assert!(!refused("1d", (20, 10), 3));
    assert!(!refused("1d", (14, 10), 6));
}

/// A type with an attack of 99 or more is a missile (`0x50fe30`), whatever its role.
#[test]
fn a_missile_on_the_ground_is_the_unit_ais_too() {
    let row = "Unit 3, nil, 0, 1., 0, 1a, 2d, 1h, 1f, 2, 0, 0, no, 000000000000000";
    assert!(rules_text().contains(row));
    for (attack, admitted) in [(98, false), (99, true)] {
        let missile =
            format!("Unit 3, nil, 0, 1., 0, {attack}a, 0d, 1h, 1f, 2, 0, 3, no, 001000000000000");
        let rules = tot_kit::parse_rules(&rules_text().replace(row, &missile));
        assert_eq!(WorldState::native_kind(&rules, 3), admitted, "{attack}");
    }
}

/// A land type of a ship's or an aeroplane's role, like the generals of the Roman Civil Wars, is the original's to order
/// in a new game; in an older one `builtin-1` orders it. A type that carries others stays `builtin-1`'s.
#[test]
fn a_land_type_of_any_role_is_the_unit_ais_in_a_new_game() {
    let row = "Unit 3, nil, 0, 1., 0, 1a, 2d, 1h, 1f, 2, 0, 0, no, 000000000000000";
    for (hold, role, old, new) in [
        (0, 0, true, true),
        (0, 2, false, true),
        (0, 3, false, true),
        (0, 4, false, true),
        (0, 8, false, false),
        (1, 3, false, false),
        (1, 0, false, false),
    ] {
        let general = format!(
            "Unit 3, nil, 0, 1., 0, 1a, 2d, 1h, 1f, 2, {hold}, {role}, no, 000000000000000"
        );
        let rules = tot_kit::parse_rules(&rules_text().replace(row, &general));
        let case = format!("hold {hold} role {role}");
        let mut w = crate::boot(&crate::tests_support::synthetic_save(), 1);
        let mut player = OriginalUnits::counting(&rules, 1, 2).unwrap();
        for (corrections, native) in [(0, old), (EVERY_LAND_ROLE, new)] {
            w.corrections = corrections;
            player.corrected(&rules, corrections);
            assert_eq!(w.orders_kind(&rules, 3), native, "{case}");
            assert_eq!(player.native[3], native, "{case}");
        }
    }
}

/// A land type that carries others is the original's to order in a new game that has this correction, and asked for where
/// the rules have one.
#[test]
fn a_land_carrier_is_the_unit_ais_in_a_new_game() {
    let row = "Unit 3, nil, 0, 1., 0, 1a, 2d, 1h, 1f, 2, 0, 0, no, 000000000000000";
    for (domain, hold, role, carrier) in [
        (0, 1, 0, true),
        (0, 8, 3, true),
        (0, 1, 8, false),
        (0, 0, 0, false),
        (2, 4, 4, false),
    ] {
        let unit = format!(
            "Unit 3, nil, {domain}, 1., 0, 1a, 2d, 1h, 1f, 2, {hold}, {role}, no, 000000000000000"
        );
        let rules = tot_kit::parse_rules(&rules_text().replace(row, &unit));
        let case = format!("domain {domain} hold {hold} role {role}");
        let others = tot_kit::parse_rules(&rules_text());
        assert!(!has_land_carriers(&others), "{case}");
        assert_eq!(has_land_carriers(&rules), carrier, "{case}");
        let native = WorldState::native_kind(&rules, 3);
        assert_eq!(admits(&rules, 0, 3), native, "{case}");
        assert_eq!(
            admits(&rules, LAND_CARRIERS, 3),
            native || carrier,
            "{case}"
        );
    }
}

/// A ship of a role that the original knows from land units and aeroplanes is its unit AI's in a new game that has this
/// correction, and asked for where the rules have one.
#[test]
fn a_ship_of_any_role_is_the_unit_ais_in_a_new_game() {
    let row = "Unit 3, nil, 0, 1., 0, 1a, 2d, 1h, 1f, 2, 0, 0, no, 000000000000000";
    for (domain, role, odd) in [
        (2, 0, true),
        (2, 1, true),
        (2, 2, false),
        (2, 3, true),
        (2, 4, false),
        (2, 5, true),
        (2, 6, true),
        (2, 7, true),
        (2, 8, false),
        (0, 0, false),
    ] {
        let unit = format!(
            "Unit 3, nil, {domain}, 1., 0, 1a, 2d, 1h, 1f, 2, 0, {role}, no, 000000000000000"
        );
        let rules = tot_kit::parse_rules(&rules_text().replace(row, &unit));
        let case = format!("domain {domain} role {role}");
        assert_eq!(has_odd_ships(&rules), odd, "{case}");
        let native = WorldState::native_kind(&rules, 3);
        assert!(!(native && odd), "{case}");
        assert_eq!(admits(&rules, 0, 3), native, "{case}");
        assert_eq!(
            admits(&rules, SHIPS_AS_ORIGINAL, 3),
            native || odd,
            "{case}"
        );
    }
    assert!(!has_odd_ships(&tot_kit::parse_rules(&rules_text())));
}

/// The player that a plan wraps around the ported AI's hands the corrections on.
#[test]
fn a_plans_layer_hands_the_corrections_on() {
    struct Told(std::rc::Rc<Cell<u64>>);
    impl Player for Told {
        fn act(&mut self, _: &Observation) -> Order {
            Order::EndTurn
        }
        fn corrected(&mut self, _: &Rules, corrections: u64) {
            self.0.set(corrections);
        }
        fn fresh(&self) -> Box<dyn Player> {
            Box::new(Told(self.0.clone()))
        }
    }
    let told = std::rc::Rc::new(Cell::new(0));
    let mut layer = crate::character::layer::Layer::new(Vec::new(), Box::new(Told(told.clone())));
    layer.corrected(&rules(), EVERY_LAND_ROLE);
    assert_eq!(told.get(), EVERY_LAND_ROLE);
}

/// A type destroyed after attacking is spent by the attack it wins, on land as in the air (`0x5451f3`): the
/// Assassin of the Fall of Rome. A game without the original's AI keeps it, as it always has.
#[test]
fn a_winner_that_is_destroyed_after_attacking_is_gone() {
    let mut rules = visits_staged::staged_rules();
    for (flags, original, stays) in [
        ("001000000000000", true, false),
        ("001000000000000", false, true),
        ("000000000000000", true, true),
    ] {
        let row = &mut rules.sections.get_mut("UNITS").unwrap().rows[usize::from(RIDER)];
        (row[5], row[13]) = ("90a".into(), flags.into());
        let (mut w, _) = stage(&[(RIDER, 2, 10, 10), (RIDER, 3, 12, 10)]);
        for (a, b) in [(2, 3), (3, 2)] {
            w.diplomacy[a][b] = 0x2001;
        }
        if original {
            block(&mut w, &rules);
            w.native_ai.as_mut().unwrap().civs = 1 << 2;
        }
        let to = (12, 10);
        let result = w.apply_order(&rules, None, 2, Order::Move { unit: 0, to });
        assert!(matches!(result, OrderResult::Attacked { .. }), "{result:?}");
        assert_eq!(
            (w.units[0].id != 0, w.units[1].id),
            (stays, 0),
            "{flags} {original}"
        );
    }
}

#[test]
fn a_moved_unit_on_a_journey_is_not_asked_again() {
    let far = 0x200;
    for (spent, flags) in [(0, 0), (1, far | 0x8)] {
        let (mut w, rules) = stage(&[(RIDER, 2, 10, 10)]);
        city_at(&mut w, (38, 10), 2);
        block(&mut w, &rules);
        // The prologue clears both marks: it is far from its city, and it does not rest.
        w.memory_mut(0).flags = far | 0x8;
        (w.units[0].orders, w.units[0].goto) = (crate::goto::GOTO, Some((20, 10)));
        w.units[0].moves_left -= spent;
        let bytes = Bytes::of(&rules);
        w.dispatch_unit(&rules, None, 2, 0, &bytes);
        assert_eq!(
            (w.memory_of(0).flags, tile_of(&w, 0)),
            (flags, (12, 10)),
            "{spent}"
        );
    }
}

#[test]
fn a_garrison_holds_its_city_and_asks_for_more() {
    let kinds = |w: &WorldState| -> Vec<(i16, i16, i8, i8)> {
        let notes = &w.native_ai.as_ref().unwrap().tables[2].notes;
        // The strategy pass leaves its own worth nothing.
        let held = notes.iter().filter(|n| n.kind >= 0 && n.value > 0);
        held.map(|n| (n.x, n.y, n.kind, n.value)).collect()
    };
    // Alone: a note of value 5 for the city (`0x5123f8`), and it stays.
    let (mut w, rules) = stage(&[(RIDER, 2, 20, 10)]);
    city_at(&mut w, (20, 10), 2);
    turn(&mut w, &rules);
    assert_eq!((tile_of(&w, 0), w.units[0].orders), ((20, 10), FORTIFYING));
    assert_eq!(kinds(&w), [(20, 10, 1, 5)]);

    // In a city marked `0x200` (the strategy pass takes the mark away without `0x400`), whose landmass's policy is not the unit's role, it is not told to
    // fortify (part F, `-0x12c`).
    for (policy, orders) in [(5, NONE), (0, FORTIFYING)] {
        let (mut w, rules) = stage(&[(RIDER, 2, 20, 10)]);
        city_at(&mut w, (20, 10), 2);
        w.cities[0].flags |= 0x600;
        block(&mut w, &rules).tables[2].policy = [policy; 256];
        turn(&mut w, &rules);
        assert_eq!(
            (tile_of(&w, 0), w.units[0].orders),
            ((20, 10), orders),
            "{policy}"
        );
    }

    // A capital of eight cities wants three defenders, one of a single city wants one (`0x5120d8`).
    for (cities, notes) in [(1, vec![]), (8, vec![(20, 10, 1, 3)])] {
        let (mut w, rules) = stage(&[(GUARD, 2, 20, 10), (GUARD, 2, 20, 10)]);
        for i in 0..cities {
            city_at(&mut w, (20 + 2 * (i % 4) * 2, 10 + 8 * (i / 4)), 2);
            w.cities[usize::from(i)].size = 1;
        }
        w.cities[0].buildings[0] |= 2;
        turn(&mut w, &rules);
        assert_eq!(kinds(&w), notes, "{cities} cities");
    }
}

#[test]
fn a_fortress_on_foreign_land_is_held() {
    // Site bits are the tile's claim: civ 3's. A rider anyone knows how to replace stays there alone
    // (`0x511fd3`, "wakes"), another goes on.
    for (kind, stays) in [(VETERAN_RIDER, true), (RIDER, false)] {
        let (mut w, rules) = stage(&[(kind, 2, 20, 10)]);
        city_at(&mut w, (34, 10), 2);
        let here = w.map.stored_index(20, 10).unwrap();
        (w.map.improvements[here], w.map.site_bits[here]) = (0x40, 3);
        w.techs[5][0] |= 1 << 3;
        turn(&mut w, &rules);
        assert_eq!(tile_of(&w, 0) == (20, 10), stays, "{kind}");
    }
    // A guard takes post in it and clears the plan notes that asked for one (`0x518588`). Its city is held, so
    // the strategy pass asks for nobody there.
    let (mut w, rules) = stage(&[(GUARD, 2, 20, 10), (WALL, 2, 34, 10)]);
    city_at(&mut w, (34, 10), 2);
    improve(&mut w, (20, 10), 0x40);
    let asked = AiSlot {
        x: 21,
        y: 11,
        map: 0,
        kind: 1,
        value: 2,
    };
    block(&mut w, &rules).plans[2].notes[0] = asked;
    turn(&mut w, &rules);
    assert_eq!((tile_of(&w, 0), w.memory_of(0).mission), ((20, 10), 0x46));
    let ai = w.native_ai.as_ref().unwrap();
    assert!(ai.plans[2].notes.iter().all(|n| n.kind != 1));
}

#[test]
fn a_guard_marks_a_site_for_a_fortress() {
    // On a road two tiles from its own nearest city, of a civ that knows advance `0x12`
    // (`0x5161da`): a plan note of kind `0x15`.
    let (mut w, rules) = stage(&[(GUARD, 2, 20, 10)]);
    city_at(&mut w, (24, 10), 2);
    improve(&mut w, (20, 10), 0x10);
    w.techs[2][0x12 / 8] |= 1 << (0x12 % 8);
    turn(&mut w, &rules);
    let plans = &w.native_ai.as_ref().unwrap().plans[2].notes;
    let held: Vec<_> = plans.iter().filter(|n| n.kind >= 0).collect();
    assert!(
        held.iter()
            .any(|n| (n.x, n.y, n.kind, n.value) == (20, 10, 0x15, 2)),
        "{held:?}"
    );
}

#[test]
fn a_unit_pillages_beside_a_persons_city() {
    // With a road beside the irrigation a person is asked which; the AI is not.
    for (human, pillaged, road) in [(1 << 3, 1, 0), (1 << 3, 1, 0x10), (0, 0, 0)] {
        let (mut w, rules) = stage(&[(FOOT, 2, 20, 10), (WALL, 3, 26, 10)]);
        city_at(&mut w, (26, 10), 3);
        improve(&mut w, (20, 10), 0x04 | road);
        w.human_mask = human;
        let t = turn(&mut w, &rules);
        let here = w.map.stored_index(20, 10).unwrap();
        assert_eq!(
            (t.pillages, w.map.improvements[here] & 4),
            (pillaged, 4 - 4 * pillaged as u8)
        );
        if pillaged == 1 {
            assert_eq!((w.units[0].moves_left, w.units[0].orders), (0, FORTIFYING));
        }
        let note = AiSlot {
            x: 20,
            y: 10,
            map: 0,
            kind: 0,
            value: 4,
        };
        let ai = w.native_ai.as_ref().unwrap();
        assert_eq!(ai.tables[2].notes.contains(&note), pillaged == 1);
        assert!(!ai.tables[3].notes.contains(&note));
    }
}

/// On a tile with a road and a mine the mine goes first, the road only the next time, when nothing but it is left
/// (`0x4a3762..0x4a386d`): the AI's unit and the barbarians' alike. Neither spoils a bare road (`& 0x4c`).
#[test]
fn a_mine_goes_before_the_road() {
    const ROAD: u8 = 0x10;
    const MINE: u8 = 0x08;
    let left = |w: &WorldState| w.map.improvements[w.map.stored_index(20, 10).unwrap()] & 0x7c;
    let (mut w, rules) = stage(&[(FOOT, 2, 20, 10), (WALL, 3, 26, 10)]);
    city_at(&mut w, (26, 10), 3);
    improve(&mut w, (20, 10), ROAD | MINE);
    w.human_mask = 1 << 3;
    assert_eq!((turn(&mut w, &rules).pillages, left(&w)), (1, ROAD));

    for (corrections, kept) in [(crate::air::PILLAGERS, ROAD), (0, ROAD | MINE)] {
        let (mut w, rules) = stage(&[(FOOT, 0, 20, 10), (WALL, 3, 26, 10)]);
        city_at(&mut w, (26, 10), 3);
        improve(&mut w, (20, 10), ROAD | MINE);
        w.human_mask = 1 << 3;
        (w.native_ai, w.corrections) = (None, corrections);
        w.visit_barbarian(&rules, None, 0);
        assert_eq!(left(&w), kept, "corrections {corrections}");
        assert_eq!((w.units[0].x, w.units[0].y), (20, 10));
    }
}

#[test]
fn native_e6_manual_pillage_writes_to_the_pillagers_ai_table() {
    let (mut w, rules) = stage(&[(FOOT, 2, 20, 10)]);
    city_at(&mut w, (26, 10), 3);
    improve(&mut w, (20, 10), 0x04);
    block(&mut w, &rules);

    let result = w.apply_order(
        &rules,
        None,
        2,
        Order::Pillage {
            unit: 0,
            choice: 4,
            sure: true,
        },
    );
    assert_eq!(result, OrderResult::Pillaged);

    let ai = w.native_ai.as_ref().unwrap();
    let note = AiSlot {
        x: 20,
        y: 10,
        map: 0,
        kind: 0,
        value: 4,
    };
    assert!(ai.tables[2].notes.contains(&note));
    assert!(!ai.tables[3].notes.contains(&note));
}

#[test]
fn native_e6_city_phase_puts_pollution_in_the_ai_table() {
    let (mut w, rules) = stage(&[(GUARD, 2, 22, 10)]);
    city_at(&mut w, (22, 10), 2);
    let city = w.cities.len() - 1;
    block(&mut w, &rules);
    let before = w.native_ai.as_ref().unwrap().plans[2].notes;
    improve(&mut w, (24, 10), 0x80);

    w.run_city_phase(&rules, city, &mut Default::default())
        .unwrap();

    let ai = w.native_ai.as_ref().unwrap();
    let note = AiSlot {
        x: 24,
        y: 10,
        map: 0,
        kind: 0x15,
        value: 6,
    };
    assert!(ai.tables[2].notes.contains(&note));
    assert!(!ai.tables[3].notes.contains(&note));
    assert_eq!(ai.plans[2].notes, before);
    assert_ne!(w.cities[city].flags & 0x80000, 0);
}

#[test]
fn native_e6_city_phase_requests_land_work_between_cities() {
    let (mut w, rules) = stage(&[(GUARD, 2, 22, 10)]);
    city_at(&mut w, (22, 10), 2);
    let city = w.cities.len() - 1;
    city_at(&mut w, (34, 10), 2);
    for (&dx, &dy) in crate::yields::RADIUS_DX
        .iter()
        .zip(&crate::yields::RADIUS_DY)
    {
        let tile = w.offset_tile(22, 10, dx, dy).unwrap();
        improve(&mut w, tile, 0x10);
    }
    block(&mut w, &rules);
    assert_eq!(w.ai_state.city_landmasses[2][1], 2);
    let site = w.production_land_work_site(&rules, city).unwrap();
    let before = w.native_ai.as_ref().unwrap().plans[2].notes;

    w.run_city_phase(&rules, city, &mut Default::default())
        .unwrap();

    let ai = w.native_ai.as_ref().unwrap();
    let note = AiSlot {
        x: site.x as i16,
        y: site.y as i16,
        map: 0,
        kind: 0x15,
        value: 2,
    };
    assert!(ai.tables[2].notes.contains(&note));
    assert_eq!(ai.plans[2].notes, before);
    assert_ne!(w.cities[city].flags & 0x80000, 0);
}

#[test]
fn native_e6_movement_and_creation_write_activity_notes() {
    for create in [false, true] {
        let (mut w, rules) = stage(&[(FOOT, 2, 18, 10), (GUARD, 3, 22, 10)]);
        block(&mut w, &rules);
        w.begin_native_units(&rules, 3);
        w.units[1].orders = NONE;
        let empty = AiSlot {
            x: 0,
            y: 0,
            map: 0,
            kind: -1,
            value: 0,
        };
        let ai = w.native_ai.as_mut().unwrap();
        ai.tables[2].notes.fill(empty);
        ai.tables[3].notes.fill(empty);
        if create {
            w.spawn_unit(&rules, usize::from(FOOT), 2, 20, 10).unwrap();
        } else {
            assert!(w.step_unit(&rules, 0, 20, 10).moved);
        }
        let ai = w.native_ai.as_ref().unwrap();
        let threat = AiSlot {
            x: 22,
            y: 10,
            map: 0,
            kind: 0,
            value: 3,
        };
        let warning = AiSlot {
            kind: 1,
            value: 2,
            ..threat
        };
        assert!(ai.tables[2].notes.contains(&threat));
        assert!(ai.tables[3].notes.contains(&warning));
    }
}

#[test]
fn native_e6_capture_clears_plans_only_when_the_city_survives() {
    for size in [1, 4] {
        let (mut w, rules) = stage(&[(FOOT, 2, 20, 10)]);
        w.human_mask = 1 << 3;
        city_at(&mut w, (22, 10), 3);
        let city = w.cities.len() - 1;
        w.cities[city].size = size;
        w.cities[city].original_owner = 3;
        let ai = block(&mut w, &rules);
        let near = AiSlot {
            x: 24,
            y: 10,
            map: 0,
            kind: 5,
            value: 3,
        };
        let far = AiSlot { x: 36, ..near };
        let other_kind = AiSlot { kind: 3, ..near };
        ai.plans[2].notes[..3].copy_from_slice(&[near, far, other_kind]);
        ai.plans[3].notes[0] = near;
        ai.tables[2].notes[0] = near;

        let result = w.occupy_city(&rules, None, 0, city).unwrap();

        let ai = w.native_ai.as_ref().unwrap();
        assert_eq!(result.razed, size == 1);
        assert_eq!(ai.plans[2].notes.contains(&near), size == 1);
        assert!(ai.plans[2].notes.contains(&far));
        assert!(ai.plans[2].notes.contains(&other_kind));
        assert!(ai.plans[3].notes.contains(&near));
        assert!(ai.tables[2].notes.contains(&near));
    }
}

#[test]
fn native_e6_battle_writes_the_defenders_submarine_plan() {
    for (submarine, human) in [(true, false), (true, true), (false, false)] {
        let (mut w, mut rules) = stage(&[(FOOT, 3, 20, 10), (GUARD, 2, 22, 10)]);
        if submarine {
            rules.sections.get_mut("UNITS").unwrap().rows[usize::from(FOOT)][13] =
                "000000000001000".into();
        }
        let ai = block(&mut w, &rules);
        let near = AiSlot {
            x: 24,
            y: 10,
            map: 0,
            kind: 0x12,
            value: 4,
        };
        let far = AiSlot { x: 36, ..near };
        let note = AiSlot {
            x: 22,
            value: 2,
            ..near
        };
        ai.plans[2].notes[..2].copy_from_slice(&[near, far]);
        ai.plans[3].notes[0] = near;
        ai.tables[2].notes[0] = near;
        if human {
            w.human_mask = 1 << 2;
        }

        w.attack(&rules, 0, 22, 10).unwrap();

        let ai = w.native_ai.as_ref().unwrap();
        let wrote_note = submarine && !human;
        assert_eq!(ai.plans[2].notes.contains(&note), wrote_note);
        assert_eq!(ai.plans[2].notes.contains(&near), !wrote_note);
        assert!(ai.plans[2].notes.contains(&far));
        assert!(ai.plans[3].notes.contains(&near));
        assert!(ai.tables[2].notes.contains(&near));
    }
}

#[test]
fn partisans_hunt_and_take_to_the_roads() {
    // A settler two tiles off that their civ has noticed: they go for it (`0x515d07`, mission `0x50`).
    let (mut w, rules) = stage(&[(PARTISANS, 2, 20, 10), (SETTLER, 3, 24, 10)]);
    city_at(&mut w, (23, 13), 2);
    block(&mut w, &rules);
    w.set_noticed(1, w.watchers(&rules, 1));
    let bytes = Bytes::of(&rules);
    w.run_native_ai(&rules, None, 2, 0, &bytes);
    assert_eq!(
        (w.units[0].goto, w.units[0].orders),
        (Some((24, 10)), crate::goto::GOTO)
    );
    assert_eq!(w.memory_of(0).mission, 0x50);
    // The hunt comes before a road beside them that leads to a person's city.
    let (mut w, rules) = stage(&[(PARTISANS, 2, 20, 10), (SETTLER, 3, 24, 10)]);
    city_at(&mut w, (23, 13), 2);
    city_at(&mut w, (18, 12), 3);
    w.human_mask = 1 << 3;
    improve(&mut w, (19, 11), 0x10);
    block(&mut w, &rules);
    w.set_noticed(1, w.watchers(&rules, 1));
    w.run_native_ai(&rules, None, 2, 0, &bytes);
    assert_eq!(
        (w.units[0].goto, w.memory_of(0).mission),
        (Some((24, 10)), 0x50)
    );
    // A road beside them, no farther from a person's city: onto it (`0x515f49`, mission `0x70`).
    let (mut w, rules) = stage(&[(PARTISANS, 2, 20, 10), (WALL, 3, 34, 10)]);
    city_at(&mut w, (34, 10), 3);
    w.human_mask = 1 << 3;
    improve(&mut w, (21, 11), 0x10);
    turn(&mut w, &rules);
    assert_eq!((tile_of(&w, 0), w.memory_of(0).mission), ((21, 11), 0x70));
}

#[test]
fn paratroopers_drop_wait_or_go_home() {
    // An empty city of an enemy in range (`0x5115e7`): the drop takes it.
    let (mut w, rules) = stage(&[(DROPPER, 2, 20, 10), (GUARD, 2, 20, 10)]);
    city_at(&mut w, (20, 10), 2);
    city_at(&mut w, (24, 12), 3);
    city_at(&mut w, (38, 28), 3);
    let mut rules = rules;
    let rows = &mut rules.sections.get_mut("COSMIC").unwrap().rows;
    rows[crate::airdrop::COSMIC_PARADROP_RANGE][0] = "10".into();
    let t = turn(&mut w, &rules);
    assert_eq!(
        (t.drops, w.cities[1].owner & 15, tile_of(&w, 0)),
        (1, 2, (24, 12))
    );
    // No target: it waits in the city, though another unit holds it.
    let (mut w, rules) = stage(&[(DROPPER, 2, 20, 10), (GUARD, 2, 20, 10), (RIDER, 2, 20, 10)]);
    city_at(&mut w, (20, 10), 2);
    let t = turn(&mut w, &rules);
    assert_eq!((t.drops, tile_of(&w, 0)), (0, (20, 10)));
    assert_ne!(tile_of(&w, 2), (20, 10), "a rider leaves");
    // In the open on its own land: home (mission `0x63`).
    let (mut w, rules) = stage(&[(DROPPER, 2, 20, 10)]);
    city_at(&mut w, (30, 10), 2);
    block(&mut w, &rules);
    let bytes = Bytes::of(&rules);
    w.run_native_ai(&rules, None, 2, 0, &bytes);
    assert_eq!(
        (w.units[0].goto, w.memory_of(0).mission),
        (Some((30, 10)), 0x63)
    );
    // Nearer to a rival's city, in a fortress of its own: it holds it (mission `0x46`).
    let (mut w, rules) = stage(&[(DROPPER, 2, 20, 10), (WALL, 3, 28, 10)]);
    city_at(&mut w, (28, 10), 3);
    improve(&mut w, (20, 10), 0x40);
    turn(&mut w, &rules);
    assert_eq!((tile_of(&w, 0), w.memory_of(0).mission), ((20, 10), 0x46));
}

/// A hopeless attack on a fortified unit asks for the unit (`0x4a7eb3`) one time in four: it is bought when the
/// civ knows the Diplomat's advance and has the gold, and stays where it is.
#[test]
fn a_hopeless_attack_may_buy_the_unit() {
    let mut asked = 0;
    for (gold, needs, buys) in [(9000, "nil", true), (0, "nil", false), (9000, "no", false)] {
        for seed in 0..40 {
            let (mut w, mut rules) = stage(&[(RIDER, 2, 20, 10), (WALL, 3, 22, 10)]);
            rules.sections.get_mut("UNITS").unwrap().rows[46][12] = needs.into();
            city_at(&mut w, (2, 28), 2);
            improve(&mut w, (22, 10), 0x40);
            w.units[1].orders = 2;
            let ai = block(&mut w, &rules);
            ai.tables[2].policy = [0; 256];
            ai.rng = OrigRng::new(seed * 104_729);
            w.treasury[2] = gold;
            let t = turn(&mut w, &rules);
            asked += t.lone_stacks;
            let bought = buys && t.lone_stacks > 0;
            assert_eq!(
                (w.units[1].id, w.units[1].owner),
                (101, if bought { 2 } else { 3 })
            );
            assert_eq!((t.bribes > 0, w.treasury[2] < gold), (bought, bought));
            assert_eq!(tile_of(&w, 1), (22, 10));
        }
    }
    assert!(asked > 0);
}

/// A visit cut off by the run count spends the unit: the second pass does not begin it again.
#[test]
fn a_cut_off_visit_is_the_units_last() {
    // A village between the unit and rivals on both sides of it: chosen and refused, every run.
    let (mut w, rules) = stage(&[(GUARD, 2, 20, 10), (WALL, 3, 21, 9), (WALL, 3, 21, 13)]);
    city_at(&mut w, (2, 28), 2);
    lone_village(&mut w, (20, 10), (21, 11));
    let t = turn(&mut w, &rules);
    assert_eq!(
        (t.visits, t.runs, t.cut_offs, t.refused),
        (1, 11, 1, 11),
        "{t:?}"
    );
    assert_eq!((tile_of(&w, 0), w.units[0].moves_left), ((20, 10), 0));
}

/// A frame local nothing wrote ends the visit, spends the unit and is counted; nothing else is done.
#[test]
fn a_missing_local_ends_the_visit() {
    let (mut w, rules) = stage(&[(RIDER, 2, 20, 10)]);
    city_at(&mut w, (30, 10), 2);
    STALE_LEFT_OUT.set(true);
    let t = turn(&mut w, &rules);
    STALE_LEFT_OUT.set(false);
    assert_eq!(
        (t.visits, t.runs, t.missing, t.last_missing),
        (1, 1, 1, 0xa8)
    );
    assert_eq!(
        (tile_of(&w, 0), w.units[0].moves_left, t.steps),
        ((20, 10), 0, 0)
    );
}

#[test]
fn native_land_units_run_and_their_refusals_last_a_turn() {
    let rules = stage_rules();
    let kinds = [PARTISANS, RIDER, GUARD, DROPPER, FOOT, WALL, SETTLER];
    assert!(kinds.iter().all(|&t| WorldState::native_kind(&rules, t)));
    assert!(WorldState::native_kind(&rules, MISSILE));
    assert!(!WorldState::native_kind(&rules, FALLBACK));
    let (mut w, rules) = stage(&[(RIDER, 2, 20, 10)]);
    w.memory_mut(0).wait = 9;
    w.begin_native_units(&rules, 2);
    assert_eq!(w.memory_of(0).wait, 0);
}

/// Villages only where the seed puts them, and of the tiles beside `centre` only on `hut`.
fn lone_village(w: &mut WorldState, centre: (u16, u16), hut: (u16, u16)) {
    w.map.fertility.fill(9);
    w.map.huts_enabled = true;
    let found = (0..=u16::MAX).find(|&seed| {
        w.map.resource_seed = seed;
        crate::movement::NEIGHBOURS.iter().all(|&(dx, dy)| {
            let at = w.offset_tile(centre.0, centre.1, dx, dy).unwrap();
            w.map.hut_at(at.0, at.1) == (at == hut)
        })
    });
    assert!(found.is_some());
}

/// In a marked city (part F, `51b274`) the site search is passed over: the village waits.
#[test]
fn a_marked_citys_unit_leaves_the_village() {
    for (flags, tile) in [(0x600, (20, 10)), (0, (21, 11))] {
        let (mut w, rules) = stage(&[(RIDER, 2, 20, 10)]);
        city_at(&mut w, (20, 10), 2);
        lone_village(&mut w, (20, 10), (21, 11));
        w.cities[0].flags |= flags;
        block(&mut w, &rules);
        let bytes = Bytes::of(&rules);
        w.dispatch_unit(&rules, None, 2, 0, &bytes);
        assert_eq!(tile_of(&w, 0), tile, "{flags:x}");
    }
}

/// `builtin-1` is shown no movement of the units it must not order, and that of the others.
#[test]
fn builtin_1_cannot_order_the_native_units() {
    let (w, rules) = stage(&[
        (RIDER, 2, 20, 10),
        (SETTLER, 2, 24, 10),
        (RIDER, 3, 21, 11),
        (MISSILE, 2, 18, 10),
        (FALLBACK, 2, 16, 10),
    ]);
    let mut player = OriginalUnits::new(&rules, 1, 2).unwrap();
    // The loop is asked on while it visits units, and never after its end.
    player.stage = Stage::Units;
    let visit = OrderResult::UnitAi {
        unit: 0,
        fought: false,
    };
    assert_eq!(player.blind(Some(&visit)), Some(Order::UnitAi));
    assert_eq!(player.blind(Some(&OrderResult::UnitAiDone)), None);
    let last = Some(OrderResult::UnitAiDone);
    let obs = w.observe(&rules, 2, last);
    let moves = |all| -> Vec<(usize, u32)> {
        let view = player.masked(&obs, all);
        assert_eq!(view.last_result, None);
        view.units.iter().map(|u| (u.index, u.moves_left)).collect()
    };
    assert_eq!(moves(false), [(0, 0), (1, 0), (2, 0), (3, 0), (4, 3)]);
    assert_eq!(moves(true), [(0, 0), (1, 0), (2, 0), (3, 0), (4, 0)]);
}

/// What the frame module hands to the kernels, against the world it comes from.
#[test]
fn the_kernels_are_told_the_truth() {
    use super::frame::Answers;
    use crate::ai_ferry::strike::StrikeCallees;
    let (mut w, rules) = stage(&[
        (RIDER, 2, 20, 10),
        (GUARD, 3, 22, 10),
        (WALL, 3, 22, 10),
        (GUARD, 3, 22, 10),
    ]);
    // During a question the bits are those of the live units, whatever was stored.
    let stale = w.map.stored_index(4, 4).unwrap();
    w.map.improvements[stale] = 0x11;
    let told: Vec<usize> = w.asking_live_units(|w| {
        let bits = w.map.improvements.iter().enumerate();
        bits.filter(|(_, b)| *b & 1 != 0).map(|(i, _)| i).collect()
    });
    let here = [(20, 10), (22, 10)].map(|(x, y)| w.map.stored_index(x, y).unwrap());
    assert_eq!(told, here);
    assert_eq!(w.map.improvements[stale], 0x11);

    // Each side's units are noticed by the other, not by their own.
    assert_eq!(
        (w.noticed_by(&rules, 0), w.noticed_by(&rules, 1)),
        (1 << 3, 1 << 2)
    );
    // The landing row: the terrains the rules close to units, and the ocean is not one of them.
    let mut landing = [0; 16];
    landing[..=10].fill(-1);
    assert_eq!(Bytes::of(&rules).landing, landing);
    let mut closed = rules.clone();
    let row = &mut closed.sections.get_mut("TERRAIN").unwrap().rows[9];
    row.resize(16, String::new());
    row[15] = "yes".into();
    landing[9] = -2;
    assert_eq!(Bytes::of(&closed).landing, landing);
    // A scenario's twelfth terrain: closed when the rules say so.
    let rows = &mut closed.sections.get_mut("TERRAIN").unwrap().rows;
    let twelfth = rows[9].clone();
    rows.resize(12, twelfth.clone());
    rows[11] = twelfth;
    landing[11] = -2;
    assert_eq!(Bytes::of(&closed).landing, landing);

    (w.human_mask, w.difficulty) = (1 << 5, 3);
    w.governments = [0, 1, 2, 3, 4, 5, 6, 1];
    for c in 0..8 {
        w.ai_state.city_landmasses[c][7] = 10 + c as u8;
    }
    w.ai_state.landmass_flags[2][7] = 0x13;
    let told = w.compose_inputs(&rules, &Bytes::of(&rules), 0, 7, [4; 8]);
    assert_eq!((told.present, told.b658), (1 << 5, 3));
    assert_eq!(told.civ_byte, [0, 1, 2, 3, 4, 5, 6, 1]);
    assert_eq!(told.counts, [10, 11, 12, 13, 14, 15, 16, 17]);
    assert_eq!((told.mark, told.moves, told.allowance), (0x13, 6, 6));

    // The strongest of the stack defends, whichever unit of it is asked about.
    let note = AiSlot {
        x: 20,
        y: 10,
        map: 0,
        kind: 0,
        value: 6,
    };
    let mut rng = OrigRng::new(1);
    let mut ask = Answers {
        rng: &mut rng,
        ai_notes: &[note],
        missing: Cell::new(None),
        submarine_notes: Vec::new(),
        asked: 0,
        bribed: Vec::new(),
        events: None,
    };
    for head in 1..4 {
        assert_eq!(ask.defender(&w, &rules, head, 0).slot, 2);
    }
    // At sea without their ship each answers for itself (`0x53fa43`); a ship among them defends.
    let mut w = w.clone();
    let sea = w.map.stored_index(22, 10).unwrap();
    w.map.terrain[sea] = 10;
    for head in 1..4 {
        assert_eq!(ask.defender(&w, &rules, head, 0).slot, head);
    }
    let rules = visits_staged::staged_rules();
    w.units[3].type_id = visits_staged::WARSHIP;
    for head in 1..4 {
        assert_eq!(ask.defender(&w, &rules, head, 0).slot, 3);
    }
    assert_eq!((ask.note(2, (20, 10), 0), ask.note(2, (22, 10), 0)), (6, 0));
}
