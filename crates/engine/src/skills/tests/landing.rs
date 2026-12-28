//! The landing: two lands of 20 by 16 with three tiles of sea between them.
use super::*;
use crate::ai::second::BuiltIn2;
use crate::player::Player;
use crate::skills::landing::Landing;
use crate::skills::odds::Odds;

const SOLDIER: u8 = 1;
const SHIP: u8 = 2;
const HOLD: usize = 4;

fn rules() -> Rules {
    let mut rules = crate::native_ai::tests::rules();
    let rows = &mut rules.sections.get_mut("UNITS").unwrap().rows;
    for (k, value) in [
        (2, "0"),
        (3, "1."),
        (5, "4a"),
        (6, "1d"),
        (10, "0"),
        (11, "0"),
    ] {
        rows[usize::from(SOLDIER)][k] = value.into();
    }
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
    let flags = rows[usize::from(SHIP)].len() - 1;
    rows[usize::from(SHIP)][flags] = "000000000000000".into();
    rules
}

struct Strait {
    rules: Rules,
    obs: Observation,
}

/// Our port 2 at (14, 8), the sea from x 16 to 22, an enemy's city 5 at (26, 8) and another, 6, at (34, 4).
fn strait() -> Strait {
    let mut obs = field();
    for y in 0..16 {
        for x in (y % 2..40).step_by(2).filter(|x| (16..23).contains(x)) {
            let i = obs.index(x, y).unwrap();
            obs.seen[i].as_mut().unwrap().terrain = 10;
        }
    }
    obs.cities = vec![city(2, 1, 14, 8), city(5, 2, 26, 8), city(6, 2, 34, 4)];
    Strait {
        rules: rules(),
        obs,
    }
}

impl Strait {
    fn skill(&self, targets: &[usize]) -> Landing {
        Landing::new(Odds::new(&self.rules), targets.to_vec(), 1)
    }

    fn put(&mut self, index: usize, type_id: u8, owner: u8, at: (u16, u16)) {
        self.obs.units.push(UnitView {
            index,
            type_id,
            owner,
            x: at.0,
            y: at.1,
            moves_left: 0,
            veteran: false,
        });
    }

    /// `n` soldiers of ours in the country behind the port, from 10 on.
    fn men(&mut self, n: usize) {
        for k in 0..n {
            self.put(10 + k, SOLDIER, 1, (8, 8));
        }
    }

    fn at(&self, unit: usize) -> (u16, u16) {
        let u = self.obs.units.iter().find(|u| u.index == unit).unwrap();
        (u.x, u.y)
    }

    fn sea(&self, at: (u16, u16)) -> bool {
        let i = self.obs.index(at.0.into(), at.1.into()).unwrap();
        self.obs.seen[i].unwrap().terrain == 10
    }

    fn turn(&mut self, skill: &mut Landing) -> usize {
        self.play(|obs| skill.order(obs))
    }

    /// A turn: what is ordered is carried out as the engine would.
    fn play(&mut self, mut ask: impl FnMut(&Observation) -> Option<Order>) -> usize {
        let parts = self.obs.movement_parts;
        self.obs.turn += 1;
        for u in self.obs.units.iter_mut().filter(|u| u.owner == 1) {
            u.moves_left = parts * if u.type_id == SHIP { 3 } else { 1 };
        }
        let mut given = 0;
        while let Some(order) = ask(&self.obs) {
            given += 1;
            assert!(given < 200, "{order}");
            self.obs.last_result = Some(OrderResult::Moved);
            match order {
                Order::Sentry { unit } => self.obs.unit_orders.push((unit, 3)),
                Order::Move { unit, to } => self.step(unit, to),
                Order::SetProduction { city, item } => {
                    let own = self.obs.cities.iter_mut().find(|c| c.index == city);
                    own.unwrap().building = Some(item);
                }
                Order::Fortify { unit } => self.obs.unit_orders.push((unit, 2)),
                other => panic!("{other}"),
            }
        }
        given
    }

    fn step(&mut self, unit: usize, to: (u16, u16)) {
        let from = self.at(unit);
        let ship = self
            .obs
            .units
            .iter()
            .any(|u| u.index == unit && u.type_id == SHIP);
        assert!((self.obs.units.iter()).all(|u| u.owner == 1 || (u.x, u.y) != to));
        let mut moved = vec![unit];
        if ship {
            // Those who sleep in its place, up to its hold.
            let sleeps = |i: usize| self.obs.unit_orders.contains(&(i, 3));
            let men = self.obs.units.iter().filter(|u| (u.x, u.y) == from);
            let men = men.filter(|u| u.type_id == SOLDIER && (self.sea(from) || sleeps(u.index)));
            moved.extend(men.map(|u| u.index).take(HOLD));
        } else {
            assert!(!self.sea(to), "no soldier walks on water");
            self.obs.unit_orders.retain(|o| o.0 != unit);
        }
        let parts = self.obs.movement_parts;
        for u in &mut self.obs.units {
            if moved.contains(&u.index) {
                (u.x, u.y) = to;
            }
            if u.index == unit {
                assert!(u.moves_left > 0);
                u.moves_left = if ship { u.moves_left - parts } else { 0 };
            }
        }
    }

    fn over(&self) -> usize {
        let units = self.obs.units.iter();
        units
            .filter(|u| u.owner == 1 && u.type_id == SOLDIER && u.x > 22)
            .count()
    }
}

/// They gather in the port, cross, and stand on the other side; one stays at home, and the ship comes back.
#[test]
fn a_wave_crosses_the_strait_and_the_ship_comes_back_for_the_next() {
    let mut s = strait();
    s.men(9);
    s.put(1, SHIP, 1, (14, 8));
    s.put(9, SOLDIER, 1, (14, 8));
    let mut skill = s.skill(&[]);
    let mut waves = Vec::new();
    for _ in 0..24 {
        s.turn(&mut skill);
        if waves.last() != Some(&s.over()) {
            waves.push(s.over());
        }
    }
    assert_eq!(
        waves,
        [0, 4, 8],
        "by the ship's hold, and the last does not go alone"
    );
    assert_eq!(s.at(9), (14, 8), "the guard stays");
}

/// `builtin-2` leads its army with the same voyages.
#[test]
fn builtin_2_takes_its_army_over_the_strait() {
    let mut s = strait();
    s.men(9);
    s.put(1, SHIP, 1, (14, 8));
    s.put(9, SOLDIER, 1, (14, 8));
    s.obs.research.target = Some(0);
    s.obs.research.available = vec![0];
    let mut bot = BuiltIn2::new(&s.rules, 7, 1).unwrap();
    for _ in 0..12 {
        s.play(|obs| Some(bot.act(obs)).filter(|o| *o != Order::EndTurn));
        if s.over() > 0 {
            break;
        }
    }
    assert_eq!(s.over(), 4, "a ship full of them");
    assert_eq!(s.at(9), (14, 8), "the guard stays");
}

/// With too few men nobody sails; without a sea nobody is wanted at all.
#[test]
fn nobody_sails_alone_and_none_where_the_enemy_can_be_reached_by_land() {
    let mut s = strait();
    s.men(2);
    s.put(1, SHIP, 1, (14, 8));
    s.put(9, SOLDIER, 1, (14, 8));
    let mut skill = s.skill(&[]);
    for _ in 0..15 {
        s.turn(&mut skill);
    }
    assert_eq!(s.over(), 0);
    assert!(skill.keeps(10), "they wait for others");
    assert!(!skill.keeps(9), "a guard is nobody's");
    let mut s = strait();
    for tile in s.obs.seen.iter_mut().flatten() {
        tile.terrain = 1;
    }
    s.men(9);
    s.put(1, SHIP, 1, (14, 8));
    let mut skill = s.skill(&[]);
    assert_eq!(s.turn(&mut skill), 0);
    assert!((10..19).all(|k| !skill.keeps(k)));
}

/// A wave is larger than the garrison that was seen.
#[test]
fn a_wave_waits_until_it_outnumbers_the_garrison() {
    let sails = |men: usize| {
        let mut s = strait();
        s.men(men);
        s.put(1, SHIP, 1, (14, 8));
        for k in 0..4 {
            s.put(30 + k, SOLDIER, 2, (26, 8));
        }
        s.put(9, SOLDIER, 1, (14, 8));
        let mut skill = s.skill(&[]);
        // Three days to the port, and one more: before the patience of the few is at an end.
        (0..5).for_each(|_| {
            s.turn(&mut skill);
        });
        s.at(1) != (14, 8)
    };
    assert!(!sails(5));
    assert!(sails(6), "four hold it");
}

/// It goes for the city that is named, says so when men can go for it, and lets them go then.
#[test]
fn it_lands_before_the_city_it_is_sent_for() {
    let mut s = strait();
    // Two islands: the way from one city to the other is by sea.
    for y in 0..16 {
        for x in (y % 2..40).step_by(2).filter(|x| (28..31).contains(x)) {
            let i = s.obs.index(x, y).unwrap();
            s.obs.seen[i].as_mut().unwrap().terrain = 10;
        }
    }
    // Round the north the seas are one.
    for x in (22..32).step_by(2) {
        let i = s.obs.index(x, 0).unwrap();
        s.obs.seen[i].as_mut().unwrap().terrain = 10;
    }
    s.men(4);
    s.put(1, SHIP, 1, (14, 8));
    s.put(9, SOLDIER, 1, (14, 8));
    let mut skill = s.skill(&[6]);
    let mut ready = None;
    for day in 0..30 {
        s.turn(&mut skill);
        assert!(!skill.ready_for(&s.obs, 5));
        for u in s.obs.units.iter_mut() {
            u.moves_left = 3;
        }
        if skill.ready_for(&s.obs, 6) {
            ready = ready.or(Some(day));
        }
    }
    assert!(ready.is_some());
    let landed = |k: &usize| s.at(*k).0 > 30;
    assert_eq!((10..14).filter(landed).count(), 4);
    assert!((10..14).all(|k| !skill.keeps(k)), "they are the caller's");
}
