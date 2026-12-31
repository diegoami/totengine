//! AI v0 (v0.6.0, #75 and #76): a deliberately simple, deterministic
//! player that makes an all-AI game run. It explores, founds cities, and
//! builds settlers and defenders. It is the engine's own design (decision
//! 0002), not a decode of the original's AI.
//!
//! - **Cities (build choice, #76):**
//!   - a city with no own defender on its tile builds the best defender
//!     it can (defence / cost, as the original picks a new city's first
//!     build);
//!   - otherwise Settlers once it has size 2 or more and the civ has fewer
//!     than 12 cities;
//!   - otherwise another defender.
//! - **Settlers:** found a city where no known city lies within distance
//!   2; otherwise move to the neighbouring land tile farthest from known
//!   cities.
//! - **Other units:** the first defender in a city stays as its garrison;
//!   the rest explore toward the neighbour that borders the most unseen
//!   tiles.
//!
//! Its randomness (tie-breaks) comes from its own generator, seeded from
//! the game seed and the civ, so it cannot change the world's dice.

use std::collections::HashSet;

pub mod second;
mod strategy;
pub mod worlds;

use tot_kit::Rules;

use crate::founding::ROLE_SETTLE;
use crate::movement::{CLOSED_REFUSED, OCEAN_TERRAIN, ZONE_REFUSED};
use crate::placement::diamond_distance;
use crate::player::{Observation, Order, OrderResult, Player};
use crate::rng::{GameRng, Lcg64};

const ROLE_DEFEND: u8 = 1;
const MAX_CITIES: usize = 12;
const NEIGHBOURS: [(i32, i32); 8] = [
    (1, -1),
    (2, 0),
    (1, 1),
    (0, 2),
    (-1, 1),
    (-2, 0),
    (-1, -1),
    (0, -2),
];

/// What AI v0 needs from the rules, read once.
#[derive(Debug, Clone)]
struct UnitInfo {
    role: u8,
    defense: i32,
    attack: i32,
    domain: u8,
    civ_mask: u8,
    cost: i32,
    /// Advance index required, `None` = none, `Some(None)` = never.
    prereq: Option<Option<usize>>,
    /// The advance has a name that none has.
    unknown: bool,
    /// Zones of control hold it: a land unit whose type lacks flag `0x02`.
    held: bool,
}

pub struct AiV0 {
    rng: Lcg64,
    start: Lcg64,
    units: Vec<UnitInfo>,
    turn: i16,
    done: HashSet<usize>,
    production_done: bool,
}

impl AiV0 {
    fn unit_table(rules: &Rules) -> Vec<UnitInfo> {
        let tree = crate::research::TechTree::of(rules);
        (0..rules.unit_names().len())
            .map(|t| UnitInfo {
                role: rules.unit_role(t).unwrap_or(0),
                defense: rules.unit_defense(t).unwrap_or(0) as i32,
                attack: rules.unit_attack(t).unwrap_or(0) as i32,
                domain: rules.unit_domain(t).unwrap_or(0),
                civ_mask: rules.unit_civ_mask(t),
                cost: rules.unit_cost(t).unwrap_or(1).max(1) as i32,
                prereq: match rules.unit_prereq_raw(t) {
                    None | Some("nil") => None,
                    Some("no") => Some(None),
                    Some(a) => Some(tree.by_abbrev(a)),
                },
                unknown: rules.unit_prereq_raw(t).is_some_and(|a| tree.lacks(a)),
                held: rules.unit_domain(t).unwrap_or(0) == 0
                    && rules.unit_flags(t).unwrap_or(0) & 0x02 == 0,
            })
            .collect()
    }

    pub fn new(rules: &Rules, seed: u64, civ: u8) -> Self {
        let units = Self::unit_table(rules);
        let start =
            Lcg64::new((seed as u32) ^ 0x5eed_0000 ^ (civ as u32).wrapping_mul(0x0101_0101));
        AiV0 {
            rng: start.clone(),
            start,
            units,
            turn: i16::MIN,
            done: HashSet::new(),
            production_done: false,
        }
    }

    /// This player as [`AiV0::new`] made it.
    fn anew(&self) -> Self {
        AiV0 {
            rng: self.start.clone(),
            start: self.start.clone(),
            units: self.units.clone(),
            turn: i16::MIN,
            done: HashSet::new(),
            production_done: false,
        }
    }

    /// May this city build type `t`? A scenario's scripts can say otherwise than the rules.
    pub(crate) fn buildable(&self, obs: &Observation, city: usize, t: usize) -> bool {
        let shown = obs.city_economy.iter().find(|e| e.index == city);
        if let Some(units) = shown.and_then(|e| e.scripted_units.as_ref()) {
            return units.contains(&t);
        }
        if self.units[t].civ_mask & (1 << obs.civ) == 0 {
            return false;
        }
        match self.units[t].prereq {
            None => true,
            Some(None) => self.units[t].unknown && obs.units_of_nobodys_advance,
            Some(Some(k)) => obs.techs.get(k >> 3).is_some_and(|b| b >> (k & 7) & 1 != 0),
        }
    }

    fn best_defender(&self, obs: &Observation, city: usize) -> Option<usize> {
        let mut best: Option<(i32, usize)> = None;
        for (t, u) in self.units.iter().enumerate() {
            if u.role == ROLE_DEFEND && self.buildable(obs, city, t) {
                let score = u.defense * 100 / u.cost;
                if best.is_none_or(|(s, _)| score >= s) {
                    best = Some((score, t));
                }
            }
        }
        best.map(|(_, t)| t)
    }

    fn settler(&self, obs: &Observation, city: usize) -> Option<usize> {
        (0..self.units.len())
            .find(|&t| self.units[t].role == ROLE_SETTLE && self.buildable(obs, city, t))
    }

    fn tile(&self, obs: &Observation, x: i32, y: i32) -> Option<crate::player::TileView> {
        if y < 0 || y >= obs.h as i32 {
            return None;
        }
        let x = x.rem_euclid(obs.w2.max(1) as i32);
        let i = y as usize * (obs.w2 as usize / 2) + x as usize / 2;
        obs.seen.get(i).copied().flatten()
    }

    fn land(&self, obs: &Observation, x: i32, y: i32) -> bool {
        self.tile(obs, x, y)
            .is_some_and(|t| t.terrain != OCEAN_TERRAIN)
    }

    fn near_city(&self, obs: &Observation, x: i32, y: i32) -> i32 {
        obs.cities
            .iter()
            .map(|c| diamond_distance(obs.w2 as i32, false, c.x as i32, c.y as i32, x, y))
            .min()
            .unwrap_or(99)
    }

    fn production(&mut self, obs: &Observation) -> Option<Order> {
        let own_cities = obs.cities.iter().filter(|c| c.owner == obs.civ).count();
        for c in obs.cities.iter().filter(|c| c.owner == obs.civ) {
            let defended = obs.units.iter().any(|u| {
                u.owner == obs.civ
                    && (u.x, u.y) == (c.x, c.y)
                    && self
                        .units
                        .get(u.type_id as usize)
                        .is_some_and(|i| i.role == ROLE_DEFEND)
            });
            let want = if !defended {
                self.best_defender(obs, c.index)
            } else if c.size >= 2 && own_cities < MAX_CITIES {
                self.settler(obs, c.index)
                    .or_else(|| self.best_defender(obs, c.index))
            } else {
                self.best_defender(obs, c.index)
            };
            if let Some(t) = want {
                if c.building != Some(t as i8) && !self.done.contains(&(usize::MAX - c.index)) {
                    self.done.insert(usize::MAX - c.index);
                    return Some(Order::SetProduction {
                        city: c.index,
                        item: t as i8,
                    });
                }
            }
        }
        None
    }

    fn unit_order(&mut self, obs: &Observation) -> Option<Order> {
        let mine: Vec<_> = obs
            .units
            .iter()
            .filter(|u| u.owner == obs.civ && u.moves_left > 0 && !self.done.contains(&u.index))
            .cloned()
            .collect();
        let garrisons: HashSet<(u16, u16)> = HashSet::new();
        let mut garrisons = garrisons;
        for u in mine {
            let role = self.units.get(u.type_id as usize).map_or(0, |i| i.role);
            let (x, y) = (u.x as i32, u.y as i32);
            if role == ROLE_SETTLE {
                if self.near_city(obs, x, y) > 2 && self.land(obs, x, y) {
                    self.done.insert(u.index);
                    return Some(Order::FoundCity { unit: u.index });
                }
                let mut best: Option<(i32, u32, (i32, i32))> = None;
                for (dx, dy) in NEIGHBOURS {
                    let (nx, ny) = (x + dx, y + dy);
                    if !self.land(obs, nx, ny) {
                        continue;
                    }
                    let key = (self.near_city(obs, nx, ny), self.rng.next_u32());
                    if best.is_none_or(|(d, r, _)| (key.0, key.1) > (d, r)) {
                        best = Some((key.0, key.1, (nx, ny)));
                    }
                }
                self.done.insert(u.index);
                if let Some((_, _, (nx, ny))) = best {
                    return Some(Order::Move {
                        unit: u.index,
                        to: (nx.rem_euclid(obs.w2.max(1) as i32) as u16, ny as u16),
                    });
                }
                continue;
            }
            let in_city = obs
                .cities
                .iter()
                .any(|c| c.owner == obs.civ && (c.x, c.y) == (u.x, u.y));
            if in_city && role == ROLE_DEFEND && garrisons.insert((u.x, u.y)) {
                self.done.insert(u.index);
                continue;
            }
            // explore: the neighbour bordering the most unseen tiles
            let mut best: Option<(usize, u32, (i32, i32))> = None;
            for (dx, dy) in NEIGHBOURS {
                let (nx, ny) = (x + dx, y + dy);
                if !self.land(obs, nx, ny) {
                    continue;
                }
                let unseen = NEIGHBOURS
                    .iter()
                    .filter(|(ex, ey)| self.tile(obs, nx + ex, ny + ey).is_none())
                    .count();
                let key = (unseen, self.rng.next_u32());
                if best.is_none_or(|(s, r, _)| key > (s, r)) {
                    best = Some((key.0, key.1, (nx, ny)));
                }
            }
            self.done.insert(u.index);
            if let Some((_, _, (nx, ny))) = best {
                return Some(Order::Move {
                    unit: u.index,
                    to: (nx.rem_euclid(obs.w2.max(1) as i32) as u16, ny as u16),
                });
            }
        }
        None
    }
}

impl Player for AiV0 {
    fn learn_rules(&mut self, rules: &Rules) {
        self.units = Self::unit_table(rules);
    }

    fn fresh(&self) -> Box<dyn Player> {
        Box::new(self.anew())
    }

    fn act(&mut self, obs: &Observation) -> Order {
        if obs.turn != self.turn {
            self.turn = obs.turn;
            self.done.clear();
            self.production_done = false;
        }
        if !self.production_done {
            if let Some(o) = self.production(obs) {
                return o;
            }
            self.production_done = true;
        }
        self.unit_order(obs).unwrap_or(Order::EndTurn)
    }
}

/// Economy-aware RG-8 player (#82). Policy is engine-designed: maintain a
/// garrison, constrain settler support, invest in growth/science/tax buildings,
/// and fight only favorable nearby visible targets. No hidden world inputs.
/// Research uses Rules AI values, with lowest-ID ties. Original-like AI is
/// the separate v0.10 target.
pub struct AiV1 {
    base: AiV0,
    strategic: bool,
    research_values: Vec<i32>,
    terrain_food: Vec<i32>,
    visited: HashSet<(usize, u16, u16)>,
    pending_unit: Option<usize>,
    /// The tile the pending order moves to.
    pending_to: Option<(u16, u16)>,
    /// A zone of control has refused one of this player's steps: from then on
    /// it looks for zones before it steps, as the original's step finder does
    /// (`0x48ec47`).
    wary: bool,
    /// The steps [`AiV1::mark_zones`] put into `visited` for this order.
    barred: Vec<(usize, u16, u16)>,
}

impl AiV1 {
    pub fn new(rules: &Rules, seed: u64, civ: u8) -> Self {
        Self {
            base: AiV0::new(rules, seed, civ),
            strategic: false,
            research_values: rules
                .tech_defs()
                .iter()
                .map(|t| t.ai_value.unwrap_or(0))
                .collect(),
            terrain_food: (0..33)
                .map(|t| rules.terrain_yield(t, 0).unwrap_or(0))
                .collect(),
            visited: HashSet::new(),
            pending_unit: None,
            pending_to: None,
            wary: false,
            barred: Vec::new(),
        }
    }

    /// This player as it was built.
    fn anew(&self) -> Self {
        Self {
            base: self.base.anew(),
            strategic: self.strategic,
            research_values: self.research_values.clone(),
            terrain_food: self.terrain_food.clone(),
            visited: HashSet::new(),
            pending_unit: None,
            pending_to: None,
            wary: false,
            barred: Vec::new(),
        }
    }

    fn production(&mut self, obs: &Observation) -> Option<Order> {
        let own: Vec<_> = obs.cities.iter().filter(|c| c.owner == obs.civ).collect();
        let settlers = obs
            .units
            .iter()
            .filter(|u| {
                u.owner == obs.civ
                    && self
                        .base
                        .units
                        .get(u.type_id as usize)
                        .is_some_and(|u| u.role == ROLE_SETTLE)
            })
            .count();
        let budget: i32 = obs
            .city_economy
            .iter()
            .map(|c| c.finance.taxes - c.upkeep)
            .sum();
        for c in &own {
            let key = usize::MAX - c.index;
            if self.base.done.contains(&key) {
                continue;
            }
            self.base.done.insert(key);
            let Some(e) = obs.city_economy.iter().find(|e| e.index == c.index) else {
                continue;
            };
            let defended = obs.units.iter().any(|u| {
                u.owner == obs.civ
                    && (u.x, u.y) == (c.x, c.y)
                    && self
                        .base
                        .units
                        .get(u.type_id as usize)
                        .is_some_and(|u| u.defense > 0 && u.role != ROLE_SETTLE)
            });
            let building = |id: u8| e.buildings[id as usize / 8] & (1 << (id % 8)) != 0;
            let affordable = |id: u8| {
                e.available_improvements.contains(&id)
                    && (budget >= obs.improvement_upkeep[id as usize]
                        || obs.treasury >= 20 + 10 * obs.improvement_upkeep[id as usize])
            };
            // The type of unit a city is at; those beyond the byte's numbers above 0 in games with scripts only.
            let made = |v: &crate::player::CityView| {
                let item = v.building?;
                let kind = match e.scripted_units {
                    Some(_) => crate::scripts::unit_in_item(item)?,
                    None => usize::try_from(item).ok()?,
                };
                self.base.units.get(kind)
            };
            let mut want = None;
            if !defended {
                want = self.base.best_defender(obs, c.index).map(|t| t as i8);
            }
            if want.is_none() && e.unhappy > e.happy {
                want = [4, 14, 11]
                    .into_iter()
                    .find(|&id| affordable(id))
                    .map(|id| -(id as i8));
            }
            if want.is_none() && e.food_surplus > 0 {
                want = e
                    .growth_block
                    .filter(|&id| affordable(id))
                    .map(|id| -(id as i8));
            }
            if want.is_none() && self.strategic {
                let queued_settlers = own
                    .iter()
                    .filter(|v| {
                        v.index != c.index && made(v).is_some_and(|t| t.role == ROLE_SETTLE)
                    })
                    .count();
                if own.len() < 24
                    && c.size >= 2
                    && e.food_surplus >= 2
                    && settlers + queued_settlers < own.len() + 1
                    && e.net_shields > 0
                {
                    want = self.base.settler(obs, c.index).map(|id| id as i8);
                }
                let field = obs
                    .units
                    .iter()
                    .filter(|u| {
                        u.owner == obs.civ
                            && self
                                .base
                                .units
                                .get(u.type_id as usize)
                                .is_some_and(|t| t.role != ROLE_SETTLE && t.defense > 0)
                    })
                    .count();
                let queued_field = own
                    .iter()
                    .filter(|v| {
                        v.index != c.index
                            && made(v).is_some_and(|t| t.role != ROLE_SETTLE && t.defense > 0)
                    })
                    .count();
                if want.is_none() && field + queued_field < own.len() * 4 + 2 {
                    want = self
                        .base
                        .units
                        .iter()
                        .enumerate()
                        .filter(|(id, t)| {
                            t.role <= 1
                                && t.domain == 0
                                && t.attack > 0
                                && self.base.buildable(obs, c.index, *id)
                        })
                        .max_by_key(|(id, t)| (t.attack * 100 / t.cost, *id))
                        .map(|(id, _)| id as i8);
                }
            }
            let queued = own
                .iter()
                .filter(|v| v.index != c.index && made(v).is_some_and(|u| u.role == ROLE_SETTLE))
                .count();
            if want.is_none()
                && own.len() < 24
                && c.size >= 3
                && e.food_surplus >= 2
                && settlers + queued < own.len() / 3 + 1
                && e.net_shields > 0
            {
                want = self.base.settler(obs, c.index).map(|t| t as i8);
            }
            // Continue an investment once started, after urgent safety/growth
            // checks. Available excludes already completed improvements.
            if want.is_none()
                && c.building
                    .is_some_and(|t| t < 0 && affordable((-i16::from(t)) as u8))
            {
                continue;
            }
            if want.is_none() {
                let priorities = [
                    (
                        3,
                        e.food_surplus > 0 && c.size < 7 && e.growth_block.is_none(),
                    ),
                    (4, c.size >= 3),
                    (6, e.finance.science >= 2),
                    (5, e.finance.taxes + e.finance.luxuries >= 2),
                    (7, c.size >= 5),
                    (12, building(6) && e.finance.science >= 4),
                    (10, building(5) && e.finance.taxes >= 4),
                    (15, e.net_shields >= 6),
                    (2, true),
                ];
                want = priorities
                    .into_iter()
                    .find(|&(id, useful)| useful && affordable(id))
                    .map(|(id, _)| -(id as i8));
            }
            if want.is_none() && self.strategic {
                let attacks = obs
                    .units
                    .iter()
                    .filter(|u| {
                        u.owner == obs.civ
                            && self.base.units.get(u.type_id as usize).is_some_and(|t| {
                                t.domain == 0 && t.role == 0 && t.attack > t.defense
                            })
                    })
                    .count();
                let queued = own
                    .iter()
                    .filter(|other| {
                        other.index != c.index
                            && made(other).is_some_and(|t| t.role == 0 && t.attack > t.defense)
                    })
                    .count();
                if attacks + queued < own.len() / 2 + 1 {
                    want = self
                        .base
                        .units
                        .iter()
                        .enumerate()
                        .filter(|(id, t)| {
                            t.role <= 1
                                && t.domain == 0
                                && t.attack > t.defense
                                && self.base.buildable(obs, c.index, *id)
                        })
                        .max_by_key(|(id, t)| (t.attack * 100 / t.cost, *id))
                        .map(|(id, _)| id as i8);
                }
            }
            if want.is_none() {
                want = self.base.best_defender(obs, c.index).map(|t| t as i8);
            }
            if let Some(item) = want.filter(|&item| c.building != Some(item)) {
                return Some(Order::SetProduction {
                    city: c.index,
                    item,
                });
            }
        }
        None
    }

    fn unit_order(&mut self, obs: &Observation) -> Option<Order> {
        for u in obs
            .units
            .iter()
            .filter(|u| u.owner == obs.civ && u.moves_left > 0)
        {
            if self.base.done.contains(&u.index) {
                continue;
            }
            let Some(info) = self.base.units.get(u.type_id as usize) else {
                continue;
            };
            let in_city = obs
                .cities
                .iter()
                .any(|c| c.owner == obs.civ && (c.x, c.y) == (u.x, u.y));
            // Select the strongest present defender from the full observation,
            // including units that have already been visited by this player.
            let garrison = obs
                .units
                .iter()
                .filter(|v| v.owner == obs.civ && (v.x, v.y) == (u.x, u.y))
                .filter_map(|v| {
                    self.base
                        .units
                        .get(v.type_id as usize)
                        .filter(|t| t.defense > 0 && t.role != ROLE_SETTLE)
                        .map(|t| (t.defense, std::cmp::Reverse(v.index)))
                })
                .max()
                .map(|(_, index)| index.0);
            if in_city && garrison == Some(u.index) {
                self.base.done.insert(u.index);
                continue;
            }
            let (x, y) = (u.x as i32, u.y as i32);
            let food = self.base.tile(obs, x, y).map_or(0, |t| {
                self.terrain_food
                    .get(t.terrain as usize)
                    .copied()
                    .unwrap_or(0)
            });
            if info.role == ROLE_SETTLE && food >= 1 && self.base.near_city(obs, x, y) > 2 {
                self.base.done.insert(u.index);
                return Some(Order::FoundCity { unit: u.index });
            }
            self.visited.insert((u.index, u.x, u.y));
            let mut best = None;
            for (dx, dy) in NEIGHBOURS {
                let (nx, ny) = (x + dx, y + dy);
                if nx < 0 || nx >= obs.w2 as i32 {
                    continue;
                } // movement kernel has no seam crossing yet
                let Some(tile) = self.base.tile(obs, nx, ny) else {
                    continue;
                };
                if (info.domain == 0 && tile.terrain == OCEAN_TERRAIN)
                    || (info.domain == 2 && tile.terrain != OCEAN_TERRAIN)
                    || self.visited.contains(&(u.index, nx as u16, ny as u16))
                {
                    continue;
                }
                let enemy = obs
                    .units
                    .iter()
                    .filter(|v| v.owner != obs.civ && (v.x as i32, v.y as i32) == (nx, ny))
                    .filter_map(|v| self.base.units.get(v.type_id as usize))
                    .map(|v| v.defense)
                    .max();
                // Conservative visible-strength policy, not original combat AI.
                // Noncombatants never deliberately enter hostile units/cities.
                let foreign_city = obs
                    .cities
                    .iter()
                    .any(|c| c.owner != obs.civ && (c.x as i32, c.y as i32) == (nx, ny));
                if (enemy.is_some() || foreign_city)
                    && (info.attack <= 0
                        || info.role == ROLE_SETTLE
                        || enemy.is_some_and(|d| info.attack < 2 * d.max(1)))
                {
                    continue;
                }
                let danger = obs.units.iter().filter(|v| v.owner != obs.civ).any(|v| {
                    diamond_distance(obs.w2 as i32, false, v.x as i32, v.y as i32, nx, ny) <= 1
                });
                if info.role == ROLE_SETTLE && danger {
                    continue;
                }
                let unseen = NEIGHBOURS
                    .iter()
                    .filter(|&&(ex, ey)| self.base.tile(obs, nx + ex, ny + ey).is_none())
                    .count() as i32;
                let score = if info.role == ROLE_SETTLE {
                    let food = self
                        .terrain_food
                        .get(tile.terrain as usize)
                        .copied()
                        .unwrap_or(0);
                    self.base.near_city(obs, nx, ny).min(6) * 10 + food * 3 + unseen
                } else {
                    unseen * 4 + if enemy.is_some() { 20 } else { 0 } - i32::from(danger) * 2
                };
                let key = (score, self.base.rng.next_u32());
                if best.is_none_or(|(s, r, _, _)| key > (s, r)) {
                    best = Some((key.0, key.1, nx as u16, ny as u16));
                }
            }
            if let Some((_, _, nx, ny)) = best {
                self.pending_unit = Some(u.index);
                self.pending_to = Some((nx, ny));
                return Some(Order::Move {
                    unit: u.index,
                    to: (nx, ny),
                });
            }
            self.base.done.insert(u.index);
        }
        None
    }
}

impl AiV1 {
    /// Take the steps a zone of control would refuse, as far as this
    /// observation shows, out of the choice for the next order: from a tile
    /// beside a foreign unit to an empty one beside a foreign unit. The view
    /// names no treaties, so an ally's units count as well.
    fn mark_zones(&mut self, obs: &Observation) {
        for step in self.barred.drain(..) {
            self.visited.remove(&step);
        }
        if !self.wary {
            return;
        }
        let ocean = |x: u16, y: u16| {
            self.base
                .tile(obs, i32::from(x), i32::from(y))
                .map(|t| t.terrain == OCEAN_TERRAIN)
        };
        let around = |x: u16, y: u16| {
            NEIGHBOURS.iter().filter_map(move |&(dx, dy)| {
                let (nx, ny) = (obs.wrap_x(i32::from(x) + dx), i32::from(y) + dy);
                ((0..i32::from(obs.w2)).contains(&nx) && (0..i32::from(obs.h)).contains(&ny))
                    .then_some((nx as u16, ny as u16))
            })
        };
        let cities: HashSet<(u16, u16)> = obs.cities.iter().map(|c| (c.x, c.y)).collect();
        let mut zones = HashSet::new();
        for f in obs.units.iter().filter(|f| f.owner != obs.civ) {
            let here = ocean(f.x, f.y);
            zones.extend(
                around(f.x, f.y).filter(|&(x, y)| ocean(x, y) == here && !cities.contains(&(x, y))),
            );
        }
        if zones.is_empty() {
            return;
        }
        let units: HashSet<(u16, u16)> = obs.units.iter().map(|u| (u.x, u.y)).collect();
        for u in obs.units.iter().filter(|u| {
            u.owner == obs.civ
                && u.moves_left > 0
                && zones.contains(&(u.x, u.y))
                && ocean(u.x, u.y) == Some(false)
        }) {
            let held = self.base.units.get(usize::from(u.type_id));
            if !held.is_some_and(|t| t.held) {
                continue;
            }
            for (x, y) in around(u.x, u.y) {
                let step = (u.index, x, y);
                if zones.contains(&(x, y)) && !units.contains(&(x, y)) && self.visited.insert(step)
                {
                    self.barred.push(step);
                }
            }
        }
    }

    /// Forgets the last turn, at the first look at a new one.
    fn begin(&mut self, obs: &Observation) {
        if self.base.turn != obs.turn {
            self.base.turn = obs.turn;
            self.base.done.clear();
            self.base.production_done = false;
            self.visited.clear();
            self.pending_unit = None;
            self.pending_to = None;
            self.barred.clear();
        }
    }

    fn act_with_research(&mut self, obs: &Observation, research: bool, production: bool) -> Order {
        self.begin(obs);
        let to = self.pending_to.take();
        if let Some(unit) = self.pending_unit.take() {
            if let (Some((x, y)), Some(OrderResult::Rejected(ZONE_REFUSED | CLOSED_REFUSED))) =
                (to, &obs.last_result)
            {
                // A zone of control or closed terrain refused this one step and spent nothing:
                // the tile is out for this turn, the unit may take another.
                self.visited.insert((unit, x, y));
                self.wary = true;
            } else if matches!(
                obs.last_result,
                Some(crate::player::OrderResult::Rejected(_))
            ) {
                self.base.done.insert(unit);
            }
        }
        self.mark_zones(obs);
        if research
            && obs
                .research
                .target
                .is_none_or(|t| !obs.research.available.contains(&t))
        {
            if let Some(&advance) = obs.research.available.iter().max_by_key(|&&t| {
                (
                    self.research_values.get(t).copied().unwrap_or(0),
                    std::cmp::Reverse(t),
                )
            }) {
                return Order::SetResearch { advance };
            }
        }
        if production && !self.base.production_done {
            if let Some(order) = self.production(obs) {
                return order;
            }
            self.base.production_done = true;
        }
        self.unit_order(obs).unwrap_or(Order::EndTurn)
    }
}

impl Player for AiV1 {
    fn learn_rules(&mut self, rules: &Rules) {
        self.base.learn_rules(rules);
    }

    fn fresh(&self) -> Box<dyn Player> {
        Box::new(self.anew())
    }

    fn act(&mut self, obs: &Observation) -> Order {
        self.act_with_research(obs, true, true)
    }
}

/// Original-derived research, with AI v1 economy/movement as the initial
/// foundation. Only own observations enter scoring. Foreign caches are unknown,
/// so this is not full native decision parity. Its policy ID is checkpointed.
pub struct BuiltInAi {
    base: AiV1,
    production: bool,
    researches: bool,
    tables: crate::ai_research::ValueRules,
    leaders: Vec<i8>,
    domains: Vec<Option<u8>>,
    groups: Vec<i8>,
    leader_groups: Vec<[u8; 8]>,
    rng: crate::combat::CrtRand,
    start: crate::combat::CrtRand,
    terrain_defense: Vec<i32>,
    /// Unit types with the paratrooper flag, the paradrop range and the
    /// (unit, turn) drops already tried: the observation-limited paradrop
    /// policy of `strategy.rs`.
    paratroopers: Vec<bool>,
    paradrop_range: i32,
    paradrop_tried: Vec<(usize, i16)>,
    /// Units the pillage block already ordered this turn (a refused order
    /// must not repeat).
    pillage_tried: Vec<(usize, i16)>,
    /// Units another policy orders ([`second`]); none in `builtin-1`.
    kept: HashSet<usize>,
}

/// A number as the original reads it from a leader's row (`0x4868bf`, `atoi`): up to the first other character. One old
/// scenario has `-1      1` where a comma is missing.
fn leading_number(field: &str) -> Option<i8> {
    let field = field.trim();
    let digits = field.strip_prefix('-').unwrap_or(field);
    let n = digits.bytes().take_while(u8::is_ascii_digit).count();
    field[..field.len() - digits.len() + n].parse().ok()
}

impl BuiltInAi {
    pub const POLICY: &'static str = "builtin-1";

    pub fn new(rules: &Rules, seed: u64, civ: u8) -> Result<Self, String> {
        let tables = crate::ai_research::ValueRules::from_rules(rules)?;
        let leaders = rules
            .section("LEADERS")
            .ok_or("built-in AI requires LEADERS")?
            .rows
            .iter()
            .take(21)
            .map(|r| {
                r.get(9)
                    .and_then(|n| leading_number(n))
                    .ok_or_else(|| "invalid built-in leader modifier".to_string())
            })
            .collect::<Result<Vec<i8>, _>>()?;
        if leaders.len() != 21 {
            return Err("built-in AI requires 21 leaders".into());
        }
        let mut groups = vec![-1; tables.advances.len()];
        if let Some(s) = rules.section("CIVILIZE2") {
            for (i, row) in s.rows.iter().take(groups.len()).enumerate() {
                groups[i] = row
                    .first()
                    .and_then(|n| n.parse::<i8>().ok())
                    .filter(|n| (-1..8).contains(n))
                    .ok_or("invalid built-in technology group")?;
            }
        }
        let mut leader_groups = vec![[0; 8]; 21];
        if let Some(s) = rules.section("LEADERS2") {
            for (i, row) in s.rows.iter().take(21).enumerate() {
                let raw = row.first().ok_or("missing built-in leader group flags")?;
                if raw.len() != 8 || !raw.bytes().all(|b| b.is_ascii_digit()) {
                    return Err("invalid built-in leader group flags".into());
                }
                for (to, from) in leader_groups[i].iter_mut().zip(raw.bytes()) {
                    *to = from - b'0';
                }
            }
        }
        let start = crate::combat::CrtRand::new(
            (seed as u32) ^ ((seed >> 32) as u32) ^ u32::from(civ).wrapping_mul(0x9e37_79b9),
        );
        Ok(Self {
            base: {
                let mut base = AiV1::new(rules, seed, civ);
                base.strategic = true;
                base
            },
            production: true,
            researches: true,
            tables,
            leaders,
            terrain_defense: (0..33)
                .map(|i| rules.terrain_defense(i).unwrap_or(2) as i32)
                .collect(),
            domains: (0..80).map(|i| rules.unit_domain(i)).collect(),
            paratroopers: (0..80)
                .map(|i| rules.unit_flags(i).unwrap_or(0) & crate::airdrop::FLAG_PARATROOPER != 0)
                .collect(),
            paradrop_range: i32::from(
                rules
                    .cosmic_row(crate::airdrop::COSMIC_PARADROP_RANGE)
                    .unwrap_or(0) as u8,
            ),
            paradrop_tried: Vec::new(),
            pillage_tried: Vec::new(),
            kept: HashSet::new(),
            groups,
            leader_groups,
            rng: start.clone(),
            start,
        })
    }

    /// Without production and research, which `original-units-1` leaves to the original's rules.
    pub(crate) fn without_economy(mut self) -> Self {
        (self.production, self.researches) = (false, false);
        self
    }

    fn research(&mut self, obs: &Observation) -> Option<Order> {
        use crate::ai_research::{choose, value, Candidate, Context, ValueCity, ValueContext};
        if obs
            .research
            .target
            .is_some_and(|id| obs.research.available.contains(&id))
        {
            return None;
        }
        let leader = usize::try_from(obs.leader_id).ok()?;
        let modifier = *self.leaders.get(leader)?;
        let scenario_flags = obs.scenario_flags?;
        let own: Vec<_> = obs.cities.iter().filter(|c| c.owner == obs.civ).collect();
        // Preserve stable host indices without copying any foreign city data.
        let extent = own.iter().map(|c| c.index + 1).max().unwrap_or(0);
        let mut cities = vec![
            ValueCity {
                owner: 0,
                size: 0,
                live: false
            };
            extent
        ];
        for c in own {
            cities[c.index] = ValueCity {
                owner: c.owner,
                size: c.size as u8 as i8,
                live: true,
            };
        }
        let mut state = ValueContext {
            civ: obs.civ,
            human_mask: 0,
            game_flags: obs.research_flags,
            scenario_flags,
            leader_id: obs.leader_id,
            leader_modifier: modifier,
            acquired: [0; 8],
            reputations: [0; 8],
            treaties: [0; 8],
            city_landmasses: [[0; 256]; 8],
            tech_owner_masks: std::array::from_fn(|i| {
                if obs.techs[i / 8] & (1 << (i % 8)) != 0 {
                    1 << obs.civ
                } else {
                    0
                }
            }),
            sea_units: obs
                .units
                .iter()
                .filter(|u| {
                    u.owner == obs.civ && self.domains.get(u.type_id as usize) == Some(&Some(2))
                })
                .count() as i16,
            cities,
            wonder_cities: obs
                .own_wonders
                .map(|host| host.and_then(|i| i16::try_from(i).ok()).unwrap_or(-1)),
        };
        state.acquired[obs.civ as usize] =
            obs.techs.iter().map(|b| b.count_ones()).sum::<u32>() as u8;
        let candidate = |id: usize| Candidate {
            eligible: obs.research.available.contains(&id)
                && (self.groups[id] < 0
                    || self.leader_groups[leader][self.groups[id] as usize] == 0),
            value: value(&self.tables, &state, id).unwrap_or(1),
        };
        let candidates: Vec<_> = (0..self.groups.len()).map(candidate).collect();
        choose(
            &candidates,
            Context {
                human: false,
                difficulty: 0,
                acquired: 0,
            },
            &mut self.rng,
        )
        .map(|advance| Order::SetResearch { advance })
    }
}

impl BuiltInAi {
    /// This player as it was built.
    fn anew(&self) -> Self {
        Self {
            base: self.base.anew(),
            production: self.production,
            researches: self.researches,
            tables: self.tables.clone(),
            leaders: self.leaders.clone(),
            domains: self.domains.clone(),
            groups: self.groups.clone(),
            leader_groups: self.leader_groups.clone(),
            rng: self.start.clone(),
            start: self.start.clone(),
            terrain_defense: self.terrain_defense.clone(),
            paratroopers: self.paratroopers.clone(),
            paradrop_range: self.paradrop_range,
            paradrop_tried: Vec::new(),
            pillage_tried: Vec::new(),
            kept: HashSet::new(),
        }
    }

    /// Production, Settlers and units: what is left when research, the paradrop and the pillage have been asked.
    fn cities_and_units(&mut self, obs: &Observation) -> Order {
        let order = self.base.act_with_research(obs, false, self.production);
        let mut chosen = self.strategic_order(obs, order);
        if chosen == Order::EndTurn {
            // The baseline may have refused every neighbouring enemy because
            // of its stricter strength threshold. Reconsider free field units
            // against the campaign policy's visible-strength estimate.
            for unit in obs
                .units
                .iter()
                .filter(|u| u.owner == obs.civ && u.moves_left > 0)
            {
                if self.is_garrison(obs, unit) || self.kept.contains(&unit.index) {
                    continue;
                }
                let candidate = self.strategic_order(
                    obs,
                    Order::Move {
                        unit: unit.index,
                        to: (unit.x, unit.y),
                    },
                );
                if matches!(candidate, Order::Move {to,..} if to != (unit.x, unit.y))
                    || matches!(
                        candidate,
                        Order::FoundCity { .. } | Order::OccupyCity { .. }
                    )
                {
                    chosen = candidate;
                    break;
                }
            }
        }
        if let Order::Move { unit, .. } | Order::OccupyCity { unit, .. } = chosen {
            self.base.base.done.remove(&unit);
            self.base.pending_unit = Some(unit);
            self.base.pending_to = match chosen {
                Order::Move { to, .. } => Some(to),
                _ => None,
            };
            if let Some(u) = obs.units.iter().find(|u| u.index == unit) {
                self.base.visited.insert((unit, u.x, u.y));
            }
        }
        chosen
    }
}

impl Player for BuiltInAi {
    fn learn_rules(&mut self, rules: &Rules) {
        self.base.learn_rules(rules);
    }

    fn fresh(&self) -> Box<dyn Player> {
        Box::new(self.anew())
    }

    /// Only the choice of production does, once a turn ([`AiV1::production`]).
    fn reads_economy(&self, turn: i16) -> bool {
        self.production && (self.base.base.turn != turn || !self.base.base.production_done)
    }

    fn act(&mut self, obs: &Observation) -> Order {
        if self.researches {
            if let Some(order) = self.research(obs) {
                return order;
            }
        }
        if let Some(order) = self.paradrop_order(obs) {
            return order;
        }
        if let Some(order) = self.pillage_order(obs) {
            return order;
        }
        self.cities_and_units(obs)
    }
}

#[cfg(test)]
mod tests {
    use crate::player::{Game, Player};
    use crate::tests_support::synthetic_save_bytes;

    const RULES: &str = "@COSMIC\n3 ; road\n2 ; trireme\n2 ; food\n10 ; food rows\n\
10 ; shield rows\n@UNITS\nSettlers, nil, 0, 1., 0, 0a, 1d, 1h, 1f, 3, 0, 5, nil, 000000000000000\n\
Warriors, nil, 0, 1., 0, 1a, 1d, 1h, 1f, 1, 0, 1, nil, 000000000000000\n\
@IMPROVE\nNothing, 0, 0, nil\nPalace, 10, 0, nil\n\
@TERRAIN\nDesert, 1, 2, 0, 1, 0\nPlains, 1, 2, 1, 1, 0\nGrassland, 1, 2, 2, 0, 0\n";

    fn run(seed: u64) -> String {
        let rules = tot_kit::parse_rules(RULES);
        let mut g = Game::new("s.sav", &synthetic_save_bytes(), seed, rules, None).unwrap();
        for civ in 1..8u8 {
            let p: Box<dyn Player> = Box::new(super::AiV0::new(&g.rules, seed, civ));
            g.players[civ as usize] = Some(p);
        }
        for _ in 0..15 {
            g.play_turn();
        }
        g.log().to_string()
    }

    /// AI v0 is deterministic and every logged game replays.
    #[test]
    fn a_leaders_number_ends_at_the_first_other_character() {
        let read = [" 1", "-1", "0", "-1      1", "1x"].map(super::leading_number);
        assert_eq!(read, [Some(1), Some(-1), Some(0), Some(-1), Some(1)]);
        assert_eq!(["", "-", "nil"].map(super::leading_number), [None; 3]);
    }

    #[test]
    fn ai_games_are_deterministic_and_replay() {
        let a = run(4);
        assert_eq!(a, run(4));
        let rules = tot_kit::parse_rules(RULES);
        Game::replay("s.sav", &synthetic_save_bytes(), rules, None, &a).unwrap();
        assert!(
            a.contains("= prod-set") || a.contains("= moved"),
            "the AI acts"
        );
    }

    /// #803: a computer player whose step a zone of control refuses neither
    /// repeats it that turn nor spends its turn on refusals: it takes another
    /// step and looks for zones from then on.
    #[test]
    fn a_refused_step_is_not_repeated_and_later_ones_are_avoided() {
        use crate::campaign::{AiPolicy, Campaign};
        let rules = format!(
            "{}\n{}",
            include_str!("../tests/fixtures/campaign-rules.txt"),
            include_str!("../tests/fixtures/builtin-settings.txt")
        );
        let config = crate::newgame::NewGameConfig {
            world: crate::worldgen::WorldConfig {
                seed: 2,
                ..Default::default()
            },
            gameplay_seed: 2,
            ..Default::default()
        };
        let mut campaign =
            Campaign::with_policy(config, tot_kit::parse_rules(&rules), AiPolicy::BuiltIn1)
                .unwrap();
        campaign.advance(180).unwrap();
        let zone = crate::movement::ZONE_REFUSED.replace(' ', "_");
        let mut refused = std::collections::BTreeMap::<&str, usize>::new();
        let mut moved = 0;
        for line in campaign.game.log().lines() {
            if let Some((order, _)) = line.split_once(&format!(" = rejected {zone}")) {
                *refused.entry(order).or_default() += 1;
            }
            moved += usize::from(line.ends_with("= moved"));
        }
        assert!(!refused.is_empty(), "the campaign meets zones of control");
        assert!(refused.values().all(|&n| n == 1), "{refused:?}");
        assert!(refused.len() * 10 < moved, "{} of {moved}", refused.len());
    }

    /// A player that is always shown everything.
    struct Shown(Box<dyn Player>);

    impl Player for Shown {
        fn act(&mut self, obs: &crate::player::Observation) -> crate::player::Order {
            self.0.act(obs)
        }

        fn blind(
            &mut self,
            last: Option<&crate::player::OrderResult>,
        ) -> Option<crate::player::Order> {
            self.0.blind(last)
        }

        fn fresh(&self) -> Box<dyn Player> {
            Box::new(Shown(self.0.fresh()))
        }
    }

    /// What a player says it does not read is left out of its view, and its game is the same.
    #[test]
    fn a_view_without_the_economy_gives_the_same_game() {
        use crate::campaign::AiPolicy;
        let rules = tot_kit::parse_rules(&format!(
            "{}\n{}",
            include_str!("../tests/fixtures/campaign-rules.txt"),
            include_str!("../tests/fixtures/builtin-settings.txt")
        ));
        for policy in [AiPolicy::BuiltIn1, AiPolicy::OriginalUnits1] {
            let play = |shown: bool| {
                let config = crate::newgame::NewGameConfig {
                    world: crate::worldgen::WorldConfig {
                        seed: 3,
                        width: 40,
                        height: 30,
                        ..Default::default()
                    },
                    gameplay_seed: 3,
                    ..Default::default()
                };
                let mut g = Game::generated(config, rules.clone()).unwrap();
                let civs: Vec<u8> = g.world.living_civs().into_iter().collect();
                for civ in civs {
                    let player = policy.player(&g.rules, 3, civ).unwrap();
                    g.players[usize::from(civ)] = Some(if shown {
                        Box::new(Shown(player))
                    } else {
                        player
                    });
                }
                (0..60).for_each(|_| g.play_turn());
                g.log().to_string()
            };
            let log = play(false);
            assert!(log == play(true), "{policy:?}");
            assert_eq!(log.contains("= prod-set"), policy == AiPolicy::BuiltIn1);
        }
    }

    /// The tiles a civ sees are those of [`crate::WorldState::sees_now`], each once and in order.
    #[test]
    fn the_visible_tiles_are_those_it_sees() {
        let mut g = Game::new(
            "s.sav",
            &synthetic_save_bytes(),
            1,
            tot_kit::parse_rules(RULES),
            None,
        )
        .unwrap();
        g.world.units[0].x = 0;
        g.world.units[0].y = 0;
        let w = &g.world;
        for civ in 0..8 {
            let (columns, rows) = (w.map.stored_w as u16, w.map.stored_h as u16);
            let tiles = (0..rows).flat_map(|y| (0..columns).map(move |x| (2 * x + y % 2, y)));
            let seen: Vec<usize> = tiles
                .enumerate()
                .filter_map(|(i, (x, y))| w.sees_now(&g.rules, civ, x, y).then_some(i))
                .collect();
            assert_eq!(w.visible_indices(&g.rules, civ), seen, "{civ}");
        }
    }
}
