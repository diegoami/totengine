//! The second part of the capture dispatcher `0x53c765(city, captor, mode)` (#566), from `0x53d2ee`
//! to `0x53dee9`: what happens to the city itself once the first part (`crate::capital`) is done.
//! It is checked from the unpatched `civ2.bak` (`tools/capture_effects_check.py`, 2,000 native
//! contexts entering the routine at `0x53d2ee` with a fabricated frame, evidence §Capture effects).
//!
//! The part reads from the first part only the three arguments (city, captor, mode) and five
//! locals: the victim, the recapture flag, the loot, and the city's column and row. In order:
//!
//! 1. **A wonder in production** (production `<= -0x28`, no battle) is announced; the notice counts
//!    the victim's other cities building the same wonder.
//! 2. **The city's wonders** (the wonder table `0x444a28`) are announced to humans; wonder 20 also
//!    runs `0x4c6121(captor)`.
//! 3. **The loot** is clamped to the victim's treasury (`0x566a30`); the victim pays and a captor
//!    that is not the barbarians receives it.
//! 4. **The city is reset**: its word `+0x1e` is cleared, its flag bits `0x3b` too, and the
//!    victim's count of the unit in production falls by one (a unit, production `>= 0`).
//! 5. **Improvements** 1, 4, 11 and 7 are lost without a recapture; at mode 0 without one every
//!    improvement byte also loses half its bits (`& 0xaa` or `& 0x55` by a `rand()`).
//! 6. **Size**: at mode 0 without a recapture, or above size 1, a point is lost when the city is
//!    larger than 1 or by a chain of tests (who is human, the barbarians' landmass, who sees the
//!    city, the captor's rank against the first human's, a `rand()`); a city of size 0 is destroyed
//!    (`0x43456d`) and the city slot becomes -1.
//! 7. **A surviving city** records the turn in the captor's word `0x5f68b6`, sweeps the 21 tiles
//!    around it (shown to the captor; a barbarian captor also reveals them), changes owner and marks
//!    what the victim knew; every city then claims its tile for the captor and asks the map for a
//!    redraw of both owners' tiles.
//!
//! Like [`crate::civil_war`] the result is a memory-write list (every byte written, final values)
//! plus the callees not ported, recorded as strings (`ui:ADDR`, `net:`, `msg:`, `wonder20:`, `ai:`,
//! `sweep-start`, `see:`, `reveal:`, `sweep-end`, `known:`, `aihook:`, `claim:`, `note:`, `tile:`,
//! `destroy:`, `rand`). Nothing calls this yet: `capture_city` keeps its own policy.

use crate::site::SiteMap;
use std::collections::BTreeMap;

const CIV: u32 = 3348;
const CITIES: u32 = 0x5fd150;
const CITY: u32 = 92;

/// A city as this part reads it: the position, the owner byte `+0xa`, the size byte `+0xb`, the flag
/// dword `+6`, the word `+0x1e`, the byte `+0xe` (who sees it), the five improvement bytes from `+0x36`,
/// the production byte `+0x3b` and the record's live dword.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EffCity {
    pub x: i32,
    pub y: i32,
    pub map: i32,
    pub owner: i8,
    pub size: u8,
    pub prod: u8,
    pub flags: u32,
    pub word_1e: u16,
    pub improvements: [u8; 5],
    pub seen: u8,
    pub live: bool,
}

/// What the part reads besides the world's tiles.
#[derive(Debug, Clone)]
pub struct EffInputs {
    pub city: usize,
    pub captor: usize,
    pub mode: i32,
    pub victim: usize,
    pub recapture: bool,
    pub loot: i32,
    pub x: i32,
    pub y: i32,
    /// The human mask `0x60765b`, the ranks `0x607772`, the first human `0x607771`, the screen's civ
    /// `0x67a6e0`, the network mode `0x607652`, the battle word `0x6031b8`, the AI-hook flag
    /// `0x5d0a0c` and the turn `0x607648`.
    pub humans: u8,
    pub ranks: [u8; 8],
    pub first_human: usize,
    pub current: i32,
    pub net: u8,
    pub battle: bool,
    pub hook: bool,
    pub turn: i16,
    pub gold: [i32; 8],
    /// The per-type unit counts `0x5f6a20` and the landmass table `0x5f6e70` of each civ.
    pub unit_types: Vec<Vec<u8>>,
    pub landmass_present: Vec<Vec<u8>>,
    /// The city of each wonder `0x444a28(i)`.
    pub wonders: [i32; 28],
    /// The sweep's offsets `0x5d1620`/`0x5d1650`.
    pub offsets: [(i8, i8); 21],
    pub cities: Vec<EffCity>,
}

/// The effects: the writes (final values), the callees not ported, and the city slot afterwards
/// (-1 when it was destroyed).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Effects {
    pub writes: BTreeMap<u32, u8>,
    pub calls: Vec<String>,
    pub city: i32,
}

struct Out(BTreeMap<u32, u8>);

impl Out {
    fn bytes(&mut self, address: u32, v: &[u8]) {
        for (k, b) in v.iter().enumerate() {
            self.0.insert(address + k as u32, *b);
        }
    }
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

/// `0x566a30(value, lo, hi)`.
fn clamp(v: i32, lo: i32, hi: i32) -> i32 {
    hi.min(v.max(lo))
}

/// The second part of `0x53c765`; `rand` is the CRT `rand()` (`0x5b11d0`).
pub fn capture_effects(i: &EffInputs, map: &SiteMap, rand: &mut dyn FnMut() -> i32) -> Effects {
    let mut o = Out(BTreeMap::new());
    let mut calls: Vec<String> = Vec::new();
    let mut cities = i.cities.clone();
    let (mut c, k, v) = (i.city as i32, i.captor, i.victim);
    let active = map.active as i32;
    let human = |civ: usize| i.humans & (1u8 << civ) != 0;
    let ui = |calls: &mut Vec<String>, addr: &str| calls.push(format!("ui:{addr}"));
    let dialog = |calls: &mut Vec<String>| {
        for a in ["42f8d0", "5590e8", "5590c4", "409580", "5590c4"] {
            calls.push(format!("ui:{a}"));
        }
    };
    let city = &cities[i.city];
    let prod = i32::from(city.prod as i8);
    // 1. A wonder in production.
    if prod <= -0x28 && !i.battle {
        let a = -prod;
        let n = cities
            .iter()
            .enumerate()
            .filter(|(j, o)| {
                o.live
                    && o.map == active
                    && *j != i.city
                    && i32::from(o.owner) == v as i32
                    && o.prod == city.prod
            })
            .count() as i32;
        for a in ["47a074", "40cef0", "41f4b8", "41b080"] {
            ui(&mut calls, a);
        }
        if n == 0 {
            ui(&mut calls, "42f8d0");
            if i.net >= 3 {
                calls.push(format!("net:14:3:0:{a}:8"));
            }
        } else {
            ui(&mut calls, "4094d0");
            ui(&mut calls, "4094f0");
            ui(&mut calls, "40cec0");
            ui(&mut calls, "42f8d0");
            if clamp(n, 1, 2) == 1 {
                calls.push(format!(
                    "net:{}:3:0:{a}:0",
                    if i.net >= 3 { "4b" } else { "4c" }
                ));
            }
        }
        for a in ["5590e8", "5590c4", "409580", "5590c4"] {
            ui(&mut calls, a);
        }
    }
    // 2. The wonders of the city.
    if (human(k) || human(v)) && !i.battle {
        for w in 0..28usize {
            if i.wonders[w] != c {
                continue;
            }
            ui(&mut calls, "41f4b8");
            ui(&mut calls, "4094d0");
            if w < 7 || w == 0x13 || w == 0x14 || w >= 0x17 {
                ui(&mut calls, "409520");
                ui(&mut calls, "40cdf0");
            }
            ui(&mut calls, "40cef0");
            if human(v) && i.net >= 3 && i.current != v as i32 {
                calls.push(format!("net:1a:3:0:{}:0", w + 0x28));
            }
            // (The original asks the battle word again here; the loop already requires it clear.)
            if i.current == k as i32 || i.current == v as i32 {
                dialog(&mut calls);
            }
            if w == 0x14 {
                calls.push(format!("wonder20:{k}"));
            }
        }
    }
    // 3. The loot.
    let loot = clamp(i.loot, 0, i.gold[v]);
    let mut gold = i.gold;
    gold[v] = gold[v].wrapping_sub(loot);
    o.bytes(0x5f68aa + v as u32 * CIV, &gold[v].to_le_bytes());
    if k != 0 {
        gold[k] = gold[k].wrapping_add(loot);
        o.bytes(0x5f68aa + k as u32 * CIV, &gold[k].to_le_bytes());
    }
    if i.current == k as i32 || i.current == v as i32 {
        ui(&mut calls, "532e2a");
    }
    // 4. The city is reset.
    let at = CITIES + CITY * i.city as u32;
    cities[i.city].word_1e = 0;
    o.bytes(at + 0x1e, &0u16.to_le_bytes());
    cities[i.city].flags &= 0xffff_ffc4;
    o.bytes(at + 6, &cities[i.city].flags.to_le_bytes());
    if prod >= 0 {
        let a = 0x5f6a20 + v as u32 * CIV + prod as u32;
        let n = i.unit_types[v][prod as usize].wrapping_sub(1);
        o.bytes(a, &[n]);
    }
    // 5. Improvements.
    let mut improvements = cities[i.city].improvements;
    if !i.recapture {
        for id in [1usize, 4, 0xb, 7] {
            improvements[id >> 3] &= !(1u8 << (id & 7));
            o.bytes(at + 0x36 + (id >> 3) as u32, &[improvements[id >> 3]]);
        }
    }
    if i.mode == 0 && !i.recapture {
        calls.push("rand".to_string());
        let mask = 0xaau8 >> (rand() & 1);
        for b in &mut improvements {
            *b &= mask;
        }
        o.bytes(at + 0x36, &improvements);
    }
    cities[i.city].improvements = improvements;
    // 6. Size.
    let size = i32::from(cities[i.city].size as i8);
    if (i.mode == 0 && !i.recapture) || size > 1 {
        let mut has = false;
        if k == 0 {
            let lm = map.landmass(i.x, i.y, map.active);
            for civ in 1..8 {
                if human(civ) && i.landmass_present[civ].get(lm).copied().unwrap_or(0) != 0 {
                    has = true;
                }
            }
        }
        let dec = if size > 1 {
            true
        } else {
            // A human involved: any captor but the barbarians takes the point, and so do the
            // barbarians unless the victim is human.
            let taken = (human(k) || human(v)) && (k != 0 || !human(v));
            let sure = taken || (k == 0 && !has);
            if sure || cities[i.city].seen & i.humans != 0 || i.ranks[k] == 7 {
                true
            } else if i.ranks[i.first_human] < i.ranks[k] {
                calls.push("rand".to_string());
                rand() & 1 != 0
            } else {
                false
            }
        };
        if dec {
            cities[i.city].size = cities[i.city].size.wrapping_sub(1);
            o.bytes(at + 0xb, &[cities[i.city].size]);
        }
        if cities[i.city].size as i8 == 0 {
            calls.push(format!("destroy:{}:0", i.city));
            c = -1;
        }
    }
    // 7. A surviving city changes hands; the claims follow in every case.
    if c >= 0 {
        o.bytes(0x5f68b6 + k as u32 * CIV, &(i.turn as u16).to_le_bytes());
        calls.push(format!("ai:{k}:5:{}:{}:4", i.x, i.y));
        calls.push("sweep-start".to_string());
        let (flat, width) = (map.flat, map.width);
        for (dx, dy) in i.offsets {
            let tx = wrap_x(flat, width, i32::from(dx) + i.x);
            let ty = i32::from(dy) + i.y;
            if !map.inside(tx, ty) {
                continue;
            }
            calls.push(format!("see:{tx}:{ty}:{k}:1:{active}"));
            if k == 0 {
                calls.push(format!("reveal:{tx}:{ty}:1:1:1:{active}"));
            }
        }
        calls.push("sweep-end".to_string());
        cities[i.city].owner = k as i8;
        o.bytes(at + 0xa, &[k as u8]);
        calls.push(format!("known:{}:{v}", i.city));
        if i.hook {
            calls.push(format!("aihook:{}:{k}:{v}:{}", at + 0x22, i.mode));
        }
    }
    calls.push(format!("claim:{}:{}:{k}:1:{active}", i.x, i.y));
    if i.current == k as i32 || i.current == v as i32 {
        calls.push("note:5".to_string());
    }
    for a in ["40cef0", "41f4b8", "41f4b8"] {
        ui(&mut calls, a);
    }
    calls.push(format!("tile:{}:{}:{k}:{active}", i.x, i.y));
    calls.push(format!("tile:{}:{}:{v}:{active}", i.x, i.y));
    if i.net >= 3 {
        calls.push("net490851:ff".to_string());
        calls.push("msg:82:0:0:0".to_string());
        calls.push("sleep:1388".to_string());
    }
    Effects {
        writes: o.0,
        calls,
        city: c,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const VECTORS: &str = include_str!("../../../docs/evidence/capture-effects-vectors.txt");

    /// The case generator of `tools/capture_effects_check.py` (`Lcg`, `random_case`), draw for draw.
    struct Lcg(u32);

    impl Lcg {
        fn below(&mut self, n: u32) -> u32 {
            self.0 = self.0.wrapping_mul(1664525).wrapping_add(1013904223);
            (self.0 >> 16) % n
        }
    }

    fn case(seed: u32) -> (EffInputs, SiteMap<'static>, Lcg) {
        const SIZES: [u8; 8] = [0, 1, 1, 2, 3, 5, 127, 200];
        const PRODS: [i8; 8] = [-0x30, -0x28, -0x28, -0x10, 0, 1, 5, 0x30];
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
        let recapture = g.below(4) == 0;
        let loot = [0, 1, 50, 200, 999, 5000][g.below(6) as usize];
        let _alive = g.below(256);
        let humans = match g.below(4) {
            0 => 1u8 << g.below(8),
            1 => 2,
            _ => g.below(256) as u8,
        };
        let mut ranks = [0u8; 8];
        for r in &mut ranks {
            *r = g.below(8) as u8;
        }
        let first_human = g.below(8) as usize;
        let current = g.below(8) as i32;
        let net = [0u8, 0, 3, 4][g.below(4) as usize];
        let battle = g.below(8) == 0;
        let hook = g.below(2) != 0;
        let turn = g.below(300) as i16;
        let mut gold = [0i32; 8];
        for x in &mut gold {
            *x = g.below(3000) as i32;
        }
        let _word_68b6 = g.below(65536);
        let ncity = 2 + g.below(7) as usize;
        let mut cities = Vec::new();
        for _ in 0..ncity {
            let x = g.below(width as u32) as i32;
            let y = g.below(height as u32) as i32;
            let cmap = i32::from(g.below(8) == 0);
            let owner = if g.below(10) < 7 {
                victim as i8
            } else {
                g.below(8) as i8
            };
            let size = SIZES[g.below(8) as usize];
            let prod = PRODS[g.below(8) as usize] as u8;
            let lo = g.below(256);
            let flags = lo | (g.below(256) << 8);
            let word_1e = g.below(65536) as u16;
            let mut improvements = [0u8; 5];
            for b in &mut improvements {
                *b = g.below(256) as u8;
            }
            let seen = g.below(256) as u8;
            let live = g.below(8) != 0;
            cities.push(EffCity {
                x,
                y,
                map: cmap,
                owner,
                size,
                prod,
                flags,
                word_1e,
                improvements,
                seen,
                live,
            });
        }
        let target = g.below(ncity as u32) as usize;
        cities[target].owner = victim as i8;
        cities[target].live = true;
        cities[target].map = 0;
        if g.below(2) != 0 {
            cities[target].prod = [-0x30i8, -0x28, 3, 7][g.below(4) as usize] as u8;
        }
        for k in 0..ncity {
            if k != target && g.below(2) != 0 {
                cities[k].prod = cities[target].prod;
            }
        }
        let unit_types: Vec<Vec<u8>> = (0..8)
            .map(|_| (0..80).map(|_| g.below(4) as u8).collect())
            .collect();
        let landmass_present: Vec<Vec<u8>> = (0..8)
            .map(|_| (0..4).map(|_| g.below(2) as u8).collect())
            .collect();
        let mut wonders = [-1i32; 28];
        for w in &mut wonders {
            if g.below(6) == 0 {
                *w = target as i32;
            }
        }
        let mut offsets = [(0i8, 0i8); 21];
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
        let (x, y) = (cities[target].x, cities[target].y);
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
        let inputs = EffInputs {
            city: target,
            captor,
            mode,
            victim,
            recapture,
            loot,
            x,
            y,
            humans,
            ranks,
            first_human,
            current,
            net,
            battle,
            hook,
            turn,
            gold,
            unit_types,
            landmass_present,
            wonders,
            offsets,
            cities,
        };
        (inputs, map, g)
    }

    fn line(e: &Effects) -> String {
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

    /// `tools/capture_effects_check.py`: the second part on 2,000 seeded contexts, every byte
    /// written and every callee not run compared.
    #[test]
    fn native_capture_effects_vectors() {
        let (mut n, mut destroyed, mut wonder20, mut hooked) = (0, 0, 0, 0);
        for l in VECTORS.lines().filter(|l| !l.starts_with('#')) {
            let (input, output) = l.split_once(" -> ").unwrap();
            let seed: u32 = input.parse().unwrap();
            let (inputs, map, mut g) = case(seed);
            let got = capture_effects(&inputs, &map, &mut || g.below(32768) as i32);
            assert_eq!(line(&got), output, "{l}");
            n += 1;
            destroyed += usize::from(got.city < 0);
            wonder20 += usize::from(got.calls.iter().any(|c| c.starts_with("wonder20")));
            hooked += usize::from(got.calls.iter().any(|c| c.starts_with("aihook")));
        }
        assert_eq!(n, 2000);
        assert!(destroyed > 100 && wonder20 > 150 && hooked > 500);
    }
}
