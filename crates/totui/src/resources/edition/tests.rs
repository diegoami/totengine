use super::super::tests::{encoded, Fixture};
use super::*;
use crate::seat::Recorded;
use image::ImageFormat;
use std::fs;

fn put(f: &Fixture, path: &str, bytes: &[u8]) {
    let path = f.0.join(path);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, bytes).unwrap();
}

fn edition(f: &Fixture) -> Edition {
    Resources::load_scenario(&f.0, "Tale/one.scn")
        .unwrap()
        .0
        .edition()
}

fn tale() -> Fixture {
    let f = Fixture::new();
    put(&f, "Tale/one.scn", b"one");
    f
}

const EVENTS: &str =
    "@BEGINEVENTS\n@IF\nTURN\nturn=4\n@THEN\nTEXT\nHello \nENDTEXT\n@ENDIF\n@ENDEVENTS\n";

/// What is taken for the same reads the same.
#[test]
fn a_texts_line_ends_and_last_blanks_do_not_count() {
    let windows = |t: &str| t.replace('\n', "\r\n");
    for text in [EVENTS, "@COSMIC\n3 ; road\n\n@UNITS\nA, nil, 0\n"] {
        for same in [
            windows(text),
            format!("{text}\n\r\n "),
            windows(text) + "\r\n",
        ] {
            assert_eq!(of_text(same.as_bytes()), of_text(text.as_bytes()));
        }
        for other in [
            text.replace("\n", "\r"),
            text.replace('4', "5") + "x",
            text.replace("nil", " nil") + ".",
        ] {
            assert_ne!(
                of_text(other.as_bytes()),
                of_text(text.as_bytes()),
                "{other:?}"
            );
        }
    }
    // A return alone ends no line here, and is a letter as any other.
    assert_ne!(of_text(b"a\rb"), of_text(b"ab"));
    let read = |t: &str| tot_kit::parse_events_as_original(t).unwrap();
    assert_eq!(read(EVENTS), read(&windows(EVENTS)));
    let rules = include_str!("../../../../engine/tests/fixtures/campaign-rules.txt");
    let sections = |t: &str| tot_kit::emit_rules(&tot_kit::parse_rules(t));
    assert_eq!(sections(rules), sections(&windows(rules)));
}

/// Each part follows the file that the game reads, wherever that lies, and no other.
#[test]
fn the_parts_are_what_the_game_reads() {
    let f = tale();
    let parts = |e: &Edition| {
        e.words()
            .as_object()
            .unwrap()
            .keys()
            .cloned()
            .collect::<Vec<_>>()
    };
    let bare = edition(&f);
    assert_eq!(parts(&bare), ["rules", "scenario"]);
    let differs = |f: &Fixture| bare.differs(&edition(f));
    assert_eq!(differs(&f), None);

    // The installation's Rules, until the scenario has its own.
    put(&f, "Rules.txt", b"@COSMIC\n4\n");
    assert_eq!(differs(&f).as_deref(), Some("its rules differ"));
    put(&f, "Tale/Rules.txt", b"@COSMIC\r\n3\r\n");
    assert_eq!(differs(&f), None);
    put(&f, "Original/City.txt", b"@ROMANS\nRome\n@STOP\n");
    assert_eq!(differs(&f).as_deref(), Some("its city names differ"));
    fs::remove_file(f.0.join("Original/City.txt")).unwrap();
    put(&f, "Tale/Events.txt", EVENTS.as_bytes());
    assert_eq!(differs(&f).as_deref(), Some("its events differ"));
    assert_eq!(parts(&edition(&f)), ["events", "rules", "scenario"]);
    fs::remove_file(f.0.join("Tale/Events.txt")).unwrap();

    // Words and pictures that change no rule.
    for name in [
        "Labels.txt",
        "Describe.txt",
        "Game.txt",
        "Pedia.txt",
        "ReadMe.txt",
    ] {
        put(&f, &format!("Tale/{name}"), b"@LABELS\n1\nword\n");
    }
    put(&f, "Tale/Units.bmp", &encoded(ImageFormat::Bmp));
    assert_eq!(differs(&f), None);

    put(&f, "Tale/one.scn", b"two");
    assert_eq!(differs(&f).as_deref(), Some("its scenario file differs"));
    put(&f, "Tale/Rules.txt", b"@COSMIC\n9\n");
    put(&f, "Tale/Events.txt", EVENTS.as_bytes());
    let all = "its scenario file, rules and events differ";
    assert_eq!(differs(&f).as_deref(), Some(all));
}

/// Lua files that no events.lua begins are not run, and count for nothing. Of the texts beside them those count that a
/// script names.
#[test]
fn scripts_count_where_they_run() {
    let f = tale();
    let bare = edition(&f);
    put(&f, "Tale/lib/help.lua", b"return 1");
    assert_eq!(bare.differs(&edition(&f)), None);
    put(
        &f,
        "Tale/events.lua",
        b"local t = io.open('Lists/Names.txt')\nreturn t\n",
    );
    put(&f, "Tale/lists/names.txt", b"a\nb\n");
    put(&f, "Tale/Game.txt", b"@OTHER\nwords\n");
    let with = edition(&f);
    assert_eq!(bare.differs(&with).as_deref(), Some("its scripts differ"));
    put(&f, "Tale/Game.txt", b"@OTHER\nother words\n");
    put(
        &f,
        "Tale/events.lua",
        b"local t = io.open('Lists/Names.txt')\r\nreturn t\r\n",
    );
    assert_eq!(with.differs(&edition(&f)), None);
    for (name, text) in [("lib/help.lua", "return 2"), ("lists/names.txt", "a\nc\n")] {
        let path = f.0.join("Tale").join(name);
        let before = fs::read(&path).unwrap();
        fs::write(&path, text).unwrap();
        assert_eq!(
            with.differs(&edition(&f)).as_deref(),
            Some("its scripts differ"),
            "{name}"
        );
        fs::write(&path, before).unwrap();
    }
    // A game that leaves them out.
    let (mut r, mut files) = Resources::load_scenario(&f.0, "Tale/one.scn").unwrap();
    r.leave_scripts(&mut files);
    assert_eq!(bare.differs(&r.edition()), None);
}

#[test]
fn a_part_that_nobody_knows_is_not_held_against_anybody() {
    let f = tale();
    let mut e = edition(&f);
    e.0[0] = Mark::Unknown;
    assert_eq!(e.words()["scenario"], Value::Null);
    assert_eq!(Edition::parse(&e.words()), Ok(Some(e.clone())));
    put(&f, "Tale/one.scn", b"two");
    assert_eq!(e.differs(&edition(&f)), None);
    assert_eq!(edition(&f).differs(&e), None);
}

#[test]
fn what_is_read_is_what_was_written() {
    let f = tale();
    let e = edition(&f);
    assert_eq!(Edition::parse(&e.words()), Ok(Some(e.clone())));
    let mut more = e.words();
    more["of a later build"] = "x".into();
    assert_eq!(Edition::parse(&more), Ok(Some(e.clone())));
    assert_eq!(Edition::parse(&Value::Null), Ok(None));
    let record = |edition: Value| {
        let game = serde_json::json!({"scenario": "a.scn", "civ": 1, "seed": 2, "policy": "builtin-1", "orders": [], "edition": edition});
        Recorded::parse(&game.to_string()).map(|r| r.edition)
    };
    assert_eq!(record(e.words()), Ok(Some(e)));
    for wrong in [
        serde_json::json!("x"),
        serde_json::json!({"rules": 7}),
        serde_json::json!({"rules": "12"}),
        serde_json::json!({"events": "no hex digits at"}),
    ] {
        assert_eq!(
            record(wrong.clone()),
            Err("its edition is none".into()),
            "{wrong}"
        );
    }
}

/// The two levels, and they alone, do not count for what a scenario is; an older edition's file is the same one before its
/// conversion and after it.
#[test]
fn a_scenario_is_the_same_with_other_levels() {
    let file = engine::tests_support::synthetic_save_bytes();
    let mark = known_by(&file).unwrap();
    for at in LEVELS {
        let mut other = file.clone();
        other[at] ^= 3;
        assert_eq!(known_by(&other), Some(mark), "{at}");
        assert_ne!(fingerprint(&other), fingerprint(&file));
    }
    for at in [LEVELS.start - 1, LEVELS.end, file.len() - 1] {
        let mut other = file.clone();
        other[at] ^= 3;
        assert_ne!(known_by(&other), Some(mark), "{at}");
    }
    assert_eq!(known_by(b"short"), None);
}
