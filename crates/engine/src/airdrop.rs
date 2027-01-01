//! Airlift and Paradrop (#564, fourth slice), from the unpatched `civ2.bak`
//! routines executed headlessly by `tools/airlift_paradrop_check.py`
//! (`docs/evidence/airlift-paradrop*`).
//!
//! # Paradrop (`P`, `0x549316`, then the click handler's `0x4a9014`)
//!
//! The command needs a paratrooper (`@UNITS` flag `0x100`) that has spent no
//! movement and has not dropped this turn (record flag `0x10`,
//! [`crate::Unit::paradropped`]), standing on a tile whose flag byte has
//! `& 0x82 == 2`: a city or an airbase, not a polluted one
//! (`PARADROPRULES1`, `PARADROPRULES2`). The target tile is then refused when
//! it is ocean, holds another civ's units, or lies farther than `@COSMIC`
//! row 19 (the "maximum paradrop range", byte `0x5f5ecb`) by the distance
//! `0x566c40` (wrapped Manhattan / 2). A city of a civ the dropper holds a
//! treaty with (any of word bits `0x0e`) asks the diplomatic-incident check
//! `0x53aede` for a human, and for an AI unit spends all its movement and
//! refuses. Otherwise the unit lands: its orders clear, it takes the head of
//! the target tile's stack, and flag `0x10` is set. One CRT draw is taken for
//! each neighbour of the target that lies on the map (the original picks the
//! animation's landing direction with them). An empty city of another civ is
//! then taken: an AI unit spends its movement, every unit's damage is
//! cleared, and the capture routine `0x53c765` (mode 0) runs.
//!
//! The incident check ([`crate::incident`], eighth slice) asks the human
//! first (`sure` on the order), then lets the senate overrule; a drop that
//! passes lands, and taking the empty city breaks the treaty
//! (MAKEAGGRESSION, in the capture). The AI never asks.
//!
//! # Airlift (`L`, `0x54a474`, then `0x4a8e2c`)
//!
//! A ship or an aircraft is refused. The unit must stand in a city with an
//! Airport that has not airlifted this turn (city flag `0x10000`,
//! [`CITY_AIRLIFTED`], cleared by the owner's city pass `0x4709d1`). The
//! destinations are the civ's other cities with an Airport on the same map;
//! a destination that has already airlifted this turn is refused after the
//! pick. Enemy fighters (`@UNITS` AI role 3, at war with the airlifter) whose
//! movement points reach either city make the original ask `ENEMYFIGHTERS`;
//! each counts one, a veteran two. Both cities are then flagged, the unit's
//! movement is spent, its orders clear and it moves to the head of the
//! destination's stack. For each interceptor counted one CRT draw `% 6` is
//! taken, and the first draw of 0 shoots the unit down (`0x56a8c2`, silently,
//! no UNITKILLED).
//!
//! # The AI's use (seventh slice, `tools/ai_paradrop_check.py`)
//!
//! No AI routine calls Airlift: only the human command `0x54a474` reaches
//! the airlift executor `0x4a8e2c`. The unit AI `0x50ee31` calls the paradrop
//! executor for a paratrooper standing in a city of its civ (the nearest own
//! city, `0x42fffc`, at distance 0) that has spent no movement and is not
//! under Go To orders (`0x0c`): [`WorldState::ai_paradrop_target`]. It takes
//! the first live city, in slot order, of another civ at war with the
//! unit's (diplomacy word `& 0x2000`), within the paradrop range and with no
//! units on its tile, then scores the ten landing tiles around it
//! ([`LANDING`], the city tile twice) and drops on the best: a tile off the
//! map, not landable for the type or beyond the range is skipped, a tile
//! held by a unit of the dropper's own civ gives the city up, any other
//! occupied tile is skipped, and a free tile scores 500 for the city tile's
//! second entry, 50 for a fortress without a city, three times the terrain's
//! defence and its distance. Only this block of the routine is verified; the
//! executor's own refusals are ignored by the AI.
//!
//! Engine policy (not the original's): the per-map landing table `0x66f8c6`
//! is read as "ocean is not landable" unless the unit type's `@UNITS_ADVANCED`
//! flag `0x10` is set, and a tile's occupant is the owner nibble of a tile
//! whose occupied bit is set, as `0x57054f` reads it.

use crate::player::OrderResult;
use crate::WorldState;
use tot_kit::Rules;

/// `@UNITS` flag `0x100`: the unit can paradrop.
pub const FLAG_PARATROOPER: u32 = 0x100;
/// Unit record flag `0x10`: dropped this turn.
pub const PARADROPPED: u16 = 0x10;
/// City record flag `0x10000`: airlifted this turn.
pub const CITY_AIRLIFTED: u32 = 0x10000;
/// Improvement number of the Airport (`0x43002e`).
pub const AIRPORT: usize = crate::upkeep::AIRPORT;
/// `@UNITS` AI role of Fighters, the interceptors Airlift fears.
const ROLE_FIGHTER: u8 = 3;
/// How a human's drop onto a city under treaty passes the incident check.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Treaty {
    /// Ask [`crate::incident`], the player having answered as given.
    Answer(bool),
    /// The check's verdict is given (the probe's stand-in): refused or not.
    #[cfg(test)]
    Verdict(bool),
}

/// Diplomacy word bits: war, and every treaty (cease-fire, peace, alliance).
const WAR: u32 = 0x2000;
const TREATY: u32 = 0x0E;
/// `@COSMIC` row 19: the maximum paradrop range.
pub(crate) const COSMIC_PARADROP_RANGE: usize = 19;
/// `@UNITS_ADVANCED` flag `0x10` (type byte `+0x24`): lands anywhere (`0x57073a`).
const ADVANCED_LANDS_ANYWHERE: u8 = 0x10;
/// The AI's landing offsets around a target city (`0x5d1600`/`0x5d1610`),
/// scanned from the last entry to the first; entries 8 and 9 are the city tile.
pub const LANDING: [(i32, i32); 10] = [
    (1, -1),
    (2, 0),
    (1, 1),
    (0, 2),
    (-1, 1),
    (-2, 0),
    (-1, -1),
    (0, -2),
    (0, 0),
    (0, 0),
];
const OCEAN: u8 = 10;
/// Tile flag byte bits: units on the tile, a city, pollution.
const OCCUPIED: u8 = 0x01;
const CITY: u8 = 0x02;
const POLLUTION: u8 = 0x80;

/// How an airlift ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Airlifted {
    Arrived,
    /// An interceptor shot the unit down in the destination city.
    ShotDown,
}

impl WorldState {
    /// `0x566c40`: the wrapped Manhattan distance halved.
    pub fn air_distance(&self, a: (u16, u16), b: (u16, u16)) -> i32 {
        let w2 = 2 * self.map.stored_w as i32;
        let mut dx = (i32::from(a.0) - i32::from(b.0)).abs();
        if self.wraps() && w2 / 2 < dx {
            dx = w2 - dx;
        }
        (dx + (i32::from(a.1) - i32::from(b.1)).abs()) >> 1
    }

    fn at_war(&self, a: u8, b: u8) -> bool {
        self.diplomacy[usize::from(a & 7)][usize::from(b & 7)] & WAR != 0
    }

    pub(crate) fn is_human(&self, civ: u8) -> bool {
        self.human_mask & (1 << (civ & 7)) != 0
    }

    /// Whether the unit has spent no movement (record byte `+0x0a` is 0).
    pub(crate) fn unmoved(&self, rules: &Rules, unit: usize) -> bool {
        let u = &self.units[unit];
        u.moves_left >= self.movement_allowance(rules, usize::from(u.type_id), u.owner, u.damage)
    }

    /// `0x57054f`: the owner nibble of a tile that holds units, else none.
    pub(crate) fn tile_occupant(&self, x: u16, y: u16) -> Option<u8> {
        let i = self.map.stored_index(x, y)?;
        (self.map.improvements[i] & OCCUPIED != 0).then(|| self.map.owner[i] & 0x0F)
    }

    /// Where the original AI's paratrooper branch (`0x50ee31`, block
    /// `0x5115e7`) drops `unit`, if it drops at all.
    pub fn ai_paradrop_target(&self, rules: &Rules, unit: usize) -> Option<(u16, u16)> {
        let u = self.units.get(unit).filter(|u| u.id != 0)?;
        if rules.unit_flags(usize::from(u.type_id)).unwrap_or(0) & FLAG_PARATROOPER == 0 {
            return None;
        }
        let civ = u.owner;
        let from = (u.x, u.y);
        let home = self.cities.iter().any(|c| {
            c.city_id != 0 && c.map_id == 0 && (c.x, c.y) == from && (c.owner & 0x0F) as u8 == civ
        });
        if !home || !self.unmoved(rules, unit) || u.orders == crate::goto::GOTO {
            return None;
        }
        let range = self.paradrop_range(rules);
        for city in &self.cities {
            let owner = (city.owner & 0x0F) as u8;
            if city.city_id == 0 || city.map_id != 0 || owner == civ || !self.at_war(civ, owner) {
                continue;
            }
            let at = (city.x, city.y);
            if self.air_distance(from, at) > range || self.tile_occupant(at.0, at.1).is_some() {
                continue;
            }
            if let Some(to) = self.ai_landing(rules, unit, at, range) {
                return Some(to);
            }
        }
        None
    }

    /// The best landing tile around the city at `city`, or none when a tile
    /// of the dropper's own civ gives it up or nothing is landable.
    fn ai_landing(
        &self,
        rules: &Rules,
        unit: usize,
        city: (u16, u16),
        range: i32,
    ) -> Option<(u16, u16)> {
        let u = &self.units[unit];
        let anywhere =
            rules.unit_advanced_flags(usize::from(u.type_id)) & ADVANCED_LANDS_ANYWHERE != 0;
        let (mut best, mut pick) = (0, None);
        for (index, &(dx, dy)) in LANDING.iter().enumerate().rev() {
            let Some(to) = self.offset_tile(city.0, city.1, dx, dy) else {
                continue;
            };
            let i = self.map.stored_index(to.0, to.1)?;
            let terrain = self.map.terrain[i] & 0x0F;
            if !(anywhere || terrain != OCEAN) || self.air_distance((u.x, u.y), to) > range {
                continue;
            }
            match self.tile_occupant(to.0, to.1) {
                Some(o) if o == u.owner => return None,
                Some(_) => continue,
                None => {}
            }
            let mut score = if index == 8 { 500 } else { 0 };
            if self.map.improvements[i] & 0x42 == 0x40 {
                score += 50;
            }
            score += 3 * rules.terrain_defense(self.map.ground(i)).unwrap_or(0) as i32
                + self.air_distance((u.x, u.y), to);
            if score > best {
                (best, pick) = (score, Some(to));
            }
        }
        pick
    }

    /// The tile's owner nibble `0x570169`; a city's tile belongs to the
    /// city's owner.
    pub(crate) fn tile_owner(&self, x: u16, y: u16) -> Option<u8> {
        if let Some(c) = self.city_at(x, y) {
            return Some((self.cities[c].owner & 0x0F) as u8);
        }
        let i = self.map.stored_index(x, y)?;
        let owner = self.map.owner[i] & 0x0F;
        (owner != 0x0F).then_some(owner)
    }

    /// Mark a tile occupied after a unit arrived, claiming it, and free the
    /// tile the unit left when nobody is left there (`0x569547`, `0x569856`).
    pub(crate) fn settle_tiles(&mut self, from: (u16, u16), to: (u16, u16), civ: u8) {
        if !self.units.iter().any(|u| u.id != 0 && (u.x, u.y) == from) {
            if let Some(i) = self.map.stored_index(from.0, from.1) {
                self.map.improvements[i] &= !OCCUPIED;
            }
        }
        if let Some(i) = self.map.stored_index(to.0, to.1) {
            self.map.improvements[i] |= OCCUPIED;
            self.map.owner[i] = civ & 0x0F;
        }
    }

    /// Why `unit` cannot start a paradrop now, the command's own checks
    /// (`0x549316`): a paratrooper that has spent no movement and has not
    /// dropped this turn, on a city or airbase.
    pub fn paradrop_ready(&self, rules: &Rules, unit: usize) -> Result<(), &'static str> {
        let u = self
            .units
            .get(unit)
            .filter(|u| u.id != 0)
            .ok_or("no such unit")?;
        if rules.unit_flags(usize::from(u.type_id)).unwrap_or(0) & FLAG_PARATROOPER == 0 {
            return Err("not a paratrooper");
        }
        if !self.unmoved(rules, unit) || u.paradropped {
            return Err("a paratrooper must be unmoved to drop"); // PARADROPRULES1
        }
        let flags = self
            .map
            .stored_index(u.x, u.y)
            .map_or(0, |i| self.map.improvements[i]);
        if flags & (CITY | POLLUTION) != CITY {
            return Err("paratroopers drop from a city or airbase"); // PARADROPRULES2
        }
        Ok(())
    }

    /// The Rules' maximum paradrop range (`@COSMIC` row 19).
    pub fn paradrop_range(&self, rules: &Rules) -> i32 {
        i32::from(rules.cosmic_row(COSMIC_PARADROP_RANGE).unwrap_or(0) as u8)
    }

    /// The paradrop executor `0x4a9014`, and the CITYTAKEN event of a city it takes. The command asks
    /// [`Self::paradrop_ready`] first; the unit AI and the reinforcement (`0x540f35`) have asked their own
    /// questions, and a unit that stands fortified may drop for them with movement spent. A refusal leaves
    /// the world unchanged, except an AI unit refused by a treaty, which spends its movement.
    pub(crate) fn paradrop_called(
        &mut self,
        rules: &Rules,
        mut events: Option<&mut crate::events::EventEngine>,
        civ: u8,
        unit: usize,
        to: (u16, u16),
        sure: bool,
    ) -> OrderResult {
        let name = self
            .city_at(to.0, to.1)
            .map(|c| self.cities[c].name.clone());
        let city = match self.paradrop_executor(rules, unit, to, Treaty::Answer(sure)) {
            Ok(city) => city,
            Err(why) => return OrderResult::Rejected(why),
        };
        let captured =
            city.map(|city| self.paradrop_capture(rules, events.as_deref_mut(), unit, city));
        self.reveal(rules, civ);
        let Some(out) = captured else {
            return OrderResult::Paradropped;
        };
        if let Some(events) = events.filter(|_| !out.razed) {
            let ctx = crate::events::Ctx {
                city: name,
                attacker: Some(self.civ_name(out.new_owner).to_owned()),
                defender: Some(self.civ_name(out.old_owner).to_owned()),
                turn: Some(self.turn as i32),
                ..Default::default()
            };
            self.fire_event(rules, events, "CITYTAKEN", &ctx);
        }
        OrderResult::Occupied {
            city: out.city,
            razed: out.razed,
        }
    }

    #[cfg(test)]
    fn paradrop_landing(
        &mut self,
        rules: &Rules,
        unit: usize,
        to: (u16, u16),
        treaty: Treaty,
    ) -> Result<Option<usize>, &'static str> {
        self.paradrop_ready(rules, unit)?;
        self.paradrop_executor(rules, unit, to, treaty)
    }

    /// What the incident check asks before `unit` drops on `to`: the target
    /// is a city of another civ the dropper holds a treaty with, and the
    /// dropper is a human's (`0x4a91b4..0x4a9207`).
    pub fn paradrop_incident(
        &self,
        rules: &Rules,
        unit: usize,
        to: (u16, u16),
    ) -> Option<crate::incident::Gate> {
        let civ = self.units.get(unit)?.owner;
        self.city_at(to.0, to.1)?;
        let owner = self.tile_owner(to.0, to.1).filter(|&o| o != civ)?;
        if self.diplomacy[usize::from(civ & 7)][usize::from(owner & 7)] & TREATY == 0
            || !self.is_human(civ)
        {
            return None;
        }
        Some(self.incident_gate(rules, civ, owner))
    }

    /// Everything of [`Self::paradrop`] short of the capture routine
    /// `0x53c765`; the empty foreign city the unit landed in, if any.
    pub(crate) fn paradrop_executor(
        &mut self,
        rules: &Rules,
        unit: usize,
        to: (u16, u16),
        treaty: Treaty,
    ) -> Result<Option<usize>, &'static str> {
        let (civ, from) = (
            self.units[unit].owner,
            (self.units[unit].x, self.units[unit].y),
        );
        let tile = self
            .map
            .stored_index(to.0, to.1)
            .ok_or("target is off the map")?;
        if self.map.terrain[tile] & 0x0F == OCEAN {
            return Err("paratroopers cannot land on the ocean"); // PARADROPTARGET
        }
        if self
            .units
            .iter()
            .any(|u| u.id != 0 && (u.x, u.y) == to && u.owner != civ)
        {
            return Err("another civ's units hold the target"); // PARADROPTARGET2
        }
        if self.air_distance(from, to) > self.paradrop_range(rules) {
            return Err("beyond the paradrop range"); // PARADROPTARGET1
        }
        let owner = self.tile_owner(to.0, to.1);
        let city = self.city_at(to.0, to.1);
        if city.is_some() {
            if let Some(o) = owner.filter(|&o| o != civ) {
                if self.diplomacy[usize::from(civ & 7)][usize::from(o & 7)] & TREATY != 0 {
                    if !self.is_human(civ) {
                        // `0x56cddc`: the unit's movement is spent.
                        self.units[unit].moves_left = 0;
                        return Err("a treaty forbids dropping on that city");
                    }
                    // A human unit asks the incident check `0x53aede`.
                    let refused = match treaty {
                        #[cfg(test)]
                        Treaty::Verdict(refused) => refused,
                        Treaty::Answer(sure) => {
                            let check = self.incident_check(rules, civ, o, sure);
                            if check.refused {
                                return Err(match check.dialogs.last().copied() {
                                    Some("ANNOYALLIED") => "an ally's city cannot be dropped on",
                                    Some("OVERRULE") => "the senate overrules the drop",
                                    _ => "a treaty forbids dropping on that city",
                                });
                            }
                            false
                        }
                    };
                    if refused {
                        return Err("a treaty forbids dropping on that city");
                    }
                }
            }
        }
        // One draw per neighbour on the map (the animation's landing pick).
        for (dx, dy) in crate::movement::NEIGHBOURS {
            if self.offset_tile(to.0, to.1, dx, dy).is_some() {
                self.combat_rng.rand();
            }
        }
        let u = &mut self.units[unit];
        (u.orders, u.carrier, u.goto) = (crate::unit_orders::NONE, None, None);
        self.place_at_head(&[unit], to);
        self.settle_tiles(from, to, civ);
        self.set_noticed(unit, 0);
        self.units[unit].paradropped = true;
        let taken = city.filter(|_| owner != Some(civ));
        if taken.is_some() {
            if !self.is_human(civ) {
                self.units[unit].moves_left = 0;
            }
            self.units[unit].damage = 0;
        }
        Ok(taken)
    }

    /// Why `unit` cannot be airlifted, and else where from: the command's
    /// checks (`0x54a474`) down to the source city.
    fn airlift_source(&self, rules: &Rules, unit: usize) -> Result<usize, &'static str> {
        let u = self
            .units
            .get(unit)
            .filter(|u| u.id != 0)
            .ok_or("no such unit")?;
        match rules.unit_domain(usize::from(u.type_id)) {
            Some(2) => return Err("ships cannot be airlifted"),
            Some(crate::air::DOMAIN_AIR) => return Err("aircraft cannot be airlifted"),
            _ => {}
        }
        let city = self.city_at(u.x, u.y).ok_or("not in a city")?;
        if !self.cities[city].has_building(AIRPORT) {
            return Err("the city has no airport");
        }
        if self.cities[city].flags & CITY_AIRLIFTED != 0 {
            return Err("the city has already airlifted this turn");
        }
        Ok(city)
    }

    /// The cities the Airlift list box offers `unit`: the civ's other
    /// cities with an Airport, in city slot order (`0x54a474`).
    pub fn airlift_destinations(
        &self,
        rules: &Rules,
        unit: usize,
    ) -> Result<Vec<usize>, &'static str> {
        let source = self.airlift_source(rules, unit)?;
        let civ = u16::from(self.units[unit].owner);
        let list: Vec<usize> = (0..self.cities.len())
            .filter(|&i| {
                let c = &self.cities[i];
                c.city_id != 0
                    && c.map_id == 0
                    && c.owner & 0xFF == civ
                    && i != source
                    // `0x54a700`: on the same map.
                    && crate::several_maps::same_map(c.y, self.cities[source].y)
                    && c.has_building(AIRPORT)
            })
            .collect();
        if list.is_empty() {
            return Err("no other city has an airport");
        }
        Ok(list)
    }

    /// How many interceptors an airlift of `unit` to city `to` meets
    /// (`0x54a8b1`..`0x54aa9c`): enemy Fighters at war with the civ whose
    /// movement points (allowance over the road multiplier) reach the source
    /// or the destination city; a veteran counts twice.
    pub fn airlift_interceptors(&self, rules: &Rules, unit: usize, to: usize) -> u32 {
        let Ok(source) = self.airlift_source(rules, unit) else {
            return 0;
        };
        let civ = self.units[unit].owner;
        let road = rules.cosmic_row(0).unwrap_or(3).max(1);
        let (a, b) = (&self.cities[source], &self.cities[to]);
        let mut count = 0;
        for u in self.units.iter().filter(|u| u.id != 0 && u.owner != civ) {
            if rules.unit_role(usize::from(u.type_id)) != Some(ROLE_FIGHTER)
                || !self.at_war(civ, u.owner)
            {
                continue;
            }
            let points = (self.movement_allowance(rules, usize::from(u.type_id), u.owner, u.damage)
                / road) as i32;
            let at = (u.x, u.y);
            if self.air_distance((a.x, a.y), at) <= points
                || self.air_distance((b.x, b.y), at) <= points
            {
                count += 1 + u32::from(u.veteran);
            }
        }
        count
    }

    /// Airlift `unit` to city `to` (`0x54a474` after the pick, `0x4a8e2c`).
    /// With interceptors about the player must accept the risk (`risk`),
    /// else the airlift is refused untouched.
    pub fn airlift(
        &mut self,
        rules: &Rules,
        unit: usize,
        to: usize,
        risk: bool,
    ) -> Result<Airlifted, &'static str> {
        let source = self.airlift_source(rules, unit)?;
        if !self.airlift_destinations(rules, unit)?.contains(&to) {
            return Err("not a city the unit can be airlifted to");
        }
        if self.cities[to].flags & CITY_AIRLIFTED != 0 {
            return Err("the destination has already airlifted this turn");
        }
        let interceptors = self.airlift_interceptors(rules, unit, to);
        if interceptors > 0 && !risk {
            return Err("enemy fighters may intercept the airlift");
        }
        self.transfer_airlift(unit, source, to);
        for _ in 0..interceptors {
            if self.combat_rng.rand().is_multiple_of(6) {
                self.remove_land_unit(unit);
                return Ok(Airlifted::ShotDown);
            }
        }
        Ok(Airlifted::Arrived)
    }

    /// Apply a planned airlift. Eligibility and interception are decided by
    /// the caller, which has different rules for player orders and production.
    pub(crate) fn transfer_airlift(&mut self, unit: usize, source: usize, to: usize) {
        let civ = self.units[unit].owner;
        let from = (self.units[unit].x, self.units[unit].y);
        let dest = (self.cities[to].x, self.cities[to].y);
        self.cities[source].flags |= CITY_AIRLIFTED;
        self.cities[to].flags |= CITY_AIRLIFTED;
        let u = &mut self.units[unit];
        (u.moves_left, u.orders, u.carrier, u.goto) = (0, crate::unit_orders::NONE, None, None);
        self.place_at_head(&[unit], dest);
        self.settle_tiles(from, dest, civ);
    }

    /// The owner's city pass (`0x4709d1`) clears the airlift mark of each of
    /// the civ's cities.
    pub(crate) fn clear_airlift_marks(&mut self, civ: u8) {
        let marks = self.day_marks();
        for c in self
            .cities
            .iter_mut()
            .filter(|c| c.city_id != 0 && c.owner & 15 == u16::from(civ))
        {
            c.flags &= !marks;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::combat::CrtRand;

    /// A probe unit type: (id, domain, moves, range, attack, defense, hit
    /// points, firepower, hold, flags), as in `tools/air_units_check.py`.
    type ProbeType = (u8, u8, u32, u32, u32, u32, u32, u32, u32, u32);
    const TYPES: [ProbeType; 13] = [
        (20, 0, 1, 0, 1, 1, 1, 1, 0, 0),
        (21, 0, 1, 0, 4, 2, 1, 1, 0, 0),
        (22, 0, 2, 0, 2, 3, 2, 1, 0, 0),
        (23, 0, 1, 0, 6, 4, 2, 1, 0, 0x100),
        (30, 2, 4, 0, 4, 2, 2, 1, 3, 0),
        (31, 2, 5, 0, 1, 9, 4, 2, 0, 0x81),
        (32, 2, 3, 0, 10, 2, 3, 2, 0, 0x09),
        (40, 1, 10, 1, 4, 3, 2, 2, 0, 0x11),
        (41, 1, 8, 2, 12, 1, 2, 2, 0, 0x01),
        (42, 1, 6, 0, 10, 3, 2, 2, 0, 0x4001),
        (43, 1, 14, 1, 8, 4, 2, 2, 0, 0x11),
        (44, 1, 12, 1, 18, 0, 1, 3, 0, 0x1000),
        (45, 1, 8, 4, 8, 8, 2, 2, 0, 0),
    ];
    /// The probe's fighters (AI role 3).
    const FIGHTERS: [u8; 2] = [40, 43];
    const MOVE_COST: [u32; 11] = [1, 1, 1, 2, 2, 3, 1, 2, 2, 2, 1];

    /// The probe's rules, with the paradrop range as `@COSMIC` row 19.
    fn rules(range: u32) -> Rules {
        rules_with(range, [1; 11], 0)
    }

    /// The same with the terrain defence bytes and the paratrooper type's
    /// `@UNITS_ADVANCED` flags (type byte `+0x24`).
    fn rules_with(range: u32, defense: [u32; 11], para_flags: u8) -> Rules {
        let mut text = String::from("@COSMIC\n3 ; Road movement multiplier\n2 ; Trireme\n");
        for row in 2..19 {
            text += &format!("0 ; row {row}\n");
        }
        text += &format!("{range} ; Max paradrop range\n\n@UNITS\n");
        for id in 0..50u8 {
            let t = TYPES
                .iter()
                .find(|t| t.0 == id)
                .copied()
                .unwrap_or((id, 0, 1, 0, 1, 1, 1, 1, 0, 0));
            let flags: String = (0..15)
                .rev()
                .map(|b| if t.9 & (1 << b) != 0 { '1' } else { '0' })
                .collect();
            let role = if FIGHTERS.contains(&id) { 3 } else { 1 };
            text += &format!(
                "Unit{id},nil,{},{},{},{}a,{}d,{}h,{}f,1,{},{role},nil,{flags}\n",
                t.1, t.2, t.3, t.4, t.5, t.6, t.7, t.8
            );
        }
        text += "\n@TERRAIN\n";
        for (cost, def) in MOVE_COST.iter().zip(defense) {
            text += &format!("T,{cost},{def},0,0,0,no,0,0,0,no,0,0,0,no,no\n");
        }
        if para_flags != 0 {
            text += "\n@UNITS_ADVANCED\n";
            for id in 0..50u8 {
                let flags = if id == 23 { para_flags } else { 0 };
                text += &format!("11111111,nil,nil,nil,nil,0,{flags:08b}\n");
            }
        }
        tot_kit::parse_rules(&text)
    }

    fn list(field: &str) -> Vec<&str> {
        if field == "-" {
            Vec::new()
        } else {
            field.split('+').collect()
        }
    }

    fn numbers(field: &str) -> Vec<i64> {
        field
            .split(',')
            .map(|v| match v.strip_prefix("0x") {
                Some(hex) => i64::from_str_radix(hex, 16).unwrap(),
                None => v.parse().unwrap(),
            })
            .collect()
    }

    fn tile_list(field: &str) -> Vec<usize> {
        list(field).iter().map(|v| v.parse().unwrap()).collect()
    }

    fn index(x: u16, y: u16) -> usize {
        usize::from(y) * 10 + usize::from(x) / 2
    }

    /// One native context: the engine world, its mover and target.
    struct Probe {
        w: crate::WorldState,
        mover: usize,
        target: (u16, u16),
        watched: Vec<(u16, u16)>,
    }

    fn probe_world(base: &crate::WorldState, rules: &Rules, f: &[&str]) -> Probe {
        let params = numbers(f[6]);
        let (difficulty, humans, range_flags) = (params[0] as u8, params[1] as u8, params[5]);
        let (flag10, owner_tile) = (params[6] != 0, params[7]);
        let units: Vec<Vec<i64>> = list(f[9]).iter().map(|r| numbers(r)).collect();
        let (mx, my) = (units[0][3] as i32, units[0][4] as i32);
        let at = |v: &str| {
            let p = numbers(v);
            (p[0] as u16, p[1] as u16)
        };
        let target = at(f[4]);
        let n = 200;
        let mut terrain = vec![10u8; n];
        let window = (my - 4..=my + 4)
            .flat_map(|y| (mx - 4..=mx + 4).map(move |x| (x, y)))
            .filter(|(x, y)| (x + y) % 2 == 0);
        for ((x, y), c) in window.zip(f[2].chars()) {
            terrain[index(x as u16, y as u16)] = if c == 'o' { 10 } else { c as u8 - b'0' };
        }
        let cities: Vec<Vec<i64>> = list(f[10]).iter().map(|r| numbers(r)).collect();
        let mut improvements = vec![0u8; n];
        let mut owner = vec![15u8; n];
        improvements[index(mx as u16, my as u16)] |= range_flags as u8;
        for c in &cities {
            let i = index(c[0] as u16, c[1] as u16);
            improvements[i] |= CITY;
            owner[i] = c[2] as u8;
        }
        if owner_tile >= 0 {
            owner[index(target.0, target.1)] = owner_tile as u8;
        }
        // The probe places each unit after the tiles: its tile is occupied and
        // claimed by its owner (the stacks keep their order below).
        for u in &units {
            let i = index(u[3] as u16, u[4] as u16);
            improvements[i] |= OCCUPIED;
            owner[i] = u[2] as u8;
        }
        let mut w = base.clone();
        w.map = crate::MapState {
            stored_w: 10,
            stored_h: 20,
            terrain,
            landmass: vec![1; n],
            landmass_values: vec![100; 2 * n],
            landmass_sizes: Vec::new(),
            fertile_land: Vec::new(),
            site_bits: vec![0; n],
            fertility: vec![0; n],
            special: vec![false; n],
            river: vec![false; n],
            road: vec![false; n],
            rail: vec![false; n],
            improvements,
            visible: vec![0; n],
            known_improvements: std::array::from_fn(|_| vec![0; n]),
            owner,
            resource_seed: 0,
            huts_enabled: false,
            other_seeds: Vec::new(),
        };
        (w.difficulty, w.human_mask, w.game_flags) = (difficulty, humans, 0x10);
        w.techs = [[0; 32]; 8];
        w.diplomacy = [[0; 8]; 8];
        for t in list(f[8]) {
            let (pair, word) = t.split_once(':').unwrap();
            let (a, b) = pair.split_once('>').unwrap();
            w.diplomacy[a.parse::<usize>().unwrap()][b.parse::<usize>().unwrap()] =
                u32::from_str_radix(word.trim_start_matches("0x"), 16).unwrap();
        }
        let template = w.cities[0].clone();
        w.cities.clear();
        w.wonders.iter_mut().for_each(|c| *c = -1);
        // City slot 0 is a dead record, as in the probe: city i is slot i + 1.
        let mut dead = template.clone();
        dead.city_id = 0;
        w.cities.push(dead);
        for (i, c) in cities.iter().enumerate() {
            let mut city = template.clone();
            (city.x, city.y, city.owner, city.map_id, city.city_id) =
                (c[0] as u16, c[1] as u16, c[2] as u16, 0, 901 + i as u32);
            city.size = 3;
            city.buildings = [0; 5];
            if c[3] != 0 {
                city.buildings[AIRPORT / 8] |= 1 << (AIRPORT % 8);
            }
            city.flags = if c[4] != 0 { CITY_AIRLIFTED } else { 0 };
            w.cities.push(city);
        }
        let mut unit = w.units[0].clone();
        unit.id = 0;
        w.units = vec![unit; 16].into();
        w.combat_rng = CrtRand::new(f[5].parse().unwrap());
        for r in &units {
            let u = &mut w.units[r[0] as usize];
            (u.type_id, u.owner, u.id) = (r[1] as u8, r[2] as u8, 100 + r[0] as u32);
            (u.x, u.y, u.orders) = (r[3] as u16, r[4] as u16, r[5] as u8);
            (u.goto, u.damage, u.work) = (None, r[7] as u8, r[8] as u8);
            (u.veteran, u.carrier, u.home) = (r[9] == 1, None, crate::NO_HOME);
            (u.moved, u.paradropped) = (false, false);
        }
        let mover = r_slot(&units);
        if flag10 {
            w.units[mover].paradropped = true;
        }
        for r in &units {
            let i = r[0] as usize;
            let (t, o, d) = (
                usize::from(w.units[i].type_id),
                w.units[i].owner,
                w.units[i].damage,
            );
            w.units[i].moves_left = w
                .movement_allowance(rules, t, o, d)
                .saturating_sub(r[6] as u32);
        }
        let watched: Vec<(u16, u16)> = list(f[17]).iter().map(|t| at(t)).collect();
        for (tile, stack) in watched.iter().zip(f[11].split(';')) {
            let _ = tile;
            for (pos, s) in tile_list(stack).into_iter().enumerate() {
                w.units[s].stack_pos = pos as u16;
            }
        }
        Probe {
            w,
            mover,
            target,
            watched,
        }
    }

    fn r_slot(units: &[Vec<i64>]) -> usize {
        units[0][0] as usize
    }

    /// The native end state: every unit's life, tile, orders, movement,
    /// damage, work counter and flags word; both airlift marks; every
    /// watched stack and tile.
    fn check_after(p: &Probe, rules: &Rules, f: &[&str], line: &str) {
        let w = &p.w;
        for r in list(f[15]).iter().map(|r| numbers(r)) {
            let (s, u) = (r[0] as usize, &w.units[r[0] as usize]);
            assert_eq!(i64::from(u.id != 0), r[1], "{s} alive: {line}");
            if r[1] == 0 {
                continue;
            }
            let left = w
                .movement_allowance(rules, usize::from(u.type_id), u.owner, u.damage)
                .saturating_sub(r[5] as u32);
            assert_eq!(
                (i64::from(u.x), i64::from(u.y), i64::from(u.orders)),
                (r[2], r[3], r[4]),
                "{s} at/orders: {line}"
            );
            assert_eq!(u.moves_left, left, "{s} movement: {line}");
            assert_eq!(i64::from(u.damage), r[6], "{s} damage: {line}");
            assert_eq!(i64::from(u.work as i8), r[7], "{s} counter: {line}");
            let flags = (u16::from(u.veteran) * 0x2000)
                | (u16::from(u.moved) * crate::upkeep::MOVED)
                | (u16::from(u.paradropped) * PARADROPPED);
            assert_eq!(i64::from(flags), r[8], "{s} flags: {line}");
        }
        for r in list(f[16]).iter().map(|r| numbers(r)) {
            let c = &w.cities[r[0] as usize + 1];
            assert_eq!(
                i64::from(c.flags & CITY_AIRLIFTED != 0),
                i64::from(r[2] & i64::from(CITY_AIRLIFTED) != 0),
                "city {} mark: {line}",
                r[0]
            );
            assert_eq!(i64::from(c.owner), r[1], "city {} owner: {line}", r[0]);
        }
        for ((tile, stack), state) in p.watched.iter().zip(f[19].split(';')).zip(list(f[18])) {
            assert_eq!(
                w.tile_stack(tile.0, tile.1),
                tile_list(stack),
                "{tile:?} stack: {line}"
            );
            let state: Vec<i64> = state
                .split(':')
                .map(|v| match v.strip_prefix("0x") {
                    Some(hex) => i64::from_str_radix(hex, 16).unwrap(),
                    None => v.parse().unwrap(),
                })
                .collect();
            let i = index(tile.0, tile.1);
            assert_eq!(
                i64::from(w.map.improvements[i]),
                state[0],
                "{tile:?} flags: {line}"
            );
            assert_eq!(
                i64::from(w.map.owner[i] & 0x0F),
                state[1],
                "{tile:?} owner: {line}"
            );
        }
    }

    fn popups<'a>(f: &[&'a str]) -> Vec<&'a str> {
        list(f[12])
    }

    #[test]
    fn native_airlift_paradrop_vectors() {
        let base = crate::boot(&crate::tests_support::synthetic_save(), 1);
        let mut seen = std::collections::BTreeMap::<&str, usize>::new();
        for line in include_str!("../../../docs/evidence/airlift-paradrop-vectors.txt")
            .lines()
            .filter(|l| !l.starts_with('#') && !l.is_empty())
        {
            let f: Vec<&str> = line.split_whitespace().collect();
            let rules = rules(numbers(f[6])[3] as u32);
            let mut p = probe_world(&base, &rules, &f);
            let pops = popups(&f);
            let has = |key: &str| pops.iter().any(|p| p.starts_with(key));
            let [verdict, answer, _index] = numbers(f[7])[..] else {
                panic!("{line}")
            };
            // The list box returns the city; -1 is a cancel.
            let pick = pops
                .iter()
                .find_map(|p| p.strip_prefix("PICK:"))
                .map_or(-1, |v| v.parse::<i64>().unwrap());
            let mover = p.mover;
            let draws = f[13];
            match f[0] {
                "drop-cmd" => {
                    let got = p.w.paradrop_ready(&rules, mover);
                    let want = if has("PARADROPRULES1") {
                        Err("a paratrooper must be unmoved to drop")
                    } else if has("PARADROPRULES2") {
                        Err("paratroopers drop from a city or airbase")
                    } else {
                        assert!(has("MODE"), "{line}");
                        Ok(())
                    };
                    assert_eq!(got, want, "{line}");
                    *seen.entry("drop-cmd").or_default() += 1;
                }
                "drop" => {
                    let to = p.target;
                    // The probe stubs the incident check with the case's verdict
                    // (1 refuses), which the engine is given the same way:
                    // [`crate::incident`] is replayed by its own vectors.
                    let refused = verdict == 1;
                    let landed =
                        p.w.paradrop_landing(&rules, mover, to, Treaty::Verdict(refused));
                    let capture = pops.iter().find_map(|p| p.strip_prefix("CAPTURE:"));
                    let incident = pops.iter().find(|p| p.starts_with("INCIDENT"));
                    if incident.is_some() {
                        *seen
                            .entry(if refused {
                                "drop-incident-refused"
                            } else {
                                "drop-incident-passed"
                            })
                            .or_default() += 1;
                    }
                    // A refusal takes no draw; a landing takes one per
                    // neighbour of the target on the map.
                    assert_eq!(landed.is_ok(), draws != "0", "{landed:?}: {line}");
                    if let Err(why) = landed {
                        if has("PARADROPTARGET=") {
                            assert_eq!(why, "paratroopers cannot land on the ocean", "{line}");
                        } else if has("PARADROPTARGET2") {
                            assert_eq!(why, "another civ's units hold the target", "{line}");
                        } else if has("PARADROPTARGET1") {
                            assert_eq!(why, "beyond the paradrop range", "{line}");
                        }
                    }
                    let native = capture.map(|c| {
                        let c: Vec<usize> = c.split(':').map(|v| v.parse().unwrap()).collect();
                        (c[0], c[1] as u8)
                    });
                    if let Ok(city) = landed {
                        let civ = p.w.units[mover].owner;
                        assert_eq!(city.map(|c| (c, civ)), native, "{line}");
                    }
                    assert_eq!(p.w.combat_rng.draws().to_string(), draws, "draws: {line}");
                    assert_eq!(p.w.combat_rng.state().to_string(), f[14], "CRT: {line}");
                    check_after(&p, &rules, &f, line);
                    // The capture routine itself (replaced in the probe) runs.
                    if let Ok(Some(city)) = landed {
                        let out = p.w.paradrop_capture(&rules, None, mover, city);
                        assert_eq!(out.city, city, "{line}");
                        *seen.entry("drop-captured").or_default() += 1;
                    }
                    if landed.is_err() && draws == "0" && pops.is_empty() {
                        // An AI unit refused: silent, but a treaty spends its
                        // movement (checked above against the native state).
                        *seen.entry("drop-ai-refused").or_default() += 1;
                    }
                    *seen
                        .entry(if landed.is_ok() {
                            "drop"
                        } else {
                            "drop-refused"
                        })
                        .or_default() += 1;
                }
                _ => {
                    let listed = p.w.airlift_destinations(&rules, mover);
                    let added: Vec<usize> = pops
                        .iter()
                        .filter_map(|p| p.strip_prefix("ADD:"))
                        .map(|v| v.parse().unwrap())
                        .collect();
                    if has("LIFTSHIP") {
                        assert_eq!(listed, Err("ships cannot be airlifted"), "{line}");
                    } else if has("LIFTPLANE") {
                        assert_eq!(listed, Err("aircraft cannot be airlifted"), "{line}");
                    } else if has("NOAIRPORT2") {
                        assert_eq!(listed, Err("no other city has an airport"), "{line}");
                    } else if has("NOAIRPORT") {
                        // The original shows one message for both refusals.
                        let u = &p.w.units[mover];
                        let in_city = p.w.city_at(u.x, u.y).is_some();
                        assert_eq!(
                            listed,
                            Err(if in_city {
                                "the city has no airport"
                            } else {
                                "not in a city"
                            }),
                            "{line}"
                        );
                    } else if has("ALREADYAIRLIFT") && added.is_empty() {
                        assert_eq!(
                            listed,
                            Err("the city has already airlifted this turn"),
                            "{line}"
                        );
                    } else if added.is_empty() {
                        assert_eq!(listed, Err("not in a city"), "{line}");
                    } else {
                        assert_eq!(listed.as_ref(), Ok(&added), "{line}");
                        if pick >= 0 {
                            let to = pick as usize;
                            let count = p.w.airlift_interceptors(&rules, mover, to);
                            // The destination's mark is checked before the fighters.
                            assert_eq!(
                                count > 0 && !has("ALREADYAIRLIFT"),
                                has("ENEMYFIGHTERS"),
                                "interceptors: {line}"
                            );
                            let risk = answer == 1;
                            let got = p.w.airlift(&rules, mover, to, risk);
                            if has("ALREADYAIRLIFT") {
                                assert_eq!(
                                    got,
                                    Err("the destination has already airlifted this turn"),
                                    "{line}"
                                );
                            } else if count > 0 && !risk {
                                assert_eq!(
                                    got,
                                    Err("enemy fighters may intercept the airlift"),
                                    "{line}"
                                );
                                *seen.entry("lift-declined").or_default() += 1;
                            } else {
                                let shot = list(f[15])
                                    .iter()
                                    .map(|r| numbers(r))
                                    .any(|r| r[0] as usize == mover && r[1] == 0);
                                assert_eq!(shot, has("SHOTDOWN") || shot, "{line}");
                                assert_eq!(
                                    got,
                                    Ok(if shot {
                                        Airlifted::ShotDown
                                    } else {
                                        Airlifted::Arrived
                                    }),
                                    "{line}"
                                );
                                *seen
                                    .entry(if shot {
                                        "lift-shot-down"
                                    } else {
                                        "lift-arrived"
                                    })
                                    .or_default() += 1;
                            }
                        }
                    }
                    assert_eq!(p.w.combat_rng.draws().to_string(), draws, "draws: {line}");
                    assert_eq!(p.w.combat_rng.state().to_string(), f[14], "CRT: {line}");
                    check_after(&p, &rules, &f, line);
                    *seen.entry("lift").or_default() += 1;
                }
            }
        }
        assert_eq!(
            [
                "drop-cmd",
                "drop",
                "drop-refused",
                "drop-ai-refused",
                "drop-captured",
                "drop-incident-refused",
                "drop-incident-passed",
                "lift",
                "lift-arrived",
                "lift-declined",
                "lift-shot-down",
            ]
            .map(|k| seen.get(k).copied().unwrap_or(0)),
            [400, 399, 401, 88, 130, 19, 26, 800, 183, 20, 11],
            "{seen:?}"
        );
    }

    /// The native AI paratrooper block `0x5115e7` of `0x50ee31`
    /// (`docs/evidence/ai-paradrop-vectors.txt`): the drop it chooses, the
    /// executor's effects, and the nearest own city's distance 0.
    #[test]
    fn native_ai_paradrop_vectors() {
        let base = crate::boot(&crate::tests_support::synthetic_save(), 1);
        // The probe's terrain defence bytes (`tools/unit_loss_check.py`).
        const DEFENSE: [u32; 11] = [2, 2, 2, 3, 4, 6, 2, 2, 3, 3, 2];
        let mut seen = std::collections::BTreeMap::<String, usize>::new();
        for line in include_str!("../../../docs/evidence/ai-paradrop-vectors.txt")
            .lines()
            .filter(|l| !l.starts_with('#') && !l.is_empty())
        {
            let f: Vec<&str> = line.split_whitespace().collect();
            assert_eq!(f.len(), 24, "{line}");
            let type_flag = numbers(f[22])[0] as u8;
            let rules = rules_with(numbers(f[6])[3] as u32, DEFENSE, type_flag);
            let mut p = probe_world(&base, &rules, &f);
            for t in list(f[23]) {
                let v = numbers(&t.replace(':', ","));
                p.w.map.improvements[index(v[0] as u16, v[1] as u16)] |= v[2] as u8;
            }
            let mover = p.mover;
            let got = p.w.ai_paradrop_target(&rules, mover);
            let (kind, rest) = f[20].split_once(':').unwrap();
            let want = (kind == "drop").then(|| {
                let t = numbers(rest);
                (t[0] as u16, t[1] as u16)
            });
            assert_eq!(got, want, "{line}");
            // The native block's other exits: the unit is not at home (the
            // nearest own city is not at distance 0), or is no paratrooper.
            let home = p.w.cities.iter().any(|c| {
                c.city_id != 0
                    && (c.x, c.y) == (p.w.units[mover].x, p.w.units[mover].y)
                    && c.owner == u16::from(p.w.units[mover].owner)
            });
            assert_eq!(home, f[21] == "0", "home: {line}");
            let fate = match rest {
                "not-home" | "not-paratrooper" | "list-end" => rest.to_string(),
                _ => "drop".into(),
            };
            let draws = f[13];
            if let Some(to) = got {
                let landed =
                    p.w.paradrop_landing(&rules, mover, to, Treaty::Verdict(true));
                assert_eq!(landed.is_ok(), draws != "0", "{landed:?}: {line}");
                let capture = popups(&f).iter().find_map(|p| p.strip_prefix("CAPTURE:"));
                let native = capture.map(|c| {
                    let c: Vec<usize> = c.split(':').map(|v| v.parse().unwrap()).collect();
                    (c[0], c[1] as u8)
                });
                if let Ok(city) = landed {
                    let civ = p.w.units[mover].owner;
                    assert_eq!(city.map(|c| (c, civ)), native, "{line}");
                    let on_city = p.w.city_at(to.0, to.1).is_some();
                    *seen
                        .entry(if on_city { "drop-city" } else { "drop-tile" }.into())
                        .or_default() += 1;
                } else {
                    *seen.entry("drop-refused".into()).or_default() += 1;
                }
            }
            assert_eq!(p.w.combat_rng.draws().to_string(), draws, "draws: {line}");
            assert_eq!(p.w.combat_rng.state().to_string(), f[14], "CRT: {line}");
            check_after(&p, &rules, &f, line);
            *seen.entry(fate).or_default() += 1;
            *seen.entry(format!("flag{type_flag}")).or_default() += 1;
        }
        let count = |k: &str| seen.get(k).copied().unwrap_or(0);
        assert_eq!(
            [
                "drop",
                "drop-city",
                "drop-tile",
                "drop-refused",
                "list-end",
                "not-home",
                "not-paratrooper",
                "flag16",
            ]
            .map(count),
            [312, 204, 63, 45, 988, 96, 104, 302],
            "{seen:?}"
        );
    }

    /// #564 at engine level, Original rules: Paratroopers in a city drop
    /// into an empty enemy city, take it, and cannot drop again this turn;
    /// the log replays and the turn-start upkeep clears the flag.
    #[test]
    fn paratroopers_take_an_empty_city_and_the_log_replays() {
        use crate::air::tests::{original_air, type_id};
        use crate::player::{Order, OrderResult};
        let Some((rules, mut w)) = original_air("Paratroopers") else {
            return;
        };
        let mut city = w.cities[0].clone();
        (city.x, city.y, city.owner, city.city_id, city.size) = (8, 10, 2, 901, 3);
        city.original_owner = 2;
        w.cities.push(city);
        for (x, y) in [(4, 10), (8, 10)] {
            let i = w.map.stored_index(x, y).unwrap();
            w.map.improvements[i] |= CITY;
        }
        let mut second = w.units[0].clone();
        (second.type_id, second.id) = (type_id(&rules, "Paratroopers"), w.units[0].id + 1);
        w.units.push(second);
        w.start_turn(&rules);
        let initial = w.clone();
        let orders = [
            Order::Paradrop {
                unit: 0,
                to: (20, 10),
                sure: false,
            },
            Order::Paradrop {
                unit: 0,
                to: (6, 8),
                sure: false,
            },
            Order::Paradrop {
                unit: 1,
                to: (8, 10),
                sure: false,
            },
            Order::Paradrop {
                unit: 1,
                to: (6, 10),
                sure: false,
            },
        ];
        let results: Vec<_> = orders
            .iter()
            .map(|&order| w.apply_order(&rules, None, 1, order))
            .collect();
        assert_eq!(
            results,
            vec![
                OrderResult::Rejected("paratroopers cannot land on the ocean"),
                OrderResult::Paradropped,
                OrderResult::Occupied {
                    city: 1,
                    razed: false
                },
                OrderResult::Rejected("a paratrooper must be unmoved to drop"),
            ]
        );
        assert_eq!(w.cities[1].owner, 1, "the empty city is taken");
        let (a, b) = (&w.units[0], &w.units[1]);
        assert_eq!((a.x, a.y, a.paradropped), (6, 8, true));
        assert_eq!((b.x, b.y, b.paradropped), (8, 10, true));
        assert_eq!(a.moves_left, 3, "a plain landing keeps the movement");
        assert!(a.orders == crate::unit_orders::NONE);
        let mut replay = initial;
        for order in &orders {
            let parsed = Order::parse(&order.to_string()).expect("log token");
            replay.apply_order(&rules, None, 1, parsed);
        }
        assert_eq!(replay.checksum(), w.checksum());
        w.unit_upkeep(&rules, 1);
        assert!(!w.units[0].paradropped && !w.units[1].paradropped);
    }

    /// A drop into an empty capital asks the scenario's NOSCHISM like a step into it (#799).
    #[test]
    fn a_drop_on_a_capital_asks_no_schism() {
        use crate::player::{Order, OrderResult};
        let rules = rules(10);
        let template = crate::boot(&crate::tests_support::synthetic_save(), 1).cities[0].clone();
        let campaign = tot_kit::parse_rules(concat!(
            include_str!("../tests/fixtures/campaign-rules.txt"),
            "\n",
            include_str!("../tests/fixtures/builtin-settings.txt")
        ));
        let mut base = crate::newgame::generate(Default::default(), &campaign).unwrap();
        crate::capture::no_schism_tests::place(&mut base, &template, 0, true);
        let mut own = base.cities[1].clone();
        (own.x, own.y, own.owner, own.original_owner, own.city_id) = (8, 10, 1, 1, 90);
        base.cities.push(own);
        let at = base.map.stored_index(8, 10).unwrap();
        (base.map.improvements[at], base.map.owner[at]) = (CITY, 1);
        let u = &mut base.units[0];
        (u.type_id, u.x, u.y) = (23, 8, 10);
        base.start_turn(&rules);
        let owners =
            |w: &crate::WorldState| w.cities.iter().fold(0u8, |m, c| m | 1 << (c.owner & 7));
        for (text, civs) in [
            ("", 3),
            ("@IF\nNOSCHISM\ndefender=anybody\n@THEN\n@ENDIF\n", 2),
        ] {
            let mut w = base.clone();
            w.ai_state.power_ranks = [0, 1, 7, 3, 4, 5, 6, 0];
            let mut events = crate::events::EventEngine::new(tot_kit::parse_events(text).unwrap());
            let drop = Order::Paradrop {
                unit: 0,
                to: (8, 4),
                sure: true,
            };
            assert_eq!(
                w.apply_order(&rules, Some(&mut events), 1, drop),
                OrderResult::Occupied {
                    city: 0,
                    razed: false
                }
            );
            assert_eq!(owners(&w).count_ones(), civs, "{text:?}");
        }
    }

    /// The incident check ([`crate::incident`]) at engine level: a human drop
    /// onto an empty city under treaty needs the player's yes, can be
    /// refused for an alliance or by the senate, and, once taken, breaks the
    /// treaty (MAKEAGGRESSION in the capture).
    #[test]
    fn a_human_drop_on_a_city_under_treaty_runs_the_incident_check() {
        use crate::air::tests::{original_air, type_id};
        use crate::player::{Order, OrderResult};
        let Some((rules, mut base)) = original_air("Paratroopers") else {
            return;
        };
        let mut city = base.cities[0].clone();
        (city.x, city.y, city.owner, city.city_id, city.size) = (8, 10, 2, 901, 3);
        city.original_owner = 2;
        base.cities.push(city);
        for (x, y) in [(4, 10), (8, 10)] {
            let i = base.map.stored_index(x, y).unwrap();
            base.map.improvements[i] |= CITY;
        }
        let mut second = base.units[0].clone();
        (second.type_id, second.id) = (type_id(&rules, "Paratroopers"), base.units[0].id + 1);
        base.units.push(second);
        base.start_turn(&rules);
        base.ai_state.alive_mask |= 0b110;
        let drop = |sure| Order::Paradrop {
            unit: 1,
            to: (8, 10),
            sure,
        };
        let world = |word: u32, government: u8, reputation: u8| {
            let mut w = base.clone();
            (w.diplomacy[1][2], w.diplomacy[2][1]) = (word | 1, word | 1);
            w.governments[1] = government;
            w.ai_state.reputation[2] = reputation;
            w
        };
        // Unasked, a treaty refuses; asked, a Despotism has no senate.
        let mut w = world(4, 1, 0);
        assert_eq!(
            w.apply_order(&rules, None, 1, drop(false)),
            OrderResult::Rejected("a treaty forbids dropping on that city")
        );
        assert!(!w.units[1].paradropped);
        let mut again = w.clone();
        assert_eq!(
            again.apply_order(&rules, None, 1, drop(true)),
            OrderResult::Occupied {
                city: 1,
                razed: false
            }
        );
        assert_eq!(again.cities[1].owner, 1);
        assert_eq!(again.diplomacy[1][2] & 0xE, 0, "the peace is broken");
        assert_ne!(again.diplomacy[1][2] & 0x2000, 0, "and the civs are at war");
        // The log token keeps the answer.
        let order = drop(true);
        assert_eq!(Order::parse(&order.to_string()), Some(order));
        assert_eq!(Order::parse("paradrop 1 8 10"), Some(drop(false)));
        // An alliance is refused whatever the player says.
        let mut w = world(8, 1, 0);
        assert_eq!(
            w.apply_order(&rules, None, 1, drop(true)),
            OrderResult::Rejected("an ally's city cannot be dropped on")
        );
        // A Democracy's senate overrules an unprovoked drop outright (the
        // threshold is 0), but a civ of bad reputation (75) lets it go on
        // on most turns.
        let mut w = world(4, 6, 0);
        assert_eq!(
            w.apply_order(&rules, None, 1, drop(true)),
            OrderResult::Rejected("the senate overrules the drop")
        );
        let mut outcomes = [0, 0];
        for turn in 0..60 {
            let mut w = world(4, 6, 5);
            w.turn = turn;
            let roll = w.senate_roll(1);
            let result = w.apply_order(&rules, None, 1, drop(true));
            let overruled = result == OrderResult::Rejected("the senate overrules the drop");
            assert_eq!(overruled, roll >= 75, "turn {turn} roll {roll}: {result:?}");
            outcomes[usize::from(overruled)] += 1;
        }
        assert!(outcomes[0] > 20 && outcomes[1] > 3, "{outcomes:?}");
    }

    /// The built-in AI's observation-limited paradrop (engine policy): a
    /// paratrooper in its own city drops once a turn on a visible, empty
    /// foreign city in range, and gives up a city when its own unit stands
    /// next to it.
    #[test]
    fn builtin_ai_paradrops_on_an_empty_visible_city_once_a_turn() {
        use crate::air::tests::{original_air, type_id};
        use crate::player::{Order, OrderResult, Player};
        let Some((rules, mut w)) = original_air("Paratroopers") else {
            return;
        };
        let mut city = w.cities[0].clone();
        (city.x, city.y, city.owner, city.city_id, city.size) = (8, 10, 2, 901, 3);
        city.original_owner = 2;
        w.cities.push(city);
        for (x, y) in [(4, 10), (8, 10)] {
            let i = w.map.stored_index(x, y).unwrap();
            w.map.improvements[i] |= CITY;
        }
        w.human_mask = 0;
        w.start_turn(&rules);
        // A neighbour of the target held by an own unit: the city is given up.
        let mut guard = w.units[0].clone();
        (guard.type_id, guard.id, guard.x, guard.y) = (type_id(&rules, "Musketeers"), 77, 9, 11);
        let mut blocked = w.clone();
        blocked.units.push(guard);
        let act = |w: &mut crate::WorldState, ai: &mut crate::ai::BuiltInAi| {
            let mut last = None;
            for _ in 0..4 {
                let order = ai.act(&w.observe(&rules, 1, last.take()));
                if !matches!(order, Order::SetResearch { .. }) {
                    return order;
                }
                last = Some(w.apply_order(&rules, None, 1, order));
            }
            panic!("research never settled");
        };
        let mut ai = crate::ai::BuiltInAi::new(&rules, 7, 1).unwrap();
        assert_eq!(
            act(&mut blocked.clone(), &mut ai),
            act(
                &mut blocked.clone(),
                &mut crate::ai::BuiltInAi::new(&rules, 7, 1).unwrap()
            ),
            "deterministic"
        );
        assert!(
            !matches!(act(&mut blocked, &mut ai), Order::Paradrop { .. }),
            "an own unit next to the city gives it up"
        );
        let mut ai = crate::ai::BuiltInAi::new(&rules, 7, 1).unwrap();
        let order = act(&mut w, &mut ai);
        assert_eq!(
            order,
            Order::Paradrop {
                unit: 0,
                to: (8, 10),
                sure: false
            }
        );
        assert_eq!(
            w.apply_order(&rules, None, 1, order),
            OrderResult::Occupied {
                city: 1,
                razed: false
            }
        );
        // The same unit is not offered another drop this turn.
        assert!(!matches!(act(&mut w, &mut ai), Order::Paradrop { .. }));
    }

    /// An Airlift between two own Airport cities, once per city and turn,
    /// with the interceptor question and its draws.
    #[test]
    fn airlift_moves_a_unit_between_airports_once_per_turn() {
        use crate::air::tests::{original_air, type_id};
        use crate::player::{Order, OrderResult};
        let Some((rules, mut w)) = original_air("Musketeers") else {
            return;
        };
        let mut far = w.cities[0].clone();
        (far.x, far.y, far.city_id) = (8, 10, 901);
        w.cities.push(far);
        for (x, y) in [(4, 10), (8, 10)] {
            let i = w.map.stored_index(x, y).unwrap();
            w.map.improvements[i] |= CITY;
        }
        for c in &mut w.cities {
            c.buildings[AIRPORT / 8] |= 1 << (AIRPORT % 8);
        }
        let mut second = w.units[0].clone();
        w.units[0].orders = 3;
        second.id += 1;
        w.units.push(second);
        w.start_turn(&rules);
        // Enemy Fighters at war whose range reaches the destination.
        let mut fighter = w.units[0].clone();
        (fighter.type_id, fighter.owner, fighter.id) = (type_id(&rules, "Fighter"), 2, 77);
        (fighter.x, fighter.y) = (10, 10);
        w.units.push(fighter);
        w.diplomacy[1][2] = 0x2000;
        let initial = w.clone();
        assert_eq!(w.airlift_destinations(&rules, 0), Ok(vec![1]));
        assert_eq!(w.airlift_interceptors(&rules, 0, 1), 1);
        let predicted = {
            let mut rng = w.combat_rng.clone();
            rng.rand() % 6 == 0
        };
        let orders = [
            Order::Airlift {
                unit: 0,
                city: 1,
                risk: false,
            },
            Order::Airlift {
                unit: 0,
                city: 1,
                risk: true,
            },
            Order::Airlift {
                unit: 1,
                city: 1,
                risk: true,
            },
        ];
        let results: Vec<_> = orders
            .iter()
            .map(|&order| w.apply_order(&rules, None, 1, order))
            .collect();
        assert_eq!(
            results,
            vec![
                OrderResult::Rejected("enemy fighters may intercept the airlift"),
                if predicted {
                    OrderResult::ShotDown
                } else {
                    OrderResult::Airlifted
                },
                OrderResult::Rejected("the city has already airlifted this turn"),
            ]
        );
        assert_eq!(w.combat_rng.draws(), initial.combat_rng.draws() + 1);
        assert_eq!(w.units[0].id == 0, predicted);
        if !predicted {
            let u = &w.units[0];
            assert_eq!((u.x, u.y, u.moves_left, u.orders), (8, 10, 0, 0xFF));
        }
        assert!(w.cities.iter().all(|c| c.flags & CITY_AIRLIFTED != 0));
        let mut replay = initial;
        for order in &orders {
            let parsed = Order::parse(&order.to_string()).expect("log token");
            replay.apply_order(&rules, None, 1, parsed);
        }
        assert_eq!(replay.checksum(), w.checksum());
        w.clear_airlift_marks(1);
        assert!(w.cities.iter().all(|c| c.flags & CITY_AIRLIFTED == 0));
    }
}
