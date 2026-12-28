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
    let gaps = &choice(&c).preflight.gaps;
    // What is not done yet comes first, then whose files these are.
    assert!(gaps[0].contains("changes its events during the game, in 5 parts"));
    assert!(gaps[1].contains(said));
    button(&mut c, "Start experimental game");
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
    button(&mut c, "Start experimental game");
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
    button(&mut c, "Start experimental game");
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
