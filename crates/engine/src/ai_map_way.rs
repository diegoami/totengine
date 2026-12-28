//! How the original's AI sends a unit to another map (#183), from the unpatched `civ2.bak`
//! (`tools/ai_map_way_check.py`: 3,000 native contexts): the block `0x516a6e..0x516d97` of the unit AI `0x50ee31`, with
//! the draw `0x574505(unit, map)` and the search `0x5743e3(unit, limit)` it asks.
//!
//! In this order, and the first that applies ends the unit's run:
//!
//! 1. A unit that crosses by its own ability ([`crate::map_transit`]), outside a city, goes to the map of
//!    [`crate::map_choice`] if the civ means to expand on this landmass (policy 4), else by the draw.
//! 2. On a transporter it may use ([`crate::map_transporter`]) it goes through if that is where its Go To led, else
//!    once in fifty. If not, nothing more is asked.
//! 3. Without a Go To it looks for the nearest transporter it may use, at most five steps away, and gets a Go To
//!    there, by the same policy or the draw.
//!
//! **The draw** is one chance in `n`: [`Times::one_in`].
//!
//! Barbarians have the first alone (`0x50a322..0x50a3c3` of `0x509a51`), without the plans: [`Way::by_itself`]
//! (`tools/barbarian_way_check.py`: 1,000 native contexts).
//!
//! **Native quirks, ported.** The search asks with the transporter's number and the row -1, so the tile beyond is read
//! as the record for places off the map, a copy of the world's first tile: what really stands there is not looked at, and
//! where the far map closes that tile's terrain no transporter is found at all. It does not skip a removed one. In a
//! fantasy game the chance falls by a third again towards the leader's own map.

use crate::map_choice::{choose_map, city_owner, owner, Chooser};
use crate::map_transit::{native_transit, Crossing, Traveller};
use crate::map_transporter::{may_use, transporter_at, Passenger, Transporter};

/// `0x505b1f`'s mission byte of a unit sent to a transporter.
pub const TO_A_TRANSPORTER: u8 = 0x3D;
/// The search takes what is nearer than this.
const REACH: i32 = 6;
/// Once in so many a unit goes through the transporter it happens to stand on.
const BY_CHANCE: i32 = 0x32;
const SCIENCE_FICTION: u8 = 1;
const FANTASY: u8 = 2;

/// What the draw reads besides the maps.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Times {
    pub domain: i8,
    pub role: i8,
    pub owner: u8,
    /// The unit's damage (`+0xc`).
    pub damage: u8,
    /// The game family (`0x607782`), the turn and the difficulty (`0x607658`).
    pub family: u8,
    pub turn: i16,
    pub difficulty: u8,
    /// The map of the civ's leader in `@INITIAL_SETTINGS` (`0x606f80`).
    pub home: i32,
}

impl Times {
    /// The `n` of `0x574505` for a unit on `map` that would go to `to`.
    pub fn one_in(&self, map: i32, to: i32) -> i32 {
        let turn = i32::from(self.turn);
        if self.owner != 0 {
            let mut n = if matches!(self.role, 4 | 5) { 6 } else { 12 };
            if self.domain == 1 {
                n += n >> 1;
            }
            if self.family == FANTASY {
                if turn < 20 {
                    n <<= 5;
                }
                if map == 0 || to != 0 {
                    n <<= 1;
                    if self.home == to {
                        n += n >> 1;
                    }
                }
            } else if self.family == SCIENCE_FICTION && map >= to {
                n <<= 2;
            }
            return n;
        }
        // Barbarians. In an ordinary game the original reads a local nothing wrote; 0 here (engine policy).
        let mut n = 0x20;
        let mut wait = 0;
        if self.family == FANTASY {
            wait = 30;
        } else if self.family == SCIENCE_FICTION {
            wait = 35;
            if map < to || map - to > 1 {
                n <<= 4;
            }
        }
        if self.damage < 10 {
            n = 2;
        }
        let early = match self.difficulty {
            0..=4 => (5 - i32::from(self.difficulty)) * wait > turn,
            _ => turn < 25,
        };
        if early {
            250
        } else {
            n
        }
    }

    /// `0x574505`.
    pub fn go(&self, map: i32, to: i32, rand: &mut dyn FnMut() -> i32) -> bool {
        rand() % self.one_in(map, to) == 0
    }
}

/// The unit, its square on every map, and the world's ways.
#[derive(Debug, Clone)]
pub struct Way<'a> {
    pub times: Times,
    pub slot: usize,
    pub map: usize,
    pub at: (i16, i16),
    /// The Go To: whether the orders are one, and the place with its map, which stays when the orders end.
    pub going: bool,
    pub goal: Option<(i16, i16, i16)>,
    /// Type word `+0x20` (field E).
    pub use_site: i16,
    pub traveller: Traveller,
    /// Field B of every unit on the square, the unit's included.
    pub stack: &'a [u8],
    pub links: &'a [(i8, i8)],
    pub sites: &'a [Transporter],
    pub spots: &'a [Crossing],
    /// The record `0x672860` for places off the map.
    pub off: [u8; 6],
    /// The civ's policy for the landmass it stands on is to expand.
    pub expands: bool,
}

/// What the block does.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Step {
    /// Nothing: the unit AI goes on at `0x516d97`.
    On,
    /// It crosses to the map by itself.
    Crosses(usize),
    /// It takes the transporter it stands on, and its orders end.
    Passes(usize),
    /// A Go To, with the mission [`TO_A_TRANSPORTER`], to the transporter at the place.
    Sent(i16, i16),
}

impl Way<'_> {
    fn passenger(&self) -> Passenger {
        Passenger {
            use_site: self.use_site,
            flags: self.traveller.flags,
            owner: self.traveller.owner,
        }
    }

    /// `0x5743e3`: the number of the nearest transporter nearer than `limit`; `distance` is `0x566c40`.
    pub fn nearest(
        &self,
        limit: i32,
        distance: &dyn Fn((i16, i16), (i16, i16)) -> i32,
    ) -> Option<usize> {
        let (mut best, mut found) = (limit, None);
        for (i, site) in self.sites.iter().enumerate() {
            let map = self.map as i8;
            if site.ends.iter().all(|end| end.2 != map) {
                continue;
            }
            let Some(far) = usize::try_from(site.far_end(map))
                .ok()
                .and_then(|m| self.spots.get(m))
            else {
                continue;
            };
            let mut there = Crossing {
                tile: self.off,
                ..*far
            };
            there.tile[5] |= 0xF0;
            if !may_use(&self.passenger(), site, self.links, &there) {
                continue;
            }
            let d = distance(self.at, (site.ends[0].0, site.ends[0].1));
            if d < best {
                (best, found) = (d, Some(i));
            }
        }
        found
    }

    /// The first part of the block, and the barbarians' `0x50a322..0x50a3c3` whole: the map the unit crosses to now by
    /// its own ability.
    pub fn by_itself(&self, rand: &mut dyn FnMut() -> i32) -> Option<usize> {
        let here = self.spots.get(self.map)?;
        if !native_transit(
            &self.traveller,
            self.stack,
            self.map,
            self.links,
            self.spots,
            true,
        ) || city_owner(&here.tile).is_some()
        {
            return None;
        }
        let chooser = Chooser {
            native: self.traveller.native,
            domain: self.traveller.domain,
            owner: self.traveller.owner,
            slot: self.slot,
            map: self.map,
            human: false,
            turn: self.times.turn as u16,
        };
        let tiles: Vec<[u8; 6]> = self.spots.iter().map(|s| s.tile).collect();
        let to = choose_map(&chooser, self.links, &tiles, true, &mut |_| None)?;
        (self.expands || self.times.go(self.map as i32, to as i32, rand)).then_some(to)
    }

    /// The block.
    pub fn step(
        &self,
        distance: &dyn Fn((i16, i16), (i16, i16)) -> i32,
        rand: &mut dyn FnMut() -> i32,
    ) -> Step {
        let Some(here) = self.spots.get(self.map) else {
            return Step::On;
        };
        let map = self.map as i32;
        if let Some(to) = self.by_itself(rand) {
            return Step::Crosses(to);
        }
        if self.use_site == 0 {
            return Step::On;
        }
        let far = |x: i16, y: i16| {
            let at = transporter_at(self.sites, x, y, self.map as i8);
            at.map(|i| (i, self.sites[i].far_end(self.map as i8)))
        };
        // `0x5704fa`: the tile shows a transporter, and has an owner.
        let shown = here.tile[1] & 0x82 == 0x82 && owner(&here.tile).is_some();
        let under = far(self.at.0, self.at.1).filter(|_| shown);
        let usable = under.and_then(|(i, to)| {
            let to = usize::try_from(to).ok()?;
            let there = self.spots.get(to)?;
            may_use(&self.passenger(), &self.sites[i], self.links, there).then_some(to)
        });
        if let Some(to) = usable {
            let meant = self.goal == Some((self.at.0, self.at.1, self.map as i16));
            return if meant || rand() % BY_CHANCE == 0 {
                Step::Passes(to)
            } else {
                Step::On
            };
        }
        if self.going {
            return Step::On;
        }
        let Some(site) = self.nearest(REACH, distance) else {
            return Step::On;
        };
        let (x, y, _) = self.sites[site].ends[0];
        let to = far(x, y).map_or(-1, |(_, to)| i32::from(to));
        if self.expands || self.times.go(map, to, rand) {
            Step::Sent(x, y)
        } else {
            Step::On
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn numbers(text: &str) -> Vec<i64> {
        text.split(':').map(|v| v.parse().unwrap()).collect()
    }

    #[test]
    fn native_ai_map_way_vectors() {
        let text = include_str!("../../../docs/evidence/ai-map-way-vectors.txt");
        let (mut goes, mut near, mut steps) = (0, 0, [0; 4]);
        // The barbarians' block (`tools/barbarian_way_check.py`) has the same fields and one answer.
        let raiders = include_str!("../../../docs/evidence/barbarian-way-vectors.txt");
        let mut raids = 0;
        let lines = text.lines().chain(raiders.lines());
        for line in lines.filter(|l| !l.starts_with('#')) {
            let f: Vec<&str> = line.split(' ').collect();
            let (u, t, w, q) = (numbers(f[0]), numbers(f[1]), numbers(f[2]), numbers(f[3]));
            let list = |field: &str| -> Vec<Vec<i64>> {
                let parts = field.split(',').filter(|p| *p != "-");
                parts.map(numbers).collect()
            };
            let sites: Vec<Transporter> = (list(f[4]).iter())
                .map(|n| Transporter {
                    ends: [
                        (n[0] as i16, n[1] as i16, n[2] as i8),
                        (n[3] as i16, n[4] as i16, n[5] as i8),
                    ],
                    tag: n[6] as i8,
                })
                .collect();
            let links: Vec<(i8, i8)> = (list(f[5]).iter())
                .map(|n| (n[0] as i8, n[1] as i8))
                .collect();
            let hex =
                |h: &str| -> [u8; 6] { crate::scenario::unhex(h).unwrap().try_into().unwrap() };
            let closed = numbers(f[8]);
            let spots: Vec<Crossing> = (f[6].split(',').zip(&closed))
                .map(|(tile, &closed)| Crossing {
                    tile: hex(tile),
                    impassable: closed as u16,
                })
                .collect();
            let stack = [t[2] as u8];
            let way = Way {
                times: Times {
                    domain: t[3] as i8,
                    role: t[4] as i8,
                    owner: u[3] as u8,
                    damage: u[9] as u8,
                    family: w[0] as u8,
                    turn: w[1] as i16,
                    difficulty: w[2] as u8,
                    home: w[3] as i32,
                },
                slot: u[4] as usize,
                map: u[0] as usize,
                at: (u[1] as i16, u[2] as i16),
                going: u[5] == 12,
                goal: Some((u[6] as i16, u[7] as i16, u[8] as i16)),
                use_site: t[0] as i16,
                traveller: Traveller {
                    native: t[1] as i16,
                    barred: t[2] as u8,
                    hold: 0,
                    domain: t[3] as i8,
                    flags: t[5] as u8,
                    owner: u[3] as u8,
                },
                stack: &stack,
                links: &links,
                sites: &sites,
                spots: &spots,
                off: hex(f[7]),
                expands: w[4] == 4,
            };
            let distance = |a: (i16, i16), b: (i16, i16)| {
                let mut dx = (i32::from(a.0) - i32::from(b.0)).abs();
                if w[5] == 0 && dx > 12 {
                    dx = 24 - dx;
                }
                (dx + (i32::from(a.1) - i32::from(b.1)).abs()) >> 1
            };
            let drawn = std::cell::Cell::new(0);
            let mut rand = || {
                drawn.set(drawn.get() + 1);
                q[1 + drawn.get()] as i32
            };
            let answers = numbers(f[9]);
            if f.len() == 10 {
                assert!(!way.expands || way.times.owner == 0);
                let raid = Way {
                    expands: false,
                    ..way
                };
                let to = raid.by_itself(&mut rand).map_or(-1, |m| m as i64);
                assert_eq!([to, drawn.get() as i64], answers[..], "{line}");
                raids += usize::from(to >= 0);
                continue;
            }
            let go = way.times.go(way.map as i32, q[0] as i32, &mut rand);
            assert_eq!(
                (i64::from(go), drawn.get() as i64),
                (answers[0], answers[1]),
                "{line}"
            );
            goes += usize::from(go);
            let nearest = way.nearest(q[1] as i32, &distance);
            assert_eq!(nearest.map_or(-1, |i| i as i64), answers[2], "{line}");
            assert_eq!(answers[3], 0);
            near += usize::from(nearest.is_some());

            drawn.set(0);
            let step = way.step(&distance, &mut rand);
            let (kind, map, orders, mission, goal) = match step {
                Step::On => ("on", -1, u[5], 0, (u[6], u[7], u[8])),
                Step::Crosses(m) => ("crossed", m as i64, u[5], 0, (u[6], u[7], u[8])),
                Step::Passes(m) => ("passed", m as i64, 0xFF, 0, (u[6], u[7], u[8])),
                Step::Sent(x, y) => ("sent", -1, 12, TO_A_TRANSPORTER, (x.into(), y.into(), u[0])),
            };
            let got = format!(
                "{kind}:{map}:{orders}:{mission}:{}:{}:{}",
                goal.0, goal.1, goal.2
            );
            let (rest, count) = f[10].rsplit_once(':').unwrap();
            let (want, _local) = rest.rsplit_once(':').unwrap();
            assert_eq!(got, want, "{line}");
            assert_eq!(drawn.get().to_string(), count, "{line}");
            steps[match step {
                Step::On => 0,
                Step::Crosses(_) => 1,
                Step::Passes(_) => 2,
                Step::Sent(..) => 3,
            }] += 1;
        }
        assert_eq!((goes, near, raids), (1383, 799, 396));
        assert_eq!(steps, [2099, 576, 105, 220]);
    }
}
