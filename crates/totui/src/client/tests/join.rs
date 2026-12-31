//! Settlers join a city with B.
use super::*;

/// The founder's second unit stands in the new city, of this size.
fn settled(f: &Fixture, size: u16) -> (Client, Entity) {
    let mut c = f.client();
    start(&mut c);
    founding(&mut c);
    c.modal = None;
    let session = &mut c.loaded.as_mut().unwrap().session;
    let mut slot = 0;
    session.edit_world_for_tests(|w, _| {
        let (at, civ) = ((w.cities[0].x, w.cities[0].y), w.cities[0].owner as u8 & 15);
        w.cities[0].size = size;
        slot = 0;
        let u = &mut w.units[slot];
        u.id = 900;
        (u.type_id, u.owner, u.x, u.y, u.moves_left) = (0, civ, at.0, at.1, 3);
        // Other settlers, or a civ without a city would be gone with these.
        let other = engine::Unit {
            id: 901,
            type_id: 0,
            ..w.units[slot].clone()
        };
        w.units[1] = other;
    });
    c.refresh();
    let units = c.view().unwrap().units;
    let unit = units.into_iter().find(|e| e.slot == slot).unwrap();
    (c.active, c.moving) = (Some(unit), true);
    (c, unit)
}

fn fixture() -> Fixture {
    let f = Fixture::new();
    // The fixture's Rules have an aqueduct from size 1 on.
    let path = f.rules_root().join("Rules.txt");
    let rules = fs::read_to_string(&path).unwrap();
    let from = "16 ; authored empire setting\n1\n";
    assert!(rules.contains(from));
    fs::write(
        path,
        rules.replace(from, "16 ; authored empire setting\n8\n"),
    )
    .unwrap();
    f
}

fn size(c: &Client) -> u16 {
    c.view().unwrap().observation.cities[0].size
}

#[test]
fn b_in_a_city_joins_it_at_once() {
    let f = fixture();
    let (mut c, unit) = settled(&f, 7);
    let labels: Vec<_> = c.menu_items(3).into_iter().map(|i| i.label).collect();
    assert!(labels.iter().any(|l| l.contains("Join City")), "{labels:?}");
    key(&mut c, "b");
    assert!(c.modal.is_none(), "no question");
    assert_eq!(size(&c), 8);
    assert!(!c.view().unwrap().units.contains(&unit));
    let words = "Our settlers join Athena, which has size 8 now.";
    assert!(texts_of(&c).iter().any(|t| t == words), "{}", c.status);
    // Outside of one it is about a new city.
    let mut c = f.client();
    start(&mut c);
    let labels: Vec<_> = c.menu_items(3).into_iter().map(|i| i.label).collect();
    assert!(
        labels.iter().any(|l| l.contains("Build New City")),
        "{labels:?}"
    );
}

#[test]
fn a_city_that_needs_an_aqueduct_takes_no_settlers() {
    let f = fixture();
    let (mut c, unit) = settled(&f, 8);
    key(&mut c, "b");
    let seen = texts_of(&c).join(" ");
    assert!(seen.contains("larger than 8."), "{seen}");
    assert_eq!(size(&c), 8);
    key(&mut c, "Enter");
    assert!(c.modal.is_none() && c.view().unwrap().units.contains(&unit));
    // The installation's words, where it has them.
    fs::write(
        f.rules_root().join("Original/Game.txt"),
        "@ONLY10\n@title=Civ Rules: Cities\nNot used\nbeyond %NUMBER0.\n\n",
    )
    .unwrap();
    let (mut c, _) = settled(&f, 9);
    key(&mut c, "b");
    assert!(texts_of(&c).iter().any(|t| t == "Not used beyond 8."));
}

#[test]
fn a_city_of_others_is_asked_for() {
    let f = fixture();
    let (mut c, unit) = settled(&f, 3);
    let session = &mut c.loaded.as_mut().unwrap().session;
    session.edit_world_for_tests(|w, _| w.cities[0].owner = 2);
    c.refresh();
    (c.active, c.moving) = (Some(unit), true);
    key(&mut c, "b");
    let seen = texts_of(&c).join(" ");
    assert!(seen.contains("This city is not ours."), "{seen}");
    key(&mut c, "Escape");
    assert_eq!(size(&c), 3);
    // What the news say of a city that was changed by hand.
    c.modal = None;
    (c.active, c.moving) = (Some(unit), true);
    key(&mut c, "b");
    key(&mut c, "Enter");
    assert_eq!(size(&c), 4, "{}", c.status);
    assert!(!c.view().unwrap().units.contains(&unit));
}
