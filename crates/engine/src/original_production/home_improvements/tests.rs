use super::*;

const VECTORS: &str =
    include_str!("../../../../../docs/evidence/original-production-home-vectors.txt");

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

    fn finish(mut self) {
        assert!(self.0.next().is_none());
    }
}

fn scope_and_input(parts: [&str; 3]) -> HomeImprovementInputs {
    let mut weights = Fields::new(parts[0]);
    let weights_value = ImprovementWeights {
        at_war: weights.flag(),
        leader_civilization: weights.next(),
        local_barracks: weights.next(),
        has_barracks: weights.flag(),
        shakespeare_here: weights.flag(),
    };
    weights.finish();
    let mut home = Fields::new(parts[1]);
    let mut treaties = Fields::new(parts[2]);
    let input = HomeImprovementInputs {
        weights: weights_value,
        policy: home.next(),
        human_owner: home.flag(),
        difficulty: home.next(),
        government: home.next(),
        science_rate: home.next(),
        leader_aggression: home.next(),
        city_size: home.next(),
        size_past_last_city: home.next(),
        palace_cities: home.next(),
        largest_palace_city: home.next(),
        city_has_palace: home.flag(),
        mood: match home.next::<u8>() {
            0 => Mood::Ordinary,
            1 => Mood::Balanced,
            2 => Mood::Disorder,
            mood => panic!("Invalid mood {mood}"),
        },
        shields: home.next(),
        shield_waste: home.next(),
        trade_lost: home.next(),
        net_trade: home.next(),
        happy: home.next(),
        unhappy: home.next(),
        food_surplus: home.next(),
        farmland: home.next(),
        aqueduct_limit: home.next(),
        sewer_limit: home.next(),
        aggressive_units: home.next(),
        leading_human_temple_adjustment: home.next(),
        leading_human_sdi_flag: home.next(),
        manhattan_exists: home.flag(),
        human_civs: home.next(),
        owner_treaties: std::array::from_fn(|_| treaties.next()),
        civs_with_city_on_landmass: home.next(),
        wall_advances_known: home.next(),
        active_wonders: home.next(),
        race: 0,
        knows_space_flight: false,
    };
    home.finish();
    treaties.finish();
    input
}

fn fixture_rows() -> impl Iterator<Item = [&'static str; 6]> {
    VECTORS
        .lines()
        .filter(|line| !line.starts_with('#'))
        .map(|line| line.split(" | ").collect::<Vec<_>>().try_into().unwrap())
}

#[test]
fn native_home_improvement_scores() {
    for [label, weights, home, treaties, points, best] in fixture_rows() {
        let input = scope_and_input([weights, home, treaties]);
        let scorer = HomeImprovementScorer::new(Scope::default(), &input).unwrap();
        let mut points = Fields::new(points);
        let mut eligible = [false; 40];
        let weights_only = label.starts_with("weight ");
        let mut replayed_best = ImprovementBest::default();
        while points.0.clone().next().is_some() {
            let item = points.next::<u8>();
            let native = ImprovementPoints {
                points: points.next(),
                marked: points.flag(),
            };
            let score: i32 = points.next();
            let raw = if weights_only {
                native
            } else {
                let computed = scorer.points(item).unwrap();
                assert_eq!(computed, native, "{label}, raw points for item {item}");
                computed
            };
            let computed = input.weights.score(raw);
            assert_eq!(computed, score, "{label}, weighted score for item {item}");
            assert!(
                !eligible[usize::from(item)],
                "{label}, duplicate item {item}"
            );
            eligible[usize::from(item)] = true;
            replayed_best.consider(item, computed);
        }
        points.finish();
        let mut best = Fields::new(best);
        let expected = ImprovementBest {
            overall: Candidate {
                choice: best.next(),
                score: best.next(),
            },
            building: Candidate {
                choice: best.next(),
                score: best.next(),
            },
        };
        best.finish();
        assert_eq!(replayed_best, expected, "{label}, native best choices");
        if !weights_only {
            assert_eq!(
                scorer.choose(|item| eligible[usize::from(item)]),
                expected,
                "{label}, loop best choices"
            );
        }
    }
}

#[test]
fn native_home_improvement_scope() {
    let [_, weights, home, treaties, ..] = fixture_rows().next().unwrap();
    let mut input = scope_and_input([weights, home, treaties]);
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
    ] {
        assert_eq!(HomeImprovementScorer::new(scope, &input).err(), Some(error));
    }
    let scorer = HomeImprovementScorer::new(Scope::default(), &input).unwrap();
    for unowned in [0, 27, 28, 30, 31, 32, 34, 35, 36, 37, 38, 39, 40] {
        assert_eq!(scorer.points(unowned), None);
    }
    input.weights.leader_civilization = -3;
    assert_eq!(
        HomeImprovementScorer::new(Scope::default(), &input).err(),
        Some(SituationError::InvalidRecord)
    );
}

/// The same loop with a space race on: `-0x54` is 1 or 2, and the owner knows Space Flight or not. The two stand before
/// the fields of the vectors above.
#[test]
fn native_space_race_scores() {
    let vectors = include_str!("../../../../../docs/evidence/original-production-race-vectors.txt");
    let (mut contexts, mut differ) = (0, std::collections::BTreeSet::new());
    for line in vectors.lines().filter(|l| !l.starts_with('#')) {
        let parts: Vec<&str> = line.split(" | ").collect();
        let [label, race, weights, home, treaties, points, _best] = parts[..] else {
            panic!("{line}");
        };
        let mut input = scope_and_input([weights, home, treaties]);
        let mut fields = Fields::new(race);
        (input.race, input.knows_space_flight) = (fields.next(), fields.flag());
        fields.finish();
        let mut points = Fields::new(points);
        while points.0.clone().next().is_some() {
            let item = points.next::<u8>();
            let native = ImprovementPoints {
                points: points.next(),
                marked: points.flag(),
            };
            let score: i32 = points.next();
            let raw = HomeImprovementScorer { input: &input }
                .points(item)
                .unwrap();
            assert_eq!(raw, native, "{label}, item {item}");
            assert_eq!(input.weights.score(raw), score, "{label}, item {item}");
            let (race, knows) = (input.race, input.knows_space_flight);
            (input.race, input.knows_space_flight) = (0, false);
            if (HomeImprovementScorer { input: &input }).points(item) != Some(native) {
                differ.insert(item);
            }
            (input.race, input.knows_space_flight) = (race, knows);
        }
        contexts += 1;
    }
    assert_eq!(contexts, 600);
    assert_eq!(
        differ.into_iter().collect::<Vec<_>>(),
        [12, 22, 23, 24, 25, 26]
    );
}
