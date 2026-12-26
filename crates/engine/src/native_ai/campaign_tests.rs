//! Whole campaigns of `original-units-1`, apart from [`super::tests`] because they take their time.

use super::tests::{campaign, config, rules, tally};
use super::Tally;
use crate::campaign::Outcome;
use crate::player::Game;

/// Eight seeds: every visit ends, nothing is read that was not written, the units move, fight and
/// take cities, and both replays agree.
#[test]
fn campaigns_play_and_replay() {
    let games: Vec<_> = (1..=8)
        .map(|seed| {
            std::thread::spawn(move || {
                let c = campaign(seed, 110);
                let t = tally(&c);
                assert_eq!((t.missing, t.off_the_map), (0, 0), "seed {seed}: {t:?}");
                let log = c.game.log().to_string();
                // The original's rules take up an advance; no order of a player does.
                assert!(!log.contains(" research "), "seed {seed}");
                let replayed = Game::replay_generated(config(seed), rules(), &log).unwrap();
                assert_eq!(replayed.world.checksum(), c.game.world.checksum());
                let block = replayed.world.native_ai.as_ref().unwrap();
                assert_eq!(block.digest(&replayed.world), {
                    let w = &c.game.world;
                    w.native_ai.as_ref().unwrap().digest(w)
                });
                t
            })
        })
        .collect();
    let all: Vec<Tally> = games.into_iter().map(|g| g.join().unwrap()).collect();
    let sum = |f: fn(&Tally) -> u64| all.iter().map(f).sum::<u64>();
    eprintln!("{all:#?}");
    assert!(all.iter().all(|t| t.visits > 200), "{all:?}");
    assert!(sum(|t| t.steps) > 300 && sum(|t| t.attacks) > 5, "{all:?}");
    assert!(sum(|t| t.captures) > 0, "{all:?}");
    // The city pass sets the rates of each civ run, and science takes up the next advance.
    assert!(
        all.iter().all(|t| t.rates > 100 && t.research_choices > 0),
        "{all:?}"
    );
    // The strategy pass: one for each of up to four civs a turn, and what it leads to.
    assert!(sum(|t| t.passes) > 8 * 110 * 2, "{all:?}");
    assert!(all.iter().all(|t| t.sent > 0 && t.asks > 0), "{all:?}");
    // The civs meet, make war and peace, and exchange advances.
    let talks = all.iter().map(|t| t.relations);
    assert!(all.iter().all(|t| t.relations.meetings > 0), "{all:?}");
    assert!(talks.clone().map(|r| r.first_contacts).sum::<u64>() > 8);
    assert!(talks.clone().map(|r| r.wars).sum::<u64>() > 0, "{all:?}");
    assert!(talks.clone().map(|r| r.peaces).sum::<u64>() > 0, "{all:?}");
    assert!(talks.map(|r| r.advances).sum::<u64>() > 0, "{all:?}");
}

/// Eight seeds to the original's date limit (`docs/tracks/fragments/E1.md` gives the numbers under the
/// Original Rules). Run with `cargo test --release -p engine --lib -- --ignored date_limit`.
#[test]
#[ignore = "eight whole games: a minute in release, five in debug"]
fn eight_campaigns_reach_the_date_limit() {
    let games: Vec<_> = (1..=8)
        .map(|seed| {
            std::thread::spawn(move || {
                let mut c = campaign(seed, 0);
                let outcome = c.advance(700).unwrap();
                let t = tally(&c);
                assert_eq!((t.missing, t.off_the_map), (0, 0), "seed {seed}: {t:?}");
                let log = c.game.log().to_string();
                let replayed = Game::replay_generated(config(seed), rules(), &log).unwrap();
                assert_eq!(replayed.world.checksum(), c.game.world.checksum());
                eprintln!("seed {seed}: {t:?}");
                (outcome, c.rounds())
            })
        })
        .collect();
    let ends: Vec<_> = games.into_iter().map(|g| g.join().unwrap()).collect();
    eprintln!("{ends:?}");
    for (end, _) in &ends {
        // One civ alone ends a campaign before the date does.
        assert!(matches!(
            end,
            Outcome::DateLimit | Outcome::OneCivilizationRemaining(_)
        ));
    }
}
