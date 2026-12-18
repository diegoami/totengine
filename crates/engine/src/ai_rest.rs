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

use crate::site::SiteMap;
use crate::WorldState;
use std::collections::BTreeMap;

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
        };
        let mut unit_t = w.units[0].clone();
        unit_t.id = 0;
        w.units = vec![unit_t; 16];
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
