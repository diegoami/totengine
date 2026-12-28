//! The unit AI's direction loop, tile gate (#114): `0x50ee31` from `0x518c32` to `0x518e9b`, from the unpatched `civ2.bak` routine
//! executed by `tools/ai_tile_check.py` (evidence README §The direction loop's tile gate).
//!
//! The loop index `-0x5c` selects a neighbour (the table offsets `0x5d1600`/`0x5d1610`, the column wrapped): from 8 the loop is done
//! (`51abec`). The tile `-0x17c`/`-0x70` must be on the map and landable for the unit's type (`0x57073a`), else the loop goes on (`518c2f`).
//! It reads the tile's owner `-0x74` (`0x570169`), terrain `-0x164` and the ocean flag `-0x68` (terrain 10); an ocean tile is skipped for a
//! unit whose `-0x144` is 0. `-0x50` is the first unit of the tile's stack (`0x5691ed`) that is last in its stack or has a type role below 5.
//! A unit with `-0x158` set and `-0x144` clear skips a land tile with no such unit where a foreign unit stands beside it (`0x56b307`: not a
//! city tile and `0x56b1d3`) unless `-0x9c` has bit 2. A sea unit (`-0x144` is 2) skips a land tile unless it holds a unit of another civ,
//! `-0x7c` is 10 and `-0x9c` lacks bit 8. A tile that passes goes on at `518e9b`.
//!
//! **Not wired.** `-0x144` etc. are inputs.

use super::ring::RING;
use crate::site::SiteMap;
use crate::WorldState;
use std::collections::BTreeMap;
use tot_kit::Rules;

/// `@UNITS_ADVANCED` field G bit `0x10`: the type stands on any terrain (`0x57073a`).
const STANDS_ANYWHERE: u8 = 0x10;

/// What the gate reads of the unit AI's frame.
#[derive(Debug, Clone)]
pub struct TileInputs {
    /// The loop index `-0x5c`.
    pub index: i32,
    pub f144: i32,
    pub f158: i32,
    pub f9c: i32,
    pub f7c: i32,
    /// The active map's landing row (`0x57073a`).
    pub landing: [i8; 16],
}

/// What the gate did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TileGate {
    /// `518e9b` (passed), `518c2f` (skipped) or `51abec` (the loop is done).
    pub stop: &'static str,
    /// The frame locals written (final values).
    pub frame: BTreeMap<u32, u32>,
}

fn put(f: &mut BTreeMap<u32, u32>, off: u32, v: i64) {
    f.insert(off, v as i32 as u32);
}

impl WorldState {
    /// `0x518c32..0x518e9b`; see the module documentation.
    pub fn tile_gate(&self, rules: &Rules, unit: usize, inp: &TileInputs) -> TileGate {
        let mut out = TileGate {
            stop: "518c2f",
            frame: BTreeMap::new(),
        };
        let Some(u) = self.units.get(unit).filter(|u| u.id != 0) else {
            return out;
        };
        if inp.index >= 8 {
            out.stop = "51abec";
            return out;
        }
        let civ = usize::from(u.owner & 0x0F);
        let (dx, dy) = RING[inp.index.clamp(0, 7) as usize];
        let x = self.wrap_x(dx + i32::from(u.x));
        let y = dy + i32::from(u.y);
        put(&mut out.frame, 0x17c, i64::from(x));
        put(&mut out.frame, 0x70, i64::from(y));
        let mut sites = SiteMap::from_world(self);
        sites.landing = [inp.landing; 4];
        if !sites.inside(x, y) {
            return out;
        }
        let anywhere = rules.unit_advanced_flags(usize::from(u.type_id)) & STANDS_ANYWHERE != 0;
        if !(anywhere || !sites.site_c(x, y, 0)) {
            return out;
        }
        let owner = sites.owner(x, y, 0);
        put(&mut out.frame, 0x74, i64::from(owner));
        let terrain = i32::from(sites.terrain(x, y, 0));
        put(&mut out.frame, 0x164, i64::from(terrain));
        let ocean = terrain == 10;
        put(&mut out.frame, 0x68, i64::from(ocean));
        if ocean && inp.f144 == 0 {
            return out;
        }
        let mut cur = self.unit_head_at(x, y, false);
        put(&mut out.frame, 0x50, i64::from(cur));
        while cur >= 0 {
            let member = &self.units[cur as usize];
            if self.stack_next(cur) < 0
                || (rules.unit_role(usize::from(member.type_id)).unwrap_or(0) as i8) < 5
            {
                break;
            }
            cur = self.stack_next(cur);
            put(&mut out.frame, 0x50, i64::from(cur));
        }
        if inp.f158 != 0 && inp.f144 == 0 && cur < 0 {
            // `0x56b307`: a foreign unit beside a tile that is no city.
            let foreign = sites.city_owner(x, y, 0) < 0 && self.adjacent_enemy((x, y), civ) >= 0;
            if foreign && inp.f9c & 2 == 0 && !ocean {
                return out;
            }
        }
        // (The original's next test, an ocean tile with a foreign unit for `-0x144` clear, cannot be reached: that case was skipped above.)
        if inp.f144 == 2
            && !ocean
            && !(cur >= 0 && owner != civ as i32 && inp.f7c == 10 && inp.f9c & 8 == 0)
        {
            return out;
        }
        out.stop = "518e9b";
        out
    }
}

#[cfg(test)]
mod tests {
    //! The replay of `docs/evidence/ai-tile-vectors.txt`.
    use super::*;
    use crate::ai_ferry::ring::tests::{frame_of, nums, ring_world, types_field};

    #[test]
    fn native_tile_vectors() {
        let base = crate::boot(&crate::tests_support::synthetic_save(), 1);
        let mut seen = BTreeMap::<String, usize>::new();
        for line in include_str!("../../../../docs/evidence/ai-tile-vectors.txt")
            .lines()
            .filter(|l| !l.starts_with('#') && !l.is_empty())
        {
            let (case, outcome) = line.split_once(" -> ").unwrap();
            let f: Vec<&str> = case.split_whitespace().collect();
            assert_eq!(f.len(), 6, "{}", &line[..60.min(line.len())]);
            let g = nums(f[0]);
            let mut w = ring_world(&base, f[1], f[2], f[3], f[4]);
            w.human_mask = g[5] as u8;
            let (rules, landing) = types_field(f[5]);
            let mover = nums(f[2].split('+').next().unwrap())[0] as usize;
            let inp = TileInputs {
                index: g[0] as i32,
                f144: g[1] as i32,
                f158: g[2] as i32,
                f9c: g[3] as i32,
                f7c: g[4] as i32,
                landing,
            };
            let got = w.tile_gate(&rules, mover, &inp);
            let want: Vec<&str> = outcome.split_whitespace().collect();
            let short = &line[..line.len().min(200)];
            assert_eq!(got.stop, want[0], "stop\n{short}");
            assert_eq!(got.frame, frame_of(want[1]), "frame\n{short}");
            *seen.entry(got.stop.to_string()).or_default() += 1;
        }
        let count = |k: &str| seen.get(k).copied().unwrap_or(0);
        assert_eq!(
            (count("518e9b"), count("518c2f"), count("51abec")),
            (884, 999, 117)
        );
    }
}
