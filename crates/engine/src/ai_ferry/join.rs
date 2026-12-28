//! The unit AI's join-city block (#114): `0x50ee31` from `0x51890d` to `0x518a71`, from the unpatched `civ2.bak` routine executed by
//! `tools/ai_join_check.py` (evidence README §The join-city block).
//!
//! With `-0x150` set, when the civ's counter byte (`0x5f6e70 + 3348 * civ + -0xfc`) is above the word `0x61bcaa + 40 * -0xfc` shifted
//! right by 3 (arithmetic) and the unit has a home city (`+0x12` is not `0xff`): a unit with `-0x38` clear whose city `-0x3c` is
//! smaller than 10 joins it (the city's size byte `+0xb` plus one, the unit removed with `0x56c652(unit, 1)`, the city refreshed
//! with `0x4ee094(city)`, a message at the unit's tile `0x467c89`) and the routine returns (`51b0da`); else a valid `-0x3c` equal to
//! `-0x54` and smaller than 10 sends the unit on go-to orders (`0x505b1f(unit, 0x42, x, y)`, the city's tile) and finishes
//! (`51b0d5`); any other state falls to the walk set-up (`518a71`).
//!
//! **Not wired.** The counter and the word are inputs; the message is not modelled.

use crate::WorldState;

/// What the block reads of the unit AI's frame and the tables.
#[derive(Debug, Clone)]
pub struct JoinInputs {
    pub f150: i32,
    pub fc: i32,
    pub f54: i32,
    pub f38: i32,
    pub f3c: i32,
    /// The counter byte `0x5f6e70 + 3348 * civ + -0xfc`.
    pub counter: u8,
    /// The word `0x61bcaa + 40 * -0xfc`.
    pub limit: i16,
}

/// What the block did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JoinBlock {
    /// `518a71`, `51b0da` or `51b0d5`.
    pub stop: &'static str,
    /// The city size written (`slot`, new size byte).
    pub size_write: Option<(usize, u8)>,
    /// The unit was removed (`0x56c652(unit, 1)`) and the city refreshed (`0x4ee094(city)`).
    pub removed: Option<i32>,
    /// The go-to destination of orders `0x42`.
    pub goto: Option<(i32, i32)>,
}

impl WorldState {
    /// `0x51890d..0x518a71`; see the module documentation.
    pub fn join_block(&self, unit: usize, inp: &JoinInputs) -> JoinBlock {
        let mut out = JoinBlock {
            stop: "518a71",
            size_write: None,
            removed: None,
            goto: None,
        };
        let Some(u) = self.units.get(unit).filter(|u| u.id != 0) else {
            return out;
        };
        if inp.f150 == 0
            || i32::from(inp.counter) <= i32::from(inp.limit) >> 3
            || u.home == crate::NO_HOME
        {
            return out;
        }
        // A slot past the table reads the native table's zeroed record.
        let city = |slot: i32| self.cities.get(slot.max(0) as usize);
        let size = |slot: i32| city(slot).map_or(0, |c| i32::from(c.size as u8 as i8));
        if inp.f38 == 0 && size(inp.f3c) < 10 {
            out.size_write = Some((inp.f3c as usize, (size(inp.f3c) + 1) as u8));
            out.removed = Some(inp.f3c);
            out.stop = "51b0da";
            return out;
        }
        if inp.f3c < 0 || inp.fc != inp.f54 || size(inp.f3c) >= 10 {
            return out;
        }
        out.goto = Some(city(inp.f3c).map_or((0, 0), |c| (i32::from(c.x), i32::from(c.y))));
        out.stop = "51b0d5";
        out
    }
}

#[cfg(test)]
mod tests {
    //! The replay of `docs/evidence/ai-join-vectors.txt`.
    use super::*;
    use crate::ai_ferry::ring::tests::{nums, ring_world};
    use std::collections::BTreeMap;

    #[test]
    fn native_join_vectors() {
        let base = crate::boot(&crate::tests_support::synthetic_save(), 1);
        let zero = vec!["0"; 64].join(",");
        let mut seen = BTreeMap::<String, usize>::new();
        for line in include_str!("../../../../docs/evidence/ai-join-vectors.txt")
            .lines()
            .filter(|l| !l.starts_with('#') && !l.is_empty())
        {
            let (case, outcome) = line.split_once(" -> ").unwrap();
            let f: Vec<&str> = case.split_whitespace().collect();
            assert_eq!(f.len(), 4, "{}", &line[..60.min(line.len())]);
            let g = nums(f[0]);
            let mut w = ring_world(&base, f[1], f[2], f[3], &zero);
            w.human_mask = g[7] as u8;
            let mover = nums(f[2].split('+').next().unwrap())[0] as usize;
            let inp = JoinInputs {
                f150: g[0] as i32,
                fc: g[1] as i32,
                f54: g[2] as i32,
                f38: g[3] as i32,
                f3c: g[4] as i32,
                counter: g[5] as u8,
                limit: g[6] as i16,
            };
            let got = w.join_block(mover, &inp);
            let want: Vec<&str> = outcome.split_whitespace().collect();
            let short = &line[..line.len().min(200)];
            assert_eq!(got.stop, want[0], "stop\n{short}");
            assert_eq!(want[1], "-", "frame\n{short}");
            let mut sizes: Vec<i64> = f[1]
                .split('+')
                .filter(|c| *c != "-")
                .map(|c| nums(c.rsplit_once(',').unwrap().0)[4])
                .collect();
            if let Some((slot, new)) = got.size_write {
                if (1..=sizes.len()).contains(&slot) {
                    sizes[slot - 1] = i64::from(new);
                }
            }
            let after: Vec<String> = sizes.iter().map(i64::to_string).collect();
            assert_eq!(
                after.join("/"),
                if sizes.is_empty() {
                    "-".into()
                } else {
                    want[2].to_string()
                },
                "sizes\n{short}"
            );
            let mut calls = Vec::new();
            if let Some(city) = got.removed {
                calls.push(format!("rm:{mover}:1"));
                calls.push(format!("refresh:{city}"));
            }
            if let Some((x, y)) = got.goto {
                calls.push(format!("goto:{mover}:66:{x}:{y}"));
            }
            let calls = if calls.is_empty() {
                "-".to_string()
            } else {
                calls.join("+")
            };
            assert_eq!(calls, want[3], "calls\n{short}");
            *seen.entry(got.stop.to_string()).or_default() += 1;
        }
        let count = |k: &str| seen.get(k).copied().unwrap_or(0);
        assert_eq!(
            (count("518a71"), count("51b0da"), count("51b0d5")),
            (1319, 503, 178)
        );
    }
}
