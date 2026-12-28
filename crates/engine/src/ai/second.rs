//! `builtin-2`: our own AI as it is being bettered, for scenarios that are watched and for the arena. `builtin-1`
//! stays as it is; what differs here was measured first (`docs/lab/builtin-2.md`).
//!
//! It plays by what its civ sees: the units in sight, the cities it knows, and what a person reads off the picture
//! ([`Closer`]). Settlers, research, the paradrop and the improvements are `builtin-1`'s.
use super::{BuiltInAi, NEIGHBOURS, ROLE_DEFEND, ROLE_SETTLE};
use crate::movement::{CLOSED_REFUSED, OCEAN_TERRAIN, ZONE_REFUSED};
use crate::placement::diamond_distance;
use crate::player::{CityView, Observation, Order, OrderResult, Player, UnitView};
use std::collections::{HashMap, HashSet, VecDeque};
use tot_kit::Rules;

pub const POLICY: &str = "builtin-2";

/// Orders a turn: `builtin-1` leaves armies of more than a hundred units standing at 200.
const ORDERS: usize = 1000;
/// Tiles around a city within which a foreigner's soldiers threaten it.
const NEAR: i32 = 4;
/// Tiles around a city within which a foreign city makes it a border city.
const BORDER: i32 = 6;
/// The most tiles a unit is called over to a city short of guards.
const CALL: u16 = 12;
/// Tiles before a foreign city at which an army waits for the rest of it.
const GATHER: u16 = 2;
/// Turns an army waits before it goes on as it is.
const PATIENCE: i16 = 5;
/// Places a unit remembers: it does not step sideways onto one of them, or it would swing before a way that is closed.
const TRAIL: usize = 12;
/// How many garrisons decide which soldiers are bought.
const TARGETS: usize = 3;
/// How many must stand ready for a storm, and what the wear of a lost attack counts.
const FOLLOWERS: usize = 3;
const WEAR: f64 = 0.7;
/// Gold that is not spent.
const RESERVE: i32 = 100;
const FAR: u16 = u16::MAX;
const CITY_WALLS_FACTOR: i32 = 6;

type Tile = (u16, u16);

/// What the policy reads of a unit type.
#[derive(Debug, Clone)]
struct Kind {
    attack: i32,
    defense: i32,
    /// Hit points as a battle counts them, ten for each of the Rules.
    hits: i32,
    fire: i32,
    domain: u8,
    moves: i32,
    cost: i32,
    role: u8,
    /// Used up by its attack.
    one_shot: bool,
    /// City walls do not help against it.
    past_walls: bool,
}

impl Kind {
    /// A land unit that fights or holds a place.
    fn soldier(&self) -> bool {
        self.domain == 0
            && self.role != ROLE_SETTLE
            && self.role < 6
            && self.moves > 0
            && (self.attack > 0 || self.defense > 0)
    }
}

/// What is asked of the board more than once for an order.
struct Board {
    own: Vec<Vec<usize>>,
    foreign: Vec<Vec<usize>>,
    city: Vec<Option<usize>>,
    /// Tiles beside a foreigner.
    zone: Vec<bool>,
}

pub struct BuiltIn2 {
    base: BuiltInAi,
    kinds: Vec<Kind>,
    turn: i16,
    /// Units that need no more orders this turn.
    done: HashSet<usize>,
    /// Tiles a unit does not step onto (again) this turn.
    been: HashSet<(usize, u16, u16)>,
    last: Option<(usize, Option<Tile>)>,
    /// Cities whose production was looked at, and bought, this turn.
    looked: HashSet<usize>,
    bought: HashSet<usize>,
    /// What was ordered for a city that was to be bought, this turn.
    ordered: HashSet<(usize, i8)>,
    /// Units on their way to a city short of guards, this turn.
    called: HashMap<usize, usize>,
    /// Steps to the nearest foreign city by land, and the state of the board it was counted for.
    front: Option<(u64, Vec<u16>)>,
    /// How many guards each own city should have, and the way to it for soldiers it calls, of the same state.
    needs: HashMap<usize, usize>,
    ways: HashMap<usize, Vec<u16>>,
    /// Since when a unit has waited before a city.
    waits: HashMap<usize, i16>,
    /// The last places a unit left.
    trails: HashMap<usize, VecDeque<Tile>>,
    /// Who held the foreign cities when they were last in sight, by slot: type and whether a veteran.
    garrisons: HashMap<usize, Vec<(usize, bool)>>,
}

impl BuiltIn2 {
    pub fn new(rules: &Rules, seed: u64, civ: u8) -> Result<Self, String> {
        let base = BuiltInAi::new(rules, seed, civ)?;
        Ok(Self::with(base, Self::kinds_of(rules)))
    }

    fn kinds_of(rules: &Rules) -> Vec<Kind> {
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
                one_shot: flags & crate::combat::FLAG_ONE_SHOT != 0,
                past_walls: flags & crate::combat::FLAG_NEGATES_WALLS != 0,
            }
        };
        (0..rules.unit_names().len()).map(kind).collect()
    }

    fn with(base: BuiltInAi, kinds: Vec<Kind>) -> Self {
        Self {
            base,
            kinds,
            turn: i16::MIN,
            done: HashSet::new(),
            been: HashSet::new(),
            last: None,
            looked: HashSet::new(),
            bought: HashSet::new(),
            ordered: HashSet::new(),
            called: HashMap::new(),
            front: None,
            needs: HashMap::new(),
            ways: HashMap::new(),
            waits: HashMap::new(),
            trails: HashMap::new(),
            garrisons: HashMap::new(),
        }
    }

    fn kind(&self, u: &UnitView) -> &Kind {
        &self.kinds[usize::from(u.type_id)]
    }

    fn distance(obs: &Observation, a: Tile, b: Tile) -> i32 {
        let (ax, ay, bx, by) = (a.0.into(), a.1.into(), b.0.into(), b.1.into());
        diamond_distance(obs.w2.into(), obs.wraps, ax, ay, bx, by)
    }

    fn at(obs: &Observation, tile: Tile) -> Option<usize> {
        obs.index(tile.0.into(), tile.1.into())
    }

    fn board(obs: &Observation) -> Board {
        let n = obs.seen.len();
        let mut b = Board {
            own: vec![Vec::new(); n],
            foreign: vec![Vec::new(); n],
            city: vec![None; n],
            zone: vec![false; n],
        };
        for (k, u) in obs.units.iter().enumerate() {
            if let Some(i) = Self::at(obs, (u.x, u.y)) {
                let side = if u.owner == obs.civ {
                    &mut b.own
                } else {
                    &mut b.foreign
                };
                side[i].push(k);
            }
        }
        for (k, c) in obs.cities.iter().enumerate() {
            if let Some(i) = Self::at(obs, (c.x, c.y)) {
                b.city[i] = Some(k);
            }
        }
        for i in (0..n).filter(|&i| !b.foreign[i].is_empty()) {
            let u = &obs.units[b.foreign[i][0]];
            for to in NEIGHBOURS.iter().filter_map(|&s| obs.beside((u.x, u.y), s)) {
                if let Some(k) = Self::at(obs, to) {
                    // As `builtin-1` sees it: soldiers ashore hold the land around them, ships the sea.
                    b.zone[k] |= Self::ocean(obs, i) == Self::ocean(obs, k);
                }
            }
        }
        b
    }

    /// Whether a zone of control bars the step, as far as the civ sees.
    fn barred(&self, b: &Board, u: &UnitView, from: usize, to: usize) -> bool {
        let held = self.base.base.base.units[usize::from(u.type_id)].held;
        held && b.zone[from]
            && b.zone[to]
            && b.own[to].is_empty()
            && b.city[to].is_none()
            && b.city[from].is_none()
    }

    fn ocean(obs: &Observation, i: usize) -> bool {
        obs.seen[i].is_none_or(|t| t.terrain == OCEAN_TERRAIN)
    }

    fn damage(obs: &Observation, unit: usize) -> i32 {
        let closer = obs.closer.as_ref();
        let found = closer.and_then(|c| {
            c.damage
                .binary_search_by_key(&unit, |d| d.0)
                .ok()
                .map(|i| c.damage[i].1)
        });
        found.unwrap_or(0).into()
    }

    /// How the ground helps a defender.
    fn ground(&self, obs: &Observation, i: Option<usize>) -> i32 {
        let kinds = &self.base.terrain_defense;
        i.and_then(|i| obs.seen[i]).map_or(2, |t| {
            let kind = kinds.get(usize::from(t.terrain)).copied();
            kind.unwrap_or(2) + i32::from(t.river)
        })
    }

    fn walled(obs: &Observation, c: &CityView) -> bool {
        let closer = obs.closer.as_ref();
        closer.is_some_and(|k| k.walled.contains(&c.index))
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

    /// Strength of `u` as a defender on its tile, where the civ sees it; a foreigner in a city is taken to be fortified.
    fn strength(&self, obs: &Observation, u: &UnitView, city: Option<&CityView>, by: &Kind) -> i32 {
        let ground = self.ground(obs, Self::at(obs, (u.x, u.y)));
        let walled = city.is_some_and(|c| Self::walled(obs, c));
        let order = obs.unit_orders.iter().find(|o| o.0 == u.index);
        let dug_in = order.map_or(city.is_some(), |o| matches!(o.1, 1 | 2));
        Self::holds(self.kind(u), u.veteran, ground, walled, dug_in, by)
    }

    /// How likely the attacker wins, of 1, and how much of the defender's whole hit points it takes off on the average
    /// when it loses, times how likely that is.
    fn battle(ka: &Kind, kd: &Kind, attack: i32, defense: i32, hits: (i32, i32)) -> (f64, f64) {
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

    /// `battle` of two units where they stand.
    fn chance(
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
        Self::battle(ka, kd, attack, defense, (left(ka, a), left(kd, d)))
    }

    /// The foreigner who would defend `tile` against `a`.
    fn defender<'a>(
        &self,
        obs: &'a Observation,
        b: &Board,
        i: usize,
        a: &UnitView,
    ) -> Option<&'a UnitView> {
        let city = b.city[i].map(|c| &obs.cities[c]);
        let rate = |u: &UnitView| {
            let hits = self.kind(u).hits;
            self.strength(obs, u, city, self.kind(a)) * (hits - Self::damage(obs, u.index)).max(1)
                / hits
        };
        b.foreign[i]
            .iter()
            .map(|&k| &obs.units[k])
            .max_by_key(|u| rate(u))
    }

    /// What an attack on the tile is worth, in rows of shields: what may fall against what may be lost.
    fn worth(&self, obs: &Observation, b: &Board, a: &UnitView, i: usize) -> Option<(f64, f64)> {
        let k = self.kind(a);
        let d = self.defender(obs, b, i, a)?;
        // Only a fighter reaches an aircraft; a ship at sea is out of a soldier's way.
        if k.attack <= 0
            || self.kind(d).domain == 1
            || self.kind(d).domain == 2 && b.city[i].is_none()
        {
            return None;
        }
        let city = b.city[i].map(|c| &obs.cities[c]);
        let (chance, worn) = self.chance(obs, a, d, city);
        let cost = |u: &UnitView| f64::from(self.kind(u).cost.min(30));
        let gain = match city {
            // One falls after another; the city is won with the last.
            Some(c) => {
                cost(d)
                    + (12. + 2. * f64::from(c.size) + self.points(obs, c) * 8.)
                        / b.foreign[i].len() as f64
            }
            None if obs.closer.as_ref().is_some_and(|c| c.dies_alone) => cost(d),
            // Otherwise a lost battle in the open takes the whole stack.
            None => b.foreign[i].iter().map(|&u| cost(&obs.units[u])).sum(),
        };
        // What a lost attack wears down falls to the next, if others stand ready.
        let worn = if city.is_some() && self.ready(obs, a, d) {
            worn * gain * WEAR
        } else {
            0.
        };
        let lost = if k.one_shot {
            cost(a)
        } else {
            (1. - chance) * cost(a)
        };
        Some((chance * gain + worn - lost, chance))
    }

    /// Whether others beside `d` can attack it after `a`.
    fn ready(&self, obs: &Observation, a: &UnitView, d: &UnitView) -> bool {
        let others = obs.units.iter().filter(|u| {
            u.owner == obs.civ
                && u.index != a.index
                && u.moves_left > 0
                && self.kind(u).soldier()
                && self.kind(u).attack > 1
                && Self::distance(obs, (u.x, u.y), (d.x, d.y)) <= 1
        });
        others.count() >= FOLLOWERS
    }

    /// Keeps in mind who holds the foreign cities in sight.
    fn remember(&mut self, obs: &Observation, b: &Board) {
        for c in &obs.cities {
            if c.owner == obs.civ {
                self.garrisons.remove(&c.index);
                continue;
            }
            let Some(i) = Self::at(obs, (c.x, c.y)).filter(|&i| !b.foreign[i].is_empty()) else {
                continue;
            };
            let holds = b.foreign[i].iter().map(|&k| &obs.units[k]);
            let holds = holds.map(|u| (usize::from(u.type_id), u.veteran)).collect();
            self.garrisons.insert(c.index, holds);
        }
    }

    /// What `k` is worth against the garrisons nearest to `at`, as last seen: how surely it wins for its price.
    fn against(&self, obs: &Observation, k: &Kind, targets: &[&CityView]) -> f64 {
        let each = targets.iter().map(|c| {
            let ground = self.ground(obs, Self::at(obs, (c.x, c.y)));
            let walled = Self::walled(obs, c);
            let worst = self.garrisons[&c.index].iter().map(|&(t, veteran)| {
                let d = &self.kinds[t];
                let defense = Self::holds(d, veteran, ground, walled, true, k);
                Self::battle(k, d, k.attack * 8, defense, (k.hits, d.hits)).0
            });
            worst.fold(1., f64::min)
        });
        let chance = each.sum::<f64>() / targets.len() as f64;
        // A place in the army has its price too, so the cheapest is not the best by its price alone.
        let use_of = (4 + k.moves.min(3)) * (4 + k.defense.min(4));
        chance * f64::from(use_of) / (f64::from(k.cost + 6) * (1.2 - chance))
    }

    /// The foreign cities nearest to `from` whose garrison was seen.
    fn targets<'a>(&self, obs: &'a Observation, from: &CityView) -> Vec<&'a CityView> {
        let far = |c: &CityView| Self::distance(obs, (from.x, from.y), (c.x, c.y));
        let known = obs.cities.iter();
        let mut known: Vec<_> = known
            .filter(|c| c.owner != obs.civ && self.garrisons.contains_key(&c.index))
            .collect();
        known.sort_by_key(|c| (far(c), c.index));
        known.truncate(TARGETS);
        known
    }

    fn points(&self, obs: &Observation, c: &CityView) -> f64 {
        let closer = obs.closer.as_ref();
        let found = closer.and_then(|k| k.objectives.iter().find(|o| o.0 == c.index));
        found.map_or(0., |o| f64::from(o.1))
    }

    /// Steps by land from the nearest of `from` to every known tile, `cost` ahead for each.
    fn steps(
        obs: &Observation,
        b: &Board,
        from: impl IntoIterator<Item = (Tile, u16)>,
        most: u16,
    ) -> Vec<u16> {
        let mut far = vec![FAR; obs.seen.len()];
        let mut starts: Vec<(u16, Tile)> = from.into_iter().map(|(t, c)| (c, t)).collect();
        starts.sort_unstable();
        let mut starts = starts.into_iter().peekable();
        let mut queue: VecDeque<(u16, Tile)> = VecDeque::new();
        loop {
            // The later starts join when the wave has come as far.
            let next = match (queue.front(), starts.peek()) {
                (Some(q), Some(s)) if s.0 <= q.0 => starts.next(),
                (None, Some(_)) => starts.next(),
                _ => None,
            };
            if let Some((cost, tile)) = next {
                if let Some(i) = Self::at(obs, tile).filter(|&i| far[i] > cost) {
                    far[i] = cost;
                    queue.push_front((cost, tile));
                }
                continue;
            }
            let Some((cost, tile)) = queue.pop_front() else {
                break;
            };
            if cost >= most {
                continue;
            }
            for step in NEIGHBOURS {
                let Some(to) = obs.beside(tile, step) else {
                    continue;
                };
                let Some(i) = Self::at(obs, to) else { continue };
                if far[i] <= cost + 1 || Self::ocean(obs, i) || !b.foreign[i].is_empty() {
                    continue;
                }
                far[i] = cost + 1;
                queue.push_back((cost + 1, to));
            }
        }
        far
    }

    /// How many guards the city should have, as counted this turn.
    fn need(&self, _obs: &Observation, c: &CityView) -> usize {
        self.needs.get(&c.index).copied().unwrap_or(1)
    }

    fn count_need(&self, obs: &Observation, c: &CityView) -> usize {
        let near = |t: Tile, d: i32| Self::distance(obs, (c.x, c.y), t) <= d;
        let threat = (obs.units.iter())
            .filter(|u| u.owner != obs.civ && near((u.x, u.y), NEAR))
            .filter(|u| self.kind(u).attack > 0 && self.kind(u).domain == 0)
            .count();
        let border = obs
            .cities
            .iter()
            .any(|f| f.owner != obs.civ && near((f.x, f.y), BORDER));
        let valued = usize::from(self.points(obs, c) >= 3.);
        (1 + usize::from(border || threat > 0) + (threat / 2).min(2)).max(1 + valued)
    }

    /// The units that hold the city, best first.
    fn guards(&self, obs: &Observation, b: &Board, c: &CityView) -> Vec<usize> {
        let Some(i) = Self::at(obs, (c.x, c.y)) else {
            return Vec::new();
        };
        let mut here: Vec<(i32, std::cmp::Reverse<usize>)> =
            (b.own[i].iter().map(|&k| &obs.units[k]))
                .filter(|u| self.kind(u).soldier() && self.kind(u).defense > 0)
                .map(|u| {
                    let k = self.kind(u);
                    // Of equals the one that is of less use elsewhere.
                    let strength = k.defense * k.hits * if u.veteran { 3 } else { 2 };
                    (strength * 16 / (8 + k.attack), std::cmp::Reverse(u.index))
                })
                .collect();
        here.sort_unstable_by(|a, b| b.cmp(a));
        let n = self.need(obs, c);
        here.into_iter().take(n).map(|(_, u)| u.0).collect()
    }

    fn guard_type(&self, obs: &Observation, city: usize) -> Option<usize> {
        let types = self.kinds.iter().enumerate();
        let able = types.filter(|(t, k)| {
            k.soldier() && k.defense > 0 && self.base.base.base.buildable(obs, city, *t)
        });
        let value =
            |k: &Kind| k.defense * k.hits * 100 / (k.cost + 2) + i32::from(k.role == ROLE_DEFEND);
        able.max_by_key(|(t, k)| (value(k), std::cmp::Reverse(*t)))
            .map(|(t, _)| t)
    }

    /// The soldier to buy in `from`: by the garrisons nearest to it, and at large while none was seen.
    fn army_type(&self, obs: &Observation, from: &CityView) -> Option<usize> {
        let types = self.kinds.iter().enumerate();
        let able = types.filter(|(t, k)| {
            k.soldier()
                && k.attack > 1
                && !k.one_shot
                && self.base.base.base.buildable(obs, from.index, *t)
        });
        let targets = self.targets(obs, from);
        if targets.is_empty() {
            return self.army_type_at_large(obs, from.index);
        }
        let able = able.map(|(t, k)| (self.against(obs, k, &targets), t));
        let best = able.max_by(|a, b| a.0.total_cmp(&b.0).then(b.1.cmp(&a.1)))?;
        if best.0 > 0. {
            return Some(best.1);
        }
        self.army_type_at_large(obs, from.index)
    }

    fn army_type_at_large(&self, obs: &Observation, city: usize) -> Option<usize> {
        let types = self.kinds.iter().enumerate();
        let able = types.filter(|(t, k)| {
            k.soldier()
                && k.attack > 1
                && !k.one_shot
                && self.base.base.base.buildable(obs, city, *t)
        });
        // An attack twice as strong is worth more than two attacks; so are hit points and firepower.
        let value =
            |k: &Kind| k.attack * k.attack * k.hits * k.fire * (2 + k.moves.min(3)) / (k.cost + 2);
        able.max_by_key(|(t, k)| (value(k), std::cmp::Reverse(*t)))
            .map(|(t, _)| t)
    }

    /// The next city whose production changes or is bought.
    fn production(&mut self, obs: &Observation, b: &Board) -> Option<Order> {
        let short =
            |s: &Self, c: &CityView| s.need(obs, c).saturating_sub(s.guards(obs, b, c).len());
        for c in obs.cities.iter().filter(|c| c.owner == obs.civ) {
            if self.looked.contains(&c.index) || short(self, c) == 0 {
                continue;
            }
            self.looked.insert(c.index);
            // `builtin-1` has no say in this city's production this turn.
            self.base.base.base.done.insert(usize::MAX - c.index);
            let Some(item) = self.guard_type(obs, c.index).map(|t| t as i8) else {
                continue;
            };
            if c.building != Some(item) {
                return Some(Order::SetProduction {
                    city: c.index,
                    item,
                });
            }
        }
        None
    }

    /// Gold: guards for cities that lack them, then soldiers where the front is nearest.
    fn purchase(&mut self, obs: &Observation, b: &Board) -> Option<Order> {
        let closer = obs.closer.as_ref()?;
        let gold = obs.treasury - RESERVE;
        let asked = |c: &&CityView| c.owner == obs.civ && !self.bought.contains(&c.index);
        let wants = obs.cities.iter().filter(asked).filter_map(|c| {
            let short = self
                .need(obs, c)
                .saturating_sub(self.guards(obs, b, c).len());
            let front = Self::at(obs, (c.x, c.y))
                .map_or(FAR, |i| self.front.as_ref().map_or(FAR, |f| f.1[i]));
            (short > 0 || front != FAR).then_some((short, front, c))
        });
        let (short, _, c) =
            wants.max_by_key(|&(short, front, c)| (short, std::cmp::Reverse((front, c.index))))?;
        let city = c.index;
        let item = match short {
            0 => self.army_type(obs, c),
            _ => self.guard_type(obs, city),
        };
        let item = item.map(|t| t as i8);
        let Some(item) = item else {
            self.bought.insert(city);
            return self.purchase(obs, b);
        };
        if c.building != Some(item) {
            // Said once already: a scenario's script does not let the city build it.
            if !self.ordered.insert((city, item)) {
                self.bought.insert(city);
                return self.purchase(obs, b);
            }
            // An improvement that is under way goes on, unless the city is in need.
            return Some(Order::SetProduction { city, item });
        }
        self.bought.insert(city);
        let quote = closer.hurry.iter().find(|q| q.0 == city).map(|q| q.1);
        match quote.filter(|q| q.price <= gold) {
            Some(quote) => Some(Order::BuyProduction { city, quote }),
            None => self.purchase(obs, b),
        }
    }

    /// The best attack this unit has beside it, if it is worth it.
    fn attack(&self, obs: &Observation, b: &Board, u: &UnitView, least: f64) -> Option<Order> {
        let mut best: Option<(f64, Order)> = None;
        let from = Self::at(obs, (u.x, u.y))?;
        for step in NEIGHBOURS {
            let Some(to) = obs.beside((u.x, u.y), step) else {
                continue;
            };
            let Some(i) = Self::at(obs, to) else { continue };
            if self.been.contains(&(u.index, to.0, to.1))
                || Self::ocean(obs, i)
                || Self::ocean(obs, from)
            {
                continue;
            }
            let city = b.city[i]
                .map(|c| &obs.cities[c])
                .filter(|c| c.owner != obs.civ);
            let (value, order) = if b.foreign[i].is_empty() {
                let Some(c) = city.filter(|_| self.kind(u).attack > 0) else {
                    continue;
                };
                (
                    1000.,
                    Order::OccupyCity {
                        unit: u.index,
                        city: c.index,
                    },
                )
            } else {
                match self.worth(obs, b, u, i) {
                    Some((value, chance)) if value > 0. && chance >= least => {
                        (value, Order::Move { unit: u.index, to })
                    }
                    _ => continue,
                }
            };
            if best.as_ref().is_none_or(|(v, _)| value > *v) {
                best = Some((value, order));
            }
        }
        best.map(|(_, order)| order)
    }

    /// The step from `u`'s tile that brings it nearest by `far`.
    fn follow(&self, obs: &Observation, b: &Board, u: &UnitView, far: &[u16]) -> Option<Tile> {
        let from = Self::at(obs, (u.x, u.y))?;
        let here = far[from];
        let mut best: Option<(u16, i32, Tile)> = None;
        for step in NEIGHBOURS {
            let Some(to) = obs.beside((u.x, u.y), step) else {
                continue;
            };
            let Some(i) = Self::at(obs, to) else { continue };
            let foreign = !b.foreign[i].is_empty()
                || b.city[i].is_some_and(|c| obs.cities[c].owner != obs.civ);
            if foreign
                || Self::ocean(obs, i)
                || far[i] > here
                || far[i] == here && self.trails.get(&u.index).is_some_and(|t| t.contains(&to))
                || self.barred(b, u, from, i)
                || self.been.contains(&(u.index, to.0, to.1))
            {
                continue;
            }
            // Of equals a road, then the better ground.
            let ground = obs.seen[i].map_or(0, |t| {
                let defense = self
                    .base
                    .terrain_defense
                    .get(usize::from(t.terrain))
                    .copied()
                    .unwrap_or(2);
                defense + 8 * i32::from(t.road || t.rail)
            });
            let key = (far[i], -ground, to);
            if best.is_none_or(|k| key < k) {
                best = Some(key);
            }
        }
        best.map(|(_, _, to)| to)
    }

    fn leave(&mut self, u: &UnitView) {
        let trail = self.trails.entry(u.index).or_default();
        trail.push_back((u.x, u.y));
        if trail.len() > TRAIL {
            trail.pop_front();
        }
    }

    fn fortify(obs: &Observation, b: &Board, u: &UnitView) -> Option<Order> {
        let i = Self::at(obs, (u.x, u.y))?;
        let order = obs.unit_orders.iter().find(|o| o.0 == u.index).map(|o| o.1);
        (!matches!(order, Some(1 | 2)) && !(Self::ocean(obs, i) && b.city[i].is_none()))
            .then_some(Order::Fortify { unit: u.index })
    }

    /// Whether enough soldiers stand around `u` for the city it is before.
    fn strong_enough(&self, obs: &Observation, u: &UnitView) -> bool {
        let here = (u.x, u.y);
        let near = |t: Tile, d: i32| Self::distance(obs, here, t) <= d;
        let friends = (obs.units.iter())
            .filter(|v| v.owner == obs.civ && near((v.x, v.y), 2))
            .filter(|v| self.kind(v).soldier() && self.kind(v).attack > 1)
            .count();
        let enemies = (obs.units.iter())
            .filter(|v| v.owner != obs.civ && near((v.x, v.y), 3) && self.kind(v).defense > 0)
            .count();
        friends > enemies.max(1)
    }

    fn army(&mut self, obs: &Observation, b: &Board) -> Option<Order> {
        let mut posts: HashSet<usize> = HashSet::new();
        let mut short: Vec<(usize, &CityView, usize)> = Vec::new();
        for c in obs.cities.iter().filter(|c| c.owner == obs.civ) {
            let guards = self.guards(obs, b, c);
            let lacks = self.need(obs, c) - guards.len();
            let lacks = lacks.saturating_sub(self.called.get(&c.index).copied().unwrap_or(0));
            if lacks > 0 {
                short.push((lacks, c, guards.len()));
            }
            posts.extend(guards);
        }
        // Soldiers are called to the cities that lack them, an empty one first.
        short.sort_by_key(|(lacks, c, has)| (*has, std::cmp::Reverse(*lacks), c.index));
        for (_, c, _) in short {
            let way = self.ways.remove(&c.index);
            let free = |u: &&UnitView| {
                u.owner == obs.civ
                    && u.moves_left > 0
                    && !self.done.contains(&u.index)
                    && !posts.contains(&u.index)
                    && self.kind(u).soldier()
                    && self.kind(u).defense > 0
            };
            let far = way.unwrap_or_else(|| Self::steps(obs, b, [((c.x, c.y), 0)], CALL));
            let candidates = obs.units.iter().filter(free).filter_map(|u| {
                let d = far[Self::at(obs, (u.x, u.y))?];
                (d > 0 && d != FAR).then_some((d, u.index, u))
            });
            let nearest = candidates.min_by_key(|k| (k.0, k.1)).map(|k| k.2);
            let step = nearest.and_then(|u| Some((u, self.follow(obs, b, u, &far)?)));
            // It goes on as far as it can; the call holds for the turn.
            let arrives =
                step.is_some_and(|(_, to)| Self::at(obs, to).is_some_and(|i| far[i] == 0));
            self.ways.insert(c.index, far);
            if let Some((u, to)) = step {
                if arrives || u.moves_left <= obs.movement_parts {
                    *self.called.entry(c.index).or_default() += 1;
                    self.done.insert(u.index);
                }
                self.leave(u);
                return Some(Order::Move { unit: u.index, to });
            }
        }
        for u in obs
            .units
            .iter()
            .filter(|u| u.owner == obs.civ && u.moves_left > 0)
        {
            if self.done.contains(&u.index) || !self.kind(u).soldier() {
                continue;
            }
            if posts.contains(&u.index) {
                // A guard goes out only for a battle it is sure of.
                if let Some(order @ Order::Move { .. }) = self.attack(obs, b, u, 0.85) {
                    return Some(order);
                }
                self.done.insert(u.index);
                match Self::fortify(obs, b, u) {
                    Some(order) => return Some(order),
                    None => continue,
                }
            }
            if let Some(order) = self.attack(obs, b, u, 0.) {
                return Some(order);
            }
            let Some(i) = Self::at(obs, (u.x, u.y)) else {
                continue;
            };
            let front = &self.front.as_ref()?.1;
            let mut to = None;
            if self.kind(u).attack > 0 && front[i] != FAR {
                let waits = front[i] <= GATHER + 2 && !self.strong_enough(obs, u);
                let since = *self.waits.entry(u.index).or_insert(obs.turn);
                if !waits {
                    self.waits.insert(u.index, obs.turn);
                }
                if !waits || obs.turn - since >= PATIENCE {
                    to = self.follow(obs, b, u, front);
                }
            } else if self.kind(u).attack > 0 {
                to = self.explore(obs, b, u);
            }
            if let Some(to) = to {
                self.been.insert((u.index, u.x, u.y));
                self.leave(u);
                return Some(Order::Move { unit: u.index, to });
            }
            self.done.insert(u.index);
            if let Some(order) = Self::fortify(obs, b, u) {
                return Some(order);
            }
        }
        None
    }

    /// The way to the nearest unknown tile, where no foreign city is known by land.
    fn explore(&self, obs: &Observation, b: &Board, u: &UnitView) -> Option<Tile> {
        let start = Self::at(obs, (u.x, u.y))?;
        let mut from: Vec<Option<Tile>> = vec![None; obs.seen.len()];
        from[start] = Some((u.x, u.y));
        let mut queue = VecDeque::from([(u.x, u.y)]);
        while let Some(tile) = queue.pop_front() {
            for step in NEIGHBOURS {
                let Some(to) = obs.beside(tile, step) else {
                    continue;
                };
                let i = Self::at(obs, to)?;
                if obs.seen[i].is_none() && tile != (u.x, u.y) {
                    let mut last = tile;
                    while let Some(before) = from[Self::at(obs, last)?].filter(|&t| t != (u.x, u.y))
                    {
                        last = before;
                    }
                    return Some(last);
                }
                let barred = tile == (u.x, u.y) && self.been.contains(&(u.index, to.0, to.1));
                if from[i].is_some() || barred || Self::ocean(obs, i) || !b.foreign[i].is_empty() {
                    continue;
                }
                from[i] = Some(tile);
                queue.push_back(to);
            }
        }
        None
    }

    /// What `builtin-1` would do, with the units this policy orders out of its hands.
    fn others(&mut self, obs: &Observation) -> Order {
        let ours = |u: &&UnitView| {
            let k = &self.kinds[usize::from(u.type_id)];
            u.owner == obs.civ
                && (self.done.contains(&u.index)
                    || k.domain == 1
                    || k.domain == 0 && k.role != ROLE_SETTLE)
        };
        let ours: HashSet<usize> = obs.units.iter().filter(ours).map(|u| u.index).collect();
        self.base.base.begin(obs);
        self.base.base.base.done.extend(&ours);
        self.base.kept = ours;
        self.base.cities_and_units(obs)
    }

    /// How far every tile is from the enemy, found anew each turn and when a city changes hands.
    fn look_ahead(&mut self, obs: &Observation, b: &Board) {
        let state = obs.cities.iter().fold(obs.turn as u64, |h, c| {
            h.wrapping_mul(31)
                .wrapping_add(c.index as u64 * 8 + u64::from(c.owner))
        });
        if self.front.as_ref().is_some_and(|f| f.0 == state) {
            return;
        }
        let foreign = obs.cities.iter().filter(|c| c.owner != obs.civ).map(|c| {
            let guards = Self::at(obs, (c.x, c.y)).map_or(0, |i| b.foreign[i].len());
            ((c.x, c.y), 2 * guards.min(4) as u16)
        });
        let own = || obs.cities.iter().filter(|c| c.owner == obs.civ);
        let raiders = obs.units.iter().filter(|u| {
            u.owner != obs.civ
                && self.kind(u).soldier()
                && own().any(|c| Self::distance(obs, (c.x, c.y), (u.x, u.y)) <= NEAR)
        });
        let from: Vec<_> = foreign.chain(raiders.map(|u| ((u.x, u.y), 1))).collect();
        self.front = Some((state, Self::steps(obs, b, from, FAR - 1)));
        self.ways.clear();
        self.needs = own().map(|c| (c.index, self.count_need(obs, c))).collect();
    }
}

impl Player for BuiltIn2 {
    fn learn_rules(&mut self, rules: &Rules) {
        self.base.learn_rules(rules);
        self.kinds = Self::kinds_of(rules);
    }

    fn fresh(&self) -> Box<dyn Player> {
        Box::new(Self::with(self.base.anew(), self.kinds.clone()))
    }

    fn reads_economy(&self, turn: i16) -> bool {
        self.base.reads_economy(turn)
    }

    fn looks_closer(&self) -> bool {
        true
    }

    fn action_cap(&self) -> usize {
        ORDERS
    }

    fn act(&mut self, obs: &Observation) -> Order {
        if self.turn != obs.turn {
            self.turn = obs.turn;
            self.done.clear();
            self.been.clear();
            self.looked.clear();
            self.bought.clear();
            self.ordered.clear();
            self.called.clear();
            self.last = None;
            let own = obs.units.iter().filter(|v| v.owner == obs.civ);
            let own: HashSet<usize> = own.map(|v| v.index).collect();
            self.waits.retain(|u, _| own.contains(u));
            self.trails.retain(|u, _| own.contains(u));
        }
        if let (Some((unit, to)), Some(OrderResult::Rejected(why))) =
            (self.last.take(), &obs.last_result)
        {
            match to.filter(|_| matches!(*why, ZONE_REFUSED | CLOSED_REFUSED)) {
                // Nothing is spent: another step may do.
                Some(to) => {
                    self.been.insert((unit, to.0, to.1));
                    self.done.remove(&unit);
                }
                None => {
                    self.done.insert(unit);
                }
            }
        }
        if let Some(order) = self.base.research(obs) {
            return order;
        }
        if let Some(order) = self.base.paradrop_order(obs) {
            return order;
        }
        let b = Self::board(obs);
        self.look_ahead(obs, &b);
        if self.base.reads_economy(obs.turn) {
            if let Some(order) = self.production(obs, &b) {
                return order;
            }
        }
        if let Some(order) = self.army(obs, &b) {
            self.last = match order {
                Order::Move { unit, to } => Some((unit, Some(to))),
                Order::OccupyCity { unit, .. } | Order::Fortify { unit } => Some((unit, None)),
                _ => None,
            };
            return order;
        }
        let order = self.others(obs);
        if order == Order::EndTurn {
            // Last, when it is known where soldiers are missing.
            self.remember(obs, &b);
            if let Some(order) = self.purchase(obs, &b) {
                return order;
            }
        }
        order
    }
}

#[cfg(test)]
mod tests;
