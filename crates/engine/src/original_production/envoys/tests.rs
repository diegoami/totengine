use super::*;

const VECTORS: &str =
    include_str!("../../../../../docs/evidence/original-production-envoys-vectors.txt");

struct Fields<'a>(std::str::SplitWhitespace<'a>);

impl<'a> Fields<'a> {
    fn new(line: &'a str) -> Self {
        Self(line.split_whitespace())
    }

    fn next<T: std::str::FromStr>(&mut self) -> T {
        self.0.next().unwrap().parse().ok().unwrap()
    }

    fn flag(&mut self) -> bool {
        match self.next::<u8>() {
            0 => false,
            1 => true,
            value => panic!("Invalid boolean {value}"),
        }
    }

    fn more(&self) -> bool {
        self.0.clone().next().is_some()
    }

    fn finish(self) {
        assert!(!self.more());
    }
}

fn read_civs(line: &str) -> ([EnvoyCivilization; 8], [u32; 8]) {
    let mut fields = Fields::new(line);
    let mut treaties = [0; 8];
    let civs = std::array::from_fn(|index| {
        let civ = EnvoyCivilization {
            human: fields.flag(),
            rank: fields.next(),
            advances: fields.next(),
            government: fields.next(),
            gold: fields.next(),
            military: fields.next(),
            cities_here: fields.next(),
            military_here: fields.next(),
            attack_here: fields.next(),
        };
        treaties[index] = fields.next();
        civ
    });
    fields.finish();
    (civs, treaties)
}

fn read_types(line: &str) -> [EnvoyType; UNIT_TYPES] {
    let mut fields = Fields::new(line);
    let mut types = [EnvoyType::default(); UNIT_TYPES];
    while fields.more() {
        let index = fields.next::<usize>();
        types[index] = EnvoyType {
            role: fields.next(),
            queued_here: fields.next(),
            present_here: fields.next(),
            active: fields.next(),
            queued: fields.next(),
        };
    }
    types
}

fn read_inputs<'a>(
    line: &str,
    civs: &'a [EnvoyCivilization; 8],
    treaties: &'a [u32; 8],
    types: &'a [EnvoyType; UNIT_TYPES],
) -> EnvoyInputs<'a> {
    let mut fields = Fields::new(line);
    let input = EnvoyInputs {
        owner: fields.next(),
        leading_human: fields.next(),
        civs,
        treaties,
        attitude_at_treaty_tail: fields.next(),
        types,
        owner_unit_count: fields.next(),
        unit_limit: 512,
        owner_city_count: fields.next(),
        landmass_trade_units: fields.next(),
        policy: fields.next(),
        difficulty: fields.next(),
        at_war: fields.flag(),
        city_flags: fields.next(),
        city_has_barracks: fields.flag(),
        trade_routes: fields.next(),
        gross_trade: fields.next(),
        leader_expansion: fields.next(),
        leader_civilization: fields.next(),
    };
    fields.finish();
    input
}

fn read_best(mut fields: Fields<'_>) -> EnvoyBest {
    let mut slot = || EnvoySlot {
        choice: fields.next(),
        score: fields.next(),
    };
    let best = EnvoyBest {
        overall: slot(),
        building: slot(),
        unit: slot(),
    };
    fields.finish();
    best
}

fn fixtures() -> impl Iterator<Item = [&'static str; 8]> {
    VECTORS
        .lines()
        .filter(|line| !line.starts_with('#'))
        .map(|line| line.split(" | ").collect::<Vec<_>>().try_into().unwrap())
}

#[test]
fn native_envoy_scores_and_best_slots() {
    for [label, common, civs, types, before, queries, scores, after] in fixtures() {
        let (civs, treaties) = read_civs(civs);
        let types = read_types(types);
        let input = read_inputs(common, &civs, &treaties, &types);
        let scorer = EnvoyScorer::new(Scope::default(), &input).unwrap();
        let before = read_best(Fields::new(before));
        let mut after = Fields::new(after);
        let stop_before_units = after.flag();
        let expected = EnvoyPass {
            best: read_best(after),
            stop_before_units,
        };
        let mut queries = Fields::new(queries);
        let mut scores = Fields::new(scores);
        let mut expected_scores = [None; UNIT_TYPES];
        let mut scored_in_order = Vec::new();
        while scores.more() {
            let unit: u8 = scores.next();
            let scored = EnvoyScored {
                points: scores.next(),
                marked: scores.flag(),
                score: scores.next(),
            };
            expected_scores[usize::from(unit)] = Some(scored);
            scored_in_order.push((unit, scored));
        }
        if label.starts_with("weight ") {
            let mut best = before;
            for (unit, native) in scored_in_order {
                let score = scorer.weight(native.points, native.marked);
                assert_eq!(
                    score, native.score,
                    "{label}, weighted score of type {unit}"
                );
                best.consider(unit, score);
            }
            assert_eq!(best, expected.best, "{label}, best slots after weighting");
            continue;
        }

        let actual = scorer.choose(before, |id| {
            let unit = queries.next::<u8>();
            assert_eq!(unit, id, "{label}, eligibility query order");
            let eligible = queries.flag();
            if eligible {
                assert_eq!(
                    scorer.score(unit),
                    expected_scores[usize::from(unit)],
                    "{label}, score of type {unit}"
                );
            }
            eligible
        });
        queries.finish();
        assert_eq!(actual, expected, "{label}, best slots after envoy scoring");
    }
}

#[test]
fn native_envoy_context_refusals() {
    let [_, common, civs, types, ..] = fixtures().next().unwrap();
    let (civs, treaties) = read_civs(civs);
    let types = read_types(types);
    let mut input = read_inputs(common, &civs, &treaties, &types);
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
        assert_eq!(EnvoyScorer::new(scope, &input).err(), Some(error));
    }
    input.leader_civilization = -3;
    assert_eq!(
        EnvoyScorer::new(Scope::default(), &input).err(),
        Some(SituationError::InvalidRecord)
    );
}
