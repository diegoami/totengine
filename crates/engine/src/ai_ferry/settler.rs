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
        sites.landing[0] = inp.landing;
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
        sites.landing[0] = landing;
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
        sites.landing[0] = inp.landing;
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

#[cfg(test)]
mod tests {
    //! The replay of `docs/evidence/ai-settler-site-vectors.txt`.
    use super::*;
    use crate::ai_ferry::ring::tests::{frame_of, nums, ring_world, types_field};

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
        assert_eq!((seen.get("51696c").copied(), plans), (Some(2000), 370));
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
            (Some(280), Some(1720))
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
        assert_eq!(written, 1112);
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
        assert_eq!(gated, 62);
    }
}
