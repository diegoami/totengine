//! The unit AI's direction loop, lookahead terms (#114): `0x50ee31` from `0x51a820` to `0x51aade`, from the unpatched `civ2.bak` routine executed by
//! `tools/ai_ahead_check.py` (evidence README §The direction loop's lookahead terms).
//!
//! With `-0x64` set the unit looks four steps ahead in direction `-0x5c` (`-0x124`/`-0x138`, the column wrapped): a tile on the map that the unit's civ has not seen
//! (`0x5702cd`: record byte `+4` bit of the civ) and its type may stand on (`0x57073a`) adds 8 for land and 2 for ocean to the score `-0x14`. It then looks at the eight
//! neighbours of that tile (`-0x78` the index, `-0xcc`/`-0x148` the tile): each on the map and landable adds 2 when the civ has not seen it and it is land or the unit is a sea
//! unit (`-0x144` is 2), takes 2 off when a unit holds it (`0x57054f`), and, for a unit with `-0x154` set, adds the terrain's `0x5d11f2` byte (twice with `0x607652` at least 1 and
//! the word `0x6031bc` set). The best-direction update follows (`51aade`).
//!
//! **Not wired.** The terrain bytes and the two scenario globals are inputs.

use super::ring::RING;
use crate::site::SiteMap;
use crate::WorldState;
use std::collections::BTreeMap;
use tot_kit::Rules;

/// `@UNITS_ADVANCED` field G bit `0x10`: the type stands on any terrain (`0x57073a`).
const STANDS_ANYWHERE: u8 = 0x10;

/// What the block reads of the unit AI's frame and the tables.
#[derive(Debug, Clone)]
pub struct AheadInputs {
    /// The direction index `-0x5c`, `-0x64`, `-0x144`, `-0x154` and the score `-0x14`.
    pub index: i32,
    pub f64: i32,
    pub f144: i32,
    pub f154: i32,
    pub score: i32,
    /// The byte `0x607652` and the word `0x6031bc`.
    pub b652: u8,
    pub w31bc: u16,
    /// The `0x5d11f2` byte of every terrain.
    pub terrain_bytes: [i8; 16],
    /// The active map's landing row (`0x57073a`).
    pub landing: [i8; 16],
}

/// What the block did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Ahead {
    /// The frame locals written (final values).
    pub frame: BTreeMap<u32, u32>,
}

fn put(f: &mut BTreeMap<u32, u32>, off: u32, v: i64) {
    f.insert(off, v as i32 as u32);
}

impl WorldState {
    /// `0x51a820..0x51aade`; see the module documentation.
    pub fn lookahead(&self, rules: &Rules, unit: usize, inp: &AheadInputs) -> Ahead {
        let mut out = Ahead {
            frame: BTreeMap::new(),
        };
        let Some(u) = self.units.get(unit).filter(|u| u.id != 0) else {
            return out;
        };
        if inp.f64 == 0 {
            return out;
        }
        let civ = i32::from(u.owner & 0x0F);
        let mut sites = SiteMap::from_world(self);
        sites.landing = [inp.landing; 4];
        let anywhere = rules.unit_advanced_flags(usize::from(u.type_id)) & STANDS_ANYWHERE != 0;
        let landable = |x: i32, y: i32| anywhere || !sites.site_c(x, y, 0);
        let seen = |x: i32, y: i32| (i32::from(sites.record(x, y, 0)[4]) >> (civ & 31)) & 1 != 0;
        let (dx, dy) = RING[inp.index.clamp(0, 7) as usize];
        let x2 = self.wrap_x(dx * 4 + i32::from(u.x));
        let y2 = dy * 4 + i32::from(u.y);
        put(&mut out.frame, 0x124, i64::from(x2));
        put(&mut out.frame, 0x138, i64::from(y2));
        let mut score = inp.score;
        let mut written = false;
        if sites.inside(x2, y2) && !seen(x2, y2) && landable(x2, y2) {
            score += if sites.is_ocean(x2, y2, 0) { 2 } else { 8 };
            written = true;
        }
        for k in 0..8usize {
            put(&mut out.frame, 0x78, k as i64);
            let (kx, ky) = RING[k];
            let x3 = self.wrap_x(kx + x2);
            let y3 = ky + y2;
            put(&mut out.frame, 0xcc, i64::from(x3));
            put(&mut out.frame, 0x148, i64::from(y3));
            if !sites.inside(x3, y3) || !landable(x3, y3) {
                continue;
            }
            if !seen(x3, y3) && (!sites.is_ocean(x3, y3, 0) || inp.f144 == 2) {
                score += 2;
                written = true;
            }
            if sites.unit_owner(x3, y3, 0) >= 0 {
                score -= 2;
                written = true;
            }
            if inp.f154 != 0 {
                let t = i32::from(inp.terrain_bytes[usize::from(sites.terrain(x3, y3, 0)) & 15]);
                score += t;
                written = true;
                if inp.b652 >= 1 && inp.w31bc != 0 {
                    score += t;
                }
            }
        }
        put(&mut out.frame, 0x78, 8);
        if written {
            put(&mut out.frame, 0x14, i64::from(score));
        }
        out
    }
}

#[cfg(test)]
mod tests {
    //! The replay of `docs/evidence/ai-ahead-vectors.txt`.
    use super::*;
    use crate::ai_ferry::ring::tests::{frame_of, nums, ring_world, types_field};

    #[test]
    fn native_ahead_vectors() {
        let base = crate::boot(&crate::tests_support::synthetic_save(), 1);
        let zero = vec!["0"; 64].join(",");
        let (mut looked, mut scored) = (0usize, 0usize);
        for line in include_str!("../../../../docs/evidence/ai-ahead-vectors.txt")
            .lines()
            .filter(|l| !l.starts_with('#') && !l.is_empty())
        {
            let (case, outcome) = line.split_once(" -> ").unwrap();
            let f: Vec<&str> = case.split_whitespace().collect();
            assert_eq!(f.len(), 7, "{}", &line[..60.min(line.len())]);
            let g = nums(f[0]);
            let mut w = ring_world(&base, f[1], f[2], f[3], &zero);
            w.human_mask = g[7] as u8;
            for (i, v) in f[4].split(',').enumerate() {
                w.map.visible[i] = u8::from_str_radix(v, 16).unwrap();
            }
            let (rules, landing) = types_field(f[6]);
            let terrain_bytes: Vec<i8> = f[5]
                .split(',')
                .map(|v| u8::from_str_radix(v, 16).unwrap() as i8)
                .collect();
            let mover = nums(f[2].split('+').next().unwrap())[0] as usize;
            let inp = AheadInputs {
                index: g[0] as i32,
                f64: g[1] as i32,
                f144: g[2] as i32,
                f154: g[3] as i32,
                score: g[4] as i32,
                b652: g[5] as u8,
                w31bc: g[6] as u16,
                terrain_bytes: terrain_bytes.try_into().unwrap(),
                landing,
            };
            let got = w.lookahead(&rules, mover, &inp);
            let want: Vec<&str> = outcome.split_whitespace().collect();
            let short = &line[..line.len().min(200)];
            assert_eq!(want[0], "51aade", "{short}");
            assert_eq!(got.frame, frame_of(want[1]), "frame\n{short}");
            looked += usize::from(got.frame.contains_key(&0x124));
            scored += usize::from(got.frame.contains_key(&0x14));
        }
        assert_eq!((looked, scored), (1489, 1182));
    }
}
