//! The unit AI's direction loop, best-direction update and the pick after the loop (#114): `0x50ee31` from `0x51aade` (the end of the loop body,
//! stop `518c2f`) and from `0x51abec` (the loop is done, stops `51aca2` and `51b0d0`), from the unpatched `civ2.bak` routine executed by
//! `tools/ai_pick_check.py` (evidence README §The direction loop's best-direction update).
//!
//! **Update** ([`WorldState::best_update`]): a tile in the first or last row gives a third of the score `-0x14` (copied to `-0x120`); with `-0x118` set,
//! a unit with fewer moves left than the move unit `0x5f5eb8` that is not on a city tile (`0x57042e`) multiplies the score by its cost sum
//! (`0x56b64b` mode 0) over its attack sum clamped to 1..99 (mode 3, `0x566a30`). A score above `-0x34` becomes the best (`-0xc4` the index, `-0x4c`
//! the `-0x118`, `-0x60` the `-0xa8`); `-0xf8` keeps the largest unscaled score.
//!
//! **Pick** ([`pick`]): a chosen move that leaves fewer moves than the move unit less `-0x60`, or a best score that is not the largest unscaled one, gives
//! direction 8 (and clears `-0x4c`); `-0xa0` with `-0x4c` clear finishes the turn (`51b0d0`); `-0x8c` with `-0x4c` clear gives direction 8; the mission
//! byte becomes `0x39` and the direction is applied (`51aca2`).
//!
//! **Not wired.** The moves left `0x568f99` are an input.

use crate::site::SiteMap;
use crate::WorldState;
use std::collections::BTreeMap;
use tot_kit::Rules;

/// What the update reads of the unit AI's frame.
#[derive(Debug, Clone)]
pub struct UpdateInputs {
    /// The score `-0x14`.
    pub score: i32,
    /// The tile `-0x17c`/`-0x70`.
    pub tile: (i32, i32),
    pub f118: i32,
    pub fa8: i32,
    /// The best score `-0x34` and the best unscaled score `-0xf8`.
    pub best: i32,
    pub best_raw: i32,
    /// The direction index `-0x5c`.
    pub index: i32,
    /// The move unit `0x5f5eb8` and the unit's moves left `0x568f99`.
    pub move_unit: i32,
    pub moves: i32,
}

/// What the update did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Update {
    /// The frame locals written (final values).
    pub frame: BTreeMap<u32, u32>,
}

/// What the pick reads of the unit AI's frame.
#[derive(Debug, Clone)]
pub struct PickInputs {
    pub f4c: i32,
    pub f60: i32,
    pub fc4: i32,
    pub best: i32,
    pub best_raw: i32,
    pub fa0: i32,
    pub f8c: i32,
    pub move_unit: i32,
    pub moves: i32,
}

/// What the pick did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pick {
    /// `51aca2` or `51b0d0`.
    pub stop: &'static str,
    /// The frame locals written (final values).
    pub frame: BTreeMap<u32, u32>,
    /// The mission byte written (`0x39`) on the way to the apply block.
    pub mission_write: Option<u8>,
}

fn put(f: &mut BTreeMap<u32, u32>, off: u32, v: i64) {
    f.insert(off, v as i32 as u32);
}

impl WorldState {
    /// `0x51aade..0x518c2f`; see the module documentation.
    pub fn best_update(&self, rules: &Rules, unit: usize, inp: &UpdateInputs) -> Update {
        let mut out = Update {
            frame: BTreeMap::new(),
        };
        let sites = SiteMap::from_world(self);
        let (x, y) = inp.tile;
        let mut score = inp.score;
        let row = crate::several_maps::own_row(sites.height, y);
        if row == 0 || row == sites.height - 1 {
            score /= 3;
            put(&mut out.frame, 0x14, i64::from(score));
        }
        let unscaled = score;
        put(&mut out.frame, 0x120, i64::from(unscaled));
        if inp.f118 != 0 && inp.moves < inp.move_unit && sites.city_owner(x, y, 0) < 0 {
            let cost = self.stack_sum(rules, unit as i32, 0);
            let attack = self.stack_sum(rules, unit as i32, 3).clamp(1, 99);
            score *= cost / attack;
            put(&mut out.frame, 0x14, i64::from(score));
        }
        if inp.best < score {
            put(&mut out.frame, 0x34, i64::from(score));
            put(&mut out.frame, 0xc4, i64::from(inp.index));
            put(&mut out.frame, 0x4c, i64::from(inp.f118));
            put(&mut out.frame, 0x60, i64::from(inp.fa8));
        }
        if inp.best_raw < unscaled {
            put(&mut out.frame, 0xf8, i64::from(unscaled));
        }
        out
    }
}

/// `0x51abec..0x51aca2`; see the module documentation.
pub fn pick(inp: &PickInputs) -> Pick {
    let mut out = Pick {
        stop: "51aca2",
        frame: BTreeMap::new(),
        mission_write: None,
    };
    let (mut f4c, mut fc4) = (inp.f4c, inp.fc4);
    if f4c != 0 && inp.moves < inp.move_unit - inp.f60 {
        fc4 = 8;
        put(&mut out.frame, 0xc4, 8);
    }
    if inp.best_raw != inp.best {
        fc4 = 8;
        put(&mut out.frame, 0xc4, 8);
    }
    if fc4 == 8 {
        f4c = 0;
        put(&mut out.frame, 0x4c, 0);
    }
    if inp.fa0 != 0 && f4c == 0 {
        out.stop = "51b0d0";
        return out;
    }
    if inp.f8c != 0 && f4c == 0 {
        put(&mut out.frame, 0xc4, 8);
    }
    out.mission_write = Some(0x39);
    out
}

#[cfg(test)]
mod tests {
    //! The replay of `docs/evidence/ai-pick-vectors.txt`.
    use super::*;
    use crate::ai_ferry::ring::tests::{frame_of, nums, ring_world, types_field};

    #[test]
    fn native_pick_vectors() {
        let base = crate::boot(&crate::tests_support::synthetic_save(), 1);
        let mut seen = BTreeMap::<String, usize>::new();
        let (mut updated, mut scaled, mut thirds) = (0usize, 0usize, 0usize);
        for line in include_str!("../../../../docs/evidence/ai-pick-vectors.txt")
            .lines()
            .filter(|l| !l.starts_with('#') && !l.is_empty())
        {
            let (case, outcome) = line.split_once(" -> ").unwrap();
            let f: Vec<&str> = case.split_whitespace().collect();
            assert_eq!(f.len(), 6, "{}", &line[..60.min(line.len())]);
            let (entry, rest) = f[0].split_once(',').unwrap();
            let g = nums(rest);
            let mut w = ring_world(&base, f[1], f[2], f[3], &vec!["0"; 64].join(","));
            w.human_mask = g[15] as u8;
            // The types' attack and cost bytes (the sums of modes 3 and 0 read them) join the ring rules.
            let (kinds, landing_row) = f[4].split_once(';').unwrap();
            let kinds: Vec<String> = kinds
                .split('+')
                .filter(|k| *k != "-")
                .map(|kind| {
                    let id = kind.split(':').next().unwrap();
                    let e = f[5]
                        .split('+')
                        .find(|e| e.split(':').next() == Some(id))
                        .unwrap();
                    let v: Vec<&str> = e.split(':').collect();
                    format!("{kind}:0:{}:{}", v[1], v[2])
                })
                .collect();
            let typed = format!("{};{landing_row}", kinds.join("+"));
            let (rules, _) = types_field(&typed);
            let mover = nums(f[2].split('+').next().unwrap())[0] as usize;
            let want: Vec<&str> = outcome.split_whitespace().collect();
            let short = &line[..line.len().min(200)];
            if entry == "51aade" {
                let inp = UpdateInputs {
                    score: g[0] as i32,
                    tile: (g[1] as i32, g[2] as i32),
                    f118: g[3] as i32,
                    fa8: g[4] as i32,
                    best: g[5] as i32,
                    best_raw: g[6] as i32,
                    index: g[7] as i32,
                    move_unit: g[13] as i32,
                    moves: g[14] as i32,
                };
                let got = w.best_update(&rules, mover, &inp);
                assert_eq!(want[0], "518c2f", "{short}");
                assert_eq!(got.frame, frame_of(want[1]), "frame\n{short}");
                updated += usize::from(got.frame.contains_key(&0x34));
                scaled += usize::from(got.frame.contains_key(&0x14));
                thirds += usize::from(inp.tile.1 == 0 || inp.tile.1 == 19);
                *seen.entry("518c2f".into()).or_default() += 1;
            } else {
                let inp = PickInputs {
                    f4c: g[8] as i32,
                    f60: g[9] as i32,
                    fc4: g[10] as i32,
                    best: g[5] as i32,
                    best_raw: g[6] as i32,
                    fa0: g[11] as i32,
                    f8c: g[12] as i32,
                    move_unit: g[13] as i32,
                    moves: g[14] as i32,
                };
                let got = pick(&inp);
                assert_eq!(got.stop, want[0], "stop\n{short}");
                assert_eq!(got.frame, frame_of(want[1]), "frame\n{short}");
                let mission = got.mission_write.map_or(0, i64::from);
                assert_eq!(mission, nums(want[2])[0], "mission\n{short}");
                *seen.entry(got.stop.to_string()).or_default() += 1;
            }
        }
        assert_eq!(
            (
                seen["518c2f"],
                seen["51aca2"],
                seen["51b0d0"],
                updated,
                scaled,
                thirds
            ),
            (1000, 705, 295, 632, 499, 341)
        );
    }
}
