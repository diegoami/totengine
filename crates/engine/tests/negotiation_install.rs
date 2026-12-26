//! Whom the installed Fall of Rome lets the West Romans talk to (#870). Self-skips without
//! `CIVTOT_HOME`.
use engine::campaign::AiPolicy;
use engine::events::EventEngine;
use engine::human::{HumanSession, ScenarioInput};

#[test]
fn fall_of_rome_forbids_the_west_romans_most_talks() {
    let Some(home) = std::env::var_os("CIVTOT_HOME").map(std::path::PathBuf::from) else {
        return;
    };
    let read = |name: &str| std::fs::read(home.join("FallRome").join(name));
    let Ok(bytes) = read("ROMFALL.scn") else {
        return;
    };
    let text = |name| tot_kit::latin1(&read(name).unwrap());
    let rules = tot_kit::parse_rules(&text("Rules.txt"));
    let events = EventEngine::new(tot_kit::parse_events(&text("Events.txt")).unwrap());
    let world = engine::boot(&tot_kit::parse_sav(&bytes).unwrap(), 1);
    // Huns, Vandals, Anglo-Saxons and Byzantines, in both directions; the Francs and Visigoths
    // have no clause with them. Of the others the lab saw the Byzantines and Huns make peace.
    for (a, b, forbidden) in [
        (1, 7, true),
        (1, 4, true),
        (1, 2, true),
        (1, 6, true),
        (6, 1, true),
        (1, 3, false),
        (1, 5, false),
        (6, 7, false),
        (6, 5, false),
    ] {
        let names = (world.civ_name(a), world.civ_name(b));
        assert_eq!(world.talk_forbidden(&events, a, b), forbidden, "{names:?}");
    }
    let start = |events: Option<EventEngine>| {
        let input = ScenarioInput {
            path: "FallRome/ROMFALL.scn",
            snapshot: &bytes,
            rules: rules.clone(),
            events,
        };
        let deps = "totengine-scenario-dependencies 1\ntest\n";
        HumanSession::scenario_initialized_current(input, 1, AiPolicy::BuiltIn1, 7, deps).unwrap()
    };
    let open = |s: HumanSession| -> Vec<u8> {
        let contacts = s.view().contacts;
        let open = contacts.iter().filter(|c| c.peace_talks_available);
        open.map(|c| c.civilization).collect()
    };
    let without = open(start(None));
    let with = open(start(Some(events)));
    println!("{without:?} {with:?}");
    assert!(without.len() > with.len());
    assert!(with
        .iter()
        .all(|c| [3, 5].contains(c) && without.contains(c)));
}

/// The Roman Civil Wars forbids the Gauls and four others to talk, and lifts that with two events of
/// turn 1 (Negotiator). The scenario starts on turn 1, and the engine does not yet run the round's
/// events of the turn a scenario starts on; so they come with the catch-up of turn 22
/// (`0x4d2e53`).
#[test]
fn the_roman_civil_wars_lift_the_ban_on_the_gauls() {
    let Some(home) = std::env::var_os("CIVTOT_HOME").map(std::path::PathBuf::from) else {
        return;
    };
    let dir = home.join("Scenario/Roman Civil Wars");
    let Ok(bytes) = std::fs::read(dir.join("RomCivWars.SCN")) else {
        return;
    };
    let text = |name| tot_kit::latin1(&std::fs::read(dir.join(name)).unwrap());
    let rules = tot_kit::parse_rules(&text("Rules.txt"));
    let mut events = EventEngine::new(tot_kit::parse_events(&text("Events.txt")).unwrap());
    let gaps = engine::scenario::event_gaps(&events.file);
    assert!(!gaps.iter().any(|g| g.contains("NEGOTIAT")), "{gaps:?}");
    let mut world = engine::boot(&tot_kit::parse_sav(&bytes).unwrap(), 1);
    let gauls = world.civ_by_name("Gauls").unwrap();
    let barred = |world: &engine::WorldState, events: &EventEngine| -> Vec<(bool, bool)> {
        (1..8)
            .map(|c| {
                let ask = |a, b| world.talk_forbidden(events, a, b);
                (ask(gauls, c), ask(c, gauls))
            })
            .collect()
    };
    let before = barred(&world, &events);
    println!("{before:?}");
    assert!(before.iter().filter(|b| **b == (true, true)).count() >= 4);
    assert_eq!(world.turn, 1);
    while world.turn < 21 {
        world.run_turn(&rules, Some(&mut events));
    }
    assert_eq!(barred(&world, &events), before);
    world.run_turn(&rules, Some(&mut events));
    assert_eq!(barred(&world, &events), [(false, false); 7]);
}
