//! Generated surface positions with directed caravan overlays. The original supplies the results.

use super::land_whole::{assert_envoy_return, export_rules, export_world, overlay};
use super::{config, rules_text, Bytes};
use crate::ai_caravan::CaravanInputs;
use crate::caravan::ROLE_CARAVAN;
use crate::goto::GOTO;
use crate::{movement::OCEAN_TERRAIN, WorldState};
use std::collections::BTreeMap;
use std::fs::File;
use std::io::{BufWriter, Write};
use tot_kit::Rules;

const CARAVAN: usize = 48;
const VECTORS: &str = include_str!("../../../../../docs/evidence/ai-caravan-whole-vectors.txt");

struct Case {
    name: &'static str,
    world: WorldState,
    unit: usize,
}

fn rules() -> Rules {
    let mut text = String::new();
    for line in rules_text().lines() {
        if line.starts_with("Unit 48,") {
            text.push_str(
                "Test Caravan, nil, 0, 1., 0, 0a, 1d, 1h, 1f, 5, 0, 7, no, 000000000000000",
            );
        } else {
            text.push_str(line);
        }
        text.push('\n');
    }
    let rules = tot_kit::parse_rules(&text);
    assert_eq!(rules.unit_role(CARAVAN), Some(ROLE_CARAVAN));
    rules
}

fn cases(rules: &Rules) -> Vec<Case> {
    let mut world = crate::newgame::generate(config(3), rules).unwrap();
    let owner = world.living_civs()[0];
    let rival = world.living_civs()[1];
    for slot in 0..world.units.len() {
        world.remove_land_unit(slot);
    }
    let mut regions = BTreeMap::<u8, Vec<(u16, u16)>>::new();
    let map = &world.map;
    for (tile, &terrain) in map.terrain.iter().enumerate() {
        let y = tile / map.stored_w;
        if terrain != OCEAN_TERRAIN && (2..map.stored_h - 2).contains(&y) {
            let x = 2 * (tile % map.stored_w) + y % 2;
            regions
                .entry(map.landmass[tile])
                .or_default()
                .push((x as u16, y as u16));
        }
    }
    let land = regions.values().max_by_key(|tiles| tiles.len()).unwrap();
    let home_at = land[0];
    let own_at = land[land.len() / 2];
    let foreign_at = *land.last().unwrap();
    let unit = world
        .spawn_unit(rules, CARAVAN, owner, home_at.0, home_at.1)
        .unwrap();
    let mut cases = Vec::new();
    let mut add = |name, mut world: WorldState| {
        for civ in world.living_civs() {
            super::begin_untalked(&mut world, rules, civ, |kind| {
                WorldState::native_kind(rules, kind)
            });
        }
        assert!(world.can_act(unit), "{name}");
        cases.push(Case { name, world, unit });
    };
    add("no-home", world.clone());

    let home = world
        .create_city(rules, owner, home_at.0, home_at.1)
        .unwrap();
    world.units[unit].home = home as u16;
    add("home-fallback", world.clone());
    world.units[unit].home = crate::NO_HOME;
    add("rest-fallback", world.clone());

    let own = world.create_city(rules, owner, own_at.0, own_at.1).unwrap();
    let foreign = world
        .create_city(rules, rival, foreign_at.0, foreign_at.1)
        .unwrap();
    world.cities[own].route_trade = 26;
    add("own-winner-implicit-home", world.clone());

    world.units[unit].home = home as u16;
    world.cities[home].route_trade = 12;
    world.cities[foreign].route_trade = 31;
    world.ai_state.attitudes[usize::from(owner)][usize::from(rival)] = 40;
    add("foreign-winner", world.clone());
    world.cities[home].route_count = 1;
    world.cities[home].route_partners[0] = foreign as i16;
    world.cities[foreign].route_count = 2;
    add("established-partner", world.clone());

    world.units[unit].orders = GOTO;
    world.units[unit].goto = Some(foreign_at);
    add("standing-goto", world);
    cases
}

#[test]
#[ignore = "native oracle input export, invoked by tools/ai_caravan_whole_check.py"]
fn export_caravan_whole_cases() {
    let rules = rules();
    let path = std::env::var_os("TOTENGINE_E8_EXPORT").expect("scratch overlay path");
    let mut out = BufWriter::new(File::create(path).unwrap());
    export_rules(&mut out, &rules);
    for Case { name, world, unit } in cases(&rules) {
        writeln!(out, "world {}", world.units.len()).unwrap();
        export_world(&mut out, &world, &rules);
        // E2/E4 do not read this field and their exported bytes are pinned.
        for (slot, city) in world.cities.iter().enumerate() {
            let cached_trade = 0x5fd150 + 92 * slot as u32 + 0x20;
            overlay(&mut out, cached_trade, &city.route_trade.to_le_bytes());
        }
        writeln!(out, "unit {name}:{unit} {} {unit}", world.units[unit].owner).unwrap();
    }
    out.flush().unwrap();
}

#[test]
fn caravan_whole_land_replay() {
    let rules = rules();
    let cases = cases(&rules);
    let rows: Vec<_> = VECTORS
        .lines()
        .filter(|line| !line.starts_with('#'))
        .collect();
    assert_eq!(rows.len(), cases.len());
    for (
        Case {
            name,
            mut world,
            unit,
        },
        row,
    ) in cases.into_iter().zip(rows)
    {
        let fields: Vec<_> = row.split(" | ").collect();
        let [record, _, _, entry, stop, writes, after, calls] = fields.as_slice() else {
            panic!("malformed caravan vector {row}");
        };
        assert_eq!(
            record.split_whitespace().next().unwrap(),
            format!("{name}:{unit}")
        );
        let [own_nearest, nearest, nearest_lm, unit_lm, extent]: [i32; 5] =
            numbers(entry).try_into().unwrap();
        let mover = &world.units[unit];
        let tile = world.map.stored_index(mover.x, mover.y).unwrap();
        assert_eq!(i32::from(world.map.landmass[tile]), unit_lm, "{name}");
        assert_eq!(
            usize::try_from(extent).unwrap(),
            world.cities.len(),
            "{name}"
        );
        let result = world.caravan_city_choice(
            unit,
            &CaravanInputs {
                own_nearest,
                nearest,
                nearest_lm,
                city_count: extent as usize,
            },
        );
        let frame = if *writes == "-" {
            BTreeMap::new()
        } else {
            writes
                .split(',')
                .map(|pair| {
                    let (offset, value) = pair.split_once('=').unwrap();
                    (
                        u32::from_str_radix(offset, 16).unwrap(),
                        u32::from_str_radix(value, 16).unwrap(),
                    )
                })
                .collect()
        };
        assert_eq!(result.stop, *stop, "{name}");
        assert_eq!(result.frame, frame, "{name}");
        let [order, mission, x, y]: [i32; 4] = numbers(after).try_into().unwrap();
        let slot = &world.units[unit];
        assert_eq!(i32::from(slot.orders), order, "{name}");
        assert_eq!(
            slot.goto.map(|(x, y)| (i32::from(x), i32::from(y))),
            (x >= 0 && y >= 0).then_some((x, y)),
            "{name}"
        );
        let mut goto = None;
        let mut disband = false;
        if *calls != "-" {
            for call in calls.split(';') {
                let (kind, args) = call.split_once(':').unwrap();
                match kind {
                    "goto" => {
                        assert_eq!(numbers(args), [unit as i32, mission, x, y], "{name}");
                        assert_eq!(mission, 0x63, "{name}");
                        assert!(goto.replace((x, y)).is_none(), "{name}");
                    }
                    "remove-unit" => {
                        assert_eq!(numbers(args), [unit as i32, 1], "{name}");
                        assert!(!disband, "{name}");
                        disband = true;
                    }
                    _ => panic!("unexpected boundary call {call} in {name}"),
                }
            }
        }
        assert_eq!(result.goto, goto, "{name}");
        assert_eq!(result.disband, disband, "{name}");
        let target = (*stop == "51b22e").then(|| (frame[&0x160] as usize, frame[&0x34] as i32));
        assert_eq!(result.target, target, "{name}");
    }
}

#[test]
fn caravan_whole_runtime_returns_match_the_original() {
    let rules = rules();
    let bytes = Bytes::of(&rules);
    assert!(WorldState::native_kind(&rules, CARAVAN as u8));
    let cases = cases(&rules);
    let rows = VECTORS.lines().filter(|line| !line.starts_with('#'));
    assert_eq!(cases.len(), rows.clone().count());
    for (case, expected) in cases.into_iter().zip(rows) {
        assert_envoy_return(&case.world, &rules, &bytes, case.unit, case.name, expected);
    }
}

#[test]
fn caravan_native_step_establishes_trade_instead_of_occupying_the_city() {
    let rules = rules();
    let Case {
        mut world, unit, ..
    } = cases(&rules)
        .into_iter()
        .find(|case| case.name == "foreign-winner")
        .unwrap();
    let owner = world.units[unit].owner;
    let home = usize::from(world.units[unit].home);
    let city = world
        .cities
        .iter()
        .position(|city| (city.owner & 15) as u8 != owner)
        .unwrap();
    let original_owner = world.cities[city].owner;
    let direction = super::place_envoy_next_to_city(&mut world, unit, city);
    assert!(!world.take_step(&rules, None, owner, unit, direction));
    assert_eq!(world.cities[city].owner, original_owner);
    assert_eq!(world.units[unit].id, 0);
    assert!(world.cities[home].route_partners.contains(&(city as i16)));
    assert_eq!(world.native_ai.as_ref().unwrap().tally.caravan_routes, 1);
}

fn numbers(values: &str) -> Vec<i32> {
    values
        .split(',')
        .map(|value| value.parse().unwrap())
        .collect()
}
