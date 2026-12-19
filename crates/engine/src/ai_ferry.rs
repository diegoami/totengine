//! The unit AI's sea-domain stack pass: `0x50ee31` from `0x5125a8` to the role
//! dispatch `0x5127c8` (exits `0x515af3`, `0x5127d5` and `0x514344`), from
//! the unpatched `civ2.bak` routine executed by `tools/ai_ferry_stack_check.py`
//! (`docs/evidence/ai-ferry-stack*`, evidence README §The sea-domain stack
//! pass).
//!
//! A unit whose domain `-0x144` is not 2 leaves at `0x515af3`. A sea unit
//! walks its own stack from the head (`0x56909a`/`0x568fdf`): only land types
//! (`type +9 == 0`) are processed. A land mate with orders `2` counts as
//! assigned when the unit stands in its own city (`-0x38 == 0`); once the
//! assigned count passes the request `-0x11c` and the landmass counter
//! `-0xf4` is 4 or nothing has been cleared yet, its orders become `0xff`, its
//! type role joins the mask `-8` and the cleared count `-0x30` rises. Any
//! other land mate of role 1 while the assigned count is below the request
//! takes orders `1`; every other land mate is cleared to `0xff`, with the same
//! role-bit/count update. The unit slot is restored (`-0x168 = -0x94`); a
//! role-2 unit asks the plan-slot consumer `0x4792e5(me, 2, x, y, 0)` and
//! `0x4792e5(me, 0x12, x, y, 0)` (reported, not modelled), and the role
//! dispatch follows: role 4 ends at `0x5127d5`, every other role at
//! `0x514344`.
//!
//! **Not wired** (the built-in AI has none of the unit AI's frame).

use crate::WorldState;
use std::collections::BTreeMap;
use tot_kit::Rules;

/// What the sea-domain stack pass reads from the unit AI's frame.
#[derive(Debug, Clone)]
pub struct SeaStackInputs {
    /// The unit's domain `-0x144`.
    pub domain: i32,
    /// The effective role `-0xe0`.
    pub role: i32,
    /// The own nearest city `-0x3c`.
    pub own_slot: i32,
    /// The requested garrison `-0x11c` (the healing block's `-0x11c`).
    pub requested: i32,
    /// The own-nearest-city distance `-0x38`.
    pub own_distance: i32,
    /// The civ's landmass counter `-0xf4`.
    pub counter: i32,
}

/// What the pass answers and does.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SeaStackPass {
    /// The exit: `515af3` (not a sea unit), `5127d5` (role 4) or `514344`
    /// (other roles).
    pub stop: &'static str,
    /// Every frame local written (final values).
    pub frame: BTreeMap<u32, u32>,
    /// The plan-slot calls `0x4792e5(me, kind, x, y, 0)` as `me:kind:x:y:0`.
    pub plan_calls: Vec<String>,
}

impl WorldState {
    /// The unit AI's sea-domain stack pass (`0x5125a8`..`0x5127c8`); see the
    /// module documentation. Only the stack units' orders and the reported
    /// calls are changed here.
    pub fn sea_stack_pass(
        &mut self,
        rules: &Rules,
        unit: usize,
        inp: &SeaStackInputs,
    ) -> SeaStackPass {
        let mut out = SeaStackPass {
            stop: "515af3",
            frame: BTreeMap::new(),
            plan_calls: Vec::new(),
        };
        if inp.domain != 2 {
            return out;
        }
        let Some(u) = self.units.get(unit).filter(|u| u.id != 0) else {
            return out;
        };
        let me = i32::from(u.owner & 0x0F);
        let (x, y) = (i32::from(u.x), i32::from(u.y));
        let chain = self.stack_chain(unit);
        let mut mask = 0u32;
        let mut cleared = 0i32;
        let mut assigned = 0i32;
        for cur in chain {
            let t = usize::from(self.units[cur].type_id);
            if rules.unit_domain(t).unwrap_or(0) != 0 {
                continue;
            }
            let role_byte = rules.unit_role(t).unwrap_or(0);
            if self.units[cur].orders == 2 {
                if inp.own_distance != 0 {
                    continue;
                }
                assigned += 1;
                if assigned <= inp.requested {
                    continue;
                }
                if inp.counter == 4 || cleared == 0 {
                    self.units[cur].orders = 0xff;
                    mask |= 1u32 << (role_byte & 31);
                    cleared += 1;
                }
                continue;
            }
            if role_byte as i8 == 1 && assigned < inp.requested {
                assigned += 1;
                self.units[cur].orders = 1;
            } else {
                self.units[cur].orders = 0xff;
                mask |= 1u32 << (role_byte & 31);
                cleared += 1;
            }
        }
        let f = &mut out.frame;
        f.insert(0x8, mask);
        f.insert(0x30, cleared as u32);
        f.insert(0x98, assigned as u32);
        f.insert(0x94, unit as u32);
        f.insert(0x134, inp.own_slot as u32);
        f.insert(0x168, unit as u32);
        if inp.role == 2 {
            out.plan_calls.push(format!("{me}:2:{x}:{y}:0"));
            out.plan_calls.push(format!("{me}:18:{x}:{y}:0"));
        }
        out.stop = if inp.role == 4 { "5127d5" } else { "514344" };
        out
    }
}

/// What the role-4 prelude reads from the unit AI's frame.
#[derive(Debug, Clone)]
pub struct Role4Inputs {
    /// The nearest city's distance `-0x178`.
    pub nearest_dist: i32,
    /// The stack pass's role mask `-8`.
    pub mask: u32,
    /// The stack pass's cleared count `-0x30`.
    pub cleared: i32,
    /// Part B's hold flag `-0x1c`.
    pub hold_flag: i32,
}

/// What the role-4 prelude answers and writes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Role4Prelude {
    /// The exit: `513464` (skip the ferry search) or `512950` (its entry).
    pub stop: &'static str,
    /// Every frame local written (final values).
    pub frame: BTreeMap<u32, u32>,
}

impl WorldState {
    /// The unit AI's role-4 prelude (`0x5127d5`..`0x512950`); see the module
    /// documentation and `tools/ai_ferry_role4_check.py`.
    pub fn role4_prelude(&mut self, rules: &Rules, unit: usize, inp: &Role4Inputs) -> Role4Prelude {
        fn put(f: &mut BTreeMap<u32, u32>, off: u32, v: i64) {
            f.insert(off, v as i32 as u32);
        }
        let mut out = Role4Prelude {
            stop: "513464",
            frame: BTreeMap::new(),
        };
        let Some(u) = self.units.get(unit).filter(|u| u.id != 0) else {
            return out;
        };
        let ty = usize::from(u.type_id);
        if inp.nearest_dist == 0 && (self.units[unit].work as i8) < 0 {
            self.units[unit].work = (self.turn & 7) as u8;
        }
        let hold = i32::from(rules.unit_hold(ty).unwrap_or(0) as u8 as i8);
        let a4 = i32::from((inp.mask & !0x80u32) == 0x20 && hold > inp.cleared);
        put(&mut out.frame, 0xa4, i64::from(a4));
        let c8 = i32::from(inp.mask == 0x20 && self.units[unit].orders != 0x0c);
        put(&mut out.frame, 0xc8, i64::from(c8));
        let mut c0 = i32::from(inp.hold_flag == 0);
        put(&mut out.frame, 0xc0, i64::from(c0));
        if inp.hold_flag != 0 {
            return out;
        }
        let v190 = if inp.nearest_dist != 0 && c8 == 0 {
            1
        } else {
            hold.min(3)
        };
        put(&mut out.frame, 0x190, i64::from(v190));
        if v190 > inp.cleared || a4 != 0 {
            c0 = a4;
            put(&mut out.frame, 0xc0, i64::from(c0));
            out.stop = "512950";
        }
        out
    }
}

#[cfg(test)]
mod tests {
    //! The replay of `docs/evidence/ai-ferry-stack-vectors.txt`.
    use super::{SeaStackInputs, WorldState};
    use std::collections::BTreeMap;

    fn num(field: &str) -> i64 {
        if let Some(hex) = field.strip_prefix("0x") {
            i64::from_str_radix(hex, 16).unwrap()
        } else {
            field.parse::<i64>().unwrap()
        }
    }

    fn rules_of(types: &str) -> tot_kit::Rules {
        let mut rows: BTreeMap<i64, (i64, i64)> = BTreeMap::new();
        for t in types.split('+') {
            let v: Vec<i64> = t.split(',').map(num).collect();
            assert_eq!(v.len(), 3, "{t}");
            rows.insert(v[0], (v[1], v[2]));
        }
        let mut text = String::from("@COSMIC\n3 ; Road movement multiplier\n\n@UNITS\n");
        let mut advanced = String::from("@UNITS_ADVANCED\n");
        for id in 0..50i64 {
            let (dom, role) = rows.get(&id).copied().unwrap_or((0, 0));
            text += &format!("Unit{id},nil,{dom},1,0,1a,1d,1h,1f,1,0,{role},nil,000000000000000\n");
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

    fn build(base: &WorldState, units: &str) -> WorldState {
        let mut w = base.clone();
        let mut unit = w.units[0].clone();
        unit.id = 0;
        w.units = vec![unit; 16];
        for u in units.split('+') {
            let v: Vec<i64> = u.split(',').map(num).collect();
            assert_eq!(v.len(), 7, "{u}");
            let slot = v[0] as usize;
            let rec = &mut w.units[slot];
            (rec.type_id, rec.owner, rec.id) = (v[1] as u8, v[2] as u8, 100 + slot as u32);
            (rec.x, rec.y) = (v[3] as u16, v[4] as u16);
            rec.stack_pos = v[5] as u16;
            rec.orders = v[6] as u8;
        }
        w
    }

    #[test]
    fn native_ferry_stack_vectors() {
        let base = crate::boot(&crate::tests_support::synthetic_save(), 1);
        let mut seen = BTreeMap::<String, usize>::new();
        let mut plan_calls = 0;
        for line in include_str!("../../../docs/evidence/ai-ferry-stack-vectors.txt")
            .lines()
            .filter(|l| !l.starts_with('#') && !l.is_empty())
        {
            let (case, outcome) = line.split_once(" -> ").unwrap();
            let f: Vec<&str> = case.split_whitespace().collect();
            assert_eq!(f.len(), 3, "{}", &line[..60.min(line.len())]);
            let g: Vec<i64> = f[0].split(',').map(num).collect();
            assert_eq!(g.len(), 6, "{}", &line[..60.min(line.len())]);
            let rules = rules_of(f[1]);
            let mut w = build(&base, f[2]);
            let u: Vec<i64> = f[2]
                .split('+')
                .next()
                .unwrap()
                .split(',')
                .map(num)
                .collect();
            let mover = u[0] as usize;
            let inp = SeaStackInputs {
                domain: g[0] as i32,
                role: g[1] as i32,
                own_slot: g[2] as i32,
                requested: g[3] as i32,
                own_distance: g[4] as i32,
                counter: g[5] as i32,
            };
            let got = w.sea_stack_pass(&rules, mover, &inp);
            let want: Vec<&str> = outcome.split_whitespace().collect();
            let short = &line[..line.len().min(200)];
            assert_eq!(got.stop, want[0], "stop\n{}", short);
            let want_frame: BTreeMap<u32, u32> = if want[1] == "-" {
                BTreeMap::new()
            } else {
                want[1]
                    .split('+')
                    .map(|p| {
                        let (o, v) = p.split_once('=').unwrap();
                        (
                            u32::from_str_radix(o, 16).unwrap(),
                            u32::from_str_radix(v, 16).unwrap(),
                        )
                    })
                    .collect()
            };
            assert_eq!(got.frame, want_frame, "frame\n{}", short);
            for p in want[2].split('+') {
                let (s, o) = p.split_once(':').unwrap();
                let slot = s.parse::<usize>().unwrap();
                let want_orders = u8::from_str_radix(o, 16).unwrap();
                assert_eq!(
                    w.units[slot].orders, want_orders,
                    "orders slot {slot}\n{}",
                    short
                );
            }
            let calls = if got.plan_calls.is_empty() {
                "-".to_string()
            } else {
                got.plan_calls.join("+")
            };
            assert_eq!(calls, want[3], "calls\n{}", short);
            *seen.entry(got.stop.to_string()).or_default() += 1;
            plan_calls += got.plan_calls.len();
        }
        assert_eq!(plan_calls, 1016, "{plan_calls}");
        assert_eq!(seen.get("515af3"), Some(&668));
        assert_eq!(seen.get("5127d5"), Some(&328));
        assert_eq!(seen.get("514344"), Some(&1004));
        eprintln!("{seen:?} plan calls {plan_calls}");
    }

    #[test]
    fn native_ferry_role4_vectors() {
        use super::Role4Inputs;
        let base = crate::boot(&crate::tests_support::synthetic_save(), 1);
        let mut seen = BTreeMap::<String, usize>::new();
        for line in include_str!("../../../docs/evidence/ai-ferry-role4-vectors.txt")
            .lines()
            .filter(|l| !l.starts_with('#') && !l.is_empty())
        {
            let (case, outcome) = line.split_once(" -> ").unwrap();
            let f: Vec<&str> = case.split_whitespace().collect();
            assert_eq!(f.len(), 3, "{}", &line[..60.min(line.len())]);
            let g: Vec<i64> = f[0].split(',').map(num).collect();
            assert_eq!(g.len(), 5, "{}", &line[60.min(line.len())..]);
            let mut rows = BTreeMap::new();
            for t in f[1].split('+') {
                let v: Vec<i64> = t.split(',').map(num).collect();
                assert_eq!(v.len(), 2, "{t}");
                rows.insert(v[0], v[1]);
            }
            let mut text = String::from("@COSMIC\n3 ; Road movement multiplier\n\n@UNITS\n");
            let mut advanced = String::from("@UNITS_ADVANCED\n");
            for id in 0..50i64 {
                let hold = rows.get(&id).copied().unwrap_or(0);
                text += &format!("Unit{id},nil,0,1,0,1a,1d,1h,1f,1,{hold},0,nil,000000000000000\n");
                advanced += "11111111,0,0,0,0,0,00000000\n";
            }
            text += "\n@TERRAIN\n";
            for _ in 0..11 {
                text += "T,1,1,0,0,0,no,0,0,0,no,0,0,0,no,no\n";
            }
            text += "\n";
            text += &advanced;
            let rules = tot_kit::parse_rules(&text);
            let v: Vec<i64> = f[2].split(',').map(num).collect();
            assert_eq!(v.len(), 7, "{}", f[2]);
            let slot = v[0] as usize;
            let mut w = base.clone();
            let mut unit = w.units[0].clone();
            unit.id = 0;
            w.units = vec![unit; 16];
            let u = &mut w.units[slot];
            (u.type_id, u.owner, u.id) = (v[1] as u8, v[2] as u8, 100 + slot as u32);
            (u.x, u.y) = (v[3] as u16, v[4] as u16);
            u.work = v[5] as u8;
            u.orders = v[6] as u8;
            w.turn = g[4] as i16;
            let inp = Role4Inputs {
                nearest_dist: g[0] as i32,
                mask: g[1] as u32,
                cleared: g[2] as i32,
                hold_flag: g[3] as i32,
            };
            let got = w.role4_prelude(&rules, slot, &inp);
            let want: Vec<&str> = outcome.split_whitespace().collect();
            let short = &line[..line.len().min(200)];
            assert_eq!(got.stop, want[0], "stop\n{}", short);
            let want_frame: BTreeMap<u32, u32> = if want[1] == "-" {
                BTreeMap::new()
            } else {
                want[1]
                    .split('+')
                    .map(|p| {
                        let (o, val) = p.split_once('=').unwrap();
                        (
                            u32::from_str_radix(o, 16).unwrap(),
                            u32::from_str_radix(val, 16).unwrap(),
                        )
                    })
                    .collect()
            };
            assert_eq!(got.frame, want_frame, "frame\n{}", short);
            let after: Vec<i64> = want[2].split(',').map(num).collect();
            assert_eq!(i64::from(w.units[slot].work), after[0], "work\n{}", short);
            assert_eq!(
                i64::from(w.units[slot].orders),
                after[1],
                "orders\n{}",
                short
            );
            *seen.entry(got.stop.to_string()).or_default() += 1;
        }
        assert_eq!(seen.get("513464"), Some(&1474));
        assert_eq!(seen.get("512950"), Some(&526));
        eprintln!("{seen:?}");
    }
}
