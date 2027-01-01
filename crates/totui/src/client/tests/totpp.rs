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
        for start in ["Play alone", "Watch"] {
            let Some(mut c) = client(scratch.path(), ASKS) else {
                return;
            };
            c.pick_scenario(ASKS).unwrap();
            c.start_box_page(brief::Page::Options);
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
    c.start_box_page(brief::Page::Options);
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

/// What it asks for and does not get is named, what the player left out, and whom the author made it for.
#[test]
fn the_start_box_says_what_the_author_asked_for() {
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
    let gaps = |c: &Client| match &c.modal {
        Some(Modal::ScenarioStart(choice)) => choice.preflight.gaps.clone(),
        _ => panic!("{}", c.status),
    };
    // All that the Fall of Rome asks for is followed; whom its author made it for is told.
    assert!(!gaps(&c).iter().any(|g| g.contains("asks ToTPP")));
    let meant = "Its author made it to be played as: West Romans. You may play any";
    assert_eq!(gaps(&c)[0], meant);
    assert!(said(&c).contains("its author made it for this side"));
    c.start_box_page(brief::Page::Different(0));
    assert!(!said(&c).contains("Left out by your choice"));
    c.action(Action::TotppRules).unwrap();
    assert!(said(&c).contains("Left out by your choice"));
    // The Huns' version has the Rules of the folder above, which name the West Romans.
    if c.pick_scenario("FallRome/SCN/ROMFALL_HUN.scn").is_ok() {
        assert!(!gaps(&c).iter().any(|g| g.contains("Its author made it")));
    }
}
