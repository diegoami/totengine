//! A person's game in which each other civ has a computer player of its own, with the scenarios of the installation.
use super::difficulty_tests::{play, setup, Files, RESOURCES};
use super::*;
use AiPolicy::{BuiltIn1, BuiltIn2, Character1, OriginalUnits1};

const HANNIBAL: &str = "Scenario/Hannibal/Hannibal.scn";
const ROME: &str = "Scenario/FallRome/ROMFALL.scn";

fn begin(f: &Files, human: u8, lineup: impl Into<LineUp>) -> Result<HumanSession, String> {
    let start = ScenarioStart::default();
    HumanSession::scenario_begun(f.input(), human, lineup, 7, RESOURCES, start)
}

fn policy(text: &str) -> &str {
    text.lines().find(|l| l.starts_with("policy ")).unwrap()
}

/// The person's seat, the line-up, and how it is written.
fn games() -> Vec<(&'static str, u8, LineUp, &'static str)> {
    let original = LineUp::from(OriginalUnits1);
    let mixed = original
        .with(2, BuiltIn1)
        .with(4, BuiltIn2)
        .with(6, BuiltIn1);
    vec![
        // Rome against Hannibal's own army, that of builtin-2 with the road of the scenario's author.
        (
            HANNIBAL,
            1,
            original.with(6, Character1),
            "original-units-1,6=character-1 sheet ",
        ),
        // The Visigoths against our West Rome, the original's AI with a plan before it.
        (
            ROME,
            5,
            original.with(1, Character1),
            "original-units-1,1=character-1 sheet ",
        ),
        (
            ROME,
            1,
            mixed,
            "original-units-1,2=builtin-1,4=builtin-2,6=builtin-1",
        ),
        (
            ROME,
            1,
            LineUp::from(BuiltIn1).with(7, BuiltIn2),
            "builtin-1,7=builtin-2",
        ),
    ]
}

/// Saved in the middle and gone on with, each is the game that was never put aside.
#[test]
fn every_seat_has_its_player_through_a_save() {
    for (path, human, lineup, written) in games() {
        let Some(f) = Files::of(path) else {
            eprintln!("skipping: {path} is not installed");
            continue;
        };
        let mut whole = begin(&f, human, lineup).unwrap();
        for civ in 1..8 {
            let plays = (civ != human).then(|| lineup.of(civ));
            assert_eq!(whole.player_of(civ), plays, "{path} {civ}");
        }
        play(&mut whole, 3);
        let text = whole.checkpoint(RESOURCES);
        let word = policy(&text).strip_prefix("policy ").unwrap();
        assert!(word.starts_with(written), "{word}");
        assert_eq!(word == written, lineup.characters() == 0, "{word}");
        let mut again = f.restore(&text).unwrap();
        assert_eq!(again.seats(), whole.seats());
        assert_eq!(again.checkpoint(RESOURCES), text);
        play(&mut again, 3);
        play(&mut whole, 3);
        assert_eq!(
            again.checkpoint(RESOURCES),
            whole.checkpoint(RESOURCES),
            "{path}"
        );
        // It is another game than against one player for all.
        let mut alike = begin(&f, human, OriginalUnits1).unwrap();
        play(&mut alike, 6);
        assert_ne!(
            alike.game.world.checksum(),
            whole.game.world.checksum(),
            "{path}"
        );
        assert!(setup(&text).starts_with("setup "));
    }
}

/// One player for all is written as before, whatever stood in the person's own seat.
#[test]
fn a_line_up_of_one_player_is_the_game_as_it_was() {
    let Some(f) = Files::of(ROME) else { return };
    for bot in [BuiltIn1, OriginalUnits1] {
        let mut plain = begin(&f, 3, bot).unwrap();
        let mut odd = begin(&f, 3, LineUp::from(bot).with(3, BuiltIn2)).unwrap();
        play(&mut plain, 2);
        play(&mut odd, 2);
        let text = plain.checkpoint(RESOURCES);
        assert_eq!(odd.checkpoint(RESOURCES), text);
        assert_eq!(policy(&text), format!("policy {}", bot.id()));
        assert!(plain
            .game
            .world
            .native_ai
            .as_ref()
            .is_none_or(|ai| ai.others == 0));
    }
}

/// A character plays by the settings it had, or the game does not go on; and only where one is written.
#[test]
fn a_character_is_the_one_of_the_game() {
    let Some(f) = Files::of(ROME) else { return };
    let lineup = LineUp::from(OriginalUnits1).with(1, Character1);
    let s = begin(&f, 5, lineup).unwrap();
    let text = s.checkpoint(RESOURCES);
    let mark = format!("{:016x}", s.sheet_mark().unwrap());
    let other = f.restore(&text.replace(&mark, "0123456789abcdef"));
    assert!(other.is_err_and(|why| why == checkpoint::OTHER_SHEET));
    let none = f.restore(&text.replace(&format!(" sheet {mark}"), ""));
    assert!(none.is_err_and(|why| why == checkpoint::OTHER_SHEET));
    for wrong in [" sheet 12", " sheet x123456789abcdef", ",1=nobody"] {
        let line = policy(&text);
        let changed = text.replace(line, &format!("policy original-units-1{wrong}"));
        let why = f.restore(&changed).err().unwrap();
        assert!(
            why.contains("that this version does not know"),
            "{wrong}: {why}"
        );
    }
    let nobody = begin(&f, 5, LineUp::from(OriginalUnits1).with(3, Character1));
    assert!(nobody.is_err_and(|why| why.contains("no character for civilization 3")));
    // The person's own civ needs none, for nobody plays it.
    let own = begin(&f, 1, lineup).unwrap();
    assert_eq!(
        (own.sheet_mark(), own.seats().alike()),
        (None, Some(OriginalUnits1))
    );
}

/// Only the original's players speak to a person; one of ours is no part of their talks, and is told like the others.
#[test]
fn only_the_originals_players_send_somebody() {
    let Some(f) = Files::of(ROME) else { return };
    let lineup = LineUp::from(OriginalUnits1).with(3, BuiltIn1);
    let mut s = begin(&f, 1, lineup).unwrap();
    let ai = s.game.world.native_ai.as_ref().unwrap();
    assert_eq!(ai.others, 1 << 3);
    assert_eq!(
        ai.civs & (ai.others | 1 << 1),
        0,
        "neither theirs nor the person's"
    );
    assert!(s.reports_moves());
    s.ask_corrections().unwrap();
    for civ in 2..8 {
        s.game.world.diplomacy[1][civ] |= 1;
    }
    // Its author forbids the talk with some; that is another answer.
    let answers: Vec<_> = (2..8).map(|civ| s.audience(civ)).collect();
    let without: Vec<_> = (2..8)
        .zip(&answers)
        .filter(|a| *a.1 == Err(NO_SUCH_TALKS))
        .map(|a| a.0)
        .collect();
    assert_eq!(without, [3u8], "{answers:?}");
    assert!(answers.contains(&Ok(())), "{answers:?}");
    let rules = &s.game.rules;
    let moods = [2, 3, 4].map(|civ| s.game.world.mood_towards(rules, civ, 1).is_some());
    assert_eq!(moods, [true, false, true], "ToTEngine's own has none");
    // Whom a meeting brings to the person, and whether the two know each other then.
    let come = |s: &mut HumanSession| -> Vec<(u8, bool, bool)> {
        let rules = s.game.rules.clone();
        let world = &mut s.game.world;
        world.turn = 40;
        let civs = 2..8u8;
        civs.map(|civ| {
            let c = usize::from(civ);
            (world.diplomacy[1][c], world.diplomacy[c][1]) = (0, 0);
            world.meet_natively(&rules, civ, 1);
            let due = world.talk_is_due();
            if let Some(ai) = &mut world.native_ai {
                ai.waiting.clear();
            }
            (civ, due, world.diplomacy[1][c] & 1 != 0)
        })
        .collect()
    };
    let alike = come(&mut begin(&f, 1, OriginalUnits1).unwrap());
    let mixed = come(&mut s);
    let speakers =
        |all: &[(u8, bool, bool)]| -> Vec<u8> { all.iter().filter(|c| c.1).map(|c| c.0).collect() };
    let wanted: Vec<u8> = (speakers(&alike).into_iter()).filter(|c| *c != 3).collect();
    assert!(
        !wanted.is_empty() && speakers(&alike).contains(&3),
        "{alike:?}"
    );
    assert_eq!(speakers(&mixed), wanted);
    // Those of ours are met all the same, without a word.
    assert!(mixed.iter().any(|c| c.0 == 3 && c.2), "{mixed:?}");
}

#[test]
fn a_world_of_ones_own_has_one_player_for_all() {
    let config = NewGameConfig::default();
    for bot in [Character1, BuiltIn2] {
        let rules = crate::air::tests::rules();
        let refused = HumanSession::generated_with_policy(config, rules, 1, bot);
        assert!(refused.is_err_and(|why| why.contains("only in scenarios")));
    }
}

/// A character is written for one civ: another in its place has only the AI under it.
#[test]
fn an_heir_has_no_character() {
    for (path, human, civ, under) in [(HANNIBAL, 1, 6, BuiltIn2), (ROME, 5, 1, OriginalUnits1)] {
        let Some(f) = Files::of(path) else { continue };
        let mut s = begin(
            &f,
            human,
            LineUp::from(OriginalUnits1).with(civ, Character1),
        )
        .unwrap();
        // Carthage's army is ours, and the original's AI has no word in it.
        let ours = s.game.world.native_ai.as_ref().unwrap().others;
        assert_eq!(ours, if under == BuiltIn2 { 1 << civ } else { 0 }, "{path}");
        let mark = s.sheet_mark();
        assert_eq!(s.player_of(civ), Some(Character1));
        s.rebirth_for_tests(civ);
        assert_eq!(s.player_of(civ), Some(under), "{path}");
        assert!(s.game.players[usize::from(civ)].is_some());
        assert!(!s.game.world.cast.has(civ));
        // The mark is that of the game's beginning, and a checkpoint finds it again.
        assert_eq!(s.sheet_mark(), mark);
    }
}

/// Each seat has the player of its own policy, not only its name.
#[test]
fn the_players_are_those_of_the_line_up() {
    let Some(f) = Files::of(ROME) else { return };
    let lineup = LineUp::from(OriginalUnits1)
        .with(1, Character1)
        .with(2, BuiltIn1)
        .with(3, BuiltIn2);
    let s = begin(&f, 5, lineup).unwrap();
    // What tells the kinds of players apart from without.
    let kind =
        |p: &dyn crate::player::Player| (p.action_cap(), p.looks_closer(), p.reads_economy(0));
    let mut kinds = Vec::new();
    for civ in [1, 2, 3, 4] {
        let meant = lineup.of(civ).player_in(&s.game, 7, civ).unwrap();
        let seated = s.game.players[usize::from(civ)].as_ref().unwrap();
        kinds.push(kind(seated.as_ref()));
        assert_eq!(kinds.last(), Some(&kind(meant.as_ref())), "civ {civ}");
    }
    let all = kinds.clone();
    kinds.sort_unstable();
    kinds.dedup();
    // The character and the new one of ours look alike from here; the others do not.
    assert_eq!(kinds.len(), 3, "{all:?}");
}
