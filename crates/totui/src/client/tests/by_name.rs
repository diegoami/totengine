//! Units by their names, orders that can be given, and answers in sentences.
use super::ten_windows::{apart, Place};
use super::*;
use crate::client::ledger;

/// The Fall of Rome as the West Romans, or nothing without an installation.
fn rome(scratch: &Path) -> Option<Client> {
    let home = std::env::var("CIVTOT_HOME").ok()?;
    let mut c = seeded_client(home, scratch.join("saves"));
    c.pick_scenario("FallRome/ROMFALL.scn").ok()?;
    key(&mut c, "Enter");
    c.view()?;
    Some(c)
}

fn place_of(c: &Client, name: &str) -> (u16, u16) {
    let v = c.view().unwrap();
    let city = v.observation.cities.iter().find(|x| x.name == name);
    city.map(|x| (x.x, x.y)).unwrap()
}

/// A square with many units: three keys in the panel, the last of which leads to them all, each with its picture, home,
/// order and moves; and any of them can be taken in hand.
#[test]
fn all_units_of_a_square_can_be_chosen_by_name() {
    let scratch = tempfile::tempdir().unwrap();
    let Some(mut c) = rome(scratch.path()) else {
        return;
    };
    let at = place_of(&c, "Roma");
    c.moving = false;
    c.inspect = Some(at);
    let v = c.view().unwrap();
    let here = v.observation.units.iter();
    let here: Vec<_> = here
        .filter(|u| u.owner == v.observation.civ && (u.x, u.y) == at)
        .map(|u| u.index)
        .collect();
    assert_eq!(here.len(), 7);
    let keys = c.panel_buttons(&v);
    // As many of them as there is room for, the way to all, and the key of the turn.
    let units = |b: &&Button| matches!(b.action, Action::Unit(_));
    let links = keys.iter();
    let links = links.filter(|b| matches!(b.action, Action::PediaLink(..)));
    assert_eq!(
        keys.iter().filter(units).count(),
        keys.len() - 2 - links.count()
    );
    let named = |b: &Button| b.label.ends_with(" (veteran) · fortified");
    assert!(keys.iter().any(named));
    button(&mut c, "All 7 units here…");
    assert!(matches!(c.modal, Some(Modal::Square { .. })));
    key(&mut c, "Escape");
    c.select_at(at).unwrap();
    assert!(matches!(c.modal, Some(Modal::Units { .. })));
    let said = texts_of(&c);
    assert!(said.contains(&"7 units".to_string()));
    assert!(
        said.contains(&"from Roma · fortified".to_string()),
        "{said:?}"
    );
    assert!(said.contains(&"1 move".to_string()), "{said:?}");
    assert!(!said
        .iter()
        .any(|t| t.contains('#') || t.contains("moves 3")));
    let pictures = c.frame().draws.into_iter();
    let pictures = pictures.filter(
        |d| matches!(d, Draw::Sprite { sprite, w, .. } if sprite.starts_with("unit-") && *w == 36.),
    );
    assert_eq!(pictures.count(), 7);
    let last = *here.last().unwrap() as i32;
    for _ in 0..7 {
        key(&mut c, "ArrowDown");
    }
    assert_eq!(c.choice, Some(last));
    key(&mut c, "Enter");
    assert_eq!(c.active.map(|e| e.slot as i32), Some(last));
}

/// Thirty units on one square: every page fits, and the words lie apart.
#[test]
fn a_large_stack_has_pages() {
    let f = Fixture::new();
    let mut c = f.client();
    start(&mut c);
    let session = &mut c.loaded.as_mut().unwrap().session;
    session.edit_world_for_tests(|w, _| {
        for i in 0..30 {
            let mut unit = w.units[0].clone();
            unit.id = 900 + i;
            unit.damage = i as u8 % 9;
            w.units.push(unit);
        }
    });
    c.refresh();
    let at = c.active_position().unwrap();
    c.select_at(at).unwrap();
    let all = c.current_choices().len();
    assert!(all >= 31);
    let mut seen = 0;
    for page in 0..all.div_ceil(units::STACK_ROWS) {
        c.page = page;
        let draws = c.frame().draws;
        let box_ = |d: &Draw| matches!(d, Draw::Rect { x, y, w, .. } if (*x, *y, *w) == (180., 105., 664.));
        let from = draws.iter().position(box_).unwrap();
        let mut texts: Vec<(Place, String)> = Vec::new();
        for d in &draws[from..] {
            if let Draw::Text {
                x, y, text, size, ..
            } = d
            {
                if *y == 744. || *y < chrome::MENU_H {
                    continue;
                }
                let s = f64::from(*size);
                let place = (*x, *y + s * 0.15, ledger::width(text, *size), s * 0.95);
                assert!(
                    place.0 + place.2 <= 840. && place.1 + place.3 <= 655.,
                    "{text}"
                );
                for (other, said) in &texts {
                    assert!(apart(place, *other), "\"{text}\" on \"{said}\"");
                }
                texts.push((place, text.clone()));
            }
        }
        let rows = c.buttons().into_iter();
        seen += rows
            .filter(|b| matches!(b.action, Action::Choose(_)))
            .count();
    }
    assert_eq!(seen, all);
}

fn capital_line(order: &str, home: &str) -> String {
    let (first, rest) = order.split_at(1);
    format!("{}{rest} · from {home}", first.to_uppercase())
}

/// The panel tells the home city and the order of the unit in hand.
#[test]
fn the_panel_tells_the_home_city() {
    let scratch = tempfile::tempdir().unwrap();
    let Some(mut c) = rome(scratch.path()) else {
        return;
    };
    let v = c.view().unwrap();
    let unit = c.active.unwrap();
    let words = c.unit_words(&v, unit.slot).unwrap();
    let home = words.home.clone().unwrap();
    c.stage_w = 1365.;
    let told = capital_line(&words.order, &home);
    assert!(texts_of(&c).contains(&told), "{told}: {:?}", texts_of(&c));
    key(&mut c, "v");
    let said = texts_of(&c);
    assert!(said.contains(&told), "{told}: {said:?}");
    assert!(!said.iter().any(|t| t.contains('#')), "{said:?}");
}

/// The Orders menu greys what the unit in hand cannot do and says why, and what it offers is not refused.
#[test]
fn the_orders_menu_offers_what_the_unit_can_do() {
    let f = Fixture::new();
    let mut c = f.client();
    start(&mut c);
    let state = |c: &Client, name: &str| {
        let items = c.menu_items(3);
        let item = items.into_iter().find(|i| i.label == name).unwrap();
        item.action.map(|_| ())
    };
    // The first unit is a settler.
    assert!(state(&c, "Build New City").is_ok());
    for (name, why) in [
        ("Paradrop", "Only paratroopers can be dropped."),
        ("Unload", "Nobody sleeps aboard here."),
        ("Clean Up Pollution", "There is no pollution here."),
        ("Airlift", "The unit is not in a city."),
    ] {
        assert_eq!(state(&c, name), Err(why), "{name}");
    }
    assert!(state(&c, "Go Home To Nearest City").is_ok());
    founding(&mut c);
    add_supported_unit(&mut c);
    let session = &mut c.loaded.as_mut().unwrap().session;
    let mut soldier = 0;
    session.edit_world_for_tests(|w, rules| {
        let kinds = 0..rules.unit_types();
        soldier = kinds
            .clone()
            .find(|&k| rules.unit_role(k) == Some(1))
            .unwrap();
        w.units.last_mut().unwrap().type_id = soldier as u8;
    });
    c.refresh();
    let v = c.view().unwrap();
    c.active = v.units.last().copied();
    let settlers = "Only settlers and engineers work on the ground.";
    for name in ["Build Road", "Build Mines", "Build Fortress", "Transform"] {
        assert_eq!(state(&c, name), Err(settlers), "{name}");
    }
    // It stands in the city, where the row has its other name.
    let labels: Vec<_> = c.menu_items(3).into_iter().map(|i| i.label).collect();
    assert!(!labels.iter().any(|l| l == "Build New City"), "{labels:?}");
    assert!(state(&c, "Join City").is_err());
    for name in ["Fortify", "Sleep", "Disband", "Set Home City"] {
        assert_eq!(state(&c, name), Ok(()), "{name}");
    }
    // A greyed entry says why at the bottom and changes nothing.
    let before = c.checkpoint().unwrap();
    let row = c.menu_items(3).iter().position(|i| i.label == "Build Road");
    let _ = c.menu_item(3, row.unwrap()).map_err(|why| c.status = why);
    assert_eq!(c.feedback(), settlers);
    assert_eq!(c.checkpoint().unwrap(), before);
}

/// Whatever the menu offers a unit of each kind, the engine takes; whatever it greys, the engine refuses: tried with every
/// kind of unit in a city, in the open and at sea, for the orders that the engine answers at once.
#[test]
fn the_menu_and_the_engine_agree() {
    let scratch = tempfile::tempdir().unwrap();
    let Some(mut c) = rome(scratch.path()) else {
        return;
    };
    let text = c.checkpoint().unwrap();
    let v = c.view().unwrap();
    let mut kinds = std::collections::BTreeMap::new();
    let cities: Vec<_> = v.observation.cities.iter().map(|k| (k.x, k.y)).collect();
    for u in &v.observation.units {
        if u.owner == v.observation.civ {
            let inside = cities.contains(&(u.x, u.y));
            kinds.entry((u.type_id, inside)).or_insert(u.index);
        }
    }
    assert!(kinds.len() > 8, "{kinds:?}");
    let (mut taken, mut refused) = (0, 0);
    // Each unit gets one order, and the game begins anew for the next.
    let origin = engine::human::HumanSession::checkpoint_scenario(&text).unwrap();
    for name in ["Fortify", "Sleep", "Build Road", "Build Fortress"] {
        c.restore_scenario(&origin, &text).unwrap();
        for (&(kind, inside), &slot) in &kinds {
            c.modal = None;
            c.refresh();
            let v = c.view().unwrap();
            let unit = v.units.iter().copied().find(|e| e.slot == slot).unwrap();
            c.active = Some(unit);
            c.moving = true;
            let items = c.menu_items(3);
            let item = items.into_iter().find(|i| i.label == name).unwrap();
            let command = match name {
                "Fortify" => Command::Fortify { unit },
                "Sleep" => Command::Sentry { unit },
                "Build Road" => Command::TerrainJob { unit, job: 5 },
                _ => Command::TerrainJob { unit, job: 4 },
            };
            let done = c.order(command);
            let whose = format!("{name}, kind {kind}, in a city: {inside}: {done:?}");
            let ok = done.is_ok() && !c.status.starts_with("rejected");
            assert_eq!(item.action.is_ok(), ok, "{whose}, {}", c.status);
            if ok {
                taken += 1;
            } else {
                refused += 1;
            }
        }
    }
    assert!(taken > 5 && refused > 5, "{taken} {refused}");
}

/// Letters lead to a city in the lists of cities; Backspace takes one back, and one that leads nowhere is not taken.
#[test]
fn typing_goes_to_the_city() {
    let scratch = tempfile::tempdir().unwrap();
    let Some(mut c) = rome(scratch.path()) else {
        return;
    };
    c.action(Action::FindCity).unwrap();
    let chosen = |c: &Client| {
        let rows = c.current_choices();
        rows.into_iter()
            .find(|r| Some(r.0) == c.choice)
            .map(|r| r.1)
            .unwrap_or_default()
    };
    for letter in ["r", "o", "m", "a"] {
        key(&mut c, letter);
    }
    assert!(chosen(&c).starts_with("Roma"), "{}", chosen(&c));
    let row = c.buttons()[c.focus_button].label.clone();
    assert!(row.contains("● Roma"), "{row}");
    key(&mut c, "q");
    assert!(chosen(&c).starts_with("Roma"));
    assert!(texts_of(&c)
        .iter()
        .any(|t| t.starts_with("You typed: roma ·")));
    for _ in 0..4 {
        key(&mut c, "Backspace");
    }
    key(&mut c, "Shift+l");
    key(&mut c, "o");
    key(&mut c, "n");
    assert!(chosen(&c).starts_with("Lon"), "{}", chosen(&c));
    key(&mut c, "Enter");
    assert!(c.modal.is_none(), "{}", c.status);
    assert!(
        texts_of(&c).contains(&"Londinium · 4".to_string()),
        "in sight"
    );
}

/// What a player reads at the bottom after orders that went well and orders that did not.
#[test]
fn answers_are_sentences() {
    let f = Fixture::new();
    let mut c = f.client();
    start(&mut c);
    for (raw, said) in [
        ("rejected move_refused", "The unit cannot go there"),
        ("not adjacent", "That square is not beside the unit."),
        ("unloaded -", "Nobody sleeps aboard here"),
        ("goto-set", "The unit is on its way"),
        (
            "disbanded 15",
            "The unit is disbanded; the city gains 15 shields.",
        ),
        ("occupied 3 1", "The city is destroyed."),
        ("Unit selection changed", "Something has changed"),
    ] {
        c.status = raw.into();
        assert!(c.feedback().starts_with(said), "{raw}: {}", c.feedback());
        assert!(texts_of(&c).iter().any(|t| t.starts_with(said)), "{raw}");
    }
}

/// Giving up is told as what it is, and a choice that waits stands beside the unit's name, not on it.
#[test]
fn the_panel_words_the_end_and_waiting_choices() {
    let f = Fixture::new();
    let mut c = f.client();
    start(&mut c);
    key(&mut c, "b");
    assert!(matches!(c.modal, Some(Modal::Name)));
    let modal = c.modal.take();
    let places: Vec<(f64, f64, String)> = c
        .frame()
        .draws
        .into_iter()
        .filter_map(|d| match d {
            Draw::Text { x, y, text, .. } if y < chrome::BAND_H + chrome::MENU_H => {
                Some((x, y, text))
            }
            _ => None,
        })
        .collect();
    let waits = places
        .iter()
        .find(|p| p.2 == "A choice waits for you")
        .unwrap();
    for p in places
        .iter()
        .filter(|p| p.2 != waits.2 && (p.1 - waits.1).abs() < 12.)
    {
        let end = |p: &(f64, f64, String)| p.0 + ledger::width(&p.2, style::TYPE_SMALL);
        assert!(end(p) <= waits.0 || end(waits) <= p.0, "{p:?} on {waits:?}");
    }
    c.modal = modal;
    key(&mut c, "Escape");
    c.order(Command::Retire).unwrap();
    c.modal = None;
    assert!(texts_of(&c).contains(&"Game over: you have retired".to_string()));
}
