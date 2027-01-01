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

pub mod ahead;
pub mod air;
pub mod compose;
pub mod dispatch;
pub mod empty;
pub mod foe;
pub mod goto_block;
pub mod hold;
pub mod human_loop;
pub mod join;
pub mod notes;
pub mod penalty;
pub mod pick;
pub mod pickers;
pub mod ring;
pub mod role1;
pub mod score;
pub mod seize;
pub mod settler;
pub mod shore;
pub mod strike;
pub mod tail;
pub mod terr;
pub mod tile;
pub mod units_loop;
pub mod walk;

use crate::WorldState;
use std::collections::BTreeMap;
use tot_kit::Rules;

/// The unit AI's draw `0x554aa0(low, high)`: the kernel asks with the range it wants and gets a value
/// in it. The replays answer from the recorded draws (`recorded`), the engine from the block's own
/// generator ([`crate::native_ai`]).
pub type Draw<'a> = dyn FnMut(i32, i32) -> i32 + 'a;

/// The draws of a recorded context as its probe answered them: the case's list in turn, begun again
/// at its end, each clamped to the range asked.
#[cfg(test)]
pub(crate) fn recorded(answers: &[i32]) -> impl FnMut(i32, i32) -> i32 + '_ {
    let mut answers = answers.iter().copied().cycle();
    move |low, high| low.max(high.min(answers.next().unwrap_or(0)))
}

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

/// What the role-4 ferry continuation reads from the unit AI's frame and the
/// per-civ/landmass tables.
#[derive(Debug, Clone)]
pub struct Role4ContInputs {
    /// The nearest city's distance `-0x178`.
    pub nearest_dist: i32,
    /// The sea stack pass's role mask `-8`.
    pub mask: u32,
    /// The sea stack pass's cleared count `-0x30`.
    pub cleared: i32,
    /// The port search's best score `-0x34`.
    pub best: i32,
    /// The selected city's counter `-0x28`.
    pub counter28: i32,
    /// The selected city slot `-0x160`.
    pub selected: i32,
    /// The port search's allow flag `-0x140`.
    pub flag140: i32,
    /// The own-nearest-city distance `-0x38`.
    pub own_distance: i32,
    /// The unit's landmass `-0xfc`.
    pub unit_landmass: i32,
    /// The civ's landmass counter `-0xf4`.
    pub counter: i32,
    /// The own nearest city `-0x3c`.
    pub own_slot: i32,
    /// The port search's candidate flag `-0xd8` (read only if not written).
    pub d8: i32,
    /// The unit's destination words `+0x14`/`+0x16` (signed).
    pub dest_x: i32,
    pub dest_y: i32,
}

/// What the role-4 ferry continuation answers and writes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Role4Continuation {
    /// The exit: `513464` (continue at the next block) or `51b1d4` (unit AI
    /// end tail).
    pub stop: &'static str,
    /// Every frame local written (final values).
    pub frame: BTreeMap<u32, u32>,
    /// The AI notes `0x4796d0` as `me:x:y:kind:value:0`.
    pub notes: Vec<String>,
}

impl WorldState {
    /// The unit AI's role-4 ferry continuation (`0x512dba`..`0x513464`); see
    /// the module documentation and `tools/ai_ferry_role4b_check.py`.
    pub fn role4_continuation(
        &mut self,
        rules: &Rules,
        unit: usize,
        inp: &Role4ContInputs,
        t: &crate::ferry_search::FerryTables,
        rand: &mut Draw,
    ) -> Role4Continuation {
        fn put(f: &mut BTreeMap<u32, u32>, off: u32, v: i64) {
            f.insert(off, v as i32 as u32);
        }
        let mut out = Role4Continuation {
            stop: "513464",
            frame: BTreeMap::new(),
            notes: Vec::new(),
        };
        let Some(u) = self.units.get(unit).filter(|u| u.id != 0) else {
            return out;
        };
        let me = i32::from(u.owner & 0x0F);
        let ty = usize::from(u.type_id);
        let hold = i32::from(rules.unit_hold(ty).unwrap_or(0) as u8 as i8);
        let mut best = inp.best;
        if inp.nearest_dist == 0 {
            let mismatch =
                ((i32::from(self.units[unit].work) ^ ((i32::from(self.turn) - 1) & 3)) & 3) != 0;
            if mismatch {
                let skip = inp.mask & 0x20 != 0 && inp.mask != 0x20 && hold <= inp.cleared;
                if !skip {
                    best = 1000;
                    put(&mut out.frame, 0x34, i64::from(best));
                }
            }
        }
        let mult = if inp.counter28 == 4 { 4 } else { 2 };
        put(&mut out.frame, 0x6c, i64::from(mult));
        let push_note = |out: &mut Role4Continuation, x: i32, y: i32, kind: i32, value: i32| {
            out.notes.push(format!("{me}:{x}:{y}:{kind}:{value}:0"));
        };
        if 3 * mult > best {
            let low = (inp.selected & 0x3f) as u32;
            self.units[unit].work = (0xFF - low) as u8;
            if inp.selected >= 0 {
                if let Some(c) = self.cities.get_mut(inp.selected as usize) {
                    c.flags |= 0x600;
                }
            }
            if inp.flag140 == 0 {
                let head = self.unit_head_at(inp.dest_x, inp.dest_y, false);
                let count5 = self.stack_role_count(rules, head, 5);
                if count5 == 0 {
                    if inp.counter28 != 5 {
                        push_note(&mut out, inp.dest_x, inp.dest_y, 5, mult);
                    }
                    if inp.counter28 != 5 {
                        push_note(&mut out, inp.dest_x, inp.dest_y, 0x15, mult - 1);
                    }
                }
                if inp.counter28 != 1 {
                    push_note(&mut out, inp.dest_x, inp.dest_y, 1, mult);
                }
                if inp.counter28 != 0 {
                    push_note(&mut out, inp.dest_x, inp.dest_y, 0, mult);
                }
                if inp.counter28 == 4 || inp.counter28 == 5 {
                    push_note(&mut out, inp.dest_x, inp.dest_y, 6, mult);
                }
            }
            push_note(&mut out, inp.dest_x, inp.dest_y, 7, 2);
            return out;
        }
        if inp.own_distance != 0 || self.stack_role_count(rules, unit as i32, 4) >= 2 {
            return out;
        }
        if rand(0, 3) == 0 && best != 1000 {
            return out;
        }
        let lm = inp.unit_landmass.max(0) as usize;
        let want = t
            .want
            .get(me as usize)
            .and_then(|r| r.get(lm))
            .copied()
            .unwrap_or(0) as i32;
        let weight = crate::ferry_helpers::landmass_city_weight(
            t.cities
                .get(me as usize)
                .and_then(|r| r.get(lm))
                .copied()
                .unwrap_or(0),
        );
        let boost = t
            .boost
            .get(me as usize)
            .and_then(|r| r.get(lm))
            .copied()
            .unwrap_or(0);
        if boost & 0x10 != 0 {
            return out;
        }
        let mut d8 = inp.d8;
        if want >= weight || inp.counter == 4 {
            d8 = 1;
            put(&mut out.frame, 0xd8, 1);
        }
        let mut f140 = inp.flag140;
        let allow = t
            .allow
            .get(me as usize)
            .and_then(|r| r.get(lm))
            .copied()
            .unwrap_or(0);
        if allow != 0 {
            f140 = 1;
            put(&mut out.frame, 0x140, 1);
        }
        if d8 == 0 && f140 == 0 {
            return out;
        }
        let own = inp.own_slot;
        put(&mut out.frame, 0x134, i64::from(own));
        let (cx, cy) = if own >= 0 {
            self.cities
                .get(own as usize)
                .map_or((0, 0), |c| (i32::from(c.x), i32::from(c.y)))
        } else {
            (0, 0)
        };
        if own >= 0 {
            if let Some(c) = self.cities.get_mut(own as usize) {
                c.flags |= 0x600;
            }
        }
        if d8 != 0 {
            let head = self.unit_head_at(cx, cy, false);
            let count5 = self.stack_role_count(rules, head, 5);
            if count5 == 0 {
                if inp.counter != 5 {
                    push_note(&mut out, cx, cy, 5, mult);
                }
                if inp.counter != 5 {
                    push_note(&mut out, cx, cy, 0x15, mult - 1);
                }
            }
            if inp.counter != 1 {
                push_note(&mut out, cx, cy, 1, mult);
            }
            if inp.counter != 0 {
                push_note(&mut out, cx, cy, 0, mult);
            }
            if inp.counter == 4 || inp.counter == 5 {
                push_note(&mut out, inp.dest_x, inp.dest_y, 6, mult);
            }
        }
        push_note(&mut out, cx, cy, 7, 2);
        put(&mut out.frame, 0xc4, 8);
        out.stop = "51b1d4";
        out
    }
}

/// What the ferry entry prelude reads from the unit AI's frame.
#[derive(Debug, Clone)]
pub struct FerryEntryInputs {
    /// The own-nearest-city distance `-0x38`.
    pub own_distance: i32,
    /// The `-0xc0` flag.
    pub flag_c0: i32,
    /// The `-0x90` flag.
    pub flag90: i32,
    /// Part B's hold flag `-0x1c`.
    pub hold_flag: i32,
    /// The nearest city's distance `-0x178`.
    pub nearest_dist: i32,
    /// The unit's landmass `-0xfc`.
    pub unit_landmass: i32,
    /// The mover's mission byte `+0xe` (the engine does not host it).
    pub mission: i32,
}

/// What the ferry entry prelude answers and writes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FerryEntry {
    /// The exit: `5135f7` (the ring search's entry) or `514344`.
    pub stop: &'static str,
    /// Every frame local written (final values).
    pub frame: BTreeMap<u32, u32>,
}

impl WorldState {
    /// The unit AI's ferry entry prelude (`0x513464`..`0x5135f7`); see the
    /// module documentation and `tools/ai_ferry_entry_check.py`.
    pub fn ferry_entry(
        &mut self,
        rules: &Rules,
        unit: usize,
        inp: &FerryEntryInputs,
    ) -> FerryEntry {
        let mut out = FerryEntry {
            stop: "514344",
            frame: BTreeMap::new(),
        };
        if self.units.get(unit).is_none_or(|u| u.id == 0) {
            return out;
        }
        if inp.own_distance == 0 {
            let mut found = None;
            for cur in self.stack_chain(unit) {
                let t = usize::from(self.units[cur].type_id);
                let role = rules.unit_role(t).unwrap_or(0) as i8;
                if role == 5 {
                    found = Some(cur);
                    break;
                }
            }
            let last = found.map_or(-1i32, |c| c as i32);
            out.frame.insert(0xc8, last as u32);
            if let Some(cur) = found {
                let mut order = self.stack_chain(cur);
                if let Some(pos) = order.iter().position(|&i| i == cur) {
                    let first = order.remove(pos);
                    order.insert(0, first);
                    for (pos, &i) in order.iter().enumerate() {
                        self.units[i].stack_pos = pos as u16;
                    }
                }
            }
        }
        let mut c0 = inp.flag_c0;
        if c0 != 0 {
            let u = &self.units[unit];
            if inp.mission == 0x41 && u.orders == 0x0c && inp.nearest_dist != 0 {
                let (dx, dy) = match u.goto {
                    Some((x, y)) => (i32::from(x), i32::from(y)),
                    None => (-1, -1),
                };
                let city = if dx >= 0 && dy >= 0 {
                    self.original_city_at(dx as u16, dy as u16)
                } else {
                    None
                };
                out.frame
                    .insert(0x134, city.map_or(-1i32, |c| c as i32) as u32);
                if let Some(city) = city {
                    let flags_80 = self.cities.get(city).is_some_and(|c| c.flags & 0x80 != 0);
                    if flags_80
                        && self.touches_water(city, inp.unit_landmass as u8)
                        && (self.turn & 0xf) != 0
                    {
                        c0 = 0;
                        out.frame.insert(0xc0, 0);
                    }
                }
            }
        }
        if c0 != 0 || inp.flag90 != 0 || inp.hold_flag != 0 {
            out.stop = "5135f7";
        }
        out
    }
}

/// One entry of the 48-entry per-civ AI slot table (`0x5f73b2 + 8 k`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AiSlot {
    pub x: i16,
    pub y: i16,
    pub map: i16,
    pub kind: i8,
    pub value: i8,
}

/// What the ferry city picker reads from the unit AI's frame and tables.
#[derive(Debug, Clone)]
pub struct FerryCityPickInputs {
    /// Part B's hold flag `-0x1c`.
    pub hold_flag: i32,
    /// The effective role `-0xe0`.
    pub role: i32,
    /// The busy flag `-0x158`.
    pub busy: i32,
    /// The role mask `-8`.
    pub mask: u32,
    /// The own-nearest-city distance `-0x38`.
    pub own_distance: i32,
    /// The own nearest city `-0x3c`.
    pub own_slot: i32,
    /// The unit's landmass `-0xfc`.
    pub unit_landmass: i32,
    /// The city count word `0x607668`.
    pub city_count: i32,
    /// The per-civ, per-landmass counter `0x5f7270`.
    pub counters: Vec<Vec<u8>>,
    /// The mover's 48-entry AI slot table (`0x5f73b2`).
    pub ai_slots: Vec<AiSlot>,
}

/// What the ferry city picker answers and does.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FerryCityPick {
    /// The exit: `51b1c0`, `515af3` or `51469d`.
    pub stop: &'static str,
    /// Every frame local written (final values).
    pub frame: BTreeMap<u32, u32>,
    /// The mission byte `0x41` written by `0x505b1f`, reported.
    pub mission_write: Option<u8>,
    /// The destinations `0x505b1f(unit, 0x41, x, y)` issued.
    pub goto_calls: Vec<(i32, i32)>,
}

impl WorldState {
    /// `0x479509(civ, x, y, map, kind)`: the highest magnitude of the matching
    /// entries' signed value bytes in the civ's 48-entry AI slot table.
    pub(crate) fn ai_slot_value(
        civ: i32,
        x: i32,
        y: i32,
        map: i32,
        kind: i32,
        slots: &[AiSlot],
    ) -> i32 {
        let mut best = 0i32;
        for s in slots.iter().take(48) {
            if i32::from(s.x) != x
                || i32::from(s.y) != y
                || i32::from(s.map) != map
                || i32::from(s.kind) != kind
            {
                continue;
            }
            let v = i32::from(s.value);
            let cur = if v > 0 { v } else { -v };
            let _ = civ;
            if i32::from((best as u8) as i8) > cur {
                continue;
            }
            best = if v > 0 { v } else { -v };
        }
        best
    }

    /// The unit AI's ferry city picker (`0x514344`..`0x51469d`); see the module
    /// documentation and `tools/ai_ferry_city_check.py`.
    pub fn ferry_city_pick(
        &mut self,
        rules: &Rules,
        unit: usize,
        inp: &FerryCityPickInputs,
    ) -> FerryCityPick {
        fn put(f: &mut BTreeMap<u32, u32>, off: u32, v: i64) {
            f.insert(off, v as i32 as u32);
        }
        let mut out = FerryCityPick {
            stop: "51469d",
            frame: BTreeMap::new(),
            mission_write: None,
            goto_calls: Vec::new(),
        };
        if inp.hold_flag != 0 {
            out.stop = "51b1c0";
            return out;
        }
        if inp.role != 4 && inp.busy != 0 {
            out.stop = "515af3";
            return out;
        }
        if self.units.get(unit).is_none_or(|u| u.id == 0) {
            return out;
        }
        let u = self.units[unit].clone();
        let me = i32::from(u.owner & 0x0F);
        let t = usize::from(u.type_id);
        let hold = i32::from(rules.unit_hold(t).unwrap_or(0) as u8 as i8);
        if u.orders == 0x0c || (inp.mask & 3) == 0 || hold == 0 {
            return out;
        }
        let mut best = 24i32;
        put(&mut out.frame, 0x34, i64::from(best));
        let sites = crate::site::SiteMap::of(&self.map, &self.cities, self.game_flags);
        let (ux, uy) = (i32::from(u.x), i32::from(u.y));
        let count = inp.city_count.max(0);
        for idx in 0..count {
            let slot = idx as usize;
            let Some(city) = self.cities.get(slot).cloned() else {
                continue;
            };
            if city.city_id == 0 || city.map_id != 0 || i32::from(city.owner as u8 as i8) != me {
                continue;
            }
            let (cx, cy) = (i32::from(city.x), i32::from(city.y));
            let lm = sites.landmass(cx, cy, 0) as i32;
            put(&mut out.frame, 0x174, i64::from(lm));
            let counter = inp
                .counters
                .get(me as usize)
                .and_then(|r| r.get(lm.max(0) as usize))
                .copied()
                .unwrap_or(0);
            if counter != 1 {
                continue;
            }
            let water = if inp.own_distance == 0 {
                inp.own_slot >= 0
                    && slot < self.cities.len()
                    && (inp.own_slot as usize) < self.cities.len()
                    && self.cities_share_water(inp.own_slot as usize, slot)
            } else {
                self.touches_water(slot, inp.unit_landmass as u8)
            };
            if !water {
                continue;
            }
            let mut score = self.step_distance((ux, uy), (cx, cy));
            put(&mut out.frame, 0x6c, i64::from(score));
            let owner = sites.unit_owner(cx, cy, 0);
            if owner < 0 {
                score /= 2;
                put(&mut out.frame, 0x6c, i64::from(score));
            } else if Self::ai_slot_value(
                me,
                cx,
                cy,
                i32::from(city.map_id as i16),
                1,
                &inp.ai_slots,
            ) != 0
            {
                score -= score / 3;
                put(&mut out.frame, 0x6c, i64::from(score));
            }
            if best > score {
                best = score;
                put(&mut out.frame, 0x34, i64::from(best));
                self.units[unit].orders = 0x0c;
                self.units[unit].goto = Some((city.x, city.y));
                out.mission_write = Some(0x41);
                out.goto_calls.push((cx, cy));
            }
        }
        put(&mut out.frame, 0x134, i64::from(count));
        out
    }
}

/// What the war-target city picker reads from the unit AI's frame.
#[derive(Debug, Clone)]
pub struct FerryWarCityInputs {
    /// The role mask `-8`.
    pub mask: u32,
    /// The own-nearest-city distance `-0x38`.
    pub own_distance: i32,
    /// The own nearest city `-0x3c`.
    pub own_slot: i32,
    /// The unit's landmass `-0xfc`.
    pub unit_landmass: i32,
    /// The city count word `0x607668`.
    pub city_count: i32,
}

/// What the war-target city picker answers and does.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FerryWarCityPick {
    /// The only exit label: `514a0f`.
    pub stop: &'static str,
    /// Every frame local written (final values).
    pub frame: BTreeMap<u32, u32>,
    /// The mission byte `0x49` written by `0x505b1f`, reported.
    pub mission_write: Option<u8>,
    /// The destinations `0x505b1f(unit, 0x49, x, y)` issued.
    pub goto_calls: Vec<(i32, i32)>,
}

impl WorldState {
    /// The unit AI's war-target city picker (`0x51469d`..`0x514a0f`); see the
    /// module documentation and `tools/ai_ferry_war_city_check.py`.
    pub fn ferry_war_city_pick(
        &mut self,
        unit: usize,
        inp: &FerryWarCityInputs,
    ) -> FerryWarCityPick {
        fn put(f: &mut BTreeMap<u32, u32>, off: u32, v: i64) {
            f.insert(off, v as i32 as u32);
        }
        let mut out = FerryWarCityPick {
            stop: "514a0f",
            frame: BTreeMap::new(),
            mission_write: None,
            goto_calls: Vec::new(),
        };
        if self.units.get(unit).is_none_or(|u| u.id == 0) {
            return out;
        }
        let u = self.units[unit].clone();
        if u.orders == 0x0c || (inp.mask & 3) == 0 {
            return out;
        }
        let me = i32::from(u.owner & 0x0F);
        let mut best = 999i32;
        put(&mut out.frame, 0x34, i64::from(best));
        let sites = crate::site::SiteMap::of(&self.map, &self.cities, self.game_flags);
        let (ux, uy) = (i32::from(u.x), i32::from(u.y));
        let count = inp.city_count.max(0);
        for idx in 0..count {
            let slot = idx as usize;
            let Some(city) = self.cities.get(slot).cloned() else {
                continue;
            };
            if city.city_id == 0 || city.map_id != 0 {
                continue;
            }
            let owner = i32::from(city.owner as u8 as i8);
            put(&mut out.frame, 0x74, i64::from(owner));
            if owner == me {
                continue;
            }
            if (me as usize) < 8
                && (owner as usize) < 8
                && self.diplomacy[me as usize & 7][owner as usize & 7] & 0x2000 == 0
            {
                continue;
            }
            let (cx, cy) = (i32::from(city.x), i32::from(city.y));
            if sites.unit_owner(cx, cy, 0) >= 0 {
                continue;
            }
            let lm = sites.landmass(cx, cy, 0) as i32;
            put(&mut out.frame, 0x174, i64::from(lm));
            let water = if inp.own_distance == 0 {
                inp.own_slot >= 0
                    && slot < self.cities.len()
                    && (inp.own_slot as usize) < self.cities.len()
                    && self.cities_share_water(inp.own_slot as usize, slot)
            } else {
                self.touches_water(slot, inp.unit_landmass as u8)
            };
            if !water {
                continue;
            }
            let mut score = self.step_distance((ux, uy), (cx, cy));
            let mut found_ally = None;
            for ally in 1..8i32 {
                let ally_bit = 1u16 << (ally as u16 & 7);
                if u16::from(self.human_mask) & ally_bit == 0 {
                    continue;
                }
                if self.diplomacy[me as usize & 7][ally as usize & 7] & 0x8 == 0 {
                    continue;
                }
                if owner >= 0
                    && (owner as usize) < 8
                    && self.diplomacy[ally as usize & 7][owner as usize & 7] & 0x2000 != 0
                {
                    score /= 2;
                    found_ally = Some(ally);
                    break;
                }
            }
            put(&mut out.frame, 0x14c, i64::from(found_ally.unwrap_or(8)));
            if city.flags & 0x0800_0000 != 0 {
                score <<= 1;
            }
            put(&mut out.frame, 0x6c, i64::from(score));
            if best > score {
                best = score;
                put(&mut out.frame, 0x34, i64::from(best));
                self.units[unit].work = (idx & 7) as u8;
                self.units[unit].orders = 0x0c;
                self.units[unit].goto = Some((city.x, city.y));
                out.mission_write = Some(0x49);
                out.goto_calls.push((cx, cy));
            }
        }
        put(&mut out.frame, 0x134, i64::from(count));
        out
    }
}

#[cfg(test)]
mod tests {
    //! The replay of the sea-domain stack pass and transport prelude.

    #[test]
    fn native_ship_prelude_sequence() {
        use super::Role4Inputs;
        use crate::ai_ferry::ring::tests::{frame_of, ring_rules, ring_world};
        use std::collections::BTreeMap;

        let booted = crate::boot(&crate::tests_support::synthetic_save(), 1);
        let treaties = ["0"; 64].join(",");
        let corpus = include_str!("../../../docs/evidence/ai-ship-prelude-vectors.txt");
        let mut pass = 0;
        let mut entered = 0;
        let mut skipped = 0;
        for (index, row) in corpus.lines().skip(1).enumerate() {
            let [frame, types, units, runtime, _, stop, writes, orders, plans, work]: [&str; 10] =
                row.split_whitespace()
                    .collect::<Vec<_>>()
                    .try_into()
                    .unwrap();
            let locals: BTreeMap<u32, i32> = frame
                .split(',')
                .map(|item| {
                    let (off, value) = item.split_once(':').unwrap();
                    (
                        u32::from_str_radix(off, 16).unwrap(),
                        value.parse().unwrap(),
                    )
                })
                .collect();
            let get = |offset| locals[&offset];
            let unit = get(0x168) as usize;
            let format_types = |value: &str| -> [u8; 4] {
                value
                    .split(':')
                    .map(|field| field.parse().unwrap())
                    .collect::<Vec<_>>()
                    .try_into()
                    .unwrap()
            };
            let type_rows: Vec<_> = types.split('+').map(format_types).collect();
            let encoded: Vec<_> = type_rows
                .iter()
                .map(|&[kind, _, role, hold]| format!("{kind}:0:{role:x}:{hold:x}"))
                .collect();
            let mut rules = ring_rules(&encoded.join("+"));
            for [kind, domain, _, _] in type_rows {
                rules.sections.get_mut("UNITS").unwrap().rows[usize::from(kind)][2] =
                    domain.to_string();
            }
            let values: Vec<i16> = runtime
                .split(',')
                .map(|field| field.parse().unwrap())
                .collect();
            let mut world = ring_world(&booted, "-", units, "00f201", &treaties);
            world.turn = values[0];
            world.units[unit].work = values[1] as u8;

            let stack = world.sea_stack_pass(
                &rules,
                unit,
                &SeaStackInputs {
                    domain: get(0x144),
                    role: get(0xe0),
                    own_slot: get(0x3c),
                    requested: get(0x11c),
                    own_distance: get(0x38),
                    counter: get(0xf4),
                },
            );
            let mut path = stack.stop;
            let mut native_writes = stack.frame;
            if path == "5127d5" {
                let prelude = world.role4_prelude(
                    &rules,
                    unit,
                    &Role4Inputs {
                        nearest_dist: get(0x178),
                        mask: native_writes[&8],
                        cleared: native_writes[&0x30] as i32,
                        hold_flag: get(0x1c),
                    },
                );
                path = prelude.stop;
                native_writes.extend(prelude.frame);
            }
            assert_eq!(path, stop, "case {index}");
            assert_eq!(native_writes, frame_of(writes), "case {index}");
            assert_eq!(
                world.units[unit].work,
                work.parse().unwrap(),
                "case {index}"
            );
            for record in orders.split('+') {
                let (slot, order) = record.split_once(':').unwrap();
                assert_eq!(
                    world.units[slot.parse::<usize>().unwrap()].orders,
                    order.parse().unwrap(),
                    "case {index}"
                );
            }
            let plan_log = if stack.plan_calls.is_empty() {
                "-".to_string()
            } else {
                stack.plan_calls.join("+")
            };
            assert_eq!(plan_log, plans, "case {index}");
            match path {
                "514344" => pass += 1,
                "512950" => entered += 1,
                "513464" => skipped += 1,
                _ => panic!("case {index} unknown exit {path}"),
            }
        }
        assert_eq!((pass, entered, skipped), (1200, 356, 444));
    }

    use super::{recorded, SeaStackInputs, WorldState};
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
        w.units = vec![unit; 16].into();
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
        assert_eq!(plan_calls, 1032, "{plan_calls}");
        assert_eq!(seen.get("515af3"), Some(&697));
        assert_eq!(seen.get("5127d5"), Some(&316));
        assert_eq!(seen.get("514344"), Some(&987));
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
            w.units = vec![unit; 16].into();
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
        assert_eq!(seen.get("513464"), Some(&1450));
        assert_eq!(seen.get("512950"), Some(&550));
        eprintln!("{seen:?}");
    }

    #[test]
    fn native_ferry_role4b_vectors() {
        use super::Role4ContInputs;
        use crate::ferry_search::FerryTables;
        let base = crate::boot(&crate::tests_support::synthetic_save(), 1);
        let mut seen = BTreeMap::<String, usize>::new();
        let mut notes = 0usize;
        for line in include_str!("../../../docs/evidence/ai-ferry-role4b-vectors.txt")
            .lines()
            .filter(|l| !l.starts_with('#') && !l.is_empty())
        {
            let (case, outcome) = line.split_once(" -> ").unwrap();
            let f: Vec<&str> = case.split_whitespace().collect();
            assert_eq!(f.len(), 5, "{}", &line[..60.min(line.len())]);
            let g: Vec<i64> = f[0].split(',').map(num).collect();
            assert_eq!(g.len(), 16, "{}", &line[60.min(line.len())..]);
            let mut rows = BTreeMap::new();
            for t in f[2].split('+') {
                let v: Vec<i64> = t.split(',').map(num).collect();
                assert_eq!(v.len(), 4, "{t}");
                rows.insert(v[0], (v[1], v[2], v[3]));
            }
            let mut text = String::from("@COSMIC\n3 ; Road movement multiplier\n\n@UNITS\n");
            let mut advanced = String::from("@UNITS_ADVANCED\n");
            for id in 0..50i64 {
                let (dom, hold, role) = rows.get(&id).copied().unwrap_or((0, 0, 0));
                text += &format!(
                    "Unit{id},nil,{dom},1,0,1a,1d,1h,1f,1,{hold},{role},nil,000000000000000\n"
                );
                advanced += "11111111,0,0,0,0,0,00000000\n";
            }
            text += "\n@TERRAIN\n";
            for _ in 0..11 {
                text += "T,1,1,0,0,0,no,0,0,0,no,0,0,0,no,no\n";
            }
            text += "\n";
            text += &advanced;
            let rules = tot_kit::parse_rules(&text);
            let mut w = base.clone();
            let mut proto = w.units[0].clone();
            proto.id = 0;
            w.units = vec![proto; 16].into();
            let units: Vec<Vec<i64>> = f[3]
                .split('+')
                .map(|u| u.split(',').map(num).collect())
                .collect();
            let mover = units[0][0] as usize;
            for u in &units {
                let s = &mut w.units[u[0] as usize];
                (s.type_id, s.owner, s.id) = (u[1] as u8, u[2] as u8, 100 + u[0] as u32);
                (s.x, s.y) = (u[3] as u16, u[4] as u16);
                s.stack_pos = u[5] as u16;
                s.work = u[6] as u8;
                s.orders = u[7] as u8;
            }
            w.units[mover].goto = if g[13] >= 0 && g[14] >= 0 {
                Some((g[13] as u16, g[14] as u16))
            } else {
                None
            };
            let template = w.cities[0].clone();
            w.cities.clear();
            let mut dead = template.clone();
            dead.city_id = 0;
            dead.owner = 0;
            dead.flags = 0;
            w.cities.push(dead);
            for (i, c) in f[1].split('+').enumerate() {
                let v: Vec<i64> = c.split(',').map(num).collect();
                assert_eq!(v.len(), 4, "{c}");
                let mut city = template.clone();
                city.x = v[0] as u16;
                city.y = v[1] as u16;
                city.owner = v[2] as u16;
                city.map_id = 0;
                city.city_id = 901 + i as u32;
                city.flags = v[3] as u32;
                w.cities.push(city);
            }
            let grids: Vec<Vec<i64>> = f[4]
                .split('/')
                .map(|raw| raw.split(',').map(num).collect())
                .collect();
            let to16 = |g: &Vec<i64>| -> Vec<Vec<u16>> {
                g.chunks(6)
                    .map(|r| r.iter().map(|&x| x as u16).collect())
                    .collect()
            };
            let to8 = |g: &Vec<i64>| -> Vec<Vec<u8>> {
                g.chunks(6)
                    .map(|r| r.iter().map(|&x| x as u8).collect())
                    .collect()
            };
            let tables = FerryTables {
                want: to16(&grids[0]),
                fear: vec![vec![0u16; 6]; 8],
                allow: to8(&grids[1]),
                boost: to8(&grids[2]),
                counter: vec![vec![0u8; 6]; 8],
                cities: to8(&grids[3]),
            };
            w.turn = g[15] as i16;
            let inp = Role4ContInputs {
                nearest_dist: g[0] as i32,
                mask: g[1] as u32,
                cleared: g[2] as i32,
                best: g[3] as i32,
                counter28: g[4] as i32,
                selected: g[5] as i32,
                flag140: g[6] as i32,
                own_distance: g[7] as i32,
                unit_landmass: g[8] as i32,
                counter: g[9] as i32,
                own_slot: g[10] as i32,
                d8: g[11] as i32,
                dest_x: g[13] as i32,
                dest_y: g[14] as i32,
            };
            let got =
                w.role4_continuation(&rules, mover, &inp, &tables, &mut recorded(&[g[12] as i32]));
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
            assert_eq!(
                i64::from(w.units[mover].work),
                num(want[2]),
                "work\n{}",
                short
            );
            for (i, fw) in want[3].split('+').enumerate() {
                assert_eq!(
                    i64::from(w.cities[1 + i].flags),
                    num(fw),
                    "city flags {i}\n{}",
                    short
                );
            }
            let calls = if got.notes.is_empty() {
                "-".to_string()
            } else {
                got.notes.join("+")
            };
            assert_eq!(calls, want[4], "notes\n{}", short);
            *seen.entry(got.stop.to_string()).or_default() += 1;
            notes += got.notes.len();
        }
        assert_eq!(seen.get("513464"), Some(&1791));
        assert_eq!(seen.get("51b1d4"), Some(&209));
        assert_eq!(notes, 3284);
        eprintln!("{seen:?} notes {notes}");
    }

    #[test]
    fn native_ferry_entry_vectors() {
        use super::FerryEntryInputs;
        let base = crate::boot(&crate::tests_support::synthetic_save(), 1);
        let mut seen = BTreeMap::<String, usize>::new();
        let mut cleared = 0usize;
        let mut reordered = 0usize;
        for line in include_str!("../../../docs/evidence/ai-ferry-entry-vectors.txt")
            .lines()
            .filter(|l| !l.starts_with('#') && !l.is_empty())
        {
            let (case, outcome) = line.split_once(" -> ").unwrap();
            let f: Vec<&str> = case.split_whitespace().collect();
            assert_eq!(f.len(), 5, "{}", &line[..60.min(line.len())]);
            let g: Vec<i64> = f[0].split(',').map(num).collect();
            assert_eq!(g.len(), 11, "{}", &line[60.min(line.len())..]);
            let mut rows = BTreeMap::new();
            for t in f[2].split('+') {
                let v: Vec<i64> = t.split(',').map(num).collect();
                assert_eq!(v.len(), 3, "{t}");
                rows.insert(v[0], (v[1], v[2]));
            }
            let mut text = String::from("@COSMIC\n3 ; Road movement multiplier\n\n@UNITS\n");
            let mut advanced = String::from("@UNITS_ADVANCED\n");
            for id in 0..50i64 {
                let (dom, role) = rows.get(&id).copied().unwrap_or((0, 0));
                text +=
                    &format!("Unit{id},nil,{dom},1,0,1a,1d,1h,1f,1,0,{role},nil,000000000000000\n");
                advanced += "11111111,0,0,0,0,0,00000000\n";
            }
            text += "\n@TERRAIN\n";
            for _ in 0..11 {
                text += "T,1,1,0,0,0,no,0,0,0,no,0,0,0,no,no\n";
            }
            text += "\n";
            text += &advanced;
            let rules = tot_kit::parse_rules(&text);
            let n = 200;
            let (mut improvements, mut owner_nib) = (vec![0u8; n], vec![0xFu8; n]);
            let (mut terrain, mut landmass) = (vec![2u8; n], vec![1u8; n]);
            for (i, t) in f[4].split(',').enumerate() {
                assert_eq!(t.len(), 5, "{t}");
                improvements[i] = u8::from_str_radix(&t[0..2], 16).unwrap();
                owner_nib[i] = u8::from_str_radix(&t[2..3], 16).unwrap();
                terrain[i] = u8::from_str_radix(&t[3..4], 16).unwrap();
                landmass[i] = u8::from_str_radix(&t[4..5], 16).unwrap();
            }
            let mut w = base.clone();
            w.map = crate::MapState {
                stored_w: 10,
                stored_h: 20,
                terrain,
                landmass,
                landmass_values: vec![0; 256],
                landmass_sizes: Vec::new(),
                fertile_land: Vec::new(),
                site_bits: vec![0; n],
                fertility: vec![0; n],
                special: vec![false; n],
                river: vec![false; n],
                road: vec![false; n],
                rail: vec![false; n],
                improvements,
                visible: vec![0; n],
                known_improvements: std::array::from_fn(|_| vec![0; n]),
                owner: owner_nib,
                resource_seed: 0,
                huts_enabled: false,
                other_seeds: Vec::new(),
            };
            let template = w.cities[0].clone();
            w.cities.clear();
            let mut dead = template.clone();
            dead.city_id = 0;
            dead.owner = 0;
            dead.flags = 0;
            w.cities.push(dead);
            for (i, c) in f[1].split('+').enumerate() {
                let v: Vec<i64> = c.split(',').map(num).collect();
                assert_eq!(v.len(), 4, "{c}");
                let mut city = template.clone();
                city.x = v[0] as u16;
                city.y = v[1] as u16;
                city.owner = v[2] as u16;
                city.map_id = 0;
                city.city_id = 901 + i as u32;
                city.flags = v[3] as u32;
                w.cities.push(city);
            }
            let mut proto = w.units[0].clone();
            proto.id = 0;
            w.units = vec![proto; 16].into();
            let units: Vec<Vec<i64>> = f[3]
                .split('+')
                .map(|u| u.split(',').map(num).collect())
                .collect();
            let mover = units[0][0] as usize;
            for u in &units {
                let s = &mut w.units[u[0] as usize];
                (s.type_id, s.owner, s.id) = (u[1] as u8, u[2] as u8, 100 + u[0] as u32);
                (s.x, s.y) = (u[3] as u16, u[4] as u16);
                s.stack_pos = u[5] as u16;
                s.orders = u[6] as u8;
            }
            w.turn = g[8] as i16;
            w.units[mover].goto = if g[9] >= 0 && g[10] >= 0 {
                Some((g[9] as u16, g[10] as u16))
            } else {
                None
            };
            let inp = FerryEntryInputs {
                own_distance: g[0] as i32,
                flag_c0: g[1] as i32,
                flag90: g[2] as i32,
                hold_flag: g[3] as i32,
                nearest_dist: g[4] as i32,
                unit_landmass: g[5] as i32,
                mission: g[6] as i32,
            };
            let got = w.ferry_entry(&rules, mover, &inp);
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
            for p in want[2].split('+') {
                let (s, pos) = p.split_once(':').unwrap();
                let slot = s.parse::<usize>().unwrap();
                assert_eq!(
                    usize::from(w.units[slot].stack_pos),
                    pos.parse::<usize>().unwrap(),
                    "stack pos {slot}\n{}",
                    short
                );
            }
            *seen.entry(got.stop.to_string()).or_default() += 1;
            cleared += usize::from(got.frame.contains_key(&0xc0));
            let before: BTreeMap<usize, u16> =
                units.iter().map(|u| (u[0] as usize, u[5] as u16)).collect();
            if units
                .iter()
                .any(|u| w.units[u[0] as usize].stack_pos != before[&(u[0] as usize)])
            {
                reordered += 1;
            }
        }
        assert_eq!(seen.get("5135f7"), Some(&1561));
        assert_eq!(seen.get("514344"), Some(&439));
        assert_eq!(cleared, 366);
        assert_eq!(reordered, 234);
        eprintln!("{seen:?} cleared {cleared} reordered {reordered}");
    }

    #[test]
    fn native_ferry_city_vectors() {
        use super::{AiSlot, FerryCityPickInputs};
        let base = crate::boot(&crate::tests_support::synthetic_save(), 1);
        let mut seen = BTreeMap::<String, usize>::new();
        let mut calls = 0usize;
        for line in include_str!("../../../docs/evidence/ai-ferry-city-vectors.txt")
            .lines()
            .filter(|l| !l.starts_with('#') && !l.is_empty())
        {
            let (case, outcome) = line.split_once(" -> ").unwrap();
            let f: Vec<&str> = case.split_whitespace().collect();
            assert_eq!(f.len(), 7, "{}", &line[..60.min(line.len())]);
            let g: Vec<i64> = f[0].split(',').map(num).collect();
            assert_eq!(g.len(), 8, "{}", &line[60.min(line.len())..]);
            let mut rows = BTreeMap::new();
            for t in f[2].split('+') {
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
            let n = 200;
            let (mut improvements, mut owner_nib) = (vec![0u8; n], vec![0xFu8; n]);
            let (mut terrain, mut landmass) = (vec![2u8; n], vec![1u8; n]);
            for (i, t) in f[4].split(',').enumerate() {
                assert_eq!(t.len(), 5, "{t}");
                improvements[i] = u8::from_str_radix(&t[0..2], 16).unwrap();
                owner_nib[i] = u8::from_str_radix(&t[2..3], 16).unwrap();
                terrain[i] = u8::from_str_radix(&t[3..4], 16).unwrap();
                landmass[i] = u8::from_str_radix(&t[4..5], 16).unwrap();
            }
            let mut w = base.clone();
            w.map = crate::MapState {
                stored_w: 10,
                stored_h: 20,
                terrain,
                landmass,
                landmass_values: vec![0; 256],
                landmass_sizes: Vec::new(),
                fertile_land: Vec::new(),
                site_bits: vec![0; n],
                fertility: vec![0; n],
                special: vec![false; n],
                river: vec![false; n],
                road: vec![false; n],
                rail: vec![false; n],
                improvements,
                visible: vec![0; n],
                known_improvements: std::array::from_fn(|_| vec![0; n]),
                owner: owner_nib,
                resource_seed: 0,
                huts_enabled: false,
                other_seeds: Vec::new(),
            };
            let template = w.cities[0].clone();
            w.cities.clear();
            let mut dead = template.clone();
            dead.city_id = 0;
            dead.owner = 0;
            w.cities.push(dead);
            for (i, c) in f[1].split('+').enumerate() {
                let v: Vec<i64> = c.split(',').map(num).collect();
                assert_eq!(v.len(), 3, "{c}");
                let mut city = template.clone();
                city.x = v[0] as u16;
                city.y = v[1] as u16;
                city.owner = v[2] as u16;
                city.map_id = 0;
                city.city_id = 901 + i as u32;
                w.cities.push(city);
            }
            let u: Vec<i64> = f[3].split(',').map(num).collect();
            assert_eq!(u.len(), 9, "{}", f[3]);
            let slot = u[0] as usize;
            let mut proto = w.units[0].clone();
            proto.id = 0;
            w.units = vec![proto; 16].into();
            let rec = &mut w.units[slot];
            (rec.type_id, rec.owner, rec.id) = (u[1] as u8, u[2] as u8, 100 + slot as u32);
            (rec.x, rec.y) = (u[3] as u16, u[4] as u16);
            rec.orders = u[5] as u8;
            let initial_mission = u[6] as u8;
            rec.goto = if u[7] >= 0 && u[8] >= 0 {
                Some((u[7] as u16, u[8] as u16))
            } else {
                None
            };
            let counters: Vec<Vec<u8>> = f[5]
                .split(',')
                .map(|v| v.parse::<u8>().unwrap())
                .collect::<Vec<u8>>()
                .chunks(6)
                .map(<[u8]>::to_vec)
                .collect();
            let chunks: Vec<&str> = f[6].split('+').collect();
            assert_eq!(chunks.len(), 48, "{}", &line[..60.min(line.len())]);
            let mut ai_slots = Vec::new();
            for chunk in chunks {
                assert_eq!(chunk.len(), 20, "{chunk}");
                let part = |i: usize| -> u16 {
                    u16::from_str_radix(&chunk[4 * i..4 * i + 4], 16).unwrap()
                };
                ai_slots.push(AiSlot {
                    x: part(0) as i16,
                    y: part(1) as i16,
                    map: part(2) as i16,
                    kind: part(3) as u8 as i8,
                    value: part(4) as u8 as i8,
                });
            }
            let inp = FerryCityPickInputs {
                hold_flag: g[0] as i32,
                role: g[1] as i32,
                busy: g[2] as i32,
                mask: g[3] as u32,
                own_distance: g[4] as i32,
                own_slot: g[5] as i32,
                unit_landmass: g[6] as i32,
                city_count: g[7] as i32,
                counters,
                ai_slots,
            };
            let got = w.ferry_city_pick(&rules, slot, &inp);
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
            assert_eq!(
                i64::from(w.units[slot].orders),
                after[0],
                "orders\n{}",
                short
            );
            let mission = i64::from(got.mission_write.unwrap_or(initial_mission));
            assert_eq!(mission, after[1], "mission\n{}", short);
            let want_goto = if after[2] >= 0 && after[3] >= 0 {
                Some((after[2] as u16, after[3] as u16))
            } else {
                None
            };
            assert_eq!(w.units[slot].goto, want_goto, "goto\n{}", short);
            let got_calls = if got.goto_calls.is_empty() {
                "-".to_string()
            } else {
                got.goto_calls
                    .iter()
                    .map(|&(x, y)| format!("{slot}:65:{x}:{y}"))
                    .collect::<Vec<_>>()
                    .join("+")
            };
            assert_eq!(got_calls, want[3], "calls\n{}", short);
            *seen.entry(got.stop.to_string()).or_default() += 1;
            calls += got.goto_calls.len();
        }
        assert_eq!(seen.get("51469d"), Some(&1657));
        assert_eq!(seen.get("51b1c0"), Some(&249));
        assert_eq!(seen.get("515af3"), Some(&94));
        assert_eq!(calls, 360);
        eprintln!("{seen:?} calls {calls}");
    }

    #[test]
    fn native_ferry_war_city_vectors() {
        use super::FerryWarCityInputs;
        let base = crate::boot(&crate::tests_support::synthetic_save(), 1);
        let mut seen = BTreeMap::<String, usize>::new();
        let mut calls = 0usize;
        for line in include_str!("../../../docs/evidence/ai-ferry-war-city-vectors.txt")
            .lines()
            .filter(|l| !l.starts_with('#') && !l.is_empty())
        {
            let (case, outcome) = line.split_once(" -> ").unwrap();
            let f: Vec<&str> = case.split_whitespace().collect();
            assert_eq!(f.len(), 5, "{}", &line[..60.min(line.len())]);
            let g: Vec<i64> = f[0].split(',').map(num).collect();
            assert_eq!(g.len(), 6, "{}", &line[60.min(line.len())..]);
            let n = 200;
            let (mut improvements, mut owner_nib) = (vec![0u8; n], vec![0xFu8; n]);
            let (mut terrain, mut landmass) = (vec![2u8; n], vec![1u8; n]);
            for (i, t) in f[3].split(',').enumerate() {
                assert_eq!(t.len(), 5, "{t}");
                improvements[i] = u8::from_str_radix(&t[0..2], 16).unwrap();
                owner_nib[i] = u8::from_str_radix(&t[2..3], 16).unwrap();
                terrain[i] = u8::from_str_radix(&t[3..4], 16).unwrap();
                landmass[i] = u8::from_str_radix(&t[4..5], 16).unwrap();
            }
            let mut w = base.clone();
            w.map = crate::MapState {
                stored_w: 10,
                stored_h: 20,
                terrain,
                landmass,
                landmass_values: vec![0; 256],
                landmass_sizes: Vec::new(),
                fertile_land: Vec::new(),
                site_bits: vec![0; n],
                fertility: vec![0; n],
                special: vec![false; n],
                river: vec![false; n],
                road: vec![false; n],
                rail: vec![false; n],
                improvements,
                visible: vec![0; n],
                known_improvements: std::array::from_fn(|_| vec![0; n]),
                owner: owner_nib,
                resource_seed: 0,
                huts_enabled: false,
                other_seeds: Vec::new(),
            };
            let template = w.cities[0].clone();
            w.cities.clear();
            let mut dead = template.clone();
            dead.city_id = 0;
            dead.owner = 0;
            dead.flags = 0;
            w.cities.push(dead);
            for (i, c) in f[1].split('+').enumerate() {
                let v: Vec<i64> = c.split(',').map(num).collect();
                assert_eq!(v.len(), 4, "{c}");
                let mut city = template.clone();
                city.x = v[0] as u16;
                city.y = v[1] as u16;
                city.owner = v[2] as u16;
                city.map_id = 0;
                city.city_id = 901 + i as u32;
                city.flags = v[3] as u32;
                w.cities.push(city);
            }
            let u: Vec<i64> = f[2].split(',').map(num).collect();
            assert_eq!(u.len(), 10, "{}", f[2]);
            let slot = u[0] as usize;
            let mut proto = w.units[0].clone();
            proto.id = 0;
            w.units = vec![proto; 16].into();
            let rec = &mut w.units[slot];
            (rec.type_id, rec.owner, rec.id) = (u[1] as u8, u[2] as u8, 100 + slot as u32);
            (rec.x, rec.y) = (u[3] as u16, u[4] as u16);
            rec.work = u[5] as u8;
            rec.orders = u[6] as u8;
            let initial_mission = u[7] as u8;
            rec.goto = if u[8] >= 0 && u[9] >= 0 {
                Some((u[8] as u16, u[9] as u16))
            } else {
                None
            };
            let words: Vec<u32> = f[4]
                .split(',')
                .map(|v| u32::from_str_radix(v, 16).unwrap())
                .collect();
            assert_eq!(words.len(), 64);
            for (k, &word) in words.iter().enumerate() {
                w.diplomacy[k / 8][k % 8] = word;
            }
            w.human_mask = g[5] as u8;
            let inp = FerryWarCityInputs {
                mask: g[0] as u32,
                own_distance: g[1] as i32,
                own_slot: g[2] as i32,
                unit_landmass: g[3] as i32,
                city_count: g[4] as i32,
            };
            let got = w.ferry_war_city_pick(slot, &inp);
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
            let mission = i64::from(got.mission_write.unwrap_or(initial_mission));
            assert_eq!(mission, after[2], "mission\n{}", short);
            let want_goto = if after[3] >= 0 && after[4] >= 0 {
                Some((after[3] as u16, after[4] as u16))
            } else {
                None
            };
            assert_eq!(w.units[slot].goto, want_goto, "goto\n{}", short);
            let got_calls = if got.goto_calls.is_empty() {
                "-".to_string()
            } else {
                got.goto_calls
                    .iter()
                    .map(|&(x, y)| format!("{slot}:73:{x}:{y}"))
                    .collect::<Vec<_>>()
                    .join("+")
            };
            assert_eq!(got_calls, want[3], "calls\n{}", short);
            *seen.entry(got.stop.to_string()).or_default() += 1;
            calls += got.goto_calls.len();
        }
        assert_eq!(seen.get("514a0f"), Some(&2000));
        assert_eq!(calls, 762);
        eprintln!("{seen:?} calls {calls}");
    }
}
