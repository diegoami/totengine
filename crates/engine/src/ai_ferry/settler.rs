//! The unit AI's settler section (`0x5161da`..) (#114), from the unpatched `civ2.bak` routines executed by
//! the `tools/ai_settler_*_check.py` probes (evidence README §The settler section).
//!
//! * **the site look** (`0x5161da`..`0x51696c`, [`WorldState::settler_site`]): a settler (frame `-0x154`
//!   set, or role 1) of a civ that knows advance `0x12` (`0x49c820`) standing at an own-city distance
//!   above 0 whose own city is the nearest one, with `-0xb8` clear, on a tile that is no owned
//!   fortress-and-city (`0x5704a5`) and no ocean, looks at its eight neighbours: a fortress without a
//!   city (flag byte `& 0x42 == 0x40`) or a city ends the look; ocean and landing-table "-2" tiles are
//!   counted (more than 3 ends it) and mark the side they lie on (`-0xb4` north, `-0x114` south,
//!   `-0x24` west, `-0x48` east); a tile held by the AI-slot table `0x479509(me, x, y, map, 1)` ends
//!   it. `-0xf0` is 1 for a flag-byte bit `0x10` at own distance 2..3; the five tiles two rows up and
//!   down and two columns left and right raise a free side to 2; two opposite marked sides with a
//!   free third set `-0xf0 = 2`; the plan-slot note `0x479afc(me, x, y, map, 0x15, (-0x80 <= 3) +
//!   -0xf0)` (without `-0x154`) or `(.., 1, 2)` follows. Every early exit lands at `0x51696c`.
//!
//! * **the found-aboard orders** (`0x51696c`..`0x516a6e`, [`WorldState::settler_found_aboard`]): a unit
//!   standing on a landing-table "-2" tile (`0x5706e4`; a land unit aboard a ship) whose flag byte
//!   has a bit of `0x34`, of a type whose advanced byte (`+0x24`) has bit `0x10` and that is the type
//!   id 1 or has role 5 with advanced bit `0x20`, gets orders `0x08` (found a city) and the mission
//!   byte `+0xe = 0x2a` (exit `0x51b175`); anything else goes on at `0x516a6e`.
//!
//! * **the multi-map transit block** (`0x516a6e`..`0x516d97`, [`WorldState::settler_maps`]): the
//!   engine has one map, so the map-link table (`0x5f5380`, count `0x5f5a94`) is empty, and with it
//!   the transit routines `0x57393c`, `0x573c1f`, `0x573e89`, `0x574505` and `0x5743e3` answer "no
//!   route": the block falls through to `0x516d97` without touching the unit, except that a unit of
//!   a type whose map word (`+0x20`) is not 0 and whose orders are not go-to asks `0x5743e3(unit,
//!   6)`, whose answer -1 is stored in `-0x34`. (`tools/ai_settler_maps_check.py` runs the routines
//!   natively over an empty table; a world with map links is outside this port.)
//!
//! * **the job-search gate** (`0x516d97`..`0x517000`, [`WorldState::settler_job_gate`]): a unit whose
//!   type map mask (`0x5f471c`, nibble `map`) allows its map reads its tile's flag byte into `-0x10`;
//!   off a "-2" landing tile, at an own-city distance 2..5 of the nearest city and with no flag bit of
//!   `0x82` it asks the job planner `0x573090(unit, 0x572f47(unit, 1))` for a job, stored in
//!   `-0xc8`. Over an empty map-link table (the engine's one map) `0x572f47` answers 0 and so does
//!   the planner: the block ends at `0x517000` with the unit untouched.
//!
//! **Not wired.**

use super::AiSlot;
use crate::placement::diamond_distance;
use crate::site::SiteMap;
use crate::WorldState;
use std::collections::BTreeMap;
use tot_kit::Rules;

fn put(f: &mut BTreeMap<u32, u32>, off: u32, v: i64) {
    f.insert(off, v as i32 as u32);
}

/// What the site look reads from the unit AI's frame and tables.
#[derive(Debug, Clone)]
pub struct SettlerSiteInputs {
    /// The frame locals `-0x154`, the role `-0xe0`, the own-city distance `-0x38` and slot `-0x3c`, the
    /// nearest city `-0x84`, `-0xb8` and the unit's map `-0x10c`.
    pub f154: i32,
    pub role: i32,
    pub own_dist: i32,
    pub own_slot: i32,
    pub nearest: i32,
    pub b8: i32,
    pub map: i32,
    /// The landing table's row of the active map (`0x66f8c6 + 24 * terrain`).
    pub landing: [i8; 16],
    /// The civ's 48-entry AI slot table (`0x5f73b2`).
    pub ai_slots: Vec<AiSlot>,
}

/// What the site look answers.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SettlerSite {
    /// The only exit: `51696c`.
    pub stop: &'static str,
    /// Every frame local written (final values).
    pub frame: BTreeMap<u32, u32>,
    /// The plan note `0x479afc(me, x, y, map, kind, value)`.
    pub plan: Option<(i32, i32, i32, i32, i32, i32)>,
}

impl WorldState {
    /// The settler's site look (`0x5161da`..`0x51696c`); see the module documentation.
    pub fn settler_site(
        &self,
        _rules: &Rules,
        unit: usize,
        inp: &SettlerSiteInputs,
    ) -> SettlerSite {
        let mut out = SettlerSite {
            stop: "51696c",
            frame: BTreeMap::new(),
            plan: None,
        };
        let Some(u) = self.units.get(unit).filter(|u| u.id != 0) else {
            return out;
        };
        let me = u.owner & 0x0F;
        let (ux, uy) = (i32::from(u.x), i32::from(u.y));
        put(&mut out.frame, 0xf0, 0);
        if inp.f154 == 0 && inp.role != 1 {
            return out;
        }
        if !self.knows_advance_native(me, 0x12) {
            return out;
        }
        put(&mut out.frame, 0x80, i64::from(inp.own_dist));
        let mut near = inp.own_dist;
        if inp.own_slot >= 0 {
            put(&mut out.frame, 0x134, i64::from(inp.own_slot));
            let (cx, cy) = self
                .cities
                .get(inp.own_slot as usize)
                .map_or((0, 0), |c| (c.x, c.y));
            near = self.air_distance((u.x, u.y), (cx, cy));
            put(&mut out.frame, 0x80, i64::from(near));
        }
        if inp.own_dist == 0 || inp.own_slot != inp.nearest || inp.b8 != 0 {
            return out;
        }
        let mut sites = SiteMap::from_world(self);
        sites.landing = [inp.landing; 4];
        // `0x5704a5`: the owner of a fortress-and-city tile, else -1.
        let owned = if sites.record(ux, uy, 0)[1] & 0x42 == 0x42 {
            sites.owner(ux, uy, 0)
        } else {
            -1
        };
        if owned >= 0 || sites.is_ocean(ux, uy, 0) {
            return out;
        }
        for off in [0x04, 0x114, 0xb4, 0x48, 0x24] {
            put(&mut out.frame, off, 0);
        }
        let (mut count, mut north, mut south, mut west, mut east) = (0i64, 0i64, 0i64, 0i64, 0i64);
        let blocked = |x: i32, y: i32| -> bool {
            sites.is_ocean(x, y, 0)
                || sites.record(x, y, 0)[1] & 0x42 == 0x40
                || sites.site_c(x, y, 0)
        };
        for k in 0..8usize {
            put(&mut out.frame, 0x5c, k as i64);
            let (dx, dy) = super::ring::RING[k];
            let (x, y) = (self.wrap_x(dx + ux), dy + uy);
            put(&mut out.frame, 0x17c, i64::from(x));
            put(&mut out.frame, 0x70, i64::from(y));
            if !sites.inside(x, y) {
                continue;
            }
            if sites.record(x, y, 0)[1] & 0x42 == 0x40 || sites.city_owner(x, y, 0) >= 0 {
                return out;
            }
            if sites.is_ocean(x, y, 0) || sites.site_c(x, y, 0) {
                count += 1;
                put(&mut out.frame, 0x04, count);
                if count > 3 {
                    return out;
                }
                if dy < 0 {
                    north = 1;
                    put(&mut out.frame, 0xb4, 1);
                }
                if dy > 0 {
                    south = 1;
                    put(&mut out.frame, 0x114, 1);
                }
                if dx < 0 {
                    west = 1;
                    put(&mut out.frame, 0x24, 1);
                }
                if dx > 0 {
                    east = 1;
                    put(&mut out.frame, 0x48, 1);
                }
            }
            if Self::ai_slot_value(i32::from(me), x, y, inp.map, 1, &inp.ai_slots) != 0 {
                return out;
            }
        }
        // (`-0x5c` is 8 here; the next loop writes it again.)
        let mut mark = 0i64;
        if sites.record(ux, uy, 0)[1] & 0x10 != 0
            && (2..=3).contains(&inp.own_dist)
            && inp.own_slot == inp.nearest
        {
            mark = 1;
            put(&mut out.frame, 0xf0, 1);
        }
        for k in -2..=2 {
            put(&mut out.frame, 0x5c, i64::from(k));
            let x = self.wrap_x(k + ux);
            put(&mut out.frame, 0x17c, i64::from(x));
            if sites.inside(x, uy - 2) && north == 0 && blocked(x, uy - 2) {
                north = 2;
                put(&mut out.frame, 0xb4, 2);
            }
            if sites.inside(x, uy + 2) && south == 0 && blocked(x, uy + 2) {
                south = 2;
                put(&mut out.frame, 0x114, 2);
            }
        }
        put(&mut out.frame, 0x5c, 3);
        for k in -2..=2 {
            put(&mut out.frame, 0x5c, i64::from(k));
            let y = k + uy;
            put(&mut out.frame, 0x70, i64::from(y));
            let x = self.wrap_x(ux - 2);
            put(&mut out.frame, 0x17c, i64::from(x));
            if sites.inside(x, y) && west == 0 && blocked(x, y) {
                west = 2;
                put(&mut out.frame, 0x24, 2);
            }
            let x = self.wrap_x(ux + 2);
            put(&mut out.frame, 0x17c, i64::from(x));
            if sites.inside(x, y) && east == 0 && blocked(x, y) {
                east = 2;
                put(&mut out.frame, 0x48, 2);
            }
        }
        put(&mut out.frame, 0x5c, 3);
        if south + north >= 2 && (west == 0 || east == 0) {
            mark = 2;
            put(&mut out.frame, 0xf0, 2);
        }
        if east + west >= 2 && (north == 0 || south == 0) {
            mark = 2;
            put(&mut out.frame, 0xf0, 2);
        }
        if mark != 0 {
            let at = (i32::from(me), ux, uy, inp.map);
            out.plan = Some(if inp.f154 == 0 {
                (
                    at.0,
                    at.1,
                    at.2,
                    at.3,
                    0x15,
                    i32::from(near <= 3) + mark as i32,
                )
            } else {
                (at.0, at.1, at.2, at.3, 1, 2)
            });
        }
        out
    }
}

/// What the found-aboard orders answer and do.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SettlerFound {
    /// The exit: `51b175` (orders set) or `516a6e`.
    pub stop: &'static str,
    /// The mission byte `+0xe` written (`0x2a`), reported.
    pub mission_write: Option<u8>,
}

impl WorldState {
    /// The found-aboard orders (`0x51696c`..`0x516a6e`); see the module documentation. `landing`
    /// is the landing table's row of the active map.
    pub fn settler_found_aboard(
        &mut self,
        rules: &Rules,
        unit: usize,
        landing: [i8; 16],
    ) -> SettlerFound {
        let mut out = SettlerFound {
            stop: "516a6e",
            mission_write: None,
        };
        let Some(u) = self.units.get(unit).filter(|u| u.id != 0).cloned() else {
            return out;
        };
        let (ux, uy) = (i32::from(u.x), i32::from(u.y));
        let mut sites = SiteMap::from_world(self);
        sites.landing = [landing; 4];
        let t = usize::from(u.type_id);
        let adv = rules.unit_advanced_flags(t);
        let role = rules.unit_role(t).unwrap_or(0) as i8;
        if sites.site_c(ux, uy, 0)
            && sites.record(ux, uy, 0)[1] & 0x34 != 0
            && adv & 0x10 != 0
            && (t == 1 || (role == 5 && adv & 0x20 != 0))
        {
            self.units[unit].orders = 0x08;
            out.mission_write = Some(0x2a);
            out.stop = "51b175";
        }
        out
    }
}

/// What the multi-map transit block answers.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SettlerMaps {
    /// The only exit: `516d97`.
    pub stop: &'static str,
    /// Every frame local written (final values).
    pub frame: BTreeMap<u32, u32>,
}

impl WorldState {
    /// The multi-map transit block (`0x516a6e`..`0x516d97`) over an empty map-link table; see the
    /// module documentation. `map_word` is the type's word `+0x20`.
    pub fn settler_maps(&self, unit: usize, map_word: i32) -> SettlerMaps {
        let mut out = SettlerMaps {
            stop: "516d97",
            frame: BTreeMap::new(),
        };
        let Some(u) = self.units.get(unit).filter(|u| u.id != 0) else {
            return out;
        };
        if map_word != 0 && u.orders as i8 != 0x0c {
            put(&mut out.frame, 0x34, -1);
        }
        out
    }
}

/// What the job-search gate reads.
#[derive(Debug, Clone)]
pub struct SettlerJobInputs {
    /// The type's map mask word `0x5f471c` and the unit's map `-0x10c`.
    pub type_mask: i32,
    pub map: i32,
    /// The own-city distance `-0x38`, slot `-0x3c` and the nearest city `-0x84`.
    pub own_dist: i32,
    pub own_slot: i32,
    pub nearest: i32,
    /// The landing table's row of the active map.
    pub landing: [i8; 16],
}

/// What the job-search gate answers.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SettlerJob {
    /// The only exit: `517000`.
    pub stop: &'static str,
    /// Every frame local written (final values).
    pub frame: BTreeMap<u32, u32>,
}

impl WorldState {
    /// The job-search gate (`0x516d97`..`0x517000`) over an empty map-link table; see the module
    /// documentation.
    pub fn settler_job_gate(&self, unit: usize, inp: &SettlerJobInputs) -> SettlerJob {
        let mut out = SettlerJob {
            stop: "517000",
            frame: BTreeMap::new(),
        };
        let Some(u) = self.units.get(unit).filter(|u| u.id != 0) else {
            return out;
        };
        if inp.type_mask & (0xf << (inp.map << 2)) == 0 {
            return out;
        }
        let (ux, uy) = (i32::from(u.x), i32::from(u.y));
        let mut sites = SiteMap::from_world(self);
        sites.landing = [inp.landing; 4];
        let flags = sites.record(ux, uy, 0)[1];
        put(&mut out.frame, 0x10, i64::from(flags));
        if sites.site_c(ux, uy, 0)
            || inp.own_dist <= 1
            || inp.own_dist >= 6
            || inp.own_slot != inp.nearest
            || flags & 0x82 != 0
        {
            return out;
        }
        // `0x573090(unit, 0x572f47(unit, 1))`: no map link, no job.
        put(&mut out.frame, 0xc8, 0);
        out
    }
}

/// What the go-to and ferry-request block reads.
#[derive(Debug, Clone)]
pub struct SettlerAskInputs {
    /// The role `-0xe0`, `-0x154`, `-0x128` and `-0xb0` on entry.
    pub role: i32,
    pub f154: i32,
    pub f128: i32,
    pub b0: i32,
    /// The landing table's row of the active map.
    pub landing: [i8; 16],
    /// The unit's go-to destination (`+0x14`/`+0x16`; the engine does not host it).
    pub goto: (i32, i32),
}

/// What the go-to and ferry-request block answers and does.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SettlerAsk {
    /// The exit: `517352` (the next block), `517c24` (the role-0x15 block), `51b15c` or `51b157`.
    pub stop: &'static str,
    /// Every frame local written (final values).
    pub frame: BTreeMap<u32, u32>,
    /// The AI note `0x4796d0(me, x, y, 1, 2, 0)`, as `(me, x, y)`.
    pub note: Option<(i32, i32, i32)>,
    /// The plan-slot request `0x4792e5(me, 0x15, x, y, 0)`, as `(me, x, y)`.
    pub request: Option<(i32, i32, i32)>,
    /// The orders byte written (`+0x11`) and the mission byte (`+0xe`).
    pub orders_write: Option<u8>,
    pub mission_write: Option<i32>,
}

impl WorldState {
    /// The role-5 go-to test and the settler's ferry request (`0x517000`..`0x517352`); see the module
    /// documentation.
    pub fn settler_ask(&self, rules: &Rules, unit: usize, inp: &SettlerAskInputs) -> SettlerAsk {
        let mut out = SettlerAsk {
            stop: "517c24",
            frame: BTreeMap::new(),
            note: None,
            request: None,
            orders_write: None,
            mission_write: None,
        };
        let Some(u) = self.units.get(unit).filter(|u| u.id != 0) else {
            return out;
        };
        let me = i32::from(u.owner & 0x0F);
        let (ux, uy) = (i32::from(u.x), i32::from(u.y));
        let mut sites = SiteMap::from_world(self);
        sites.landing = [inp.landing; 4];
        let goto = inp.goto;
        let mut b0 = inp.b0;
        if inp.role == 5 && u.orders == 0x0c && sites.city_owner(goto.0, goto.1, 0) >= 0 {
            b0 = 1;
            put(&mut out.frame, 0xb0, 1);
        }
        if inp.f154 == 0 || inp.f128 != 0 || b0 != 0 {
            return out;
        }
        if sites.is_ocean(ux, uy, 0) || sites.city_owner(ux, uy, 0) >= 0 {
            return out;
        }
        let mut stacked = self.stack_sum(rules, unit as i32, 2) > 1;
        put(&mut out.frame, 0xc0, i64::from(stacked));
        if !stacked {
            let anywhere = rules.unit_advanced_flags(usize::from(u.type_id)) & 0x10 != 0;
            let mut k = 0usize;
            while k < 8 {
                put(&mut out.frame, 0x5c, k as i64);
                let (dx, dy) = super::ring::RING[k];
                let (x, y) = (self.wrap_x(dx + ux), dy + uy);
                put(&mut out.frame, 0x17c, i64::from(x));
                put(&mut out.frame, 0x70, i64::from(y));
                if sites.inside(x, y)
                    && (anywhere || !sites.site_c(x, y, 0))
                    && sites.unit_owner(x, y, 0) >= 0
                {
                    stacked = true;
                    put(&mut out.frame, 0xc0, 1);
                    break;
                }
                k += 1;
            }
            if !stacked {
                put(&mut out.frame, 0x5c, 8);
            }
        }
        if !stacked {
            out.note = Some((me, ux, uy));
        }
        out.request = Some((me, ux, uy));
        if sites.record(ux, uy, 0)[1] & 0x82 == 0x80 {
            out.orders_write = Some(9);
            out.mission_write = Some(0x70);
            out.stop = "51b15c";
            return out;
        }
        out.stop = "517352";
        if self.human_mask >> me & 1 != 0
            && u.orders == 0x0c
            && sites.inside(goto.0, goto.1)
            && sites.record(goto.0, goto.1, 0)[1] & 0x82 == 0x80
        {
            out.stop = "51b157";
        }
        out
    }
}

/// The terrain table bytes the settler section reads (`0x5d11f0`, 24 bytes a row), for one terrain:
/// `+3`, `+6`, `+7`, `+0xa`, `+0xc` and `+0xd`.
pub type TerrainBytes = [i8; 6];

/// What the terrain-work orders block reads.
#[derive(Debug, Clone)]
pub struct SettlerDestInputs {
    /// The frame locals `-0xf0`, `-0x150`, the own-city distance `-0x38` and slot `-0x3c`, the unit's
    /// terrain `-0x7c`, `-0xf4` and the unit's map `-0x10c`.
    pub f0: i32,
    pub f150: i32,
    pub own_dist: i32,
    pub own_slot: i32,
    pub f7c: i32,
    pub f4: i32,
    pub map: i32,
    /// The unit's flag word (`+6`).
    pub uflags: i32,
    /// The resource seed word `0x6705a8` and the civ's byte `0x5f68bd`.
    pub seed: u16,
    pub civ_byte: i32,
    /// The terrain table rows (11 terrains).
    pub terrain: Vec<TerrainBytes>,
    /// The landing table's row of the active map.
    pub landing: [i8; 16],
    /// The civ's 48-entry AI slot table (`0x5f73b2`).
    pub ai_slots: Vec<AiSlot>,
    /// The work-site block's own reads: the unit's landmass `-0xfc`, the civ's word `0x5f68ae`, the
    /// rotation word `0x607648`, the 60-byte table's first byte per row (`0x606f49`), the landmass
    /// words (`0x61bcaa`, 40 bytes apart) and the civs' city counts per landmass (`0x5f6e70`).
    pub landmass: i32,
    /// The role-0x15 block's locals: the role `-0xe0`, `-0x128`, `-0xb0` and `-0x158`.
    pub role: i32,
    pub f128: i32,
    pub b0: i32,
    pub f158: i32,
    pub civ_word: i32,
    pub rotation: i32,
    pub city_table: [i8; 21],
    pub lm_words: [i16; 256],
    pub counts: [[u8; 256]; 8],
}

/// What the terrain-work orders block answers and does.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SettlerDest {
    /// The exit: `5177f4` (the next block) or `51b152`, `51b14d`, `51b148`, `51b143`, `51b13e`, `51b139`.
    pub stop: &'static str,
    /// Every frame local written (final values).
    pub frame: BTreeMap<u32, u32>,
    /// The orders byte written (`+0x11`) and the mission byte (`+0xe`).
    pub orders_write: Option<u8>,
    pub mission_write: Option<i32>,
}

/// An exit that writes the orders byte and the mission byte.
macro_rules! leave {
    ($out:ident, $stop:expr, $orders:expr, $mission:expr) => {{
        $out.stop = $stop;
        $out.orders_write = Some($orders);
        $out.mission_write = Some($mission);
    }};
}

/// The `0x547f75` water-source offsets.
const WATER: [(i32, i32); 5] = [(1, -1), (1, 1), (-1, 1), (-1, -1), (0, 0)];

impl WorldState {
    /// `0x547f75(x, y, map)`: ocean, river or irrigation here or on a diagonal neighbour.
    fn water_source(&self, sites: &SiteMap, x: i32, y: i32) -> bool {
        WATER.iter().any(|&(dx, dy)| {
            let (nx, ny) = (self.wrap_x(x + dx), y + dy);
            sites.inside(nx, ny)
                && (sites.is_ocean(nx, ny, 0)
                    || sites.record(nx, ny, 0)[0] & 0x80 != 0
                    || sites.record(nx, ny, 0)[1] & 4 != 0)
        })
    }

    /// `0x56cf7a(civ, x, y, map)`: 1 for irrigation work, 2 for mining work, else 0 (see
    /// `tools/ai_settler_work_check.py`).
    pub(crate) fn work_value(
        &self,
        sites: &SiteMap,
        civ: u8,
        (x, y): (i32, i32),
        terrain: &[TerrainBytes],
        civ_byte: i32,
    ) -> i32 {
        if sites.city_owner(x, y, 0) >= 0 {
            return 0;
        }
        let flags = sites.record(x, y, 0)[1];
        if flags & 8 != 0 || (flags & 4 != 0 && !self.knows_advance_native(civ, 0x46)) {
            return 0;
        }
        let row = terrain
            .get(usize::from(sites.terrain(x, y, 0)))
            .copied()
            .unwrap_or([0; 6]);
        for pass in 0..2usize {
            if pass == 0 {
                if !self.water_source(sites, x, y) {
                    return 0;
                }
            } else if flags & 4 != 0 {
                return 0;
            }
            let (result, turns) = (row[1 + pass], i32::from(row[4 + pass]));
            if result != -1 && turns != 0 && turns <= civ_byte {
                return pass as i32 + 1;
            }
        }
        0
    }

    /// The terrain-work orders block (`0x517352`..`0x5177f4`); see the module documentation.
    pub fn settler_dest(&self, rules: &Rules, unit: usize, inp: &SettlerDestInputs) -> SettlerDest {
        let mut out = SettlerDest {
            stop: "5177f4",
            frame: BTreeMap::new(),
            orders_write: None,
            mission_write: None,
        };
        let Some(u) = self.units.get(unit).filter(|u| u.id != 0) else {
            return out;
        };
        let me = u.owner & 0x0F;
        let (ux, uy) = (i32::from(u.x), i32::from(u.y));
        let mut sites = SiteMap::from_world(self);
        sites.landing = [inp.landing; 4];
        if inp.f0 == 2
            && self.human_mask >> me & 1 == 0
            && (!self.neighbour_foreign((ux, uy), usize::from(me)).0
                || self.stack_sum(rules, unit as i32, 2) > 1)
        {
            leave!(out, "51b152", 4, 0x58);
            return out;
        }
        let mut want = 0i64;
        let special = |x: i32, y: i32| {
            let row = crate::several_maps::own_row(sites.height, y);
            crate::yields::special(inp.seed, sites.record(x, y, 0)[0], x, row) != 0
        };
        // The unit's flag `0x80` (with `-0x150`), else a `0x15` plan note on its tile, wants it here.
        if (inp.f150 != 0 && inp.uflags & 0x80 != 0)
            || Self::ai_slot_value(i32::from(me), ux, uy, inp.map, 0x15, &inp.ai_slots) != 0
        {
            want |= 1;
        }
        put(&mut out.frame, 0x134, i64::from(inp.own_slot));
        let (city_flags, city_size) = self
            .cities
            .get(inp.own_slot as usize)
            .map_or((0, 0), |c| (c.flags, i32::from(c.size as u8 as i8)));
        if inp.own_dist <= 2 && city_flags & 0x40 != 0 && inp.f150 != 0 && u.orders == 0x0c {
            put(&mut out.frame, 0x170, want);
            out.stop = "51b14d";
            return out;
        }
        let row = |t: i32| -> TerrainBytes {
            usize::try_from(t)
                .ok()
                .and_then(|t| inp.terrain.get(t).copied())
                .unwrap_or([0; 6])
        };
        if inp.own_dist != 0 && inp.own_dist <= 2 {
            let need = (i32::from(row(inp.f7c)[3]) / 5) * 3 - 3;
            if (need <= city_size || special(ux, uy))
                && (self.work_value(&sites, me, (ux, uy), &inp.terrain, inp.civ_byte) != 0
                    || inp.f4 == 4)
            {
                want |= 2;
            }
        }
        put(&mut out.frame, 0x170, want);
        if want == 0 {
            return out;
        }
        if want & 2 != 0 {
            let value = self.work_value(&sites, me, (ux, uy), &inp.terrain, inp.civ_byte);
            put(&mut out.frame, 0x198, i64::from(value));
            if value == 1 {
                leave!(out, "51b143", 6, 0x49);
                return out;
            }
            if value == 2 {
                leave!(out, "51b148", 7, 0x4d);
                return out;
            }
        }
        let record = sites.record(ux, uy, 0);
        let flags = i64::from(record[1]);
        put(&mut out.frame, 0x10, flags);
        if flags & 0x10 != 0 && flags & 0x20 == 0 {
            if self.knows_advance_native(me, 0x43) {
                want &= 1;
                if special(ux, uy) || flags & 8 != 0 || row(inp.f7c)[0] > 1 {
                    want |= 2;
                }
                put(&mut out.frame, 0x170, want);
                if want != 0 {
                    leave!(out, "51b13e", 5, 0x52);
                }
            }
            return out;
        }
        if flags & 0x10 != 0 {
            return out;
        }
        if record[0] & 0x80 != 0 && !self.knows_advance_native(me, 7) {
            return out;
        }
        want &= 1;
        if flags & 0xc != 0 && (record[0] & 0x80 != 0 || inp.f7c <= 2) {
            want |= 2;
        }
        put(&mut out.frame, 0x170, want);
        if want != 0 {
            leave!(out, "51b139", 5, 0x72);
        }
        out
    }
}

impl WorldState {
    /// The settler's work-site block (`0x5177f4`..`0x517c24`); see the module documentation.
    pub fn settler_work_site(
        &self,
        rules: &Rules,
        unit: usize,
        inp: &SettlerDestInputs,
    ) -> SettlerDest {
        let mut out = SettlerDest {
            stop: "517c24",
            frame: BTreeMap::new(),
            orders_write: None,
            mission_write: None,
        };
        let Some(u) = self.units.get(unit).filter(|u| u.id != 0) else {
            return out;
        };
        let me = u.owner & 0x0F;
        let (ux, uy) = (i32::from(u.x), i32::from(u.y));
        let mut sites = SiteMap::from_world(self);
        sites.landing = [inp.landing; 4];
        if inp.f0 != 0
            && self.human_mask >> me & 1 == 0
            && (!self.neighbour_foreign((ux, uy), usize::from(me)).0
                || self.stack_sum(rules, unit as i32, 2) > 1)
        {
            leave!(out, "51b134", 4, 0x58);
            return out;
        }
        if u.orders == 0x0c && inp.uflags & 0x200 == 0 {
            let at = |v: Option<i32>| v.unwrap_or(0);
            let table = at(usize::try_from(inp.civ_word)
                .ok()
                .and_then(|w| inp.city_table.get(w))
                .map(|&b| i32::from(b)));
            let lm = usize::try_from(inp.landmass).unwrap_or(usize::MAX);
            let word = at(inp.lm_words.get(lm).map(|&w| i32::from(w)));
            let count = at(inp
                .counts
                .get(usize::from(me))
                .and_then(|row| row.get(lm))
                .map(|&c| i32::from(c)));
            if (table + 1).wrapping_mul(word) > count << 4 {
                out.stop = "51b12f";
                return out;
            }
        }
        let row = |t: i32| -> TerrainBytes {
            usize::try_from(t)
                .ok()
                .and_then(|t| inp.terrain.get(t).copied())
                .unwrap_or([0; 6])
        };
        let special = |x: i32, y: i32| {
            let row = crate::several_maps::own_row(sites.height, y);
            crate::yields::special(inp.seed, sites.record(x, y, 0)[0], x, row) != 0
        };
        if inp.own_dist <= 1 {
            put(&mut out.frame, 0x134, i64::from(inp.own_slot));
            let size = self
                .cities
                .get(inp.own_slot as usize)
                .map_or(0, |c| i32::from(c.size as u8 as i8));
            let anywhere = rules.unit_advanced_flags(usize::from(u.type_id)) & 0x10 != 0;
            let mut k = 0usize;
            while k < 8 {
                put(&mut out.frame, 0x5c, k as i64);
                let index = ((inp.rotation as i16 as i32 + k as i32) & 7) as usize;
                put(&mut out.frame, 0x78, index as i64);
                let (dx, dy) = super::ring::RING[index];
                let (x, y) = (self.wrap_x(dx + ux), dy + uy);
                put(&mut out.frame, 0x17c, i64::from(x));
                put(&mut out.frame, 0x70, i64::from(y));
                k += 1;
                if !sites.inside(x, y)
                    || !(anywhere || !sites.site_c(x, y, 0))
                    || sites.city_owner(x, y, 0) >= 0
                {
                    continue;
                }
                let head = self.unit_head_at(x, y, false);
                put(&mut out.frame, 0x50, i64::from(head));
                if head >= 0
                    && (i32::from(self.units[head as usize].owner as i8) != i32::from(me)
                        || self.stack_role_count(rules, head, 5) != 0)
                {
                    continue;
                }
                if self.work_value(&sites, me, (x, y), &inp.terrain, inp.civ_byte) == 0 {
                    continue;
                }
                let terrain = i32::from(sites.terrain(x, y, 0));
                put(&mut out.frame, 0xc8, i64::from(terrain));
                let need = (i32::from(row(terrain)[3]) / 5) * 3 - 3;
                if need > size && !special(x, y) {
                    continue;
                }
                if diamond_distance(sites.width, sites.flat, ux, uy, x, y) <= 2 {
                    put(&mut out.frame, 0xc4, index as i64);
                    out.stop = "51b12a";
                    out.mission_write = Some(0x73);
                    return out;
                }
            }
            put(&mut out.frame, 0x5c, 8);
        }
        let record = sites.record(ux, uy, 0);
        if record[1] & 0x10 != 0 || (record[0] & 0x80 != 0 && !self.knows_advance_native(me, 7)) {
            return out;
        }
        if inp.own_dist <= 2 && inp.f7c <= 2 {
            leave!(out, "51b125", 5, 0x72);
        }
        out
    }
}

/// What the role-0x15 block answers and does.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SettlerCity {
    /// The exit: `518349` (the next section) or one of the `51b0ee`..`51b120` exits.
    pub stop: &'static str,
    /// Every frame local written (final values).
    pub frame: BTreeMap<u32, u32>,
    /// The orders byte written (`+0x11`) and the mission byte (`+0xe`).
    pub orders_write: Option<u8>,
    pub mission_write: Option<i32>,
    /// The go-to `0x505b1f(unit, mission, x, y)` issued, as `(mission, x, y)`.
    pub goto: Option<(i32, i32, i32)>,
}

impl WorldState {
    /// The role-0x15 settler's block (`0x517c24`..`0x518349`): go home, then look for work around its
    /// city; see the module documentation.
    pub fn settler_city_work(
        &self,
        rules: &Rules,
        unit: usize,
        inp: &SettlerDestInputs,
    ) -> SettlerCity {
        let mut out = SettlerCity {
            stop: "518349",
            frame: BTreeMap::new(),
            orders_write: None,
            mission_write: None,
            goto: None,
        };
        let Some(u) = self.units.get(unit).filter(|u| u.id != 0) else {
            return out;
        };
        let me = u.owner & 0x0F;
        let (ux, uy) = (i32::from(u.x), i32::from(u.y));
        let mut sites = SiteMap::from_world(self);
        sites.landing = [inp.landing; 4];
        if inp.role != 0x15
            || u.orders == 0x0c
            || inp.f128 != 0
            || inp.b0 != 0
            || inp.own_dist == 0
            || sites.is_ocean(ux, uy, 0)
        {
            return out;
        }
        let city_at = |slot: i32| -> (i32, i32) {
            usize::try_from(slot)
                .ok()
                .and_then(|s| self.cities.get(s))
                .map_or((0, 0), |c| {
                    // A home on another map: its place on this one, for the original looks up no map.
                    let map = crate::several_maps::map_of(u.y);
                    let y = crate::several_maps::row_on(map, crate::several_maps::without_map(c.y));
                    (i32::from(c.x as i16), i32::from(y as i16))
                })
        };
        let mut city = if u.home == crate::NO_HOME {
            inp.own_slot
        } else {
            i32::from(u.home)
        };
        if city >= 0 {
            let (cx, cy) = city_at(city);
            if sites.landmass(cx, cy, 0) as i32 != inp.landmass {
                city = inp.own_slot;
            }
        }
        put(&mut out.frame, 0x134, i64::from(city));
        let flags = sites.record(ux, uy, 0)[1];
        if city >= 0 {
            let (cx, cy) = city_at(city);
            if diamond_distance(sites.width, sites.flat, ux, uy, cx, cy) > 4 {
                out.goto = Some((0x63, cx, cy));
                out.stop = "51b120";
                return out;
            }
        }
        if flags & 0x10 == 0
            && (sites.record(ux, uy, 0)[0] & 0x80 == 0 || self.knows_advance_native(me, 7))
        {
            leave_city(&mut out, "51b11b", 5, Some(0x72));
            return out;
        }
        if inp.own_slot >= 0 && inp.f158 != 0 {
            put(&mut out.frame, 0x134, i64::from(inp.own_slot));
            let (cx, cy) = city_at(inp.own_slot);
            out.goto = Some((0x63, cx, cy));
            out.stop = "51b116";
            return out;
        }
        if inp.own_dist >= 3 {
            if flags & 0x20 == 0 && self.knows_advance_native(me, 0x43) {
                leave_city(&mut out, "51b0ee", 5, Some(0x72));
            }
            return out;
        }
        put(&mut out.frame, 0x10, i64::from(flags));
        let anywhere = rules.unit_advanced_flags(usize::from(u.type_id)) & 0x10 != 0;
        let row = |t: i32| -> TerrainBytes {
            usize::try_from(t)
                .ok()
                .and_then(|t| inp.terrain.get(t).copied())
                .unwrap_or([0; 6])
        };
        let free_of_work = |flags: u8| flags & 0xc == 0 && flags & 0xc2 != 2;
        if free_of_work(flags) {
            let (c, d) = (row(inp.f7c)[4], row(inp.f7c)[5]);
            if d != 0 && d < c {
                leave_city(&mut out, "51b111", 7, None);
                return out;
            }
            if c != 0 {
                leave_city(&mut out, "51b10c", 6, None);
                return out;
            }
        }
        if flags & 0x82 == 0x80 {
            leave_city(&mut out, "51b107", 9, None);
            return out;
        }
        if flags & 0x20 == 0 && self.knows_advance_native(me, 0x43) {
            leave_city(&mut out, "51b102", 5, Some(0x72));
            return out;
        }
        put(&mut out.frame, 0x134, i64::from(inp.own_slot));
        let (cx, cy) = city_at(inp.own_slot);
        for k in 0..20usize {
            put(&mut out.frame, 0x5c, k as i64);
            let x = self.wrap_x(cx + crate::yields::RADIUS_DX[k]);
            put(&mut out.frame, 0x17c, i64::from(x));
            let y = cy + crate::yields::RADIUS_DY[k];
            put(&mut out.frame, 0x70, i64::from(y));
            if !sites.inside(x, y) || !(anywhere || !sites.site_c(x, y, 0)) {
                continue;
            }
            let terrain = i32::from(sites.terrain(x, y, 0));
            put(&mut out.frame, 0x164, i64::from(terrain));
            let record = sites.record(x, y, 0);
            put(&mut out.frame, 0x10, i64::from(record[1]));
            if free_of_work(record[1]) {
                let (c, d) = (row(terrain)[4], row(terrain)[5]);
                if d != 0 && d < c {
                    out.goto = Some((0x6d, x, y));
                    out.stop = "51b0fd";
                    return out;
                }
                if c != 0 {
                    out.goto = Some((0x69, x, y));
                    out.stop = "51b0f8";
                    return out;
                }
            }
            if record[0] & 0x80 != 0 && !self.knows_advance_native(me, 7) {
                continue;
            }
            if record[1] & 0x10 != 0
                && (record[1] & 0x20 != 0 || !self.knows_advance_native(me, 0x43))
            {
                continue;
            }
            out.goto = Some((0x72, x, y));
            out.stop = "51b0f3";
            return out;
        }
        put(&mut out.frame, 0x5c, 20);
        out
    }
}

/// An exit of the role-0x15 block that writes the orders byte and, mostly, the mission byte.
fn leave_city(out: &mut SettlerCity, stop: &'static str, orders: u8, mission: Option<i32>) {
    out.stop = stop;
    out.orders_write = Some(orders);
    out.mission_write = mission;
}

#[cfg(test)]
pub(crate) mod tests {
    //! The replay of `docs/evidence/ai-settler-site-vectors.txt`.
    use super::*;
    use crate::ai_ferry::ring::tests::{frame_of, num, nums, ring_world, types_field};

    pub(crate) fn ai_slots_of(field: &str) -> Vec<AiSlot> {
        field
            .split('+')
            .map(|chunk| {
                assert_eq!(chunk.len(), 20, "{chunk}");
                let part = |i: usize| u16::from_str_radix(&chunk[4 * i..4 * i + 4], 16).unwrap();
                AiSlot {
                    x: part(0) as i16,
                    y: part(1) as i16,
                    map: part(2) as i16,
                    kind: part(3) as u8 as i8,
                    value: part(4) as u8 as i8,
                }
            })
            .collect()
    }

    #[test]
    fn native_settler_site_vectors() {
        let base = crate::boot(&crate::tests_support::synthetic_save(), 1);
        let (mut plans, mut seen) = (0usize, BTreeMap::<String, usize>::new());
        for line in include_str!("../../../../docs/evidence/ai-settler-site-vectors.txt")
            .lines()
            .filter(|l| !l.starts_with('#') && !l.is_empty())
        {
            let (case, outcome) = line.split_once(" -> ").unwrap();
            let f: Vec<&str> = case.split_whitespace().collect();
            assert_eq!(f.len(), 8, "{}", &line[..60.min(line.len())]);
            let g = nums(f[0]);
            let mut w = ring_world(&base, f[1], f[2], f[3], f[4]);
            w.human_mask = g[6] as u8;
            for (civ, b) in f[6].split(',').enumerate() {
                w.techs[civ] = Default::default();
                w.techs[civ][2] = u8::from_str_radix(b, 16).unwrap();
            }
            let (rules, landing) = types_field(f[5]);
            let mover = nums(f[2].split('+').next().unwrap())[0] as usize;
            let inp = SettlerSiteInputs {
                f154: g[0] as i32,
                role: g[1] as i32,
                own_dist: g[2] as i32,
                own_slot: g[3] as i32,
                nearest: g[4] as i32,
                b8: g[5] as i32,
                map: 0,
                landing,
                ai_slots: ai_slots_of(f[7]),
            };
            let got = w.settler_site(&rules, mover, &inp);
            let want: Vec<&str> = outcome.split_whitespace().collect();
            let short = &line[..line.len().min(200)];
            assert_eq!(got.stop, want[0], "stop\n{short}");
            assert_eq!(got.frame, frame_of(want[1]), "frame\n{short}");
            let got_plan = got.plan.map_or("-".to_string(), |(a, b, c, d, e, v)| {
                format!("plan:{a}:{b}:{c}:{d}:{e}:{v}")
            });
            assert_eq!(got_plan, want[2], "plan\n{short}");
            plans += usize::from(got.plan.is_some());
            *seen.entry(got.stop.to_string()).or_default() += 1;
        }
        assert_eq!((seen.get("51696c").copied(), plans), (Some(2000), 360));
    }

    #[test]
    fn native_settler_found_vectors() {
        let base = crate::boot(&crate::tests_support::synthetic_save(), 1);
        let mut seen = BTreeMap::<String, usize>::new();
        for line in include_str!("../../../../docs/evidence/ai-settler-found-vectors.txt")
            .lines()
            .filter(|l| !l.starts_with('#') && !l.is_empty())
        {
            let (case, outcome) = line.split_once(" -> ").unwrap();
            let f: Vec<&str> = case.split_whitespace().collect();
            assert_eq!(f.len(), 6, "{}", &line[..60.min(line.len())]);
            let mut w = ring_world(&base, f[1], f[2], f[3], f[4]);
            let (rules, landing) = types_field(f[5]);
            let mover = nums(f[2].split('+').next().unwrap())[0] as usize;
            let initial_mission = 0;
            let got = w.settler_found_aboard(&rules, mover, landing);
            let want: Vec<&str> = outcome.split_whitespace().collect();
            let short = &line[..line.len().min(200)];
            assert_eq!(got.stop, want[0], "stop\n{short}");
            let after: Vec<i64> = want[2]
                .split(',')
                .map(crate::ai_ferry::ring::tests::num)
                .collect();
            assert_eq!(
                i64::from(w.units[mover].orders),
                after[0],
                "orders\n{short}"
            );
            assert_eq!(
                got.mission_write.map_or(initial_mission, i64::from),
                after[1],
                "mission\n{short}"
            );
            *seen.entry(got.stop.to_string()).or_default() += 1;
        }
        assert_eq!(
            (seen.get("51b175").copied(), seen.get("516a6e").copied()),
            (Some(312), Some(1688))
        );
    }

    #[test]
    fn native_settler_maps_vectors() {
        let base = crate::boot(&crate::tests_support::synthetic_save(), 1);
        let mut written = 0usize;
        for line in include_str!("../../../../docs/evidence/ai-settler-maps-vectors.txt")
            .lines()
            .filter(|l| !l.starts_with('#') && !l.is_empty())
        {
            let (case, outcome) = line.split_once(" -> ").unwrap();
            let f: Vec<&str> = case.split_whitespace().collect();
            assert_eq!(f.len(), 5, "{}", &line[..60.min(line.len())]);
            let mut w = ring_world(&base, f[1], f[2], f[3], f[4]);
            let mover = nums(f[2].split('+').next().unwrap())[0] as usize;
            w.units[mover].goto = None;
            let got = w.settler_maps(mover, nums(f[0])[0] as i32);
            let want: Vec<&str> = outcome.split_whitespace().collect();
            let short = &line[..line.len().min(200)];
            assert_eq!(got.stop, want[0], "stop\n{short}");
            assert_eq!(got.frame, frame_of(want[1]), "frame\n{short}");
            written += usize::from(!got.frame.is_empty());
        }
        assert_eq!(written, 1181);
    }

    #[test]
    fn native_settler_job_vectors() {
        let base = crate::boot(&crate::tests_support::synthetic_save(), 1);
        let mut gated = 0usize;
        for line in include_str!("../../../../docs/evidence/ai-settler-maps2-vectors.txt")
            .lines()
            .filter(|l| !l.starts_with('#') && !l.is_empty())
        {
            let (case, outcome) = line.split_once(" -> ").unwrap();
            let f: Vec<&str> = case.split_whitespace().collect();
            assert_eq!(f.len(), 6, "{}", &line[..60.min(line.len())]);
            let g = nums(f[0]);
            let w = ring_world(&base, f[1], f[2], f[3], f[4]);
            let mut landing = [0i8; 16];
            for (i, v) in f[5].split(',').enumerate() {
                landing[i] = u8::from_str_radix(v, 16).unwrap() as i8;
            }
            let mover = nums(f[2].split('+').next().unwrap())[0] as usize;
            let inp = SettlerJobInputs {
                type_mask: g[0] as i32,
                map: g[1] as i32,
                own_dist: g[2] as i32,
                own_slot: g[3] as i32,
                nearest: g[4] as i32,
                landing,
            };
            let got = w.settler_job_gate(mover, &inp);
            let want: Vec<&str> = outcome.split_whitespace().collect();
            let short = &line[..line.len().min(200)];
            assert_eq!(got.stop, want[0], "stop\n{short}");
            assert_eq!(got.frame, frame_of(want[1]), "frame\n{short}");
            gated += usize::from(got.frame.contains_key(&0xc8));
        }
        assert_eq!(gated, 61);
    }

    #[test]
    fn native_settler_ask_vectors() {
        let base = crate::boot(&crate::tests_support::synthetic_save(), 1);
        let mut seen = BTreeMap::<String, usize>::new();
        let (mut notes, mut requests, mut polluted) = (0usize, 0usize, 0usize);
        for line in include_str!("../../../../docs/evidence/ai-settler-job-vectors.txt")
            .lines()
            .filter(|l| !l.starts_with('#') && !l.is_empty())
        {
            let (case, outcome) = line.split_once(" -> ").unwrap();
            let f: Vec<&str> = case.split_whitespace().collect();
            assert_eq!(f.len(), 8, "{}", &line[..60.min(line.len())]);
            let g = nums(f[0]);
            let mut w = ring_world(&base, f[1], f[2], f[3], f[4]);
            w.human_mask = g[4] as u8;
            let (rules, landing) = types_field(f[5]);
            let at = nums(f[6]);
            let mover = nums(f[2].split('+').next().unwrap())[0] as usize;
            let inp = SettlerAskInputs {
                role: g[0] as i32,
                f154: g[1] as i32,
                f128: g[2] as i32,
                b0: g[3] as i32,
                landing,
                goto: (at[0] as i32, at[1] as i32),
            };
            let got = w.settler_ask(&rules, mover, &inp);
            let want: Vec<&str> = outcome.split_whitespace().collect();
            let short = &line[..line.len().min(200)];
            assert_eq!(got.stop, want[0], "stop\n{short}");
            assert_eq!(got.frame, frame_of(want[1]), "frame\n{short}");
            let after = nums(want[2]);
            let initial_orders = i64::from(w.units[mover].orders);
            assert_eq!(
                got.orders_write.map_or(initial_orders, i64::from),
                after[0],
                "orders\n{short}"
            );
            assert_eq!(
                got.mission_write.map_or(at[2], i64::from),
                after[1],
                "mission\n{short}"
            );
            let (mut want_note, mut want_req) = (None, None);
            for call in want[3].split('+').filter(|c| *c != "-") {
                let v: Vec<&str> = call.split(':').collect();
                match v[0] {
                    "NOTE" => {
                        assert_eq!((v[4], v[5], v[6]), ("1", "2", "0"), "note args\n{short}");
                        want_note = Some((num(v[1]) as i32, num(v[2]) as i32, num(v[3]) as i32));
                    }
                    "req" => {
                        assert_eq!((v[2], v[5]), ("21", "0"), "request args\n{short}");
                        want_req = Some((num(v[1]) as i32, num(v[3]) as i32, num(v[4]) as i32));
                    }
                    other => panic!("call {other}\n{short}"),
                }
            }
            assert_eq!(got.note, want_note, "note\n{short}");
            assert_eq!(got.request, want_req, "request\n{short}");
            notes += usize::from(got.note.is_some());
            requests += usize::from(got.request.is_some());
            polluted += usize::from(got.orders_write.is_some());
            *seen.entry(got.stop.to_string()).or_default() += 1;
        }
        let count = |k: &str| seen.get(k).copied().unwrap_or(0);
        assert_eq!(
            (
                count("517352"),
                count("517c24"),
                count("51b15c"),
                count("51b157")
            ),
            (844, 727, 290, 139)
        );
        assert_eq!((notes, requests, polluted), (188, 1273, 290));
    }

    /// The `a,b,c,d,e,f/...` terrain-table field of a work or destination vector.
    fn terrain_field(field: &str) -> Vec<TerrainBytes> {
        field
            .split('/')
            .map(|row| {
                let mut bytes = [0i8; 6];
                for (i, v) in row.split(',').enumerate() {
                    bytes[i] = u8::from_str_radix(v, 16).unwrap() as i8;
                }
                bytes
            })
            .collect()
    }

    /// Rivers and special-suppress bits (`x:y:hexbits,...`) of a work or destination vector.
    fn set_tile_bits(w: &mut WorldState, field: &str) {
        for t in field.split(',').filter(|t| *t != "-") {
            let v: Vec<&str> = t.split(':').collect();
            let (x, y) = (num(v[0]) as u16, num(v[1]) as u16);
            let bits = u8::from_str_radix(v[2], 16).unwrap_or(0x80);
            let i = w.map.stored_index(x, y).unwrap();
            w.map.river[i] = bits & 0x80 != 0;
            w.map.special[i] = bits & 0x40 != 0;
        }
    }

    #[test]
    fn native_settler_work_vectors() {
        let base = crate::boot(&crate::tests_support::synthetic_save(), 1);
        let zero = vec!["0"; 64].join(",");
        let mut counts = [0usize; 3];
        for line in include_str!("../../../../docs/evidence/ai-settler-work-vectors.txt")
            .lines()
            .filter(|l| !l.starts_with('#') && !l.is_empty())
        {
            let (case, outcome) = line.split_once(" -> ").unwrap();
            let f: Vec<&str> = case.split_whitespace().collect();
            assert_eq!(f.len(), 6, "{}", &line[..60.min(line.len())]);
            let mut w = ring_world(&base, f[0], f[1], f[2], &zero);
            for t in f[3].split(',').filter(|t| *t != "-") {
                let (x, y) = t.split_once(':').unwrap();
                let i = w.map.stored_index(num(x) as u16, num(y) as u16).unwrap();
                w.map.river[i] = true;
            }
            let table = terrain_field(f[4]);
            let mut civ_bytes = [0i32; 8];
            for (civ, c) in f[5].split(',').enumerate() {
                let (b, t) = c.split_once(':').unwrap();
                civ_bytes[civ] = i32::from_str_radix(b, 16).unwrap();
                w.techs[civ] = Default::default();
                w.techs[civ][8] = u8::from_str_radix(t, 16).unwrap();
            }
            let sites = SiteMap::from_world(&w);
            for answer in outcome.split('+') {
                let v = nums(&answer.replace(':', ","));
                let got = w.work_value(
                    &sites,
                    v[0] as u8,
                    (v[1] as i32, v[2] as i32),
                    &table,
                    civ_bytes[v[0] as usize],
                );
                assert_eq!(
                    i64::from(got),
                    v[3],
                    "{answer}\n{}",
                    &line[..line.len().min(200)]
                );
                counts[got as usize] += 1;
            }
        }
        assert_eq!(counts, [15863, 9945, 4158]);
    }

    /// The world, rules, inputs, mover slot and initial mission byte of a destination or work-site vector.
    fn dest_case(
        base: &WorldState,
        f: &[&str],
    ) -> (WorldState, Rules, SettlerDestInputs, usize, i64) {
        let g = nums(f[0]);
        let mut w = ring_world(base, f[1], f[2], f[3], f[4]);
        w.human_mask = g[7] as u8;
        set_tile_bits(&mut w, f[6]);
        let table = terrain_field(f[7]);
        let mut civ_bytes = [0i32; 8];
        for (civ, c) in f[8].split(',').enumerate() {
            let v: Vec<&str> = c.split(':').collect();
            civ_bytes[civ] = i32::from_str_radix(v[0], 16).unwrap();
            w.techs[civ] = Default::default();
            w.techs[civ][0] = u8::from_str_radix(v[1], 16).unwrap();
            w.techs[civ][8] = u8::from_str_radix(v[2], 16).unwrap();
        }
        let (rules, landing) = types_field(f[5]);
        let mover = nums(f[2].split('+').next().unwrap())[0] as usize;
        let me = w.units[mover].owner as usize & 7;
        let mut inp = SettlerDestInputs {
            f0: g[0] as i32,
            f150: g[1] as i32,
            own_dist: g[2] as i32,
            own_slot: g[3] as i32,
            f7c: g[4] as i32,
            f4: g[5] as i32,
            map: g[6] as i32,
            uflags: g[9] as i32,
            seed: g[8] as u16,
            civ_byte: civ_bytes[me],
            terrain: table,
            landing,
            ai_slots: ai_slots_of(f[9]),
            landmass: 0,
            role: 0,
            f128: 0,
            b0: 0,
            f158: 0,
            civ_word: 0,
            rotation: 0,
            city_table: [0; 21],
            lm_words: [0; 256],
            counts: [[0; 256]; 8],
        };
        if f.len() == 11 {
            let e = nums(f[10]);
            (inp.role, inp.f128, inp.b0, inp.f158, inp.landmass) = (
                e[0] as i32,
                e[1] as i32,
                e[2] as i32,
                e[3] as i32,
                e[4] as i32,
            );
        }
        if f.len() == 14 {
            let e = nums(f[10]);
            (inp.landmass, inp.civ_word, inp.rotation) = (e[0] as i32, e[1] as i32, e[2] as i32);
            for (i, v) in f[11].split(',').enumerate() {
                inp.city_table[i] = u8::from_str_radix(v, 16).unwrap() as i8;
            }
            for (i, v) in f[12].split(',').enumerate() {
                inp.lm_words[i] = i16::from_str_radix(v, 16).unwrap();
            }
            for (civ, row) in f[13].split('/').enumerate() {
                for (i, v) in row.split(',').enumerate() {
                    inp.counts[civ][i] = u8::from_str_radix(v, 16).unwrap();
                }
            }
        }
        (w, rules, inp, mover, g[10])
    }

    fn check_dest(
        got: &SettlerDest,
        w: &WorldState,
        mover: usize,
        mission: i64,
        line: &str,
        outcome: &str,
    ) {
        let want: Vec<&str> = outcome.split_whitespace().collect();
        let short = &line[..line.len().min(200)];
        assert_eq!(got.stop, want[0], "stop\n{short}");
        assert_eq!(got.frame, frame_of(want[1]), "frame\n{short}");
        let after = nums(want[2]);
        let initial_orders = i64::from(w.units[mover].orders);
        assert_eq!(
            got.orders_write.map_or(initial_orders, i64::from),
            after[0],
            "orders\n{short}"
        );
        assert_eq!(
            got.mission_write.map_or(mission, i64::from),
            after[1],
            "mission\n{short}"
        );
    }

    #[test]
    fn native_settler_dest_vectors() {
        let base = crate::boot(&crate::tests_support::synthetic_save(), 1);
        let mut seen = BTreeMap::<String, usize>::new();
        for line in include_str!("../../../../docs/evidence/ai-settler-dest-vectors.txt")
            .lines()
            .filter(|l| !l.starts_with('#') && !l.is_empty())
        {
            let (case, outcome) = line.split_once(" -> ").unwrap();
            let f: Vec<&str> = case.split_whitespace().collect();
            assert_eq!(f.len(), 10, "{}", &line[..60.min(line.len())]);
            let (w, rules, inp, mover, mission) = dest_case(&base, &f);
            let got = w.settler_dest(&rules, mover, &inp);
            check_dest(&got, &w, mover, mission, line, outcome);
            *seen.entry(got.stop.to_string()).or_default() += 1;
        }
        assert_eq!(
            seen,
            BTreeMap::from([
                ("5177f4".to_string(), 960),
                ("51b139".to_string(), 200),
                ("51b13e".to_string(), 200),
                ("51b143".to_string(), 61),
                ("51b148".to_string(), 31),
                ("51b14d".to_string(), 44),
                ("51b152".to_string(), 504),
            ])
        );
    }

    #[test]
    fn native_settler_site2_vectors() {
        let base = crate::boot(&crate::tests_support::synthetic_save(), 1);
        let mut seen = BTreeMap::<String, usize>::new();
        for line in include_str!("../../../../docs/evidence/ai-settler-site2-vectors.txt")
            .lines()
            .filter(|l| !l.starts_with('#') && !l.is_empty())
        {
            let (case, outcome) = line.split_once(" -> ").unwrap();
            let f: Vec<&str> = case.split_whitespace().collect();
            assert_eq!(f.len(), 14, "{}", &line[..60.min(line.len())]);
            let (w, rules, inp, mover, mission) = dest_case(&base, &f);
            let got = w.settler_work_site(&rules, mover, &inp);
            check_dest(&got, &w, mover, mission, line, outcome);
            *seen.entry(got.stop.to_string()).or_default() += 1;
        }
        assert_eq!(
            seen,
            BTreeMap::from([
                ("517c24".to_string(), 547),
                ("51b125".to_string(), 70),
                ("51b12a".to_string(), 541),
                ("51b12f".to_string(), 380),
                ("51b134".to_string(), 462),
            ])
        );
    }

    #[test]
    fn native_settler_city_vectors() {
        let base = crate::boot(&crate::tests_support::synthetic_save(), 1);
        let mut seen = BTreeMap::<String, usize>::new();
        for line in include_str!("../../../../docs/evidence/ai-settler-city-vectors.txt")
            .lines()
            .filter(|l| !l.starts_with('#') && !l.is_empty())
        {
            let (case, outcome) = line.split_once(" -> ").unwrap();
            let f: Vec<&str> = case.split_whitespace().collect();
            assert_eq!(f.len(), 11, "{}", &line[..60.min(line.len())]);
            let (w, rules, inp, mover, mission) = dest_case(&base, &f);
            let got = w.settler_city_work(&rules, mover, &inp);
            let want: Vec<&str> = outcome.split_whitespace().collect();
            let short = &line[..line.len().min(200)];
            assert_eq!(got.stop, want[0], "stop\n{short}");
            assert_eq!(got.frame, frame_of(want[1]), "frame\n{short}");
            // The go-to `0x505b1f(unit, mission, x, y)` runs natively in the probe and is logged.
            let logged = want[3].strip_prefix("goto:").map(|g| {
                let v = nums(&g.replace(':', ","));
                (v[1] as i32, v[2] as i32, v[3] as i32)
            });
            assert_eq!(got.goto, logged, "goto\n{short}");
            if logged.is_none() {
                let after = nums(want[2]);
                assert_eq!(
                    got.orders_write
                        .map_or(i64::from(w.units[mover].orders), i64::from),
                    after[0],
                    "orders\n{short}"
                );
                assert_eq!(
                    got.mission_write.map_or(mission, i64::from),
                    after[1],
                    "mission\n{short}"
                );
            }
            *seen.entry(got.stop.to_string()).or_default() += 1;
        }
        assert_eq!(
            seen,
            BTreeMap::from([
                ("518349".to_string(), 616),
                ("51b0ee".to_string(), 58),
                ("51b0f3".to_string(), 48),
                ("51b0f8".to_string(), 96),
                ("51b0fd".to_string(), 73),
                ("51b102".to_string(), 61),
                ("51b107".to_string(), 69),
                ("51b10c".to_string(), 78),
                ("51b111".to_string(), 38),
                ("51b116".to_string(), 221),
                ("51b11b".to_string(), 441),
                ("51b120".to_string(), 201),
            ])
        );
    }
}
