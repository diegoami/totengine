//! The original unit AI's prologue, part A (#560, #561): `0x50ee31` from its
//! first instruction to `0x50f377`, from the unpatched `civ2.bak` routine
//! executed headlessly by `tools/unit_ai_prologue_check.py`
//! (`docs/evidence/unit-ai-prologue*`, evidence README §Unit AI prologue, part A).
//!
//! The unit AI is the routine the human's unit loop `0x473127` (for an
//! automated unit, [`crate::Unit::automated`]) and the computer's `0x51b414`
//! reach through the dispatcher `0x51b2bf`. It reads and writes a frame of about
//! forty locals; this part builds the first dozen and a half that every later
//! block reads (the second pillage block's `city`, `distance`, `landmass` and
//! `unit_type` of [`crate::pillage::AiPillageFrame`] among them). The result is
//! the **frame writes** (offset below `ebp` and value, as the probe lists them),
//! where it stopped, and the changes it made to the unit's word `+6`, the treaty
//! words and the attitudes.
//!
//! What it does, in order:
//!
//! 1. A barbarian (owner 0) unit goes to the neighbour-scoring AI `0x509a51`
//!    (stop `0x509a51`); a unit with orders 4..=9 or `0xb` ends (stop `0x51b2b5`).
//! 2. The unit's position, map and type; a unit off the map is removed
//!    (`0x5692f7`, stop `0x51b2b0`).
//! 3. The zone-of-control scan `0x56b307`: on a tile that is not a city, the
//!    first of the eight neighbours (the `0x5d1600` order) holding units of
//!    another civ that is not allied (treaty bit 8) on the same kind of terrain
//!    sets the global `0x6673f4` to that civ; else it is -1.
//! 4. The nearest city of any civ and of the unit's own (`0x42fffc`, the global
//!    `0x5e6f70` its distance, 9999 for none) and their landmasses (`0x5701fc`).
//! 5. The tile's terrain, landmass and "fortress without a city" mark; for a
//!    computer civ whose own city is more than 8 away or on another landmass the
//!    unit's flag `0x200` is cleared; the effective role `0x505756` (a Settlers-role
//!    unit with that flag is `0x15`), the type's flag dword and domain, and the
//!    civ's counter `0x5f7270[civ][landmass]`.
//! 6. An enemy beside a unit that stands next to its own nearest city under a
//!    peace word (treaty bit 4): the enemy's attitude is raised by 1 (`0x447160`)
//!    and, for a human enemy at difficulty above 2 with attitude above 60 and a
//!    higher rank than the unit's civ, one draw `0x554aa0(0, 3)` of 0 sets treaty
//!    bit `0x20`.
//!
//! Engine policy: the unit's flag word, the rank bytes `0x607772`, the counters
//! `0x5f7270` are inputs ([`PrologueEnv`]), the draw is asked of the caller, because the engine models
//! none of them.

use crate::ai_ferry::Draw;
use crate::movement::NEIGHBOURS;
use crate::WorldState;
use std::collections::BTreeMap;
use tot_kit::Rules;

/// Where part A ends.
pub const PART_STOP: u32 = 0x50F377;
/// The barbarian AI, an exit of the prologue.
pub const BARBARIAN: u32 = 0x509A51;
/// The nearest-city search starts here (`0x5e6f70`): "none".
const NO_CITY_DISTANCE: i32 = 9999;
/// The flag of the unit's word `+6` the prologue clears.
pub const FAR_FLAG: u16 = 0x200;

/// What the engine lacks of the original's state.
#[derive(Debug, Clone)]
pub struct PrologueEnv {
    /// The unit's flag word `+6`.
    pub flags: u16,
    /// The rank bytes `0x607772`.
    pub rank: [u8; 8],
    /// The counters `0x5f7270[civ][landmass]`.
    pub counters: Vec<Vec<u8>>,
    /// The globals `0x6673f4` and `0x5e6f70` before the call (they stay when the prologue
    /// ends early).
    pub enemy: i32,
    pub nearest_distance: i32,
}

/// What part A did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Prologue {
    /// The address it stopped at.
    pub stop: u32,
    /// The locals it wrote: offset below `ebp` and value.
    pub frame: BTreeMap<u32, u32>,
    /// The unit's flag word afterwards.
    pub flags: u16,
    /// The calls it made that the probe replaces, as logged.
    pub calls: Vec<String>,
    /// The global `0x6673f4` afterwards.
    pub enemy: i32,
    /// The global `0x5e6f70` afterwards.
    pub nearest_distance: i32,
}

impl WorldState {
    /// `0x42fffc(x, y, owner, -1, -1)`: the live city of the active map nearest to the tile,
    /// of `owner` only when it is given, with its distance; the later slot wins a tie.
    pub(crate) fn unit_ai_nearest_city(
        &self,
        at: (i32, i32),
        owner: Option<u8>,
    ) -> (Option<usize>, i32) {
        let (mut best, mut found) = (NO_CITY_DISTANCE, None);
        for (slot, c) in self.cities.iter().enumerate() {
            let here = crate::several_maps::same_map(c.y, at.1.max(0) as u16);
            if c.city_id == 0 || c.map_id != 0 || !here {
                continue;
            }
            if owner.is_some_and(|o| (c.owner & 0xFF) as u8 != o) {
                continue;
            }
            let d = self.step_distance(at, (i32::from(c.x), i32::from(c.y)));
            if best >= d {
                (best, found) = (d, Some(slot));
            }
        }
        (found, best)
    }

    /// `0x5701fc(x, y, map)`: the landmass of a tile, -1 for ocean.
    fn landmass_or_none(&self, x: i32, y: i32) -> i32 {
        match self.index(x, y) {
            Some(i) if self.map.terrain[i] != crate::pathfinder::OCEAN => {
                i32::from(self.map.landmass[i])
            }
            _ => -1,
        }
    }

    /// `0x56b1d3(x, y, civ)`: the civ of the first neighbour with another civ's units on
    /// the same kind of terrain that is not allied to `civ`.
    pub(crate) fn adjacent_enemy(&self, at: (i32, i32), civ: usize) -> i32 {
        let ocean = self.is_ocean_tile(at.0, at.1);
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
            if usize::from(owner) != civ
                && self.is_ocean_tile(nx, ny) == ocean
                && self.diplomacy[civ & 7][usize::from(owner) & 7] & 8 == 0
            {
                return i32::from(owner);
            }
        }
        -1
    }

    /// The unit AI's prologue, part A, for `unit`: see the module documentation. The world
    /// changes as the original's memory does (attitudes, treaty words).
    pub fn unit_ai_prologue(
        &mut self,
        rules: &Rules,
        unit: usize,
        env: &PrologueEnv,
        rand: &mut Draw,
    ) -> Prologue {
        let mut f: BTreeMap<u32, u32> = BTreeMap::new();
        fn put(f: &mut BTreeMap<u32, u32>, off: u32, v: i64) {
            f.insert(off, v as i32 as u32);
        }
        for (off, v) in [
            (0xE8, 1),
            (0x100, -1),
            (0x54, -1),
            (0xF4, 0),
            (0x154, 0),
            (0x150, 0),
            (0x90, 0),
            (0x8C, 0),
            (0x12C, 0),
            (0xA0, 0),
            (0x128, 0),
            (0x1C, 0),
            (0x44, 0),
            (0xB0, 0),
        ] {
            put(&mut f, off, v);
        }
        let mut out = Prologue {
            stop: PART_STOP,
            frame: BTreeMap::new(),
            flags: env.flags,
            calls: Vec::new(),
            enemy: env.enemy,
            nearest_distance: env.nearest_distance,
        };
        let u = self.units[unit].clone();
        let civ = usize::from(u.owner & 0x0F);
        put(&mut f, 0x168, unit as i64);
        put(&mut f, 0x180, civ as i64);
        let finish = |mut out: Prologue, stop: u32, f: BTreeMap<u32, u32>| {
            out.stop = stop;
            out.frame = f;
            out
        };
        if civ == 0 {
            return finish(out, BARBARIAN, f);
        }
        let orders = u.orders as i8;
        if (4..=9).contains(&orders) || orders == 0xB {
            return finish(out, 0x51B2B5, f);
        }
        let (x, y) = (i32::from(u.x), i32::from(u.y));
        put(&mut f, 0xD0, x.into());
        put(&mut f, 0xE4, y.into());
        put(&mut f, 0x10C, 0);
        put(&mut f, 0x104, i64::from(u.type_id));
        put(&mut f, 0xC4, 8);
        if !self.on_map(x, y) {
            out.calls.push(format!("remove:{unit}"));
            return finish(out, 0x51B2B0, f);
        }
        // 0x56b307: the zone-of-control test, which leaves the enemy civ in 0x6673f4.
        let mut zoc = 0;
        out.enemy = -1;
        let at_city = self
            .index(x, y)
            .is_some_and(|i| self.city_owner_at(i).is_some());
        if !at_city {
            out.enemy = self.adjacent_enemy((x, y), civ);
            zoc = i64::from(out.enemy >= 0);
        }
        put(&mut f, 0x158, zoc);
        let (near, near_distance) = self.unit_ai_nearest_city((x, y), None);
        out.nearest_distance = near_distance;
        put(&mut f, 0x84, near.map_or(-1, |s| s as i64));
        put(&mut f, 0x178, near_distance.into());
        if let Some(s) = near {
            let c = &self.cities[s];
            put(
                &mut f,
                0x100,
                self.landmass_or_none(i32::from(c.x), i32::from(c.y)).into(),
            );
        }
        let (own, own_distance) = self.unit_ai_nearest_city((x, y), Some(civ as u8));
        out.nearest_distance = own_distance;
        put(&mut f, 0x3C, own.map_or(-1, |s| s as i64));
        put(&mut f, 0x38, own_distance.into());
        if let Some(s) = own {
            let c = &self.cities[s];
            put(
                &mut f,
                0x54,
                self.landmass_or_none(i32::from(c.x), i32::from(c.y)).into(),
            );
        }
        let i = self.index(x, y);
        let terrain = i.map_or(0, |i| self.map.terrain[i] & 0x0F);
        let landmass = i.map_or(0, |i| self.map.landmass[i]);
        let impr = i.map_or(0, |i| self.map.improvements[i]);
        put(&mut f, 0x7C, terrain.into());
        put(&mut f, 0xFC, landmass.into());
        put(&mut f, 0xB8, i64::from(impr & 0x42 == 0x40));
        let own_landmass = f[&0x54] as i32;
        let humans = self.human_mask;
        let human = |c: usize| humans & (1 << (c & 7)) != 0;
        if own_distance > 8 || i32::from(landmass) != own_landmass {
            // `0x60765b` bit of the civ: a human's unit keeps the flag.
            if !human(civ) {
                out.flags &= !FAR_FLAG;
            }
        }
        let t = usize::from(u.type_id);
        let base_role = i64::from(rules.unit_role(t).unwrap_or(0) as i8);
        // 0x505756: a Settlers-role unit with word bit 0x200 is role 0x15.
        let role = if base_role == 5 && out.flags & FAR_FLAG != 0 {
            0x15
        } else {
            base_role
        };
        put(&mut f, 0xE0, role);
        put(&mut f, 0x9C, rules.unit_flags(t).unwrap_or(0).into());
        put(
            &mut f,
            0x144,
            i64::from(rules.unit_domain(t).unwrap_or(0) as i8),
        );
        let counter = env
            .counters
            .get(civ)
            .and_then(|r| r.get(usize::from(landmass)))
            .copied()
            .unwrap_or(0);
        put(&mut f, 0xF4, counter.into());
        // The enemy beside a unit next to its own nearest city, under a peace word.
        if zoc != 0
            && out.enemy != 0
            && near == own
            && self.diplomacy[civ][out.enemy as usize & 7] & 4 != 0
        {
            let enemy = out.enemy as usize;
            self.attitude_change(civ, enemy, 1);
            if human(enemy)
                && self.difficulty > 2
                && self.ai_state.attitudes[civ][enemy] > 0x3C
                && env.rank[civ] < env.rank[enemy]
            {
                out.calls.push("rand:0:3".to_string());
                if rand(0, 3) == 0 {
                    self.diplomacy[civ][enemy] |= 0x20;
                }
            }
        }
        out.frame = f;
        out.stop = PART_STOP;
        out
    }
}

/// What part B reads that the engine lacks or that part A left in the frame.
#[derive(Debug, Clone)]
pub struct PartBInputs {
    /// The locals `-0x178` (the nearest city's distance), `-0x84` (its slot), `-0x3c` (the own
    /// nearest city), `-0x128` (busy) and the domain `-0x144`.
    pub distance: i32,
    pub city: i32,
    pub own: i32,
    pub busy: i32,
    pub domain: i32,
    /// The reputation bytes `0x5f68c6` of the civs.
    pub reputation: [u8; 8],
    /// The pair counters `0x5f68f0[civ][other]` (signed bytes).
    pub pair_counters: [[i8; 8]; 8],
    /// What `0x568f99(unit)` answers: the moves left.
    pub moves: i32,
}

/// What part B did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PartB {
    /// Where it stopped: `51b2ab`, `51b2a6`, `51b2a1`, `50f716` or `goto`.
    pub stop: &'static str,
    /// Every local it wrote.
    pub frame: BTreeMap<u32, u32>,
    /// The unit's orders afterwards.
    pub orders: u8,
    /// The global `0x6673f4` afterwards.
    pub enemy: i32,
    /// `goto:unit:100:x:y` when it called `0x505b1f`.
    pub calls: Vec<String>,
}

impl WorldState {
    /// The unit AI's prologue, part B, `0x50ee31` from `0x50f377` to `0x50f716`: see the module
    /// documentation. `enemy` is the global `0x6673f4` before the call.
    pub fn unit_ai_part_b(
        &mut self,
        rules: &Rules,
        unit: usize,
        enemy: i32,
        inp: &PartBInputs,
    ) -> PartB {
        fn put(f: &mut BTreeMap<u32, u32>, off: u32, v: i64) {
            f.insert(off, v as i32 as u32);
        }
        let mut f = BTreeMap::new();
        let mut out = PartB {
            stop: "50f716",
            frame: BTreeMap::new(),
            orders: self.units[unit].orders,
            enemy,
            calls: Vec::new(),
        };
        let u = self.units[unit].clone();
        let civ = usize::from(u.owner & 0x0F) & 7;
        let t = usize::from(u.type_id);
        let sites = crate::site::SiteMap::of(&self.map, &self.cities, self.game_flags);
        let city = (inp.city >= 0)
            .then(|| self.cities.get(inp.city as usize).cloned())
            .flatten();
        // Next to a foreign city whose tile holds no units, under no treaty.
        if inp.distance == 1
            && inp.own != inp.city
            && inp.domain == 0
            && i64::from(rules.unit_role(t).unwrap_or(0) as i8) <= 5
        {
            if let Some(c) = &city {
                put(&mut f, 0x134, inp.city.into());
                let city_owner = usize::from(c.owner as u8 as i8 as u8 & 0x0F) & 7;
                if sites.unit_owner(i32::from(c.x), i32::from(c.y), 0) < 0
                    && self.diplomacy[civ][city_owner] & 0xE == 0
                {
                    self.units[unit].orders = 0xFF;
                    out.orders = 0xFF;
                    put(&mut f, 0x158, 1);
                    out.enemy = (c.owner as u8 as i8).into();
                    put(&mut f, 0x128, 1);
                }
            }
        }
        let busy = f.get(&0x128).map_or(inp.busy, |v| *v as i32);
        // The health class.
        let damage = i32::from(u.damage);
        let hits = i32::from((rules.unit_hits(t).unwrap_or(0) * 10) as u8 as i8);
        let mut health = 0;
        if damage != 0 {
            health = 1;
        }
        if (hits >> 2) < damage {
            health = 2;
        }
        if (hits >> 1) < damage {
            health = 3;
        }
        put(&mut f, 0xD4, health);
        // A transporter-like type with no moves left ends.
        if rules.unit_hold(t).unwrap_or(0) as u8 != 0 && inp.moves == 0 {
            put(&mut f, 0x1C, 1);
            out.stop = "51b2ab";
            out.frame = f;
            return out;
        }
        if health != 0 {
            put(&mut f, 0xEC, 0);
            let r = sites.quality_bits(i32::from(u.x), i32::from(u.y), 0);
            put(&mut f, 0x74, r.into());
            let word = self.diplomacy[civ][r as usize & 7];
            if r > 0 && word & 4 != 0 && word & 8 == 0 {
                let rep = i32::from(inp.reputation[r as usize & 7]);
                if rep - i32::from(inp.pair_counters[civ][r as usize & 7]) < 6 {
                    put(&mut f, 0xEC, 1);
                }
            }
            if inp.distance == 0 {
                put(&mut f, 0x8C, 1);
                put(&mut f, 0x44, 1);
                out.stop = "51b2a6";
            } else if inp.distance == 1 {
                put(&mut f, 0x134, inp.city.into());
                if inp.own != inp.city {
                    if busy != 0 {
                        put(&mut f, 0xD4, 0);
                    }
                } else if let Some(c) = &city {
                    out.stop = "goto";
                    out.calls.push(format!("goto:{unit}:100:{}:{}", c.x, c.y));
                }
            }
        }
        out.frame = f;
        out
    }
}

/// What part C reads: the locals of the frame and the unit's record bytes the engine lacks.
#[derive(Debug, Clone)]
pub struct PartCInputs {
    /// The health class `-0xd4`, the reputation flag `-0xec`, the domain `-0x144`.
    pub health: i32,
    pub reputation_flag: i32,
    pub domain: i32,
    /// The distance to the own nearest city `-0x38` and to the nearest city of any civ `-0x178`.
    pub own_distance: i32,
    pub distance: i32,
    /// The unit's bytes `+0xa` and `+0xb` and its word `+6`.
    pub spent: u8,
    pub byte_b: u8,
    pub flags: u16,
}

/// What part C did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PartC {
    /// `51b29c` (the unit rests) or `50f88e` (the next block).
    pub stop: &'static str,
    /// Every local it wrote.
    pub frame: BTreeMap<u32, u32>,
    /// The unit's word `+6` and byte `+0xe` afterwards.
    pub flags: u16,
    pub byte_e: u8,
}

/// The unit's "resting" bit of the word `+6`.
pub const RESTING: u16 = 0x8;

impl WorldState {
    /// The unit AI's prologue, part C, `0x50ee31` from `0x50f716` to `0x50f88e`: a damaged
    /// air unit with nothing beside it that is far from its cities rests (the word bit `0x8`,
    /// byte `+0xe` = 100, `-0xc4` = 8, exit `0x51b29c`); otherwise the bit is cleared.
    pub fn unit_ai_part_c(&self, rules: &Rules, unit: usize, inp: &PartCInputs) -> PartC {
        let u = &self.units[unit];
        let civ = usize::from(u.owner & 0x0F) & 7;
        let t = usize::from(u.type_id);
        let mut out = PartC {
            stop: "50f88e",
            frame: BTreeMap::new(),
            flags: inp.flags,
            byte_e: 0,
        };
        let range = rules.unit_range(t).unwrap_or(0) as u8 as i8;
        let may_rest = inp.health != 0
            && inp.spent == 0
            && inp.reputation_flag == 0
            && inp.domain == 1
            && range == 0
            && !self
                .neighbour_foreign((i32::from(u.x), i32::from(u.y)), civ)
                .0
            && inp.own_distance > 12
            && inp.byte_b == 0;
        let rests = may_rest
            && (inp.health == 2
                || inp.flags & RESTING != 0
                || (inp.health == 3
                    && inp.own_distance != 0
                    && inp.own_distance >= 0x18
                    && inp.distance > 8));
        if rests {
            out.flags |= RESTING;
            out.byte_e = 100;
            out.frame.insert(0xC4, 8);
            out.stop = "51b29c";
        } else {
            out.flags &= !RESTING;
        }
        out
    }
}

/// What part D reads: the locals of the frame and the unit's record bytes the engine lacks.
#[derive(Debug, Clone)]
pub struct PartDInputs {
    /// The health class `-0xd4`, the reputation flag `-0xec`, the domain `-0x144`.
    pub health: i32,
    pub reputation_flag: i32,
    pub domain: i32,
    /// The distance to the own nearest city `-0x38`, the zone-of-control mark `-0x158`, the
    /// civ's landmass counter `-0xf4`.
    pub own_distance: i32,
    pub zoc: i32,
    pub counter: i32,
    /// The unit's bytes `+0xa`, `+0xb` and `+0xc` (damage).
    pub spent: u8,
    pub byte_b: u8,
    pub damage: u8,
}

/// What part D did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PartD {
    /// `51b297` (the unit goes to heal) or `50fa48` (the next block).
    pub stop: &'static str,
    /// Every local it wrote.
    pub frame: BTreeMap<u32, u32>,
    /// The unit's byte `+0xe` afterwards.
    pub byte_e: u8,
}

impl WorldState {
    /// The unit AI's prologue, part D, `0x50ee31` from `0x50f88e` to `0x50fa48`: whether a damaged
    /// unit goes to heal (`+0xe` = 100, `-0xc4` = 8, exit `0x51b297`), by the tests of its domain.
    pub fn unit_ai_part_d(&self, rules: &Rules, unit: usize, inp: &PartDInputs) -> PartD {
        let u = &self.units[unit];
        let civ = usize::from(u.owner & 0x0F) & 7;
        let t = usize::from(u.type_id);
        let mut out = PartD {
            stop: "50fa48",
            frame: BTreeMap::new(),
            byte_e: 0,
        };
        if inp.health == 0 || inp.spent != 0 || inp.reputation_flag != 0 {
            return out;
        }
        if inp.domain != 0 {
            if inp.domain != 2 || self.stack_sum(rules, unit as i32, 2) > 1 {
                return out;
            }
            if inp.health != 1 {
                let half = (inp.own_distance - (inp.own_distance >> 31)) >> 1;
                if i32::from(inp.damage >> 1) > half {
                    return out;
                }
            }
        }
        if inp.domain == 2 && self.human_mask & inp.byte_b != 0 {
            return out;
        }
        if inp.health != 3
            && i32::from(rules.unit_role(t).unwrap_or(0) as i8) == inp.counter
            && inp.domain != 2
        {
            return out;
        }
        let gate = if inp.domain == 0 {
            inp.zoc == 0
        } else {
            !self
                .neighbour_foreign((i32::from(u.x), i32::from(u.y)), civ)
                .0
        };
        out.frame.insert(0x18C, u32::from(gate));
        if gate {
            out.byte_e = 100;
            out.frame.insert(0xC4, 8);
            out.stop = "51b297";
        }
        out
    }
}

/// What part E reads: the locals of the frame and what the engine lacks.
#[derive(Debug, Clone)]
pub struct PartEInputs {
    /// The health class `-0xd4`, the domain `-0x144`, the effective role `-0xe0`, the zone-of-control mark
    /// `-0x158`, the own-city distance `-0x38`, the reputation flag `-0xec`, the fortress mark `-0xb8`.
    pub health: i32,
    pub domain: i32,
    pub role: i32,
    pub zoc: i32,
    pub own_distance: i32,
    pub reputation_flag: i32,
    pub fortress: i32,
    /// The defence byte of the tile's terrain (`0x5d11f1` + 24 a terrain), the unit's word `+6`, the movement
    /// allowance `0x568da2` and the move unit `0x5f5eb8`.
    pub terrain_defense: i32,
    pub flags: u16,
    pub allowance: i32,
    pub move_unit: i32,
}

/// What part E did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PartE {
    /// The tail it left by (`51b292`, `51b28d`, `51b288`, `51b283`, `51b27e`) or `50fc6d` (the next block).
    pub stop: &'static str,
    /// Every local it wrote.
    pub frame: BTreeMap<u32, u32>,
    /// The unit's byte `+0xe` when the block wrote it (class 3: `0x44`).
    pub byte_e: Option<u8>,
}

impl WorldState {
    /// The unit AI's prologue, part E, `0x50ee31` from `0x50fa48` to `0x50fc6d`: a damaged unit goes
    /// home (`0x4a3a6f`, [`WorldState::go_home`]), rests, or fortifies. The unit's orders and Go To
    /// destination change as the go-home routine writes them; its moves left are the unit's.
    pub fn unit_ai_part_e(&mut self, rules: &Rules, unit: usize, inp: &PartEInputs) -> PartE {
        let mut out = PartE {
            stop: "50fc6d",
            frame: BTreeMap::new(),
            byte_e: None,
        };
        let sea_group =
            inp.role == 2 || (inp.role == 4 && self.stack_sum(rules, unit as i32, 2) < 2);
        if inp.health == 2 && inp.domain == 2 && sea_group {
            self.go_home(rules, unit);
            if self.units[unit].moves_left == 0 {
                out.stop = "51b292";
                return out;
            }
            if self.units[unit].orders == 0x0C {
                out.frame.insert(0xA0, 1);
                out.stop = "51b28d";
                return out;
            }
        }
        if inp.health != 3 {
            return out;
        }
        out.byte_e = Some(0x44);
        if inp.domain == 0 && inp.role <= 1 {
            let stays = inp.flags & 0x100 != 0 || inp.terrain_defense > 2;
            let rests = inp.role == 1
                || inp.allowance <= inp.move_unit
                || inp.zoc == 0
                || inp.own_distance > 8;
            if stays && rests && inp.reputation_flag == 0 {
                out.frame.insert(0xC4, 8);
                out.stop = "51b288";
                return out;
            }
        }
        if inp.domain == 0 && inp.fortress != 0 && inp.reputation_flag == 0 {
            out.frame.insert(0xC4, 8);
            out.stop = "51b283";
            return out;
        }
        if inp.role == 4 && self.stack_sum(rules, unit as i32, 2) > 1 {
            return out;
        }
        self.go_home(rules, unit);
        if self.units[unit].orders == 0x0C || self.units[unit].moves_left == 0 {
            out.stop = "51b27e";
        }
        out
    }
}

/// What part F reads: the locals of the frame and the words the engine lacks.
#[derive(Debug, Clone)]
pub struct PartFInputs {
    /// The globals `0x607640` and `0x5f5e50` (words) and the turn `0x607648`.
    pub options: u16,
    pub rules_word: u16,
    pub turn: i32,
    /// The domain `-0x144`, the own-city distance `-0x38`, the own nearest city `-0x3c`, the effective role
    /// `-0xe0`, the landmass counter `-0xf4` and the unit's word `+6`.
    pub domain: i32,
    pub own_distance: i32,
    pub own: i32,
    pub role: i32,
    pub counter: i32,
    pub flags: u16,
}

/// What part F did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PartF {
    /// `51b279`, `51b274` or `50fd77` (the air section's test).
    pub stop: &'static str,
    /// Every local it wrote.
    pub frame: BTreeMap<u32, u32>,
}

impl WorldState {
    /// The unit AI's prologue, part F, `0x50ee31` from `0x50fc6d` to `0x50fd77`: an early-game
    /// rest for civ 1 in an option game and the "land unit in its own city" mark.
    pub fn unit_ai_part_f(&self, unit: usize, inp: &PartFInputs) -> PartF {
        let u = &self.units[unit];
        let civ = usize::from(u.owner & 0x0F);
        let mut out = PartF {
            stop: "50fd77",
            frame: BTreeMap::new(),
        };
        if inp.options & 0x80 != 0
            && inp.rules_word & 0x8000 != 0
            && civ == 1
            && self.diplomacy[1][3] & 0x2000 == 0
            && inp.turn < 6
            && i32::from(u.x) < 0x50
        {
            out.frame.insert(0xC4, 8);
            out.stop = "51b279";
            return out;
        }
        if inp.domain == 0 && inp.own_distance == 0 && inp.flags & 0x100 == 0 {
            out.frame.insert(0x134, inp.own as u32);
            let own_flags = self.cities.get(inp.own as usize).map_or(0, |c| c.flags);
            if own_flags & 0x200 != 0 && inp.counter != inp.role {
                out.frame.insert(0x12C, 1);
                out.stop = "51b274";
            }
        }
        out
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::ai_ferry::recorded;
    use crate::pathfinder::tests::{list, numbers};

    fn hex(s: &str) -> u64 {
        u64::from_str_radix(s.trim_start_matches("0x"), 16).unwrap()
    }

    /// A world from a vector's fields: the tiles (flags byte, owner nibble, third nibble:
    /// terrain, or the tile claim for part B), the cities, the units and the mover.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn build_world(
        base: &WorldState,
        tiles: &str,
        cities: &str,
        units: &str,
        slot_probe: usize,
        slot0: usize,
        orders: u8,
        humans: u8,
        difficulty: u8,
        claim: bool,
    ) -> WorldState {
        let n = 200;
        let (mut improvements, mut owner) = (vec![0u8; n], vec![0xFu8; n]);
        let (mut terrain, mut landmass) = (vec![2u8; n], vec![1u8; n]);
        let mut site_bits = vec![0u8; n];
        for (i, t) in tiles.split(',').enumerate() {
            improvements[i] = u8::from_str_radix(&t[0..2], 16).unwrap();
            owner[i] = u8::from_str_radix(&t[2..3], 16).unwrap();
            let third = u8::from_str_radix(&t[3..4], 16).unwrap();
            if claim {
                site_bits[i] = third;
            } else {
                terrain[i] = third;
                // The harness's landmass: 1 for land, 2 for ocean.
                landmass[i] = if terrain[i] == 10 { 2 } else { 1 };
            }
        }
        let mut w = base.clone();
        w.map = crate::MapState {
            stored_w: 10,
            stored_h: 20,
            terrain,
            landmass,
            landmass_values: vec![0i16; 256],
            landmass_sizes: Vec::new(),
            fertile_land: Vec::new(),
            site_bits,
            fertility: vec![0; n],
            special: vec![false; n],
            river: vec![false; n],
            road: vec![false; n],
            rail: vec![false; n],
            improvements,
            visible: vec![0; n],
            known_improvements: std::array::from_fn(|_| vec![0; n]),
            owner,
            resource_seed: 0,
            huts_enabled: false,
            other_seeds: Vec::new(),
        };
        (w.human_mask, w.game_flags, w.difficulty) = (humans, 0x10, difficulty);
        let template = w.cities[0].clone();
        w.cities.clear();
        if slot0 == 0 {
            let mut dead = template.clone();
            dead.city_id = 0;
            w.cities.push(dead);
        }
        for (i, c) in list(cities).iter().filter(|c| **c != "-").enumerate() {
            let v = numbers(c);
            let mut city = template.clone();
            (city.x, city.y, city.owner, city.map_id, city.city_id) =
                (v[0] as u16, v[1] as u16, v[2] as u16, 0, 901 + i as u32);
            w.cities.push(city);
        }
        let mut unit = w.units[0].clone();
        unit.id = 0;
        w.units = vec![unit; 16];
        let mover = list(units)
            .iter()
            .map(|u| numbers(u))
            .find(|u| u[0] as usize == slot_probe)
            .unwrap();
        let u = &mut w.units[slot_probe];
        (u.type_id, u.owner, u.id) = (mover[1] as u8, mover[2] as u8, 100 + slot_probe as u32);
        (u.x, u.y) = (mover[3] as u16, mover[4] as u16);
        u.orders = orders;
        w
    }

    /// Rules for the vector's types: `[id, domain, role, flags, hits, hold, range]`.
    pub(crate) fn rules_of(rows: &[[i64; 7]]) -> Rules {
        let mut text = String::from("@COSMIC\n3 ; Road movement multiplier\n\n@UNITS\n");
        let mut advanced = String::from("@UNITS_ADVANCED\n");
        for id in 0..50i64 {
            let [_, dom, role, flags, hits, hold, range] = rows
                .iter()
                .find(|t| t[0] == id)
                .copied()
                .unwrap_or([id, 0, 0, 0, 1, 0, 0]);
            let bits: String = (0..15)
                .rev()
                .map(|b| if flags & (1 << b) != 0 { '1' } else { '0' })
                .collect();
            text += &format!(
                "Unit{id},nil,{dom},1,{range},1a,1d,{hits}h,1f,1,{hold},{role},nil,{bits}\n"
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
    fn native_unit_ai_prologue_vectors() {
        let base = crate::boot(&crate::tests_support::synthetic_save(), 1);
        let mut seen = std::collections::BTreeMap::<String, usize>::new();
        for line in include_str!("../../../docs/evidence/unit-ai-prologue-vectors.txt")
            .lines()
            .filter(|l| !l.starts_with('#') && !l.is_empty())
        {
            let f: Vec<&str> = line.split_whitespace().collect();
            assert_eq!(f.len(), 25, "{}", &line[..60]);
            let slot_probe: usize = f[0].parse().unwrap();
            let words: Vec<u32> = f[11].split(',').map(|v| hex(v) as u32).collect();
            let mut w = build_world(
                &base,
                f[13],
                f[2],
                f[1],
                slot_probe,
                f[15].parse().unwrap(),
                f[5].parse::<u16>().unwrap() as u8,
                f[3].parse().unwrap(),
                f[4].parse().unwrap(),
                false,
            );
            for (k, v) in words.iter().enumerate() {
                w.diplomacy[k / 8][k % 8] = *v;
            }
            let att: Vec<u8> = f[10].split(',').map(|v| v.parse().unwrap()).collect();
            for (k, v) in att.iter().enumerate() {
                w.ai_state.attitudes[k / 8][k % 8] = *v;
            }
            let types: Vec<Vec<i64>> = list(f[24]).iter().map(|t| numbers(t)).collect();
            let rules = rules_of(
                &types
                    .iter()
                    .map(|t| [t[0], t[3], t[1], t[2], 1, 0, 0])
                    .collect::<Vec<_>>(),
            );
            let counters: Vec<Vec<u8>> = f[12]
                .split(',')
                .map(|v| v.parse().unwrap())
                .collect::<Vec<u8>>()
                .chunks(4)
                .map(<[u8]>::to_vec)
                .collect();
            let env = PrologueEnv {
                flags: hex(f[6]) as u16,
                rank: f[9]
                    .split(',')
                    .map(|v| v.parse().unwrap())
                    .collect::<Vec<u8>>()
                    .try_into()
                    .unwrap(),
                counters,
                enemy: f[7].parse().unwrap(),
                nearest_distance: 0x55,
            };
            let got = w.unit_ai_prologue(
                &rules,
                slot_probe,
                &env,
                &mut recorded(&[f[8].parse().unwrap()]),
            );
            let stop = f[17];
            assert_eq!(format!("{:#x}", got.stop), stop, "stop\n{}", &line[..80]);
            let want_frame: BTreeMap<u32, u32> = if f[18] == "-" {
                BTreeMap::new()
            } else {
                f[18]
                    .split('+')
                    .map(|p| {
                        let (o, v) = p.split_once('=').unwrap();
                        (hex(o) as u32, hex(v) as u32)
                    })
                    .collect()
            };
            assert_eq!(got.frame, want_frame, "frame\n{}", &line[..80]);
            let unit_after: Vec<&str> = f[19].split(',').collect();
            assert_eq!(
                u64::from(got.flags),
                hex(unit_after[0]),
                "flags\n{}",
                &line[..80]
            );
            let changed: Vec<String> = (0..64)
                .filter(|&k| w.diplomacy[k / 8][k % 8] != words[k])
                .map(|k| format!("{}>{}:{:#x}", k / 8, k % 8, w.diplomacy[k / 8][k % 8]))
                .collect();
            assert_eq!(
                if changed.is_empty() {
                    "-".into()
                } else {
                    changed.join("+")
                },
                f[20],
                "words\n{}",
                &line[..80]
            );
            let changed: Vec<String> = (0..64)
                .filter(|&k| w.ai_state.attitudes[k / 8][k % 8] != att[k])
                .map(|k| format!("{}>{}:{}", k / 8, k % 8, w.ai_state.attitudes[k / 8][k % 8]))
                .collect();
            assert_eq!(
                if changed.is_empty() {
                    "-".into()
                } else {
                    changed.join("+")
                },
                f[21],
                "attitudes\n{}",
                &line[..80]
            );
            let calls = if got.calls.is_empty() {
                "-".to_string()
            } else {
                got.calls.join("+")
            };
            assert_eq!(calls, f[22], "calls\n{}", &line[..80]);
            let globals = format!("{},{}", got.enemy, got.nearest_distance);
            assert_eq!(globals, f[23], "globals\n{}", &line[..80]);
            *seen.entry(stop.to_string()).or_default() += 1;
            *seen.entry("attitude".into()).or_default() += usize::from(f[21] != "-");
            *seen.entry("treaty".into()).or_default() += usize::from(f[20] != "-");
            *seen.entry("cleared".into()).or_default() +=
                usize::from(hex(f[6]) & 0x200 != 0 && hex(unit_after[0]) & 0x200 == 0);
        }
        eprintln!("{seen:?}");
    }
    #[test]
    fn native_unit_ai_prologue_b_vectors() {
        let base = crate::boot(&crate::tests_support::synthetic_save(), 1);
        let mut seen = std::collections::BTreeMap::<String, usize>::new();
        for line in include_str!("../../../docs/evidence/unit-ai-prologue-b-vectors.txt")
            .lines()
            .filter(|l| !l.starts_with('#') && !l.is_empty())
        {
            let f: Vec<&str> = line.split_whitespace().collect();
            assert_eq!(f.len(), 20, "{}", &line[..60]);
            let slot_probe: usize = f[0].parse().unwrap();
            let mut w = build_world(
                &base,
                f[8],
                f[2],
                f[1],
                slot_probe,
                f[11].parse().unwrap(),
                f[4].parse::<u16>().unwrap() as u8,
                f[3].parse().unwrap(),
                0,
                true,
            );
            for (k, v) in f[5].split(',').enumerate() {
                w.diplomacy[k / 8][k % 8] = hex(v) as u32;
            }
            let reputation: [u8; 8] = f[6]
                .split(',')
                .map(|v| v.parse().unwrap())
                .collect::<Vec<u8>>()
                .try_into()
                .unwrap();
            let mut pair_counters = [[0i8; 8]; 8];
            for (k, v) in f[7].split(',').enumerate() {
                pair_counters[k / 8][k % 8] = v.parse::<u8>().unwrap() as i8;
            }
            let ins: Vec<i32> = f[9].split(',').map(|v| v.parse().unwrap()).collect();
            let damage: u8 = f[10].parse().unwrap();
            w.units[slot_probe].damage = damage;
            let types: Vec<Vec<i64>> = list(f[13]).iter().map(|t| numbers(t)).collect();
            let rules = rules_of(
                &types
                    .iter()
                    .map(|t| [t[0], t[1], t[2], 0, t[3], t[4], 0])
                    .collect::<Vec<_>>(),
            );
            let inputs = PartBInputs {
                distance: ins[0],
                city: ins[1],
                own: ins[2],
                domain: ins[3],
                busy: ins[4],
                reputation,
                pair_counters,
                moves: f[12].parse().unwrap_or(0),
            };
            let got = w.unit_ai_part_b(&rules, slot_probe, -1, &inputs);
            assert_eq!(got.stop, f[15], "stop\n{}", &line[..80]);
            let want: BTreeMap<u32, u32> = if f[16] == "-" {
                BTreeMap::new()
            } else {
                f[16]
                    .split('+')
                    .map(|p| {
                        let (o, v) = p.split_once('=').unwrap();
                        (hex(o) as u32, hex(v) as u32)
                    })
                    .collect()
            };
            assert_eq!(got.frame, want, "frame\n{}", &line[..80]);
            assert_eq!(
                u64::from(got.orders),
                f[17].parse::<u64>().unwrap(),
                "orders"
            );
            assert_eq!(w.units[slot_probe].orders, got.orders, "unit orders");
            assert_eq!(got.enemy, f[18].parse::<i32>().unwrap(), "enemy");
            let calls = if got.calls.is_empty() {
                "-".to_string()
            } else {
                got.calls.join("+")
            };
            assert_eq!(calls, f[19], "calls\n{}", &line[..80]);
            *seen.entry(f[15].to_string()).or_default() += 1;
            *seen.entry("gate".into()).or_default() += usize::from(want.contains_key(&0x158));
            *seen.entry("ec1".into()).or_default() += usize::from(want.get(&0xEC) == Some(&1));
        }
        eprintln!("{seen:?}");
    }
    #[test]
    fn native_unit_ai_prologue_c_vectors() {
        let base = crate::boot(&crate::tests_support::synthetic_save(), 1);
        let mut seen = std::collections::BTreeMap::<String, usize>::new();
        for line in include_str!("../../../docs/evidence/unit-ai-prologue-c-vectors.txt")
            .lines()
            .filter(|l| !l.starts_with('#') && !l.is_empty())
        {
            let f: Vec<&str> = line.split_whitespace().collect();
            assert_eq!(f.len(), 11, "{}", &line[..60]);
            let slot: usize = f[0].parse().unwrap();
            let mut w = build_world(&base, f[3], "-", f[1], slot, 1, 0xFF, 0, 0, false);
            for (k, v) in f[2].split(',').enumerate() {
                w.diplomacy[k / 8][k % 8] = hex(v) as u32;
            }
            let ranges: Vec<Vec<i64>> = list(f[4]).iter().map(|t| numbers(t)).collect();
            let rules = rules_of(
                &ranges
                    .iter()
                    .map(|t| [t[0], 0, 0, 0, 1, 0, t[1]])
                    .collect::<Vec<_>>(),
            );
            // The other units of the vector stand where the native ones did.
            for u in list(f[1]).iter().map(|u| numbers(u)) {
                let s = &mut w.units[u[0] as usize];
                (s.id, s.type_id, s.owner) = (100 + u[0] as u32, u[1] as u8, u[2] as u8);
                (s.x, s.y) = (u[3] as u16, u[4] as u16);
            }
            let ins: Vec<i32> = f[5].split(',').map(|v| v.parse().unwrap()).collect();
            let unit: Vec<&str> = f[6].split(',').collect();
            let inputs = PartCInputs {
                health: ins[0],
                reputation_flag: ins[1],
                domain: ins[2],
                own_distance: ins[3],
                distance: ins[4],
                spent: unit[0].parse().unwrap(),
                byte_b: unit[1].parse().unwrap(),
                flags: hex(unit[2]) as u16,
            };
            let got = w.unit_ai_part_c(&rules, slot, &inputs);
            assert_eq!(got.stop, f[8], "stop\n{}", &line[..80]);
            let want: BTreeMap<u32, u32> = if f[9] == "-" {
                BTreeMap::new()
            } else {
                f[9].split('+')
                    .map(|p| {
                        let (o, v) = p.split_once('=').unwrap();
                        (hex(o) as u32, hex(v) as u32)
                    })
                    .collect()
            };
            assert_eq!(got.frame, want, "frame\n{}", &line[..80]);
            let after: Vec<&str> = f[10].split(',').collect();
            assert_eq!(
                u64::from(got.flags),
                hex(after[0]),
                "flags\n{}",
                &line[..80]
            );
            assert_eq!(got.byte_e, after[1].parse::<u8>().unwrap(), "byte e");
            *seen.entry(f[8].to_string()).or_default() += 1;
        }
        eprintln!("{seen:?}");
    }
    #[test]
    fn native_unit_ai_prologue_d_vectors() {
        let base = crate::boot(&crate::tests_support::synthetic_save(), 1);
        let mut seen = std::collections::BTreeMap::<String, usize>::new();
        for line in include_str!("../../../docs/evidence/unit-ai-prologue-d-vectors.txt")
            .lines()
            .filter(|l| !l.starts_with('#') && !l.is_empty())
        {
            let f: Vec<&str> = line.split_whitespace().collect();
            assert_eq!(f.len(), 12, "{}", &line[..60]);
            let slot: usize = f[0].parse().unwrap();
            let humans: u8 = f[5].parse().unwrap();
            let mut w = build_world(&base, f[3], "-", f[1], slot, 1, 0xFF, humans, 0, false);
            for (k, v) in f[2].split(',').enumerate() {
                w.diplomacy[k / 8][k % 8] = hex(v) as u32;
            }
            let roles: Vec<Vec<i64>> = list(f[4]).iter().map(|t| numbers(t)).collect();
            let rules = rules_of(
                &roles
                    .iter()
                    .map(|t| [t[0], 0, t[1], 0, 1, 0, 0])
                    .collect::<Vec<_>>(),
            );
            for u in list(f[1]).iter().map(|u| numbers(u)) {
                let s = &mut w.units[u[0] as usize];
                (s.id, s.type_id, s.owner) = (100 + u[0] as u32, u[1] as u8, u[2] as u8);
                (s.x, s.y) = (u[3] as u16, u[4] as u16);
            }
            let ins: Vec<i32> = f[6].split(',').map(|v| v.parse().unwrap()).collect();
            let unit: Vec<u8> = f[7].split(',').map(|v| v.parse().unwrap()).collect();
            let inputs = PartDInputs {
                health: ins[0],
                reputation_flag: ins[1],
                domain: ins[2],
                own_distance: ins[3],
                zoc: ins[4],
                counter: ins[5],
                spent: unit[0],
                byte_b: unit[1],
                damage: unit[2],
            };
            let got = w.unit_ai_part_d(&rules, slot, &inputs);
            assert_eq!(got.stop, f[9], "stop\n{}", &line[..80]);
            let want: BTreeMap<u32, u32> = if f[10] == "-" {
                BTreeMap::new()
            } else {
                f[10]
                    .split('+')
                    .map(|p| {
                        let (o, v) = p.split_once('=').unwrap();
                        (hex(o) as u32, hex(v) as u32)
                    })
                    .collect()
            };
            assert_eq!(got.frame, want, "frame\n{}", &line[..80]);
            assert_eq!(got.byte_e, f[11].parse::<u8>().unwrap(), "byte e");
            *seen.entry(f[9].to_string()).or_default() += 1;
        }
        eprintln!("{seen:?}");
    }
    #[test]
    fn native_unit_ai_prologue_e_vectors() {
        let base = crate::boot(&crate::tests_support::synthetic_save(), 1);
        let mut seen = std::collections::BTreeMap::<String, usize>::new();
        for line in include_str!("../../../docs/evidence/unit-ai-prologue-e-vectors.txt")
            .lines()
            .filter(|l| !l.starts_with('#') && !l.is_empty())
        {
            let f: Vec<&str> = line.split_whitespace().collect();
            assert_eq!(f.len(), 13, "{}", &line[..60]);
            let slot: usize = f[0].parse().unwrap();
            let humans: u8 = f[6].parse().unwrap();
            let mut w = build_world(&base, f[3], f[2], f[1], slot, 0, 0xFF, humans, 0, false);
            for (i, t) in f[3].split(',').enumerate() {
                w.map.landmass[i] = u8::from_str_radix(&t[4..5], 16).unwrap();
            }
            let mut proto = w.units[slot].clone();
            (proto.id, proto.x, proto.y) = (0, 0, 0);
            w.units = vec![proto; 16];
            for u in list(f[1]).iter().map(|u| numbers(u)) {
                let s = &mut w.units[u[0] as usize];
                (s.id, s.type_id, s.owner) = (100 + u[0] as u32, u[1] as u8, u[2] as u8);
                (s.x, s.y) = (u[3] as u16, u[4] as u16);
                s.orders = 0xFF;
            }
            let links: Vec<Vec<i64>> = f[4]
                .split('+')
                .map(|l| l.split(':').map(|v| v.parse().unwrap()).collect())
                .collect();
            for l in links.iter().filter(|l| l[1] == -1) {
                let (mut at, mut pos) = (l[0], 0u16);
                while at >= 0 {
                    w.units[at as usize].stack_pos = pos;
                    pos += 1;
                    at = links.iter().find(|x| x[0] == at).map_or(-1, |x| x[2]);
                }
            }
            let roles: Vec<Vec<i64>> = list(f[5]).iter().map(|t| numbers(t)).collect();
            let rules = rules_of(
                &roles
                    .iter()
                    .map(|t| [t[0], t[2], t[1], 0, 1, 0, 0])
                    .collect::<Vec<_>>(),
            );
            let ins: Vec<i32> = f[7].split(',').map(|v| v.parse().unwrap()).collect();
            let unit: Vec<&str> = f[8].split(',').collect();
            let inputs = PartEInputs {
                health: ins[0],
                domain: ins[1],
                role: ins[2],
                zoc: ins[3],
                own_distance: ins[4],
                reputation_flag: ins[5],
                fortress: ins[6],
                terrain_defense: ins[7],
                flags: hex(unit[0]) as u16,
                allowance: unit[2].parse().unwrap(),
                move_unit: ins[8],
            };
            w.units[slot].moves_left = unit[1].parse().unwrap();
            let got = w.unit_ai_part_e(&rules, slot, &inputs);
            assert_eq!(got.stop, f[10], "stop\n{}", &line[..80]);
            let want: BTreeMap<u32, u32> = if f[11] == "-" {
                BTreeMap::new()
            } else {
                f[11]
                    .split('+')
                    .map(|p| {
                        let (o, v) = p.split_once('=').unwrap();
                        (hex(o) as u32, hex(v) as u32)
                    })
                    .collect()
            };
            assert_eq!(got.frame, want, "frame\n{}", &line[..80]);
            let after: Vec<i64> = f[12].split(',').map(|v| v.parse().unwrap()).collect();
            assert_eq!(
                u64::from(w.units[slot].orders),
                after[0] as u64,
                "orders\n{}",
                &line[..80]
            );
            assert_eq!(
                got.byte_e.map_or(0, i64::from),
                if after[1] == 0x44 { 0x44 } else { 0 },
                "byte e"
            );
            *seen.entry(f[10].to_string()).or_default() += 1;
        }
        eprintln!("{seen:?}");
    }
    #[test]
    fn native_unit_ai_prologue_f_vectors() {
        let base = crate::boot(&crate::tests_support::synthetic_save(), 1);
        let mut seen = std::collections::BTreeMap::<String, usize>::new();
        for line in include_str!("../../../docs/evidence/unit-ai-prologue-f-vectors.txt")
            .lines()
            .filter(|l| !l.starts_with('#') && !l.is_empty())
        {
            let f: Vec<&str> = line.split_whitespace().collect();
            assert_eq!(f.len(), 8, "{}", &line[..60]);
            let slot: usize = f[0].parse().unwrap();
            let tiles: String = (0..200).map(|_| "00f2").collect::<Vec<_>>().join(",");
            let mut w = build_world(&base, &tiles, f[2], f[1], slot, 0, 0xFF, 0, 0, false);
            let globals: Vec<&str> = f[3].split(',').collect();
            w.diplomacy[1][3] = hex(globals[3].trim_start_matches("0x")) as u32;
            let ins: Vec<&str> = f[4].split(',').collect();
            let cityflags = hex(ins[6].trim_start_matches("0x")) as u32;
            let own: usize = ins[2].parse().unwrap();
            if own > 0 {
                w.cities[own].flags = cityflags;
            }
            let inputs = PartFInputs {
                options: hex(globals[0].trim_start_matches("0x")) as u16,
                rules_word: hex(globals[1].trim_start_matches("0x")) as u16,
                turn: globals[2].parse().unwrap(),
                domain: ins[0].parse().unwrap(),
                own_distance: ins[1].parse().unwrap(),
                own: own as i32,
                role: ins[3].parse().unwrap(),
                counter: ins[4].parse().unwrap(),
                flags: hex(ins[5].trim_start_matches("0x")) as u16,
            };
            let got = w.unit_ai_part_f(slot, &inputs);
            assert_eq!(got.stop, f[6], "stop\n{}", &line[..80]);
            let want: BTreeMap<u32, u32> = f[7]
                .split('+')
                .filter(|p| *p != "-")
                .map(|p| {
                    let (o, v) = p.split_once('=').unwrap();
                    (hex(o) as u32, hex(v) as u32)
                })
                .collect();
            assert_eq!(got.frame, want, "frame\n{}", &line[..80]);
            *seen.entry(f[6].to_string()).or_default() += 1;
        }
        eprintln!("{seen:?}");
    }
}
