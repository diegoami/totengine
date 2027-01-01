use super::*;
use crate::campaign::AiPolicy;
use crate::human::HumanSession;
use crate::newgame::generate;
use crate::tribes::tests::rules;

const VECTORS: &str = include_str!("../../../../docs/evidence/accelerated-start-vectors.txt");
const RULES: &str = include_str!("../../../../docs/evidence/civ-pass-rules.txt");

/// Every start of `tools/accelerated_start_check.py`, on the worlds of the start balance's probe.
#[test]
fn native_accelerated_start_vectors() {
    let text = (0..21).fold(format!("{RULES}\n@INITIAL_SETTINGS\n"), |t, i| {
        t + &format!("0, {}, {}\n", i % 3, 3 + i % 2)
    });
    let rules = tot_kit::parse_rules(&text);
    let base = crate::boot(&crate::tests_support::synthetic_save(), 1);
    let (mut all, mut wrong, mut shared) = (0, 0, 0);
    for line in VECTORS.lines().filter(|l| !l.starts_with('#')) {
        let f: Vec<&str> = line.split(' ').collect();
        let mut places: Vec<_> = (f[2].split('+'))
            .map(|c| c.splitn(3, ',').take(2).collect::<Vec<_>>())
            .collect();
        places.sort();
        if places.windows(2).any(|p| p[0] == p[1]) {
            shared += 1; // Two cities on one square: ours chooses another.
            continue;
        }
        let (mut w, mut rng) = crate::start_balance::tests::a_case(&base, f[0].parse().unwrap());
        w.game_mode = 0;
        w.governments = [1; 8];
        w.city_counts = [0; 8];
        w.map.resource_seed = (f[0].parse::<u32>().unwrap() % 64) as u16;
        for u in &mut w.units {
            u.home = crate::NO_HOME;
        }
        for u in w.units.iter().filter(|u| u.id != 0) {
            let tile = w.map.stored_index(u.x, u.y).unwrap();
            w.map.owner[tile] = u.owner;
        }
        w.balance_starts(&rules, &mut rng);
        w.start_later(&rules, 1 + f[1].parse::<u8>().unwrap(), &mut rng);
        let row = |r: Vec<String>| {
            if r.is_empty() {
                "-".into()
            } else {
                r.join("+")
            }
        };
        let cities = w.cities.iter().map(|c| {
            let built = c
                .buildings
                .iter()
                .rev()
                .fold(0u64, |n, &b| n << 8 | u64::from(b));
            format!("{},{},{},{},{built}", c.x, c.y, c.owner, c.size)
        });
        let units = w.units.iter().filter(|u| u.id != 0).map(|u| {
            format!(
                "{},{},{},{},{},{}",
                u.x, u.y, u.type_id, u.owner, u.orders, u.home as u8
            )
        });
        let civs = (0..8).map(|c| {
            let known = (0..13)
                .rev()
                .fold(0u128, |n, i| n << 8 | u128::from(w.techs[c][i]));
            let counted = w.research[c].acquired;
            format!("{},{counted},{},{known:x}", w.treasury[c], w.governments[c])
        });
        let works = w.map.improvements.iter().enumerate();
        // The original marks here, too, where units stand.
        let works = works.map(|(i, m)| (i, m & !1)).filter(|(_, m)| *m != 0);
        let works = works.map(|(i, m)| format!("{i},{m}"));
        let seen = (w.map.visible.iter()).fold(0x811c_9dc5u32, |n, &v| {
            (n ^ u32::from(v)).wrapping_mul(0x0100_0193)
        });
        let got = [
            row(cities.collect()),
            row(units.collect()),
            row(civs.collect()),
            row(works.collect()),
            seen.to_string(),
            w.turn.to_string(),
            rng.state().to_string(),
        ];
        for (k, got) in got.iter().enumerate() {
            if got != f[k + 2] {
                wrong += 1;
                if wrong < 6 {
                    println!("{} field {k}\n  {got}\n  {}", f[0], f[k + 2]);
                }
            }
        }
        all += 1;
    }
    assert_eq!(wrong, 0);
    assert!(all > 400 && shared < 60, "{all} {shared}");
}

/// The person's first turn is the 21st or 41st: their cities stand, are theirs to order, and the game goes on and is taken up again.
#[test]
fn a_later_game_is_played() {
    for (start, turn, cities) in [(1, 21, 1), (2, 41, 1)] {
        let mut c = crate::tribes::tests::config(Default::default());
        c.options.start = start;
        let world = generate(c, &rules()).unwrap();
        assert_eq!(world.turn, turn);
        let own = |w: &WorldState, civ: u16| w.cities.iter().filter(|c| c.owner == civ).count();
        assert!((1..4).all(|civ| own(&world, civ) >= cities));
        assert!(world
            .cities
            .iter()
            .all(|c| c.worked.count_ones() == u32::from(c.size) + 1));

        let mut s = HumanSession::generated_with_policy(c, rules(), 1, AiPolicy::BuiltIn1).unwrap();
        s.ask_corrections().unwrap();
        let text = s.checkpoint("x");
        let again = HumanSession::restore_with(rules(), "x", &text, None).unwrap();
        assert_eq!(again.checkpoint("x"), text);
        assert_eq!(s.game_mut().world.turn, turn);
    }
}

/// What a civ's group may not have it does not get, whoever else does.
#[test]
fn a_closed_group_stays_closed() {
    let rules = tot_kit::parse_rules(RULES);
    let mut w = crate::boot(&crate::tests_support::synthetic_save(), 1);
    w.techs = [[0; 32]; 8];
    w.ai_state.leader_ids = std::array::from_fn(|c| c as i16);
    let group = |a| crate::research::tech_group(&rules, a);
    let advance = (0..100).find(|&a| group(a).is_some()).unwrap();
    w.tech_groups.insert((1, group(advance).unwrap()), 2);
    assert!(!w.learn_early(&rules, 1, advance) && w.learn_early(&rules, 2, advance));
    assert!(!w.civ_has_tech(1, advance) && w.civ_has_tech(2, advance));
}
