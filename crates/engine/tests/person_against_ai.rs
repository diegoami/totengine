//! A person in a seat and `original-units-1` in the others (row 9): whole games, saved, loaded and replayed
//! with an emissary's question open and closed.
mod pilot;

use engine::campaign::AiPolicy;
use engine::human::{Command, Decision, Dispatch, HumanSession, Phase};
use engine::newgame::NewGameConfig;
use engine::player::Game;
use engine::worldgen::WorldConfig;
use pilot::{send, Pilot};
use std::collections::BTreeMap;
use tot_kit::Rules;

/// The corrections that keep the rows of `@COSMIC` in the original's bounds, where the fixture's are not, and by which the civs
/// speak of troops near their cities. These seeds were found without them.
const LATER: u64 = 1 << 35 | 1 << 41;
/// The one by which a generated game begins as the original's do: these seeds were chosen without it too.
const AS_ORIGINAL: u64 = 1 << 36;
/// `scripts::CITIES_FIRST`, left out for the same reason.
const CITIES_FIRST: u64 = 1 << 40;

fn rules() -> Rules {
    tot_kit::parse_rules(&format!(
        "{}\n{}",
        include_str!("fixtures/campaign-rules.txt"),
        include_str!("fixtures/builtin-settings.txt")
    ))
}

/// Four civs on 40 x 30, so that they meet early.
fn config(seed: u32) -> NewGameConfig {
    NewGameConfig {
        gameplay_seed: seed,
        civilizations: 4,
        difficulty: 2,
        world: WorldConfig {
            seed,
            width: 40,
            height: 30,
            ..Default::default()
        },
        ..Default::default()
    }
}

fn start(seed: u32) -> HumanSession {
    let policy = AiPolicy::OriginalUnits1;
    HumanSession::generated_with_policy(config(seed), rules(), 1, policy).unwrap()
}

/// Play until `turns` turns are over or the game is; `at` sees every state in which the person is asked.
fn play(
    s: &mut HumanSession,
    pilot: &mut Pilot,
    turns: i16,
    mut at: impl FnMut(&HumanSession, &'static str),
) -> Vec<Dispatch> {
    let (mut seen, mut news) = (0, Vec::new());
    while s.view().observation.turn <= turns {
        match s.phase() {
            Phase::Opponents => assert!(s.advance(64) > 0),
            Phase::Human => {}
            _ => break,
        }
        let v = s.view();
        let new = (v.dispatch_serial - seen) as usize;
        news.extend_from_slice(&v.dispatches[v.dispatches.len() - new..]);
        seen = v.dispatch_serial;
        if s.phase() != Phase::Human {
            continue;
        }
        if let Some(Decision::Emissary { key, .. }) = v.decision {
            at(s, key);
        }
        pilot.step(s);
    }
    news
}

fn restored(s: &HumanSession) -> HumanSession {
    let text = s.checkpoint("res");
    let back = HumanSession::restore(rules(), "res", &text).unwrap();
    assert_eq!(back.checkpoint("res"), text);
    assert_eq!(back.view(), s.view());
    back
}

/// Emissaries come, and the game is the same one after any of their questions is saved and loaded, whatever is
/// answered then; the order log alone tells it too.
fn open_questions(seed: u32, whole: bool, turns: i16, expected: &[&str]) {
    let mut boxes = BTreeMap::new();
    {
        let mut s = start(seed);
        if whole {
            s.ask_corrections_but(LATER | AS_ORIGINAL | CITIES_FIRST)
                .unwrap();
        }
        let mut pilot = Pilot::new(&rules(), 1, |key, id| match key {
            "EMISSARY" => id % 5 != 0,
            _ => id % 3 != 0,
        });
        let mut saved: BTreeMap<&'static str, usize> = BTreeMap::new();
        let news = play(&mut s, &mut pilot, turns, |s, key| {
            let times = saved.entry(key).or_insert(0);
            *times += 1;
            if *times > 1 {
                return;
            }
            // Nothing else goes on.
            let mut back = restored(s);
            for command in [Command::EndTurn, Command::Goal { advance: None }] {
                let why = send(&mut back, command).unwrap_err();
                assert_eq!(why, "an emissary waits for an answer");
            }
            assert_eq!(back.advance(16), 0);
            let Some(Decision::Emissary { id, .. }) = back.view().decision else {
                panic!("no question");
            };
            let wrong = Command::AnswerEmissary {
                decision: id + 1,
                yes: true,
            };
            assert_eq!(send(&mut back, wrong).unwrap_err(), "no such question");
            // Either answer goes on, the same way each time.
            for yes in [true, false] {
                let ends: Vec<String> = (0..2)
                    .map(|_| {
                        let mut s = restored(s);
                        send(&mut s, Command::AnswerEmissary { decision: id, yes }).unwrap();
                        while s.phase() == Phase::Opponents {
                            s.advance(64);
                        }
                        s.checkpoint("res")
                    })
                    .collect();
                assert!(ends[0] == ends[1]);
            }
        });
        for n in &news {
            if let Dispatch::Spoke { key, .. } = n {
                *boxes.entry(*key).or_insert(0) += 1;
            }
        }
        for (key, _) in &pilot.asked {
            *boxes.entry(*key).or_insert(0) += 1;
        }
        restored(&s);
        let log = s.order_log().to_string();
        let g = Game::replay_human(config(seed), rules(), 1, &log).unwrap();
        assert_eq!(g.log(), log);
        assert!(log.contains(" parley "));
    }
    for key in expected {
        assert!(boxes.contains_key(key), "{key}: {boxes:?}");
    }
    let new = ["EXCHANGE0", "LEARN", "CANCELTREATY1", "PROPOSEALLIANCE"];
    assert!(whole || new.iter().all(|key| !boxes.contains_key(key)));
}

#[test]
fn an_open_question_is_saved_and_answered_later() {
    open_questions(13, false, 60, &["EMISSARY", "PROPOSEPEACE"]);
}

#[test]
fn so_it_is_in_another_game() {
    open_questions(7, false, 60, &["EMISSARY", "PROPOSEPEACE"]);
}

/// The whole talks a new game asks for: advances, allies and calls for help, saved at each kind of question.
#[test]
fn whole_talks_are_saved_and_replayed() {
    // No one game of a few hundred has all of them.
    let expected = [
        "EXCHANGE0",
        "EXCHANGEOTHER",
        "LEARN",
        "TAKECIV8",
        "DEMANDHELP",
        "HELPBONUS",
        "WELCOMEALLY",
    ];
    open_questions(164, true, 221, &expected);
    open_questions(316, true, 110, &["HELPME2"]);
}

/// The person sends envoys, whenever a civ hears one. The game is the same after any list is saved and loaded, whatever is
/// chosen then, and the order log alone tells it.
#[test]
fn an_audience_is_saved_and_replayed() {
    let (mut keys, mut told) = (BTreeMap::new(), BTreeMap::new());
    for (seed, turns) in [(13, 120), (164, 150)] {
        let mut s = start(seed);
        assert_eq!(s.audience(2), Err(engine::human::NO_SUCH_TALKS));
        s.ask_corrections_but(LATER | AS_ORIGINAL | CITIES_FIRST)
            .unwrap();
        assert_eq!(s.audience(1), Err("this is the person's own civilization"));
        assert_eq!(s.audience(2), Err(engine::human::NOBODY_HAS_MOVED));
        let mut pilot = Pilot::new(&rules(), 1, |_, id| id % 3 != 0);
        let (mut seen, mut sent) = (0, 0);
        while s.view().observation.turn <= turns {
            match s.phase() {
                Phase::Opponents => assert!(s.advance(64) > 0),
                Phase::Human => {}
                _ => break,
            }
            let v = s.view();
            let new = (v.dispatch_serial - seen) as usize;
            for n in &v.dispatches[v.dispatches.len() - new..] {
                if let Dispatch::Spoke { key, .. } = n {
                    *told.entry(*key).or_insert(0) += 1;
                }
            }
            seen = v.dispatch_serial;
            if s.phase() != Phase::Human {
                continue;
            }
            if let Some(Decision::Audience {
                id,
                civ,
                key,
                choices,
                ..
            }) = &v.decision
            {
                assert_eq!(choices[0], engine::human::AudienceChoice::Leave);
                assert_eq!(s.audience(*civ), Err(engine::human::A_QUESTION_IS_OPEN));
                let times = keys.entry(*key).or_insert(0);
                *times += 1;
                if *times <= 2 {
                    let mut back = restored(&s);
                    let why = send(&mut back, Command::EndTurn).unwrap_err();
                    assert_eq!(why, "an audience waits for an answer");
                    let answer = |choice| Command::AnswerAudience {
                        decision: *id,
                        choice,
                    };
                    let none = send(&mut back, answer(choices.len())).unwrap_err();
                    assert_eq!(none, "no such choice");
                    for choice in 0..choices.len() {
                        let mut one = restored(&s);
                        send(&mut one, answer(choice)).unwrap();
                        restored(&one);
                    }
                }
            }
            let turn = v.observation.turn;
            if v.decision.is_none() && sent < turn {
                if let Some(civ) =
                    (2..8).find(|&c| s.audience(c).is_ok() && turn % 4 == i16::from(c) % 4)
                {
                    sent = turn;
                    send(&mut s, Command::Audience { civ }).unwrap();
                    continue;
                }
            }
            pilot.step(&mut s);
        }
        restored(&s);
        let log = s.order_log().to_string();
        let g = Game::replay_human(config(seed), rules(), 1, &log).unwrap();
        assert_eq!(g.log(), log);
        assert!(log.contains(" audience "), "seed {seed}");
    }
    eprintln!("{keys:?}\n{told:?}");
    for key in [
        "DIPLOMACYMENU",
        "GIFTMENU",
        "MONEYGIFT",
        "MILITARYSOURCE",
        "FAVORMENU",
        "MUSTATTACK",
    ] {
        assert!(keys.contains_key(key), "{key}: {keys:?}");
    }
    for key in ["ACCEPT", "PATIENCE"] {
        assert!(told.contains_key(key), "{key}: {told:?}");
    }
}
