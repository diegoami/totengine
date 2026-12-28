//! The unit AI's ferry city pickers after the war-target picker (`0x514a0f`..) (#114), from the
//! unpatched `civ2.bak` routines executed by `tools/ai_ferry_*_check.py` (evidence README §The ferry
//! city pickers).
//!
//! * **the foreign-city picker** (`0x514a0f`..`0x514eaa`, [`WorldState::ferry_foreign_pick`]): go-to
//!   orders skip the block. `-0x110` is the ally scan over the civs `k` the unit's civ is allied to
//!   (`word & 8`): a human civ always takes it, any other only while it is unset (the last human wins,
//!   else the first). The block runs for a mask with bit 0 or without bit `0x20`. The city table is
//!   walked from the slot `byte +0xf & 7` in steps of eight over the city count: live cities of the
//!   active map of another civ that the unit's civ is neither allied to (`& 8`) nor at peace with
//!   without the bit `0x20` (`& 4`), unless the civ `0x607781` is a human other than the unit's, whose
//!   landmass is not the unit's (`0x5701fc`, -1 on ocean) and that are reachable: at own-city
//!   distance 0 by `0x435b65(own city, landmass)` (the own city's landmass, or an ocean neighbour
//!   on its ring whose water body the landmass touches, `0x570e6e`; the scan steps 1 past a skipped
//!   tile and 3 or 2 past a tested one, so tests ring 0, 3, 5, 7 after a hit-less ocean tile), else by `0x570e6e(landmass, -0xfc)`
//!   (a bit of the landmass record's water-body set `0x61bcaf + 40 * landmass`). The score is the
//!   distance `0x566dad`, halved when the ally `-0x110` (above 0) is at war with the city's civ, halved
//!   under the treaty bit `0x800`, halved for a unit-free city of a civ at war, doubled by the city
//!   flag `0x08` of byte `+9`; a strictly lower score issues `0x505b1f(unit, 0x34, x, y)`.
//!
//! * **the trade-city picker** (`0x514eaa`..`0x51544e`, [`WorldState::ferry_trade_pick`]): go-to
//!   orders, a mask without bit `0x80` and a type with no hold byte skip the block. The unit's stack
//!   is walked from its head (the frame's unit slot `-0x168` is reused and restored): the last
//!   role-7 member with a home city (byte `+0x12`, not 255) sets `-0x40`; else `-0x40` is the civ's
//!   nearest city (`0x42fffc`), at least 0. Live cities of the active map not on the unit's landmass
//!   (`0x5701fc`) that it can reach (an own city: `0x435ca5` from the own city at own distance 0, else
//!   `0x4358f8` with the water body; another civ's: `0x435b65`/`0x570e6e`) are scored as a trade
//!   **value**: the distance from the `-0x40` city, halved for an own city, less a third at war
//!   (`word & 0x2000`), plus a third allied (`& 8`), halved for a human civ of power rank 7 whose
//!   city-count word `0x5f6910[-0x74]` (the stale local of the prologue) exceeds 4, times the city's
//!   route trade (`+0x20`), divided by the unit's distance over 8 plus 1. The strictly greatest value
//!   (from -999) issues `0x505b1f(unit, 0x54, x, y)`.
//!
//! * **the own-city picker** (`0x51544e`..`0x5156f5`, [`WorldState::ferry_own_pick`]): go-to orders
//!   skip the block. Live cities of the active map that belong to the unit's civ, are at least 8
//!   steps away (`0x566dad`), are not on the unit's landmass (`0x5701fc`), whose landmass counter
//!   `0x5f7270[me][landmass]` is not 4, and that the unit can reach (`0x435ca5` from the own city at
//!   own distance 0, `0x4358f8` with the water body otherwise) are scored by that distance, doubled
//!   when the mask lacks the counter's bit; the strictly lowest (below 999) issues
//!   `0x505b1f(unit, 0x35, x, y)`.
//!
//! * **the exploration targets** (`0x5156f5`..`0x515af3`, [`WorldState::ferry_explore`]): go-to orders
//!   or a type with no hold skip the first target. A unit whose mission byte `+0xe` is `0x56` aims
//!   at its destination words; any other draws a row `rand(0, height - 1)` and a column
//!   `rand(0, width - 1)`, made to the grid's parity (odd column down one, odd row up one). The
//!   target's landmass (`0x5701fc`) must be above 0 and below 255, with a landmass record word
//!   `0x61bcaa` above 16, not the unit's, hold no cities of the civ (`0x5f6e70`) and be reachable
//!   (`0x435b65` from the own city at own distance 0, else `0x570e6e` with the water body): then the
//!   coast go-to `0x505b6f(unit, 0x56, x, y)`. Unless the orders are go-to, a random walk follows: for
//!   `r` from 2 to 23 a direction `rand(0, 7)` of the ring tables times `r` from the unit's tile
//!   (column wrapped) must be on the map, in rows 2..height - 3, not ocean, landable (`0x57073a`),
//!   on a landmass with no cities of the civ and reachable: then `0x505b6f(unit, 0x36, x, y)`.
//!   The AI's `rand(lo, hi)` (`0x554aa0`) is asked of the caller.
//!
//! * **the type-9 hunt** (`0x515d07`..`0x515f49`, [`WorldState::ferry_partisan_scan`]): for the unit
//!   type id 9 (Partisans) the unit table is walked over the word `0x607666` (the frame's unit slot
//!   `-0x168` is reused and restored, the unit saved in `-0x94`): live units of the active map whose
//!   type role (`0x5f4712`) is at least 5, owned by another civ without the treaty bits `6`
//!   towards it, within 3 (`0x566c40`, the wrapped Manhattan distance halved), seen by the unit's
//!   civ (byte `+0xb`, bit of the civ) and on the landmass `-0xfc` (`0x5701d1`): the first gives the
//!   unit `0x505b1f(unit, 0x50, x, y)` and sets `-0xa0`, which leaves at `0x51b1b6` (else `0x515f49`).
//!
//! * **the type-9 step** (`0x515f49`..`0x5161da`, [`WorldState::ferry_partisan_step`]): for unit type
//!   id 9 with a nearest city (`-0x134 >= 0`) of a human civ the unit's civ has no treaty bits `6`
//!   with, the distance to that city is `-0x6c`; of the eight ring tiles the last that is on the map,
//!   holds no unit (`0x57054f`), is landable (`0x57073a`), is no city tile (`0x57042e`; a city tile
//!   ends the scan with no answer), is no further from the city (`0x566dad`) and whose flag byte
//!   (`0x570f15`) has a bit of `0x5c` is the answer `-0xc4` (mission byte `+0xe` = `0x70`, exit
//!   `0x51b1b1`); no answer goes on at `0x5161da`.
//!
//! **Not wired** (the built-in AI has none of the unit AI's frame).

use super::ring::RING;
use super::Draw;
use crate::site::SiteMap;
use crate::WorldState;
use std::collections::BTreeMap;
use tot_kit::Rules;

fn put(f: &mut BTreeMap<u32, u32>, off: u32, v: i64) {
    f.insert(off, v as i32 as u32);
}

/// `0x570e6e(landmass, body)`: the landmass record's water-body set holds `body`.
pub fn landmass_water(water: &[Vec<u8>], landmass: i32, body: i32) -> bool {
    let (Ok(lm), Ok(idx)) = (usize::try_from(landmass), usize::try_from(body >> 3)) else {
        return false;
    };
    water
        .get(lm)
        .and_then(|r| r.get(idx))
        .is_some_and(|b| u32::from(*b) & (1u32 << (body & 7)) != 0)
}

impl WorldState {
    /// `0x5701fc(x, y, map)`: the tile's landmass, -1 for ocean.
    pub(crate) fn tile_landmass_or_none(sites: &SiteMap, x: i32, y: i32) -> i32 {
        // An off-map tile reads the outside record (terrain 0, landmass 0), which is not ocean.
        if sites.is_ocean(x, y, 0) {
            -1
        } else {
            sites.landmass(x, y, 0) as i32
        }
    }

    /// `0x435ca5(own, other)` for an own slot that may lie past the table (the native table's
    /// zeroed record: a city at (0, 0)).
    fn zero_aware_share_water(&self, own: i32, other: usize) -> bool {
        let (x, y) = self
            .cities
            .get(own.max(0) as usize)
            .map_or((0, 0), |c| (c.x, c.y));
        let mut bodies = Vec::new();
        for &(dx, dy) in &crate::movement::NEIGHBOURS {
            let Some((nx, ny)) = self.offset_tile(x, y, dx, dy) else {
                continue;
            };
            let Some(i) = self.map.stored_index(nx, ny) else {
                continue;
            };
            if self.map.terrain[i] & 0x0f == crate::movement::OCEAN_TERRAIN {
                bodies.push(self.map.landmass[i]);
            }
        }
        bodies.into_iter().any(|b| self.touches_water(other, b))
    }

    /// `0x435b65(city, landmass)`: the city stands on the landmass or touches, over an ocean
    /// neighbour on its ring, a water body the landmass touches.
    pub(crate) fn city_reaches_landmass(
        &self,
        sites: &SiteMap,
        city: i32,
        landmass: i32,
        water: &[Vec<u8>],
    ) -> bool {
        // A slot past the table reads the native table's zeroed record.
        let (cx, cy) = self
            .cities
            .get(city.max(0) as usize)
            .map_or((0, 0), |c| (i32::from(c.x), i32::from(c.y)));
        if sites.landmass(cx, cy, 0) as i32 == landmass {
            return true;
        }
        // The loop's `k`: a skipped tile advances it by 1, a tile that fails the water test by
        // `(2 - (k & 1)) + 1` (the body's step and the loop's increment).
        let mut k = 0usize;
        while k < 8 {
            let (dx, dy) = RING[k];
            let (x, y) = (self.wrap_x(cx + dx), cy + dy);
            if !sites.inside(x, y) || !sites.is_ocean(x, y, 0) {
                k += 1;
                continue;
            }
            if landmass_water(water, landmass, sites.landmass(x, y, 0) as i32) {
                return true;
            }
            k += 2 - (k & 1) + 1;
        }
        false
    }
}

/// What the foreign-city picker reads from the unit AI's frame and tables.
#[derive(Debug, Clone)]
pub struct ForeignPickInputs {
    /// The role mask `-8`.
    pub mask: u32,
    /// The own-city distance `-0x38` and slot `-0x3c`.
    pub own_dist: i32,
    pub own_slot: i32,
    /// The unit's water body `-0xfc`.
    pub body: i32,
    /// The city count word `0x607668`.
    pub city_count: i32,
    /// The civ `0x607781`.
    pub active: i32,
    /// The landmass records' water-body sets (`0x61bcaf + 40 * landmass`).
    pub water: Vec<Vec<u8>>,
}

/// What the foreign-city picker answers and does.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ForeignPick {
    /// The only exit: `514eaa`.
    pub stop: &'static str,
    /// Every frame local written (final values).
    pub frame: BTreeMap<u32, u32>,
    /// The mission byte `0x34` written by `0x505b1f`, reported.
    pub mission_write: Option<u8>,
    /// The destinations `0x505b1f(unit, 0x34, x, y)` issued.
    pub goto_calls: Vec<(i32, i32)>,
}

impl WorldState {
    /// The foreign-city picker (`0x514a0f`..`0x514eaa`); see the module documentation.
    pub fn ferry_foreign_pick(&mut self, unit: usize, inp: &ForeignPickInputs) -> ForeignPick {
        let mut out = ForeignPick {
            stop: "514eaa",
            frame: BTreeMap::new(),
            mission_write: None,
            goto_calls: Vec::new(),
        };
        let Some(u) = self.units.get(unit).filter(|u| u.id != 0).cloned() else {
            return out;
        };
        if u.orders as i8 == 0x0c {
            return out;
        }
        let me = usize::from(u.owner & 0x0F) & 7;
        let (ux, uy) = (i32::from(u.x), i32::from(u.y));
        let mut ally = -1i32;
        put(&mut out.frame, 0x110, -1);
        for k in 0..8usize {
            put(&mut out.frame, 0x74, k as i64);
            if self.diplomacy[me][k] & 8 != 0 && (self.human_mask >> k & 1 != 0 || ally < 0) {
                ally = k as i32;
                put(&mut out.frame, 0x110, i64::from(ally));
            }
        }
        put(&mut out.frame, 0x74, 8);
        if inp.mask & 1 == 0 && inp.mask & 0x20 != 0 {
            return out;
        }
        let sites = SiteMap::of(&self.map, &self.cities, self.game_flags);
        let mut best = 999i32;
        put(&mut out.frame, 0x34, i64::from(best));
        let unit_lm = Self::tile_landmass_or_none(&sites, ux, uy);
        put(&mut out.frame, 0x18, i64::from(unit_lm));
        let mut slot = i32::from(u.work as i8) & 7;
        put(&mut out.frame, 0x134, i64::from(slot));
        let active_human = (u32::from(self.human_mask) >> (inp.active as u32 & 31)) & 1 != 0;
        while inp.city_count > slot {
            let idx = slot as usize;
            slot += 8;
            put(&mut out.frame, 0x134, i64::from(slot));
            let Some(city) = self.cities.get(idx).cloned() else {
                continue;
            };
            if city.city_id == 0 || !city.lies_by(u.y) {
                continue;
            }
            let owner = i32::from(city.owner as u8 as i8);
            put(&mut out.frame, 0x74, i64::from(owner));
            if owner == me as i32 {
                continue;
            }
            let word = self.diplomacy[me][owner as usize & 7];
            if word & 8 != 0 || (word & 4 != 0 && word & 0x20 == 0) {
                continue;
            }
            if active_human && inp.active != me as i32 {
                continue;
            }
            let (cx, cy) = (i32::from(city.x), i32::from(city.y));
            let lm = sites.landmass(cx, cy, 0) as i32;
            put(&mut out.frame, 0x174, i64::from(lm));
            if lm == unit_lm {
                continue;
            }
            let reach = if inp.own_dist == 0 {
                self.city_reaches_landmass(&sites, inp.own_slot, lm, &inp.water)
            } else {
                landmass_water(&inp.water, lm, inp.body)
            };
            if !reach {
                continue;
            }
            let mut score = self.step_distance((ux, uy), (cx, cy));
            if ally > 0 && self.diplomacy[ally as usize][owner as usize & 7] & 0x2000 != 0 {
                score /= 2;
            }
            if word & 0x800 != 0 {
                score /= 2;
            }
            if word & 0x2000 != 0 && sites.unit_owner(cx, cy, 0) < 0 {
                score /= 2;
            }
            if city.flags & 0x0800_0000 != 0 {
                score <<= 1;
            }
            put(&mut out.frame, 0x6c, i64::from(score));
            if best > score {
                best = score;
                put(&mut out.frame, 0x34, i64::from(best));
                self.units[unit].orders = 0x0c;
                self.units[unit].goto = Some((city.x, city.y));
                out.mission_write = Some(0x34);
                out.goto_calls.push((cx, cy));
            }
        }
        out
    }
}

/// What the trade-city picker reads from the unit AI's frame and tables.
#[derive(Debug, Clone)]
pub struct TradePickInputs {
    /// The role mask `-8`.
    pub mask: u32,
    /// The own-city distance `-0x38`, slot `-0x3c` and the unit's water body `-0xfc`.
    pub own_dist: i32,
    pub own_slot: i32,
    pub body: i32,
    /// The prologue's stale local `-0x74` and the city count word `0x607668`.
    pub stale: i32,
    pub city_count: i32,
    /// The landmass records' water-body sets (`0x61bcaf + 40 * landmass`).
    pub water: Vec<Vec<u8>>,
    /// The civs' city-count words `0x5f6910 + 3348 * civ`.
    pub counts: [i32; 8],
}

/// What the trade-city picker answers and does.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TradePick {
    /// The only exit: `51544e`.
    pub stop: &'static str,
    /// Every frame local written (final values).
    pub frame: BTreeMap<u32, u32>,
    /// The mission byte `0x54` written by `0x505b1f`, reported.
    pub mission_write: Option<u8>,
    /// The destinations `0x505b1f(unit, 0x54, x, y)` issued.
    pub goto_calls: Vec<(i32, i32)>,
}

impl WorldState {
    /// The trade-city picker (`0x514eaa`..`0x51544e`); see the module documentation.
    pub fn ferry_trade_pick(
        &mut self,
        rules: &Rules,
        unit: usize,
        inp: &TradePickInputs,
    ) -> TradePick {
        let mut out = TradePick {
            stop: "51544e",
            frame: BTreeMap::new(),
            mission_write: None,
            goto_calls: Vec::new(),
        };
        let Some(u) = self.units.get(unit).filter(|u| u.id != 0).cloned() else {
            return out;
        };
        let hold = rules.unit_hold(usize::from(u.type_id)).unwrap_or(0) as u8 as i8;
        if u.orders as i8 == 0x0c || inp.mask & 0x80 == 0 || hold == 0 {
            return out;
        }
        let me = i32::from(u.owner & 0x0F);
        let (ux, uy) = (i32::from(u.x), i32::from(u.y));
        let sites = SiteMap::of(&self.map, &self.cities, self.game_flags);
        let mut best = -999i32;
        put(&mut out.frame, 0x34, i64::from(best));
        let unit_lm = Self::tile_landmass_or_none(&sites, ux, uy);
        put(&mut out.frame, 0x18, i64::from(unit_lm));
        let mut home = -1i32;
        // (`-0x40` starts at -1; every path below writes it again.)
        put(&mut out.frame, 0x94, unit as i64);
        let mut cur = self.stack_head(unit as i32);
        put(&mut out.frame, 0x168, i64::from(cur));
        while cur >= 0 {
            let member = &self.units[cur as usize];
            if rules.unit_role(usize::from(member.type_id)).unwrap_or(0) as i8 == 7
                && member.home != crate::NO_HOME
            {
                home = i32::from(member.home);
                put(&mut out.frame, 0x40, i64::from(home));
            }
            cur = self.stack_next(cur);
        }
        put(&mut out.frame, 0x168, unit as i64);
        if home < 0 {
            home = self
                .nearest_own_city(me as u8, u.x, u.y)
                .map_or(-1, |c| c as i32);
            put(&mut out.frame, 0x40, i64::from(home));
            if home < 0 {
                home = 0;
                put(&mut out.frame, 0x40, 0);
            }
        }
        let record = |slot: i32| -> (i32, i32) {
            self.cities
                .get(slot.max(0) as usize)
                .map_or((0, 0), |c| (i32::from(c.x), i32::from(c.y)))
        };
        // `0x5f6910 + 3348 * civ`: civ 8 reads on into the city table, at city slot 1's map word (`+4`).
        let stale_word = match inp.stale {
            0..=7 => inp.counts[inp.stale as usize],
            8 => self.cities.get(1).map_or(0, |c| i32::from(c.map_id as i16)),
            _ => 0,
        };
        let from = record(home);
        for idx in 0..inp.city_count.max(0) as usize {
            put(&mut out.frame, 0x134, idx as i64);
            let Some(city) = self.cities.get(idx).cloned() else {
                continue;
            };
            if city.city_id == 0 || !city.lies_by(u.y) {
                continue;
            }
            let (cx, cy) = (i32::from(city.x), i32::from(city.y));
            let lm = sites.landmass(cx, cy, 0) as i32;
            put(&mut out.frame, 0x174, i64::from(lm));
            if lm == unit_lm {
                continue;
            }
            let owner = i32::from(city.owner as u8 as i8);
            let own_city = owner == me;
            let reach = match (inp.own_dist == 0, own_city) {
                (true, true) => self.zero_aware_share_water(inp.own_slot, idx),
                (true, false) => self.city_reaches_landmass(&sites, inp.own_slot, lm, &inp.water),
                (false, true) => self.touches_water(idx, inp.body as u8),
                (false, false) => landmass_water(&inp.water, lm, inp.body),
            };
            if !reach {
                continue;
            }
            let mut score = self.step_distance(from, (cx, cy));
            if own_city {
                score /= 2;
            }
            let word = self.diplomacy[me as usize & 7][owner as usize & 7];
            if word & 0x2000 != 0 {
                score -= score / 3;
            }
            if word & 8 != 0 {
                score += score / 3;
            }
            if u32::from(self.human_mask) >> (owner as u32 & 31) & 1 != 0
                && self.ai_state.power_ranks[owner as usize & 7] == 7
                && stale_word > 4
            {
                score /= 2;
            }
            score = score.wrapping_mul(i32::from(city.route_trade));
            let d = self.step_distance((ux, uy), (cx, cy));
            score /= (d >> 3) + 1;
            put(&mut out.frame, 0x6c, i64::from(score));
            if best < score {
                best = score;
                put(&mut out.frame, 0x34, i64::from(best));
                self.units[unit].orders = 0x0c;
                self.units[unit].goto = Some((city.x, city.y));
                out.mission_write = Some(0x54);
                out.goto_calls.push((cx, cy));
            }
        }
        put(&mut out.frame, 0x134, i64::from(inp.city_count.max(0)));
        out
    }
}

/// What the own-city picker reads from the unit AI's frame and tables.
#[derive(Debug, Clone)]
pub struct OwnPickInputs {
    /// The role mask `-8`.
    pub mask: u32,
    /// The own-city distance `-0x38`, slot `-0x3c` and the unit's water body `-0xfc`.
    pub own_dist: i32,
    pub own_slot: i32,
    pub body: i32,
    /// The city count word `0x607668`.
    pub city_count: i32,
    /// The civ's landmass counters `0x5f7270 + 3348 * me + landmass`.
    pub counters: Vec<u8>,
}

/// What the own-city picker answers and does.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OwnPick {
    /// The only exit: `5156f5`.
    pub stop: &'static str,
    /// Every frame local written (final values).
    pub frame: BTreeMap<u32, u32>,
    /// The mission byte `0x35` written by `0x505b1f`, reported.
    pub mission_write: Option<u8>,
    /// The destinations `0x505b1f(unit, 0x35, x, y)` issued.
    pub goto_calls: Vec<(i32, i32)>,
}

impl WorldState {
    /// The own-city picker (`0x51544e`..`0x5156f5`); see the module documentation.
    pub fn ferry_own_pick(&mut self, unit: usize, inp: &OwnPickInputs) -> OwnPick {
        let mut out = OwnPick {
            stop: "5156f5",
            frame: BTreeMap::new(),
            mission_write: None,
            goto_calls: Vec::new(),
        };
        let Some(u) = self.units.get(unit).filter(|u| u.id != 0).cloned() else {
            return out;
        };
        if u.orders as i8 == 0x0c {
            return out;
        }
        let me = i32::from(u.owner & 0x0F);
        let (ux, uy) = (i32::from(u.x), i32::from(u.y));
        let sites = SiteMap::of(&self.map, &self.cities, self.game_flags);
        let mut best = 999i32;
        put(&mut out.frame, 0x34, i64::from(best));
        let unit_lm = Self::tile_landmass_or_none(&sites, ux, uy);
        put(&mut out.frame, 0x18, i64::from(unit_lm));
        for idx in 0..inp.city_count.max(0) as usize {
            put(&mut out.frame, 0x134, idx as i64);
            let Some(city) = self.cities.get(idx).cloned() else {
                continue;
            };
            if city.city_id == 0 || !city.lies_by(u.y) {
                continue;
            }
            let owner = i32::from(city.owner as u8 as i8);
            put(&mut out.frame, 0x74, i64::from(owner));
            if owner != me {
                continue;
            }
            let (cx, cy) = (i32::from(city.x), i32::from(city.y));
            let mut score = self.step_distance((ux, uy), (cx, cy));
            put(&mut out.frame, 0x6c, i64::from(score));
            if score < 8 {
                continue;
            }
            let lm = sites.landmass(cx, cy, 0) as i32;
            put(&mut out.frame, 0x174, i64::from(lm));
            if lm == unit_lm {
                continue;
            }
            let counter = inp.counters.get(lm.max(0) as usize).copied().unwrap_or(0);
            if counter == 4 {
                continue;
            }
            let reach = if inp.own_dist == 0 {
                self.zero_aware_share_water(inp.own_slot, idx)
            } else {
                self.touches_water(idx, inp.body as u8)
            };
            if !reach {
                continue;
            }
            if (1u32 << (counter & 31)) & inp.mask == 0 {
                score <<= 1;
                put(&mut out.frame, 0x6c, i64::from(score));
            }
            if best > score {
                best = score;
                put(&mut out.frame, 0x34, i64::from(best));
                self.units[unit].orders = 0x0c;
                self.units[unit].goto = Some((city.x, city.y));
                out.mission_write = Some(0x35);
                out.goto_calls.push((cx, cy));
            }
        }
        put(&mut out.frame, 0x134, i64::from(inp.city_count.max(0)));
        out
    }
}

/// What the exploration targets read from the unit AI's frame and tables.
#[derive(Debug, Clone)]
pub struct ExploreInputs {
    /// The own-city distance `-0x38`, slot `-0x3c` and the unit's water body `-0xfc`.
    pub own_dist: i32,
    pub own_slot: i32,
    pub body: i32,
    /// The unit's mission byte `+0xe`.
    pub mission: i32,
    /// The landmass records' water-body sets (`0x61bcaf + 40 * landmass`) and words `0x61bcaa`.
    pub water: Vec<Vec<u8>>,
    pub lm_cities: Vec<i32>,
    /// The civ's city counts per landmass `0x5f6e70 + 3348 * me + landmass`.
    pub cities_by_lm: Vec<u8>,
}

/// What the exploration targets answer and do.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Explore {
    /// The only exit: `515af3`.
    pub stop: &'static str,
    /// Every frame local written (final values).
    pub frame: BTreeMap<u32, u32>,
    /// The mission byte written by the last coast go-to, reported.
    pub mission_write: Option<u8>,
    /// The destinations given to `0x505b1f` by each coast go-to: `(mission, x, y)`.
    pub goto_calls: Vec<(u8, i32, i32)>,
}

impl WorldState {
    /// The exploration targets (`0x5156f5`..`0x515af3`); see the module documentation.
    pub fn ferry_explore(
        &mut self,
        rules: &Rules,
        unit: usize,
        inp: &ExploreInputs,
        rand: &mut Draw,
    ) -> Explore {
        let mut out = Explore {
            stop: "515af3",
            frame: BTreeMap::new(),
            mission_write: None,
            goto_calls: Vec::new(),
        };
        let Some(u) = self.units.get(unit).filter(|u| u.id != 0).cloned() else {
            return out;
        };
        let (ux, uy) = (i32::from(u.x), i32::from(u.y));
        let hold = rules.unit_hold(usize::from(u.type_id)).unwrap_or(0) as u8 as i8;
        let sites = SiteMap::of_the_ai(self, rules).held();
        let (width, height) = (sites.width, sites.height);
        let cities_here = |lm: i32| {
            inp.cities_by_lm
                .get(lm.max(0) as usize)
                .copied()
                .unwrap_or(0)
        };
        let reach = |this: &Self, lm: i32| -> bool {
            if inp.own_dist == 0 {
                this.city_reaches_landmass(&sites, inp.own_slot, lm, &inp.water)
            } else {
                landmass_water(&inp.water, lm, inp.body)
            }
        };
        if u.orders as i8 != 0x0c && hold != 0 {
            let (mut x, y);
            if inp.mission == 0x56 {
                (x, y) = u
                    .goto
                    .map_or((-1, -1), |(gx, gy)| (i32::from(gx), i32::from(gy)));
                put(&mut out.frame, 0x17c, i64::from(x));
                put(&mut out.frame, 0x70, i64::from(y));
            } else {
                y = crate::several_maps::row_on(
                    crate::several_maps::map_of(u.y),
                    rand(0, height - 1) as u16,
                )
                .into();
                put(&mut out.frame, 0x70, i64::from(y));
                x = rand(0, width - 1);
                put(&mut out.frame, 0x17c, i64::from(x));
                if x & 1 != 0 {
                    x -= 1;
                    put(&mut out.frame, 0x17c, i64::from(x));
                }
                if y & 1 != 0 {
                    x += 1;
                    put(&mut out.frame, 0x17c, i64::from(x));
                }
            }
            let lm = Self::tile_landmass_or_none(&sites, x, y);
            put(&mut out.frame, 0x174, i64::from(lm));
            let unit_lm = Self::tile_landmass_or_none(&sites, ux, uy);
            put(&mut out.frame, 0x18, i64::from(unit_lm));
            if lm > 0
                && lm < 255
                && inp.lm_cities.get(lm as usize).copied().unwrap_or(0) > 0x10
                && unit_lm != lm
                && cities_here(lm) == 0
            {
                put(&mut out.frame, 0xc0, 1);
                if !reach(self, lm) {
                    put(&mut out.frame, 0xc0, 0);
                } else {
                    self.coast_goto_logged(rules, unit, 0x56, x, y, &mut out);
                }
            }
        }
        // The orders are read again: the first target's go-to may have set them.
        if self.units[unit].orders as i8 != 0x0c {
            let mut r = 2;
            while r < 24 {
                put(&mut out.frame, 0x5c, r);
                let idx = rand(0, 7);
                put(&mut out.frame, 0x78, i64::from(idx));
                let (dx, dy) = RING[idx as usize];
                let x = self.wrap_x(dx * r as i32 + ux);
                let y = dy * r as i32 + uy;
                put(&mut out.frame, 0x17c, i64::from(x));
                put(&mut out.frame, 0x70, i64::from(y));
                r += 1;
                let row = crate::several_maps::own_row(height, y);
                if !sites.inside(x, y) || row < 2 || height - 3 < row || sites.is_ocean(x, y, 0) {
                    continue;
                }
                let anywhere = rules.unit_advanced_flags(usize::from(u.type_id)) & 0x10 != 0;
                if !(anywhere || !sites.site_c(x, y, 0)) {
                    continue;
                }
                let lm = sites.landmass(x, y, 0) as i32;
                put(&mut out.frame, 0x174, i64::from(lm));
                if cities_here(lm) != 0 || !reach(self, lm) {
                    continue;
                }
                self.coast_goto_logged(rules, unit, 0x36, x, y, &mut out);
            }
            put(&mut out.frame, 0x5c, r);
        }
        out
    }

    fn coast_goto_logged(
        &mut self,
        rules: &Rules,
        unit: usize,
        arg: u8,
        x: i32,
        y: i32,
        out: &mut Explore,
    ) {
        let done = self.coast_goto(rules, unit, arg, x, y);
        out.mission_write = Some(done.byte_e);
        out.goto_calls.push((arg, done.target.0, done.target.1));
    }
}

/// What the type-9 hunt reads from the unit AI's frame and tables.
#[derive(Debug, Clone)]
pub struct PartisanInputs {
    /// The unit's type id `-0x104`, the landmass-like value `-0xfc` and the found flag `-0xa0`.
    pub type_id: i32,
    pub landmass: i32,
    pub found: i32,
    /// The unit count word `0x607666`.
    pub unit_count: i32,
    /// Units on another map (record word `+4`) and each unit's seen-by byte `+0xb`, by slot.
    pub other_map: Vec<usize>,
    pub visible: BTreeMap<usize, u8>,
}

/// What the type-9 hunt answers and does.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PartisanScan {
    /// The exit: `51b1b6` (a target found) or `515f49`.
    pub stop: &'static str,
    /// Every frame local written (final values).
    pub frame: BTreeMap<u32, u32>,
    /// The mission byte `0x50` written by `0x505b1f`, reported.
    pub mission_write: Option<u8>,
    /// The destination `0x505b1f(unit, 0x50, x, y)` issued.
    pub goto_calls: Vec<(i32, i32)>,
}

impl WorldState {
    /// The type-9 hunt (`0x515d07`..`0x515f49`); see the module documentation.
    pub fn ferry_partisan_scan(
        &mut self,
        rules: &Rules,
        unit: usize,
        inp: &PartisanInputs,
    ) -> PartisanScan {
        let mut out = PartisanScan {
            stop: "515f49",
            frame: BTreeMap::new(),
            mission_write: None,
            goto_calls: Vec::new(),
        };
        let Some(u) = self.units.get(unit).filter(|u| u.id != 0).cloned() else {
            return out;
        };
        if inp.type_id != 9 {
            return out;
        }
        let me = usize::from(u.owner & 0x0F) & 7;
        let sites = SiteMap::from_world(self);
        let mut found = inp.found;
        put(&mut out.frame, 0x94, unit as i64);
        let mut slot = 0i32;
        while inp.unit_count > slot {
            put(&mut out.frame, 0x168, i64::from(slot));
            let idx = slot as usize;
            slot += 1;
            let Some(e) = self.units.get(idx).filter(|e| e.id != 0).cloned() else {
                continue;
            };
            if inp.other_map.contains(&idx) {
                continue;
            }
            if (rules.unit_role(usize::from(e.type_id)).unwrap_or(0) as i8) < 5 {
                continue;
            }
            let owner = i32::from(e.owner as i8);
            put(&mut out.frame, 0x74, i64::from(owner));
            if owner == me as i32 {
                continue;
            }
            if self.diplomacy[me][owner as usize & 7] & 6 != 0 {
                continue;
            }
            if self.air_distance((u.x, u.y), (e.x, e.y)) > 3 {
                continue;
            }
            let seen = u32::from(inp.visible.get(&idx).copied().unwrap_or(0xff));
            if seen & (1u32 << (me as u32 & 31)) == 0 && owner != me as i32 {
                continue;
            }
            if sites.landmass(i32::from(e.x), i32::from(e.y), 0) as i32 != inp.landmass {
                continue;
            }
            self.units[unit].orders = 0x0c;
            self.units[unit].goto = Some((e.x, e.y));
            out.mission_write = Some(0x50);
            out.goto_calls.push((i32::from(e.x), i32::from(e.y)));
            found = 1;
            put(&mut out.frame, 0xa0, 1);
            break;
        }
        put(&mut out.frame, 0x168, unit as i64);
        if found != 0 {
            out.stop = "51b1b6";
        }
        out
    }
}

/// What the type-9 step reads from the unit AI's frame and tables.
#[derive(Debug, Clone)]
pub struct PartisanStepInputs {
    /// The type id `-0x104` and the nearest city `-0x134`.
    pub type_id: i32,
    pub city: i32,
    /// The landing table's row of the active map (`0x66f8c6 + 24 * terrain`).
    pub landing: [i8; 16],
}

/// What the type-9 step answers and does.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PartisanStep {
    /// The exit: `51b1b1` (a step chosen) or `5161da`.
    pub stop: &'static str,
    /// Every frame local written (final values).
    pub frame: BTreeMap<u32, u32>,
    /// The mission byte `+0xe` written (`0x70`), reported.
    pub mission_write: Option<u8>,
}

impl WorldState {
    /// The type-9 step (`0x515f49`..`0x5161da`); see the module documentation.
    pub fn ferry_partisan_step(
        &self,
        rules: &Rules,
        unit: usize,
        inp: &PartisanStepInputs,
    ) -> PartisanStep {
        let mut out = PartisanStep {
            stop: "5161da",
            frame: BTreeMap::new(),
            mission_write: None,
        };
        let Some(u) = self.units.get(unit).filter(|u| u.id != 0) else {
            return out;
        };
        if inp.type_id != 9 || inp.city < 0 {
            return out;
        }
        let me = usize::from(u.owner & 0x0F) & 7;
        // A slot past the table reads the native table's zeroed record.
        let (cx, cy, owner) = self.cities.get(inp.city as usize).map_or((0, 0, 0), |c| {
            (i32::from(c.x), i32::from(c.y), i32::from(c.owner as u8))
        });
        if u32::from(self.human_mask) >> (owner as u32 & 31) & 1 == 0 {
            return out;
        }
        if self.diplomacy[me][owner as usize & 7] & 6 != 0 {
            return out;
        }
        let (ux, uy) = (i32::from(u.x), i32::from(u.y));
        let mut sites = SiteMap::from_world(self);
        sites.landing = [inp.landing; 4];
        let anywhere = rules.unit_advanced_flags(usize::from(u.type_id)) & 0x10 != 0;
        let reach = self.step_distance((ux, uy), (cx, cy));
        put(&mut out.frame, 0x6c, i64::from(reach));
        let mut answer = -1i64;
        put(&mut out.frame, 0x160, answer);
        let mut k = 0usize;
        while k < 8 {
            put(&mut out.frame, 0x5c, k as i64);
            let (dx, dy) = RING[k];
            let (x, y) = (self.wrap_x(dx + ux), dy + uy);
            put(&mut out.frame, 0x17c, i64::from(x));
            put(&mut out.frame, 0x70, i64::from(y));
            if !sites.inside(x, y)
                || sites.unit_owner(x, y, 0) >= 0
                || !(anywhere || !sites.site_c(x, y, 0))
            {
                k += 1;
                continue;
            }
            if sites.city_owner(x, y, 0) >= 0 {
                answer = -1;
                put(&mut out.frame, 0x160, answer);
                break;
            }
            if self.step_distance((x, y), (cx, cy)) > reach {
                k += 1;
                continue;
            }
            if sites.record(x, y, 0)[1] & 0x5c != 0 {
                answer = k as i64;
                put(&mut out.frame, 0x160, answer);
            }
            k += 1;
        }
        if k >= 8 {
            put(&mut out.frame, 0x5c, 8);
        }
        if answer >= 0 {
            out.mission_write = Some(0x70);
            put(&mut out.frame, 0xc4, answer);
            out.stop = "51b1b1";
        }
        out
    }
}

#[cfg(test)]
mod tests {
    //! The replay of `docs/evidence/ai-ferry-foreign-vectors.txt`.
    use super::super::recorded;
    use super::*;
    use crate::ai_ferry::ring::tests::{frame_of, num, nums, ring_world};

    #[test]
    fn native_ferry_foreign_vectors() {
        let base = crate::boot(&crate::tests_support::synthetic_save(), 1);
        let (mut calls, mut seen) = (0usize, BTreeMap::<String, usize>::new());
        for line in include_str!("../../../../docs/evidence/ai-ferry-foreign-vectors.txt")
            .lines()
            .filter(|l| !l.starts_with('#') && !l.is_empty())
        {
            let (case, outcome) = line.split_once(" -> ").unwrap();
            let f: Vec<&str> = case.split_whitespace().collect();
            assert_eq!(f.len(), 7, "{}", &line[..60.min(line.len())]);
            let g: Vec<&str> = f[0].split(',').collect();
            assert_eq!(g.len(), 10, "{}", f[0]);
            let mut w = ring_world(&base, f[2], f[3], f[4], f[5]);
            for slot in f[1].split('/').filter(|s| *s != "-") {
                w.cities[slot.parse::<usize>().unwrap()].map_id = 1;
            }
            w.human_mask = num(g[5]) as u8;
            let mover = nums(f[3].split('+').next().unwrap())[0] as usize;
            w.units[mover].work = u8::from_str_radix(g[6], 16).unwrap();
            let (gx, gy) = (num(g[8]), num(g[9]));
            w.units[mover].goto = (gx >= 0 && gy >= 0).then_some((gx as u16, gy as u16));
            let water: Vec<Vec<u8>> = f[6]
                .split(',')
                .map(|r| {
                    (0..3)
                        .map(|i| u8::from_str_radix(&r[2 * i..2 * i + 2], 16).unwrap())
                        .collect()
                })
                .collect();
            let inp = ForeignPickInputs {
                mask: num(g[0]) as u32,
                own_dist: num(g[1]) as i32,
                own_slot: num(g[2]) as i32,
                body: num(g[3]) as i32,
                city_count: w.cities.len() as i32,
                active: num(g[4]) as i32,
                water,
            };
            let initial_mission = num(g[7]);
            let got = w.ferry_foreign_pick(mover, &inp);
            let want: Vec<&str> = outcome.split_whitespace().collect();
            let short = &line[..line.len().min(200)];
            assert_eq!(got.stop, want[0], "stop\n{short}");
            assert_eq!(got.frame, frame_of(want[1]), "frame\n{short}");
            let after: Vec<i64> = want[2].split(',').map(num).collect();
            assert_eq!(
                i64::from(w.units[mover].orders),
                after[1],
                "orders\n{short}"
            );
            let mission = got.mission_write.map_or(initial_mission, i64::from);
            assert_eq!(mission, after[2], "mission\n{short}");
            let want_goto =
                (after[3] >= 0 && after[4] >= 0).then_some((after[3] as u16, after[4] as u16));
            assert_eq!(w.units[mover].goto, want_goto, "goto\n{short}");
            let got_calls = if got.goto_calls.is_empty() {
                "-".to_string()
            } else {
                got.goto_calls
                    .iter()
                    .map(|&(x, y)| format!("goto:{mover}:52:{x}:{y}"))
                    .collect::<Vec<_>>()
                    .join("+")
            };
            assert_eq!(got_calls, want[3], "calls\n{short}");
            calls += got.goto_calls.len();
            *seen.entry(got.stop.to_string()).or_default() += 1;
        }
        assert_eq!((seen.get("514eaa").copied(), calls), (Some(2000), 263));
    }

    #[test]
    fn native_ferry_trade_vectors() {
        use crate::ai_ferry::ring::tests::types_field;
        let base = crate::boot(&crate::tests_support::synthetic_save(), 1);
        let (mut calls, mut seen) = (0usize, BTreeMap::<String, usize>::new());
        for line in include_str!("../../../../docs/evidence/ai-ferry-trade-vectors.txt")
            .lines()
            .filter(|l| !l.starts_with('#') && !l.is_empty())
        {
            let (case, outcome) = line.split_once(" -> ").unwrap();
            let f: Vec<&str> = case.split_whitespace().collect();
            assert_eq!(f.len(), 10, "{}", &line[..60.min(line.len())]);
            let g: Vec<i64> = nums(f[0]);
            let mut w = ring_world(&base, f[1], f[2], f[3], f[4]);
            w.human_mask = g[5] as u8;
            if let Some(c) = w.cities.get_mut(1) {
                c.map_id = g[7] as u16;
            }
            for (i, t) in f[7].split(',').filter(|t| *t != "-").enumerate() {
                w.cities[1 + i].route_trade = t.parse().unwrap();
            }
            for (i, r) in f[8].split(',').enumerate() {
                w.ai_state.power_ranks[i] = r.parse().unwrap();
            }
            let mut counts = [0i32; 8];
            for (i, c) in f[9].split(',').enumerate() {
                counts[i] = c.parse().unwrap();
            }
            let water: Vec<Vec<u8>> = f[5]
                .split(',')
                .map(|r| {
                    (0..3)
                        .map(|i| u8::from_str_radix(&r[2 * i..2 * i + 2], 16).unwrap())
                        .collect()
                })
                .collect();
            let (rules, _) = types_field(f[6]);
            let mover = nums(f[2].split('+').next().unwrap())[0] as usize;
            w.units[mover].orders = g[6] as u8;
            w.units[mover].goto = None;
            let inp = TradePickInputs {
                mask: g[0] as u32,
                own_dist: g[1] as i32,
                own_slot: g[2] as i32,
                body: g[3] as i32,
                stale: g[4] as i32,
                city_count: w.cities.len() as i32,
                water,
                counts,
            };
            let got = w.ferry_trade_pick(&rules, mover, &inp);
            let want: Vec<&str> = outcome.split_whitespace().collect();
            let short = &line[..line.len().min(200)];
            assert_eq!(got.stop, want[0], "stop\n{short}");
            assert_eq!(got.frame, frame_of(want[1]), "frame\n{short}");
            let after: Vec<i64> = want[2].split(',').map(num).collect();
            assert_eq!(
                i64::from(w.units[mover].orders),
                after[0],
                "orders\n{short}"
            );
            let mission = got.mission_write.map_or(0, i64::from);
            assert_eq!(mission, after[1], "mission\n{short}");
            let want_goto =
                (after[2] >= 0 && after[3] >= 0).then_some((after[2] as u16, after[3] as u16));
            assert_eq!(
                w.units[mover].goto, want_goto,
                "goto
{short}"
            );
            let got_calls = if got.goto_calls.is_empty() {
                "-".to_string()
            } else {
                got.goto_calls
                    .iter()
                    .map(|&(x, y)| format!("goto:{mover}:84:{x}:{y}"))
                    .collect::<Vec<_>>()
                    .join("+")
            };
            assert_eq!(got_calls, want[3], "calls\n{short}");
            calls += got.goto_calls.len();
            *seen.entry(got.stop.to_string()).or_default() += 1;
        }
        assert_eq!((seen.get("51544e").copied(), calls), (Some(2000), 1008));
    }

    #[test]
    fn native_ferry_own_vectors() {
        let base = crate::boot(&crate::tests_support::synthetic_save(), 1);
        let (mut calls, mut seen) = (0usize, BTreeMap::<String, usize>::new());
        for line in include_str!("../../../../docs/evidence/ai-ferry-own-vectors.txt")
            .lines()
            .filter(|l| !l.starts_with('#') && !l.is_empty())
        {
            let (case, outcome) = line.split_once(" -> ").unwrap();
            let f: Vec<&str> = case.split_whitespace().collect();
            assert_eq!(f.len(), 8, "{}", &line[..60.min(line.len())]);
            let g: Vec<i64> = nums(f[0]);
            let mut w = ring_world(&base, f[3], f[4], f[5], f[6]);
            for slot in f[1].split('/').filter(|s| *s != "-") {
                w.cities[slot.parse::<usize>().unwrap()].city_id = 0;
            }
            for slot in f[2].split('/').filter(|s| *s != "-") {
                w.cities[slot.parse::<usize>().unwrap()].map_id = 1;
            }
            w.human_mask = g[4] as u8;
            let counters: Vec<u8> = f[7].split(',').map(|c| c.parse().unwrap()).collect();
            let mover = nums(f[4].split('+').next().unwrap())[0] as usize;
            w.units[mover].orders = g[5] as u8;
            w.units[mover].goto = None;
            let inp = OwnPickInputs {
                mask: g[0] as u32,
                own_dist: g[1] as i32,
                own_slot: g[2] as i32,
                body: g[3] as i32,
                city_count: w.cities.len() as i32,
                counters,
            };
            let got = w.ferry_own_pick(mover, &inp);
            let want: Vec<&str> = outcome.split_whitespace().collect();
            let short = &line[..line.len().min(200)];
            assert_eq!(got.stop, want[0], "stop\n{short}");
            assert_eq!(got.frame, frame_of(want[1]), "frame\n{short}");
            let after: Vec<i64> = want[2].split(',').map(num).collect();
            assert_eq!(
                i64::from(w.units[mover].orders),
                after[0],
                "orders\n{short}"
            );
            assert_eq!(
                got.mission_write.map_or(0, i64::from),
                after[1],
                "mission\n{short}"
            );
            let want_goto =
                (after[2] >= 0 && after[3] >= 0).then_some((after[2] as u16, after[3] as u16));
            assert_eq!(w.units[mover].goto, want_goto, "goto\n{short}");
            let got_calls = if got.goto_calls.is_empty() {
                "-".to_string()
            } else {
                got.goto_calls
                    .iter()
                    .map(|&(x, y)| format!("goto:{mover}:53:{x}:{y}"))
                    .collect::<Vec<_>>()
                    .join("+")
            };
            assert_eq!(got_calls, want[3], "calls\n{short}");
            calls += got.goto_calls.len();
            *seen.entry(got.stop.to_string()).or_default() += 1;
        }
        assert_eq!((seen.get("5156f5").copied(), calls), (Some(2000), 440));
    }

    #[test]
    fn native_ferry_explore_vectors() {
        let lines = include_str!("../../../../docs/evidence/ai-ferry-explore-vectors.txt").lines();
        let lines = lines.filter(|l| !l.starts_with('#') && !l.is_empty());
        assert_eq!(
            replay_explore(lines.map(|l| (l.to_string(), None))),
            (2000, 793)
        );
    }

    #[test]
    fn native_ferry_explore_with_barred_ground_vectors() {
        let lines = crate::site::barred_ground("target");
        let (count, calls) = replay_explore(lines.map(|(line, bars, _)| (line, Some(bars))));
        assert!(count == 1000 && calls > 200, "{calls}");
    }

    /// `None`: the rules are the line's own, which close the ocean alone.
    fn replay_explore(lines: impl Iterator<Item = (String, Option<u16>)>) -> (usize, usize) {
        use crate::ai_ferry::ring::tests::types_field;
        let base = crate::boot(&crate::tests_support::synthetic_save(), 1);
        let (mut calls, mut seen) = (0usize, BTreeMap::<String, usize>::new());
        let mut count = 0;
        for (line, bars) in lines {
            count += 1;
            let (case, outcome) = line.split_once(" -> ").unwrap();
            let f: Vec<&str> = case.split_whitespace().collect();
            assert_eq!(f.len(), 10, "{}", &line[..60.min(line.len())]);
            let g: Vec<i64> = nums(f[0]);
            let mut w = ring_world(&base, f[1], f[2], f[3], f[4]);
            w.human_mask = g[3] as u8;
            let water: Vec<Vec<u8>> = f[5]
                .split(',')
                .map(|r| {
                    (0..3)
                        .map(|i| u8::from_str_radix(&r[2 * i..2 * i + 2], 16).unwrap())
                        .collect()
                })
                .collect();
            let (rules, _) = types_field(f[6]);
            let rules = match bars {
                Some(bars) => crate::site::barring(rules, bars),
                None => rules,
            };
            let mover = nums(f[2].split('+').next().unwrap())[0] as usize;
            w.units[mover].orders = g[4] as u8;
            w.units[mover].goto = (g[6] >= 0 && g[7] >= 0).then_some((g[6] as u16, g[7] as u16));
            let inp = ExploreInputs {
                own_dist: g[0] as i32,
                own_slot: g[1] as i32,
                body: g[2] as i32,
                mission: g[5] as i32,
                water,
                lm_cities: {
                    let mut v = vec![0i32; 256];
                    for p in f[7].split(',').filter(|p| !p.is_empty()) {
                        let (lm, w) = p.split_once(':').unwrap();
                        v[lm.parse::<usize>().unwrap()] = w.parse().unwrap();
                    }
                    v
                },
                cities_by_lm: nums(f[8]).iter().map(|&v| v as u8).collect(),
            };
            let draws: Vec<i32> = nums(f[9]).iter().map(|&v| v as i32).collect();
            let got = w.ferry_explore(&rules, mover, &inp, &mut recorded(&draws));
            let want: Vec<&str> = outcome.split_whitespace().collect();
            let short = &line[..line.len().min(200)];
            assert_eq!(got.stop, want[0], "stop\n{short}");
            assert_eq!(got.frame, frame_of(want[1]), "frame\n{short}");
            let after: Vec<i64> = want[2].split(',').map(num).collect();
            assert_eq!(
                i64::from(w.units[mover].orders),
                after[0],
                "orders\n{short}"
            );
            assert_eq!(
                got.mission_write.map_or(g[5], i64::from),
                after[1],
                "mission\n{short}"
            );
            let want_goto =
                (after[2] >= 0 && after[3] >= 0).then_some((after[2] as u16, after[3] as u16));
            assert_eq!(w.units[mover].goto, want_goto, "goto\n{short}");
            let want_calls: Vec<String> = want[3]
                .split('+')
                .filter(|p| p.starts_with("goto:"))
                .map(str::to_string)
                .collect();
            let got_calls: Vec<String> = got
                .goto_calls
                .iter()
                .map(|&(a, x, y)| format!("goto:{mover}:{a}:{x}:{y}"))
                .collect();
            assert_eq!(got_calls, want_calls, "calls\n{short}");
            calls += got_calls.len();
            *seen.entry(got.stop.to_string()).or_default() += 1;
        }
        assert_eq!(seen["515af3"], count);
        (count, calls)
    }

    #[test]
    fn native_ferry_partisan_vectors() {
        use crate::ai_ferry::ring::tests::types_field;
        let base = crate::boot(&crate::tests_support::synthetic_save(), 1);
        let (mut calls, mut seen) = (0usize, BTreeMap::<String, usize>::new());
        for line in include_str!("../../../../docs/evidence/ai-ferry-partisan-vectors.txt")
            .lines()
            .filter(|l| !l.starts_with('#') && !l.is_empty())
        {
            let (case, outcome) = line.split_once(" -> ").unwrap();
            let f: Vec<&str> = case.split_whitespace().collect();
            assert_eq!(f.len(), 9, "{}", &line[..60.min(line.len())]);
            let g: Vec<i64> = nums(f[0]);
            let mut w = ring_world(&base, f[4], f[5], f[6], f[7]);
            w.human_mask = g[3] as u8;
            let slots: Vec<usize> = f[5].split('+').map(|u| nums(u)[0] as usize).collect();
            for slot in f[1].split('/').filter(|s| *s != "-") {
                w.units[slot.parse::<usize>().unwrap()].id = 0;
            }
            let other_map: Vec<usize> = f[2]
                .split('/')
                .filter(|s| *s != "-")
                .map(|s| s.parse().unwrap())
                .collect();
            let visible: BTreeMap<usize, u8> = f[3]
                .split(',')
                .enumerate()
                .map(|(i, v)| (slots[i], u8::from_str_radix(v, 16).unwrap()))
                .collect();
            let (rules, _) = types_field(f[8]);
            let mover = slots[0];
            w.units[mover].goto = None;
            let inp = PartisanInputs {
                type_id: g[0] as i32,
                landmass: g[1] as i32,
                found: g[2] as i32,
                unit_count: w.units.len() as i32,
                other_map,
                visible,
            };
            let got = w.ferry_partisan_scan(&rules, mover, &inp);
            let want: Vec<&str> = outcome.split_whitespace().collect();
            let short = &line[..line.len().min(200)];
            assert_eq!(got.stop, want[0], "stop\n{short}");
            assert_eq!(got.frame, frame_of(want[1]), "frame\n{short}");
            let after: Vec<i64> = want[2].split(',').map(num).collect();
            assert_eq!(
                i64::from(w.units[mover].orders),
                after[0],
                "orders\n{short}"
            );
            assert_eq!(
                got.mission_write.map_or(0, i64::from),
                after[1],
                "mission\n{short}"
            );
            let want_goto =
                (after[2] >= 0 && after[3] >= 0).then_some((after[2] as u16, after[3] as u16));
            assert_eq!(w.units[mover].goto, want_goto, "goto\n{short}");
            let got_calls = if got.goto_calls.is_empty() {
                "-".to_string()
            } else {
                got.goto_calls
                    .iter()
                    .map(|&(x, y)| format!("goto:{mover}:80:{x}:{y}"))
                    .collect::<Vec<_>>()
                    .join("+")
            };
            assert_eq!(got_calls, want[3], "calls\n{short}");
            calls += got.goto_calls.len();
            *seen.entry(got.stop.to_string()).or_default() += 1;
        }
        assert_eq!(
            (
                seen.get("515f49").copied(),
                seen.get("51b1b6").copied(),
                calls
            ),
            (Some(1550), Some(450), 56)
        );
    }

    #[test]
    fn native_ferry_hunt_vectors() {
        use crate::ai_ferry::ring::tests::types_field;
        let base = crate::boot(&crate::tests_support::synthetic_save(), 1);
        let mut seen = BTreeMap::<String, usize>::new();
        for line in include_str!("../../../../docs/evidence/ai-ferry-hunt-vectors.txt")
            .lines()
            .filter(|l| !l.starts_with('#') && !l.is_empty())
        {
            let (case, outcome) = line.split_once(" -> ").unwrap();
            let f: Vec<&str> = case.split_whitespace().collect();
            assert_eq!(f.len(), 6, "{}", &line[..60.min(line.len())]);
            let g: Vec<i64> = nums(f[0]);
            let mut w = ring_world(&base, f[1], f[2], f[3], f[4]);
            w.human_mask = g[2] as u8;
            let (rules, landing) = types_field(f[5]);
            let mover = nums(f[2].split('+').next().unwrap())[0] as usize;
            let inp = PartisanStepInputs {
                type_id: g[0] as i32,
                city: g[1] as i32,
                landing,
            };
            let got = w.ferry_partisan_step(&rules, mover, &inp);
            let want: Vec<&str> = outcome.split_whitespace().collect();
            let short = &line[..line.len().min(200)];
            assert_eq!(got.stop, want[0], "stop\n{short}");
            assert_eq!(got.frame, frame_of(want[1]), "frame\n{short}");
            assert_eq!(
                got.mission_write.map_or(0, i64::from),
                num(want[2]),
                "mission\n{short}"
            );
            *seen.entry(got.stop.to_string()).or_default() += 1;
        }
        assert_eq!(
            (seen.get("5161da").copied(), seen.get("51b1b1").copied()),
            (Some(1551), Some(449))
        );
    }
}
