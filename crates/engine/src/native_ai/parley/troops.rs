//! A person's troops near a civ's cities: the civ in its turn asks for their withdrawal, then demands it (`0x529fbd` with the
//! count `0x524d40`), and in a talk it asks for it too (`0x453b85`). Games that ask for [`TROOPS`].
//!
//! A unit that is counted for the first time is marked; the civ warns (`INTRUDER`). One that is counted again brings the
//! demand (`VIOLATOR`), and who refuses has a war. A mark wears off in a turn in which nobody counted the unit, one turn in
//! four (`0x47026d`). Without a treaty the civ only speaks of its city now and then, but troops near it always sour its mood.
//!
//! Native by the replays of `tools/troops_check.py`.
//!
//! **Engine policy:** troops on all maps are looked at; the original looks at the map the player has before them
//! (`0x6762f8`).

use super::*;
use crate::native_ai::relations::{COUNTED, MARKED};

/// The correction ([`WorldState::corrected`]) by which the civs of the original's AI speak of troops near their cities, and
/// by which a person sends a civ's lone envoy home ([`crate::expel`]).
pub(crate) const TROOPS: u64 = 1 << 41;

/// The squares about a city, the first twenty of `0x5d1620` and `0x5d1650`.
const AROUND: [(i32, i32); 20] = [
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
/// Irrigation, mine, road and rails (`0x570f15`).
const WORKS: u8 = 0x04 | 0x08 | 0x10 | 0x20;
const FORTRESS: u8 = 0x40;

/// What the count leaves in its globals.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) struct Near {
    /// `0x5dc3a8`: how often it went on to another city.
    pub cities: i32,
    /// `0x65a380`.
    pub units: i32,
    /// `0x65a388`: a unit counts one, and more on improved ground.
    pub weight: i32,
    /// `0x65a38c`: units that were marked already, and cities with more than three units about them.
    pub marked: i32,
    /// `0x65a384`: the last city.
    pub city: Option<usize>,
}

impl WorldState {
    /// Whether the civs of this game speak of troops.
    pub(crate) fn speaks_of_troops(&self) -> bool {
        self.corrections & TROOPS != 0 && self.talks_whole()
    }

    /// `0x524d40(civ, person)`: the person's land troops about the civ's cities, which are counted and marked.
    pub(crate) fn count_troops(&mut self, rules: &Rules, civ: u8, person: u8) -> Near {
        let mut near = Near::default();
        if self.towards(civ, person) & ALLIANCE != 0 {
            return near;
        }
        for slot in 0..self.cities.len() {
            let city = &self.cities[slot];
            if city.city_id == 0 || city.map_id != 0 || city.owner & 15 != u16::from(civ) {
                continue;
            }
            let at = (city.x, city.y);
            let mut here = 0;
            for (dx, dy) in AROUND {
                let Some((x, y)) = self.offset_tile(at.0, at.1, dx, dy) else {
                    continue;
                };
                let Some(tile) = self.map.stored_index(x, y) else {
                    continue;
                };
                if self.map.terrain[tile] == crate::movement::OCEAN_TERRAIN
                    || self.city_at(x, y).is_some()
                    || !crate::several_maps::same_map(y, at.1)
                {
                    continue;
                }
                let stack = self.tile_stack(x, y);
                if stack.first().is_none_or(|&u| self.units[u].owner != person) {
                    continue;
                }
                let ground = self.map.improvements[tile]
                    | u8::from(self.map.road[tile]) << 4
                    | u8::from(self.map.rail[tile]) << 5;
                let worth = 1
                    + (ground & WORKS).count_ones() as i32
                    + if ground & FORTRESS != 0 { 2 } else { 0 };
                for unit in stack {
                    let role = rules.unit_role(usize::from(self.units[unit].type_id));
                    let flags = self.memory_of(unit).flags;
                    if role.unwrap_or(0) >= 5 || flags & COUNTED != 0 {
                        continue;
                    }
                    near.cities += i32::from(near.city != Some(slot));
                    near.city = Some(slot);
                    near.marked += i32::from(flags & MARKED != 0);
                    self.memory_mut(unit).flags = flags | MARKED | COUNTED;
                    here += 1;
                    near.units += 1;
                    near.weight += worth;
                }
                // A native quirk: the first square with troops is all it looks at for this city (`0x52509a`).
                break;
            }
            near.marked += i32::from(here > 3);
        }
        near
    }

    /// `0x52a8b2`: nobody is counted any more.
    fn forget_the_count(&mut self) {
        let ai = self.native_ai.as_mut();
        for memory in ai.into_iter().flat_map(|ai| &mut ai.units) {
            memory.flags &= !COUNTED;
        }
    }

    /// `0x47026d..0x4702e5`: at the start of the owner's turn a mark wears off, in one turn of four, if nobody has counted
    /// the unit since.
    pub(crate) fn marks_wear_off(&mut self, owner: u8) {
        if !self.speaks_of_troops() {
            return;
        }
        for unit in 0..self.units.len() {
            if self.units[unit].id == 0 || self.units[unit].owner != owner {
                continue;
            }
            let flags = self.memory_of(unit).flags;
            if flags & (MARKED | COUNTED) == 0 {
                continue;
            }
            let due = (self.turn as usize ^ unit) & 3 == 0;
            let worn = if due && flags & COUNTED == 0 {
                MARKED
            } else {
                0
            };
            self.memory_mut(unit).flags = flags & !(COUNTED | worn);
        }
    }

    /// The civ's turn to speak to the person (`0x529e81`). `signed`: a treaty of the two is of the last turn (`0x65a360`).
    pub(in super::super) fn address(&mut self, rules: &Rules, civ: u8, person: u8, signed: bool) {
        // Other bots' civs age their treaties here too ([`super::super::mixed`]), but it is the original's that speak.
        if self.speaks_of_troops() && self.runs_native_production(civ) {
            let mut copy = self.clone();
            if copy.count_troops(rules, civ, person).cities != 0 {
                self.await_talk(person, civ, Cause::Address { signed });
                return;
            }
            self.forget_the_count();
        }
        self.drift_of_attitude(rules, civ, person, 0);
    }

    /// `0x529fbd(civ, person)`.
    pub(crate) fn hold_address(
        &mut self,
        rules: &Rules,
        person: u8,
        civ: u8,
        signed: bool,
        table: &mut Table,
    ) -> Result<(), Question> {
        let mut talk = Parley::between(self, rules, person, civ, table);
        let weight = talk.speak_of_troops(signed)?;
        self.drift_of_attitude(rules, civ, person, weight);
        Ok(())
    }

    /// The person's units that a demand of `civ` for their withdrawal means, each with the city it would go to.
    pub(crate) fn troops_to_withdraw(
        &self,
        rules: &Rules,
        civ: u8,
        person: u8,
    ) -> Vec<(usize, Option<usize>)> {
        let mut copy = self.clone();
        copy.count_troops(rules, civ, person);
        let own = |&unit: &usize| {
            let u = &copy.units[unit];
            u.id != 0 && u.owner == person && copy.memory_of(unit).flags & COUNTED != 0
        };
        let units = (0..copy.units.len()).filter(own);
        units
            .map(|unit| {
                let at = (copy.units[unit].x, copy.units[unit].y);
                (unit, copy.nearest_city_of(at, &[person]))
            })
            .collect()
    }

    /// `0x42fa90` and `0x5711c9`: the person learns where the city is.
    fn show_city(&mut self, city: usize, person: u8) {
        let c = &mut self.cities[city];
        if c.known_to >> person & 1 != 0 || c.owner & 15 == u16::from(person) {
            return;
        }
        c.known_to |= 1 << person;
        c.known_sizes[usize::from(person)] = c.size as u8;
        if let Some(tile) = self.map.stored_index(c.x, c.y) {
            self.map.visible[tile] |= 1 << person;
        }
    }
}

impl Parley<'_, '_, '_> {
    /// `0x529fce..0x52a90e`: what the civ's attitude begins to move with.
    fn speak_of_troops(&mut self, signed: bool) -> Talk<i32> {
        let (civ, person) = (self.civ, self.person);
        let near = self.w.count_troops(self.rules, civ, person);
        let word = self.word();
        let Some(city) = near.city.filter(|_| word & (WAR | ALLIANCE) == 0) else {
            self.w.forget_the_count();
            return Ok(0);
        };
        if word & PEACE == 0 {
            return if signed {
                Ok(0)
            } else {
                self.admire(near, city)
            };
        }
        let about = About {
            city: u16::try_from(city).ok(),
            units: near.units.clamp(0, 255) as u8,
            ..About::default()
        };
        if signed {
            self.say("TERMS");
            return Ok(0);
        }
        let since = self.turn() - i32::from(self.w.stamp(person, civ));
        if (1..3).contains(&since) {
            return Ok(0);
        }
        self.weigh(false);
        self.w.show_city(city, person);
        let more = near.cities > 1;
        if near.marked == 0 {
            self.say_about(if more { "INTRUDERS" } else { "INTRUDER" }, about);
            return Ok(near.weight - 1);
        }
        let key = if more { "VIOLATORS" } else { "VIOLATOR" };
        if self.ask_about(key, 0, about)? {
            self.withdraw(about);
        } else {
            self.stand_fast();
        }
        self.w.forget_the_count();
        Ok(0)
    }

    /// `0x52a396..0x52a59f`: all that are counted go to the person's nearest city. Who has none on the map stays.
    fn withdraw(&mut self, about: About) {
        let mut any = false;
        for unit in 0..self.w.units.len() {
            if self.w.units[unit].id == 0 || self.w.memory_of(unit).flags & COUNTED == 0 {
                continue;
            }
            self.w.memory_mut(unit).flags &= !COUNTED;
            let u = &self.w.units[unit];
            let (at, kind) = ((u.x, u.y), usize::from(u.type_id));
            if u.owner != self.person {
                continue;
            }
            let Some(home) = self.w.nearest_city_of(at, &[self.person]) else {
                continue;
            };
            any = true;
            let home = (self.w.cities[home].x, self.w.cities[home].y);
            self.w.place_at_head(&[unit], home);
            self.w.set_noticed(unit, 0);
            self.w.units[unit].orders = 0xff;
            self.w.units[unit].goto = None;
            if self.rules.unit_range(kind).unwrap_or(0) != 0 {
                self.w.units[unit].work = 0;
            }
        }
        if any {
            let one = about.units == 1;
            self.say_about(if one { "WITHDRAWN1" } else { "WITHDRAWN" }, about);
        } else {
            self.like_less(25);
        }
    }

    /// `0x52a5a4..0x52a69f`: the troops stay, and it is war. A Senate brings the government down for it, a Republic's in one
    /// case of two.
    fn stand_fast(&mut self) {
        let (civ, person) = (self.civ, self.person);
        let government = self.w.governments[usize::from(person)];
        let scandal = government == DEMOCRACY || self.rand() & 1 != 0 && government == REPUBLIC;
        if scandal && !self.w.no_senate_here() {
            self.say("SENATESCANDAL");
            // `0x52588e(person, 0)`.
            self.w.set_government(self.rules, person, 0);
        }
        self.like_less(50);
        self.w
            .treaty_break_with_cascade(self.rules, person, civ, -1);
        self.say("VIOLATE");
    }

    /// `0x52a6a9..0x52a8ad`: without a peace the civ admires the person's troops now and then; one that doubts
    /// them means to end what treaty there is.
    fn admire(&mut self, near: Near, city: usize) -> Talk<i32> {
        let mut friendly = self.rand() & 1 != 0;
        let betrayals = i32::from(self.w.ai_state.reputation[usize::from(self.person)]);
        let doubts = betrayals + near.marked + i32::from(self.word() & WRONGED != 0);
        if doubts > 2 && self.rand() % doubts > 1 {
            friendly = false;
            self.set(ENDING);
        }
        if (self.turn() + i32::from(self.civ)) & 3 == 0 && self.received()? {
            self.w.show_city(city, self.person);
            let about = About {
                city: u16::try_from(city).ok(),
                units: near.units.clamp(0, 255) as u8,
                ..About::default()
            };
            self.say_about(if friendly { "ADMIRECITY" } else { "NEARCITY" }, about);
        }
        self.w.forget_the_count();
        Ok(near.weight)
    }

    /// `0x453b85..0x453c17`: in a talk without a treaty the civ asks for it, too.
    pub(super) fn please_withdraw(&mut self) {
        let silent = !self.w.speaks_of_troops() || self.w.is_anothers(self.civ);
        if silent || self.word() & (PEACE | ALLIANCE) != 0 {
            return;
        }
        let near = self.w.count_troops(self.rules, self.civ, self.person);
        if let Some(city) = near.city {
            let about = About {
                city: u16::try_from(city).ok(),
                units: near.units.clamp(0, 255) as u8,
                ..About::default()
            };
            // A native quirk: it is the city's number that it compares.
            let key = if city > 1 {
                "PLEASECITIES"
            } else {
                "PLEASECITY"
            };
            self.say_about(key, about);
        }
    }
}
