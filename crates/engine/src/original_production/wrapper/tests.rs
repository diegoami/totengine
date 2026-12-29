use super::*;
use crate::original_production::situation::native_rows;
use std::cell::Cell;

/// The request with which the original's callers have it choose.
const ASK_CHOOSER: i32 = 99;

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

    fn production(&mut self) -> Production {
        Production::from_code(self.take()).unwrap()
    }

    fn done(mut self) {
        assert!(self.0.next().is_none());
    }
}

pub(in crate::original_production) struct NativeInvocation<'a> {
    pub label: &'a str,
    pub request: Request,
    pub answer: i32,
    pub chooser_counts: Option<[u8; UNIT_TYPES]>,
    pub active_wonder: Option<(u8, usize, bool)>,
}

pub(in crate::original_production) fn against_native<T>(
    line: &str,
    drive: impl FnOnce(&Inputs<'_>, NativeInvocation<'_>) -> (Outcome, T),
) -> T {
    let mut groups = line.split(" | ");
    let label = groups.next().unwrap();
    let mut group = || Numbers::new(groups.next().unwrap());
    let mut request_fields = group();
    let city = request_fields.take::<usize>();
    let raw = request_fields.take::<i32>();
    let answer = request_fields.take::<i32>();
    let request = if raw >= ASK_CHOOSER {
        Request::Choose
    } else {
        Request::Apply(Production::from_code(raw).unwrap())
    };
    let human_mask = request_fields.take();
    let difficulty = request_fields.take();
    let autoplay = request_fields.flag();
    let switch_kind = request_fields.take::<u8>();
    let category = match request_fields.take::<u8>() {
        0 => ProductionCategory::Unit,
        1 => ProductionCategory::Improvement,
        2 => ProductionCategory::Special,
        n => panic!("{label}: unknown category {n}"),
    };
    let shields = request_fields.take();
    let penalty = request_fields.take();
    let human_switch = match switch_kind {
        0 => None,
        1 => Some(HumanSwitch::Bypass),
        2 => Some(HumanSwitch::Captured {
            category,
            shields,
            penalty,
        }),
        n => panic!("{label}: unknown switch context {n}"),
    };
    request_fields.done();

    let mut city_fields = group();
    let cities: Vec<_> = (0..city_fields.take::<usize>())
        .map(|_| CitySlot {
            live: city_fields.flag(),
            owner: city_fields.take(),
            production: city_fields.take(),
            shields: city_fields.take(),
        })
        .collect();
    city_fields.done();
    let mut starting_counts = group();
    let production_counts = native_rows(0, |_| starting_counts.take());
    starting_counts.done();
    let mut wonder_fields = group();
    let wonder_places = std::array::from_fn(|_| wonder_fields.take());
    let wonder_notices = std::array::from_fn(|_| wonder_fields.take());
    let wonder_costs = std::array::from_fn(|_| wonder_fields.take());
    let wonder_groups = std::array::from_fn(|_| std::array::from_fn(|_| wonder_fields.take()));
    wonder_fields.done();

    let mut chooser_fields = group();
    let expected_chooser = chooser_fields
        .flag()
        .then(|| native_rows(0, |_| chooser_fields.take()));
    chooser_fields.done();
    let mut active_fields = group();
    let expected_active = active_fields.flag().then(|| {
        (
            active_fields.take(),
            active_fields.take(),
            active_fields.flag(),
        )
    });
    active_fields.done();
    let mut result = group();
    let final_production = result.production();
    let final_counts = native_rows(0, |_| result.take());
    result.done();
    let mut effect_fields = group();
    let effects = (0..effect_fields.take::<usize>())
        .map(|_| match effect_fields.take::<u8>() {
            0 => Effect::SetProduction {
                city: effect_fields.take(),
                production: effect_fields.production(),
            },
            1 => Effect::SetShields {
                city: effect_fields.take(),
                shields: effect_fields.take(),
            },
            2 => Effect::SetWonderNotice {
                wonder: effect_fields.take(),
                flags: effect_fields.take(),
            },
            3 => {
                let kind = effect_fields.take::<u8>();
                let wonder = effect_fields.take();
                let old = effect_fields.take::<i32>();
                Effect::ShowNotice(match kind {
                    0 => Notice::Started { wonder },
                    1 => Notice::Switched {
                        old_wonder: usize::try_from(old).unwrap(),
                        new_wonder: wonder,
                    },
                    2 => Notice::Abandoned { wonder },
                    n => panic!("{label}: unknown notice {n}"),
                })
            }
            n => panic!("{label}: unknown effect {n}"),
        })
        .collect();
    effect_fields.done();
    assert!(groups.next().is_none(), "{label}: trailing data");

    let input = Inputs {
        scope: Scope::default(),
        city,
        cities: &cities,
        production_counts: &production_counts,
        wonder_places: &wonder_places,
        wonder_notices: &wonder_notices,
        wonder_costs: &wonder_costs,
        wonder_groups: &wonder_groups,
        human_mask,
        difficulty,
        autoplay,
        human_switch,
    };
    let (actual, result) = drive(
        &input,
        NativeInvocation {
            label,
            request,
            answer,
            chooser_counts: expected_chooser,
            active_wonder: expected_active,
        },
    );
    assert_eq!(
        actual,
        Outcome {
            production: final_production,
            production_counts: final_counts,
            effects
        },
        "{label}"
    );
    result
}

fn replay(line: &str) -> (bool, bool) {
    against_native(line, |input, case| {
        let NativeInvocation {
            label,
            request,
            answer,
            chooser_counts,
            active_wonder,
        } = case;
        let chooser_called = Cell::new(false);
        let wonder_called = Cell::new(false);
        let actual = wrap(
            input,
            request,
            |counts| {
                assert!(!chooser_called.replace(true), "{label}: repeated choice");
                assert_eq!(
                    Some(*counts),
                    chooser_counts,
                    "{label}: queued counts seen by the chooser"
                );
                Ok::<_, ()>(Some(answer).filter(|&n| n < ASK_CHOOSER))
            },
            |owner, wonder| {
                assert_eq!(
                    chooser_called.get(),
                    chooser_counts.is_some(),
                    "{label}: wonder query order"
                );
                assert!(
                    !wonder_called.replace(true),
                    "{label}: repeated wonder query"
                );
                let (expected_owner, expected_wonder, active) = active_wonder.expect(label);
                assert_eq!(
                    (owner, wonder),
                    (expected_owner, expected_wonder),
                    "{label}: wonder query"
                );
                active
            },
        )
        .unwrap_or_else(|error| panic!("{label}: {error:?}"));
        assert_eq!(
            chooser_called.get(),
            chooser_counts.is_some(),
            "{label}: missing choice"
        );
        assert_eq!(
            wonder_called.get(),
            active_wonder.is_some(),
            "{label}: missing wonder query"
        );
        (actual, (chooser_called.get(), wonder_called.get()))
    })
}

#[test]
fn native_production_wrapper_replay() {
    const VECTORS: &str =
        include_str!("../../../../../docs/evidence/original-production-wrapper-vectors.txt");
    let mut contexts = 0;
    let mut choice_calls = 0;
    let mut wonder_queries = 0;
    for line in VECTORS.lines().filter(|line| !line.starts_with('#')) {
        let (chosen, queried) = replay(line);
        contexts += 1;
        choice_calls += usize::from(chosen);
        wonder_queries += usize::from(queried);
    }
    assert!(
        (1000..=2174).contains(&contexts),
        "replayed {contexts} rows"
    );
    assert!(choice_calls > 150 && wonder_queries > 50);
}

fn inputs<'a>(cities: &'a [CitySlot], counts: &'a [u8; UNIT_TYPES]) -> Inputs<'a> {
    Inputs {
        scope: Scope::default(),
        city: 0,
        cities,
        production_counts: counts,
        wonder_places: &[-1; WONDERS],
        wonder_notices: &[0; WONDERS],
        wonder_costs: &[1; WONDERS],
        wonder_groups: &[[0; WONDER_GROUPS]; 8],
        human_mask: 0,
        difficulty: 4,
        autoplay: true,
        human_switch: None,
    }
}

/// ToTPP's types past the original's 80, those from 99 on too, are orders like any other.
#[test]
fn a_type_past_the_originals_is_taken() {
    let cities = [CitySlot {
        live: true,
        owner: 2,
        production: 82,
        shields: 17,
    }];
    let mut counts = [0; UNIT_TYPES];
    counts[82] = 1;
    let input = inputs(&cities, &counts);
    for (answer, now) in [(Some(81), 81), (Some(99), 99), (Some(126), 126), (None, 82)] {
        let out = wrap(
            &input,
            Request::Choose,
            |queued| {
                assert_eq!(queued[82], 0);
                Ok::<_, ()>(answer)
            },
            |_, _| unreachable!(),
        );
        let out = out.unwrap();
        assert_eq!(i32::from(out.production.code()), now);
        assert_eq!(out.production_counts[now as usize], 1);
    }
    assert_eq!(
        Production::from_code(127),
        Err(Refusal::InvalidProduction(127))
    );
}

#[test]
fn native_production_wrapper_chooser_errors_do_not_change_caller_state() {
    let cities = [CitySlot {
        live: true,
        owner: 2,
        production: 3,
        shields: 17,
    }];
    let counts = [0; UNIT_TYPES];
    let input = inputs(&cities, &counts);
    let error = wrap(
        &input,
        Request::Choose,
        |queued| {
            let mut expected = [0; UNIT_TYPES];
            expected[3] = 255;
            assert_eq!(*queued, expected);
            Err("chooser failed")
        },
        |_, _| unreachable!(),
    );
    assert_eq!(error, Err(Error::Chooser("chooser failed")));
    assert_eq!(counts, [0; UNIT_TYPES]);
    assert_eq!(cities[0].production, 3);
    assert_eq!(cities[0].shields, 17);
    // The parts of a ship are items like others; the chooser says whether there are any.
    assert_eq!(Production::from_code(-36).unwrap().code(), -36);
    for (answer, refusal) in [(-39 - 29, Refusal::InvalidProduction(-68))] {
        let error = wrap(
            &input,
            Request::Choose,
            |queued| {
                assert_eq!(queued[3], 255);
                Ok::<_, ()>(Some(answer))
            },
            |_, _| unreachable!(),
        );
        assert_eq!(error, Err(Error::Refused(refusal)));
        assert_eq!(counts, [0; UNIT_TYPES]);
    }
}

#[test]
fn native_production_wrapper_refuses_unsupported_context_before_querying() {
    let cities = [CitySlot {
        live: true,
        owner: 2,
        production: 3,
        shields: 17,
    }];
    let counts = [0; UNIT_TYPES];
    let mut input = inputs(&cities, &counts);
    for (scope, refusal) in [
        (
            Scope {
                network_game: true,
                ..Scope::default()
            },
            Refusal::NetworkGame,
        ),
        (
            Scope {
                several_maps: true,
                ..Scope::default()
            },
            Refusal::SeveralMaps,
        ),
        (
            Scope {
                space_race: true,
                ..Scope::default()
            },
            Refusal::SpaceRace,
        ),
    ] {
        input.scope = scope;
        assert_eq!(
            wrap::<()>(
                &input,
                Request::Choose,
                |_| unreachable!(),
                |_, _| unreachable!()
            ),
            Err(Error::Refused(refusal))
        );
    }
    input.scope = Scope::default();
    input.human_mask = 4;
    assert_eq!(
        wrap::<()>(
            &input,
            Request::Choose,
            |_| unreachable!(),
            |_, _| unreachable!()
        ),
        Err(Error::Refused(Refusal::HumanAutomaticProduction))
    );
    assert_eq!(
        wrap::<()>(
            &input,
            Request::Apply(Production::from_code(4).unwrap()),
            |_| unreachable!(),
            |_, _| unreachable!()
        ),
        Err(Error::Refused(Refusal::MissingHumanSwitchContext))
    );
    input.city = 1;
    assert_eq!(
        wrap::<()>(
            &input,
            Request::Choose,
            |_| unreachable!(),
            |_, _| unreachable!()
        ),
        Err(Error::Refused(Refusal::InvalidCity))
    );
    assert_eq!(counts, [0; UNIT_TYPES]);
}
