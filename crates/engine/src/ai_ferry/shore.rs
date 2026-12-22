//! The unit AI's direction loop, landing and airbase terms (#114): `0x50ee31` from `0x51a76d` to `0x51a820`, from the unpatched `civ2.bak` routine executed by
//! `tools/ai_shore_check.py` (evidence README §The direction loop's landing and airbase terms).
//!
//! A sea unit (`-0x144` is 2) with `-0x38` set on a tile that holds no unit (`-0x50` negative) or one of the unit's own civ (`-0x74`) adds 10 to the score `-0x14` when the
//! tile's landmass (`0x5701d1`) is the water body of the home city `-0x3c` (`0x4359f9(-0x3c, 0, 0)`); an air unit (`-0x144` is 1) skips (`518c2f`) a tile that holds no unit
//! and has an airbase (`0x5704a5`: improvement bits `0x42` and an owner) of another civ.
//!
//! **Not wired.** The home city's water body is an input.

use crate::site::SiteMap;
use crate::WorldState;
use std::collections::BTreeMap;

/// What the block reads of the unit AI's frame and the tables.
#[derive(Debug, Clone)]
pub struct ShoreInputs {
    /// The neighbour tile `-0x17c`/`-0x70`, its owner `-0x74` and the stack unit `-0x50`.
    pub tile: (i32, i32),
    pub owner: i32,
    pub head: i32,
    /// The score `-0x14`, `-0x38` and `-0x144`.
    pub score: i32,
    pub f38: i32,
    pub f144: i32,
    /// `0x4359f9(-0x3c, 0, 0)`.
    pub water: i32,
}

/// What the block did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Shore {
    /// `51a820` or `518c2f`.
    pub stop: &'static str,
    /// The frame locals written (final values).
    pub frame: BTreeMap<u32, u32>,
}

impl WorldState {
    /// `0x51a76d..0x51a820`; see the module documentation.
    pub fn shore_terms(&self, unit: usize, inp: &ShoreInputs) -> Shore {
        let mut out = Shore {
            stop: "51a820",
            frame: BTreeMap::new(),
        };
        let Some(u) = self.units.get(unit).filter(|u| u.id != 0) else {
            return out;
        };
        let civ = i32::from(u.owner & 0x0F);
        let sites = SiteMap::from_world(self);
        let (x, y) = inp.tile;
        if inp.f38 != 0
            && inp.f144 == 2
            && (inp.head < 0 || inp.owner == civ)
            && sites.landmass(x, y, 0) as i32 == inp.water
        {
            out.frame.insert(0x14, (inp.score + 10) as u32);
        }
        if inp.f144 == 1 {
            let airbase = if i32::from(sites.record(x, y, 0)[1]) & 0x42 == 0x42 {
                sites.owner(x, y, 0)
            } else {
                -1
            };
            if airbase >= 0 && inp.owner != civ && inp.head < 0 {
                out.stop = "518c2f";
            }
        }
        out
    }
}

#[cfg(test)]
mod tests {
    //! The replay of `docs/evidence/ai-shore-vectors.txt`.
    use super::*;
    use crate::ai_ferry::ring::tests::{frame_of, nums, ring_world};

    #[test]
    fn native_shore_vectors() {
        let base = crate::boot(&crate::tests_support::synthetic_save(), 1);
        let zero = vec!["0"; 64].join(",");
        let mut seen = BTreeMap::<String, usize>::new();
        let mut added = 0usize;
        for line in include_str!("../../../../docs/evidence/ai-shore-vectors.txt")
            .lines()
            .filter(|l| !l.starts_with('#') && !l.is_empty())
        {
            let (case, outcome) = line.split_once(" -> ").unwrap();
            let f: Vec<&str> = case.split_whitespace().collect();
            assert_eq!(f.len(), 5, "{}", &line[..60.min(line.len())]);
            let g = nums(f[0]);
            let mut w = ring_world(&base, f[1], f[2], f[3], &zero);
            w.human_mask = g[9] as u8;
            let mover = nums(f[2].split('+').next().unwrap())[0] as usize;
            let inp = ShoreInputs {
                tile: (g[0] as i32, g[1] as i32),
                owner: g[2] as i32,
                head: g[3] as i32,
                score: g[4] as i32,
                f38: g[5] as i32,
                f144: g[6] as i32,
                water: g[8] as i32,
            };
            let got = w.shore_terms(mover, &inp);
            let want: Vec<&str> = outcome.split_whitespace().collect();
            let short = &line[..line.len().min(200)];
            assert_eq!(got.stop, want[0], "stop\n{short}");
            assert_eq!(got.frame, frame_of(want[1]), "frame\n{short}");
            added += usize::from(got.frame.contains_key(&0x14));
            *seen.entry(got.stop.to_string()).or_default() += 1;
        }
        assert_eq!((seen["51a820"], seen["518c2f"], added), (1886, 114, 278));
    }
}
