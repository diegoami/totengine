//! The unit AI's finishing block (#114): `0x50ee31` from `0x51add9` to the epilogue `0x51b2ba`, from the unpatched `civ2.bak`
//! routine executed by `tools/ai_tail_check.py` (evidence README §The finishing block). Every role block's closed exits
//! (`jmp 0x51add9`) land here.
//!
//! A unit whose orders are none (`0xff`), `0x10`, 1 or 2 ends its turn: orders `0x10` set the mission byte to `0x30`; a unit
//! of domain 1 gets orders `0xff` and its spent-movement byte raised by the move unit `0x5f5eb8` (and the routine returns at once,
//! without writing the answer `-0xe8`); any other spends its whole movement (`0x56cddc`: the byte becomes the allowance
//! `0x568da2`) and then, without `-0x144` and with a role other than 5, takes orders 1 (2 when the flag word has bit `0x100`,
//! `0xff` when `-0x12c` is set); a role 5 unit or one with `-0x144` set takes orders `0xff`. Orders `0x0c` (also those set above)
//! with the go-to at the unit's own tile arrive: flag `0x80`, orders `0xff`, and a unit with its spent byte set spends its
//! movement again unless it is a role 2 unit whose stack holds no role 4 unit (`0x56b92f(unit, 4)`).
//!
//! [`WorldState::apply_dir`] is the block before it (`0x51aca2..0x51add9`, which runs into the finishing block): direction 8
//! clears the step byte (`+0xd`) and the orders; any other direction adds the tables `0x5d1600`/`0x5d1610` to the unit's tile (the
//! column wrapped, `0x566ae2`), and when that tile is on the map (`0x4030f0`) and the unit's type may stand on it (`0x57073a`) the
//! unit takes go-to orders `0x1c` for it, else orders `0xff` and its movement is spent.
//!
//! **Not wired.** The role-4 count of the stack and the allowance are inputs.

use super::ring::RING;
use crate::site::SiteMap;
use crate::WorldState;
use tot_kit::Rules;

/// `@UNITS_ADVANCED` field G bit `0x10`: the type stands on any terrain (`0x57073a`).
const STANDS_ANYWHERE: u8 = 0x10;

/// What the finishing block reads and writes of the unit record.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TailUnit {
    /// Orders `+0x11` (0xff none).
    pub orders: u8,
    /// Mission byte `+0xe`.
    pub mission: u8,
    /// Flag word `+6`.
    pub flags: u16,
    /// Spent movement `+0xa`.
    pub spent: u8,
    /// The unit's own tile `+0`/`+2`.
    pub at: (i16, i16),
    /// Go-to `+0x14`/`+0x16`.
    pub goto: (i16, i16),
}

/// What the block reads of the unit's type, the stack and the frame.
#[derive(Debug, Clone)]
pub struct TailInputs {
    /// Type domain byte `+9`.
    pub domain: i8,
    /// Type role byte `+0x12`.
    pub role: i8,
    /// The whole movement allowance `0x568da2(unit)`.
    pub allowance: u8,
    /// The move unit `0x5f5eb8`.
    pub move_unit: u8,
    /// Whether the unit's stack holds a role 4 unit (`0x56b92f(unit, 4)` nonzero).
    pub role4_in_stack: bool,
    /// The frame's `-0x144`.
    pub f144: i32,
    /// The frame's `-0x12c`.
    pub f12c: i32,
}

/// What the block did: the unit record afterwards, the spend calls and whether the answer `-0xe8 = 0` was written.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TailOutcome {
    pub unit: TailUnit,
    /// The calls of the spend-all-movement `0x56cddc`.
    pub spends: usize,
    /// The frame write `-0xe8 = 0` (not made on the air-unit exit).
    pub answer_written: bool,
}

/// `0x51add9..0x51b2ba`.
pub fn finish(mut unit: TailUnit, i: &TailInputs) -> TailOutcome {
    let mut spends = 0;
    let mut spend = |unit: &mut TailUnit| {
        unit.spent = i.allowance;
        spends += 1;
    };
    if matches!(unit.orders, 0xff | 0x10 | 1 | 2) {
        if unit.orders == 0x10 {
            unit.mission = 0x30;
        }
        if i.domain == 1 {
            unit.orders = 0xff;
            unit.spent = unit.spent.wrapping_add(i.move_unit);
            return TailOutcome {
                unit,
                spends,
                answer_written: false,
            };
        }
        spend(&mut unit);
        if i.f144 == 0 && i.role != 5 {
            unit.orders = 1;
            if unit.flags & 0x100 != 0 {
                unit.orders = 2;
            }
            if i.f12c != 0 {
                unit.orders = 0xff;
            }
        } else {
            unit.orders = 0xff;
        }
    }
    if unit.orders == 0x0c && unit.goto == unit.at {
        unit.flags |= 0x80;
        unit.orders = 0xff;
        if unit.spent != 0 && (i.role != 2 || i.role4_in_stack) {
            spend(&mut unit);
        }
    }
    TailOutcome {
        unit,
        spends,
        answer_written: true,
    }
}

/// What [`WorldState::apply_dir`] did: the finishing block's outcome, the step byte `+0xd` and the tile written to the
/// frame (`-0xd0`/`-0xe4`; none for direction 8).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ApplyOutcome {
    pub tail: TailOutcome,
    pub step: u8,
    pub tile: Option<(i32, i32)>,
}

impl WorldState {
    /// `0x51aca2..0x51add9`, then the finishing block. `step` is the record byte `+0xd`, `tile` the frame's `-0xd0`/`-0xe4`
    /// and `landing` the active map's landing row.
    #[allow(clippy::too_many_arguments)]
    pub fn apply_dir(
        &self,
        rules: &Rules,
        unit: usize,
        mut rec: TailUnit,
        step: u8,
        dir: i32,
        tile: (i32, i32),
        landing: [i8; 16],
        inp: &TailInputs,
    ) -> ApplyOutcome {
        if dir == 8 {
            rec.orders = 0xff;
            return ApplyOutcome {
                tail: finish(rec, inp),
                step: 0xff,
                tile: None,
            };
        }
        let (dx, dy) = RING[dir as usize & 7];
        let x = self.wrap_x(dx + tile.0);
        let y = dy + tile.1;
        let sites = SiteMap::from_world(self);
        let mut sites = sites;
        sites.landing = [landing; 4];
        let anywhere = self.units.get(unit).is_some_and(|u| {
            rules.unit_advanced_flags(usize::from(u.type_id)) & STANDS_ANYWHERE != 0
        });
        let mut pre_spends = 0;
        if sites.inside(x, y) && (anywhere || !sites.site_c(x, y, 0)) {
            rec.orders = 0x1c;
            rec.goto = (x as i16, y as i16);
        } else {
            rec.orders = 0xff;
            rec.spent = inp.allowance;
            pre_spends = 1;
        }
        let mut tail = finish(rec, inp);
        tail.spends += pre_spends;
        ApplyOutcome {
            tail,
            step,
            tile: Some((x, y)),
        }
    }
}

#[cfg(test)]
mod tests {
    //! The replay of `docs/evidence/ai-tail-vectors.txt`.
    use super::*;
    use crate::ai_ferry::ring::tests::{frame_of, nums, ring_world, types_field};
    use std::collections::BTreeMap;

    #[test]
    fn native_tail_vectors() {
        let mut seen = BTreeMap::<&str, usize>::new();
        let (mut spent_calls, mut arrivals, mut air) = (0usize, 0usize, 0usize);
        for line in include_str!("../../../../docs/evidence/ai-tail-vectors.txt")
            .lines()
            .filter(|l| !l.starts_with('#') && !l.is_empty())
        {
            let (case, outcome) = line.split_once(" -> ").unwrap();
            let f: Vec<&str> = case.split_whitespace().collect();
            assert_eq!(f.len(), 4, "{}", &line[..60.min(line.len())]);
            let (a, b) = (nums(f[0]), nums(f[1]));
            let unit = TailUnit {
                orders: b[0] as u8,
                mission: b[5] as u8,
                flags: b[1] as u16,
                spent: b[2] as u8,
                at: (a[2] as i16, a[3] as i16),
                goto: (b[3] as i16, b[4] as i16),
            };
            let inp = TailInputs {
                domain: a[0] as i8,
                role: a[1] as i8,
                allowance: nums(f[2])[0] as u8,
                move_unit: a[4] as u8,
                role4_in_stack: f[3].split('/').any(|r| r == "4"),
                f144: a[5] as i32,
                f12c: a[6] as i32,
            };
            let before = unit.clone();
            let got = finish(unit, &inp);
            let want: Vec<&str> = outcome.split_whitespace().collect();
            let short = &line[..line.len().min(200)];
            assert_eq!(want[0], "51b2ba", "{short}");
            assert_eq!(
                if got.answer_written { "e8=0" } else { "-" },
                want[1],
                "frame\n{short}"
            );
            let after = nums(want[2]);
            assert_eq!(
                (
                    i64::from(got.unit.orders),
                    i64::from(got.unit.mission),
                    i64::from(got.unit.flags),
                    i64::from(got.unit.spent)
                ),
                (after[0], after[1], after[2], after[3]),
                "record\n{short}"
            );
            let calls = if want[3] == "-" {
                0
            } else {
                want[3].split('+').count()
            };
            assert!(want[3] == "-" || want[3].split('+').all(|c| c.starts_with("spend:")));
            assert_eq!(got.spends, calls, "spends\n{short}");
            spent_calls += got.spends;
            arrivals += usize::from(got.unit.flags & 0x80 != before.flags & 0x80);
            air += usize::from(!got.answer_written);
            *seen.entry("51b2ba").or_default() += 1;
        }
        assert_eq!(seen["51b2ba"], 2000);
        assert_eq!((spent_calls, arrivals, air), (665, 126, 535), "counts");
    }

    #[test]
    fn native_apply_vectors() {
        let base = crate::boot(&crate::tests_support::synthetic_save(), 1);
        let zero = vec!["0"; 64].join(",");
        let (mut ordered, mut refused, mut stepped, mut blocked_air) =
            (0usize, 0usize, 0usize, 0usize);
        for line in include_str!("../../../../docs/evidence/ai-apply-vectors.txt")
            .lines()
            .filter(|l| !l.starts_with('#') && !l.is_empty())
        {
            let (case, outcome) = line.split_once(" -> ").unwrap();
            let f: Vec<&str> = case.split_whitespace().collect();
            assert_eq!(f.len(), 6, "{}", &line[..60.min(line.len())]);
            let g = nums(f[0]);
            let w = ring_world(&base, "-", f[1], f[2], &zero);
            let (rules, landing) = types_field(f[3]);
            let mover = nums(f[1].split('+').next().unwrap())[0] as usize;
            let r = nums(f[4]);
            let at = (w.units[mover].x as i16, w.units[mover].y as i16);
            let rec = TailUnit {
                orders: r[0] as u8,
                mission: r[5] as u8,
                flags: r[1] as u16,
                spent: r[2] as u8,
                at,
                goto: (r[3] as i16, r[4] as i16),
            };
            let inp = TailInputs {
                domain: g[1] as i8,
                role: g[2] as i8,
                allowance: r[6] as u8,
                move_unit: g[3] as u8,
                role4_in_stack: f[5].split('/').any(|v| v == "4"),
                f144: g[4] as i32,
                f12c: g[5] as i32,
            };
            let got = w.apply_dir(
                &rules,
                mover,
                rec.clone(),
                0x55,
                g[0] as i32,
                (i32::from(at.0), i32::from(at.1)),
                landing,
                &inp,
            );
            let want: Vec<&str> = outcome.split_whitespace().collect();
            let short = &line[..line.len().min(200)];
            assert_eq!(want[0], "51b2ba", "{short}");
            let mut frame = BTreeMap::new();
            if let Some((x, y)) = got.tile {
                frame.insert(0xd0, x as u32);
                frame.insert(0xe4, y as u32);
            }
            if got.tail.answer_written {
                frame.insert(0xe8, 0);
            }
            assert_eq!(frame, frame_of(want[1]), "frame\n{short}");
            let after = nums(want[2]);
            let u = &got.tail.unit;
            assert_eq!(
                [
                    i64::from(u.orders),
                    i64::from(u.mission),
                    i64::from(u.flags),
                    i64::from(u.spent),
                    i64::from(got.step),
                    i64::from(u.goto.0),
                    i64::from(u.goto.1)
                ],
                [after[0], after[1], after[2], after[3], after[4], after[5], after[6]],
                "record\n{short}"
            );
            let calls = if want[3] == "-" {
                0
            } else {
                want[3].split('+').count()
            };
            assert_eq!(got.tail.spends, calls, "spends\n{short}");
            ordered += usize::from(u.goto != rec.goto);
            refused += usize::from(got.tile.is_some() && u.goto == rec.goto);
            stepped += usize::from(got.step == 0xff);
            blocked_air += usize::from(!got.tail.answer_written);
        }
        assert_eq!(
            (ordered, refused, stepped, blocked_air),
            (1305, 468, 227, 339),
            "counts"
        );
    }
}
