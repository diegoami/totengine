//! Original unit refresh `0x41f704(slot, notify)` (#566), from the unpatched `civ2.bak`.
//!
//! What the game runs after a unit moves, is created or changes owner. From the unit's civ and
//! position it
//!
//! 1. for civ 0 ORs the tile's explored mask into the unit's visibility byte (`+0x0b`);
//! 2. sweeps the 25 tiles of its sight: each is marked explored for the civ (`0x5711c9`) and, for a
//!    civ other than 0, the civ's remembered improvement byte is replaced by the tile's (`0x571819`);
//!    the outer 16 tiles need extended sight that fits the unit's domain;
//! 3. looks at the 8 neighbours: a foreign city there learns the unit (`0x42fa90`, the city's
//!    knowledge bit and remembered size) and sees its stack (`0x56aebe`); a foreign stack and the unit
//!    see each other, wake each other (`0x41f63d` sentry, `0x41f5e4` goto), meet (`0x526aca`) and are
//!    noted for the AI (`0x4796d0`);
//! 4. does the same for the outer ring, where extended sight lets stacks and cities see across;
//! 5. tells the human what was newly seen (`0x467c89`, `0x467d19`, `0x467d9d`, network messages).
//!
//! Like [`crate::unit_place`] the result is a memory-write list ([`Refresh::writes`], final byte
//! values) and the callees not ported, in order ([`Refresh::calls`], `address:args`), replayed
//! against a Unicorn write log (`tools/refresh_check.py`, evidence §Unit refresh). The stack
//! integrity check `0x568860` is answered 1 and not logged (slice 2 ports it; the cases hold
//! consistent stacks), the network globals `0x65b857`/`0x65bbf9`/`0x65bbfa` stay 0 (the tile writers'
//! sends do nothing) and the per-civ network table behind the `0x45711a` messages `0x80`/`0x7f` is 0.
//! One map (`[0x5de648] == 0`).

use std::collections::BTreeMap;

const UNITS: u32 = 0x607c58;
const CITIES: u32 = 0x5fd150;
const TILES: u32 = 0x740000;
const CACHES: u32 = 0x720000;
const CACHE_STEP: u32 = 0x1000;

/// The 25 sight offsets (`0x5d1620`/`0x5d1650`) and the 8 neighbours (`0x5d1600`/`0x5d1610`).
pub(crate) const SIGHT: [(i32, i32); 25] = [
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
    (0, 0),
    (4, 0),
    (-4, 0),
    (0, 4),
    (0, -4),
];

/// One row of the unit-type table as the refresh reads it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TypeRow {
    /// The flags dword `+4` (`1` extended sight, `8` submarine, `0x4000` detects submarines).
    pub flags: u32,
    /// The domain byte `+9` (0 land, 1 air, 2 sea).
    pub domain: i8,
    /// The attack byte `+0xc`.
    pub attack: i8,
    /// The role byte `+0x12`.
    pub role: i8,
}

/// A unit record as the refresh reads it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RUnit {
    pub x: i32,
    pub y: i32,
    pub type_id: usize,
    pub owner: i8,
    /// The visibility byte `+0x0b`.
    pub vis: u8,
    /// The orders byte `+0x11`.
    pub order: u8,
    /// The previous-link word `+0x1a` and the next-link word `+0x1c` (-1 at the ends).
    pub prev: i16,
    pub next: i16,
    pub live: bool,
}

/// A city record as the refresh reads it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RCity {
    pub x: i32,
    pub y: i32,
    pub owner: i8,
    pub size: i8,
    /// The knowledge mask `+0x0e`.
    pub known: u8,
    /// The remembered sizes `+0x0f..+0x16`, by civ.
    pub remembered: [i8; 8],
    pub live: bool,
}

#[derive(Debug, Clone)]
pub struct RefreshInputs {
    pub slot: usize,
    pub notify: bool,
    /// `[0x607652]`, the network mode.
    pub net: u8,
    /// `[0x60765b]`, the human civs' mask.
    pub human: u8,
    /// `[0x67a6e0]`, the civ on screen.
    pub active: i32,
    /// `[0x607657]`.
    pub byte57: u8,
    /// `[0x607640]` and `[0x5f5e50]`.
    pub word640: u16,
    pub word5e50: u16,
    /// `[0x607648]`, signed.
    pub turn: i16,
    pub width: i32,
    pub height: i32,
    /// `[0x607638] & 0x8000`: the map does not wrap.
    pub flat: bool,
    pub types: Vec<TypeRow>,
    /// The treaty words `[civ][other]` (`0x5f68c8 + 3348 * civ + 4 * other`).
    pub treaty: [[u32; 8]; 8],
    /// The active map's 6-byte tile records and the civs' improvement caches (civ 1..7 at index
    /// `civ - 1`).
    pub tiles: Vec<[u8; 6]>,
    pub caches: Vec<Vec<u8>>,
    pub units: Vec<RUnit>,
    pub cities: Vec<RCity>,
}

/// The refresh's effects: every byte written (final values) and the callees not ported, in order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Refresh {
    pub writes: BTreeMap<u32, u8>,
    pub calls: Vec<String>,
    /// Byte `+0x0b` of every unit when it is done.
    pub(crate) seen: Vec<u8>,
}

/// The arguments of a refresh call to `0x4796d0`, on the surface map.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct RefreshNote {
    pub civ: i32,
    pub at: (i32, i32),
    pub kind: i32,
    pub value: i32,
}

/// `1 << civ` as the byte the original tests and stores: 0 for a civ of 8 or more (a tile's owner
/// nibble can say 8).
fn bit(civ: i32) -> u8 {
    if (0..8).contains(&civ) {
        1u8 << civ
    } else {
        0
    }
}

struct Run<'a> {
    i: &'a RefreshInputs,
    tiles: Vec<[u8; 6]>,
    caches: Vec<Vec<u8>>,
    units: Vec<RUnit>,
    cities: Vec<RCity>,
    writes: BTreeMap<u32, u8>,
    calls: Vec<String>,
    /// The treaty words; a meeting may change them under way.
    treaty: [[u32; 8]; 8],
    tell: &'a mut Tell<'a>,
    record_effects: bool,
}

/// What a refresh asks of its caller, in the original's order.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Seen {
    /// `0x4796d0`.
    Note(RefreshNote),
    /// `0x526aca(civ, other)`: the two meet. The caller answers with the treaty words afterwards.
    Meeting { civ: u8, other: u8 },
}

pub(crate) type Tell<'a> = dyn FnMut(Seen) -> Option<[[u32; 8]; 8]> + 'a;

impl Run<'_> {
    fn index(&self, x: i32, y: i32) -> Option<usize> {
        crate::several_maps::tile_index(self.i.width, self.i.height, self.tiles.len(), x, y)
    }

    fn inside(&self, x: i32, y: i32) -> bool {
        self.index(x, y).is_some()
    }

    /// `0x566ae2`: the column of a position that may have wrapped.
    fn wrap(&self, x: i32) -> i32 {
        if self.i.flat {
            x
        } else if x < 0 {
            self.i.width + x
        } else if self.i.width > x {
            x
        } else {
            x - self.i.width
        }
    }

    fn cell(&self, x: i32, y: i32) -> usize {
        self.index(x, y).expect("asked for a tile inside the map")
    }

    fn tile(&self, x: i32, y: i32) -> [u8; 6] {
        self.tiles[self.cell(x, y)]
    }

    fn put_tile(&mut self, x: i32, y: i32, offset: usize, v: u8) {
        let c = self.cell(x, y);
        self.tiles[c][offset] = v;
        if self.record_effects {
            self.writes.insert(TILES + 6 * c as u32 + offset as u32, v);
        }
    }

    /// `0x57012c`: the terrain is ocean (`0x5700ff` is the low nibble of the first byte).
    fn ocean(&self, x: i32, y: i32) -> bool {
        self.tile(x, y)[0] & 0xf == 10
    }

    /// `0x570169`: the owner nibble of the tile, -1 for 15 (or outside the map).
    fn tile_owner(&self, x: i32, y: i32) -> i32 {
        if !self.inside(x, y) {
            return -1;
        }
        let n = i32::from(self.tile(x, y)[5] >> 4);
        if n == 0xf {
            -1
        } else {
            n
        }
    }

    /// `0x57042e`: the owner of a city standing on the tile (flags `& 0xc2 == 2`), else -1.
    fn city_owner(&self, x: i32, y: i32) -> i32 {
        if !self.inside(x, y) || self.tile(x, y)[1] & 0xc2 != 2 {
            return -1;
        }
        self.tile_owner(x, y)
    }

    /// `0x57054f`: the owner of a unit standing on the tile (flag bit 1), else -1.
    fn unit_owner(&self, x: i32, y: i32) -> i32 {
        if self.tile(x, y)[1] & 1 == 0 {
            return -1;
        }
        self.tile_owner(x, y)
    }

    /// `0x570599`.
    fn city_or_unit_owner(&self, x: i32, y: i32) -> i32 {
        let c = self.city_owner(x, y);
        if c >= 0 {
            c
        } else {
            self.unit_owner(x, y)
        }
    }

    /// `0x5702cd`: the tile is explored by `civ` (1 for a negative civ).
    fn explored_by(&self, x: i32, y: i32, civ: i32) -> bool {
        civ < 0 || self.tile(x, y)[4] & bit(civ) != 0
    }

    /// `0x42fe9b`: the first live city on the tile.
    fn city_at(&self, x: i32, y: i32) -> i32 {
        if !self.inside(x, y) || self.city_owner(x, y) < 0 {
            return -1;
        }
        self.cities
            .iter()
            .position(|c| c.live && c.x == x && c.y == y)
            .map_or(-1, |k| k as i32)
    }

    /// `0x56909a`: back along the previous links to the head of the stack.
    fn head(&self, mut u: i32) -> i32 {
        if u < 0 {
            return u;
        }
        loop {
            let prev = i32::from(self.units[u as usize].prev);
            if prev < 0 || prev == u {
                return u;
            }
            u = prev;
        }
    }

    /// `0x5691ed`: the head of the stack of the first live unit on the tile, else -1.
    fn unit_at(&self, x: i32, y: i32) -> i32 {
        let found = self
            .units
            .iter()
            .position(|u| u.live && u.x == x && u.y == y)
            .map_or(-1, |k| k as i32);
        self.head(found)
    }

    fn next(&self, u: i32) -> i32 {
        if u < 0 {
            u
        } else {
            i32::from(self.units[u as usize].next)
        }
    }

    fn put_unit(&mut self, u: i32, offset: u32, v: u8) {
        if self.record_effects {
            self.writes.insert(UNITS + 40 * u as u32 + offset, v);
        }
    }

    /// `0x56ae5b`: the unit becomes visible to `civ` unless it is theirs.
    fn make_visible(&mut self, u: i32, civ: i32) {
        if civ < 0 || u < 0 || i32::from(self.units[u as usize].owner) == civ {
            return;
        }
        let v = self.units[u as usize].vis | bit(civ);
        self.units[u as usize].vis = v;
        self.put_unit(u, 0x0b, v);
    }

    /// `0x56aebe`: the unit's whole stack becomes visible to `civ`.
    fn stack_visible(&mut self, u: i32, civ: i32) {
        let mut u = self.head(u);
        while u >= 0 {
            self.make_visible(u, civ);
            u = self.next(u);
        }
    }

    /// `0x41f63d`: sentried units of the stack wake, land units not at sea.
    fn wake_sentry(&mut self, u: i32) {
        let mut u = self.head(u);
        while u >= 0 {
            let r = self.units[u as usize];
            if r.order == 3 {
                let domain = self.i.types[r.type_id].domain;
                if domain != 0 || !self.ocean(r.x, r.y) {
                    self.units[u as usize].order = 0xff;
                    self.put_unit(u, 0x11, 0xff);
                }
            }
            u = self.next(u);
        }
    }

    /// `0x41f5e4`: a unit going somewhere (orders low nibble 12) stops, except role 7.
    fn wake_goto(&mut self, u: i32) {
        let r = self.units[u as usize];
        if r.order & 0xf == 0xc && self.i.types[r.type_id].role != 7 {
            self.units[u as usize].order = 0xff;
            self.put_unit(u, 0x11, 0xff);
        }
    }

    /// `0x56b64b(u, 2)`: the size of the unit's stack.
    fn stack_size(&self, u: i32) -> i32 {
        let mut u = self.head(u);
        let mut n = 0;
        while u >= 0 && n < 0x800 {
            n += 1;
            u = self.next(u);
        }
        n
    }

    /// `0x42fa90`: the civ learns the city (knowledge bit, remembered size).
    fn mark_city(&mut self, c: i32, civ: i32) {
        if civ < 0 {
            return;
        }
        let k = c as usize;
        let known = self.cities[k].known | bit(civ);
        self.cities[k].known = known;
        self.writes.insert(CITIES + 92 * c as u32 + 14, known);
        let size = self.cities[k].size;
        self.cities[k].remembered[civ as usize] = size;
        self.writes
            .insert(CITIES + 92 * c as u32 + 15 + civ as u32, size as u8);
    }

    /// `0x5711c9(x, y, mask, 1, 1, map)`.
    fn explore(&mut self, x: i32, y: i32, mask: u8) {
        let v = self.tile(x, y)[4] | mask;
        self.put_tile(x, y, 4, v);
    }

    /// `0x571819(x, y, value, civ, 0, 1, map)`: the civ's remembered improvement byte.
    fn remember(&mut self, x: i32, y: i32, value: u8, civ: i32) {
        if !self.record_effects {
            return;
        }
        let c = self.cell(x, y);
        self.caches[civ as usize - 1][c] = value;
        self.writes
            .insert(CACHES + CACHE_STEP * civ as u32 + c as u32, value);
    }

    fn call(&mut self, name: &str, args: &[i32]) {
        if !self.record_effects {
            return;
        }
        let mut s = name.to_string();
        for a in args {
            s.push_str(&format!(":{a}"));
        }
        self.calls.push(s);
    }

    /// The treaty word; a civ outside 0..8 reads past the 8-word row, which is 0 in the probe's world.
    fn treaty(&self, civ: i32, other: i32) -> u32 {
        if !(0..8).contains(&civ) || !(0..8).contains(&other) {
            return 0;
        }
        self.treaty[civ as usize][other as usize]
    }

    fn note(&mut self, civ: i32, x: i32, y: i32, kind: i32, value: i32) {
        self.call("4796d0", &[civ, x, y, kind, value, 0]);
        (self.tell)(Seen::Note(RefreshNote {
            civ,
            at: (x, y),
            kind,
            value,
        }));
    }

    /// `0x526aca(civ, other, x, y, 0)`.
    fn meet(&mut self, civ: i32, other: i32, x: i32, y: i32) {
        self.call("526aca", &[civ, other, x, y, 0]);
        if let (Ok(civ @ 0..8), Ok(other @ 0..8)) = (u8::try_from(civ), u8::try_from(other)) {
            if let Some(words) = (self.tell)(Seen::Meeting { civ, other }) {
                self.treaty = words;
            }
        }
    }
}

/// `0x41f704` for a game that is not networked beyond the recorded messages.
pub fn refresh_unit(i: &RefreshInputs) -> Refresh {
    refresh(i, true, &mut |_| None)
}

/// The notes and meetings of a refresh, without its other effects; answers with byte `+0x0b` of each unit after it.
pub(crate) fn refresh_seen<'a>(i: &'a RefreshInputs, tell: &'a mut Tell<'a>) -> Vec<u8> {
    refresh(i, false, tell).seen
}

fn refresh<'a>(i: &'a RefreshInputs, record_effects: bool, tell: &'a mut Tell<'a>) -> Refresh {
    let mut r = Run {
        i,
        tiles: i.tiles.clone(),
        caches: i.caches.clone(),
        units: i.units.clone(),
        cities: i.cities.clone(),
        writes: BTreeMap::new(),
        calls: Vec::new(),
        treaty: i.treaty,
        tell,
        record_effects,
    };
    let slot = i.slot as i32;
    let me = i.units[i.slot];
    let (ux, uy) = (me.x, me.y);
    let civ = i32::from(me.owner);
    let ty = i.types[me.type_id];
    let extended = ty.flags & 1 != 0;
    let submarine = ty.flags & 8 != 0;
    let domain = i32::from(ty.domain);
    let own_ocean = r.ocean(ux, uy);
    let civ_bit = (1u32 << civ) as u8;
    let human_civ = i.human & civ_bit != 0;
    let on_screen = i.active == civ;
    let mut flags: u32 = 0;
    let mut contact_shown = false;
    if civ == 0 {
        let v = r.tile(ux, uy)[4] | me.vis;
        r.units[i.slot].vis = v;
        r.put_unit(slot, 0x0b, v);
    }
    let cheat = i.byte57 != 0 || (i.word640 & 0x80 != 0 && i.word5e50 & 8 != 0);
    let strict = i.byte57 != 0;
    r.call("571972", &[]);

    // The extended-sight test of a tile of the outer ring.
    let reaches = |ocean: bool| domain == 1 || ocean == (domain == 2);

    // Sight: the 25 tiles.
    for (k, &(dx, dy)) in SIGHT.iter().enumerate() {
        let tx = r.wrap(dx + ux);
        let tyy = dy + uy;
        if !r.inside(tx, tyy) {
            continue;
        }
        if k >= 8 && k != 20 && (!extended || !reaches(r.ocean(tx, tyy))) {
            continue;
        }
        if civ != 0 {
            if on_screen && !cheat {
                let t = r.tile(tx, tyy);
                let seen = r.caches[civ as usize - 1][r.cell(tx, tyy)];
                if !(t[1] == seen && t[4] & civ_bit != 0) {
                    flags |= if k >= 8 { 0xa } else { 0x5 };
                }
            }
            let t1 = r.tile(tx, tyy)[1];
            r.remember(tx, tyy, t1, civ);
        }
        r.explore(tx, tyy, civ_bit);
    }

    // Neighbours.
    const NEAR: [(i32, i32); 8] = [
        (1, -1),
        (2, 0),
        (1, 1),
        (0, 2),
        (-1, 1),
        (-2, 0),
        (-1, -1),
        (0, -2),
    ];
    for &(dx, dy) in &NEAR {
        let tx = r.wrap(dx + ux);
        let tyy = dy + uy;
        if !r.inside(tx, tyy) {
            continue;
        }
        let c = r.city_at(tx, tyy);
        if c >= 0 {
            let other = i32::from(r.cities[c as usize].owner);
            if other != civ {
                if on_screen && !cheat {
                    let city = r.cities[c as usize];
                    if civ_bit & city.known == 0 {
                        flags |= 5;
                    } else if city.remembered[civ as usize] != city.size {
                        flags |= 1;
                    }
                }
                r.mark_city(c, civ);
                if !submarine {
                    r.stack_visible(slot, other);
                }
                // The row is the city's owner here (`0x41fb76`), the civ everywhere else.
                if domain == 0 && r.treaty(other, civ) & 4 == 0 {
                    r.note(other, tx, tyy, 0, 4);
                    r.note(other, tx, tyy, 1, 2);
                }
            }
        }
        let n_ocean = r.ocean(tx, tyy);
        if submarine && !n_ocean {
            continue;
        }
        let u = r.unit_at(tx, tyy);
        if u < 0 {
            if own_ocean {
                continue;
            }
            let o = r.city_owner(tx, tyy);
            if o < 0 || o == civ {
                continue;
            }
            let other = o;
            if r.treaty(civ, other) & 1 == 0 {
                if !contact_shown {
                    r.call("467d19", &[ux, uy]);
                    if i.net >= 3 {
                        r.call("490851", &[0xff, 2, 0, 0, 0]);
                        r.call("45711a", &[0x7c, 0xff, ux, uy, 0, 0, 0, 0, 0, 0]);
                    }
                    contact_shown = true;
                }
                if i.notify {
                    r.meet(civ, other, tx, tyy);
                }
            }
            continue;
        }
        let other = i32::from(r.units[u as usize].owner);
        if other == civ {
            continue;
        }
        let ot = r.units[u as usize].type_id;
        let other_ty = i.types[ot];
        // The scout reveals itself to the other stack, which wakes.
        if !submarine || other_ty.flags & 0x4000 != 0 {
            if r.city_owner(ux, uy) < 0 {
                r.stack_visible(slot, other);
            }
            if r.treaty(civ, other) & 8 == 0 {
                r.wake_sentry(u);
            }
            if i.human & bit(other) != 0 {
                if n_ocean == own_ocean {
                    r.wake_goto(u);
                }
            } else if n_ocean || !own_ocean {
                r.wake_goto(u);
            }
        }
        // The other stack is seen, unless it is a lone submarine the scout cannot detect.
        let sees = other_ty.flags & 8 == 0 || r.stack_size(u) > 1 || ty.flags & 0x4000 != 0;
        if sees {
            if c < 0 {
                if on_screen && !strict && r.units[u as usize].vis & civ_bit == 0 {
                    flags |= 1;
                }
                r.stack_visible(u, civ);
            }
            if human_civ {
                if n_ocean == own_ocean || domain == 1 {
                    r.wake_goto(i.slot as i32);
                }
            } else if own_ocean || !n_ocean || domain == 1 {
                r.wake_goto(i.slot as i32);
            }
            if n_ocean && other != 0 && r.treaty(civ, other) & 4 == 0 {
                let kind = if other_ty.flags & 8 == 0 { 2 } else { 3 };
                r.note(civ, tx, tyy, 2, kind);
            }
        }
        if domain != 0 || own_ocean || n_ocean {
            continue;
        }
        if i32::from(other_ty.domain) == 1 && c < 0 {
            continue;
        }
        if !contact_shown && !strict {
            r.call("467d19", &[ux, uy]);
            if i.net >= 3 {
                r.call("490851", &[0xff, 2, 0, 0, 0]);
                r.call("45711a", &[0x7c, 0xff, ux, uy, 0, 0, 0, 0, 0, 0]);
            }
            contact_shown = true;
        }
        if i.notify && me.type_id != 9 {
            r.meet(civ, other, tx, tyy);
        }
        if ty.role <= 5 {
            r.note(other, tx, tyy, 1, if civ == 0 { 1 } else { 2 });
        }
        if r.treaty(civ, other) & 4 != 0 {
            continue;
        }
        let mut v = 1;
        if other != 0
            && other_ty.role != 6
            && !(r.units[u as usize].order == 2 && other_ty.role == 1)
        {
            v = 3;
        }
        r.note(civ, tx, tyy, 0, v);
    }

    // The outer ring.
    for (k, &(dx, dy)) in SIGHT.iter().enumerate().skip(8) {
        if k == 20 {
            continue;
        }
        let tx = r.wrap(dx + ux);
        let tyy = dy + uy;
        if !r.inside(tx, tyy) {
            continue;
        }
        let u = r.unit_at(tx, tyy);
        let other = r.city_or_unit_owner(tx, tyy);
        let c = r.city_at(tx, tyy);
        if other == civ {
            continue;
        }
        if extended && reaches(r.ocean(tx, tyy)) {
            if c >= 0 {
                if on_screen && !cheat {
                    let city = r.cities[c as usize];
                    if civ_bit & city.known == 0 {
                        flags |= 0xa;
                    } else if city.remembered[civ as usize] != city.size {
                        flags |= 2;
                    }
                }
                r.mark_city(c, civ);
            }
            if u >= 0 {
                let ot = r.units[u as usize].type_id;
                if i.types[ot].flags & 8 == 0 {
                    if c < 0 {
                        if on_screen && !strict && r.units[i.slot].vis & civ_bit == 0 {
                            flags |= 2;
                        }
                        r.stack_visible(u, civ);
                    }
                    if r.ocean(tx, tyy) && other != 0 && r.treaty(civ, other) & 4 == 0 {
                        r.note(civ, tx, tyy, 2, 2);
                    }
                }
            }
        }
        if u >= 0 && !submarine {
            let ot = r.units[u as usize].type_id;
            let other_ty = i.types[ot];
            if other_ty.flags & 1 != 0 {
                let od = i32::from(other_ty.domain);
                if od == 1 || r.ocean(ux, uy) == (od == 2) {
                    r.wake_goto(u);
                    r.wake_sentry(u);
                    if r.city_owner(ux, uy) < 0 {
                        r.stack_visible(slot, other);
                    }
                    if !r.ocean(tx, tyy) && other != -1 && r.treaty(other, civ) & 4 == 0 {
                        r.note(other, ux, uy, 2, 2);
                    }
                }
            }
        }
        if c >= 0 && r.explored_by(ux, uy, other) && ty.attack != 0 && !submarine {
            r.stack_visible(slot, other);
        }
    }

    // What the human is told.
    if i.turn == 0 {
        r.call("5719c8", &[]);
        return finish(r);
    }
    r.call("490851", &[0xff, 2, 0, 0, 0]);
    if human_civ || on_screen {
        let mut v = 2;
        if extended && flags & 2 != 0 {
            if flags & 8 != 0 {
                v += 1;
            }
        } else {
            v = 1;
            if flags & 4 != 0 {
                v += 1;
            }
        }
        if flags == 0 {
            v = 0;
            if contact_shown {
                r.call("5719c8", &[]);
                return finish(r);
            }
        }
        if on_screen {
            r.call("467c89", &[ux, uy, v, civ, 1]);
        } else if i.net >= 3 {
            r.call("45711a", &[0x80, 0, ux, uy, v, civ, 0, 0, 0, 0]);
        }
    } else {
        for j in 1..8i32 {
            if i.human & (1u8 << j) == 0 {
                continue;
            }
            if i.byte57 == 0 && r.units[i.slot].vis & (1u8 << j) == 0 && civ != j {
                continue;
            }
            if i.active == j {
                r.call("467d9d", &[ux, uy]);
            } else if i.net >= 3 {
                r.call("45711a", &[0x7f, 0, ux, uy, 0, 0, 0, 0, 0, 0]);
            }
        }
        if !contact_shown {
            r.call("467d19", &[ux, uy]);
            if i.net >= 3 {
                r.call("45711a", &[0x7c, 0xff, ux, uy, 0, 0, 0, 0, 0, 0]);
            }
        }
    }
    r.call("5719c8", &[]);
    finish(r)
}

fn finish(r: Run) -> Refresh {
    Refresh {
        seen: r.units.iter().map(|u| u.vis).collect(),
        writes: r.writes,
        calls: r.calls,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const VECTORS: &str = include_str!("../../../docs/evidence/refresh-vectors.txt");

    /// The case generator of `tools/refresh_check.py` (`Lcg`, `random_case`), draw for draw. Python
    /// evaluates the elements of a tuple before its subscript and the condition of a conditional
    /// expression first; every draw below is in that order.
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

    struct Gen<'a> {
        g: &'a mut Lcg,
        width: i32,
        height: i32,
        flat: bool,
    }

    impl Gen<'_> {
        fn valid(&self, x: i32, y: i32) -> bool {
            (0..self.width).contains(&x) && (0..self.height).contains(&y) && (x + y) % 2 == 0
        }

        fn pick_near(&mut self, x: i32, y: i32) -> (i32, i32) {
            for _ in 0..8 {
                let dx = self.g.below(9) as i32 - 4;
                let dy = self.g.below(9) as i32 - 4;
                let (mut nx, ny) = (x + dx, y + dy);
                if !self.flat {
                    nx = nx.rem_euclid(self.width);
                }
                if self.valid(nx, ny) {
                    return (nx, ny);
                }
            }
            (x, y)
        }

        fn pick_any(&mut self) -> (i32, i32) {
            for _ in 0..8 {
                let nx = self.g.below(self.width as u32) as i32;
                let ny = self.g.below(self.height as u32) as i32;
                if self.valid(nx, ny) {
                    return (nx, ny);
                }
            }
            (0, 0)
        }
    }

    fn case(seed: u32) -> RefreshInputs {
        let mut g = Lcg(seed);
        let width = 2 * (3 + g.below(4) as i32);
        let height = 4 + g.below(5) as i32;
        let flat = g.below(2) == 1;
        let net = g.below(5) as u8;
        let (a, b, c) = (g.below(8), g.below(256), g.below(4));
        let human = [0, 1u32 << a, b, 0xff][c as usize] as u8;
        let mut active = g.below(8) as i32;
        let byte57 = g.below(2) as u8;
        let word640 = [0u16, 0x80, 0x80, 0x100][g.below(4) as usize];
        let word5e50 = [0u16, 8, 8, 0x10][g.below(4) as usize];
        let turn = [0i16, 0, 1, 5][g.below(4) as usize];
        let notify = g.below(2) == 1;
        let mut types = Vec::new();
        for _ in 0..10 {
            let mut flags = 0u32;
            for bit in [1u32, 8, 0x4000, 0x10] {
                if g.below(3) == 0 {
                    flags |= bit;
                }
            }
            let domain = g.below(4) as i8;
            let attack = g.below(10) as i8;
            let role = [0i8, 1, 1, 2, 5, 6, 7][g.below(7) as usize];
            types.push(TypeRow {
                flags,
                domain,
                attack,
                role,
            });
        }
        let mut treaty = [[0u32; 8]; 8];
        for row in treaty.iter_mut() {
            for w in row.iter_mut() {
                let last = g.below(16);
                *w = [0, 1, 4, 5, 8, 9, 12, 13, 0x2000, last][g.below(10) as usize];
            }
        }
        let cells = (width / 2 * height) as usize;
        let mut tiles = Vec::new();
        for _ in 0..cells {
            let terrain = if g.below(3) == 0 {
                10
            } else {
                g.below(10) as u8
            };
            let flags = if g.below(3) != 0 {
                [0u8, 0, 1, 2, 3, 0x42, 0xc2][g.below(7) as usize]
            } else {
                g.below(256) as u8
            };
            let e = g.below(256);
            let explored = [0, 0xff, e][g.below(3) as usize] as u8;
            let owner = if g.below(2) != 0 {
                g.below(9) as u8
            } else {
                0xf
            };
            let (p, q) = (g.below(256) as u8, g.below(256) as u8);
            tiles.push([terrain, flags, p, q, explored, owner << 4]);
        }
        let caches: Vec<Vec<u8>> = (0..7)
            .map(|_| {
                (0..cells)
                    .map(|k| {
                        if g.below(2) != 0 {
                            tiles[k][1]
                        } else {
                            g.below(256) as u8
                        }
                    })
                    .collect()
            })
            .collect();
        let mut gen = Gen {
            g: &mut g,
            width,
            height,
            flat,
        };
        let (sx, sy) = gen.pick_any();
        let count = 1 + gen.g.below(9) as usize;
        let mut units: Vec<RUnit> = Vec::new();
        for k in 0..count {
            let (ux, uy) = if k == 0 {
                (sx, sy)
            } else if gen.g.below(4) != 0 {
                gen.pick_near(sx, sy)
            } else {
                gen.pick_any()
            };
            let owner = if k > 0 || gen.g.below(5) != 0 {
                gen.g.below(8) as i8
            } else {
                0
            };
            let type_id = gen.g.below(10) as usize;
            let order = [255u8, 255, 3, 3, 0x0c, 0x1c, 4, 1, 2, 2][gen.g.below(10) as usize];
            let v = gen.g.below(256);
            let vis = [0, 0, v][gen.g.below(3) as usize] as u8;
            let live = gen.g.below(6) != 0;
            units.push(RUnit {
                x: ux,
                y: uy,
                type_id,
                owner,
                vis,
                order,
                prev: -1,
                next: -1,
                live,
            });
        }
        units[0].live = true;
        let slot = if gen.g.below(2) != 0 {
            0
        } else {
            gen.g.below(count as u32) as usize
        };
        if slot != 0 {
            units.swap(0, slot);
        }
        let (sx, sy) = (units[slot].x, units[slot].y);
        if gen.g.below(2) != 0 {
            active = i32::from(units[slot].owner);
        }
        let mut order: Vec<usize> = (0..count).collect();
        for k in (1..count).rev() {
            let j = gen.g.below(k as u32 + 1) as usize;
            order.swap(k, j);
        }
        let mut last: BTreeMap<(i32, i32), usize> = BTreeMap::new();
        let mut links = vec![(-1i16, -1i16); count];
        for &k in &order {
            if !units[k].live {
                continue;
            }
            let key = (units[k].x, units[k].y);
            if let Some(&p) = last.get(&key) {
                links[k].0 = p as i16;
                links[p].1 = k as i16;
            }
            last.insert(key, k);
        }
        for (k, u) in units.iter_mut().enumerate() {
            u.prev = links[k].0;
            u.next = links[k].1;
        }
        let mut cities = Vec::new();
        for _ in 0..gen.g.below(5) {
            let (cx, cy) = if gen.g.below(3) != 0 {
                gen.pick_near(sx, sy)
            } else {
                gen.pick_any()
            };
            let owner = gen.g.below(8) as i8;
            let live = gen.g.below(6) != 0;
            let k = gen.g.below(256);
            let known = [0, k][gen.g.below(2) as usize] as u8;
            let size = 1 + gen.g.below(20) as i8;
            let mut remembered = [0i8; 8];
            for r in remembered.iter_mut() {
                *r = gen.g.below(30) as i8;
            }
            let mark = gen.g.below(5) != 0;
            cities.push(RCity {
                x: cx,
                y: cy,
                owner,
                size,
                known,
                remembered,
                live,
            });
            if live && mark {
                let idx = (width / 2 * cy + cx / 2) as usize;
                tiles[idx][1] = (tiles[idx][1] & !0xc0) | 2;
                tiles[idx][5] = ((owner as u8) << 4) | (tiles[idx][5] & 0xf);
            }
        }
        RefreshInputs {
            slot,
            notify,
            net,
            human,
            active,
            byte57,
            word640,
            word5e50,
            turn,
            width,
            height,
            flat,
            types,
            treaty,
            tiles,
            caches,
            units,
            cities,
        }
    }

    fn parse(line: &str) -> (u32, BTreeMap<u32, u8>, Vec<String>) {
        let (head, tail) = line.split_once(" -> ").unwrap();
        let seed: u32 = head.split(' ').next().unwrap().parse().unwrap();
        let mut parts = tail.split(' ');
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
        let calls: Vec<String> = parts.filter(|c| *c != "-").map(str::to_string).collect();
        (seed, map, calls)
    }

    #[test]
    fn a_self_link_ends_the_head_walk() {
        // `0x56909a` stops at a previous link that points at the unit itself (a mutation that drops
        // the test would loop forever, so it is not in the mutation list).
        let mut i = case(91000);
        i.units[i.slot].prev = i.slot as i16;
        let out = refresh_unit(&i);
        assert_eq!(out.calls.first().map(String::as_str), Some("571972"));
    }

    #[test]
    fn native_unit_refresh_vectors() {
        let mut n = 0;
        for line in VECTORS.lines().filter(|l| !l.starts_with('#')) {
            let (seed, writes, calls) = parse(line);
            let input = case(seed);
            let out = refresh_unit(&input);
            assert_eq!(out.writes, writes, "writes of case {seed}");
            assert_eq!(out.calls, calls, "calls of case {seed}");
            let expected: Vec<_> =
                calls
                    .iter()
                    .filter_map(|call| {
                        let (name, arguments) = call.split_once(':')?;
                        let v: Vec<i32> = arguments
                            .split(':')
                            .map(|value| value.parse().unwrap())
                            .collect();
                        match name {
                            "4796d0" => Some(Seen::Note(RefreshNote {
                                civ: v[0],
                                at: (v[1], v[2]),
                                kind: v[3],
                                value: v[4],
                            })),
                            "526aca" => u8::try_from(v[1]).ok().filter(|&o| o < 8).map(|other| {
                                Seen::Meeting {
                                    civ: v[0] as u8,
                                    other,
                                }
                            }),
                            _ => None,
                        }
                    })
                    .collect();
            let mut seen = Vec::new();
            refresh_seen(&input, &mut |what| {
                seen.push(what);
                None
            });
            assert_eq!(seen, expected, "notes and meetings of case {seed}");
            n += 1;
        }
        assert!(n >= 4000, "only {n} vectors");
    }
}
