//! The barbarians' unit AI `0x509a51`: what a barbarian unit does when its turn comes, and when it
//! demands a ransom for a city (#876). Evidence: `tools/barbarian_unit_check.py`, whose contexts
//! run the routine whole; [`WorldState::barbarian_plan`] replays them.
//!
//! In short, for a unit on land:
//!
//! 1. in the outermost two rows it is removed;
//! 2. in a city or fortress a garrison stays: a defender, or the last one or so that nobody threatens;
//! 3. every fourth turn it goes home for good if the nearest city is on another landmass or more
//!    than eight steps away;
//! 4. a leader keeps to a fighter near by;
//! 5. else the eight neighbours are weighed. The first **empty city of another civ** ends the
//!    search: the unit takes it, unless its owner is a person who pays ([`Ransom`]);
//! 6. a unit with little to gain spoils the land of a person's city.
//!
//! In a game on several maps a unit that can go to another one by itself does so by lot, before all this
//! ([`crate::ai_map_way`]).
//!
//! A ship with a hold lands its passengers near a city, attacks a ship beside it, or sails to the
//! city most worth it. Aircraft (`0x50b725`) and warships (`0x50c6d0`) hunt: [`prowl`].
use crate::movement::NEIGHBOURS;
use crate::several_maps::own_row;
use crate::WorldState;
use tot_kit::Rules;

/// `@UNITS_ADVANCED` flags (type byte `+0x24`): the unit takes no cities; it lives beyond the
/// rules for the map's edge and the way home; it stands on any terrain.
const TAKES_NO_CITY: u8 = 0x08;
const HOMELESS: u8 = 0x40;
const ANY_TERRAIN: u8 = 0x10;
/// `@UNITS` flag: ignores zones of control.
const IGNORES_ZONES: u16 = 0x02;
/// Roles: a defender, the leader's (Diplomat), and the first of the unarmed ones.
const DEFENDER: u8 = 1;
const ENVOY: u8 = 6;
const UNARMED: u8 = 5;
/// Partisans, whom the routine knows by their type.
const PARTISANS: u8 = 9;
/// The correction ([`WorldState::corrections`]) by which the barbarians' aircraft and warships without a hold act; they rested.
pub(crate) const PROWLERS: u64 = 1 << 39;
/// Nothing chosen: the answer direction 8.
const STAY: usize = 8;
/// A score that decides: a city, a rival's unit.
const PRIZE: i32 = 99;

pub const ORDERS_NONE: u8 = 0xFF;
const ORDERS_FORTIFY: u8 = 1;
/// A go-to, and a single step.
const ORDERS_GOTO: u8 = 0x0C;
const ORDERS_STEP: u8 = 0x1C;

/// The first twenty of the original's offsets around a tile (`0x5d1620`, `0x5d1650`): a city's
/// tiles without the city itself.
pub const CITY_RING: [(i32, i32); 20] = [
    (1, -1),
    (2, 0),
    (1, 1),
    (0, 2),
    (-1, 1),
    (-2, 0),
    (-1, -1),
    (0, -2),
    (2, -2),
    (2, 2),
    (-2, 2),
    (-2, -2),
    (1, -3),
    (3, -1),
    (3, 1),
    (1, 3),
    (-1, 3),
    (-3, 1),
    (-3, -1),
    (-1, -3),
];

/// What the original keeps of a unit and the engine does not: the direction of its last step
/// (record `+0xd`, -1 for none) and the turns a ship has waited (`+0xf`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Memory {
    pub last: i8,
    pub wait: u8,
}

impl Default for Memory {
    fn default() -> Self {
        Self { last: -1, wait: 0 }
    }
}

/// What the routine asks of others.
pub trait Oracle {
    /// `0x554aa0(low, high)`.
    fn draw(&mut self, low: i32, high: i32) -> i32;
    /// `0x48e615`: the first direction of the unit's way to `to`, -1 for none.
    fn way(&mut self, world: &WorldState, unit: usize, to: (u16, u16)) -> i8;
    /// `0x570e6e`: whether the landmass touches the body of water.
    fn touches(&mut self, world: &WorldState, landmass: u8, water: u8) -> bool;
}

/// A city that a barbarian unit is about to take, and what it asks to spare it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Ransom {
    pub city: usize,
    pub gold: i32,
}

/// How a visit ends.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum End {
    /// The unit disappears: `0x56c376` at the map's edge, `0x56c652` elsewhere.
    Removed { edge: bool },
    /// It spoils its tile (`0x4a35da`) and has moved.
    Pillage,
    /// A ship puts its passengers ashore near this city.
    Land { city: usize },
    /// It goes to the same place on another map, in a game on several.
    Cross { map: usize },
    /// It flies home (`0x4a3a6f`, [`crate::go_home`]).
    Home,
    /// It rests, or goes on with the orders in the plan.
    Orders,
    /// The owner is asked first. A refusal goes on with the plan's step into the city.
    Ransom(Ransom),
}

/// The visit's result, the unit's record with it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Plan {
    pub end: End,
    pub orders: u8,
    pub goto: Option<(u16, u16)>,
    pub memory: Memory,
    /// The rest of its movement is spent (`0x56cddc`).
    pub spent: bool,
}

/// The amount (`0x50ac4c..0x50ad4b`): half the owner's gold, at least 50 and 25 a citizen (`size`); from the
/// strongest civ, with more than four cities and after the year number 200, all of it in whole
/// hundreds, or more than it has if that is below 1,000.
pub fn ransom_gold(gold: i32, size: i32, strongest: bool, cities: i16, year: i16) -> i32 {
    if strongest && year > 200 && cities > 4 {
        let whole = gold / 100 * 100;
        if whole < 1000 {
            gold + 1
        } else {
            whole
        }
    } else {
        (gold / 2).max(50).max(25 * size)
    }
}

/// The parts of a unit's type the routine reads.
struct Kind {
    id: u8,
    domain: u8,
    role: u8,
    hold: u8,
    attack: i32,
    defence: i32,
    advanced: u8,
    flags: u16,
}

impl Kind {
    fn of(rules: &Rules, id: u8) -> Self {
        let t = usize::from(id);
        Self {
            id,
            domain: rules.unit_domain(t).unwrap_or(0),
            role: rules.unit_role(t).unwrap_or(0),
            hold: rules.unit_hold(t).unwrap_or(0) as u8,
            attack: rules.unit_attack(t).unwrap_or(0) as i32,
            defence: rules.unit_defense(t).unwrap_or(0) as i32,
            advanced: rules.unit_advanced_flags(t),
            flags: rules.unit_flags(t).unwrap_or(0) as u16,
        }
    }
}

impl WorldState {
    /// The units on a tile, in slot order.
    fn stack_at(&self, at: (i32, i32)) -> impl Iterator<Item = (usize, &crate::Unit)> {
        self.units
            .iter()
            .enumerate()
            .filter(move |(_, u)| u.id != 0 && (i32::from(u.x), i32::from(u.y)) == at)
    }

    /// `0x5691ed`: the head of the tile's stack.
    pub(crate) fn head_of(&self, at: (i32, i32)) -> Option<&crate::Unit> {
        self.stack_at(at)
            .min_by_key(|(slot, u)| (u.stack_pos, *slot))
            .map(|(_, u)| u)
    }

    fn foreign_city(&self, at: (i32, i32), civ: u8) -> Option<usize> {
        self.any_city(at)
            .filter(|&c| self.cities[c].owner & 15 != u16::from(civ))
    }

    pub(crate) fn any_city(&self, at: (i32, i32)) -> Option<usize> {
        let (x, y) = (u16::try_from(at.0).ok()?, u16::try_from(at.1).ok()?);
        self.city_at(x, y)
    }

    /// `0x56b307`: an enemy beside the tile, unless the tile is a city.
    fn threatened(&self, at: (i32, i32), civ: u8) -> bool {
        if self.any_city(at).is_some() {
            return false;
        }
        let sea = self.is_ocean_tile(at.0, at.1);
        NEIGHBOURS.iter().any(|&(dx, dy)| {
            let to = (self.wrap_x(at.0 + dx), at.1 + dy);
            self.on_map(to.0, to.1)
                && self.is_ocean_tile(to.0, to.1) == sea
                && self.head_of(to).is_some_and(|u| {
                    u.owner != civ
                        && self.diplomacy[usize::from(civ)][usize::from(u.owner) & 7] & 8 == 0
                })
        })
    }

    /// The visit of the barbarian unit `unit` (`0x509a51`). Nothing in the world changes.
    pub fn barbarian_plan(
        &self,
        rules: &Rules,
        unit: usize,
        memory: Memory,
        ask: &mut dyn Oracle,
    ) -> Plan {
        let u = &self.units[unit];
        let mut visit = Visit {
            w: self,
            rules,
            unit,
            civ: u.owner,
            at: (i32::from(u.x), i32::from(u.y)),
            kind: Kind::of(rules, u.type_id),
            plan: Plan {
                end: End::Orders,
                orders: if u.orders == ORDERS_GOTO {
                    ORDERS_GOTO
                } else {
                    ORDERS_NONE
                },
                goto: u.goto,
                memory,
                spent: false,
            },
        };
        visit.run(ask);
        visit.plan
    }
}

struct Visit<'a> {
    w: &'a WorldState,
    rules: &'a Rules,
    unit: usize,
    civ: u8,
    at: (i32, i32),
    kind: Kind,
    plan: Plan,
}

/// What stands beside the unit.
struct Near {
    city: Option<usize>,
    distance: i32,
}

impl Visit<'_> {
    fn role(&self, t: u8) -> u8 {
        self.rules.unit_role(usize::from(t)).unwrap_or(0)
    }

    fn with_role(&self, role: u8) -> usize {
        self.w
            .stack_at(self.at)
            .filter(|(_, u)| self.role(u.type_id) == role)
            .count()
    }

    fn neighbour(&self, k: usize) -> Option<(i32, i32)> {
        let (dx, dy) = NEIGHBOURS[k];
        let to = (self.w.wrap_x(self.at.0 + dx), self.at.1 + dy);
        (self.w.on_map(to.0, to.1) && self.stands_on(to)).then_some(to)
    }

    /// `0x57073a`.
    fn stands_on(&self, at: (i32, i32)) -> bool {
        self.kind.advanced & ANY_TERRAIN != 0 || !self.impassable(at)
    }

    /// `0x5706e4`.
    fn impassable(&self, at: (i32, i32)) -> bool {
        let ground = self.w.map.ground(self.w.index(at.0, at.1).unwrap());
        crate::terrain_work::impassable(self.rules, ground)
    }

    fn bits(&self, at: (i32, i32)) -> u8 {
        self.w.map.improvements[self.w.index(at.0, at.1).unwrap()]
    }

    fn landmass(&self, at: (i32, i32)) -> u8 {
        self.w.map.landmass[self.w.index(at.0, at.1).unwrap()]
    }

    fn place(&self, city: usize) -> (i32, i32) {
        let c = &self.w.cities[city];
        (i32::from(c.x), i32::from(c.y))
    }

    fn owner(&self, city: usize) -> u8 {
        (self.w.cities[city].owner & 15) as u8
    }

    fn human(&self, civ: u8) -> bool {
        self.w.human_mask & 1u8.checked_shl(civ.into()).unwrap_or(0) != 0
    }

    fn homeless(&self) -> bool {
        self.kind.advanced & HOMELESS != 0
    }

    fn remove(&mut self, edge: bool) {
        self.plan.end = End::Removed { edge };
    }

    /// `0x505b1f`.
    fn go_to(&mut self, to: (i32, i32), orders: u8) {
        self.plan.orders = orders;
        self.plan.goto = Some((to.0 as u16, to.1 as u16));
    }

    /// The end `0x50b646`: a go-to that has arrived is over.
    fn close(&mut self) {
        let here = (self.at.0 as u16, self.at.1 as u16);
        if self.plan.orders == ORDERS_GOTO && self.plan.goto == Some(here) {
            self.plan.orders = ORDERS_NONE;
        }
    }

    fn run(&mut self, ask: &mut dyn Oracle) {
        let height = self.w.map.stored_h as i32;
        if !(2..height - 2).contains(&own_row(height, self.at.1)) {
            if !self.homeless() {
                return self.remove(true);
            }
            // The original turns the unit about: (12 - last) mod 8.
            let last = i32::from(self.plan.memory.last);
            self.plan.memory.last = ((12 - last) % 8) as i8;
            self.plan.orders = ORDERS_NONE;
        }
        let (city, distance) = self.w.unit_ai_nearest_city(self.at, None);
        let near = Near { city, distance };
        if self.kind.hold != 0 {
            return self.sail(&near, ask);
        }
        let prowls = self.w.corrections & PROWLERS != 0;
        if self.kind.domain == 2 && self.kind.role == prowl::WARSHIP && prowls && self.hunt() {
            return self.close();
        }
        // `0x50a322`: any other unit that can cross by itself goes by lot.
        if self.w.map.maps() > 1 {
            // Of the original's numbers only what is left by the one it divides by counts.
            let mut rand = || ask.draw(0, i32::from(i16::MAX));
            let way = self.w.barbarian_crossing(self.rules, self.unit, &mut rand);
            if let Some(map) = way {
                self.plan.end = End::Cross { map };
                return self.close();
            }
        }
        if self.kind.domain != 0 && !prowls {
            self.plan.spent = true;
            return;
        }
        let mut near = near;
        if self.kind.domain == 1 {
            if self.fly(ask) {
                return self.close();
            }
            // The original keeps one distance (`0x5e6f70`), and has just asked for the barbarians' own nearest city.
            near.distance = self.w.unit_ai_nearest_city(self.at, Some(self.civ)).1;
        }
        self.march(&near, ask);
    }

    fn sail(&mut self, near: &Near, ask: &mut dyn Oracle) {
        let aboard = self.w.stack_at(self.at).count();
        if aboard - self.with_role(ENVOY) <= 1 && !self.homeless() {
            return self.remove(false);
        }
        self.plan.memory.wait = self.plan.memory.wait.wrapping_add(1);
        if self.plan.memory.wait as i8 > 30 && !self.homeless() {
            return self.remove(false);
        }
        let height = self.w.map.stored_h as i32;
        for k in 0..8 {
            let Some(to) = self.neighbour(k) else {
                continue;
            };
            let water = self.w.is_ocean_tile(to.0, to.1);
            let standing = self.w.head_of(to);
            if let Some(city) = near.city.filter(|&c| {
                near.distance <= 8
                    && !water
                    && standing.is_none()
                    && self.w.any_city(to).is_none()
                    && (2..height - 2).contains(&own_row(height, to.1))
                    && self.landmass(to) == self.landmass(self.place(c))
            }) {
                let unfit = self.with_role(0) == 0 && self.with_role(DEFENDER) == 0;
                if aboard <= 2 && unfit && near.distance < 3 {
                    return self.remove(false);
                }
                // Each person who sees the shore and owns the city is told.
                self.plan.end = End::Land { city };
                self.plan.spent = true;
                return self.close();
            }
            if water && standing.is_some_and(|u| u.owner > 0) {
                return self.step(k);
            }
        }
        if self.plan.orders == ORDERS_GOTO {
            return self.close();
        }
        let lake = self
            .w
            .is_ocean_tile(self.at.0, self.at.1)
            .then(|| self.landmass(self.at));
        let mut best = (0, None);
        for c in 0..self.w.cities.len() {
            let there = &self.w.cities[c];
            if there.city_id == 0 || there.map_id != 0 || self.owner(c) == 0 {
                continue;
            }
            let place = self.place(c);
            if lake.is_some_and(|lake| !ask.touches(self.w, self.landmass(place), lake)) {
                continue;
            }
            let worth =
                (self.w.arrival_chance(c) + 50) / (self.w.step_distance(self.at, place) + 1);
            if worth > best.0 {
                best = (worth, Some(c));
            }
        }
        match best.1 {
            None => self.remove(false),
            Some(c) => {
                self.go_to(self.roads_of(self.place(c)), ORDERS_GOTO);
                self.close();
            }
        }
    }

    /// `0x505b6f`: the first water tile of the city's ring in the ship's sea with free land of the
    /// city's landmass beside it, else the city.
    fn roads_of(&self, city: (i32, i32)) -> (i32, i32) {
        let w = self.w;
        let shifted = |at: (i32, i32), (dx, dy): (i32, i32)| {
            let to = (w.wrap_x(at.0 + dx), at.1 + dy);
            w.on_map(to.0, to.1).then_some(to)
        };
        let shore = |at| {
            NEIGHBOURS.iter().any(|&d| {
                shifted(at, d).is_some_and(|to| {
                    !w.is_ocean_tile(to.0, to.1)
                        && !self.impassable(to)
                        && self.landmass(to) == self.landmass(city)
                        && w.any_city(to).is_none()
                })
            })
        };
        CITY_RING
            .iter()
            .filter_map(|&d| shifted(city, d))
            .find(|&at| {
                w.is_ocean_tile(at.0, at.1)
                    && self.stands_on(at)
                    && self.landmass(at) == self.landmass(self.at)
                    && shore(at)
            })
            .unwrap_or(city)
    }

    /// The step in direction `k`, or none (`0x50b4d5`).
    fn step(&mut self, k: usize) {
        if k == STAY {
            self.plan.memory.last = -1;
            self.plan.spent = true;
            if self.kind.role == DEFENDER || self.bits(self.at) & 0x42 == 0x40 {
                let harbour = self.kind.domain != 2 || self.w.any_city(self.at).is_some();
                if harbour {
                    self.plan.orders = ORDERS_FORTIFY;
                }
            }
        } else {
            let (dx, dy) = NEIGHBOURS[k];
            let to = (self.w.wrap_x(self.at.0 + dx), self.at.1 + dy);
            self.go_to(to, ORDERS_STEP);
        }
        self.close();
    }

    fn march(&mut self, near: &Near, ask: &mut dyn Oracle) {
        let w = self.w;
        let stack = w.stack_at(self.at).count();
        let zone = w.threatened(self.at, self.civ);
        let afloat = w.is_ocean_tile(self.at.0, self.at.1);
        if near.distance == 0 || self.bits(self.at) & 0x42 == 0x40 {
            let fighters = stack - self.with_role(ENVOY);
            if self.kind.role == DEFENDER || (fighters <= 1 && !zone) {
                let wanted = 2 + usize::from(near.distance == 0) + usize::from(!zone);
                if wanted > stack || self.kind.attack < self.kind.defence {
                    self.plan.orders = ORDERS_FORTIFY;
                    return self.step(STAY);
                }
            }
        }
        let clock = i32::from(w.turn) + self.unit as i32;
        let same_land = near
            .city
            .is_some_and(|c| self.landmass(self.at) == self.landmass(self.place(c)));
        if !self.homeless()
            && near.city.is_some()
            && clock & 3 == 0
            && !afloat
            && (!same_land || near.distance > 8)
        {
            return self.remove(false);
        }
        let wish = self.wish(near, same_land);
        if wish.is_some() {
            let (x, y) = self.place(near.city.unwrap());
            self.plan.goto = Some((x as u16, y as u16));
            self.plan.memory.last = ask.way(w, self.unit, (x as u16, y as u16));
        }
        if self.kind.role >= UNARMED {
            if afloat {
                if near.distance < 3 {
                    return self.remove(false);
                }
            } else {
                if stack > 1 && self.with_role(self.kind.role) < 2 {
                    return self.step(STAY);
                }
                if let Some((_, (place, _))) = self
                    .comrade()
                    .filter(|&(guard, (_, distance))| distance <= 3 && self.role(guard) < 2)
                {
                    // It joins a fighter (mission `0x58`).
                    self.go_to(place, ORDERS_GOTO);
                    return self.close();
                }
                if (i32::from(w.turn) & 7) + 4 <= near.distance && !self.homeless() {
                    return self.remove(false);
                }
            }
        }
        self.weigh(near, zone, afloat, stack, wish, ask);
    }

    /// Where the unit would like to go: towards a person's city worth a raid, as the signs of the
    /// steps in x and y. The original takes y from -3 instead of its own row: always downwards.
    fn wish(&self, near: &Near, same_land: bool) -> Option<(i32, i32)> {
        let city = near.city.filter(|_| same_land)?;
        let owner = self.owner(city);
        if !self.human(owner) {
            return None;
        }
        if owner == self.civ
            || self.w.city_counts[usize::from(owner)] < 2
            || self.w.treasury[usize::from(owner)] < 100
        {
            return None;
        }
        let mut dx = self.place(city).0 - self.at.0;
        if self.w.wraps() && self.w.logical_width() >> 1 <= dx.abs() {
            dx = -dx;
        }
        Some((dx.signum(), 1))
    }

    /// `0x56ce0c`: the type of the unit's nearest comrade, its tile and distance; the later slot
    /// wins a tie.
    #[allow(clippy::type_complexity)]
    fn comrade(&self) -> Option<(u8, ((i32, i32), i32))> {
        let mut best: Option<(u8, ((i32, i32), i32))> = None;
        for (slot, u) in self.w.units.iter().enumerate() {
            if u.id == 0 || u.owner != self.civ || slot == self.unit {
                continue;
            }
            let at = (i32::from(u.x), i32::from(u.y));
            let d = self.w.step_distance(self.at, at);
            if best.is_none_or(|b| d <= b.1 .1) {
                best = Some((u.type_id, (at, d)));
            }
        }
        best
    }

    /// The eight neighbours (`0x50aa2b..0x50b4d5`).
    fn weigh(
        &mut self,
        near: &Near,
        zone: bool,
        afloat: bool,
        stack: usize,
        wish: Option<(i32, i32)>,
        ask: &mut dyn Oracle,
    ) {
        let w = self.w;
        let (mut best, mut way) = (-999, STAY);
        for k in 0..8 {
            let Some(to) = self.neighbour(k) else {
                continue;
            };
            if w.is_ocean_tile(to.0, to.1) != (self.kind.domain == 2) {
                continue;
            }
            let standing = w.head_of(to);
            let mut score = 0;
            if self.kind.role >= UNARMED {
                if let Some(u) = standing {
                    score += if u.owner == self.civ { PRIZE } else { -PRIZE };
                }
                let ground = w.map.ground(w.index(to.0, to.1).unwrap());
                score += self.rules.terrain_move_cost(ground).unwrap_or(1) as i32;
                score += ask.draw(0, 3) + 4 * w.unit_ai_nearest_city(to, None).1;
            } else {
                if let Some(city) = w.foreign_city(to, self.civ) {
                    if afloat {
                        continue;
                    }
                    if self.kind.id == PARTISANS && standing.is_some() {
                        if (i32::from(w.turn) + self.unit as i32) & 7 == 0 {
                            continue;
                        }
                        if stack <= 1 {
                            self.plan.orders = ORDERS_FORTIFY;
                            if best < PRIZE {
                                (best, way) = (PRIZE, STAY);
                            }
                        }
                    } else {
                        // It walks in, or attacks; an empty city may buy it off first.
                        self.step(k);
                        if standing.is_none() {
                            if let Some(ransom) = self.demand(city, near) {
                                self.plan.end = End::Ransom(ransom);
                            }
                        }
                        return;
                    }
                }
                let i = w.index(to.0, to.1).unwrap();
                if w.map.owner[i] & 15 != self.civ {
                    score += 4;
                }
                score += match w.map.improvements[i] {
                    b if b & 0x40 != 0 => 8,
                    b if b & 0x0C != 0 => 6,
                    _ => 0,
                };
                score += ask.draw(0, 5);
                match standing {
                    Some(u) if u.owner == self.civ => {
                        if !afloat {
                            continue;
                        }
                        score -= 20;
                    }
                    Some(u) => {
                        let role = self.role(u.type_id);
                        if afloat || (self.kind.id == PARTISANS && role < UNARMED) {
                            continue;
                        }
                        if self.kind.id == PARTISANS || role != ENVOY {
                            score += PRIZE;
                        }
                    }
                    None => {
                        if zone
                            && self.kind.role == 0
                            && w.threatened(to, self.civ)
                            && self.kind.flags & IGNORES_ZONES == 0
                        {
                            continue;
                        }
                    }
                }
                if i32::from(self.plan.memory.last) == k as i32 {
                    score += 6;
                }
                if let Some((x, y)) = wish {
                    let (dx, dy) = NEIGHBOURS[k];
                    score += 2 * (i32::from(dx.signum() == x) + i32::from(dy.signum() == y));
                }
            }
            if score >= best {
                (best, way) = (score, k);
            }
        }
        if best < PRIZE {
            if w.any_city(self.at).is_some() && stack <= 1 {
                way = STAY;
            } else if w.units[self.unit].moves_left <= w.movement_parts(self.rules)
                && near.city.is_some_and(|c| self.human(self.owner(c)))
            {
                let bits = self.bits(self.at);
                if bits & 0x4C != 0 || (self.kind.id == PARTISANS && bits & 0x10 != 0) {
                    self.plan.end = End::Pillage;
                    self.plan.spent = true;
                    return self.close();
                }
            }
        }
        self.step(way);
    }

    /// The question of `RANSOMCITY`: only to a person who can pay. The citizens counted are those of
    /// the city nearest to the unit, which need not be the one it is about to take: the original
    /// reads that city's record (`-0x5c`) here.
    fn demand(&self, city: usize, near: &Near) -> Option<Ransom> {
        if self.kind.advanced & TAKES_NO_CITY != 0 {
            return None;
        }
        let w = self.w;
        let owner = self.owner(city);
        let civ = usize::from(owner);
        let gold = ransom_gold(
            w.treasury[civ],
            near.city.map_or(0, |c| i32::from(w.cities[c].size as i8)),
            w.ai_state.power_ranks[civ] == 7,
            w.city_counts[civ],
            w.year,
        );
        (self.human(owner) && w.treasury[civ] >= gold).then_some(Ransom { city, gold })
    }
}

mod prowl;
#[cfg(test)]
mod tests;
