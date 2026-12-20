//! The unit AI's direction loop, territory score (#114): `0x50ee31` from `0x519547` to `0x519949`, from the unpatched `civ2.bak` routine
//! executed by `tools/ai_terr_check.py` (evidence README §The direction loop's territory score).
//!
//! On an empty tile (`-0x50` negative) that is not ocean, for a unit whose type role is below 5: within 3 of the nearest city `-0x84`
//! (`-0x178`), a city of another civ that has a treaty bit 2 or 4 with this one, no alliance (bit 8), and either bit 4 or an attitude
//! (`0x4546ae`) below 50, sets `-0xc0` and adds 5 when the tile is farther from it than `-0x178` (at most 2), skips the tile (`518c2f`) when nearer
//! and takes 5 when equally far (`0x566dad`). A tile claimed by another civ (`0x57024c`) with such a treaty skips the tile when the treaty bit is 4,
//! the reputation (`0x5f68c6`) is within 6 of the pair counter (`0x5f68f0`) and `-0xc0` is clear, and otherwise costs 5, 3 more on a tile with
//! improvements bits `0x1c`, unless the attitude is 50 or more. The tile owner's alliance bit 8 (`-0x74`) costs 6.
//!
//! **Not wired.** The reputation, pair counters and attitudes are inputs.

use crate::placement::diamond_distance;
use crate::site::SiteMap;
use crate::WorldState;
use std::collections::BTreeMap;
use tot_kit::Rules;

/// What the block reads of the unit AI's frame and the civ tables.
#[derive(Debug, Clone)]
pub struct TerrInputs {
    pub f178: i32,
    pub f84: i32,
    /// The score `-0x14`.
    pub score: i32,
    /// The neighbour tile `-0x17c`/`-0x70`, its owner `-0x74` and the unit `-0x50`.
    pub tile: (i32, i32),
    pub owner: i32,
    pub head: i32,
    /// The reputation bytes `0x5f68c6 + 3348 * civ`, the pair counters `0x5f68f0 + 3348 * me + other` (read at `me`) and the attitudes
    /// `0x5f68e8 + 3348 * me + other`.
    pub reputation: [u8; 8],
    pub pair: [i8; 8],
    pub attitude: [u8; 8],
}

/// What the block did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Territory {
    /// `519949` or `518c2f` (the tile is skipped).
    pub stop: &'static str,
    /// The frame locals written (final values).
    pub frame: BTreeMap<u32, u32>,
}

fn put(f: &mut BTreeMap<u32, u32>, off: u32, v: i64) {
    f.insert(off, v as i32 as u32);
}

impl WorldState {
    /// `0x519547..0x519949`; see the module documentation.
    pub fn territory(&self, rules: &Rules, unit: usize, inp: &TerrInputs) -> Territory {
        let mut out = Territory {
            stop: "519949",
            frame: BTreeMap::new(),
        };
        let Some(u) = self.units.get(unit).filter(|u| u.id != 0) else {
            return out;
        };
        let civ = usize::from(u.owner & 0x0F);
        let (x, y) = inp.tile;
        let sites = SiteMap::from_world(self);
        let treaty = |other: i32| -> u32 {
            if (0..8).contains(&other) {
                self.diplomacy[civ & 7][other as usize]
            } else {
                0
            }
        };
        put(&mut out.frame, 0x118, 0);
        put(&mut out.frame, 0xc0, 0);
        let mut score = inp.score;
        // The original's `add`/`sub` write the local only when they run.
        let mut written = false;
        let mut near = false;
        let own_role = rules.unit_role(usize::from(u.type_id)).unwrap_or(0) as i8;
        if inp.head < 0 && !sites.is_ocean(x, y, 0) && own_role < 5 {
            if inp.f178 <= 3 {
                put(&mut out.frame, 0x134, i64::from(inp.f84));
                let city = self.cities.get(inp.f84.max(0) as usize);
                let (cx, cy, cowner) = city.map_or((0, 0, 0), |c| {
                    (
                        i32::from(c.x),
                        i32::from(c.y),
                        i32::from(c.owner as u8 as i8),
                    )
                });
                if cowner != civ as i32 {
                    let word = treaty(cowner);
                    if word & 6 != 0
                        && word & 8 == 0
                        && (word & 4 != 0 || inp.attitude[cowner as usize & 7] < 0x32)
                    {
                        let d = diamond_distance(sites.width, sites.flat, cx, cy, x, y);
                        put(&mut out.frame, 0x6c, i64::from(d));
                        if d > inp.f178 && inp.f178 <= 2 {
                            score += 5;
                            written = true;
                            near = true;
                            put(&mut out.frame, 0xc0, 1);
                        }
                        if d < inp.f178 {
                            out.stop = "518c2f";
                            return out;
                        }
                        if d == inp.f178 {
                            score -= 5;
                            written = true;
                        }
                    }
                }
            }
            let claim = sites.quality_bits(x, y, 0);
            put(&mut out.frame, 0x58, i64::from(claim));
            if claim > 0 && claim != civ as i32 {
                let word = treaty(claim);
                if word & 6 != 0 && word & 8 == 0 {
                    let q = claim as usize & 7;
                    // (The pair counter is read at the unit's own civ: `0x5f68f0 + 3348 * me + me`.)
                    let within = i32::from(inp.reputation[q]) - i32::from(inp.pair[civ & 7]) <= 6;
                    if word & 4 != 0 && within && !near {
                        if written {
                            put(&mut out.frame, 0x14, i64::from(score));
                        }
                        out.stop = "518c2f";
                        return out;
                    }
                    if (word & 4 != 0 && within) || inp.attitude[q] < 0x32 {
                        score -= 5;
                        written = true;
                        let flags = i32::from(sites.record(x, y, 0)[1]);
                        put(&mut out.frame, 0x10, i64::from(flags));
                        if flags & 0x1c != 0 {
                            score -= 3;
                        }
                    }
                }
            }
        }
        if treaty(inp.owner) & 8 != 0 {
            score -= 6;
            written = true;
        }
        if written {
            put(&mut out.frame, 0x14, i64::from(score));
        }
        out
    }
}

#[cfg(test)]
mod tests {
    //! The replay of `docs/evidence/ai-terr-vectors.txt`.
    use super::*;
    use crate::ai_ferry::ring::tests::{frame_of, nums, ring_world, types_field};

    #[test]
    fn native_terr_vectors() {
        let base = crate::boot(&crate::tests_support::synthetic_save(), 1);
        let mut seen = BTreeMap::<String, usize>::new();
        let (mut claims, mut nears) = (0usize, 0usize);
        for line in include_str!("../../../../docs/evidence/ai-terr-vectors.txt")
            .lines()
            .filter(|l| !l.starts_with('#') && !l.is_empty())
        {
            let (case, outcome) = line.split_once(" -> ").unwrap();
            let f: Vec<&str> = case.split_whitespace().collect();
            assert_eq!(f.len(), 7, "{}", &line[..60.min(line.len())]);
            let g = nums(f[0]);
            let mut w = ring_world(&base, f[1], f[2], f[3], f[4]);
            w.human_mask = g[8] as u8;
            let (rules, _) = types_field(f[5]);
            let mover = nums(f[2].split('+').next().unwrap())[0] as usize;
            let e: Vec<&str> = f[6].split(',').collect();
            let list = |s: &str| -> Vec<i64> { s.split('/').map(|v| v.parse().unwrap()).collect() };
            let tile = (g[3] as i32, g[4] as i32);
            let i = w.map.stored_index(tile.0 as u16, tile.1 as u16).unwrap();
            w.map.site_bits[i] = g[7] as u8;
            let inp = TerrInputs {
                f178: g[0] as i32,
                f84: g[1] as i32,
                score: g[2] as i32,
                tile,
                owner: g[5] as i32,
                head: g[6] as i32,
                reputation: list(e[0])
                    .iter()
                    .map(|&v| v as u8)
                    .collect::<Vec<_>>()
                    .try_into()
                    .unwrap(),
                pair: list(e[1])
                    .iter()
                    .map(|&v| v as i8)
                    .collect::<Vec<_>>()
                    .try_into()
                    .unwrap(),
                attitude: list(e[2])
                    .iter()
                    .map(|&v| v as u8)
                    .collect::<Vec<_>>()
                    .try_into()
                    .unwrap(),
            };
            let got = w.territory(&rules, mover, &inp);
            let want: Vec<&str> = outcome.split_whitespace().collect();
            let short = &line[..line.len().min(200)];
            assert_eq!(got.stop, want[0], "stop\n{short}");
            assert_eq!(got.frame, frame_of(want[1]), "frame\n{short}");
            claims += usize::from(got.frame.contains_key(&0x10));
            nears += usize::from(got.frame.get(&0xc0) == Some(&1));
            *seen.entry(got.stop.to_string()).or_default() += 1;
        }
        assert_eq!(
            (seen["519949"], seen["518c2f"], claims, nears),
            (1896, 104, 71, 275)
        );
    }
}
