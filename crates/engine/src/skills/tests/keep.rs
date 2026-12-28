//! A unit whose death loses the game.
use super::*;
use crate::skills::keep::Keep;
use crate::skills::odds::Odds;

const HERO: u8 = 1;
const GUARD: u8 = 2;

fn rules() -> Rules {
    let mut rules = crate::native_ai::tests::rules();
    let rows = &mut rules.sections.get_mut("UNITS").unwrap().rows;
    for (row, values) in [
        (HERO, ["0", "2.", "8a", "6d"]),
        (GUARD, ["0", "1.", "1a", "2d"]),
    ] {
        for (k, value) in [2, 3, 5, 6].into_iter().zip(values) {
            rows[usize::from(row)][k] = value.into();
        }
    }
    rules
}

fn put(obs: &mut Observation, index: usize, type_id: u8, owner: u8, at: (u16, u16)) {
    obs.units.push(UnitView {
        index,
        type_id,
        owner,
        x: at.0,
        y: at.1,
        moves_left: if owner == 1 {
            2 * obs.movement_parts
        } else {
            0
        },
        veteran: false,
    });
}

/// Our cities 1, 2 and 3 at x 4, 14 and 24, an enemy's at x 30; the hero, 7, stands in the last of ours.
fn country() -> Observation {
    let mut obs = field();
    let row = |i: usize, owner, x| city(i, owner, x, 8);
    obs.cities = vec![row(1, 1, 4), row(2, 1, 14), row(3, 1, 24), row(9, 2, 30)];
    closer(&mut obs).vital = vec![HERO];
    put(&mut obs, 7, HERO, 1, (24, 8));
    obs
}

/// Days pass; the way the hero went.
fn days(obs: &mut Observation, skill: &mut Keep, n: usize) -> Vec<(u16, u16)> {
    let mut way = Vec::new();
    for _ in 0..n {
        obs.turn += 1;
        obs.units.iter_mut().for_each(|u| {
            if u.owner == 1 {
                u.moves_left = 2 * obs.movement_parts;
            }
        });
        let mut given = 0;
        while let Some(order) = skill.order(obs) {
            given += 1;
            assert!(given < 20);
            obs.last_result = Some(OrderResult::Moved);
            match order {
                Order::Move { unit: 7, to } => {
                    let parts = obs.movement_parts;
                    let u = obs.units.iter_mut().find(|u| u.index == 7).unwrap();
                    (u.x, u.y) = to;
                    u.moves_left = u.moves_left.saturating_sub(parts);
                    obs.unit_orders.clear();
                    way.push(to);
                }
                Order::Fortify { unit: 7 } => obs.unit_orders.push((7, 2)),
                other => panic!("{other}"),
            }
        }
    }
    way
}

/// Far from the enemy comes first; of cities that are equally far the nearer; there it lies down and stays.
#[test]
fn it_goes_to_a_city_far_from_the_enemy_and_stays() {
    let mut obs = country();
    let mut skill = Keep::new(Odds::new(&rules()));
    let way = days(&mut obs, &mut skill, 12);
    let last = *way.last().expect("it leaves the border");
    assert!([(4, 8), (14, 8)].contains(&last), "{way:?}");
    assert_eq!(obs.unit_orders, [(7, 2)]);
    assert!(days(&mut obs, &mut skill, 5).is_empty(), "it stays");
    assert!(skill.keeps(&obs, 7));
}

/// Of two cities as safe, the guarded one.
#[test]
fn guards_decide_between_cities_as_far_away() {
    let mut obs = country();
    obs.cities[0].y = 2;
    obs.cities[0].x = 14;
    obs.cities[1].y = 14;
    let guarded = |city: (u16, u16)| {
        let mut obs = obs.clone();
        for k in 0..4 {
            put(&mut obs, 20 + k, GUARD, 1, city);
        }
        let mut skill = Keep::new(Odds::new(&rules()));
        *days(&mut obs, &mut skill, 12).last().unwrap()
    };
    assert_eq!(guarded((14, 2)), (14, 2));
    assert_eq!(guarded((14, 14)), (14, 14));
}

/// It does not leave the walls into the arms of an enemy, and no other unit is touched.
#[test]
fn it_waits_in_its_city_while_the_way_is_watched() {
    let mut obs = country();
    put(&mut obs, 8, GUARD, 1, (24, 8));
    for (k, y) in [2, 6, 10, 14].into_iter().enumerate() {
        put(&mut obs, 30 + k, GUARD, 2, (20, y));
    }
    let mut skill = Keep::new(Odds::new(&rules()));
    assert!(days(&mut obs, &mut skill, 3).is_empty());
    assert!(!skill.keeps(&obs, 8));
    obs.units.retain(|u| u.owner == 1);
    assert!(!days(&mut obs, &mut skill, 3).is_empty());
    closer(&mut obs).vital.clear();
    assert_eq!(
        skill.order(&obs),
        None,
        "without such a rule there is nothing to do"
    );
}

/// The events say which types these are: by the name of the type and of the civ, ending the game, once.
#[test]
fn the_events_tell_which_units_the_game_hangs_on() {
    let event = |unit: &str, defender: &str, then: &str| {
        format!("@IF\nUNITKILLED\nunit={unit}\nattacker=ANYBODY\ndefender={defender}\n@THEN\n{then}\n@ENDIF\n")
    };
    let names = ["Guard", "Hannibal", "Elephant", "Hannibal"];
    let of = |events: &[String], civ: &str| {
        let text = format!("@BEGINEVENTS\n{}@ENDEVENTS\n", events.concat());
        let file = tot_kit::parse_events(&text).unwrap();
        crate::events::EventEngine::new(file).vital(&names, civ)
    };
    let end = "ENDGAME\nendscreens=Yes";
    let hero = event("hannibal", "Carthaginians", end);
    // A later type of the same name is never meant.
    assert_eq!(of(std::slice::from_ref(&hero), "Carthaginians"), [1]);
    assert_eq!(of(&[hero], "Romans"), []);
    assert_eq!(
        of(
            &[event("Hannibal", "Carthaginians", "JUSTONCE")],
            "Carthaginians"
        ),
        []
    );
    assert_eq!(
        of(&[event("ANYUNIT", "Carthaginians", end)], "Carthaginians"),
        []
    );
    assert_eq!(
        of(&[event("Hannibal", "ANYBODY", end)], "Carthaginians"),
        []
    );
}
