use super::*;

struct Numbers<'a>(std::str::SplitWhitespace<'a>);

impl<'a> Numbers<'a> {
    fn new(line: &'a str) -> Self {
        Self(line.split_whitespace())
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

    fn done(mut self) {
        assert!(self.0.next().is_none());
    }

    fn choices(&mut self) -> Choices {
        Choices {
            item: self.take(),
            score: self.take(),
            best_unit: self.take(),
            best_unit_score: self.take(),
        }
    }
}

fn replay(line: &str) -> (usize, bool) {
    let mut groups = line.split(" | ");
    let label = groups.next().unwrap();
    let mut group = || Numbers::new(groups.next().unwrap());
    let mut common = group();
    let mut rules = group();
    let mut census = group();
    let mut calls = group();
    let mut expected = group();
    let mut final_choices = group();
    assert!(groups.next().is_none());

    let mut types = [UnitRule::default(); UNIT_TYPES];
    for _ in 0..rules.take::<usize>() {
        let id = rules.take::<usize>();
        types[id] = UnitRule {
            role: rules.take(),
            domain: rules.take(),
            attack: rules.take(),
            defence: rules.take(),
            moves: rules.take(),
            cost: rules.take(),
            hits: rules.take(),
            firepower: rules.take(),
            flags: rules.take(),
        };
    }
    rules.done();
    let mut counts = [UnitCount::default(); UNIT_TYPES];
    for _ in 0..census.take::<usize>() {
        let id = census.take::<usize>();
        counts[id] = UnitCount {
            local_queued: census.take(),
            local_present: census.take(),
            global_queued: census.take(),
            global_active: census.take(),
        };
    }
    census.done();
    let city = City {
        size: common.take(),
        flags: common.take(),
        buildings: common.take(),
        pyramids_active: common.flag(),
    };
    let land = Land {
        policy: common.take(),
        cities: common.take(),
        military: common.take(),
        tiles: common.take(),
        marks: common.take(),
        at_war: common.flag(),
        enemy_without_local_city: common.flag(),
        room_for_founder: common.take(),
    };
    let defence = Defence {
        shortage: common.take(),
        serious_shortage: common.take(),
        defender_notes: common.take(),
        mood: common.take(),
    };
    let economy = Economy {
        food_surplus: common.take(),
        settler_food: common.take(),
        settlers: common.take(),
        shields: common.take(),
        support: common.take(),
        supported_units: common.take(),
    };
    let leader = Leader {
        aggression: common.take(),
        expansion: common.take(),
        civilization: common.take(),
    };
    let sea = Sea {
        id: common.take(),
        touches_landmasses: common.take(),
        tiles: common.take(),
    };
    let opponent_air = OpponentAir {
        active: std::array::from_fn(|_| common.take()),
        type_41_active: common.take(),
        treaty_bit_4: common.flag(),
    };
    let known = KnownAdvances {
        type_3: common.flag(),
        type_5: common.flag(),
        type_16: common.flag(),
        type_17: common.flag(),
        type_18: common.flag(),
        type_19: common.flag(),
        type_43: common.flag(),
    };
    let input = Inputs {
        scope: Scope::default(),
        city,
        land,
        defence,
        economy,
        leader,
        sea,
        opponent_air,
        known,
        starting_choices: common.choices(),
        types: &types,
        counts: &counts,
        military_units: common.take(),
        unit_limit: 512,
        own_units: common.take(),
        flagged_settlers: common.take(),
        homeless_settlers: common.take(),
        government: common.take(),
        human: common.flag(),
        human_defence_preference: common.flag(),
        civ_support_flag: common.flag(),
        game_variant: common.take(),
        combat_option: common.flag(),
        naval_game_flag: common.flag(),
        movement_multiplier: NonZeroU8::new(common.take()).unwrap(),
    };
    common.done();
    let mut calls_left = calls.take::<usize>();
    let mut traces_left = expected.take::<usize>();
    let mut scored = 0;
    let actual = score_units(
        &input,
        |slot| {
            assert_ne!(
                calls_left, 0,
                "{label}: unexpected eligibility query for type {slot}"
            );
            calls_left -= 1;
            assert_eq!(
                slot,
                calls.take::<usize>(),
                "{label}: unit eligibility order"
            );
            calls.flag()
        },
        |slot, trace| {
            assert_ne!(traces_left, 0, "{label}: unexpected trace for type {slot}");
            traces_left -= 1;
            assert_eq!(slot, expected.take::<usize>(), "{label}: trace order");
            let mask = expected.take::<u8>();
            let mut point = |stage: u8| (mask & (1 << stage) != 0).then(|| expected.take::<i32>());
            assert_eq!(
                trace,
                CandidateSeams {
                    counting: mask & 1 != 0,
                    counted: point(1),
                    adjusted: point(2),
                    before_price: point(3),
                    priced: point(4),
                    score: point(5)
                },
                "{label} type {slot}"
            );
            scored += usize::from(trace.score.is_some());
        },
    )
    .unwrap_or_else(|error| panic!("{label}: {error:?}"));
    assert_eq!(calls_left, 0, "{label}: missing eligibility queries");
    calls.done();
    assert_eq!(traces_left, 0, "{label}: missing candidate traces");
    expected.done();
    assert_eq!(
        actual.choices,
        final_choices.choices(),
        "{label}: outgoing choice slots"
    );
    assert_eq!(
        actual.returns_early,
        final_choices.flag(),
        "{label}: early return"
    );
    final_choices.done();
    (scored, actual.returns_early)
}

#[test]
fn native_production_units_replay() {
    const VECTORS: &str =
        include_str!("../../../../../docs/evidence/original-production-units-vectors.txt");
    let mut contexts = 0;
    let mut candidates = 0;
    let mut capped = 0;
    for line in VECTORS.lines().filter(|line| !line.starts_with('#')) {
        let (scored, returns_early) = replay(line);
        contexts += 1;
        candidates += scored;
        capped += usize::from(returns_early);
    }
    assert_eq!(contexts, 1536);
    assert!(candidates > 1000);
    assert_eq!(capped, 32);
}

#[test]
fn native_production_units_refuse_unsupported_scope() {
    let mut input = Inputs {
        scope: Scope::default(),
        city: City::default(),
        land: Land::default(),
        defence: Defence::default(),
        economy: Economy::default(),
        leader: Leader::default(),
        sea: Sea::default(),
        opponent_air: OpponentAir::default(),
        known: KnownAdvances::default(),
        starting_choices: Choices {
            item: 999,
            score: 999,
            best_unit: 999,
            best_unit_score: 999,
        },
        types: &[UnitRule::default(); UNIT_TYPES],
        counts: &[UnitCount::default(); UNIT_TYPES],
        military_units: 0,
        unit_limit: 512,
        own_units: 0,
        flagged_settlers: 0,
        homeless_settlers: 0,
        government: 0,
        human: false,
        human_defence_preference: false,
        civ_support_flag: false,
        game_variant: 0,
        combat_option: false,
        naval_game_flag: false,
        movement_multiplier: NonZeroU8::MIN,
    };
    for (scope, error) in [
        (
            Scope {
                network_game: true,
                ..Scope::default()
            },
            UnitsError::NetworkGame,
        ),
        (
            Scope {
                several_maps: true,
                ..Scope::default()
            },
            UnitsError::SeveralMaps,
        ),
        (
            Scope {
                space_race: true,
                ..Scope::default()
            },
            UnitsError::SpaceRace,
        ),
    ] {
        input.scope = scope;
        assert_eq!(
            score_units(&input, |_| unreachable!(), |_, _| unreachable!()),
            Err(error)
        );
    }
}
