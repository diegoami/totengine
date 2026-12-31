//! A watched game from the command line.
use super::super::start::{watch_of, Watch};
use super::super::watch::Follow;
use super::*;
use std::ffi::OsString;

const FILE: &str = "FallRome/ROMFALL.scn";

fn words(line: &str) -> Vec<OsString> {
    line.split('|')
        .filter(|w| !w.is_empty())
        .map(OsString::from)
        .collect()
}

fn asked(line: &str) -> Result<Option<Watch>, String> {
    watch_of(&mut words(line))
}

fn client(saves: &Path) -> Option<Client> {
    let home = std::env::var("CIVTOT_HOME").ok()?;
    let there = Path::new(&home).join(FILE).is_file();
    there.then(|| seeded_client(home, saves.join("saves")))
}

fn start(c: &mut Client, line: &str) -> Result<(), String> {
    let watch = asked(line)?.expect("a scenario to watch");
    c.watch_from_command(&watch)
}

#[test]
fn other_words_are_left_alone() {
    let mut args = words("--no-open|--seed=3|--port=80|--watch=a b.scn|x");
    let watch = watch_of(&mut args).unwrap();
    assert!(watch.is_some());
    assert_eq!(args, words("--no-open|--port=80|x"));
    let mut args = words("--no-open|--port=80|--bogus=1");
    assert_eq!(watch_of(&mut args), Ok(None));
    assert_eq!(args, words("--no-open|--port=80|--bogus=1"));
    assert_eq!(asked(""), Ok(None));
}

#[test]
fn a_wrong_word_says_what_fits() {
    for (line, tells) in [
        ("--watch", "--watch needs a value"),
        ("--watch=", "--watch needs a value"),
        ("--seed=3", "goes with --watch=FILE"),
        ("--film", "goes with --watch=FILE"),
        ("--watch=x|--film=1", "--film takes no value"),
        ("--watch=x|--watch=y", "--watch is there twice"),
        ("--watch=x|--seed=-1", "a whole number from 0"),
        ("--watch=x|--seed=", "--seed needs a value"),
        ("--watch=x|--totpp=on", "off does not"),
        ("--totpp=off", "goes with --watch=FILE"),
        ("--difficulty=3", "goes with --watch=FILE"),
        ("--watch=x|--difficulty=6", "from 0, Chieftain, to 5"),
        ("--replay=x|--difficulty=3", "does not go with --replay"),
        ("--barbarians=3", "goes with --watch=FILE"),
        ("--watch=x|--barbarians=4", "from 0, villages only, to 3"),
        ("--replay=x|--barbarians=3", "does not go with --replay"),
        (
            "--replay=x|--totpp=off",
            "--totpp does not go with --replay",
        ),
        ("--watch=x|--speed=0", "1 is slow"),
        ("--watch=x|--speed=5", "4 fastest"),
        ("--watch=x|--bots=nobody", "original-units-1,3=builtin-1"),
        ("--watch=x|--bots=builtin-1,8=builtin-1", "1 to 7"),
        ("--as=2", "--as goes with --play=FILE"),
        ("--watch=x|--as=2", "--as goes with --play=FILE"),
        ("--play=x|--watch=x", "--watch does not go with --play"),
        ("--play=x|--turn=3", "--turn does not go with --play"),
        ("--play=x|--as=", "--as needs a value"),
        ("--replay=x|--play=x", "--play does not go with --replay"),
    ] {
        let why = asked(line).unwrap_err();
        assert!(why.contains(tells), "{line}: {why}");
    }
}

#[test]
fn a_folder_without_scenarios_says_so() {
    let scratch = tempfile::tempdir().unwrap();
    let home = scratch.path().join("home");
    std::fs::create_dir(&home).unwrap();
    for (home, tells) in [
        (String::new(), "set CIVTOT_HOME"),
        (home.display().to_string(), "There is no scenario in"),
    ] {
        let mut c = seeded_client(home, scratch.path().join("saves"));
        let why = start(&mut c, "--watch=x.scn").unwrap_err();
        assert!(why.contains(tells), "{why}");
        assert!(c.loaded.is_none());
    }
}

/// The command starts what the start box starts with the same choices.
#[test]
fn it_is_the_game_of_the_start_box() {
    let scratch = tempfile::tempdir().unwrap();
    let (Some(mut a), Some(mut b)) = (client(scratch.path()), client(scratch.path())) else {
        return;
    };
    // Any case and either slash, and the whole path as well.
    let bots = "original-units-1,3=builtin-1";
    let line = format!("--watch=fallrome\\romfall.SCN|--seed=16|--bots={bots}");
    start(&mut a, &line).unwrap();
    b.pick_scenario(FILE).unwrap();
    b.seed = "16".into();
    b.action(Action::Seats(super::super::seats::Choice::Civ(3)))
        .unwrap();
    b.action(Action::WatchScenario).unwrap();
    assert!(
        a.watching() && b.watching() && a.modal.is_none(),
        "{}",
        a.status
    );
    assert_eq!(a.status, b.status);
    let state = |c: &mut Client| {
        let session = &mut c.loaded.as_mut().unwrap().session;
        while session.view().observation.turn < 2 {
            assert_ne!(session.advance(500), 0);
        }
        let mut sum = 0;
        session.edit_world_for_tests(|w, _| sum = w.checksum());
        (session.lineup().unwrap().to_string(), sum)
    };
    let (one, two) = (state(&mut a), state(&mut b));
    assert_eq!(one.0, bots);
    assert_eq!(one, two);

    // What a command says is for its game alone.
    assert!(a.scenario_seats.is_empty() && !b.scenario_seats.is_empty());
    let whole = Path::new(&a.home).join(FILE).display().to_string();
    let other = tempfile::tempdir().unwrap();
    let mut c = client(other.path()).unwrap();
    start(&mut c, &format!("--watch={whole}|--seed=16")).unwrap();
    assert!(c.status.contains("the original's AI plays every civ") && c.status.contains("seed 16"));
}

#[test]
fn a_level_can_be_asked_for() {
    let scratch = tempfile::tempdir().unwrap();
    for level in 0..=5 {
        let Some(mut c) = client(scratch.path()) else {
            return;
        };
        let wild = level % 4;
        let both = format!("--difficulty={level}|--barbarians={wild}");
        let line = format!("--watch={FILE}|--seed=1|--bots=builtin-1|{both}");
        start(&mut c, &line).unwrap();
        let session = &c.loaded.as_ref().unwrap().session;
        let now = (session.difficulty(), session.barbarian_level());
        assert_eq!(now, (level, wild));
    }
}

#[test]
fn follow_speed_and_film_are_as_asked() {
    let scratch = tempfile::tempdir().unwrap();
    let Some(mut c) = client(scratch.path()) else {
        return;
    };
    let line = |rest: &str| format!("--watch={FILE}|--seed=1|--bots=builtin-1{rest}");
    start(&mut c, &line("")).unwrap();
    assert!(!c.filming());
    assert_eq!(c.watch_for_tests(), (Follow::Civ(1), 1, false));
    start(&mut c, &line("|--follow=huns|--speed=4|--film")).unwrap();
    assert!(c.filming() && c.status.starts_with("Watching "));
    assert_eq!(c.watch_for_tests(), (Follow::Civ(7), 3, false));
    start(&mut c, &line("|--follow=6|--speed=1")).unwrap();
    assert_eq!(c.watch_for_tests(), (Follow::Civ(6), 0, false));
    start(&mut c, &line("|--follow=Everybody")).unwrap();
    assert_eq!(c.watch_for_tests(), (Follow::Everybody, 1, false));

    // What is wrong is told, and nothing starts.
    let mut c = client(scratch.path()).unwrap();
    let why = start(&mut c, &line("|--follow=Greeks")).unwrap_err();
    assert!(
        why.contains("Huns (7)") && why.contains("everybody"),
        "{why}"
    );
    let why = start(&mut c, "--watch=ROMFALL_HUN.scn").unwrap_err();
    assert!(why.contains("\n  FallRome/SCN/ROMFALL_HUN.scn"), "{why}");
    assert!(!why.contains("Hannibal"), "{why}");
    let why = start(&mut c, "--watch=nothing.scn").unwrap_err();
    // Thirty scenarios at most, and then how many more there are: an installation can have hundreds.
    let shown = why
        .lines()
        .filter(|l| l.ends_with(".scn") || l.ends_with(".SCN"));
    let shown = shown.count();
    assert!((1..=30).contains(&shown), "{why}");
    assert!(shown == 30 || why.contains("Hannibal.scn"), "{why}");
    assert!(!why.to_lowercase().contains(".sav"), "{why}");
    assert!(c.loaded.is_none());
    // Where there is no console, the client shows it.
    c.show_start_error(&why);
    assert!(matches!(&c.modal, Some(Modal::Notice { lines, .. }) if lines.len() > 5));
}

/// A scenario without objectives says before the start that nobody can win, and again at its end. (One of the older
/// edition's, with its last turn brought forward; self-skips without both installations.)
#[test]
fn a_scenario_without_objectives_says_so() {
    let Some(home) = std::env::var_os("CIVMGE_HOME").map(PathBuf::from) else {
        return;
    };
    let scratch = tempfile::tempdir().unwrap();
    let Some(mut with) = client(scratch.path()) else {
        return;
    };
    let words = "No objectives: nobody can win.";
    let shown = |c: &Client| {
        let draws = c.frame().draws;
        draws
            .iter()
            .any(|d| matches!(d, Draw::Text { text, .. } if text == words))
    };
    with.pick_scenario(FILE).unwrap();
    assert!(!shown(&with));

    // The folder of an installation with the file in it.
    let root = scratch.path().join("home");
    let copy = |from: &Path, to: &Path| {
        std::fs::create_dir_all(to).unwrap();
        for e in std::fs::read_dir(from)
            .unwrap()
            .flatten()
            .filter(|e| e.path().is_file())
        {
            std::fs::copy(e.path(), to.join(e.file_name())).unwrap();
        }
    };
    copy(
        &Path::new(&with.home).join("Original"),
        &root.join("Original"),
    );
    copy(&home.join("SCENARIO/DISCOVER"), &root.join("Old"));
    let mut c = seeded_client(root.display().to_string(), scratch.path().join("saves"));
    c.pick_scenario("Old/DISCOVER.SCN").unwrap();
    assert!(shown(&c));
    assert_no_overlaps(&c, "a start box without objectives");
}

/// A person's game from the command line, with other computer players for single civs.
#[test]
fn a_person_plays_from_the_command_line() {
    let scratch = tempfile::tempdir().unwrap();
    let Some(mut c) = client(scratch.path()) else {
        return;
    };
    let line = format!(
        "--play={FILE}|--seed=16|--as=visigoths|--bots=original-units-1,1=character-1,3=builtin-2"
    );
    start(&mut c, &line).unwrap();
    assert!(!c.watching());
    let session = &c.loaded.as_ref().unwrap().session;
    let bots = "original-units-1,1=character-1,3=builtin-2";
    assert_eq!(session.seats().to_string(), bots);
    assert_eq!(session.scenario_origin().unwrap().seed, 16);
    let own = session.view().observation.civ;
    assert_eq!(session.player_of(own), None);
    for (more, tells) in [
        (
            "--as=nobody",
            "--as=nobody: no such civilization. These fit: ",
        ),
        (
            "--as=1|--bots=original-units-1,3=character-1",
            "no character for civilization 3",
        ),
    ] {
        let why = start(&mut c, &format!("--play={FILE}|{more}")).unwrap_err();
        assert!(why.contains(tells) && !why.contains("everybody"), "{why}");
    }
    // The person's own civ needs none.
    start(
        &mut c,
        &format!("--play={FILE}|--as=1|--bots=original-units-1,1=character-1"),
    )
    .unwrap();
    let session = &c.loaded.as_ref().unwrap().session;
    assert_eq!(session.seats(), AiPolicy::OriginalUnits1.into());
}
