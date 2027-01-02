//! The standard AI without a correction beside a person: in every standard game, and for the sides of a scenario that no program
//! of ours knows.
use super::*;

/// A new world with the original's AI on the other sides, as it begins: the game asks what to learn.
fn world(scratch: &Path, seed: &str) -> Option<Client> {
    let mut c = Client::with_fallback(home()?, scratch.join("saves"), None);
    (c.seed, c.opponents) = (seed.into(), AiPolicy::OriginalUnits1);
    c.action(Action::Start).unwrap();
    assert!(c.loaded.is_some(), "{}", c.status);
    c.stage_w = 1366.;
    Some(c)
}

/// Nobody sits there until the person calls it, and then it sees no more than the person does. It proposes, makes its plan and plays on.
#[test]
fn it_can_be_called_in_a_standard_game() {
    let scratch = tempfile::tempdir().unwrap();
    let Some(mut c) = world(scratch.path(), "11") else {
        return;
    };
    assert!(c.together.is_none() && c.modal.is_some());
    assert!(c.view().unwrap().decision.is_some(), "what to learn");
    // Over the game's first question too: the box goes, and the program is asked.
    key(&mut c, "j");
    assert!(c.modal.is_none() && c.program_leads(), "{}", c.status);
    assert!(c
        .status
        .contains("The standard AI plays with you. It sees only what you see."));
    until_it_asks(&mut c);
    let asked = waiting(&c);
    assert!(asked.asked.is_some() && asked.words.why.is_empty() && !asked.words.standard);
    yes(&mut c);
    assert!(until_the_plan(&mut c));
    assert!(
        !c.plan().unwrap().standard,
        "all of it is its own, and that need not be said"
    );
    c.stops.pace = teller::Pace::AT_ONCE;
    let_play(&mut c, Span::Always);
    let mut silence = Silence::new();
    while turn(&c) < 30 {
        silence.heed(&c);
        c.shown_move = None;
        if let Some(t) = &mut c.together {
            t.boxed = t.boxed.map(|b| b - Duration::from_secs(9));
        }
        send(&mut c, Input::Tick);
    }
    let v = c.view().unwrap();
    let o = &v.observation;
    assert!(
        o.cities.iter().any(|k| k.owner == o.civ),
        "it has founded a city"
    );
    assert!(
        record(&c)["world"].is_object(),
        "new games are recorded too"
    );
}

/// The page of a new game has a second way to begin: with the AI there from the first turn, which answers the first question.
#[test]
fn a_new_game_begins_with_it() {
    let Some(home) = home() else { return };
    for (way, sits) in [
        // On level Prince the partner has that place.
        ("Begin with the standard AI", true),
        ("Begin [Enter]", false),
    ] {
        let scratch = tempfile::tempdir().unwrap();
        let mut c = Client::with_fallback(home.clone(), scratch.path().join("saves"), None);
        press(&mut c, "New Game");
        assert!(c.new_page_open(), "{}", c.status);
        c.wizard.as_mut().unwrap().otherwise_for_tests(3);
        for stage in [1024., 1366.] {
            c.stage_w = stage;
            let all = c.buttons();
            for (n, a) in all.iter().enumerate() {
                assert!(a.x + a.w <= stage, "{stage}: {}", a.label);
                for b in &all[n + 1..] {
                    let across = a.x < b.x + b.w && b.x < a.x + a.w;
                    assert!(
                        !across || a.y >= b.y + b.h || b.y >= a.y + a.h,
                        "{stage}: {} on {}",
                        a.label,
                        b.label
                    );
                }
            }
        }
        press(&mut c, way);
        assert!(c.loaded.is_some(), "{}", c.status);
        assert_eq!(c.together.is_some(), sits, "{}", c.status);
        if sits {
            assert!(c.modal.is_none() && !c.program_plays_on());
            until_it_asks(&mut c);
            assert!(waiting(&c).asked.is_some(), "what to learn");
        }
    }
}

/// On a window without a column the panel lies over the map, and comes only when the AI has been called.
#[test]
fn nothing_lies_over_the_map_before_it_is_called() {
    let scratch = tempfile::tempdir().unwrap();
    let Some(mut c) = world(scratch.path(), "12") else {
        return;
    };
    c.enhancements.hide_events = true;
    c.stage_w = 1024.;
    assert!(c.column_rest().is_none() && c.panel_parts().is_none());
    c.modal = None;
    key(&mut c, "j");
    assert!(c.program_leads() && c.panel_parts().is_some());
}

/// A side of a scenario that no program knows: the quiet card seats it. It sees the whole board there, and says so.
#[test]
fn it_sits_down_from_the_page_of_a_scenario() {
    let Some(home) = home() else { return };
    let scratch = tempfile::tempdir().unwrap();
    let mut c = Client::with_fallback(home, scratch.path().join("saves"), None);
    c.pick_scenario(ROME).unwrap();
    let all = match &c.modal {
        Some(Modal::ScenarioStart(choice)) => choice.preflight.civs.clone(),
        _ => panic!("no page"),
    };
    let keys = |c: &Client| -> Vec<String> { c.buttons().into_iter().map(|b| b.label).collect() };
    assert!(
        !keys(&c).contains(&"Play with the standard AI".into()),
        "the partner is the better one"
    );
    let byzantines = all.iter().position(|s| s.civ == 6).unwrap();
    c.action(Action::ScenarioCiv(byzantines)).unwrap();
    assert!(keys(&c).contains(&"Play alone [Enter]".into()));
    press(&mut c, "Play with the standard AI");
    assert!(
        c.together.as_ref().unwrap().program.is_standard(),
        "{}",
        c.status
    );
    assert!(c
        .status
        .contains("It sees the whole board, as the computer's sides do."));
    assert!(!c.program_plays_on());
    while !until_the_plan(&mut c) {
        yes(&mut c);
    }
    assert!(c.plan().unwrap().of(plan::Group::Moves).count() > 3);
}

/// A partner for standard games: gold on the page of a new game as long as the settings are those of its tests, a quiet word of
/// what is otherwise else, and its record and plan to read. It sits down in such a game alone.
#[test]
fn a_partner_for_standard_games_has_its_settings() {
    use crate::programs::{all, made_up, World};
    let Some(home) = home() else { return };
    let mut p = all()
        .iter()
        .find(|p| p.id == "civil-war-south")
        .unwrap()
        .clone();
    (p.id, p.name) = ("new-world".into(), "the builder of ships".into());
    (p.scenario, p.mark, p.civ, p.side) = Default::default();
    // Any program that can play any game will do here.
    p.module = "standard".into();
    p.sacrifices = None;
    p.world = Some(World {
        kind: "original".into(),
        size: [50, 80],
        sides: 5,
    });
    p.measured.truncate(1);
    let m = &mut p.measured[0];
    (m.won, m.of, m.difficulty, m.barbarians) = (18, 24, 2, 2);
    made_up(vec![p.clone()]);
    let scratch = tempfile::tempdir().unwrap();
    let open = || {
        let mut c = Client::with_fallback(home.clone(), scratch.path().join("saves"), None);
        c.stage_w = 1366.;
        press(&mut c, "New Game");
        c
    };
    let gold = "Begin with the AI partner · won 18 of 24";
    let has = |c: &Client, label: &str| c.buttons().iter().any(|b| b.label == label);
    let said = |c: &Client| {
        let draws = c.frame().draws.into_iter();
        let words = draws.filter_map(|d| match d {
            Draw::Text { text, .. } => Some(text),
            _ => None,
        });
        words.collect::<Vec<_>>().join(" ")
    };
    // Tested in one place among the civilizations, it is gold for the peoples of that place alone.
    let mut first = p.clone();
    first.civ = 1;
    made_up(vec![first]);
    for (people, its_own) in [(0, true), (7, true), (14, true), (1, false), (20, false)] {
        let mut c = open();
        c.wizard.as_mut().unwrap().people_for_tests(people);
        assert_eq!(has(&c, gold), its_own, "{people}");
        let word = "it was tested only as the Romans, Russians or Celts.";
        assert_eq!(said(&c).contains(word), !its_own, "{}", said(&c));
        press(
            &mut c,
            if its_own {
                gold
            } else {
                "Begin with the standard AI"
            },
        );
        assert_eq!(
            c.together.as_ref().unwrap().program.id == "new-world",
            its_own
        );
    }
    made_up(vec![p.clone()]);
    let mut c = open();
    assert!(
        has(&c, gold) && said(&c).contains("it won 18 of 24 test games."),
        "{}",
        said(&c)
    );
    assert!(has(&c, "Begin [Enter]"));
    // Its words have room, and it takes none from the links.
    for stage in [1024., 1228., 1366.] {
        c.stage_w = stage;
        let all = c.buttons();
        for (n, a) in all.iter().enumerate() {
            assert!(a.x + a.w <= stage, "{stage}: {}", a.label);
            for b in &all[n + 1..] {
                let across = a.x < b.x + b.w && b.x < a.x + a.w;
                assert!(
                    !across || a.y >= b.y + b.h || b.y >= a.y + a.h,
                    "{stage}: {} on {}",
                    a.label,
                    b.label
                );
            }
        }
        let key = all
            .iter()
            .find(|b| b.label.contains("won 18 of 24"))
            .unwrap();
        assert!(
            style::letters_width(&key.label, style::TYPE_TITLE) * style::WIDEST < key.w,
            "{stage}"
        );
    }
    // Its record and its plan, and back to the page.
    press(&mut c, "About the partner");
    assert!(
        said(&c).contains("a normal map with 5 civilizations, on Prince with Restless Tribes"),
        "{}",
        said(&c)
    );
    key(&mut c, "Escape");
    assert!(c.new_page_open(), "{}", c.status);
    // Each setting for itself.
    for (what, change) in [
        ("world size", 0),
        ("land", 1),
        ("climate", 2),
        ("difficulty", 3),
        ("number of sides", 4),
        ("opponents", 5),
        ("barbarians", 6),
        ("rules", 7),
        ("start", 8),
    ] {
        let mut c = open();
        c.wizard.as_mut().unwrap().otherwise_for_tests(change);
        assert!(
            !has(&c, gold) && has(&c, "Begin with the standard AI beside you"),
            "{what}"
        );
        let word = format!("An AI partner was tested on a normal map with 5 civilizations, on Prince with Restless Tribes. Here another is: {what}.");
        assert!(said(&c).contains(&word), "{what}: {}", said(&c));
    }
    press(&mut c, gold);
    assert!(c.loaded.is_some() && c.program_leads(), "{}", c.status);
    assert_eq!(c.together.as_ref().unwrap().program.id, "new-world");
    until_it_asks(&mut c);
    // Called in the game it is the same one, and in another game the standard AI.
    c.together_does(Do::Off).unwrap();
    assert_eq!(c.program_here().unwrap().id, "new-world");
    let mut c = open();
    c.wizard.as_mut().unwrap().otherwise_for_tests(3);
    press(&mut c, "Begin with the standard AI");
    assert!(c.together.as_ref().unwrap().program.measured.is_empty());
    // One that has won less than half is offered by nobody.
    p.measured[0].won = 11;
    made_up(vec![p]);
    let c = open();
    assert!(!has(&c, gold) && !said(&c).contains("An AI partner"));
}
