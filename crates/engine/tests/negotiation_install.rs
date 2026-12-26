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
    let events = tot_kit::parse_events(&text("Events.txt")).unwrap();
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
    let with = open(start(Some(EventEngine::new(events))));
    println!("{without:?} {with:?}");
    assert!(without.len() > with.len());
    assert!(with
        .iter()
        .all(|c| [3, 5].contains(c) && without.contains(c)));
}
