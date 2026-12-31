//! What an attack is likely to come to, for the person who thinks about it. An addition of ours; the original tells no
//! odds. The strengths are those of [`crate::combat`]'s own battle, noted while it computes them, and the chance is that of
//! its rounds, computed and not tried out: nothing here draws a lot or changes the world.
//!
//! It tells no more than the person can see. Who stands in a foreign city is hidden, so there is no figure for one; whether
//! a foreign unit is fortified is hidden too, so there are two figures where that counts, whatever is the case.
use crate::combat::{Strengths, DOMAIN_LAND, GAME_FLAG_PERSISTENT_DAMAGE};
use crate::{Unit, WorldState};
use tot_kit::Rules;

/// Why a strength is another than the plain one of the Rules.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Why {
    Veteran,
    Paradropped,
    /// Less than a whole move left.
    Tired,
    /// Partisans against a unit that cannot attack.
    Partisans,
    Barbarians,
    GreatWall,
    Surprise,
    /// The game's level.
    Difficulty,
    Terrain,
    River,
    Fortified,
    Fortress,
    Walls,
    /// Fighters that rise from their city.
    Interception,
    /// Hunted by a fighter.
    Helicopter,
    Pikemen,
    Aegis,
    CoastalFortress,
    Sam,
    Sdi,
}

/// One of them, with the strength before and after it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Modifier {
    pub why: Why,
    pub before: i32,
    pub after: i32,
}

impl Modifier {
    /// What it adds or takes in per cent, rounded.
    pub fn percent(&self) -> i32 {
        let change = f64::from(self.after - self.before) * 100.;
        (change / f64::from(self.before.max(1))).round() as i32
    }
}

/// The modifiers of attack and defence.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Modifiers {
    pub attack: Vec<Modifier>,
    pub defense: Vec<Modifier>,
}

/// Where the battle's code notes them, if somebody wants to know.
pub(crate) struct Log<'a>(pub(crate) Option<&'a mut Modifiers>);

impl Log<'_> {
    pub(crate) fn attack(&mut self, why: Why, before: i32, after: i32) {
        if let Some(all) = self.0.as_mut().filter(|_| before != after) {
            all.attack.push(Modifier { why, before, after });
        }
    }

    pub(crate) fn defense(&mut self, why: Why, before: i32, after: i32) {
        if let Some(all) = self.0.as_mut().filter(|_| before != after) {
            all.defense.push(Modifier { why, before, after });
        }
    }
}

/// One of the two.
#[derive(Debug, Clone, PartialEq)]
pub struct Contender {
    pub slot: usize,
    pub kind: u8,
    pub owner: u8,
    /// As it goes into the battle, in eighths of the Rules' figures.
    pub strength: i32,
    pub firepower: i32,
    /// The most it can have, and what it has.
    pub hit_points: i32,
    pub now: i32,
    /// What it keeps on the average where it wins.
    pub keeps: f64,
}

/// A battle against somebody the person sees.
#[derive(Debug, Clone, PartialEq)]
pub struct Odds {
    pub attacker: Contender,
    pub defender: Contender,
    pub modifiers: Modifiers,
    /// That the attacker wins, from 0 to 1.
    pub chance: f64,
    /// The same if the defender is fortified, where that would make a difference.
    pub if_fortified: Option<f64>,
    /// So many others fall with a beaten defender.
    pub stack: usize,
    /// Scripts of the scenario may decide otherwise.
    pub scripts: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Forecast {
    /// In a city: who defends it is not known.
    Unknown,
    Known(Box<Odds>),
}

/// How often `rand() % n` is each number up to `n`, in 32,768ths: `(times of the lower ones, how many, times of the rest)`.
fn often(n: i32) -> (i64, i64, i64) {
    let n = i64::from(n.max(1));
    if n == 1 {
        return (32768, 1, 0);
    }
    let (whole, more) = (32768 / n, 32768 % n);
    (whole + 1, more, whole)
}

/// How many of the 32,768 draws give less than `k`.
fn below(n: i32, k: i64) -> i64 {
    let (low, many, high) = often(n);
    let k = k.clamp(0, i64::from(n.max(1)));
    low * k.min(many) + high * (k - many).max(0)
}

/// The chance that a roll of `n` is more than one of `m`.
fn higher(n: i32, m: i32) -> f64 {
    let (low, many, high) = often(n);
    // Every number of the first, with what of the second lies below it; the long runs of one kind of number in one step
    // would be quicker, but a strength is a few hundred.
    let all = (0..i64::from(n.max(1)).min(32768)).map(|k| {
        let times = if k < many { low } else { high };
        times * below(m, k)
    });
    all.sum::<i64>() as f64 / (32768f64 * 32768.)
}

/// That the attacker wins a round.
fn round_chance(s: &Strengths) -> f64 {
    let first = higher(s.attack, s.defense);
    match s.second_roll {
        // Then the defender must not be higher in a second roll.
        true => first * (1. - higher(s.defense, s.attack)),
        false => first,
    }
}

/// The chance of the attacker, and the hit points that the winner keeps on the average.
fn rounds((a, d): (i32, i32), (fire_a, fire_d): (i32, i32), p: f64) -> (f64, f64, f64) {
    let (a, d) = (a.max(0), d.max(0));
    // `0x5439a2`: where neither can hurt the other, the defender wins at once.
    if fire_a <= 0 && fire_d <= 0 || a == 0 || fire_a <= 0 || p <= 0. {
        return (0., 0., f64::from(d));
    }
    if d == 0 || fire_d <= 0 || p >= 1. {
        return (1., f64::from(a), 0.);
    }
    let needs = |points: i32, fire: i32| ((points + fire - 1) / fire) as usize;
    let (to_win, to_lose) = (needs(d, fire_a), needs(a, fire_d));
    // `at[k]`: the chance to stand at so many hits of the attacker after those of the defender counted by the outer loop.
    let mut at = vec![0.; to_win];
    at[0] = 1.;
    let (mut won, mut kept, mut lost, mut held) = (0., 0., 0., 0.);
    for hurt in 0..to_lose {
        for k in 0..to_win {
            let now = at[k];
            if k + 1 == to_win {
                won += now * p;
                kept += now * p * f64::from(a - hurt as i32 * fire_d);
            } else {
                at[k + 1] += now * p;
            }
            at[k] = now * (1. - p);
        }
    }
    for (k, end) in at.into_iter().enumerate() {
        lost += end;
        held += end * f64::from(d - k as i32 * fire_a);
    }
    let mean = |sum: f64, of: f64| if of > 0. { sum / of } else { 0. };
    (won, mean(kept, won), mean(held, lost))
}

impl WorldState {
    /// What the attack of `unit` on the square `at` beside it is likely to come to.
    pub(crate) fn forecast(&self, rules: &Rules, unit: usize, at: (u16, u16)) -> Option<Forecast> {
        let att = self.units.get(unit).filter(|u| u.id != 0)?;
        let kind = usize::from(att.type_id);
        let foe = |u: &&Unit| u.id != 0 && (u.x, u.y) == at && u.owner != att.owner;
        let refused = att.moves_left == 0
            || rules.unit_attack(kind).unwrap_or(0) == 0
            || !self.adjacent((att.x, att.y), at)
            || !self.sees_now(rules, att.owner, at.0, at.1)
            || self.nuclear_attack(rules, unit)
            || !self.may_attack_again(rules, unit)
            || self.attack_from_ship_refused(rules, unit)
            || rules.unit_domain(kind) == Some(DOMAIN_LAND)
                && self.map.terrain_at(at.0, at.1) == Some(crate::movement::OCEAN_TERRAIN);
        if refused {
            return None;
        }
        if let Some(city) = self.city_at(at.0, at.1) {
            // The same for an empty one: nothing says that nobody is in it.
            let own = (self.cities[city].owner & 0x0f) as u8 == att.owner;
            return (!own).then_some(Forecast::Unknown);
        }
        // What the person does not see of them is left out.
        let mut there: Vec<(usize, Unit)> = (self.units.iter().enumerate())
            .filter(|(i, u)| foe(u) && !self.hides(rules, att.owner, *i))
            .map(|(i, u)| {
                let seen = Unit {
                    orders: crate::unit_orders::NONE,
                    ..u.clone()
                };
                (i, seen)
            })
            .collect();
        if there.is_empty()
            || self.submarine_refused(rules, unit, at.0, at.1)
            || self.air_attack_refused(rules, unit, at.0, at.1)
        {
            return None;
        }
        there.sort_by_key(|(_, u)| u.stack_pos);
        let (attacker, defender, modifiers, chance) = self.battle_of(rules, unit, &there, at)?;
        for (_, u) in &mut there {
            u.orders = crate::unit_orders::FORTIFIED;
        }
        let (.., dug_in) = self.battle_of(rules, unit, &there, at)?;
        let stack = match self.stack_dies(at.0, at.1) {
            true => there.len() - 1,
            false => 0,
        };
        Some(Forecast::Known(Box::new(Odds {
            attacker,
            defender,
            modifiers,
            chance,
            if_fortified: (dug_in != chance).then_some(dug_in),
            stack,
            scripts: self.has_scripts(),
        })))
    }

    fn battle_of(
        &self,
        rules: &Rules,
        unit: usize,
        there: &[(usize, Unit)],
        at: (u16, u16),
    ) -> Option<(Contender, Contender, Modifiers, f64)> {
        let att = &self.units[unit];
        let pick = self.best_of(rules, att, there.iter().map(|(i, u)| (*i, u)), at)?;
        let def = &there.iter().find(|(i, _)| *i == pick)?.1;
        let mut modifiers = Modifiers::default();
        let mut log = Log(Some(&mut modifiers));
        let s = self.strengths_told(rules, (att, def), at, Some(false), &mut log);
        // Simplified Combat: one round, and nobody keeps a hurt.
        let whole = self.game_flags & GAME_FLAG_PERSISTENT_DAMAGE == 0;
        let points = |u: &Unit| {
            let most = Self::hp_max(rules, u);
            let hurt = if whole { 0 } else { i32::from(u.damage) };
            (most, most - hurt)
        };
        let (a, d) = (points(att), points(def));
        let p = round_chance(&s);
        let (chance, a_keeps, d_keeps) = match whole {
            true if s.fire == (0, 0) => (0., 0., f64::from(d.1)),
            true => (p, f64::from(a.1), f64::from(d.1)),
            false => rounds((a.1, d.1), s.fire, p),
        };
        let side = |slot, u: &Unit, strength, firepower, points: (i32, i32), keeps| Contender {
            slot,
            kind: u.type_id,
            owner: u.owner,
            strength,
            firepower,
            hit_points: points.0,
            now: points.1,
            keeps,
        };
        Some((
            side(unit, att, s.attack, s.fire.0, a, a_keeps),
            side(pick, def, s.defense, s.fire.1, d, d_keeps),
            modifiers,
            chance,
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::combat::{CrtRand, Fighter};
    use crate::fights::tests::session;

    #[test]
    fn a_roll_is_counted_as_it_falls() {
        for (n, m) in [
            (1, 1),
            (1, 9),
            (9, 1),
            (16, 16),
            (24, 17),
            (300, 96),
            (33_000, 40),
        ] {
            let roll = |n: i32, r: i64| if n > 1 { r % i64::from(n) } else { 0 };
            let mut all = vec![0i64; 32768];
            (0..32768).for_each(|r| all[roll(m, r) as usize] += 1);
            let lower = |k: i64| all[..k as usize].iter().sum::<i64>();
            let ways: i64 = (0..32768).map(|r| lower(roll(n, r))).sum();
            assert_eq!(higher(n, m), ways as f64 / (32768f64 * 32768.), "{n} {m}");
        }
    }

    /// Against the engine's own rounds, fought 20,000 times each.
    #[test]
    fn the_chance_is_that_of_the_rounds() {
        let tries = 20_000;
        for (case, &(a, d, points, fire, second_roll)) in [
            (16, 16, (10, 10), (1, 1), false),
            (48, 36, (10, 10), (1, 1), false),
            (48, 36, (7, 20), (2, 1), false),
            // The last hit takes what is left.
            (36, 40, (7, 19), (4, 3), false),
            (20, 60, (30, 10), (1, 3), false),
            (64, 40, (20, 20), (2, 2), true),
            (9, 100, (10, 10), (1, 1), false),
            (40, 1, (10, 10), (1, 0), false),
        ]
        .iter()
        .enumerate()
        {
            let s = Strengths {
                attack: a,
                defense: d,
                fire,
                second_roll,
            };
            let (chance, a_keeps, d_keeps) = rounds(points, fire, round_chance(&s));
            let side = |strength, hp, firepower| Fighter {
                strength,
                hp,
                firepower,
                damage: 0,
                wonder7: false,
            };
            let mut rng = CrtRand::new(case as u32 + 1);
            let (mut won, mut a_left, mut d_left) = (0., 0., 0.);
            for _ in 0..tries {
                let (a, d) = (side(a, points.0, fire.0), side(d, points.1, fire.1));
                let o = crate::combat::resolve(&mut rng, a, d, second_roll);
                if o.attacker_won {
                    won += 1.;
                    a_left += f64::from(points.0 - o.attacker_damage);
                } else {
                    d_left += f64::from(points.1 - o.defender_damage);
                }
            }
            let share = won / f64::from(tries);
            // Four standard deviations.
            let near = 4. * (chance * (1. - chance) / f64::from(tries)).sqrt() + 1e-3;
            assert!((share - chance).abs() < near, "{case}: {share} {chance}");
            if won > 1000. {
                assert!((a_left / won - a_keeps).abs() < 0.25, "{case}: {a_keeps}");
            }
            if f64::from(tries) - won > 1000. {
                let mean = d_left / (f64::from(tries) - won);
                assert!((mean - d_keeps).abs() < 0.25, "{case}: {d_keeps}");
            }
        }
        assert_eq!(rounds((10, 10), (0, 0), 0.5).0, 0., "nobody can hurt");
        assert_eq!(rounds((10, 10), (0, 1), 0.5).0, 0.);
    }

    /// Real battles in a world: the strengths are those fought with, and the forecast is right about them.
    #[test]
    fn it_is_right_about_battles_in_the_world() {
        let of = |s: &mut crate::human::HumanSession| {
            let v = s.view();
            match s.preview_battle(v.units[0], (12, 10)) {
                Some(Forecast::Known(odds)) => *odds,
                other => panic!("{other:?}"),
            }
        };
        for case in 0..4 {
            let mut s = session(1, &[5], &[2, 3]);
            let mut fortified = false;
            s.edit_world_for_tests(|w, _| {
                let i = w.map.stored_index(12, 10).unwrap();
                match case {
                    0 => {}
                    1 => w.units[0].veteran = true,
                    2 => {
                        w.map.river[i] = true;
                        w.units[0].moves_left -= 1;
                        (w.units[0].damage, w.units[2].damage) = (2, 3);
                        w.units[1].damage = 5;
                    }
                    _ => {
                        fortified = true;
                        w.units[1].orders = crate::unit_orders::FORTIFIED;
                        w.units[2].orders = crate::unit_orders::FORTIFIED;
                    }
                }
            });
            let odds = of(&mut s);
            assert_eq!(odds.stack, 1);
            assert!(!odds.scripts);
            // Whether they are is not told, but that it would count.
            assert!(odds.if_fortified.unwrap() < odds.chance);
            let chance = if fortified {
                odds.if_fortified.unwrap()
            } else {
                odds.chance
            };
            let whys = |m: &[Modifier]| m.iter().map(|m| (m.why, m.percent())).collect::<Vec<_>>();
            let (attack, defense) = (whys(&odds.modifiers.attack), whys(&odds.modifiers.defense));
            match case {
                0 | 3 => assert!(attack.is_empty() && defense.is_empty()),
                1 => assert_eq!(attack, [(Why::Veteran, 50)]),
                _ => {
                    // Two thirds of 16, rounded down as in the battle.
                    assert_eq!(attack, [(Why::Tired, -38)]);
                    assert_eq!(defense, [(Why::River, 50)]);
                }
            }
            let game = s.game_mut();
            let world = game.world.clone();
            let mut won = 0.;
            let tries = 4000;
            for seed in 0..tries {
                let mut w = world.clone();
                w.combat_rng = CrtRand::new(seed * 7919 + 13);
                let b = w.attack(&game.rules, 0, 12, 10).unwrap();
                if !fortified {
                    assert_eq!(
                        (b.attack, b.defense),
                        (odds.attacker.strength, odds.defender.strength)
                    );
                    assert_eq!(b.defender.type_id, odds.defender.kind);
                }
                won += f64::from(u8::from(b.outcome.attacker_won));
            }
            let share = won / f64::from(tries);
            let near = 4.5 * (chance * (1. - chance) / f64::from(tries)).sqrt();
            assert!((share - chance).abs() < near, "{case}: {share} {chance}");
        }
    }

    #[test]
    fn it_tells_nothing_that_is_hidden() {
        let ask = |s: &mut crate::human::HumanSession, to| {
            let v = s.view();
            s.preview_battle(v.units[0], to)
        };
        let mut s = session(1, &[5], &[2]);
        // The same words whether the defender is fortified or not.
        let before = ask(&mut s, (12, 10));
        s.edit_world_for_tests(|w, _| w.units[1].orders = crate::unit_orders::FORTIFIED);
        assert_eq!(ask(&mut s, (12, 10)), before);
        assert_eq!(ask(&mut s, (8, 10)), None, "nobody there");
        // A foreign city, with somebody in it or not.
        for there in [true, false] {
            s.edit_world_for_tests(|w, _| {
                let saved = crate::boot(&crate::tests_support::synthetic_save(), 1);
                let mut city = saved.cities[0].clone();
                (city.city_id, city.owner, city.map_id) = (100, 2, 0);
                (city.x, city.y) = (12, 10);
                w.cities = vec![city];
                if !there {
                    w.units[1].id = 0;
                }
            });
            assert_eq!(ask(&mut s, (12, 10)), Some(Forecast::Unknown));
        }
        // Nor does asking change anything.
        let board = |s: &mut crate::human::HumanSession| {
            let w = &s.game_mut().world;
            (w.checksum(), w.combat_rng.draws())
        };
        let mut s = session(3, &[5], &[2, 3]);
        let before = board(&mut s);
        ask(&mut s, (12, 10));
        assert_eq!(board(&mut s), before);
        s.edit_world_for_tests(|w, _| w.units[0].moves_left = 0);
        assert_eq!(ask(&mut s, (12, 10)), None);
    }
}
