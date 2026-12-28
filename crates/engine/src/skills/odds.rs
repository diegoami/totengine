//! The odds of a battle as a person could work them out: what is attacked, what holds it, and by how much.
//!
//! Counted as the engine fights ([`crate::combat::resolve`]), round by round and without a throw of dice, from what the
//! civ sees. Damage and walls are in [`Closer`]: a player that does not ask for it ([`Player::looks_closer`]) counts
//! every unit whole and every city open. Covered are attacks by land and by aircraft. Not covered: types that are strong
//! against riders, coastal fortresses, and batteries against aircraft, which nobody sees from outside.
//!
//! [`Closer`]: crate::player::Closer
//! [`Player::looks_closer`]: crate::player::Player::looks_closer

use crate::air::{FLAG_CARRIER, FLAG_SUBMARINE};
use crate::combat::{
    battle_firepower, DOMAIN_AIR, DOMAIN_SEA, FLAG_AEGIS, FLAG_CAN_ATTACK_AIR, FLAG_NEGATES_WALLS,
    FLAG_ONE_SHOT,
};
use crate::founding::ROLE_SETTLE;
use crate::player::{CityView, Observation, UnitView};
use tot_kit::Rules;

const CITY_WALLS_FACTOR: i32 = 6;

/// What is read of a unit type.
#[derive(Debug, Clone)]
pub(crate) struct Kind {
    pub(crate) attack: i32,
    pub(crate) defense: i32,
    /// Hit points as a battle counts them, ten for each of the Rules.
    pub(crate) hits: i32,
    pub(crate) fire: i32,
    pub(crate) domain: u8,
    pub(crate) moves: i32,
    pub(crate) cost: i32,
    pub(crate) role: u8,
    /// Turns aloft; none for a helicopter.
    pub(crate) range: u8,
    flags: u32,
    /// How many soldiers a ship carries; aircraft and missiles have ships of their own.
    pub(crate) hold: i32,
    /// Used up by its attack.
    pub(crate) one_shot: bool,
    /// City walls do not help against it.
    pub(crate) past_walls: bool,
}

impl Kind {
    /// A land unit that fights or holds a place.
    pub(crate) fn soldier(&self) -> bool {
        self.domain == 0
            && self.role != ROLE_SETTLE
            && self.role < 6
            && self.moves > 0
            && (self.attack > 0 || self.defense > 0)
    }
}

/// The unit types and the grounds of a scenario.
#[derive(Debug, Clone)]
pub(crate) struct Odds {
    pub(crate) kinds: Vec<Kind>,
    ground: Vec<i32>,
}

impl Odds {
    pub(crate) fn new(rules: &Rules) -> Self {
        let byte = |v: Option<u32>| v.unwrap_or(0) as i32;
        let kind = |t: usize| {
            let flags = rules.unit_flags(t).unwrap_or(0);
            Kind {
                attack: byte(rules.unit_attack(t)),
                defense: byte(rules.unit_defense(t)),
                hits: (byte(rules.unit_hits(t)) * 10).max(1),
                fire: byte(rules.unit_firepower(t)).max(1),
                domain: rules.unit_domain(t).unwrap_or(0),
                moves: byte(rules.unit_move(t)),
                cost: byte(rules.unit_cost(t)).max(1),
                role: rules.unit_role(t).unwrap_or(0),
                range: byte(rules.unit_range(t)) as u8,
                flags,
                hold: if flags & (FLAG_CARRIER | FLAG_SUBMARINE) == 0 {
                    byte(rules.unit_hold(t))
                } else {
                    0
                },
                one_shot: flags & FLAG_ONE_SHOT != 0,
                past_walls: flags & FLAG_NEGATES_WALLS != 0,
            }
        };
        let ground = |t| rules.terrain_defense(t).unwrap_or(2) as i32;
        Self {
            kinds: (0..rules.unit_names().len()).map(kind).collect(),
            ground: (0..33).map(ground).collect(),
        }
    }

    pub(crate) fn kind(&self, u: &UnitView) -> &Kind {
        &self.kinds[usize::from(u.type_id)]
    }

    /// The chance of `a`, of 1, to beat `d` where it stands. `from` is the tile it attacks from, if not its own.
    pub(crate) fn chance(
        &self,
        obs: &Observation,
        a: &UnitView,
        d: &UnitView,
        _from: Option<(u16, u16)>,
    ) -> f64 {
        self.weigh(obs, a, d, Self::city(obs, (d.x, d.y))).0
    }

    /// The foreigner who would defend the tile against `a`.
    pub(crate) fn defender<'a>(
        &self,
        obs: &'a Observation,
        a: &UnitView,
        at: (u16, u16),
    ) -> Option<&'a UnitView> {
        let there = (obs.units.iter()).filter(|u| u.owner != obs.civ && (u.x, u.y) == at);
        self.best(obs, a, there, Self::city(obs, at))
    }

    fn city(obs: &Observation, at: (u16, u16)) -> Option<&CityView> {
        obs.cities.iter().find(|c| (c.x, c.y) == at)
    }

    /// Of units on one tile, in `city` if one is there, the one that would defend it against `a`.
    pub(crate) fn best<'a>(
        &self,
        obs: &Observation,
        a: &UnitView,
        there: impl Iterator<Item = &'a UnitView>,
        city: Option<&CityView>,
    ) -> Option<&'a UnitView> {
        there.max_by_key(|u| {
            let (hits, by) = (self.kind(u).hits, self.kind(a));
            let rated =
                self.strength(obs, u, city, by) * (hits - Self::damage(obs, u.index)).max(1) / hits;
            rated * Self::rises(self.kind(u), city.is_some(), by)
        })
    }

    /// The chance of `a` against `d`, and what it wears off on the average as [`Self::battle`] has it.
    pub(crate) fn weigh(
        &self,
        obs: &Observation,
        a: &UnitView,
        d: &UnitView,
        city: Option<&CityView>,
    ) -> (f64, f64) {
        let (ka, kd) = (self.kind(a), self.kind(d));
        let mut attack = ka.attack * 8;
        if a.veteran {
            attack += attack / 2;
        }
        let part = obs.movement_parts.max(1) as i32;
        attack = attack * (a.moves_left as i32).min(part) / part;
        let defense = self.strength(obs, d, city, ka);
        let left = |k: &Kind, u: &UnitView| k.hits - Self::damage(obs, u.index);
        if ka.domain == DOMAIN_AIR {
            return self.aloft(obs, (a, d), attack, defense, (left(ka, a), left(kd, d)));
        }
        Self::battle(ka, kd, attack, defense, (left(ka, a), left(kd, d)))
    }

    /// The chance of a fresh `k` against the best of a garrison, given by type and whether a veteran, dug in in `c`.
    pub(crate) fn storms(
        &self,
        obs: &Observation,
        k: &Kind,
        c: &CityView,
        garrison: &[(usize, bool)],
    ) -> f64 {
        let ground = self.ground(obs, (c.x, c.y));
        let walled = Self::walled(obs, c);
        let each = garrison.iter().map(|&(t, veteran)| {
            let d = &self.kinds[t];
            let defense = Self::holds(d, veteran, ground, walled, true, k);
            Self::battle(k, d, k.attack * 8, defense, (k.hits, d.hits)).0
        });
        each.fold(1., f64::min)
    }

    /// How the ground helps a defender.
    pub(crate) fn ground(&self, obs: &Observation, at: (u16, u16)) -> i32 {
        let i = obs.index(at.0.into(), at.1.into());
        i.and_then(|i| obs.seen[i]).map_or(2, |t| {
            let kind = self.ground.get(usize::from(t.terrain)).copied();
            kind.unwrap_or(2) + i32::from(t.river)
        })
    }

    fn walled(obs: &Observation, c: &CityView) -> bool {
        let closer = obs.closer.as_ref();
        closer.is_some_and(|k| k.walled.contains(&c.index))
    }

    fn damage(obs: &Observation, unit: usize) -> i32 {
        let Some(closer) = &obs.closer else { return 0 };
        let found = closer.damage.binary_search_by_key(&unit, |d| d.0);
        found.map_or(0, |i| closer.damage[i].1.into())
    }

    /// Strength of a defender against `by`, as the battle counts it.
    fn holds(k: &Kind, veteran: bool, ground: i32, walled: bool, dug_in: bool, by: &Kind) -> i32 {
        let mut d = k.defense * ground * 4;
        if k.domain == 0 {
            if walled && by.domain == 0 && !by.past_walls {
                d = d * CITY_WALLS_FACTOR / 2;
            } else if dug_in {
                d = d * 3 / 2;
            }
        }
        if veteran {
            d += d / 2;
        }
        d
    }

    /// How much sooner a unit is the one that meets an attacker from the air (`0x53fa30`).
    fn rises(k: &Kind, in_city: bool, by: &Kind) -> i32 {
        if by.domain != DOMAIN_AIR {
            return 1;
        }
        let flies = |k: &Kind| k.flags & FLAG_CAN_ATTACK_AIR != 0;
        let mut times = 1;
        if k.flags & FLAG_AEGIS != 0 {
            times *= if by.one_shot { 5 } else { 3 };
        }
        if flies(k) && flies(by) {
            times *= 2;
        }
        if k.domain == DOMAIN_SEA && in_city {
            times *= 2;
        }
        times
    }

    /// The battle of an aircraft: who rises to meet it, ships that shoot at it, and a ship caught in port.
    fn aloft(
        &self,
        obs: &Observation,
        (a, d): (&UnitView, &UnitView),
        attack: i32,
        mut defense: i32,
        hits: (i32, i32),
    ) -> (f64, f64) {
        let (mut ka, mut kd) = (self.kind(a).clone(), self.kind(d).clone());
        let flies = |k: &Kind| k.flags & FLAG_CAN_ATTACK_AIR != 0;
        // A fighter against a helicopter.
        if ka.role == 3 && kd.domain == DOMAIN_AIR && kd.range == 0 {
            defense -= defense / 2;
            kd.fire = 1;
        }
        if kd.flags & FLAG_AEGIS != 0 {
            defense = defense * if ka.one_shot { 10 } else { 6 } / 2;
        }
        let at = (d.x, d.y);
        if kd.domain == DOMAIN_AIR && flies(&kd) && !ka.one_shot && Self::city(obs, at).is_some() {
            defense *= if flies(&ka) { 2 } else { 4 };
        }
        let seen = obs
            .index(at.0.into(), at.1.into())
            .and_then(|i| obs.seen[i]);
        let ashore = Self::city(obs, at).is_some()
            || seen.is_some_and(|t| t.terrain != crate::movement::OCEAN_TERRAIN);
        let domains = (ka.domain, kd.domain);
        (ka.fire, kd.fire) = battle_firepower((ka.fire, kd.fire), domains, kd.flags, ashore);
        Self::battle(&ka, &kd, attack, defense, hits)
    }

    /// Strength of `u` as a defender on its tile, where the civ sees it; a foreigner in a city is taken to be fortified.
    pub(crate) fn strength(
        &self,
        obs: &Observation,
        u: &UnitView,
        city: Option<&CityView>,
        by: &Kind,
    ) -> i32 {
        let ground = self.ground(obs, (u.x, u.y));
        let walled = city.is_some_and(|c| Self::walled(obs, c));
        let order = obs.unit_orders.iter().find(|o| o.0 == u.index);
        let dug_in = order.map_or(city.is_some(), |o| matches!(o.1, 1 | 2));
        Self::holds(self.kind(u), u.veteran, ground, walled, dug_in, by)
    }

    /// How likely the attacker wins, of 1, and how much of the defender's whole hit points it takes off on the average
    /// when it loses, times how likely that is.
    pub(crate) fn battle(
        ka: &Kind,
        kd: &Kind,
        attack: i32,
        defense: i32,
        hits: (i32, i32),
    ) -> (f64, f64) {
        if attack <= 0 {
            return (0., 0.);
        }
        // One round: a number below each strength, the attacker's must be the higher.
        let (x, y) = (f64::from(attack), f64::from(defense.max(1)));
        let round = if x > y {
            1. - (y + 1.) / (2. * x)
        } else {
            (x - 1.) / (2. * y)
        };
        let rounds = |hits: i32, fire: i32| ((hits.max(1) + fire - 1) / fire) as usize;
        let (need, bear) = (rounds(hits.1, ka.fire), rounds(hits.0, kd.fire));
        // The attacker wins `need` rounds before it loses `bear`; `left` is what it still lacks when it falls.
        let mut won = vec![1.; bear + 1];
        won[0] = 0.;
        let mut left = vec![0.; bear + 1];
        for lacks in 1..=need {
            (won[0], left[0]) = (0., lacks as f64);
            for lives in 1..=bear {
                won[lives] = round * won[lives] + (1. - round) * won[lives - 1];
                left[lives] = round * left[lives] + (1. - round) * left[lives - 1];
            }
        }
        let worn = (1. - won[bear]) * need as f64 - left[bear];
        (won[bear], worn / rounds(kd.hits, ka.fire) as f64)
    }
}
