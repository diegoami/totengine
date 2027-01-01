//! The original's "Accelerated Startup" (`0x48a428(stage)`): a new game begins on turn 21 or 41, and every civ has what it
//! would have made of the years. Called once, when the civs stand on the map and what they start with is settled
//! ([`crate::start_balance`]). The Original game's rules alone; the other two have lists of their own.
//!
//! Evidence: `docs/evidence/accelerated-start.json`, by `tools/accelerated_start_check.py`. Its rules in words are in
//! `docs/tracks/fragments/accelerated-startup.md`.
//!
//! Native quirks kept: the place for a second city is judged by its distance to the *last* unit outside a city, where
//! the smallest distance is reckoned and never looked at; and without such a unit by what the square before had.
use tot_kit::Rules;

use crate::combat::CrtRand;
use crate::go_home::AIRBASE_SEARCH as NEAR;
use crate::movement::{NEIGHBOURS, OCEAN_TERRAIN};
use crate::pathfinder::{PathCache, Route};
use crate::{Unit, WorldState};

const ALPHABET: usize = 1;
const BRONZE: usize = 8;
const BRIDGES: usize = 7;
const CEREMONIAL: usize = 9;
const CURRENCY: usize = 20;
const HORSES: usize = 36;
const MONARCHY: usize = 54;
const POLYTHEISM: usize = 64;
const POTTERY: usize = 65;
const WHEEL: usize = 87;
/// What a civ learns that finds no place for a second city.
const INSTEAD: [usize; 5] = [20, 47, 18, 56, 12];

const WARRIORS: u8 = 2;
const PHALANX: u8 = 3;
const ARCHERS: u8 = 4;
const LEGION: u8 = 5;
const PIKEMEN: u8 = 6;
const HORSEMEN: u8 = 15;
const CHARIOT: u8 = 16;
const ELEPHANT: u8 = 17;

const BARRACKS: usize = 2;
const GRANARY: usize = 3;
const TEMPLE: usize = 4;
const MARKET: usize = 5;
const COLOSSEUM: usize = 14;

const FORTIFIED: u8 = 2;
const IRRIGATION: u8 = 4;
const MINE: u8 = 8;
const ROAD: u8 = 0x10;
const HILLS: u8 = 4;

impl WorldState {
    /// `stage` 1 begins on turn 21, 2 on turn 41.
    pub(crate) fn start_later(&mut self, rules: &Rules, stage: u8, rng: &mut CrtRand) {
        let late = stage > 1;
        // `0x48a4ad`: where the last of each civ's units stands.
        let mut starts = [None; 8];
        for u in self.units.iter().filter(|u| u.id != 0) {
            starts[usize::from(u.owner & 7)] = Some((u.x, u.y));
        }
        let mut seen = 0;
        for civ in 1..8u8 {
            if let Some(at) = starts[usize::from(civ)] {
                self.found_a_past(rules, civ, at, late, &mut seen, rng);
            }
        }
        self.turn = if late { 41 } else { 21 };
    }

    fn found_a_past(
        &mut self,
        rules: &Rules,
        civ: u8,
        at: (u16, u16),
        late: bool,
        seen: &mut i32,
        rng: &mut CrtRand,
    ) {
        let c = usize::from(civ);
        for advance in [HORSES, CEREMONIAL, ALPHABET, BRONZE] {
            self.learn_early(rules, civ, advance);
        }
        self.research[c].acquired = 4;
        if late {
            let person = self.human_mask & (1 << civ) != 0;
            for _ in 0..3 {
                if let Some(advance) = self.first_advance(rules, civ, person, rng) {
                    self.techs[c][advance / 8] |= 1 << (advance % 8);
                }
                self.research[c].acquired += 1;
            }
        }
        // What a computer's first city sees (#884) belongs to this routine, whatever the game asks for later.
        let asked = self.corrections;
        self.corrections |= crate::founding::LATE_FIRST_CITY;
        let city = self.create_city(rules, civ, at.0, at.1);
        self.corrections = asked;
        let Some(city) = city else {
            return;
        };
        self.treasury[c] = (rng.rand() as i32 % 50 + 25) * (1 + i32::from(late));
        self.cities[city].size = if late { 5 } else { 3 };
        // `0x48a8aa`: where more than one stands there, the first of them is at home there.
        let stack: Vec<usize> = (0..self.units.len())
            .filter(|&u| self.units[u].id != 0 && (self.units[u].x, self.units[u].y) == at)
            .collect();
        if let Some(&first) = stack.iter().min_by_key(|&&u| self.units[u].stack_pos) {
            if stack.len() > 1 {
                self.units[first].home = city as u16;
            }
        }
        // The second starting kind of the leader (`0x606f82`): 3 in rules without the table.
        let leader = usize::try_from(self.ai_state.leader_ids[c]).ok();
        let row = leader.and_then(|l| rules.section("INITIAL_SETTINGS")?.rows.get(l));
        let second = row.and_then(|r| r.get(2)?.trim().parse().ok());
        let guard = if self.cities[city].building == PIKEMEN as i8 {
            PIKEMEN
        } else {
            ARCHERS
        };
        let rides = if self.civ_has_tech(civ, WHEEL) {
            CHARIOT
        } else {
            HORSEMEN
        };
        self.place_early(rules, civ, at, second.unwrap_or(PHALANX), true);
        self.place_early(rules, civ, at, guard, true);
        self.place_early(rules, civ, at, rides, false);
        self.build_early(city, TEMPLE);
        if late {
            let rides = if self.civ_has_tech(civ, POLYTHEISM) {
                ELEPHANT
            } else {
                CHARIOT
            };
            self.place_early(rules, civ, at, rides, false);
            if self.civ_has_tech(civ, POTTERY) {
                self.build_early(city, GRANARY);
            }
            let trades = self.civ_has_tech(civ, CURRENCY);
            self.build_early(city, if trades { MARKET } else { BARRACKS });
        }
        self.work_ground(city, if late { 4 } else { 2 });
        if late {
            match self.second_place(at, seen) {
                Some(place) => self.second_city(rules, civ, city, place, rng),
                None => self.larger_city(rules, civ, city),
            }
        }
        if self.civ_has_tech(civ, MONARCHY) {
            self.governments[c] = 2;
        }
        self.refresh_city_totals(rules, city, false);
    }

    /// `0x4a2111` and `0x49dedf` before the first turn: an advance that the civ's group may have is known, whatever it
    /// builds on, and not counted.
    fn learn_early(&mut self, rules: &Rules, civ: u8, advance: usize) -> bool {
        let may = self.tech_group_flag(rules, civ, advance) != 2;
        if may {
            self.techs[usize::from(civ)][advance / 8] |= 1 << (advance % 8);
        }
        may
    }

    /// `0x56a1c0`: at home in the city it stands in.
    fn place_early(&mut self, rules: &Rules, civ: u8, at: (u16, u16), kind: u8, fortified: bool) {
        let orders = if fortified { FORTIFIED } else { 0xff };
        let home = self.city_at(at.0, at.1);
        self.allocate_unit(
            rules,
            Unit {
                type_id: kind,
                owner: civ,
                x: at.0,
                y: at.1,
                is_leader: false,
                moves_left: 0,
                veteran: false,
                damage: 0,
                orders,
                stack_pos: 0,
                work: 0,
                moved: false,
                paradropped: false,
                automated: false,
                goto: None,
                carrier: None,
                home: home.map_or(crate::NO_HOME, |c| c as u16),
                id: 0,
            },
        );
    }

    /// `0x4300af`.
    fn build_early(&mut self, city: usize, building: usize) {
        self.cities[city].buildings[building >> 3] |= 1 << (building & 7);
    }

    /// `0x489d71`: the best bare squares about a city get a road, and a mine on hills, irrigation elsewhere. Then the civ
    /// knows the land about it.
    fn work_ground(&mut self, city: usize, squares: usize) {
        let (at, civ) = (
            (self.cities[city].x, self.cities[city].y),
            (self.cities[city].owner & 15) as u8,
        );
        let about = |w: &Self, n: usize| -> Vec<(usize, (u16, u16), usize)> {
            let place = |(k, &(dx, dy)): (usize, &(i32, i32))| {
                let (x, y) = w.offset_tile(at.0, at.1, dx, dy)?;
                Some((k, (x, y), w.map.stored_index(x, y)?))
            };
            NEAR[..n].iter().enumerate().filter_map(place).collect()
        };
        for _ in 0..squares {
            let mut best = (0, None);
            for (k, (x, y), i) in about(self, 20) {
                // Where units stand nothing is worked either: their bit is among the works.
                if self.map.improvements[i] != 0 || self.holder_at(i).is_some() {
                    continue;
                }
                let (x, y) = (i32::from(x), i32::from(y));
                let worth = match self.map.terrain[i] & 15 {
                    0 => 1,
                    1 => 4,
                    2 if crate::yields::grassland_shield(x, y) => 5,
                    2 => 3,
                    HILLS => 2,
                    _ => continue,
                };
                let ground = self.map.terrain[i] & 15 | if self.map.special[i] { 0x40 } else { 0 };
                let special = crate::yields::special(self.map.resource_seed, ground, x, y) != 0;
                let worth = worth + i32::from(k < 8) + if special { 3 } else { 0 };
                if worth > best.0 {
                    best = (worth, Some(i));
                }
            }
            let Some(i) = best.1 else {
                break;
            };
            let work = match self.map.terrain[i] & 15 {
                HILLS => MINE,
                _ => IRRIGATION,
            };
            self.lay(i, civ, ROAD | work);
        }
        let home = self.map.stored_index(at.0, at.1);
        let land = home.map(|i| self.map.landmass[i]);
        for (_, _, i) in about(self, 45) {
            if self.map.terrain[i] & 15 != OCEAN_TERRAIN && Some(self.map.landmass[i]) == land {
                self.map.visible[i] |= 1 << civ;
            }
        }
    }

    /// `0x570f40` and `0x57027a`: the work is done, and its maker knows it.
    fn lay(&mut self, i: usize, civ: u8, work: u8) {
        self.map.improvements[i] |= work;
        self.map.road[i] = self.map.improvements[i] & ROAD != 0;
        let known = (self.map.known_improvements).get_mut(usize::from(civ).wrapping_sub(1));
        if let Some(cell) = known.and_then(|k| k.get_mut(i)) {
            *cell = self.map.improvements[i];
        }
    }

    /// `0x48ad9c..0x48b02f`: the place for a second city, five steps from the first in one of the eight directions.
    fn second_place(&self, at: (u16, u16), seen: &mut i32) -> Option<(u16, u16)> {
        let land = |p: (u16, u16)| {
            let i = self.map.stored_index(p.0, p.1)?;
            (self.map.terrain[i] & 15 != OCEAN_TERRAIN).then(|| self.map.landmass[i])
        };
        let home = self
            .map
            .stored_index(at.0, at.1)
            .map(|i| self.map.landmass[i]);
        let signed = |p: (u16, u16)| (i32::from(p.0), i32::from(p.1));
        let mut best = (-1, None);
        for (dx, dy) in NEIGHBOURS {
            let Some(there) = self.offset_tile(at.0, at.1, 5 * dx, 5 * dy) else {
                continue;
            };
            // **Engine policy:** not where a city stands. The original founds two cities on one square if their civs choose it.
            let taken = self.city_at(there.0, there.1).is_some();
            if taken || land(there).is_none() || land(there) != home {
                continue;
            }
            let last = (self.units.iter()).rfind(|u| u.id != 0 && self.city_at(u.x, u.y).is_none());
            if let Some(u) = last {
                *seen = self.step_distance(signed((u.x, u.y)), signed(there));
            }
            let Some(i) = self
                .map
                .stored_index(there.0, there.1)
                .filter(|_| *seen >= 5)
            else {
                continue;
            };
            let worth = match self.map.terrain[i] & 15 {
                2 => 4,
                1 => 2,
                _ => continue,
            } + i32::from(self.map.river[i]);
            if worth > best.0 {
                best = (worth, Some(there));
            }
        }
        best.1
    }

    /// `0x48b034..0x48b4b8`.
    fn second_city(
        &mut self,
        rules: &Rules,
        civ: u8,
        first: usize,
        at: (u16, u16),
        rng: &mut CrtRand,
    ) {
        let Some(city) = self.create_city(rules, civ, at.0, at.1) else {
            return;
        };
        self.cities[city].size = 3;
        let guards = if rng.rand() & 1 != 0 {
            [PHALANX, PHALANX]
        } else {
            [WARRIORS, ARCHERS]
        };
        for guard in guards {
            self.place_early(rules, civ, at, guard, true);
        }
        self.place_early(rules, civ, at, HORSEMEN, false);
        self.work_ground(city, 2);
        self.join_by_road(rules, civ, at, (self.cities[first].x, self.cities[first].y));
        self.refresh_city_totals(rules, city, false);
    }

    /// `0x48b308..0x48b4ae`: a road from the second city to the first.
    fn join_by_road(&mut self, rules: &Rules, civ: u8, from: (u16, u16), to: (u16, u16)) {
        let half = self.half_distance(
            (i32::from(from.0), i32::from(from.1)),
            (i32::from(to.0), i32::from(to.1)),
        );
        if half >= 23 {
            return;
        }
        let (mut at, mut cache) = (from, PathCache::default());
        for _ in 0..50 {
            let route = Route {
                type_id: WARRIORS,
                civ: None,
                from: at,
                to,
                budget: 99,
                by_steps: true,
                roads_only: false,
            };
            let step = self.route_search(rules, &mut cache, &route).direction;
            let Some(&(dx, dy)) = usize::try_from(step).ok().and_then(|d| NEIGHBOURS.get(d)) else {
                return;
            };
            let Some(next) = self.offset_tile(at.0, at.1, dx, dy) else {
                return;
            };
            at = next;
            if at == to {
                return;
            }
            let Some(i) = self.map.stored_index(at.0, at.1) else {
                return;
            };
            // `0x5705e9`: not on the land of a civ that is at peace with this one. Before the first turn nobody is.
            let claim = self.map.site_bits.get(i).map_or(0, |b| b & 7);
            let others = claim != 0
                && claim != civ
                && self.diplomacy[usize::from(civ)][usize::from(claim)] & 4 != 0;
            let bridged = !self.map.river[i] || self.civ_has_tech(civ, BRIDGES);
            if self.map.improvements[i] & ROAD == 0
                && self.city_at(at.0, at.1).is_none()
                && self.holder_at(i).is_none()
                && bridged
                && !others
            {
                self.lay(i, civ, ROAD);
            }
        }
    }

    /// `0x48b4bd..0x48baf6`: the land has no room for a second city.
    fn larger_city(&mut self, rules: &Rules, civ: u8, city: usize) {
        for advance in INSTEAD {
            self.learn_early(rules, civ, advance);
        }
        if !self.learn_early(rules, civ, MONARCHY) {
            self.learn_early(rules, civ, WHEEL);
        }
        self.cities[city].size = 7;
        self.build_early(city, COLOSSEUM);
        self.treasury[usize::from(civ)] += 25;
        self.work_ground(city, 2);
        let at = (self.cities[city].x, self.cities[city].y);
        for kind in [ARCHERS, LEGION, CHARIOT] {
            self.place_early(rules, civ, at, kind, false);
        }
    }
}

#[cfg(test)]
mod tests;
