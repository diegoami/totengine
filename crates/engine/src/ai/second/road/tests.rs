use super::super::tests::{bot, city, closer, field, rules, unit};
use super::*;
use crate::player::Player;
use tot_kit::Rules;

const SHIP: u8 = 2;

/// Three cities of theirs in a row, 1, 2 and 3, each empty with a soldier of ours beside it, and our city 0.
fn row() -> Observation {
    let mut obs = field(&rules());
    obs.cities = vec![
        city(0, 1, 2, 2),
        city(1, 2, 10, 8),
        city(2, 2, 20, 8),
        city(3, 2, 30, 8),
    ];
    obs.units = vec![
        unit(0, 1, 2, 2),
        unit(1, 1, 12, 8),
        unit(2, 1, 22, 8),
        unit(3, 1, 32, 8),
    ];
    obs.unit_orders = vec![(0, 2)];
    obs
}

/// The cities it walks into, asked until it has no more to do.
fn taken(ai: &mut BuiltIn2, obs: &mut Observation) -> Vec<usize> {
    let mut taken = Vec::new();
    for _ in 0..60 {
        match ai.act(obs) {
            Order::EndTurn => return taken,
            Order::OccupyCity { unit, city } => {
                taken.push(city);
                let c = obs.cities.iter_mut().find(|c| c.index == city).unwrap();
                c.owner = 1;
                let at = (c.x, c.y);
                let u = obs.units.iter_mut().find(|u| u.index == unit).unwrap();
                ((u.x, u.y), u.moves_left) = (at, 0);
            }
            Order::Move { unit, to } => {
                assert!(obs.cities.iter().all(|c| (c.x, c.y) != to), "{unit} {to:?}");
                let u = obs.units.iter_mut().find(|u| u.index == unit).unwrap();
                ((u.x, u.y), u.moves_left) = (to, 0);
            }
            Order::Fortify { unit } => obs.unit_orders.push((unit, 2)),
            _ => {}
        }
    }
    panic!("no end")
}

#[test]
fn a_city_falls_when_those_ahead_of_it_have() {
    let sorted = |mut v: Vec<usize>| {
        v.sort_unstable();
        v
    };
    // Without a road all three fall at once.
    assert_eq!(sorted(taken(&mut bot(&rules()), &mut row())), [1, 2, 3]);
    // 1 is on no road. 3 waits for 2, and falls the same day.
    let mut obs = row();
    let mut ai = bot(&rules()).on_road(vec![2, 3]);
    let fell = taken(&mut ai, &mut obs);
    let when = |c: usize| fell.iter().position(|&k| k == c).unwrap();
    assert!(when(2) < when(3), "{fell:?}");
    assert_eq!(sorted(fell), [1, 2, 3]);
    // Nobody goes for 3 while 2 stands.
    let mut obs = row();
    obs.units.retain(|u| u.index != 2);
    let mut ai = bot(&rules()).on_road(vec![2, 3]);
    assert_eq!(taken(&mut ai, &mut obs), [1]);
    let far = &ai.front.as_ref().unwrap().1;
    let at = |x, y| far[obs.index(x, y).unwrap()];
    assert_eq!(at(20, 8), 0, "the front is the city whose turn it is");
    assert!(at(30, 8) > 0);
}

#[test]
fn a_city_that_is_lost_again_does_not_close_the_road() {
    let mut obs = row();
    let mut ai = bot(&rules()).on_road(vec![2, 3]);
    obs.cities[2].owner = 1;
    ai.act(&obs);
    obs.cities[2].owner = 2;
    ai.act(&obs);
    assert!(!ai.later(&obs.cities[3]));
}

/// The sea from x 16 to 22 between the lands, our port at (14, 8), theirs at (26, 8) and a third civ's at (34, 4).
fn strait() -> Observation {
    let mut obs = field(&rules());
    for y in 0..16 {
        for x in (y % 2..40).step_by(2).filter(|x| (16..23).contains(x)) {
            let i = obs.index(x, y).unwrap();
            obs.seen[i].as_mut().unwrap().terrain = crate::movement::OCEAN_TERRAIN;
        }
    }
    obs.cities = vec![city(0, 1, 14, 8), city(1, 2, 26, 8), city(2, 3, 34, 4)];
    obs.units = (0..6).map(|k| unit(k, 1, 14, 8)).collect();
    obs.closer = Some(closer(&[], false));
    obs
}

fn with_ships() -> Rules {
    let mut rules = rules();
    let rows = &mut rules.sections.get_mut("UNITS").unwrap().rows;
    for (k, value) in [
        (2, "2"),
        (3, "3."),
        (5, "0a"),
        (6, "1d"),
        (10, "4"),
        (11, "4"),
    ] {
        rows[usize::from(SHIP)][k] = value.into();
    }
    rows[usize::from(SHIP)][12] = "nil".into();
    rules
}

#[test]
fn men_who_can_only_go_by_sea_get_a_ship_and_wait_for_it() {
    let rules = with_ships();
    let mut obs = strait();
    obs.treasury = 5000;
    let mut ai = bot(&rules).on_road(vec![1]);
    let mut orders = Vec::new();
    for _ in 0..60 {
        let order = ai.act(&obs);
        match order {
            Order::EndTurn => break,
            Order::Sentry { unit } => obs.unit_orders.push((unit, 3)),
            Order::SetProduction { city, item } => obs.cities[city].building = Some(item),
            Order::Fortify { unit } => obs.unit_orders.push((unit, 2)),
            _ => {}
        }
        orders.push(order);
    }
    let sleeps = orders
        .iter()
        .filter(|o| matches!(o, Order::Sentry { .. }))
        .count();
    assert_eq!(sleeps, 5, "one stays: {orders:?}");
    let ship = Order::SetProduction {
        city: 0,
        item: SHIP as i8,
    };
    assert!(orders.contains(&ship), "{orders:?}");
    // Without a road nobody sails.
    let mut ai = bot(&rules);
    assert!((0..30).all(|_| !matches!(ai.act(&obs), Order::Sentry { .. })));
}

#[test]
fn ships_go_only_for_those_who_hold_the_road() {
    let rules = with_ships();
    let mut obs = strait();
    let mut ai = bot(&rules).on_road(vec![1]);
    // The only city left over there is nobody's on the road.
    obs.cities.remove(1);
    let sails = |o: &Order| matches!(o, Order::Sentry { .. });
    assert!((0..30).all(|_| !sails(&ai.act(&obs))));
}
