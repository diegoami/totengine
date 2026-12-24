//! The map-link transit test `0x57393c(unit, x, y, map)` (#22, #183), from the unpatched `civ2.bak`
//! (`tools/map_transit_check.py`: 2,000 native contexts, evidence §Map-link transit): may a unit
//! cross to another map at the same x, y by its own ability, without a transporter?
//!
//! Test of Time worlds hold up to four maps. `@MAP_TRANSPORT_RELATIONSHIPS` in Rules.txt lists up to
//! sixteen links between two maps, and a unit type's `@UNITS_ADVANCED` field F ("native transport
//! ability") has one bit per link. The answer is yes when some link the type may use joins this map
//! to one that
//!
//! * neither the type nor, for a type with a hold, any unit of its stack is barred from (field B);
//! * has no unit of another civ on the tile, and no city that anybody owns;
//! * has a terrain there on which the type may stand;
//! * agrees with this map on sea or land there, unless the unit flies.
//!
//! A city that anybody owns on *this* tile refuses first. **Native quirk, ported**: the mark "barred"
//! is never cleared, so one usable link to a barred map refuses every link after it in the list.
//!
//! **Nothing calls this.** The engine plays one map and holds no link table, so the caller supplies
//! both. The answer names no map: choosing one is `0x573e89`, crossing is `0x571fa0`, neither ported.

/// The most links the rules loader reads (`0x413f3d`), and the most maps a world has.
pub const MAX_LINKS: usize = 16;
pub const MAX_MAPS: usize = 4;

const OCEAN: u8 = 10;
const AIR: i8 = 1;
/// `@UNITS_ADVANCED` field G bit `0x10`: the type stands on any terrain.
const ANY_TERRAIN: u8 = 0x10;
/// The owner nibble that means nobody.
const NOBODY: u8 = 0xF;

/// What the test reads of the unit and its type.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Traveller {
    /// Field F, type word `+0x22`: bit `i` for link `i`.
    pub native: i16,
    /// Field B, type byte `+0x15`: bit `m` bars the type from map `m`.
    pub barred: u8,
    /// Type byte `+0x11`: the hold.
    pub hold: i8,
    /// Type byte `+9`: 0 land, 1 air, 2 sea.
    pub domain: i8,
    /// Field G, type byte `+0x24`.
    pub flags: u8,
    pub owner: u8,
}

/// The same x, y on one map.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Crossing {
    /// The game's six-byte tile record.
    pub tile: [u8; 6],
    /// Bit `t`: terrain `t` is impassable on this map (`0x66f8c6`, -2).
    pub impassable: u16,
}

impl Crossing {
    fn terrain(&self) -> u8 {
        self.tile[0] & 0x0F
    }

    fn sea(&self) -> bool {
        self.terrain() == OCEAN
    }

    fn owner(&self) -> Option<u8> {
        Some(self.tile[5] >> 4).filter(|&o| o != NOBODY)
    }

    /// `0x57042e`: the owner of the city here (a city, not an airbase, transporter or pollution).
    fn city_owner(&self) -> Option<u8> {
        self.owner().filter(|_| self.tile[1] & 0xC2 == 0x02)
    }

    /// `0x57054f`: the owner of the units here.
    fn unit_owner(&self) -> Option<u8> {
        self.owner().filter(|_| self.tile[1] & 0x01 != 0)
    }
}

/// `0x57393c`. `links` are the pairs of `0x5f5380`; `stack` holds field B of every unit of the unit's
/// stack, itself included; `maps` is the tile on each map. Off the map (`on_map` false) the original
/// answers every read with one fixed record and no owner: give that record for each map.
/// An entry that names no map of `maps` leads nowhere (engine policy beyond the original's -1).
pub fn native_transit(
    unit: &Traveller,
    stack: &[u8],
    map: usize,
    links: &[(i8, i8)],
    maps: &[Crossing],
    on_map: bool,
) -> bool {
    let Some(here) = maps.get(map) else {
        return false;
    };
    if unit.native == 0 || (on_map && here.city_owner().is_some()) {
        return false;
    }
    let mut barred = false;
    for (i, &(a, b)) in links.iter().take(MAX_LINKS).enumerate() {
        if unit.native as u16 >> i & 1 == 0 {
            continue;
        }
        let other = match (usize::try_from(a), usize::try_from(b)) {
            (Ok(a), Ok(b)) if a == map => b,
            (Ok(a), Ok(b)) if b == map => a,
            _ => continue,
        };
        let Some(there) = maps.get(other) else {
            continue;
        };
        let bars = |mask: u8| mask >> other & 1 != 0;
        barred |= bars(unit.barred)
            || (unit.hold != 0 && stack.len() > 1 && stack.iter().any(|&m| bars(m)));
        if barred {
            continue;
        }
        if on_map
            && (there.unit_owner().is_some_and(|o| o != unit.owner) || there.city_owner().is_some())
        {
            continue;
        }
        if unit.flags & ANY_TERRAIN == 0 && there.impassable >> there.terrain() & 1 != 0 {
            continue;
        }
        if unit.domain == AIR || there.sea() == here.sea() {
            return true;
        }
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    fn numbers(text: &str) -> Vec<i64> {
        text.split(':').map(|v| v.parse().unwrap()).collect()
    }

    #[test]
    fn native_map_transit_vectors() {
        let text = include_str!("../../../docs/evidence/map-transit-vectors.txt");
        let (mut count, mut allowed) = (0, 0);
        for line in text.lines().filter(|l| !l.starts_with('#')) {
            let f: Vec<&str> = line.split(' ').collect();
            let t = numbers(f[2]);
            let unit = Traveller {
                native: t[0] as i16,
                barred: t[1] as u8,
                hold: t[2] as i8,
                domain: t[3] as i8,
                flags: t[4] as u8,
                owner: t[5] as u8,
            };
            let stack: Vec<u8> = numbers(f[3]).iter().map(|&v| v as u8).collect();
            let links: Vec<(i8, i8)> = f[4]
                .split(',')
                .filter(|l| *l != "-")
                .map(|l| (numbers(l)[0] as i8, numbers(l)[1] as i8))
                .collect();
            let maps: Vec<Crossing> = f[5]
                .split(',')
                .zip(numbers(f[6]))
                .map(|(hex, impassable)| Crossing {
                    tile: crate::scenario::unhex(hex).unwrap().try_into().unwrap(),
                    impassable: impassable as u16,
                })
                .collect();
            let map = f[0].parse().unwrap();
            let answer = native_transit(&unit, &stack, map, &links, &maps, f[1] == "1");
            assert_eq!(answer, f[7] == "1", "{line}");
            count += 1;
            allowed += usize::from(answer);
        }
        assert_eq!((count, allowed), (2000, 592));
    }

    /// The engine's own world has no link: the answer is no, whatever the unit.
    #[test]
    fn a_world_without_links_lets_nobody_cross() {
        let unit = Traveller {
            native: -1,
            barred: 0,
            hold: 0,
            domain: AIR,
            flags: 0,
            owner: 1,
        };
        let open = Crossing {
            tile: [2, 0, 0, 1, 0, 0xF0],
            impassable: 0,
        };
        assert!(!native_transit(&unit, &[0], 0, &[], &[open], true));
        assert!(native_transit(&unit, &[0], 0, &[(0, 1)], &[open; 2], true));
        // A link to a map the world does not have leads nowhere.
        assert!(!native_transit(&unit, &[0], 0, &[(0, 1)], &[open], true));
    }
}
