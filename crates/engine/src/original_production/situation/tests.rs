use super::*;

struct Row<'a>(std::str::SplitWhitespace<'a>);

impl<'a> Row<'a> {
    fn new(text: &'a str) -> Self {
        Self(text.split_whitespace())
    }

    fn take<T: TryFrom<i64>>(&mut self) -> T {
        self.0
            .next()
            .unwrap()
            .parse::<i64>()
            .unwrap()
            .try_into()
            .ok()
            .unwrap()
    }

    fn flag(&mut self) -> bool {
        self.take::<u8>() != 0
    }

    fn rest(self) -> Vec<i32> {
        self.0.map(|s| s.parse().unwrap()).collect()
    }

    fn finish(mut self) {
        assert!(self.0.next().is_none());
    }
}

fn totals(row: &mut Row<'_>) -> CityTotals {
    CityTotals {
        food: row.take(),
        settler_food: row.take(),
        settlers: row.take(),
        shields: row.take(),
        support: row.take(),
        trade: row.take(),
        trade_lost: row.take(),
        happy: row.take(),
        unhappy: row.take(),
        shield_row: row.take(),
    }
}

fn city(row: &mut Row<'_>) -> CitySlot {
    CitySlot {
        live: row.flag(),
        site: Site {
            x: row.take(),
            y: row.take(),
            landmass: row.take(),
        },
        owner: row.take(),
        founder: row.take(),
        size: row.take(),
        flags: row.take(),
        production: row.take(),
        shield_box: row.take(),
        shield_output: row.take(),
        buildings: row.take(),
    }
}

fn unit(row: &mut Row<'_>) -> UnitSlot {
    UnitSlot {
        live: row.flag(),
        owner: row.take(),
        kind: row.take(),
        landmass: row.take(),
        flags: row.take(),
        home: crate::home_of_byte(row.take()),
    }
}

fn list<T>(mut row: Row<'_>, element: impl Fn(&mut Row<'_>) -> T) -> Vec<T> {
    let count = row.take::<usize>();
    let result = (0..count).map(|_| element(&mut row)).collect();
    row.finish();
    result
}

fn replay(line: &str) {
    let mut groups = line.split(" | ");
    let label = groups.next().unwrap();
    let mut row = || Row::new(groups.next().unwrap());
    let mut common = row();
    let mut region = row();
    let treaties = std::array::from_fn(|_| region.take());
    let cities_on_landmass = std::array::from_fn(|_| region.take());
    region.finish();
    let cities = list(row(), city);
    let units = list(row(), unit);
    let mut types = row();
    let unit_types = native_rows(UnitType::default(), |_| UnitType {
        role: types.take(),
        flags: types.take(),
        prerequisite: types.take(),
        obsolete: types.take(),
        civ_mask: types.take(),
    });
    types.finish();
    let mut wonder_row = row();
    let wonders = std::array::from_fn(|_| Wonder {
        active_city: usize::try_from(wonder_row.take::<i32>()).ok(),
        works_for_owner: wonder_row.flag(),
        cost: wonder_row.take(),
    });
    wonder_row.finish();
    let mut notes = row();
    let plan_notes = std::array::from_fn(|_| PlanNote {
        kind: notes.take(),
        landmass: notes.take(),
    });
    notes.finish();
    let mut advances = row();
    let advance_knowers = std::array::from_fn(|i| if i < 100 { advances.take() } else { 0 });
    advances.finish();
    let situation = Situation::new(Inputs {
        scope: Scope::default(),
        cities: &cities,
        units: &units,
        unit_types: &unit_types,
        more_types: &[],
        wonders: &wonders,
        plan_notes: &plan_notes,
        advance_knowers: &advance_knowers,
        city_index: common.take(),
        map_width: common.take(),
        flat_map: common.flag(),
        human_mask: common.take(),
        game_flags: common.take(),
        food_per_citizen: common.take(),
        difficulty: common.take(),
        policy: common.take(),
        landmass_marked: common.flag(),
        aggression: common.take(),
        government: common.take(),
        owner_city_count: common.take(),
        recommendations: Recommendations {
            unit: common.flag(),
            improvement: common.flag(),
        },
        totals: totals(&mut common),
        treaties,
        cities_on_landmass,
    })
    .unwrap_or_else(|e| panic!("{label}: {e:?}"));
    common.finish();

    assert_eq!(
        [
            i32::from(situation.owner),
            i32::from(situation.landmass),
            i32::from(situation.at_war),
            situation.captured_by_people,
            situation.food_surplus,
            situation.productive_shields,
            situation.net_trade,
            i32::from(situation.wonder_under_way),
            situation.city_wonders,
            situation.civ_wonders,
            situation.mood as i32,
            situation.unit_recommendation.unwrap_or(-1),
            situation.improvement_recommendation.unwrap_or(-1),
        ]
        .as_slice(),
        row().rest(),
        "{label}: initial situation"
    );

    let mut ring_row = row();
    let ring = Ring {
        food_surplus: ring_row.take(),
        foreign_units: ring_row.take(),
    };
    ring_row.finish();
    let census = situation.census();
    let mut counts = row();
    assert_eq!(
        [
            census.barracks,
            census.airports,
            census.transporters,
            census.ports,
            census.palaces,
            census.largest_palace_city,
            census.own_ship_parts,
            census.foreign_human_ship_parts,
            census.own_same_production,
            census.own_same_with_more_output,
            census.foreign_same_production,
            census.other_local_wonders,
            census.own_units,
            census.flagged_settlers,
            census.homeless_settlers,
            census.city_slots_scanned as i32,
        ],
        std::array::from_fn(|_| counts.take()),
        "{label}: census"
    );
    assert_eq!(
        census.queued,
        native_rows(0, |_| counts.take()),
        "{label}: queues"
    );
    assert_eq!(
        census.present,
        native_rows(0, |_| counts.take()),
        "{label}: units"
    );
    assert_eq!(
        census.wonder_rivals,
        std::array::from_fn(|_| counts.take()),
        "{label}: wonder rivals"
    );
    counts.finish();

    let room = situation.room(ring);
    assert_eq!(
        [
            room.room_for_founder,
            room.nearest_own_city.unwrap_or(-1),
            room.defender_notes
        ]
        .as_slice(),
        row().rest(),
        "{label}: room"
    );

    let mut early = row();
    let expected_answer = early.take::<i32>();
    let answer = situation.early(&census, |kind| {
        assert_eq!(kind, early.take::<u8>(), "{label}: eligibility call order");
        early.flag()
    });
    assert_eq!(
        answer.map(i32::from).unwrap_or(-1),
        expected_answer,
        "{label}: early result"
    );
    early.finish();

    let mut stack_row = row();
    let stack = DefenceInputs {
        defenders: stack_row.take(),
        naval_attackers: stack_row.take(),
        transports: stack_row.take(),
        foreign_neighbour: stack_row.flag(),
    };
    stack_row.finish();
    let defence = row().rest();
    if answer.is_none() {
        let d = situation.defence(stack);
        assert_eq!(
            [
                i32::from(d.enemy_without_local_city),
                d.ships,
                d.wanted.unwrap_or(-1),
                d.shortage,
                d.serious_shortage,
            ]
            .as_slice(),
            defence,
            "{label}: defence"
        );
    } else {
        assert_eq!(defence, [-1], "{label}: defence ran after early return");
    }
    assert!(groups.next().is_none(), "{label}: trailing fixture fields");
}

#[test]
fn native_situation_replay() {
    let text =
        include_str!("../../../../../docs/evidence/original-production-situation-vectors.txt");
    let mut count = 0;
    for line in text.lines().filter(|l| !l.starts_with('#')) {
        replay(line);
        count += 1;
    }
    assert_eq!(count, 1536);
}

#[test]
fn native_situation_rejects_contexts_outside_the_slice() {
    let types = [UnitType::default(); UNIT_TYPES];
    let notes = [PlanNote::default(); PLAN_NOTES];
    let inputs = |scope| Inputs {
        scope,
        cities: &[],
        units: &[],
        unit_types: &types,
        more_types: &[],
        wonders: &[Wonder {
            active_city: None,
            works_for_owner: false,
            cost: 0,
        }; WONDERS],
        advance_knowers: &[0; ADVANCES],
        plan_notes: &notes,
        totals: CityTotals::default(),
        map_width: 40,
        flat_map: false,
        human_mask: 0,
        game_flags: 0,
        food_per_citizen: 2,
        difficulty: 0,
        city_index: 0,
        policy: 0,
        landmass_marked: false,
        aggression: 0,
        government: 0,
        owner_city_count: 0,
        treaties: [0; 8],
        cities_on_landmass: [0; 8],
        recommendations: Recommendations::default(),
    };
    for (scope, error) in [
        (
            Scope {
                network_game: true,
                ..Scope::default()
            },
            SituationError::NetworkGame,
        ),
        (
            Scope {
                several_maps: true,
                ..Scope::default()
            },
            SituationError::SeveralMaps,
        ),
        (
            Scope {
                space_race: true,
                ..Scope::default()
            },
            SituationError::SpaceRace,
        ),
    ] {
        assert_eq!(Situation::new(inputs(scope)).err(), Some(error));
    }
}
