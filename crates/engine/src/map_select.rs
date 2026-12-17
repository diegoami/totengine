//! Original map selector `0x56e2c3(map, redraw, force)` (#566) from the unpatched `civ2.bak`, checked by
//! `tools/palette_selector_check.py` (evidence §Palette routines and map selector).
//!
//! A map below 0 is the last map index `[0x6705ae]`, one above it map 0; the current map `[0x6762f8]` again
//! without `force` does nothing but the optional redraw call. Otherwise the working globals (`0x60765e`,
//! `0x60765f`, words `0x607660`/`0x607662`) are saved into the per-map arrays for the current map and loaded
//! from the new map's; the per-map pointers and tables are loaded into the working copies; 18 blocks are copied
//! from the new map's record into the working areas ([`COPIES`]); the current map becomes the new one; and 22
//! windows are redrawn, each asked (`0x40d166`) until it answers with a window bit (`0x1004000`, a
//! `0x40d1d7` in between), then drawn by `0x58af9c` (side flag `[0x5cecf4]` set and bit 24 of the answer clear) or else `0x58a338`. The drawing, window and redraw callees are
//! recorded (`w166:i`, `w1d7:i`, `a338:ecx`, `af9c:a:b:ecx`, `7774:ecx`).

use std::collections::BTreeMap;

/// The 18 block copies `(destination, source base, stride per map, length)`.
pub const COPIES: [(u32, u32, u32, u32); 18] = [
    (0x5d11e8, 0x66f8b0, 0x318, 0x318),
    (0x5f1500, 0x6716c8, 0x2ec, 0x2ec),
    (0x5f1a20, 0x66ac50, 0x2ec, 0x2ec),
    (0x5f1d10, 0x66b800, 0x2ec, 0x2ec),
    (0x5f2340, 0x676398, 0x5d8, 0x5d8),
    (0x5ed308, 0x674eb8, 0xcc, 0xcc),
    (0x5e9828, 0x678e18, 0x44, 0x44),
    (0x5e7590, 0x678f38, 0x44, 0x44),
    (0x5ef5f8, 0x667400, 0x44, 0x44),
    (0x5eae88, 0x677af8, 0x4c8, 0x4c8),
    (0x5ef5b0, 0x67a1c8, 0x44, 0x44),
    (0x5e8a58, 0x667510, 0xdd0, 0xdd0),
    (0x5e7150, 0x6751e8, 0x440, 0x440),
    (0x5ef688, 0x66c3b0, 0x440, 0x440),
    (0x5f0ae0, 0x6790c8, 0x440, 0x440),
    (0x5ed468, 0x6705c8, 0x440, 0x440),
    (0x5ec5b8, 0x672868, 0x880, 0x880),
    (0x5e7740, 0x674a68, 0x110, 0x110),
];

/// The data the selector reads and the answers of the window callees.
pub struct SelectInputs<'a> {
    /// The byte at an address of the data region (`0x5c0000..0x680000`).
    pub read: &'a dyn Fn(u32) -> u8,
    pub map: i32,
    pub redraw: bool,
    pub force: bool,
    /// `[0x6705ae]`, signed.
    pub last: i32,
    /// `[0x6762f8]`.
    pub cur: i32,
    /// `[0x5cecf4]` and the table pointer `[0x5cecf0]`.
    pub side: u32,
    pub table: u32,
    /// The window question's answers: the first, then every later one (`| 0x4000` is added).
    pub first: [u32; 22],
    pub asks: [u32; 22],
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Select {
    pub writes: BTreeMap<u32, u8>,
    pub calls: Vec<String>,
}

struct Mem<'a> {
    read: &'a dyn Fn(u32) -> u8,
    writes: BTreeMap<u32, u8>,
}

impl Mem<'_> {
    fn byte(&self, a: u32) -> u8 {
        self.writes
            .get(&a)
            .copied()
            .unwrap_or_else(|| (self.read)(a))
    }

    fn get(&self, a: u32, n: u32) -> u32 {
        (0..n).fold(0, |v, k| v | u32::from(self.byte(a + k)) << (8 * k))
    }

    fn put(&mut self, a: u32, n: u32, v: u32) {
        for k in 0..n {
            self.writes.insert(a + k, (v >> (8 * k)) as u8);
        }
    }
}

/// `0x56e2c3`.
pub fn select_map(i: &SelectInputs) -> Select {
    let mut m = Mem {
        read: i.read,
        writes: BTreeMap::new(),
    };
    let mut calls = Vec::new();
    let mut map = i.map;
    if map < 0 {
        map = i.last;
    }
    if i.last < map {
        map = 0;
    }
    if !i.force && i.cur == map {
        if i.redraw {
            calls.push("7774:61f3f0".to_string());
        }
        return Select {
            writes: m.writes,
            calls,
        };
    }
    let (cur, new) = (i.cur as u32, map as u32);
    m.put(0x5deb00, 1, 0);
    let v = m.get(0x60765e, 1);
    m.put(0x607784 + cur, 1, v);
    let v = m.get(0x60765f, 1);
    m.put(0x607788 + cur, 1, v);
    let v = m.get(0x607660, 2);
    m.put(0x60778c + 2 * cur, 2, v);
    let v = m.get(0x607662, 2);
    m.put(0x607794 + 2 * cur, 2, v);
    let v = m.get(0x607784 + new, 1);
    m.put(0x60765e, 1, v);
    let v = m.get(0x607788 + new, 1);
    m.put(0x60765f, 1, v);
    let v = m.get(0x60778c + 2 * new, 2);
    m.put(0x607660, 2, v);
    let v = m.get(0x607794 + 2 * new, 2);
    m.put(0x607662, 2, v);
    let v = m.get(0x670520 + 36 * new, 4);
    m.put(0x6705b0, 4, v);
    let v = m.get(0x6762e8 + 4 * new, 4);
    m.put(0x5deaa8, 4, v);
    for c in 1..8u32 {
        let v = m.get(0x676318 + 32 * new + 4 * c, 4);
        m.put(0x5dead0 + 4 * c, 4, v);
        let v = m.get(0x679048 + 32 * new + 4 * c, 4);
        m.put(0x5deab0 + 4 * c, 4, v);
    }
    for (dst, src) in [
        (0x6705b4, 0x670524),
        (0x6705b8, 0x670528),
        (0x6705bc, 0x67052c),
        (0x6705c0, 0x670530),
    ] {
        let v = m.get(src + 36 * new, 4);
        m.put(dst, 4, v);
    }
    for (dst, src) in [
        (0x5deaf0, 0x674ea8),
        (0x5deaf4, 0x672850),
        (0x5deaf8, 0x678f28),
        (0x5deafc, 0x676300),
    ] {
        let v = m.get(src + 4 * new, 4);
        m.put(dst, 4, v);
    }
    let v = m.get(0x670518 + 36 * new, 2);
    m.put(0x6705a8, 2, v);
    for (dst, base, stride, len) in COPIES {
        let src = base + stride * new;
        let bytes: Vec<u8> = (0..len).map(|k| m.byte(src + k)).collect();
        for (k, b) in bytes.into_iter().enumerate() {
            m.writes.insert(dst + k as u32, b);
        }
    }
    m.put(0x6762f8, 4, new);
    for w in 0..22usize {
        m.put(0x5e45e0 + 4 * w as u32, 4, 0);
        let mut asked = 0;
        let r = loop {
            calls.push(format!("w166:{w}"));
            let r = if asked == 0 {
                i.first[w]
            } else {
                i.asks[w] | 0x4000
            };
            asked += 1;
            if r & 0x1004000 != 0 {
                break r;
            }
            calls.push(format!("w1d7:{w}"));
        };
        let (q, r2) = (w as u32 / 11, w as u32 % 11);
        let ecx = 0x672278 + 136 * r2 + 68 * q;
        if i.side == 0 || (r >> 24) & 1 != 0 {
            calls.push(format!("a338:{ecx:x}"));
        } else {
            let entry = m.get(i.table + (r & 0x3ff) * 4, 4) as i32;
            calls.push(format!("af9c:{}:{entry}:{ecx:x}", i.side as i32));
        }
    }
    m.put(0x5deb00, 1, 1);
    if i.redraw {
        calls.push("7774:61f3f0".to_string());
    }
    Select {
        writes: m.writes,
        calls,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const VECTORS: &str = include_str!("../../../docs/evidence/palette-selector-vectors.txt");

    struct Lcg(u32);

    impl Lcg {
        fn below(&mut self, n: u32) -> u32 {
            self.0 = self.0.wrapping_mul(1664525).wrapping_add(1013904223);
            (self.0 >> 16) % n
        }
    }

    /// `fill_byte` of `tools/palette_selector_check.py`.
    fn fill(seed: u32, a: u32) -> u8 {
        let mut v = a
            .wrapping_mul(2654435761)
            .wrapping_add(seed.wrapping_mul(40503))
            .wrapping_add(12345);
        v ^= v >> 15;
        v = v.wrapping_mul(2246822519);
        v ^= v >> 13;
        (v >> 8) as u8
    }

    fn fnv(w: &BTreeMap<u32, u8>) -> u64 {
        let mut h: u64 = 0xcbf29ce484222325;
        for (a, b) in w {
            for x in a.to_le_bytes().into_iter().chain([*b]) {
                h = (h ^ u64::from(x)).wrapping_mul(0x100000001b3);
            }
        }
        h
    }

    #[test]
    fn native_map_selector_vectors() {
        let mut n = 0;
        for line in VECTORS.lines().filter(|l| l.starts_with("M ")) {
            let (head, tail) = line[2..].split_once(" -> ").unwrap();
            let seed: u32 = head.parse().unwrap();
            let mut g = Lcg(seed);
            let last = g.below(4) as i32;
            let cur = g.below(last as u32 + 1) as i32;
            let arg = g.below(last as u32 + 4) as i32 - 1;
            let force = g.below(2) != 0;
            let redraw = g.below(2) != 0;
            let side = g.below(2);
            let mut asks = [0u32; 22];
            for a in asks.iter_mut() {
                let v = [0, 0x4000, 0x1000000, 0x4000 | 0x1000000][g.below(4) as usize];
                *a = v | g.below(1024);
            }
            let mut first = [0u32; 22];
            for f in first.iter_mut() {
                *f = [0, 0x1000000, 0x4000][g.below(3) as usize] | g.below(1024);
            }
            let read = move |a: u32| -> u8 {
                let ov = [
                    (0x6705ae, last as u32, 2),
                    (0x6762f8, cur as u32, 4),
                    (0x5cecf4, side, 4),
                    (0x5cecf0, 0x640000, 4),
                ];
                for (base, v, len) in ov {
                    if (base..base + len).contains(&a) {
                        return (v >> (8 * (a - base))) as u8;
                    }
                }
                fill(seed, a)
            };
            let out = select_map(&SelectInputs {
                read: &read,
                map: arg,
                redraw,
                force,
                last,
                cur,
                side,
                table: 0x640000,
                first,
                asks,
            });
            let mut parts = tail.splitn(4, ' ');
            let nw: usize = parts.next().unwrap().parse().unwrap();
            let h = parts.next().unwrap();
            let scal = parts.next().unwrap();
            let calls: Vec<String> = parts
                .next()
                .unwrap()
                .split(' ')
                .filter(|c| *c != "-")
                .map(str::to_string)
                .collect();
            assert_eq!(out.writes.len(), nw, "write count of case {seed}");
            assert_eq!(format!("{:x}", fnv(&out.writes)), h, "hash of case {seed}");
            assert_eq!(out.calls, calls, "calls of case {seed}");
            let get = |a: u32, k: u32| {
                (0..k).fold(0u32, |v, j| {
                    let b = out
                        .writes
                        .get(&(a + j))
                        .copied()
                        .unwrap_or_else(|| read(a + j));
                    v | u32::from(b) << (8 * j)
                })
            };
            let want = format!(
                "cur={},g5e={},g5f={},w660={},w662={}",
                get(0x6762f8, 4) as i32,
                get(0x60765e, 1),
                get(0x60765f, 1),
                get(0x607660, 2),
                get(0x607662, 2)
            );
            assert_eq!(want, scal, "scalars of case {seed}");
            n += 1;
        }
        assert!(n >= 500, "only {n}");
    }
}
