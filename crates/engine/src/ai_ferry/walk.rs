//! The unit AI's walk set-up (#114): `0x50ee31` from `0x518a71` to the direction loop `0x518c2a`, from the unpatched `civ2.bak`
//! routine executed by `tools/ai_walk_check.py` (evidence README §The walk set-up).
//!
//! It resets `-0x34` and `-0xf8` to -999, the direction `-0xc4` to 8, `-0x64` and `-0x4c` to 0. A role 4 unit (`-0xe0`) with `-0x38`
//! set whose stack counts above 1 (`0x56b64b(unit, 2)`) on go-to orders sets `-0xa0`. A foreign unit that is not allied beside the unit
//! on the same kind of terrain (`0x56b1d3`) clears the unit's step byte (`+0xd = 0xff`); else `-0x64` is 1 unless `-0xa0` is set. In a
//! scenario (`0x607640` bit `0x80` with `0x5f5e50` bit 8) `-0x64` is 0 either way. A role 1 unit takes role 0 when the best type `-0x104`
//! attacks above its defense and the landmass mark byte (`0x5f7170[civ][-0xfc]`) lacks bit `0x10`, or when it attacks at least as much
//! as it defends and `-0xf4` is clear. `-0x5c` starts the loop at 0.
//!
//! **Not wired.** The best type's attack and defense, the mark byte and the two flag words are inputs.

use crate::WorldState;
use std::collections::BTreeMap;
use tot_kit::Rules;

/// What the set-up reads of the unit AI's frame and the tables.
#[derive(Debug, Clone)]
pub struct WalkInputs {
    pub role: i32,
    pub f38: i32,
    pub fa0: i32,
    pub ff4: i32,
    /// The best type's attack and defense bytes.
    pub attack: i8,
    pub defense: i8,
    /// The mark byte `0x5f7170 + 3348 * civ + -0xfc`.
    pub mark: u8,
    /// The words `0x607640` and `0x5f5e50`.
    pub game_word: u16,
    pub option_word: u16,
}

/// What the set-up did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WalkSetup {
    /// The frame locals written (final values).
    pub frame: BTreeMap<u32, u32>,
    /// The step byte `+0xd` written (`0xff`), if any.
    pub step_write: Option<u8>,
}

fn put(f: &mut BTreeMap<u32, u32>, off: u32, v: i64) {
    f.insert(off, v as i32 as u32);
}

impl WorldState {
    /// `0x518a71..0x518c2a`; see the module documentation.
    pub fn walk_setup(&self, rules: &Rules, unit: usize, inp: &WalkInputs) -> WalkSetup {
        let mut out = WalkSetup {
            frame: BTreeMap::new(),
            step_write: None,
        };
        let Some(u) = self.units.get(unit).filter(|u| u.id != 0) else {
            return out;
        };
        for (off, v) in [(0x34, -999), (0xf8, -999), (0xc4, 8), (0x64, 0), (0x4c, 0)] {
            put(&mut out.frame, off, v);
        }
        let civ = usize::from(u.owner & 0x0F);
        let mut fa0 = inp.fa0;
        if inp.role == 4
            && inp.f38 != 0
            && self.stack_sum(rules, unit as i32, 2) > 1
            && u.orders == 0x0c
        {
            fa0 = 1;
            put(&mut out.frame, 0xa0, 1);
        }
        if self.adjacent_enemy((i32::from(u.x), i32::from(u.y)), civ) >= 0 {
            out.step_write = Some(0xff);
        } else {
            put(&mut out.frame, 0x64, i64::from(fa0 == 0));
        }
        if inp.game_word & 0x80 != 0 && inp.option_word & 8 != 0 {
            put(&mut out.frame, 0x64, 0);
        }
        if inp.role == 1 {
            if inp.attack > inp.defense && inp.mark & 0x10 == 0 {
                put(&mut out.frame, 0xe0, 0);
            }
            if inp.attack >= inp.defense && inp.ff4 == 0 {
                put(&mut out.frame, 0xe0, 0);
            }
        }
        put(&mut out.frame, 0x5c, 0);
        out
    }
}

#[cfg(test)]
mod tests {
    //! The replay of `docs/evidence/ai-walk-vectors.txt`.
    use super::*;
    use crate::ai_ferry::ring::tests::{frame_of, nums, ring_world, types_field};

    #[test]
    fn native_walk_vectors() {
        let base = crate::boot(&crate::tests_support::synthetic_save(), 1);
        let (mut steps, mut role_zero, mut fa0_set, mut scenario) =
            (0usize, 0usize, 0usize, 0usize);
        for line in include_str!("../../../../docs/evidence/ai-walk-vectors.txt")
            .lines()
            .filter(|l| !l.starts_with('#') && !l.is_empty())
        {
            let (case, outcome) = line.split_once(" -> ").unwrap();
            let f: Vec<&str> = case.split_whitespace().collect();
            assert_eq!(f.len(), 7, "{}", &line[..60.min(line.len())]);
            let g = nums(f[0]);
            let mut w = ring_world(&base, f[1], f[2], f[3], f[4]);
            w.human_mask = g[10] as u8;
            let (rules, _) = types_field(f[5]);
            let mover = nums(f[2].split('+').next().unwrap())[0] as usize;
            w.units[mover].orders = nums(f[6])[0] as u8;
            let inp = WalkInputs {
                role: g[0] as i32,
                f38: g[1] as i32,
                fa0: g[2] as i32,
                ff4: g[3] as i32,
                attack: g[5] as i8,
                defense: g[6] as i8,
                mark: g[7] as u8,
                game_word: g[8] as u16,
                option_word: g[9] as u16,
            };
            let got = w.walk_setup(&rules, mover, &inp);
            let want: Vec<&str> = outcome.split_whitespace().collect();
            let short = &line[..line.len().min(200)];
            assert_eq!(want[0], "518c2a", "{short}");
            assert_eq!(got.frame, frame_of(want[1]), "frame\n{short}");
            let step = got.step_write.map_or(0x55, i64::from);
            assert_eq!(step, nums(want[2])[0], "step\n{short}");
            steps += usize::from(got.step_write.is_some());
            role_zero += usize::from(got.frame.contains_key(&0xe0));
            fa0_set += usize::from(got.frame.contains_key(&0xa0));
            scenario += usize::from(inp.game_word & 0x80 != 0 && inp.option_word & 8 != 0);
        }
        assert_eq!((steps, role_zero, fa0_set, scenario), (570, 245, 113, 426));
    }
}
