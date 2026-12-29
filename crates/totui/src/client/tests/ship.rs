//! The boxes of a person's spaceship.
use super::*;

const EL_AURENS: &str = "Scenario/League/El_Aurens_v2/1915dec.scn";

fn texts(c: &Client) -> String {
    let texts = c.frame().draws.into_iter().filter_map(|d| match d {
        Draw::Text { text, .. } => Some(text),
        _ => None,
    });
    texts.collect::<Vec<_>>().join(" ")
}

/// A game with a ship of these parts and a city, in 1990.
fn with_ship(f: &Fixture, parts: [i16; 6]) -> Client {
    let mut c = f.client();
    start(&mut c);
    let rules = tot_kit::parse_rules(&format!(
        "{}\n{}",
        include_str!("../../../../engine/tests/fixtures/campaign-rules.txt"),
        include_str!("../../../../engine/tests/fixtures/builtin-settings.txt")
    ));
    let save = engine::tests_support::ship_save(parts, 1990);
    let policy = engine::campaign::AiPolicy::AiV1;
    let mut s = HumanSession::scenario("test.sav", &save, rules, None, 1, policy, 9).unwrap();
    s.ask_corrections().unwrap();
    c.loaded.as_mut().unwrap().session = s;
    c.modal = None;
    research(&mut c);
    input(&mut c, Input::Tick);
    c
}

fn world(c: &mut Client) {
    let items = c.menu_items(5);
    let item = items.into_iter().find(|i| i.label.contains("Spaceship"));
    c.action(item.unwrap().action.unwrap()).unwrap();
}

fn flags(c: &Client) -> u8 {
    c.loaded.as_ref().unwrap().session.ship().flags
}

fn may_launch(c: &Client) -> bool {
    let buttons = c.buttons();
    buttons
        .iter()
        .any(|b| matches!(b.action, Action::AskLaunch))
}

#[test]
fn a_ship_is_looked_at_and_launched() {
    let f = Fixture::new();
    let mut c = with_ship(&f, [20, 1, 1, 1, 1, 0]);
    // Without the sun it has no chance: there is nothing to press.
    world(&mut c);
    assert!(matches!(c.modal, Some(Modal::ShipView(_))) && !may_launch(&c));
    let said = texts(&c);
    assert!(
        said.contains("Structural: 20 of 39") && said.contains("cannot be launched"),
        "{said}"
    );
    key(&mut c, "Escape");
    assert!(c.modal.is_none());

    let mut c = with_ship(&f, [20, 1, 1, 1, 1, 1]);
    key(&mut c, "F12");
    assert!(texts(&c).contains("Launched now it would arrive in"));
    // Enter alone closes it.
    key(&mut c, "Enter");
    assert!(c.modal.is_none());
    world(&mut c);
    assert!(may_launch(&c));
    c.action(Action::AskLaunch).unwrap();
    let chance = c.loaded.as_ref().unwrap().session.ship_figures().chance;
    assert!(texts(&c).contains(&format!("({chance}% chance of success)")));
    // Who does not choose does not launch, nor who says no; the ship is there again.
    key(&mut c, "Enter");
    assert!(matches!(c.modal, Some(Modal::ShipView(_))));
    c.action(Action::AskLaunch).unwrap();
    c.choice = Some(0);
    key(&mut c, "Enter");
    assert_eq!(flags(&c) & 2, 0);
    c.action(Action::AskLaunch).unwrap();
    c.choice = Some(1);
    key(&mut c, "Enter");
    assert_eq!(flags(&c) & 2, 2, "{}", c.status);
    assert!(texts(&c).contains("under way") && !may_launch(&c));
    key(&mut c, "Escape");
    input(&mut c, Input::Tick);
    let listed = c.chronicle.words_for_tests().join(" ");
    assert!(listed.contains("launch a spaceship"), "{listed}");
}

/// Everybody's ship can be looked at, and only one's own launched.
#[test]
fn other_ships_are_shown_beside_ones_own() {
    let f = Fixture::new();
    let mut c = with_ship(&f, [20, 1, 1, 1, 1, 1]);
    world(&mut c);
    let of = |c: &Client| -> Vec<u8> {
        let buttons = c.buttons().into_iter();
        let civ = |b: Button| match b.action {
            Action::ShipOf(civ) => Some(civ),
            _ => None,
        };
        buttons.filter_map(civ).collect()
    };
    assert!(of(&c).is_empty(), "nobody else has one");
    let session = &mut c.loaded.as_mut().unwrap().session;
    session.edit_world_for_tests(|w, _| {
        w.ai_state.ships[2] = w.ai_state.ships[1];
        w.ai_state.ships[3] = w.ai_state.ships[1];
        w.ai_state.ships[3].parts = [3, 0, 2, 0, 0, 0];
    });
    world(&mut c);
    assert_eq!(of(&c), [1, 2, 3]);
    assert!(may_launch(&c));
    // Theirs would fly as well as ours.
    c.action(Action::ShipOf(2)).unwrap();
    let ships = c.loaded.as_ref().unwrap().session.ships();
    assert!(ships[1].figures.chance > 0);
    assert!(!may_launch(&c));
    c.action(Action::ShipOf(3)).unwrap();
    let said = texts(&c);
    assert!(said.contains("Structural: 3 of 39"), "{said}");
    assert!(
        said.contains("shadows"),
        "what the hull does not carry: {said}"
    );
    assert!(!may_launch(&c));
    assert!(c.action(Action::ShipOf(4)).is_err());
}

#[test]
fn the_ships_words_are_the_installs() {
    let f = Fixture::new();
    fs::write(
        f.rules_root().join("Original/Game.txt"),
        "@COMPONENT\n@title=Which?\n@options\nEngine   (%NUMBER0 now)\nTank (%NUMBER1 now)\n\n@LAUNCH\n@title=Adviser\nReally? (%NUMBER0%% good)\n\nStay.\nGo!\n\n@LAUNCHED\n%STRING0 are off,\nthere in %NUMBER0.\n\n@CENTAURI\n^^In %STRING0 %STRING1 %STRING2 left,\nthere in %STRING3. %STRING4!\n\n",
    )
    .unwrap();
    let mut c = with_ship(&f, [20, 1, 2, 1, 1, 1]);
    c.open_ship_part(9, &[1, 2]);
    let Some(Modal::Ship(asked)) = &c.modal else {
        panic!()
    };
    assert_eq!(asked.title, "Which?");
    let entries: Vec<_> = asked.entries.iter().map(|e| (e.0, e.1.as_str())).collect();
    assert_eq!(entries, [(1, "Engine (1 now)"), (2, "Tank (2 now)")]);
    c.action(Action::AskLaunch).unwrap();
    let Some(Modal::Ship(asked)) = &c.modal else {
        panic!()
    };
    assert!(asked.lines[0].ends_with("% good)"), "{:?}", asked.lines);
    assert_eq!(asked.entries, [(0, "Stay.".into()), (1, "Go!".into())]);
    c.choice = Some(1);
    key(&mut c, "Enter");
    input(&mut c, Input::Tick);
    let listed = c.chronicle.words_for_tests().join(" ");
    assert!(listed.contains(" are off, there in "), "{listed}");
    let told = c.voyage().join(" ");
    assert!(told.starts_with("In A.D. 1990 10,000 "), "{told}");
    assert!(!told.contains(['%', '^']), "{told}");
}

#[test]
fn a_component_is_chosen_in_a_box_that_cannot_be_left() {
    let f = Fixture::new();
    let mut c = with_ship(&f, [20, 1, 1, 1, 1, 1]);
    let unit = c.view().unwrap().units[0];
    let name = engine::player::CityName::new("Cape").unwrap();
    c.order(Command::BeginFound { unit }).unwrap();
    let Some(Decision::Founding { id, .. }) = c.view().unwrap().decision else {
        panic!("a city to name")
    };
    c.order(Command::NameCity { decision: id, name }).unwrap();
    let city = c.view().unwrap().cities[0];
    c.modal = None;
    c.order(Command::Production { city, item: -37 }).unwrap();
    c.action(Action::Buy(city)).unwrap();
    key(&mut c, "Enter");
    assert!(c.modal.is_none(), "{}", c.status);
    c.order(Command::EndTurn).unwrap();
    for _ in 0..200 {
        match c.view().unwrap().decision {
            Some(Decision::Research { .. }) => research(&mut c),
            Some(Decision::ShipPart { .. }) => break,
            _ => {
                c.advancing = true;
                input(&mut c, Input::Tick);
            }
        }
    }
    input(&mut c, Input::Tick);
    for _ in 0..5 {
        if matches!(c.modal, Some(Modal::Ship(_))) {
            break;
        }
        key(&mut c, "Enter");
    }
    assert!(
        texts(&c).contains("Select Spaceship Component"),
        "{}",
        texts(&c)
    );
    assert!(texts(&c).contains("Fuel (1 so far)"));
    let fuel = 2;
    c.choice = Some(fuel);
    key(&mut c, "Enter");
    let session = &c.loaded.as_ref().unwrap().session;
    assert_eq!(session.ship().parts, [20, 1, 2, 1, 1, 1], "{}", c.status);
}

/// The scenario's ship, which its person has from the start.
#[test]
fn installed_el_aurens_begins_with_a_ship() {
    let Some(home) = std::env::var("CIVTOT_HOME").ok() else {
        return;
    };
    if !Path::new(&home).join(EL_AURENS).is_file() {
        return;
    }
    let scratch = tempfile::tempdir().unwrap();
    let mut c = seeded_client(home, scratch.path().join("saves"));
    c.pick_scenario(EL_AURENS).unwrap();
    c.action(Action::Accept).unwrap();
    for _ in 0..60 {
        if c.modal.is_none() {
            break;
        }
        c.choice = c.current_choices().first().map(|e| e.0);
        key(&mut c, "Enter");
    }
    world(&mut c);
    let said = texts(&c);
    println!("{said}");
    let mut sprites = c.frame().draws.into_iter().filter_map(|d| match d {
        Draw::Sprite { sprite, .. } if sprite.ends_with("-ship") => Some(sprite),
        _ => None,
    });
    let sprite = sprites.next().expect("the picture");
    let picture = c.picture(&sprite).expect("which the clients fetch");
    assert_eq!((picture.w, picture.h), (640, 480));
    // Under the names that the scenario's author gave the parts.
    assert_eq!(said.matches(": 3 of 8").count(), 2, "{said}");
    assert!(
        said.contains("Quarrying") && said.contains("Transport"),
        "{said}"
    );
}
