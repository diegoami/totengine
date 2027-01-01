//! A recorded game names the edition of its scenario, and a record of another edition is not shown without a word.
//! The editions here are small ones of our own making.
use super::super::start::watch_of;
use super::*;
use serde_json::Value;
use std::collections::BTreeSet;

const FILE: &str = "Story/one.scn";
const EVENTS: &str =
    "@BEGINEVENTS\n@IF\nTURN\nturn=2\n@THEN\nTEXT\nFirst edition\nENDTEXT\n@ENDIF\n@ENDEVENTS\n";

/// An installation with a scenario in it that has Rules, events and a City.txt of its own.
fn story() -> Fixture {
    let f = Fixture::new();
    let folder = f.0.join("Story");
    fs::create_dir_all(&folder).unwrap();
    let mut save = engine::tests_support::synthetic_save_bytes();
    save[678] = 0;
    (save[680], save[681], save[687]) = (1, 1, 2);
    fs::write(f.0.join(FILE), save).unwrap();
    fs::copy(f.0.join("Rules.txt"), folder.join("Rules.txt")).unwrap();
    fs::write(folder.join("Events.txt"), EVENTS).unwrap();
    fs::write(
        folder.join("City.txt"),
        "@TESTERS\nAlpha\nBeta\n@STOP\n@EXTRA\nGamma\n@STOP\n",
    )
    .unwrap();
    f
}

/// Plays three turns by hand and answers the file of the record.
fn played(f: &Fixture) -> PathBuf {
    played_from(f, None)
}

/// The same from the start that is chosen.
fn played_from(f: &Fixture, start: Option<usize>) -> PathBuf {
    let mut c = f.client();
    c.pick_scenario(FILE).unwrap();
    let Some(Modal::ScenarioStart(mut choice)) = c.modal.take() else {
        panic!("no start box: {}", c.status);
    };
    assert!(start < Some(choice.starts));
    choice.start = start;
    c.start_scenario_with(&choice, Some(5)).unwrap();
    for _ in 0..3 {
        while c.modal.is_some() {
            key(&mut c, "Escape");
        }
        let before = c.view().unwrap().observation.turn;
        c.order(Command::EndTurn).unwrap();
        tick_until(&mut c, |c| c.view().unwrap().observation.turn > before);
    }
    c.write_the_record();
    let mut files = fs::read_dir(f.0.join("records")).unwrap();
    let path = files.next().expect("a record").unwrap().path();
    assert!(files.next().is_none());
    path
}

fn tick_until(c: &mut Client, done: impl Fn(&Client) -> bool) {
    for _ in 0..2_000 {
        if done(c) {
            return;
        }
        if c.modal.is_some() {
            key(c, "Escape");
        }
        input(c, Input::Tick);
    }
    panic!("it does not go on: {}", c.status);
}

fn show(f: &Fixture, file: &Path) -> Client {
    let mut c = f.client();
    let mut words = vec![format!("--replay={}", file.display()).into()];
    let watch = watch_of(&mut words).unwrap().expect("a recorded game");
    c.watch_from_command(&watch).unwrap();
    c
}

/// What is said at the end, the scenario's own words left out.
fn end(c: &mut Client) -> String {
    for _ in 0..4_000 {
        if !c.watch_running() {
            return match &c.modal {
                Some(Modal::Notice { lines, .. }) => lines.join(" "),
                _ => c.status.clone(),
            };
        }
        c.watch_hurry_for_tests();
        input(c, Input::Tick);
    }
    panic!("it does not end: {}", c.status);
}

fn asked(c: &Client) -> Option<String> {
    match &c.modal {
        Some(Modal::OtherEdition { question, .. }) => Some(question.text.join(" ")),
        _ => None,
    }
}

const SAME: &str = "the board is the recorded one";

#[test]
fn a_record_of_another_edition_says_so_before_it_is_shown() {
    let f = story();
    let file = played(&f);
    let text = fs::read_to_string(&file).unwrap();
    let record: Value = serde_json::from_str(&text).unwrap();
    // Marks and nothing else: no path of this computer, no word of a file.
    let edition = record["edition"].as_object().unwrap();
    let parts: Vec<&str> = edition.keys().map(String::as_str).collect();
    assert_eq!(parts, ["events", "names", "rules", "scenario"]);
    let marks = edition.values().map(|m| m.as_str().unwrap());
    assert!(marks
        .clone()
        .all(|m| m.len() == 16 && u64::from_str_radix(m, 16).is_ok()));
    assert!(!text.contains(f.0.to_str().unwrap()) && !text.contains("First edition"));

    let mut c = show(&f, &file);
    assert!(c.watching() && asked(&c).is_none(), "{}", c.status);
    assert!(end(&mut c).contains(SAME), "{}", c.status);

    let put = |name: &str, from: &str, to: &str| {
        let path = f.0.join(name);
        let before = fs::read_to_string(&path).unwrap();
        let after = before.replace(from, to);
        assert_ne!(before, after, "{name}");
        fs::write(&path, after).unwrap();
        before
    };
    // The same lines with other ends are the same edition.
    for name in ["Story/Events.txt", "Story/Rules.txt", "Story/City.txt"] {
        let before = put(name, "\n", "\r\n");
        let mut c = show(&f, &file);
        assert!(asked(&c).is_none(), "{name}");
        assert!(end(&mut c).contains(SAME), "{name}: {}", c.status);
        fs::write(f.0.join(name), before).unwrap();
    }
    // Another picture or label is none of the game's business.
    fs::write(f.0.join("Story/Labels.txt"), "@LABELS\n2\nbefore\nafter\n").unwrap();
    assert!(asked(&show(&f, &file)).is_none());

    for (name, from, to, differs) in [
        ("Story/Events.txt", "turn=2", "turn=1", "its events differ."),
        (
            "Story/Rules.txt",
            "Runners, nil, 0, 1.",
            "Runners, nil, 0, 2.",
            "its rules differ.",
        ),
        ("Story/City.txt", "Alpha", "Omega", "its city names differ."),
    ] {
        let before = put(name, from, to);
        let c = show(&f, &file);
        let said = asked(&c).unwrap_or_else(|| panic!("{name}: {}", c.status));
        let whole = format!(
            "This game was recorded with another edition of this scenario: {differs} It may go another way. Watch it all the same?"
        );
        assert_eq!(said, whole);
        assert!(c.loaded.is_none() && !c.watching());
        fs::write(f.0.join(name), before).unwrap();
    }

    // The scenario's file itself, and two parts at once: a unit stands elsewhere.
    let save = fs::read(f.0.join(FILE)).unwrap();
    let mut other = save.clone();
    other[684] = 2;
    fs::write(f.0.join(FILE), &other).unwrap();
    assert!(asked(&show(&f, &file))
        .unwrap()
        .contains(": its scenario file differs."));
    let before = put("Story/Events.txt", "turn=2", "turn=1");
    let two = ": its scenario file and events differ.";
    assert!(asked(&show(&f, &file)).unwrap().contains(two));
    fs::write(f.0.join("Story/Events.txt"), before).unwrap();
    fs::write(f.0.join(FILE), save).unwrap();
    assert!(asked(&show(&f, &file)).is_none());
}

/// The person chooses; and when it then goes another way, that is named as the likely cause.
#[test]
fn a_record_of_another_edition_is_shown_all_the_same() {
    let f = story();
    let file = played(&f);
    let rules = f.0.join("Story/Rules.txt");
    let other = fs::read_to_string(&rules).unwrap();
    let other = other.replace("Runners, nil, 0, 1.", "Runners, nil, 0, 2.");
    fs::write(&rules, other).unwrap();
    let mut c = show(&f, &file);
    assert!(asked(&c).is_some());
    let labels: Vec<String> = c.buttons().iter().map(|b| b.label.clone()).collect();
    assert!(
        labels.iter().any(|l| l == "Watch it [Enter]")
            && labels.iter().any(|l| l == "Not now [Esc]"),
        "{labels:?}"
    );
    key(&mut c, "Escape");
    assert!(c.modal.is_none() && !c.watching() && c.loaded.is_none());
    assert_eq!(c.status, "The recorded game is not shown.");

    let mut c = show(&f, &file);
    key(&mut c, "Enter");
    assert!(c.watching(), "{}", c.status);
    // A board that is another on purpose, so that the end has something to explain.
    let cause = "It was recorded with another edition of this scenario: its rules differ. That is the likely cause.";
    let mut record: Value = serde_json::from_str(&fs::read_to_string(&file).unwrap()).unwrap();
    record["position"] = "00000000000000ff".into();
    fs::write(&file, record.to_string()).unwrap();
    let mut c = show(&f, &file);
    key(&mut c, "Enter");
    let said = end(&mut c);
    assert!(said.contains(cause), "{said}");

    // An older record names none: nothing is asked, and only its failing says what may be the cause.
    record.as_object_mut().unwrap().remove("edition");
    fs::write(&file, record.to_string()).unwrap();
    let mut c = show(&f, &file);
    assert!(c.watching() && asked(&c).is_none());
    let said = end(&mut c);
    assert!(
        said.contains("does not name the edition of the scenario"),
        "{said}"
    );
}

/// A saved game goes on with the record it has: one that names an edition keeps it, and an older one still names none.
#[test]
fn a_record_keeps_what_it_says_of_its_edition() {
    let f = story();
    let file = played(&f);
    let read = || -> Value { serde_json::from_str(&fs::read_to_string(&file).unwrap()).unwrap() };
    let mut c = f.client();
    c.pick_scenario(FILE).unwrap();
    let Some(Modal::ScenarioStart(choice)) = c.modal.take() else {
        panic!("no start box");
    };
    c.start_scenario_with(&choice, Some(5)).unwrap();
    let game = c.keeper.as_ref().unwrap().game_for_tests();
    let session = &c.loaded.as_ref().unwrap().session;
    let again = |v: &Value| {
        let (record, ..) =
            crate::seat::record::Record::again(&v.to_string(), &game, session).unwrap();
        serde_json::from_str::<Value>(&record.text(session)).unwrap()["edition"].clone()
    };
    let mut old = read();
    assert!(old["edition"].is_object());
    assert_eq!(again(&old), old["edition"]);
    old["edition"]["rules"] = "0123456789abcdef".into();
    assert_eq!(again(&old), old["edition"]);
    old.as_object_mut().unwrap().remove("edition");
    assert_eq!(again(&old), Value::Null);
}

/// A scenario begins from its own file or from a further one beside it. A game that began from that is shown as well, and
/// where the folder has another name too: the file is known by its mark.
#[test]
fn a_game_from_a_further_start_is_shown_again() {
    let f = story();
    let mut other = fs::read(f.0.join(FILE)).unwrap();
    other[684] = 1; // another level: another file
    fs::write(f.0.join("Story/one2.ALT"), other).unwrap();
    let path = played_from(&f, Some(1));
    let text = fs::read_to_string(&path).unwrap();
    let record: Value = serde_json::from_str(&text).unwrap();
    assert_eq!(record["scenario"], "Story/one2.ALT");
    let shown = |f: &Fixture| {
        let c = show(f, &path);
        assert_eq!(asked(&c), None);
        let sources = &c.loaded.as_ref().unwrap().resources.sources;
        sources["scenario"].relative.clone()
    };
    assert_eq!(shown(&f), "Story/one2.ALT");
    // An older record, without its mark, as well: by its path.
    let mut nameless = record.clone();
    nameless.as_object_mut().unwrap().remove("edition");
    let bare = f.0.join("bare.orders");
    fs::write(&bare, nameless.to_string()).unwrap();
    assert!(show(&f, &bare).loaded.is_some());
    fs::rename(f.0.join("Story"), f.0.join("My story")).unwrap();
    assert_eq!(shown(&f), "My story/one2.ALT");
    // Of two files of one content it is the one of the same name.
    fs::copy(f.0.join("My story/one2.ALT"), f.0.join("My story/a.scn")).unwrap();
    assert_eq!(shown(&f), "My story/one2.ALT");
    // Without its mark, or with a file of another content, it is said that there is none.
    let refused = |file: &Path| {
        let mut words = vec![format!("--replay={}", file.display()).into()];
        let watch = watch_of(&mut words).unwrap().unwrap();
        f.client().watch_from_command(&watch).unwrap_err()
    };
    assert!(refused(&bare).contains("there is no scenario Story/one2.ALT"));
    for name in ["one2.ALT", "a.scn"] {
        fs::remove_file(f.0.join("My story").join(name)).unwrap();
    }
    assert!(refused(&path).contains("there is no scenario Story/one2.ALT"));
}

/// Whoever records a game and whoever shows it again come to the files on other ways: of each installed scenario the
/// record of a game that has just begun must be known as of the edition here.
#[test]
fn the_installed_scenarios_know_their_own_records() {
    let Some(home) = std::env::var_os("CIVTOT_HOME").map(PathBuf::from) else {
        return;
    };
    let scratch = tempfile::tempdir().unwrap();
    let client = || seeded_client(home.display().to_string(), scratch.path().join("saves"));
    let (mut games, mut scripts) = (0, 0);
    for path in crate::resources::list_scenarios(&home) {
        if !path.to_lowercase().ends_with(".scn") {
            continue;
        }
        let mut c = client();
        if c.pick_scenario(&path).is_err() {
            continue;
        }
        let Some(Modal::ScenarioStart(choice)) = c.modal.take() else {
            continue;
        };
        // The first and the last are enough to see the files of one side taken for another's.
        for seat in BTreeSet::from([0, choice.preflight.civs.len() - 1]) {
            let mut choice = choice.clone();
            choice.civ = seat;
            choice.settle();
            let mut c = client();
            if let Err(why) = c.start_scenario_with(&choice, Some(5 + seat as u64)) {
                eprintln!("{path}, {seat}: {why}");
                continue;
            }
            let text =
                (c.keeper.as_ref().unwrap()).text_for_tests(&c.loaded.as_ref().unwrap().session);
            let record: Value = serde_json::from_str(&text).unwrap();
            scripts += usize::from(record["edition"]["scripts"].is_string());
            let file = scratch.path().join("game.orders");
            fs::write(&file, text).unwrap();
            let mut shown = client();
            let mut words = vec![format!("--replay={}", file.display()).into()];
            let watch = watch_of(&mut words).unwrap().unwrap();
            shown
                .watch_from_command(&watch)
                .unwrap_or_else(|e| panic!("{path}, {seat}: {e}"));
            assert_eq!(asked(&shown), None, "{path}, {seat}");
            games += 1;
        }
    }
    eprintln!("{games} games, {scripts} with scripts");
    assert!(games > 0);
}

/// The tables of the rules go to a program in the first word, and again when the rules have changed and only then.
#[test]
fn changed_rules_are_told_to_a_program_once() {
    use crate::seat::voice::Voice;
    let f = story();
    let mut c = f.client();
    c.pick_scenario(FILE).unwrap();
    let Some(Modal::ScenarioStart(choice)) = c.modal.take() else {
        panic!("no start box: {}", c.status);
    };
    c.start_scenario_with(&choice, Some(5)).unwrap();
    let l = c.loaded.as_mut().unwrap();
    let bytes = l.scenario_snapshot.clone().unwrap();
    let mut voice = Voice::new(&l.resources, FILE, &bytes, 1).unwrap();
    let hello = voice.hello(&l.session);
    let none = serde_json::json!({});
    for _ in 0..2 {
        assert_eq!(voice.state(&l.session, "state")["rules"], none);
    }
    let cost = |tables: &Value| tables["unit_types"][0]["cost"].clone();
    l.session.edit_rules_for_tests(|rules| {
        let units = rules.sections.get_mut("UNITS").unwrap();
        units.rows[0][9] = "9".into();
    });
    let changed = voice.state(&l.session, "state")["rules"].clone();
    assert_ne!(cost(&changed), cost(&hello));
    assert_eq!(cost(&changed), 9);
    assert_eq!(changed.as_object().unwrap().len(), 1, "{changed}");
    assert_eq!(voice.state(&l.session, "state")["rules"], none);
}
