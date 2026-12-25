//! The unit AI's direction loop, foreign-stack standing (#114): `0x50ee31` from `0x519b27` to `0x519cc9`, from the unpatched `civ2.bak` routine executed by
//! `tools/ai_hold_check.py` (evidence README §The direction loop's foreign-stack standing).
//!
//! A tile owner (`-0x74`) with no treaty bit 2 or 4 with this civ is skipped to `0x51a01d` (the stack is not a target) unless it is among the civs present (byte
//! `0x60765b`) and, for a role (`-0xe0`) other than 6, five times its reputation byte (`0x5f68c6`) plus the attitude (`0x4546ae`) plus the AI's draw
//! `rand(0, 19)` less 10 is at most 50. A stack of one role 6 unit on a tile with such a treaty, for a unit whose type has attack, next to a city of the unit's own civ
//! (the nearest city to the tile, `0x42fffc`) is worth 60 (`-0x14`): it replaces the best score when higher (`-0xf8`, `-0x34`, `-0xc4`, `-0x4c` = 1 and `-0x60` = 2) and the
//! tile is skipped (`518c2f`). Anything else goes on at `519cc9`.
//!
//! Called by [`super::compose`]. The reputation and attitude bytes and the civs-present byte are inputs; the draw is asked of the caller.

use super::Draw;
use crate::WorldState;
use std::collections::BTreeMap;
use tot_kit::Rules;

/// What the block reads of the unit AI's frame and the tables.
#[derive(Debug, Clone)]
pub struct HoldInputs {
    pub role: i32,
    pub tile: (i32, i32),
    pub owner: i32,
    pub head: i32,
    pub best: i32,
    pub index: i32,
    /// The byte `0x60765b`.
    pub present: u8,
    /// The type's attack byte.
    pub attack: i32,
    pub reputation: [u8; 8],
    pub attitude: [u8; 8],
}

/// What the block did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Hold {
    /// `519cc9`, `51a01d` or `518c2f`.
    pub stop: &'static str,
    /// The frame locals written (final values).
    pub frame: BTreeMap<u32, u32>,
    /// The random draws asked.
    pub draws: Vec<(i32, i32)>,
}

fn put(f: &mut BTreeMap<u32, u32>, off: u32, v: i64) {
    f.insert(off, v as i32 as u32);
}

impl WorldState {
    /// `0x519b27..0x519cc9`; see the module documentation.
    pub fn hold_check(
        &self,
        rules: &Rules,
        unit: usize,
        inp: &HoldInputs,
        rand: &mut Draw,
    ) -> Hold {
        let mut out = Hold {
            stop: "519cc9",
            frame: BTreeMap::new(),
            draws: Vec::new(),
        };
        let Some(u) = self.units.get(unit).filter(|u| u.id != 0) else {
            return out;
        };
        let civ = usize::from(u.owner & 0x0F);
        let treaty = if (0..8).contains(&inp.owner) {
            self.diplomacy[civ & 7][inp.owner as usize]
        } else {
            0
        };
        if treaty & 6 == 0 {
            if (u32::from(inp.present) >> (inp.owner & 31)) & 1 == 0 {
                out.stop = "51a01d";
                return out;
            }
            if inp.role != 6 {
                let who = inp.owner as usize & 7;
                let draw = rand(0, 19);
                out.draws.push((0, 19));
                let score =
                    i32::from(inp.reputation[who]) * 5 + i32::from(inp.attitude[who]) + draw - 10;
                if score > 0x32 {
                    out.stop = "51a01d";
                    return out;
                }
            }
        }
        if treaty & 6 != 0
            && inp.head >= 0
            && rules
                .unit_role(usize::from(self.units[inp.head as usize].type_id))
                .unwrap_or(0) as i8
                == 6
            && self.stack_sum(rules, inp.head, 2) == 1
            && inp.attack != 0
        {
            let (found, _) = self.unit_ai_nearest_city(inp.tile, None);
            let slot = found.map_or(-1, |s| s as i32);
            put(&mut out.frame, 0x134, i64::from(slot));
            let owner = self
                .cities
                .get(slot.max(0) as usize)
                .map_or(0, |c| i32::from(c.owner as u8 as i8));
            if owner == civ as i32 {
                put(&mut out.frame, 0x14, 0x3c);
                if inp.best < 0x3c {
                    put(&mut out.frame, 0xf8, 0x3c);
                    put(&mut out.frame, 0x34, 0x3c);
                    put(&mut out.frame, 0xc4, i64::from(inp.index));
                    put(&mut out.frame, 0x4c, 1);
                    put(&mut out.frame, 0x60, 2);
                }
                out.stop = "518c2f";
            }
        }
        out
    }
}

#[cfg(test)]
mod tests {
    //! The replay of `docs/evidence/ai-hold-vectors.txt`.
    use super::super::recorded;
    use super::*;
    use crate::ai_ferry::ring::tests::{frame_of, nums, ring_world, types_field};

    #[test]
    fn native_hold_vectors() {
        let base = crate::boot(&crate::tests_support::synthetic_save(), 1);
        let mut seen = BTreeMap::<String, usize>::new();
        let mut draws_seen = 0usize;
        for line in include_str!("../../../../docs/evidence/ai-hold-vectors.txt")
            .lines()
            .filter(|l| !l.starts_with('#') && !l.is_empty())
        {
            let (case, outcome) = line.split_once(" -> ").unwrap();
            let f: Vec<&str> = case.split_whitespace().collect();
            assert_eq!(f.len(), 8, "{}", &line[..60.min(line.len())]);
            let g = nums(f[0]);
            let mut w = ring_world(&base, f[1], f[2], f[3], f[4]);
            w.human_mask = g[9] as u8;
            let (rules, _) = types_field(f[5]);
            let mover = nums(f[2].split('+').next().unwrap())[0] as usize;
            let e: Vec<&str> = f[6].split(',').collect();
            let list = |s: &str| -> Vec<u8> { s.split('/').map(|v| v.parse().unwrap()).collect() };
            let inp = HoldInputs {
                role: g[0] as i32,
                tile: (g[1] as i32, g[2] as i32),
                owner: g[3] as i32,
                head: g[4] as i32,
                best: g[5] as i32,
                index: g[6] as i32,
                present: g[7] as u8,
                attack: g[8] as i32,
                reputation: list(e[0]).try_into().unwrap(),
                attitude: list(e[1]).try_into().unwrap(),
            };
            let rand: Vec<i32> = f[7].split('/').map(|v| v.parse().unwrap()).collect();
            let got = w.hold_check(&rules, mover, &inp, &mut recorded(&rand));
            let want: Vec<&str> = outcome.split_whitespace().collect();
            let short = &line[..line.len().min(200)];
            assert_eq!(got.stop, want[0], "stop\n{short}");
            assert_eq!(got.frame, frame_of(want[1]), "frame\n{short}");
            let logged: Vec<(i32, i32)> = want[2]
                .split('+')
                .filter_map(|c| c.strip_prefix("rand:"))
                .map(|c| {
                    let (lo, hi) = c.split_once(':').unwrap();
                    (lo.parse().unwrap(), hi.parse().unwrap())
                })
                .collect();
            assert_eq!(got.draws, logged, "draws\n{short}");
            draws_seen += got.draws.len();
            *seen.entry(got.stop.to_string()).or_default() += 1;
        }
        let count = |k: &str| seen.get(k).copied().unwrap_or(0);
        assert_eq!(
            (
                count("519cc9"),
                count("51a01d"),
                count("518c2f"),
                draws_seen
            ),
            (874, 1096, 30, 294)
        );
    }
}
