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

#[test]
fn a_ship_is_looked_at_and_launched() {
    let f = Fixture::new();
    let mut c = with_ship(&f, [20, 1, 1, 1, 1, 0]);
    // Without the sun it has no chance: there is nothing to press.
    world(&mut c);
    assert!(c.asks() && c.current_choices().is_empty());
    let said = texts(&c);
    assert!(
        said.contains("Structurals 20 of 39") && said.contains("cannot be launched"),
        "{said}"
    );
    key(&mut c, "Escape");
    assert!(c.modal.is_none());

    let mut c = with_ship(&f, [20, 1, 1, 1, 1, 1]);
    world(&mut c);
    assert!(texts(&c).contains("Launched now it would arrive in"));
    // Enter alone launches nothing.
    key(&mut c, "Enter");
    assert_eq!(c.loaded.as_ref().unwrap().session.ship().flags & 2, 0);
    world(&mut c);
    c.choice = Some(1);
    key(&mut c, "Enter");
    assert_eq!(
        c.loaded.as_ref().unwrap().session.ship().flags & 2,
        2,
        "{}",
        c.status
    );
    input(&mut c, Input::Tick);
    let listed = c.chronicle.words_for_tests().join(" ");
    assert!(listed.contains("spaceship is launched"), "{listed}");
    world(&mut c);
    assert!(texts(&c).contains("under way") && c.current_choices().is_empty());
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
    assert!(
        said.contains("Propulsion 3 of 8") && said.contains("Fuel 3 of 8"),
        "{said}"
    );
}
