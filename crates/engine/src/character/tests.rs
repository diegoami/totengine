use super::*;
use crate::campaign::{AiPolicy, Campaign};
use crate::human::{HumanSession, ScenarioInput};
use crate::lineup::LineUp;
use crate::native_ai::tests::{config, rules};
use crate::player::Game;
use AiPolicy::{BuiltIn1, Character1, OriginalUnits1};

const HEAD: &str = "character-1\nscenario 0123456789abcdef\n";
const KEEN: Temper = Temper {
    attack: 1,
    expand: 1,
    civilize: -1,
};

fn sheet(lines: &str) -> Result<Sheet, String> {
    Sheet::parse(&format!("{HEAD}{lines}"))
}

#[test]
fn a_sheet_is_read_or_refused_with_its_line() {
    let hold = sheet("1 hold 2 3 near build")
        .unwrap()
        .cast
        .of(1)
        .hold
        .unwrap();
    assert_eq!((hold.minor, hold.major), (2, 3));
    let means = (hold.stay, hold.build, hold.send, hold.near);
    assert_eq!(means, (false, true, false, true));
    let s = sheet("\n# A remark.\n5 temper 1 1 -1 # and another\n").unwrap();
    assert_eq!(s.scenario, 0x0123_4567_89ab_cdef);
    assert_eq!(s.cast.of(5).temper, Some(KEEN));
    let with: Vec<u8> = (0..8).filter(|&c| s.cast.has(c)).collect();
    assert_eq!(with, [5]);
    assert_eq!(sheet("").unwrap().cast, Cast::default());
    // A game without settings keeps the fingerprint it had before there were any.
    assert_eq!(
        (Cast::default().digest(), s.cast.digest().is_some()),
        (None, true)
    );
    for (bad, why) in [
        ("0 temper 0 0 0", "line 3"),
        ("8 temper 0 0 0", "line 3"),
        ("x", "line 3"),
        ("1 temper 0 0", "no such setting"),
        ("1 temper 0 2 0", "line 3"),
        ("1 temper 0 0 0\n1 temper 0 0 0", "line 4"),
        ("1 mood 3", "no such setting"),
        ("1 hold 2 3", "hold has"),
        ("1 hold 2 3 near", "hold has"),
        ("1 hold 2 10 stay", "hold has"),
        ("1 hold 2 3 stay stay", "hold has"),
        ("1 hold 2 3 fight", "hold has"),
        ("1 hold 2 3 stay\n1 hold 2 3 stay", "line 4"),
    ] {
        let told = sheet(bad).unwrap_err();
        assert!(told.contains(why), "{bad}: {told}");
    }
    for bad in [
        "",
        "original-units-1",
        "character-1",
        "character-1\nscenario 12",
    ] {
        assert!(Sheet::parse(bad).is_err(), "{bad}");
    }
}

/// Ours are sound, each for another scenario, and hold numbers and remarks only.
#[test]
fn our_own_sheets_are_sound() {
    let mut seen = Vec::new();
    for text in SHEETS {
        let s = Sheet::parse(text).unwrap();
        assert_eq!(Sheet::shipped(s.scenario), Some(s));
        assert_ne!(s.cast, Cast::default());
        assert!(!seen.contains(&s.scenario));
        seen.push(s.scenario);
    }
    assert_eq!(Sheet::shipped(1), None);
}

/// It is a policy of watched seats and of nothing else, and never goes by the original's name.
#[test]
fn only_a_watched_seat_takes_it() {
    let line = LineUp::parse("original-units-1,1=character-1,2=builtin-1").unwrap();
    assert_eq!((line.of(1), line.characters()), (Character1, 1 << 1));
    assert_eq!((line.others(), line.has_the_originals()), (1 << 2, true));
    assert_eq!(
        line.to_string(),
        "original-units-1,1=character-1,2=builtin-1"
    );
    assert!(LineUp::from(Character1).has_the_originals());
    assert_eq!(Character1.id(), "character-1");
    // Saves and tools read their policy with this.
    assert!(AiPolicy::parse("character-1").is_err());
    assert!(Campaign::with_policy(config(1), rules(), Character1).is_err());
    let person = HumanSession::generated_with_policy(config(1), rules(), 1, Character1);
    assert!(person.is_err_and(|why| why.contains("watched")));
}

fn game(lineup: LineUp, cast: Cast) -> Game {
    let config = config(1);
    let mut game = Game::generated(config, rules()).unwrap();
    game.world.human_mask = 0;
    game.world.cast = cast.only(lineup.characters());
    if lineup.others() != 0 {
        game.world.others_play(lineup.others());
    }
    for civ in config.slots(&game.rules).unwrap() {
        let player = lineup.of(civ).player_in(&game, 1, civ).unwrap();
        game.players[usize::from(civ)] = Some(player);
    }
    game
}

/// An empty character plays the game of `original-units-1`: the same orders, the same world, the same draws. A
/// temper changes it, and one at a seat of `original-units-1` is not read.
#[test]
fn without_settings_it_is_the_same_game() {
    let play = |lineup: LineUp, cast: Cast| {
        let mut g = game(lineup, cast);
        for _ in 0..60 {
            g.play_turn();
        }
        (g.log().to_string(), g.world.checksum())
    };
    let plain = LineUp::from(OriginalUnits1);
    let wanted = play(plain, Cast::default());
    let keen = sheet("1 temper 1 1 -1\n2 temper 1 1 -1").unwrap().cast;
    assert!(play(plain, keen) == wanted);
    assert!(play(Character1.into(), Cast::default()) == wanted);
    assert!(play(plain.with(2, Character1), Cast::default()) == wanted);
    assert!(play(plain.with(2, Character1), keen).0 != wanted.0);
}

/// The temper stands in for the leader's row wherever a trait is asked for.
#[test]
fn a_temper_stands_in_for_the_leaders() {
    let rules = rules();
    let mut w = game(OriginalUnits1.into(), Cast::default()).world;
    let civ = usize::from(w.living_civs()[0]);
    let read = |w: &WorldState| {
        let research = crate::ai_research::ValueContext::from_world(w, &rules, civ as u8);
        let (attack, civilize) = w.leader_temper(&rules, civ);
        let expand = w.leader_expansion(&rules, civ);
        (attack, expand, civilize, research.unwrap().leader_modifier)
    };
    let leader = read(&w);
    for t in [
        KEEN,
        Temper {
            attack: -1,
            expand: 0,
            civilize: 1,
        },
    ] {
        w.cast.0[civ].temper = Some(t);
        let own = [t.attack, t.expand, t.civilize].map(i32::from);
        assert_eq!(read(&w), (own[0], own[1], own[2], t.civilize));
    }
    // Another civ keeps its leader's, and so does this one when a new tribe has taken the slot.
    let other = w.living_civs()[1];
    w.cast.0[civ].temper = None;
    w.cast.0[usize::from(other)].temper = Some(KEEN);
    assert_eq!(read(&w), leader);
}

#[test]
fn a_new_tribe_has_no_character() {
    let keen = sheet("1 temper 1 1 -1\n2 temper 1 1 -1").unwrap().cast;
    let mut g = game(Character1.into(), keen);
    let mut before = g.world.checksum();
    g.play_turn();
    assert!(g.world.cast.has(1) && g.world.cast.has(2));
    assert_ne!(std::mem::replace(&mut before, g.world.checksum()), before);
    g.world.ai_state.leader_ids[2] += 1;
    g.play_turn();
    assert!(g.world.cast.has(1) && !g.world.cast.has(2));
    // The checksum tells the settings apart.
    let mut other = g.world.clone();
    other.cast.forget(1);
    assert_ne!(g.world.checksum(), other.checksum());
}

/// The installed scenarios, if there are any: the empty character gives the orders of `original-units-1`. The first
/// rounds; `CHARACTER_ROUNDS` asks for more (204 play all four to their deadlines).
#[test]
fn an_empty_character_plays_the_scenarios_as_the_original_policy_does() {
    let Some(home) = std::env::var_os("CIVTOT_HOME").map(std::path::PathBuf::from) else {
        return;
    };
    let rounds = std::env::var("CHARACTER_ROUNDS").map_or(4, |r| r.parse().unwrap());
    let games: Vec<_> = [
        "FallRome/ROMFALL.scn",
        "Scenario/ToT_AE-1200BC/ae-1200b.scn",
        "Scenario/Hannibal/Hannibal.scn",
        "Scenario/ToT_Constantine/Const.scn",
    ]
    .iter()
    .map(|name| home.join(name))
    .filter(|path| path.is_file())
    .map(|path| std::thread::spawn(move || same_game(&path, rounds)))
    .collect();
    for game in games {
        game.join().unwrap();
    }
}

fn same_game(path: &std::path::Path, rounds: u32) {
    let bytes = std::fs::read(path).unwrap();
    let text = |name: &str| {
        let folder = std::fs::read_dir(path.parent().unwrap()).unwrap().flatten();
        let mut files = folder.map(|e| e.path());
        let is = |p: &std::path::PathBuf| p.file_name().unwrap().eq_ignore_ascii_case(name);
        files
            .find(is)
            .map(|p| tot_kit::latin1(&std::fs::read(p).unwrap()))
    };
    let rules = tot_kit::parse_rules(&text("Rules.txt").unwrap());
    let events = text("Events.txt").and_then(|t| tot_kit::parse_events(&t).ok());
    let saved = tot_kit::parse_sav(&bytes).unwrap();
    let empty = Sheet {
        scenario: scenario_key(&saved),
        cast: Cast::default(),
    };
    let begin = |bot: LineUp, sheet: Sheet| {
        let input = ScenarioInput {
            path: "scenario",
            snapshot: &bytes,
            rules: rules.clone(),
            events: events.clone().map(crate::events::EventEngine::new),
        };
        HumanSession::watch_scenario_with(input, 1, bot, Some(sheet), 3)
    };
    let wrong = Sheet {
        scenario: 0,
        ..empty
    };
    assert!(begin(Character1.into(), wrong).is_err());
    let mut games = [
        LineUp::from(OriginalUnits1),
        Character1.into(),
        LineUp::from(OriginalUnits1).with(1, Character1),
    ]
    .map(|bot| begin(bot, empty).unwrap());
    let mut played = 0;
    while played < rounds {
        let ends_round = games[0].watched_mover().is_none();
        let done = games.each_mut().map(|g| g.advance(1));
        assert_eq!([done[0]; 3], done, "{path:?}");
        if done[0] == 0 {
            break;
        }
        if ends_round {
            played += 1;
            let marks = (games.each_ref())
                .map(|g| g.trace_for_tests())
                .map(|(log, sum)| (log.len(), sum));
            assert!(
                marks[1..].iter().all(|m| *m == marks[0]),
                "{path:?}, round {played}"
            );
        }
    }
    let logs = games.each_ref().map(|g| g.trace_for_tests().0);
    assert!(logs[1..].iter().all(|l| *l == logs[0]), "{path:?}");
    assert!(played > 0 && games[0].unported_reads() == 0);
}

/// A game that mixes them all: a character counts as one of the AI's own civs, not as another's.
#[test]
fn it_sits_beside_the_others() {
    let line = LineUp::from(OriginalUnits1)
        .with(1, Character1)
        .with(3, BuiltIn1);
    let keen = sheet("1 temper 1 1 -1").unwrap().cast;
    let mut g = game(line, keen);
    for _ in 0..40 {
        g.play_turn();
    }
    let ai = g.world.native_ai.as_ref().unwrap();
    assert_eq!(
        (ai.others, ai.civs >> 3 & 1, ai.civs >> 1 & 1),
        (1 << 3, 0, 1)
    );
    assert_eq!((ai.tally.missing, ai.tally.off_the_map), (0, 0));
}
