//! Buildings into gold: what costs more than it brings is sold, one a city and turn as the rules have it.
//!
//! **Only what a city had when it became ours.** The original's AI finishes a building for one gold a shield and less
//! ([`crate::ai_purchase`]), a person for two and more, and the sale brings one a shield: to sell what that AI has
//! built would make gold out of its discount.

use super::{End, Skill};
use crate::player::{CityEconomyView, Observation, Order};
use std::collections::{HashMap, HashSet};

/// By their numbers in the Rules.
const TEMPLE: u8 = 4;
const AQUEDUCT: u8 = 9;
const CATHEDRAL: u8 = 11;
const COLOSSEUM: u8 = 14;
const SEWER: u8 = 23;
const WALLS: u8 = 8;
/// Each adds a half to the taxes.
const HOUSES_OF_MONEY: [u8; 3] = [5, 10, 22];
/// The taxes of a city from which on such a house is kept.
const TAXES: i32 = 10;

pub(crate) struct Purse {
    /// The kinds that may go, a bit each.
    sells: u64,
    end: Option<End>,
    turn: i16,
    /// Cities that were asked this turn.
    asked: HashSet<usize>,
    /// What is left in each city of the buildings it came with.
    stock: HashMap<usize, u64>,
}

impl Purse {
    /// At the end everything goes, the walls on the last turn.
    pub(crate) fn new(sells: u64, end: Option<End>) -> Self {
        Self {
            sells,
            end,
            turn: i16::MIN,
            asked: HashSet::new(),
            stock: HashMap::new(),
        }
    }

    /// What was sold or lost is no stock again when it is rebuilt.
    fn count(&mut self, obs: &Observation) {
        let old = std::mem::take(&mut self.stock);
        for city in &obs.city_economy {
            let has = (city.buildings.iter().rev()).fold(0, |all, &b| all << 8 | u64::from(b));
            let left = old.get(&city.index).map_or(has, |stock| stock & has);
            self.stock.insert(city.index, left);
        }
    }

    /// Whether the city would miss the building at once.
    fn needed(id: u8, size: u16, city: &CityEconomyView) -> bool {
        let calms = |citizens| city.unhappy + citizens > city.happy;
        match id {
            TEMPLE => calms(2),
            CATHEDRAL | COLOSSEUM => calms(3),
            AQUEDUCT => size >= 7,
            SEWER => size >= 15,
            _ => HOUSES_OF_MONEY.contains(&id) && city.finance.taxes >= TAXES,
        }
    }
}

impl Skill for Purse {
    fn order(&mut self, obs: &Observation) -> Option<Order> {
        if self.turn != obs.turn {
            self.turn = obs.turn;
            self.asked.clear();
            self.count(obs);
        }
        let closer = obs.closer.as_ref()?;
        for (city, quotes) in &closer.sales {
            if !self.asked.insert(*city) {
                continue;
            }
            let size = obs.cities.iter().find(|c| c.index == *city);
            let economy = obs.city_economy.iter().find(|e| e.index == *city);
            let (Some(size), Some(economy)) = (size.map(|c| c.size), economy) else {
                continue;
            };
            let keep = |id: u8| obs.improvement_upkeep[usize::from(id)];
            let end = self.end.and_then(|e| e.left(obs.turn));
            let sells = match end {
                Some(0) => u64::MAX,
                Some(_) => !(1 << WALLS),
                None => self.sells,
            };
            let may = sells & self.stock.get(city).copied().unwrap_or(0);
            let going = quotes.iter().filter(|q| {
                may >> q.improvement & 1 != 0
                    && (end.is_some() || !Self::needed(q.improvement, size, economy))
            });
            // The dearest to keep first.
            let quote = going.max_by_key(|q| (keep(q.improvement), q.income, 255 - q.improvement));
            if let Some(quote) = quote {
                return Some(Order::SellImprovement {
                    city: *city,
                    quote: *quote,
                });
            }
        }
        None
    }
}
