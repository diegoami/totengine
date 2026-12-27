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
