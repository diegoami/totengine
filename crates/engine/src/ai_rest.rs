//! The unit AI's rest block, the head and the role-5 turn-1 founder branch: `0x50ee31` from
//! `0x510ee4` to the exits `0x51b224`/`0x5110d3`, from the unpatched `civ2.bak` routine executed
//! by `tools/ai_rest_check.py` (`docs/evidence/ai-rest*`, evidence README §The rest block's head
//! and the role-5 founder). This is the first sub-slice of the rest block (`0x510ee4`..`0x512067`,
//! a multi-role dispatch); the shared path continues at `0x5110d3` (the next sub-slice's entry).
//!
//! The head runs for every role: `-0x150` = (role == 5), `-0x154` = (the type's role byte
//! `0x5f4712 + 40*type` == 5), and `-0x34` — the tile quality `0x5703be` (the claim bits
//! `0x57024c`, else the fertility `0x570390` raised to at least 8 **when it is not 0** — a zero
//! fertility answers 0), clamped to 8 when the nearest city is within 3 on the unit's landmass,
//! zeroed by an ocean tile (`0x57012c`) or a polluted flag byte (`0x570f15 & 0x82 == 0x80`).
//!
//! A role-5 unit then calls the AI's plan-slot consumer `0x4792e5(me, 5, x, y, 0)` — not modelled
//! (the per-civ plan table is planner state; the harness leaves it zero, so it clears nothing and
//! its answer is discarded) — and founds its first city, `0x4a3201(unit, -1, 0)` (the founding
//! helper `0x432810` is the action; reported here), only when the civ's city-count word
//! `0x5f6910` is 0, the turn `0x607648` is 1, the unit stands exactly on its leader's preset
//! (`0x5d1508`/`0x5d1538` at the leader id `0x5f68ae` — static preset tables, an input) and the
//! tile value is at least 8 (tail `51b224`). Everything else — including the branch's dead pad
//! `0x51b0bb` — falls through to the shared continuation (tail `5110d3`).
//!
//! **Not wired** (the built-in AI has none of the unit AI's frame).

use crate::coast_goto::{GOTO_ORDERS, STANDS_ANYWHERE};
use crate::site::SiteMap;
use crate::WorldState;
use std::collections::BTreeMap;
use tot_kit::Rules;

/// What the head reads besides the world: the prologue's frame locals, the
/// type's role byte, the civ's city-count word, and the leader's preset tile.
#[derive(Debug, Clone)]
pub struct RestInputs {
    /// The effective role `-0xe0`.
    pub role: i32,
    /// The nearest city's distance `-0x178`.
    pub nearest_dist: i32,
    /// The nearest city's landmass-like `-0x100`.
    pub nearest_lm: i32,
    /// The type's role byte `0x5f4712 + 40*type`.
    pub type_role: i8,
    /// The civ's city-count word `0x5f6910 + 3348*me`.
    pub civ_city_count: i32,
    /// The leader's preset tile (`0x5d1508`/`0x5d1538` at the leader id).
    pub leader_preset: (i32, i32),
}

/// What the head answers and writes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RestHead {
    /// The exit: `51b224` (the founding issued) or `5110d3` (the shared
    /// continuation).
    pub stop: &'static str,
    /// Every frame local written.
    pub frame: BTreeMap<u32, u32>,
    /// The founding `0x4a3201(unit, -1, 0)`, reported.
    pub founded: bool,
    /// The tile value `-0x34` (the next sub-slice's gate).
    pub tile_value: i32,
}

/// The static ring offsets `0x5d1620` (dx) / `0x5d1650` (dy): the first eight
/// are the standard directions, the twelve more the role-5 search ring.
pub const SITE_RING: [(i8, i8); 20] = [
    (1, -1),
    (2, 0),
    (1, 1),
    (0, 2),
    (-1, 1),
    (-2, 0),
    (-1, -1),
    (0, -2),
    (2, -2),
    (2, 2),
    (-2, 2),
    (-2, -2),
    (1, -3),
    (3, -1),
    (3, 1),
    (1, 3),
    (-1, 3),
    (-3, 1),
    (-3, -1),
    (-1, -3),
];

/// What the shared site-search path reads besides the world: the frame
/// locals the head and the prologue left, the record's wait counter, the
/// land-count byte, the hut-test answer, and the static ring.
#[derive(Debug, Clone)]
pub struct SiteInputs {
    /// The effective role `-0xe0`.
    pub role: i32,
    /// The role-5 flag `-0x150`.
    pub role5: bool,
    /// The type-role-5 flag `-0x154`.
    pub type_role5: bool,
    /// The busy flag `-0x128`.
    pub busy: i32,
    /// The head's tile value `-0x34`.
    pub head_value: i32,
    /// The nearest city `-0x84`.
    pub nearest_slot: i32,
    /// The nearest city's distance `-0x178`.
    pub near_dist: i32,
    /// The busy-city flag `-0x158`.
    pub busy_city: i32,
    /// The unit's tile landmass `-0xfc` (the frame local the prologue left).
    pub unit_lm: i32,
    /// The record's wait counter byte `+0x10`.
    pub counter: i8,
    /// The land-count byte `0x5f6e70 + 3348*me + landmass`.
    pub land_count: u8,
    /// The hut test's answer (`0x57093f`, stubbed in the probe).
    pub hut: bool,
}

/// What the shared path answers and writes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SiteSearch {
    /// The exit: `51b21f` (the hut orders), `51b215` (the short hop), `51b21a`
    /// (the founding) or `511491` (the fall-through).
    pub stop: &'static str,
    /// Every frame local written (final values).
    pub frame: BTreeMap<u32, u32>,
    /// The founding `0x4a3201(unit, -1, 0)`, reported.
    pub founded: bool,
    /// The plan-slot write `0x479afc(me, x, y, ..., 5, 2)`, reported.
    pub plan_write: bool,
    /// The record's orders byte `+0xe` write (`0x55` hut, `0x32` site).
    pub orders_byte: Option<u8>,
    /// The wait-counter increment (byte `+0x10`).
    pub counter_inc: bool,
    /// The go-to the `0x32` mission issued (direction 8 or more).
    pub goto: Option<(i32, i32)>,
}

impl WorldState {
    /// The unit AI's shared site-search path; see the module documentation.
    /// The founding, the plan write and the orders bytes are only reported;
    /// the go-to orders are applied.
    pub fn rest_site_search(&mut self, rules: &Rules, unit: usize, inp: &SiteInputs) -> SiteSearch {
        let mut out = SiteSearch {
            stop: "511491",
            frame: BTreeMap::new(),
            founded: false,
            plan_write: false,
            orders_byte: None,
            counter_inc: false,
            goto: None,
        };
        let Some(u) = self.units.get(unit).filter(|u| u.id != 0) else {
            return out;
        };
        let (ux, uy) = (i32::from(u.x), i32::from(u.y));
        out.frame.insert(0x134, inp.nearest_slot as u32);
        if inp.head_value == 0 || (inp.role >= 2 && !inp.type_role5) || inp.busy != 0 {
            return out;
        }
        let site = SiteMap::of_the_ai(self, rules);
        let mut value = inp.head_value;
        let mut best: i32 = -1;
        let bound = if inp.role5 { 20 } else { 8 };
        out.frame.insert(0xc4, (-1i32) as u32);
        out.frame.insert(0xdc, bound as u32);
        let anywhere = rules.unit_advanced_flags(usize::from(u.type_id)) & STANDS_ANYWHERE != 0;
        let unit_lm = inp.unit_lm as usize;
        for (j, &(dx, dy)) in SITE_RING[..bound].iter().enumerate() {
            let tx = self.wrap_x(ux + i32::from(dx));
            let ty = uy + i32::from(dy);
            out.frame.insert(0x17c, tx as u32);
            out.frame.insert(0x70, ty as u32);
            out.frame.insert(0x5c, j as u32);
            if !site.inside(tx, ty)
                || site.is_ocean(tx, ty, 0)
                || !(anywhere || !site.site_c(tx, ty, 0))
                || site.landmass(tx, ty, 0) != unit_lm
            {
                continue;
            }
            let quality = site.quality(tx, ty);
            out.frame.insert(0x14, quality as u32);
            if value < quality {
                value = quality;
                best = j as i32;
                out.frame.insert(0x34, quality as u32);
                out.frame.insert(0xc4, j as u32);
            }
            // A hut beside a low-role unit takes the unit at once.
            if inp.hut && inp.role < 2 && j < 8 {
                out.frame.insert(0xc4, j as u32);
                out.orders_byte = Some(0x55);
                out.stop = "51b21f";
                return out;
            }
        }
        // The counter's final value: the exit test runs after the increment.
        out.frame.insert(0x5c, bound as u32);
        if value < 8 || inp.busy_city != 0 {
            return out;
        }
        let mut end_block = false;
        if 15 - inp.near_dist > value {
            if !inp.role5 {
                return out;
            }
            if best < 0 {
                if inp.land_count == 0 {
                    end_block = true;
                } else {
                    // The wait counter byte `+0x10`: keep waiting while it
                    // stays at most 4.
                    out.counter_inc = true;
                    if i32::from(inp.counter.wrapping_add(1)) <= 4 {
                        return out;
                    }
                    end_block = true;
                }
            } else {
                return out;
            }
        }
        let _ = end_block;
        if inp.role5 {
            if best < 0 {
                // `0x4a3201(unit, -1, 0)`: the founding, reported.
                out.founded = true;
                out.stop = "51b21a";
                return out;
            }
            out.orders_byte = Some(0x32);
            if best < 8 {
                out.stop = "51b215";
                return out;
            }
            let tx = self.wrap_x(ux + i32::from(SITE_RING[best as usize].0));
            let ty = uy + i32::from(SITE_RING[best as usize].1);
            // `0x505b1f(unit, 0x32, x, y)`: the site mission; the engine
            // applies the go-to orders.
            self.units[unit].orders = GOTO_ORDERS;
            self.units[unit].goto = Some((tx as u16, ty as u16));
            out.goto = Some((tx, ty));
            return out;
        }
        if (0..8).contains(&best) {
            // `0x479afc(me, x, y, ..., 5, 2)`: the plan-slot write, reported.
            out.plan_write = true;
        }
        out
    }
}

impl WorldState {
    /// The unit AI's rest head and the role-5 turn-1 founder branch; see the
    /// module documentation. The founding is only reported.
    pub fn rest_head(&self, unit: usize, inp: &RestInputs) -> RestHead {
        let mut out = RestHead {
            stop: "5110d3",
            frame: BTreeMap::new(),
            founded: false,
            tile_value: 0,
        };
        let Some(u) = self.units.get(unit).filter(|u| u.id != 0) else {
            return out;
        };
        let site = SiteMap::from_world(self);
        let (ux, uy) = (i32::from(u.x), i32::from(u.y));
        let role5 = inp.role == 5;
        let type_role5 = inp.type_role == 5;
        out.frame.insert(0x150, u32::from(role5));
        out.frame.insert(0x154, u32::from(type_role5));
        // The tile value: the quality, clamped close to a same-landmass city,
        // zeroed by ocean or pollution.
        let mut value = site.quality(ux, uy);
        let unit_lm = site.landmass(ux, uy, 0);
        if inp.nearest_dist <= 3 && inp.nearest_lm == unit_lm as i32 {
            value = value.min(8);
        }
        if site.is_ocean(ux, uy, 0) {
            value = 0;
        }
        if i32::from(site.record(ux, uy, 0)[1]) & 0x82 == 0x80 {
            value = 0;
        }
        out.frame.insert(0x34, value as u32);
        out.tile_value = value;
        if role5 {
            // `0x4792e5(me, 5, x, y, 0)`: the plan-slot consumer, not modelled.
            if inp.civ_city_count == 0
                && i32::from(self.turn) == 1
                && inp.leader_preset == (ux, uy)
                && value >= 8
            {
                // `0x4a3201(unit, -1, 0)`: the founding, reported.
                out.founded = true;
                out.stop = "51b224";
            }
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;

    /// A decimal or `0x`-prefixed field.
    fn num(field: &str) -> i64 {
        match field.strip_prefix("0x") {
            Some(hex) => i64::from_str_radix(hex, 16).unwrap(),
            None => field.parse().unwrap_or_else(|_| panic!("num {field}")),
        }
    }

    /// The vector's world: 200 tiles of `improvements, terrain, owner`
    /// (the harness's landmass: 2 ocean, 1 land), the mover's fertility.
    #[allow(clippy::too_many_arguments)]
    fn build(
        base: &WorldState,
        tiles: &str,
        slot: usize,
        unit_type: i64,
        owner: i64,
        x: i64,
        y: i64,
        orders: i64,
        fert: i64,
    ) -> WorldState {
        let n = 200;
        let (mut improvements, mut owner_nib) = (vec![0u8; n], vec![0xFu8; n]);
        let mut terrain = vec![2u8; n];
        let fertility = vec![0u8; n];
        for (i, t) in tiles.split(',').enumerate() {
            assert_eq!(t.len(), 4, "{t}");
            improvements[i] = u8::from_str_radix(&t[0..2], 16).unwrap();
            owner_nib[i] = u8::from_str_radix(&t[2..3], 16).unwrap();
            terrain[i] = u8::from_str_radix(&t[3..4], 16).unwrap();
        }
        let landmass: Vec<u8> = terrain
            .iter()
            .map(|&t| if t == 10 { 2 } else { 1 })
            .collect();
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
            fertility,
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
        let mut unit_t = w.units[0].clone();
        unit_t.id = 0;
        w.units = vec![unit_t; 16].into();
        let u = &mut w.units[slot];
        (u.type_id, u.owner, u.id) = (unit_type as u8, owner as u8, 100 + slot as u32);
        (u.x, u.y) = (x as u16, y as u16);
        u.orders = orders as u8;
        let idx = w.map.stored_index(x as u16, y as u16).unwrap();
        w.map.fertility[idx] = fert as u8;
        w
    }

    /// The 2,000 native contexts of `tools/ai_rest_check.py`, replayed.
    #[test]
    fn native_rest_head_vectors() {
        let base = crate::boot(&crate::tests_support::synthetic_save(), 1);
        let mut seen = BTreeMap::<String, usize>::new();
        let mut found_count = 0;
        for line in include_str!("../../../docs/evidence/ai-rest-vectors.txt")
            .lines()
            .filter(|l| !l.starts_with('#') && !l.is_empty())
        {
            let (case, outcome) = line.split_once(" -> ").unwrap();
            let f: Vec<&str> = case.split_whitespace().collect();
            assert_eq!(f.len(), 3, "{}", &line[..60]);
            let globals: Vec<i64> = f[0].split(',').map(num).collect();
            let unit: Vec<i64> = f[1].split(',').map(num).collect();
            let mut w = build(
                &base,
                f[2],
                unit[0] as usize,
                unit[1],
                unit[2],
                unit[3],
                unit[4],
                unit[9],
                unit[10],
            );
            let preset = if globals[4] == 0 {
                (unit[3] + 3, unit[4] + 3)
            } else {
                (unit[3], unit[4])
            };
            w.turn = globals[0] as i16;
            let inp = RestInputs {
                role: unit[5] as i32,
                nearest_dist: unit[6] as i32,
                nearest_lm: unit[7] as i32,
                type_role: globals[3] as i8,
                civ_city_count: globals[1] as i32,
                leader_preset: (preset.0 as i32, preset.1 as i32),
            };
            let got = w.rest_head(unit[0] as usize, &inp);
            let want: Vec<&str> = outcome.split_whitespace().collect();
            assert_eq!(got.stop, want[0], "stop\n{}", &line[..160]);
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
            assert_eq!(got.frame, want_frame, "frame\n{}", &line[..160]);
            let founded = want[3] == "1";
            assert_eq!(got.founded, founded, "founded\n{}", &line[..160]);
            if founded {
                found_count += 1;
            }
            *seen.entry(got.stop.to_string()).or_default() += 1;
        }
        assert_eq!(found_count, 103, "{found_count}");
        eprintln!("{seen:?}");
    }
}

#[cfg(test)]
mod site_tests {
    use super::*;
    use std::collections::BTreeMap;

    /// A decimal or `0x`-prefixed field.
    fn num(field: &str) -> i64 {
        match field.strip_prefix("0x") {
            Some(hex) => i64::from_str_radix(hex, 16).unwrap(),
            None => field.parse().unwrap_or_else(|_| panic!("num {field}")),
        }
    }

    /// The vector's world: 200 tiles of `improvements(2), owner, fertility,
    /// terrain` (the harness's landmass: 2 ocean, 1 land).
    #[allow(clippy::too_many_arguments)]
    fn build(
        base: &WorldState,
        tiles: &str,
        slot: usize,
        unit_type: i64,
        owner: i64,
        x: i64,
        y: i64,
    ) -> WorldState {
        let n = 200;
        let (mut improvements, mut owner_nib) = (vec![0u8; n], vec![0xFu8; n]);
        let mut terrain = vec![2u8; n];
        let mut fertility = vec![0u8; n];
        for (i, t) in tiles.split(',').enumerate() {
            assert_eq!(t.len(), 5, "{t}");
            improvements[i] = u8::from_str_radix(&t[0..2], 16).unwrap();
            owner_nib[i] = u8::from_str_radix(&t[2..3], 16).unwrap();
            fertility[i] = u8::from_str_radix(&t[3..4], 16).unwrap();
            terrain[i] = u8::from_str_radix(&t[4..5], 16).unwrap();
        }
        let landmass: Vec<u8> = terrain
            .iter()
            .map(|&t| if t == 10 { 2 } else { 1 })
            .collect();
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
            fertility,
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
        // The harness world wraps east-west (the flat flag is clear).
        w.game_flags = 0;
        let mut unit_t = w.units[0].clone();
        unit_t.id = 0;
        w.units = vec![unit_t; 16].into();
        let u = &mut w.units[slot];
        (u.type_id, u.owner, u.id) = (unit_type as u8, owner as u8, 100 + slot as u32);
        (u.x, u.y) = (x as u16, y as u16);
        w
    }

    /// The 2,000 native contexts of `tools/ai_rest_site_check.py`, replayed.
    #[test]
    fn native_rest_site_vectors() {
        let lines = include_str!("../../../docs/evidence/ai-rest-site-vectors.txt").lines();
        let lines = lines.filter(|l| !l.starts_with('#') && !l.is_empty());
        let (seen, founded, plans) = replay(lines.map(|l| (l.to_string(), 0, None)));
        assert_eq!((founded, plans), (190, 9), "{seen:?}");
    }

    /// With ground the rules bar, and the villages looked for as the original does.
    #[test]
    fn native_look_at_barred_ground_vectors() {
        let lines = crate::site::barred_ground("look");
        let (seen, ..) = replay(lines.map(|(line, bars, seed)| (line, bars, Some(seed))));
        assert!(seen["51b21f"] >= 50, "{seen:?}");
        assert_eq!(seen.values().sum::<usize>(), 1500);
    }

    fn replay(
        lines: impl Iterator<Item = (String, u16, Option<u16>)>,
    ) -> (BTreeMap<String, usize>, usize, usize) {
        let base = crate::boot(&crate::tests_support::synthetic_save(), 1);
        // Rules: no advanced flags, so every type lands by the landing table.
        let mut text = String::from("@COSMIC\n3 ; Road movement multiplier\n\n@UNITS\n");
        let mut advanced = String::from("@UNITS_ADVANCED\n");
        for _ in 0..50 {
            text += "Unit,nil,0,1,0,1a,1d,1h,1f,1,0,0,nil,000000000000000\n";
            advanced += "11111111,0,0,0,0,0,00000000\n";
        }
        text += "\n@TERRAIN\n";
        for _ in 0..11 {
            text += "T,1,1,0,0,0,no,0,0,0,no,0,0,0,no,no\n";
        }
        text += "\n";
        text += &advanced;
        let open = tot_kit::parse_rules(&text);
        let mut seen = BTreeMap::<String, usize>::new();
        let mut found_count = 0;
        let mut plan_count = 0;
        for (line, bars, seed) in lines {
            let rules = crate::site::barring(open.clone(), bars);
            let (case, outcome) = line.split_once(" -> ").unwrap();
            let f: Vec<&str> = case.split_whitespace().collect();
            assert_eq!(f.len(), 3, "{}", &line[..60]);
            let globals: Vec<i64> = f[0].split(',').map(num).collect();
            let unit: Vec<i64> = f[1].split(',').map(num).collect();
            let mut w = build(
                &base,
                f[2],
                unit[0] as usize,
                unit[1],
                unit[2],
                unit[3],
                unit[4],
            );
            // The stubbed answer of the older probe, or the village itself.
            let village = seed.and_then(|seed| {
                (w.map.huts_enabled, w.map.resource_seed) = (true, seed);
                crate::native_ai::village_beside(&w, &rules, unit[0] as usize, 1)
            });
            let inp = SiteInputs {
                role: globals[0] as i32,
                role5: globals[0] == 5,
                type_role5: globals[1] == 5,
                busy: globals[2] as i32,
                busy_city: globals[3] as i32,
                head_value: globals[4] as i32,
                near_dist: globals[5] as i32,
                land_count: globals[6] as u8,
                hut: globals[7] != 0 || village.is_some(),
                nearest_slot: 1,
                unit_lm: 1,
                counter: unit[5] as i8,
            };
            let before = (
                w.units[unit[0] as usize].orders,
                w.units[unit[0] as usize].goto,
            );
            let got = w.rest_site_search(&rules, unit[0] as usize, &inp);
            let want: Vec<&str> = outcome.split_whitespace().collect();
            assert_eq!(got.stop, want[0], "stop\n{}", &line[..160]);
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
            if let Some(direction) = village.filter(|_| got.stop == "51b21f") {
                // The kernel names the first tile it may enter, its caller the village's.
                assert_eq!(want_frame[&0xc4], direction as u32, "{}", &line[..160]);
            } else {
                assert_eq!(got.frame, want_frame, "frame\n{}", &line[..160]);
            }
            let after: Vec<i64> = want[2].split(',').map(num).collect();
            let founded = want[3] == "1";
            let plan_write = want[4] == "1";
            assert_eq!(got.founded, founded, "founded\n{}", &line[..160]);
            assert_eq!(got.plan_write, plan_write, "plan write\n{}", &line[..160]);
            // The record's orders byte +0xe and the wait counter +0x10.
            let want_orders = after[1];
            let want_counter = after[4];
            let got_counter = if got.counter_inc {
                (unit[5] as i8).wrapping_add(1)
            } else {
                unit[5] as i8
            };
            assert_eq!(
                i64::from(got_counter),
                want_counter,
                "counter\n{}",
                &line[..160]
            );
            match got.orders_byte {
                Some(b) => assert_eq!(i64::from(b), want_orders, "orders byte\n{}", &line[..160]),
                None => assert_eq!(unit[6], want_orders, "orders byte kept\n{}", &line[..160]),
            }
            if let Some((gx, gy)) = got.goto {
                assert_eq!(
                    w.units[unit[0] as usize].orders,
                    0xC,
                    "orders\n{}",
                    &line[..160]
                );
                assert_eq!(
                    w.units[unit[0] as usize].goto,
                    Some((gx as u16, gy as u16)),
                    "goto\n{}",
                    &line[..160]
                );
                assert_eq!(
                    (after[2], after[3]),
                    (i64::from(gx), i64::from(gy)),
                    "record goto\n{}",
                    &line[..160]
                );
            } else {
                assert_eq!(
                    (
                        w.units[unit[0] as usize].orders,
                        w.units[unit[0] as usize].goto
                    ),
                    before,
                    "the unit is untouched\n{}",
                    &line[..160]
                );
            }
            if founded {
                found_count += 1;
            }
            if plan_write {
                plan_count += 1;
            }
            *seen.entry(got.stop.to_string()).or_default() += 1;
        }
        (seen, found_count, plan_count)
    }
}

/// What the role-5 city-founder branch reads besides the world: the frame
/// locals and the difficulty/rates bytes.
#[derive(Debug, Clone)]
pub struct FounderInputs {
    /// The role-5 flag `-0x150`.
    pub role5: bool,
    /// The nearest city `-0x84` (a slot, -1 none).
    pub nearest_slot: i32,
    /// The nearest city's distance `-0x178`.
    pub near_dist: i32,
    /// The busy-city flag `-0x158`.
    pub busy_city: i32,
    /// The difficulty byte `0x607658`.
    pub difficulty: u8,
    /// The civ rates bytes `0x5f68b8 + 3348*civ`.
    pub rates: [u8; 8],
}

/// What the founder branch answers and writes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RestFounder {
    /// The exit: `51b210` (the founding issued) or `5115e7` (the fall-through).
    pub stop: &'static str,
    /// Every frame local written.
    pub frame: BTreeMap<u32, u32>,
    /// The founding `0x4a3201(unit, -1, 0)`, reported.
    pub founded: bool,
}

impl WorldState {
    /// The unit AI's role-5 city-founder branch; see the module documentation.
    /// The founding is only reported.
    pub fn rest_city_founder(&self, unit: usize, inp: &FounderInputs) -> RestFounder {
        let mut out = RestFounder {
            stop: "5115e7",
            frame: BTreeMap::new(),
            founded: false,
        };
        let Some(u) = self.units.get(unit).filter(|u| u.id != 0) else {
            return out;
        };
        let me = u.owner;
        let (ux, uy) = (i32::from(u.x), i32::from(u.y));
        if !inp.role5 || inp.difficulty == 0 || inp.nearest_slot < 0 {
            return out;
        }
        let nearest = &self.cities[inp.nearest_slot as usize];
        let owner = nearest.owner as u8;
        out.frame.insert(0x134, inp.nearest_slot as u32);
        if u32::from(self.human_mask) & 1u32.wrapping_shl(u32::from(owner)) == 0 {
            return out;
        }
        if inp.busy_city != 0 || inp.near_dist <= 1 {
            return out;
        }
        if inp.rates[owner as usize & 7] <= inp.rates[me as usize & 7] {
            return out;
        }
        let site = SiteMap::from_world(self);
        // The tile's worth: the fertility, zeroed by pollution.
        let mut value = site.fertility(ux, uy, 0);
        if i32::from(site.record(ux, uy, 0)[1]) & 0x82 == 0x80 {
            value = 0;
        }
        out.frame.insert(0x14, value as u32);
        if value < 9 || 14 - inp.near_dist > value {
            return out;
        }
        // `0x4a3201(unit, -1, 0)`: the founding, reported.
        out.founded = true;
        out.stop = "51b210";
        out
    }
}

#[cfg(test)]
mod founder_tests {
    use super::*;
    use std::collections::BTreeMap;

    /// A decimal or `0x`-prefixed field.
    fn num(field: &str) -> i64 {
        match field.strip_prefix("0x") {
            Some(hex) => i64::from_str_radix(hex, 16).unwrap(),
            None => field.parse().unwrap_or_else(|_| panic!("num {field}")),
        }
    }

    /// The vector's world: 200 tiles of `improvements(2), owner, fertility,
    /// terrain`, the nearest city and the mover.
    #[allow(clippy::too_many_arguments)]
    fn build(
        base: &WorldState,
        tiles: &str,
        slot: usize,
        unit_type: i64,
        owner: i64,
        x: i64,
        y: i64,
        nearest_slot: i64,
        nearest_owner: i64,
    ) -> WorldState {
        let n = 200;
        let (mut improvements, mut owner_nib) = (vec![0u8; n], vec![0xFu8; n]);
        let mut terrain = vec![2u8; n];
        let mut founder_fertility = vec![0u8; n];
        for (i, t) in tiles.split(',').enumerate() {
            assert_eq!(t.len(), 5, "{t}");
            improvements[i] = u8::from_str_radix(&t[0..2], 16).unwrap();
            owner_nib[i] = u8::from_str_radix(&t[2..3], 16).unwrap();
            founder_fertility[i] = u8::from_str_radix(&t[3..4], 16).unwrap();
            terrain[i] = u8::from_str_radix(&t[4..5], 16).unwrap();
        }
        let landmass: Vec<u8> = terrain
            .iter()
            .map(|&t| if t == 10 { 2 } else { 1 })
            .collect();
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
            fertility: founder_fertility,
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
        w.game_flags = 0;
        let template = w.cities[0].clone();
        w.cities.clear();
        let mut dead = template.clone();
        dead.city_id = 0;
        dead.x = 0;
        dead.y = 0;
        w.cities.push(dead);
        if nearest_slot > 0 {
            while w.cities.len() < nearest_slot as usize {
                let mut pad = template.clone();
                pad.city_id = 0;
                pad.x = 0;
                pad.y = 0;
                w.cities.push(pad);
            }
            let mut city = template.clone();
            (city.x, city.y, city.owner, city.map_id, city.city_id) =
                (1, 1, nearest_owner as u16, 0, 900);
            w.cities.push(city);
        }
        let mut unit_t = w.units[0].clone();
        unit_t.id = 0;
        w.units = vec![unit_t; 16].into();
        let u = &mut w.units[slot];
        (u.type_id, u.owner, u.id) = (unit_type as u8, owner as u8, 100 + slot as u32);
        (u.x, u.y) = (x as u16, y as u16);
        w
    }

    /// The 2,000 native contexts of `tools/ai_rest_founder_check.py`, replayed.
    #[test]
    fn native_rest_founder_vectors() {
        let base = crate::boot(&crate::tests_support::synthetic_save(), 1);
        let mut seen = BTreeMap::<String, usize>::new();
        let mut found_count = 0;
        for line in include_str!("../../../docs/evidence/ai-rest-founder-vectors.txt")
            .lines()
            .filter(|l| !l.starts_with('#') && !l.is_empty())
        {
            let (case, outcome) = line.split_once(" -> ").unwrap();
            let f: Vec<&str> = case.split_whitespace().collect();
            assert_eq!(f.len(), 4, "{}", &line[..60]);
            let globals: Vec<i64> = f[0].split(',').map(num).collect();
            let rates: Vec<u8> = f[1].split(',').map(|v| num(v) as u8).collect();
            let unit: Vec<i64> = f[2].split(',').map(num).collect();
            let mut w = build(
                &base,
                f[3],
                unit[0] as usize,
                unit[1],
                unit[2],
                unit[3],
                unit[4],
                globals[2],
                globals[3],
            );
            w.human_mask = globals[6] as u8;
            let inp = FounderInputs {
                role5: globals[0] != 0,
                nearest_slot: globals[2] as i32,
                near_dist: globals[4] as i32,
                busy_city: globals[5] as i32,
                difficulty: globals[1] as u8,
                rates: rates.clone().try_into().unwrap(),
            };
            let got = w.rest_city_founder(unit[0] as usize, &inp);
            let want: Vec<&str> = outcome.split_whitespace().collect();
            assert_eq!(got.stop, want[0], "stop\n{}", &line[..160]);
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
            assert_eq!(got.frame, want_frame, "frame\n{}", &line[..160]);
            let founded = want[2] == "1";
            assert_eq!(got.founded, founded, "founded\n{}", &line[..160]);
            if founded {
                found_count += 1;
            }
            *seen.entry(got.stop.to_string()).or_default() += 1;
        }
        assert_eq!(found_count, 22, "{found_count}");
        eprintln!("{seen:?}");
    }
}

/// What the Partisan rest gate reads besides the world: the frame locals and
/// the record bytes.
#[derive(Debug, Clone)]
pub struct PartisanInputs {
    /// The unit's type local `-0x104` (the gate keeps only Partisans, 9).
    pub type_seed: i32,
    /// The record byte `+0xa`.
    pub rec_a: i32,
    /// The busy-city flag `-0x158`.
    pub busy_city: i32,
    /// The fortress mark `-0xb8`.
    pub fort: i32,
    /// The nearest city `-0x84` (a slot, -1 none).
    pub near_slot: i32,
    /// The own nearest city `-0x3c` (a slot, -1 none).
    pub own_near: i32,
    /// The record's wait counter `+0xf`, before.
    pub counter: i32,
    /// The tile's landmass local `-0xfc`.
    pub landmass: i32,
    /// The live-city count word `0x607668`, the loop's bound.
    pub city_count: i32,
}

/// What the gate answers and writes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RestPartisan {
    /// The exit: every path joins at `511e58`.
    pub stop: &'static str,
    /// Every frame local written.
    pub frame: BTreeMap<u32, u32>,
    /// The record's wait counter `+0xf`, after.
    pub counter_after: i32,
}

impl WorldState {
    /// The unit AI's rest block's Partisan gate (`0x511bc6`..`0x511e58`); see
    /// the module documentation.
    pub fn rest_partisan_gate(&self, unit: usize, inp: &PartisanInputs) -> RestPartisan {
        let mut out = RestPartisan {
            stop: "511e58",
            frame: BTreeMap::new(),
            counter_after: inp.counter,
        };
        let Some(u) = self.units.get(unit).filter(|u| u.id != 0) else {
            return out;
        };
        let mut b8 = inp.fort;
        let mut counter = inp.counter;
        // The gate keeps only Partisans with the record byte clear; every
        // other unit joins at `0x511e58` unwritten.
        if inp.type_seed == 9 && inp.rec_a == 0 {
            // The wait counter `+0xf`: busy decrements it when nonzero, an
            // unbusy unit increments it below 15.
            if inp.busy_city != 0 {
                if counter != 0 {
                    counter -= 1;
                }
            } else if counter < 15 {
                counter += 1;
            }
            out.counter_after = counter;
            if counter >= 10 {
                b8 = 0;
                out.frame.insert(0xb8, 0);
            }
            if b8 != 0 {
                // The city scan: the nearest live city of the active map on
                // the tile's landmass except the nearest city; the smallest
                // diamond distance wins, the unit's own civ's city on a tie.
                let site = SiteMap::from_world(self);
                let count = (inp.city_count.max(0) as usize).min(self.cities.len());
                let mut best = 9999i32;
                let mut best_i = -1i32;
                out.frame.insert(0x34, best as u32);
                out.frame.insert(0x160, (-1i32) as u32);
                let mut c = 0usize;
                out.frame.insert(0x134, c as u32);
                while c < count {
                    let city = &self.cities[c];
                    let skip = city.city_id == 0
                        || city.map_id != 0
                        || inp.near_slot == c as i32
                        || site.landmass(i32::from(city.x), i32::from(city.y), 0)
                            != inp.landmass as usize;
                    if !skip {
                        let d = crate::placement::diamond_distance(
                            2 * self.map.stored_w as i32,
                            !self.wraps(),
                            i32::from(city.x),
                            i32::from(city.y),
                            i32::from(u.x),
                            i32::from(u.y),
                        );
                        out.frame.insert(0x6c, d as u32);
                        let own = city.owner as u8 == u.owner;
                        if best > d || (best == d && own) {
                            best = d;
                            best_i = c as i32;
                            out.frame.insert(0x34, best as u32);
                            out.frame.insert(0x160, best_i as u32);
                        }
                    }
                    c += 1;
                    out.frame.insert(0x134, c as u32);
                }
                // The tail: with the own nearest city distinct from the
                // nearest city, a foreign nearest-other city - or none at
                // all - stops the resting.
                if inp.own_near != inp.near_slot
                    && (best_i < 0 || self.cities[best_i as usize].owner as u8 != u.owner)
                {
                    out.frame.insert(0xb8, 0);
                }
            }
        }
        out
    }
}

#[cfg(test)]
mod partisan_tests {
    //! The replay of `docs/evidence/ai-rest-partisan-vectors.txt`.
    use super::{PartisanInputs, WorldState};
    use std::collections::BTreeMap;

    fn num(field: &str) -> i64 {
        if let Some(hex) = field.strip_prefix("0x") {
            i64::from_str_radix(hex, 16).unwrap()
        } else {
            field.parse::<i64>().unwrap()
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn build(
        base: &WorldState,
        tiles: &str,
        cities: &str,
        count: i64,
        slot: usize,
        unit_type: i64,
        owner: i64,
        x: i64,
        y: i64,
    ) -> WorldState {
        let n = 200;
        let (mut improvements, mut owner_nib) = (vec![0u8; n], vec![0xFu8; n]);
        let mut terrain = vec![2u8; n];
        let mut fertility = vec![0u8; n];
        for (i, t) in tiles.split(',').enumerate() {
            assert_eq!(t.len(), 5, "{t}");
            improvements[i] = u8::from_str_radix(&t[0..2], 16).unwrap();
            owner_nib[i] = u8::from_str_radix(&t[2..3], 16).unwrap();
            fertility[i] = u8::from_str_radix(&t[3..4], 16).unwrap();
            terrain[i] = u8::from_str_radix(&t[4..5], 16).unwrap();
        }
        let landmass: Vec<u8> = terrain
            .iter()
            .map(|&t| if t == 10 { 2 } else { 1 })
            .collect();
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
            fertility,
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
        w.game_flags = 0;
        let template = w.cities[0].clone();
        w.cities.clear();
        if cities != "-" {
            for (k, c) in cities.split('+').enumerate() {
                let v: Vec<i64> = c.split(',').map(num).collect();
                assert_eq!(v.len(), 4, "{c}");
                let mut city = template.clone();
                (city.x, city.y, city.owner) = (v[0] as u16, v[1] as u16, v[2] as u16);
                city.city_id = if v[3] != 0 { 900 + k as u32 } else { 0 };
                city.map_id = 0;
                w.cities.push(city);
            }
        }
        while w.cities.len() < count.max(0) as usize {
            let mut dead = template.clone();
            dead.city_id = 0;
            dead.x = 0;
            dead.y = 0;
            w.cities.push(dead);
        }
        let mut unit_t = w.units[0].clone();
        unit_t.id = 0;
        w.units = vec![unit_t; 16].into();
        let u = &mut w.units[slot];
        (u.type_id, u.owner, u.id) = (unit_type as u8, owner as u8, 100 + slot as u32);
        (u.x, u.y) = (x as u16, y as u16);
        w
    }

    #[test]
    fn native_rest_partisan_vectors() {
        let base = crate::boot(&crate::tests_support::synthetic_save(), 1);
        let mut seen = BTreeMap::<String, usize>::new();
        let mut loop_runs = 0;
        for line in include_str!("../../../docs/evidence/ai-rest-partisan-vectors.txt")
            .lines()
            .filter(|l| !l.starts_with('#') && !l.is_empty())
        {
            let (case, outcome) = line.split_once(" -> ").unwrap();
            let f: Vec<&str> = case.split_whitespace().collect();
            assert_eq!(f.len(), 4, "{}", &line[..60]);
            let globals: Vec<i64> = f[0].split(',').map(num).collect();
            let unit: Vec<i64> = f[1].split(',').map(num).collect();
            let w = build(
                &base,
                f[3],
                f[2],
                globals[7],
                unit[0] as usize,
                unit[1],
                unit[2],
                unit[3],
                unit[4],
            );
            let inp = PartisanInputs {
                type_seed: globals[0] as i32,
                rec_a: globals[1] as i32,
                busy_city: globals[2] as i32,
                fort: globals[3] as i32,
                near_slot: globals[4] as i32,
                own_near: globals[5] as i32,
                counter: globals[6] as i32,
                landmass: globals[8] as i32,
                city_count: globals[7] as i32,
            };
            let got = w.rest_partisan_gate(unit[0] as usize, &inp);
            let want: Vec<&str> = outcome.split_whitespace().collect();
            assert_eq!(got.stop, want[0], "stop\n{}", &line[..160]);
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
            assert_eq!(got.frame, want_frame, "frame\n{}", &line[..160]);
            assert_eq!(
                got.counter_after,
                want[2].parse::<i32>().unwrap(),
                "counter\n{}",
                &line[..160]
            );
            if got.frame.contains_key(&0x134) {
                loop_runs += 1;
            }
            *seen.entry(got.stop.to_string()).or_default() += 1;
        }
        assert_eq!(loop_runs, 298, "{loop_runs}");
        assert_eq!(seen.get("511e58"), Some(&2000), "{seen:?}");
        eprintln!("{seen:?} loop runs {loop_runs}");
    }
}

/// What the foreign-claim rest exception reads besides the world: the frame
/// locals and the pair counter, which the engine does not host (`0x5f68f0`
/// is not world state).
#[derive(Debug, Clone)]
pub struct ClaimInputs {
    /// The fortress mark `-0xb8`.
    pub fort: i32,
    /// The own nearest city's distance `-0x38`.
    pub own_dist: i32,
    /// The signed pair-counter byte `0x5f68f0[me][claim]`.
    pub pair_counter: i32,
}

/// What the block answers and writes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RestClaim {
    /// The exit: `512067` (the rest block ends) or `511f4c` (the gates).
    pub stop: &'static str,
    /// Every frame local written.
    pub frame: BTreeMap<u32, u32>,
}

impl WorldState {
    /// The unit AI's rest block's foreign-claim rest exception
    /// (`0x511e58`..`0x511f4c`); see the module documentation.
    pub fn rest_claim_exception(&self, unit: usize, inp: &ClaimInputs) -> RestClaim {
        let mut out = RestClaim {
            stop: "511f4c",
            frame: BTreeMap::new(),
        };
        let Some(u) = self.units.get(unit).filter(|u| u.id != 0) else {
            return out;
        };
        if inp.fort == 0 {
            out.stop = "512067";
            return out;
        }
        let claim = self.tile_claim(i32::from(u.x), i32::from(u.y));
        out.frame.insert(0xc8, claim as u32);
        if claim <= 0 || claim == i32::from(u.owner) {
            out.stop = "512067";
            return out;
        }
        let me = usize::from(u.owner) & 7;
        let word = self.diplomacy[me][claim as usize & 7];
        if word & 0x4 != 0 {
            let rep = i32::from(self.ai_state.reputation[claim as usize & 7]);
            if rep - inp.pair_counter <= 6 && (word & 0x8 != 0 || inp.own_dist >= 3) {
                out.stop = "512067";
            }
        }
        out
    }
}

#[cfg(test)]
mod claim_tests {
    //! The replay of `docs/evidence/ai-rest-claim-vectors.txt`.
    use super::{ClaimInputs, WorldState};
    use std::collections::BTreeMap;

    fn num(field: &str) -> i64 {
        if let Some(hex) = field.strip_prefix("0x") {
            i64::from_str_radix(hex, 16).unwrap()
        } else {
            field.parse::<i64>().unwrap()
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn build(
        base: &WorldState,
        tiles: &str,
        claim: i64,
        reps: &[i64],
        word: u32,
        me: i64,
        slot: usize,
        unit_type: i64,
        owner: i64,
        x: i64,
        y: i64,
    ) -> WorldState {
        let n = 200;
        let (mut improvements, mut owner_nib) = (vec![0u8; n], vec![0xFu8; n]);
        let mut terrain = vec![2u8; n];
        let mut fertility = vec![0u8; n];
        for (i, t) in tiles.split(',').enumerate() {
            assert_eq!(t.len(), 5, "{t}");
            improvements[i] = u8::from_str_radix(&t[0..2], 16).unwrap();
            owner_nib[i] = u8::from_str_radix(&t[2..3], 16).unwrap();
            fertility[i] = u8::from_str_radix(&t[3..4], 16).unwrap();
            terrain[i] = u8::from_str_radix(&t[4..5], 16).unwrap();
        }
        // The block reads the claim of the mover's tile only; a uniform
        // claim is indistinguishable here.
        let claims = vec![claim as u8; n];
        let landmass: Vec<u8> = terrain
            .iter()
            .map(|&t| if t == 10 { 2 } else { 1 })
            .collect();
        let mut w = base.clone();
        w.map = crate::MapState {
            stored_w: 10,
            stored_h: 20,
            terrain,
            landmass,
            landmass_values: vec![0; 256],
            landmass_sizes: Vec::new(),
            fertile_land: Vec::new(),
            site_bits: claims,
            fertility,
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
        w.game_flags = 0;
        for (k, r) in reps.iter().enumerate() {
            w.ai_state.reputation[1 + k] = *r as u8;
        }
        w.diplomacy[me as usize & 7][claim as usize & 7] = word;
        let mut unit_t = w.units[0].clone();
        unit_t.id = 0;
        w.units = vec![unit_t; 16].into();
        let u = &mut w.units[slot];
        (u.type_id, u.owner, u.id) = (unit_type as u8, owner as u8, 100 + slot as u32);
        (u.x, u.y) = (x as u16, y as u16);
        w
    }

    #[test]
    fn native_rest_claim_vectors() {
        let base = crate::boot(&crate::tests_support::synthetic_save(), 1);
        let mut seen = BTreeMap::<String, usize>::new();
        let mut left_count = 0;
        for line in include_str!("../../../docs/evidence/ai-rest-claim-vectors.txt")
            .lines()
            .filter(|l| !l.starts_with('#') && !l.is_empty())
        {
            let (case, outcome) = line.split_once(" -> ").unwrap();
            let f: Vec<&str> = case.split_whitespace().collect();
            assert_eq!(f.len(), 4, "{}", &line[..60]);
            let globals: Vec<i64> = f[0].split(',').map(num).collect();
            let reps: Vec<i64> = f[1].split('+').map(num).collect();
            let unit: Vec<i64> = f[2].split(',').map(num).collect();
            let word = globals[5] as u32;
            let w = build(
                &base,
                f[3],
                globals[3],
                &reps,
                word,
                globals[1],
                unit[0] as usize,
                unit[1],
                unit[2],
                unit[3],
                unit[4],
            );
            let inp = ClaimInputs {
                fort: globals[0] as i32,
                own_dist: globals[2] as i32,
                pair_counter: globals[4] as i32,
            };
            let got = w.rest_claim_exception(unit[0] as usize, &inp);
            let want: Vec<&str> = outcome.split_whitespace().collect();
            assert_eq!(got.stop, want[0], "stop\n{}", &line[..160]);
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
            assert_eq!(got.frame, want_frame, "frame\n{}", &line[..160]);
            if got.stop == "512067" {
                left_count += 1;
            }
            *seen.entry(got.stop.to_string()).or_default() += 1;
        }
        assert_eq!(left_count, 1274, "{left_count}");
        eprintln!("{seen:?}");
    }
}

/// What the settle/gates tail reads besides the world: the frame locals.
#[derive(Debug, Clone)]
pub struct GateInputs {
    /// The settle flag `-0xe0` (1 settles, 0 runs the gates, else leaves).
    pub settle: i32,
    /// The busy-city flag `-0x158`.
    pub busy_city: i32,
}

/// What the tail answers and writes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RestGates {
    /// The exit: `51b1fc` (the settle hold), `51b1f7` (the wake) or
    /// `512067` (the rest block ends).
    pub stop: &'static str,
    /// Every frame local written.
    pub frame: BTreeMap<u32, u32>,
    /// The mission byte `+0xe` the block writes (`Some(0x46)` on the settle
    /// path). The engine does not host the AI's mission byte, so the write
    /// is reported, like the partisan gate's counter.
    pub hold_write: Option<u8>,
}

/// The unit's until-advance byte (`0x5f4708 + 40*type`) as the rules loader
/// writes it: `nil` is -1, `no` -2, an advance its slot, an unknown name -3.
pub(crate) fn until_advance(rules: &Rules, t: usize) -> i32 {
    match rules.unit_until_raw(t) {
        None => -1,
        Some(s) => match s.trim() {
            "nil" => -1,
            "no" => -2,
            raw => rules.advance_slot(raw).map_or(-3, |k| k as i32),
        },
    }
}

impl WorldState {
    /// The unit AI's rest block's settle/gates tail (`0x511f4c`..`0x512067`);
    /// see the module documentation.
    pub fn rest_block_gates(&self, rules: &Rules, unit: usize, inp: &GateInputs) -> RestGates {
        let mut out = RestGates {
            stop: "512067",
            frame: BTreeMap::new(),
            hold_write: None,
        };
        let Some(u) = self.units.get(unit).filter(|u| u.id != 0) else {
            return out;
        };
        let mut f8c = 0i32;
        if inp.settle == 1 {
            // More than one role-1 unit in the stack keeps a running go-to;
            // otherwise the unit settles here (mission byte 0x46) and the
            // unit AI ends.
            if self.stack_role_count(rules, unit as i32, 1) > 1 && u.orders == GOTO_ORDERS {
                return out;
            }
            out.hold_write = Some(0x46);
            out.frame.insert(0x8c, 1);
            out.stop = "51b1fc";
            return out;
        }
        if inp.settle != 0 {
            return out;
        }
        if inp.busy_city != 0 {
            f8c = 1;
            out.frame.insert(0x8c, 1);
        }
        // A lone unit whose type's until advance is known by anyone wakes.
        if self.stack_sum(rules, unit as i32, 2) == 1 {
            let b = until_advance(rules, usize::from(u.type_id));
            if b >= 0 {
                let known = (0..8usize)
                    .any(|civ| self.techs[civ][b as usize / 8] >> (b as usize % 8) & 1 != 0);
                if known {
                    f8c = 1;
                    out.frame.insert(0x8c, 1);
                }
            }
        }
        if f8c != 0 {
            out.stop = "51b1f7";
        }
        out
    }
}

/// What the healing/defence block reads besides the world: the frame locals
/// the prologue and the rest block left, the unit's word `+6` and the active
/// map's initial `0x6673f4` value.
#[derive(Debug, Clone)]
pub struct HealInputs {
    /// The own-nearest-city distance `-0x38`.
    pub own_dist: i32,
    /// The effective role `-0xe0`.
    pub role: i32,
    /// The own nearest city `-0x3c` (a slot, -1 none).
    pub own_slot: i32,
    /// The civ's landmass counter `-0xf4`.
    pub counter: i32,
    /// The type-role-5 flag `-0x154`.
    pub type_role5: i32,
    /// The leftover flag `-0x44` (set by part B's damaged unit in a city).
    pub flag44: i32,
    /// The leftover flag `-0x8c`.
    pub flag8c: i32,
    /// The leftover flag `-0x12c` (set by part F's land unit in an own city).
    pub flag12c: i32,
    /// The mover's record word `+6` (only bit `0x100` is read here; the
    /// veteran bit `0x2000` comes from the world's units).
    pub word6: u16,
    /// The civ's city-count word `0x5f6910 + 3348*me`.
    pub civ_city_count: i32,
    /// The global `0x6673f4` on entry.
    pub enemy: i32,
}

/// What the healing/defence block answers and writes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RestHeal {
    /// The exit: `51b1de` (mission 0x46 and home set), `51b1e3` (attack at
    /// least defence), `51b1d9` (left through the gate) or `5125a8` (the
    /// next block).
    pub stop: &'static str,
    /// Every frame local written (final values).
    pub frame: BTreeMap<u32, u32>,
    /// The mission byte `+0xe` (`Some(0x46)` on the action path). The engine
    /// does not host the AI's mission byte, so the write is reported.
    pub mission_write: Option<u8>,
    /// The global `0x6673f4` afterwards.
    pub enemy: i32,
    /// The AI notes `0x4796d0` (`me:x:y:d:e:map`), recorded as calls.
    pub notes: Vec<String>,
}

impl WorldState {
    /// `0x42fe9b`: the live city on a tile whose byte `+1` holds the city flag
    /// (`0x57042e`: `& 0xc2 == 2`) and whose owner nibble is not none
    /// (`0x570169`), else none. The engine's city list alone does not check
    /// those tile bytes.
    pub(crate) fn original_city_at(&self, x: u16, y: u16) -> Option<usize> {
        let i = self.map.stored_index(x, y)?;
        if self.map.improvements[i] & 0xC2 != 2 || self.map.owner[i] == 0x0F {
            return None;
        }
        self.city_at(x, y)
    }

    /// The `0x53f67a(unit, 0, -1)` defence rating of a stack candidate: the
    /// terrain/fortify/fortress/walls-or-wonder-6 defence strength with the
    /// city tile flag of `0x42fe9b`.
    fn heal_defense_rating(&self, rules: &Rules, v: &crate::Unit) -> i32 {
        let t = usize::from(v.type_id);
        let tile = self.map.stored_index(v.x, v.y);
        let terrain = tile.map_or(0, |i| self.map.ground(i));
        let river = self
            .map
            .stored_index(v.x, v.y)
            .is_some_and(|i| self.map.river[i]);
        let city_slot = self.original_city_at(v.x, v.y);
        let input = crate::combat::DefenseInput {
            defense: rules.unit_defense(t).unwrap_or(0) as u8,
            flags: rules.unit_flags(t).unwrap_or(0),
            domain: rules.unit_domain(t).unwrap_or(0),
            veteran: v.veteran,
            terrain_defense: rules.terrain_defense(terrain).unwrap_or(2) as u8,
            river,
            fortified: v.orders == 2,
            fortress: self
                .map
                .stored_index(v.x, v.y)
                .is_some_and(|i| self.map.improvements[i] & 0x42 == 0x40),
            in_city: city_slot.is_some(),
            city_walls_or_great_wall: self.has_active_wonder(rules, v.owner, 6)
                || city_slot.is_some_and(|i| self.cities.get(i).is_some_and(|c| c.has_building(8))),
            attacker: None,
        };
        crate::combat::defense_strength(&input, &self.defense_multipliers(rules))
    }

    /// `0x53fa30(unit, -1)`: the defender choice over the unit's stack with no
    /// attacker — the `0x53f67a` rating (terrain, fortify, fortress, walls or
    /// wonder 6), persistent damage when the game flag is set, +1 for the
    /// pikemen and AEGIS flags, halved for a sea unit in a city, and the last
    /// tie wins. Land units on an ocean tile are skipped.
    fn defender_choice_alone(&self, rules: &Rules, unit: usize) -> i32 {
        let u = &self.units[unit];
        let ocean = self.map.terrain_at(u.x, u.y) == Some(crate::movement::OCEAN_TERRAIN);
        let in_city = self.original_city_at(u.x, u.y).is_some();
        let mut best = 0i32;
        let mut chosen = unit as i32;
        for cand in self.stack_chain(unit) {
            let v = &self.units[cand];
            let t = usize::from(v.type_id);
            let domain = rules.unit_domain(t).unwrap_or(0);
            if ocean && domain == 0 {
                continue;
            }
            let mut rating = self.heal_defense_rating(rules, v);
            if self.game_flags & crate::combat::GAME_FLAG_PERSISTENT_DAMAGE != 0 {
                let max = i32::from(rules.unit_hits(t).unwrap_or(0) as u8 as i8) * 10;
                let remaining = (max - i32::from(v.damage)).max(0);
                if max > 0 {
                    rating = (remaining * rating) / max;
                }
            }
            let flags = rules.unit_flags(t).unwrap_or(0);
            if flags & crate::combat::FLAG_PIKEMEN != 0 {
                rating += 1;
            }
            if flags & crate::combat::FLAG_AEGIS != 0 {
                rating += 1;
            }
            if domain == 2 && in_city {
                rating >>= 1;
            }
            if rating >= best {
                best = rating;
                chosen = cand as i32;
            }
        }
        chosen
    }

    /// The unit AI's healing/defence block (`0x512067`..`0x5125a8`); see the
    /// module documentation and `tools/ai_rest_heal_check.py`.
    pub fn rest_heal_defence(&mut self, rules: &Rules, unit: usize, inp: &HealInputs) -> RestHeal {
        fn put(f: &mut BTreeMap<u32, u32>, off: u32, v: i64) {
            f.insert(off, v as i32 as u32);
        }
        let mut out = RestHeal {
            stop: "5125a8",
            frame: BTreeMap::new(),
            mission_write: None,
            enemy: inp.enemy,
            notes: Vec::new(),
        };
        let Some(u) = self.units.get(unit).filter(|u| u.id != 0) else {
            return out;
        };
        let me = usize::from(u.owner & 0x0F) & 7;
        let (ux, uy) = (i32::from(u.x), i32::from(u.y));
        let type_id = usize::from(u.type_id);
        let city_has = |slot: i32, n: usize| -> bool {
            slot >= 0
                && self
                    .cities
                    .get(slot as usize)
                    .is_some_and(|c| c.has_building(n))
        };
        let mut flag44 = inp.flag44;
        let set44 = |f: &mut BTreeMap<u32, u32>, flag: &mut i32| {
            *flag = 1;
            put(f, 0x44, 1);
        };
        let mut requested = 0i32;
        if inp.own_dist == 0 {
            let ac = self.stack_role_count(rules, unit as i32, 1);
            put(&mut out.frame, 0xac, i64::from(ac));
            if inp.role == 4 || (inp.role == 1 && ac > 1) {
                // The garrison search loop (`-0x15c` stays 0 here).
                put(&mut out.frame, 0x15c, 0);
                out.enemy = self.adjacent_enemy((ux, uy), me);
                let mut divisor = if out.enemy >= 0 { 3 } else { 4 };
                let palace = city_has(inp.own_slot, 1);
                if palace {
                    divisor -= 1;
                } else if inp.counter == 5 {
                    divisor += 1;
                }
                put(&mut out.frame, 0x2c, i64::from(divisor));
                let size = if inp.own_slot >= 0 {
                    self.cities
                        .get(inp.own_slot as usize)
                        .map_or(0, |c| i32::from(c.size as u8 as i8))
                } else {
                    0
                };
                requested = size / divisor + 1;
                put(&mut out.frame, 0x11c, i64::from(requested));
                if palace {
                    let mut c8 = 1;
                    if size >= 4 {
                        c8 = 2;
                    }
                    if inp.civ_city_count >= 8 {
                        c8 = 3;
                    }
                    if inp.civ_city_count >= 12 {
                        c8 = 4;
                    }
                    put(&mut out.frame, 0xc8, i64::from(c8));
                    if c8 > requested {
                        requested = c8;
                    }
                    put(&mut out.frame, 0x11c, i64::from(requested));
                }
            }
            if inp.role == 1 {
                if ac > 1 {
                    let chosen = self.defender_choice_alone(rules, unit);
                    put(&mut out.frame, 0x98, i64::from(chosen));
                    if chosen == unit as i32 {
                        set44(&mut out.frame, &mut flag44);
                    } else if requested > ac {
                        out.notes.push(format!("{me}:{ux}:{uy}:1:3:0"));
                        set44(&mut out.frame, &mut flag44);
                    } else if requested >= ac {
                        set44(&mut out.frame, &mut flag44);
                    } else {
                        // `0x5122e5`: fortify, re-choose, then clear orders.
                        let old_orders = self.units[unit].orders;
                        put(&mut out.frame, 0xc8, i64::from(old_orders as i8));
                        self.units[unit].orders = 2;
                        // The second choice's answer stays in `eax` (it is
                        // compared with the unit); `-0x98` keeps the first.
                        let chosen2 = self.defender_choice_alone(rules, unit);
                        let mut periodic = true;
                        if chosen2 == unit as i32 {
                            let mode4 = self.stack_sum(rules, unit as i32, 4);
                            self.units[unit].orders = old_orders;
                            if mode4 <= requested {
                                set44(&mut out.frame, &mut flag44);
                                periodic = false;
                            }
                        } else {
                            self.units[unit].orders = old_orders;
                        }
                        if periodic
                            && ((i32::from(self.turn) + unit as i32) & 7) == 0
                            && matches!(old_orders, 1..=3)
                        {
                            self.units[unit].orders = 0xff;
                        }
                    }
                } else {
                    set44(&mut out.frame, &mut flag44);
                }
            } else {
                // `0x5123f8`: the non-role-1 branch.
                if self.stack_sum(rules, unit as i32, 2) <= 1 {
                    out.notes.push(format!("{me}:{ux}:{uy}:1:5:0"));
                    if inp.type_role5 == 0 {
                        set44(&mut out.frame, &mut flag44);
                    } else {
                        out.enemy = self.adjacent_enemy((ux, uy), me);
                        if out.enemy >= 0 {
                            set44(&mut out.frame, &mut flag44);
                        }
                    }
                }
            }
        }
        if flag44 != 0 {
            // `0x512478`: the action block.
            let mut def = i32::from(rules.unit_defense(type_id).unwrap_or(0) as u8 as i8);
            if city_has(inp.own_slot, 8) {
                def <<= 1;
            } else if inp.word6 & 0x100 != 0 {
                def = def * 3 / 2;
            }
            put(&mut out.frame, 0xc8, i64::from(def));
            let atk = i32::from(rules.unit_attack(type_id).unwrap_or(0) as u8 as i8);
            if atk < def {
                out.mission_write = Some(0x46);
                self.units[unit].home = inp.own_slot as u16;
                put(&mut out.frame, 0x12c, 0);
                put(&mut out.frame, 0xc4, 8);
                out.stop = "51b1de";
            } else {
                put(&mut out.frame, 0x8c, 1);
                out.stop = "51b1e3";
            }
            return out;
        }
        // `0x51257a`: the gate tail.
        let mut f8c = inp.flag8c;
        if inp.flag12c != 0 {
            f8c = 1;
            put(&mut out.frame, 0x8c, 1);
        }
        if f8c != 0 {
            out.stop = "51b1d9";
        }
        out
    }
}

#[cfg(test)]
mod gates_tests {
    //! The replay of `docs/evidence/ai-rest-gates-vectors.txt`.
    use super::{GateInputs, WorldState};
    use std::collections::BTreeMap;

    fn num(field: &str) -> i64 {
        if let Some(hex) = field.strip_prefix("0x") {
            i64::from_str_radix(hex, 16).unwrap()
        } else {
            field.parse::<i64>().unwrap()
        }
    }

    /// The rules text: one `@UNITS` row per id with the vector's until token
    /// on the mover's type and the role flag on every type, plus a three-row
    /// `@CIVILIZE` whose comments name advances 0..2 (the short-section
    /// matcher of `Rules::advance_slot`).
    fn build_rules(until_type: i64, until: i64, role: i64) -> tot_kit::Rules {
        let token = match until {
            -2 => "no",
            0 => "adv0",
            1 => "adv1",
            2 => "adv2",
            _ => "nil",
        };
        let mut text = String::from("@UNITS\n");
        for id in 0..48i64 {
            let field1 = if id == until_type { token } else { "nil" };
            text +=
                &format!("Unit{id},{field1},0,1,0,1a,1d,1h,1f,1,0,{role},nil,000000000000000\n");
        }
        text += "\n@CIVILIZE\n";
        for k in 0..3 {
            text += &format!("Advance{k},0,0,0,0,0 ; adv{k}\n");
        }
        text += "\n";
        tot_kit::parse_rules(&text)
    }

    #[allow(clippy::too_many_arguments)]
    fn build(
        base: &WorldState,
        tiles: &str,
        placed: &str,
        until: i64,
        knowers: i64,
        orders: i64,
        slot: usize,
        unit_type: i64,
        owner: i64,
        x: i64,
        y: i64,
    ) -> WorldState {
        let n = 200;
        let (mut improvements, mut owner_nib) = (vec![0u8; n], vec![0xFu8; n]);
        let mut terrain = vec![2u8; n];
        let mut fertility = vec![0u8; n];
        for (i, t) in tiles.split(',').enumerate() {
            assert_eq!(t.len(), 5, "{t}");
            improvements[i] = u8::from_str_radix(&t[0..2], 16).unwrap();
            owner_nib[i] = u8::from_str_radix(&t[2..3], 16).unwrap();
            fertility[i] = u8::from_str_radix(&t[3..4], 16).unwrap();
            terrain[i] = u8::from_str_radix(&t[4..5], 16).unwrap();
        }
        let landmass: Vec<u8> = terrain
            .iter()
            .map(|&t| if t == 10 { 2 } else { 1 })
            .collect();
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
            fertility,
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
        w.game_flags = 0;
        let mut unit_t = w.units[0].clone();
        unit_t.id = 0;
        w.units = vec![unit_t; 16].into();
        for (k, c) in placed.split('+').enumerate() {
            if placed == "-" {
                break;
            }
            let v: Vec<i64> = c.split(',').map(num).collect();
            assert_eq!(v.len(), 5, "{c}");
            let u = &mut w.units[v[0] as usize];
            (u.type_id, u.owner, u.id) = (v[4] as u8, v[1] as u8, 200 + k as u32);
            (u.x, u.y) = (v[2] as u16, v[3] as u16);
        }
        let u = &mut w.units[slot];
        (u.type_id, u.owner, u.id) = (unit_type as u8, owner as u8, 100 + slot as u32);
        (u.x, u.y) = (x as u16, y as u16);
        u.orders = orders as u8;
        // The knowers mask byte: translate it into the civs' tech bits.
        if until >= 0 {
            for civ in 0..8usize {
                if knowers & (1 << civ) != 0 {
                    w.techs[civ][until as usize / 8] |= 1 << (until as usize % 8);
                }
            }
        }
        w
    }

    #[test]
    fn native_rest_gates_vectors() {
        let base = crate::boot(&crate::tests_support::synthetic_save(), 1);
        let mut seen = BTreeMap::<String, usize>::new();
        let mut hold_count = 0;
        let mut wake_count = 0;
        for line in include_str!("../../../docs/evidence/ai-rest-gates-vectors.txt")
            .lines()
            .filter(|l| !l.starts_with('#') && !l.is_empty())
        {
            let (case, outcome) = line.split_once(" -> ").unwrap();
            let f: Vec<&str> = case.split_whitespace().collect();
            assert_eq!(f.len(), 4, "{}", &line[..60]);
            let globals: Vec<i64> = f[0].split(',').map(num).collect();
            let unit: Vec<i64> = f[2].split(',').map(num).collect();
            let role = globals[6];
            let rules = build_rules(unit[1], globals[3], role);
            let w = build(
                &base,
                f[3],
                f[1],
                globals[3],
                globals[4],
                globals[2],
                unit[0] as usize,
                unit[1],
                unit[2],
                unit[3],
                unit[4],
            );
            let inp = GateInputs {
                settle: globals[0] as i32,
                busy_city: globals[1] as i32,
            };
            let got = w.rest_block_gates(&rules, unit[0] as usize, &inp);
            let want: Vec<&str> = outcome.split_whitespace().collect();
            assert_eq!(got.stop, want[0], "stop\n{}", &line[..160]);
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
            assert_eq!(got.frame, want_frame, "frame\n{}", &line[..160]);
            assert_eq!(
                got.hold_write.map(i32::from).unwrap_or(0),
                want[2].parse::<i32>().unwrap(),
                "hold\n{}",
                &line[..160]
            );
            if got.hold_write == Some(0x46) {
                hold_count += 1;
            }
            if got.stop == "51b1f7" {
                wake_count += 1;
            }
            *seen.entry(got.stop.to_string()).or_default() += 1;
        }
        assert_eq!(hold_count, 648, "{hold_count}");
        assert_eq!(wake_count, 386, "{wake_count}");
        eprintln!("{seen:?}");
    }
}

#[cfg(test)]
mod heal_tests {
    //! The replay of `docs/evidence/ai-rest-heal-vectors.txt`.
    use super::{HealInputs, WorldState};
    use std::collections::BTreeMap;

    fn num(field: &str) -> i64 {
        if let Some(hex) = field.strip_prefix("0x") {
            i64::from_str_radix(hex, 16).unwrap()
        } else {
            field.parse::<i64>().unwrap()
        }
    }

    fn rules_of(types: &str) -> tot_kit::Rules {
        let mut rows: BTreeMap<i64, (i64, i64, i64, i64, i64, i64)> = BTreeMap::new();
        for t in types.split('+') {
            let v: Vec<i64> = t.split(',').map(num).collect();
            assert_eq!(v.len(), 7, "{t}");
            rows.insert(v[0], (v[1], v[2], v[3], v[4], v[5], v[6]));
        }
        let mut text = String::from("@COSMIC\n3 ; Road movement multiplier\n\n@UNITS\n");
        let mut advanced = String::from("@UNITS_ADVANCED\n");
        for id in 0..50i64 {
            let (dom, atk, dfn, hp, flags, role) =
                rows.get(&id).copied().unwrap_or((0, 1, 1, 1, 0, 0));
            let bits: String = (0..15)
                .rev()
                .map(|b| if flags & (1 << b) != 0 { '1' } else { '0' })
                .collect();
            text +=
                &format!("Unit{id},nil,{dom},1,1,{atk}a,{dfn}d,{hp}h,1f,1,0,{role},nil,{bits}\n");
            advanced += "11111111,0,0,0,0,0,00000000\n";
        }
        text += "\n@TERRAIN\n";
        for def in [2, 2, 2, 3, 4, 6, 2, 2, 3, 3, 2] {
            text += &format!("T,1,{def},0,0,0,no,0,0,0,no,0,0,0,no,no\n");
        }
        text += "\n";
        text += &advanced;
        tot_kit::parse_rules(&text)
    }

    #[allow(clippy::too_many_arguments)]
    fn build(
        base: &WorldState,
        globals: &[i64; 13],
        cities: &str,
        units: &str,
        tiles: &str,
        words: &str,
    ) -> WorldState {
        let n = 200;
        let (mut improvements, mut owner_nib) = (vec![0u8; n], vec![0xFu8; n]);
        let mut terrain = vec![2u8; n];
        let mut river = vec![false; n];
        for (i, t) in tiles.split(',').enumerate() {
            assert_eq!(t.len(), 5, "{t}");
            improvements[i] = u8::from_str_radix(&t[0..2], 16).unwrap();
            owner_nib[i] = u8::from_str_radix(&t[2..3], 16).unwrap();
            terrain[i] = u8::from_str_radix(&t[3..4], 16).unwrap();
            river[i] = &t[4..5] != "0";
        }
        let landmass: Vec<u8> = terrain
            .iter()
            .map(|&t| if t == 10 { 2 } else { 1 })
            .collect();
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
            river,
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
        w.game_flags = crate::combat::GAME_FLAG_PERSISTENT_DAMAGE;
        w.turn = globals[9] as i16;
        for (k, v) in words.split(',').enumerate() {
            w.diplomacy[globals[12] as usize & 7][k] = u32::from_str_radix(v, 16).unwrap();
        }
        // Cities: slot 0 dead, live cities from slot 1.
        let template = w.cities[0].clone();
        w.cities.clear();
        let mut dead = template.clone();
        dead.city_id = 0;
        dead.owner = 0;
        dead.size = 0;
        dead.buildings = [0; 5];
        w.cities.push(dead);
        if cities != "-" {
            for (i, c) in cities.split('+').enumerate() {
                let v: Vec<i64> = c.split(',').map(num).collect();
                assert_eq!(v.len(), 5, "{c}");
                let mut city = template.clone();
                (city.x, city.y, city.owner, city.map_id, city.city_id) =
                    (v[0] as u16, v[1] as u16, v[2] as u16, 0, 901 + i as u32);
                city.size = v[3] as u16;
                let mask = v[4] as u64;
                for k in 0..5 {
                    city.buildings[k] = ((mask >> (8 * k)) & 0xFF) as u8;
                }
                w.cities.push(city);
            }
        }
        w.wonders[6] = globals[11] as i16;
        // Units.
        let mut unit = w.units[0].clone();
        unit.id = 0;
        w.units = vec![unit; 16].into();
        for u in units.split('+') {
            let v: Vec<i64> = u.split(',').map(num).collect();
            assert_eq!(v.len(), 11, "{u}");
            let slot = v[0] as usize;
            let rec = &mut w.units[slot];
            (rec.type_id, rec.owner, rec.id) = (v[1] as u8, v[2] as u8, 100 + slot as u32);
            (rec.x, rec.y) = (v[3] as u16, v[4] as u16);
            rec.stack_pos = v[5] as u16;
            rec.veteran = v[6] & 0x2000 != 0;
            rec.orders = v[7] as u8;
            rec.damage = v[8] as u8;
            rec.home = crate::home_of_byte(v[9] as u8);
        }
        w
    }

    #[test]
    fn native_rest_heal_vectors() {
        let base = crate::boot(&crate::tests_support::synthetic_save(), 1);
        let mut seen = BTreeMap::<String, usize>::new();
        let mut mission_count = 0;
        let mut note_count = 0;
        for line in include_str!("../../../docs/evidence/ai-rest-heal-vectors.txt")
            .lines()
            .filter(|l| !l.starts_with('#') && !l.is_empty())
        {
            let (case, outcome) = line.split_once(" -> ").unwrap();
            let f: Vec<&str> = case.split_whitespace().collect();
            assert_eq!(f.len(), 6, "{}", &line[..60]);
            let g: Vec<i64> = f[0].split(',').map(num).collect();
            assert_eq!(g.len(), 13, "{}", &line[0..60.min(line.len())]);
            let globals: [i64; 13] = g.try_into().unwrap();
            let rules = rules_of(f[2]);
            let w = build(&base, &globals, f[1], f[3], f[4], f[5]);
            let u: Vec<i64> = f[3]
                .split('+')
                .next()
                .unwrap()
                .split(',')
                .map(num)
                .collect();
            let mover = u[0] as usize;
            let inp = HealInputs {
                own_dist: globals[0] as i32,
                role: globals[1] as i32,
                own_slot: globals[2] as i32,
                counter: globals[3] as i32,
                type_role5: globals[4] as i32,
                flag44: globals[5] as i32,
                flag8c: globals[6] as i32,
                flag12c: globals[7] as i32,
                word6: u[6] as u16,
                civ_city_count: globals[8] as i32,
                enemy: globals[10] as i32,
            };
            let initial_mission = u[10] as u8;
            let mut w = w;
            let got = w.rest_heal_defence(&rules, mover, &inp);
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
            let after: Vec<i64> = want[2].split(',').map(num).collect();
            assert_eq!(
                i64::from(w.units[mover].orders),
                after[0],
                "orders\n{}",
                short
            );
            // The original wrote a byte.
            assert_eq!(
                i64::from(w.units[mover].home as u8),
                after[1],
                "home\n{}",
                short
            );
            let mission = match got.mission_write {
                Some(b) => i64::from(b),
                None => i64::from(initial_mission),
            };
            assert_eq!(mission, after[2], "mission\n{}", short);
            assert_eq!(
                i64::from(got.enemy),
                want[3].parse::<i64>().unwrap(),
                "enemy\n{}",
                short
            );
            let want_notes = want[4];
            let got_notes = if got.notes.is_empty() {
                "-".to_string()
            } else {
                got.notes.join("+")
            };
            assert_eq!(got_notes, want_notes, "notes\n{}", short);
            if got.mission_write == Some(0x46) {
                mission_count += 1;
            }
            note_count += got.notes.len();
            *seen.entry(got.stop.to_string()).or_default() += 1;
        }
        assert_eq!(mission_count, 874, "{mission_count}");
        assert_eq!(note_count, 90, "{note_count}");
        assert_eq!(seen.get("51b1de"), Some(&874));
        assert_eq!(seen.get("51b1e3"), Some(&198));
        assert_eq!(seen.get("51b1d9"), Some(&529));
        assert_eq!(seen.get("5125a8"), Some(&399));
        eprintln!("{seen:?}");
    }
}
