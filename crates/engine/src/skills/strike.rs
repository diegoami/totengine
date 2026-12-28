//! Aircraft: they strike what they can beat, only as far as they can come home from, and a helicopter takes a city that
//! nobody holds any more.
//!
//! **Home** is a city of ours or a Carrier. A fighter, which has one turn aloft, must be there the same day. A bomber or a
//! helicopter ends its day with the attack: it stays where it struck and flies home on the next.

use super::odds::Odds;
use super::{around, at, Skill, Tile};
use crate::air::FLAG_CARRIER;
use crate::combat::DOMAIN_AIR;
use crate::player::{CityView, Observation, Order, OrderResult, UnitView};
use crate::WorldState;
use std::collections::{HashSet, VecDeque};
use tot_kit::Rules;

const FAR: u32 = u32::MAX;
/// What a point of an objective is worth, in the cost of units.
const POINT: f64 = 30.;
/// The chance that is assumed against a garrison nobody sees.
const UNSEEN: f64 = 0.5;

/// Whether the skill flies the type: what attacks from the air and is not used up by it.
pub(crate) fn flies(rules: &Rules, type_id: u8) -> bool {
    let t = usize::from(type_id);
    rules.unit_domain(t) == Some(DOMAIN_AIR)
        && rules.unit_attack(t).unwrap_or(0) > 0
        && rules.unit_flags(t).unwrap_or(0) & crate::combat::FLAG_ONE_SHOT == 0
        && WorldState::native_kind(rules, type_id)
}

/// What an aircraft goes out for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Aim {
    /// To attack who stands there, or to see who does.
    Strike(Tile),
    /// To take the empty city.
    Take(Tile, usize),
    /// To a base.
    Home,
}

struct Sortie {
    unit: usize,
    way: VecDeque<Tile>,
    aim: Aim,
}

pub(crate) struct Strike {
    odds: Odds,
    /// The least chance an attack must have.
    least: f64,
    flyers: Vec<bool>,
    carriers: Vec<bool>,
    turn: i16,
    sortie: Option<Sortie>,
    last: Option<(usize, Tile)>,
    /// Aircraft that have nothing to do any more this turn.
    rest: HashSet<usize>,
    /// Steps that were refused this turn.
    closed: HashSet<Tile>,
    /// What an aircraft looked at from beside it and let be, this turn.
    declined: HashSet<(usize, Tile)>,
}

/// The steps from some places to every other.
struct Field {
    far: Vec<u32>,
    from: Vec<Option<Tile>>,
    starts: Vec<Tile>,
}

impl Field {
    fn to(&self, obs: &Observation, tile: Tile) -> u32 {
        at(obs, tile).map_or(FAR, |i| self.far[i])
    }

    fn way(&self, obs: &Observation, to: Tile) -> VecDeque<Tile> {
        let mut way = VecDeque::new();
        let mut tile = to;
        while !self.starts.contains(&tile) {
            way.push_front(tile);
            match at(obs, tile).and_then(|i| self.from[i]) {
                Some(before) => tile = before,
                None => return VecDeque::new(),
            }
        }
        way
    }
}

impl Strike {
    /// `least` is the least chance of an attack, in hundredths.
    pub(crate) fn new(rules: &Rules, least: u8) -> Self {
        let types = 0..rules.unit_names().len();
        let carrier = |t: usize| rules.unit_flags(t).unwrap_or(0) & FLAG_CARRIER != 0;
        Self {
            odds: Odds::new(rules),
            least: f64::from(least) / 100.,
            flyers: (types.clone())
                .map(|t| u8::try_from(t).is_ok_and(|t| flies(rules, t)))
                .collect(),
            carriers: types.map(carrier).collect(),
            turn: i16::MIN,
            sortie: None,
            last: None,
            rest: HashSet::new(),
            closed: HashSet::new(),
            declined: HashSet::new(),
        }
    }

    fn flyer(&self, obs: &Observation, u: &UnitView) -> bool {
        u.owner == obs.civ && self.flyers.get(usize::from(u.type_id)) == Some(&true)
    }

    fn unit(obs: &Observation, unit: usize) -> Option<&UnitView> {
        (obs.units.iter()).find(|u| u.index == unit && u.owner == obs.civ)
    }

    /// The whole moves an aircraft has left; every step takes one.
    fn moves(obs: &Observation, u: &UnitView) -> u32 {
        u.moves_left / obs.movement_parts.max(1)
    }

    fn bases(&self, obs: &Observation) -> Vec<Tile> {
        let cities = obs.cities.iter().filter(|c| c.owner == obs.civ);
        let ships = obs.units.iter().filter(|u| {
            u.owner == obs.civ && self.carriers.get(usize::from(u.type_id)) == Some(&true)
        });
        let mut all: Vec<Tile> = cities.map(|c| (c.x, c.y)).collect();
        all.extend(ships.map(|u| (u.x, u.y)));
        all.sort_unstable();
        all.dedup();
        all
    }

    /// Steps through the air from `start`, not over strangers, nor over a base of ours, where a flight ends.
    fn field(&self, obs: &Observation, shut: &HashSet<Tile>, start: Tile, most: u32) -> Field {
        self.fields(obs, shut, &[start], most)
    }

    /// The same from the nearest of several places.
    fn fields(&self, obs: &Observation, shut: &HashSet<Tile>, starts: &[Tile], most: u32) -> Field {
        let mut f = Field {
            far: vec![FAR; obs.seen.len()],
            from: vec![None; obs.seen.len()],
            starts: starts.to_vec(),
        };
        let mut queue = VecDeque::new();
        for &start in starts {
            if let Some(i) = at(obs, start) {
                f.far[i] = 0;
                queue.push_back((0, start));
            }
        }
        while let Some((steps, tile)) = queue.pop_front() {
            if steps >= most || (steps > 0 && shut.contains(&tile)) {
                continue;
            }
            for to in around(obs, tile) {
                let Some(i) = at(obs, to).filter(|&i| f.far[i] == FAR) else {
                    continue;
                };
                if self.closed.contains(&to) {
                    continue;
                }
                f.far[i] = steps + 1;
                f.from[i] = Some(tile);
                queue.push_back((steps + 1, to));
            }
        }
        f
    }

    fn strangers(obs: &Observation) -> HashSet<Tile> {
        let units = obs.units.iter().filter(|u| u.owner != obs.civ);
        let cities = obs.cities.iter().filter(|c| c.owner != obs.civ);
        units
            .map(|u| (u.x, u.y))
            .chain(cities.map(|c| (c.x, c.y)))
            .collect()
    }

    fn friend(obs: &Observation, civ: u8) -> bool {
        obs.closer
            .as_ref()
            .is_some_and(|c| c.friends.contains(&civ))
    }

    fn points(obs: &Observation, c: &CityView) -> f64 {
        let known = obs.closer.iter().flat_map(|k| &k.objectives);
        known
            .filter(|o| o.0 == c.index)
            .map(|o| f64::from(o.1))
            .sum()
    }

    /// What an attack of `u` on the tile brings on the average, in the cost of units, and its chance; nothing if nobody
    /// is seen there or he is a friend.
    fn worth(&self, obs: &Observation, u: &UnitView, target: Tile) -> Option<(f64, f64)> {
        let d = self.odds.defender(obs, u, target)?;
        if Self::friend(obs, d.owner) {
            return None;
        }
        let chance = self.odds.chance(obs, u, d, None);
        let holders = (obs.units.iter()).filter(|e| (e.x, e.y) == target).count();
        let city = obs.cities.iter().find(|c| (c.x, c.y) == target);
        let points = city.map_or(0., |c| Self::points(obs, c) * POINT / holders.max(1) as f64);
        let cost = |u: &UnitView| f64::from(self.odds.kind(u).cost);
        let gain = cost(d) + points;
        Some((chance * gain - (1. - chance) * cost(u), chance))
    }

    /// The best an aircraft can do now.
    fn choose(&self, obs: &Observation, u: &UnitView, bases: &[Tile]) -> Option<Sortie> {
        let (here, moves) = ((u.x, u.y), Self::moves(obs, u));
        let kind = self.odds.kind(u);
        let strangers = Self::strangers(obs);
        let mut shut = strangers.clone();
        shut.extend(bases.iter().copied().filter(|b| *b != here));
        let f = self.field(obs, &shut, here, moves);
        let homeward = self.fields(obs, &strangers, bases, u32::from(u8::MAX));
        let sees = |t: Tile| (obs.units.iter()).any(|e| e.owner != obs.civ && (e.x, e.y) == t);
        // From where a flyer strikes, and whether it comes home from there.
        let stand = |target: Tile| {
            let day = u32::try_from(kind.moves).unwrap_or(0) / obs.movement_parts.max(1);
            let day = day.max(moves);
            (around(obs, target))
                .filter(|t| !strangers.contains(t))
                .filter_map(|t| {
                    let there = f.to(obs, t);
                    let back = Some(homeward.to(obs, t)).filter(|n| *n != FAR)?;
                    let home = match kind.range {
                        1 => there.checked_add(1)?.checked_add(back)? <= moves,
                        _ => there < moves && back <= day,
                    };
                    home.then_some((there.saturating_add(back), t))
                })
                .min()
                .map(|s| s.1)
        };
        let mut best: Option<(f64, Tile, Aim)> = None;
        let mut offer = |worth: f64, tile: Tile, aim: Aim| {
            if best.as_ref().is_none_or(|b| worth > b.0) {
                best = Some((worth, tile, aim));
            }
        };
        // In the order of the map: a set has none, and the same seed must play the same game.
        let mut targets: Vec<Tile> = strangers.iter().copied().collect();
        targets.sort_unstable();
        for target in targets {
            if self.declined.contains(&(u.index, target)) {
                continue;
            }
            let city = (obs.cities.iter()).find(|c| (c.x, c.y) == target);
            let city = city.filter(|c| c.owner != obs.civ && !Self::friend(obs, c.owner));
            if sees(target) {
                let Some((worth, chance)) = self.worth(obs, u, target) else {
                    continue;
                };
                if chance >= self.least && worth > 0. {
                    if let Some(tile) = stand(target) {
                        offer(worth, tile, Aim::Strike(target));
                    }
                }
            } else if let Some(c) = city {
                let points = Self::points(obs, c) * POINT;
                // Seen from beside it is empty; from afar nobody knows.
                let seen = (obs.units.iter())
                    .any(|o| o.owner == obs.civ && around(obs, target).any(|t| t == (o.x, o.y)));
                if seen && kind.range == 0 {
                    let near = (around(obs, target))
                        .filter(|t| !strangers.contains(t) && f.to(obs, *t) < moves)
                        .min_by_key(|t| (f.to(obs, *t), *t));
                    if let Some(tile) = near {
                        offer(1000. + points, tile, Aim::Take(target, c.index));
                    }
                } else if !seen && points > 0. {
                    if let Some(tile) = stand(target) {
                        offer(UNSEEN * points / 4., tile, Aim::Strike(target));
                    }
                }
            }
        }
        if let Some((_, tile, aim)) = best {
            return Some(Sortie {
                unit: u.index,
                way: f.way(obs, tile),
                aim,
            });
        }
        self.go_home(obs, u, bases)
    }

    /// Home, if it is not there; from home nearer to where the points are, if another base is.
    fn go_home(&self, obs: &Observation, u: &UnitView, bases: &[Tile]) -> Option<Sortie> {
        let (here, moves) = ((u.x, u.y), Self::moves(obs, u));
        let mut shut = Self::strangers(obs);
        shut.extend(bases.iter().copied().filter(|b| *b != here));
        let f = self.field(obs, &shut, here, moves);
        let wanted: Vec<Tile> = (obs.cities.iter())
            .filter(|c| c.owner != obs.civ && !Self::friend(obs, c.owner))
            .filter(|c| Self::points(obs, c) > 0.)
            .map(|c| (c.x, c.y))
            .collect();
        let front = |b: Tile| (wanted.iter()).map(|t| super::apart(obs, b, *t)).min();
        let to = (bases.iter().copied())
            .filter(|b| *b != here && f.to(obs, *b) <= moves)
            .min_by_key(|b| (front(*b), f.to(obs, *b), *b))?;
        let stays = bases.contains(&here) && front(here) <= front(to);
        (!stays).then(|| Sortie {
            unit: u.index,
            way: f.way(obs, to),
            aim: Aim::Home,
        })
    }

    /// The next order of the sortie that is on.
    fn fly(&mut self, obs: &Observation) -> Option<Order> {
        let s = self.sortie.as_mut()?;
        let unit = s.unit;
        let Some(u) = Self::unit(obs, unit).filter(|u| u.moves_left > 0) else {
            self.sortie = None;
            return None;
        };
        if let Some(to) = s.way.pop_front() {
            self.last = Some((unit, to));
            return Some(Order::Move { unit, to });
        }
        let aim = s.aim;
        self.sortie = None;
        match aim {
            Aim::Home => None,
            Aim::Take(target, city) => {
                self.last = Some((unit, target));
                Some(Order::OccupyCity { unit, city })
            }
            Aim::Strike(target) => {
                // From beside one sees who is there.
                let worth = self.worth(obs, u, target);
                if worth.is_none_or(|(worth, chance)| chance < self.least || worth <= 0.) {
                    self.declined.insert((unit, target));
                    return None;
                }
                self.last = Some((unit, target));
                Some(Order::Move { unit, to: target })
            }
        }
    }
}

impl Skill for Strike {
    fn order(&mut self, obs: &Observation) -> Option<Order> {
        if self.turn != obs.turn {
            self.turn = obs.turn;
            self.sortie = None;
            self.last = None;
            self.rest.clear();
            self.closed.clear();
            self.declined.clear();
        }
        let refused = matches!(obs.last_result, Some(OrderResult::Rejected(_)));
        if let Some((unit, to)) = self.last.take().filter(|_| refused) {
            self.sortie = None;
            self.declined.insert((unit, to));
            self.closed.insert(to);
            if self.closed.len() > 40 {
                self.rest.insert(unit);
            }
        }
        if let Some(order) = self.fly(obs) {
            return Some(order);
        }
        let bases = self.bases(obs);
        // Who is aloft first, then the others.
        let mut mine: Vec<&UnitView> = (obs.units.iter())
            .filter(|u| self.flyer(obs, u) && Self::moves(obs, u) > 0)
            .filter(|u| !self.rest.contains(&u.index))
            .collect();
        mine.sort_by_key(|u| (bases.contains(&(u.x, u.y)), u.index));
        for u in mine {
            for _ in 0..4 {
                let Some(sortie) = self.choose(obs, u, &bases) else {
                    self.rest.insert(u.index);
                    break;
                };
                self.sortie = Some(sortie);
                if let Some(order) = self.fly(obs) {
                    return Some(order);
                }
            }
        }
        None
    }
}
