//! The last part of the capture dispatcher `0x53c765(city, captor, mode)` (#566), from `0x53ed5f`
//! to `0x53f5db`: the partisans and the ownership marks. It is checked from the unpatched
//! `civ2.bak` (`tools/capture_partisans_check.py`, 2,000 native contexts entering the routine at
//! `0x53ed5f` with a fabricated frame, evidence §Capture partisans), as a memory-write list plus the
//! callees not ported.
//!
//! **Partisans.** Unless `0x48bb52(victim, captor)` says no, the city survived (slot not -1) and no
//! the capture is not a recapture, a victim under government 3 or 6, the option byte `0x607690` or the advance
//! `0xf` raises units of type 9 (`0x56a1c0`, recorded as `create:`) around the city. Their number is
//! `(t * (|gov diff| + |rank diff| + 1)) / 2`, with `t = (size + 5) / 8`, halved at a non-zero mode,
//! minus one without advance `0x11`, then by advance `0x22` (doubled when the captor lacks it, plus one
//! when it has it; without it the victim needs advances `0xf` and `0x23` or gets none). Each goes on the
//! best free land tile of the 20 around (not ocean, not `0x5706e4`, no city or unit; value
//! `2 * terrain value`, plus 1 per flag `0x10` and `0x20`, doubled for a fortress): the first best wins.
//! A partisan gets byte `+0x11` = 2 and, by a `rand() % (p + 1)` with `p` = 2 under the treaty bit `0x10`
//! plus the captor's reputation byte less 4 (at least 0), flag `0x2000` in its word `+6`.
//!
//! **Marks.** A surviving city gets its original owner byte `+0x0c` = victim and byte `+0x0d` = the turn,
//! and wonder 14's hook `0x49d4f9(captor)` is called when it stands in this city.
//!
//! Nothing calls this yet: `capture_city` keeps its own policy.

use crate::site::SiteMap;
use std::collections::BTreeMap;

const CITIES: u32 = 0x5fd150;
const CITY: u32 = 92;
const UNITS: u32 = 0x607c58;
const UNIT: u32 = 40;

#[derive(Debug, Clone)]
pub struct FinalInputs {
    pub city: i32,
    pub captor: usize,
    pub victim: usize,
    pub mode: i32,
    pub recapture: bool,
    pub x: i32,
    pub y: i32,
    /// The city's size byte `+0xb`.
    pub size: u8,
    pub government: [u8; 8],
    pub ranks: [u8; 8],
    pub humans: u8,
    pub net: u8,
    pub battle: bool,
    pub current: i32,
    pub turn: u8,
    /// The victim's treaty word towards the captor, the captor's reputation byte `0x5f68c6`, the option
    /// byte `0x607690`.
    pub treaty: u32,
    pub reputation: u8,
    pub option: u8,
    /// `0x48bb52(victim, captor)`.
    pub refused: bool,
    /// `0x49c820(civ, id)` for ids `0xf`, `0x11`, `0x22`, `0x23`.
    pub advances: [[bool; 4]; 8],
    /// `0x444a28(0xe)`.
    pub wonder_14: i32,
    pub offsets: [(i8, i8); 20],
    /// The terrain table `0x5d11f1 + 24 * terrain`.
    pub values: [i8; 16],
    /// The slots `0x56a1c0` answers, in order (cycled), and the words `+6` of the unit table.
    pub slots: Vec<i32>,
    pub unit_words: Vec<u16>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FinalEffects {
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

/// The number of partisans the victim raises (`0x53ed5f`..): `None` when the rules do not apply.
pub fn partisan_count(i: &FinalInputs) -> Option<i32> {
    let (k, v) = (i.captor, i.victim);
    let advance = |civ: usize, id: u8| {
        let n = match id {
            0xf => 0,
            0x11 => 1,
            0x22 => 2,
            _ => 3,
        };
        i.advances[civ][n]
    };
    let eligible = i.government[v] == 3 || i.government[v] == 6 || i.option != 0 || advance(v, 0xf);
    if i.refused || i.city < 0 || i.recapture || !eligible {
        return None;
    }
    let size = i32::from(i.size as i8);
    let t = (size + 5) / 8;
    let a = (i32::from(i.government[v]) - i32::from(i.government[k])).abs();
    let b = (i32::from(i.ranks[v]) - i32::from(i.ranks[k])).abs();
    let mut n = (t * (a + b + 1)) / 2;
    if i.mode != 0 {
        n /= 2;
    }
    if !advance(v, 0x11) {
        n -= 1;
    }
    if advance(v, 0x22) {
        if !advance(k, 0x22) {
            n <<= 1;
        } else {
            n += 1;
        }
    } else {
        if !advance(v, 0xf) {
            n = 0;
        }
        if !advance(v, 0x23) {
            n = 0;
        }
    }
    Some(n.max(0))
}

/// The best free tile among the 20 around the city (`0x53ed5f`..), if any.
pub fn partisan_tile(i: &FinalInputs, map: &SiteMap) -> Option<(i32, i32)> {
    let (mut best, mut bx, mut by) = (0i32, 0i32, 0i32);
    for (dx, dy) in i.offsets {
        let tx = wrap_x(map.flat, map.width, i32::from(dx) + i.x);
        let ty = i32::from(dy) + i.y;
        if !map.inside(tx, ty)
            || map.is_ocean(tx, ty, map.active)
            || map.site_c(tx, ty, map.active)
            || map.site_b(tx, ty, map.active) >= 0
        {
            continue;
        }
        let terrain = usize::from(map.terrain(tx, ty, map.active));
        let mut value = i32::from(i.values[terrain]) * 2;
        let flags = map.record(tx, ty, map.active)[1];
        if flags & 0x10 != 0 {
            value += 1;
        }
        if flags & 0x20 != 0 {
            value += 1;
        }
        if flags & 0x42 == 0x40 {
            value <<= 1;
        }
        if best < value {
            (best, bx, by) = (value, tx, ty);
        }
    }
    (best != 0).then_some((bx, by))
}

pub fn capture_partisans(
    i: &FinalInputs,
    map: &SiteMap,
    rand: &mut dyn FnMut() -> i32,
) -> FinalEffects {
    let (k, v) = (i.captor, i.victim);
    let active = map.active as i32;
    let human = |civ: usize| i.humans & (1u8 << civ) != 0;
    let screen = i.current == k as i32 || i.current == v as i32;
    let mut writes: BTreeMap<u32, u8> = BTreeMap::new();
    let mut calls: Vec<String> = Vec::new();
    let put = |w: &mut BTreeMap<u32, u8>, address: u32, bytes: &[u8]| {
        for (n, b) in bytes.iter().enumerate() {
            w.insert(address + n as u32, *b);
        }
    };
    if let Some(count) = partisan_count(i) {
        let bonus = if i.treaty & 0x10 != 0 { 2 } else { 0 };
        let p = (bonus + i32::from(i.reputation) - 4).max(0);
        let (mut spawned, mut created, mut last) = (0, 0usize, 0i32);
        for _ in 0..count {
            let Some((bx, by)) = partisan_tile(i, map) else {
                continue;
            };
            calls.push(format!("create:9:{v}:{bx}:{by}:{active}"));
            let u = i.slots[created % i.slots.len()];
            created += 1;
            last = u;
            if u < 0 {
                continue;
            }
            if spawned == 0 {
                if screen {
                    calls.push("note:34".to_string());
                }
                if i.net >= 3 && human(v) && i.current != v as i32 {
                    calls.push("msg:84:34:1:0".to_string());
                }
            }
            spawned += 1;
            let at = UNITS + UNIT * u as u32;
            put(&mut writes, at + 0x11, &[2]);
            if p != 0 {
                calls.push("rand".to_string());
                let r = rand() % (p + 1);
                if r != 0 {
                    let word = (i32::from(i.unit_words[u as usize] as i16) | 0x2000) as u16;
                    put(&mut writes, at + 6, &word.to_le_bytes());
                }
            }
            calls.push(format!("assign:{u}:{k}"));
            calls.push("ui:467d19".to_string());
            if screen {
                calls.push("ui:45a815".to_string());
            }
        }
        if spawned != 0 && (human(k) || human(v)) && !i.battle {
            calls.push("ui:40cfc0".to_string());
            calls.push("ui:40cef0".to_string());
            calls.push("ui:40cef0".to_string());
            if screen {
                calls.push(format!("partisan_box:{last}"));
            }
            if human(v) && i.net >= 3 && i.current != v as i32 {
                calls.push(format!("net:1f:2:0:{last}:0"));
            }
        }
    }
    if i.city >= 0 {
        let at = CITIES + CITY * i.city as u32;
        put(&mut writes, at + 0x0c, &[v as u8]);
        put(&mut writes, at + 0x0d, &[i.turn]);
        if i.wonder_14 == i.city {
            calls.push(format!("wonder14:{k}"));
        }
    }
    if i.net >= 3 {
        calls.push("net490851:ff".to_string());
        calls.push("msg:82:0:0:0".to_string());
        calls.push("sleep:1388".to_string());
    }
    FinalEffects { writes, calls }
}

#[cfg(test)]
mod tests {
    use super::*;

    const VECTORS: &str = include_str!("../../../docs/evidence/capture-partisans-vectors.txt");

    /// The case generator of `tools/capture_partisans_check.py` (`Lcg`, `random_case`), draw for draw.
    struct Lcg(u32);

    impl Lcg {
        fn below(&mut self, n: u32) -> u32 {
            self.0 = self.0.wrapping_mul(1664525).wrapping_add(1013904223);
            (self.0 >> 16) % n
        }
    }

    fn case(seed: u32) -> (FinalInputs, SiteMap<'static>, Lcg) {
        const SIZES: [u8; 10] = [1, 2, 3, 5, 8, 12, 15, 20, 127, 200];
        const GOV: [u8; 9] = [3, 6, 3, 6, 1, 2, 4, 5, 0];
        let mut g = Lcg(seed);
        let width = 2 * (3 + g.below(3)) as i32;
        let height = 4 + g.below(3) as i32;
        let flat = g.below(4) == 0;
        let victim = 1 + g.below(7) as usize;
        let mut captor = g.below(8) as usize;
        if captor == victim {
            captor = (captor + 1) % 8;
        }
        let mode = g.below(3) as i32;
        let recapture = g.below(5) == 0;
        let x = g.below(width as u32) as i32;
        let y = g.below(height as u32) as i32;
        let city = if g.below(6) == 0 { -1 } else { 0 };
        let size = SIZES[g.below(10) as usize];
        let mut government = [0u8; 8];
        for c in &mut government {
            *c = GOV[g.below(9) as usize];
        }
        let mut ranks = [0u8; 8];
        for r in &mut ranks {
            *r = g.below(8) as u8;
        }
        let a = g.below(256);
        let humans = (a & g.below(256)) as u8;
        let net = [0u8, 0, 3, 4][g.below(4) as usize];
        let battle = g.below(8) == 0;
        let current = g.below(8) as i32;
        let turn = g.below(256) as u8;
        let treaty = [0u32, 0x10, 0x2000][g.below(3) as usize];
        let reputation = g.below(12) as u8;
        let option = [0u8, 0, 1, 255][g.below(4) as usize];
        let refused = g.below(5) == 0;
        let mut advances = [[false; 4]; 8];
        for civ in &mut advances {
            for a in civ.iter_mut() {
                *a = g.below(2) != 0;
            }
        }
        let wonder_14 = if g.below(3) == 0 { 0 } else { -1 };
        let mut offsets = [(0i8, 0i8); 20];
        for o in &mut offsets {
            let dx = g.below(7) as i8 - 3;
            let dy = g.below(7) as i8 - 3;
            *o = (dx, dy);
        }
        let mut values = [0i8; 16];
        for t in &mut values {
            *t = g.below(9) as i8 - 2;
        }
        let mut landing_row = [0i8; 16];
        for t in &mut landing_row {
            *t = if g.below(5) == 0 { -2 } else { 0 };
        }
        let slots: Vec<i32> = (0..24)
            .map(|_| {
                if g.below(10) == 0 {
                    -1
                } else {
                    1 + g.below(14) as i32
                }
            })
            .collect();
        let unit_words: Vec<u16> = (0..16).map(|_| g.below(65536) as u16).collect();
        let count = (width / 2 * height + width / 2 + 2) as usize;
        let records: Vec<[u8; 6]> = (0..count)
            .map(|_| {
                let mut a = g.below(16) as u8;
                if g.below(5) == 0 {
                    a |= 64;
                }
                let b = g.below(256) as u8;
                let c = g.below(256) as u8;
                let d = g.below(4) as u8;
                let e = g.below(256) as u8;
                let f = g.below(256) as u8;
                [a, b, c, d, e, f]
            })
            .collect();
        let mut landing = [[0i8; 16]; 4];
        landing[0] = landing_row;
        let map = SiteMap {
            live: None,
            width,
            height,
            active: 0,
            outside: [0; 6],
            active_tiles: records,
            maps: [Vec::new(), Vec::new(), Vec::new(), Vec::new()],
            landing,
            map_mask: 0,
            active_seed: 0,
            seeds: [0; 4],
            cities: Vec::new(),
            flat,
        };
        let inputs = FinalInputs {
            city,
            captor,
            victim,
            mode,
            recapture,
            x,
            y,
            size,
            government,
            ranks,
            humans,
            net,
            battle,
            current,
            turn,
            treaty,
            reputation,
            option,
            refused,
            advances,
            wonder_14,
            offsets,
            values,
            slots,
            unit_words,
        };
        (inputs, map, g)
    }

    fn line(e: &FinalEffects) -> String {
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

    /// `tools/capture_partisans_check.py`: the last part on 2,000 seeded contexts, every byte
    /// written and every callee not run compared.
    #[test]
    fn native_capture_partisan_vectors() {
        let (mut n, mut raised, mut flagged, mut wonder, mut marked) = (0, 0, 0, 0, 0);
        for l in VECTORS.lines().filter(|l| !l.starts_with('#')) {
            let (input, output) = l.split_once(" -> ").unwrap();
            let seed: u32 = input.parse().unwrap();
            let (inputs, map, mut g) = case(seed);
            let got = capture_partisans(&inputs, &map, &mut || g.below(32768) as i32);
            assert_eq!(line(&got), output, "{l}");
            n += 1;
            raised += usize::from(got.calls.iter().any(|c| c.starts_with("create:")));
            flagged +=
                usize::from(got.writes.iter().any(|(a, _)| {
                    (UNITS..UNITS + UNIT * 16).contains(a) && (a - UNITS) % UNIT == 7
                }));
            wonder += usize::from(got.calls.iter().any(|c| c.starts_with("wonder14:")));
            marked += usize::from(got.writes.contains_key(&(CITIES + 0x0c)));
        }
        assert_eq!(n, 2000);
        assert!(raised > 250 && flagged > 100 && wonder > 400 && marked > 1500);
    }
}
