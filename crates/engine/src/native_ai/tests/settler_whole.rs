//! Campaign inputs for the composed settler probe and replay of the existing rest head.

use super::land_whole::{
    campaign_candidates, export_rules, export_slots, export_world, overlay, sample_slots,
};
use super::{config, rules};
use crate::ai_ferry::join::JoinInputs;
use crate::ai_rest::RestInputs;
use crate::native_ai::frame::Bytes;
use crate::player::{Game, OrderResult};
use crate::terrain_work::ROAD;
use crate::WorldState;
use std::env;
use std::fs::File;
use std::io::{BufWriter, Write};
use tot_kit::Rules;

const SEEDS: u32 = 32;
const CONTEXTS: usize = 2_000;
const SEEDS_PER_BATCH: usize = 8;
const VECTORS: &str = include_str!("../../../../../docs/evidence/ai-settler-whole-vectors.txt");

pub(super) fn is_settler(rules: &Rules, type_id: u8) -> bool {
    rules.unit_domain(type_id.into()) == Some(0) && rules.unit_role(type_id.into()) == Some(5)
}

fn candidates(rules: &Rules) -> Vec<(u32, WorldState, Vec<usize>)> {
    std::thread::scope(|scope| {
        let batches: Vec<_> = (1..=SEEDS)
            .step_by(SEEDS_PER_BATCH)
            .map(|first| {
                scope.spawn(move || {
                    let last = (first + SEEDS_PER_BATCH as u32 - 1).min(SEEDS);
                    (first..=last)
                        .flat_map(|seed| {
                            campaign_candidates(seed, rules, 0..=120, is_settler)
                                .into_iter()
                                .filter(|(_, slots)| !slots.is_empty())
                                .map(move |(world, slots)| (seed, world, slots))
                        })
                        .collect::<Vec<_>>()
                })
            })
            .collect();
        batches
            .into_iter()
            .flat_map(|batch| batch.join().unwrap())
            .collect()
    })
}

pub(super) fn settler_overlays(out: &mut impl Write, world: &WorldState, rules: &Rules) {
    // Additional terrain fields read by the settler's terrain-work queries.
    let terrain = &rules.section("TERRAIN").unwrap().rows;
    for (id, row) in crate::terrain_work::terrain_rows(rules).iter().enumerate() {
        let address = 0x5d11f0 + 24 * id as u32;
        let ai_government = |column: usize| {
            terrain[id]
                .get(column)
                .and_then(|value| value.trim().parse::<i8>().ok())
                .unwrap_or_default() as u8
        };
        overlay(out, address + 6, &row.results.map(|n| n as u8));
        overlay(out, address + 10, &row.turns.map(|n| n as u8));
        overlay(out, address + 12, &[ai_government(9), ai_government(13)]);
    }

    // Generated starts have no preset scenario starting squares.
    overlay(out, 0x5d1508, &[0xff; 48]);
    overlay(out, 0x5d1538, &[0xff; 48]);
    for (leader, row) in crate::restart::leader_rows(rules).iter().enumerate() {
        overlay(
            out,
            0x606f49 + 60 * leader as u32,
            &[row.trait_expand as u8],
        );
    }
    for (civ, &leader) in world.ai_state.leader_ids.iter().enumerate() {
        overlay(out, 0x5f68ae + 3348 * civ as u32, &leader.to_le_bytes());
    }
    let landmasses: std::collections::BTreeSet<_> = world.map.landmass.iter().copied().collect();
    for id in landmasses {
        let size = world.landmass_tiles(id) as i16;
        overlay(out, 0x61bca8 + 40 * u32::from(id), &size.to_le_bytes());
    }
}

#[test]
#[ignore = "native oracle input export, invoked by tools/ai_settler_whole_check.py"]
fn export_settler_whole_campaign_worlds() {
    let rules = rules();
    let path = env::var_os("TOTENGINE_E4_EXPORT").expect("path to the scratch overlay file");
    let mut out = BufWriter::new(File::create(path).unwrap());
    export_rules(&mut out, &rules);
    let mut candidates = candidates(&rules);
    sample_slots(candidates.iter_mut().map(|(_, _, slots)| slots), CONTEXTS);
    for (seed, world, slots) in candidates {
        if slots.is_empty() {
            continue;
        }
        writeln!(out, "world {}", world.units.len()).unwrap();
        export_world(&mut out, &world, &rules);
        settler_overlays(&mut out, &world, &rules);
        export_slots(&mut out, &world, seed, slots);
    }
    out.flush().unwrap();
}

fn vectors() -> impl Iterator<Item = (&'static str, &'static str, &'static str)> {
    VECTORS
        .lines()
        .filter(|line| !line.starts_with('#'))
        .map(|row| {
            let mut sections = row.split(" | ");
            let key = sections.next().unwrap().split_whitespace().next().unwrap();
            let head = sections.nth(2).unwrap();
            let join = sections.next().unwrap();
            (key, head, join)
        })
}

fn number(s: &str) -> i32 {
    s.parse().unwrap()
}

fn witness_world(key: &str, rules: &Rules) -> (WorldState, usize, &'static str) {
    let witness = VECTORS
        .lines()
        .find(|line| line.split_once(' ').is_some_and(|(first, _)| first == key))
        .unwrap();
    let (date, slot) = key.split_once(':').unwrap();
    let (seed, turn) = date.split_once('/').unwrap();
    let slot = slot.parse().unwrap();
    let turn: u32 = turn.parse().unwrap();
    // The exported date starts at turn 1 before the campaign advances a round.
    let (world, slots) = campaign_candidates(seed.parse().unwrap(), rules, [turn - 1], is_settler)
        .pop()
        .unwrap();
    assert_eq!(i32::from(world.turn), turn as i32);
    assert!(slots.contains(&slot), "{key}");
    (world, slot, witness)
}

#[test]
fn settler_whole_found_city_after_dispatch() {
    // The witness returned 1 and called the stubbed founding routine on this square.
    let rules = rules();
    let (mut world, slot, witness) = witness_world("1/1:0", &rules);
    assert!(witness.starts_with("1/1:0 1 26,6,"));
    assert!(witness.contains(";found-city:0,-1,0"));
    let u = &world.units[slot];
    let (civ, at) = (u.owner, (u.x, u.y));
    assert_eq!(at, (26, 6));
    assert!(world.runs_native_production(civ));
    let mut building = world.native_ai.as_ref().unwrap().tables[civ as usize].building;

    let bytes = Bytes::for_visit(&rules, &world, slot);
    assert!(!world.dispatch_unit(&rules, None, civ, slot, &bytes));
    assert_eq!(world.units[slot].id, 0);
    let city = world
        .cities
        .iter()
        .find(|c| c.city_id != 0 && (c.x, c.y) == at)
        .unwrap();
    assert_eq!((city.owner, city.size), (u16::from(civ), 1));
    let item = &mut building[usize::try_from(city.building).unwrap()];
    *item = item.wrapping_add(1);
    assert_eq!(
        world.native_ai.as_ref().unwrap().tables[civ as usize].building,
        building,
    );
}

#[test]
fn settler_whole_join_city_after_dispatch() {
    // The original adds a citizen, then calls the stubbed removal; the wait counter stays.
    let rules = rules();
    let (mut world, slot, witness) = witness_world("15/98:14", &rules);
    assert!(witness.starts_with("15/98:14 1 4,10,"));
    assert!(witness.contains(" | city-4:0:1>2 | "));
    assert!(witness.contains(";remove-unit:14,1;refresh-city:4;"));
    let u = &world.units[slot];
    let (civ, id) = (u.owner, u.id);
    assert_eq!((u.x, u.y, world.cities[4].size), (4, 10, 1));

    let bytes = Bytes::for_visit(&rules, &world, slot);
    assert!(!world.dispatch_unit(&rules, None, civ, slot, &bytes));
    assert_eq!(world.units[slot].id, 0);
    assert_eq!(world.cities[4].size, 2);
    assert_eq!(world.native_ai.as_mut().unwrap().memory(slot, id).wait, 0);
}

#[test]
fn settler_whole_generated_landmass_keeps_a_settler_on_open_land() {
    // The original stands in its city with one city on 72 fertile tiles, reaches the join and passes it.
    let rules = rules();
    let (mut world, slot, witness) = witness_world("1/50:4", &rules);
    assert!(witness.contains(" | 1,2,2,0,3,1,72,3,10,22,1,518a71,1>- | "));
    let u = &world.units[slot];
    let (civ, id) = (u.owner, u.id);
    let tile = world.map.stored_index(u.x, u.y).unwrap();
    let landmass = usize::from(world.map.landmass[tile]);
    let cities = i16::from(world.ai_state.city_landmasses[usize::from(civ)][landmass]);
    assert_eq!((cities, world.map.landmass_values[landmass]), (1, 0));
    let bytes = Bytes::for_visit(&rules, &world, slot);
    assert_eq!(bytes.fertile_land[landmass], 72);

    world.visit_unit(&rules, None, civ, slot);
    assert_eq!(world.units[slot].id, id);
    assert_eq!(world.cities[3].size, 1);
    assert_eq!(world.native_ai.as_ref().unwrap().tally.settler_joins, 0);
}

#[test]
fn settler_whole_waits_for_a_better_site_four_times() {
    // On a tile worth 8 three tiles from its city, with no better one around, the original waits.
    let rules = rules();
    let (world, slot, witness) = witness_world("3/79:6", &rules);
    assert!(witness.contains(";wait:0:0>1 | 5,3,2,3,"));
    let u = &world.units[slot];
    let (civ, id) = (u.owner, u.id);
    let bytes = Bytes::for_visit(&rules, &world, slot);

    let mut waits = world.clone();
    assert_eq!(waits.run_native_ai(&rules, None, civ, slot, &bytes), 0);
    let ai = waits.native_ai.as_mut().unwrap();
    assert_eq!(
        (ai.memory(slot, id).wait, ai.tally.settler_foundings),
        (1, 0)
    );

    // The fifth wait of a turn takes the founding exit.
    let mut founds = world;
    founds.native_ai.as_mut().unwrap().memory(slot, id).wait = 4;
    let cities = founds.cities.len();
    assert!(!founds.dispatch_unit(&rules, None, civ, slot, &bytes));
    assert_eq!(
        (founds.units[slot].id, founds.cities.len()),
        (0, cities + 1)
    );
    let ai = founds.native_ai.as_mut().unwrap();
    assert_eq!(
        (ai.memory(slot, id).wait, ai.tally.settler_foundings),
        (5, 1)
    );
}

#[test]
fn settler_whole_site_hop_and_goto() {
    let rules = rules();
    for (key, order, to) in [("6/50:10", 0x1c, (29, 11)), ("5/61:12", 0x0c, (2, 18))] {
        let (mut world, slot, witness) = witness_world(key, &rules);
        let native: Vec<_> = witness.split_whitespace().collect();
        assert_eq!(native[1], "0", "{key}");
        let record: Vec<_> = native[2].split(',').map(number).collect();
        assert_eq!(&record[8..], &[order, to.0, to.1], "{key}");
        let u = &world.units[slot];
        let (civ, id) = (u.owner, u.id);
        let bytes = Bytes::for_visit(&rules, &world, slot);
        assert_eq!(
            world.run_native_ai(&rules, None, civ, slot, &bytes),
            0,
            "{key}"
        );
        let u = &world.units[slot];
        assert_eq!(
            (i32::from(u.orders), u.goto),
            (order, Some((to.0 as u16, to.1 as u16))),
            "{key}"
        );
        assert_eq!(
            world.native_ai.as_mut().unwrap().memory(slot, id).mission,
            record[6] as u8,
            "{key}"
        );
    }
}

#[test]
fn settler_whole_selects_and_works_a_new_job() {
    let rules = rules();
    for key in ["1/72:8", "1/84:7", "1/86:7"] {
        let (world, slot, witness) = witness_world(key, &rules);
        let fields: Vec<_> = witness.split_whitespace().collect();
        let record: Vec<_> = fields[2].split(',').map(number).collect();
        assert_eq!(fields[1], "0", "{key}");
        let u = &world.units[slot];
        let (civ, id) = (u.owner, u.id);
        assert_ne!(i32::from(u.orders), record[8], "{key}");
        let bytes = Bytes::for_visit(&rules, &world, slot);

        let mut thought = world.clone();
        assert_eq!(thought.run_native_ai(&rules, None, civ, slot, &bytes), 0);
        assert_eq!(i32::from(thought.units[slot].orders), record[8], "{key}");
        let ai = thought.native_ai.as_mut().unwrap();
        assert_eq!(i32::from(ai.memory(slot, id).mission), record[6], "{key}");
        assert_eq!(ai.tally.missing, 0, "{key}");

        let mut played = world;
        let before = played.native_ai.as_ref().unwrap().tally.settler_job_turns;
        assert!(!played.dispatch_unit(&rules, None, civ, slot, &bytes));
        assert_eq!(played.units[slot].moves_left, 0, "{key}");
        assert_eq!(
            played.native_ai.as_ref().unwrap().tally.settler_job_turns,
            before + 1,
            "{key}"
        );
    }
}

#[test]
fn settler_whole_existing_road_job_has_one_owner() {
    let rules = rules();
    let mut world = Game::generated(config(1), rules.clone()).unwrap().world;
    let u = &world.units[0];
    assert!(is_settler(&rules, u.type_id));
    let civ = u.owner;
    let tile = world.map.stored_index(u.x, u.y).unwrap();
    world.begin_native_units(&rules, civ);
    world.map.road[tile] = false;
    world.map.improvements[tile] &= !0x10;
    world.map.river[tile] = true;
    world.units[0].orders = ROAD;
    world.units[0].moves_left = 3;
    assert!(world.runs_natively(&rules, 0));

    assert!(world.begin_civ_turn(&rules, civ));
    assert_eq!((world.units[0].orders, world.units[0].work), (ROAD, 0));
    let mut visits = 0;
    while let OrderResult::UnitAi { unit, .. } = world.run_unit_ai(&rules, None, civ) {
        visits += usize::from(unit == 0);
    }
    assert_eq!(visits, 1);
    assert_eq!(world.units[0].moves_left, 0);
    assert!(!world.begin_civ_turn(&rules, civ));
    assert_eq!((world.units[0].orders, world.units[0].work), (ROAD, 1));
    assert!(!world.map.road[tile]);
}

#[test]
fn settler_whole_rest_head_replay() {
    let mut world = Game::generated(config(1), rules()).unwrap().world;
    let unit = &world.units[0];
    let tile = world.map.stored_index(unit.x, unit.y).unwrap();
    let mut replayed = 0;
    for (key, head, _) in vectors() {
        let [role, distance, landmass, cities, bytes, stop, role5, type_role5, value]: [&str; 9] =
            head.split(',').collect::<Vec<_>>().try_into().unwrap();
        let byte = |at: usize| u8::from_str_radix(&bytes[at * 2..at * 2 + 2], 16).unwrap();
        world.turn = key
            .split_once('/')
            .unwrap()
            .1
            .split_once(':')
            .unwrap()
            .0
            .parse()
            .unwrap();
        world.map.terrain[tile] = byte(0) & 0x0f;
        world.map.improvements[tile] = byte(1);
        world.map.site_bits[tile] = byte(2) >> 5;
        world.map.landmass[tile] = byte(3);
        world.map.fertility[tile] = byte(5) & 0x0f;
        let result = world.rest_head(
            0,
            &RestInputs {
                role: number(role),
                nearest_dist: number(distance),
                nearest_lm: number(landmass),
                type_role: 5,
                civ_city_count: number(cities),
                leader_preset: (-1, -1),
            },
        );
        assert_eq!(result.stop, stop, "{key}");
        assert_eq!(result.frame[&0x150], number(role5) as u32, "{key}");
        assert_eq!(result.frame[&0x154], number(type_role5) as u32, "{key}");
        assert_eq!(result.tile_value, number(value), "{key}");
        replayed += 1;
    }
    assert_eq!(replayed, CONTEXTS);
}

#[test]
fn settler_whole_join_replay() {
    let mut world = crate::boot(&crate::tests_support::synthetic_save(), 1);
    let city_template = world.cities[0].clone();
    let mut replayed = 0;
    for (key, _, row) in vectors().filter(|(_, _, row)| *row != "-") {
        let (fields, native_calls) = row.split_once('>').unwrap();
        let [role5, region, own_region, distance, city, count, limit, home, x, y, before, stop, after]: [&str; 13] =
            fields.split(',').collect::<Vec<_>>().try_into().unwrap();
        let city = number(city);
        world.units[0].home = crate::home_of_byte(number(home) as u8);
        world.cities.clear();
        if let Ok(city) = usize::try_from(city) {
            world.cities.resize(city + 1, city_template.clone());
            let place = &mut world.cities[city];
            (place.x, place.y, place.size) =
                (number(x) as u16, number(y) as u16, number(before) as u16);
        }
        let result = world.join_block(
            0,
            &JoinInputs {
                f150: number(role5),
                fc: number(region),
                f54: number(own_region),
                f38: number(distance),
                f3c: city,
                counter: number(count) as u8,
                limit: number(limit) as i16,
            },
        );
        assert_eq!(result.stop, stop, "{key}");
        let size = (before != after).then(|| (city as usize, number(after) as u8));
        assert_eq!(result.size_write, size, "{key}");
        let slot = key.split_once(':').unwrap().1;
        let mut calls = Vec::new();
        if let Some(city) = result.removed {
            calls.push(format!("remove-unit:{slot},1"));
            calls.push(format!("refresh-city:{city}"));
        }
        if let Some((x, y)) = result.goto {
            calls.push(format!("goto:{slot},66,{x},{y}"));
        }
        let calls = if calls.is_empty() {
            "-".to_owned()
        } else {
            calls.join(";")
        };
        assert_eq!(calls, native_calls, "{key}");
        replayed += 1;
    }
    assert_eq!(replayed, 963);
}
