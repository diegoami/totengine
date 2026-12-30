//! Land units with the role of a transport whose Go To is broken off beside somebody else's square: campaign positions,
//! changed so. The original supplies the results (`tools/ai_porter_whole_check.py`).

use super::land_whole::{
    campaign_candidates, engine_row, export_rules, export_slots, export_world,
};
use super::{begin_untalked, rules_text, Bytes};
use crate::goto::GOTO;
use crate::{native_ai, odd_rules, WorldState};
use std::io::Write;
use tot_kit::Rules;

const VECTORS: &str = include_str!("../../../../../docs/evidence/ai-porter-whole-vectors.txt");
const SEEDS: u32 = 8;
const PER_SEED: usize = 40;

/// Every land kind of the roles 0 and 1 carries.
fn rules() -> Rules {
    let mut rules = String::new();
    for line in rules_text().lines() {
        let mut cells: Vec<&str> = line.split(',').collect();
        if cells.len() == 14 && cells[2].trim() == "0" && matches!(cells[11].trim(), "0" | "1") {
            cells[11] = " 4";
        }
        rules.push_str(&cells.join(","));
        rules.push('\n');
    }
    tot_kit::parse_rules(&rules)
}

/// A square beside the unit that somebody else holds.
fn held_beside(w: &WorldState, unit: usize) -> Option<(u16, u16)> {
    let u = &w.units[unit];
    crate::movement::NEIGHBOURS.iter().find_map(|&(dx, dy)| {
        let at = w.offset_tile(u.x, u.y, dx, dy)?;
        let units = (w.units.iter()).filter(|o| o.id != 0 && (o.x, o.y) == at);
        let cities = (w.cities.iter()).filter(|c| c.city_id != 0 && (c.x, c.y) == at);
        let mut owners = (units.map(|o| o.owner)).chain(cities.map(|c| (c.owner & 15) as u8));
        owners.any(|owner| owner != u.owner).then_some(at)
    })
}

fn cases(rules: &Rules) -> Vec<(u32, WorldState, usize)> {
    let mut cases = Vec::new();
    for seed in 1..=SEEDS {
        let mut of_seed = Vec::new();
        let worlds = campaign_candidates(
            seed,
            &super::rules(),
            (20..=158).step_by(6),
            |rules, kind| {
                WorldState::native_kind(rules, kind)
                    && matches!(rules.unit_role(usize::from(kind)), Some(0 | 1))
            },
        );
        for (world, slots) in worlds {
            for slot in slots {
                let Some(at) = held_beside(&world, slot) else {
                    continue;
                };
                let mut w = world.clone();
                let u = w.units[slot].clone();
                // One more in the stack, for the original asks for two.
                w.spawn_unit(rules, u.type_id.into(), u.owner, u.x, u.y);
                (w.units[slot].orders, w.units[slot].goto) = (GOTO, Some(at));
                w.corrections |= native_ai::EVERY_LAND_ROLE | odd_rules::ODD_RULES;
                begin_untalked(&mut w, rules, u.owner, |kind| w_admits(rules, kind));
                of_seed.push((seed, w, slot));
            }
        }
        let step = of_seed.len().div_ceil(PER_SEED).max(1);
        cases.extend(of_seed.into_iter().step_by(step));
    }
    cases
}

fn w_admits(rules: &Rules, kind: u8) -> bool {
    native_ai::admits(rules, native_ai::EVERY_LAND_ROLE, kind)
}

#[test]
#[ignore = "native oracle input export, invoked by tools/ai_porter_whole_check.py"]
fn export_porter_whole_cases() {
    let rules = rules();
    let path = std::env::var_os("TOTENGINE_PORTER_EXPORT").expect("scratch overlay path");
    let mut out = std::io::BufWriter::new(std::fs::File::create(path).unwrap());
    export_rules(&mut out, &rules);
    for (seed, world, slot) in cases(&rules) {
        writeln!(out, "world {}", world.units.len()).unwrap();
        export_world(&mut out, &world, &rules);
        export_slots(&mut out, &world, seed, vec![slot]);
    }
    out.flush().unwrap();
}

#[test]
fn native_porter_whole() {
    let rules = rules();
    let bytes = Bytes::of(&rules);
    let mut vectors = VECTORS.lines().filter(|line| !line.starts_with('#'));
    let (mut count, mut wrong) = (0, Vec::new());
    for (seed, world, slot) in cases(&rules) {
        let expected = vectors.next().expect("a native row for each case");
        let actual = format!(
            "{seed}/{}:{slot} {}",
            world.turn,
            engine_row(&world, &rules, &bytes, slot)
        );
        let (record, rest) = expected.split_once(" | ").unwrap();
        let (_calls, effects) = rest.split_once(" | ").unwrap();
        if format!("{record} | {effects}") != actual {
            wrong.push(format!("native {record} | {effects}\nours   {actual}"));
        }
        count += 1;
    }
    assert_eq!(vectors.next(), None);
    assert!(
        wrong.is_empty(),
        "{} of {count}\n{}",
        wrong.len(),
        wrong[..wrong.len().min(8)].join("\n")
    );
    assert!(count > 200, "{count}");
}
