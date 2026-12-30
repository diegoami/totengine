use super::*;
use crate::events::{Ctx, EventEngine};
use crate::player::Order;
use crate::scripts::{Answer, Board, Hook, ScriptHost, ScriptNews};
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
        events: Some(parse_events(text).unwrap()),
        ends: last
            .map(|event| End::new(event, k + 1))
            .into_iter()
            .collect(),
        ..Default::default()
    };
    files.iter().enumerate().map(part).collect()
}

/// The engine with the first part's events.
fn engine(parts: &[Part]) -> EventEngine {
    EventEngine::new(parts[0].events.clone().unwrap())
}

fn two(player: u8) -> EventEngine {
    let parts = parts(&[(FIRST, Some(1)), (SECOND, None)]);
    engine(&parts).with_parts(parts, player)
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
        events.parts.as_mut().unwrap().happened(1, &HashSet::new());
    };
    let (first, second) = (unit(&game, 1).unwrap(), unit(&game, 2).unwrap());
    // Only the event with the message counts.
    for other in [0, 2, 3] {
        let events = game.events.as_mut().unwrap();
        events
            .parts
            .as_mut()
            .unwrap()
            .happened(other, &HashSet::new());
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
        engine(&parts).with_parts(parts, 1).has_parts()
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
        parts.push(Part {
            events: Some(events),
            ends: end
                .map(|event| End::new(event, k + 1))
                .into_iter()
                .collect(),
            ..Default::default()
        });
    }
    let events = engine(&parts).with_parts(parts.into(), 1);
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
        let mut events = engine(&parts).with_parts(parts, 1);
        events.civ_names = names.map(String::from);
        events.spend(&numbers(field[0]));
        events.flags = std::array::from_fn(|c| numbers(field[1])[c] as u32);
        events.pending.push((0, 3, Ctx::default()));
        events.parts.as_mut().unwrap().happened(0, &HashSet::new());
        assert_eq!(events.next_part(), Some((0, 1)));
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
    let mut game = game(engine(&parts).with_parts(parts, 1));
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

fn rules_with(changes: &[(&str, &str)]) -> Arc<Rules> {
    let text = changes.iter().fold(RULES.to_string(), |text, (old, new)| {
        assert_eq!(text.matches(old).count(), 1, "{old}");
        text.replace(old, new)
    });
    Arc::new(tot_kit::parse_rules(&text))
}

const WARRIORS: &str = "Warriors, nil, 0, 1., 0, 1a";

/// Summer and winter with the same events, which end each: winter comes on turn 8, summer again on turn 9.
fn seasons(summer: Arc<Rules>, winter: Arc<Rules>) -> EventEngine {
    let events = "@IF\nTURN\nturn=8\n@THEN\nTEXT\nsnow\nENDTEXT\nJUSTONCE\n@ENDIF\n\
        @IF\nTURN\nturn=9\n@THEN\nTEXT\nthaw\nENDTEXT\nJUSTONCE\n@ENDIF\n";
    let part = |rules, name: &str| Part {
        events: None,
        rules: Some(rules),
        ends: vec![End::new(0, 1), End::new(1, 0)],
        name: name.into(),
        ..Default::default()
    };
    let parts = [part(summer, "Summer"), part(winter, "Winter")];
    EventEngine::new(parse_events(events).unwrap()).with_parts(parts.into(), 1)
}

/// Where only the Rules are exchanged the events go on, and what a script has written into another cell stays.
#[test]
fn the_rules_change_and_the_events_go_on() {
    let winter = rules_with(&[
        (WARRIORS, "Skiers, nil, 0, 2., 0, 4a"),
        (
            "@TERRAIN\nDesert, 1, 1, 0, 1, 0",
            "@TERRAIN\nDesert, 3, 1, 0, 1, 0",
        ),
    ]);
    let mut game = game(seasons(rules_with(&[]), winter));
    game.correct(1, FILES_CHANGE).unwrap();
    game.world.human_mask = 0;
    let defence = |game: &mut Game| {
        let units = game.rules.sections.get_mut("UNITS").unwrap();
        units.rows[1][6].clone_from(&"7d".to_string());
    };
    defence(&mut game);
    let lines = tot_kit::emit_rules(&game.rules);
    let row = |game: &Game| game.rules.section("UNITS").unwrap().rows[1][..7].join(",");
    let desert = |game: &Game| game.rules.section("TERRAIN").unwrap().rows[0][1].clone();
    game.close_turn();
    game.begin_turn(1);
    let snow = "The rules of the scenario change: Winter. Its files have been changed for you.";
    assert_eq!(said(&game), ["snow", snow]);
    assert_eq!(row(&game), "Skiers,nil,0,2.,0,4a,7d");
    assert_eq!(desert(&game), "3");
    // The players have to read them again, and a saved game knows its Rules by the file's own lines.
    assert_eq!(game.rules_news, 0xff);
    assert_eq!(tot_kit::emit_rules(&game.rules), lines);
    assert_eq!(game.events.as_ref().unwrap().fired_count(), 1);
    game.close_turn();
    game.begin_turn(1);
    assert_eq!(said(&game).len(), 4);
    assert_eq!(row(&game), "Warriors,nil,0,1.,0,1a,7d");
    assert_eq!(desert(&game), "1");
}

/// The road steps of a move change with the season. What a unit has spent stays spent, in the steps it was counted in.
#[test]
fn what_a_unit_has_spent_stays_spent() {
    for (spent, then) in [(0, 2), (1, 1), (2, 0), (3, 0)] {
        let winter = rules_with(&[("3 ; road", "2 ; road")]);
        let mut game = game(seasons(rules_with(&[]), winter));
        // Summer alone would not ask for this: its moves have three steps.
        let which = FILES_CHANGE | crate::movement::ROAD_STEPS;
        assert_eq!(game.useful_corrections() & which, which);
        game.correct(1, which).unwrap();
        let unit = game
            .world
            .units
            .iter()
            .position(|u| u.id != 0 && u.owner == 1);
        let unit = unit.unwrap();
        game.world.units[unit].moves_left = 3 - spent;
        let parts = game.events.as_ref().unwrap().parts.clone().unwrap();
        let rules = |k: usize| parts.parts[k].rules.clone().unwrap();
        game.change_rules(&rules(0), &rules(1));
        assert_eq!(game.world.units[unit].moves_left, then, "{spent}");
    }
}

/// An end can hang on what has happened: the first that fits.
#[test]
fn an_end_may_hang_on_an_event_that_has_happened() {
    let part = |ends| Part {
        ends,
        ..Default::default()
    };
    let with = |after, to, if_any: &[usize]| End {
        after,
        to,
        if_any: if_any.to_vec(),
    };
    let ends = vec![with(5, 2, &[1, 3]), with(5, 1, &[])];
    let parts: Arc<[Part]> = [part(ends), part(vec![]), part(vec![])].into();
    for (once, to) in [(vec![], 1), (vec![0, 2], 1), (vec![3], 2), (vec![1, 3], 2)] {
        let mut parts = Parts::new(parts.clone(), 1, 6).unwrap();
        parts.happened(4, &HashSet::new());
        assert_eq!(parts.due, None);
        parts.happened(5, &once.iter().copied().collect());
        assert_eq!(parts.due, Some((to, 5)), "{once:?}");
    }
    assert!(Parts::new(parts, 1, 5).is_none());
}

/// A table with other rows is taken whole, one that was not there is made.
#[test]
fn exchanged_tables_may_have_other_rows() {
    let more = rules_with(&[
        ("Grassland,", "Snow, 4, 1, 0, 0, 0\nGrassland,"),
        ("@TERRAIN", "@NEW\n1\n@TERRAIN"),
    ]);
    let old = rules_with(&[]);
    let mut rules = (*old).clone();
    exchange(&mut rules, &old, &more);
    for table in ["TERRAIN", "NEW", "UNITS", "COSMIC"] {
        assert_eq!(
            rules.section(table).unwrap().rows,
            more.section(table).unwrap().rows
        );
    }
}

/// In a game on several maps the grounds of the others stand behind those of the first, and each changes by its own table.
#[test]
fn the_grounds_of_other_maps_change_with_theirs() {
    let below = "Grassland, 1, 1, 2, 0, 0\n@TERRAIN1\nCave, 1, 1, 0, 1, 0\nLake, 1, 1, 2, 0, 0\n";
    let ground = |cost: &str| below.replace("Cave, 1", &format!("Cave, {cost}"));
    let rules = |cost: &str| rules_with(&[("Grassland, 1, 1, 2, 0, 0\n", &ground(cost))]);
    let mut game = game(seasons(rules("1"), rules("5")));
    game.rules = (*rules("1")).clone();
    crate::several_maps::add_ground(&mut game.rules);
    let rows = |game: &Game| game.rules.section("TERRAIN").unwrap().rows.clone();
    let before = rows(&game);
    let cave = crate::several_maps::GROUND_APART;
    assert_eq!(
        (&before[cave][0], &before[cave][1]),
        (&"Cave".into(), &"1".into())
    );
    let surface = game.world.map.terrain.clone();
    game.world.map.terrain.extend(surface);
    assert_eq!(game.world.map.maps(), 2);
    game.change_rules(&rules("1"), &rules("5"));
    let mut wanted = before;
    wanted[cave][1] = "5".into();
    assert!(rows(&game) == wanted, "only the cave has changed");
}

/// Who takes a city before the part that ends with it is told so, and nothing else changes.
#[test]
fn a_city_taken_too_early_is_told() {
    let first = "@IF\nTURN\nturn=8\n@THEN\nTEXT\nnext\nENDTEXT\n@ENDIF\n";
    for (holder, told) in [(1, 1), (2, 0)] {
        let mut game = game(EventEngine::new(parse_events(first).unwrap()));
        let who = game.world.civ_name(1);
        let second = format!(
            "@IF\nCITYTAKEN\ncity=Croton\nattacker={who}\ndefender=ANYBODY\n@THEN\nTEXT\nwell done\nENDTEXT\n@ENDIF\n"
        );
        let parts = parts(&[(first, Some(0)), (&second, Some(0)), (first, None)]);
        game.events = Some(engine(&parts).with_parts(parts, 1));
        game.correct(1, FILES_CHANGE).unwrap();
        game.world.human_mask = 0;
        game.world.cities[0].name = "Croton".into();
        game.world.cities[0].owner = holder;
        game.world.cities[0].city_id = 7;
        game.close_turn();
        game.begin_turn(1);
        let line =
            format!("This part ends when the {who} capture Croton, which is theirs already.");
        let count = said(&game).iter().filter(|t| t.starts_with(&line)).count();
        assert_eq!(count, told);
    }
}

/// Scripts that say what the test puts here, and keep the Rules they are given.
#[derive(Default)]
struct Speaker {
    says: std::sync::Mutex<Vec<ScriptNews>>,
    rules: std::sync::Mutex<Option<Rules>>,
}

impl ScriptHost for Speaker {
    fn call(&self, _: Board<'_>, _: Hook<'_>) -> Answer {
        Answer::None
    }
    fn set_rules(&self, rules: &Rules) {
        *self.rules.lock().unwrap() = Some(rules.clone());
    }
    fn new_rules(&self) -> Option<Rules> {
        None
    }
    fn news(&self) -> Vec<ScriptNews> {
        std::mem::take(&mut self.says.lock().unwrap())
    }
}

/// Where scripts tell the player to change the Rules, their words lead to the part that has them, from any other; they wait
/// for the player's turn as an event's do, and the scripts get the Rules as well.
#[test]
fn the_words_of_a_script_change_the_rules() {
    let warriors = |attack: &str| {
        let row = format!("Warriors, nil, 0, 1., 0, {attack}a");
        rules_with(&[(WARRIORS, &row)])
    };
    let part = |(attack, told): (&str, &str)| Part {
        rules: Some(warriors(attack)),
        told: told.into(),
        ..Default::default()
    };
    let parts = [("1", ""), ("2", "winter ONE"), ("3", "winter TWO")];
    let parts: Arc<[Part]> = parts.map(part).into();
    let with = |corrected: bool| {
        let events = EventEngine::new(Default::default()).with_parts(parts.clone(), 1);
        let mut game = game(events);
        if corrected {
            game.correct(1, FILES_CHANGE).unwrap();
        }
        game.world.human_mask = 0;
        let host = Arc::new(Speaker::default());
        game.world.give_scripts(host.clone());
        (game, host)
    };
    let attack = |rules: &Rules| rules.section("UNITS").unwrap().rows[1][5].clone();
    let (mut game, host) = with(true);
    let mut round = |news: Vec<ScriptNews>| {
        *host.says.lock().unwrap() = news;
        game.close_turn();
        game.after_scripts();
        let before = attack(&game.rules);
        game.begin_turn(1);
        if let Some(rules) = &*host.rules.lock().unwrap() {
            assert_eq!(attack(rules), attack(&game.rules));
        }
        let changes = said(&game)
            .iter()
            .filter(|t| t.contains("The rules"))
            .count();
        (before, attack(&game.rules), changes)
    };
    let words = |text: &str| ScriptNews::Text(text.into());
    let seen = |before: &str, now: &str, changes| (before.into(), now.into(), changes);
    // Neither other words, nor none, nor a trouble or a sound of that name.
    let trouble = ScriptNews::Trouble("winter ONE".into());
    let sound = ScriptNews::Sound("winter ONE".into());
    let other = vec![words("Winter one"), words(""), trouble, sound];
    assert_eq!(round(other), seen("1a", "1a", 0));
    let pictured = ScriptNews::Pictured("It is winter TWO.".into(), Vec::new());
    assert_eq!(round(vec![pictured]), seen("1a", "3a", 1));
    // The words that are in force already change nothing.
    assert_eq!(round(vec![words("winter TWO")]), seen("3a", "3a", 1));
    let both = vec![words("winter TWO"), words("winter ONE\nor so")];
    assert_eq!(round(both), seen("3a", "2a", 2));

    let (mut game, host) = with(false);
    host.says.lock().unwrap().push(words("winter ONE"));
    game.after_scripts();
    game.close_turn();
    game.begin_turn(1);
    assert_eq!(
        (attack(&game.rules), said(&game)),
        ("1a".into(), vec!["winter ONE"])
    );
}

/// The rows of `@COSMIC` of a later part are read as those of the first ([`crate::odd_rules`]).
#[test]
fn odd_rules_of_a_later_part_stay_in_their_bounds() {
    let mut game = game(two(1));
    let later = rules_with(&[]);
    let mut odd = (*later).clone();
    odd.set_cosmic_row(0, 0);
    let steps = |game: &Game| game.as_this_game_has(&odd).cosmic_row(0);
    assert_eq!(steps(&game), Some(0));
    game.world.corrections |= crate::odd_rules::ODD_RULES;
    assert_eq!(steps(&game), Some(1));
}
