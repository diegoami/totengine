//! The unit AI's direction loop, foreign-stack pre-checks (#114): `0x50ee31` from `0x519949` to `0x519b27`, from the unpatched `civ2.bak` routine
//! executed by `tools/ai_foe_check.py` (evidence README §The direction loop's foreign-stack checks).
//!
//! An empty tile (`-0x50` negative) goes on to the empty-tile scoring (`51a65f`); a tile held by the unit's own civ takes the unit type's defense off the
//! score (`51a634`). A foreign stack sets `-0x118 = 1` and `-0xa8 = 0`; it is skipped (`518c2f`) by a unit with `-0x154` set, by a role 7 type, by a sea
//! transport (`-0x144` is 2 and the type's hold byte is set) with attack 2 or less against a land tile, or, when the unit's own stack counts above 1, whose
//! stack head's defense is at least its attack or whose attack is at most the head's defense; and an own tile that is ocean for a unit with `-0x144` clear whose
//! type lacks flag 4. Anything else goes on at `519b27`.
//!
//! **Not wired.** The types' attack, defense, hold and flag bytes are inputs.

use crate::site::SiteMap;
use crate::WorldState;
use std::collections::BTreeMap;
use tot_kit::Rules;

/// The unit type bytes the checks read: attack `+0xc`, defense `+0xd`, hold `+0x11` and the low flag byte `+4`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TypeStat {
    pub attack: i32,
    pub defense: i32,
    pub hold: i32,
    pub flags: u8,
}

/// What the checks read of the unit AI's frame and the tables.
#[derive(Debug, Clone)]
pub struct FoeInputs {
    pub f154: i32,
    pub f144: i32,
    /// The neighbour tile `-0x17c`/`-0x70`, its owner `-0x74` and the stack unit `-0x50`.
    pub tile: (i32, i32),
    pub owner: i32,
    pub head: i32,
    /// The bytes of every unit type present.
    pub stats: BTreeMap<u8, TypeStat>,
}

/// What the checks did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Foe {
    /// `519b27`, `51a65f`, `51a634` or `518c2f`.
    pub stop: &'static str,
    /// The frame locals written (final values).
    pub frame: BTreeMap<u32, u32>,
}

fn put(f: &mut BTreeMap<u32, u32>, off: u32, v: i64) {
    f.insert(off, v as i32 as u32);
}

impl WorldState {
    /// `0x519949..0x519b27`; see the module documentation.
    pub fn foe_checks(&self, rules: &Rules, unit: usize, inp: &FoeInputs) -> Foe {
        let mut out = Foe {
            stop: "518c2f",
            frame: BTreeMap::new(),
        };
        let Some(u) = self.units.get(unit).filter(|u| u.id != 0) else {
            return out;
        };
        let civ = i32::from(u.owner & 0x0F);
        if inp.head < 0 {
            out.stop = "51a65f";
            return out;
        }
        if inp.owner == civ {
            out.stop = "51a634";
            return out;
        }
        put(&mut out.frame, 0x118, 1);
        put(&mut out.frame, 0xa8, 0);
        let sites = SiteMap::from_world(self);
        let stat = |id: u8| {
            inp.stats.get(&id).copied().unwrap_or(TypeStat {
                attack: 0,
                defense: 0,
                hold: 0,
                flags: 0,
            })
        };
        let me = stat(u.type_id);
        if inp.f154 != 0 {
            return out;
        }
        if rules.unit_role(usize::from(u.type_id)).unwrap_or(0) as i8 == 7 {
            return out;
        }
        if inp.f144 == 2 && me.hold != 0 {
            if !sites.is_ocean(inp.tile.0, inp.tile.1, 0) && me.attack <= 2 {
                return out;
            }
            if self.stack_sum(rules, unit as i32, 2) > 1 {
                let foe = stat(self.units[inp.head as usize].type_id);
                if foe.defense >= me.attack || foe.attack <= me.defense {
                    return out;
                }
            }
        }
        if sites.is_ocean(i32::from(u.x), i32::from(u.y), 0) && inp.f144 == 0 && me.flags & 4 == 0 {
            return out;
        }
        out.stop = "519b27";
        out
    }
}

#[cfg(test)]
mod tests {
    //! The replay of `docs/evidence/ai-foe-vectors.txt`.
    use super::*;
    use crate::ai_ferry::ring::tests::{frame_of, nums, ring_world, types_field};

    #[test]
    fn native_foe_vectors() {
        let base = crate::boot(&crate::tests_support::synthetic_save(), 1);
        let zero = vec!["0"; 64].join(",");
        let mut seen = BTreeMap::<String, usize>::new();
        for line in include_str!("../../../../docs/evidence/ai-foe-vectors.txt")
            .lines()
            .filter(|l| !l.starts_with('#') && !l.is_empty())
        {
            let (case, outcome) = line.split_once(" -> ").unwrap();
            let f: Vec<&str> = case.split_whitespace().collect();
            assert_eq!(f.len(), 6, "{}", &line[..60.min(line.len())]);
            let g = nums(f[0]);
            let mut w = ring_world(&base, f[1], f[2], f[3], &zero);
            w.human_mask = g[6] as u8;
            let (rules, _) = types_field(f[4]);
            let mover = nums(f[2].split('+').next().unwrap())[0] as usize;
            let stats = f[5]
                .split('+')
                .map(|e| {
                    let v: Vec<i64> = e.split(':').map(|n| n.parse().unwrap()).collect();
                    (
                        v[0] as u8,
                        TypeStat {
                            attack: v[1] as i32,
                            defense: v[2] as i32,
                            hold: v[3] as i32,
                            flags: v[4] as u8,
                        },
                    )
                })
                .collect();
            let inp = FoeInputs {
                f154: g[0] as i32,
                f144: g[1] as i32,
                tile: (g[2] as i32, g[3] as i32),
                owner: g[4] as i32,
                head: g[5] as i32,
                stats,
            };
            let got = w.foe_checks(&rules, mover, &inp);
            let want: Vec<&str> = outcome.split_whitespace().collect();
            let short = &line[..line.len().min(200)];
            assert_eq!(got.stop, want[0], "stop\n{short}");
            assert_eq!(got.frame, frame_of(want[1]), "frame\n{short}");
            *seen.entry(got.stop.to_string()).or_default() += 1;
        }
        let count = |k: &str| seen.get(k).copied().unwrap_or(0);
        assert_eq!(
            (
                count("519b27"),
                count("51a65f"),
                count("51a634"),
                count("518c2f")
            ),
            (485, 313, 712, 490)
        );
    }
}
