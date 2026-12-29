//! Over the water: where soldiers can reach no enemy by land, they gather in a port, ships take them to a beach near
//! a foreign city, a wave at a time, and come back for the next.
//!
//! What it takes from the games of a person: a wave waits until it is larger than the garrison it goes against, and the
//! ships keep to their strait. A caller with an army of its own gives in its fronts and guards ([`Landing::plan`]) and
//! asks what a soldier should do ([`Landing::berth`], [`Landing::ashore`]) and the ships ([`Landing::fleet`]). To any
//! other it is a [`Skill`]: it moves the soldiers it needs and the ships, and says which those are
//! ([`Landing::keeps`]).

use super::odds::Odds;
use super::tiles::{self, at, ocean, Tile, Tiles, FAR};
use super::Skill;
use crate::movement::{CLOSED_REFUSED, ZONE_REFUSED};
use crate::player::{CityView, Observation, Order, OrderResult, UnitView};
use std::cmp::Reverse;
use std::collections::{HashMap, HashSet};

/// The least and the most soldiers of a wave.
const WAVE: (usize, usize) = (3, 12);
/// Turns after which the least wave sails, too.
const PATIENCE: i16 = 5;
/// What a step ashore counts against a tile at sea.
const ASHORE: i32 = 5;
/// How near by land the front counts for a city whose soldiers go by ship.
const OVERSEAS: u16 = 500;
const SENTRIED: u8 = 3;

/// The way from one landmass to the enemy.
struct Voyage {
    port: Tile,
    city: usize,
    land: u16,
    /// Steps to the port, by land and by sea.
    walk: Vec<u16>,
    home: Vec<u16>,
    wave: usize,
    /// Soldiers who are not needed as guards there, and the room of the ships that come for them.
    men: usize,
    room: usize,
}

/// Where a ship goes: steps by sea to the tile before the beach, and the beach.
struct Course {
    far: Vec<u16>,
    beach: Tile,
}

/// What a soldier does who can reach no enemy by land.
pub(crate) enum Berth<'a> {
    /// It goes to the port, by these steps.
    Walk(&'a [u16]),
    /// It is there and lies down, for the ship to take it.
    Sleep,
    /// It sleeps already.
    Wait,
}

/// What a caller knows and keeps: who stands where, tiles a unit does not step onto again this turn, and units that need
/// no more orders.
pub(crate) struct Hands<'a> {
    pub(crate) tiles: &'a Tiles,
    pub(crate) been: &'a mut HashSet<(usize, u16, u16)>,
    pub(crate) done: &'a mut HashSet<usize>,
}

/// What the skill keeps when it is its own caller.
#[derive(Default)]
struct Alone {
    turn: Option<i16>,
    been: HashSet<(usize, u16, u16)>,
    done: HashSet<usize>,
    last: Option<(usize, Tile)>,
    /// How many held each foreign city when it was last in sight, by slot.
    garrisons: HashMap<usize, usize>,
    /// Units that are its own for now.
    kept: HashSet<usize>,
}

pub(crate) struct Landing {
    odds: Odds,
    /// The cities it goes for, by slot; none: whatever is nearest.
    targets: Vec<usize>,
    /// How many guards stay in each own city, where no caller says so.
    guards: usize,
    /// The state of the board the voyages were planned for.
    state: Option<u64>,
    /// Steps by land to the enemy, as the caller counts them.
    front: Vec<u16>,
    /// The landmass of every known land tile.
    lands: Vec<u16>,
    voyages: Vec<Voyage>,
    courses: HashMap<usize, Option<Course>>,
    /// The beach a laden ship is bound for, and the port an empty one serves.
    bound: HashMap<usize, Tile>,
    serves: HashMap<usize, Tile>,
    /// Ports whose wave sails this turn, and since when men wait there.
    sails: HashSet<usize>,
    since: HashMap<usize, i16>,
    /// Ships that were given nothing to do.
    idle: HashSet<usize>,
    alone: Alone,
}

impl Landing {
    pub(crate) fn new(odds: Odds, targets: Vec<usize>, guards: usize) -> Self {
        Self {
            odds,
            targets,
            guards,
            state: None,
            front: Vec::new(),
            lands: Vec::new(),
            voyages: Vec::new(),
            courses: HashMap::new(),
            bound: HashMap::new(),
            serves: HashMap::new(),
            sails: HashSet::new(),
            since: HashMap::new(),
            idle: HashSet::new(),
            alone: Alone::default(),
        }
    }

    /// Other cities to go for.
    pub(crate) fn aim(&mut self, targets: Vec<usize>) {
        if self.targets != targets {
            self.targets = targets;
            self.state = None;
        }
    }

    pub(crate) fn new_turn(&mut self) {
        self.sails.clear();
        self.idle.clear();
        self.courses.clear();
    }

    /// Whether it takes soldiers over the sea.
    pub(crate) fn carrier(&self, u: &UnitView) -> bool {
        let k = self.odds.kind(u);
        k.domain == 2 && k.hold > 0
    }

    fn fights(&self, u: &UnitView) -> bool {
        let k = self.odds.kind(u);
        k.soldier() && k.attack > 0
    }

    fn wanted(&self, obs: &Observation, c: &CityView) -> bool {
        c.owner != obs.civ && (self.targets.is_empty() || self.targets.contains(&c.index))
    }

    /// The tile at sea nearest by `sea` from which men step onto `beach`.
    fn before(obs: &Observation, sea: &[u16], beach: Tile) -> Option<(u16, Tile)> {
        let near = tiles::around(obs, beach).filter_map(|t| {
            let k = at(obs, t)?;
            (sea[k] != FAR && ocean(obs, k)).then_some((sea[k], t))
        });
        near.min()
    }

    /// Whether men can land there with an enemy before them.
    fn open(&self, obs: &Observation, tiles: &Tiles, i: usize) -> bool {
        self.front[i] != FAR && !tiles.city_of(obs, i, false) && tiles.foreign[i].is_empty()
    }

    /// The best beach for who starts at one of `from`: the tile at sea before it, and the beach.
    fn beach(&self, obs: &Observation, tiles: &Tiles, from: &[Tile]) -> Option<(Tile, Tile)> {
        let sea = tiles::by_sea(obs, tiles, from);
        let each = tiles::all(obs).filter_map(|beach| {
            let i = at(obs, beach)?;
            if ocean(obs, i) || !self.open(obs, tiles, i) {
                return None;
            }
            let (way, before) = Self::before(obs, &sea, beach)?;
            let value = i32::from(way) + ASHORE * i32::from(self.front[i])
                - 2 * self.odds.ground(obs, beach);
            Some((value, before, beach))
        });
        each.min().map(|(_, before, beach)| (before, beach))
    }

    /// The tile at sea before `beach`, if a landing there still makes sense.
    fn again(
        &self,
        obs: &Observation,
        tiles: &Tiles,
        u: &UnitView,
        beach: Tile,
    ) -> Option<(Tile, Tile)> {
        at(obs, beach).filter(|&i| self.open(obs, tiles, i))?;
        let sea = tiles::by_sea(obs, tiles, &[(u.x, u.y)]);
        Self::before(obs, &sea, beach).map(|(_, before)| (before, beach))
    }

    /// Plans the voyages anew when `state` is another. `front` is how far each tile is from the enemy by land, `guards`
    /// how many stay in an own city, `holds` how many were last seen in a foreign one, by slot.
    pub(crate) fn plan(
        &mut self,
        obs: &Observation,
        tiles: &Tiles,
        state: u64,
        front: &[u16],
        guards: impl Fn(&CityView) -> usize,
        holds: impl Fn(usize) -> Option<usize>,
    ) {
        if self.state == Some(state) {
            return;
        }
        self.state = Some(state);
        self.front = front.to_vec();
        self.voyages.clear();
        self.courses.clear();
        let own = obs.cities.iter().filter(|c| c.owner == obs.civ);
        let ports: Vec<(usize, Tile, usize)> = own
            .filter_map(|c| {
                let t = (c.x, c.y);
                let i = at(obs, t).filter(|&i| front[i] == FAR)?;
                let mut wet = tiles::around(obs, t).filter_map(|t| at(obs, t));
                wet.any(|k| obs.seen[k].is_some() && ocean(obs, k))
                    .then_some((i, t, c.index))
            })
            .collect();
        if ports.is_empty() {
            return;
        }
        let lands = tiles::lands(obs);
        let mut done = HashSet::new();
        let mut voyages = Vec::new();
        for &(i, _, _) in &ports {
            if !done.insert(lands[i]) {
                continue;
            }
            let of_land: Vec<_> = ports.iter().filter(|p| lands[p.0] == lands[i]).collect();
            let starts: Vec<Tile> = of_land.iter().map(|p| p.1).collect();
            let Some((before, beach)) = self.beach(obs, tiles, &starts) else {
                continue;
            };
            let back = tiles::by_sea(obs, tiles, &[before]);
            // The port nearest to the beach.
            let Some(&&(_, port, city)) = of_land.iter().min_by_key(|p| {
                let near = tiles::around(obs, p.1).filter_map(|t| at(obs, t));
                (near.map(|k| back[k]).min().unwrap_or(FAR), p.2)
            }) else {
                continue;
            };
            // As many as hold the city nearest to the beach, and two more.
            let land = |t: Tile| at(obs, t).map(|k| lands[k]);
            let goals = (obs.cities.iter())
                .filter(|c| self.wanted(obs, c) && land((c.x, c.y)) == land(beach));
            let goal = goals.min_by_key(|c| (tiles::apart(obs, beach, (c.x, c.y)), c.index));
            let holds = goal.and_then(|c| holds(c.index)).unwrap_or(1);
            voyages.push(Voyage {
                port,
                city,
                land: lands[i],
                walk: tiles::by_land(obs, tiles, [(port, 0)], FAR - 1),
                home: tiles::by_sea(obs, tiles, &[port]),
                wave: (holds + 2).clamp(WAVE.0, WAVE.1),
                men: self.spare(obs, &lands, lands[i], &guards),
                room: 0,
            });
        }
        self.assign(obs, &mut voyages);
        self.lands = lands;
        self.voyages = voyages;
    }

    /// The soldiers of a landmass beyond the guards its cities should have.
    fn spare(
        &self,
        obs: &Observation,
        lands: &[u16],
        land: u16,
        guards: impl Fn(&CityView) -> usize,
    ) -> usize {
        let there = |t: Tile| at(obs, t).is_some_and(|i| lands[i] == land);
        let men = obs.units.iter();
        let men = men.filter(|u| u.owner == obs.civ && self.fights(u) && there((u.x, u.y)));
        let own = obs.cities.iter().filter(|c| c.owner == obs.civ);
        let guards = own.filter(|c| there((c.x, c.y))).map(guards);
        men.count().saturating_sub(guards.sum())
    }

    /// Ships go where the most men wait for room; the way there counts against it.
    fn assign(&mut self, obs: &Observation, voyages: &mut [Voyage]) {
        self.serves.clear();
        for u in &obs.units {
            if u.owner != obs.civ || !self.carrier(u) {
                continue;
            }
            let best = voyages.iter_mut().filter_map(|v| {
                let waits = v.men.saturating_sub(v.room) as i32;
                let way = i32::from(Self::way(obs, u, &v.home)?);
                (v.men >= WAVE.0 && waits > 0).then_some((4 * waits.min(12) - way, v))
            });
            if let Some((_, v)) = best.max_by_key(|k| (k.0, Reverse(k.1.city))) {
                v.room += self.odds.kind(u).hold as usize;
                self.serves.insert(u.index, v.port);
            }
        }
    }

    /// Steps by sea from where the ship is, at sea or in a port.
    fn way(obs: &Observation, u: &UnitView, far: &[u16]) -> Option<u16> {
        let here = at(obs, (u.x, u.y))?;
        let next = tiles::around(obs, (u.x, u.y)).filter_map(|t| at(obs, t));
        let least = next.map(|k| far[k]).min().unwrap_or(FAR);
        let least = least.saturating_add(1).min(far[here]);
        (least != FAR).then_some(least)
    }

    /// What a soldier does who can reach no enemy by land; `None` where no ship would help it.
    pub(crate) fn berth(&self, obs: &Observation, u: &UnitView) -> Option<Berth<'_>> {
        let land = *self.lands.get(at(obs, (u.x, u.y))?)?;
        let v = self.voyages.iter().find(|v| v.land == land)?;
        Some(if (u.x, u.y) != v.port {
            Berth::Walk(&v.walk)
        } else if Self::asleep(obs, u) {
            Berth::Wait
        } else {
            Berth::Sleep
        })
    }

    fn asleep(obs: &Observation, u: &UnitView) -> bool {
        let mut orders = obs.unit_orders.iter();
        orders.any(|o| o.0 == u.index && o.1 == SENTRIED)
    }

    /// A soldier at sea goes ashore where its ship has come to its beach.
    pub(crate) fn ashore(
        &self,
        obs: &Observation,
        u: &UnitView,
        been: &HashSet<(usize, u16, u16)>,
    ) -> Option<Order> {
        let i = at(obs, (u.x, u.y))?;
        let ships = obs.units.iter().filter(|s| (s.x, s.y) == (u.x, u.y));
        let mut courses = ships.filter_map(|s| self.courses.get(&s.index)?.as_ref());
        let to = courses.find(|c| c.far[i] == 0)?.beach;
        let once = !been.contains(&(u.index, to.0, to.1));
        once.then_some(Order::Move { unit: u.index, to })
    }

    /// The ships that carry: to the port, and with a wave to the beach. The order may be one for a man aboard.
    pub(crate) fn fleet(&mut self, obs: &Observation, hands: &mut Hands) -> Option<Order> {
        let fleet: Vec<&UnitView> = (obs.units.iter())
            .filter(|u| u.owner == obs.civ && u.moves_left > 0 && self.carrier(u))
            .filter(|u| !hands.done.contains(&u.index) && !self.idle.contains(&u.index))
            .collect();
        for u in fleet {
            let Some(i) = at(obs, (u.x, u.y)) else {
                continue;
            };
            let here = hands.tiles.own[i].iter().map(|&k| &obs.units[k]);
            let men: Vec<&UnitView> = here.filter(|m| self.odds.kind(m).domain == 0).collect();
            if ocean(obs, i) && hands.tiles.city[i].is_none() && !men.is_empty() {
                if let Some(to) = self.sail(obs, hands, u) {
                    return Some(Order::Move { unit: u.index, to });
                }
                hands.done.insert(u.index);
                // It is there: they go ashore.
                let mut men = men
                    .iter()
                    .filter(|m| m.moves_left > 0 && !hands.done.contains(&m.index));
                if let Some(order) = men.find_map(|m| self.ashore(obs, m, hands.been)) {
                    return Some(order);
                }
                continue;
            }
            let at_port = self.voyages.iter().find(|v| {
                let elsewhere = self.serves.get(&u.index);
                v.port == (u.x, u.y) && elsewhere.is_none_or(|p| *p == v.port)
            });
            if let Some(v) = at_port {
                let (city, wave) = (v.city, v.wave);
                let asleep = men.iter().filter(|m| Self::asleep(obs, m)).count();
                if asleep == 0 {
                    self.since.remove(&city);
                } else {
                    let since = *self.since.entry(city).or_insert(obs.turn);
                    if asleep >= wave || asleep >= WAVE.0 && obs.turn - since >= PATIENCE {
                        self.sails.insert(city);
                    }
                    if self.sails.contains(&city) {
                        if let Some(to) = self.sail(obs, hands, u) {
                            self.since.remove(&city);
                            return Some(Order::Move { unit: u.index, to });
                        }
                    }
                }
                // It waits for them.
                self.bound.remove(&u.index);
                hands.done.insert(u.index);
                continue;
            }
            // To the port it serves.
            let port = self.serves.get(&u.index);
            let home = port.and_then(|p| self.voyages.iter().find(|v| v.port == *p));
            match home.and_then(|v| Self::along(obs, hands, u, &v.home)) {
                Some(to) => {
                    hands.been.insert((u.index, u.x, u.y));
                    return Some(Order::Move { unit: u.index, to });
                }
                None => {
                    self.idle.insert(u.index);
                }
            }
        }
        None
    }

    /// The next tile on the way to the beach, planned once a turn for each ship.
    fn sail(&mut self, obs: &Observation, hands: &Hands, u: &UnitView) -> Option<Tile> {
        if !self.courses.contains_key(&u.index) {
            // It keeps to its beach while men can go ashore there.
            let kept = self.bound.get(&u.index).copied();
            let kept = kept.and_then(|beach| self.again(obs, hands.tiles, u, beach));
            let beach = kept.or_else(|| self.beach(obs, hands.tiles, &[(u.x, u.y)]));
            if let Some((_, beach)) = beach {
                self.bound.insert(u.index, beach);
            }
            let course = beach.map(|(before, beach)| Course {
                far: tiles::by_sea(obs, hands.tiles, &[before]),
                beach,
            });
            self.courses.insert(u.index, course);
        }
        let course = self.courses[&u.index].as_ref()?;
        Self::along(obs, hands, u, &course.far)
    }

    /// The step at sea that brings a ship nearer by `far`.
    fn along(obs: &Observation, hands: &Hands, u: &UnitView, far: &[u16]) -> Option<Tile> {
        let here = far[at(obs, (u.x, u.y))?];
        let next = tiles::around(obs, (u.x, u.y)).filter_map(|t| {
            let i = at(obs, t)?;
            let own = hands.tiles.city_of(obs, i, true);
            let open = hands.tiles.foreign[i].is_empty() && (ocean(obs, i) || own);
            let back = hands.been.contains(&(u.index, t.0, t.1));
            (open && !back && far[i] < here).then_some((far[i], t))
        });
        next.min().map(|k| k.1)
    }

    fn voyage_of(&self, c: &CityView) -> Option<&Voyage> {
        self.voyages.iter().find(|v| v.city == c.index)
    }

    /// Whether the soldiers of a landmass gather in this city: how near the front counts for it.
    pub(crate) fn overseas(&self, c: &CityView) -> Option<u16> {
        self.voyage_of(c).map(|v| OVERSEAS + v.wave as u16)
    }

    /// The ship to buy in a port that has more men than room, of the types that `can` be built there.
    pub(crate) fn ship_type(&self, c: &CityView, can: impl Fn(usize) -> bool) -> Option<usize> {
        let v = self.voyage_of(c)?;
        if v.men < WAVE.0 || v.room >= v.men.min(WAVE.1) {
            return None;
        }
        let types = self.odds.kinds.iter().enumerate();
        types
            .filter(|(t, k)| k.domain == 2 && k.hold > 0 && can(*t))
            .max_by_key(|&(t, k)| {
                let worth = k.hold * (2 + k.moves) * (2 + k.defense) * 100 / k.cost;
                (worth, Reverse(t))
            })
            .map(|(t, _)| t)
    }

    /// Whether a whole wave sleeps in the port.
    pub(crate) fn wave_waits(&self, obs: &Observation, c: &CityView) -> bool {
        let here = |u: &&UnitView| u.owner == obs.civ && (u.x, u.y) == (c.x, c.y);
        let men = obs.units.iter().filter(here);
        let men = men.filter(|u| self.odds.kind(u).soldier() && Self::asleep(obs, u));
        self.voyage_of(c).is_some_and(|v| men.count() >= v.wave)
    }
}

/// As a skill of its own.
#[allow(dead_code)] // For the characters.
impl Landing {
    /// Whether the unit is this skill's for now: soldiers on the way to a port, asleep there or aboard, and the ships.
    /// As it was after the last [`Skill::order`].
    pub(crate) fn keeps(&self, unit: usize) -> bool {
        self.alone.kept.contains(&unit)
    }

    /// Whether soldiers can go for the city now: one stands beside it with a move left, or a ship with men who have one
    /// lies before a beach beside it.
    pub(crate) fn ready_for(&self, obs: &Observation, city: usize) -> bool {
        let Some(c) = obs.cities.iter().find(|c| c.index == city) else {
            return false;
        };
        let near = |t: Tile| tiles::apart(obs, t, (c.x, c.y)) <= 1;
        let mut men =
            (obs.units.iter()).filter(|u| u.owner == obs.civ && u.moves_left > 0 && self.fights(u));
        men.any(|u| match at(obs, (u.x, u.y)) {
            Some(i) if ocean(obs, i) => {
                let ships = obs.units.iter().filter(|s| (s.x, s.y) == (u.x, u.y));
                let mut courses = ships.filter_map(|s| self.courses.get(&s.index)?.as_ref());
                courses.any(|k| k.far[i] == 0 && near(k.beach))
            }
            Some(_) => near((u.x, u.y)),
            None => false,
        })
    }

    /// Those who stay in their cities, the best defenders of each.
    fn stay(&self, obs: &Observation, tiles: &Tiles) -> HashSet<usize> {
        let own = obs.cities.iter().filter(|c| c.owner == obs.civ);
        let of_city = own.filter_map(|c| at(obs, (c.x, c.y))).flat_map(|i| {
            let here = tiles.own[i].iter().map(|&k| &obs.units[k]);
            let mut here: Vec<_> = here
                .filter(|u| self.odds.kind(u).soldier() && self.odds.kind(u).defense > 0)
                .map(|u| {
                    let k = self.odds.kind(u);
                    let strength = k.defense * k.hits * if u.veteran { 3 } else { 2 };
                    (Reverse(strength * 16 / (8 + k.attack)), u.index)
                })
                .collect();
            here.sort_unstable();
            here.truncate(self.guards);
            here.into_iter().map(|k| k.1)
        });
        of_city.collect()
    }

    /// The step by land that brings a soldier nearer by `far`.
    fn march(obs: &Observation, hands: &Hands, u: &UnitView, far: &[u16]) -> Option<Tile> {
        let here = far[at(obs, (u.x, u.y))?];
        let next = tiles::around(obs, (u.x, u.y)).filter_map(|t| {
            let i = at(obs, t)?;
            let foreign = !hands.tiles.foreign[i].is_empty() || hands.tiles.city_of(obs, i, false);
            let back = hands.been.contains(&(u.index, t.0, t.1));
            (!foreign && !back && !ocean(obs, i) && far[i] < here).then_some((far[i], t))
        });
        next.min().map(|k| k.1)
    }

    fn men(&mut self, obs: &Observation, hands: &mut Hands) -> Option<Order> {
        let stay = self.stay(obs, hands.tiles);
        let mut kept = std::mem::take(&mut self.alone.kept);
        let mut order = None;
        for u in obs.units.iter().filter(|u| u.owner == obs.civ) {
            let Some(i) = at(obs, (u.x, u.y)) else {
                continue;
            };
            let afloat = ocean(obs, i) && hands.tiles.city[i].is_none();
            // Who must not die is not sent to a beach.
            if !self.fights(u)
                || super::vital(obs, u)
                || !afloat && (stay.contains(&u.index) || self.front[i] != FAR)
            {
                continue;
            }
            let berth = if afloat { None } else { self.berth(obs, u) };
            if !afloat && berth.is_none() {
                continue;
            }
            kept.insert(u.index);
            if order.is_some() || u.moves_left == 0 || hands.done.contains(&u.index) {
                continue;
            }
            order = match berth {
                None => self.ashore(obs, u, hands.been),
                Some(Berth::Walk(walk)) => {
                    let to = Self::march(obs, hands, u, walk);
                    to.map(|to| Order::Move { unit: u.index, to })
                }
                Some(Berth::Sleep) => Some(Order::Sentry { unit: u.index }),
                Some(Berth::Wait) => None,
            };
            match order {
                // Those aboard are asked again when their ship has come to the beach.
                None if !afloat => {
                    hands.done.insert(u.index);
                }
                Some(Order::Move { .. }) => {
                    hands.been.insert((u.index, u.x, u.y));
                }
                _ => {}
            }
        }
        self.alone.kept = kept;
        order
    }

    /// Steps by land to the cities it goes for.
    fn look(&mut self, obs: &Observation, tiles: &Tiles) {
        for (i, c) in tiles.city.iter().enumerate() {
            if let Some(c) = c.map(|c| &obs.cities[c]) {
                if c.owner != obs.civ && !tiles.foreign[i].is_empty() {
                    let holds = tiles.foreign[i].len();
                    self.alone.garrisons.insert(c.index, holds);
                }
            }
        }
        let state = obs.cities.iter().fold(obs.turn as u64, |h, c| {
            h.wrapping_mul(31)
                .wrapping_add(c.index as u64 * 8 + u64::from(c.owner))
        });
        if self.state == Some(state) {
            return;
        }
        let goals = obs.cities.iter().filter(|c| self.wanted(obs, c));
        let front = tiles::by_land(obs, tiles, goals.map(|c| ((c.x, c.y), 0)), FAR - 1);
        let holds = std::mem::take(&mut self.alone.garrisons);
        let guards = self.guards;
        self.plan(
            obs,
            tiles,
            state,
            &front,
            |_| guards,
            |c| holds.get(&c).copied(),
        );
        self.alone.garrisons = holds;
    }
}

impl Skill for Landing {
    fn order(&mut self, obs: &Observation) -> Option<Order> {
        if self.alone.turn != Some(obs.turn) {
            self.alone.turn = Some(obs.turn);
            self.alone.been.clear();
            self.alone.done.clear();
            self.alone.last = None;
            self.new_turn();
        }
        let refused = match &obs.last_result {
            Some(OrderResult::Rejected(why)) => Some(*why),
            _ => None,
        };
        if let Some(((unit, to), why)) = self.alone.last.take().zip(refused) {
            self.alone.been.insert((unit, to.0, to.1));
            if !matches!(why, ZONE_REFUSED | CLOSED_REFUSED) {
                self.alone.done.insert(unit);
            }
        }
        let tiles = Tiles::of(obs);
        self.look(obs, &tiles);
        self.alone.kept.clear();
        let mut been = std::mem::take(&mut self.alone.been);
        let mut done = std::mem::take(&mut self.alone.done);
        let mut hands = Hands {
            tiles: &tiles,
            been: &mut been,
            done: &mut done,
        };
        let order = self.men(obs, &mut hands);
        let order = order.or_else(|| self.fleet(obs, &mut hands));
        (self.alone.been, self.alone.done) = (been, done);
        for u in obs.units.iter().filter(|u| u.owner == obs.civ) {
            let laden = self.bound.contains_key(&u.index);
            if self.carrier(u) && (laden || self.serves.contains_key(&u.index)) {
                self.alone.kept.insert(u.index);
            }
        }
        if let Some(Order::Move { unit, to }) = order {
            self.alone.last = Some((unit, to));
        }
        order
    }
}
