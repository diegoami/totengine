//! Who is who on a person's own map.
use super::super::watch::color;
use super::*;

/// Drawn units by slot, and the rectangles' colours.
fn drawn(c: &Client) -> (Vec<usize>, Vec<String>) {
    let (mut units, mut colours) = (Vec::new(), Vec::new());
    for d in c.frame().draws {
        match d {
            Draw::UnitSprite { unit, .. } => units.push(unit),
            Draw::Rect { color, .. } => colours.push(color),
            _ => {}
        }
    }
    (units, colours)
}

fn says(c: &Client, words: &str) -> bool {
    (c.frame().draws.iter()).any(|d| matches!(d, Draw::Text { text, .. } if text == words))
}

#[test]
fn a_city_stands_over_its_garrison_with_size_and_plate() {
    let f = Fixture::new();
    let mut c = f.client();
    start(&mut c);
    founding(&mut c);
    let v = c.view().unwrap();
    let city = v.observation.cities[0].clone();
    let here = |v: &HumanView| -> Vec<usize> {
        let units = v.observation.units.iter();
        let there = units.filter(|u| (u.x, u.y) == (city.x, city.y));
        there.map(|u| u.index).collect()
    };
    c.center_on(city.x, city.y);
    // The founder is used up: two others make a garrison.
    let session = &mut c.loaded.as_mut().unwrap().session;
    session.edit_world_for_tests(|w, _| {
        let units = w.units.iter_mut().filter(|u| u.id != 0);
        for u in units.take(2) {
            (u.owner, u.x, u.y) = (city.owner, city.x, city.y);
        }
    });
    c.refresh();
    c.active = None;
    let v = c.view().unwrap();
    let garrison = here(&v);
    assert_eq!(garrison.len(), 2);
    let (units, colours) = drawn(&c);
    assert!(units.iter().all(|u| !garrison.contains(u)), "{units:?}");
    assert!(says(&c, &format!("{} · {}", city.name, garrison.len())));
    assert!(says(&c, &city.size.to_string()));
    assert!(colours.iter().any(|k| k == color(city.owner)));
    // The one that waits for its order is seen, and only it.
    c.active = v.units.iter().copied().find(|e| garrison.contains(&e.slot));
    let active = c.active.unwrap().slot;
    let (units, _) = drawn(&c);
    let seen: Vec<_> = units.iter().filter(|u| garrison.contains(u)).collect();
    assert_eq!(seen, [&active]);
}

#[test]
fn a_shield_has_the_letter_of_the_orders_and_the_civs_one_colour() {
    let f = Fixture::new();
    let mut c = f.client();
    start(&mut c);
    let v = c.view().unwrap();
    let unit = v.units[0];
    let me = v.observation.civ;
    let session = &mut c.loaded.as_mut().unwrap().session;
    session.edit_world_for_tests(|w, _| w.units[unit.slot].orders = 3);
    c.refresh();
    let u = v.observation.units.iter().find(|u| u.index == unit.slot);
    let u = u.unwrap();
    c.center_on(u.x, u.y);
    assert!(says(&c, "S"));
    assert!(drawn(&c).1.iter().any(|k| k == color(me)));
    // As in a watched game, not the overview's old ones; and the barbarians' black is light there.
    assert_eq!(chrome::civ_color(me), color(me));
    assert_ne!(chrome::civ_color(0), color(0));
    // Where the letters would be too small there are none, and the shield stays.
    c.zoom = 0.25;
    c.center_on(u.x, u.y);
    assert!(!says(&c, "S"));
    assert!(drawn(&c).1.iter().any(|k| k == color(me)));
}

/// The underlined letter of an entry picks it while its menu is open; an order keeps its own key. No menu has a letter
/// twice.
#[test]
fn an_underlined_letter_picks_its_entry() {
    let f = Fixture::new();
    let mut c = f.client();
    start(&mut c);
    founding(&mut c);
    for (m, menu) in chrome::MENUS.iter().enumerate() {
        let letters: Vec<char> = (c.menu_items(m).iter())
            .filter_map(|i| i.label.chars().nth(i.letter?))
            .map(|c| c.to_ascii_lowercase())
            .collect();
        let once: std::collections::BTreeSet<_> = letters.iter().collect();
        // Fortress and Fortify have one key, as in the original.
        let twice = usize::from(*menu == "Orders");
        assert_eq!(once.len() + twice, letters.len(), "{menu}: {letters:?}");
    }
    key(&mut c, "F10");
    key(&mut c, "ArrowRight");
    key(&mut c, "t");
    assert!(c.menu.is_none() && matches!(c.modal, Some(Modal::Rates { .. })));
    key(&mut c, "Escape");
    // The lines between kinds of entries move the rows, and a click still finds its own.
    c.menu = Some(4);
    let row = |c: &Client, label: &str| {
        let buttons = c.buttons();
        let b = buttons.iter().find(|b| b.label == label).unwrap();
        (b.x + 20., b.y + 4.)
    };
    let (foreign, attitude) = (row(&c, "Foreign Minister"), row(&c, "Attitude Advisor"));
    assert!(attitude.1 - foreign.1 > 30., "{foreign:?} {attitude:?}");
    let (x, y) = foreign;
    input(&mut c, Input::Click { x, y });
    assert!(matches!(c.modal, Some(Modal::Contacts)), "{}", c.status);
}

#[test]
fn a_title_says_whose_game_it_is_and_when() {
    let f = Fixture::new();
    let mut c = f.client();
    start(&mut c);
    let line = |c: &Client| {
        let mut draws = Vec::new();
        c.menu_bar_draw(
            &mut draws,
            "ToT Engine — ROMFALL · West Romans: Dec 429, turn 0 of 111",
        );
        let text = draws.into_iter().find_map(|d| match d {
            Draw::Text { text, .. } => Some(text),
            _ => None,
        });
        text.unwrap()
    };
    c.stage_w = 1365.;
    assert_eq!(line(&c), "ROMFALL · West Romans: Dec 429, turn 0 of 111");
    let mut before = usize::MAX;
    let mut seen = Vec::new();
    for width in (700..1100).rev().step_by(4) {
        c.stage_w = f64::from(width);
        let now = line(&c);
        assert!(now.chars().count() <= before, "{now}");
        before = now.chars().count();
        if seen.last() != Some(&now) {
            seen.push(now);
        }
    }
    let order = [
        "ROMFALL · West Romans: Dec 429, turn 0",
        "West Romans: Dec 429, turn 0",
        "West Romans: Dec 429",
        "West Romans",
    ];
    let cut: Vec<_> = seen
        .iter()
        .filter(|s| order.contains(&s.as_str()))
        .collect();
    assert_eq!(cut, order, "{seen:?}");
}

/// " of " in a leader's name is no count of turns.
#[test]
fn a_leaders_name_is_not_cut_in_the_middle() {
    let f = Fixture::new();
    let mut c = f.client();
    start(&mut c);
    for width in (700..1100).rev().step_by(4) {
        c.stage_w = f64::from(width);
        let mut draws = Vec::new();
        c.menu_bar_draw(&mut draws, "Ann of the Hill: 4000 B.C., turn 1");
        let line = draws.into_iter().find_map(|d| match d {
            Draw::Text { text, .. } => Some(text),
            _ => None,
        });
        let line = line.unwrap();
        assert!(
            line.starts_with("Ann of the Hill") || line.ends_with('…'),
            "{line}"
        );
    }
}
