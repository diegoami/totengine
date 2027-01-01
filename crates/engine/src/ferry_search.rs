//! The original AI's search for the own port city to ferry to (#114): `0x50ee31` from `0x512950` to
//! `0x512dba`, from the unpatched `civ2.bak` routine executed by `tools/ferry_search_check.py`
//! (`docs/evidence/ferry-search*`, evidence README §Ferrying port search).
//!
//! The loop visits the city table in slot order and keeps the **own** cities of the active map that
//! are ports for this unit; each is scored and the **lowest** score wins:
//!
//! 1. the city flag `0x80` (record `+6`) is required; with flag `0x200` the unit's byte `+0xf` must be
//!    `-1 - (city & 0x3f)`;
//! 2. the city shares water with the unit: [`WorldState::cities_share_water`] with the unit's own nearest city when
//!    that one is at distance 0, else [`WorldState::touches_water`] for the unit's landmass;
//! 3. the landmass wants (`0x5f6a70[civ][landmass]` against [`crate::ferry_helpers::landmass_city_weight`] of the city
//!    count `0x5f6e70`): when the word is below the weight and the counter `0x5f7270` is not 4, the byte `0x5f7070` must
//!    be set (it also marks the answer `-0x140 = 1`), else the city is skipped;
//! 4. the score is the distance (`0x566dad`), plus 16 when the stack on the city tile holds more role-4 units
//!    ([`WorldState::stack_role_count`]) than 1 (0 at distance 0), plus 16 when the counter is not 4 and
//!    `0x5f7170` is set, else minus a quarter of the word `0x5f6c70`.
//!
//! Each time the best score drops the unit gets the go-to orders `0x505b1f(unit, 0x33, x, y)`. The five tables
//! per civ and landmass ([`FerryTables`]) and the unit's byte `+0xf` are inputs: the engine models none of them.
//! The fast-path global `0x5de648` of `0x5691ed` is 0 here.

use crate::coast_goto::GOTO_ORDERS;
use crate::ferry_helpers::landmass_city_weight;
use crate::site::SiteMap;
use crate::WorldState;
use std::collections::BTreeMap;
use tot_kit::Rules;

/// The per-civ, per-landmass tables the search reads.
#[derive(Debug, Clone, Default)]
pub struct FerryTables {
    /// `0x5f6a70`, `0x5f6c70` (words), `0x5f7070`, `0x5f7170`, `0x5f7270`, `0x5f6e70` (bytes), `[civ][landmass]`.
    pub want: Vec<Vec<u16>>,
    pub fear: Vec<Vec<u16>>,
    pub allow: Vec<Vec<u8>>,
    pub boost: Vec<Vec<u8>>,
    pub counter: Vec<Vec<u8>>,
    pub cities: Vec<Vec<u8>>,
}

/// What the search read from the unit AI's frame and the unit record.
#[derive(Debug, Clone)]
pub struct FerryInputs {
    /// The unit's own nearest city `-0x3c`, its distance `-0x38`, the unit's landmass `-0xfc`.
    pub own: i32,
    pub own_distance: i32,
    pub unit_landmass: i32,
    /// The unit's byte `+0xf`.
    pub byte_f: i8,
}

/// What the search did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FerrySearch {
    /// Every local it wrote.
    pub frame: BTreeMap<u32, u32>,
    /// The unit's byte `+0xe` afterwards (`0x33` after a go-to order).
    pub byte_e: u8,
}

impl WorldState {
    /// The search, for `unit`: see the module documentation.
    pub fn ferry_port_search(
        &mut self,
        _rules: &Rules,
        unit: usize,
        inp: &FerryInputs,
        t: &FerryTables,
    ) -> FerrySearch {
        fn put(f: &mut BTreeMap<u32, u32>, off: u32, v: i64) {
            f.insert(off, v as i32 as u32);
        }
        let mut f = BTreeMap::new();
        let mut out = FerrySearch {
            frame: BTreeMap::new(),
            byte_e: 0,
        };
        let u = self.units[unit].clone();
        let civ = usize::from(u.owner & 0x0F) & 7;
        let (mut best, mut count) = (0x3E7i32, 0usize);
        put(&mut f, 0x34, best.into());
        put(&mut f, 0x140, 0);
        let sites = SiteMap::of(&self.map, &self.cities, self.game_flags);
        for c in 0..self.cities.len() {
            count = c + 1;
            let city = self.cities[c].clone();
            if city.city_id == 0
                || city.map_id != 0
                || i32::from(city.owner as u8 as i8) != civ as i32
            {
                continue;
            }
            if city.flags & 0x80 == 0 {
                continue;
            }
            if city.flags & 0x200 != 0
                && !(inp.byte_f < 0 && i32::from(inp.byte_f) == -1 - (c as i32 & 0x3F))
            {
                continue;
            }
            let (cx, cy) = (i32::from(city.x), i32::from(city.y));
            let lm = sites.landmass(cx, cy, 0);
            put(&mut f, 0x174, lm as i64);
            let shares = if inp.own_distance == 0 {
                inp.own >= 0 && self.cities_share_water(inp.own as usize, c)
            } else {
                self.touches_water(c, inp.unit_landmass as u8)
            };
            if !shares {
                continue;
            }
            put(&mut f, 0xD8, 0);
            let mut d8 = 0;
            let weight = landmass_city_weight(t.cities[civ][lm]);
            if i32::from(t.want[civ][lm]) < weight && t.counter[civ][lm] != 4 {
                if t.allow[civ][lm] != 0 {
                    put(&mut f, 0xD8, 1);
                    d8 = 1;
                } else {
                    continue;
                }
            }
            let mut score = self.step_distance((i32::from(u.x), i32::from(u.y)), (cx, cy));
            put(&mut f, 0x6C, score.into());
            let head = self.unit_head_at(cx, cy, false);
            put(&mut f, 0x50, head.into());
            if head >= 0 && self.stack_role_count(_rules, head, 4) > i32::from(score == 0) {
                score += 16;
                put(&mut f, 0x6C, score.into());
            }
            if t.counter[civ][lm] != 4 && t.boost[civ][lm] != 0 {
                score += 16;
            } else {
                score -= i32::from(t.fear[civ][lm] >> 2);
            }
            put(&mut f, 0x6C, score.into());
            if best > score {
                best = score;
                put(&mut f, 0x34, best.into());
                put(&mut f, 0x160, c as i64);
                put(&mut f, 0x140, d8);
                put(&mut f, 0x28, t.counter[civ][lm].into());
                let unit = &mut self.units[unit];
                unit.orders = GOTO_ORDERS;
                unit.goto = Some((city.x, city.y));
                out.byte_e = 0x33;
            }
        }
        put(&mut f, 0x134, count as i64);
        out.frame = f;
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pathfinder::tests::{list, numbers};
    use crate::unit_ai::tests::{build_world, rules_of};

    fn hex(s: &str) -> u64 {
        u64::from_str_radix(s, 16).unwrap()
    }

    #[test]
    fn native_ferry_search_vectors() {
        let base = crate::boot(&crate::tests_support::synthetic_save(), 1);
        let (mut improved, mut skipped) = (0usize, 0usize);
        for line in include_str!("../../../docs/evidence/ferry-search-vectors.txt")
            .lines()
            .filter(|l| !l.starts_with('#') && !l.is_empty())
        {
            let f: Vec<&str> = line.split_whitespace().collect();
            assert_eq!(f.len(), 13, "{}", &line[..60]);
            let slot: usize = f[0].parse().unwrap();
            let city_fields: Vec<Vec<&str>> =
                f[2].split('+').map(|c| c.split(',').collect()).collect();
            let cities: String = city_fields
                .iter()
                .map(|c| c[..3].join(","))
                .collect::<Vec<_>>()
                .join("+");
            let humans: u8 = f[7].parse().unwrap();
            let mut w = build_world(&base, f[3], &cities, f[1], slot, 0, 0xFF, humans, 0, false);
            for (i, t) in f[3].split(',').enumerate() {
                w.map.landmass[i] = u8::from_str_radix(&t[4..5], 16).unwrap();
            }
            // The dead slot 0 is a zeroed record.
            (w.cities[0].x, w.cities[0].y) = (0, 0);
            for (i, c) in city_fields.iter().enumerate() {
                w.cities[1 + i].flags = hex(c[3]) as u32;
            }
            let mut proto = w.units[slot].clone();
            (proto.id, proto.x, proto.y) = (0, 0, 0);
            w.units = vec![proto; 16].into();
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
                    .map(|t| [t[0], 0, t[1], 0, 1, 0, 0])
                    .collect::<Vec<_>>(),
            );
            let raw: Vec<&str> = f[6].split('/').collect();
            let grid = |s: &str| -> Vec<Vec<i64>> {
                s.split(',')
                    .map(|v| v.parse().unwrap())
                    .collect::<Vec<i64>>()
                    .chunks(6)
                    .map(<[i64]>::to_vec)
                    .collect()
            };
            let (a, b, c7, d, e, g) = (
                grid(raw[0]),
                grid(raw[1]),
                grid(raw[2]),
                grid(raw[3]),
                grid(raw[4]),
                grid(raw[5]),
            );
            let to16 = |v: &Vec<Vec<i64>>| {
                v.iter()
                    .map(|r| r.iter().map(|x| *x as u16).collect())
                    .collect()
            };
            let to8 = |v: &Vec<Vec<i64>>| {
                v.iter()
                    .map(|r| r.iter().map(|x| *x as u8).collect())
                    .collect()
            };
            let tables = FerryTables {
                want: to16(&a),
                fear: to16(&b),
                allow: to8(&c7),
                boost: to8(&d),
                counter: to8(&e),
                cities: to8(&g),
            };
            let ins: Vec<i32> = f[8].split(',').map(|v| v.parse().unwrap()).collect();
            let inputs = FerryInputs {
                own: ins[0],
                own_distance: ins[1],
                unit_landmass: ins[2],
                byte_f: ins[3] as i8,
            };
            let got = w.ferry_port_search(&rules, slot, &inputs, &tables);
            assert_eq!(f[10], "512dba");
            let want: BTreeMap<u32, u32> = f[11]
                .split('+')
                .filter(|p| *p != "-")
                .map(|p| {
                    let (o, v) = p.split_once('=').unwrap();
                    (hex(o) as u32, hex(v) as u32)
                })
                .collect();
            assert_eq!(got.frame, want, "frame\n{}", &line[..80]);
            let after: Vec<i64> = f[12].split(',').map(|v| v.parse().unwrap()).collect();
            assert_eq!(i64::from(got.byte_e), after[1], "byte e");
            assert_eq!(u64::from(w.units[slot].orders), after[0] as u64, "orders");
            improved += usize::from(want.contains_key(&0x160));
            skipped += usize::from(!want.contains_key(&0x160));
        }
        eprintln!("improved {improved} skipped {skipped}");
    }
}
