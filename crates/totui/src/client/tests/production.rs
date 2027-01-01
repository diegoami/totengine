//! Choosing what to build: the list, where it begins, what it offers, and the city that has just been founded.
use super::ten_windows::{apart, in_every_scenario, Place};
use super::*;
use crate::client::{figures, ledger, production};

/// What is wrong in the open box: words that leave it or lie on others, and keys on keys or without their words.
fn words_together(c: &Client) -> Vec<String> {
    let mut wrong = Vec::new();
    let dx = c.dx();
    let (x, w) = production::ACROSS;
    let window = (x + dx, production::DOWN.0, w, production::DOWN.1);
    let begins =
        |d: &Draw| matches!(d, Draw::Rect { x, y, w, h, .. } if (*x, *y, *w, *h) == window);
    let draws = c.frame().draws;
    let from = draws.iter().position(begins).expect("the list is open");
    let mut texts: Vec<(Place, &str)> = Vec::new();
    for d in &draws[from..] {
        let Draw::Text {
            x, y, text, size, ..
        } = d
        else {
            continue;
        };
        if *y == 744. || *y < chrome::MENU_H {
            continue;
        }
        let s = f64::from(*size);
        let place = (*x, *y + s * 0.15, ledger::width(text, *size), s * 0.95);
        let inside = place.0 >= window.0
            && place.0 + place.2 <= window.0 + window.2 - 4.
            && place.1 + place.3 <= window.1 + window.3;
        if !inside {
            wrong.push(format!("\"{text}\" leaves the box: {place:?}"));
        }
        let on = texts.iter().filter(|(other, _)| !apart(place, *other));
        wrong.extend(on.map(|(_, said)| format!("\"{text}\" on \"{said}\"")));
        texts.push((place, text));
    }
    let buttons = c.buttons();
    let buttons: Vec<_> = (buttons.iter())
        .filter(|b| !matches!(b.action, Action::Menu(_)))
        .collect();
    for (i, b) in buttons.iter().enumerate() {
        if !texts.iter().any(|t| t.1 == b.label) {
            wrong.push(format!("the key {} without its words", b.label));
        }
        for other in &buttons[..i] {
            let (one, two) = ((b.x, b.y, b.w, b.h), (other.x, other.y, other.w, other.h));
            if !apart(one, two) {
                wrong.push(format!("[{}] on [{}]", b.label, other.label));
            }
        }
    }
    wrong
}

/// The lists of the first cities, each page of them, and of the first one while it builds the unit with the longest figures.
fn look_at_lists(c: &mut Client, whose: &str, wrong: &mut Vec<String>) {
    c.modal = None;
    let v = c.view().unwrap();
    for (i, &city) in v.cities.iter().enumerate().take(8) {
        let width = [1024, 1792][i % 2];
        let fullscreen = false;
        input(
            c,
            Input::Display {
                width,
                fullscreen,
                tall: 768.,
            },
        );
        c.modal = None;
        c.action(Action::Production(city)).unwrap();
        let rows = c.current_choices();
        for page in 0..rows.len().div_ceil(production::PAGE) {
            c.page = page;
            let found = words_together(c).into_iter();
            wrong.extend(found.map(|w| format!("{whose}, city {}, page {page}: {w}", city.slot)));
        }
    }
    let Some(&city) = v.cities.first() else {
        return;
    };
    c.modal = None;
    c.action(Action::Production(city)).unwrap();
    let rules = c.loaded.as_ref().unwrap().session.rules_in_force().clone();
    let long = |item: &i8| {
        let figures = engine::scripts::unit_in_item(*item);
        figures.map_or(0., |u| {
            ledger::width(&figures::unit_figures(&rules, u), style::TYPE_SMALL) * 10.
        }) as u32
    };
    let rows = c.production_rows(&v, city);
    let Some(longest) = rows.into_iter().max_by_key(long) else {
        return;
    };
    let session = &mut c.loaded.as_mut().unwrap().session;
    session.edit_world_for_tests(|w, _| w.cities[city.slot].building = longest);
    c.refresh();
    c.modal = None;
    c.action(Action::Production(city)).unwrap();
    let built = texts_of(c).contains(&"being built".to_string());
    assert!(built, "{whose}: {longest}");
    let found = words_together(c).into_iter();
    wrong.extend(found.map(|w| format!("{whose}, building {longest}: {w}")));
}

#[test]
fn the_list_of_production_fits_in_every_installed_scenario() {
    let wrong = std::sync::Mutex::new(Vec::new());
    in_every_scenario(|c, whose| {
        let mut here = Vec::new();
        look_at_lists(c, whose, &mut here);
        wrong.lock().unwrap().extend(here);
    });
    let wrong = wrong.into_inner().unwrap();
    assert!(wrong.is_empty(), "{}:\n{}", wrong.len(), wrong.join("\n"));
}

/// A unit with a name and figures as long as can be: the name is cut, and "being built" stands between the two.
#[test]
fn long_names_and_long_figures_leave_room_for_what_is_built() {
    let f = Fixture::new();
    let file = f.0.join("Rules.txt");
    let rules = fs::read_to_string(&file).unwrap();
    let long = "Guards of the innermost palace and of all its gates";
    let (before, after) = (
        "Guards, nil, 0, 1., 0, 1a, 2d, 1h, 1f,",
        format!("{long}, nil, 0, 99., 0, 99a, 99d, 99h, 99f,"),
    );
    assert!(rules.contains(before));
    fs::write(&file, rules.replace(before, &after)).unwrap();
    let mut c = f.client();
    start(&mut c);
    founding(&mut c);
    let city = c.view().unwrap().cities[0];
    let session = &mut c.loaded.as_mut().unwrap().session;
    session.edit_world_for_tests(|w, _| w.cities[0].building = 2);
    c.refresh();
    c.action(Action::Production(city)).unwrap();
    let said = texts_of(&c);
    assert!(said.contains(&"being built".to_string()));
    assert!(said.iter().any(|t| t.starts_with("ADM 99/99/99")));
    assert!(said
        .iter()
        .any(|t| t.starts_with("● Guards of") && t.ends_with('…')));
    assert_eq!(words_together(&c), [""; 0]);
}

/// It begins at what is built now, on its page, marked and in focus; and Enter there changes nothing but closes it.
#[test]
fn the_list_begins_at_what_is_built_now() {
    let f = Fixture::new();
    let mut c = f.client();
    start(&mut c);
    founding(&mut c);
    let city = c.view().unwrap().cities[0];
    let last = *c.production_rows(&c.view().unwrap(), city).last().unwrap();
    let session = &mut c.loaded.as_mut().unwrap().session;
    session.edit_world_for_tests(|w, _| w.cities[0].building = last);
    c.refresh();
    c.action(Action::Production(city)).unwrap();
    assert_eq!(c.choice, Some(i32::from(last)));
    let rows = c.current_choices();
    assert!(
        rows.len() > production::PAGE,
        "a list of more than one page"
    );
    assert_eq!(c.page, (rows.len() - 1) / production::PAGE);
    let focus = c.buttons()[c.focus_button].label.clone();
    assert_eq!(focus, format!("● {}", c.item_name(last)));
    assert!(texts_of(&c).contains(&"being built".to_string()));
    // Units, then improvements, then wonders, each by its number.
    let kinds: Vec<i32> = rows.iter().map(|r| r.0).collect();
    let units = kinds.iter().take_while(|&&i| i >= 0).count();
    assert!(units > 0 && kinds[..units].is_sorted());
    assert!(kinds[units..].iter().all(|&i| i < 0));
    assert!(kinds[units..].iter().rev().is_sorted());
    let before = c.view().unwrap().city_production[0].clone();
    key(&mut c, "Enter");
    assert!(c.modal.is_none());
    assert_eq!(c.view().unwrap().city_production[0], before);
}

/// The Civilopedia explains the chosen thing, and closing it comes back to the same row.
#[test]
fn a_key_explains_what_can_be_built() {
    let f = Fixture::new();
    let mut c = f.client();
    start(&mut c);
    founding(&mut c);
    let city = c.view().unwrap().cities[0];
    c.action(Action::Production(city)).unwrap();
    let rows = c.current_choices();
    for item in [rows[0].0, rows.iter().find(|r| r.0 < 0).unwrap().0] {
        c.action(Action::Production(city)).unwrap();
        c.action(Action::Choose(item)).unwrap();
        key(&mut c, "h");
        let name = c.item_name(item as i8);
        assert!(matches!(c.modal, Some(Modal::Pedia { reading: true, .. })));
        assert!(
            texts_of(&c).iter().any(|t| t.trim() == name.trim()),
            "{name}"
        );
        key(&mut c, "Escape");
        assert!(matches!(c.modal, Some(Modal::Production { .. })));
        assert_eq!(c.choice, Some(item));
    }
}

/// Ships are offered by the sea and only there, and aircraft anywhere.
#[test]
fn ships_are_offered_by_the_sea() {
    let home = std::env::var("CIVTOT_HOME");
    let Ok(home) = home else { return };
    let scratch = tempfile::tempdir().unwrap();
    let mut c = seeded_client(home, scratch.path().join("saves"));
    if c.pick_scenario("FallRome/ROMFALL.scn").is_err() {
        return;
    }
    key(&mut c, "Enter");
    let v = c.view().unwrap();
    let rules = c.loaded.as_ref().unwrap().session.rules_in_force().clone();
    let ships = |name: &str| {
        let city = v.observation.cities.iter().find(|x| x.name == name);
        let city = v.cities.iter().find(|e| e.slot == city.unwrap().index);
        let rows = c.production_rows(&v, *city.unwrap());
        let sea = |i: &&i8| {
            let unit = engine::scripts::unit_in_item(**i);
            unit.is_some_and(|u| rules.unit_domain(u) == Some(2))
        };
        rows.iter().filter(sea).count()
    };
    assert!(ships("Carthago") > 0);
    assert_eq!(ships("Augustodunum"), 0);
}

/// Whoever founds a city sees its window at once, with what it has begun to build, and Esc leads back to the map.
#[test]
fn a_new_city_opens_its_window() {
    let f = Fixture::new();
    let mut c = f.client();
    start(&mut c);
    key(&mut c, "b");
    edit(&mut c, "Athena");
    key(&mut c, "Enter");
    assert!(c.city_open && c.modal.is_none(), "{}", c.status);
    let said = texts_of(&c);
    assert!(said.contains(&"Athena".to_string()));
    assert!(said.contains(&"Currently producing:".to_string()));
    button(&mut c, "Choose production");
    assert!(c.choice.is_some());
    key(&mut c, "Escape");
    key(&mut c, "Escape");
    assert!(!c.city_open && c.map_surface(), "{}", c.status);
}
