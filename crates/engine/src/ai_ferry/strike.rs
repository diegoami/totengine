//! The unit AI's direction loop, attack evaluation (#114): `0x50ee31` from `0x51a01d` (a foreign stack that is a target) and from `0x51a634` (a stack of the
//! unit's own civ), from the unpatched `civ2.bak` routine executed by `tools/ai_strike_check.py` (evidence README §The direction loop's attack evaluation).
//!
//! **Own stack** (`51a634`): the unit's type defense comes off the score `-0x14` (stop `51a65a`).
//!
//! **Foreign stack** (`51a01d`): the stack's defender is chosen (`0x53fa30(-0x50, unit)`, reported; `-0x50` becomes it). An air defender with fuel outside a
//! city or airbase (`0x57042e`, `0x5704a5`) is skipped by a unit without flag `0x10` when no unit of the stack has flag `0x80`; a role 7 defender at the nearest
//! city (`-0x3c` = `-0x84`) is skipped by a civ with no larger `0x5f68bd` byte than the owner's unless the treaty has bit `0x10` and a draw `rand(0, difference)` is
//! not 0. The combat odds probe `0x541425(unit, dir, 0)` (reported) is the value `-0xc`; it is multiplied by the stack's cost sum plus one, divided by the unit's cost
//! byte, tripled in a city, doubled for a role 2 unit against a role 4 defender; with `-0x44` it is halved and zeroed unless the defender's attack beats the unit's
//! defense; a role 0 unit doubles it for `-0xf4` clear, for its own stack whose attack sum exceeds twice its attack, a defender stack that holds a role 0 unit (`-0xa8` = 1) and for a note
//! (`0x479509`, reported); a scenario flag (`0x607638` bit `0x10`) doubles it for a defender with at least a third of its hit points (`-0xa8` = 1); a defender type with
//! flag 8 triples it; a best type `-0x104` of 9 against a role 5 or higher defender sets `-0xa8` = 2. The defender's role (`-0xc8`) then changes it (owner 0: role 7 halves it
//! outside the civs present, role 5 or 6 adds 12; any owner: role 6 doubles it). A value of at least 6 (12 for owner 0) adds four times itself to the score
//! (`51a62f`); otherwise the score is -999 and a land role-0 unit with `-0xf4` clear takes a fortified (or flag `0x2000`) lone stack on a defensible tile with no city and
//! a draw of 0 (`0x4a7eb3(-0x50, civ)`, reported). Every path but the first ends at `518c2f` or `51a62f`.
//!
//! The defender with its record, the odds, the note and the draws are asked of [`StrikeCallees`], each where the original calls it; the type bytes are inputs.

use crate::site::SiteMap;
use crate::WorldState;
use std::collections::BTreeMap;
use tot_kit::Rules;

/// The unit type bytes the block reads: attack, defense, cost, the low flag byte, fuel and domain.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct StrikeType {
    pub attack: i32,
    pub defense: i32,
    pub cost: i32,
    pub flags: u8,
    pub fuel: i32,
    pub domain: i32,
}

/// What the block reads of the unit AI's frame and the tables.
#[derive(Debug, Clone)]
pub struct StrikeInputs {
    /// `true` for the entry `0x51a01d`, `false` for `0x51a634`.
    pub from_stack: bool,
    pub role: i32,
    pub f44: i32,
    pub f4: i32,
    pub f144: i32,
    pub f84: i32,
    pub f3c: i32,
    pub f104: i32,
    pub f10c: i32,
    /// The direction index `-0x5c`, the score `-0x14` and `-0xa8`.
    pub index: i32,
    pub score: i32,
    pub fa8: i32,
    /// The neighbour tile `-0x17c`/`-0x70`, its owner `-0x74`, its terrain's `0x5d11f1` byte and the stack unit `-0x50`.
    pub tile: (i32, i32),
    pub owner: i32,
    pub t1: i32,
    pub head: i32,
    /// The civs-present byte `0x60765b` and the game word `0x607638`.
    pub present: u8,
    pub game_word: u16,
    /// The bytes `0x5f68bd + 3348 * civ`.
    pub civ_byte: [u8; 8],
    /// The type bytes of every unit type present.
    pub types: BTreeMap<u8, StrikeType>,
}

/// The defender the original chooses, and what the block reads of its record.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Defender {
    /// The unit slot, negative for none.
    pub slot: i32,
    /// The hit points `0x568d14` (whole) and `0x568d3e` (left).
    pub hp_a: i32,
    pub hp_b: i32,
    /// The flag word `+6` and the orders `+0x11`.
    pub flags: u16,
    pub orders: u8,
}

/// The routines the block calls that need more than the block's inputs.
pub trait StrikeCallees {
    /// `0x554aa0(low, high)`: a value in the range.
    fn rand(&mut self, low: i32, high: i32) -> i32;
    /// `0x53fa30(head, unit)`: the defender of the stack `head` belongs to, against `unit`.
    fn defender(&mut self, world: &WorldState, rules: &Rules, head: i32, unit: usize) -> Defender;
    /// `0x541425(unit, direction, 0)`.
    fn odds(&mut self, world: &WorldState, rules: &Rules, unit: usize, direction: i32) -> i32;
    /// `0x479509(civ, x, y, map, 0)`.
    fn note(&mut self, civ: i32, at: (i32, i32), map: i32) -> i32;
}

/// What the block did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Strike {
    /// `51a62f`, `51a65a` or `518c2f`.
    pub stop: &'static str,
    /// The frame locals written (final values).
    pub frame: BTreeMap<u32, u32>,
    /// The calls reported, in order: `def:`, `odds:`, `note:`, `rand:`, `capture:`.
    pub calls: Vec<String>,
    /// The bribe `0x4a7eb3(unit, civ)`, the last call when there is one.
    pub capture: Option<(i32, i32)>,
}

fn put(f: &mut BTreeMap<u32, u32>, off: u32, v: i64) {
    f.insert(off, v as i32 as u32);
}

impl WorldState {
    /// `0x51a01d..0x51a62f` and `0x51a634..0x51a65a`; see the module documentation.
    pub fn strike(
        &self,
        rules: &Rules,
        unit: usize,
        inp: &StrikeInputs,
        ask: &mut dyn StrikeCallees,
    ) -> Strike {
        let mut out = Strike {
            stop: "518c2f",
            frame: BTreeMap::new(),
            calls: Vec::new(),
            capture: None,
        };
        let Some(u) = self.units.get(unit).filter(|u| u.id != 0) else {
            return out;
        };
        let civ = i32::from(u.owner & 0x0F);
        let ty = |slot: i32| {
            inp.types
                .get(&self.units[slot as usize].type_id)
                .copied()
                .unwrap_or_default()
        };
        let me = ty(unit as i32);
        let mut score = inp.score;
        if !inp.from_stack {
            score -= me.defense;
            put(&mut out.frame, 0x14, i64::from(score));
            out.stop = "51a65a";
            return out;
        }
        let (x, y) = inp.tile;
        let sites = SiteMap::from_world(self);
        let in_city = sites.city_owner(x, y, 0) >= 0;
        let draw = |lo: i32, hi: i32, out: &mut Strike, ask: &mut dyn StrikeCallees| {
            out.calls.push(format!("rand:{lo}:{hi}"));
            ask.rand(lo, hi)
        };
        out.calls.push(format!("def:{}:{unit}", inp.head));
        let chosen = ask.defender(self, rules, inp.head, unit);
        let def = chosen.slot;
        put(&mut out.frame, 0x50, i64::from(def));
        if def < 0 {
            return out;
        }
        let dt = ty(def);
        let def_role = rules
            .unit_role(usize::from(self.units[def as usize].type_id))
            .unwrap_or(0) as i8;
        if dt.domain == 1 && dt.fuel != 0 && me.flags & 0x10 == 0 && !in_city {
            let airbase = if i32::from(sites.record(x, y, 0)[1]) & 0x42 == 0x42 {
                sites.owner(x, y, 0)
            } else {
                -1
            };
            let mut flagged = 0;
            let mut cur = self.stack_head(def);
            while cur >= 0 {
                flagged += i32::from(ty(cur).flags & 0x80 != 0);
                cur = self.stack_next(cur);
            }
            if airbase < 0 && flagged == 0 {
                return out;
            }
        }
        let treaty = |a: i32, b: i32| -> u32 {
            if (0..8).contains(&a) && (0..8).contains(&b) {
                self.diplomacy[a as usize][b as usize]
            } else {
                0
            }
        };
        if def_role == 7 && inp.f3c == inp.f84 {
            let theirs = i32::from(inp.civ_byte[inp.owner as usize & 7]);
            let mine = i32::from(inp.civ_byte[civ as usize & 7]);
            if theirs <= mine && treaty(civ, inp.owner) & 0x10 == 0 {
                return out;
            }
            if draw(0, theirs - mine, &mut out, ask) == 0 {
                return out;
            }
        }
        out.calls.push(format!("odds:{unit}:{}:0", inp.index));
        let mut v = ask.odds(self, rules, unit, inp.index);
        v *= self.stack_sum(rules, def, 0) + 1;
        v /= me.cost;
        if in_city {
            v *= 3;
        }
        if inp.role == 2 && def_role == 4 {
            v <<= 1;
        }
        let mut fa8 = inp.fa8;
        let mut fa8_written = false;
        put(&mut out.frame, 0xc, i64::from(v));
        if inp.f44 != 0 {
            v /= 2;
            if dt.attack <= me.defense {
                v = 0;
            }
        } else {
            if inp.role == 0 {
                if inp.f4 == 0 {
                    v <<= 1;
                }
                if 2 * me.attack < self.stack_sum(rules, unit as i32, 3) {
                    v <<= 1;
                    fa8 = 1;
                    fa8_written = true;
                }
                if self.stack_role_count(rules, def, 0) != 0 {
                    v <<= 1;
                    fa8 = 1;
                    fa8_written = true;
                }
                out.calls
                    .push(format!("note:{civ}:{}:{}:{}:0", u.x, u.y, inp.f10c));
                if ask.note(civ, (i32::from(u.x), i32::from(u.y)), inp.f10c) != 0 {
                    v <<= 1;
                }
            }
            if inp.game_word & 0x10 != 0 && !(chosen.hp_a / 3 < chosen.hp_b) {
                fa8 = 1;
                fa8_written = true;
                v <<= 1;
            }
            if dt.flags & 8 != 0 {
                v *= 3;
            }
        }
        if inp.f104 == 9 && def_role >= 5 {
            fa8 = 2;
            fa8_written = true;
        }
        put(&mut out.frame, 0xc8, i64::from(def_role));
        let present = |k: i32| (u32::from(inp.present) >> (k & 31)) & 1 != 0;
        if inp.owner == 0 && def_role == 7 {
            if !present(inp.owner) {
                v /= 2;
            }
        } else if inp.owner == 0 && def_role >= 5 {
            v += 12;
        } else if def_role == 6 {
            v <<= 1;
        }
        put(&mut out.frame, 0xc, i64::from(v));
        if fa8_written {
            put(&mut out.frame, 0xa8, i64::from(fa8));
        }
        let threshold = if inp.owner == 0 { 12 } else { 6 };
        if threshold <= v {
            score += v * 4;
            put(&mut out.frame, 0x14, i64::from(score));
            out.stop = "51a62f";
            return out;
        }
        put(&mut out.frame, 0x14, -999);
        if inp.f4 != 0 || inp.role != 0 || inp.f144 != 0 {
            return out;
        }
        if chosen.flags & 0x2000 == 0 && chosen.orders != 2 {
            return out;
        }
        if inp.t1 < 4 && i32::from(sites.record(x, y, 0)[1]) & 0x42 != 0x40 {
            return out;
        }
        if self.stack_sum(rules, def, 2) > 1 || in_city {
            return out;
        }
        if draw(0, 3, &mut out, ask) != 0 {
            return out;
        }
        out.calls.push(format!("capture:{def}:{civ}"));
        out.capture = Some((def as i32, civ as i32));
        out
    }
}

#[cfg(test)]
mod tests {
    //! The replay of `docs/evidence/ai-strike-vectors.txt`.
    use super::*;
    use crate::ai_ferry::ring::tests::{frame_of, nums, ring_world, types_field};

    /// A context's one answer to each call, as the probe gave them; the draws in turn.
    struct Recorded {
        rand: Vec<i32>,
        drawn: usize,
        defender: Defender,
        odds: i32,
        note: i32,
    }

    impl StrikeCallees for Recorded {
        fn rand(&mut self, low: i32, high: i32) -> i32 {
            let value = self.rand[self.drawn % self.rand.len()];
            self.drawn += 1;
            low.max(high.min(value))
        }
        fn defender(&mut self, _: &WorldState, _: &Rules, _: i32, _: usize) -> Defender {
            self.defender
        }
        fn odds(&mut self, _: &WorldState, _: &Rules, _: usize, _: i32) -> i32 {
            self.odds
        }
        fn note(&mut self, _: i32, _: (i32, i32), _: i32) -> i32 {
            self.note
        }
    }

    #[test]
    fn native_strike_vectors() {
        let base = crate::boot(&crate::tests_support::synthetic_save(), 1);
        let mut seen = BTreeMap::<String, usize>::new();
        let (mut captures, mut hits, mut notes) = (0usize, 0usize, 0usize);
        for line in include_str!("../../../../docs/evidence/ai-strike-vectors.txt")
            .lines()
            .filter(|l| !l.starts_with('#') && !l.is_empty())
        {
            let (case, outcome) = line.split_once(" -> ").unwrap();
            let f: Vec<&str> = case.split_whitespace().collect();
            assert_eq!(f.len(), 9, "{}", &line[..60.min(line.len())]);
            let (entry, rest) = f[0].split_once(',').unwrap();
            let g = nums(rest);
            let mut w = ring_world(&base, f[1], f[2], f[3], f[4]);
            w.human_mask = g[24] as u8;
            // The types' attack and cost bytes (the sums read them) join the ring rules.
            let (kinds, landing_row) = f[5].split_once(';').unwrap();
            let mut types = BTreeMap::new();
            let ruled: Vec<String> = kinds
                .split('+')
                .filter(|k| *k != "-")
                .map(|kind| {
                    let id = kind.split(':').next().unwrap();
                    let e = f[6]
                        .split('+')
                        .find(|e| e.split(':').next() == Some(id))
                        .unwrap();
                    let v: Vec<i64> = e.split(':').map(|n| n.parse().unwrap()).collect();
                    types.insert(
                        v[0] as u8,
                        StrikeType {
                            attack: v[1] as i32,
                            defense: v[2] as i32,
                            cost: v[3] as i32,
                            flags: v[4] as u8,
                            fuel: v[5] as i32,
                            domain: v[6] as i32,
                        },
                    );
                    format!("{kind}:0:{}:{}", v[1], v[3])
                })
                .collect();
            let (rules, _) = types_field(&format!("{};{landing_row}", ruled.join("+")));
            let mover = nums(f[2].split('+').next().unwrap())[0] as usize;
            let e: Vec<&str> = f[7].split(',').collect();
            let civ_byte: Vec<u8> = e[0].split('/').map(|v| v.parse().unwrap()).collect();
            let more: Vec<i64> = e[1..].iter().map(|v| nums(v)[0]).collect();
            let inp = StrikeInputs {
                from_stack: entry == "51a01d",
                role: g[0] as i32,
                f44: g[1] as i32,
                f4: g[2] as i32,
                f144: g[3] as i32,
                f84: g[4] as i32,
                f3c: g[5] as i32,
                f104: g[6] as i32,
                f10c: g[7] as i32,
                index: g[8] as i32,
                score: g[9] as i32,
                fa8: g[10] as i32,
                tile: (g[11] as i32, g[12] as i32),
                owner: g[13] as i32,
                t1: g[21] as i32,
                head: g[14] as i32,
                present: g[16] as u8,
                game_word: g[17] as u16,
                civ_byte: civ_byte.try_into().unwrap(),
                types,
            };
            let mut ask = Recorded {
                rand: f[8].split('/').map(|v| v.parse().unwrap()).collect(),
                drawn: 0,
                defender: Defender {
                    slot: g[15] as i32,
                    hp_a: g[18] as i32,
                    hp_b: g[19] as i32,
                    flags: more[0] as u16,
                    orders: more[1] as u8,
                },
                odds: g[22] as i32,
                note: g[23] as i32,
            };
            let got = w.strike(&rules, mover, &inp, &mut ask);
            let want: Vec<&str> = outcome.split_whitespace().collect();
            let short = &line[..line.len().min(200)];
            assert_eq!(got.stop, want[0], "stop\n{short}");
            assert_eq!(got.frame, frame_of(want[1]), "frame\n{short}");
            let calls = if got.calls.is_empty() {
                "-".to_string()
            } else {
                got.calls.join("+")
            };
            assert_eq!(calls, want[2], "calls\n{short}");
            captures += usize::from(calls.contains("capture:"));
            hits += usize::from(got.stop == "51a62f");
            notes += usize::from(calls.contains("note:"));
            *seen.entry(got.stop.to_string()).or_default() += 1;
        }
        assert_eq!((captures, hits, notes, seen.len()), (66, 778, 639, 3));
    }
}
