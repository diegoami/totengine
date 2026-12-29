use super::*;
use std::{fmt::Debug, str::FromStr};

const VECTORS: &str =
    include_str!("../../../../../docs/evidence/original-production-eligibility-vectors.txt");

struct Row<'a>(std::str::SplitWhitespace<'a>);

impl<'a> Row<'a> {
    fn token(&mut self) -> &'a str {
        self.0.next().expect("missing vector field")
    }

    fn number<T: FromStr>(&mut self) -> T
    where
        T::Err: Debug,
    {
        self.token().parse().expect("invalid vector field")
    }

    fn bit(&mut self) -> bool {
        match self.token() {
            "0" => false,
            "1" => true,
            other => panic!("invalid bit {other}"),
        }
    }
}

#[test]
fn native_eligibility_replay() {
    let mut cases = 0;
    for line in VECTORS.lines().filter(|line| !line.starts_with('#')) {
        let mut row = Row(line.split_whitespace());
        let label = row.token();
        let query = row.token();
        let item = row.number();
        let expected = row.bit();
        let id = row.number();
        let human = row.bit();
        let government = row.number();
        let settings = Settings {
            road_multiplier: row.number(),
            scenario: row.bit(),
            scenario_flags: row.number(),
            player_civ: row.number(),
            ..Settings::default()
        };
        let has_city = row.bit();
        let city = CitySite {
            flags: row.number(),
            buildings: row.number(),
        };
        let advances = u128::from_str_radix(row.token(), 16).unwrap().to_le_bytes();
        let civ = Civ {
            id,
            human,
            government,
            advances: crate::tests_support::known(&advances[..13]),
            count: 100,
            active_wonders: row.number(),
        };
        let mut units = [UnitRule::default(); UNIT_TYPES];
        for _ in 0..row.number::<usize>() {
            let slot: usize = row.number();
            units[slot] = UnitRule {
                role: row.number(),
                domain: row.number(),
                moves: row.number(),
                attack: row.number(),
                defence: row.number(),
                prerequisite: row.number(),
                obsolete: row.number(),
                civ_mask: row.number(),
                forbidden_maps: row.number(),
            };
        }
        let mut item_advances = [-2; FIRST_WONDER + WONDERS];
        for _ in 0..row.number::<usize>() {
            let slot: usize = row.number();
            item_advances[slot] = row.number();
        }
        let mut wonder_places = [-1; WONDERS];
        for _ in 0..row.number::<usize>() {
            let slot: usize = row.number();
            wonder_places[slot] = row.number();
        }
        assert!(row.0.next().is_none(), "{label}: extra vector fields");
        let eligibility = Eligibility::new(
            Rules {
                units: &units,
                item_advances: &item_advances,
                wonder_places: &wonder_places,
            },
            civ,
            settings,
        )
        .unwrap();
        let site = has_city.then_some(city);
        let answer = match query {
            "U" => eligibility.unit(item, site),
            "I" => eligibility.improvement(item, site),
            "W" => eligibility.wonder(item),
            other => panic!("{label}: invalid vector query {other}"),
        };
        assert_eq!(answer, Ok(expected), "{label}");
        cases += 1;
    }
    assert!(cases >= 1000, "missing native cases");
}

#[test]
fn native_eligibility_refuses_unsupported_inputs() {
    let rules = || Rules {
        units: &[UnitRule {
            role: ATTACK,
            domain: LAND,
            moves: 0,
            attack: 0,
            defence: 0,
            prerequisite: -1,
            obsolete: -1,
            civ_mask: 0xff,
            forbidden_maps: 0,
        }; UNIT_TYPES],
        item_advances: &[-1; FIRST_WONDER + WONDERS],
        wonder_places: &[-1; WONDERS],
    };
    for (scope, error) in [
        (
            Scope {
                network_game: true,
                ..Scope::default()
            },
            EligibilityError::NetworkGame,
        ),
        (
            Scope {
                several_maps: true,
                ..Scope::default()
            },
            EligibilityError::SeveralMaps,
        ),
        (
            Scope {
                space_race: true,
                ..Scope::default()
            },
            EligibilityError::SpaceRace,
        ),
    ] {
        let result = Eligibility::new(
            rules(),
            Civ::default(),
            Settings {
                scope,
                ..Settings::default()
            },
        );
        assert_eq!(result.err(), Some(error));
    }
    let invalid_civ = Civ {
        id: 8,
        ..Civ::default()
    };
    let result = Eligibility::new(rules(), invalid_civ, Settings::default());
    assert_eq!(result.err(), Some(EligibilityError::InvalidCivilization));

    let eligibility = Eligibility::new(rules(), Civ::default(), Settings::default()).unwrap();
    assert_eq!(
        eligibility.unit(UNIT_TYPES, None),
        Err(EligibilityError::InvalidItem)
    );
    assert_eq!(eligibility.wonder(28), Err(EligibilityError::InvalidItem));
    assert_eq!(
        eligibility.improvement(68, None),
        Err(EligibilityError::InvalidItem)
    );
    assert_eq!(
        eligibility.improvement(0, None),
        Err(EligibilityError::InvalidItem)
    );
    for item in 36..=38 {
        assert_eq!(
            eligibility.improvement(item, None),
            Err(EligibilityError::SpaceRace)
        );
        assert_eq!(
            eligibility.improvement(item, Some(CitySite::default())),
            Err(EligibilityError::SpaceRace)
        );
    }
}
