//! The unit AI's role-1 block (#114): `0x50ee31` from `0x518588` to `0x51890d`, from the unpatched `civ2.bak` routine executed by
//! `tools/ai_role1_check.py` (evidence README §The role-1 block).
//!
//! A role 1 unit (`-0xe0`) with `-0x7c` not 10 and `-0xa0`, `-0x128` clear builds the want mask `-0xc0`:
//! * bit 1: its stack counts at most 1 (`0x56b64b(unit, 2)`) and `-0x38` is at most 3;
//! * bit 2: `-0x158` is set and it is the only role 1 unit of its stack (`0x56b92f(unit, 1)`), and the nearest city `-0x84` (copied to
//!   `-0x134`) is not valid, is the home city `-0x3c`, is far (`-0x178` above 4), has the treaty bit `0x2000` with this civ
//!   (`0x5f68c8`) or a reputation (`0x5f68c6`) above the pair counter (`0x5f68f0`) by more than 6;
//! * bit 4: `-0xf0` or `-0xb8` is set and it is the only role 1 unit; bit 8: the mask is not empty (after bit 4) or the unit's flag word
//!   has bit `0x100` (both only under `-0xf0`/`-0xb8`).
//!
//! The best type `-0x104` with attack at least defense clears bit 1 (and bits 8 and 2 when its attack is higher). A tile claimed
//! (`0x57024c`) by another civ with the treaty bit 4 and a reputation within 6 of the pair counter empties the mask (`-0x74` is the
//! claim). An empty mask leaves for `0x51890d`; else bits 4 or 8 clear the plan notes of the tile (`0x4792e5(me, 1, x, y, 1)`), the mission
//! byte becomes `0x46`, and a type with attack at least defense sets `-0x8c` and takes the walk set-up (`0x518a71`, stop `51b0e4`),
//! else direction 8 is applied (`-0xc4 = 8`, stop `51b0df` = `0x51aca2`).
//!
//! **Not wired.** The reputation and pair-counter bytes and the best type's attack and defense are inputs.

use crate::site::SiteMap;
use crate::WorldState;
use std::collections::BTreeMap;
use tot_kit::Rules;

/// What the block reads of the unit AI's frame and the civ tables.
#[derive(Debug, Clone)]
pub struct Role1Inputs {
    pub role: i32,
    pub f7c: i32,
    pub fa0: i32,
    pub f128: i32,
    pub f38: i32,
    pub f158: i32,
    /// The nearest city `-0x84`.
    pub f84: i32,
    /// The home city `-0x3c`.
    pub f3c: i32,
    pub f178: i32,
    pub ff0: i32,
    pub fb8: i32,
    /// The best type's attack and defense bytes (`+0xc`, `+0xd` of the type `-0x104`).
    pub attack: i8,
    pub defense: i8,
    /// The unit record's flag word `+6`.
    pub flags: u16,
    /// The reputation bytes `0x5f68c6 + 3348 * civ`.
    pub reputation: [u8; 8],
    /// The pair counters `0x5f68f0 + 3348 * me + other`.
    pub pair: [i8; 8],
}

/// What the block did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Role1Block {
    /// `51890d`, `51b0e4` or `51b0df`.
    pub stop: &'static str,
    /// The frame locals written (final values).
    pub frame: BTreeMap<u32, u32>,
    /// The mission byte written (`0x46`).
    pub mission_write: Option<u8>,
    /// The plan-note clear `0x4792e5(civ, kind, x, y, radius)`.
    pub clear: Option<(i32, i32, i32, i32, i32)>,
}

fn put(f: &mut BTreeMap<u32, u32>, off: u32, v: i64) {
    f.insert(off, v as i32 as u32);
}

impl WorldState {
    /// `0x518588..0x51890d`; see the module documentation.
    pub fn role1_block(&self, rules: &Rules, unit: usize, inp: &Role1Inputs) -> Role1Block {
        let mut out = Role1Block {
            stop: "51890d",
            frame: BTreeMap::new(),
            mission_write: None,
            clear: None,
        };
        let Some(u) = self.units.get(unit).filter(|u| u.id != 0) else {
            return out;
        };
        if !(inp.role == 1 && inp.f7c != 10 && inp.fa0 == 0 && inp.f128 == 0) {
            return out;
        }
        let civ = usize::from(u.owner & 0x0F);
        let (x, y) = (i32::from(u.x), i32::from(u.y));
        let mut c0 = 0i32;
        if self.stack_sum(rules, unit as i32, 2) <= 1 && inp.f38 <= 3 {
            c0 |= 1;
        }
        let alone = self.stack_role_count(rules, unit as i32, 1) == 1;
        if inp.f158 != 0 && alone {
            put(&mut out.frame, 0x134, i64::from(inp.f84));
            let owner = self
                .cities
                .get(inp.f84.max(0) as usize)
                .map_or(0, |c| usize::from(c.owner as u8 & 7));
            let bad = inp.f84 < 0
                || inp.f3c == inp.f84
                || inp.f178 > 4
                || self.diplomacy[civ & 7][owner] & 0x2000 != 0
                || i32::from(inp.reputation[owner]) - i32::from(inp.pair[owner]) > 6;
            if bad {
                c0 |= 2;
            }
        }
        if inp.ff0 != 0 || inp.fb8 != 0 {
            if alone {
                c0 |= 4;
            }
            if c0 != 0 || inp.flags & 0x100 != 0 {
                c0 |= 8;
            }
        }
        if inp.attack >= inp.defense {
            c0 &= !1;
            if inp.attack > inp.defense {
                c0 &= !0xa;
            }
        }
        let claim = SiteMap::from_world(self).quality_bits(x, y, 0);
        put(&mut out.frame, 0x74, i64::from(claim));
        if claim > 0
            && claim as usize != civ
            && self.diplomacy[civ & 7][claim as usize & 7] & 4 != 0
            && i32::from(inp.reputation[claim as usize & 7])
                - i32::from(inp.pair[claim as usize & 7])
                <= 6
        {
            c0 = 0;
        }
        put(&mut out.frame, 0xc0, i64::from(c0));
        if c0 == 0 {
            return out;
        }
        if c0 & 0xc != 0 {
            out.clear = Some((civ as i32, 1, x, y, 1));
        }
        out.mission_write = Some(0x46);
        if inp.attack >= inp.defense {
            put(&mut out.frame, 0x8c, 1);
            out.stop = "51b0e4";
        } else {
            put(&mut out.frame, 0xc4, 8);
            out.stop = "51b0df";
        }
        out
    }
}

#[cfg(test)]
mod tests {
    //! The replay of `docs/evidence/ai-role1-vectors.txt`.
    use super::*;
    use crate::ai_ferry::ring::tests::{frame_of, nums, ring_world, types_field};

    #[test]
    fn native_role1_vectors() {
        let base = crate::boot(&crate::tests_support::synthetic_save(), 1);
        let mut seen = BTreeMap::<String, usize>::new();
        let (mut cleared, mut missions, mut bits) = (0usize, 0usize, 0usize);
        for line in include_str!("../../../../docs/evidence/ai-role1-vectors.txt")
            .lines()
            .filter(|l| !l.starts_with('#') && !l.is_empty())
        {
            let (case, outcome) = line.split_once(" -> ").unwrap();
            let f: Vec<&str> = case.split_whitespace().collect();
            assert_eq!(f.len(), 7, "{}", &line[..60.min(line.len())]);
            let g = nums(f[0]);
            let mut w = ring_world(&base, f[1], f[2], f[3], f[4]);
            w.human_mask = g[11] as u8;
            let (rules, _) = types_field(f[5]);
            let mover = nums(f[2].split('+').next().unwrap())[0] as usize;
            let e: Vec<&str> = f[6].split(',').collect();
            let quality = nums(e[2])[0] as u8;
            let i = w
                .map
                .stored_index(w.units[mover].x, w.units[mover].y)
                .unwrap();
            w.map.site_bits[i] = quality;
            let reputation: Vec<u8> = e[5].split('/').map(|v| v.parse().unwrap()).collect();
            let pair: Vec<i8> = e[6].split('/').map(|v| v.parse().unwrap()).collect();
            let inp = Role1Inputs {
                role: g[0] as i32,
                f7c: g[1] as i32,
                fa0: g[2] as i32,
                f128: g[3] as i32,
                f38: g[4] as i32,
                f158: g[5] as i32,
                f84: g[6] as i32,
                f3c: g[7] as i32,
                f178: g[8] as i32,
                ff0: g[9] as i32,
                fb8: g[10] as i32,
                attack: nums(e[0])[0] as i8,
                defense: nums(e[1])[0] as i8,
                flags: nums(e[3])[0] as u16,
                reputation: reputation.try_into().unwrap(),
                pair: pair.try_into().unwrap(),
            };
            let got = w.role1_block(&rules, mover, &inp);
            let want: Vec<&str> = outcome.split_whitespace().collect();
            let short = &line[..line.len().min(200)];
            assert_eq!(got.stop, want[0], "stop\n{short}");
            assert_eq!(got.frame, frame_of(want[1]), "frame\n{short}");
            let mission = got.mission_write.map_or(nums(e[4])[0], i64::from);
            assert_eq!(mission, nums(want[2])[0], "mission\n{short}");
            let want_clear = want[3].split('+').find(|c| c.starts_with("req:")).map(|c| {
                let v: Vec<i32> = c[4..].split(':').map(|n| n.parse().unwrap()).collect();
                (v[0], v[1], v[2], v[3], v[4])
            });
            assert_eq!(got.clear, want_clear, "clear\n{short}");
            cleared += usize::from(got.clear.is_some());
            missions += usize::from(got.mission_write.is_some());
            bits += usize::from(got.frame.contains_key(&0x134));
            *seen.entry(got.stop.to_string()).or_default() += 1;
        }
        let count = |k: &str| seen.get(k).copied().unwrap_or(0);
        assert_eq!(
            (
                count("51890d"),
                count("51b0e4"),
                count("51b0df"),
                cleared,
                missions,
                bits
            ),
            (1362, 406, 232, 488, 638, 505)
        );
    }
}
