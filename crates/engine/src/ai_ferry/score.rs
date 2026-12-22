//! The unit AI's direction loop, tile score (#114): `0x50ee31` from `0x518e9b` (the tile passed the gate) and from `0x518ff4` (the general
//! score) to `0x519484`, from the unpatched `civ2.bak` routine executed by `tools/ai_score_check.py` (evidence README §The direction loop's
//! tile score).
//!
//! The score `-0x14` starts at 0. A stack of the civ's own on a tile with no city and without the improvements bits `0x42 == 0x40` counting 2 or
//! more skips the tile (`518c2f`). A unit with `-0x154` set skips a tile with an adjacent foreign unit when `-0x7c` is 10 (`0x56b1d3`) and draws
//! `rand(0, 4)`; a unit whose byte `+0xb` is clear with `-0x7c` not 10 draws `rand(0, 2)` minus twice the terrain's `0x5d11f0` byte (role 0) or
//! its `0x5d11f1` byte; any other unit draws `rand(0, 4)` and then, on a tile held by a unit of its civ (`-0x50` with owner `-0x74`), adds a term
//! of the stack counters `0x56b64b`/`0x56b92f` by role (a tile whose improvements bits `0x43` are 1 with a foreign neighbour `0x56b0d3` takes the
//! other table); on any other tile a role below 6 adds four times the terrain's `0x5d11f1` byte and the others six minus the terrain's cost
//! less one times the move unit, and, within 3 of the nearest city `-0x84` (not the home city `-0x3c`), the distance terms (1: plus 8 or minus 4, 2:
//! plus 4 on a tile with bit `0x10`).
//!
//! **Not wired.** The terrain bytes, the move unit and the draws are inputs.

use crate::site::SiteMap;
use crate::WorldState;
use std::collections::BTreeMap;
use tot_kit::Rules;

/// What the score reads of the unit AI's frame and the tables.
#[derive(Debug, Clone)]
pub struct ScoreInputs {
    /// `true` for the entry `0x518e9b`, `false` for `0x518ff4`.
    pub from_gate: bool,
    pub role: i32,
    pub f154: i32,
    pub f7c: i32,
    pub f178: i32,
    pub f84: i32,
    pub f3c: i32,
    /// The unit record's byte `+0xb`.
    pub b0b: u8,
    /// The move unit `0x5f5eb8`.
    pub move_unit: i32,
    /// The neighbour tile `-0x17c`/`-0x70`, its owner `-0x74`, the unit `-0x50` and the terrain bytes `0x5d11f0`, `0x5d11f1`.
    pub tile: (i32, i32),
    pub owner: i32,
    pub head: i32,
    pub t0: i32,
    pub t1: i32,
    /// The AI's random draws in turn (clamped to the asked range).
    pub rand: Vec<i32>,
}

/// What the score did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TileScore {
    /// `519484` or `518c2f` (the tile is skipped).
    pub stop: &'static str,
    /// The frame locals written (final values).
    pub frame: BTreeMap<u32, u32>,
    /// The random draws asked: `(lo, hi)`.
    pub draws: Vec<(i32, i32)>,
}

fn put(f: &mut BTreeMap<u32, u32>, off: u32, v: i64) {
    f.insert(off, v as i32 as u32);
}

impl WorldState {
    /// `0x518e9b..0x519484`; see the module documentation.
    pub fn tile_score(&self, rules: &Rules, unit: usize, inp: &ScoreInputs) -> TileScore {
        let mut out = TileScore {
            stop: "519484",
            frame: BTreeMap::new(),
            draws: Vec::new(),
        };
        let Some(u) = self.units.get(unit).filter(|u| u.id != 0) else {
            return out;
        };
        let civ = i32::from(u.owner & 0x0F);
        let (x, y) = inp.tile;
        let sites = SiteMap::from_world(self);
        let flags = i32::from(sites.record(x, y, 0)[1]);
        let head = inp.head;
        let role = inp.role;
        let draw = |lo: i32, hi: i32, out: &mut TileScore| {
            let value = inp
                .rand
                .get(out.draws.len() % inp.rand.len().max(1))
                .copied()
                .unwrap_or(0);
            out.draws.push((lo, hi));
            value.clamp(lo, hi)
        };
        let sum = |mode: i32| self.stack_sum(rules, head, mode);
        let count = |r: i32| self.stack_role_count(rules, head, r);
        let mut score;
        if inp.from_gate {
            if head >= 0
                && inp.owner == civ
                && sum(2) >= 2
                && sites.city_owner(x, y, 0) < 0
                && flags & 0x42 != 0x40
            {
                out.stop = "518c2f";
                return out;
            }
            put(&mut out.frame, 0x14, 0);
            if inp.f154 != 0 {
                if inp.f7c == 10 && self.adjacent_enemy((x, y), civ as usize) >= 0 {
                    out.stop = "518c2f";
                    return out;
                }
                score = draw(0, 4, &mut out);
                put(&mut out.frame, 0x14, i64::from(score));
                return out;
            }
            if inp.b0b == 0 && inp.f7c != 10 {
                let r = draw(0, 2, &mut out);
                score = if role == 0 {
                    r - 2 * inp.t0
                } else {
                    r - inp.t1
                };
                put(&mut out.frame, 0x14, i64::from(score));
                return out;
            }
        }
        score = draw(0, 4, &mut out);
        put(&mut out.frame, 0x14, i64::from(score));
        if head >= 0 && inp.owner == civ {
            if flags & 0x43 == 1 && self.neighbour_foreign((x, y), civ as usize).0 {
                put(&mut out.frame, 0x19c, i64::from(role));
                match role {
                    0 => {
                        let c8 = count(0);
                        put(&mut out.frame, 0xc8, i64::from(c8));
                        if c8 < 1 && count(1) != 0 {
                            score += 8;
                        } else {
                            score -= 8 * c8;
                        }
                    }
                    1 => {
                        let c8 = count(1);
                        put(&mut out.frame, 0xc8, i64::from(c8));
                        if c8 < 1 {
                            score += 8;
                        } else {
                            score -= 4 * c8;
                        }
                    }
                    2 => {
                        if count(4) != 0 {
                            score += 8;
                        }
                        score -= 4 * count(2);
                    }
                    4 => {
                        if count(2) != 0 {
                            score += 8;
                        }
                        score -= 8 * count(4);
                    }
                    5 | 0x15 => score -= 4,
                    6 if count(0) + count(1) != 0 => score += 8,
                    _ => {}
                }
            } else {
                put(&mut out.frame, 0x1a0, i64::from(role));
                match role {
                    0 => score += 4 * sum(0) / (sum(2) + 1),
                    1 => score += 2 * sum(3) / (sum(0) + 1),
                    5 => score += 2 * (inp.t1 + sum(0)),
                    6 if count(0) + count(1) != 0 => score += 8,
                    _ => {}
                }
            }
        } else if role < 6 {
            score += 4 * inp.t1;
        } else {
            score += 6 - (inp.t0 - 1) * inp.move_unit;
            if inp.f178 <= 3 && inp.f3c != inp.f84 {
                put(&mut out.frame, 0x134, i64::from(inp.f84));
                let city = self.cities.get(inp.f84.max(0) as usize);
                let (cx, cy) = city.map_or((0, 0), |c| (i32::from(c.x), i32::from(c.y)));
                let d = self.goto_distance((x, y), (cx, cy));
                put(&mut out.frame, 0x6c, i64::from(d));
                if d == 1 {
                    score += if inp.t0 > inp.move_unit { -4 } else { 8 };
                } else if d == 2 && inp.t0 <= inp.move_unit && flags & 0x10 != 0 {
                    score += 4;
                }
            }
        }
        put(&mut out.frame, 0x14, i64::from(score));
        out
    }
}

#[cfg(test)]
mod tests {
    //! The replay of `docs/evidence/ai-score-vectors.txt`.
    use super::*;
    use crate::ai_ferry::ring::tests::{frame_of, nums, ring_world, types_field};

    #[test]
    fn native_score_vectors() {
        let base = crate::boot(&crate::tests_support::synthetic_save(), 1);
        let mut seen = BTreeMap::<String, usize>::new();
        let mut draws_seen = 0usize;
        for line in include_str!("../../../../docs/evidence/ai-score-vectors.txt")
            .lines()
            .filter(|l| !l.starts_with('#') && !l.is_empty())
        {
            let (case, outcome) = line.split_once(" -> ").unwrap();
            let f: Vec<&str> = case.split_whitespace().collect();
            assert_eq!(f.len(), 8, "{}", &line[..60.min(line.len())]);
            let (entry, rest) = f[0].split_once(',').unwrap();
            let g = nums(rest);
            let mut w = ring_world(&base, f[1], f[2], f[3], f[4]);
            w.human_mask = g[13] as u8;
            // The types' attack and cost bytes (the sums of modes 3 and 0 read them) join the ring rules.
            let (kinds, landing_row) = f[5].split_once(';').unwrap();
            let kinds: Vec<String> = kinds
                .split('+')
                .filter(|k| *k != "-")
                .map(|kind| {
                    let id = kind.split(':').next().unwrap();
                    let e = f[6]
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
            let rand: Vec<i32> = f[7].split('/').map(|v| v.parse().unwrap()).collect();
            let inp = ScoreInputs {
                from_gate: entry == "518e9b",
                role: g[0] as i32,
                f154: g[1] as i32,
                f7c: g[2] as i32,
                f178: g[3] as i32,
                f84: g[4] as i32,
                f3c: g[5] as i32,
                b0b: g[6] as u8,
                move_unit: g[7] as i32,
                tile: (g[8] as i32, g[9] as i32),
                owner: g[10] as i32,
                head: g[12] as i32,
                t0: g[14] as i32,
                t1: g[15] as i32,
                rand,
            };
            let got = w.tile_score(&rules, mover, &inp);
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
        assert_eq!(
            (seen["518c2f"], seen["519484"], draws_seen),
            (150, 1850, 1850)
        );
    }
}
