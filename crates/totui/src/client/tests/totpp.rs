//! The rules a scenario asks ToTPP for, in the start box and on the command line.
use super::super::start::watch_of;
use super::*;

const ASKS: &str = "FallRome/ROMFALL.scn";
const ASKS_NOTHING: &str = "Scenario/Roman Civil Wars/RomCivWars.SCN";

fn client(saves: &Path, path: &str) -> Option<Client> {
    let home = std::env::var("CIVTOT_HOME").ok()?;
    let there = Path::new(&home).join(path).is_file();
    there.then(|| seeded_client(home, saves.join("saves")))
}

fn labels(c: &Client) -> Vec<String> {
    let all = c.buttons().into_iter().map(|b| b.label);
    all.filter(|l| l.contains("ToTPP")).collect()
}

fn follows(c: &Client) -> bool {
    c.loaded.as_ref().unwrap().session.follows_totpp_rules()
}

#[test]
fn the_start_box_asks_and_the_game_does_as_told() {
    let scratch = tempfile::tempdir().unwrap();
    for off in [false, true] {
        for start in ["Start experimental game", "Watch"] {
            let Some(mut c) = client(scratch.path(), ASKS) else {
                return;
            };
            c.pick_scenario(ASKS).unwrap();
            assert_eq!(labels(&c), ["ToTPP rules: on"]);
            if off {
                c.action(Action::TotppRules).unwrap();
                assert_eq!(labels(&c), ["ToTPP rules: off"]);
            }
            match start {
                "Watch" => c.action(Action::WatchScenario).unwrap(),
                _ => button(&mut c, start),
            }
            assert_eq!(follows(&c), !off, "{start}");
        }
    }
}

#[test]
fn a_scenario_that_asks_for_nothing_has_no_such_choice() {
    let scratch = tempfile::tempdir().unwrap();
    let Some(mut c) = client(scratch.path(), ASKS_NOTHING) else {
        return;
    };
    c.pick_scenario(ASKS_NOTHING).unwrap();
    assert!(labels(&c).is_empty());
    c.action(Action::WatchScenario).unwrap();
    assert!(!follows(&c));
}

#[test]
fn the_command_line_says_it_too() {
    let scratch = tempfile::tempdir().unwrap();
    for (word, followed) in [
        ("", true),
        ("--totpp=scenario", true),
        ("--totpp=off", false),
    ] {
        let Some(mut c) = client(scratch.path(), ASKS) else {
            return;
        };
        let mut words = vec![format!("--watch={ASKS}").into()];
        words.extend((!word.is_empty()).then(|| word.into()));
        let watch = watch_of(&mut words).unwrap().unwrap();
        c.watch_from_command(&watch).unwrap();
        assert_eq!(follows(&c), followed, "{word}");
    }
}

/// What it asks for and does not get is named, and what the player left out.
#[test]
fn the_start_box_names_the_rules_that_are_not_followed() {
    let scratch = tempfile::tempdir().unwrap();
    let Some(mut c) = client(scratch.path(), ASKS) else {
        return;
    };
    c.pick_scenario(ASKS).unwrap();
    let said = |c: &Client| {
        let mut draws = Vec::new();
        c.scenario_draws(c.modal.as_ref().unwrap(), &mut draws);
        serde_json::to_string(&draws).unwrap()
    };
    let Some(Modal::ScenarioStart(choice)) = &c.modal else {
        panic!("{}", c.status)
    };
    let gaps = &choice.preflight.gaps;
    let gap = gaps.iter().find(|g| g.contains("asks ToTPP")).unwrap();
    assert!(gap.ends_with("RailroadMultiplier, RiverMultiplier, AlpineMultiplier, PlayableTribes"));
    assert!(!said(&c).contains("Left out by your choice"));
    c.action(Action::TotppRules).unwrap();
    assert!(said(&c).contains("Left out by your choice"));
}
