//! The fourth part of the capture dispatcher `0x53c765(city, captor, mode)` (#566), from `0x53e6db`
//! to `0x53e8b5`: the technology plunder and the victim's units supported by the captured city. It is
//! checked from the unpatched `civ2.bak` (`tools/capture_units_check.py`, 2,000 native contexts
//! entering the routine at `0x53e6db` with a fabricated frame, evidence §Capture units), as a
//! memory-write list plus the callees not ported:
//!
//! * **Technology**: unless both option words `0x607640 & 0x80` and `0x5f5e50 & 0x20` are set, the
//!   captor picks a technology from the victim (`0x53b26b`, [`crate::steal`]; recorded
//!   `steal:captor:victim`).
//! * A **destroyed city** (slot -1) ends the part there.
//! * **Units**: from the last slot down, every live unit of the victim whose home byte is the captured
//!   city: a unit of type 9 loses its home (0xff); under a human victim, or when its tile holds no
//!   other city of the active map (`0x42fe9b`) or only the captured one, it is deleted (`0x56c652`,
//!   recorded `delete:slot:1`; the slot is marked dead, as the deletion does, and the walk restarts from
//!   the top); under a computer victim a lone defender (the type's **role** byte `+0x12`, `unit_role`, equals 1 and it is the
//!   only such unit in its stack, `0x56b92f`) is rehomed to the city on its tile and any other unit is
//!   deleted, setting flag `0x20` of that city.
//!
//! Nothing calls this yet: `capture_city` keeps its own policy.

use crate::site::SiteMap;
use std::collections::BTreeMap;

const CITIES: u32 = 0x5fd150;
const CITY: u32 = 92;
const UNITS: u32 = 0x607c58;
const UNIT: u32 = 40;

/// A unit as this part reads it: position, owner byte `+9`, type byte `+8`, home byte `+0x12`, live
/// dword `+0x1e` and stack links (previous `+0x1a`, next `+0x1c`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CapUnit {
    pub x: i32,
    pub y: i32,
    pub map: i32,
    pub owner: i8,
    pub kind: u8,
    pub home: u8,
    pub live: bool,
    pub prev: i16,
    pub next: i16,
}

/// A city as this part reads it: position, live dword and flag dword `+6`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CapCity {
    pub x: i32,
    pub y: i32,
    pub map: i32,
    pub live: bool,
    pub flags: u32,
}

#[derive(Debug, Clone)]
pub struct UnitInputs {
    pub city: i32,
    pub captor: usize,
    pub victim: usize,
    pub humans: u8,
    /// The option words `0x607640` and `0x5f5e50`.
    pub option_a: u16,
    pub option_b: u16,
    /// The unit-type table's role byte (`0x5f4712 + 40 * type`; the kernel calls it a domain).
    pub domains: [i8; 16],
    pub cities: Vec<CapCity>,
    pub units: Vec<CapUnit>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnitEffects {
    pub writes: BTreeMap<u32, u8>,
    pub calls: Vec<String>,
}

/// `0x42fe9b(x, y, map)`: the live city on a city tile with an owner, else -1.
fn city_at(i: &UnitInputs, map: &SiteMap, x: i32, y: i32, m: i32) -> i32 {
    if !map.inside(x, y) || map.city_owner(x, y, m as usize) < 0 {
        return -1;
    }
    i.cities
        .iter()
        .position(|c| c.live && c.x == x && c.y == y && c.map == m)
        .map_or(-1, |p| p as i32)
}

/// `0x56b92f(unit, 1)`: the units of the stack with the domain 1.
fn ships_in_stack(units: &[CapUnit], domains: &[i8; 16], slot: usize) -> i32 {
    let mut head = slot;
    loop {
        let p = i32::from(units[head].prev);
        if p < 0 || p as usize == head || p as usize >= units.len() {
            break;
        }
        head = p as usize;
    }
    let mut n = 0;
    let mut cur = head as i32;
    while cur >= 0 {
        let u = &units[cur as usize];
        if domains[usize::from(u.kind) & 15] == 1 {
            n += 1;
        }
        let next = i32::from(u.next);
        cur = if next >= 0 && next as usize >= units.len() {
            -1
        } else {
            next
        };
    }
    n
}

/// The part for a game that is not networked, on the active map `map.active`.
pub fn capture_units(i: &UnitInputs, map: &SiteMap) -> UnitEffects {
    let (k, v) = (i.captor, i.victim);
    let mut writes = BTreeMap::new();
    let mut calls = Vec::new();
    let put = |w: &mut BTreeMap<u32, u8>, address: u32, bytes: &[u8]| {
        for (n, b) in bytes.iter().enumerate() {
            w.insert(address + n as u32, *b);
        }
    };
    if !(i.option_a & 0x80 != 0 && i.option_b & 0x20 != 0) {
        calls.push(format!("steal:{k}:{v}"));
    }
    if i.city < 0 {
        return UnitEffects { writes, calls };
    }
    let human_victim = i.humans & (1u8 << v) != 0;
    let mut units = i.units.clone();
    let mut cities = i.cities.clone();
    let active = map.active as i32;
    let mut slot = units.len() as i32 - 1;
    while slot >= 0 {
        let u = slot as usize;
        let unit = units[u];
        slot -= 1;
        if !unit.live || i32::from(unit.owner) != v as i32 || i32::from(unit.home) != i.city {
            continue;
        }
        if unit.kind == 9 {
            units[u].home = 0xff;
            put(&mut writes, UNITS + UNIT * u as u32 + 0x12, &[0xff]);
            continue;
        }
        if !human_victim {
            let c2 = city_at(i, map, unit.x, unit.y, active);
            if c2 >= 0 && c2 != i.city {
                if i.domains[usize::from(unit.kind) & 15] == 1
                    && ships_in_stack(&units, &i.domains, u) == 1
                {
                    units[u].home = c2 as u8;
                    put(&mut writes, UNITS + UNIT * u as u32 + 0x12, &[c2 as u8]);
                    continue;
                }
                let city = &mut cities[c2 as usize];
                city.flags |= 0x20;
                put(
                    &mut writes,
                    CITIES + CITY * c2 as u32 + 6,
                    &city.flags.to_le_bytes(),
                );
            }
        }
        calls.push(format!("delete:{u}:1"));
        units[u].live = false;
        put(&mut writes, UNITS + UNIT * u as u32 + 0x1e, &[0; 4]);
        slot = units.len() as i32 - 1;
    }
    UnitEffects { writes, calls }
}

#[cfg(test)]
mod tests {
    use super::*;

    const VECTORS: &str = include_str!("../../../docs/evidence/capture-units-vectors.txt");

    /// The case generator of `tools/capture_units_check.py` (`Lcg`, `random_case`), draw for draw.
    struct Lcg(u32);

    impl Lcg {
        fn below(&mut self, n: u32) -> u32 {
            self.0 = self.0.wrapping_mul(1664525).wrapping_add(1013904223);
            (self.0 >> 16) % n
        }
    }

    fn tile(g: &mut Lcg) -> [u8; 6] {
        const FLAGS: [u8; 7] = [0x00, 0x01, 0x02, 0x03, 0x42, 0xc2, 0x82];
        let flags = if g.below(2) != 0 {
            FLAGS[g.below(7) as usize]
        } else {
            g.below(256) as u8
        };
        let a = g.below(256) as u8;
        let c = g.below(256) as u8;
        let d = g.below(4) as u8;
        let e = g.below(256) as u8;
        let f = g.below(256) as u8;
        [a, flags, c, d, e, f]
    }

    fn case(seed: u32) -> (UnitInputs, SiteMap<'static>) {
        const KINDS: [u8; 10] = [9, 9, 1, 2, 3, 4, 5, 6, 7, 12];
        let mut g = Lcg(seed);
        let width = 2 * (3 + g.below(3)) as i32;
        let height = 4 + g.below(3) as i32;
        let victim = 1 + g.below(7) as usize;
        let mut captor = g.below(8) as usize;
        if captor == victim {
            captor = (captor + 1) % 8;
        }
        let humans = match g.below(4) {
            0 => 1u8 << victim,
            1 => (g.below(256) as u8) & !(1u8 << victim),
            _ => g.below(256) as u8,
        };
        let option_a = g.below(256) as u16;
        let option_b = g.below(256) as u16;
        let mut domains = [0i8; 16];
        for d in &mut domains {
            *d = g.below(3) as i8;
        }
        let ncity = 2 + g.below(6) as usize;
        let mut cities = Vec::new();
        let mut owners = Vec::new();
        for _ in 0..ncity {
            let x = g.below(width as u32) as i32;
            let y = g.below(height as u32) as i32;
            let m = i32::from(g.below(8) == 0);
            let owner = if g.below(10) < 7 {
                victim as i32
            } else {
                g.below(8) as i32
            };
            let live = g.below(8) != 0;
            let flags = g.below(256);
            cities.push(CapCity {
                x,
                y,
                map: m,
                live,
                flags,
            });
            owners.push(owner);
        }
        let target = g.below(ncity as u32) as usize;
        cities[target].live = true;
        cities[target].map = 0;
        owners[target] = victim as i32;
        let city = if g.below(6) == 0 { -1 } else { target as i32 };
        let count = (width / 2 * height + width / 2 + 2) as usize;
        let mut records: [Vec<[u8; 6]>; 2] = [Vec::new(), Vec::new()];
        for m in &mut records {
            *m = (0..count).map(|_| tile(&mut g)).collect();
        }
        for (n, c) in cities.iter().enumerate() {
            let index = (width / 2 * c.y + (c.x >> 1)) as usize;
            let rec = &mut records[c.map as usize][index];
            if g.below(4) != 0 {
                rec[1] = (rec[1] & !0xc2) | 0x02;
            }
            let nibble = if g.below(4) != 0 {
                owners[n] as u8
            } else {
                0xf
            };
            rec[5] = (rec[5] & 0x0f) | (nibble << 4);
        }
        let nunit = g.below(11) as usize;
        let mut units = Vec::new();
        for _ in 0..nunit {
            let (x, y) = if g.below(2) != 0 {
                let k = &cities[g.below(ncity as u32) as usize];
                (k.x, k.y)
            } else {
                let x = g.below(width as u32) as i32;
                (x, g.below(height as u32) as i32)
            };
            let umap = i32::from(g.below(8) == 0);
            let owner = if g.below(10) < 7 {
                victim as i8
            } else {
                g.below(8) as i8
            };
            let kind = KINDS[g.below(10) as usize];
            let home = if g.below(5) == 0 {
                0xff
            } else if g.below(3) != 0 {
                target as u8
            } else {
                g.below(ncity as u32) as u8
            };
            let live = g.below(7) != 0;
            units.push(CapUnit {
                x,
                y,
                map: umap,
                owner,
                kind,
                home,
                live,
                prev: -1,
                next: -1,
            });
        }
        let mut order: Vec<usize> = (0..nunit).collect();
        for k in (1..nunit).rev() {
            let j = g.below(k as u32 + 1) as usize;
            order.swap(k, j);
        }
        let mut last: std::collections::HashMap<(i32, i32, i32, i8), usize> = Default::default();
        for &n in &order {
            let u = units[n];
            if !u.live {
                continue;
            }
            let key = (u.x, u.y, u.map, u.owner);
            if let Some(&p) = last.get(&key) {
                units[n].prev = p as i16;
                units[p].next = n as i16;
            }
            last.insert(key, n);
        }
        let [m0, m1] = records;
        let map = SiteMap {
            live: None,
            width,
            height,
            active: 0,
            outside: [0; 6],
            active_tiles: m0,
            maps: [Vec::new(), m1, Vec::new(), Vec::new()],
            landing: [[0; 16]; 4],
            map_mask: 0,
            active_seed: 0,
            seeds: [0; 4],
            cities: Vec::new(),
            flat: false,
        };
        let inputs = UnitInputs {
            city,
            captor,
            victim,
            humans,
            option_a,
            option_b,
            domains,
            cities,
            units,
        };
        (inputs, map)
    }

    fn line(e: &UnitEffects) -> String {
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

    /// `tools/capture_units_check.py`: the fourth part on 2,000 seeded contexts, every byte written
    /// and every callee not run compared.
    #[test]
    fn native_capture_units_vectors() {
        let (mut n, mut deleted, mut rehomed, mut flagged, mut cleared, mut skipped) =
            (0, 0, 0, 0, 0, 0);
        for l in VECTORS.lines().filter(|l| !l.starts_with('#')) {
            let (input, output) = l.split_once(" -> ").unwrap();
            let seed: u32 = input.parse().unwrap();
            let (inputs, map) = case(seed);
            let got = capture_units(&inputs, &map);
            assert_eq!(line(&got), output, "{l}");
            n += 1;
            deleted += got
                .calls
                .iter()
                .filter(|c| c.starts_with("delete:"))
                .count();
            skipped += usize::from(inputs.city < 0);
            for (a, v) in &got.writes {
                if (UNITS..UNITS + UNIT * 16).contains(a) && (a - UNITS) % UNIT == 0x12 {
                    if *v == 0xff {
                        cleared += 1;
                    } else {
                        rehomed += 1;
                    }
                }
                flagged += usize::from(
                    (CITIES..CITIES + CITY * 16).contains(a) && (a - CITIES) % CITY == 6,
                );
            }
        }
        assert_eq!(n, 2000);
        assert!(deleted > 2000 && rehomed > 20 && flagged > 100 && cleared > 400 && skipped > 200);
    }
}
