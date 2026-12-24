//! Transporters between maps (#22, #183): the test `0x573c1f(unit, x, y, map)` whether a unit may use the
//! one on a tile, and the map at its far end, `0x572cbd(1, x, y, map)`, from the unpatched `civ2.bak`
//! (`tools/map_transporter_check.py`: 2,000 native contexts, evidence §Transporters between maps).
//!
//! A transporter is one record with two ends, each an x, y and a map. A unit may use it when
//!
//! * a link of `@MAP_TRANSPORT_RELATIONSHIPS` that field E of its type ("use transport site") allows joins
//!   the two maps of the record, in either order;
//! * no unit of another civ stands at the **unit's** x, y on the other map;
//! * the terrain there is not impassable for the type.
//!
//! It asks for no city, no sea or land, no barred map (field B), and not whose the transporter is.
//!
//! **Native quirks, ported.** The far end's own x, y are never looked at: the crossing
//! ([`crate::map_crossing`]) keeps the unit's x, y too. The test takes the *first* live record on the tile,
//! the far end the first whose map fits, which is the same record. The human's command `0x549ce7` looks for a
//! transporter first and for the unit's own ability ([`crate::map_transit`]) only after it (static reading).
//!
//! **Nothing calls this**: the engine plays one map and holds no link table.

use crate::map_choice::unit_owner;
use crate::map_transit::{Crossing, MAX_LINKS};

/// `@UNITS_ADVANCED` field G bit `0x10`: the type stands on any terrain.
const ANY_TERRAIN: u8 = 0x10;

/// One 14-byte record of `0x6031e8`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Transporter {
    /// x, y and map of each end.
    pub ends: [(i16, i16, i8); 2],
    /// Byte `+11`: -1 marks a removed transporter; its other values are not decoded.
    pub tag: i8,
}

impl Transporter {
    /// The map at the other end, seen from `map`.
    pub fn far_end(&self, map: i8) -> i8 {
        let [near, far] = self.ends;
        if near.2 == map {
            far.2
        } else {
            near.2
        }
    }
}

/// What the test reads of the unit and its type.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Passenger {
    /// Field E, type word `+0x20`: bit `i` for link `i`.
    pub use_site: i16,
    /// Field G, type byte `+0x24`.
    pub flags: u8,
    pub owner: u8,
}

/// `0x573ddc`, and the search of `0x572cbd`: the first live transporter at x, y (of its first end) with an
/// end on `map`.
pub fn transporter_at(sites: &[Transporter], x: i16, y: i16, map: i8) -> Option<usize> {
    sites.iter().position(|s| {
        s.tag != -1 && (s.ends[0].0, s.ends[0].1) == (x, y) && s.ends.iter().any(|end| end.2 == map)
    })
}

/// `0x573c1f` for a transporter that exists. `there` is the tile at the unit's x, y on the far end's map.
/// (With a transporter's number for x and -1 for y, as `0x57448f` calls it, the original reads its
/// off-the-map record here: give that one, with nobody as its owner.)
pub fn may_use(unit: &Passenger, site: &Transporter, links: &[(i8, i8)], there: &Crossing) -> bool {
    let (a, b) = (site.ends[0].2, site.ends[1].2);
    let linked =
        links.iter().take(MAX_LINKS).enumerate().any(|(i, &link)| {
            unit.use_site as u16 >> i & 1 != 0 && (link == (a, b) || link == (b, a))
        });
    linked
        && unit_owner(&there.tile).is_none_or(|o| o == unit.owner)
        && (unit.flags & ANY_TERRAIN != 0 || there.impassable >> (there.tile[0] & 0x0F) & 1 == 0)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn numbers(text: &str) -> Vec<i64> {
        text.split(':').map(|v| v.parse().unwrap()).collect()
    }

    #[test]
    fn native_map_transporter_vectors() {
        let text = include_str!("../../../docs/evidence/map-transporter-vectors.txt");
        let (mut run, mut allowed, mut ends) = (0, 0, 0);
        for line in text.lines().filter(|l| !l.starts_with('#')) {
            let f: Vec<&str> = line.split(' ').collect();
            let map: i8 = f[0].parse().unwrap();
            let at = numbers(f[1]);
            let number: i64 = f[2].parse().unwrap();
            let v = numbers(f[3]);
            let unit = Passenger {
                use_site: v[0] as i16,
                flags: v[1] as u8,
                owner: v[2] as u8,
            };
            let sites: Vec<Transporter> = f[4]
                .split(',')
                .map(|s| {
                    let n = numbers(s);
                    Transporter {
                        ends: [
                            (n[0] as i16, n[1] as i16, n[2] as i8),
                            (n[3] as i16, n[4] as i16, n[5] as i8),
                        ],
                        tag: n[6] as i8,
                    }
                })
                .collect();
            let links: Vec<(i8, i8)> = f[5]
                .split(',')
                .filter(|l| *l != "-")
                .map(|l| (numbers(l)[0] as i8, numbers(l)[1] as i8))
                .collect();
            let hex = |h: &str| -> [u8; 6] {
                let bytes = crate::scenario::unhex(h).unwrap();
                bytes.try_into().unwrap()
            };
            let tiles: Vec<[u8; 6]> = f[6].split(',').map(hex).collect();
            let impassable = numbers(f[8]);

            let found = transporter_at(&sites, at[0] as i16, at[1] as i16, map);
            let far = found.map_or(-1, |i| sites[i].far_end(map));
            assert_eq!(far.to_string(), f[10], "{line}");
            ends += usize::from(found.is_some());

            let site = usize::try_from(number).ok().or(found);
            assert_eq!(site.is_none(), f[9] == "-", "{line}");
            let Some(site) = site else { continue };
            let to = sites[site].far_end(map) as usize;
            let mut there = Crossing {
                tile: tiles[to],
                impassable: impassable[to] as u16,
            };
            if number >= 0 {
                there.tile = hex(f[7]);
                there.tile[5] |= 0xF0;
            }
            let answer = may_use(&unit, &sites[site], &links, &there);
            assert_eq!(answer, f[9] == "1", "{line}");
            run += 1;
            allowed += usize::from(answer);
        }
        assert_eq!((run, allowed, ends), (1498, 500, 1421));
    }
}
