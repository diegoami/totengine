//! Campaign inputs for the composed settler probe and replay of the existing rest head.

use super::land_whole::{
    campaign_candidates, export_rules, export_slots, export_world, overlay, sample_slots,
};
use super::{config, rules};
use crate::ai_ferry::join::JoinInputs;
use crate::ai_rest::RestInputs;
use crate::player::Game;
use crate::WorldState;
use std::env;
use std::fs::File;
use std::io::{BufWriter, Write};
use tot_kit::Rules;

const SEEDS: u32 = 32;
const CONTEXTS: usize = 2_000;
const SEEDS_PER_BATCH: usize = 8;
const VECTORS: &str = include_str!("../../../../../docs/evidence/ai-settler-whole-vectors.txt");

fn is_settler(rules: &Rules, type_id: u8) -> bool {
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

fn settler_overlays(out: &mut impl Write, world: &WorldState, rules: &Rules) {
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
        world.units[0].home = number(home) as u8;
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
    assert_eq!(replayed, 353);
}
