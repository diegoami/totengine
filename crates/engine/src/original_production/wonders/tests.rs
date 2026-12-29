use super::*;
use std::{fmt::Debug, str::FromStr};

const VECTORS: &str =
    include_str!("../../../../../docs/evidence/original-production-wonders-vectors.txt");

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

    fn best(&mut self) -> Best {
        let choice = self.number();
        let choice_score = self.number();
        let improvement = self.number();
        let improvement_score = self.number();
        let has_points = self.bit();
        let points = self.number();
        Best {
            choice,
            choice_score,
            improvement,
            improvement_score,
            wonder_points: has_points.then_some(points),
        }
    }
}

#[test]
fn native_wonders_replay() {
    let mut cases = 0;
    for line in VECTORS.lines().filter(|line| !line.starts_with('#')) {
        let mut row = Row(line.split_whitespace());
        let label = row.token();
        let owner = row.number();
        let human_mask = row.number();
        let first_human = row.number();
        let strongest_civ = row.number();
        let difficulty = row.number();
        let turn = row.number();
        let leader = Leader {
            aggression: row.number(),
            expansion: row.number(),
            civilization: row.number(),
        };
        let knows_advance_15 = row.bit();
        let advance_73_knowers = row.number();
        let galley_types = std::array::from_fn(|_| row.number());
        let human_group_minimum = std::array::from_fn(|_| row.number());
        let city = City {
            production: row.number(),
            size: row.number(),
            flags: row.number(),
            buildings: row.number(),
            shield_box: row.number(),
            shield_row: row.number(),
            production_strength: row.number(),
            net_trade: row.number(),
            cached_shields: row.number(),
            wonders: row.number(),
            wonder_under_way: row.bit(),
        };
        let situation = Situation {
            landmass_flags: row.number(),
            cities_on_landmass: row.number(),
            city_size_sum_on_landmass: row.number(),
            policy: row.number(),
            at_war: row.bit(),
            other_local_wonders: row.number(),
            foreign_units: row.number(),
            foreign_same_production: row.number(),
            own_same_with_more_output: row.number(),
            serious_defender_shortage: row.number(),
            best_production_strength: row.number(),
            civ_wonders: row.number(),
            barracks_on_landmass: row.number(),
            owned_sea_units: row.number(),
        };
        let best = row.best();
        let civs = std::array::from_fn(|_| Civilization {
            cities: row.number(),
            known_advance_count: row.number(),
            government: row.number(),
            gold: row.number(),
            wonder_groups: std::array::from_fn(|_| row.number()),
            government_score: row.number(),
            reputation: row.number(),
            military_strength: row.number(),
            knows_advance_73: row.bit(),
            rank: row.number(),
            owner_treaty: row.number(),
        });
        let mut stray_rivalry = [StrayRivalry::Undefined; WONDERS];
        let wonders = std::array::from_fn(|index| {
            let wonder = Wonder {
                eligible: row.bit(),
                unbuilt: row.bit(),
                obsolete: row.bit(),
                cost: row.number(),
                required_advance: row.number(),
                required_advance_knowers: row.number(),
                human_building: row.bit(),
                rivalry: row.number(),
            };
            let stray: i16 = row.number();
            if stray != -1 {
                stray_rivalry[index] = StrayRivalry::Defined(stray.try_into().unwrap());
            }
            wonder
        });
        let input = Inputs {
            scope: Scope::default(),
            city,
            situation,
            leader,
            owner,
            human_mask,
            first_human,
            strongest_civ,
            difficulty,
            turn,
            knows_advance_15,
            advance_73_knowers,
            galley_types,
            civs: &civs,
            human_group_minimum,
            wonders: &wonders,
            stray_rivalry: &stray_rivalry,
        };
        assert_eq!(row.token(), "|", "{label}");
        let mut expected = [None; WONDERS];
        for _ in 0..row.number::<usize>() {
            let index: usize = row.number();
            expected[index] = Some(CandidateScore {
                raw_points: row.number(),
                raw_marked: row.bit(),
                marked: row.bit(),
                weighted_score: row.number(),
            });
        }
        assert_eq!(row.token(), "|", "{label}");
        let expected_best = row.best();
        assert!(row.0.next().is_none(), "{label}: extra vector fields");
        let outcome = score(&input, best).unwrap();
        for (index, lifted) in expected.iter().enumerate() {
            assert_eq!(outcome.candidates[index], *lifted, "{label} slot {index}");
        }
        assert_eq!(outcome.best, expected_best, "{label}: bests");
        cases += 1;
    }
    assert!(cases >= 1000, "missing native cases");
}

#[test]
fn native_wonders_prefers_raw_points_after_the_first_winner() {
    let candidate = |raw_points, weighted_score| CandidateScore {
        raw_points,
        raw_marked: false,
        marked: false,
        weighted_score,
    };
    let mut best = Best {
        choice: -2,
        choice_score: 10,
        improvement: -3,
        improvement_score: 15,
        wonder_points: None,
    };
    best.consider(40, candidate(5, 15));
    assert_eq!(best.improvement, -3);
    best.consider(40, candidate(5, 12));
    assert_eq!(
        best,
        Best {
            choice: -2,
            choice_score: 10,
            improvement: -40,
            improvement_score: 12,
            wonder_points: None,
        }
    );
    best.consider(41, candidate(6, 9));
    best.consider(42, candidate(5, 80));
    best.consider(43, candidate(5, -12));
    assert_eq!(
        best,
        Best {
            choice: -42,
            choice_score: 9,
            improvement: -42,
            improvement_score: 9,
            wonder_points: Some(5),
        }
    );
}

fn input<'a>(
    civs: &'a [Civilization; 8],
    wonders: &'a [Wonder; WONDERS],
    stray_rivalry: &'a [StrayRivalry; WONDERS],
) -> Inputs<'a> {
    Inputs {
        scope: Scope::default(),
        city: City {
            production: 8,
            size: 5,
            shield_row: 10,
            ..City::default()
        },
        situation: Situation {
            cities_on_landmass: 5,
            ..Situation::default()
        },
        leader: Leader::default(),
        owner: 2,
        human_mask: 2,
        first_human: 1,
        strongest_civ: 1,
        difficulty: 3,
        turn: 8,
        knows_advance_15: false,
        advance_73_knowers: 0,
        galley_types: [0; 2],
        civs,
        human_group_minimum: [0; 4],
        wonders,
        stray_rivalry,
    }
}

#[test]
fn native_wonders_undefined_rivalry_and_scope() {
    let civs = [Civilization::default(); 8];
    let mut wonders = [Wonder::default(); WONDERS];
    wonders[0].eligible = true;
    let undefined = [StrayRivalry::Undefined; WONDERS];
    let defined = [StrayRivalry::Defined(4); WONDERS];
    let mut ordinary = input(&civs, &wonders, &undefined);
    let fallback = score(&ordinary, Best::default()).unwrap().candidates[0].unwrap();
    let carried = score(&input(&civs, &wonders, &defined), Best::default())
        .unwrap()
        .candidates[0]
        .unwrap();
    assert_eq!(carried.raw_points, 2 * fallback.raw_points + 1);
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
        ordinary.scope = scope;
        assert_eq!(score(&ordinary, Best::default()), Err(error));
    }
    ordinary.scope = Scope::default();
    // A city at work on a part of a ship is a city like others.
    ordinary.city.production = -36;
    assert!(score(&ordinary, Best::default()).is_ok());
    ordinary.city.production = -68;
    assert_eq!(score(&ordinary, Best::default()), Err(Error::InvalidFacts));
}

#[test]
fn live_overlap_counter_resets_only_when_wonder_twelve_scores() {
    let civs = [Civilization::default(); 8];
    let zero = [StrayRivalry::Defined(0); WONDERS];
    // The early defender loop exhausted at -1. The native naval-unit
    // count for wonder 12 sets the low counter byte to 80 before rivalry.
    let exhausted = [StrayRivalry::TypeCounter {
        before: 255,
        after: 80,
    }; WONDERS];
    for resets in [false, true] {
        let mut wonders = [Wonder::default(); WONDERS];
        wonders[0].eligible = true;
        wonders[12].eligible = resets;
        wonders[13].eligible = true;
        let plain = score(&input(&civs, &wonders, &zero), Best::default())
            .unwrap()
            .candidates;
        let carried = score(&input(&civs, &wonders, &exhausted), Best::default())
            .unwrap()
            .candidates;
        let points =
            |scores: &[Option<CandidateScore>], index: usize| scores[index].unwrap().raw_points;
        assert_eq!(points(&carried, 0), 2 * points(&plain, 0) + 1);
        if resets {
            assert_eq!(points(&carried, 12), points(&plain, 12));
            assert_eq!(points(&carried, 13), points(&plain, 13));
        } else {
            assert_eq!(points(&carried, 13), 2 * points(&plain, 13) + 1);
        }
    }
}
