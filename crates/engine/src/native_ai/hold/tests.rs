use super::super::tests::{city_at, stage, turn, GUARD, RIDER, SETTLER, WALL};
use super::*;
use crate::character::Sheet;
use crate::goto::GOTO;
use crate::unit_orders::NONE;

/// Civ 2 with this setting; its first city, at (20, 10), is an objective that counts three.
fn set(means: &str, units: &[(u8, u8, u16, u16)]) -> (WorldState, Rules) {
    let (mut w, rules) = stage(units);
    city_at(&mut w, (20, 10), 2);
    w.cities[0].flags |= MAJOR;
    let sheet = format!("character-1\nscenario 0000000000000000\n2 hold {means}");
    w.cast = Sheet::parse(&sheet).unwrap().cast;
    w.begin_native_units(&rules, 2);
    (w, rules)
}

fn posts(w: &WorldState) -> Vec<usize> {
    let posts = &w.native_ai.as_ref().unwrap().posts;
    posts.iter().map(|p| p.0).collect()
}

const GARRISON: [(u8, u8, u16, u16); 5] = [
    (RIDER, 2, 20, 10),
    (GUARD, 2, 20, 10),
    (SETTLER, 2, 20, 10),
    (WALL, 2, 20, 10),
    (GUARD, 2, 20, 10),
];

#[test]
fn the_best_defenders_stay() {
    let (mut w, rules) = set("0 2 stay", &GARRISON);
    assert_eq!(posts(&w), [3, 1]);
    // A veteran goes before others of its type, a wounded one after them.
    w.units[4].veteran = true;
    w.hold_cities(&rules, 2);
    assert_eq!(posts(&w), [3, 4]);
    (w.units[4].veteran, w.units[1].damage) = (false, 3);
    (w.units[4].orders, w.units[4].goto) = (GOTO, Some((30, 10)));
    w.units[3].orders = FORTIFIED;
    w.hold_cities(&rules, 2);
    assert_eq!(posts(&w), [3, 4]);
    let orders = |unit: usize| (w.units[unit].orders, w.units[unit].goto);
    assert_eq!(
        (orders(3), orders(4)),
        ((FORTIFIED, None), (FORTIFYING, None))
    );
    // All soldiers, if so many are wanted; no Settlers.
    w.cast = Sheet::parse("character-1\nscenario 0000000000000000\n2 hold 0 9 stay")
        .unwrap()
        .cast;
    w.hold_cities(&rules, 2);
    assert_eq!(posts(&w), [3, 4, 1, 0]);
    // The loop passes them by, and its other units have their visits.
    let mut run = Vec::new();
    while let Some(unit) = w.next_native_unit(&rules, 2) {
        run.push(unit);
        w.units[unit].moves_left = 0;
    }
    assert_eq!(run, [2]);
}

/// Each means does its own and nothing else.
#[test]
fn one_means_does_not_bring_another() {
    let units = [(GUARD, 2, 20, 10), (GUARD, 2, 24, 10)];
    let did = |means: &str| {
        let (mut w, rules) = set("0 0 stay", &units);
        for u in &mut w.units {
            (u.orders, u.goto) = (NONE, None);
        }
        w.cities[0].building = -5;
        let sheet = format!("character-1\nscenario 0000000000000000\n2 hold 0 2 {means}");
        w.cast = Sheet::parse(&sheet).unwrap().cast;
        w.hold_cities(&rules, 2);
        let sent = w.units[1].goto == Some((20, 10));
        (!posts(&w).is_empty(), w.cities[0].building != -5, sent)
    };
    assert_eq!(did("stay"), (true, false, false));
    assert_eq!(did("build"), (false, true, false));
    assert_eq!(did("send"), (false, false, true));
    assert_eq!(did("stay build send"), (true, true, true));
}

/// A type with more hits is worth more than one with the same defence.
#[test]
fn hits_count_behind_walls() {
    let (_, mut rules) = set("0 1 stay", &GARRISON);
    let units = rules.sections.get_mut("UNITS").unwrap();
    units.rows[usize::from(RIDER)][6] = units.rows[usize::from(GUARD)][6].clone();
    units.rows[usize::from(RIDER)][7] = "3h".into();
    let (rider, guard) = (usize::from(RIDER), usize::from(GUARD));
    assert!(worth(&rules, rider) > worth(&rules, guard));
}

#[test]
fn a_post_is_for_one_turn_and_one_unit() {
    let (mut w, rules) = set("0 1 stay", &[(WALL, 2, 20, 10), (GUARD, 2, 20, 10)]);
    assert_eq!(posts(&w), [0]);
    assert!(w.keeps_a_post(0) && !w.keeps_a_post(1));
    let kept = w.checksum();
    w.native_ai.as_mut().unwrap().posts.clear();
    assert_ne!(w.checksum(), kept);
    w.hold_cities(&rules, 2);
    // Another unit in its slot has none.
    w.units[0].id = 900;
    assert!(!w.keeps_a_post(0));
    // The next civ to begin its units finds no posts of this one.
    w.begin_native_units(&rules, 3);
    assert!(posts(&w).is_empty());
}

/// How many are wanted goes by what the city counts, and only an own objective is held.
#[test]
fn a_city_is_held_by_its_worth() {
    let hold = Hold {
        minor: 2,
        major: 5,
        ..Hold::default()
    };
    let (mut w, rules) = set("1 2 stay", &GARRISON);
    for (flags, count) in [(0, 0), (OBJECTIVE, 2), (MAJOR, 5), (OBJECTIVE | MAJOR, 2)] {
        w.cities[0].flags = flags;
        assert_eq!(wanted(hold, &w.cities[0]), count);
    }
    w.cities[0].flags = 0;
    w.hold_cities(&rules, 2);
    assert!(posts(&w).is_empty());
    (w.cities[0].flags, w.cities[0].owner) = (MAJOR, 3);
    w.hold_cities(&rules, 2);
    assert!(posts(&w).is_empty());
}

#[test]
fn a_city_short_of_defenders_builds_one() {
    // The difficulty at which a change of kind costs shields.
    let ready = |means: &str, units: &[_], item: i8| {
        let (mut w, mut rules) = set(means, units);
        rules.sections.get_mut("COSMIC").unwrap().rows[18][0] = "50".into();
        w.difficulty = 3;
        (w.cities[0].building, w.cities[0].shield_box) = (item, 20);
        w.hold_cities(&rules, 2);
        (w.cities[0].building, w.cities[0].shield_box)
    };
    let one = [(GUARD, 2, 20, 10)];
    // From a building to the best type that defends, with half of the shields.
    assert_eq!(ready("0 2 build", &one, -5), (WALL as i8, 10));
    // Settlers give way too, at no loss; a soldier under way does not.
    assert_eq!(ready("0 2 build", &one, SETTLER as i8), (WALL as i8, 20));
    assert_eq!(ready("0 2 build", &one, RIDER as i8), (RIDER as i8, 20));
    // Enough defenders, or another means: nothing changes.
    assert_eq!(ready("0 1 build", &one, -5), (-5, 20));
    assert_eq!(ready("0 2 stay", &one, -5), (-5, 20));
}

#[test]
fn a_type_nobody_builds_any_more_is_not_chosen() {
    let (mut w, mut rules) = set("0 2 build", &[(GUARD, 2, 20, 10)]);
    let units = rules.sections.get_mut("UNITS").unwrap();
    units.rows[usize::from(WALL)][1] = "T03".into();
    let advance = rules.advance_slot("T03").unwrap();
    for known in [false, true] {
        w.techs[2][advance / 8] |= u8::from(known) << (advance % 8);
        w.cities[0].building = -5;
        w.hold_cities(&rules, 2);
        assert_eq!(w.cities[0].building == WALL as i8, !known);
        assert!(w.cities[0].building >= 0);
    }
}

#[test]
fn soldiers_near_by_are_sent_for() {
    // The city at (20, 10) has nobody. Steps are half the distance in columns and rows.
    let units = [
        (GUARD, 2, 34, 10), // seven steps: too far
        (GUARD, 2, 30, 10), // five, in the open
        (GUARD, 2, 26, 10), // three, alone in a city
        (SETTLER, 2, 22, 10),
        (WALL, 2, 12, 10), // four, in a city with another
        (GUARD, 2, 12, 10),
        (GUARD, 3, 22, 12),
    ];
    let sent = |wanted: u8, change: &dyn Fn(&mut WorldState)| {
        let (mut w, rules) = set("0 0 send", &units);
        city_at(&mut w, (26, 10), 2);
        city_at(&mut w, (12, 10), 2);
        for u in &mut w.units {
            (u.orders, u.goto) = (NONE, None);
        }
        change(&mut w);
        let sheet = format!("character-1\nscenario 0000000000000000\n2 hold 0 {wanted} send");
        w.cast = Sheet::parse(&sheet).unwrap().cast;
        w.hold_cities(&rules, 2);
        let going = |u: &crate::Unit| u.goto == Some((20, 10));
        (0..w.units.len())
            .filter(|&u| going(&w.units[u]))
            .inspect(|&u| assert_eq!(w.units[u].orders, GOTO))
            .collect::<Vec<_>>()
    };
    // The nearest first; the better defender of the two in the city stays.
    assert_eq!(sent(1, &|_| ()), [5]);
    assert_eq!(sent(9, &|_| ()), [1, 5]);
    // One of two is there already: one is sent.
    let inside = |w: &mut WorldState| (w.units[2].x, w.units[2].y) = (20, 10);
    assert_eq!(sent(2, &inside), [5]);
    // Who is on his way counts, who cannot move is not asked, and nobody crosses the sea.
    let on_the_way = |w: &mut WorldState| w.units[1].goto = Some((20, 10));
    let (mut w, rules) = set("0 1 send", &units);
    for u in &mut w.units {
        (u.orders, u.goto) = (NONE, None);
    }
    on_the_way(&mut w);
    w.hold_cities(&rules, 2);
    assert_eq!(w.units.iter().filter(|u| u.orders == GOTO).count(), 0);
    assert_eq!(sent(9, &|w| w.units[5].moves_left = 0), [1]);
    let island = |w: &mut WorldState| {
        let tile = w.map.stored_index(30, 10).unwrap();
        w.map.landmass[tile] = 2;
    };
    assert_eq!(sent(9, &island), [5]);
}

/// With `near` nothing happens until an enemy's armed land unit is within three steps.
#[test]
fn only_an_enemy_near_by_counts() {
    let held = |kind: u8, owner: u8, x: u16, word: u32| {
        let (mut w, rules) = set("0 1 stay near", &[(WALL, 2, 20, 10), (kind, owner, x, 10)]);
        w.diplomacy[2][3] = word;
        w.hold_cities(&rules, 2);
        !posts(&w).is_empty()
    };
    const WAR: u32 = 0x2001;
    assert!(held(RIDER, 3, 26, WAR));
    assert!(!held(RIDER, 3, 28, WAR));
    assert!(!held(RIDER, 3, 26, 5));
    assert!(held(RIDER, 0, 26, 5));
    assert!(!held(RIDER, 2, 26, WAR));
    assert!(!held(SETTLER, 3, 26, WAR));
    // Barbarians are enemies whatever the treaty word says.
    let (mut w, rules) = set("0 1 stay near", &[(WALL, 2, 20, 10), (RIDER, 0, 26, 10)]);
    w.diplomacy[2][0] = 0;
    w.hold_cities(&rules, 2);
    assert_eq!(posts(&w), [0]);
}

/// Through a whole turn: the garrison is where it was, though an enemy stands beside the city.
#[test]
fn the_garrison_does_not_sally() {
    let units = [(RIDER, 2, 20, 10), (RIDER, 2, 20, 10), (GUARD, 3, 22, 10)];
    let after = |means: &str| {
        let (mut w, rules) = set(means, &units);
        let ids: Vec<u32> = w.units.iter().map(|u| u.id).collect();
        turn(&mut w, &rules);
        let still = |u: usize| w.units[u].id == ids[u] && (w.units[u].x, w.units[u].y) == (20, 10);
        (
            still(0) && w.units[0].damage == 0,
            still(1) && w.units[1].damage == 0,
        )
    };
    assert_eq!(after("0 2 stay"), (true, true));
    assert_ne!(after("0 0 stay"), (true, true));
}
