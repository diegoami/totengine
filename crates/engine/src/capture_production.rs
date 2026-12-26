//! The fifth part of the capture dispatcher `0x53c765(city, captor, mode)` (#566), from `0x53e8b5`
//! to `0x53ed5f`: the captured city's production and what the captor sees of it. It is checked from
//! the unpatched `civ2.bak` (`tools/capture_production_check.py`, 2,000 native contexts entering
//! the routine at `0x53e8b5` with a fabricated frame, evidence §Capture production), as a memory-write
//! list plus the callees not ported. The part is skipped for a destroyed city.
//!
//! * A **human captor** facing a victim or being itself under a government byte `0x5f68bd` of 5 or
//!   more, at a non-zero difficulty, marks the city with flag `0x1`. The production is kept when the
//!   captor can build it (`0x49ed55` for a unit, `0x49f381` for an improvement or wonder), else it
//!   becomes 0 and then the first buildable unit type scanned from 0x50 down (only types whose byte
//!   `+0x12` is 1 count when the option byte `0x607782` is 0), taken when its value `(+0x0d << 3) / +0x10`
//!   of the type table, plus one for flag `0x4` of byte `+5`, is above 0 (the scan stops there either way). The 8 tiles around the city
//!   are shown to the captor (`0x5711c9`) and the city window opened (`0x4eabed`).
//! * **Any other captor**: the production becomes 0, or 5 for the barbarians (the type of the first unit
//!   on the tile, `0x5691ed`, when there is one); the captor's per-type unit count of it rises by one
//!   and the computer's rebuild `0x434d81(city, 99)` is called.
//!
//! Nothing calls this yet: `capture_city` keeps its own policy.

use crate::site::SiteMap;
use std::collections::BTreeMap;

const CIV: u32 = 3348;
const CITIES: u32 = 0x5fd150;
const CITY: u32 = 92;
const TYPE_COUNT: usize = 0x51;

/// One row of the unit-type table as the search reads it: bytes `+0x0d`, `+0x10`, `+5` and `+0x12`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TypeRow {
    pub a: i8,
    pub b: i8,
    pub flags: u8,
    pub domain: i8,
}

#[derive(Debug, Clone)]
pub struct ProductionInputs {
    pub city: usize,
    pub captor: usize,
    pub victim: usize,
    pub x: i32,
    pub y: i32,
    pub humans: u8,
    pub government: [u8; 8],
    pub difficulty: u8,
    pub option: u8,
    /// The city's flag dword `+6` and production byte `+0x3b`.
    pub flags: u32,
    pub production: i8,
    /// The captor's per-type unit counts `0x5f6a20`.
    pub unit_counts: Vec<u8>,
    pub can_unit: [bool; TYPE_COUNT],
    pub can_improvement: [bool; 0x40],
    pub types: Vec<TypeRow>,
    /// The type byte of each unit `0x607c60` and the answer of `0x5691ed` (-1 for none).
    pub unit_types: Vec<u8>,
    pub first_unit: i32,
    /// The sweep's offsets `0x5d1600`/`0x5d1610`.
    pub offsets: [(i8, i8); 8],
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProductionEffects {
    pub writes: BTreeMap<u32, u8>,
    pub calls: Vec<String>,
}

/// `0x566ae2`: a column wrapped into the map (unchanged on a flat world).
fn wrap_x(flat: bool, width: i32, x: i32) -> i32 {
    if flat {
        x
    } else if x < 0 {
        width + x
    } else if width > x {
        x
    } else {
        x - width
    }
}

pub fn capture_production(i: &ProductionInputs, map: &SiteMap) -> ProductionEffects {
    let (k, v, c) = (i.captor, i.victim, i.city);
    let mut writes: BTreeMap<u32, u8> = BTreeMap::new();
    let mut calls: Vec<String> = Vec::new();
    let at = CITIES + CITY * c as u32;
    let active = map.active as i32;
    let human = i.humans & (1u8 << k) != 0;
    let put = |w: &mut BTreeMap<u32, u8>, address: u32, bytes: &[u8]| {
        for (n, b) in bytes.iter().enumerate() {
            w.insert(address + n as u32, *b);
        }
    };
    if human && (i.government[k] >= 5 || i.government[v] >= 5) && i.difficulty != 0 {
        put(&mut writes, at + 6, &(i.flags | 1).to_le_bytes());
    }
    if human {
        calls.push("ui:467d9d".to_string());
        let prod = i32::from(i.production);
        let keep = if prod >= 0 {
            i.can_unit.get(prod as usize).copied().unwrap_or(false)
        } else {
            i.can_improvement
                .get((-prod) as usize)
                .copied()
                .unwrap_or(false)
        };
        if !keep {
            put(&mut writes, at + 0x3b, &[0]);
            for t in (0..TYPE_COUNT).rev() {
                let row = i.types[t];
                if i.option == 0 && row.domain != 1 {
                    continue;
                }
                if !i.can_unit[t] {
                    continue;
                }
                let mut value = (i32::from(row.a) << 3) / i32::from(row.b);
                if row.flags & 4 != 0 {
                    value += 1;
                }
                if value > 0 {
                    put(&mut writes, at + 0x3b, &[t as u8]);
                }
                // The scan ends at the first buildable type, whatever its value.
                break;
            }
        }
        calls.push("sweep-start".to_string());
        let bit = 1u32 << k;
        for (dx, dy) in i.offsets {
            let tx = wrap_x(map.flat, map.width, i32::from(dx) + i.x);
            let ty = i32::from(dy) + i.y;
            if !map.inside(tx, ty) {
                continue;
            }
            if u32::from(map.record(tx, ty, map.active)[4]) & bit == 0 {
                calls.push(format!("reveal:{tx}:{ty}:{bit}:1:1:{active}"));
                calls.push("ui:467d19".to_string());
            }
        }
        calls.push("sweep-end".to_string());
        calls.push("ui:4f004f".to_string());
        calls.push(format!("window:{c}"));
        calls.push("ui:4f00ab".to_string());
    } else {
        let mut prod = 0u8;
        put(&mut writes, at + 0x3b, &[0]);
        if k == 0 {
            prod = 5;
            put(&mut writes, at + 0x3b, &[5]);
            calls.push(format!("unit_at:{}:{}:{active}", i.x, i.y));
            if i.first_unit >= 0 {
                prod = i.unit_types[i.first_unit as usize];
                put(&mut writes, at + 0x3b, &[prod]);
            }
        }
        let count = i.unit_counts[usize::from(prod)].wrapping_add(1);
        put(
            &mut writes,
            0x5f6a20 + k as u32 * CIV + u32::from(prod),
            &[count],
        );
        calls.push(format!("rebuild:{c}:99"));
    }
    ProductionEffects { writes, calls }
}

#[cfg(test)]
mod tests {
    use super::*;

    const VECTORS: &str = include_str!("../../../docs/evidence/capture-production-vectors.txt");

    /// The case generator of `tools/capture_production_check.py` (`Lcg`, `random_case`), draw for draw.
    struct Lcg(u32);

    impl Lcg {
        fn below(&mut self, n: u32) -> u32 {
            self.0 = self.0.wrapping_mul(1664525).wrapping_add(1013904223);
            (self.0 >> 16) % n
        }
    }

    fn case(seed: u32) -> (ProductionInputs, SiteMap<'static>) {
        let mut g = Lcg(seed);
        let width = 2 * (3 + g.below(3)) as i32;
        let height = 4 + g.below(3) as i32;
        let flat = g.below(4) == 0;
        let victim = 1 + g.below(7) as usize;
        let mut captor = g.below(8) as usize;
        if captor == victim {
            captor = (captor + 1) % 8;
        }
        if g.below(6) == 0 {
            captor = 0;
        }
        let humans = match g.below(4) {
            0 => 1u8 << captor,
            1 => (g.below(256) as u8) & !(1u8 << captor),
            _ => g.below(256) as u8,
        };
        let mut government = [0u8; 8];
        for x in &mut government {
            *x = g.below(7) as u8;
        }
        let difficulty = g.below(6) as u8;
        let option = g.below(2) as u8;
        let x = g.below(width as u32) as i32;
        let y = g.below(height as u32) as i32;
        let production = if g.below(2) != 0 {
            g.below(0x51) as i8
        } else {
            -(2 + g.below(0x2e) as i8)
        };
        let flags = g.below(256);
        let mut can_unit = [false; TYPE_COUNT];
        for b in &mut can_unit {
            *b = g.below(2) != 0;
        }
        let mut can_improvement = [false; 0x40];
        for b in &mut can_improvement {
            *b = g.below(2) != 0;
        }
        let mut types = Vec::new();
        for _ in 0..TYPE_COUNT {
            let a = g.below(60) as i8;
            let m = 1 + g.below(5) as i8;
            let b = if g.below(8) != 0 { m } else { -m };
            let flags = g.below(256) as u8;
            let domain = g.below(3) as i8;
            types.push(TypeRow {
                a,
                b,
                flags,
                domain,
            });
        }
        let nunit = 1 + g.below(5) as usize;
        let unit_types: Vec<u8> = (0..nunit).map(|_| g.below(0x51) as u8).collect();
        let first_unit = if g.below(3) != 0 {
            g.below(nunit as u32) as i32
        } else {
            -1
        };
        let unit_counts: Vec<u8> = (0..TYPE_COUNT).map(|_| g.below(4) as u8).collect();
        let mut offsets = [(0i8, 0i8); 8];
        for o in &mut offsets {
            let dx = g.below(5) as i8 - 2;
            let dy = g.below(5) as i8 - 2;
            *o = (dx, dy);
        }
        let count = (width / 2 * height + width / 2 + 2) as usize;
        let records: Vec<[u8; 6]> = (0..count)
            .map(|_| {
                let a = g.below(256) as u8;
                let b = g.below(256) as u8;
                let c = g.below(256) as u8;
                let d = g.below(4) as u8;
                let e = g.below(256) as u8;
                let f = g.below(256) as u8;
                [a, b, c, d, e, f]
            })
            .collect();
        let map = SiteMap {
            live: None,
            width,
            height,
            active: 0,
            outside: [0; 6],
            active_tiles: records,
            maps: [Vec::new(), Vec::new(), Vec::new(), Vec::new()],
            landing: [[0; 16]; 4],
            map_mask: 0,
            active_seed: 0,
            seeds: [0; 4],
            cities: Vec::new(),
            flat,
        };
        let inputs = ProductionInputs {
            city: 0,
            captor,
            victim,
            x,
            y,
            humans,
            government,
            difficulty,
            option,
            flags,
            production,
            unit_counts,
            can_unit,
            can_improvement,
            types,
            unit_types,
            first_unit,
            offsets,
        };
        (inputs, map)
    }

    fn line(e: &ProductionEffects) -> String {
        let writes = if e.writes.is_empty() {
            "-".to_string()
        } else {
            e.writes
                .iter()
                .map(|(a, v)| format!("{a:x}={v:x}"))
                .collect::<Vec<_>>()
                .join(",")
        };
        let calls = if e.calls.is_empty() {
            "-".to_string()
        } else {
            e.calls.join(",")
        };
        format!("{writes} {calls}")
    }

    /// `tools/capture_production_check.py`: the fifth part on 2,000 seeded contexts, every byte
    /// written and every callee not run compared.
    #[test]
    fn native_capture_production_vectors() {
        let (mut n, mut human, mut searched, mut barbarian, mut unit_on_tile, mut flagged) =
            (0, 0, 0, 0, 0, 0);
        for l in VECTORS.lines().filter(|l| !l.starts_with('#')) {
            let (input, output) = l.split_once(" -> ").unwrap();
            let seed: u32 = input.parse().unwrap();
            let (inputs, map) = case(seed);
            let got = capture_production(&inputs, &map);
            assert_eq!(line(&got), output, "{l}");
            n += 1;
            human += usize::from(got.calls.iter().any(|c| c == "ui:4f004f"));
            searched += usize::from(
                got.writes.contains_key(&(CITIES + 0x3b))
                    && inputs.humans >> inputs.captor & 1 == 1,
            );
            barbarian += usize::from(got.calls.iter().any(|c| c.starts_with("unit_at:")));
            unit_on_tile += usize::from(
                got.calls.iter().any(|c| c.starts_with("unit_at:")) && inputs.first_unit >= 0,
            );
            flagged += usize::from(got.writes.contains_key(&(CITIES + 6)));
        }
        assert_eq!(n, 2000);
        assert!(
            human > 800 && searched > 300 && barbarian > 100 && unit_on_tile > 40 && flagged > 200
        );
    }
}
