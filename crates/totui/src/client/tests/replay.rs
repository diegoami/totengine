//! A recorded game in the watching screen: its orders are played again, seen by an onlooker, to the recorded board.
use super::super::start::watch_of;
use super::super::watch::Follow;
use super::*;
use crate::resources::Resources;
use crate::seat::{self, Recorded};
use engine::lineup::LineUp;
use serde_json::{json, Value};

const FILE: &str = "FallRome/ROMFALL.scn";

/// An installation with the Fall of Rome in it, over after its third turn. `None` without the scenario.
pub(super) fn home(scratch: &Path) -> Option<PathBuf> {
    let real = PathBuf::from(std::env::var_os("CIVTOT_HOME")?);
    if !real.join(FILE).is_file() {
        eprintln!("skipping: no Fall of Rome");
        return None;
    }
    let home = scratch.join("home");
    for folder in ["Original", "FallRome"] {
        std::fs::create_dir_all(home.join(folder)).unwrap();
        for e in std::fs::read_dir(real.join(folder)).unwrap().flatten() {
            if e.path().is_file() {
                std::fs::copy(e.path(), home.join(folder).join(e.file_name())).unwrap();
            }
        }
    }
    let mut bytes = std::fs::read(home.join(FILE)).unwrap();
    // Maximum Turns, the protagonist and the four thresholds.
    let words = |limit: i16| -> Vec<u8> {
        let words = [limit, 1, 42, 37, 31, 26];
        words.iter().flat_map(|w| w.to_le_bytes()).collect()
    };
    let at: Vec<usize> = (0..bytes.len() - 12)
        .filter(|&i| bytes[i..i + 12] == words(111)[..])
        .collect();
    assert_eq!(at.len(), 1);
    bytes[at[0]..at[0] + 12].copy_from_slice(&words(3));
    std::fs::write(home.join(FILE), bytes).unwrap();
    Some(home)
}

fn begin(home: &Path, civ: u8, only: Option<u64>, against: LineUp) -> HumanSession {
    let (mut resources, mut files) = Resources::load_scenario(home, FILE).unwrap();
    resources.use_events_of(&mut files, civ);
    files.only = only;
    let identity = resources.scenario_identity();
    seat::begin(&resources, &files, civ, against, 5, &identity).unwrap()
}

/// Plays the seat for the whole scenario, some steps and the ends of turns, and writes it down as `seat.py` does.
pub(super) fn record(home: &Path, civ: u8) -> Value {
    record_by(home, civ, None, AiPolicy::BuiltIn1.into())
}

fn record_by(home: &Path, civ: u8, only: Option<u64>, against: LineUp) -> Value {
    let mut s = begin(home, civ, only, against);
    let mut orders = Vec::new();
    let mut moved = 0;
    while s.deadline().is_none() {
        while s.phase() == Phase::Opponents && s.deadline().is_none() {
            assert_ne!(s.advance(1), 0);
        }
        if s.deadline().is_some() {
            break;
        }
        if let Some(unit) = s.long_move_question() {
            let go_on = Command::LongMove { unit, go_on: true };
            seat::submit(&mut s, go_on).unwrap();
            continue;
        }
        if let Some(d) = s.view().decision {
            let a = json!({ "answer": seat::proposed(&d) });
            let c = seat::answer(&s, &d, &a).unwrap();
            seat::submit(&mut s, c).unwrap();
            // Before the order that brought it, as the tool writes it.
            orders.insert(orders.len().saturating_sub(1), a);
            continue;
        }
        let units = s.view().observation.units;
        let own = units.iter().filter(|u| u.owner == civ && u.moves_left > 0);
        let steps = own.flat_map(|u| {
            let (x, y) = (u.x, u.y);
            let to = [(x + 2, y), (x + 1, y + 1), (x.saturating_sub(2), y)].into_iter();
            to.map(|(x, y)| json!({"action": "move", "unit": u.index, "to": [x, y]}))
        });
        for step in steps.take(12).collect::<Vec<_>>() {
            if s.phase() == Phase::Human
                && s.view().decision.is_none()
                && seat::order(&mut s, &step).is_ok()
            {
                orders.push(step);
                moved += 1;
            }
        }
        if s.phase() == Phase::Human && s.view().decision.is_none() {
            let end = json!({"action": "end_turn"});
            seat::order(&mut s, &end).unwrap();
            orders.push(end);
        }
    }
    assert!(moved > 3, "{moved} steps");
    let board = format!("{:016x}", s.deadline().unwrap().board.checksum());
    let mark = s.sheet_mark().map(|m| format!("{m:016x}"));
    json!({
        "scenario": FILE, "civ": civ, "seed": 5, "policy": against.to_string(), "board": board, "orders": orders,
        "characters": mark,
    })
}

struct Shown {
    client: Client,
    /// How many rounds were told.
    rounds: u32,
    file: PathBuf,
}

fn show(scratch: &Path, home: &Path, game: &Value, more: &str) -> Result<Shown, String> {
    let file = scratch.join("game.orders");
    std::fs::write(&file, game.to_string()).unwrap();
    let mut client = seeded_client(home.display().to_string(), scratch.join("saves"));
    let line = format!("--replay={}{more}", file.display());
    let mut words = line.split('|').map(Into::into).collect();
    let watch = watch_of(&mut words)?.expect("a recorded game");
    client.watch_from_command(&watch)?;
    Ok(Shown {
        client,
        rounds: 0,
        file,
    })
}

impl Shown {
    /// Ticks to the end of the telling, without waiting for it.
    fn end_of_it(&mut self) -> Vec<String> {
        let c = &mut self.client;
        for _ in 0..8_000 {
            if c.watch_running() {
                c.watch_hurry_for_tests();
                let id = 1 + c.receipts.keys().max().copied().unwrap_or(0);
                c.input(c.revision, id, Input::Tick).unwrap();
            } else {
                self.rounds = c.watch_hurry_for_tests();
                return match &c.modal {
                    Some(Modal::Ending(screen)) => {
                        assert!(screen.keep.is_none(), "nothing comes after it");
                        screen.lines.iter().map(|l| l.1.clone()).collect()
                    }
                    Some(Modal::Notice { lines, .. }) => lines.clone(),
                    _ => vec![c.status.clone()],
                };
            }
        }
        panic!("it does not end: {}", c.status);
    }
}

#[test]
fn a_recorded_game_is_shown_to_its_board() {
    let scratch = tempfile::tempdir().unwrap();
    let Some(home) = home(scratch.path()) else {
        return;
    };
    let game = record(&home, 2);
    let mut shown = show(scratch.path(), &home, &game, "|--speed=4").unwrap();
    let c = &shown.client;
    assert!(shown.file.is_file() && c.watching());
    assert_eq!(c.watch_for_tests(), (Follow::Civ(2), 3, false));
    let status = "played to a plan, by recorded orders, against ToTEngine's own AI · seed 5";
    assert!(c.status.contains(status), "{}", c.status);
    // The whole map is there, and the legend tells the played side from the others.
    let texts = |c: &Client| -> Vec<String> {
        let texts = c.frame().draws.into_iter().filter_map(|d| match d {
            Draw::Text { text, .. } => Some(text),
            _ => None,
        });
        texts.collect()
    };
    let all = texts(c);
    assert!(
        all.iter().any(|t| t.starts_with("▲ played to a plan · ○")),
        "{all:?}"
    );
    assert_eq!(all.iter().filter(|t| t.trim() == "▲").count(), 1);
    let owners: std::collections::BTreeSet<u8> = {
        let v = c.view().unwrap();
        v.observation.units.iter().map(|u| u.owner).collect()
    };
    assert!(owners.len() >= 6, "{owners:?}");

    let lines = shown.end_of_it();
    // Round by round, not in one go.
    assert_eq!(shown.rounds, 3);
    let has = |words: &str| lines.iter().any(|l| l.contains(words));
    let c = &shown.client;
    let board = c
        .loaded
        .as_ref()
        .unwrap()
        .session
        .deadline()
        .unwrap()
        .board
        .clone();
    let rule = super::super::result::installed_rule(&c.home);
    let verdict = engine::victory::objective_score(&board, 2, rule)
        .unwrap()
        .verdict;
    let own = format!("Anglo-Saxons: {}, played to a plan", verdict.name());
    assert!(
        has(&own) && has("The board is the recorded one"),
        "{lines:?}"
    );
    assert!(!has("goes on") && lines.len() <= 21, "{lines:?}");
    assert_no_overlaps(c, "the result of a recorded game");
    // It stays, and after it nothing moves any more.
    let mut c = shown.client;
    let id = 1 + c.receipts.keys().max().copied().unwrap_or(0);
    c.input(
        c.revision,
        id,
        Input::Key {
            key: "Enter".into(),
        },
    )
    .unwrap();
    assert!(
        c.modal.is_none() && c.status.contains("the recorded one"),
        "{}",
        c.status
    );
    let revision = c.view().unwrap().revision;
    for _ in 0..20 {
        c.watch_hurry_for_tests();
        let id = 1 + c.receipts.keys().max().copied().unwrap_or(0);
        c.input(c.revision, id, Input::Tick).unwrap();
    }
    assert_eq!(c.view().unwrap().revision, revision);
    assert!(!c.watch_running());
}

/// A later build has more corrections than the one that recorded a game; one that names its own is played by them.
#[test]
fn a_recorded_game_is_played_by_its_own_corrections() {
    let scratch = tempfile::tempdir().unwrap();
    let Some(home) = home(scratch.path()) else {
        return;
    };
    // For civ 2 the first round begins otherwise by this one, `engine::first_round::PLAYER_BEGINS`.
    let all = begin(&home, 2, None, AiPolicy::BuiltIn1.into()).corrections_in_force();
    let last = 536870912;
    assert!(all & last != 0);
    let mut game = record_by(&home, 2, Some(all & !last), AiPolicy::BuiltIn1.into());
    let end = |game: &Value| {
        let mut shown = show(scratch.path(), &home, game, "|--speed=4").unwrap();
        shown.end_of_it().join("\n")
    };
    game["corrections"] = json!(all & !last);
    assert!(end(&game).contains("the recorded one, to the last unit"));
    // A number above 32 bits is read whole, and what this build does not know is left out.
    game["corrections"] = json!(all & !last | 1 << 40);
    assert!(end(&game).contains("the recorded one, to the last unit"));
    game["corrections"] = Value::Null;
    assert!(end(&game).contains("plays the recorded game otherwise"));
}

#[test]
fn a_game_that_goes_otherwise_says_so() {
    let scratch = tempfile::tempdir().unwrap();
    let Some(home) = home(scratch.path()) else {
        return;
    };
    let game = record(&home, 1);
    let answers = game["orders"].as_array().unwrap().iter();
    assert!(answers.filter(|o| o["answer"].is_i64()).count() > 0);
    let end = |change: &dyn Fn(&mut Value)| {
        let mut game = game.clone();
        change(&mut game);
        let mut shown = show(scratch.path(), &home, &game, "|--speed=4").unwrap();
        shown.end_of_it().join("\n")
    };
    let otherwise = "plays the recorded game otherwise";
    let other = end(&|g| g["board"] = json!("00000000000000ff"));
    assert!(other.contains(otherwise) && other.contains("This scenario is now complete"));
    assert!(other.contains("the file does not name it"), "{other}");
    let named = end(&|g| {
        g["board"] = json!("00000000000000ff");
        g["commit"] = json!("0123abcd");
    });
    assert!(
        named.contains("made with: git checkout 0123abcd"),
        "{named}"
    );
    let unnamed = end(&|g| g["board"] = Value::Null);
    assert!(unnamed.contains("does not say which board") && !unnamed.contains(otherwise));
    let refused = end(&|g| {
        let orders = g["orders"].as_array_mut().unwrap();
        orders.push(json!({"action": "end_turn"}));
        orders.insert(0, json!({"action": "sentry", "unit": 60_000}));
    });
    let why = "It stopped here: its order 1, sentry: 60000 is not there.";
    assert!(
        refused.contains(otherwise) && refused.contains(why),
        "{refused}"
    );
    let short = end(&|g| {
        let orders = g["orders"].as_array_mut().unwrap();
        orders.truncate(orders.len() - 1);
    });
    assert!(
        short.contains("its orders end before the scenario does"),
        "{short}"
    );
    let long = end(&|g| {
        let orders = g["orders"].as_array_mut().unwrap();
        orders.push(json!({"action": "end_turn"}));
    });
    assert!(long.contains("it was over before its last order"), "{long}");
    let mute = end(&|g| {
        let orders = g["orders"].as_array_mut().unwrap();
        orders.retain(|o| o["answer"].is_null());
    });
    assert!(
        mute.contains("asks something that nobody asked then"),
        "{mute}"
    );
}

#[test]
fn what_cannot_be_shown_is_refused_before_it_starts() {
    let scratch = tempfile::tempdir().unwrap();
    let Some(home) = home(scratch.path()) else {
        return;
    };
    let good = json!({"scenario": FILE, "civ": 1, "seed": 5, "policy": "builtin-1", "orders": []});
    let mut names = good.clone();
    names["scenario"] = json!("fallrome\\romfall.SCN");
    let film = show(
        scratch.path(),
        &home,
        &names,
        "|--film|--follow=huns|--speed=1",
    )
    .unwrap();
    assert!(film.client.filming());
    assert_eq!(film.client.watch_for_tests(), (Follow::Civ(7), 0, false));
    for (key, value, tells) in [
        (
            "scenario",
            json!("../../etc/passwd"),
            "there is no scenario",
        ),
        ("scenario", json!("Nowhere.scn"), "FallRome/ROMFALL.scn"),
        ("policy", json!("nobody"), "nobody"),
        ("civ", json!(0), "from 1 to 7"),
        ("civ", json!(300), "from 1 to 7"),
        ("seed", json!(-3), "seed is no whole number"),
        ("orders", json!("none"), "orders are missing"),
        (
            "orders",
            json!([{"action": "end_turn"}, 7]),
            "its order 2 is neither",
        ),
        ("board", json!("hello"), "its board is no checksum"),
        ("commit", json!("main; rm x"), "its commit is none"),
        ("commit", json!("12ab"), "its commit is none"),
        ("corrections", json!(-1), "its corrections are no number"),
        (
            "corrections",
            json!(9_007_199_254_740_992_u64),
            "its corrections are no number",
        ),
        ("corrections", json!(1.5), "its corrections are no number"),
    ] {
        let mut game = good.clone();
        game[key] = value;
        let Err(why) = show(scratch.path(), &home, &game, "") else {
            panic!("{key} is taken");
        };
        assert!(
            why.contains(tells) && why.starts_with("--replay="),
            "{key}: {why}"
        );
    }
    let why = show(scratch.path(), &home, &good, "|--follow=Greeks")
        .err()
        .unwrap();
    assert!(why.contains("Huns (7)"), "{why}");
    let mut c = seeded_client(home.display().to_string(), scratch.path().join("saves"));
    for file in [
        scratch.path().join("no.orders"),
        scratch.path().to_path_buf(),
    ] {
        assert!(c
            .start_replay(&file.display().to_string(), None, false)
            .is_err());
        assert!(c.loaded.is_none());
    }
}

/// Orders that no program would write are refused with a word, whatever the numbers in them.
#[test]
fn no_order_of_a_strange_file_stops_the_client() {
    let scratch = tempfile::tempdir().unwrap();
    let Some(home) = home(scratch.path()) else {
        return;
    };
    let actions = "move goto found_city road irrigation mine transform airbase fortress pollution pillage fortify \
        sentry disband unload home_city automate wake skip airlift paradrop help_wonder trade_route bribe mission \
        incite build buy sell work specialist rates research_goal revolution talk end_turn save load state x";
    let numbers = [
        0,
        1,
        2,
        5,
        7,
        8,
        63,
        99,
        127,
        128,
        255,
        256,
        65_535,
        i64::MAX,
        i64::MIN,
        -1,
        -40,
    ];
    let mut s = begin(&home, 1, None, AiPolicy::BuiltIn1.into());
    let mut taken = 0;
    for (i, action) in actions.split_whitespace().enumerate() {
        for (k, n) in numbers.into_iter().enumerate() {
            let m = numbers[(i + 3 * k) % numbers.len()];
            for id in [0, m] {
                let o = json!({"action": action, "unit": id, "city": id, "to_city": m, "to": [n, m], "sure": k % 2 == 0,
                    "unit_type": if k % 3 == 0 { json!(n) } else { Value::Null }, "improvement": n, "square": n, "index": n,
                    "science": n, "tax": m, "advance": n, "civ": n, "mission": n, "choice": n});
                let _ = Recorded::parse(&json!({"scenario": "x", "civ": 1, "seed": 1, "policy": "builtin-1", "orders": [o]}).to_string());
                if let Some(d) = s.view().decision {
                    for given in [n, m] {
                        let a = json!({"answer": given, "tax": n, "science": m, "text": "\u{0}x"});
                        if let Ok(c) = seat::answer(&s, &d, &a) {
                            let _ = seat::submit(&mut s, c);
                        }
                    }
                    if s.view().decision.is_some() {
                        let c = seat::answer(&s, &d, &json!({})).unwrap();
                        let _ = seat::submit(&mut s, c);
                    }
                }
                if s.phase() == Phase::Human {
                    taken += u32::from(seat::order(&mut s, &o).is_ok());
                }
                while s.phase() == Phase::Opponents && s.deadline().is_none() {
                    assert_ne!(s.advance(256), 0);
                }
                if s.deadline().is_some() {
                    s = begin(&home, 1, None, AiPolicy::BuiltIn1.into());
                }
            }
        }
    }
    assert!(taken > 5, "{taken}");
}

#[test]
fn the_words_that_do_not_go_with_a_recorded_game() {
    for (line, tells) in [
        ("--replay", "--replay needs a value"),
        ("--replay=a|--watch=b", "--watch does not go with --replay"),
        ("--seed=3|--replay=a", "--seed does not go with --replay"),
        (
            "--replay=a|--bots=builtin-1",
            "--bots does not go with --replay",
        ),
        ("--replay=a|--replay=b", "--replay is there twice"),
        ("--film", "goes with --watch=FILE"),
    ] {
        let mut words = line.split('|').map(Into::into).collect();
        let why = watch_of(&mut words).unwrap_err();
        assert!(why.contains(tells), "{line}: {why}");
    }
}

/// A game against a line-up is shown against the same one, its character by the same settings, to the same board.
#[test]
fn a_recorded_game_has_its_own_opponents() {
    let scratch = tempfile::tempdir().unwrap();
    let Some(home) = home(scratch.path()) else {
        return;
    };
    let line = "original-units-1,1=character-1,3=builtin-2,4=builtin-1";
    let mut game = record_by(&home, 5, None, LineUp::parse(line).unwrap());
    assert_eq!(game["policy"], line);
    let mut shown = show(scratch.path(), &home, &game, "").unwrap();
    let status = &shown.client.status;
    let who = "against ● the original's AI · ◊ a ToTEngine character · □ ToTEngine's new AI";
    assert!(status.contains(who), "{status}");
    let told = shown.end_of_it();
    let board = game["board"].as_str().unwrap();
    assert!(
        told.iter()
            .any(|l| l.contains("The board is the recorded one")),
        "{board}: {told:?}"
    );
    for (mark, tells) in [
        (Value::Null, "does not say which settings"),
        ("0123456789abcdef".into(), "whose settings are others now"),
    ] {
        game["characters"] = mark;
        let why = show(scratch.path(), &home, &game, "").err().unwrap();
        assert!(why.contains(tells), "{why}");
    }
}

/// A game played with the program, to the end of a scenario of three turns: the record is shown to where it stops in the
/// middle, and to the end when it is whole; and the person is told where it is.
#[test]
fn a_persons_game_is_recorded_and_shown_again() {
    let scratch = tempfile::tempdir().unwrap();
    let Some(home) = home(scratch.path()) else {
        return;
    };
    let mut c = seeded_client(home.display().to_string(), scratch.path().join("own/saves"));
    c.pick_scenario(FILE).unwrap();
    let Some(Modal::ScenarioStart(mut choice)) = c.modal.take() else {
        panic!("no start box");
    };
    choice.next_companion();
    c.start_scenario_with(&choice, Some(26207)).unwrap();
    let (mut middle, mut boxes, mut taken) = (None, Vec::new(), 0);
    let (mut path, mut whole) = (PathBuf::new(), Value::Null);
    for _ in 0..400_000 {
        // The last screen leads to the start screen.
        let over = (c.loaded.as_ref()).is_none_or(|l| l.session.deadline().is_some());
        if over && c.loaded.is_some() {
            (path, whole) = c.record_for_tests();
        }
        if let Some(modal) = &c.modal {
            if let Modal::Notice { title, lines } = modal {
                boxes.push((title.to_string(), lines.concat()));
            }
            if matches!(modal, Modal::Ending(_)) {
                // The last screen comes while the others still move, and leads to the start screen.
                c.advancing = true;
                key(&mut c, "Escape");
                assert!(c.loaded.is_none() && !c.advancing);
                assert!(matches!(c.modal, Some(Modal::Notice { .. })), "at once");
                continue;
            }
            key(&mut c, "Escape");
            continue;
        }
        if over {
            if boxes.iter().any(|b| b.0 == "The record of this game") {
                break;
            }
            key(&mut c, "Escape");
            continue;
        }
        if c.plan_open() {
            // One by one, for this game is written down in the middle of a turn.
            c.together_does(together::Do::OneByOne).unwrap();
            continue;
        }
        let v = c.view().unwrap();
        let second = v.observation.turn == 1 && v.phase == Phase::Human;
        if second && taken == 5 && middle.is_none() {
            middle = Some(c.record_for_tests().1);
        }
        if c.yes_for_tests() {
            taken += u32::from(second);
            continue;
        }
        c.shown_move = None;
        input(&mut c, Input::Tick);
    }
    let told = boxes.iter().find(|b| b.0 == "The record of this game");
    let told = &told.unwrap_or_else(|| panic!("{boxes:?}")).1;
    assert!(told.contains(path.to_str().unwrap()), "{told}");
    let written: Value = serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
    assert_eq!(written, whole);
    assert!(whole["board"].is_string() && whole["position"].is_null());

    let mut shown = show(scratch.path(), &home, &whole, "|--speed=4").unwrap();
    assert!(
        shown.client.status.contains("played by a person"),
        "{}",
        shown.client.status
    );
    let end = shown.end_of_it().join(" ");
    assert!(end.contains("to the last unit"), "{end}");

    // The first turn and a part of the second.
    let middle = middle.unwrap();
    assert!(middle["board"].is_null() && middle["unfinished"] == true);
    let end = |game: &Value| {
        let mut shown = show(scratch.path(), &home, game, "|--speed=4").unwrap();
        shown.end_of_it().join(" ") + &shown.client.status
    };
    let said = end(&middle);
    assert!(said.contains("The record stops here"), "{said}");
    let mut other = middle.clone();
    other["position"] = "0123456789abcdef".into();
    let said = end(&other);
    assert!(
        said.contains("plays the recorded game otherwise") || said.contains("git checkout"),
        "{said}"
    );
}
