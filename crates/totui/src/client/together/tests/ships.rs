//! The program for standard games (`tools/player/tweaks/standard_games.py`) beside a person, in a game from the page.
use super::*;
use crate::programs::{all, made_up, World};
use std::collections::BTreeMap;

const MODULE: &str = "tweaks.standard_games";

/// A new game with the settings of its tests, for the n-th people, with the program beside the person.
fn begun(scratch: &Path, seed: u64, tribe: usize) -> Option<Client> {
    let home = home()?;
    let mut p = all().iter().find(|p| p.id == "civil-war-south")?.clone();
    (p.id, p.name) = ("standard-games".into(), "the spaceship program".into());
    (p.scenario, p.mark, p.civ, p.side) = Default::default();
    (p.module, p.sacrifices) = (MODULE.into(), None);
    p.world = Some(World {
        kind: "original".into(),
        size: [50, 80],
        sides: 5,
    });
    p.measured.truncate(1);
    (p.measured[0].difficulty, p.measured[0].barbarians) = (2, 2);
    made_up(vec![p]);
    let mut c = Client::with_fallback(home, scratch.join("saves"), None);
    c.seed = seed.to_string();
    c.stage_w = 1366.;
    press(&mut c, "New Game");
    c.wizard.as_mut().unwrap().people_for_tests(tribe);
    c.stops.list_first = true;
    c.options.set_great(crate::client::options::GreatNews::Not);
    press(&mut c, "Begin with the AI partner");
    assert_eq!(
        c.together.as_ref().expect(&c.status).program.id,
        "standard-games"
    );
    Some(c)
}

/// The same game, from where the program sat down, played by it alone.
fn alone(c: &Client, text: &str, seed: u64, last: i16) -> Vec<Value> {
    let l = c.loaded.as_ref().unwrap();
    let events = l.resources.kind_events();
    let source = Some((&[][..], events));
    let rules = l.resources.rules.clone();
    let s = HumanSession::restore_with(rules, &l.identity, text, source).unwrap();
    let civ = s.glance().observation.civ;
    let voice = Voice::of_a_world(&l.resources, &l.city_styles, civ);
    let game = json!({"scenario": null, "civ": civ, "seed": seed});
    let link = Link::start_with(&python(), &programs::SOURCES, MODULE, &game).unwrap();
    own_game_from(s, voice, link, Adviser::of_the_seat(), last).0
}

fn orders(all: &[Value]) -> Vec<Value> {
    let orders = all.iter().filter(|o| o["action"].is_string());
    orders.cloned().collect()
}

/// Plays with a yes to everything, by the lists. Of each list how long it was made, and each reason with how often it came.
fn play(c: &mut Client, last: i16) -> (Vec<(i16, f64)>, BTreeMap<String, usize>) {
    let (mut times, mut reasons, mut silence) = (Vec::new(), BTreeMap::new(), Silence::new());
    let mut since = Instant::now();
    while c.view().unwrap().phase != Phase::GameOver && turn(c) < last {
        silence.heed(c);
        assert!(c.together.is_some(), "turn {}: {}", turn(c), c.status);
        c.shown_move = None;
        let own = c.view().unwrap().phase == Phase::Human;
        if c.modal.is_some() && c.view().unwrap().decision.is_none() {
            key(c, "Escape");
        } else if c.plan_open() {
            times.push((turn(c), since.elapsed().as_secs_f64()));
            for r in &c.plan().unwrap().rows {
                *reasons.entry(r.why.clone()).or_default() += 1;
            }
            key(c, "Enter");
            key(c, "Enter");
        } else if c.together.as_ref().unwrap().waiting.is_some() {
            let why = waiting(c).words.why.clone();
            *reasons.entry(why).or_default() += 1;
            yes(c);
            since = Instant::now();
        } else {
            send(c, Input::Tick);
            std::thread::sleep(Duration::from_micros(100));
        }
        if !own {
            since = Instant::now();
        }
    }
    (times, reasons)
}

fn same_as_alone(c: &Client, text: &str, seed: u64, last: i16) {
    let (mine, own) = (
        orders(&plain(&record(c))),
        orders(&alone(c, text, seed, last)),
    );
    let same = mine.iter().zip(&own).take_while(|(a, b)| a == b).count();
    assert!(own.len() > 20, "{}", own.len());
    let differ = (mine.get(same), own.get(same));
    assert_eq!(
        same,
        own.len(),
        "of {}: {:?} is not {:?}",
        mine.len(),
        differ.0,
        differ.1
    );
}

/// Its orders are those of its own game, for whichever people.
#[test]
fn it_plays_its_own_standard_game_beside_a_person() {
    for (seed, tribe) in [(3u64, 0), (4, 9)] {
        let scratch = tempfile::tempdir().unwrap();
        let Some(mut c) = begun(scratch.path(), seed, tribe) else {
            return;
        };
        let text = c.checkpoint().unwrap();
        let last = turn(&c) + 20;
        // The first plan says what is to be found and learnt, and why.
        while !until_the_plan(&mut c) {
            yes(&mut c);
        }
        let rows = &c.plan().unwrap().rows;
        let goal = rows.iter().find(|r| r.title.starts_with("Research goal: "));
        let goal = goal.unwrap_or_else(|| panic!("{rows:?}"));
        assert!(
            goal.title.len() > 18 && goal.why.contains("plan for research"),
            "{goal:?}"
        );
        assert!(
            rows.iter()
                .any(|r| r.why.contains("A town is to stand there")),
            "{rows:?}"
        );
        play(&mut c, last);
        same_as_alone(&c, &text, seed, last);
    }
}

/// What it asks about rates is no order and stands in no record, and the answer is what the order would have come to.
#[test]
fn rates_are_asked_without_an_order() {
    if home().is_none() {
        return;
    }
    // On this level, and without soldiers who keep order, some rates make riots.
    let (r, mut f, identity) = files();
    f.difficulty = Some(5);
    let mut game = seat::begin(&r, &f, 1, AiPolicy::OriginalUnits1, 26301, &identity).unwrap();
    let men: Vec<usize> = game.view().units.iter().map(|u| u.slot).collect();
    for unit in men {
        let _ = seat::order(&mut game, &json!({"action": "disband", "unit": unit}));
    }
    let (board, inputs) = (game.board(), game.inputs());
    let mut voice = Voice::new(&r, ROME, &f.bytes, 1).unwrap();
    let all: Vec<Value> = (0..=10)
        .flat_map(|t| (0..=10 - t).map(move |s| json!({"tax": t, "science": s})))
        .collect();
    let said = voice
        .rates(&game, &json!({"action": "would_rates", "rates": all}))
        .unwrap();
    let rows = said["rates"].as_array().unwrap();
    assert_eq!(rows.len(), all.len());
    let (mut taken, mut angry) = (0, 0);
    for (asked, row) in all.iter().zip(rows) {
        assert_eq!(
            (&row["tax"], &row["science"]),
            (&asked["tax"], &asked["science"])
        );
        let mut s = game.clone();
        let order = json!({"action": "rates", "tax": asked["tax"], "science": asked["science"]});
        if seat::order(&mut s, &order).is_err() {
            assert!(row["error"].is_string(), "{row}");
            continue;
        }
        taken += 1;
        let state = voice.state(&s, "state");
        let towns = state["cities"].as_array().unwrap();
        let sum = |key: &str| towns.iter().map(|t| t[key].as_i64().unwrap()).sum::<i64>();
        let riots: Vec<&Value> = (towns.iter().filter(|t| t["disorder"] == true))
            .map(|t| &t["index"])
            .collect();
        angry += riots.len();
        assert_eq!(json!(riots), row["disorder"], "{row}");
        let n = |key: &str| row[key].as_i64().unwrap();
        assert_eq!(n("taxes") + n("taxes_lost"), sum("tax"), "{row}");
        assert_eq!(
            (n("research"), n("upkeep")),
            (sum("science"), sum("upkeep")),
            "{row}"
        );
        assert_eq!(state["civ"]["luxury"], row["luxury"]);
    }
    eprintln!("{taken} rates, {angry} riots");
    assert!(taken > 20 && angry > 0, "{taken} {angry}");
    assert_eq!((game.board(), game.inputs()), (board, inputs));
    for wrong in [
        json!([]),
        json!([{"tax": 1}]),
        json!(vec![json!({"tax": 1, "science": 1}); 67]),
        json!(4),
    ] {
        assert!(voice.rates(&game, &json!({"rates": wrong})).is_err());
    }
}

/// The record of a game gives the same game again, in a new session and on the screen.
fn shown_again(c: &Client, scratch: &Path) {
    let text = record(c).to_string();
    let mut again = Recorded::parse(&text).unwrap();
    let mut s = again
        .begin_world(&c.loaded.as_ref().unwrap().resources)
        .unwrap();
    // It begins as the played one did, names of cities and all.
    assert_eq!(
        seat::world::World::of(&s),
        seat::world::World::of(session(c))
    );
    // And by the corrections that the record names, though this build has more.
    let mut older: Value = serde_json::from_str(&text).unwrap();
    let all = older["corrections"].as_u64().unwrap();
    let one = 1 << (63 - all.leading_zeros());
    older["corrections"] = json!(all & !one);
    let older = Recorded::parse(&older.to_string()).unwrap();
    let older = older
        .begin_world(&c.loaded.as_ref().unwrap().resources)
        .unwrap();
    assert_eq!(older.corrections_in_force() & one, 0);
    assert_ne!(s.corrections_in_force() & one, 0);
    while again.step(&mut s).unwrap() {}
    assert!(!again.unfinished());
    assert_eq!(s.board(), session(c).board());
    let file = scratch.join("shown.orders");
    std::fs::write(&file, &text).unwrap();
    let mut screen = Client::with_fallback(home().unwrap(), scratch.join("other"), None);
    let started = screen.start_replay(file.to_str().unwrap(), None, false);
    started.unwrap();
    assert!(screen.watching(), "{}", screen.status);
    for _ in 0..200_000 {
        if !screen.watch_running() {
            break;
        }
        screen.watch_hurry_for_tests();
        send(&mut screen, Input::Tick);
    }
    assert_eq!(
        session(&screen).board(),
        session(c).board(),
        "{}",
        screen.status
    );
    assert!(
        screen.status.contains("the board is the recorded one"),
        "{}",
        screen.status
    );
}

/// Every new game is recorded: with the program or the standard AI, of any kind and with any settings; and a saved one goes on
/// in its file.
#[test]
fn a_new_game_is_recorded_and_shown_again() {
    let scratch = tempfile::tempdir().unwrap();
    let Some(mut c) = begun(scratch.path(), 3, 9) else {
        return;
    };
    play(&mut c, 12);
    let r = record(&c);
    assert_eq!(r["scenario"], "new:original:normal:5");
    assert!(
        r["world"]["setup"]
            .as_str()
            .unwrap()
            .contains(" 100 80 47 3 3 5 2 "),
        "{r}"
    );
    shown_again(&c, scratch.path());
    // Saved, gone on with, and loaded: the record is that of the saved game, and all it knew is in it.
    c.write_the_record();
    c.entry = "one".into();
    c.save_game().unwrap();
    let before = record(&c);
    c.load_game("one").unwrap();
    let after = record(&c);
    assert_eq!(before["orders"], after["orders"]);
    assert_eq!(
        before["together"]["programs"],
        after["together"]["programs"]
    );
    let files = std::fs::read_dir(scratch.path().join("records")).unwrap();
    let names: Vec<_> = files
        .map(|f| f.unwrap().file_name().into_string().unwrap())
        .collect();
    assert_eq!(names.len(), 1, "{names:?}");
    assert!(
        names[0].starts_with("new-original-normal-5-civ"),
        "{names:?}"
    );

    // Other settings, and another kind of game.
    for (n, kind) in [(0, 0), (1, 1), (7, 2), (8, 0), (4, 3)] {
        let scratch = tempfile::tempdir().unwrap();
        let mut c = Client::with_fallback(home().unwrap(), scratch.path().join("saves"), None);
        (c.seed, c.stage_w) = ((40 + n).to_string(), 1366.);
        press(&mut c, "New Game");
        if kind > 0 {
            let cards = [
                "Extended Original Game",
                "Science Fiction Game",
                "Fantasy Game",
            ];
            press(&mut c, cards[kind - 1]);
        }
        c.wizard.as_mut().unwrap().otherwise_for_tests(n);
        press(&mut c, "Begin with the standard AI");
        let t = c
            .together
            .as_ref()
            .unwrap_or_else(|| panic!("{n}: {}", c.status));
        assert!(t.program.is_standard());
        let last = turn(&c) + 6;
        play(&mut c, last);
        assert_eq!(turn(&c), last);
        shown_again(&c, scratch.path());
    }
    // The start without a page, whose cities have no names of the installation's.
    let scratch = tempfile::tempdir().unwrap();
    let mut c = Client::with_fallback(home().unwrap(), scratch.path().join("saves"), None);
    c.seed = "77".into();
    c.action(Action::Start).unwrap();
    key(&mut c, "j");
    play(&mut c, 8);
    assert_eq!(record(&c)["world"]["city_names"], false);
    shown_again(&c, scratch.path());
}

/// How long its plans take late in a game, and its reasons: TOTENGINE_GAME=SEED,TRIBE,TURN cargo test --release -p totui --lib --
/// --ignored --nocapture a_long_standard_game
#[test]
#[ignore = "a measurement, many minutes"]
fn a_long_standard_game() {
    let game = std::env::var("TOTENGINE_GAME").unwrap();
    let game: Vec<u64> = game.split(',').map(|n| n.parse().unwrap()).collect();
    let (seed, tribe, end) = (game[0], game[1] as usize, game[2] as i16);
    let scratch = tempfile::tempdir().unwrap();
    let mut c = begun(scratch.path(), seed, tribe).unwrap();
    let text = c.checkpoint().unwrap();
    let mut all = BTreeMap::new();
    let begun = Instant::now();
    while c.view().unwrap().phase != Phase::GameOver && turn(&c) < end {
        let to = (turn(&c) / 25 + 1) * 25;
        let (times, reasons) = play(&mut c, to.min(end));
        for (r, n) in reasons {
            *all.entry(r).or_insert(0) += n;
        }
        let o = &c.view().unwrap().observation;
        let cities = o.cities.iter().filter(|k| k.owner == o.civ).count();
        let most = times.iter().map(|t| t.1).fold(0., f64::max);
        let mean = times.iter().map(|t| t.1).sum::<f64>() / times.len().max(1) as f64;
        eprintln!(
            "civ {} turn {} ({} s): {cities} cities, {} units; the plan {mean:.1} s, at most {most:.1} s, {} lists",
            o.civ, o.turn, begun.elapsed().as_secs(), o.units.iter().filter(|u| u.owner == o.civ).count(), times.len()
        );
    }
    eprintln!("{:?} {}", c.view().unwrap().ending, c.status);
    for (r, n) in &all {
        eprintln!("{n:6} {r}");
    }
    same_as_alone(&c, &text, seed, end);
    eprintln!("the same as alone");
}
