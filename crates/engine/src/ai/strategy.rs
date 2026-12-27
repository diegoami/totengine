//! Observation-only campaign movement. These are engine policies, not a port
//! of the original unit-AI scoring. Paths use known land and cannot cross seams.
use super::{BuiltInAi, NEIGHBOURS, ROLE_SETTLE};
use crate::pillage::PARTISANS;
use crate::placement::diamond_distance;
use crate::player::{Observation, Order, UnitView};
use std::collections::VecDeque;

impl BuiltInAi {
    /// Paradrop, as far as an observation shows it (engine policy, after the
    /// original's block `0x5115e7`, `WorldState::ai_paradrop_target`): a
    /// paratrooper in a city of its civ drops once a turn on the first visible
    /// foreign city within the paradrop range that shows no units, unless one
    /// of this civ's units stands next to it (the original gives such a city
    /// up). Treaties and hidden units are unseen: like the rest of this
    /// policy, every foreign civ is a target, and the engine refuses a drop a
    /// treaty or a hidden unit forbids.
    pub(super) fn paradrop_order(&mut self, obs: &Observation) -> Option<Order> {
        if self.paradrop_range <= 0 {
            return None;
        }
        self.paradrop_tried.retain(|&(_, turn)| turn == obs.turn);
        let w2 = i32::from(obs.w2);
        let air = |a: (u16, u16), b: (u16, u16)| {
            let mut dx = (i32::from(a.0) - i32::from(b.0)).abs();
            if obs.wraps && w2 / 2 < dx {
                dx = w2 - dx;
            }
            (dx + (i32::from(a.1) - i32::from(b.1)).abs()) >> 1
        };
        for u in obs.units.iter().filter(|u| {
            u.owner == obs.civ
                && u.moves_left > 0
                && self.paratroopers.get(usize::from(u.type_id)) == Some(&true)
        }) {
            let from = (u.x, u.y);
            if self.paradrop_tried.contains(&(u.index, obs.turn))
                || !obs
                    .cities
                    .iter()
                    .any(|c| c.owner == obs.civ && (c.x, c.y) == from)
            {
                continue;
            }
            for city in obs.cities.iter().filter(|c| c.owner != obs.civ) {
                let at = (city.x, city.y);
                if air(from, at) > self.paradrop_range || obs.units.iter().any(|o| (o.x, o.y) == at)
                {
                    continue;
                }
                let own_next_door = NEIGHBOURS.iter().any(|&(dx, dy)| {
                    let x = i32::from(at.0) + dx;
                    let x = if obs.wraps { x.rem_euclid(w2) } else { x };
                    let y = i32::from(at.1) + dy;
                    (0..w2).contains(&x)
                        && (0..i32::from(obs.h)).contains(&y)
                        && air(from, (x as u16, y as u16)) <= self.paradrop_range
                        && obs.units.iter().any(|o| {
                            o.owner == obs.civ && (i32::from(o.x), i32::from(o.y)) == (x, y)
                        })
                });
                if own_next_door {
                    continue;
                }
                self.paradrop_tried.push((u.index, obs.turn));
                return Some(Order::Paradrop {
                    unit: u.index,
                    to: at,
                    sure: false,
                });
            }
        }
        None
    }

    /// The original AI's pillage block (`0x509a51` block `0x50b3ca`,
    /// `WorldState::ai_pillage_block`) as far as an observation shows it: a land
    /// unit that can attack, with at most one move left, standing on
    /// irrigation, a mine or a fortress (a road for Partisans) outside a city,
    /// with no enemy beside it to attack and a human civ's city the nearest one
    /// it knows, destroys it (the worker's own pick, no question: the AI's civ
    /// is no human's). The original's "no neighbour scores 99 or more" is
    /// approximated by "no enemy unit adjacent" (engine policy).
    pub(super) fn pillage_order(&mut self, obs: &Observation) -> Option<Order> {
        if obs.human_mask == 0 {
            return None;
        }
        self.pillage_tried.retain(|&(_, turn)| turn == obs.turn);
        let columns = usize::from(obs.w2) / 2;
        let at = |x: u16, y: u16| usize::from(y) * columns + usize::from(x) / 2;
        for u in obs
            .units
            .iter()
            .filter(|u| u.owner == obs.civ && (1..=obs.movement_parts).contains(&u.moves_left))
            .cloned()
            .collect::<Vec<_>>()
        {
            let u = &u;
            if self.pillage_tried.contains(&(u.index, obs.turn)) {
                continue;
            }
            let Some(kind) = self.base.base.units.get(usize::from(u.type_id)) else {
                continue;
            };
            let imp = obs.improvements.get(at(u.x, u.y)).copied().unwrap_or(0);
            let city_here = obs.cities.iter().any(|c| (c.x, c.y) == (u.x, u.y));
            if kind.attack <= 0
                || kind.domain != 0
                || city_here
                || !(imp & 0x4C != 0 || (u.type_id == PARTISANS && imp & 0x10 != 0))
            {
                continue;
            }
            let enemy_beside = NEIGHBOURS.iter().any(|&(dx, dy)| {
                obs.units.iter().any(|o| {
                    o.owner != obs.civ
                        && i32::from(o.x) == i32::from(u.x) + dx
                        && i32::from(o.y) == i32::from(u.y) + dy
                })
            });
            if enemy_beside {
                continue;
            }
            // The nearest known city of any civ; a tie goes to the later one.
            let w2 = i32::from(obs.w2);
            let mut best: Option<(i32, u8)> = None;
            for c in &obs.cities {
                let mut dx = (i32::from(c.x) - i32::from(u.x)).abs();
                if obs.wraps && w2 / 2 < dx {
                    dx = w2 - dx;
                }
                let d = (dx + (i32::from(c.y) - i32::from(u.y)).abs()) >> 1;
                if best.is_none_or(|(b, _)| d <= b) {
                    best = Some((d, c.owner));
                }
            }
            if best.is_some_and(|(_, owner)| obs.human_mask & (1 << (owner & 7)) != 0) {
                self.pillage_tried.push((u.index, obs.turn));
                return Some(Order::Pillage {
                    unit: u.index,
                    choice: 0,
                    sure: false,
                });
            }
        }
        None
    }

    pub(super) fn is_garrison(&self, obs: &Observation, unit: &UnitView) -> bool {
        if !obs
            .cities
            .iter()
            .any(|c| c.owner == obs.civ && (c.x, c.y) == (unit.x, unit.y))
        {
            return false;
        }
        obs.units
            .iter()
            .filter(|u| u.owner == obs.civ && (u.x, u.y) == (unit.x, unit.y))
            .filter_map(|u| {
                self.base
                    .base
                    .units
                    .get(u.type_id as usize)
                    .filter(|t| t.defense > 0 && t.role != ROLE_SETTLE)
                    .map(|t| (t.defense, std::cmp::Reverse(u.index)))
            })
            .max()
            .is_some_and(|(_, index)| index.0 == unit.index)
    }
    fn passable(&self, obs: &Observation, x: i32, y: i32) -> bool {
        x >= 0
            && x < i32::from(obs.w2)
            && y >= 0
            && y < i32::from(obs.h)
            && self
                .base
                .base
                .tile(obs, x, y)
                .is_some_and(|t| t.terrain != 10)
    }
    fn safe_attack(&self, obs: &Observation, unit: &UnitView, at: (u16, u16)) -> bool {
        let Some(att) = self.base.base.units.get(unit.type_id as usize) else {
            return false;
        };
        if att.attack <= 0 || att.role == ROLE_SETTLE {
            return false;
        }
        let Some(tile) = self.base.base.tile(obs, i32::from(at.0), i32::from(at.1)) else {
            return false;
        };
        let attack = att.attack * if unit.veteran { 12 } else { 8 };
        let terrain = self
            .terrain_defense
            .get(tile.terrain as usize)
            .copied()
            .unwrap_or(2)
            + i32::from(tile.river);
        let city = obs
            .cities
            .iter()
            .any(|c| c.owner != obs.civ && (c.x, c.y) == at);
        let defense = obs
            .units
            .iter()
            .filter(|u| u.owner != obs.civ && (u.x, u.y) == at)
            .filter_map(|u| {
                self.base
                    .base
                    .units
                    .get(u.type_id as usize)
                    .map(|t| t.defense * terrain * if u.veteran { 6 } else { 4 })
            })
            .max()
            .unwrap_or(0);
        // Unknown fortifications/health make this an estimate, with a margin.
        let defense = if city { defense * 3 / 2 } else { defense };
        attack * 4 >= defense.max(1) * 5
    }
    fn path(&self, obs: &Observation, unit: &UnitView, target: (u16, u16)) -> Option<(u16, u16)> {
        let width = usize::from(obs.w2) / 2;
        if width == 0 {
            return None;
        }
        let index = |x: u16, y: u16| usize::from(y) * width + usize::from(x) / 2;
        let start = index(unit.x, unit.y);
        let end = index(target.0, target.1);
        let mut parents = vec![usize::MAX; obs.seen.len()];
        if start >= parents.len() || end >= parents.len() || start == end {
            return None;
        }
        // Where foreigners stand, and for Settlers the tiles beside their units: asked for every tile below.
        let settles = self.base.base.units[unit.type_id as usize].role == ROLE_SETTLE;
        let (mut taken, mut near) = (vec![false; parents.len()], Vec::new());
        // The path stays on the tiles of its unit's kind of row and column, as every tile of the map is.
        let of_the_map = |x: u16, y: u16| (x ^ y ^ unit.x ^ unit.y) & 1 == 0 && x < obs.w2;
        let foreign = obs.units.iter();
        let foreign = foreign.filter(|u| u.owner != obs.civ && of_the_map(u.x, u.y));
        let cities = obs.cities.iter();
        let cities = cities.filter(|c| c.owner != obs.civ && of_the_map(c.x, c.y));
        let places = foreign.clone().map(|u| (u.x, u.y));
        for (x, y) in places.chain(cities.map(|c| (c.x, c.y))) {
            if let Some(tile) = taken.get_mut(index(x, y)) {
                *tile = true;
            }
        }
        if settles {
            near = vec![false; parents.len()];
            let w2 = i32::from(obs.w2);
            for u in foreign {
                for (dx, dy) in NEIGHBOURS.into_iter().chain([(0, 0)]) {
                    let (x, y) = (i32::from(u.x) + dx, i32::from(u.y) + dy);
                    if (0..i32::from(obs.h)).contains(&y) {
                        if let Some(tile) = near.get_mut(index(x.rem_euclid(w2) as u16, y as u16)) {
                            *tile = true;
                        }
                    }
                }
            }
        }
        let mut queue = VecDeque::from([(unit.x, unit.y)]);
        parents[start] = start;
        while let Some((x, y)) = queue.pop_front() {
            for (dx, dy) in NEIGHBOURS {
                let (nx, ny) = (i32::from(x) + dx, i32::from(y) + dy);
                if !self.passable(obs, nx, ny) {
                    continue;
                }
                let next = (nx as u16, ny as u16);
                let ni = index(next.0, next.1);
                if parents[ni] != usize::MAX
                    || self.base.visited.contains(&(unit.index, next.0, next.1))
                {
                    continue;
                }
                if taken[ni] && (next != target || !self.safe_attack(obs, unit, next)) {
                    continue;
                }
                if settles && near[ni] {
                    continue;
                }
                parents[ni] = index(x, y);
                if ni == end {
                    let mut step = ni;
                    while parents[step] != start {
                        step = parents[step];
                    }
                    let y = step / width;
                    let x = 2 * (step % width) + (y % 2);
                    return Some((x as u16, y as u16));
                }
                queue.push_back(next);
            }
        }
        None
    }
    pub(super) fn strategic_order(&self, obs: &Observation, order: Order) -> Order {
        let unit = match order {
            Order::Move { unit, .. } | Order::FoundCity { unit } => unit,
            _ => return order,
        };
        let Some(u) = obs.units.iter().find(|u| u.index == unit) else {
            return order;
        };
        let Some(info) = self.base.base.units.get(u.type_id as usize) else {
            return order;
        };
        if info.domain != 0 {
            return order;
        }
        let distance = |at: (u16, u16)| {
            diamond_distance(
                i32::from(obs.w2),
                false,
                i32::from(u.x),
                i32::from(u.y),
                i32::from(at.0),
                i32::from(at.1),
            )
        };
        let mut goals = Vec::new();
        if info.role == ROLE_SETTLE {
            for (i, tile) in obs.seen.iter().enumerate() {
                let Some(tile) = tile else {
                    continue;
                };
                if tile.terrain == 10 {
                    continue;
                }
                let y = i / (usize::from(obs.w2) / 2);
                let x = 2 * (i % (usize::from(obs.w2) / 2)) + y % 2;
                let at = (x as u16, y as u16);
                let d = distance(at);
                if d > 8 || self.base.base.near_city(obs, x as i32, y as i32) <= 3 {
                    continue;
                }
                let food = self
                    .base
                    .terrain_food
                    .get(tile.terrain as usize)
                    .copied()
                    .unwrap_or(0);
                if food < 2 {
                    continue;
                }
                let ring = NEIGHBOURS
                    .iter()
                    .filter_map(|(dx, dy)| self.base.base.tile(obs, x as i32 + dx, y as i32 + dy))
                    .map(|t| {
                        self.base
                            .terrain_food
                            .get(t.terrain as usize)
                            .copied()
                            .unwrap_or(0)
                    })
                    .sum::<i32>();
                goals.push((food * 10 + ring - d, at));
            }
            goals.sort_by_key(|&(score, at)| (std::cmp::Reverse(score), at));
            for (_, at) in goals {
                if at == (u.x, u.y) {
                    return Order::FoundCity { unit };
                }
                if let Some(to) = self.path(obs, u, at) {
                    return Order::Move { unit, to };
                }
            }
        } else {
            for city in &obs.cities {
                let at = (city.x, city.y);
                if city.owner == obs.civ {
                    let guarded = obs.units.iter().any(|u| {
                        u.owner == obs.civ
                            && (u.x, u.y) == at
                            && self
                                .base
                                .base
                                .units
                                .get(u.type_id as usize)
                                .is_some_and(|t| t.defense > 0 && t.role != ROLE_SETTLE)
                    });
                    if !guarded && info.defense > 0 {
                        goals.push((1000 - distance(at), at));
                    }
                } else if self.safe_attack(obs, u, at) {
                    goals.push((500 - distance(at), at));
                }
            }
            for other in obs.units.iter().filter(|other| other.owner != obs.civ) {
                let at = (other.x, other.y);
                if self.safe_attack(obs, u, at) {
                    goals.push((300 - distance(at), at));
                }
            }
            goals.sort_by_key(|&(score, at)| (std::cmp::Reverse(score), at));
            for (_, at) in goals {
                if let Some(to) = self.path(obs, u, at) {
                    if let Some(city) = obs
                        .cities
                        .iter()
                        .find(|c| c.owner != obs.civ && (c.x, c.y) == to)
                    {
                        if !obs
                            .units
                            .iter()
                            .any(|u| u.owner != obs.civ && (u.x, u.y) == to)
                        {
                            return Order::OccupyCity {
                                unit,
                                city: city.index,
                            };
                        }
                    }
                    return Order::Move { unit, to };
                }
            }
        }
        order
    }
}
