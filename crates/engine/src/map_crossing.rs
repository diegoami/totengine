//! The crossing to another map `0x571fa0(unit, map, mode)` (#22, #183), from the unpatched `civ2.bak`
//! (`tools/map_crossing_check.py`: 2,000 native contexts, evidence §Crossing to another map). The callers
//! have already asked who may cross ([`crate::map_transit`], [`crate::map_transporter`]) and where to
//! ([`crate::map_choice`]); this is what then happens. The unit keeps its x, y.
//!
//! **Refused**, in this order: a land or sea unit where the terrain there is impassable (unless field G has
//! `0x10`); a tile with a unit whose tile owner is another civ; a land unit onto sea; a sea unit onto land. A city
//! refuses nobody by itself, not even a foreign one without a unit in it. Mode bit 1 clear asks only.
//!
//! **Crossed.**
//!
//! * It **costs no movement**, whatever the unit has left.
//! * A ship takes its cargo with it as an ordinary move does: up to its hold land units, first those sentried
//!   for it; a carrier or a submarine without a hold up to 20 air units or missiles. The cargo is
//!   sentried and named. Any other unit crosses alone, a transport aircraft too, although the
//!   test `0x57393c` had looked at its whole stack.
//! * The group stands on top of the stack there; a unit without an attack goes to the bottom.
//! * Everybody forgets having seen the group (byte `+0xb`); the owner of the tile there sees it.
//! * The **current map** becomes the new one, then the unit's surroundings are refreshed there
//!   ([`Callees::refresh`]) and a hut is entered.
//! * On an automatic order, going straight back counts 15 of the 48 crossings after which the player is asked
//!   whether the unit shall stop.
//!
//! **A refusal** cancels the unit's order, and spends the movement of a unit on automatic orders and of a
//! computer civ's at the twentieth refusal.
//!
//! **Native quirks, ported.** The map number stands in byte `+0xd`, where a move leaves its direction, and "going
//! straight back" is that byte with bit 2 flipped, which is no map: a unit that moved in direction `map ^ 4`
//! just before counts as returning. Without a map (-1) the unit spends its movement and stays, and the
//! routine still answers yes.
//!
//! **Nothing calls this**: the engine plays one map. Units here are records of the tile's x, y, with the
//! original's own stack links.

use crate::map_choice::{city_owner, is_sea, unit_owner};

const LAND: i8 = 0;
const AIR: i8 = 1;
const SEA: i8 = 2;
const NO_ORDERS: i8 = -1;
const SENTRY: i8 = 3;
/// Type flags `+4`: a carrier, a submarine, and a missile (byte `+5` bit `0x10`).
const CARRIER: u32 = 0x80;
const SUBMARINE: u32 = 0x08;
const MISSILE: u32 = 0x1000;
/// Field G: stands on any terrain.
const ANY_TERRAIN: u8 = 0x10;
/// Unit status bits: set by every crossing tried; orders were lost once; on automatic orders.
const TRIED: u16 = 0x40;
const LOST: u16 = 0x100;
const AUTOMATIC: u16 = 0x8000;

/// A unit type as the crossing reads it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Kind {
    pub flags: u32,
    pub domain: i8,
    pub range: i8,
    pub attack: i8,
    pub hold: i8,
    pub role: i8,
    /// Field G of `@UNITS_ADVANCED`, byte `+0x24`.
    pub advanced: u8,
}

/// A unit record as the crossing reads it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rider {
    pub x: i16,
    pub y: i16,
    pub map: i16,
    pub kind: usize,
    pub owner: i8,
    /// Word `+6`.
    pub status: u16,
    /// Byte `+0xa`, the movement spent.
    pub spent: u8,
    /// Byte `+0xb`, a bit for each civ that has seen it.
    pub seen: u8,
    /// Byte `+0xd`, the last direction, or here the last map.
    pub last: i8,
    /// Byte `+0xf`.
    pub fuel: i8,
    /// Byte `+0x10`, crossings and refusals counted.
    pub counter: i8,
    pub orders: i8,
    /// Word `+0x14`: a sentried unit's ship.
    pub ship: i16,
    pub prev: i16,
    pub next: i16,
    pub live: bool,
}

/// The tile at the unit's x, y on one map, and what that map says about it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Spot {
    pub tile: [u8; 6],
    /// Bit `t`: terrain `t` is impassable on this map.
    pub impassable: u16,
    /// The map's seed word, for its huts (`0x670518 + 36 * map`).
    pub seed: u16,
    /// The map has huts (bit `map` of `0x5f5ed6`).
    pub huts: bool,
}

/// What the crossing reads and changes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Passage {
    pub units: Vec<Rider>,
    /// The tile at the unit's x, y on every map.
    pub spots: Vec<Spot>,
    pub current_map: usize,
}

/// What it only reads.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Setting<'a> {
    pub kinds: &'a [Kind],
    pub human_mask: u8,
    /// `0x67a6e0`, the civ on screen.
    pub on_screen: i32,
    /// `0x6031b8`: messages are held back.
    pub quiet: bool,
    /// Bit `0x20` of `0x60763e`: an aircraft without a range enters huts too.
    pub air_huts: bool,
    pub turn: i16,
    /// The unit's whole movement allowance (`0x568da2`).
    pub allowance: u8,
    /// The civ's policy for the landmass the unit stands on (`0x5f7270`) is 1.
    pub policy_one: bool,
}

/// What the crossing hands to others, in its order. Each may change the passage: the refresh wakes units,
/// a hut makes or ends some.
pub trait Callees {
    /// `0x41f704(unit, 1)`, on the current map.
    fn refresh(&mut self, passage: &mut Passage, unit: usize);
    /// `0x54ab80(unit)`.
    fn hut(&mut self, passage: &mut Passage, unit: usize);
    /// `0x436000`: shall the unit give up its automatic order?
    fn stop_asked(&mut self, passage: &Passage, unit: usize) -> bool;
    /// A text or a redraw.
    fn show(&mut self, passage: &Passage, what: Show);
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Show {
    /// The tutorial's text `0x69`; `impassable` tells which refusal.
    Refused { impassable: bool },
    /// The unit's tile, on the current map.
    Tile,
    /// The map window on the current map.
    Map,
}

/// The original's 1 << civ on a byte.
fn bit(civ: i32) -> u8 {
    1u32.wrapping_shl(civ as u32) as u8
}

impl Passage {
    /// `0x56909a`.
    fn head(&self, mut unit: usize) -> usize {
        while let Some(prev) = link(self.units[unit].prev).filter(|&p| p != unit) {
            unit = prev;
        }
        unit
    }

    /// The unit and everything below it.
    fn below(&self, from: Option<usize>) -> Vec<usize> {
        let mut chain = Vec::new();
        let mut at = from;
        while let Some(unit) = at {
            chain.push(unit);
            at = link(self.units[unit].next);
        }
        chain
    }

    fn stack(&self, unit: usize) -> Vec<usize> {
        self.below(Some(self.head(unit)))
    }

    /// `0x569547`: out of its stack. The last unit to leave a tile clears the tile's unit flag; the owner stays.
    fn unlink(&mut self, unit: usize) {
        let me = self.units[unit];
        if let Some(prev) = link(me.prev) {
            self.units[prev].next = me.next;
        }
        if let Some(next) = link(me.next) {
            self.units[next].prev = me.prev;
        }
        (self.units[unit].prev, self.units[unit].next) = (-1, -1);
        if me.prev < 0 && me.next < 0 {
            if let Some(spot) = spot(&mut self.spots, me.map) {
                spot.tile[1] &= !1;
            }
        }
    }

    /// `0x569afe`: to the top of its civ's stack on `map`; the first unit on a tile sets the tile's unit flag
    /// and owner. `map` below 0 is the place between two maps, where x and y are that number too.
    fn place(&mut self, unit: usize, at: (i16, i16), map: i16) {
        self.unlink(unit);
        let owner = self.units[unit].owner;
        let head = self
            .units
            .iter()
            .enumerate()
            .position(|(i, u)| {
                i != unit && u.live && (u.x, u.y, u.map) == (at.0, at.1, map) && u.owner == owner
            })
            .map(|found| self.head(found));
        let me = &mut self.units[unit];
        (me.x, me.y, me.map) = (at.0, at.1, map);
        me.next = head.map_or(-1, |h| h as i16);
        if let Some(head) = head {
            self.units[head].prev = unit as i16;
        } else if let Some(spot) = spot(&mut self.spots, map) {
            spot.tile[1] |= 1;
            spot.tile[5] = spot.tile[5] & 0x0F | (owner as u8) << 4;
        }
    }

    fn lift(&mut self, unit: usize, step: i16) {
        let nowhere = -step * (i16::from(self.units[unit].owner) + 1);
        self.place(unit, (nowhere, nowhere), nowhere);
    }

    /// `0x56c174`: the unit, and a ship's cargo, off the map. The ship ends below its cargo, so that setting
    /// the group down from the top turns it round: ship first, cargo in its old order.
    fn detach(&mut self, unit: usize, set: &Setting) {
        const BETWEEN: i16 = 200;
        let me = self.units[unit];
        let kind = set.kinds[me.kind];
        if kind.domain != SEA {
            return self.lift(unit, BETWEEN);
        }
        // `0x569ffb`: the ships of the stack come first, in their old order.
        let mut ships = self.stack(unit);
        ships.retain(|&u| set.kinds[self.units[u].kind].domain == SEA);
        for &ship in &ships {
            self.lift(ship, 300);
        }
        for &ship in ships.iter().rev() {
            self.place(ship, (me.x, me.y), me.map);
        }
        let port = !is_sea(&self.spots[me.map as usize].tile);
        let mut rest = self.stack(unit);
        rest.retain(|&u| u != unit);
        self.lift(unit, BETWEEN);

        let carrier = kind.flags & CARRIER != 0;
        let submarine = !carrier && kind.hold == 0 && kind.flags & SUBMARINE != 0;
        let planes = carrier || submarine;
        let mut room = if planes || me.owner == 0 {
            20
        } else {
            i32::from(kind.hold)
        };
        let human = set.human_mask & bit(me.owner.into()) != 0;
        let mut take = |world: &mut Self, u: usize| {
            let cargo = &mut world.units[u];
            if planes {
                if cargo.orders != SENTRY {
                    cargo.orders = NO_ORDERS;
                }
            } else {
                cargo.orders = SENTRY;
                cargo.ship = unit as i16;
            }
            world.lift(u, BETWEEN);
            room -= 1;
            room == 0
        };
        let domain = if planes { AIR } else { LAND };
        rest.retain(|&u| {
            let k = set.kinds[self.units[u].kind];
            k.domain == domain && !(submarine && k.flags & MISSILE == 0)
        });
        if !planes && me.owner != 0 && kind.hold == 0 {
            return;
        }
        let mut left = Vec::new();
        for u in rest {
            let cargo = self.units[u];
            if planes || cargo.orders == SENTRY && cargo.ship == unit as i16 {
                if take(self, u) {
                    return;
                }
            } else {
                left.push(u);
            }
        }
        for u in left {
            let cargo = self.units[u];
            let goes = match (human, cargo.orders) {
                (true, SENTRY) => cargo.ship < 0,
                (true, _) => !port,
                // A computer civ leaves its garrison, and what a civ of policy 1 needs on this land.
                (false, 1 | 2) if port => false,
                (false, _) => !port || !set.policy_one || set.kinds[cargo.kind].role >= 5,
            };
            if goes && take(self, u) {
                return;
            }
        }
    }

    /// `0x569cd5`: to the bottom of its stack.
    fn sink(&mut self, unit: usize) {
        if self.units[unit].next < 0 {
            return;
        }
        let mut stack = self.stack(unit);
        stack.retain(|&u| u != unit);
        self.unlink(unit);
        if let Some(&bottom) = stack.last() {
            self.units[bottom].next = unit as i16;
            self.units[unit].prev = bottom as i16;
        }
    }
}

fn link(value: i16) -> Option<usize> {
    usize::try_from(value).ok()
}

fn spot(spots: &mut [Spot], map: i16) -> Option<&mut Spot> {
    spots.get_mut(usize::try_from(map).ok()?)
}

/// `0x57093f`: a hut stands here.
fn hut(spot: &Spot, x: i16, y: i16) -> bool {
    let tile = &spot.tile;
    let (x, y) = (i32::from(x), i32::from(y));
    let a = (x + y) >> 1;
    let b = x - a;
    let pattern = i32::from(spot.seed) + 13 * (b >> 2) + 11 * (a >> 2) + 8;
    spot.huts
        && !is_sea(tile)
        && tile[5] >> 4 == 0xF
        && spot.impassable >> (tile[0] & 0x0F) & 1 == 0
        && (a & 3) + 4 * (b & 3) == pattern & 0x1F
}

/// `0x571fa0(unit, map, mode)` for a game that is not networked; the unit stands on the current map.
/// `map` is none for the original's -1. `mode` bit 0 lets a human find a hidden submarine, bit 1 lets the unit go.
pub fn cross(
    p: &mut Passage,
    set: &Setting,
    unit: usize,
    map: Option<usize>,
    mode: u8,
    out: &mut dyn Callees,
) -> bool {
    let me = p.units[unit];
    let kind = set.kinds[me.kind];
    let civ = i32::from(me.owner);
    let records = p.units.len();
    let human = set.human_mask & bit(civ) != 0;
    let shown = set.on_screen == civ && !set.quiet;
    let crossed = match map {
        None => {
            p.units[unit].spent = set.allowance;
            arrive(p, set, unit, -1, false, shown, out);
            true
        }
        Some(to) => {
            p.units[unit].status |= TRIED;
            let there = p.spots[to];
            // `0x570599`, and `0x5691ed`: the lowest record there, then its stack's top.
            let holder = city_owner(&there.tile).or(unit_owner(&there.tile));
            let foreign = holder != Some(me.owner as u8);
            let found = p
                .units
                .iter()
                .position(|u| u.live && (u.x, u.y, u.map) == (me.x, me.y, to as i16))
                .map(|u| p.head(u));
            let bound = kind.domain == LAND || kind.domain == SEA;
            let blocked = there.impassable >> (there.tile[0] & 0x0F) & 1 != 0;
            if bound && blocked && kind.advanced & ANY_TERRAIN == 0 {
                if shown && human {
                    out.show(p, Show::Refused { impassable: true });
                }
                false
            } else if let Some(top) = found.filter(|_| foreign) {
                let other = p.units[top];
                if set.kinds[other.kind].flags & SUBMARINE != 0
                    && p.below(Some(top)).len() == 1
                    && other.seen & bit(civ) == 0
                    && other.owner != me.owner
                    && human
                    && mode & 1 != 0
                {
                    p.units[top].seen |= bit(civ);
                    out.show(p, Show::Tile);
                }
                if shown && human {
                    out.show(p, Show::Refused { impassable: false });
                }
                false
            } else if kind.domain == LAND && is_sea(&there.tile)
                || kind.domain == SEA && !is_sea(&there.tile)
            {
                false
            } else if mode & 2 == 0 {
                true
            } else {
                p.detach(unit, set);
                out.show(p, Show::Tile);
                let watcher = holder
                    .filter(|_| !is_sea(&there.tile) && foreign)
                    .map_or(0, |o| bit(o.into()));
                let group = p.stack(unit);
                for &u in &group {
                    p.units[u].seen = watcher;
                }
                let hut = hut(&there, me.x, me.y);
                for &u in &group {
                    p.place(u, (me.x, me.y), to as i16);
                }
                // `0x56e2c3`: the current map changes; whoever watches gets it drawn, even when it is the same.
                p.current_map = to;
                if shown {
                    out.show(p, Show::Map);
                }
                arrive(p, set, unit, to as i8, hut, shown, out);
                true
            }
        }
    };
    // A hut may have changed the number of units: then the answer is no, and nothing more is done.
    if p.units.len() != records {
        return false;
    }
    let me = &mut p.units[unit];
    if crossed {
        me.status &= !LOST;
        return true;
    }
    me.orders = NO_ORDERS;
    if me.status & AUTOMATIC != 0 {
        me.spent = set.allowance;
    }
    if kind.role == 4 {
        me.fuel = (set.turn & 7) as i8;
    }
    if !human {
        if me.status & LOST != 0 {
            me.orders = 2;
        }
        me.counter = me.counter.wrapping_add(1);
        if me.counter >= 20 {
            me.counter = 0;
            me.spent = set.allowance;
        }
    }
    false
}

/// `0x5725a1..0x57280c`: the unit stands where it is going to stand.
fn arrive(
    p: &mut Passage,
    set: &Setting,
    unit: usize,
    map: i8,
    hut: bool,
    shown: bool,
    out: &mut dyn Callees,
) {
    let kind = set.kinds[p.units[unit].kind];
    if kind.attack == 0 {
        p.sink(unit);
    }
    out.refresh(p, unit);
    if hut && (kind.domain == LAND || kind.domain == AIR && kind.range == 0 && set.air_huts) {
        out.hut(p, unit);
    }
    if shown {
        let me = &mut p.units[unit];
        if me.orders == 0x0C || me.status & AUTOMATIC != 0 {
            me.counter = me.counter.wrapping_add(1);
            if me.last ^ 4 == map {
                me.counter = me.counter.wrapping_add(15);
            }
            if me.counter >= 0x30 {
                if out.stop_asked(p, unit) {
                    p.units[unit].orders = NO_ORDERS;
                    p.units[unit].status &= !AUTOMATIC;
                }
                p.units[unit].counter = 0;
            }
        } else {
            me.counter = 0;
        }
    }
    p.units[unit].last = map;
}

#[cfg(test)]
mod tests {
    use super::*;

    fn numbers(text: &str) -> Vec<i64> {
        text.split(':').map(|v| v.parse().unwrap()).collect()
    }

    fn rider(text: &str) -> Rider {
        let n = numbers(text);
        Rider {
            x: n[0] as i16,
            y: n[1] as i16,
            map: n[2] as i16,
            kind: n[3] as usize,
            owner: n[4] as i8,
            status: n[5] as u16,
            spent: n[6] as u8,
            seen: n[7] as u8,
            last: n[8] as i8,
            fuel: n[9] as i8,
            counter: n[10] as i8,
            orders: n[11] as i8,
            ship: n[12] as i16,
            prev: n[13] as i16,
            next: n[14] as i16,
            live: n[15] != 0,
        }
    }

    /// The probe's replaced callees: logged in its words, with the two effects it varies.
    struct Probe {
        at: (i16, i16),
        stop: bool,
        woken: bool,
        hut_units: bool,
        log: Vec<String>,
    }

    impl Callees for Probe {
        fn refresh(&mut self, p: &mut Passage, unit: usize) {
            self.log.push(format!("sight:{unit}:1:{}", p.current_map));
            if self.woken {
                p.units[unit].orders = -1;
            }
        }

        fn hut(&mut self, p: &mut Passage, unit: usize) {
            self.log.push(format!("hut:{unit}"));
            if self.hut_units {
                let mut new = p.units[unit];
                new.live = false;
                p.units.push(new);
            }
        }

        fn stop_asked(&mut self, _: &Passage, unit: usize) -> bool {
            self.log.push(format!("ask:{unit}"));
            self.stop
        }

        fn show(&mut self, p: &Passage, what: Show) {
            self.log.push(match what {
                Show::Refused { impassable } => format!("text:105:{}:0:0", u8::from(impassable)),
                Show::Tile => format!("tile:{}:{}", self.at.0, self.at.1),
                Show::Map => format!("map:{}", p.current_map),
            });
        }
    }

    #[test]
    fn native_map_crossing_vectors() {
        let text = include_str!("../../../docs/evidence/map-crossing-vectors.txt");
        let (mut count, mut yes, mut moved) = (0, 0, 0);
        for line in text.lines().filter(|l| !l.starts_with('#')) {
            let f: Vec<&str> = line.split(' ').collect();
            let (a, s) = (numbers(f[0]), numbers(f[1]));
            let unit = a[0] as usize;
            let kinds: Vec<Kind> = f[2]
                .split(',')
                .map(|k| {
                    let n = numbers(k);
                    Kind {
                        flags: n[0] as u32,
                        domain: n[1] as i8,
                        range: n[2] as i8,
                        attack: n[3] as i8,
                        hold: n[4] as i8,
                        role: n[5] as i8,
                        advanced: n[6] as u8,
                    }
                })
                .collect();
            let hex = |h: &str| -> [u8; 6] {
                let bytes = crate::scenario::unhex(h).unwrap();
                bytes.try_into().unwrap()
            };
            let (impassable, seeds) = (numbers(f[4]), numbers(f[5]));
            let mut p = Passage {
                units: f[6].split(',').map(rider).collect(),
                spots: f[3]
                    .split(',')
                    .enumerate()
                    .map(|(m, h)| Spot {
                        tile: hex(h),
                        impassable: impassable[m] as u16,
                        seed: seeds[m] as u16,
                        huts: s[0] >> m & 1 != 0,
                    })
                    .collect(),
                current_map: a[3] as usize,
            };
            let set = Setting {
                kinds: &kinds,
                human_mask: s[1] as u8,
                on_screen: s[2] as i32,
                quiet: s[3] != 0,
                air_huts: s[4] != 0,
                turn: s[5] as i16,
                policy_one: s[6] == 1,
                allowance: s[10] as u8,
            };
            let mut probe = Probe {
                at: (p.units[unit].x, p.units[unit].y),
                stop: s[7] != 0,
                woken: s[8] != 0,
                hut_units: s[9] != 0,
                log: Vec::new(),
            };
            let mut want = p.units.clone();
            let to = usize::try_from(a[1]).ok();
            let answer = cross(&mut p, &set, unit, to, a[2] as u8, &mut probe);
            assert_eq!(answer, f[7] == "1", "{line}");
            assert_eq!(p.current_map.to_string(), f[8], "{line}");
            let tiles: Vec<[u8; 6]> = p.spots.iter().map(|spot| spot.tile).collect();
            assert_eq!(
                tiles,
                f[9].split(',').map(hex).collect::<Vec<_>>(),
                "{line}"
            );
            for change in f[10].split(',').filter(|c| *c != "-") {
                let (slot, unit) = change.split_once('=').unwrap();
                want[slot.parse::<usize>().unwrap()] = rider(unit);
            }
            moved += usize::from(want[unit].map != a[3] as i16);
            p.units.truncate(want.len());
            assert_eq!(p.units, want, "{line}");
            let calls = if probe.log.is_empty() {
                "-".into()
            } else {
                probe.log.join(",")
            };
            assert_eq!(calls, f[11], "{line}");
            count += 1;
            yes += usize::from(answer);
        }
        assert_eq!((count, yes, moved), (2000, 1407, 966));
    }
}
