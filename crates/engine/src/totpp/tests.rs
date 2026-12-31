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
            crate::combat::tests::replay_modifiers(case, Some(&rows.join("\n")), 0, "10").unwrap();
            *parts.entry(part.to_string()).or_default() += 1;
            continue;
        }
        let row: i64 = row.parse().unwrap();
        match part {
            "loss" => drop(crate::losses::tests::replay(case, Some(row), 0)),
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
    assert!(!w.carries_over(&rules("ProductionCarryOver, 1"), Item::Unit));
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

/// Every context of `tools/totpp_production_check.py`: caravans, what is left of the shields, the workshop's veterans, and
/// the city whose production was bought.
#[test]
fn native_production_and_trade_under_the_rows() {
    let mut parts = std::collections::BTreeMap::<&str, usize>::new();
    let text = include_str!("../../../../docs/evidence/totpp-production-vectors.txt");
    let written = |name: &str, row: &str| match row {
        "-" => String::new(),
        row => format!("{name}, {}\n", row.replace(',', ", ")),
    };
    let world = || {
        let mut w = crate::boot(&crate::tests_support::synthetic_save(), 1);
        w.corrections |= SCENARIO_PRODUCTION;
        w
    };
    for line in text.lines().filter(|l| !l.starts_with('#')) {
        let f: Vec<&str> = line.split(' ').collect();
        *parts.entry(f[0]).or_default() += 1;
        match f[0] {
            "trade" => {
                let (gold, science) = f[1].split_once(',').unwrap();
                let rows = written("TradeGoldMultiplier", gold)
                    + &written("TradeScienceMultiplier", science);
                let case = line.splitn(3, ' ').nth(2).unwrap();
                crate::trade_route::tests::replay(case, Some(&rows));
            }
            "carry" => {
                let item = match f[2] {
                    "unit" => Item::Unit,
                    "improvement" => Item::Improvement,
                    _ => Item::Wonder,
                };
                let stays =
                    world().carries_over(&rules(&written("ProductionCarryOver", f[1])), item);
                assert_eq!(if stays { f[3] } else { "0" }, f[4], "{line}");
            }
            "veteran" => {
                let stays = world().renews_veterans(&rules(&written("LWPreserveVeterancy", f[1])));
                assert_eq!(f[2] == "1" && stays, f[3] == "1", "{line}");
            }
            _ => {
                let bits = |text| u32::from_str_radix(text, 16).unwrap();
                assert_eq!(bits(f[2]) & BOUGHT, 0, "{line}");
            }
        }
    }
    let parts: Vec<_> = parts.into_iter().collect();
    assert_eq!(
        parts,
        [("bought", 4), ("carry", 56), ("trade", 400), ("veteran", 8)]
    );
}

/// `AICapitalizationLimit` and `ImpassableAir`, as `tools/totpp_limits_check.py` found them.
#[test]
fn limits_and_closed_air() {
    let world = |part| {
        let mut w = crate::boot(&crate::tests_support::synthetic_save(), 1);
        w.corrections |= part;
        w
    };
    let limit = |part, rows: &str| world(part).unit_limit(&rules(rows));
    assert_eq!(limit(SCENARIO_LIMITS, "AICapitalizationLimit, 1200"), 1200);
    assert_eq!(limit(SCENARIO_LIMITS, "AICapitalizationLimit, 0"), 0);
    assert_eq!(limit(SCENARIO_LIMITS, ""), 512);
    assert_eq!(limit(0, "AICapitalizationLimit, 1200"), 512);
    let types = "@UNITS\nMan, nil, 0, 1., 0, 1a, 1d, 1h, 1f, 1, 0, 1, nil, 0\n\
        Plane, nil, 1, 9., 1, 1a, 1d, 1h, 1f, 1, 0, 3, nil, 0\nShip, nil, 2, 3., 0, 1a, 1d, 1h, 1f, 1, 0, 2, nil, 0\n";
    let ground =
        "@TERRAIN\n".to_string() + &"Ground,1,2,1,1,0,no,0,0,0,no,0,0,0,no,yes\n".repeat(16);
    for (part, row, closed) in [
        (SCENARIO_LIMITS, 1, [true, true, true]),
        (SCENARIO_LIMITS, 0, [true, false, true]),
        (0, 1, [true, false, true]),
    ] {
        let r = tot_kit::parse_rules(&format!(
            "{types}\n{ground}\n@COSMIC2\nImpassableAir, {row}\n"
        ));
        let mut w = world(part);
        let to = (0, 0);
        assert!(w.map.stored_index(0, 0).is_some());
        let shut = [0, 1, 2].map(|kind| {
            w.units[0].type_id = kind;
            w.closed_to(&r, 0, to)
        });
        assert_eq!(shut, closed, "{part} {row}");
    }
}

/// Whom the author lets a person play: told, not enforced.
#[test]
fn levels_are_meant_when_the_rules_name_some() {
    let meant = |row: &str| meant_difficulties(&rules(&format!("PlayableDifficulties, {row}")));
    assert_eq!(meant("0b111000"), Some(0b11_1000));
    assert_eq!(meant("0b111111"), None);
    assert_eq!(meant("0"), None);
    assert_eq!(meant_difficulties(&rules("Named")), None);
}

#[test]
fn the_civs_an_author_means() {
    let meant = |row: &str| meant_for_people(&rules(&format!("PlayableTribes, {row}")));
    assert_eq!(meant("0b00000010"), Some(2));
    assert_eq!(meant("0b01000000"), Some(64));
    assert_eq!(
        (meant("0b11111111"), meant("0b11111110"), meant("0")),
        (None, None, None)
    );
    assert_eq!(meant_for_people(&rules("NoStackKills, 1")), None);
}
