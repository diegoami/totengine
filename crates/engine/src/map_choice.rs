//! The choice of map `0x573e89(unit, x, y, map)` (#22, #183), from the unpatched `civ2.bak`
//! (`tools/map_choice_check.py`: 2,000 native contexts, evidence §Choice of map): where does a unit go
//! that crosses by its own ability ([`crate::map_transit`])?
//!
//! * The **reachable** maps (`0x572f47`) are the other ends of every link from the unit's map that field F
//!   of `@UNITS_ADVANCED` allows, without the unit's own map.
//! * Of these the **open** ones (`0x573218`) have, at the unit's x, y, no city that anybody owns, no unit
//!   of another civ, and sea or land as here, unless the unit flies.
//! * A **human** civ gets a menu of the reachable maps in map order, the closed ones greyed, the first open
//!   one chosen beforehand, but only when there are two or more entries. One entry is taken without a
//!   question if it is open; if it is closed the answer is no map.
//! * A **computer** civ takes the only open map, or with several the first open one from
//!   `(turn + unit number) mod maps` on.
//!
//! **Native quirks, ported.** The choice does not ask field B (barred from map) nor impassable terrain, so it
//! can offer, and answer with, a map that the test `0x57393c` had refused. The crossing
//! ([`crate::map_crossing`]) then refuses impassable terrain, but not a barred map.
//!
//! **Nothing calls this**: the engine plays one map and holds no link table.

use crate::map_transit::MAX_LINKS;

const OCEAN: u8 = 10;
const AIR: i8 = 1;

pub(crate) fn is_sea(tile: &[u8; 6]) -> bool {
    tile[0] & 0x0F == OCEAN
}

/// `0x570169`: the tile's owner, the high nibble of byte 5; 15 is nobody.
pub(crate) fn owner(tile: &[u8; 6]) -> Option<u8> {
    Some(tile[5] >> 4).filter(|&o| o != 0xF)
}

/// `0x57042e`: the owner of the city here (a city, not an airbase, transporter or pollution).
pub(crate) fn city_owner(tile: &[u8; 6]) -> Option<u8> {
    owner(tile).filter(|_| tile[1] & 0xC2 == 0x02)
}

/// `0x57054f`: the owner of the units here.
pub(crate) fn unit_owner(tile: &[u8; 6]) -> Option<u8> {
    owner(tile).filter(|_| tile[1] & 0x01 != 0)
}

/// What the choice reads of the unit, its type and the game.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Chooser {
    /// Field F, type word `+0x22`: bit `i` for link `i`.
    pub native: i16,
    /// Type byte `+9`: 1 flies.
    pub domain: i8,
    pub owner: u8,
    /// The unit's record number.
    pub slot: usize,
    /// The unit's map.
    pub map: usize,
    pub human: bool,
    pub turn: u16,
}

/// The menu a human civ gets.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Menu {
    /// The reachable maps, and whether each can be chosen.
    pub entries: Vec<(usize, bool)>,
    /// The entry chosen beforehand; without one every entry is greyed.
    pub first: Option<usize>,
}

/// `0x572f47(unit, 2)`: a bit for each map the links lead to. A link end below 0 leads nowhere.
pub fn reachable(native: i16, map: usize, links: &[(i8, i8)]) -> u8 {
    let mut maps = 0;
    let mut add = |to: i8| {
        if (0..8).contains(&to) {
            maps |= 1 << to;
        }
    };
    for (i, &(a, b)) in links.iter().take(MAX_LINKS).enumerate() {
        if native as u16 >> i & 1 != 0 {
            if usize::try_from(a) == Ok(map) {
                add(b);
            }
            if usize::try_from(b) == Ok(map) {
                add(a);
            }
        }
    }
    maps & !(1 << map)
}

/// `0x573218`: whether a reachable map is open to the unit at its x, y.
fn open(unit: &Chooser, here: &[u8; 6], there: &[u8; 6]) -> bool {
    (unit.domain == AIR || is_sea(there) == is_sea(here))
        && city_owner(there).is_none()
        && unit_owner(there).is_none_or(|o| o == unit.owner)
}

/// `0x573e89`. `tiles` is the tile at the unit's x, y on each map of the world, `ask` shows a human the
/// menu and answers with the map picked (none when it is closed without a pick). Off the map (`on_map`
/// false) the original answers every read with one fixed record and no owner: give that record for each map.
pub fn choose_map(
    unit: &Chooser,
    links: &[(i8, i8)],
    tiles: &[[u8; 6]],
    on_map: bool,
    ask: &mut dyn FnMut(&Menu) -> Option<usize>,
) -> Option<usize> {
    let here = tiles.get(unit.map)?;
    let unowned = |tile: &[u8; 6]| {
        let mut tile = *tile;
        if !on_map {
            tile[5] |= 0xF0;
        }
        tile
    };
    let mask = reachable(unit.native, unit.map, links);
    let maps: Vec<(usize, bool)> = tiles
        .iter()
        .enumerate()
        .filter(|(m, _)| mask >> m & 1 != 0)
        .map(|(m, there)| (m, open(unit, here, &unowned(there))))
        .collect();
    let first = maps.iter().find(|(_, open)| *open).map(|&(m, _)| m);
    if unit.human {
        if maps.len() < 2 {
            return first;
        }
        return ask(&Menu {
            entries: maps,
            first,
        });
    }
    let is_open = |m: usize| maps.contains(&(m, true));
    first?;
    let start = usize::from(unit.turn) + unit.slot;
    (0..tiles.len())
        .map(|k| (start + k) % tiles.len())
        .find(|&m| is_open(m))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn numbers(text: &str) -> Vec<i64> {
        text.split(':').map(|v| v.parse().unwrap()).collect()
    }

    #[test]
    fn native_map_choice_vectors() {
        let text = include_str!("../../../docs/evidence/map-choice-vectors.txt");
        let (mut count, mut found, mut menus) = (0, 0, 0);
        for line in text.lines().filter(|l| !l.starts_with('#')) {
            let f: Vec<&str> = line.split(' ').collect();
            let v = numbers(f[3]);
            let unit = Chooser {
                native: v[0] as i16,
                domain: v[1] as i8,
                owner: v[2] as u8,
                human: v[3] >> v[2] & 1 != 0,
                turn: v[4] as u16,
                slot: v[5] as usize,
                map: f[0].parse().unwrap(),
            };
            // Without its text the original makes no menu and answers none. Not ported.
            if v[6] == 0 && unit.human {
                assert_eq!((f[6], f[7], f[8]), ("-", "-", "-1"));
                continue;
            }
            let links: Vec<(i8, i8)> = f[4]
                .split(',')
                .filter(|l| *l != "-")
                .map(|l| (numbers(l)[0] as i8, numbers(l)[1] as i8))
                .collect();
            let tiles: Vec<[u8; 6]> = f[5]
                .split(',')
                .take(f[1].parse().unwrap())
                .map(|hex| crate::scenario::unhex(hex).unwrap().try_into().unwrap())
                .collect();
            let mut shown = None;
            let answer = choose_map(&unit, &links, &tiles, f[2] == "1", &mut |menu| {
                shown = Some(menu.clone());
                usize::try_from(v[7]).ok()
            });
            assert_eq!(answer.map_or(-1, |m| m as i64).to_string(), f[8], "{line}");
            match &shown {
                Some(menu) => {
                    let entries: Vec<String> = menu
                        .entries
                        .iter()
                        .map(|&(m, open)| format!("{m}:{}", u8::from(open)))
                        .collect();
                    assert_eq!(entries.join(","), f[6], "{line}");
                    let first = menu.first.map_or("none".into(), |m| m.to_string());
                    assert_eq!(first, f[7], "{line}");
                    menus += 1;
                }
                None => assert_eq!(f[7], "-", "{line}"),
            }
            count += 1;
            found += usize::from(answer.is_some());
        }
        assert_eq!((count, found, menus), (1957, 824, 212));
    }

    /// The engine's own world has no link: there is no map to go to, and nobody is asked.
    #[test]
    fn a_world_without_links_offers_no_map() {
        let unit = Chooser {
            native: -1,
            domain: AIR,
            owner: 1,
            slot: 0,
            map: 0,
            human: true,
            turn: 0,
        };
        let tile = [2, 0, 0, 1, 0, 0xF0];
        let mut ask = |_: &Menu| -> Option<usize> { panic!("asked") };
        assert_eq!(choose_map(&unit, &[], &[tile], true, &mut ask), None);
        // One reachable map is taken without a question; a map the world lacks is none.
        let links = [(0, 1), (2, 0)];
        assert_eq!(
            choose_map(&unit, &links, &[tile; 2], true, &mut ask),
            Some(1)
        );
        assert_eq!(choose_map(&unit, &links, &[tile], true, &mut ask), None);
    }
}
