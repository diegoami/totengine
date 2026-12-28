//! What is heard (#322): each thing once, the weightiest first, nothing again after a refresh or a load, and nothing of it
//! in the game. The sounds here are small ones of our own.
use super::super::sound::{attack, tone, Cue, Fight, SoundCue};
use super::*;
use crate::sounds::{wav, Place, SoundFiles};
use engine::human::{Notice, Seen, Sight};

const FILES: &[&str] = &[
    "Movpiece", "Endoturn", "Bldcity", "Newonder", "Newgovt", "Sell", "Civdisor", "Cheers1",
    "Cheers2", "Cheers3", "Swordfgt", "Neg1", "Pos1", "Horn", "Barracks", "Biggun", "Largexpl",
    "Infantry", "Fanfare1", "Fanfare2", "Fanfare3", "Fanfare4", "Fanfare5", "Fanfare6", "Fanfare7",
    "Fanfare8", "Drumal", "Drumbl", "Drumcl", "Drumay", "Drumby", "Drumcy", "Divcrash",
];

fn fight(attacker: u8, defender: u8, won: Option<bool>) -> Cue {
    Cue::Fight(Fight {
        attacker,
        defender: Some(defender),
        won,
        in_city: false,
        end: false,
    })
}

/// Gives the running game an installation's folder of sounds.
fn sounds(f: &Fixture, c: &mut Client) {
    let root = f.0.join("heard");
    fs::create_dir_all(root.join("Sound")).unwrap();
    for name in FILES {
        let data = wav(22_050, 1, 8, &[200; 40]);
        fs::write(root.join(format!("Sound/{name}.WAV")), data).unwrap();
    }
    let root = root.canonicalize().unwrap();
    let mut files = SoundFiles::default();
    files.add(Place::Installation, &root, &root);
    c.loaded.as_mut().unwrap().resources.sounds = files;
    // What the start itself had to say is no matter here.
    c.listen();
    c.hearing = Default::default();
    c.listen();
}

/// The names of the cues since number `from`, and the last number.
fn since(c: &Client, from: u64) -> (Vec<String>, u64) {
    let cues = c.frame().sounds;
    let last = cues.last().map_or(from, |s| s.serial);
    let new = cues.into_iter().filter(|s| s.serial > from);
    (new.map(|s: SoundCue| s.name).collect(), last)
}

/// As if the last sounds had been a while ago.
fn later(c: &mut Client) {
    c.forget_the_noise_for_tests();
}

#[test]
fn an_order_is_heard_once_and_changes_nothing() {
    let f = Fixture::new();
    let mut c = f.client();
    start(&mut c);
    sounds(&f, &mut c);
    assert_eq!(since(&c, 0), (vec![], 0));
    let before = c.checkpoint().unwrap();
    // Looking on is silent.
    key(&mut c, "c");
    assert_eq!(since(&c, 0), (vec![], 0));
    founding(&mut c);
    let (heard, last) = since(&c, 0);
    assert!(heard.contains(&"bldcity.wav".to_string()), "{heard:?}");
    // The same frame again, as after a refresh or for a second page.
    assert_eq!(since(&c, last).0, Vec::<String>::new());
    let twice = serde_json::to_string(&c.frame()).unwrap();
    assert_eq!(serde_json::to_string(&c.frame()).unwrap(), twice);
    assert_ne!(c.checkpoint().unwrap(), before, "a city was founded");
    // A game that is played without sound is the same game.
    let with = c.checkpoint().unwrap();
    key(&mut c, "Shift+s");
    assert_eq!((c.frame().volume, c.frame().sounds.len()), (0, 0));
    assert_eq!(c.checkpoint().unwrap(), with);
    c.cue(Cue::Step(false));
    c.listen();
    assert_eq!(since(&c, 0).0, Vec::<String>::new(), "it is off");
    // Switched on again, what came in between is not made up for.
    later(&mut c);
    key(&mut c, "Shift+s");
    let (sample, last) = since(&c, last);
    assert_eq!(sample, ["test tone"]);
    later(&mut c);
    c.cue(Cue::Step(false));
    c.listen();
    assert!(since(&c, last).0.contains(&"movpiece.wav".to_string()));
}

#[test]
fn of_many_at_once_the_weightiest_are_heard_and_the_scenarios_own_always() {
    let f = Fixture::new();
    let mut c = f.client();
    start(&mut c);
    sounds(&f, &mut c);
    for cue in [
        Cue::Step(false),
        Cue::NobodyLeft,
        Cue::Founded,
        Cue::Sale,
        Cue::Disorder,
        Cue::CityFalls,
        Cue::Finished(46),
        Cue::CityFalls,
        Cue::Own("HORN.WAV".into()),
        Cue::Own("not there.wav".into()),
    ] {
        c.cue(cue);
    }
    c.listen();
    let (heard, last) = since(&c, 0);
    assert_eq!(
        heard,
        [
            "horn.wav",
            "barracks.wav",
            "newonder.wav",
            "civdisor.wav",
            "bldcity.wav"
        ]
    );
    // In the same second there is room for the scenario's own only.
    c.cue(Cue::Finished(46));
    c.cue(Cue::Own("sound/horn".into()));
    c.listen();
    let (heard, last) = since(&c, last);
    assert_eq!(heard, ["horn.wav"]);
    later(&mut c);
    c.cue(Cue::Step(false));
    c.listen();
    assert_eq!(since(&c, last).0, ["movpiece.wav"]);
    // An adapter that was busy finds the last few, no more.
    for _ in 0..40 {
        later(&mut c);
        c.cue(Cue::Step(false));
        c.listen();
    }
    assert_eq!(c.frame().sounds.len(), 24);
}

#[test]
fn a_fight_has_the_sound_the_rules_name_or_the_originals_choice() {
    let f = Fixture::new();
    let mut c = f.client();
    start(&mut c);
    sounds(&f, &mut c);
    let mut row = |kind: u8, domain: u8, sound: &str| {
        // Those in force count, not those the scenario began with.
        let session = &mut c.loaded.as_mut().unwrap().session;
        session.edit_rules_for_tests(|rules| {
            let units = rules.sections.get_mut("UNITS").unwrap();
            while units.rows.len() <= usize::from(kind) {
                units.rows.push(units.rows[0].clone());
            }
            units.rows[usize::from(kind)][2] = domain.to_string();
            let table = tot_kit::parse_rules(&format!("@SOUNDS\n{sound}\n"));
            let table = table.section("SOUNDS").unwrap().clone();
            rules.sections.insert("SOUNDS".into(), table);
        });
    };
    row(32, 2, "Horn ; Settlers\n<none>\ngone.wav, x");
    row(28, 1, "Horn ; Settlers\n<none>\ngone.wav, x");
    let mut last = 0;
    let mut heard = |c: &mut Client, cue: Cue| {
        later(c);
        c.cue(cue);
        c.listen();
        let cues = c.frame().sounds.into_iter().filter(|s| s.serial > last);
        let new: Vec<_> = cues.map(|s| (s.name, s.after)).collect();
        last += new.len() as u64;
        new
    };
    let named = |all: &[(&str, u32)]| -> Vec<(String, u32)> {
        all.iter().map(|(n, at)| (n.to_string(), *at)).collect()
    };
    assert_eq!(heard(&mut c, fight(0, 1, None)), named(&[("horn.wav", 0)]));
    assert_eq!(
        heard(&mut c, fight(1, 0, Some(true))),
        named(&[("swordfgt.wav", 0)])
    );
    // The author names a file that is not there: the original is silent then.
    assert_eq!(heard(&mut c, fight(2, 0, None)), []);
    // A ship has a gun, and what it sinks bursts; an aeroplane falls.
    let guns = [("biggun.wav", 300), ("biggun.wav", 750)];
    let ship = heard(&mut c, fight(32, 1, Some(true)));
    assert_eq!(ship, named(&[guns[0], guns[1], ("largexpl.wav", 1200)]));
    let shot_down = heard(&mut c, fight(1, 28, Some(true)));
    assert_eq!(
        shot_down,
        named(&[("swordfgt.wav", 0), ("divcrash.wav", 1200)])
    );
    let Cue::Fight(over) = fight(1, 28, Some(true)) else {
        unreachable!()
    };
    let end = Fight { end: true, ..over };
    assert_eq!(
        heard(&mut c, Cue::Fight(end)),
        named(&[("divcrash.wav", 0)])
    );
    let in_city = Fight {
        in_city: true,
        ..end
    };
    assert_eq!(heard(&mut c, Cue::Fight(in_city)), []);
    // The person's own attack.
    let lost = engine::player::OrderResult::Attacked { won: false };
    c.hear_order(Some(&lost), Some(over));
    c.listen();
    assert_eq!(c.frame().sounds.last().unwrap().name, "swordfgt.wav");
}

/// The attack sounds of all types of the installation's three families, as that piece of the original gave them when it was run
/// (`docs/evidence/sounds.json`).
#[test]
fn installed_attack_sounds_are_the_originals() {
    let Some(home) = std::env::var_os("CIVTOT_HOME").map(PathBuf::from) else {
        return;
    };
    let evidence = include_str!("../../../../../docs/evidence/sounds.json");
    let evidence: serde_json::Value = serde_json::from_str(evidence).unwrap();
    let mut compared = 0;
    for family in ["Original", "Scifi", "Fantasy"] {
        let bytes = fs::read(home.join(family).join("Rules.txt"))
            .or_else(|_| fs::read(home.join(family).join("RULES.TXT")))
            .unwrap();
        let mut rules = tot_kit::parse_rules(&tot_kit::latin1(&bytes));
        for table in ["with @SOUNDS", "without"] {
            let all = &evidence["attack"][family.to_lowercase()][table];
            for (kind, wanted) in all.as_object().unwrap() {
                for (target, air) in [("land", false), ("air", true)] {
                    let wanted = wanted.get(target).unwrap_or(wanted);
                    let plain = |name: Option<&str>| {
                        let name = name.map(str::to_lowercase);
                        name.map(|n| n.trim_end_matches(".wav").to_string())
                    };
                    let (begins, gun) = attack(&rules, kind.parse().unwrap(), air);
                    let ours = (plain(begins.as_deref()), plain(gun));
                    let theirs = (plain(wanted[0].as_str()), plain(wanted[1].as_str()));
                    assert_eq!(ours, theirs, "{family} {table}: {kind} against {target}");
                    compared += 1;
                }
            }
            rules.sections.remove("SOUNDS");
        }
    }
    assert_eq!(compared, 3 * 2 * 80 * 2);
}

/// The others' moves and the turn's news, each once.
#[test]
fn the_turns_news_is_heard() {
    let f = Fixture::new();
    let mut c = f.client();
    start(&mut c);
    sounds(&f, &mut c);
    let mut v = c.view().unwrap();
    let me = v.observation.civ;
    let seen = |sight| Seen {
        turn: 1,
        after: 0,
        sight,
    };
    v.sights = vec![
        seen(Sight::Battle {
            attacker: (me + 1, 2),
            defender: (me, 2),
            from: (0, 0),
            at: (1, 1),
            won: true,
            fell: 1,
        }),
        seen(Sight::City {
            name: "Rome".into(),
            at: (1, 1),
            from: Some(me),
            to: Some(me + 1),
        }),
    ];
    v.sight_serial = 2;
    v.dispatches = vec![engine::human::Dispatch::Wonder {
        civ: me + 1,
        wonder: 3,
        work: engine::human::Work::Built,
        city: None,
    }];
    v.dispatch_serial = 1;
    v.observation.turn += 1;
    v.phase = Phase::Human;
    v.notices = vec![
        // The original has no sound for an advance.
        Notice::Discovery(3),
        Notice::Production(0, engine::production::Built::Improvement(4)),
    ];
    c.hear_view(&v);
    let once = c.hearing.waiting_for_tests();
    c.hear_view(&v);
    assert_eq!(c.hearing.waiting_for_tests(), once, "each once");
    c.listen();
    let (heard, last) = since(&c, 0);
    assert_eq!(
        heard,
        [
            "barracks.wav",
            "newonder.wav",
            "swordfgt.wav",
            "cheers1.wav"
        ]
    );
    // The last unit has moved, and that is said once.
    (v.sights, v.sight_serial) = (Vec::new(), 0);
    (v.dispatches, v.dispatch_serial) = (Vec::new(), 0);
    v.notices.clear();
    for u in &mut v.observation.units {
        u.moves_left = 0;
    }
    later(&mut c);
    c.hear_view(&v);
    c.hear_view(&v);
    c.listen();
    assert_eq!(since(&c, last).0, ["endoturn.wav"]);
}

/// The event action PLAYWAVEFILE, from the scenario's file to the frame.
#[test]
fn a_scenarios_event_is_heard_and_not_again_after_a_load() {
    let f = Fixture::new();
    let mut c = f.client();
    start(&mut c);
    sounds(&f, &mut c);
    let rules = tot_kit::parse_rules(&format!(
        "{}\n{}",
        include_str!("../../../../engine/tests/fixtures/campaign-rules.txt"),
        include_str!("../../../../engine/tests/fixtures/builtin-settings.txt")
    ));
    let events =
        "@IF\nTURN\nturn=Every\n@THEN\nPLAYWAVEFILE\nHorn.wav\nTEXT\nHear!\nENDTEXT\n@ENDIF\n";
    let events = engine::events::EventEngine::new(tot_kit::parse_events(events).unwrap());
    c.loaded.as_mut().unwrap().session = HumanSession::scenario(
        "test.sav",
        &engine::tests_support::synthetic_save_bytes(),
        rules,
        Some(events),
        1,
        engine::campaign::AiPolicy::AiV1,
        9,
    )
    .unwrap();
    c.modal = None;
    research(&mut c);
    key(&mut c, "Ctrl+n");
    if matches!(c.modal, Some(Modal::Confirm { .. })) {
        key(&mut c, "Enter");
    }
    ready(&mut c);
    let made = c.loaded.as_ref().unwrap().session.scenario_sounds().0;
    assert!(made > 0);
    let heard = since(&c, 0).0;
    assert!(heard.contains(&"horn.wav".to_string()), "{heard:?}");
    // A saved game plays its past again within, and nothing of it is heard.
    c.hearing = Default::default();
    c.hearing.a_save_is_loaded();
    c.listen();
    assert_eq!(since(&c, 0).0, Vec::<String>::new());
    c.listen();
    assert_eq!(since(&c, 0).0, Vec::<String>::new());
}

#[test]
fn the_loudness_is_kept_for_the_next_time() {
    let f = Fixture::new();
    let mut c = f.client();
    start(&mut c);
    sounds(&f, &mut c);
    assert_eq!(c.frame().volume, 7);
    key(&mut c, "Ctrl+o");
    for _ in 0..5 {
        button(&mut c, "Louder");
    }
    assert_eq!(
        (c.frame().volume, c.status.as_str()),
        (10, "Volume 10 of 10.")
    );
    assert!(
        since(&c, 0).0.contains(&"test tone".to_string()),
        "a sample"
    );
    let last = c.frame().sounds.last().unwrap().serial;
    later(&mut c);
    button(&mut c, "Test sound");
    assert_eq!(since(&c, last).0, ["test tone"]);
    let tone = c.sound("test tone").unwrap();
    assert!((0.5..1.).contains(&tone.seconds()));
    assert!(tone.samples.iter().all(|s| s.abs() <= 16_384));
    button(&mut c, "Quieter");
    button(&mut c, "Sound effects");
    assert_eq!((c.frame().volume, c.status.as_str()), (0, "Sound off."));
    let d = f.client();
    assert!(!d.options.sound && d.options.volume == 9);
    // A file from before there was sound.
    let path = c.saves.parent().unwrap().join("game-options.json");
    let old =
        r#"{"format":"totengine-game-options 1","mouse_move":false,"enter_closes_city":true}"#;
    let format = fs::read_to_string(&path).unwrap();
    let format = format.split('"').nth(3).unwrap().to_string();
    fs::write(&path, old.replace("totengine-game-options 1", &format)).unwrap();
    let d = f.client();
    assert!(d.options.sound && d.options.volume == 7 && !d.options.mouse_move);
}

/// Without files, and for a name nobody has, there is silence and no error.
#[test]
fn without_an_installation_all_is_silent() {
    let f = Fixture::new();
    let mut c = f.client();
    assert_eq!(c.sound("movpiece.wav"), None);
    start(&mut c);
    c.loaded.as_mut().unwrap().resources.sounds = SoundFiles::default();
    founding(&mut c);
    assert!(c.frame().sounds.is_empty());
    sounds(&f, &mut c);
    for name in [
        "../Sound/movpiece.wav",
        "MOVPIECE.WAV",
        "movpiece",
        "gone.wav",
    ] {
        assert_eq!(c.sound(name), None, "{name}");
    }
    assert_eq!(c.sound("movpiece.wav").unwrap().samples.len(), 40);
}

/// From the installation's folders to a game: each family's own, and a scenario's before them.
#[test]
fn installed_sounds_come_with_the_game() {
    let Some(home) = std::env::var_os("CIVTOT_HOME").map(PathBuf::from) else {
        return;
    };
    use crate::resources::Resources;
    let original = Resources::load(&home, "Original").unwrap().sounds;
    for name in ["Movpiece", "Swordfgt", "Cheers3", "Fire---"] {
        let name = original.find(name).unwrap_or_else(|| panic!("{name}"));
        assert!(original.read(&name).is_some(), "{name}");
    }
    let hannibal = "Scenario/Hannibal/Hannibal.scn";
    if home.join(hannibal).is_file() {
        let (resources, _) = Resources::load_scenario(&home, hannibal).unwrap();
        let own = resources.sounds.read("cavalry.wav");
        assert!(own.is_some() && own != original.read("cavalry.wav"));
        assert!(resources.sounds.find("movpiece.wav").is_some());
    }
    // A game of the fantasy family has nothing from the ordinary game's folder.
    let midgard = "Midgard/Midgard.SCN";
    if home.join(midgard).is_file() {
        let (resources, _) = Resources::load_scenario(&home, midgard).unwrap();
        assert!(resources.sounds.find("shortking.wav").is_some());
        assert_eq!(resources.sounds.find("swordfgt.wav"), None);
    }
    let mut c = Client::new(
        home.display().to_string(),
        tempfile::tempdir().unwrap().path().into(),
    );
    button(&mut c, "Start game");
    let (menu, last) = since(&c, 0);
    assert_eq!(menu, ["menuend.wav"]);
    c.cue(Cue::Step(false));
    c.listen();
    assert_eq!(since(&c, last).0, ["movpiece.wav"]);
    assert!(c.sound("movpiece.wav").is_some());
}

/// An audience has the civ's fanfare, its drums until it ends, and an answer by its tone.
#[test]
fn an_audience_has_its_fanfare_and_drums() {
    let f = Fixture::new();
    let mut c = f.client();
    start(&mut c);
    sounds(&f, &mut c);
    let v = c.view().unwrap();
    let me = v.observation.civ;
    let asks = |c: &mut Client, id: u64, civ: u8, key: &'static str| {
        let mut v = v.clone();
        v.decision = Some(Decision::Emissary {
            id,
            civ,
            key,
            gold: 0,
            about: Default::default(),
        });
        later(c);
        c.hear_view(&v);
        c.choose_for_tests();
    };
    asks(&mut c, 7, me + 1, "ALLIANCE");
    let (heard, last) = since(&c, 0);
    let music = c.loaded.as_ref().unwrap().session.audience_music(me + 1);
    let fanfare = format!("fanfare{}.wav", music.0 + 1);
    let culture = ["c", "b", "a"].into_iter();
    let mut drums = culture.map(|l| format!("drum{l}l.wav"));
    let beat = c.frame().drums.unwrap();
    assert_eq!(heard[0], fanfare);
    assert!(
        heard[1].starts_with("drum") && heard[1].ends_with("y.wav"),
        "{heard:?}"
    );
    assert!(drums.any(|d| d == beat.name), "{beat:?}");
    // From the end of the fanfare: forty samples.
    assert_eq!(beat.after, 1);
    // The next question of the same civ: the drums go on, and no second fanfare.
    asks(&mut c, 8, me + 1, "A KEY NOBODY KNOWS");
    assert_eq!(since(&c, last).0, Vec::<String>::new());
    assert_eq!(c.frame().drums, Some(beat));
    // Another civ has its own.
    asks(&mut c, 9, me + 2, "A KEY NOBODY KNOWS");
    let other = since(&c, last).0;
    assert!(other.len() == 1 && other[0] != fanfare, "{other:?}");
    c.hear_view(&v);
    c.choose_for_tests();
    assert_eq!(c.frame().drums, None);
}

#[test]
fn the_great_bang_follows_its_wonder() {
    let f = Fixture::new();
    let mut c = f.client();
    start(&mut c);
    sounds(&f, &mut c);
    c.cue(Cue::Finished(63));
    c.listen();
    let cues = c.frame().sounds.into_iter();
    let cues: Vec<_> = cues.map(|s| (s.name, s.after)).collect();
    let both = [
        ("newonder.wav".to_string(), 0),
        ("largexpl.wav".to_string(), 1200),
    ];
    assert_eq!(cues, both);
}

#[test]
fn the_answers_have_the_originals_tones() {
    let evidence = include_str!("../../../../../docs/evidence/sounds.json");
    let evidence: serde_json::Value = serde_json::from_str(evidence).unwrap();
    let keys = evidence["tones"]["keys"].as_object().unwrap();
    assert_eq!(keys.len(), 92);
    for (key, wanted) in keys {
        assert_eq!(
            tone(key).map(String::from).as_deref(),
            wanted.as_str(),
            "{key}"
        );
    }
    assert_eq!(tone("AMBASSADORS OF NOBODY"), None);
}

/// Before a game the menu's sounds come from the folder that is entered; the loop ends with the game's begin.
#[test]
fn the_start_menu_is_heard_until_the_game_begins() {
    let f = Fixture::new();
    let mut c = f.client();
    c.home = String::new();
    key(&mut c, "Tab");
    assert_eq!(c.frame().drums, None, "no folder, no sound");
    let root = f.0.join("menu");
    fs::create_dir_all(root.join("Sound")).unwrap();
    for name in ["Menuloop", "MENUOK"] {
        let bytes = crate::sounds::wav(22_050, 1, 8, &[128; 64]);
        fs::write(root.join(format!("Sound/{name}.wav")), bytes).unwrap();
    }
    fs::create_dir_all(root.join("Mine")).unwrap();
    fs::write(root.join("Mine/a.scn"), b"none").unwrap();
    c.home = root.display().to_string();
    key(&mut c, "Tab");
    let drums = c.frame().drums.unwrap();
    assert_eq!(drums.name, "menuloop.wav");
    assert!(c.sound(&drums.name).is_some());
    // It goes on through the boxes, which confirm with a sound of their own.
    let (_, last) = since(&c, 0);
    c.action(Action::Scenarios).unwrap();
    key(&mut c, "Tab");
    assert_eq!(c.frame().drums, Some(drums));
    assert_eq!(since(&c, last).0, ["menuok.wav"]);
    // Another folder without sounds is silent at once.
    c.home = f.0.join("menu/Mine").display().to_string();
    key(&mut c, "Tab");
    assert_eq!(c.frame().drums, None);
    c.home = root.display().to_string();
    key(&mut c, "Tab");
    assert!(c.frame().drums.is_some());
    c.options.sound = false;
    assert_eq!(c.frame().drums, None);
}

#[test]
fn the_games_begin_ends_the_menus_loop() {
    let Ok(home) = std::env::var("CIVTOT_HOME") else {
        return;
    };
    let scratch = tempfile::tempdir().unwrap();
    let mut c = seeded_client(home, scratch.path().join("saves"));
    key(&mut c, "Tab");
    assert_eq!(c.frame().drums.unwrap().name, "menuloop.wav");
    start(&mut c);
    let frame = c.frame();
    assert_eq!(frame.drums, None);
    let names: Vec<_> = frame.sounds.iter().map(|s| s.name.as_str()).collect();
    assert_eq!(names, ["menuend.wav"]);
}
