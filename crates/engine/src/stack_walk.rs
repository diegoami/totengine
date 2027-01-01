//! The original's stack walkers and stack sums (#560, #561, #114): `0x56909a` (the head of a
//! unit's stack), `0x568fdf` (the next unit), `0x56b64b` (twelve sums over a stack), `0x56b92f`
//! (the units of a role) and `0x56b0d3` (a foreign unit beside a tile), from the unpatched
//! `civ2.bak` routines executed by `tools/stack_walk_check.py` (`docs/evidence/stack-walk*`, evidence
//! README §Stack walkers and sums). Every other routine of the unit AI that counts "the units
//! with me" calls these.
//!
//! The original keeps a stack as a doubly linked list (`+0x1a` towards the head, `+0x1c` towards the
//! tail) and runs the integrity check `0x568860` ([`crate::stack_integrity`]) before every step. The
//! engine keeps no links: a unit's stack is the live units of its own owner on its tile, head first
//! by [`crate::Unit::stack_pos`] (engine policy; the original's placement joins the stack of its own
//! owner, so a tile of two civs holds two stacks). The sums, with the original's mode numbers:
//!
//! | mode | adds, for each unit from the head |
//! |---|---|
//! | 0 | the type's cost byte (`+0x10`) |
//! | 1 | the defence byte (`+0xd`) |
//! | 2 and 11 | 1 |
//! | 3 | the attack byte (`+0xc`) |
//! | 4 | 1 for a unit that is not the head and has role 1 |
//! | 5 | 1 for a sea unit |
//! | 6 | a sea unit's hold byte (`+0x11`); minus 1 for a land unit |
//! | 7 | 1 for an air unit of range above 1 |
//! | 8 | 1 for flag bit `0x1000`; 9 for `0x80`; 10 for `0x8` |
//!
//! Mode 11 starts at the unit itself, not at the head, and walks without the integrity check; any
//! mode above 11 adds nothing. The walk stops when the total reaches `0x800`.

use crate::movement::NEIGHBOURS;
use crate::WorldState;
use tot_kit::Rules;

/// The sum's stop value.
pub const SUM_LIMIT: i32 = 0x800;

impl WorldState {
    /// The units of the stack `unit` belongs to, head first.
    pub fn stack_chain(&self, unit: usize) -> Vec<usize> {
        let u = &self.units[unit];
        let owner = u.owner & 0x0F;
        self.tile_stack(u.x, u.y)
            .into_iter()
            .filter(|&i| self.units[i].owner & 0x0F == owner)
            .collect()
    }

    /// `0x56909a(unit)`: the head of the stack; a negative argument comes back.
    pub fn stack_head(&self, unit: i32) -> i32 {
        if unit < 0 {
            return unit;
        }
        self.stack_chain(unit as usize)[0] as i32
    }

    /// `0x568fdf(unit)`: the next unit towards the tail, -1 at the end; a negative argument
    /// comes back.
    pub fn stack_next(&self, unit: i32) -> i32 {
        if unit < 0 {
            return unit;
        }
        let chain = self.stack_chain(unit as usize);
        let at = chain.iter().position(|&i| i == unit as usize).unwrap_or(0);
        chain.get(at + 1).map_or(-1, |&i| i as i32)
    }

    /// `0x56b64b(unit, mode)`: see the module documentation.
    pub fn stack_sum(&self, rules: &Rules, unit: i32, mode: i32) -> i32 {
        // The walk from unit to unit is that through one chain: nothing changes meanwhile.
        let Ok(unit) = usize::try_from(unit) else {
            return 0;
        };
        let mut chain = self.stack_chain(unit);
        if mode == 11 {
            // From the unit on. One that is gone stands in the place of the head.
            match chain.iter().position(|&i| i == unit) {
                Some(at) => drop(chain.drain(..at)),
                None => {
                    chain.drain(..chain.len().min(1));
                    chain.insert(0, unit);
                }
            }
        }
        let mut total = 0i32;
        for &unit in &chain {
            if total >= SUM_LIMIT {
                break;
            }
            let t = usize::from(self.units[unit].type_id);
            let byte = |v: Option<u32>| i32::from(v.unwrap_or(0) as u8 as i8);
            let domain = rules.unit_domain(t).unwrap_or(0);
            let flags = rules.unit_flags(t).unwrap_or(0);
            match mode {
                0 => total += byte(rules.unit_cost(t)),
                1 => total += byte(rules.unit_defense(t)),
                2 | 11 => total += 1,
                3 => total += byte(rules.unit_attack(t)),
                4 => {
                    let not_head = chain[0] != unit;
                    if not_head && rules.unit_role(t).unwrap_or(0) as i8 == 1 {
                        total += 1;
                    }
                }
                5 => total += i32::from(domain == 2),
                6 => {
                    if domain == 2 {
                        total += byte(rules.unit_hold(t));
                    } else if domain == 0 {
                        total -= 1;
                    }
                }
                7 => {
                    total += i32::from(domain == 1 && byte(rules.unit_range(t)) > 1);
                }
                8 => total += i32::from(flags & 0x1000 != 0),
                9 => total += i32::from(flags & 0x80 != 0),
                10 => total += i32::from(flags & 0x08 != 0),
                _ => {}
            }
        }
        total
    }

    /// `0x56b92f(unit, role)`: the units of the stack whose type's role byte is `role`.
    pub fn stack_role_count(&self, rules: &Rules, unit: i32, role: i32) -> i32 {
        let Ok(unit) = usize::try_from(unit) else {
            return 0;
        };
        let of = |&i: &usize| {
            let t = usize::from(self.units[i].type_id);
            i32::from(rules.unit_role(t).unwrap_or(0) as i8)
        };
        let chain = self.stack_chain(unit);
        chain.iter().filter(|i| of(i) == role).count() as i32
    }

    /// `0x56b0d3(x, y, civ)`: whether a unit of another civ that is not allied to `civ` (treaty bit
    /// 8) stands on one of the eight neighbours (the first in the `0x5d1600` order), and that civ
    /// (the global `0x6673f4`, -1 for none).
    pub fn neighbour_foreign(&self, at: (i32, i32), civ: usize) -> (bool, i32) {
        for &(dx, dy) in NEIGHBOURS.iter() {
            let (nx, ny) = (self.wrap_x(at.0 + dx), at.1 + dy);
            if !self.on_map(nx, ny) {
                continue;
            }
            let Some(i) = self.index(nx, ny) else {
                continue;
            };
            let Some(owner) = self.unit_owner_at(i) else {
                continue;
            };
            if usize::from(owner) != civ && self.diplomacy[civ & 7][usize::from(owner) & 7] & 8 == 0
            {
                return (true, i32::from(owner));
            }
        }
        (false, -1)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pathfinder::tests::numbers;
    use crate::unit_ai::tests::build_world;

    fn hex(s: &str) -> u64 {
        u64::from_str_radix(s, 16).unwrap()
    }

    fn rules_of(types: &[Vec<i64>]) -> Rules {
        let mut text = String::from("@COSMIC\n3 ; Road movement multiplier\n\n@UNITS\n");
        let mut advanced = String::from("@UNITS_ADVANCED\n");
        for id in 0..50i64 {
            // type, domain, flags, range, attack, defense, cost, hold, role
            let t = types
                .iter()
                .find(|t| t[0] == id)
                .cloned()
                .unwrap_or_else(|| vec![id, 0, 0, 0, 1, 1, 1, 0, 0]);
            let bits: String = (0..15)
                .rev()
                .map(|b| if t[2] & (1 << b) != 0 { '1' } else { '0' })
                .collect();
            text += &format!(
                "Unit{id},nil,{},1,{},{}a,{}d,1h,1f,{},{},{},nil,{bits}\n",
                t[1], t[3], t[4], t[5], t[6], t[7], t[8]
            );
            advanced += "11111111,0,0,0,0,0,00000000\n";
        }
        text += "\n@TERRAIN\n";
        for _ in 0..11 {
            text += "T,1,1,0,0,0,no,0,0,0,no,0,0,0,no,no\n";
        }
        text += "\n";
        text += &advanced;
        tot_kit::parse_rules(&text)
    }

    #[test]
    fn native_stack_walk_vectors() {
        let base = crate::boot(&crate::tests_support::synthetic_save(), 1);
        let mut seen = std::collections::BTreeMap::<&str, usize>::new();
        for line in include_str!("../../../docs/evidence/stack-walk-vectors.txt")
            .lines()
            .filter(|l| !l.starts_with('#') && !l.is_empty())
        {
            let f: Vec<&str> = line.split_whitespace().collect();
            assert_eq!(f.len(), 9, "{}", &line[..60]);
            let units: Vec<Vec<i64>> = f[0].split('+').map(numbers).collect();
            let first = units[0][0] as usize;
            let mut w = build_world(&base, f[1], "-", f[0], first, 1, 0xFF, 0, 0, false);
            let mut proto = w.units[first].clone();
            proto.id = 0;
            w.units = vec![proto; 16].into();
            for u in &units {
                let s = &mut w.units[u[0] as usize];
                (s.id, s.type_id, s.owner) = (100 + u[0] as u32, u[1] as u8, u[2] as u8);
                (s.x, s.y) = (u[3] as u16, u[4] as u16);
            }
            for (k, v) in f[3].split(',').enumerate() {
                w.diplomacy[k / 8][k % 8] = hex(v) as u32;
            }
            let types: Vec<Vec<i64>> = f[2].split('+').map(numbers).collect();
            let rules = rules_of(&types);
            // The chains, from the native links: a head has no previous unit.
            let results: Vec<Vec<&str>> = f[6].split('+').map(|r| r.split(':').collect()).collect();
            for r in &results {
                if r[1] != "-1" {
                    continue;
                }
                let (mut at, mut pos) = (r[0].parse::<i32>().unwrap(), 0u16);
                while at >= 0 {
                    w.units[at as usize].stack_pos = pos;
                    pos += 1;
                    at = results
                        .iter()
                        .find(|x| x[0].parse::<i32>().unwrap() == at)
                        .map_or(-1, |x| x[2].parse().unwrap());
                }
            }
            for r in &results {
                let slot: i32 = r[0].parse().unwrap();
                assert_eq!(
                    w.stack_head(slot),
                    r[3].parse::<i32>().unwrap(),
                    "head\n{}",
                    &line[..60]
                );
                assert_eq!(
                    w.stack_next(slot),
                    r[4].parse::<i32>().unwrap(),
                    "next\n{}",
                    &line[..60]
                );
                let sums: Vec<i32> = r[5].split(',').map(|v| v.parse().unwrap()).collect();
                for (mode, want) in sums.iter().enumerate() {
                    assert_eq!(
                        w.stack_sum(&rules, slot, mode as i32),
                        *want,
                        "sum {mode}\n{}",
                        &line[..60]
                    );
                }
                let counts: Vec<i32> = r[6].split(',').map(|v| v.parse().unwrap()).collect();
                for (k, want) in counts.iter().enumerate() {
                    let role = if k == 10 { 0x15 } else { k as i32 };
                    assert_eq!(
                        w.stack_role_count(&rules, slot, role),
                        *want,
                        "role {role}\n{}",
                        &line[..60]
                    );
                }
                *seen.entry("units").or_default() += 1;
            }
            let neg: Vec<i32> = f[8].split(',').map(|v| v.parse().unwrap()).collect();
            assert_eq!(
                [
                    w.stack_head(-1),
                    w.stack_next(-2),
                    w.stack_sum(&rules, -1, 0),
                    w.stack_role_count(&rules, -3, 0)
                ],
                [neg[0], neg[1], neg[2], neg[3]],
                "negative units"
            );
            let p = numbers_of(f[4]);
            let (found, enemy) = w.neighbour_foreign((p[0] as i32, p[1] as i32), p[2] as usize);
            let want: Vec<i32> = f[7].split(',').map(|v| v.parse().unwrap()).collect();
            assert_eq!(
                (i32::from(found), enemy),
                (want[0], want[1]),
                "neighbour\n{}",
                &line[..60]
            );
            *seen.entry("found").or_default() += usize::from(found);
        }
        eprintln!("{seen:?}");
    }

    fn numbers_of(s: &str) -> Vec<i64> {
        s.split(',').map(|v| v.parse().unwrap()).collect()
    }
}
