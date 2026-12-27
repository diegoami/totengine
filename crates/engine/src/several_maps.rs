//! Worlds of up to four maps (Midgard, #331), as one tall world.
//!
//! **Engine policy.** The original keeps a current map (`0x6762f8`) and gives it to every accessor. Here a place says
//! its map by itself: its y is `1024 * map + y`, and [`MapState`] holds the tiles of all maps one after another. So
//! [`MapState::stored_index`] answers for every map, two units on the same x, y of two maps are no stack, and nobody's
//! neighbour, city radius or way leads from one map to another: the rows between two maps do not exist. On the first
//! map, and so in every game with one map, a place and its index are what they always were.
//!
//! The landmasses need nothing: the original numbers them 64 to a map in one table of 256 (static, from the files).
//!
//! **Not used by a game yet.** [`crate::boot`] loads the first map alone. What is still missing here: terrain rules by
//! map, the villages of the other maps, and every way from one map to another.

use crate::{MapState, WorldState};

/// Rows from one map's first to the next one's. The original's maps have at most 256.
pub const ROWS_APART: u16 = 1024;

/// The map a row lies on.
pub fn map_of(y: u16) -> usize {
    usize::from(y / ROWS_APART)
}

/// The row of `map` with the number `y` on it. A place off the board (the original parks units at negative
/// coordinates) stays where it is, on no map.
pub fn row_on(map: usize, y: u16) -> u16 {
    if y < ROWS_APART {
        y + ROWS_APART * map as u16
    } else {
        y
    }
}

/// The place without its map, as the original's records have it.
pub fn without_map(y: u16) -> u16 {
    y % ROWS_APART
}

impl MapState {
    /// The tiles of one map.
    pub fn surface(&self) -> usize {
        self.stored_w * self.stored_h
    }

    /// How many maps the world holds.
    pub fn maps(&self) -> usize {
        self.terrain.len().checked_div(self.surface()).unwrap_or(0)
    }

    /// Of a place that is not on the first map: its index.
    pub(crate) fn index_beyond(&self, x: usize, y: usize) -> Option<usize> {
        let apart = usize::from(ROWS_APART);
        let (map, row) = (y / apart, y % apart);
        (self.stored_h <= apart && map < self.maps() && row < self.stored_h)
            .then(|| map * self.surface() + row * self.stored_w + x / 2)
    }

    /// The place of a stored tile, the reverse of [`Self::stored_index`].
    pub fn place(&self, index: usize) -> (u16, u16) {
        let (map, tile) = (index / self.surface(), index % self.surface());
        let row = tile / self.stored_w;
        let x = 2 * (tile % self.stored_w) + (row & 1);
        (x as u16, row_on(map, row as u16))
    }
}

/// [`crate::boot`] with all the maps of the file: their tiles, units and cities.
pub fn boot_all_maps(sav: &tot_kit::SaveFile, rng_seed: u64) -> WorldState {
    let mut w = crate::boot(sav, rng_seed);
    for (map, block) in sav.maps.iter().enumerate().skip(1) {
        w.map.append(crate::map_from(sav, block));
        for (unit, record) in w.units.iter_mut().zip(&sav.units) {
            if usize::from(record.map_id()) != map || record.id() == 0 {
                continue;
            }
            unit.id = record.id();
            unit.y = row_on(map, unit.y);
            unit.goto = unit.goto.map(|(x, y)| (x, row_on(map, y)));
            if let Some(civ) = usize::from(unit.owner).checked_sub(1) {
                if let Some(civ) = w.civs.get_mut(civ) {
                    civ.unit_count += 1;
                }
            }
        }
        for (city, record) in w.cities.iter_mut().zip(&sav.cities) {
            if usize::from(record.map_id()) != map {
                continue;
            }
            // Elsewhere "map 0" asks whether a city is in the world that is played.
            (city.city_id, city.map_id) = (record.city_id(), 0);
            city.y = row_on(map, city.y);
        }
    }
    w
}

impl MapState {
    fn append(&mut self, mut other: MapState) {
        self.terrain.append(&mut other.terrain);
        self.landmass.append(&mut other.landmass);
        self.site_bits.append(&mut other.site_bits);
        self.fertility.append(&mut other.fertility);
        self.special.append(&mut other.special);
        self.river.append(&mut other.river);
        self.road.append(&mut other.road);
        self.rail.append(&mut other.rail);
        self.improvements.append(&mut other.improvements);
        self.visible.append(&mut other.visible);
        self.owner.append(&mut other.owner);
        for (mine, theirs) in
            (self.known_improvements.iter_mut()).zip(&mut other.known_improvements)
        {
            mine.append(theirs);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The small map of the tests three times.
    fn tall() -> MapState {
        let mut w = crate::boot(&crate::tests_support::synthetic_save(), 0);
        let n = w.map.surface();
        let one = w.map.clone();
        for _ in 0..2 {
            w.map.append(one.clone());
        }
        assert_eq!((w.map.maps(), w.map.terrain.len()), (3, 3 * n));
        w.map
    }

    #[test]
    fn every_tile_has_one_place_and_no_neighbour_on_another_map() {
        let map = tall();
        let (width, height) = (2 * map.stored_w as i32, map.stored_h as u16);
        let mut found = 0;
        for i in 0..map.terrain.len() {
            let (x, y) = map.place(i);
            assert_eq!(map.stored_index(x, y), Some(i));
            assert_eq!(map_of(y), i / map.surface());
            for (dx, dy) in crate::movement::NEIGHBOURS {
                let (nx, ny) = ((i32::from(x) + dx).rem_euclid(width), i32::from(y) + dy);
                let there = u16::try_from(ny)
                    .ok()
                    .and_then(|ny| map.stored_index(nx as u16, ny));
                let row = i32::from(without_map(y)) + dy;
                assert_eq!(there.is_some(), (0..i32::from(height)).contains(&row));
                if let Some(j) = there {
                    assert_eq!(
                        j / map.surface(),
                        i / map.surface(),
                        "({x}, {y}) + ({dx}, {dy})"
                    );
                    found += 1;
                }
            }
        }
        assert!(found > map.terrain.len());
        // The rows between two maps, and after the last, do not exist.
        for y in [
            height,
            ROWS_APART - 1,
            ROWS_APART + height,
            3 * ROWS_APART,
            u16::MAX,
        ] {
            assert_eq!(map.stored_index(0, y), None, "{y}");
        }
    }
}
