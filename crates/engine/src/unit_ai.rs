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
//! `0x5f7270` and the draw are inputs ([`PrologueEnv`]) because the engine models
//! none of them.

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
    /// What `0x554aa0(0, 3)` answers.
    pub draw: i32,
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
    fn unit_ai_nearest_city(&self, at: (i32, i32), owner: Option<u8>) -> (Option<usize>, i32) {
        let (mut best, mut found) = (NO_CITY_DISTANCE, None);
        for (slot, c) in self.cities.iter().enumerate() {
            if c.city_id == 0 || c.map_id != 0 {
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
    fn adjacent_enemy(&self, at: (i32, i32), civ: usize) -> i32 {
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
    pub fn unit_ai_prologue(&mut self, rules: &Rules, unit: usize, env: &PrologueEnv) -> Prologue {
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
                if env.draw.clamp(0, 3) == 0 {
                    self.diplomacy[civ][enemy] |= 0x20;
                }
            }
        }
        out.frame = f;
        out.stop = PART_STOP;
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pathfinder::tests::{list, numbers};

    fn hex(s: &str) -> u64 {
        u64::from_str_radix(s.trim_start_matches("0x"), 16).unwrap()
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
            let n = 200;
            let (mut improvements, mut owner) = (vec![0u8; n], vec![0xFu8; n]);
            let (mut terrain, mut landmass) = (vec![2u8; n], vec![1u8; n]);
            for (i, t) in f[13].split(',').enumerate() {
                improvements[i] = u8::from_str_radix(&t[0..2], 16).unwrap();
                owner[i] = u8::from_str_radix(&t[2..3], 16).unwrap();
                terrain[i] = u8::from_str_radix(&t[3..4], 16).unwrap();
                // The harness's landmass: 1 for land, 2 for ocean.
                landmass[i] = if terrain[i] == 10 { 2 } else { 1 };
            }
            let mut w = base.clone();
            w.map = crate::MapState {
                stored_w: 10,
                stored_h: 20,
                terrain,
                landmass,
                landmass_values: vec![0i16; 256],
                landmass_sizes: Vec::new(),
                site_bits: vec![0; n],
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
            };
            (w.human_mask, w.game_flags, w.difficulty) =
                (f[3].parse().unwrap(), 0x10, f[4].parse().unwrap());
            let words: Vec<u32> = f[11].split(',').map(|v| hex(v) as u32).collect();
            for (k, v) in words.iter().enumerate() {
                w.diplomacy[k / 8][k % 8] = *v;
            }
            let att: Vec<u8> = f[10].split(',').map(|v| v.parse().unwrap()).collect();
            for (k, v) in att.iter().enumerate() {
                w.ai_state.attitudes[k / 8][k % 8] = *v;
            }
            let template = w.cities[0].clone();
            w.cities.clear();
            let slot0: usize = f[15].parse().unwrap();
            if slot0 == 0 {
                let mut dead = template.clone();
                dead.city_id = 0;
                w.cities.push(dead);
            }
            for (i, c) in list(f[2]).iter().filter(|c| **c != "-").enumerate() {
                let v = numbers(c);
                let mut city = template.clone();
                (city.x, city.y, city.owner, city.map_id, city.city_id) =
                    (v[0] as u16, v[1] as u16, v[2] as u16, 0, 901 + i as u32);
                w.cities.push(city);
            }
            let mut unit = w.units[0].clone();
            unit.id = 0;
            w.units = vec![unit; 16];
            let mover = list(f[1])
                .iter()
                .map(|u| numbers(u))
                .find(|u| u[0] as usize == slot_probe)
                .unwrap();
            let u = &mut w.units[slot_probe];
            (u.type_id, u.owner, u.id) = (mover[1] as u8, mover[2] as u8, 100 + slot_probe as u32);
            (u.x, u.y) = (mover[3] as u16, mover[4] as u16);
            u.orders = f[5].parse::<u16>().unwrap() as u8;
            let types: Vec<Vec<i64>> = list(f[24]).iter().map(|t| numbers(t)).collect();
            let rules = {
                let mut text = String::from("@COSMIC\n3 ; Road movement multiplier\n\n@UNITS\n");
                let mut advanced = String::from("@UNITS_ADVANCED\n");
                for id in 0..50i64 {
                    let (role, flags, dom) = types
                        .iter()
                        .find(|t| t[0] == id)
                        .map_or((0, 0, 0), |t| (t[1], t[2], t[3]));
                    let bits: String = (0..15)
                        .rev()
                        .map(|b| if flags & (1 << b) != 0 { '1' } else { '0' })
                        .collect();
                    text += &format!("Unit{id},nil,{dom},1,0,1a,1d,1h,1f,1,0,{role},nil,{bits}\n");
                    advanced += "11111111,0,0,0,0,0,00000000\n";
                }
                text += "\n@TERRAIN\n";
                for _ in 0..11 {
                    text += "T,1,1,0,0,0,no,0,0,0,no,0,0,0,no,no\n";
                }
                text += "\n";
                text += &advanced;
                tot_kit::parse_rules(&text)
            };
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
                draw: f[8].parse().unwrap(),
                enemy: f[7].parse().unwrap(),
                nearest_distance: 0x55,
            };
            let got = w.unit_ai_prologue(&rules, slot_probe, &env);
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
}
