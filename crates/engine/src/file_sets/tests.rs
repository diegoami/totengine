use super::*;
use crate::events::{Ctx, EventEngine};
use crate::player::Order;
use std::path::PathBuf;
use tot_kit::parse_events;

/// The first part ends on turn 8 with event 1. Event 0 has happened once by then, and what event 2 has put off for a turn
/// is still to come. The second part has the same first event, to happen once.
const FIRST: &str = "@INITFLAG\n\
@IF\nTURN\nturn=8\n@THEN\nTEXT\nonce\nENDTEXT\nJUSTONCE\n@ENDIF\n\
@IF\nTURN\nturn=8\n@THEN\nTEXT\nsave and load\nENDTEXT\n@ENDIF\n\
@IF\nTURN\nturn=8\n@THEN\nDELAY\ndelay=1\nTEXT\ntoo late\nENDTEXT\n@ENDIF\n\
@IF\nTURN\nturn=9\n@THEN\nTEXT\nstill the first\nENDTEXT\n@ENDIF\n";
const SECOND: &str = "@IF\nTURN\nturn=9\n@THEN\nTEXT\nonce more\nENDTEXT\nJUSTONCE\n@ENDIF\n\
@IF\nTURN\nturn=8\n@THEN\nTEXT\ntoo early\nENDTEXT\n@ENDIF\n\
@IF\nSCENARIOLOADED\n@THEN\nTEXT\nwelcome\nENDTEXT\n@ENDIF\n";
const SECOND_BEGINS: &str =
    "Part 2 of 2 of the scenario begins. Its files have been changed for you.";

fn parts(files: &[(&str, Option<usize>)]) -> Arc<[Part]> {
    let part = |(k, &(text, last)): (usize, &(&str, Option<usize>))| Part {
        events: parse_events(text).unwrap(),
        ends_after: last.map(|event| (event, k + 1)),
    };
    files.iter().enumerate().map(part).collect()
}

fn two(player: u8) -> EventEngine {
    let parts = parts(&[(FIRST, Some(1)), (SECOND, None)]);
    EventEngine::new(parts[0].events.clone()).with_parts(parts, player)
}

const RULES: &str = "@COSMIC\n3 ; road\n2 ; trireme\n2 ; food each citizen eats\n\
10 ; rows in food box\n10 ; rows in shield box\n1 ; settlers eat (low)\n2 ; settlers eat (high)\n\
@UNITS\nSettlers, nil, 0, 1., 0, 0a, 1d, 1h, 1f, 3, 0, 5, nil, 000000000000000\n\
Warriors, nil, 0, 1., 0, 1a, 1d, 1h, 1f, 1, 0, 1, nil, 000000000000000\n\
@TERRAIN\nDesert, 1, 1, 0, 1, 0\nGrassland, 1, 1, 2, 0, 0\n";

/// On turn 7, with units of the civs 1 and 2.
fn game(events: EventEngine) -> Game {
    let save = crate::tests_support::synthetic_save_bytes();
    let mut game = Game::new("t.sav", &save, 5, tot_kit::parse_rules(RULES), Some(events)).unwrap();
    game.world.turn = 7;
    assert!(game.world.civ_alive(1) && game.world.civ_alive(2) && !game.world.civ_alive(5));
    game
}

fn texts(events: &EventEngine) -> Vec<&str> {
    events.log.iter().map(|t| t.text.as_str()).collect()
}

fn said(game: &Game) -> Vec<&str> {
    texts(game.events.as_ref().unwrap())
}

/// The change comes when the player's turn has begun, not before; nothing of the old file goes on, and the new one begins
/// with its SCENARIOLOADED events and an empty memory.
#[test]
fn the_next_files_come_with_the_players_turn() {
    for player in [1, 2] {
        let mut game = game(two(player));
        game.correct(1, FILES_CHANGE).unwrap();
        game.world.human_mask = 0;
        game.close_turn();
        let old = ["once", "save and load"];
        assert_eq!((game.world.turn, said(&game)), (8, old.to_vec()));
        for civ in [1, 2] {
            assert_eq!(said(&game).len(), if civ > player { 4 } else { 2 });
            game.begin_turn(civ);
        }
        let now = ["once", "save and load", SECOND_BEGINS, "welcome"];
        assert_eq!(said(&game), now);
        let events = game.events.as_ref().unwrap();
        assert_eq!((events.fired_count(), events.pending.len()), (0, 0));
        game.close_turn();
        game.begin_turn(player);
        assert_eq!(said(&game)[4..], ["once more"]);
    }
}

/// A person decides, whoever the scenario is about, and what falls due in that turn comes at once.
#[test]
fn what_the_person_brings_about_changes_the_files_at_once() {
    let mut game = game(two(1));
    game.correct(2, FILES_CHANGE).unwrap();
    game.world.human_mask = 1 << 2;
    game.begin_turn(1);
    game.begin_turn(2);
    let unit = |game: &Game, civ| {
        game.world
            .units
            .iter()
            .position(|u| u.id != 0 && u.owner == civ)
    };
    let due = |game: &mut Game| {
        let events = game.events.as_mut().unwrap();
        events.parts.as_mut().unwrap().happened(1);
    };
    let (first, second) = (unit(&game, 1).unwrap(), unit(&game, 2).unwrap());
    // Only the event with the message counts.
    for other in [0, 2, 3] {
        let events = game.events.as_mut().unwrap();
        events.parts.as_mut().unwrap().happened(other);
        game.submit(2, Order::SkipUnit { unit: second });
        assert!(said(&game).is_empty(), "{other}");
    }
    due(&mut game);
    game.submit(1, Order::SkipUnit { unit: first });
    assert!(said(&game).is_empty());
    game.submit(2, Order::SkipUnit { unit: second });
    assert_eq!(said(&game), [SECOND_BEGINS, "welcome"]);
    // The last part has no end.
    due(&mut game);
    game.submit(2, Order::SkipUnit { unit: second });
    assert_eq!(said(&game).len(), 2);
}

/// When the player is dead the seasons go on all the same.
#[test]
fn without_its_player_a_scenario_goes_on_with_whoever_comes_next() {
    let mut game = game(two(5));
    game.correct(1, FILES_CHANGE).unwrap();
    game.world.human_mask = 0;
    game.close_turn();
    game.begin_turn(1);
    assert_eq!(said(&game)[2], SECOND_BEGINS);
}

/// Older games, which have not asked for the correction, go on with the first files.
#[test]
fn without_the_correction_the_first_files_stay() {
    let mut game = game(two(1));
    game.world.human_mask = 0;
    for _ in 0..2 {
        game.close_turn();
        game.begin_turn(1);
    }
    assert_eq!(
        said(&game),
        ["once", "save and load", "too late", "still the first"]
    );
}

/// Files that do not fit are none.
#[test]
fn parts_must_fit_their_files() {
    let with = |files: &[(&str, Option<usize>)]| {
        let parts = parts(files);
        EventEngine::new(parts[0].events.clone())
            .with_parts(parts, 1)
            .has_parts()
    };
    assert!(with(&[(FIRST, Some(3)), (SECOND, None)]));
    for wrong in [
        &[(FIRST, None)][..],
        &[(FIRST, Some(4)), (SECOND, None)],
        &[(FIRST, Some(1)), (SECOND, Some(0))],
    ] {
        assert!(!with(wrong));
    }
}

/// Hannibal from Placentia to Rome: each city ends a part, and only in its own part. Self-skips without `CIVTOT_HOME`.
#[test]
fn installed_hannibal_goes_through_its_five_parts() {
    let Some(home) = std::env::var_os("CIVTOT_HOME").map(PathBuf::from) else {
        return;
    };
    let folder = home.join("Scenario/Hannibal");
    let read = |path: String| {
        let bytes = std::fs::read(folder.join(path)).ok()?;
        tot_kit::parse_events_apart(&tot_kit::latin1(&bytes)).ok()
    };
    let ends = [Some(70), Some(73), Some(64), Some(53), None];
    let mut parts = Vec::new();
    for (k, end) in ends.into_iter().enumerate() {
        let path = |name: &str| format!("Part{0}/{name}{0}_base.txt", k + 1);
        let Some(events) = read(path("events")).or_else(|| read(path("Events"))) else {
            return;
        };
        let ends_after = end.map(|event| (event, k + 1));
        parts.push(Part { events, ends_after });
    }
    let events = EventEngine::new(parts[0].events.clone()).with_parts(parts.into(), 1);
    let mut game = game(events);
    game.correct(1, FILES_CHANGE).unwrap();
    game.world.human_mask = 0;
    let unit = game
        .world
        .units
        .iter()
        .position(|u| u.id != 0 && u.owner == 1);
    let unit = unit.unwrap();
    game.begin_turn(1);
    let cities = ["Placentia", "Hadria", "Croton", "Lilybaeum"];
    for (part, city) in cities.into_iter().enumerate() {
        // The next part's city does not count yet.
        let next = cities.get(part + 1).copied().unwrap_or("Nowhere");
        for (taken, now) in [(next, part), (city, part + 1)] {
            let ctx = Ctx {
                city: Some(taken.into()),
                attacker: Some("Carthaginians".into()),
                defender: Some("Romans".into()),
                ..Default::default()
            };
            let events = game.events.as_mut().unwrap();
            events.fire("CITYTAKEN", &ctx);
            game.submit(1, Order::SkipUnit { unit });
            let events = game.events.as_ref().unwrap();
            assert_eq!(events.parts.as_ref().unwrap().at, now, "{city}");
        }
    }
    let begun = said(&game)
        .iter()
        .filter(|t| t.starts_with("Part "))
        .count();
    assert_eq!(begun, 4);
}

/// The original's own load of a saved game whose events were taken out, with another Events.txt beside it
/// (`tools/file_change_check.py`): the same events act, and the old ones have left nothing.
#[test]
fn native_change_of_files() {
    let vectors = include_str!("../../../../docs/evidence/file-change-vectors.txt");
    let names = [
        "Raiders",
        "Reds",
        "Blues",
        "Greens",
        "Old Golds",
        "Whites",
        "Blacks",
        "Greys",
    ];
    let mut count = 0;
    for line in vectors.lines().filter(|l| !l.starts_with('#')) {
        let field: Vec<&str> = line.split('\t').collect();
        let numbers = |text: &str| -> Vec<usize> {
            let parts = text.split(',').filter(|n| *n != "-");
            parts.map(|n| n.parse().unwrap()).collect()
        };
        let [old, new] = [field[2], field[3]].map(|t| t.replace('|', "\n"));
        let parts = parts(&[(&old, Some(0)), (&new, None)]);
        let mut events = EventEngine::new(parts[0].events.clone()).with_parts(parts, 1);
        events.civ_names = names.map(String::from);
        events.spend(&numbers(field[0]));
        events.flags = std::array::from_fn(|c| numbers(field[1])[c] as u32);
        events.pending.push((0, 3, Ctx::default()));
        events.parts.as_mut().unwrap().happened(0);
        assert_eq!(events.next_part(), Some((1, 2)));
        assert_eq!((events.fired_count(), events.flags), (0, [0; 8]), "{line}");
        assert!(events.pending.is_empty(), "{line}");
        // Each event pays its own number and a hundred.
        let paid: Vec<usize> = (events.fire("SCENARIOLOADED", &Ctx::default()).iter())
            .map(|e| match e {
                crate::events::Effect::ChangeMoney { amount, .. } => *amount as usize - 101,
                other => panic!("{other:?}"),
            })
            .collect();
        assert_eq!(paid, numbers(field[4]), "{line}");
        count += 1;
    }
    assert_eq!(count, 600);
}

/// A message that is put off ends the part when it is shown.
#[test]
fn a_delayed_message_ends_the_part_when_it_comes() {
    let parts = parts(&[(FIRST, Some(2)), (SECOND, None)]);
    let mut game = game(EventEngine::new(parts[0].events.clone()).with_parts(parts, 1));
    game.correct(1, FILES_CHANGE).unwrap();
    game.world.human_mask = 0;
    for texts in [2, 6] {
        game.close_turn();
        game.begin_turn(1);
        assert_eq!(said(&game).len(), texts);
    }
    let last = ["too late", "still the first", SECOND_BEGINS, "welcome"];
    assert_eq!(said(&game)[2..], last);
}
