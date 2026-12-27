use super::*;
use crate::capture::{remaining_population, PopulationInput};
use crate::combat::CrtRand;

pub(crate) fn rules(rows: &str) -> Rules {
    tot_kit::parse_rules(&format!("@COSMIC2\n{rows}\n"))
}

/// `rules` with these rows.
pub(crate) fn add(rules: &mut Rules, rows: &str) {
    let section = self::rules(rows).sections["COSMIC2"].clone();
    rules.sections.extend([("COSMIC2".to_string(), section)]);
}

/// Every context of `tools/totpp_battle_check.py`: the original with the library's own patches in it.
#[test]
fn native_battles_under_the_rows() {
    let mut parts = std::collections::BTreeMap::<String, usize>::new();
    let text = include_str!("../../../../docs/evidence/totpp-battle-vectors.txt");
    for line in text.lines().filter(|l| !l.starts_with('#')) {
        let (part, rest) = line.split_once(' ').unwrap();
        let (row, case) = rest.split_once(' ').unwrap();
        if part == "defence" {
            let values = row.split(',');
            let rows: Vec<String> = (FOLLOWED[3..].iter().zip(values))
                .map(|((name, _), v)| format!("{name}, {v}"))
                .collect();
            crate::combat::tests::replay_modifiers(case, Some(&rows.join("\n"))).unwrap();
            *parts.entry(part.to_string()).or_default() += 1;
            continue;
        }
        let row: i64 = row.parse().unwrap();
        match part {
            "loss" => crate::losses::tests::replay(case, Some(row)),
            "city" => crate::combat::tests::replay_city_loss(case, Some(row)),
            _ => captured(case, row),
        }
        *parts.entry(format!("{part} {row}")).or_default() += 1;
    }
    let parts: Vec<_> = parts.iter().map(|(k, n)| (k.as_str(), *n)).collect();
    let (losses, cities, captures) = ([60, 540], [144; 3], [216; 3]);
    assert_eq!(
        parts,
        [
            ("capture 0", captures[0]),
            ("capture 1", captures[1]),
            ("capture 2", captures[2]),
            ("city 0", cities[0]),
            ("city 1", cities[1]),
            ("city 2", cities[2]),
            ("defence", 1000),
            ("loss 0", losses[0]),
            ("loss 1", losses[1]),
        ]
    );
}

/// The population part of a capture (`0x53da34`), as [`WorldState::capture_city`] puts it together.
fn captured(case: &str, row: i64) {
    let v: Vec<i64> = case.split(' ').map(|s| s.parse().unwrap()).collect();
    let mut w = crate::boot(&crate::tests_support::synthetic_save(), 1);
    w.corrections |= SCENARIO_RULES;
    let rules = rules(&format!("CityPopulationLossCapture, {row}"));
    let mut rng = CrtRand::new(v[5] as u32);
    let size = v[0] as u16;
    let left = remaining_population(
        PopulationInput {
            size,
            recapture: v[1] != 0,
            humans: v[2] as u8,
            known_to: v[3] as u8,
            new_rank: v[4] as u8,
            old_owner: 5,
            new_owner: 6,
            reference_rank: 3,
        },
        &mut rng,
    );
    let left = w.size_left_by_capture(&rules, size, left);
    assert_eq!((left, rng.state()), (v[6] as u16, v[7] as u32), "{case}");
}

/// The names are read in any case, the first of two rows counts, and a value may be written in bits.
#[test]
fn rows_are_read_as_the_library_reads_them() {
    let r = rules("nostackkills, 1\nCityPopulationLossCapture, 1\nCityPopulationLossCapture, 2\nPlayableTribes, 0b00000110\nNamed");
    assert_eq!(r.cosmic2("NoStackKills"), Some(1));
    assert_eq!(r.cosmic2("CityPopulationLossCapture"), Some(1));
    assert_eq!(r.cosmic2("PlayableTribes"), Some(6));
    assert_eq!((r.cosmic2("Named"), r.cosmic2("Unnamed")), (None, None));
    assert_eq!(asked(&r), ["NoStackKills", "CityPopulationLossCapture"]);
    // Values that ask for what the original does anyway.
    let plain = rules("NoStackKills, 0\nCityPopulationLossAttack, 0\nCityPopulationLossCapture, 3\nRoadMultiplier, 1, 3");
    assert!(asked(&plain).is_empty());
    assert!(asked(&tot_kit::parse_rules("@UNITS\n")).is_empty());
}

/// A game that has not asked for the correction plays the same rules file as before.
#[test]
fn a_game_without_the_correction_follows_no_row() {
    let r = rules("NoStackKills, 1\nCityPopulationLossAttack, 1\nCityPopulationLossCapture, 1");
    let mut w = crate::boot(&crate::tests_support::synthetic_save(), 1);
    assert!(!w.dies_alone(&r));
    assert_eq!(
        (w.size_after_attack(&r, 5), w.size_left_by_capture(&r, 5, 4)),
        (4, 4)
    );
    w.corrections |= SCENARIO_RULES;
    assert!(w.dies_alone(&r));
    assert_eq!(
        (w.size_after_attack(&r, 5), w.size_left_by_capture(&r, 5, 4)),
        (5, 5)
    );
}

/// Which movement rows are named in the start box: those that change what a step costs, whatever the parts of a move.
#[test]
fn the_movement_rows_that_differ_are_asked_for() {
    let under = |cosmic: u32, rows: &str| {
        asked(&tot_kit::parse_rules(&format!(
            "@COSMIC\n{cosmic}\n\n@COSMIC2\n{rows}\n"
        )))
    };
    let rome = "RoadMultiplier, 1, 3\nRailroadMultiplier, 1, 5\nRiverMultiplier, 1, 3\nAlpineMultiplier, 1, 3";
    assert_eq!(under(3, rome), ["RailroadMultiplier"]);
    let bronze = "MovementMultipliers, 1\nRailroadMultiplier, 1\nRiverMultiplier, 4";
    assert_eq!(under(4, bronze), ["RailroadMultiplier"]);
    let caesar =
        "MovementMultipliers, 1\nRailroadMultiplier, 8\nRiverMultiplier, 0\nAlpineMultiplier, 0";
    assert_eq!(under(4, caesar), ["RailroadMultiplier", "RiverMultiplier"]);
    assert!(under(3, "RoadMultiplier, 1, 3\nRailroadMultiplier, 1, -1").is_empty());
    assert_eq!(under(2, "RoadMultiplier, 1, 3"), ["RoadMultiplier"]);
}
