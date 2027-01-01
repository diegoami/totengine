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
    assert!(c.keeper.is_none(), "no record: that is for scenarios");
}

/// The page of a new game has a second way to begin: with the AI there from the first turn, which answers the first question.
#[test]
fn a_new_game_begins_with_it() {
    let Some(home) = home() else { return };
    for (way, sits) in [
        ("Begin with the standard AI beside you", true),
        ("Begin [Enter]", false),
    ] {
        let scratch = tempfile::tempdir().unwrap();
        let mut c = Client::with_fallback(home.clone(), scratch.path().join("saves"), None);
        press(&mut c, "New Game");
        assert!(c.new_page_open(), "{}", c.status);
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
