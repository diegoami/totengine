//! The computer civ's unit loop (#114): the routine `0x51b414`, which runs the dispatcher (`0x51b2bf`, [`super::dispatch`]) for every unit of the current civ, from the unpatched
//! `civ2.bak` routine executed by `tools/ai_loop_check.py` (evidence README §The unit loop).
//!
//! Two passes run over the unit slots from the highest (`0x607666` less one) down. A network game (`0x607652` at least 3) ends the loop when `0x65bbf8` or `0x65bbe5` is set. A live unit
//! (`+0x1e`) of the civ (`0x607655`) on another map than the active one selects its map (`0x56e2c3(map, 0, 0)`, reported). In the scenario case (flag `0x80` of `0x607640`, bit `0x8000` of
//! `0x5f5e50`, `0x607648 == 1` and `0x5f5eaa` equal to the civ) the first pass leaves units that are not of domain 1. The unit is run (`0x51b2bf`, reported, with the view calls
//! `0x5b0a5c` and `0x468ade` reported in a network game) while the test `0x56ca80` (the slot is valid and alive, its column is not negative, its orders are not 3 and it has moves left) holds;
//! a run that changed the unit count, or a run count above twenty (one for each run, a second for a unit that is neither on go-to orders nor of domain 1: the twenty-first run, or the eleventh), ends it, the count by spending the
//! unit's movement (`0x56cddc`, reported). In the first pass only, when a run ended in neither way, a unit of a civ other than 0 whose type holds something, that has no moves left, stands at sea with a stack of
//! two or more, and either has a cargo flag byte (`+0xb`) that meets `0x60765b` or is accepted by the site test `0x56af1f(x, y, civ)` (reported), is run once more.
//!
//! **Not wired.** The dispatcher's effects, the site answers, the movement allowances and the `0x40d510`/`0x490851` calls are inputs.

use crate::site::SiteMap;
use crate::WorldState;
use tot_kit::Rules;

/// One effect of a dispatcher call on the active unit.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Effect {
    None,
    /// The unit's movement is spent (`+0xa` = 255).
    Spend,
    /// The unit's orders change.
    Orders(u8),
    /// The unit count changes.
    Count(i32),
}

/// What the loop reads of one unit slot.
#[derive(Debug, Clone)]
pub struct LoopUnit {
    pub alive: bool,
    pub spent: u8,
    pub flags_b: u8,
    pub orders: u8,
    pub map: i32,
    /// The whole movement allowance `0x568da2`.
    pub allowance: u8,
}

/// What the loop reads besides the units.
#[derive(Debug, Clone)]
pub struct LoopInputs {
    pub civ: i32,
    pub count: i32,
    pub b652: u8,
    pub b65bbf8: u8,
    pub b65bbe5: u8,
    pub present: u8,
    pub special: bool,
    /// Per unit type: domain `+9` and hold `+0x11`.
    pub types: std::collections::BTreeMap<u8, (i32, i32)>,
    pub units: Vec<LoopUnit>,
    pub script: Vec<Effect>,
    pub sites: Vec<i32>,
}

/// What the loop did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LoopOutcome {
    pub calls: Vec<String>,
    /// `spent:orders` of every slot afterwards.
    pub after: Vec<(u8, u8)>,
}

impl WorldState {
    /// `0x51b414`; see the module documentation.
    pub fn units_loop(&self, rules: &Rules, inp: &LoopInputs) -> LoopOutcome {
        let mut units = inp.units.clone();
        let mut calls: Vec<String> = Vec::new();
        let mut count = inp.count;
        let (mut script_i, mut site_i) = (0usize, 0usize);
        let sites = SiteMap::from_world(self);
        let n = inp.count as usize;
        let allow = |units: &Vec<LoopUnit>, i: usize| {
            i32::from(units[i].allowance) - i32::from(units[i].spent)
        };
        let moves_left = |units: &Vec<LoopUnit>, i: usize| allow(units, i).max(0);
        // The unit test `0x56ca80`.
        let active = |units: &Vec<LoopUnit>, count: i32, i: i32| -> bool {
            i >= 0
                && count > i
                && units[i as usize].alive
                && units[i as usize].orders != 3
                && moves_left(units, i as usize) != 0
        };
        let kind = |i: usize| {
            inp.types
                .get(&self.units[i].type_id)
                .copied()
                .unwrap_or((0, 0))
        };
        let dispatch = |units: &mut Vec<LoopUnit>,
                        count: &mut i32,
                        calls: &mut Vec<String>,
                        script_i: &mut usize,
                        slot: usize| {
            calls.push(format!("dispatch:{slot}"));
            let effect = inp
                .script
                .get(*script_i % inp.script.len().max(1))
                .copied()
                .unwrap_or(Effect::None);
            *script_i += 1;
            match effect {
                Effect::None => {}
                Effect::Spend => units[slot].spent = 255,
                Effect::Orders(o) => units[slot].orders = o,
                Effect::Count(d) => *count += d,
            }
        };
        'passes: for pass in 0..2 {
            let mut i = count - 1;
            while i >= 0 {
                if inp.b652 >= 3 && (inp.b65bbf8 != 0 || inp.b65bbe5 != 0) {
                    break 'passes;
                }
                let u = i as usize;
                if !units[u].alive
                    || self
                        .units
                        .get(u)
                        .is_none_or(|w| i32::from(w.owner) != inp.civ)
                {
                    i -= 1;
                    continue;
                }
                if units[u].map != 0 {
                    calls.push(format!("map:{}", units[u].map));
                }
                let mut runs = 0;
                if inp.special && pass == 0 && kind(u).0 != 1 {
                    i -= 1;
                    continue;
                }
                loop {
                    if !active(&units, count, i) {
                        break;
                    }
                    if inp.b652 >= 3 {
                        calls.push("net2".into());
                        calls.push("net3".into());
                    }
                    let before = count;
                    dispatch(&mut units, &mut count, &mut calls, &mut script_i, u);
                    if count != before {
                        break;
                    }
                    if units[u].orders != 0x0c && kind(u).0 != 1 {
                        runs += 1;
                    }
                    runs += 1;
                    if runs > 0x14 {
                        calls.push(format!("spend:{u}"));
                        units[u].spent = units[u].allowance;
                        break;
                    }
                    if pass != 0 || inp.civ == 0 || kind(u).1 == 0 || moves_left(&units, u) != 0 {
                        continue;
                    }
                    let w = &self.units[u];
                    if !sites.is_ocean(i32::from(w.x), i32::from(w.y), 0)
                        || self.stack_sum(rules, i, 2) <= 1
                    {
                        continue;
                    }
                    if units[u].flags_b & inp.present == 0 {
                        calls.push(format!("site:{}:{}:{}", w.x, w.y, inp.civ));
                        let answer = inp
                            .sites
                            .get(site_i % inp.sites.len().max(1))
                            .copied()
                            .unwrap_or(0);
                        site_i += 1;
                        if answer == 0 {
                            continue;
                        }
                    }
                    dispatch(&mut units, &mut count, &mut calls, &mut script_i, u);
                }
                i -= 1;
            }
        }
        LoopOutcome {
            calls,
            after: units.iter().take(n).map(|u| (u.spent, u.orders)).collect(),
        }
    }
}

#[cfg(test)]
mod tests {
    //! The replay of `docs/evidence/ai-loop-vectors.txt`.
    use super::*;
    use crate::ai_ferry::ring::tests::{nums, ring_world, types_field};
    use std::collections::BTreeMap;

    #[test]
    fn native_loop_vectors() {
        let base = crate::boot(&crate::tests_support::synthetic_save(), 1);
        let zero = vec!["0"; 64].join(",");
        let (mut dispatches, mut spends, mut sites, mut maps, mut nets) =
            (0usize, 0usize, 0usize, 0usize, 0usize);
        for line in include_str!("../../../../docs/evidence/ai-loop-vectors.txt")
            .lines()
            .filter(|l| !l.starts_with('#') && !l.is_empty())
        {
            let (case, outcome) = line.split_once(" -> ").unwrap();
            let f: Vec<&str> = case.split_whitespace().collect();
            assert_eq!(f.len(), 10, "{}", &line[..60.min(line.len())]);
            let g = nums(f[0]);
            let mut w = ring_world(&base, f[1], f[2], f[3], &zero);
            w.human_mask = g[7] as u8;
            let (rules, _) = types_field(f[4]);
            let types: BTreeMap<u8, (i32, i32)> = f[5]
                .split('+')
                .map(|e| {
                    let v: Vec<i64> = e.split(':').map(|n| n.parse().unwrap()).collect();
                    (v[0] as u8, (v[1] as i32, v[2] as i32))
                })
                .collect();
            let count = g[1] as usize;
            let mut allow: Vec<u8> = f[7].split('/').map(|v| v.parse().unwrap()).collect();
            // The slots a growing count would reach are dead (the native table's zeroed records).
            allow.resize(64, 0);
            let mut units: Vec<LoopUnit> = (0..64)
                .map(|s| LoopUnit {
                    alive: false,
                    spent: 0,
                    flags_b: 0,
                    orders: 0,
                    map: 0,
                    allowance: allow[s],
                })
                .collect();
            for rec in f[6].split('/') {
                let v: Vec<i64> = rec.split(':').map(|n| n.parse().unwrap()).collect();
                let u = &mut units[v[0] as usize];
                (u.alive, u.spent, u.flags_b, u.orders, u.map) =
                    (true, v[1] as u8, v[2] as u8, v[3] as u8, v[4] as i32);
            }
            // The world's units carry the loop's orders too (stack walks do not read them).
            let script: Vec<Effect> = f[8]
                .split('/')
                .map(|e| match e.split_once(':') {
                    None if e == "spend" => Effect::Spend,
                    None => Effect::None,
                    Some(("orders", v)) => Effect::Orders(v.parse().unwrap()),
                    Some(("count", v)) => Effect::Count(v.parse().unwrap()),
                    other => panic!("{other:?}"),
                })
                .collect();
            let inp = LoopInputs {
                civ: g[0] as i32,
                count: count as i32,
                b652: g[2] as u8,
                b65bbf8: g[3] as u8,
                b65bbe5: g[4] as u8,
                present: g[5] as u8,
                special: g[6] != 0,
                types,
                units,
                script,
                sites: f[9].split('/').map(|v| v.parse().unwrap()).collect(),
            };
            let got = w.units_loop(&rules, &inp);
            let want: Vec<&str> = outcome.split_whitespace().collect();
            let short = &line[..line.len().min(200)];
            let calls = if got.calls.is_empty() {
                "-".to_string()
            } else {
                got.calls.join("+")
            };
            assert_eq!(calls, want[1], "calls\n{short}");
            let after: Vec<String> = got
                .after
                .iter()
                .map(|(s, o)| format!("{s}:0x{o:x}"))
                .collect();
            assert_eq!(after.join("/"), want[0], "after\n{short}");
            dispatches += got
                .calls
                .iter()
                .filter(|c| c.starts_with("dispatch:"))
                .count();
            spends += got.calls.iter().filter(|c| c.starts_with("spend:")).count();
            sites += got.calls.iter().filter(|c| c.starts_with("site:")).count();
            maps += got.calls.iter().filter(|c| c.starts_with("map:")).count();
            nets += got.calls.iter().filter(|c| *c == "net2").count();
        }
        assert_eq!(
            (dispatches, spends, sites, maps, nets),
            (26992, 744, 44, 2698, 2199)
        );
    }
}
