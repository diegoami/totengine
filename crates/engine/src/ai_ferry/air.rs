//! The unit AI's air-unit routine `0x50d562` (#114), from the unpatched `civ2.bak` function executed by the
//! `tools/ai_air_*_check.py` probes (evidence README §The air-unit routine).
//!
//! `0x50d562(unit, type, &x, &y, role, &mission, own distance, landmass, -0x158)` is called by the unit AI
//! (`0x50fdc0`) for air units; it answers -2 (done), -1 (went home or nothing to do) or a direction 0..7.
//!
//! * **the flight budget** (`0x50d568`..`0x50d834`, [`WorldState::air_budget`]): the budget `-0x10` is twice the
//!   allowance (`0x568da2`) for a type without fuel (`0x5f470b` byte 0), else `(fuel - (unit byte +0xf + 1)) *
//!   allowance + moves left (0x568f99)`, divided by the move unit `0x5f5eb8`; the nearest own city (live, on the
//!   active map, owner byte equal to the unit's) by `0x566c40` from `(*x, *y)` is `-0x30` (-1 for none) at
//!   `-0x48` (9999 to start). With fuel 1 a unit without go-to orders (`0x0c`) whose allowance halved is at
//!   least its moves left, with the city exactly as far as the budget, gets mission byte `0x48` and goes home
//!   (`0x4a3a6f`, reported); with another fuel the same for `fuel / 2 <= unit byte +0xf` and a city within the
//!   budget. Both answer -1.
//!
//! * **the target search** (`0x50d834`..`0x50dbca`, [`WorldState::air_target`]): a unit whose type has flag `0x10`
//!   (type byte `+5`) and whose type argument's attack byte (`+0xc`) is below `0x63` walks the unit table for the best
//!   enemy to strike: a live unit of another civ at war with it (treaty word bit `0x2000`), whose type's domain byte
//!   (`+9`) is not 1, on the map and within the allowance (`0x568da2` over the move unit) of `(*x, *y)`. Its worth `-4`
//!   is the type's cost byte (`+0x10`); `0x5704a5` (the owner of a fortress-and-city tile, else -1) is "not 0" on every
//!   tile but an airbase of civ 0, which keeps the cost; on that one tile the worth is the stack's cost sum
//!   (`0x56b64b(u, 0)`). The original's branch for a city tile (`0x50da94`..`0x50db4a`: doubling for a stack of 1 and for a
//!   neighbour held by the civ) is **unreachable**: it needs `0x5704a5 == 0` (flag bits `0x42 == 0x42`) and a city
//!   (`0xc2 == 2`) on one tile. The worth then doubles on an ocean tile and on a fortress tile (`0x42 == 0x40`) and the
//!   type's hold byte (`+0x11`) is added. The best (the last on a tie) is `-0x54` with its worth in `-0xc` (which starts at the
//!   unit's own cost byte times 4). A type without the flag or with a high attack argument leaves at `0x50dec5`.
//!
//! * **the strike and landing** (`0x50dbca`..`0x50dec5`, [`WorldState::air_land`]): with a target (`-0x54 >= 0`) the unit takes
//!   the first of the target's eight neighbours on the map that holds neither a city nor a unit (`0x570599 < 0`): the move
//!   `0x569afe(unit, x, y, 0, 1)`, byte `+0xb` cleared, `*x`/`*y` set, answer `k ^ 4`. Otherwise a unit whose stack counts above 1 in
//!   mode 8 (`0x56b64b`, the types with flag `0x1000`) takes the first own live city on the active map whose stack counts fewer and
//!   that is within the allowance; both end with answer 8.
//! * **the role-3 target loop** (`0x50dec5`..`0x50e288`, [`WorldState::air_bomb`]): for role 3, every live unit of another civ with
//!   no treaty bit `6` towards it, seen by the civ, is a candidate; a land or sea target must be beatable (the attacker's attack *
//!   hit points * firepower, times 2 or 3 by the flag `0x2000`, at least 1.5 times the target's defence figure scaled by its terrain)
//!   and alone in its stack (mode 5 for a carrier); the score is twice the distance, halved for a human civ's unit, less 1 for fuel and
//!   less 1 for a lone unit; the best (last on a tie) is `-0x54`.
//! * **the approach** (`0x50e288`..`0x50e58b`, [`WorldState::air_approach`]): the go-to `0x505b1f(unit, 0x41, x, y)` (answer -1) when
//!   the target is within reach and 1 away, or no city is within the budget; else the nearest own city to each free neighbour of the
//!   target is looked up (the global `0x5e6f70`) and the nearest kept; `0x50e58b` when it does not fit the budget, `0x50e969` without a target.
//! * **the flight to a city near the target** (`0x50e58b`/`0x50e969`..`0x50e989`, [`WorldState::air_fly`]): the human civ's city
//!   nearest the target (doubled without treaty bit `0x2000`, skipped with bit 4), then the own city within the budget nearest to it:
//!   go-to `0x61`; else go home or mission byte `0x68` and answer 8.
//!
//! The values the engine does not host (the fuel bytes, the allowance and the moves left of the unit, the move
//! unit) are explicit inputs. **Not wired.**

use crate::site::SiteMap;
use crate::WorldState;
use std::collections::BTreeMap;
use tot_kit::Rules;

fn put(f: &mut BTreeMap<u32, u32>, off: u32, v: i64) {
    f.insert(off, v as i32 as u32);
}

/// What the flight budget reads.
#[derive(Debug, Clone)]
pub struct AirBudgetInputs {
    /// The type's fuel byte (`0x5f470b`, signed) and the unit's byte `+0xf` (signed).
    pub type_fuel: i32,
    pub unit_fuel: i32,
    /// The allowance `0x568da2(unit)` and the moves left `0x568f99(unit)`.
    pub allowance: i32,
    pub moves_left: i32,
    /// The move unit byte `0x5f5eb8` (nonzero).
    pub move_unit: i32,
    /// The pointed-to tile `(*x, *y)`.
    pub at: (i32, i32),
}

/// What the flight budget answers and does.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AirBudget {
    /// The exit: `50d834` (the next block) or `50ee2c` (the epilogue, answer -1).
    pub stop: &'static str,
    /// Every frame local written (final values).
    pub frame: BTreeMap<u32, u32>,
    /// The answer at the epilogue.
    pub answer: Option<i32>,
    /// The mission byte written (`+0xe`).
    pub mission_write: Option<i32>,
    /// The go-home call `0x4a3a6f(unit)` is made.
    pub home: bool,
}

impl WorldState {
    /// The air unit's flight budget and nearest own city (`0x50d568`..`0x50d834`); see the module documentation.
    pub fn air_budget(&self, unit: usize, inp: &AirBudgetInputs) -> AirBudget {
        let mut out = AirBudget {
            stop: "50d834",
            frame: BTreeMap::new(),
            answer: None,
            mission_write: None,
            home: false,
        };
        let Some(u) = self.units.get(unit).filter(|u| u.id != 0) else {
            return out;
        };
        let owner = i32::from(u.owner as i8);
        put(&mut out.frame, 0x58, i64::from(owner));
        let budget = if inp.type_fuel == 0 {
            2 * inp.allowance
        } else {
            (inp.type_fuel - (inp.unit_fuel + 1)) * inp.allowance + inp.moves_left
        } / inp.move_unit;
        put(&mut out.frame, 0x10, i64::from(budget));
        let mut near = 9999i32;
        put(&mut out.frame, 0x30, -1);
        put(&mut out.frame, 0x48, 9999);
        for (i, city) in self.cities.iter().enumerate() {
            if city.city_id == 0
                || !city.lies_by(self.units[unit].y)
                || i32::from(city.owner as u8 as i8) != owner
            {
                continue;
            }
            let d = self.air_distance((inp.at.0 as u16, inp.at.1 as u16), (city.x, city.y));
            put(&mut out.frame, 0x20, i64::from(d));
            if d < near {
                near = d;
                put(&mut out.frame, 0x48, i64::from(d));
                put(&mut out.frame, 0x30, i64::from(i as i32));
            }
        }
        put(&mut out.frame, 0x40, self.cities.len() as i64);
        if inp.type_fuel != 0 {
            let goes_home = if inp.type_fuel == 1 {
                u.orders != 0x0c
                    && (inp.allowance >> 1) >= inp.moves_left
                    && near + 1 > budget
                    && near <= budget
            } else {
                inp.type_fuel / 2 <= inp.unit_fuel && near <= budget
            };
            if goes_home {
                out.mission_write = Some(0x48);
                out.home = true;
                out.answer = Some(-1);
                out.stop = "50ee2c";
            }
        }
        out
    }
}

/// The type-table bytes the air routine reads: `+5` (flags), `+9` (domain), `+0xc` (attack), `+0x10` (cost) and
/// `+0x11` (hold), the last four signed.
#[derive(Debug, Clone, Copy, Default)]
pub struct AirType {
    pub flag5: u8,
    pub domain: i8,
    pub attack: i8,
    pub cost: i8,
    pub hold: i8,
}

/// What the target search reads.
#[derive(Debug, Clone)]
pub struct AirTargetInputs {
    /// The unit's civ `-0x58` and the type argument.
    pub f58: i32,
    pub type_arg: usize,
    /// The pointed-to tile `(*x, *y)`, the allowance `0x568da2(unit)` and the move unit `0x5f5eb8`.
    pub at: (i32, i32),
    pub allowance: i32,
    pub move_unit: i32,
    /// The type table, by type id.
    pub types: Vec<AirType>,
}

/// What the target search answers.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AirTarget {
    /// The exit: `50dbca` (the search is done) or `50dec5` (the gates failed).
    pub stop: &'static str,
    /// Every frame local written (final values).
    pub frame: BTreeMap<u32, u32>,
}

impl WorldState {
    /// The air unit's target search (`0x50d834`..`0x50dbca`); see the module documentation.
    pub fn air_target(&self, rules: &Rules, unit: usize, inp: &AirTargetInputs) -> AirTarget {
        let mut out = AirTarget {
            stop: "50dec5",
            frame: BTreeMap::new(),
        };
        let Some(u) = self.units.get(unit).filter(|u| u.id != 0) else {
            return out;
        };
        let ty = |t: usize| inp.types.get(t).copied().unwrap_or_default();
        let mine = ty(usize::from(u.type_id));
        if mine.flag5 & 0x10 == 0 || i32::from(ty(inp.type_arg).attack) >= 0x63 {
            return out;
        }
        out.stop = "50dbca";
        let mut best = i32::from(mine.cost) << 2;
        put(&mut out.frame, 0xc, i64::from(best));
        put(&mut out.frame, 0x54, -1);
        put(&mut out.frame, 0x34, unit as i64);
        let sites = SiteMap::from_world(self);
        let reach = inp.allowance / inp.move_unit;
        for (i, v) in self.units.iter().enumerate() {
            if v.id == 0 || !crate::several_maps::same_map(v.y, self.units[unit].y) {
                continue;
            }
            let owner = i32::from(v.owner as i8);
            if owner == inp.f58
                || self.diplomacy[inp.f58 as usize & 7][owner as usize & 7] & 0x2000 == 0
            {
                continue;
            }
            let vt = ty(usize::from(v.type_id));
            if vt.domain == 1 {
                continue;
            }
            let (vx, vy) = (i32::from(v.x), i32::from(v.y));
            put(&mut out.frame, 0x60, i64::from(vx));
            put(&mut out.frame, 0x28, i64::from(vy));
            if !sites.inside(vx, vy)
                || reach < self.air_distance((inp.at.0 as u16, inp.at.1 as u16), (v.x, v.y))
            {
                continue;
            }
            let mut worth = i32::from(vt.cost);
            put(&mut out.frame, 0x4, i64::from(worth));
            let flags = sites.record(vx, vy, 0)[1];
            // `0x5704a5`: the owner of a fortress-and-city tile (flag bits `0x42 == 0x42`), else -1. A fortress
            // without a city (`0x42 == 0x40`) is -1 too, and -1 is "not 0": so the tile counts as a fortress
            // unless it is an airbase of civ 0 (the only 0). Such a tile is no city (`0x57042e` wants `0xc2 == 2`),
            // so the original's city branch (`0x50da94`..`0x50db4a`: stack of 1, a neighbour held by the civ)
            // can never be entered; the cost sum of the stack is taken for that one tile.
            let airbase = if flags & 0x42 == 0x42 {
                sites.owner(vx, vy, 0)
            } else {
                -1
            };
            let fortress = airbase != 0;
            put(&mut out.frame, 0x38, i64::from(fortress));
            if !fortress {
                worth = self.stack_sum(rules, i as i32, 0);
                put(&mut out.frame, 0x4, i64::from(worth));
            }
            if sites.is_ocean(vx, vy, 0) {
                worth <<= 1;
            }
            if flags & 0x42 == 0x40 {
                worth <<= 1;
            }
            worth += i32::from(vt.hold);
            put(&mut out.frame, 0x4, i64::from(worth));
            if worth >= best {
                best = worth;
                put(&mut out.frame, 0xc, i64::from(best));
                put(&mut out.frame, 0x54, i as i64);
            }
        }
        out
    }
}

/// What the strike and landing block reads.
#[derive(Debug, Clone)]
pub struct AirLandInputs {
    /// The best target `-0x54` (a unit slot, -1 for none) and the unit's civ `-0x58`.
    pub f54: i32,
    pub f58: i32,
    /// The pointed-to tile `(*x, *y)`, the allowance `0x568da2(unit)` and the move unit `0x5f5eb8`.
    pub at: (i32, i32),
    pub allowance: i32,
    pub move_unit: i32,
}

/// What the strike and landing block answers and does.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AirLand {
    /// The answer at the epilogue: `k ^ 4` for a strike from neighbour `k`, else 8.
    pub answer: i32,
    /// Every frame local written (final values).
    pub frame: BTreeMap<u32, u32>,
    /// The move `0x569afe(unit, x, y, 0, 1)` and the pointed-to tile written (`*x`, `*y`); the unit's byte
    /// `+0xb` is then cleared.
    pub moved: Option<(i32, i32)>,
}

impl WorldState {
    /// The air unit's strike and landing (`0x50dbca`..`0x50dec5`); see the module documentation.
    pub fn air_land(&self, rules: &Rules, unit: usize, inp: &AirLandInputs) -> AirLand {
        let mut out = AirLand {
            answer: 8,
            frame: BTreeMap::new(),
            moved: None,
        };
        let sites = SiteMap::from_world(self);
        if inp.f54 >= 0 {
            if let Some(t) = self.units.get(inp.f54 as usize) {
                let (tx, ty) = (i32::from(t.x), i32::from(t.y));
                put(&mut out.frame, 0x60, i64::from(tx));
                put(&mut out.frame, 0x28, i64::from(ty));
                let mut k = 0usize;
                while k < 8 {
                    put(&mut out.frame, 0x1c, k as i64);
                    let (dx, dy) = super::ring::RING[k];
                    let nx = self.wrap_x(dx + tx);
                    put(&mut out.frame, 0x3c, i64::from(nx));
                    let ny = dy + ty;
                    put(&mut out.frame, 0x44, i64::from(ny));
                    k += 1;
                    if sites.inside(nx, ny) && sites.site_b(nx, ny, 0) < 0 {
                        out.moved = Some((nx, ny));
                        out.answer = (k as i32 - 1) ^ 4;
                        return out;
                    }
                }
                put(&mut out.frame, 0x1c, 8);
            }
        }
        let count = self.stack_sum(rules, unit as i32, 8);
        put(&mut out.frame, 0x4, i64::from(count));
        if count > 1 {
            let reach = inp.allowance / inp.move_unit;
            for (i, city) in self.cities.iter().enumerate() {
                put(&mut out.frame, 0x40, i as i64);
                if city.city_id == 0
                    || !city.lies_by(self.units[unit].y)
                    || i32::from(city.owner as u8 as i8) != inp.f58
                {
                    continue;
                }
                let head = self.unit_head_at(i32::from(city.x), i32::from(city.y), false);
                put(&mut out.frame, 0x38, i64::from(head));
                let held = if head < 0 {
                    0
                } else {
                    self.stack_sum(rules, head, 8)
                };
                if held >= count {
                    continue;
                }
                if self.air_distance((inp.at.0 as u16, inp.at.1 as u16), (city.x, city.y)) > reach {
                    continue;
                }
                out.moved = Some((i32::from(city.x), i32::from(city.y)));
                return out;
            }
            put(&mut out.frame, 0x40, self.cities.len() as i64);
        }
        out
    }
}

/// The type-table bytes the role-3 target loop reads: `+9` (domain), `+0xb` (fuel), `+0xc` (attack), `+0xd` (defence),
/// `+0xe` (hit points), `+0xf` (firepower) and `+0x11` (hold), all signed.
#[derive(Debug, Clone, Copy, Default)]
pub struct AirCombatType {
    pub domain: i8,
    pub fuel: i8,
    pub attack: i8,
    pub defense: i8,
    pub hp: i8,
    pub fp: i8,
    pub hold: i8,
}

/// What the role-3 target loop reads.
#[derive(Debug, Clone)]
pub struct AirBombInputs {
    /// The unit's civ `-0x58` and the role (the argument at `[ebp + 0x18]`).
    pub f58: i32,
    pub role: i32,
    /// The type argument (the attacker's type) and the pointed-to tile `(*x, *y)`.
    pub type_arg: usize,
    pub at: (i32, i32),
    /// The type table, by type id, and the terrain defence bytes (`0x5d11f1`, 24 bytes apart).
    pub types: Vec<AirCombatType>,
    pub terrain_def: Vec<i8>,
    /// Each unit's flag word (`+6`) and seen-by byte (`+0xb`), by slot.
    pub unit_bytes: Vec<(u16, u8)>,
}

/// What the role-3 target loop answers.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AirBomb {
    /// The exit: `50e288` (the loop is done) or `50e989` (the role is not 3).
    pub stop: &'static str,
    /// Every frame local written (final values).
    pub frame: BTreeMap<u32, u32>,
}

impl WorldState {
    /// The role-3 air unit's target loop (`0x50dec5`..`0x50e288`); see the module documentation.
    pub fn air_bomb(&self, rules: &Rules, unit: usize, inp: &AirBombInputs) -> AirBomb {
        let mut out = AirBomb {
            stop: "50e989",
            frame: BTreeMap::new(),
        };
        if inp.role != 3 {
            return out;
        }
        out.stop = "50e288";
        put(&mut out.frame, 0x34, unit as i64);
        put(&mut out.frame, 0xc, 9999);
        put(&mut out.frame, 0x4c, 9999);
        put(&mut out.frame, 0x54, -1);
        let ty = |t: usize| inp.types.get(t).copied().unwrap_or_default();
        let bytes = |slot: usize| inp.unit_bytes.get(slot).copied().unwrap_or((0, 0));
        let sites = SiteMap::from_world(self);
        let side = |word: u16| -> i32 {
            if word & 0x2000 == 0 {
                2
            } else {
                3
            }
        };
        let attacker = ty(inp.type_arg);
        let mine = side(bytes(unit).0);
        let mut best_score = 9999;
        for (i, v) in self.units.iter().enumerate() {
            if v.id == 0 || !crate::several_maps::same_map(v.y, self.units[unit].y) {
                continue;
            }
            let owner = i32::from(v.owner as i8);
            if owner == inp.f58
                || self.diplomacy[inp.f58 as usize & 7][owner as usize & 7] & 6 != 0
                || (1u32 << (inp.f58 & 31)) & u32::from(bytes(i).1) == 0
            {
                continue;
            }
            let vt = ty(usize::from(v.type_id));
            let (vx, vy) = (i32::from(v.x), i32::from(v.y));
            if vt.domain != 1 {
                let stack = if vt.hold != 0 { 5 } else { 2 };
                if self.stack_sum(rules, i as i32, stack) > 1 {
                    continue;
                }
                let strength = mine
                    .wrapping_mul(i32::from(attacker.attack))
                    .wrapping_mul(i32::from(attacker.hp))
                    .wrapping_mul(i32::from(attacker.fp));
                put(&mut out.frame, 0x5c, i64::from(strength));
                let mut defence = i32::from(vt.defense)
                    .wrapping_mul(i32::from(vt.hp))
                    .wrapping_mul(i32::from(vt.fp))
                    .wrapping_mul(side(bytes(i).0));
                if vt.hold != 0 && self.stack_sum(rules, i as i32, 2) == 1 {
                    defence <<= 1;
                }
                let terrain = i32::from(sites.terrain(vx, vy, 0));
                put(&mut out.frame, 0x50, i64::from(terrain));
                let bonus = inp
                    .terrain_def
                    .get(terrain as usize)
                    .map_or(0, |&b| i32::from(b));
                put(&mut out.frame, 0x38, i64::from(bonus));
                defence = bonus.wrapping_mul(defence) >> 1;
                put(&mut out.frame, 0x18, i64::from(defence));
                if strength.wrapping_mul(2) < defence.wrapping_mul(3) {
                    continue;
                }
            }
            let d = self.air_distance((inp.at.0 as u16, inp.at.1 as u16), (v.x, v.y));
            put(&mut out.frame, 0x20, i64::from(d));
            let mut score = 2 * d;
            if self.human_mask >> (owner & 7) & 1 != 0 {
                score >>= 1;
            }
            if vt.fuel != 0 {
                score -= 1;
            }
            if self.stack_sum(rules, i as i32, 2) == 1 {
                score -= 1;
            }
            put(&mut out.frame, 0x2c, i64::from(score));
            if score <= best_score {
                best_score = score;
                put(&mut out.frame, 0xc, i64::from(d));
                put(&mut out.frame, 0x4c, i64::from(score));
                put(&mut out.frame, 0x54, i as i64);
            }
        }
        out
    }
}

/// What the approach to a target reads.
#[derive(Debug, Clone)]
pub struct AirApproachInputs {
    /// The unit's civ `-0x58`, the best target `-0x54` (a unit slot, -1 for none), its distance `-0xc`, the budget
    /// `-0x10` and the nearest own city's distance `-0x48`.
    pub f58: i32,
    pub f54: i32,
    pub f0c: i32,
    pub f10: i32,
    pub f48: i32,
    /// The pointed-to tile `(*x, *y)`.
    pub at: (i32, i32),
}

/// What the approach answers and does.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AirApproach {
    /// The exit: `50ee2c` (the answer -1 after the go-to), `50e58b` (the next block) or `50e969` (no target).
    pub stop: &'static str,
    /// Every frame local written (final values).
    pub frame: BTreeMap<u32, u32>,
    /// The go-to `0x505b1f(unit, 0x41, x, y)` towards the target.
    pub goto: Option<(i32, i32)>,
    /// The global `0x5e6f70` (the city search's distance) if written.
    pub scratch: Option<i32>,
}

impl WorldState {
    /// The air unit's approach to its target (`0x50e288`..`0x50e58b`); see the module documentation.
    pub fn air_approach(&self, inp: &AirApproachInputs) -> AirApproach {
        let mut out = AirApproach {
            stop: "50e969",
            frame: BTreeMap::new(),
            goto: None,
            scratch: None,
        };
        let Some(target) = usize::try_from(inp.f54)
            .ok()
            .and_then(|t| self.units.get(t))
        else {
            return out;
        };
        let (tx, ty) = (i32::from(target.x), i32::from(target.y));
        if inp.f0c > inp.f10 && inp.f48 <= inp.f10 {
            out.stop = "50e58b";
            return out;
        }
        let attack = |mut out: AirApproach| {
            out.goto = Some((tx, ty));
            out.stop = "50ee2c";
            out
        };
        if ((inp.f10 - inp.f0c) >= inp.f48 && inp.f0c == 1) || inp.f48 > inp.f10 {
            return attack(out);
        }
        let sites = SiteMap::from_world(self);
        let mut best = 9999i32;
        put(&mut out.frame, 0x14, -1);
        put(&mut out.frame, 0x4c, 9999);
        let mut k = 0usize;
        while k < 8 {
            put(&mut out.frame, 0x1c, k as i64);
            let (dx, dy) = super::ring::RING[k];
            let x = self.wrap_x(tx + dx);
            put(&mut out.frame, 0x60, i64::from(x));
            let y = ty + dy;
            put(&mut out.frame, 0x28, i64::from(y));
            k += 1;
            if !sites.inside(x, y) || sites.city_owner(x, y, 0) >= 0 {
                continue;
            }
            let holder = sites.unit_owner(x, y, 0);
            put(&mut out.frame, 0x24, i64::from(holder));
            if holder >= 0 && inp.f58 != holder {
                continue;
            }
            if self.air_distance((inp.at.0 as u16, inp.at.1 as u16), (x as u16, y as u16))
                > inp.f0c - 1
            {
                continue;
            }
            let mut scratch = 9999i32;
            let mut nearest = -1i32;
            put(&mut out.frame, 0x8, -1);
            for (i, city) in self.cities.iter().enumerate() {
                put(&mut out.frame, 0x40, i as i64);
                if city.city_id == 0
                    || !city.lies_by(inp.at.1 as u16)
                    || i32::from(city.owner as u8 as i8) != inp.f58
                {
                    continue;
                }
                let d = self.air_distance((x as u16, y as u16), (city.x, city.y));
                put(&mut out.frame, 0x20, i64::from(d));
                if scratch > d {
                    scratch = d;
                    nearest = i as i32;
                    put(&mut out.frame, 0x8, i as i64);
                }
            }
            put(&mut out.frame, 0x40, self.cities.len() as i64);
            if nearest < 0 {
                scratch = 0;
            }
            out.scratch = Some(scratch);
            if scratch < best {
                best = scratch;
                put(&mut out.frame, 0x4c, i64::from(best));
                put(&mut out.frame, 0x14, i64::from(nearest));
            }
        }
        put(&mut out.frame, 0x1c, 8);
        if inp.f0c + best > inp.f10 {
            out.stop = "50e58b";
            return out;
        }
        attack(out)
    }
}

/// What the flight to a city near the target reads.
#[derive(Debug, Clone)]
pub struct AirFlyInputs {
    /// Whether the block was entered at `0x50e969` (no target) rather than at `0x50e58b`.
    pub no_target: bool,
    /// The unit's civ `-0x58`, the target `-0x54`, the budget `-0x10`, the own-city distance (`[ebp + 0x20]`) and the
    /// distance `-0xc` on entry.
    pub f58: i32,
    pub f54: i32,
    pub f10: i32,
    pub own_dist: i32,
    pub f0c: i32,
    /// The pointed-to tile `(*x, *y)`.
    pub at: (i32, i32),
}

/// What the flight answers and does.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AirFly {
    /// The exit: `50ee2c` (the epilogue) or `50e989` (the next block).
    pub stop: &'static str,
    /// The answer at the epilogue.
    pub answer: Option<i32>,
    /// Every frame local written (final values).
    pub frame: BTreeMap<u32, u32>,
    /// The go-to `0x505b1f(unit, 0x61, x, y)`, the go-home `0x4a3a6f(unit)` and the mission byte written (`0x68`).
    pub goto: Option<(i32, i32)>,
    pub home: bool,
    pub mission_write: Option<i32>,
}

impl WorldState {
    /// The air unit's flight to a city near its target (`0x50e58b`..`0x50e989`); see the module documentation.
    pub fn air_fly(&self, inp: &AirFlyInputs) -> AirFly {
        let mut out = AirFly {
            stop: "50e989",
            answer: None,
            frame: BTreeMap::new(),
            goto: None,
            home: false,
            mission_write: None,
        };
        let go_home = |mut out: AirFly| {
            out.home = true;
            out.answer = Some(-1);
            out.stop = "50ee2c";
            out
        };
        if inp.no_target {
            return if inp.own_dist != 0 { go_home(out) } else { out };
        }
        let Some(target) = usize::try_from(inp.f54)
            .ok()
            .and_then(|t| self.units.get(t))
        else {
            return out;
        };
        let (mut px, mut py) = (i32::from(target.x), i32::from(target.y));
        put(&mut out.frame, 0x60, i64::from(px));
        put(&mut out.frame, 0x28, i64::from(py));
        let mut near = inp.f0c;
        for (i, city) in self.cities.iter().enumerate() {
            put(&mut out.frame, 0x40, i as i64);
            let owner = i32::from(city.owner as u8 as i8);
            if city.city_id == 0
                || !city.lies_by(inp.at.1 as u16)
                || self.human_mask >> (owner & 7) & 1 == 0
                || (city.flags >> 16) & 1 == 0
            {
                continue;
            }
            let mut d = self.air_distance((px as u16, py as u16), (city.x, city.y));
            let word = self.diplomacy[inp.f58 as usize & 7][owner as usize & 7];
            if word & 0x10 == 0 {
                if word & 0x2000 == 0 {
                    d <<= 1;
                }
                if word & 4 != 0 {
                    put(&mut out.frame, 0x20, i64::from(d));
                    continue;
                }
            }
            put(&mut out.frame, 0x20, i64::from(d));
            if d < near {
                near = d;
                put(&mut out.frame, 0xc, i64::from(near));
                (px, py) = (i32::from(city.x), i32::from(city.y));
                put(&mut out.frame, 0x60, i64::from(px));
                put(&mut out.frame, 0x28, i64::from(py));
            }
        }
        let (mut best, mut best_city) = (999i32, -1i32);
        put(&mut out.frame, 0xc, 999);
        put(&mut out.frame, 0x14, -1);
        for (i, city) in self.cities.iter().enumerate() {
            put(&mut out.frame, 0x40, i as i64);
            if city.city_id == 0
                || !city.lies_by(inp.at.1 as u16)
                || i32::from(city.owner as u8 as i8) != inp.f58
                || self.air_distance((inp.at.0 as u16, inp.at.1 as u16), (city.x, city.y)) > inp.f10
            {
                continue;
            }
            let d = self.air_distance((px as u16, py as u16), (city.x, city.y));
            put(&mut out.frame, 0x20, i64::from(d));
            if d < best {
                best = d;
                best_city = i as i32;
                put(&mut out.frame, 0xc, i64::from(best));
                put(&mut out.frame, 0x14, i as i64);
            }
        }
        put(&mut out.frame, 0x40, self.cities.len() as i64);
        if best_city >= 0 {
            put(&mut out.frame, 0x40, i64::from(best_city));
            let city = &self.cities[best_city as usize];
            out.goto = Some((i32::from(city.x), i32::from(city.y)));
            out.answer = Some(-1);
            out.stop = "50ee2c";
            return out;
        }
        if inp.own_dist != 0 {
            return go_home(out);
        }
        out.mission_write = Some(0x68);
        out.answer = Some(8);
        out.stop = "50ee2c";
        out
    }
}

/// What the role-0 raid reads.
#[derive(Debug, Clone)]
pub struct AirRaidInputs {
    /// The role (argument 5), the mover type's fuel byte (`0x5f470b`), the type argument's attack byte (`+0xc`), the unit's
    /// byte `+0xf`, the landmass (argument 8), `-0x158` (argument 9) and the unit's civ `-0x58`.
    pub role: i32,
    pub type_fuel: i32,
    pub attack_arg: i32,
    pub unit_fuel: i32,
    pub landmass: i32,
    pub f158: i32,
    pub f58: i32,
    /// The pointed-to tile `(*x, *y)`, the moves left `0x568f99(unit)` and the move unit.
    pub at: (i32, i32),
    pub moves_left: i32,
    pub move_unit: i32,
    /// The words `0x607640`, `0x5f5e50`, `0x607648` and `0x5f5eaa` of the scenario special case.
    pub words: [i32; 4],
    /// The pointed-to mission dword before the call.
    pub mission_in: i32,
}

/// What the role-0 raid answers and does.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AirRaid {
    /// The answer at the epilogue: -2, -1 or -99.
    pub answer: i32,
    /// Every frame local written (final values).
    pub frame: BTreeMap<u32, u32>,
    /// The go-to `0x505b1f(unit, 0x42, x, y)`.
    pub goto: Option<(i32, i32)>,
    /// The pointed-to mission dword after the call.
    pub mission_out: i32,
}

impl WorldState {
    /// The role-0 air unit's raid and the epilogue (`0x50e989`..`0x50ee2c`); see the module documentation.
    pub fn air_raid(&self, rules: &Rules, unit: usize, inp: &AirRaidInputs) -> AirRaid {
        let mut out = AirRaid {
            answer: -99,
            frame: BTreeMap::new(),
            goto: None,
            mission_out: inp.mission_in,
        };
        let Some(u) = self.units.get(unit).filter(|u| u.id != 0) else {
            return out;
        };
        if inp.role != 0 || inp.type_fuel == 0 || inp.attack_arg >= 0x63 {
            return out;
        }
        if u.orders == 0x0c {
            if inp.unit_fuel == 0 && inp.f158 != 0 {
                out.mission_out = 1;
                out.answer = -2;
            }
            return out;
        }
        let sites = SiteMap::from_world(self);
        put(&mut out.frame, 0x54, -1);
        put(&mut out.frame, 0xc, -9999);
        let finish = |mut out: AirRaid, x: i32, y: i32| {
            out.goto = Some((x, y));
            if inp.f158 != 0 {
                out.mission_out = 1;
            }
            out.answer = if out.mission_out != 0 { -2 } else { -1 };
            out
        };
        // The scenario's special case: a unit of the civ on the tile (45, 53) while four words say so.
        if inp.words[0] & 0x80 != 0
            && inp.words[1] & 0x8000 != 0
            && inp.words[2] == 1
            && inp.words[3] == inp.f58
            && sites.unit_owner(0x2d, 0x35, 0) >= 0
        {
            return finish(out, 0x2d, 0x35);
        }
        let (mut best, mut best_city) = (-9999i32, -1i32);
        let reach = inp.moves_left / inp.move_unit;
        for (i, city) in self.cities.iter().enumerate() {
            put(&mut out.frame, 0x40, i as i64);
            let owner = i32::from(city.owner as u8 as i8);
            if city.city_id == 0
                || !city.lies_by(inp.at.1 as u16)
                || owner == inp.f58
                || self.diplomacy[inp.f58 as usize & 7][owner as usize & 7] & 6 != 0
            {
                continue;
            }
            let (cx, cy) = (i32::from(city.x), i32::from(city.y));
            if self.air_distance((inp.at.0 as u16, inp.at.1 as u16), (city.x, city.y)) > reach {
                continue;
            }
            let head = self.unit_head_at(cx, cy, false);
            put(&mut out.frame, 0x38, i64::from(head));
            if head < 0 {
                continue;
            }
            let mut score = i32::from(city.size as u8 as i8) * 10;
            put(&mut out.frame, 0x4, i64::from(score));
            score -= self.stack_sum(rules, head, 2) * 25;
            put(&mut out.frame, 0x4, i64::from(score));
            if sites.landmass(cx, cy, 0) as i32 == inp.landmass {
                score += 0x28;
                put(&mut out.frame, 0x4, i64::from(score));
            }
            for k in 0..8usize {
                put(&mut out.frame, 0x1c, k as i64);
                let (dx, dy) = super::ring::RING[k];
                let nx = self.wrap_x(cx + dx);
                put(&mut out.frame, 0x60, i64::from(nx));
                let ny = cy + dy;
                put(&mut out.frame, 0x28, i64::from(ny));
                if sites.inside(nx, ny) && sites.unit_owner(nx, ny, 0) == inp.f58 {
                    score += 0x3c;
                    put(&mut out.frame, 0x4, i64::from(score));
                }
            }
            put(&mut out.frame, 0x1c, 8);
            if score >= best {
                best = score;
                best_city = i as i32;
                put(&mut out.frame, 0xc, i64::from(best));
                put(&mut out.frame, 0x54, i as i64);
            }
        }
        put(&mut out.frame, 0x40, self.cities.len() as i64);
        if best_city < 0 {
            return out;
        }
        put(&mut out.frame, 0x40, i64::from(best_city));
        let city = &self.cities[best_city as usize];
        finish(out, i32::from(city.x), i32::from(city.y))
    }
}

/// The type-table bytes of the whole air routine: `+4` (the flag word), `+9` (domain), `+0xb` (fuel), `+0xc` (attack), `+0xd`
/// (defence), `+0xe` (hit points), `+0xf` (firepower), `+0x10` (cost) and `+0x11` (hold).
#[derive(Debug, Clone, Copy, Default)]
pub struct AirFullType {
    pub flags: u32,
    pub domain: i8,
    pub fuel: i8,
    pub attack: i8,
    pub defense: i8,
    pub hp: i8,
    pub fp: i8,
    pub cost: i8,
    pub hold: i8,
}

/// What the whole routine reads: its arguments and the values the engine does not host.
#[derive(Debug, Clone)]
pub struct AirRoutineInputs {
    /// The type argument, the role, the own-city distance, the landmass and `-0x158` (arguments 2, 5, 7, 8, 9), the pointed-to tile
    /// and mission dword.
    pub type_arg: usize,
    pub role: i32,
    pub own_dist: i32,
    pub landmass: i32,
    pub f158: i32,
    pub at: (i32, i32),
    pub mission_in: i32,
    /// The unit's byte `+0xf`, the allowance, the moves left and the move unit.
    pub unit_fuel: i32,
    pub allowance: i32,
    pub moves_left: i32,
    pub move_unit: i32,
    /// The type table, the terrain defence bytes (`0x5d11f1`), each unit's flag word and seen-by byte, and the scenario words.
    pub types: Vec<AirFullType>,
    pub terrain_def: Vec<i8>,
    pub unit_bytes: Vec<(u16, u8)>,
    pub words: [i32; 4],
}

/// What the whole routine answers and does.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AirRoutine {
    /// The answer at the epilogue.
    pub answer: i32,
    /// The tile written through `&x`/`&y` and the mission dword.
    pub at: (i32, i32),
    pub mission_ptr: i32,
    /// The unit's mission byte `+0xe` (the last write) and whether its byte `+0xb` was cleared.
    pub mission_byte: Option<i32>,
    pub cleared_b: bool,
    /// The calls in order: `home:unit`, `goto:unit:mission:x:y`, `move:unit:x:y:0:1`.
    pub calls: Vec<String>,
}

impl WorldState {
    /// `0x50d562` as a whole, from the first instruction after its prologue: the blocks in the order the function runs them.
    pub fn air_routine(&self, rules: &Rules, unit: usize, inp: &AirRoutineInputs) -> AirRoutine {
        let mut out = AirRoutine {
            answer: -99,
            at: inp.at,
            mission_ptr: inp.mission_in,
            mission_byte: None,
            cleared_b: false,
            calls: Vec::new(),
        };
        let Some(u) = self.units.get(unit).filter(|u| u.id != 0) else {
            return out;
        };
        let ty = |t: usize| inp.types.get(t).copied().unwrap_or_default();
        let mine = ty(usize::from(u.type_id));
        let id = unit as i32;
        let budget = self.air_budget(
            unit,
            &AirBudgetInputs {
                type_fuel: i32::from(mine.fuel),
                unit_fuel: inp.unit_fuel,
                allowance: inp.allowance,
                moves_left: inp.moves_left,
                move_unit: inp.move_unit,
                at: inp.at,
            },
        );
        if budget.stop == "50ee2c" {
            out.mission_byte = budget.mission_write;
            out.calls.push(format!("home:{id}"));
            out.answer = budget.answer.unwrap_or(-1);
            return out;
        }
        let slot = |frame: &BTreeMap<u32, u32>, off: u32| frame.get(&off).map_or(0, |&v| v as i32);
        let (f58, f10, f48) = (
            slot(&budget.frame, 0x58),
            slot(&budget.frame, 0x10),
            slot(&budget.frame, 0x48),
        );
        let target = self.air_target(
            rules,
            unit,
            &AirTargetInputs {
                f58,
                type_arg: inp.type_arg,
                at: inp.at,
                allowance: inp.allowance,
                move_unit: inp.move_unit,
                types: inp
                    .types
                    .iter()
                    .map(|t| AirType {
                        flag5: (t.flags >> 8) as u8,
                        domain: t.domain,
                        attack: t.attack,
                        cost: t.cost,
                        hold: t.hold,
                    })
                    .collect(),
            },
        );
        if target.stop == "50dbca" {
            let land = self.air_land(
                rules,
                unit,
                &AirLandInputs {
                    f54: slot(&target.frame, 0x54),
                    f58,
                    at: inp.at,
                    allowance: inp.allowance,
                    move_unit: inp.move_unit,
                },
            );
            if let Some((x, y)) = land.moved {
                out.calls.push(format!("move:{id}:{x}:{y}:0:1"));
                out.at = (x, y);
                out.cleared_b = true;
            }
            out.answer = land.answer;
            return out;
        }
        let combat: Vec<AirCombatType> = inp
            .types
            .iter()
            .map(|t| AirCombatType {
                domain: t.domain,
                fuel: t.fuel,
                attack: t.attack,
                defense: t.defense,
                hp: t.hp,
                fp: t.fp,
                hold: t.hold,
            })
            .collect();
        if inp.role == 3 {
            let bomb = self.air_bomb(
                rules,
                unit,
                &AirBombInputs {
                    f58,
                    role: inp.role,
                    type_arg: inp.type_arg,
                    at: inp.at,
                    types: combat,
                    terrain_def: inp.terrain_def.clone(),
                    unit_bytes: inp.unit_bytes.clone(),
                },
            );
            let (f54, f0c) = (slot(&bomb.frame, 0x54), slot(&bomb.frame, 0xc));
            let approach = self.air_approach(&AirApproachInputs {
                f58,
                f54,
                f0c,
                f10,
                f48,
                at: inp.at,
            });
            if approach.stop == "50ee2c" {
                let (x, y) = approach.goto.unwrap_or((0, 0));
                out.calls.push(format!("goto:{id}:65:{x}:{y}"));
                out.answer = -1;
                return out;
            }
            let fly = self.air_fly(&AirFlyInputs {
                no_target: approach.stop == "50e969",
                f58,
                f54,
                f10,
                own_dist: inp.own_dist,
                f0c,
                at: inp.at,
            });
            if fly.stop == "50ee2c" {
                if let Some((x, y)) = fly.goto {
                    out.calls.push(format!("goto:{id}:97:{x}:{y}"));
                } else if fly.home {
                    out.calls.push(format!("home:{id}"));
                }
                out.mission_byte = fly.mission_write;
                out.answer = fly.answer.unwrap_or(-1);
                return out;
            }
        }
        let raid = self.air_raid(
            rules,
            unit,
            &AirRaidInputs {
                role: inp.role,
                type_fuel: i32::from(mine.fuel),
                attack_arg: i32::from(ty(inp.type_arg).attack),
                unit_fuel: inp.unit_fuel,
                landmass: inp.landmass,
                f158: inp.f158,
                f58,
                at: inp.at,
                moves_left: inp.moves_left,
                move_unit: inp.move_unit,
                words: inp.words,
                mission_in: inp.mission_in,
            },
        );
        if let Some((x, y)) = raid.goto {
            out.calls.push(format!("goto:{id}:66:{x}:{y}"));
        }
        out.mission_ptr = raid.mission_out;
        out.answer = raid.answer;
        out
    }
}

#[cfg(test)]
mod tests {
    //! The replay of `docs/evidence/ai-air-budget-vectors.txt`.
    use super::*;
    use crate::ai_ferry::ring::tests::{frame_of, num, nums, ring_world};

    #[test]
    fn native_air_budget_vectors() {
        let base = crate::boot(&crate::tests_support::synthetic_save(), 1);
        let (mut homes, mut seen) = (0usize, BTreeMap::<String, usize>::new());
        for line in include_str!("../../../../docs/evidence/ai-air-budget-vectors.txt")
            .lines()
            .filter(|l| !l.starts_with('#') && !l.is_empty())
        {
            let (case, outcome) = line.split_once(" -> ").unwrap();
            let f: Vec<&str> = case.split_whitespace().collect();
            assert_eq!(f.len(), 4, "{}", &line[..60.min(line.len())]);
            let g = nums(f[0]);
            let zero = vec!["0"; 64].join(",");
            let tiles = vec!["00f20"; 200].join(",");
            let mut w = ring_world(&base, f[1], f[2], &tiles, &zero);
            let mover = nums(f[2].split('+').next().unwrap())[0] as usize;
            w.units[mover].orders = nums(f[3])[0] as u8;
            let inp = AirBudgetInputs {
                type_fuel: g[1] as i32,
                unit_fuel: i32::from(g[2] as u8 as i8),
                allowance: g[6] as i32,
                moves_left: g[7] as i32,
                move_unit: g[3] as i32,
                at: (g[4] as i32, g[5] as i32),
            };
            let got = w.air_budget(mover, &inp);
            let want: Vec<&str> = outcome.split_whitespace().collect();
            let short = &line[..line.len().min(200)];
            assert_eq!(got.stop, want[0], "stop\n{short}");
            let answer = (want[1] != "-").then(|| nums(want[1])[0] as i32);
            assert_eq!(got.answer, answer, "answer\n{short}");
            assert_eq!(got.frame, frame_of(want[2]), "frame\n{short}");
            let after = nums(want[3]);
            assert_eq!(
                got.mission_write.map_or(after[0], i64::from),
                after[0],
                "mission\n{short}"
            );
            assert_eq!(got.home, want[4] != "-", "home\n{short}");
            homes += usize::from(got.home);
            *seen.entry(got.stop.to_string()).or_default() += 1;
        }
        assert_eq!(
            (homes, seen),
            (
                338,
                BTreeMap::from([("50d834".to_string(), 1662), ("50ee2c".to_string(), 338)])
            )
        );
    }

    /// The rules of a vector's type table (`type:flag5:domain:attack:cost:hold+...`): every unit has the cost field of
    /// the vector (the stack's cost sum reads it).
    fn air_rules(types: &str) -> (Rules, Vec<AirType>) {
        let mut table = vec![AirType::default(); 50];
        for t in types.split('+') {
            let v: Vec<&str> = t.split(':').collect();
            let id: usize = v[0].parse().unwrap();
            table[id] = AirType {
                flag5: u8::from_str_radix(v[1], 16).unwrap(),
                domain: v[2].parse().unwrap(),
                attack: v[3].parse().unwrap(),
                cost: v[4].parse().unwrap(),
                hold: v[5].parse().unwrap(),
            };
        }
        let mut text = String::from("@COSMIC\n3 ; Road movement multiplier\n\n@UNITS\n");
        let mut advanced = String::from("@UNITS_ADVANCED\n");
        for (id, t) in table.iter().enumerate() {
            text += &format!(
                "Unit{id},nil,0,1,0,1a,1d,1h,1f,{},{},0,nil,000000000000000\n",
                t.cost.max(0),
                t.hold.max(0)
            );
            advanced += "11111111,0,0,0,0,0,00000000\n";
        }
        text += "\n@TERRAIN\n";
        for _ in 0..11 {
            text += "T,1,1,0,0,0,no,0,0,0,no,0,0,0,no,no\n";
        }
        text += "\n";
        text += &advanced;
        (tot_kit::parse_rules(&text), table)
    }

    #[test]
    fn native_air_target_vectors() {
        let base = crate::boot(&crate::tests_support::synthetic_save(), 1);
        let (mut found, mut seen) = (0usize, BTreeMap::<String, usize>::new());
        for line in include_str!("../../../../docs/evidence/ai-air-target-vectors.txt")
            .lines()
            .filter(|l| !l.starts_with('#') && !l.is_empty())
        {
            let (case, outcome) = line.split_once(" -> ").unwrap();
            let f: Vec<&str> = case.split_whitespace().collect();
            assert_eq!(f.len(), 6, "{}", &line[..60.min(line.len())]);
            let g = nums(f[0]);
            let w = ring_world(&base, f[1], f[2], f[3], f[4]);
            let mover = nums(f[2].split('+').next().unwrap())[0] as usize;
            let (rules, types) = air_rules(f[5]);
            let inp = AirTargetInputs {
                f58: g[2] as i32,
                type_arg: g[1] as usize,
                at: (g[5] as i32, g[6] as i32),
                allowance: g[7] as i32,
                move_unit: g[4] as i32,
                types,
            };
            let got = w.air_target(&rules, mover, &inp);
            let want: Vec<&str> = outcome.split_whitespace().collect();
            let short = &line[..line.len().min(200)];
            assert_eq!(got.stop, want[0], "stop\n{short}");
            assert_eq!(got.frame, frame_of(want[1]), "frame\n{short}");
            found += usize::from(got.frame.get(&0x54).is_some_and(|&v| v != u32::MAX));
            *seen.entry(got.stop.to_string()).or_default() += 1;
        }
        assert_eq!(
            (found, seen),
            (
                239,
                BTreeMap::from([("50dbca".to_string(), 974), ("50dec5".to_string(), 1026)])
            )
        );
    }

    /// The rules of a vector's type flag words (`type:hexword+...`): the flags field is the binary string.
    fn flags_rules(words: &str) -> Rules {
        let mut flags = [0u32; 50];
        for t in words.split('+') {
            let (id, word) = t.split_once(':').unwrap();
            flags[id.parse::<usize>().unwrap()] = u32::from_str_radix(word, 16).unwrap();
        }
        let mut text = String::from("@COSMIC\n3 ; Road movement multiplier\n\n@UNITS\n");
        let mut advanced = String::from("@UNITS_ADVANCED\n");
        for (id, word) in flags.iter().enumerate() {
            text += &format!(
                "Unit{id},nil,0,1,0,1a,1d,1h,1f,1,0,0,nil,{:015b}\n",
                word & 0x7fff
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
    fn native_air_land_vectors() {
        let base = crate::boot(&crate::tests_support::synthetic_save(), 1);
        let zero = vec!["0"; 64].join(",");
        let (mut strikes, mut landings, mut seen) = (0usize, 0usize, BTreeMap::<i32, usize>::new());
        for line in include_str!("../../../../docs/evidence/ai-air-land-vectors.txt")
            .lines()
            .filter(|l| !l.starts_with('#') && !l.is_empty())
        {
            let (case, outcome) = line.split_once(" -> ").unwrap();
            let f: Vec<&str> = case.split_whitespace().collect();
            assert_eq!(f.len(), 5, "{}", &line[..60.min(line.len())]);
            let g = nums(f[0]);
            let w = ring_world(&base, f[1], f[2], f[3], &zero);
            let mover = nums(f[2].split('+').next().unwrap())[0] as usize;
            let rules = flags_rules(f[4]);
            let inp = AirLandInputs {
                f54: g[2] as i32,
                f58: g[1] as i32,
                at: (g[4] as i32, g[5] as i32),
                allowance: g[6] as i32,
                move_unit: g[3] as i32,
            };
            let got = w.air_land(&rules, mover, &inp);
            let want: Vec<&str> = outcome.split_whitespace().collect();
            let short = &line[..line.len().min(200)];
            assert_eq!(want[0], "50ee2c", "stop\n{short}");
            assert_eq!(i64::from(got.answer), nums(want[1])[0], "answer\n{short}");
            assert_eq!(got.frame, frame_of(want[2]), "frame\n{short}");
            let after = nums(want[3]);
            let (x, y) = got.moved.unwrap_or(inp.at);
            assert_eq!(
                (i64::from(x), i64::from(y)),
                (after[0], after[1]),
                "tile\n{short}"
            );
            assert_eq!(
                got.moved.map_or(g[7], |_| 0),
                after[2],
                "byte +0xb\n{short}"
            );
            let logged = want[4] != "-";
            assert_eq!(got.moved.is_some(), logged, "move\n{short}");
            if let Some((mx, my)) = got.moved {
                assert_eq!(
                    want[4],
                    format!("move:{mover}:{mx}:{my}:0:1"),
                    "move call\n{short}"
                );
            }
            strikes += usize::from(got.moved.is_some() && got.answer != 8);
            landings += usize::from(got.moved.is_some() && got.answer == 8);
            *seen.entry(got.answer).or_default() += 1;
        }
        assert_eq!(
            (strikes, landings, seen),
            (
                855,
                273,
                BTreeMap::from([
                    (0, 22),
                    (1, 14),
                    (2, 29),
                    (3, 218),
                    (4, 463),
                    (5, 80),
                    (6, 16),
                    (7, 13),
                    (8, 1145)
                ])
            )
        );
    }

    /// The rules of a type table with a domain per type (the stack sums read the domain and the hold).
    fn domain_rules(types: &[AirCombatType]) -> Rules {
        let mut text = String::from("@COSMIC\n3 ; Road movement multiplier\n\n@UNITS\n");
        let mut advanced = String::from("@UNITS_ADVANCED\n");
        for (id, t) in types.iter().enumerate() {
            text += &format!(
                "Unit{id},nil,{},1,0,1a,1d,1h,1f,1,{},0,nil,000000000000000\n",
                t.domain.max(0),
                t.hold.max(0)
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
    fn native_air_bomb_vectors() {
        let base = crate::boot(&crate::tests_support::synthetic_save(), 1);
        let (mut found, mut seen) = (0usize, BTreeMap::<String, usize>::new());
        for line in include_str!("../../../../docs/evidence/ai-air-bomb-vectors.txt")
            .lines()
            .filter(|l| !l.starts_with('#') && !l.is_empty())
        {
            let (case, outcome) = line.split_once(" -> ").unwrap();
            let f: Vec<&str> = case.split_whitespace().collect();
            assert_eq!(f.len(), 8, "{}", &line[..60.min(line.len())]);
            let g = nums(f[0]);
            let mut w = ring_world(&base, f[1], f[2], f[3], f[4]);
            w.human_mask = g[7] as u8;
            let mover = nums(f[2].split('+').next().unwrap())[0] as usize;
            let mut types = vec![AirCombatType::default(); 50];
            for t in f[5].split('+') {
                let v: Vec<&str> = t.split(':').collect();
                let b = |i: usize| v[i].parse::<i8>().unwrap();
                types[v[0].parse::<usize>().unwrap()] = AirCombatType {
                    domain: b(1),
                    fuel: b(2),
                    attack: b(3),
                    defense: b(4),
                    hp: b(5),
                    fp: b(6),
                    hold: b(7),
                };
            }
            let mut unit_bytes = vec![(0u16, 0u8); 16];
            for u in f[7].split('+') {
                let v: Vec<&str> = u.split(':').collect();
                unit_bytes[v[0].parse::<usize>().unwrap()] = (
                    u16::from_str_radix(v[1], 16).unwrap(),
                    u8::from_str_radix(v[2], 16).unwrap(),
                );
            }
            let rules = domain_rules(&types);
            let inp = AirBombInputs {
                f58: g[2] as i32,
                role: g[4] as i32,
                type_arg: g[1] as usize,
                at: (g[5] as i32, g[6] as i32),
                terrain_def: f[6].split(',').map(|v| v.parse::<i8>().unwrap()).collect(),
                types,
                unit_bytes,
            };
            let got = w.air_bomb(&rules, mover, &inp);
            let want: Vec<&str> = outcome.split_whitespace().collect();
            let short = &line[..line.len().min(200)];
            assert_eq!(got.stop, want[0], "stop\n{short}");
            assert_eq!(got.frame, frame_of(want[1]), "frame\n{short}");
            found += usize::from(got.frame.get(&0x54).is_some_and(|&v| v != u32::MAX));
            *seen.entry(got.stop.to_string()).or_default() += 1;
        }
        assert_eq!(
            (found, seen),
            (
                715,
                BTreeMap::from([("50e288".to_string(), 1667), ("50e989".to_string(), 333)])
            )
        );
    }

    #[test]
    fn native_air_approach_vectors() {
        let base = crate::boot(&crate::tests_support::synthetic_save(), 1);
        let zero = vec!["0"; 64].join(",");
        let (mut ring, mut gotos, mut seen) = (0usize, 0usize, BTreeMap::<String, usize>::new());
        for line in include_str!("../../../../docs/evidence/ai-air-approach-vectors.txt")
            .lines()
            .filter(|l| !l.starts_with('#') && !l.is_empty())
        {
            let (case, outcome) = line.split_once(" -> ").unwrap();
            let f: Vec<&str> = case.split_whitespace().collect();
            assert_eq!(f.len(), 4, "{}", &line[..60.min(line.len())]);
            let g = nums(f[0]);
            let w = ring_world(&base, f[1], f[2], f[3], &zero);
            let mover = nums(f[2].split('+').next().unwrap())[0] as usize;
            let inp = AirApproachInputs {
                f58: g[0] as i32,
                f54: g[1] as i32,
                f0c: g[2] as i32,
                f10: g[3] as i32,
                f48: g[4] as i32,
                at: (g[5] as i32, g[6] as i32),
            };
            let got = w.air_approach(&inp);
            let want: Vec<&str> = outcome.split_whitespace().collect();
            let short = &line[..line.len().min(200)];
            assert_eq!(got.stop, want[0], "stop\n{short}");
            let answer = (want[1] != "-").then(|| nums(want[1])[0]);
            assert_eq!(
                answer,
                (got.stop == "50ee2c").then_some(-1),
                "answer\n{short}"
            );
            assert_eq!(got.frame, frame_of(want[2]), "frame\n{short}");
            let scratch = i64::from_str_radix(want[3], 16).unwrap();
            assert_eq!(
                got.scratch.map_or(0x1234, i64::from) & 0xFFFF_FFFF,
                scratch,
                "scratch\n{short}"
            );
            match got.goto {
                Some((x, y)) => {
                    assert_eq!(want[4], format!("goto:{mover}:65:{x}:{y}"), "goto\n{short}");
                    gotos += 1;
                }
                None => assert_eq!(want[4], "-", "goto\n{short}"),
            }
            ring += usize::from(got.frame.contains_key(&0x14));
            *seen.entry(got.stop.to_string()).or_default() += 1;
        }
        assert_eq!(
            (ring, gotos, seen),
            (
                418,
                1138,
                BTreeMap::from([
                    ("50e58b".to_string(), 526),
                    ("50e969".to_string(), 336),
                    ("50ee2c".to_string(), 1138)
                ])
            )
        );
    }

    #[test]
    fn native_air_fly_vectors() {
        let base = crate::boot(&crate::tests_support::synthetic_save(), 1);
        let (mut gotos, mut homes, mut seen) = (0usize, 0usize, BTreeMap::<String, usize>::new());
        for line in include_str!("../../../../docs/evidence/ai-air-fly-vectors.txt")
            .lines()
            .filter(|l| !l.starts_with('#') && !l.is_empty())
        {
            let (case, outcome) = line.split_once(" -> ").unwrap();
            let f: Vec<&str> = case.split_whitespace().collect();
            assert_eq!(f.len(), 5, "{}", &line[..60.min(line.len())]);
            let head: Vec<&str> = f[0].split(',').collect();
            let g: Vec<i64> = head[1..].iter().map(|v| num(v)).collect();
            let mut w = ring_world(&base, f[1], f[2], f[3], f[4]);
            w.human_mask = g[6] as u8;
            let mover = nums(f[2].split('+').next().unwrap())[0] as usize;
            let inp = AirFlyInputs {
                no_target: head[0] == "969",
                f58: g[0] as i32,
                f54: g[1] as i32,
                f10: g[2] as i32,
                own_dist: g[3] as i32,
                f0c: g[7] as i32,
                at: (g[4] as i32, g[5] as i32),
            };
            let got = w.air_fly(&inp);
            let want: Vec<&str> = outcome.split_whitespace().collect();
            let short = &line[..line.len().min(200)];
            assert_eq!(got.stop, want[0], "stop\n{short}");
            let answer = (want[1] != "-").then(|| nums(want[1])[0] as i32);
            assert_eq!(got.answer, answer, "answer\n{short}");
            assert_eq!(got.frame, frame_of(want[2]), "frame\n{short}");
            assert_eq!(
                got.mission_write.map_or(0, i64::from),
                nums(want[3])[0],
                "mission\n{short}"
            );
            let calls = want[4];
            if let Some((x, y)) = got.goto {
                assert_eq!(calls, format!("goto:{mover}:97:{x}:{y}"), "goto\n{short}");
                gotos += 1;
            } else if got.home {
                assert_eq!(calls, format!("home:{mover}"), "home\n{short}");
                homes += 1;
            } else {
                assert_eq!(calls, "-", "calls\n{short}");
            }
            *seen.entry(got.stop.to_string()).or_default() += 1;
        }
        assert_eq!(
            (gotos, homes, seen),
            (
                824,
                612,
                BTreeMap::from([("50e989".to_string(), 239), ("50ee2c".to_string(), 1761)])
            )
        );
    }

    #[test]
    fn native_air_raid_vectors() {
        let base = crate::boot(&crate::tests_support::synthetic_save(), 1);
        let (mut gotos, mut seen) = (0usize, BTreeMap::<i32, usize>::new());
        for line in include_str!("../../../../docs/evidence/ai-air-raid-vectors.txt")
            .lines()
            .filter(|l| !l.starts_with('#') && !l.is_empty())
        {
            let (case, outcome) = line.split_once(" -> ").unwrap();
            let f: Vec<&str> = case.split_whitespace().collect();
            assert_eq!(f.len(), 6, "{}", &line[..60.min(line.len())]);
            let g = nums(f[0]);
            let mut w = ring_world(&base, f[1], f[2], f[3], f[4]);
            w.human_mask = g[11] as u8;
            let mover = nums(f[2].split('+').next().unwrap())[0] as usize;
            let mut fuel = [0i32; 50];
            let mut attack = [0i32; 50];
            for t in f[5].split('+') {
                let v: Vec<&str> = t.split(':').collect();
                fuel[v[0].parse::<usize>().unwrap()] = v[1].parse().unwrap();
                attack[v[0].parse::<usize>().unwrap()] = v[2].parse().unwrap();
            }
            let rules = domain_rules(&vec![AirCombatType::default(); 50]);
            let inp = AirRaidInputs {
                role: g[3] as i32,
                type_fuel: fuel[g[0] as usize],
                attack_arg: attack[g[1] as usize],
                unit_fuel: i32::from(g[4] as u8 as i8),
                landmass: g[9] as i32,
                f158: g[10] as i32,
                f58: g[2] as i32,
                at: (g[6] as i32, g[7] as i32),
                moves_left: g[8] as i32,
                move_unit: g[5] as i32,
                words: [g[12] as i32, g[13] as i32, g[14] as i32, g[15] as i32],
                mission_in: 0,
            };
            let got = w.air_raid(&rules, mover, &inp);
            let want: Vec<&str> = outcome.split_whitespace().collect();
            let short = &line[..line.len().min(200)];
            assert_eq!(want[0], "50ee2c", "stop\n{short}");
            assert_eq!(i64::from(got.answer), nums(want[1])[0], "answer\n{short}");
            assert_eq!(got.frame, frame_of(want[2]), "frame\n{short}");
            assert_eq!(
                i64::from(got.mission_out),
                nums(want[3])[0],
                "mission\n{short}"
            );
            match got.goto {
                Some((x, y)) => {
                    assert_eq!(want[4], format!("goto:{mover}:66:{x}:{y}"), "goto\n{short}");
                    gotos += 1;
                }
                None => assert_eq!(want[4], "-", "goto\n{short}"),
            }
            *seen.entry(got.answer).or_default() += 1;
        }
        assert_eq!(
            (gotos, seen),
            (752, BTreeMap::from([(-99, 1235), (-2, 397), (-1, 368)]))
        );
    }

    /// The rules of the whole routine's type table: domain, cost, hold and the flag word (15 bits).
    fn full_rules(types: &[AirFullType]) -> Rules {
        let mut text = String::from("@COSMIC\n3 ; Road movement multiplier\n\n@UNITS\n");
        let mut advanced = String::from("@UNITS_ADVANCED\n");
        for (id, t) in types.iter().enumerate() {
            text += &format!(
                "Unit{id},nil,{},1,0,1a,1d,1h,1f,{},{},0,nil,{:015b}\n",
                t.domain.max(0),
                t.cost.max(0),
                t.hold.max(0),
                t.flags & 0x7fff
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
    fn native_air_routine_vectors() {
        let base = crate::boot(&crate::tests_support::synthetic_save(), 1);
        let mut seen = BTreeMap::<i32, usize>::new();
        let mut paths = BTreeMap::<String, usize>::new();
        for line in include_str!("../../../../docs/evidence/ai-air-vectors.txt")
            .lines()
            .filter(|l| !l.starts_with('#') && !l.is_empty())
        {
            let (case, outcome) = line.split_once(" -> ").unwrap();
            let f: Vec<&str> = case.split_whitespace().collect();
            assert_eq!(f.len(), 8, "{}", &line[..60.min(line.len())]);
            let g = nums(f[0]);
            let mut w = ring_world(&base, f[1], f[2], f[3], f[4]);
            w.human_mask = g[11] as u8;
            let mover = nums(f[2].split('+').next().unwrap())[0] as usize;
            let mut types = vec![AirFullType::default(); 50];
            for t in f[5].split('+') {
                let v: Vec<&str> = t.split(':').collect();
                let b = |i: usize| v[i].parse::<i8>().unwrap();
                types[v[0].parse::<usize>().unwrap()] = AirFullType {
                    flags: u32::from_str_radix(v[1], 16).unwrap(),
                    domain: b(2),
                    fuel: b(3),
                    attack: b(4),
                    defense: b(5),
                    hp: b(6),
                    fp: b(7),
                    cost: b(8),
                    hold: b(9),
                };
            }
            let mut unit_bytes = vec![(0u16, 0u8); 16];
            for u in f[7].split('+') {
                let v: Vec<&str> = u.split(':').collect();
                unit_bytes[v[0].parse::<usize>().unwrap()] = (
                    u16::from_str_radix(v[1], 16).unwrap(),
                    u8::from_str_radix(v[2], 16).unwrap(),
                );
            }
            let rules = full_rules(&types);
            w.units[mover].orders = g[18] as u8;
            let initial_b = unit_bytes[mover].1;
            let inp = AirRoutineInputs {
                type_arg: g[1] as usize,
                role: g[3] as i32,
                own_dist: g[8] as i32,
                landmass: g[9] as i32,
                f158: g[10] as i32,
                at: (g[6] as i32, g[7] as i32),
                mission_in: g[20] as i32,
                unit_fuel: i32::from(g[4] as u8 as i8),
                allowance: g[12] as i32,
                moves_left: g[13] as i32,
                move_unit: g[5] as i32,
                types,
                terrain_def: f[6].split(',').map(|v| v.parse::<i8>().unwrap()).collect(),
                unit_bytes,
                words: [g[14] as i32, g[15] as i32, g[16] as i32, g[17] as i32],
            };
            let got = w.air_routine(&rules, mover, &inp);
            let want: Vec<&str> = outcome.split_whitespace().collect();
            let short = &line[..line.len().min(200)];
            assert_eq!(want[0], "50ee2c", "stop\n{short}");
            assert_eq!(i64::from(got.answer), nums(want[1])[0], "answer\n{short}");
            let after = nums(want[2]);
            assert_eq!(
                (
                    i64::from(got.at.0),
                    i64::from(got.at.1),
                    i64::from(got.mission_ptr),
                    got.mission_byte.map_or(g[19], i64::from),
                    if got.cleared_b {
                        0
                    } else {
                        i64::from(initial_b)
                    }
                ),
                (after[0], after[1], after[2], after[3], after[4]),
                "after\n{short}"
            );
            let calls = got.calls.join("+");
            assert_eq!(
                if calls.is_empty() { "-" } else { &calls },
                want[3],
                "calls\n{short}"
            );
            *seen.entry(got.answer).or_default() += 1;
            let path = got
                .calls
                .first()
                .map_or("-", |c| c.split(':').next().unwrap());
            *paths.entry(format!("{path}:{}", got.answer)).or_default() += 1;
        }
        assert_eq!(
            seen,
            BTreeMap::from([(-99, 635), (-2, 169), (-1, 487), (4, 38), (5, 1), (8, 670)])
        );
        assert_eq!(
            paths,
            BTreeMap::from([
                ("-:-2".to_string(), 7),
                ("-:-99".to_string(), 635),
                ("-:8".to_string(), 663),
                ("goto:-1".to_string(), 225),
                ("goto:-2".to_string(), 162),
                ("home:-1".to_string(), 262),
                ("move:4".to_string(), 38),
                ("move:5".to_string(), 1),
                ("move:8".to_string(), 7),
            ])
        );
    }
}
