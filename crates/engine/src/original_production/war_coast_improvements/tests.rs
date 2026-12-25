use super::*;
use std::{fmt::Debug, str::FromStr};

const VECTORS: &str =
    include_str!("../../../../../docs/evidence/original-production-war-coast-vectors.txt");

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
fn native_war_coast_replay() {
    let mut cases = 0;
    let mut ties = 0;
    for line in VECTORS.lines().filter(|line| !line.starts_with('#')) {
        let mut row = Row(line.split_whitespace());
        let label = row.token();
        let flags = row.number();
        let buildings = row.number();
        let mood: u8 = row.number();
        let weighted_ocean_tiles = row.number();
        let food_surplus = row.number();
        let shields = row.number();
        let shield_support = row.number();
        let _focal_city_size: i8 = row.number();
        let city = City {
            flags,
            buildings,
            in_disorder: mood >= 2,
            weighted_ocean_tiles,
            food_surplus,
            shields,
            shield_support,
            inherited_city_size: row.number(),
            touches_sea_one: row.bit(),
            nearest_port_distance: row.number(),
            local_ship_weight: row.number(),
        };
        let region = Region {
            cities: row.number(),
            policy: row.number(),
            marked: row.bit(),
            airports: row.number(),
            transporters: row.number(),
            ports: row.number(),
        };
        let mut input = Inputs {
            city,
            region,
            owner: row.number(),
            human_mask: row.number(),
            leading_human: row.number(),
            at_war: row.bit(),
            leader_aggression: row.number(),
            leader_civilization: row.number(),
            advance_zero_known: row.bit(),
            game_family: row.number(),
            ..Inputs::default()
        };
        let _pending_barracks: i32 = row.number();
        let _shakespeare = row.bit();
        for civ in &mut input.civs {
            *civ = CivThreat {
                aircraft: std::array::from_fn(|_| row.number()),
                ships: std::array::from_fn(|_| row.number()),
                reputation: row.number(),
                treaty_from_owner: row.number(),
                treaty_to_owner: row.number(),
            };
        }
        assert_eq!(row.token(), "|", "{label}");
        let mut previous_item = 0;
        let mut best = (999, 999);
        for _ in 0..row.number::<usize>() {
            let item = row.number();
            let raw = WarCoastPoints {
                points: row.number(),
                marked: row.bit(),
            };
            assert_eq!(
                points(Request::Improvement(item), &input),
                Ok(raw),
                "{label} item {item}"
            );

            // These are the original's weighted scores. The weighting itself
            // belongs to the home-improvement slice. An equal score must leave
            // the earlier item in both native best slots.
            let weighted: i32 = row.number();
            assert!(item > previous_item, "{label}: native item order");
            previous_item = item;
            if weighted < best.1 {
                best = (-i32::from(item), weighted);
            } else if weighted == best.1 {
                ties += 1;
            }
        }
        assert_eq!(row.token(), "|", "{label}");
        let choice: (i32, i32) = (row.number(), row.number());
        let improvement: (i32, i32) = (row.number(), row.number());
        assert_eq!(choice, best, "{label}: native overall best");
        assert_eq!(improvement, best, "{label}: native best improvement");
        assert!(row.0.next().is_none(), "{label}: extra vector fields");
        cases += 1;
    }
    assert!(cases >= 1000, "missing native cases");
    assert!(ties > 0, "no native strict-tie controls");
}

#[test]
fn native_war_coast_refuses_unsupported_inputs() {
    let defaults = Inputs::default();
    assert_eq!(
        points(Request::PlayerPreferences, &defaults),
        Err(Error::PlayerPreferences)
    );
    for item in 36..=38 {
        assert_eq!(
            points(Request::Improvement(item), &defaults),
            Err(Error::SpaceRace)
        );
    }
    for item in [0, 26, 29, 33, 40] {
        assert_eq!(
            points(Request::Improvement(item), &defaults),
            Err(Error::OtherImprovement)
        );
    }
    for (scope, error) in [
        (
            Scope {
                network_game: true,
                ..Scope::default()
            },
            Error::NetworkGame,
        ),
        (
            Scope {
                several_maps: true,
                ..Scope::default()
            },
            Error::SeveralMaps,
        ),
        (
            Scope {
                space_race: true,
                ..Scope::default()
            },
            Error::SpaceRace,
        ),
    ] {
        let input = Inputs { scope, ..defaults };
        assert_eq!(points(Request::Improvement(27), &input), Err(error));
    }
    for input in [
        Inputs {
            owner: 8,
            ..defaults
        },
        Inputs {
            leading_human: 8,
            ..defaults
        },
    ] {
        assert_eq!(
            points(Request::Improvement(27), &input),
            Err(Error::InvalidCivilization)
        );
    }
}
