//! Out of every fight: a unit of ours whose death ends the game goes to the safest city and stays there.
//!
//! Some authors end the game when a named unit falls (Hannibal, from the second part of his scenario on). Which types
//! those are the player reads in the scenario's messages; here they come from its events
//! ([`crate::player::Closer::vital`]).
//!
//! Safe is first of all what is far from the enemy: in a city that is attacked the best defender fights, and that may be
//! this very unit. Then come the guards, then a short way. The caller has to leave the unit alone
//! ([`Keep::keeps`], [`super::vital`]): it should be neither a guard nor in the army.

use super::odds::Odds;
use super::tiles::{self, apart, around, at, ocean, Tile, Tiles, FAR};
use super::{vital, Skill};
use crate::player::{Observation, Order, OrderResult, UnitView};
use std::cmp::Reverse;
use std::collections::{HashMap, HashSet};

/// So many tiles from the nearest enemy nothing more is won by going farther.
const SAFE: i32 = 10;
/// So many guards are enough.
const GUARDS: usize = 4;
/// What a tile of distance from the enemy counts against a guard, and in steps of the way.
const FARTHER: i32 = 4;
const GUARDED: i32 = 3;
/// By so much another city must be better than the one it stands in or goes to.
const BETTER: i32 = 8;
/// It does not step onto a tile so near to a foreign soldier, if it has another way.
const REACH: i32 = 2;

pub(crate) struct Keep {
    odds: Odds,
    turn: Option<i16>,
    /// The city each goes to or stands in.
    goes: HashMap<usize, Tile>,
    /// Steps that were refused, places left this turn, and units with nothing more to do.
    closed: HashSet<(usize, Tile)>,
    done: HashSet<usize>,
    last: Option<(usize, Tile)>,
}

impl Keep {
    pub(crate) fn new(odds: Odds) -> Self {
        Self {
            odds,
            turn: None,
            goes: HashMap::new(),
            closed: HashSet::new(),
            done: HashSet::new(),
            last: None,
        }
    }

    /// Whether the unit is this skill's.
    #[allow(dead_code)] // For the characters.
    pub(crate) fn keeps(&self, obs: &Observation, unit: usize) -> bool {
        (obs.units.iter()).any(|u| u.index == unit && vital(obs, u))
    }

    fn foes<'a>(&'a self, obs: &'a Observation) -> impl Iterator<Item = &'a UnitView> + 'a {
        let friend = |civ: u8| {
            let closer = obs.closer.as_ref();
            closer.is_some_and(|c| c.friends.contains(&civ))
        };
        let foreign = move |u: &&UnitView| u.owner != obs.civ && !friend(u.owner);
        (obs.units.iter()).filter(move |u| foreign(u) && self.odds.kind(u).attack > 0)
    }

    /// How far the nearest enemy is: a unit that attacks, or a city, which may have one.
    fn danger(&self, obs: &Observation, tile: Tile) -> i32 {
        let foes = self.foes(obs).map(|u| (u.x, u.y));
        let friends = obs.closer.as_ref().map_or(&[][..], |c| &c.friends);
        let cities = obs.cities.iter();
        let cities = cities.filter(|c| c.owner != obs.civ && !friends.contains(&c.owner));
        let all = foes.chain(cities.map(|c| (c.x, c.y)));
        all.map(|t| apart(obs, tile, t)).min().unwrap_or(SAFE)
    }

    /// Where it should be: the safest city it can reach by land.
    fn haven(&self, obs: &Observation, all: &Tiles, u: &UnitView) -> Option<Tile> {
        let far = tiles::by_land(obs, all, [((u.x, u.y), 0)], FAR - 1);
        let own = obs.cities.iter().filter(|c| c.owner == obs.civ);
        let havens = own.filter_map(|c| {
            let (tile, i) = ((c.x, c.y), at(obs, (c.x, c.y))?);
            let way = far[i];
            if way == FAR {
                return None;
            }
            let guards = all.own[i].iter().map(|&k| &obs.units[k]).filter(|g| {
                let k = self.odds.kind(g);
                k.soldier() && k.defense > 0 && !vital(obs, g)
            });
            let kept = self.goes.get(&u.index) == Some(&tile);
            let value = FARTHER * self.danger(obs, tile).min(SAFE)
                + GUARDED * guards.count().min(GUARDS) as i32
                - i32::from(way)
                + if kept { BETTER } else { 0 };
            Some((value, Reverse(way), Reverse(tile)))
        });
        havens.max().map(|h| h.2 .0)
    }

    /// The next step to its city; out of the reach of foreign soldiers, if such a step brings it nearer too.
    fn step(&self, obs: &Observation, all: &Tiles, u: &UnitView, to: Tile) -> Option<Tile> {
        let far = tiles::by_land(obs, all, [(to, 0)], FAR - 1);
        let here = far[at(obs, (u.x, u.y))?];
        let near = |t: Tile| {
            let mut foes = self.foes(obs);
            foes.any(|f| self.odds.kind(f).domain == 0 && apart(obs, (f.x, f.y), t) <= REACH)
        };
        let steps = around(obs, (u.x, u.y)).filter_map(|t| {
            let i = at(obs, t)?;
            let open = all.foreign[i].is_empty() && !all.city_of(obs, i, false) && !ocean(obs, i);
            let nearer = far[i] < here && !self.closed.contains(&(u.index, t));
            (open && nearer).then(|| (!all.city_of(obs, i, true) && near(t), far[i], t))
        });
        let (risky, _, to) = steps.min()?;
        // Within walls of ours it waits for a better day.
        let housed = at(obs, (u.x, u.y)).is_some_and(|i| all.city_of(obs, i, true));
        (!risky || !housed).then_some(to)
    }
}

impl Skill for Keep {
    fn order(&mut self, obs: &Observation) -> Option<Order> {
        if self.turn != Some(obs.turn) {
            self.turn = Some(obs.turn);
            self.closed.clear();
            self.done.clear();
            self.last = None;
        }
        let refused = matches!(obs.last_result, Some(OrderResult::Rejected(_)));
        if let Some(step) = self.last.take().filter(|_| refused) {
            self.closed.insert(step);
        }
        let mine =
            |u: &&UnitView| vital(obs, u) && u.moves_left > 0 && !self.done.contains(&u.index);
        let u = obs.units.iter().find(mine)?;
        let all = Tiles::of(obs);
        let here = (u.x, u.y);
        let haven = self.haven(obs, &all, u);
        if let Some(to) = haven.filter(|&to| to != here) {
            self.goes.insert(u.index, to);
            if let Some(to) = self.step(obs, &all, u, to) {
                self.last = Some((u.index, to));
                return Some(Order::Move { unit: u.index, to });
            }
        }
        if haven == Some(here) {
            self.goes.insert(u.index, here);
        }
        self.done.insert(u.index);
        let lies = (obs.unit_orders.iter()).any(|o| o.0 == u.index && matches!(o.1, 1 | 2));
        let ashore = at(obs, here).is_some_and(|i| !ocean(obs, i));
        if ashore && !lies {
            return Some(Order::Fortify { unit: u.index });
        }
        // Another of its kind may have something to do.
        self.order(obs)
    }
}
