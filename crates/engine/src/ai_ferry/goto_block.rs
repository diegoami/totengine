//! The unit AI's go-to block (#114): `0x50ee31` from `0x518349` to `0x518588`, from the unpatched `civ2.bak` routine executed by
//! `tools/ai_goto_check.py` (evidence README §The go-to block).
//!
//! A unit on go-to orders (`0x0c`) that is not a role 2 unit with a foreign neighbour (`0x56b0d3`), when `-0x128` is clear, sets
//! `-0xc0` to 1. A destination within distance 1 (`0x566c40`, the wrapped Manhattan distance halved) whose tile a civ other than the
//! unit's holds (`0x570599`: the city's owner, else the unit's): a role 4 unit with a stack above 1 (`0x56b64b(unit, 2)`) and `-0x90`
//! clear clears its orders, sets `-0x90` and goes back to the sea-domain pass (`0x5125a8`); a treaty with the holder (bits `0xe` of
//! the word) clears `-0xc0` and the orders, unless it is a role 7 unit whose destination holds a city (`0x57042e`). A destination
//! farther away, for a role below 5 with a foreign neighbour: `-0xa0 = 1` and `-0xc0 = 0`. A set `-0xc0` ends at the finishing block
//! (`0x51b0e9`), else the next block (`0x518588`) follows.
//!
//! **Not wired.**

use crate::site::SiteMap;
use crate::WorldState;
use std::collections::BTreeMap;
use tot_kit::Rules;

/// What the block reads of the unit AI's frame.
#[derive(Debug, Clone)]
pub struct GotoInputs {
    /// The effective role `-0xe0`.
    pub role: i32,
    /// `-0x128`.
    pub f128: i32,
    /// `-0x90`.
    pub f90: i32,
    /// The unit's go-to `+0x14`/`+0x16`.
    pub goto: (i32, i32),
}

/// What the block did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GotoBlock {
    /// `518588`, `5125a8` or `51b0e9`.
    pub stop: &'static str,
    /// The frame locals written (final values).
    pub frame: BTreeMap<u32, u32>,
    /// The orders written (`0xff`), if any.
    pub orders_write: Option<u8>,
}

fn put(f: &mut BTreeMap<u32, u32>, off: u32, v: i64) {
    f.insert(off, v as i32 as u32);
}

impl WorldState {
    /// `0x566c40(x, y, gx, gy)` on signed arguments: the wrapped Manhattan distance, halved.
    pub(crate) fn goto_distance(&self, a: (i32, i32), b: (i32, i32)) -> i32 {
        let mut dx = (a.0 - b.0).abs();
        if self.wraps() && (self.map.stored_w as i32) < dx {
            dx = 2 * (self.map.stored_w as i32) - dx;
        }
        (dx + (a.1 - b.1).abs()) >> 1
    }

    /// `0x518349..0x518588`; see the module documentation.
    pub fn goto_block(&self, rules: &Rules, unit: usize, inp: &GotoInputs) -> GotoBlock {
        let mut out = GotoBlock {
            stop: "518588",
            frame: BTreeMap::new(),
            orders_write: None,
        };
        let Some(u) = self.units.get(unit).filter(|u| u.id != 0) else {
            return out;
        };
        if u.orders != 0x0c {
            return out;
        }
        let civ = usize::from(u.owner & 0x0F);
        let at = (i32::from(u.x), i32::from(u.y));
        if inp.role == 2 && self.neighbour_foreign(at, civ).0 {
            return out;
        }
        if inp.f128 != 0 {
            return out;
        }
        let mut b0 = 1;
        put(&mut out.frame, 0xc0, 1);
        let sites = SiteMap::from_world(self);
        if self.goto_distance(at, inp.goto) <= 1 {
            let holder = sites.site_b(inp.goto.0, inp.goto.1, 0);
            put(&mut out.frame, 0x74, i64::from(holder));
            if holder >= 0 && holder as usize != civ {
                if inp.role == 4 && self.stack_sum(rules, unit as i32, 2) > 1 && inp.f90 == 0 {
                    out.orders_write = Some(0xff);
                    put(&mut out.frame, 0x90, 1);
                    out.stop = "5125a8";
                    return out;
                }
                let word = self.diplomacy[civ & 7][holder as usize & 7];
                if word & 0xe != 0
                    && (inp.role != 7 || sites.city_owner(inp.goto.0, inp.goto.1, 0) < 0)
                {
                    b0 = 0;
                    put(&mut out.frame, 0xc0, 0);
                    out.orders_write = Some(0xff);
                }
            }
        } else if inp.role < 5 && self.neighbour_foreign(at, civ).0 {
            put(&mut out.frame, 0xa0, 1);
            b0 = 0;
            put(&mut out.frame, 0xc0, 0);
        }
        if b0 != 0 {
            out.stop = "51b0e9";
        }
        out
    }
}

#[cfg(test)]
mod tests {
    //! The replay of `docs/evidence/ai-goto-vectors.txt`.
    use super::*;
    use crate::ai_ferry::ring::tests::{frame_of, nums, ring_world, types_field};

    #[test]
    fn native_goto_vectors() {
        let base = crate::boot(&crate::tests_support::synthetic_save(), 1);
        let mut seen = BTreeMap::<String, usize>::new();
        let mut cleared = 0usize;
        for line in include_str!("../../../../docs/evidence/ai-goto-vectors.txt")
            .lines()
            .filter(|l| !l.starts_with('#') && !l.is_empty())
        {
            let (case, outcome) = line.split_once(" -> ").unwrap();
            let f: Vec<&str> = case.split_whitespace().collect();
            assert_eq!(f.len(), 8, "{}", &line[..60.min(line.len())]);
            let g = nums(f[0]);
            let mut w = ring_world(&base, f[1], f[2], f[3], f[4]);
            w.human_mask = g[3] as u8;
            if g[4] != 0 {
                w.game_flags |= 0x8000;
            }
            let (rules, _) = types_field(f[5]);
            let at = nums(f[6]);
            let mover = nums(f[2].split('+').next().unwrap())[0] as usize;
            w.units[mover].orders = nums(f[7])[0] as u8;
            let inp = GotoInputs {
                role: g[0] as i32,
                f128: g[1] as i32,
                f90: g[2] as i32,
                goto: (at[0] as i32, at[1] as i32),
            };
            let got = w.goto_block(&rules, mover, &inp);
            let want: Vec<&str> = outcome.split_whitespace().collect();
            let short = &line[..line.len().min(200)];
            assert_eq!(got.stop, want[0], "stop\n{short}");
            assert_eq!(got.frame, frame_of(want[1]), "frame\n{short}");
            let orders = got.orders_write.map_or(nums(f[7])[0], i64::from);
            assert_eq!(orders, nums(want[2])[0], "orders\n{short}");
            cleared += usize::from(got.orders_write.is_some());
            *seen.entry(got.stop.to_string()).or_default() += 1;
        }
        let count = |k: &str| seen.get(k).copied().unwrap_or(0);
        assert_eq!(
            (count("518588"), count("5125a8"), count("51b0e9"), cleared),
            (1271, 50, 679, 226)
        );
    }
}
