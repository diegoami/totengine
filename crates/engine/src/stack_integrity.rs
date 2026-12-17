//! Original stack integrity check `0x568860(slot)` (#566), with the unlink `0x569547` and the placement
//! `0x569856` it uses to repair a cycle, from the unpatched `civ2.bak`.
//!
//! The stack walkers and the unit routines call the check before they trust a unit's links.
//!
//! * A slot outside `0..0x802` raises the fatal box `0x59769b` (recorded as `fatal`; the original does
//!   not come back from it) and nothing else is modelled for it; the busy flag `[0x65be78]` ends the check
//!   with 1 at once.
//! * The chain along the next links `+0x1c` is counted (`0x56b64b(slot, 0xb)`, which does not call the
//!   check). **0x800 or more is a cycle**: the cycle is logged and every unit from the slot round to the
//!   slot (or to the end of the chain) is unlinked (`0x569547`) and placed again (`0x569856`), each from
//!   the next unit it saw before unlinking; the placement checks the stack it finds, so the check runs
//!   again inside.
//! * Then, for the slot, four walks cut what is wrong, each logging (`0x58fa59(text, unit)`, recorded as
//!   `log:kind:unit`), clearing the unit's link and the far end's back link when it points at the unit,
//!   and moving on to the far end: the previous links to a dead unit (`+0x1e` is 0), the next links **from**
//!   a dead unit (the original tests the unit it stands on there, not the far end), the previous links to a
//!   unit on another tile, the next links likewise. Any cut makes the
//!   answer 0, else 1.
//!
//! Like [`crate::unit_place`] the result is a memory-write list (final byte values) replayed against a
//! Unicorn write log (`tools/stack_check_check.py`, evidence §Stack integrity check). Not run: the network
//! branches (`[0x607652] >= 3`) of the unlink. One map.

use std::collections::BTreeMap;

const UNITS: u32 = 0x607c58;
const TILES: u32 = 0x740000;

/// One unit record as the check reads it (positions are the signed words `+0`, `+2`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SUnit {
    pub x: i32,
    pub y: i32,
    /// The map word `+4`.
    pub map: i32,
    pub owner: i8,
    /// The id dword `+0x1e` is not 0.
    pub live: bool,
    /// The link words `+0x1a` and `+0x1c` (-1 at the ends).
    pub prev: i16,
    pub next: i16,
}

#[derive(Debug, Clone)]
pub struct StackInputs {
    pub width: i32,
    pub height: i32,
    /// `[0x65be78]`.
    pub busy: bool,
    pub slot: usize,
    pub units: Vec<SUnit>,
    /// The map's 6-byte tile records (byte `+1` holds the unit flag, `+5` the owner nibble).
    pub tiles: Vec<[u8; 6]>,
}

/// The check's effects: the answer, every byte written (final values) and the callees not ported.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Check {
    pub answer: i32,
    pub writes: BTreeMap<u32, u8>,
    pub calls: Vec<String>,
}

struct St {
    width: i32,
    height: i32,
    busy: bool,
    units: Vec<SUnit>,
    tiles: Vec<[u8; 6]>,
    writes: BTreeMap<u32, u8>,
    calls: Vec<String>,
}

fn lnk(v: i16) -> i32 {
    i32::from(v)
}

impl St {
    fn word(&mut self, address: u32, v: u16) {
        for (k, b) in v.to_le_bytes().into_iter().enumerate() {
            self.writes.insert(address + k as u32, b);
        }
    }

    fn set_prev(&mut self, u: usize, v: i16) {
        self.units[u].prev = v;
        self.word(UNITS + 40 * u as u32 + 0x1a, v as u16);
    }

    fn set_next(&mut self, u: usize, v: i16) {
        self.units[u].next = v;
        self.word(UNITS + 40 * u as u32 + 0x1c, v as u16);
    }

    fn inside(&self, x: i32, y: i32) -> bool {
        y >= 0 && self.height > y && x >= 0 && self.width > x
    }

    fn cell(&self, x: i32, y: i32) -> usize {
        ((self.width >> 1) * y + (x >> 1)) as usize
    }

    fn put_tile(&mut self, x: i32, y: i32, offset: usize, v: u8) {
        let c = self.cell(x, y);
        self.tiles[c][offset] = v;
        self.writes.insert(TILES + 6 * c as u32 + offset as u32, v);
    }

    /// `0x56b64b(slot, 0xb)`: the length of the next-link chain, capped at 0x800.
    fn chain_len(&self, mut u: i32) -> i32 {
        let mut n = 0;
        while u >= 0 && n < 0x800 {
            n += 1;
            u = lnk(self.units[u as usize].next);
        }
        n
    }

    /// `0x569547(slot, 0)` for a game that is not networked.
    fn unplace(&mut self, slot: usize) {
        for k in 0..4 {
            self.writes.insert(0x65be38 + k, 0);
        }
        let me = self.units[slot];
        let mut done = false;
        if lnk(me.prev) >= 0 {
            self.set_next(me.prev as usize, me.next);
            done = true;
        }
        if lnk(me.next) >= 0 {
            self.set_prev(me.next as usize, me.prev);
            done = true;
        }
        self.set_prev(slot, -1);
        self.set_next(slot, -1);
        if !done && self.inside(me.x, me.y) {
            let flags = self.tiles[self.cell(me.x, me.y)][1] & 0xfe;
            self.put_tile(me.x, me.y, 1, flags);
        }
        let v = -(25 * (4 * i32::from(me.owner) + 4));
        let base = UNITS + 40 * slot as u32;
        self.word(base, v as u16);
        self.word(base + 2, v as u16);
        self.word(base + 4, v as u16);
        self.units[slot].x = v as i16 as i32;
        self.units[slot].y = v as i16 as i32;
        self.units[slot].map = v as i16 as i32;
    }

    /// `0x569856(slot, x, y, map, 0)`.
    fn place(&mut self, slot: usize, x: i32, y: i32, map: i32) {
        for k in 0..4 {
            self.writes.insert(0x65be3c + k, 0);
        }
        let owner = self.units[slot].owner;
        let found = self
            .units
            .iter()
            .position(|e| e.live && e.map == map && e.x == x && e.y == y && e.owner == owner);
        let mut head: i32 = -1;
        if let Some(k) = found {
            self.check(k as i32);
            let mut cur = k;
            loop {
                let prev = lnk(self.units[cur].prev);
                if prev < 0 || prev as usize == cur {
                    break;
                }
                cur = prev as usize;
            }
            head = cur as i32;
        }
        let base = UNITS + 40 * slot as u32;
        self.word(base, x as u16);
        self.word(base + 2, y as u16);
        self.word(base + 4, map as u16);
        self.units[slot].x = x;
        self.units[slot].y = y;
        self.units[slot].map = map;
        self.set_prev(slot, -1);
        self.set_next(slot, head as i16);
        if head >= 0 {
            self.set_prev(head as usize, slot as i16);
        } else if self.inside(x, y) {
            let c = self.cell(x, y);
            let t = self.tiles[c];
            self.put_tile(x, y, 1, t[1] | 1);
            let nibble = if (0..=8).contains(&owner) {
                owner as u8
            } else {
                0xf
            };
            self.put_tile(x, y, 5, (t[5] & 0xf) | (nibble << 4));
        }
    }

    fn log(&mut self, kind: &str, unit: usize) {
        self.calls.push(format!("log:{kind}:{unit}"));
    }

    /// `0x568860`.
    fn check(&mut self, slot: i32) -> i32 {
        if !(0..0x802).contains(&slot) {
            self.calls.push("fatal".into());
            return 1;
        }
        if self.busy {
            return 1;
        }
        let mut ok = 1;
        let start = slot as usize;
        if self.chain_len(slot) >= 0x800 {
            self.log("cycle", start);
            ok = 0;
            let mut cur = slot;
            let mut saved = lnk(self.units[cur as usize].next);
            while cur >= 0 {
                let u = self.units[cur as usize];
                self.unplace(cur as usize);
                self.place(cur as usize, u.x, u.y, u.map);
                cur = saved;
                if cur >= 0 {
                    saved = lnk(self.units[cur as usize].next);
                }
                if cur == slot {
                    break;
                }
            }
        }
        // Walk the previous links: a dead unit, then another tile.
        for (back, dead) in [(true, true), (false, true), (true, false), (false, false)] {
            let mut cur = start;
            loop {
                let far = if back {
                    lnk(self.units[cur].prev)
                } else {
                    lnk(self.units[cur].next)
                };
                if far < 0 {
                    break;
                }
                let f = far as usize;
                let bad = if dead {
                    // The previous-link walk tests the far unit, the next-link walk (`0x568a77`)
                    // the unit it stands on.
                    !self.units[if back { f } else { cur }].live
                } else {
                    let (a, b) = (self.units[f], self.units[cur]);
                    a.x != b.x || a.y != b.y || a.map != b.map
                };
                if bad {
                    let kind = match (back, dead) {
                        (true, true) => "prev-dead",
                        (false, true) => "next-dead",
                        (true, false) => "prev-tile",
                        (false, false) => "next-tile",
                    };
                    self.log(kind, cur);
                    ok = 0;
                    if back {
                        self.set_prev(cur, -1);
                        if lnk(self.units[f].next) == cur as i32 {
                            self.set_next(f, -1);
                        }
                    } else {
                        self.set_next(cur, -1);
                        if lnk(self.units[f].prev) == cur as i32 {
                            self.set_prev(f, -1);
                        }
                    }
                }
                cur = f;
            }
        }
        ok
    }
}

/// `0x568860(slot)` for a game that is not networked.
pub fn check_stack(i: &StackInputs) -> Check {
    let mut s = St {
        width: i.width,
        height: i.height,
        busy: i.busy,
        units: i.units.clone(),
        tiles: i.tiles.clone(),
        writes: BTreeMap::new(),
        calls: Vec::new(),
    };
    let answer = s.check(i.slot as i32);
    Check {
        answer,
        writes: s.writes,
        calls: s.calls,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const VECTORS: &str = include_str!("../../../docs/evidence/stack-check-vectors.txt");

    /// The case generator of `tools/stack_check_check.py` (`Lcg`, `random_case`), draw for draw.
    struct Lcg(u32);

    impl Lcg {
        fn next(&mut self) -> u32 {
            self.0 = self.0.wrapping_mul(1664525).wrapping_add(1013904223);
            self.0 >> 16
        }

        fn below(&mut self, n: u32) -> u32 {
            self.next() % n
        }
    }

    fn case(seed: u32, slot_of_line: usize) -> StackInputs {
        let mut g = Lcg(seed);
        let width = 2 * (3 + g.below(4) as i32);
        let height = 3 + g.below(4) as i32;
        let busy = g.below(10) == 0;
        let mut tiles = Vec::new();
        for _ in 0..(width / 2 * height + width / 2 + 2) {
            let flags = if g.below(2) != 0 {
                [0u8, 1, 2, 3, 0x42, 0xc2, 0x80][g.below(7) as usize]
            } else {
                g.below(256) as u8
            };
            let a = g.below(256) as u8;
            let rest: Vec<u8> = (0..4).map(|_| g.below(256) as u8).collect();
            tiles.push([a, flags, rest[0], rest[1], rest[2], rest[3]]);
        }
        let count = 2 + g.below(10) as usize;
        let mut units = Vec::new();
        for _ in 0..count {
            let x = g.below(width.min(4) as u32) as i32;
            let y = g.below(height.min(3) as u32) as i32;
            let owner = g.below(10) as i8;
            let live = g.below(6) != 0;
            units.push(SUnit {
                x,
                y,
                map: 0,
                owner,
                live,
                prev: -1,
                next: -1,
            });
        }
        let mut order: Vec<usize> = (0..count).collect();
        for k in (1..count).rev() {
            let j = g.below(k as u32 + 1) as usize;
            order.swap(k, j);
        }
        let mut last: BTreeMap<(i32, i32), usize> = BTreeMap::new();
        for &k in &order {
            if !units[k].live {
                continue;
            }
            let key = (units[k].x, units[k].y);
            if let Some(&p) = last.get(&key) {
                units[k].prev = p as i16;
                units[p].next = k as i16;
            }
            last.insert(key, k);
        }
        for _ in 0..1 + g.below(4) {
            let kind = g.below(5);
            let i = g.below(count as u32) as usize;
            match kind {
                0 => units[i].live = false,
                1 => units[i].x = (units[i].x + 1) % width,
                2 => units[i].next = g.below(count as u32 + 1) as i16 - 1,
                3 => units[i].prev = g.below(count as u32 + 1) as i16 - 1,
                _ => {
                    let mut t = i;
                    for _ in 0..count {
                        if units[t].next < 0 {
                            break;
                        }
                        t = units[t].next as usize;
                    }
                    units[t].next = i as i16;
                }
            }
        }
        let slot = g.below(count as u32) as usize;
        assert_eq!(slot, slot_of_line, "slot of case {seed}");
        StackInputs {
            width,
            height,
            busy,
            slot,
            units,
            tiles,
        }
    }

    fn parse(line: &str) -> (u32, usize, i32, BTreeMap<u32, u8>, Vec<String>) {
        let (head, tail) = line.split_once(" -> ").unwrap();
        let mut h = head.split(' ');
        let seed: u32 = h.next().unwrap().parse().unwrap();
        let slot: usize = h.next().unwrap().parse().unwrap();
        let mut parts = tail.split(' ');
        let answer: i32 = parts.next().unwrap().parse().unwrap();
        let writes = parts.next().unwrap();
        let mut map = BTreeMap::new();
        if writes != "-" {
            for w in writes.split(',') {
                let (a, v) = w.split_once('=').unwrap();
                map.insert(
                    u32::from_str_radix(a, 16).unwrap(),
                    u8::from_str_radix(v, 16).unwrap(),
                );
            }
        }
        let calls = parts.filter(|c| *c != "-").map(str::to_string).collect();
        (seed, slot, answer, map, calls)
    }

    #[test]
    fn native_stack_integrity_vectors() {
        let mut n = 0;
        for line in VECTORS.lines().filter(|l| !l.starts_with('#')) {
            let (seed, slot, answer, writes, calls) = parse(line);
            let out = check_stack(&case(seed, slot));
            assert_eq!(out.answer, answer, "answer of case {seed}");
            assert_eq!(out.writes, writes, "writes of case {seed}");
            assert_eq!(out.calls, calls, "calls of case {seed}");
            n += 1;
        }
        assert!(n >= 2000, "only {n} vectors");
    }
}
