use super::super::tests::{city_at, stage, GUARD, RIDER};
use super::*;
use crate::ai_ferry::AiSlot;
use crate::character::Sheet;

const MAJOR: u32 = 0x1000_0000;

/// Civ 2 at (20, 10) with this setting, and cities as `(owner, x, flags)` in the same row.
fn set(target: &str, cities: &[(u8, u16, u32)]) -> (WorldState, Rules) {
    let (mut w, rules) = stage(&[(RIDER, 2, 20, 10), (GUARD, 3, 10, 20)]);
    city_at(&mut w, (20, 10), 2);
    w.cities[0].flags = MAJOR;
    for &(owner, x, flags) in cities {
        city_at(&mut w, (x, 10), owner);
        w.cities.last_mut().unwrap().flags = flags;
    }
    let sheet = format!("character-1\nscenario 0000000000000000\n{target}");
    w.cast = Sheet::parse(&sheet).unwrap().cast;
    (w, rules)
}

/// The columns of the notes for attackers with this worth, in the order of the table.
fn noted(w: &WorldState, worth: i8) -> Vec<i16> {
    let notes = &w.native_ai.as_ref().unwrap().tables[2].notes;
    let ours = |n: &&AiSlot| (n.kind, n.value, n.y, n.map) == (0, worth, 10, 0);
    let mut out: Vec<i16> = notes.iter().filter(ours).map(|n| n.x).collect();
    out.sort_unstable();
    out
}

const ALL: [(u8, u16, u32); 5] = [
    (3, 26, 0),
    (3, 36, MAJOR),
    (0, 32, 0x0400_0000),
    (3, 38, MAJOR),
    (2, 24, MAJOR),
];

#[test]
fn the_nearest_enemy_objectives_are_noted() {
    let after = |target: &str| {
        let (mut w, rules) = set(target, &ALL);
        w.begin_native_units(&rules, 2);
        noted(&w, 30)
    };
    // From the own city at (24, 10): the barbarians' is the nearest, the one that is no objective does not count.
    assert_eq!(after("2 target 1 30"), [32]);
    assert_eq!(after("2 target 2 30"), [32, 36]);
    assert_eq!(after("2 target 9 30"), [32, 36, 38]);
    // Another civ's setting is not this one's.
    assert_eq!(after("3 target 9 30"), [0i16; 0]);
}

#[test]
fn a_civ_at_peace_is_left_alone_but_barbarians_never() {
    let (mut w, _) = set("2 target 9 30", &ALL);
    w.diplomacy[2] = [5; 8];
    assert_eq!(w.enemy_objectives(2), [(32, 10)]);
    w.diplomacy[2][3] = 0x2001;
    assert_eq!(w.enemy_objectives(2), [(32, 10), (36, 10), (38, 10)]);
    // Nobody without a city has a nearest one.
    for c in w.cities.iter_mut().filter(|c| c.owner == 2) {
        c.owner = 3;
    }
    assert!(w.enemy_objectives(2).is_empty());
}

/// The next pass sends an idle attacker to the target; the pass alone would send it to the nearest city.
#[test]
fn an_army_goes_by_its_target() {
    let sent = |target: &str| {
        let (mut w, rules) = set(target, &[(3, 26, 0), (3, 36, MAJOR)]);
        w.begin_native_units(&rules, 2);
        (w.units[0].orders, w.units[0].goto) = (crate::unit_orders::NONE, None);
        w.turn += 1;
        w.begin_native_units(&rules, 2);
        w.units[0].goto
    };
    assert_eq!(sent("2 target 1 99"), Some((36, 10)));
    assert_ne!(sent("3 target 1 99"), Some((36, 10)));
}
