//! The unit AI's direction loop, empty-tile scoring (#114): `0x50ee31` from `0x51a65f` to `0x51a76d`, from the unpatched `civ2.bak` routine executed by
//! `tools/ai_empty_check.py` (evidence README §The direction loop's empty-tile scoring).
//!
//! A city tile (`0x57042e`) of another civ than the unit's is skipped (`518c2f`) when the civ has a treaty bit 2, 4 or 8 with it and its reputation byte
//! (`0x5f68c6`) is at most 6, lacks the treaty bit `0x10`, or has bit 8; a city tile of a civ with none of those treaty bits, or with a reputation above 6, bit `0x10` and no
//! bit 8, sets the score `-0x14` to 999 and `-0xa0` and `-0x8c` to 0. Every tile then gets 20 added for a goody hut (`0x57093f`) and goes on (`51a76d`).
//!
//! **Not wired.** The reputation bytes are inputs.

use crate::site::SiteMap;
use crate::WorldState;
use std::collections::BTreeMap;

/// What the block reads of the unit AI's frame and the tables.
#[derive(Debug, Clone)]
pub struct EmptyInputs {
    /// The neighbour tile `-0x17c`/`-0x70` and its owner `-0x74`.
    pub tile: (i32, i32),
    pub owner: i32,
    /// The score `-0x14`.
    pub score: i32,
    /// The reputation bytes `0x5f68c6 + 3348 * civ`.
    pub reputation: [u8; 8],
    /// The active map's landing row (the hut test reads it).
    pub landing: [i8; 16],
}

/// What the block did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EmptyTile {
    /// `51a76d` or `518c2f`.
    pub stop: &'static str,
    /// The frame locals written (final values).
    pub frame: BTreeMap<u32, u32>,
}

fn put(f: &mut BTreeMap<u32, u32>, off: u32, v: i64) {
    f.insert(off, v as i32 as u32);
}

impl WorldState {
    /// `0x51a65f..0x51a76d`; see the module documentation.
    pub fn empty_tile(&self, unit: usize, inp: &EmptyInputs) -> EmptyTile {
        let mut out = EmptyTile {
            stop: "51a76d",
            frame: BTreeMap::new(),
        };
        let Some(u) = self.units.get(unit).filter(|u| u.id != 0) else {
            return out;
        };
        let civ = i32::from(u.owner & 0x0F);
        let mut sites = SiteMap::from_world(self);
        sites.landing = [inp.landing; 4];
        let (x, y) = inp.tile;
        let mut score = inp.score;
        if sites.city_owner(x, y, 0) >= 0 && inp.owner != civ {
            let word = if (0..8).contains(&inp.owner) {
                self.diplomacy[civ as usize & 7][inp.owner as usize]
            } else {
                0
            };
            let claimed = word & 0xe != 0;
            let seize = !claimed
                || (i32::from(inp.reputation[inp.owner as usize & 7]) > 6
                    && word & 0x10 != 0
                    && word & 8 == 0);
            if !seize {
                out.stop = "518c2f";
                return out;
            }
            score = 999;
            put(&mut out.frame, 0x14, 999);
            put(&mut out.frame, 0xa0, 0);
            put(&mut out.frame, 0x8c, 0);
        }
        if sites.hut(x, y, 0) {
            score += 0x14;
            put(&mut out.frame, 0x14, i64::from(score));
        }
        out
    }
}

#[cfg(test)]
mod tests {
    //! The replay of `docs/evidence/ai-empty-vectors.txt`.
    use super::*;
    use crate::ai_ferry::ring::tests::{frame_of, nums, ring_world, types_field};

    #[test]
    fn native_empty_vectors() {
        let base = crate::boot(&crate::tests_support::synthetic_save(), 1);
        let mut seen = BTreeMap::<String, usize>::new();
        let (mut huts, mut seized) = (0usize, 0usize);
        for line in include_str!("../../../../docs/evidence/ai-empty-vectors.txt")
            .lines()
            .filter(|l| !l.starts_with('#') && !l.is_empty())
        {
            let (case, outcome) = line.split_once(" -> ").unwrap();
            let f: Vec<&str> = case.split_whitespace().collect();
            assert_eq!(f.len(), 7, "{}", &line[..60.min(line.len())]);
            let g = nums(f[0]);
            let mut w = ring_world(&base, f[1], f[2], f[3], f[4]);
            w.human_mask = g[6] as u8;
            w.map.resource_seed = g[4] as u16;
            w.map.huts_enabled = g[5] != 0;
            let (_, landing) = types_field(f[5]);
            let mover = nums(f[2].split('+').next().unwrap())[0] as usize;
            let reputation: Vec<u8> = f[6].split('/').map(|v| v.parse().unwrap()).collect();
            let inp = EmptyInputs {
                tile: (g[0] as i32, g[1] as i32),
                owner: g[2] as i32,
                score: g[3] as i32,
                reputation: reputation.try_into().unwrap(),
                landing,
            };
            let got = w.empty_tile(mover, &inp);
            let want: Vec<&str> = outcome.split_whitespace().collect();
            let short = &line[..line.len().min(200)];
            assert_eq!(got.stop, want[0], "stop\n{short}");
            assert_eq!(got.frame, frame_of(want[1]), "frame\n{short}");
            seized += usize::from(got.frame.contains_key(&0xa0));
            huts += usize::from(got.frame.get(&0x14).is_some_and(|&v| v != 999));
            *seen.entry(got.stop.to_string()).or_default() += 1;
        }
        assert_eq!(
            (seen["51a76d"], seen["518c2f"], seized, huts),
            (1616, 384, 326, 108)
        );
    }
}
