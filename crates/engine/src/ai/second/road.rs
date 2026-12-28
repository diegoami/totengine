//! A war whose cities fall in an order: none is touched before those ahead of it have fallen, and where no land way leads
//! on the army goes over the sea.
//!
//! Some authors let a part of their scenario begin when a certain city falls, and only while the part before it is played.
//! Which cities those are is for the caller to say, for a character its sheet ([`crate::character::Plan`]). `builtin-2`
//! itself has no road, and plays as if this were not here.

use super::BuiltIn2;
use crate::player::{CityView, Observation, Order, UnitView};
use crate::skills::landing::Landing;
use crate::skills::odds::Odds;
use crate::skills::tiles::{self, at, ocean, Tile, Tiles};
use crate::skills::Skill;

/// How many soldiers stay in each city of a land they sail from.
const STAY: usize = 1;
/// What share of the men a storm needs is enough to go on with it once it has begun.
const BEGUN: f64 = 0.5;
/// The most that is paid for a ship.
const SHIP: i32 = 900;

pub(super) struct Road {
    /// By slot, in their order.
    cities: Vec<usize>,
    /// How many have fallen.
    fallen: usize,
    landing: Landing,
    /// Whether there is a city to sail for; to the landing none named means any.
    calls: bool,
    /// The city whose turn it is, where there are men enough around it to take it today, and since when.
    storm: Option<(i16, Tile)>,
}

impl Road {
    fn new(cities: Vec<usize>, odds: &Odds) -> Self {
        Self {
            cities,
            fallen: 0,
            landing: Landing::new(odds.clone(), Vec::new(), STAY),
            calls: false,
            storm: None,
        }
    }

    pub(super) fn learn(&mut self, odds: &Odds) {
        self.landing = Landing::new(odds.clone(), Vec::new(), STAY);
    }

    /// Whether the city's time has not come.
    pub(super) fn later(&self, city: usize) -> bool {
        self.cities.iter().skip(self.fallen + 1).any(|&c| c == city)
    }

    /// Looks which cities have fallen. The ships go for those who hold the rest of the road, wherever their cities are.
    pub(super) fn look(&mut self, obs: &Observation) {
        let owner = |slot: usize| obs.cities.iter().find(|c| c.index == slot).map(|c| c.owner);
        while (self.cities.get(self.fallen)).is_some_and(|&c| owner(c) == Some(obs.civ)) {
            self.fallen += 1;
        }
        let holds = |civ: u8| {
            let mut left = self.cities.iter().skip(self.fallen);
            left.any(|&c| owner(c) == Some(civ))
        };
        let goal = |c: &&CityView| c.owner != obs.civ && holds(c.owner) && !self.later(c.index);
        let goals: Vec<usize> = obs.cities.iter().filter(goal).map(|c| c.index).collect();
        self.calls = !goals.is_empty();
        self.landing.aim(goals);
    }

    /// Looks whether the men beside the city whose turn it is can take it today, one after the other. Single battles may
    /// be hopeless there; but each wears the defender down, and nobody heals before the day is over.
    pub(super) fn muster(&mut self, obs: &Observation, tiles: &Tiles, odds: &Odds) {
        let begun = self.storm.take().filter(|s| s.0 == obs.turn).map(|s| s.1);
        let key = self.cities.get(self.fallen);
        let Some(c) = key.and_then(|&k| obs.cities.iter().find(|c| c.index == k)) else {
            return;
        };
        let there = (c.x, c.y);
        let Some(i) = at(obs, there).filter(|&i| !tiles.foreign[i].is_empty()) else {
            return;
        };
        let men: Vec<&UnitView> = tiles::around(obs, there)
            .filter_map(|t| at(obs, t))
            .filter(|&k| !ocean(obs, k))
            .flat_map(|k| tiles.own[k].iter().map(|&u| &obs.units[u]))
            .filter(|u| u.moves_left > 0 && odds.kind(u).soldier() && odds.kind(u).attack > 1)
            .collect();
        // How many it takes to bring one down, by what they do to it on the average.
        let takes = |d: &UnitView| {
            let done = men.iter().map(|u| {
                let (chance, worn) = odds.weigh(obs, u, d, Some(c));
                chance + worn
            });
            men.len() as f64 / done.sum::<f64>().max(1e-9)
        };
        let holds = tiles.foreign[i].iter().map(|&u| &obs.units[u]);
        let share = if begun == Some(there) { BEGUN } else { 1. };
        if !men.is_empty() && men.len() as f64 >= share * holds.map(takes).sum::<f64>() {
            self.storm = Some((obs.turn, there));
        }
    }

    /// Whether the city there is stormed today.
    pub(super) fn storms(&self, there: Tile) -> bool {
        self.storm.is_some_and(|s| s.1 == there)
    }

    /// An order for the ships and those who go with them.
    pub(super) fn sail(&mut self, obs: &Observation) -> Option<Order> {
        self.calls.then(|| self.landing.order(obs)).flatten()
    }

    /// Whether the unit is on its way to a ship or aboard, or a ship that carries.
    pub(super) fn keeps(&self, unit: usize) -> bool {
        self.calls && self.landing.keeps(unit)
    }
}

impl BuiltIn2 {
    /// The same player with a road.
    pub(crate) fn on_road(mut self, cities: Vec<usize>) -> Self {
        self.road = Some(Road::new(cities, &self.odds));
        self
    }

    pub(super) fn later(&self, c: &CityView) -> bool {
        self.road.as_ref().is_some_and(|r| r.later(c.index))
    }

    /// What an attack on the tile counts for at least: where all storm nobody stands back.
    pub(super) fn least(&self, there: Tile) -> Option<f64> {
        let storms = self.road.as_ref().is_some_and(|r| r.storms(there));
        storms.then_some(1.)
    }

    pub(super) fn sails(&self, u: &UnitView) -> bool {
        self.road.as_ref().is_some_and(|r| r.keeps(u.index))
    }

    /// Gold for a ship, where men wait for room.
    pub(super) fn buy_ship(&mut self, obs: &Observation, gold: i32) -> Option<Order> {
        let road = self.road.as_ref().filter(|r| r.calls)?;
        let mut own = obs.cities.iter().filter(|c| c.owner == obs.civ);
        let (city, item, now) = own.find_map(|c| {
            let can = |t: usize| self.base.base.base.buildable(obs, c.index, t);
            let item = road.landing.ship_type(c, can)? as i8;
            let asked = self.bought.contains(&c.index)
                || c.building != Some(item) && self.ordered.contains(&(c.index, item));
            (!asked).then_some((c.index, item, c.building))
        })?;
        if now != Some(item) {
            self.ordered.insert((city, item));
            return Some(Order::SetProduction { city, item });
        }
        self.bought.insert(city);
        let quote = obs.closer.as_ref()?.hurry.iter().find(|q| q.0 == city)?.1;
        if quote.price <= gold.min(SHIP) {
            return Some(Order::BuyProduction { city, quote });
        }
        self.buy_ship(obs, gold)
    }
}

#[cfg(test)]
mod tests;
