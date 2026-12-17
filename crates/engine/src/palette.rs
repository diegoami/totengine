//! Original palette routines `0x48c820` (a civ's colour) and `0x58bc6d` (recolour a sprite) from the
//! unpatched `civ2.bak` (#566), checked by `tools/palette_selector_check.py` (evidence §Palette routines and
//! map selector). The wrapper `0x48c7e0` only forwards its four arguments to `0x59bccb`, a drawing call:
//! nothing to port.
//!
//! * [`civ_colour`] `0x48c820(civ)`: the palette dword `[0x606da4 + 16 * idx]`, where `idx` is the word
//!   `[0x606f4e + 60 * leader]` and `leader` the civ's leader word `[0x5f68ae + 3348 * civ]`; **civ 0 takes palette entry 0 directly**.
//! * [`recolour`] `0x58bc6d(old, new)` (thiscall on a sprite object): the object's buffer (`+0x38`) is locked
//!   when it is not (a log `0x58fa3b` after the lock `0x59a009(+0x34)`), then for each of `bottom - top` rows
//!   (`0x402a30`: words `+0x1c` minus `+0x14`) a dword is skipped, the next is the row's byte length, divided
//!   by the unit size (`+0x3c`) into a pixel count, and every 16-bit pixel equal to `old` becomes `new`; a
//!   buffer it locked is released (`0x59a039(+0x34)`, whose answer, 0 here, becomes `+0x38`).

use std::collections::BTreeMap;

/// `0x48c820` over the three tables it reads.
pub fn civ_colour(
    civ: usize,
    leader_of: impl Fn(usize) -> i16,
    colour_index_of: impl Fn(i32) -> i16,
    palette: impl Fn(i32) -> u32,
) -> u32 {
    // Civ 0 takes palette entry 0 itself (`0x48c861`), not a leader's colour index.
    let index = if civ == 0 {
        0
    } else {
        i32::from(colour_index_of(i32::from(leader_of(civ))))
    };
    palette(index)
}

/// A sprite object as `0x58bc6d` reads it.
#[derive(Debug, Clone)]
pub struct Sprite {
    pub top: i32,
    pub bottom: i32,
    pub size: i32,
    pub unit: i32,
    /// `+0x38` is not 0 (the buffer is already locked).
    pub locked: bool,
    /// The locked buffer's bytes.
    pub data: Vec<u8>,
}

/// The recolour's effects: bytes written, as offsets from the object (the buffer is at `buffer`), and the
/// callees recorded.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Recolour {
    pub writes: BTreeMap<u32, u8>,
    pub calls: Vec<String>,
}

/// The address `0x59a009` answers in the probe (the object's buffer offset).
pub const BUFFER_OFFSET: u32 = 0x1000;
/// The log text address `0x5e0644`.
const LOG_TEXT: i32 = 0x5e0644;

/// `0x58bc6d(old, new)`.
pub fn recolour(s: &Sprite, old: u16, new: u16) -> Recolour {
    let mut writes = BTreeMap::new();
    let mut calls = Vec::new();
    let mut buffer_locked_here = false;
    if !s.locked {
        buffer_locked_here = true;
        calls.push(format!("lock:{}", s.size));
        for (k, b) in (BUFFER_OFFSET + 0x720000)
            .to_le_bytes()
            .into_iter()
            .enumerate()
        {
            writes.insert(0x38 + k as u32, b);
        }
        calls.push(format!("log:{LOG_TEXT}"));
    }
    let mut p = 0usize;
    let word = |data: &[u8], at: usize| -> u32 {
        let mut b = [0u8; 4];
        for (k, v) in b.iter_mut().enumerate() {
            *v = data.get(at + k).copied().unwrap_or(0);
        }
        u32::from_le_bytes(b)
    };
    for _ in 0..(s.bottom - s.top) {
        p += 4;
        let len = word(&s.data, p) as i32;
        let mut m = len / s.unit;
        p += 4;
        while m > 0 {
            m -= 1;
            let pixel = word(&s.data, p) as u16;
            if pixel == old {
                for (k, b) in new.to_le_bytes().into_iter().enumerate() {
                    writes.insert(BUFFER_OFFSET + (p + k) as u32, b);
                }
            }
            p += 2;
        }
    }
    if buffer_locked_here {
        calls.push(format!("unlock:{}", s.size));
        for k in 0..4 {
            writes.insert(0x38 + k, 0);
        }
    }
    Recolour { writes, calls }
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

    #[test]
    fn native_civ_colour_vectors() {
        let mut n = 0;
        for line in VECTORS.lines().filter(|l| l.starts_with("C ")) {
            let (head, want) = line[2..].split_once(" -> ").unwrap();
            let seed: u32 = head.parse().unwrap();
            let mut g = Lcg(seed);
            let civ = g.below(8) as usize;
            let leader = g.below(24) as i16;
            let idx = g.below(32) as i16;
            let colour = (g.below(65536) << 16) | g.below(65536);
            let got = civ_colour(
                civ,
                |_| leader,
                |l| if l == i32::from(leader) { idx } else { 0 },
                |i| if i == i32::from(idx) { colour } else { 0 },
            );
            assert_eq!(got.to_string(), want, "colour of case {seed}");
            n += 1;
        }
        assert!(n >= 1000, "only {n}");
    }

    fn parse_writes(s: &str) -> BTreeMap<u32, u8> {
        let mut m = BTreeMap::new();
        if s != "-" {
            for w in s.split(',') {
                let (a, v) = w.split_once('=').unwrap();
                m.insert(
                    u32::from_str_radix(a, 16).unwrap(),
                    u8::from_str_radix(v, 16).unwrap(),
                );
            }
        }
        m
    }

    #[test]
    fn native_recolour_vectors() {
        let mut n = 0;
        for line in VECTORS.lines().filter(|l| l.starts_with("R ")) {
            let (head, tail) = line[2..].split_once(" -> ").unwrap();
            let seed: u32 = head.parse().unwrap();
            let mut g = Lcg(seed);
            let top = g.below(5) as i32;
            let rows = g.below(4) as i32;
            let unit = 1 + g.below(3) as i32;
            let locked = g.below(3) != 0;
            let old = g.below(4) as u16;
            let new = 10 + g.below(5) as u16;
            let mut data = Vec::new();
            for _ in 0..=rows {
                let m = g.below(6);
                let hdr = g.below(65536);
                let px: Vec<u32> = (0..m).map(|_| g.below(4)).collect();
                data.extend_from_slice(&hdr.to_le_bytes());
                data.extend_from_slice(&(m * unit as u32).to_le_bytes());
                for p in px {
                    data.extend_from_slice(&(p as u16).to_le_bytes());
                }
            }
            let size = data.len() as i32;
            let out = recolour(
                &Sprite {
                    top,
                    bottom: top + rows,
                    size,
                    unit,
                    locked,
                    data,
                },
                old,
                new,
            );
            let (w, c) = tail.split_once(' ').unwrap();
            let calls: Vec<String> = c
                .split(' ')
                .filter(|x| *x != "-")
                .map(str::to_string)
                .collect();
            assert_eq!(out.writes, parse_writes(w), "writes of case {seed}");
            assert_eq!(out.calls, calls, "calls of case {seed}");
            n += 1;
        }
        assert!(n >= 1000, "only {n}");
    }
}
