//! Diplomats as an army: they walk to cities of the enemy, ask what one would cost, and buy it with its garrison.
//!
//! What was ours once costs half ([`crate::incite`]), so what is lost is bought back. For a computer's civ the original
//! asks for twice the price in the treasury, and for no treaty with the owner; its Diplomat steals an advance
//! instead. So both are looked at before.

use super::Skill;
use crate::ai::AiV0;
use crate::city_production::{hurry_price, HurryQuote};
use crate::movement::OCEAN_TERRAIN;
use crate::placement::diamond_distance;
use crate::player::{CityView, Observation, Order, OrderResult, UnitView};
use crate::totpp::ways::Cost;
use crate::WorldState;
use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap, HashSet, VecDeque};
use tot_kit::Rules;

type Tile = (u16, u16);

const FAR: u32 = u32::MAX;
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
/// Turns after which a price that was heard counts no more.
const HEARD: i16 = 10;
/// What a city may cost for each of its citizens before anybody has asked.
const GUESS: i32 = 75;
/// What a city that was ours and is no objective is worth, in tenths of a point.
const OURS: i32 = 4;
/// So many turns away an envoy still sets out.
const DAYS: u32 = 9;

/// So many cities are looked at.
const MANY: usize = 24;
/// Marks a city as one that was paid for this turn.
const PAID: usize = 1 << 20;

/// The numbers a caller gives.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Mission {
    /// How many envoys there should be.
    pub envoys: usize,
    /// The most gold for one point of an objective.
    pub pays: i32,
    /// The most gold for a step of a payment in steps ([`Envoys::pay`]); 0, an envoy is paid at once.
    pub step: i32,
}

struct Kind {
    envoy: bool,
    attack: bool,
    ashore: bool,
    moves: u32,
    cost: u8,
}

/// A city to be had.
struct Prey {
    index: usize,
    at: Tile,
    /// The most it may cost.
    most: i32,
    /// What a step from each tile to it costs, by land.
    far: Vec<u32>,
}

pub(crate) struct Envoys {
    mission: Mission,
    kinds: Vec<Kind>,
    ground: Vec<u32>,
    /// Knows what can be built.
    builder: AiV0,
    turn: i16,
    /// Every place where a city of ours stood.
    once: HashSet<Tile>,
    heard: HashMap<Tile, (i32, i16)>,
    /// Which city each envoy goes to.
    sent: HashMap<usize, Tile>,
    /// The way an envoy is on.
    walk: Option<(usize, VecDeque<Tile>)>,
    /// Envoys that have done what they could this turn.
    rest: HashSet<usize>,
    /// The last step, and those that were refused this turn.
    last: Option<(usize, Tile)>,
    closed: HashSet<Tile>,
    /// Cities whose production was looked at this turn, and bought.
    looked: HashSet<usize>,
    /// The city where a step is being paid, and whether the gold is gone.
    paying: Option<(usize, bool)>,
    /// The cities to be had, the cheapest point first, and the state of the board they were counted for.
    prey: Option<(u64, Vec<Prey>)>,
}

impl Envoys {
    pub(crate) fn new(rules: &Rules, seed: u64, civ: u8, mission: Mission) -> Self {
        let kind = |t: usize| Kind {
            envoy: rules.unit_role(t) == Some(crate::character::ENVOY)
                && u8::try_from(t).is_ok_and(|t| WorldState::native_kind(rules, t)),
            attack: rules.unit_attack(t).unwrap_or(0) > 0,
            ashore: rules.unit_domain(t) == Some(0),
            moves: rules.unit_move(t).unwrap_or(1).max(1),
            cost: rules
                .unit_cost(t)
                .and_then(|c| u8::try_from(c).ok())
                .unwrap_or(0),
        };
        Self {
            mission,
            kinds: (0..rules.unit_names().len()).map(kind).collect(),
            ground: (0..=OCEAN_TERRAIN.into())
                .map(|t| rules.terrain_move_cost(t).unwrap_or(1).max(1))
                .collect(),
            builder: AiV0::new(rules, seed, civ),
            turn: i16::MIN,
            once: HashSet::new(),
            heard: HashMap::new(),
            sent: HashMap::new(),
            walk: None,
            rest: HashSet::new(),
            last: None,
            closed: HashSet::new(),
            looked: HashSet::new(),
            paying: None,
            prey: None,
        }
    }

    fn kind(&self, u: &UnitView) -> &Kind {
        &self.kinds[usize::from(u.type_id)]
    }

    fn at(obs: &Observation, tile: Tile) -> Option<usize> {
        obs.index(tile.0.into(), tile.1.into())
    }

    fn apart(obs: &Observation, a: Tile, b: Tile) -> i32 {
        let (ax, ay, bx, by) = (a.0.into(), a.1.into(), b.0.into(), b.1.into());
        diamond_distance(obs.w2.into(), obs.wraps, ax, ay, bx, by)
    }

    fn around(obs: &Observation, tile: Tile) -> impl Iterator<Item = Tile> + '_ {
        (NEIGHBOURS.iter()).filter_map(move |&step| obs.beside(tile, step))
    }

    /// What a step onto known ground costs a unit on foot, as far as the civ sees.
    fn step(&self, obs: &Observation, from: Tile, to: Tile) -> Option<u32> {
        let (a, b) = (Self::at(obs, from)?, Self::at(obs, to)?);
        let ground = obs.seen[b].filter(|t| t.terrain != OCEAN_TERRAIN)?;
        let whole = self.ground[usize::from(ground.terrain)] * obs.movement_parts;
        let Some(left) = obs.seen[a] else {
            return Some(whole);
        };
        let city = |t: Tile| obs.cities.iter().any(|c| (c.x, c.y) == t);
        let along = |a: bool, b: bool| (a || city(from)) && (b || city(to));
        let way = if (left.rail || ground.rail) && along(left.rail, ground.rail) {
            obs.ways.rail
        } else if (left.road || ground.road) && along(left.road, ground.road) {
            obs.ways.road
        } else {
            Cost::Ground
        };
        Some(match way {
            Cost::Parts(n) => n.min(whole),
            Cost::Ground => whole,
        })
    }

    /// The least cost from `start` to every tile within `most`, over ground without strangers, and where each is come
    /// from. With `back` the cost is that of the way to `start`. Then all the tiles it came to.
    fn field(
        &self,
        obs: &Observation,
        shut: &HashSet<Tile>,
        start: Tile,
        most: u32,
        back: bool,
    ) -> (Vec<u32>, Vec<Option<Tile>>, Vec<Tile>) {
        let mut far = vec![FAR; obs.seen.len()];
        let mut from = vec![None; obs.seen.len()];
        let mut reached = Vec::new();
        let mut heap = BinaryHeap::new();
        if let Some(i) = Self::at(obs, start) {
            far[i] = 0;
            heap.push(Reverse((0, start)));
        }
        while let Some(Reverse((cost, tile))) = heap.pop() {
            if Self::at(obs, tile).is_some_and(|i| far[i] < cost) {
                continue;
            }
            reached.push(tile);
            for to in Self::around(obs, tile) {
                let Some(i) = Self::at(obs, to).filter(|_| !shut.contains(&to)) else {
                    continue;
                };
                let step = if back {
                    // The first step from a city of strangers is a mission and costs what is left.
                    self.step(obs, to, to).and(if tile == start {
                        Some(obs.movement_parts)
                    } else {
                        self.step(obs, to, tile)
                    })
                } else {
                    self.step(obs, tile, to)
                };
                let Some(mut sum) = step.map(|s| cost + s) else {
                    continue;
                };
                if !back && tile == start && sum > most {
                    // A rested unit gets onto any ground beside it, and is tired then.
                    if most < obs.movement_parts {
                        continue;
                    }
                    sum = most;
                }
                if sum <= most && sum < far[i] {
                    far[i] = sum;
                    from[i] = Some(tile);
                    heap.push(Reverse((sum, to)));
                }
            }
        }
        (far, from, reached)
    }

    /// Where strangers stand, and what was refused.
    fn shut(&self, obs: &Observation) -> HashSet<Tile> {
        let units = obs.units.iter().filter(|u| u.owner != obs.civ);
        let cities = obs.cities.iter().filter(|c| c.owner != obs.civ);
        units
            .map(|u| (u.x, u.y))
            .chain(cities.map(|c| (c.x, c.y)))
            .chain(self.closed.iter().copied())
            .collect()
    }

    /// What the city may cost, as heard or guessed.
    fn price(&self, obs: &Observation, c: &CityView) -> i32 {
        let at = (c.x, c.y);
        let heard = self.heard.get(&at).filter(|h| obs.turn - h.1 < HEARD);
        let guess = GUESS * i32::from(c.size) / if self.once.contains(&at) { 2 } else { 1 };
        heard.map_or(guess, |h| h.0)
    }

    /// The cities worth their price, the cheapest point first; counted anew each turn and when one changes hands.
    fn look_around(&mut self, obs: &Observation) {
        let state = (obs.cities.iter()).fold(obs.turn as u64, |h, c| {
            h.wrapping_mul(31)
                .wrapping_add(c.index as u64 * 8 + u64::from(c.owner))
        });
        if self.prey.as_ref().is_some_and(|p| p.0 == state) {
            return;
        }
        let Some(closer) = &obs.closer else { return };
        let mut wares: Vec<(i32, usize, i32, Tile)> = Vec::new();
        for c in &obs.cities {
            let at = (c.x, c.y);
            if c.owner == obs.civ {
                self.once.insert(at);
                continue;
            }
            let points = closer.objectives.iter().find(|o| o.0 == c.index);
            let ours = if self.once.contains(&at) { OURS } else { 0 };
            let worth = points.map_or(ours, |p| p.1 * 10);
            let most = self.mission.pays.saturating_mul(worth) / 10;
            let price = self.price(obs, c);
            if worth > 0 && price <= most && !closer.friends.contains(&c.owner) {
                wares.push((price * 10 / worth, c.index, most, at));
            }
        }
        wares.sort_unstable();
        wares.truncate(MANY);
        let shut = self.shut(obs);
        let limit = (DAYS + 1) * 3 * obs.movement_parts;
        let prey = wares.into_iter().map(|(_, index, most, at)| Prey {
            index,
            at,
            most,
            far: self.field(obs, &shut, at, limit, true).0,
        });
        self.prey = Some((state, prey.collect()));
    }

    /// Whether the last step or mission went wrong, and what follows.
    fn hear(&mut self, obs: &Observation) {
        let refused = matches!(obs.last_result, Some(OrderResult::Rejected(_)));
        if let Some((unit, to)) = self.last.take().filter(|_| refused) {
            // Another way may do, but not for ever.
            self.closed.insert(to);
            if self.closed.len() > 40 {
                self.rest.insert(unit);
            } else {
                self.rest.remove(&unit);
            }
            self.walk = None;
        }
        for &(_, city, price) in obs.closer.iter().flat_map(|c| &c.asks) {
            if let Some(c) = obs.cities.iter().find(|c| c.index == city) {
                self.heard.insert((c.x, c.y), (price, obs.turn));
            }
        }
    }

    /// Free envoys get a city each, the best city first, the nearest envoy to it.
    fn assign(&mut self, obs: &Observation) {
        let Some((_, prey)) = &self.prey else { return };
        let mine = |i: &usize| (obs.units.iter()).any(|u| u.index == *i && u.owner == obs.civ);
        self.sent
            .retain(|i, t| mine(i) && prey.iter().any(|p| p.at == *t));
        for p in prey {
            if self.sent.values().any(|t| *t == p.at) {
                continue;
            }
            let days = |u: &UnitView| {
                let i = Self::at(obs, (u.x, u.y))?;
                let turns = p.far[i] / (self.kind(u).moves * obs.movement_parts);
                (p.far[i] != FAR && turns <= DAYS).then_some(p.far[i])
            };
            let free = obs.units.iter().filter(|u| {
                u.owner == obs.civ && self.kind(u).envoy && !self.sent.contains_key(&u.index)
            });
            let near = free.filter_map(|u| Some((days(u)?, u.index))).min();
            if let Some((_, unit)) = near {
                self.sent.insert(unit, p.at);
            }
        }
    }

    /// The way back from `to`, as steps from the start.
    fn way(obs: &Observation, from: &[Option<Tile>], start: Tile, to: Tile) -> VecDeque<Tile> {
        let mut way = VecDeque::new();
        let mut at = to;
        while at != start {
            way.push_front(at);
            match Self::at(obs, at).and_then(|i| from[i]) {
                Some(before) => at = before,
                None => return VecDeque::new(),
            }
        }
        way
    }

    /// The next order of an envoy on its way to a city.
    fn errand(&mut self, obs: &Observation, u: &UnitView, target: Tile) -> Option<Order> {
        let here = (u.x, u.y);
        let (_, prey) = self.prey.as_ref()?;
        let p = prey.iter().find(|p| p.at == target)?;
        let asks = obs.closer.iter().flat_map(|c| &c.asks);
        if let Some(ask) = asks.into_iter().find(|a| a.0 == u.index && a.1 == p.index) {
            if ask.2 <= p.most && obs.treasury >= ask.2.saturating_mul(2) {
                self.rest.insert(u.index);
                self.heard.remove(&target);
                return Some(Order::InciteRevolt {
                    unit: u.index,
                    city: p.index,
                    choice: 1,
                });
            }
        }
        let shut = self.shut(obs);
        let (reach, from, places) = self.field(obs, &shut, here, u.moves_left, false);
        let open = |t: &Tile| Self::at(obs, *t).map_or(FAR, |i| reach[i]);
        // Beside the city with something left to ask with, if the treasury can bear the answer.
        let known = self.heard.get(&target).filter(|h| obs.turn - h.1 < HEARD);
        let bears = known.is_none_or(|h| obs.treasury >= h.0.saturating_mul(2));
        let beside = Self::around(obs, target)
            .filter(|t| open(t) < u.moves_left)
            .min_by_key(open);
        if let Some(to) = beside.filter(|&t| bears && t != here) {
            self.walk = Some((u.index, Self::way(obs, &from, here, to)));
            return self.go(obs);
        }
        // Else as near as can be, to sleep where no soldier of a stranger is near.
        let soldiers: Vec<Tile> = (obs.units.iter())
            .filter(|e| e.owner != obs.civ && self.kind(e).attack && self.kind(e).ashore)
            .map(|e| (e.x, e.y))
            .filter(|e| Self::apart(obs, *e, here) <= 12)
            .collect();
        let own = |t: Tile| (obs.cities.iter()).any(|c| c.owner == obs.civ && (c.x, c.y) == t);
        let turn = (self.kind(u).moves * obs.movement_parts).max(1);
        // In hundredths of a turn: the way that is left, and what a night there may cost.
        let cost = |i: usize, t: Tile| {
            let near = (soldiers.iter().map(|&e| Self::apart(obs, t, e)).min()).unwrap_or(9);
            let danger = match near {
                _ if own(t) => -40,
                ..=1 => 150,
                2 => 70,
                _ => 0,
            };
            let gate = if Self::apart(obs, t, target) <= 1 {
                100
            } else {
                0
            };
            i64::from(p.far[i]) * 100 / i64::from(turn) + danger + gate
        };
        let mut best: Option<(i64, Tile)> = None;
        for t in places {
            let Some(i) = Self::at(obs, t).filter(|&i| p.far[i] != FAR) else {
                continue;
            };
            let c = cost(i, t);
            if best.is_none_or(|b| (c, t) < b) {
                best = Some((c, t));
            }
        }
        self.rest.insert(u.index);
        let to = best?.1;
        if to == here {
            return None;
        }
        self.walk = Some((u.index, Self::way(obs, &from, here, to)));
        self.go(obs)
    }

    /// The next step of the walk that is on.
    fn go(&mut self, obs: &Observation) -> Option<Order> {
        let (unit, way) = self.walk.as_mut()?;
        let unit = *unit;
        let able =
            (obs.units.iter()).any(|u| u.index == unit && u.owner == obs.civ && u.moves_left > 0);
        match way.pop_front().filter(|_| able) {
            Some(to) => {
                self.last = Some((unit, to));
                Some(Order::Move { unit, to })
            }
            None => {
                self.walk = None;
                None
            }
        }
    }

    /// The last shields of a price cost most, so a dear envoy is paid in steps, one a day: the city is set to a cheaper
    /// unit, that is paid, and then an envoy is made again. The rules may forbid it
    /// ([`Closer::locks`](crate::player::Closer::locks)). This is the unit for the next step.
    fn step_to(&self, obs: &Observation, envoy: usize, quote: &HurryQuote) -> Option<i8> {
        let whole = u16::from(self.kinds[envoy].cost);
        let rows = u8::try_from(quote.required.checked_div(whole)?).ok()?;
        let stored = i16::try_from(quote.stored).ok()?;
        let purse = self.mission.step.min(obs.treasury / 8);
        let able = (0..self.kinds.len()).filter(|&t| {
            let cost = self.kinds[t].cost;
            let price = hurry_price(0, cost, rows, stored);
            u16::from(cost) < whole
                && u16::from(cost) * u16::from(rows) > quote.stored
                && price.is_some_and(|p| p <= purse)
                && self.builder.buildable(obs, t)
        });
        let best = able.max_by_key(|&t| (self.kinds[t].cost, Reverse(t)))?;
        i8::try_from(best).ok()
    }

    /// One order towards an envoy that is being made and that somebody waits for.
    fn pay(&mut self, obs: &Observation, envoy: usize) -> Option<Order> {
        let closer = obs.closer.as_ref()?;
        let item = i8::try_from(envoy).ok()?;
        if let Some((city, paid)) = self.paying.take() {
            let quote = closer.hurry.iter().find(|h| h.0 == city).map(|h| h.1);
            let quote = quote.filter(|q| !paid && q.item != item && q.price <= self.mission.step);
            return Some(match quote {
                Some(quote) => {
                    self.paying = Some((city, true));
                    Order::BuyProduction { city, quote }
                }
                None => Order::SetProduction { city, item },
            });
        }
        for (city, quote) in closer.hurry.iter().filter(|h| h.1.item == item) {
            let city = *city;
            let steps = self.mission.step > 0 && !closer.locks;
            let at_once = !steps || quote.price <= self.mission.step;
            if at_once {
                // Bought when it costs little beside what is there for the cities.
                if quote.price <= obs.treasury / 8 && self.looked.insert(city + PAID) {
                    let quote = *quote;
                    return Some(Order::BuyProduction { city, quote });
                }
            } else if let Some(cheaper) = self.step_to(obs, envoy, quote) {
                if self.looked.insert(city + PAID) {
                    self.paying = Some((city, false));
                    return Some(Order::SetProduction {
                        city,
                        item: cheaper,
                    });
                }
            }
        }
        None
    }

    /// More envoys, in the town nearest to a city that none goes to; and gold for them.
    fn build(&mut self, obs: &Observation) -> Option<Order> {
        let kind = (0..self.kinds.len())
            .find(|&t| self.kinds[t].envoy && self.builder.buildable(obs, t))?;
        let item = i8::try_from(kind).ok()?;
        let own = || obs.cities.iter().filter(|c| c.owner == obs.civ);
        let envoys = (obs.units.iter())
            .filter(|u| u.owner == obs.civ && self.kind(u).envoy)
            .count();
        let coming = own().filter(|c| c.building == Some(item)).count();
        let (_, prey) = self.prey.as_ref()?;
        let open: Vec<&Prey> = (prey.iter())
            .filter(|p| !self.sent.values().any(|t| *t == p.at))
            .collect();
        if envoys + coming < self.mission.envoys {
            for p in &open {
                let near = own()
                    .filter(|c| c.building != Some(item) && !self.looked.contains(&c.index))
                    .filter_map(|c| Some((p.far[Self::at(obs, (c.x, c.y))?], c.index)))
                    .filter(|n| n.0 != FAR)
                    .min();
                if let Some((_, city)) = near {
                    self.looked.insert(city);
                    return Some(Order::SetProduction { city, item });
                }
            }
        }
        if open.is_empty() && self.paying.is_none() {
            return None;
        }
        self.pay(obs, kind)
    }
}

impl Skill for Envoys {
    fn order(&mut self, obs: &Observation) -> Option<Order> {
        if self.turn != obs.turn {
            self.turn = obs.turn;
            self.walk = None;
            self.rest.clear();
            self.closed.clear();
            self.looked.clear();
            self.paying = None;
        }
        self.hear(obs);
        self.look_around(obs);
        if let Some(order) = self.go(obs) {
            return Some(order);
        }
        self.assign(obs);
        let mine: Vec<&UnitView> = (obs.units.iter())
            .filter(|u| u.owner == obs.civ && self.kind(u).envoy && u.moves_left > 0)
            .collect();
        for u in mine {
            let target = self.sent.get(&u.index).copied();
            if let Some(target) = target.filter(|_| !self.rest.contains(&u.index)) {
                if let Some(order) = self.errand(obs, u, target) {
                    return Some(order);
                }
            }
        }
        self.build(obs)
    }
}
