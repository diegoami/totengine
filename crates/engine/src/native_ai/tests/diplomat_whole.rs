//! Directed diplomat roles on a generated surface. Only the original supplies expected results.

use super::land_whole::{assert_envoy_return, export_rules, export_world, overlay};
use super::{config, rules_text, Bytes};
use crate::ai_diplomat::DiplomatInputs;
use crate::diplomat::ROLE_DIPLOMAT;
use crate::goto::GOTO;
use crate::{movement::OCEAN_TERRAIN, WorldState};
use std::collections::BTreeMap;
use std::fs::File;
use std::io::{BufWriter, Write};
use tot_kit::Rules;

const DIPLOMAT: usize = 46;
const CIV_BASE: u32 = 0x5f68a0;
const CIV_STRIDE: u32 = 3348;
const VECTORS: &str = include_str!("../../../../../docs/evidence/ai-diplomat-whole-vectors.txt");

struct Case {
    name: &'static str,
    world: WorldState,
    unit: usize,
}

fn rules() -> Rules {
    let rules_text = rules_text();
    let mut text = String::new();
    for line in rules_text.lines() {
        text.push_str(if line.starts_with("Unit 46,") {
            "Test Diplomat, nil, 0, 2., 0, 0a, 0d, 1h, 1f, 3, 0, 6, no, 000000000000000"
        } else {
            line
        });
        text.push('\n');
    }
    let rules = tot_kit::parse_rules(&text);
    assert_eq!(rules.unit_role(DIPLOMAT), Some(ROLE_DIPLOMAT));
    rules
}

fn cases(rules: &Rules) -> Vec<Case> {
    let mut world = crate::newgame::generate(config(3), rules).unwrap();
    let owner = world.living_civs()[0];
    let rival = world.living_civs()[1];
    let (own, foreign) = (usize::from(owner), usize::from(rival));
    assert_eq!(world.human_mask, 0);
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
    let (&landmass, land) = regions.iter().max_by_key(|(_, tiles)| tiles.len()).unwrap();
    let lm = usize::from(landmass);
    let at = land[0];
    let open = land[land.len() / 2];
    let across = *land.last().unwrap();
    let unit = world
        .spawn_unit(rules, DIPLOMAT, owner, at.0, at.1)
        .unwrap();
    let mut cases = Vec::new();
    let mut add = |name, mut world: WorldState, strategy| {
        for civ in world.living_civs() {
            super::begin_untalked(&mut world, rules, civ, |kind| {
                WorldState::native_kind(rules, kind)
            });
        }
        if let Some((wants, fears)) = strategy {
            let ai = world.native_ai.as_mut().unwrap();
            ai.tables[own].military[lm] = wants;
            ai.tables[foreign].strength[lm] = fears;
            world.ai_state.city_landmasses[own][lm] = 1;
        }
        assert!(world.can_act(unit), "{name}");
        cases.push(Case { name, world, unit });
    };
    add("no-city-disband", world.clone(), None);

    let mut moving = world.clone();
    moving.units[unit].orders = GOTO;
    moving.units[unit].goto = Some(open);
    add("no-city-keep-goto", moving, None);

    world.create_city(rules, owner, at.0, at.1).unwrap();
    add("own-city-selected", world.clone(), None);

    let mut moving = world.clone();
    moving.units[unit].orders = GOTO;
    moving.units[unit].goto = Some(open);
    add("own-city-keep-goto", moving, None);

    world.create_city(rules, rival, across.0, across.1).unwrap();
    world.diplomacy[own][foreign] = 0;
    world.diplomacy[foreign][own] = 0;
    world.ai_state.attitudes[own][foreign] = 40;
    add("foreign-city-selected", world.clone(), None);

    let mut moving = world.clone();
    moving.units[unit].orders = GOTO;
    moving.units[unit].goto = Some(open);
    add("foreign-city-replaces-goto", moving, None);

    let mut moving = world.clone();
    moving.units[unit].orders = GOTO;
    moving.units[unit].goto = Some(across);
    add("untreatied-city-keep-goto", moving, None);

    world.diplomacy[own][foreign] = 4;
    world.diplomacy[foreign][own] = 4;
    add("computer-treaty-holder-skipped", world.clone(), None);

    world.human_mask = 1 << rival;
    world.governments[own] = 2;
    world.governments[foreign] = 5;
    world.ai_state.power_ranks[own] = 0;
    world.ai_state.power_ranks[foreign] = 7;
    world.research[own].acquired = 4;
    world.research[foreign].acquired = 7;
    add(
        "human-holder-wants-equal-fears",
        world.clone(),
        Some((8, 8)),
    );
    add(
        "human-holder-wants-below-fears",
        world.clone(),
        Some((7, 8)),
    );

    world.governments[own] = 6;
    world.ai_state.power_ranks[foreign] = 6;
    world.research[foreign].acquired = 13;
    add(
        "human-holder-acquired-gap-nine",
        world.clone(),
        Some((8, 8)),
    );
    world.research[foreign].acquired = 14;
    add("human-holder-acquired-gap-ten", world, Some((8, 8)));
    cases
}

#[test]
#[ignore = "native oracle input export, invoked by tools/ai_diplomat_whole_check.py"]
fn export_diplomat_whole_cases() {
    let rules = rules();
    let path = std::env::var_os("TOTENGINE_E8_DIPLOMAT_EXPORT").expect("scratch overlay path");
    let mut out = BufWriter::new(File::create(path).unwrap());
    export_rules(&mut out, &rules);
    for Case { name, world, unit } in cases(&rules) {
        writeln!(out, "world {}", world.units.len()).unwrap();
        export_world(&mut out, &world, &rules);
        let ai = world.native_ai.as_ref().unwrap();
        // These role-6 inputs supplement the shared E2 projection.
        for civ in 0..8 {
            let base = CIV_BASE + CIV_STRIDE * civ as u32;
            overlay(&mut out, base + 0x18, &[world.research[civ].acquired]);
            overlay(
                &mut out,
                base + 0x1d0,
                &ai.tables[civ].military.map(u16::to_le_bytes).concat(),
            );
            overlay(
                &mut out,
                base + 0x3d0,
                &ai.tables[civ].strength.map(u16::to_le_bytes).concat(),
            );
        }
        writeln!(out, "unit {name}:{unit} {} {unit}", world.units[unit].owner).unwrap();
    }
    out.flush().unwrap();
}

#[test]
fn diplomat_whole_land_replay() {
    let rules = rules();
    let cases = cases(&rules);
    let rows = VECTORS.lines().filter(|line| !line.starts_with('#'));
    assert_eq!(rows.clone().count(), cases.len());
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
        let [record, _, _, entry, stop, writes, after, calls, advisors] = fields.as_slice() else {
            panic!("malformed diplomat vector {row}");
        };
        assert_eq!(
            record.split_whitespace().next().unwrap(),
            format!("{name}:{unit}")
        );
        let [landmass, extent]: [i32; 2] = numbers(entry).try_into().unwrap();
        let mover = &world.units[unit];
        let tile = world.map.stored_index(mover.x, mover.y).unwrap();
        assert_eq!(i32::from(world.map.landmass[tile]), landmass, "{name}");
        assert_eq!(
            usize::try_from(extent).unwrap(),
            world.cities.len(),
            "{name}"
        );

        let ai = world.native_ai.as_ref().unwrap();
        let owner = usize::from(mover.owner);
        let lm = usize::try_from(landmass).unwrap();
        let inputs = DiplomatInputs {
            // The retained untreatied-city path leaves before the advisor call.
            advisor: if *advisors == "-" {
                0
            } else {
                numbers(advisors)[0]
            },
            rank: world.ai_state.power_ranks,
            governments: world.governments,
            byte_68b8: world.research.map(|research| research.acquired),
            wants: ai.tables[owner].military[lm].cast_signed(),
            fears: std::array::from_fn(|civ| ai.tables[civ].strength[lm].cast_signed()),
            landmass_count: world.ai_state.city_landmasses[owner][lm],
            city_count: usize::try_from(extent).unwrap(),
            record_b12: mover.home,
        };
        let result = world.diplomat_city_choice(unit, &inputs);
        let frame: BTreeMap<_, _> = writes
            .split(',')
            .filter(|&write| write != "-")
            .map(|pair| {
                let (offset, value) = pair.split_once('=').unwrap();
                (
                    u32::from_str_radix(offset, 16).unwrap(),
                    u32::from_str_radix(value, 16).unwrap(),
                )
            })
            .collect();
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
        for call in calls.split(';').filter(|&call| call != "-") {
            let (kind, args) = call.split_once(':').unwrap();
            match kind {
                "advisor" => assert_eq!(numbers(args), [owner as i32], "{name}"),
                "goto" => {
                    // The native mission byte is an observation, not a Rust output.
                    assert_eq!(numbers(args), [unit as i32, mission, x, y], "{name}");
                    assert_eq!(mission, 0x53, "{name}");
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
        assert_eq!(result.goto, goto, "{name}");
        assert_eq!(result.disband, disband, "{name}");
        let target =
            (*stop == "51b242").then(|| (frame[&0x160] as usize, frame[&0x34].cast_signed()));
        assert_eq!(result.target, target, "{name}");
    }
}

#[test]
fn diplomat_whole_runtime_returns_match_the_original() {
    let rules = rules();
    let bytes = Bytes::of(&rules);
    assert!(WorldState::native_kind(&rules, DIPLOMAT as u8));
    let cases = cases(&rules);
    let rows = VECTORS.lines().filter(|line| !line.starts_with('#'));
    assert_eq!(cases.len(), rows.clone().count());
    for (case, expected) in cases.into_iter().zip(rows) {
        assert_envoy_return(&case.world, &rules, &bytes, case.unit, case.name, expected);
    }
}

#[test]
fn diplomat_native_step_carries_out_a_mission_in_an_empty_foreign_city() {
    let rules = rules();
    let Case {
        mut world, unit, ..
    } = cases(&rules)
        .into_iter()
        .find(|case| case.name == "untreatied-city-keep-goto")
        .unwrap();
    let owner = world.units[unit].owner;
    let city = world
        .cities
        .iter()
        .position(|city| (city.owner & 15) as u8 != owner)
        .unwrap();
    let original_owner = world.cities[city].owner;
    let direction = super::place_envoy_next_to_city(&mut world, unit, city);
    assert!(!world.take_step(&rules, None, owner, unit, direction));
    assert_eq!(world.cities[city].owner, original_owner);
    assert_eq!(world.native_ai.as_ref().unwrap().tally.diplomat_missions, 1);
}

fn numbers(values: &str) -> Vec<i32> {
    values
        .split(',')
        .map(|value| value.parse().unwrap())
        .collect()
}
