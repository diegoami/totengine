//! The unit AI's direction loop, direction penalty (#114): `0x50ee31` from `0x519484` to `0x519547`, from the unpatched `civ2.bak` routine
//! executed by `tools/ai_dir_check.py` (evidence README §The direction loop's penalty).
//!
//! An air unit (`-0x144` is 1) replaces the score `-0x14` by the AI's draw `rand(0, 2)`. A unit whose step byte (`+0xd`) is not negative
//! (its last direction) loses twice the square of the turn between that direction and the index `-0x5c`: the absolute difference
//! `-0xc8`, folded to `8 - d` above 4.
//!
//! Called by [`super::compose`]. The draws are asked of the caller.

use super::Draw;
use std::collections::BTreeMap;

/// What the penalty reads.
#[derive(Debug, Clone)]
pub struct PenaltyInputs {
    /// The unit's step byte `+0xd`.
    pub step: i8,
    /// The direction index `-0x5c`.
    pub index: i32,
    /// The score `-0x14`.
    pub score: i32,
    /// `-0x144`.
    pub f144: i32,
}

/// What the penalty did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Penalty {
    /// The frame locals written (final values).
    pub frame: BTreeMap<u32, u32>,
    /// The random draws asked.
    pub draws: Vec<(i32, i32)>,
}

fn put(f: &mut BTreeMap<u32, u32>, off: u32, v: i64) {
    f.insert(off, v as i32 as u32);
}

/// `0x519484..0x519547`.
pub fn direction_penalty(inp: &PenaltyInputs, rand: &mut Draw) -> Penalty {
    let mut out = Penalty {
        frame: BTreeMap::new(),
        draws: Vec::new(),
    };
    let mut score = inp.score;
    if inp.f144 == 1 {
        let value = rand(0, 2);
        out.draws.push((0, 2));
        score = value;
        put(&mut out.frame, 0x14, i64::from(score));
    }
    if inp.step >= 0 {
        let d = i32::from(inp.step) - inp.index;
        let mut c8 = if d > 0 { d } else { -d };
        if c8 > 4 {
            c8 = 8 - c8;
        }
        put(&mut out.frame, 0xc8, i64::from(c8));
        score -= 2 * c8 * c8;
        put(&mut out.frame, 0x14, i64::from(score));
    }
    out
}

#[cfg(test)]
mod tests {
    //! The replay of `docs/evidence/ai-dir-vectors.txt`.
    use super::super::recorded;
    use super::*;
    use crate::ai_ferry::ring::tests::{frame_of, nums};

    #[test]
    fn native_dir_vectors() {
        let (mut air, mut stepped, mut folded) = (0usize, 0usize, 0usize);
        for line in include_str!("../../../../docs/evidence/ai-dir-vectors.txt")
            .lines()
            .filter(|l| !l.starts_with('#') && !l.is_empty())
        {
            let (case, outcome) = line.split_once(" -> ").unwrap();
            let f: Vec<&str> = case.split_whitespace().collect();
            assert_eq!(f.len(), 2, "{line}");
            let g = nums(f[0]);
            let inp = PenaltyInputs {
                step: g[0] as u8 as i8,
                index: g[1] as i32,
                score: g[2] as i32,
                f144: g[3] as i32,
            };
            let rand: Vec<i32> = f[1].split('/').map(|v| v.parse().unwrap()).collect();
            let got = direction_penalty(&inp, &mut recorded(&rand));
            let want: Vec<&str> = outcome.split_whitespace().collect();
            assert_eq!(want[0], "519547", "{line}");
            assert_eq!(got.frame, frame_of(want[1]), "frame\n{line}");
            let logged: Vec<(i32, i32)> = want[2]
                .split('+')
                .filter_map(|c| c.strip_prefix("rand:"))
                .map(|c| {
                    let (lo, hi) = c.split_once(':').unwrap();
                    (lo.parse().unwrap(), hi.parse().unwrap())
                })
                .collect();
            assert_eq!(got.draws, logged, "draws\n{line}");
            air += usize::from(inp.f144 == 1);
            stepped += usize::from(inp.step >= 0);
            folded += usize::from(
                got.frame
                    .get(&0xc8)
                    .is_some_and(|&c| c == 3 || c == 2 || c == 1),
            );
        }
        assert_eq!((air, stepped, folded), (1015, 1578, 1045));
    }
}
