//! A scenario's versions in a subfolder: the Fall of Rome has a file for each civ in `SCN`, Hannibal
//! one in `Part1`. They are opened with the Rules, events and pictures of the folder above.
use super::*;

fn installed(path: &str) -> Option<String> {
    let home = std::env::var("CIVTOT_HOME").ok()?;
    Path::new(&home).join(path).is_file().then_some(home)
}

fn choice(c: &Client) -> &scenario::ScenarioChoice {
    match &c.modal {
        Some(Modal::ScenarioStart(choice)) => choice,
        _ => panic!("no preflight: {}", c.status),
    }
}

#[test]
fn each_civ_has_its_own_fall_of_rome() {
    let Some(home) = installed("FallRome/SCN/ROMFALL_HUN.scn") else {
        return;
    };
    let scratch = tempfile::tempdir().unwrap();
    for (civ, (short, name)) in [
        ("WRE", "West Romans"),
        ("SAX", "Anglo-Saxons"),
        ("FRA", "Francs"),
        ("VAN", "Vandals"),
        ("VIS", "Visigoths"),
        ("ERE", "Byzantines"),
        ("HUN", "Huns"),
    ]
    .into_iter()
    .enumerate()
    {
        let mut c = seeded_client(home.clone(), scratch.path().join("saves"));
        c.pick_scenario(&format!("FallRome/SCN/ROMFALL_{short}.scn"))
            .unwrap();
        assert!(choice(&c).preflight.gaps[0].contains("from FallRome, the folder above"));
        // Its civ is the one chosen beforehand.
        let start = choice(&c);
        assert_eq!(start.preflight.civs[start.civ].name, name);
        assert!(start.offers_original());
        c.action(Action::WatchScenario).unwrap();
        assert!(c.watching(), "{}", c.status);
        let loaded = c.loaded.as_ref().unwrap();
        let from = |key: &str| loaded.resources.sources[key].relative.to_lowercase();
        assert_eq!(from("rules"), "fallrome/rules.txt");
        assert_eq!(from("events"), "fallrome/events.txt");
        assert_eq!(from("units"), "fallrome/units.bmp");
        // The verdict is that civ's.
        let rule = engine::victory::ObjectiveCountRule::TotppMajorObjectives;
        let score = loaded.session.watched_objectives(rule).unwrap();
        let table = loaded.session.watched_table(rule);
        assert_eq!(table[civ], (civ as u8 + 1, table[civ].1, Some(score.own)));
        assert_eq!(c.view().unwrap().observation.civ, civ as u8 + 1);
    }
}

/// Such a file is played and saved as any other, and what was saved when it still played by the
/// ordinary Rules goes on by them.
#[test]
fn a_version_is_saved_and_loaded_and_older_saves_keep_their_rules() {
    let path = "Scenario/Hannibal/Part1/Hannibal.scn";
    let Some(home) = installed(path) else {
        return;
    };
    let scratch = tempfile::tempdir().unwrap();
    let client = || seeded_client(home.clone(), scratch.path().join("saves"));
    let mut c = client();
    c.pick_scenario(path).unwrap();
    let said = "Scenario/Hannibal, the folder above";
    assert!(choice(&c).preflight.gaps[0].contains(said));
    button(&mut c, "Play alone");
    let restore = |text: &str| {
        let mut again = client();
        let origin = HumanSession::checkpoint_scenario(text).unwrap();
        again.restore_scenario(&origin, text).map(|_| again)
    };
    let rules = |c: &Client| c.loaded.as_ref().unwrap().resources.sources["rules"].clone();
    let text = c.checkpoint().unwrap();
    let again = restore(&text).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(again.view(), c.view());
    assert!(rules(&again).relative.contains("Hannibal/"));

    let (resources, files) =
        Resources::load_scenario_inputs(Path::new(&home), path, None, false).unwrap();
    let old = HumanSession::scenario_initialized_current(
        engine::human::ScenarioInput {
            path: &files.path,
            snapshot: &files.bytes,
            rules: resources.rules.clone(),
            events: None,
        },
        6,
        AiPolicy::BuiltIn1,
        3,
        &resources.scenario_identity(),
    )
    .unwrap();
    let again =
        restore(&old.checkpoint(&resources.scenario_identity())).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(again.view().unwrap(), old.view());
    assert_eq!(rules(&again).relative, "Rules.txt");
}

/// Midgard has the units, cities and people of the fantasy game. What was saved with the ordinary game's pictures loads,
/// is saved again as it was, and shows the fantasy ones all the same.
#[test]
fn midgard_looks_like_the_fantasy_game_and_older_saves_load() {
    let path = "Midgard/Midgard.SCN";
    let Some(home) = installed(path) else {
        return;
    };
    let scratch = tempfile::tempdir().unwrap();
    let client = || seeded_client(home.clone(), scratch.path().join("saves"));
    let restore = |text: &str| {
        let mut again = client();
        let origin = HumanSession::checkpoint_scenario(text).unwrap();
        again.restore_scenario(&origin, text).map(|_| again)
    };
    let from = |c: &Client, key: &str| {
        let l = c.loaded.as_ref().unwrap();
        l.resources.sources[key].relative.to_lowercase()
    };
    let fantastic = |c: &Client| {
        for key in ["units", "cities", "people", "terrain2"] {
            assert!(from(c, key).starts_with("fantasy/"), "{}", from(c, key));
        }
        assert_eq!(from(c, "terrain1"), "midgard/terrain1.bmp");
    };
    let mut c = client();
    c.pick_scenario(path).unwrap();
    button(&mut c, "Play alone");
    fantastic(&c);
    let text = c.checkpoint().unwrap();
    let again = restore(&text).unwrap_or_else(|e| panic!("{e}"));
    fantastic(&again);
    assert_eq!(again.checkpoint().unwrap(), text);

    let (resources, files) =
        Resources::load_scenario_inputs(Path::new(&home), path, None, true).unwrap();
    let identity = resources.scenario_identity();
    assert!(identity.to_lowercase().contains("units original/"));
    let old = crate::seat::begin(&resources, &files, 1, AiPolicy::BuiltIn1, 3, &identity).unwrap();
    let old = old.checkpoint(&identity);
    let again = restore(&old).unwrap_or_else(|e| panic!("{e}"));
    fantastic(&again);
    assert_eq!(again.checkpoint().unwrap(), old);
}

/// A game of a scenario with Lua scripts saves and loads with them; one that was saved before scripts were run has them
/// neither in its inputs nor in its identity, and goes on without.
#[test]
fn scripts_run_in_new_games_and_not_in_older_ones() {
    let path = "Scenario/china/Warring States.scn";
    let Some(home) = installed(path) else {
        return;
    };
    let scratch = tempfile::tempdir().unwrap();
    let client = || seeded_client(home.clone(), scratch.path().join("saves"));
    let restore = |text: &str| {
        let mut again = client();
        let origin = HumanSession::checkpoint_scenario(text).unwrap();
        again.restore_scenario(&origin, text).map(|_| again)
    };
    let mut c = client();
    c.pick_scenario(path).unwrap();
    button(&mut c, "Play alone");
    let text = c.checkpoint().unwrap();
    assert!(engine::scripts::asked_for(&text) && text.contains("\nscripts "));
    assert!(c
        .view()
        .unwrap()
        .event_texts
        .iter()
        .any(|t| t.contains("WARRING STATES")));
    let again = restore(&text).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(again.checkpoint().unwrap(), text);

    let (mut resources, mut files) =
        Resources::load_scenario_inputs(Path::new(&home), path, None, true).unwrap();
    let with = resources.scenario_identity();
    resources.leave_scripts(&mut files);
    let identity = resources.scenario_identity();
    assert!(with.starts_with(&identity) && with[identity.len()..].starts_with("scripts "));
    let old = HumanSession::scenario_initialized_current(
        engine::human::ScenarioInput {
            path: &files.path,
            snapshot: &files.bytes,
            rules: resources.rules.clone(),
            events: files.event_engine(),
        },
        1,
        AiPolicy::BuiltIn1,
        3,
        &identity,
    )
    .unwrap();
    let text = old.checkpoint(&identity);
    let again = restore(&text).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(again.checkpoint().unwrap(), text);
}

/// The files an author made for a start, a side or a level are the ones the game has, a saved game finds them again, and
/// one that began before they were taken goes on with those of its folder.
#[test]
fn the_sets_an_author_made_are_taken_and_found_again() {
    let scratch = tempfile::tempdir().unwrap();
    // Path, civ (0: whom the box has chosen), level, the events and the Rules.
    let league = "Scenario/League";
    let hannibal = "Scenario/Hannibal";
    for (path, civ, level, events, rules) in [
        (
            format!("{hannibal}/Hannibal.scn"),
            6,
            0,
            "events.txt",
            "rules.txt",
        ),
        (
            format!("{hannibal}/Hannibal.scn"),
            6,
            1,
            "part1/events1_advanced.txt",
            "part1/rules_advanced.txt",
        ),
        (
            format!("{hannibal}/Part1/Hannibal.scn"),
            6,
            1,
            "../part1/events1_advanced.txt",
            "../part1/rules_advanced.txt",
        ),
        (
            format!("{league}/Ancient_Steel/ANCIENT STEEL.SCN"),
            7,
            2,
            "sound/eventsromans3.txt",
            "rules.txt",
        ),
        (
            format!("{league}/Total_War_1941_1945_TotalWar/Events/TotalWar_BR.scn"),
            2,
            0,
            "../events/events_br.txt",
            "../events/rules_br.txt",
        ),
        (
            format!("{league}/The_Eurasian_Wars/EW.scn"),
            7,
            0,
            "events/events_soviet.txt",
            "rules_soviet.txt",
        ),
        (
            format!("{league}/The_Eurasian_Wars/EW.scn"),
            4,
            0,
            "events.txt",
            "rules.txt",
        ),
        (
            format!("{league}/Battle_of_Iwo_Jima_1945/Events2/BOIJ45_T2.scn"),
            0,
            0,
            "../events2/events_2.txt",
            "../rules.txt",
        ),
    ] {
        let Some(home) = installed(&path) else {
            continue;
        };
        let client = || seeded_client(home.clone(), scratch.path().join("saves"));
        let restore = |text: &str| {
            let mut again = client();
            let origin = HumanSession::checkpoint_scenario(text).unwrap();
            again.restore_scenario(&origin, text).map(|_| again)
        };
        let folder = path.rsplit_once('/').unwrap().0.to_lowercase();
        let above = folder.rsplit_once('/').unwrap().0.to_string();
        let expected = |file: &str| match file.strip_prefix("../") {
            Some(file) => format!("{above}/{file}"),
            None => format!("{folder}/{file}"),
        };
        let has = |c: &Client, key: &str| {
            let sources = &c.loaded.as_ref().unwrap().resources.sources;
            sources[key].relative.to_lowercase()
        };
        let mut c = client();
        c.pick_scenario(&path).unwrap();
        for _ in 0..level {
            button(&mut c, "Its author's level: ");
        }
        assert_no_overlaps(&c, &path);
        let civs: Vec<u8> = (choice(&c).preflight.civs.iter()).map(|s| s.civ).collect();
        let seat = civs.iter().position(|&c| c == civ);
        let seat = seat.unwrap_or(choice(&c).civ);
        assert!(civ == 0 || civs[seat] == civ, "{path}");
        c.action(Action::ScenarioCiv(seat)).unwrap();
        button(&mut c, "Play alone");
        let text = c
            .checkpoint()
            .unwrap_or_else(|| panic!("{path}: {}", c.status));
        let again = restore(&text).unwrap_or_else(|e| panic!("{path}: {e}"));
        assert_eq!(again.view(), c.view(), "{path}");
        for c in [&c, &again] {
            assert_eq!(has(c, "events"), expected(events), "{path}");
            assert_eq!(has(c, "rules"), expected(rules), "{path}");
            let resources = &c.loaded.as_ref().unwrap().resources;
            let file = Path::new(&home).join(&resources.sources["rules"].relative);
            let own = tot_kit::parse_rules(&tot_kit::latin1(&std::fs::read(file).unwrap()));
            let emitted = tot_kit::emit_rules(&own);
            assert!(emitted == tot_kit::emit_rules(&resources.rules), "{path}");
        }
        assert_eq!(again.checkpoint().unwrap(), text, "{path}");

        // Begun before: whatever stands in the folder.
        let (resources, files) = Resources::load_scenario(Path::new(&home), &path).unwrap();
        let identity = resources.scenario_identity();
        let policy = AiPolicy::BuiltIn1;
        let old = crate::seat::begin(&resources, &files, civs[seat], policy, 3, &identity).unwrap();
        let old = old.checkpoint(&identity);
        let again = restore(&old).unwrap_or_else(|e| panic!("{path}: {e}"));
        assert_eq!(has(&again, "rules"), {
            let lent = files.lent_by.is_some();
            expected(if lent { "../rules.txt" } else { "rules.txt" })
        });
    }
}

/// A new game has the events as the original reads them, and one that began without them is replayed with the older
/// reading.
#[test]
fn installed_events_are_read_as_the_original_does() {
    let scratch = tempfile::tempdir().unwrap();
    for (path, more, asks) in [
        ("Scenario/ToT_AE-1200BC/ae-1200b.scn", 0, true),
        ("Scenario/League/Warlords_of_China/Warlords.scn", 75, true),
        ("Scenario/Hannibal/Hannibal.scn", 0, false),
        ("FallRome/ROMFALL.scn", 0, false),
    ] {
        let Some(home) = installed(path) else {
            continue;
        };
        let client = || seeded_client(home.clone(), scratch.path().join("saves"));
        let (resources, files) = Resources::load_scenario(Path::new(&home), path).unwrap();
        let events = |f: Option<&tot_kit::EventFile>| f.map_or(0, |f| f.events.len());
        assert_eq!(files.events.original.is_some(), asks, "{path}");
        let new = files.events_of_a_new_game();
        assert!(
            events(new)
                >= events(files.events.apart.as_ref().or(files.events.first.as_ref())) + more
        );
        let mut c = client();
        c.pick_scenario(path).unwrap();
        button(&mut c, "Play alone");
        let bits = |text: &str| -> u64 {
            let line = text.lines().find_map(|l| l.split_once(" corrections "));
            line.map_or(0, |(_, bits)| {
                bits.split(' ').next().unwrap().parse().unwrap()
            })
        };
        let text = c.checkpoint().unwrap();
        assert_eq!(
            bits(&text) & 134217728 != 0,
            asks,
            "{path}: {}",
            bits(&text)
        );
        assert!(
            !asks || bits(&text) & 32 == 0,
            "{path}: one reading, not two"
        );
        let restore = |text: &str| {
            let mut again = client();
            let origin = HumanSession::checkpoint_scenario(text).unwrap();
            again.restore_scenario(&origin, text).map(|_| again)
        };
        let again = restore(&text).unwrap_or_else(|e| panic!("{path}: {e}"));
        assert_eq!(again.checkpoint().unwrap(), text, "{path}");
        // A watched game asks for the same.
        let watched = crate::watched::Watched::load(Path::new(&home), &Path::new(&home).join(path));
        let lineup = engine::lineup::LineUp::parse("builtin-1").unwrap();
        let watched = watched.unwrap().session(lineup, None, 1).unwrap();
        let which = bits(watched.order_log());
        assert_eq!(which & 134217728 != 0, asks, "{path}");
        assert!(!asks || which & 32 == 0, "{path}");
        // One that asked for all but this.
        let civ = choice_civ(&c);
        let identity = resources.scenario_identity();
        let input = engine::human::ScenarioInput {
            path: &files.path,
            snapshot: &files.bytes,
            rules: resources.rules.clone(),
            events: files.event_engine(),
        };
        let policy = AiPolicy::BuiltIn1;
        let mut old =
            HumanSession::scenario_initialized_current(input, civ, policy, 3, &identity).unwrap();
        old.ask_corrections_but(134217728).unwrap();
        let old = old.checkpoint(&identity);
        let again = restore(&old).unwrap_or_else(|e| panic!("{path}: {e}"));
        assert_eq!(
            again.loaded.unwrap().session.checkpoint(&identity),
            old,
            "{path}"
        );
    }
}

fn choice_civ(c: &Client) -> u8 {
    c.view().unwrap().observation.civ
}

/// The person ends one turn after the other until `turn`.
fn idle_until(game: &mut HumanSession, civ: u8, turn: i16) {
    for _ in 0..4000 {
        let v = game.view();
        if v.observation.turn >= turn {
            return;
        }
        if v.phase == Phase::Opponents {
            game.advance(64);
            continue;
        }
        let command = match v.decision {
            Some(Decision::Research { id, available, .. }) => Command::Research {
                decision: id,
                advance: available[0],
            },
            Some(other) => panic!("{other:?}"),
            None => Command::EndTurn,
        };
        let request = engine::human::Request {
            civ,
            revision: game.view().revision,
            id: game.next_request_id().unwrap(),
            command,
        };
        game.submit(request).unwrap();
    }
    panic!("turn {turn} does not come");
}

/// The House Divided has winter from turn 8 and spring from turn 13: the ground costs more, the game says so, and a saved
/// game comes back the same.
#[test]
fn installed_seasons_change_in_a_house_divided() {
    let path = "Scenario/League/A_House_Divided_1861_1865/AHD1861.scn";
    let Some(home) = installed(path) else {
        return;
    };
    let home = Path::new(&home);
    let watched = crate::watched::Watched::load(home, &home.join(path)).unwrap();
    let lineup = engine::lineup::LineUp::parse("builtin-1").unwrap();
    let mut game = watched.session(lineup, None, 1).unwrap();
    let cost = |g: &HumanSession| {
        let ground = g.rules_in_force().section("TERRAIN").unwrap();
        ground.rows[0][1].clone()
    };
    let said = |g: &HumanSession| {
        let texts = g.view().event_texts;
        let ours = texts
            .iter()
            .filter(|t| t.starts_with("The rules of the scenario change"));
        ours.map(|t| t.split(['.', ':']).nth(1).unwrap().trim().to_string())
            .collect::<Vec<_>>()
    };
    assert_eq!(cost(&game), "1");
    let mut heard = Vec::new();
    for turn in 1..15 {
        while game.view().observation.turn < turn && game.advance(1) > 0 {
            // The view has the latest ones only.
            heard.extend(said(&game));
            heard.dedup();
        }
        if [10, 14].contains(&turn) {
            assert_eq!(cost(&game), if turn == 10 { "2" } else { "1" }, "{turn}");
        }
    }
    assert_eq!(heard, ["Winter", "Summer"]);

    // A person's game, saved in winter.
    let (resources, files) = Resources::load_scenario(home, path).unwrap();
    let identity = resources.scenario_identity();
    let civ = 1;
    let mut game =
        crate::seat::begin(&resources, &files, civ, AiPolicy::BuiltIn1, 3, &identity).unwrap();
    idle_until(&mut game, civ, 9);
    assert_eq!((game.view().observation.turn, cost(&game)), (9, "2".into()));
    let text = game.checkpoint(&identity);
    let source = Some((&files.bytes[..], files.event_engine()));
    let again =
        HumanSession::restore_with(resources.rules.clone(), &identity, &text, source).unwrap();
    assert_eq!(
        (again.checkpoint(&identity), cost(&again)),
        (text, "2".into())
    );
}

/// With the author's next files come their names and pictures, for the eye alone: a saved game does not know of them, and
/// one that begins again has the first ones.
#[test]
fn installed_names_and_pictures_follow_the_files_in_force() {
    let folder = "Scenario/League/Germanicus_on_the_Rhine";
    let path = format!("{folder}/Germanicus.scn");
    let Some(home) = installed(&path) else {
        return;
    };
    let scratch = tempfile::tempdir().unwrap();
    let mut c = seeded_client(home.clone(), scratch.path().join("saves"));
    c.pick_scenario(&path).unwrap();
    c.action(Action::WatchScenario).unwrap();
    let sheet = |c: &Client, key: &str| c.loaded.as_ref().unwrap().resources.sheets[key].clone();
    let names = |c: &Client| {
        let l = c.loaded.as_ref().unwrap();
        (l.resources.rules.clone(), l.identity.clone())
    };
    let shows = |c: &Client, key: &str, file: &str| {
        let folder = Path::new(&home).join(folder);
        let mut files = std::fs::read_dir(folder).unwrap().flatten();
        let file = files
            .find(|f| f.file_name().eq_ignore_ascii_case(file))
            .unwrap();
        let own = crate::resources::decode(&std::fs::read(file.path()).unwrap()).unwrap();
        sheet(c, key) == own
    };
    let to = |c: &mut Client, turn: i16| {
        let l = c.loaded.as_mut().unwrap();
        while l.session.view().observation.turn < turn && l.session.advance(1) > 0 {}
        // The civ whose turn brings the change is on its way in that round.
        while l.session.watched_mover().is_some() && l.session.advance(1) > 0 {}
        c.sync_files();
    };
    let (first, identity) = names(&c);
    let ground = sheet(&c, "terrain1");
    c.sync_files();
    assert!(sheet(&c, "terrain1") == ground && shows(&c, "units", "units1.bmp"));
    let marks = c.assets.clone();
    // Winter, the next summer, and the second winter with the same Rules as the first and other units.
    for (turn, season, units) in [
        (5, "wterrain1.bmp", 2),
        (13, "sterrain1.bmp", 3),
        (29, "wterrain1.bmp", 4),
    ] {
        to(&mut c, turn);
        assert!(shows(&c, "terrain1", season), "{turn}");
        assert!(shows(&c, "units", &format!("units{units}.bmp")), "{turn}");
        let (rules, now) = names(&c);
        assert!(rules != first, "{turn}");
        assert_eq!(now, identity);
    }
    assert_ne!(c.assets, marks);
    c.loaded.as_mut().unwrap().show_first_files();
    assert!(names(&c).0 == first && sheet(&c, "terrain1") == ground);
    assert!(shows(&c, "units", "units1.bmp"));
}

/// Every picture of the table is there, by the scenarios that are installed.
#[test]
fn installed_pictures_of_every_part_are_there() {
    for (path, parts, ends) in [
        ("Dictator_VII_v2/Dictator7.scn", 11, vec![0]),
        ("A_House_Divided_1861_1865/AHD1861.scn", 2, vec![0]),
        ("Battle_of_France_1944/BoF1944.scn", 4, vec![0]),
        ("Burma_Campaign/Burma Campaign.SCN", 2, vec![0]),
        (
            "Fortress_Europe/FORTRESSv1-3BETA.scn",
            1,
            vec![155, 163, 167, 175, 179, 187, 191],
        ),
        (
            "Germanicus_on_the_Rhine/Germanicus.scn",
            1,
            vec![103, 104, 105, 106],
        ),
        ("The_Korean_War_Redux/KOREAN WAR ToTPP v1.scn", 2, vec![0]),
        ("Vietnam_1965_1975/Nam65.scn", 1, vec![257, 285, 365, 396]),
        ("Vietnam_1965_1975/Nam65.scn", 4, vec![396]),
    ] {
        let path = format!("Scenario/League/{path}");
        let Some(home) = installed(&path) else {
            continue;
        };
        let home = Path::new(&home);
        let (resources, _) = Resources::load_scenario(home, &path).unwrap();
        let start = path.rsplit('/').next().unwrap();
        for part in 0..parts {
            for &end in &ends {
                let way = engine::file_sets::Way {
                    part,
                    events: vec![end],
                    rules: None,
                };
                let files = crate::resources::pictures_on(start, &way);
                let files = files.unwrap_or_else(|| panic!("{path} {part} {end}"));
                let sheets = resources.exchanged_pictures(home, files);
                assert!(!sheets.unwrap_or_else(|e| panic!("{path}: {e}")).is_empty());
            }
        }
    }
}

/// A new game draws its events by lot and says which; saved and loaded, it goes on with them.
#[test]
fn installed_events_are_drawn_by_lot() {
    let path = "Scenario/League/Operation_Market_Garden/Market-Garden.scn";
    let Some(home) = installed(path) else {
        return;
    };
    let mut drawn = std::collections::BTreeSet::new();
    for seed in ["1", "2", "3", "4", "5", "6"] {
        let scratch = tempfile::tempdir().unwrap();
        let mut c = seeded_client(home.clone(), scratch.path().join("saves"));
        c.pick_scenario(path).unwrap();
        c.seed = seed.into();
        c.action(Action::WatchScenario).unwrap();
        let line = c
            .notice_log
            .iter()
            .find(|l| l.1.starts_with("The events of this game were drawn by lot"));
        let line = line.expect(seed).1.clone();
        let l = c.loaded.as_ref().unwrap();
        let source = &l.resources.sources["events"].relative;
        assert!(line.ends_with(source.rsplit('/').next().unwrap()), "{line}");
        assert_eq!(l.identity, l.resources.scenario_identity());
        drawn.insert(line);
    }
    assert!(drawn.len() > 2, "{drawn:?}");
    // A person's game: the seed is the computer's own.
    let scratch = tempfile::tempdir().unwrap();
    let client = || seeded_client(home.clone(), scratch.path().join("saves"));
    let has = |c: &Client| {
        c.loaded.as_ref().unwrap().resources.sources["events"]
            .relative
            .clone()
    };
    let mut others = 0;
    for _ in 0..8 {
        let mut c = client();
        c.pick_scenario(path).unwrap();
        assert!(choice(&c).preflight.gaps[0].contains("by lot from 9 files"));
        assert_no_overlaps(&c, path);
        button(&mut c, "Play alone");
        others += usize::from(!has(&c).ends_with("/Events.txt"));
        let text = c.checkpoint().unwrap_or_else(|| panic!("{}", c.status));
        let mut again = client();
        let origin = HumanSession::checkpoint_scenario(&text).unwrap();
        again.restore_scenario(&origin, &text).unwrap();
        assert_eq!(has(&again), has(&c));
        assert_eq!(again.checkpoint().unwrap(), text);
    }
    assert!(others > 0);
}

/// A scenario of an older edition in four parts, each with its events and Rules, by the turns of its author's messages.
#[test]
fn installed_parts_follow_in_an_older_scenario() {
    let path = "Scenario/Older/Six_Days_and_Six_Hours/1967.scn";
    let Some(home) = installed(path) else {
        return;
    };
    let scratch = tempfile::tempdir().unwrap();
    let mut c = seeded_client(home, scratch.path().join("saves"));
    c.pick_scenario(path).unwrap();
    let gaps = choice(&c).preflight.gaps.join(" ");
    assert!(!gaps.contains("events files") && !gaps.contains("by lot"));
    c.action(Action::WatchScenario).unwrap();
    let l = c.loaded.as_mut().unwrap();
    let mut seen = vec![(1, 0)];
    while l.session.view().observation.turn < 52 && l.session.advance(1) > 0 {
        let part = l.session.way().expect("its parts").part;
        if part != seen.last().unwrap().1 {
            seen.push((l.session.view().observation.turn, part));
        }
    }
    let parts: Vec<_> = seen.iter().map(|s| s.1).collect();
    assert_eq!(parts, [0, 1, 2, 3], "{seen:?}");
    for ((turn, _), message) in seen[1..].iter().zip([4, 39, 47]) {
        assert!((message..=message + 1).contains(turn), "{seen:?}");
    }
}

/// Napoleon's scripts say in November and in April that the files change: roads are slower in winter. A game saved in winter
/// comes back the same.
#[test]
fn installed_seasons_change_by_the_words_of_napoleons_scripts() {
    let path = "Scenario/Napoleon/Napoleon.scn";
    let Some(home) = installed(path) else {
        return;
    };
    let (mut resources, mut files) = Resources::load_scenario(Path::new(&home), path).unwrap();
    (resources.for_scripts(Path::new(&home), &mut files)).unwrap();
    let identity = resources.scenario_identity();
    let civ = 1;
    let mut game =
        crate::seat::begin(&resources, &files, civ, AiPolicy::BuiltIn1, 3, &identity).unwrap();
    let road = |g: &HumanSession| {
        let cosmic = g.rules_in_force().section("COSMIC").unwrap();
        cosmic.rows[0][0].clone()
    };
    // Danish Infantry goes to the other map and Gendarmes do not, by the file alone, and the seasons leave it so.
    let crosses = |g: &HumanSession| [95, 2].map(|kind| g.rules_in_force().unit_map_field(kind, 4));
    let ruled = [95, 2].map(|kind| resources.rules.unit_map_field(kind, 4));
    assert_eq!(ruled, [0, 0]);
    // The game begins in August 1805.
    for (turn, steps) in [(3, "3"), (4, "2"), (8, "2"), (9, "3")] {
        idle_until(&mut game, civ, turn);
        assert_eq!(
            (game.view().observation.turn, road(&game)),
            (turn, steps.into())
        );
        assert_eq!(crosses(&game), [1, 0]);
        if turn == 4 {
            let text = game.checkpoint(&identity);
            let source = Some((&files.bytes[..], files.event_engine()));
            let again =
                HumanSession::restore_with(resources.rules.clone(), &identity, &text, source)
                    .unwrap();
            assert_eq!(
                (again.checkpoint(&identity), road(&again)),
                (text, "2".into())
            );
        }
    }
}

/// A new game begins from the scenario's own file or one of the `*.ALT` beside it, by lot or as the person has chosen; it is
/// saved and loaded with that one, and its parts and pictures are the scenario's.
#[test]
fn installed_starts_are_drawn_by_lot() {
    // How many files, events files, and starts that are no copy of the scenario's own.
    for (path, starts, lots, kinds) in [
        (
            "Scenario/League/Germanicus_on_the_Rhine/Germanicus.scn",
            5,
            0,
            5,
        ),
        (
            "Scenario/League/Operation_Market_Garden/Market-Garden.scn",
            9,
            9,
            7,
        ),
        ("Scenario/League/Burma_Campaign/Burma Campaign.SCN", 5, 5, 1),
        ("Scenario/MGE/VERNE/VERNE.SCN", 6, 0, 6),
        ("Scenario/MGE/SAMURAI/SAMURAI.SCN", 2, 0, 2),
        ("FallRome/ROMFALL.scn", 1, 0, 1),
    ] {
        let Some(home) = installed(path) else {
            continue;
        };
        let scratch = tempfile::tempdir().unwrap();
        let client = || seeded_client(home.clone(), scratch.path().join("saves"));
        let begins = |c: &Client| {
            let sources = &c.loaded.as_ref().unwrap().resources.sources;
            sources["scenario"].relative.clone()
        };
        let mut seen = std::collections::BTreeSet::new();
        // By hand first, each in its turn, then the lot again.
        for by_hand in (1..=starts).chain([0, 0]) {
            let mut c = client();
            c.pick_scenario(path).unwrap();
            assert_eq!(
                (choice(&c).starts, choice(&c).lots),
                (starts, lots),
                "{path}"
            );
            assert_no_overlaps(&c, path);
            let line = format!("one of {starts} files by lot");
            let said = choice(&c).preflight.gaps.iter().any(|g| g.contains(&line));
            assert_eq!(said, starts > 1, "{path}");
            if starts > 1 && by_hand > 0 {
                button(&mut c, "Options");
                for _ in 0..by_hand {
                    button(&mut c, "Start: ");
                    assert_no_overlaps(&c, path);
                }
                button(&mut c, "Done");
            }
            button(&mut c, "Play alone");
            let text = c
                .checkpoint()
                .unwrap_or_else(|| panic!("{path} {by_hand}: {}", c.status));
            if starts > 1 {
                let name = begins(&c).rsplit('/').next().unwrap().to_string();
                let how = if by_hand > 0 {
                    "chosen"
                } else {
                    "drawn by lot"
                };
                let line = format!("The start of this game was {how}: ");
                let line = c.notice_log.iter().find(|l| l.1.starts_with(&line));
                assert!(line.unwrap().1.ends_with(&name), "{path} {by_hand}");
            }
            if by_hand > 0 {
                seen.insert(begins(&c));
            }
            let l = c.loaded.as_ref().unwrap();
            assert_eq!(
                l.session.way().is_some(),
                path.contains("League") && kinds != 7,
                "{path}"
            );
            let mut again = client();
            let origin = HumanSession::checkpoint_scenario(&text).unwrap();
            assert_eq!(origin.path, begins(&c));
            again.restore_scenario(&origin, &text).unwrap();
            assert_eq!(begins(&again), begins(&c), "{path}");
            assert_eq!(again.view(), c.view(), "{path}");
            assert_eq!(again.checkpoint().unwrap(), text, "{path}");
        }
        assert_eq!(seen.len(), kinds, "{path} {seen:?}");
        // The lot finds them all, by the seed.
        let drawn = |seed| crate::resources::draw_start(Path::new(&home), path, seed, None);
        let by_lot: std::collections::BTreeSet<_> = (0..200).map(drawn).collect();
        assert_eq!(by_lot, seen, "{path}");
    }
}

/// The seasons of the Korean War Alpha go by the turn, as its author's text says, from the summer's Rules on; and a saved game
/// is in the same season.
#[test]
fn installed_seasons_come_by_the_turn() {
    let path = "Scenario/League/The_Korean_War_Alpha/Korea.scn";
    let Some(home) = installed(path) else {
        return;
    };
    let scratch = tempfile::tempdir().unwrap();
    let client = || seeded_client(home.clone(), scratch.path().join("saves"));
    let mut c = client();
    c.pick_scenario(path).unwrap();
    assert!(!choice(&c)
        .preflight
        .gaps
        .join(" ")
        .contains("during the game"));
    c.action(Action::WatchScenario).unwrap();
    let hills = |l: &Loaded| l.session.rules_in_force().sections["TERRAIN"].rows[4][1].clone();
    let l = c.loaded.as_mut().unwrap();
    assert!(l.resources.sources["rules"]
        .relative
        .ends_with("/sRules.txt"));
    let mut seen = vec![(1, hills(l))];
    while l.session.view().observation.turn < 38 && l.session.advance(1) > 0 {
        let now = hills(l);
        if now != seen.last().unwrap().1 {
            seen.push((l.session.view().observation.turn, now));
        }
    }
    let seen: Vec<_> = seen
        .iter()
        .map(|(turn, cost)| (*turn, cost.trim()))
        .collect();
    let seasons = [
        (1, "2"),
        (7, "4"),
        (13, "2"),
        (19, "4"),
        (25, "2"),
        (31, "4"),
        (37, "2"),
    ];
    assert_eq!(seen, seasons);
    // A person's game, played to the first winter and loaded.
    let mut c = client();
    c.pick_scenario(path).unwrap();
    button(&mut c, "Play alone");
    let text = c.checkpoint().unwrap();
    let mut again = client();
    let origin = HumanSession::checkpoint_scenario(&text).unwrap();
    again.restore_scenario(&origin, &text).unwrap();
    assert_eq!(again.checkpoint().unwrap(), text);
}

/// Kyokujitsu: fourteen parts, each with its events, its Rules and its pictures, on all four maps from the start. The later ones
/// come by the turn; the first five end by what the player has done.
#[test]
fn installed_kyokujitsu_goes_through_its_parts() {
    let folder = "Scenario/League/Kyokujitsu_beta_kjitsu";
    let path = format!("{folder}/kjitsu.SCN");
    let Some(home) = installed(&path) else {
        return;
    };
    let (resources, files) = Resources::load_scenario(Path::new(&home), &path).unwrap();
    let (parts, _) = files.parts_in_force().expect("its parts");
    assert_eq!(parts.len(), 14);
    let ends = |k: usize| parts[k].ends.iter().map(|e| (e.after, e.to));
    for (k, part) in parts.iter().enumerate() {
        let events = part.events.as_ref().unwrap();
        // Every message that calls for the next part, and no other event, leads to it.
        let says = format!("part {}", k + 2);
        let asks = |n: &usize| {
            let text = format!("{:?}", events.events[*n].actions).to_lowercase();
            text.contains("of kyokujitsu") && (text.contains(&says) || text.contains("part two"))
        };
        let asking: Vec<_> = (0..events.events.len()).filter(asks).collect();
        let wanted: Vec<_> = asking.iter().map(|&n| (n, k + 1)).collect();
        if k < 13 {
            assert_eq!(ends(k).collect::<Vec<_>>(), wanted, "part {}", k + 1);
        } else {
            assert_eq!(ends(k).count(), 0);
        }
    }
    drop(resources);
    let scratch = tempfile::tempdir().unwrap();
    let mut c = seeded_client(home.clone(), scratch.path().join("saves"));
    c.pick_scenario(&path).unwrap();
    assert!(choice(&c).all_maps);
    let aim = "Shanghai has to be taken before turn 5";
    assert!(choice(&c).preflight.gaps.iter().any(|g| g.contains(aim)));
    // It stands on the first page, before anything is opened.
    let page = texts_of(&c);
    assert!(page.join(" ").contains(aim), "{page:?}");
    c.action(Action::WatchScenario).unwrap();
    c.sync_files();
    let shows = |c: &Client, key: &str, file: &str| {
        let folder = Path::new(&home).join(folder);
        let mut files = std::fs::read_dir(folder).unwrap().flatten();
        let file = files.find(|f| f.file_name().eq_ignore_ascii_case(file));
        let own = std::fs::read(file.unwrap().path()).unwrap();
        c.loaded.as_ref().unwrap().resources.sheets[key] == crate::resources::decode(&own).unwrap()
    };
    assert!(shows(&c, "units", "u1.bmp") && shows(&c, "terrain3", "sTerrain3.bmp"));
    // Nobody at the computer takes Shanghai; then the file itself ends the game on turn 5. With the flag that its fall raises
    // the second part begins, in winter.
    const CHINESE: usize = 6;
    let l = c.loaded.as_mut().unwrap();
    while l.session.way().unwrap().part == 0 {
        l.session.raise_flag_for_tests(CHINESE, 0);
        assert!(l.session.advance(1) > 0 && l.session.view().game_over.is_none());
    }
    assert_eq!(l.session.view().observation.turn, 5);
    c.sync_files();
    assert!(shows(&c, "units", "u2.bmp") && shows(&c, "terrain3", "wTerrain3.bmp"));
    // The start of the last part has its pictures too.
    let path = format!("{folder}/kbrink.scn");
    let mut c = seeded_client(home.clone(), scratch.path().join("saves"));
    c.pick_scenario(&path).unwrap();
    c.action(Action::WatchScenario).unwrap();
    c.sync_files();
    assert!(shows(&c, "units", "u14.bmp") && shows(&c, "terrain1", "sTerrain1.bmp"));
}

/// Total War's British start has the British events, also where they stand in place already beside the American ones: then
/// nothing is drawn by lot.
#[test]
fn installed_british_start_has_british_events() {
    let folder = "Scenario/League/Total_War_1941_1945_TotalWar";
    for (start, line) in [
        ("_BR/TotalWar_BR.scn", "BRITISH PLAYER EVENTS"),
        ("_US/TotalWar_BR.scn", "BRITISH PLAYER EVENTS"),
        ("_BR/TotalWar_US.scn", "AMERICAN PLAYER EVENTS"),
        ("_US/TotalWar_US.scn", "AMERICAN PLAYER EVENTS"),
    ] {
        let path = format!("{folder}{start}");
        let Some(home) = installed(&path) else {
            return;
        };
        for seed in 1..5 {
            let (mut resources, mut files) =
                Resources::load_scenario(Path::new(&home), &path).unwrap();
            let civ = tot_kit::parse_sav(&files.bytes).unwrap().player_civ;
            resources.use_events_of(&mut files, civ);
            assert_eq!(
                resources.draw_events(&mut files, seed, None),
                None,
                "{path}"
            );
            assert!(
                format!("{:?}", files.events_of_a_new_game()).contains(line),
                "{path}"
            );
        }
    }
}
