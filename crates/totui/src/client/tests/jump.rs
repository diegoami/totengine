//! Moving through a watched game: to a turn, to what matters, to the end and back, and always the same game.
use super::super::start::watch_of;
use super::super::watch::Key;
use super::*;

fn start(c: &mut Client, line: &str) -> Result<(), String> {
    let mut words = line.split('|').map(Into::into).collect();
    c.watch_from_command(&watch_of(&mut words)?.expect("a game to watch"))
}

fn tick(c: &mut Client) {
    c.watch_hurry_for_tests();
    send(c, Input::Tick);
}

fn send(c: &mut Client, input: Input) {
    let id = 1 + c.receipts.keys().max().copied().unwrap_or(0);
    let _ = c.input(c.revision, id, input);
}

fn key(c: &mut Client, key: &str) {
    send(c, Input::Key { key: key.into() });
}

fn turn(c: &Client) -> i16 {
    c.view().unwrap().observation.turn
}

/// Ticks until it is where it was sent.
fn arrive(c: &mut Client) {
    for _ in 0..8_000 {
        if !c.travelling_for_tests() {
            return;
        }
        send(c, Input::Tick);
    }
    panic!("it does not arrive: {}", c.status);
}

fn board(c: &Client) -> u64 {
    let l = c.loaded.as_ref().unwrap();
    l.session.deadline().expect("it is over").board.checksum()
}

fn world(c: &mut Client) -> u64 {
    let mut sum = 0;
    let session = &mut c.loaded.as_mut().unwrap().session;
    session.edit_world_for_tests(|w, _| sum = w.checksum());
    sum
}

/// Types a turn into the box of the key G.
fn go(c: &mut Client, turn: &str) {
    key(c, "g");
    assert!(matches!(c.modal, Some(Modal::GoToTurn)), "{}", c.status);
    c.entry = turn.into();
    key(c, "Enter");
}

#[test]
fn every_way_through_a_game_is_the_same_game() {
    let scratch = tempfile::tempdir().unwrap();
    let Some(home) = replay::home(scratch.path()) else {
        return;
    };
    let orders = scratch.path().join("game.orders");
    std::fs::write(&orders, replay::record(&home, 2).to_string()).unwrap();
    let recorded = format!("--replay={}", orders.display());
    let mixed = "--watch=FallRome/ROMFALL.scn|--seed=5|--bots=original-units-1,3=builtin-1";
    let client = || seeded_client(home.display().to_string(), scratch.path().join("saves"));
    for line in [mixed, recorded.as_str()] {
        // Told in full.
        let mut told = client();
        start(&mut told, &format!("{line}|--speed=4")).unwrap();
        let mut at = BTreeMap::new();
        for _ in 0..60_000 {
            at.entry(turn(&told)).or_insert_with(|| world(&mut told));
            if matches!(told.modal, Some(Modal::Ending(_))) {
                break;
            }
            tick(&mut told);
        }
        let end = board(&told);
        // Whoever went away finds the result, told in full or gone to at once; the game waits behind it.
        let stays = |c: &mut Client| {
            let held = world(c);
            for _ in 0..40 {
                tick(c);
            }
            assert!(matches!(c.modal, Some(Modal::Ending(_))), "{}", c.status);
            assert_eq!(world(c), held, "{line}");
        };
        stays(&mut told);

        let mut c = client();
        start(&mut c, &format!("{line}|--turn=2|--speed=1")).unwrap();
        assert!(c.travelling_for_tests() && c.watching());
        arrive(&mut c);
        assert_eq!((turn(&c), world(&mut c)), (2, at[&2]), "{line}");
        assert!(
            c.modal.is_none() && c.status == "This is turn 2.",
            "{}",
            c.status
        );
        // Then it is told again, at the speed chosen.
        assert_eq!(c.watch_for_tests().1, 0);
        for _ in 0..4_000 {
            tick(&mut c);
            if turn(&c) > 2 {
                break;
            }
        }
        assert_eq!(world(&mut c), at[&3], "{line}");
        // Back: the same turn of the same game, from a pause as well.
        key(&mut c, " ");
        assert!(c.watch_for_tests().2, "{}", c.status);
        go(&mut c, "1");
        arrive(&mut c);
        assert_eq!((turn(&c), world(&mut c)), (1, at[&1]), "{line}");
        // And to the end, whose result is there at once.
        key(&mut c, "End");
        arrive(&mut c);
        assert_eq!((turn(&c), board(&c)), (3, end), "{line}");
        stays(&mut c);
        // The log has all that happened on the way, as if it had been told.
        assert!(told
            .notice_log
            .iter()
            .any(|(_, l)| l.contains(" take ") || l.contains(" found ")));
        assert_eq!(c.notice_log, told.notice_log, "{line}");
        // However fast a round is played, none of the scenario's texts is lost.
        let events = told
            .notice_log
            .iter()
            .filter(|(_, l)| l.starts_with("Event: "));
        let shown = told.loaded.as_ref().unwrap().session.event_serial();
        assert_eq!(events.count() as u64, shown, "{line}");
        // A turn beyond the last is the last; from the end one can go back and see the end again.
        key(&mut c, "Enter");
        go(&mut c, "0");
        arrive(&mut c);
        go(&mut c, "900");
        arrive(&mut c);
        assert_eq!((turn(&c), board(&c)), (3, end), "{line}");
        assert!(matches!(c.modal, Some(Modal::Ending(_))), "{}", c.status);
        key(&mut c, "Enter");
        key(&mut c, "End");
        assert!(c.status.starts_with("The scenario is over"), "{}", c.status);
    }
}

#[test]
fn on_the_way_it_can_be_stopped_and_says_where_it_is() {
    let scratch = tempfile::tempdir().unwrap();
    let Some(home) = std::env::var_os("CIVTOT_HOME").map(PathBuf::from) else {
        return;
    };
    if !home.join("FallRome/ROMFALL.scn").is_file() {
        return;
    }
    let mut c = seeded_client(home.display().to_string(), scratch.path().join("saves"));
    start(&mut c, "--watch=FallRome/ROMFALL.scn|--seed=16|--turn=100").unwrap();
    let texts = |c: &Client| -> Vec<String> {
        let draws = c.frame().draws.into_iter();
        let texts = draws.filter_map(|d| match d {
            Draw::Text { text, .. } => Some(text),
            _ => None,
        });
        texts.collect()
    };
    while turn(&c) < 3 {
        send(&mut c, Input::Tick);
    }
    let now = turn(&c);
    let words = format!("On to turn 100 · now at turn {now} · Space stops");
    assert!(texts(&c).contains(&words), "{:?}", texts(&c));
    assert_no_overlaps(&c, "on the way to a turn");
    key(&mut c, " ");
    assert!(
        !c.travelling_for_tests() && c.watch_for_tests().2,
        "it stands"
    );
    let stood = turn(&c);
    assert_eq!(c.status, format!("This is turn {stood}. Space plays on."));
    assert!(stood < 100);
    tick(&mut c);
    assert_eq!(turn(&c), stood);

    // What matters: something of the followed side's, or an event, and it is told even at the fastest speed.
    key(&mut c, "4");
    let log = c.notice_log.len();
    key(&mut c, "n");
    arrive(&mut c);
    assert!(c.status.contains("N goes on"), "{}", c.status);
    assert!(c.notice_log.len() > log && !c.watch_told_for_tests());

    // The box: what it says, what it refuses, and its two other ways.
    key(&mut c, "g");
    c.entry = "0".into();
    let said = texts(&c).join("\n");
    assert!(said.contains("the last is 111") && said.contains("played again from its start"));
    assert!(!said.contains("That takes"), "there at once: {said}");
    assert_no_overlaps(&c, "the box that asks for a turn");
    for wrong in ["", "x", "-3", "99999999"] {
        c.entry = wrong.into();
        key(&mut c, "Enter");
        assert!(matches!(c.modal, Some(Modal::GoToTurn)), "{wrong}");
        assert!(c.status.contains("whole number"), "{}", c.status);
    }
    c.entry = "105".into();
    let said = texts(&c).join("\n");
    assert!(said.contains("That takes about"), "{said}");
    key(&mut c, "Escape");
    assert!(c.modal.is_none() && c.watching());
    c.watch_action(Key::End).unwrap();
    assert!(c.travelling_for_tests());
    key(&mut c, "Escape");
    assert!(!c.travelling_for_tests() && c.watching());
}

#[test]
fn a_new_world_has_turns_but_no_end() {
    let scratch = tempfile::tempdir().unwrap();
    let Some(home) = std::env::var_os("CIVTOT_HOME").map(PathBuf::from) else {
        return;
    };
    let mut c = seeded_client(home.display().to_string(), scratch.path().join("saves"));
    (c.seed, c.size) = ("5".into(), 2);
    c.watch_generated().unwrap();
    key(&mut c, "End");
    assert!(
        c.status.starts_with("This game has no last turn"),
        "{}",
        c.status
    );
    let first = turn(&c);
    go(&mut c, &(first + 6).to_string());
    arrive(&mut c);
    let there = (turn(&c), world(&mut c));
    assert_eq!(there.0, first + 6);
    go(&mut c, &(first + 2).to_string());
    arrive(&mut c);
    assert_eq!(turn(&c), first + 2);
    go(&mut c, &(first + 6).to_string());
    arrive(&mut c);
    assert_eq!((turn(&c), world(&mut c)), there);
}

/// The page sends only the keys it lists, so each of a watched game has to stand there.
#[test]
fn the_browser_sends_every_key_of_a_watched_game() {
    let page = include_str!("../play.js");
    let (_, letters) = page.split_once("!editing && /^[").unwrap();
    let (letters, _) = letters.split_once("]$/").unwrap();
    for key in "vfhlmgnsxz1234".chars() {
        assert!(letters.contains(key), "{key}");
    }
    for key in ["End", "Escape", "Enter", " ", "+", "-", "="] {
        assert!(page.contains(&format!("\"{key}\"")), "{key}");
    }
}
