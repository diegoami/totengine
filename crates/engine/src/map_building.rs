//! Building a transporter between maps (#183), from the unpatched `civ2.bak` (`tools/map_building_check.py`: 1,500 native
//! contexts): from which maps a type can (`0x5729e2`), to which it can now (`0x572f47`, `0x573090`), a person's two
//! menus (`0x5733a0`), what a computer's Settlers do (the block `0x516d97..0x517000`), and the record at the end of the
//! work (`0x572ba9`) and when it is taken away (`0x572e57`).
//!
//! * Field C of the type names links. It builds from a map of a link to the other one, where no city or airbase stands at
//!   the same place, both places are sea or both land, and no unit of another civ stands.
//! * The number of a link by three is its **kind**: the original has three pictures, and the record keeps it.
//! * A computer's Settlers begin one two to five steps from their nearest city, on a tile without city, airbase or
//!   pollution, by a draw: one chance in 256 before turn 20, one in 100 where one of the kind stands nearer than three
//!   steps, else the rarer the more of the kind there are.
//!
//! **Native quirks, ported.** The search for one near looks at the tile on whatever map it is, so that one of another map
//! counts too. The draw of the link never finds the sixteenth. Whether the ground there is closed to units is not asked.
//!
//! **Policy.** A person who leaves the menu of kinds builds nothing; the original builds one of the kind 15.

use crate::map_transporter::{transporter_at, Transporter};

/// `0x505b1f`'s mission byte of Settlers that build one.
pub const BUILDING: u8 = 0x2B;
const KINDS: usize = 3;
const OCEAN: u8 = 10;
const FANTASY: u8 = 2;
/// The original's table holds so many records.
const MOST: usize = 0x3FF;

/// `0x5729e2`: the word `0x5f471c`, bit `4 * a + b` for each map `a` the type can build from to `b`.
pub fn builds_from(build: u16, links: &[(i8, i8)]) -> u16 {
    let links = links.iter().take(16).enumerate();
    links
        .filter(|&(i, &(a, b))| build >> i & 1 != 0 && a >= 0 && b >= 0)
        .fold(0, |word, (_, &(a, b))| {
            word | 1 << (4 * a + b) | 1 << (4 * b + a)
        })
}

/// The place on its map and all others, for a unit that would build.
#[derive(Debug, Clone, Copy)]
pub struct Site<'a> {
    /// Field C of its type.
    pub build: u16,
    pub links: &'a [(i8, i8)],
    pub map: usize,
    pub owner: u8,
    /// The tile at the unit's x and y on every map there is.
    pub tiles: &'a [[u8; 6]],
}

impl Site<'_> {
    /// The links it may build that lead from this map, with where to.
    fn ways(&self) -> impl Iterator<Item = (usize, usize)> + '_ {
        let here = self.map as i8;
        let links = self.links.iter().take(16).enumerate();
        links.filter_map(move |(i, &(a, b))| {
            let to = match (a == here, b == here) {
                (true, _) => b,
                (_, true) => a,
                _ => return None,
            };
            if self.build >> i & 1 == 0 || to == here {
                return None;
            }
            Some((i, usize::try_from(to).ok()?))
        })
    }

    /// `0x573090`: whether the place on `map` lets one be built.
    fn open(&self, map: usize) -> bool {
        let sea = |tile: &[u8; 6]| tile[0] & 0x0F == OCEAN;
        self.tiles.get(map).is_some_and(|there| {
            there[1] & 2 == 0
                && sea(there) == sea(&self.tiles[self.map])
                && (there[1] & 1 == 0 || there[5] >> 4 == self.owner)
        })
    }

    /// The menu of maps, and whether each is open.
    pub fn maps(&self) -> Vec<(usize, bool)> {
        let joined = |map: &usize| self.ways().any(|(_, to)| to == *map);
        let maps = (0..self.tiles.len()).filter(joined);
        maps.map(|map| (map, self.open(map))).collect()
    }

    /// The menu of kinds for one to `map`.
    pub fn kinds(&self, map: usize) -> Vec<u8> {
        let has = |kind: &usize| self.ways().any(|(i, to)| to == map && i % KINDS == *kind);
        (0..KINDS).filter(has).map(|kind| kind as u8).collect()
    }

    /// `0x57427c`: the kind and the map a computer's Settlers take, by lot.
    fn drawn(&self, rand: &mut dyn FnMut() -> i32) -> Option<(u8, usize)> {
        let mut kind = rand() as usize % KINDS;
        for _ in 0..KINDS {
            kind = (kind + 1) % KINDS;
            for _ in 0..5 {
                let link = rand() as usize % 5 * KINDS + kind;
                let way = self.ways().find(|&(i, _)| i == link);
                if let Some((_, to)) = way.filter(|&(_, to)| self.open(to)) {
                    return Some((kind as u8, to));
                }
            }
        }
        None
    }
}

/// What a computer's Settlers ask besides.
#[derive(Debug, Clone, Copy)]
pub struct Builder<'a> {
    pub site: Site<'a>,
    pub at: (i16, i16),
    /// The steps to the nearest city of its own, and whether no other city is nearer.
    pub distance: i32,
    pub own: bool,
    /// The ground is closed to units (`0x5706e4`).
    pub closed: bool,
    pub family: u8,
    pub turn: i16,
    pub sites: &'a [Transporter],
}

impl Builder<'_> {
    /// `0x574160(3, kind, x, y, map)`: how many of the kind there are, or `None` where one is nearer than three steps.
    fn of_the_kind(
        &self,
        kind: u8,
        distance: &dyn Fn((i16, i16), (i16, i16)) -> i32,
    ) -> Option<i32> {
        let mut count = 0;
        for site in self.sites.iter().filter(|s| s.tag == kind as i8) {
            let end = site.ends[usize::from(site.ends[0].2 != self.site.map as i8)];
            if distance(self.at, (end.0, end.1)) < 3 {
                return None;
            }
            count += 1;
        }
        Some(count)
    }

    /// The block: the kind and the map of the transporter that is begun now.
    pub fn begins(
        &self,
        distance: &dyn Fn((i16, i16), (i16, i16)) -> i32,
        rand: &mut dyn FnMut() -> i32,
    ) -> Option<(u8, usize)> {
        let Site {
            build, links, map, ..
        } = self.site;
        if builds_from(build, links) >> (4 * map) & 0xF == 0 {
            return None;
        }
        let flags = self.site.tiles.get(map)?[1];
        if self.closed || !(2..6).contains(&self.distance) || !self.own || flags & 0x82 != 0 {
            return None;
        }
        if !self.site.maps().iter().any(|&(_, open)| open) {
            return None;
        }
        let (kind, to) = self.site.drawn(rand)?;
        let mut n = match self.of_the_kind(kind, distance) {
            None => 100,
            Some(count) => (count >> 3) * (count >> 3) + 4,
        };
        if self.family == FANTASY && matches!(flags, 3 | 5) {
            n += 3;
        }
        if self.turn < 20 {
            n = 0x100;
        }
        (rand() % n == 0).then_some((kind, to))
    }
}

/// `0x572ba9`: the new record goes where one was taken away, else to the end.
pub fn put(sites: &mut Vec<Transporter>, new: Transporter) {
    if let Some(gone) = sites.iter_mut().find(|s| s.tag == -1) {
        *gone = new;
    } else if sites.len() < MOST {
        sites.push(new);
    }
}

/// `0x572e57`: the transporter there is no more. Its other map, whose tile loses the mark too.
pub fn take_away(sites: &mut [Transporter], x: i16, y: i16, map: i8) -> Option<i8> {
    let site = &mut sites[transporter_at(sites, x, y, map)?];
    site.tag = -1;
    Some(site.far_end(map))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn numbers(text: &str) -> Vec<i64> {
        let parts = text.split(':').filter(|p| *p != "-");
        parts.map(|v| v.parse().unwrap()).collect()
    }

    /// The records as the tool hashes them.
    fn hash(sites: &[Transporter]) -> String {
        let row = |s: &Transporter| {
            let [a, b] = s.ends;
            format!("{}:{}:{}:{}:{}:{}:{}", a.0, a.1, a.2, b.0, b.1, b.2, s.tag)
        };
        let text = sites.iter().map(row).collect::<Vec<_>>().join(",");
        let mix = |h: u64, b: u8| (h ^ u64::from(b)).wrapping_mul(0x100_0000_01B3);
        format!("{:016x}", text.bytes().fold(0xCBF2_9CE4_8422_2325, mix))
    }

    #[test]
    fn native_map_building_vectors() {
        let text = include_str!("../../../docs/evidence/map-building-vectors.txt");
        let (mut begun, mut built, mut gone, mut menus) = (0, 0, 0, 0);
        for line in text.lines().filter(|l| !l.starts_with('#')) {
            let f: Vec<&str> = line.split(' ').collect();
            let (u, picks, draws) = (numbers(f[0]), numbers(f[1]), numbers(f[2]));
            let list = |field: &str| -> Vec<Vec<i64>> {
                let parts = field.split(',').filter(|p| *p != "-");
                parts.map(numbers).collect()
            };
            let sites: Vec<Transporter> = (list(f[3]).iter())
                .map(|n| Transporter {
                    ends: [
                        (n[0] as i16, n[1] as i16, n[2] as i8),
                        (n[3] as i16, n[4] as i16, n[5] as i8),
                    ],
                    tag: n[6] as i8,
                })
                .collect();
            let links: Vec<(i8, i8)> = (list(f[4]).iter())
                .map(|n| (n[0] as i8, n[1] as i8))
                .collect();
            let tiles: Vec<[u8; 6]> = (f[5].split(','))
                .map(|tile| crate::scenario::unhex(tile).unwrap().try_into().unwrap())
                .collect();
            let (map, at, build) = (u[0] as usize, (u[1] as i16, u[2] as i16), u[4] as u16);
            assert_eq!(builds_from(build, &links).to_string(), f[7], "{line}");
            let site = Site {
                build,
                links: &links,
                map,
                owner: u[3] as u8,
                tiles: &tiles[..=u[10] as usize],
            };
            let builder = Builder {
                site,
                at,
                distance: u[8] as i32,
                own: u[9] == 1,
                closed: numbers(f[6])[map] >> (tiles[map][0] & 0x0F) & 1 != 0,
                family: u[5] as u8,
                turn: u[6] as i16,
                sites: &sites,
            };
            let distance = |a: (i16, i16), b: (i16, i16)| {
                let mut dx = (i32::from(a.0) - i32::from(b.0)).abs();
                if u[7] == 0 && dx > 12 {
                    dx = 24 - dx;
                }
                (dx + (i32::from(a.1) - i32::from(b.1)).abs()) >> 1
            };
            let mut drawn = 0;
            let begins = builder.begins(&distance, &mut || {
                drawn += 1;
                draws[drawn - 1] as i32
            });
            let native: Vec<&str> = f[8].split(':').collect();
            let mine = match begins {
                Some((kind, to)) => [
                    "builds",
                    "11",
                    "43",
                    &(to | usize::from(kind) << 4).to_string(),
                ]
                .map(String::from),
                None => ["on", native[1], "0", "0"].map(String::from),
            };
            assert_eq!(
                (&mine[..], drawn.to_string().as_str()),
                (
                    &native[..4]
                        .iter()
                        .map(|s| s.to_string())
                        .collect::<Vec<_>>()[..],
                    native[4]
                ),
                "{line}"
            );
            begun += usize::from(begins.is_some());

            // A person: a menu is shown where there is a choice, of maps also where only one of them is open.
            let mut shown = Vec::new();
            let maps = site.maps();
            let mut to = maps.iter().find(|m| m.1).map(|m| m.0);
            if maps.len() > 1 {
                let row = maps
                    .iter()
                    .map(|&(m, open)| format!("{m}.{}", u8::from(open)));
                shown.push(format!("m{}", row.collect::<Vec<_>>().join("+")));
                let open: Vec<usize> = maps.iter().filter(|m| m.1).map(|m| m.0).collect();
                to = usize::try_from(picks[0])
                    .ok()
                    .filter(|_| !open.is_empty())
                    .map(|p| open[p % open.len()]);
            }
            let answer = to.map(|to| {
                let kinds = site.kinds(to);
                let mut kind = kinds[0];
                if kinds.len() > 1 {
                    let row = kinds.iter().map(|k| format!("{k}.1"));
                    shown.push(format!("k{}", row.collect::<Vec<_>>().join("+")));
                    kind = kinds[picks[1] as usize % kinds.len()];
                }
                to | usize::from(kind) << 4
            });
            let shown = if shown.is_empty() {
                "-".into()
            } else {
                shown.join("/")
            };
            let mine = format!(
                "{}:{}:{shown}",
                u8::from(answer.is_some()),
                answer.unwrap_or(0)
            );
            assert_eq!(mine, f[9], "{line}");
            menus += usize::from(shown != "-");

            // The work's end.
            let end: Vec<&str> = f[10].split(':').collect();
            let aim: usize = end[0].parse().unwrap();
            let mut after = sites.clone();
            let mut flags: Vec<u8> = tiles.iter().map(|t| t[1]).collect();
            if !(flags[map] & 0xC2 == 2 && tiles[map][5] >> 4 != 15) {
                let ends = [(at.0, at.1, map as i8), (at.0, at.1, (aim & 15) as i8)];
                put(
                    &mut after,
                    Transporter {
                        ends,
                        tag: (aim >> 4) as i8,
                    },
                );
                for m in [map, aim & 15] {
                    flags[m] = (flags[m] | 0x82) & !0x40;
                }
                built += 1;
            }
            let words = |flags: &[u8]| flags.iter().map(u8::to_string).collect::<Vec<_>>();
            assert_eq!(
                (after.len().to_string(), hash(&after)),
                (end[1].into(), end[2].into()),
                "{line}"
            );
            assert_eq!(
                (words(&flags), "255"),
                (end[4..].iter().map(|s| s.to_string()).collect(), end[3]),
                "{line}"
            );

            // Taken away.
            let away: Vec<&str> = f[11].split(':').collect();
            let mut after = sites.clone();
            let mut flags: Vec<u8> = tiles.iter().map(|t| t[1]).collect();
            let far = take_away(&mut after, at.0, at.1, map as i8);
            flags[map] &= !0x82;
            if let Some(far) = far {
                flags[far as usize] &= !0x82;
            }
            assert_eq!(
                (u8::from(far.is_some()).to_string(), hash(&after)),
                (away[0].into(), away[1].into()),
                "{line}"
            );
            assert_eq!(words(&flags), away[2..], "{line}");
            gone += usize::from(far.is_some());
        }
        assert_eq!((begun, built, gone, menus), (134, 1343, 770, 469));
    }
}
