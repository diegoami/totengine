//! The unit AI's direction loop, stack capture (#114): `0x50ee31` from `0x519cc9` to the loop's next tile `0x518c2f`, from the unpatched `civ2.bak`
//! routine executed by `tools/ai_seize_check.py` (evidence README §The direction loop's stack capture).
//!
//! A role 6 unit with `-0xf4` set (not 5) skips the tile when the owner (`-0x74`) has a treaty bit 2 or 4 with this civ; any other role skips unless
//! `-0xf4` is clear and the role is 0. A role 6 unit or one at its nearest city (`-0x3c` = `-0x84`) with the byte `0x607658` below 3, and a stack whose unit
//! has orders 2, needs a civ present (`0x60765b`) that this civ treats as hostile (`0x45485b`, [`WorldState::ai_hostile`]). A land unit
//! (`-0x144` clear) then wants the tile owner to be among the civs present or at peace with at least one of them, no civ present to hold a city on the
//! landmass `-0xfc` (`0x5f6e70`), a stack of one and no city on the tile; with a draw `rand(0, 7)` of 0, or a nearest city `-0x84` whose owner is present, the
//! stack is captured (`0x4a7eb3(-0x50, civ)`, reported). Every path ends at `518c2f`.
//!
//! Called by [`super::compose`]. The civs-present byte and the city counts are inputs, the draw is asked of the caller; the capture is reported.

use super::Draw;
use crate::site::SiteMap;
use crate::WorldState;
use std::collections::BTreeMap;
use tot_kit::Rules;

/// What the block reads of the unit AI's frame and the tables.
#[derive(Debug, Clone)]
pub struct SeizeInputs {
    pub role: i32,
    pub f4: i32,
    pub f84: i32,
    pub f3c: i32,
    pub f144: i32,
    pub tile: (i32, i32),
    pub owner: i32,
    pub head: i32,
    /// The byte `0x60765b`, the byte `0x607658` and the orders of the stack's unit.
    pub present: u8,
    pub b658: u8,
    pub head_orders: u8,
    /// The city counts `0x5f6e70[civ][-0xfc]` of the civs 0..8.
    pub counts: [u8; 8],
}

/// What the block did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Seize {
    /// The frame locals written (final values).
    pub frame: BTreeMap<u32, u32>,
    /// The random draws asked.
    pub draws: Vec<(i32, i32)>,
    /// The capture `0x4a7eb3(unit, civ)`.
    pub capture: Option<(i32, i32)>,
}

fn put(f: &mut BTreeMap<u32, u32>, off: u32, v: i64) {
    f.insert(off, v as i32 as u32);
}

impl WorldState {
    /// `0x519cc9..0x518c2f`; see the module documentation.
    pub fn seize_check(
        &self,
        rules: &Rules,
        unit: usize,
        inp: &SeizeInputs,
        rand: &mut Draw,
    ) -> Seize {
        let mut out = Seize {
            frame: BTreeMap::new(),
            draws: Vec::new(),
            capture: None,
        };
        let Some(u) = self.units.get(unit).filter(|u| u.id != 0) else {
            return out;
        };
        let civ = usize::from(u.owner & 0x0F);
        let treaty = |a: usize, b: i32| -> u32 {
            if (0..8).contains(&b) {
                self.diplomacy[a & 7][b as usize]
            } else {
                0
            }
        };
        let present = |k: i32| (u32::from(inp.present) >> (k & 31)) & 1 != 0;
        if inp.role == 6 {
            if inp.f4 != 0 && inp.f4 != 5 && treaty(civ, inp.owner) & 6 != 0 {
                return out;
            }
        } else if inp.f4 != 0 || inp.role != 0 {
            return out;
        }
        let at_home = inp.role == 6 || inp.f3c == inp.f84;
        if !(at_home && inp.b658 >= 3) {
            if inp.head < 0 || inp.head_orders != 2 {
                return out;
            }
            let mut c8 = 0;
            put(&mut out.frame, 0xc8, 0);
            for k in 1..8 {
                if present(k) && self.ai_hostile(civ, k as usize) {
                    c8 = 1;
                    put(&mut out.frame, 0xc8, 1);
                }
            }
            put(&mut out.frame, 0x14c, 8);
            if c8 == 0 {
                return out;
            }
        }
        if inp.f144 != 0 {
            return out;
        }
        let mut c8 = 0;
        put(&mut out.frame, 0xc8, 0);
        if !present(inp.owner) {
            for k in 1..8 {
                if present(k) && !self.ai_hostile(inp.owner as usize & 7, k as usize) {
                    c8 = 1;
                    put(&mut out.frame, 0xc8, 1);
                }
            }
            put(&mut out.frame, 0x14c, 8);
        }
        if c8 != 0 {
            return out;
        }
        put(&mut out.frame, 0xc8, 1);
        let mut empty = true;
        let mut k = 1;
        put(&mut out.frame, 0x14c, 1);
        while k < 8 {
            put(&mut out.frame, 0x14c, i64::from(k));
            if present(k) && inp.counts[k as usize] != 0 {
                empty = false;
                put(&mut out.frame, 0xc8, 0);
                break;
            }
            k += 1;
        }
        if k >= 8 {
            put(&mut out.frame, 0x14c, 8);
        }
        if !empty {
            return out;
        }
        if self.stack_sum(rules, inp.head, 2) > 1 {
            return out;
        }
        let sites = SiteMap::from_world(self);
        if sites.city_owner(inp.tile.0, inp.tile.1, 0) >= 0 {
            return out;
        }
        let draw = rand(0, 7);
        out.draws.push((0, 7));
        let nearest_owner = (inp.f84 >= 0).then(|| {
            self.cities
                .get(inp.f84 as usize)
                .map_or(0, |c| i32::from(c.owner as u8))
        });
        if draw == 0 || nearest_owner.is_some_and(present) {
            out.capture = Some((inp.head, civ as i32));
        }
        out
    }
}

#[cfg(test)]
mod tests {
    //! The replay of `docs/evidence/ai-seize-vectors.txt`.
    use super::super::recorded;
    use super::*;
    use crate::ai_ferry::ring::tests::{frame_of, nums, ring_world, types_field};

    #[test]
    fn native_seize_vectors() {
        let base = crate::boot(&crate::tests_support::synthetic_save(), 1);
        let (mut captures, mut draws_seen, mut frames) = (0usize, 0usize, 0usize);
        for line in include_str!("../../../../docs/evidence/ai-seize-vectors.txt")
            .lines()
            .filter(|l| !l.starts_with('#') && !l.is_empty())
        {
            let (case, outcome) = line.split_once(" -> ").unwrap();
            let f: Vec<&str> = case.split_whitespace().collect();
            assert_eq!(f.len(), 8, "{}", &line[..60.min(line.len())]);
            let g = nums(f[0]);
            let mut w = ring_world(&base, f[1], f[2], f[3], f[4]);
            w.human_mask = g[13] as u8;
            let (rules, _) = types_field(f[5]);
            let mover = nums(f[2].split('+').next().unwrap())[0] as usize;
            let e: Vec<&str> = f[6].split(',').collect();
            let counts: Vec<u8> = e[0].split('/').map(|v| v.parse().unwrap()).collect();
            for (n, v) in e[1].split('/').enumerate() {
                w.ai_state.attitudes[n / 8][n % 8] = v.parse().unwrap();
            }
            let inp = SeizeInputs {
                role: g[0] as i32,
                f4: g[1] as i32,
                f84: g[2] as i32,
                f3c: g[3] as i32,
                f144: g[5] as i32,
                tile: (g[6] as i32, g[7] as i32),
                owner: g[8] as i32,
                head: g[9] as i32,
                present: g[10] as u8,
                b658: g[11] as u8,
                head_orders: g[12] as u8,
                counts: counts.try_into().unwrap(),
            };
            let rand: Vec<i32> = f[7].split('/').map(|v| v.parse().unwrap()).collect();
            let got = w.seize_check(&rules, mover, &inp, &mut recorded(&rand));
            let want: Vec<&str> = outcome.split_whitespace().collect();
            let short = &line[..line.len().min(200)];
            assert_eq!(want[0], "518c2f", "{short}");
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
            let calls: Vec<&str> = want[2]
                .split('+')
                .filter(|c| c.starts_with("capture:"))
                .collect();
            let expected = got.capture.map(|(a, b)| format!("capture:{a}:{b}"));
            assert_eq!(
                expected.as_deref(),
                calls.first().copied(),
                "capture\n{short}"
            );
            captures += usize::from(got.capture.is_some());
            draws_seen += got.draws.len();
            frames += usize::from(got.frame.contains_key(&0x14c));
        }
        assert_eq!((captures, draws_seen, frames), (674, 796, 1096));
    }
}
