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
//! **Not used by a game yet.** [`crate::boot`] loads the first map alone and keeps the others aside, until a game asks
//! for [`ALL_MAPS`]. Units go from one map to another by [`crate::crossing`].

use crate::player::Observation;
use crate::{City, MapState, Unit, WorldState};
use std::sync::Arc;

/// A correction: the game is played on all maps of its file, not on the first alone. Of use only where somebody lives
/// on another map. **No client asks for it yet.**
pub(crate) const ALL_MAPS: u32 = 256;

/// Rows from one map's first to the next one's. The original's maps have at most 256.
pub const ROWS_APART: u16 = 1024;

/// The map a row lies on.
pub fn map_of(y: u16) -> usize {
    usize::from(y / ROWS_APART)
}

/// The row of `map` with the number `y` on it. A place off the board (records have negative
/// coordinates) stays where it is, on no map.
pub fn row_on(map: usize, y: u16) -> u16 {
    if y < ROWS_APART {
        y + ROWS_APART * map as u16
    } else {
        y
    }
}

impl Observation {
    /// What of it lies on one map, as an observation of a world with that map alone: the way to whoever draws one map
    /// or speaks of its places. Lists that go by a unit's or city's index keep everybody.
    pub fn on_map(&self, map: usize) -> Observation {
        let surface = usize::from(self.w2) / 2 * usize::from(self.h);
        let tiles = map * surface..(map + 1) * surface;
        let mut one = self.clone();
        one.seen = self.seen.get(tiles.clone()).unwrap_or(&[]).to_vec();
        one.improvements = self.improvements.get(tiles).unwrap_or(&[]).to_vec();
        one.units.retain(|u| map_of(u.y) == map);
        one.cities.retain(|c| map_of(c.y) == map);
        for y in
            (one.units.iter_mut().map(|u| &mut u.y)).chain(one.cities.iter_mut().map(|c| &mut c.y))
        {
            *y = without_map(*y);
        }
        one
    }
}

/// Why a log or checkpoint is refused that names a map its game is not played on.
pub const NO_SUCH_MAP: &str =
    "It names a place on another map, but its game is played on the first map alone.";

/// Splits a place into the plain one, which stays, and its map.
pub(crate) fn take_map(at: &mut (u16, u16)) -> usize {
    let map = map_of(at.1);
    at.1 = without_map(at.1);
    map
}

/// The one way a map is written beside a plain place, in order logs and checkpoints: the word `@map` after the y, which
/// is word `y` of the text. Nothing for the first map, and so nothing in any game that has one map.
pub(crate) fn with_map(text: String, y: usize, map: usize) -> String {
    if map == 0 {
        return text;
    }
    let mut words: Vec<&str> = text.split(' ').collect();
    let mark = format!("@{map}");
    words.insert(y + 1, &mark);
    words.join(" ")
}

/// The reverse: the text without the word, and the map; 0 when there is none.
///
/// It looks at every word, so no order or command may carry free text: names are written in hex, and must stay so.
pub(crate) fn without_map_word(text: &str) -> (std::borrow::Cow<'_, str>, usize) {
    let of = |word: &str| word.strip_prefix('@').and_then(|map| map.parse().ok());
    match text.split(' ').find_map(of) {
        Some(map) => {
            let words: Vec<&str> = text.split(' ').filter(|w| of(w).is_none()).collect();
            (words.join(" ").into(), map)
        }
        None => (text.into(), 0),
    }
}

/// Puts a map that was read back into its place.
pub(crate) fn put_map(
    at: Option<&mut (u16, u16)>,
    map: usize,
    w: &WorldState,
) -> Result<(), &'static str> {
    if map == 0 {
        return Ok(());
    }
    if map >= w.map.maps() {
        return Err(NO_SUCH_MAP);
    }
    let at = at.ok_or("a map without a place")?;
    at.1 = row_on(map, at.1);
    Ok(())
}

/// The stored tile at (x, y) for whoever holds the tiles in a list of its own: `width` and `height` are one map's, in
/// tile coordinates, `tiles` how many the list has.
pub(crate) fn tile_index(width: i32, height: i32, tiles: usize, x: i32, y: i32) -> Option<usize> {
    if x < 0 || x >= width {
        return None;
    }
    cell_index(
        i32::from(ROWS_APART),
        (width >> 1, height),
        tiles,
        x >> 1,
        y,
    )
}

/// The same for the blocks of four by four that long walks go by (`region.rs`).
pub(crate) fn block_index(width: i32, height: i32, blocks: usize, x: i32, y: i32) -> Option<usize> {
    if x < 0 || x >= width {
        return None;
    }
    cell_index(BLOCK_ROWS_APART, (width, height), blocks, x, y)
}

/// The rows of blocks of `map`.
pub(crate) fn block_rows(map: usize, height: i32) -> std::ops::Range<i32> {
    let first = BLOCK_ROWS_APART * map as i32;
    first..first + height
}

const BLOCK_ROWS_APART: i32 = ROWS_APART as i32 / 4;

fn cell_index(
    apart: i32,
    (row, height): (i32, i32),
    cells: usize,
    x: i32,
    y: i32,
) -> Option<usize> {
    if y < 0 {
        return None;
    }
    if y < height {
        return Some((row * y + x) as usize);
    }
    let (map, y) = (y / apart, y % apart);
    let there = height <= apart && y < height && ((map + 1) * height * row) as usize <= cells;
    there.then_some(((map * height + y) * row + x) as usize)
}

/// The number of a row on its own map, for rules that ask how near an edge is.
pub(crate) fn own_row(height: i32, y: i32) -> i32 {
    if y < height {
        y
    } else {
        y % i32::from(ROWS_APART)
    }
}

/// The place without its map, as the original's records have it.
pub fn without_map(y: u16) -> u16 {
    y % ROWS_APART
}

/// Rows from the terrain of one map to that of the next in the rules of a game on several maps ([`add_ground`]).
pub(crate) const GROUND_APART: usize = 64;

/// The first terrain row of a map in `@TERRAIN` of a game on all maps.
pub fn ground_row(map: usize) -> usize {
    GROUND_APART * map
}

/// The first terrain row of the map on which `y` lies.
pub(crate) fn ground_of(y: u16) -> usize {
    GROUND_APART * map_of(y)
}

/// `@TERRAIN1` to `@TERRAIN3` are the terrains of the other maps, by the same numbers. In a game on all maps they follow
/// in `@TERRAIN`.
///
/// Static: the original keeps 33 rows of 24 bytes a map at `0x66f8b0`. Changing the map (`0x56e2c3`) copies that map's
/// into the table all its rules read (`0x5d11e8`, at `0x56e4b4`) and takes that map's seed (`0x56e4a6`).
pub(crate) fn add_ground(rules: &mut tot_kit::Rules) {
    /// The terrains and their two resources each.
    const ROWS: usize = 33;
    const MAPS: usize = 4;
    let first = (rules.section("TERRAIN")).map_or(Vec::new(), |s| s.rows.clone());
    for map in 1..MAPS {
        // Policy: a map without a table has the first one's. The original looks in the game's own Rules.txt
        // (`0x486659`). The installed scenarios with several maps bring all four.
        let own = (rules.section(&format!("TERRAIN{map}"))).map(|s| s.rows.clone());
        let rows = own.unwrap_or_else(|| first.clone());
        if let Some(all) = rules.sections.get_mut("TERRAIN") {
            all.rows.truncate(GROUND_APART * map);
            all.rows.resize(GROUND_APART * map, Vec::new());
            all.rows.extend(rows.into_iter().take(ROWS));
        }
    }
}

impl MapState {
    /// The row of the tile's terrain in the rules.
    pub fn ground(&self, tile: usize) -> usize {
        let terrain = usize::from(self.terrain[tile] & 0x0F);
        if self.other_seeds.is_empty() {
            return terrain;
        }
        GROUND_APART * (tile / self.surface()) + terrain
    }

    /// The seed of a map's villages and resources.
    pub(crate) fn seed(&self, map: usize) -> u16 {
        match map.checked_sub(1) {
            None => self.resource_seed,
            Some(other) => (self.other_seeds.get(other).copied()).unwrap_or(self.resource_seed),
        }
    }

    /// [`crate::yields::special`] at a place.
    pub(crate) fn special_at(&self, byte: u8, x: i32, y: i32) -> usize {
        let map = map_of(y.max(0) as u16);
        crate::yields::special(self.seed(map), byte, x, own_row(self.stored_h as i32, y))
    }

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

/// What a file has on its other maps, kept beside the world until a game asks for it.
#[derive(Debug)]
pub(crate) struct Elsewhere {
    transporters: Vec<crate::map_transporter::Transporter>,
    maps: Vec<MapState>,
    /// By slot, with the map in their y.
    units: Vec<(usize, Unit)>,
    cities: Vec<(usize, City)>,
}

impl Elsewhere {
    pub(crate) fn of(sav: &tot_kit::SaveFile) -> Option<Arc<Elsewhere>> {
        let mut e = Elsewhere {
            transporters: crate::crossing::transporters(sav),
            maps: Vec::new(),
            units: Vec::new(),
            cities: Vec::new(),
        };
        for map in sav.maps.iter().skip(1) {
            let mut tiles = crate::map_from(sav, map);
            tiles.resource_seed = map.seed;
            e.maps.push(tiles);
        }
        let stacks = crate::units_from(&sav.units);
        for (i, record) in sav.units.iter().enumerate() {
            let map = usize::from(record.map_id());
            if map == 0 || record.id() == 0 {
                continue;
            }
            let mut unit = stacks[i].clone();
            unit.id = record.id();
            unit.y = row_on(map, unit.y);
            unit.goto = unit.goto.map(|(x, y)| (x, row_on(map, y)));
            e.units.push((i, unit));
        }
        for (i, record) in sav.cities.iter().enumerate() {
            let map = usize::from(record.map_id());
            if map == 0 || record.city_id() == 0 {
                continue;
            }
            let mut city = crate::city_from(record);
            // To the rules "map 0" asks whether a city is in the world that is played.
            city.map_id = 0;
            city.y = row_on(map, city.y);
            e.cities.push((i, city));
        }
        (!e.maps.is_empty()).then(|| Arc::new(e))
    }
}

impl WorldState {
    /// Whether somebody lives on another map than the first, and is not in this world yet.
    pub(crate) fn lives_elsewhere(&self) -> bool {
        (self.elsewhere.as_ref()).is_some_and(|e| !e.units.is_empty() || !e.cities.is_empty())
    }

    /// Bring in the other maps of the file with all who live there. Only before anything has happened: their slots are
    /// free until somebody new takes them.
    pub(crate) fn join_maps(&mut self) -> Result<(), &'static str> {
        let e = self.elsewhere.clone().ok_or("this world has one map")?;
        let taken = e.units.iter().any(|(i, _)| self.units[*i].id != 0)
            || e.cities.iter().any(|(i, _)| self.cities[*i].city_id != 0);
        if taken {
            return Err("the game has begun without the other maps");
        }
        self.elsewhere = None;
        self.transporters = e.transporters.clone();
        for map in &e.maps {
            self.map.append(map.clone());
        }
        for (i, unit) in &e.units {
            if let Some(civ) = usize::from(unit.owner).checked_sub(1) {
                if let Some(civ) = self.civs.get_mut(civ) {
                    civ.unit_count += 1;
                }
            }
            self.units[*i] = unit.clone();
        }
        for (i, city) in &e.cities {
            self.cities[*i] = city.clone();
        }
        Ok(())
    }
}

/// [`crate::boot`] with all the maps of the file: their tiles, units and cities.
pub fn boot_all_maps(sav: &tot_kit::SaveFile, rng_seed: u64) -> WorldState {
    let mut w = crate::boot(sav, rng_seed);
    if w.elsewhere.is_some() {
        w.join_maps().expect("nothing has happened yet");
    }
    w
}

impl MapState {
    fn append(&mut self, mut other: MapState) {
        self.other_seeds.push(other.resource_seed);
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
            assert_eq!((x + y) & 1, 0, "a tile's x and y are both even or both odd");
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
        // What is off the board at a negative row stays there.
        assert_eq!((row_on(1, 5), row_on(2, 65436)), (ROWS_APART + 5, 65436));
        // Whoever holds the tiles in a list of its own finds the same.
        for y in 0..5 * ROWS_APART {
            let mine = tile_index(width, height.into(), map.terrain.len(), 3, y.into());
            assert_eq!(mine, map.stored_index(3, y), "{y}");
        }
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

    /// The file as if `map` were its only one, with that map's seed and terrains.
    fn only(
        sav: &tot_kit::SaveFile,
        rules: &tot_kit::Rules,
        map: usize,
    ) -> (WorldState, tot_kit::Rules) {
        let mut alone = sav.clone();
        alone.maps = vec![sav.maps[map].clone()];
        for u in &mut alone.units {
            u.raw[4] = if usize::from(u.map_id()) == map { 0 } else { 1 };
        }
        for c in &mut alone.cities {
            c.raw[4] = if usize::from(c.map_id()) == map { 0 } else { 1 };
        }
        let mut alone = crate::boot(&alone, 1);
        alone.map.resource_seed = sav.maps[map].seed;
        // With this map's terrains as the only ones.
        let mut its = rules.clone();
        if map > 0 {
            let rows = its.section(&format!("TERRAIN{map}")).unwrap().rows.clone();
            its.sections.get_mut("TERRAIN").unwrap().rows = rows;
        }
        (alone, its)
    }

    /// Whoever stands on a later map finds what it would find were that map alone in the world.
    #[test]
    fn each_map_is_what_it_is_alone() {
        let Some(home) = std::env::var_os("CIVTOT_HOME").map(std::path::PathBuf::from) else {
            eprintln!("skipping: no installation");
            return;
        };
        let read = |rel: &str| std::fs::read(home.join(rel)).ok();
        let (Some(bytes), Some(rules)) = (read("Midgard/Midgard.SCN"), read("Midgard/Rules.txt"))
        else {
            eprintln!("skipping: Midgard not installed");
            return;
        };
        let rules = tot_kit::parse_rules(&String::from_utf8_lossy(&rules));
        let sav = tot_kit::parse_sav(&bytes).unwrap();
        let all = boot_all_maps(&sav, 1);
        let (width, height) = (all.logical_width(), all.map.stored_h as i32);
        for map in 0..4 {
            let (alone, its) = only(&sav, &rules, map);
            let ours = {
                let mut ours = rules.clone();
                add_ground(&mut ours);
                ours
            };
            assert_eq!(
                crate::terrain_work::closed_terrains(&ours, map),
                crate::terrain_work::closed_terrains(&its, 0)
            );
            let closed = crate::terrain_work::closed_terrains(&its, 0);
            assert_eq!(closed, [0, 1 << 6, 1, 0][map], "map {map}");
            assert_eq!(
                crate::terrain_work::terrain_rows_from(&ours, ground_of(row_on(map, 9))),
                crate::terrain_work::terrain_rows(&its)
            );
            use crate::pollution::impassable_land;
            assert_eq!(
                impassable_land(&ours, row_on(map, 9)),
                impassable_land(&its, 9)
            );
            let mut villages = 0;
            for i in 0..alone.map.terrain.len() {
                let (x, y) = alone.map.place(i);
                let (far, j) = (
                    row_on(map, y),
                    all.map.stored_index(x, row_on(map, y)).unwrap(),
                );
                let ground = [all.map.ground(j), alone.map.ground(i)];
                assert_eq!(
                    ours.terrain_move_cost(ground[0]),
                    its.terrain_move_cost(ground[1])
                );
                assert_eq!(
                    ours.terrain_defense(ground[0]),
                    its.terrain_defense(ground[1])
                );
                assert_eq!(all.map.hut_at(x, far), alone.map.hut_at(x, y));
                villages += usize::from(alone.map.hut_at(x, y));
                let byte = alone.map.terrain[i];
                assert_eq!(
                    all.map.special_at(byte, x.into(), far.into()),
                    alone.map.special_at(byte, x.into(), y.into())
                );
            }
            assert!(villages > 0, "map {map}");
            // A step of each unit to each side.
            for (k, u) in alone.units.iter().enumerate().filter(|(_, u)| u.id != 0) {
                for (dx, dy) in crate::movement::NEIGHBOURS {
                    let Some(to) = alone.offset_tile(u.x, u.y, dx, dy) else {
                        continue;
                    };
                    let far = (to.0, row_on(map, to.1));
                    assert_eq!(all.step_cost(&ours, k, far), alone.step_cost(&its, k, to));
                    assert_eq!(all.closed_to(&ours, k, far), alone.closed_to(&its, k, to));
                }
            }
            let here = |y: i32| y + map as i32 * i32::from(ROWS_APART);
            let sites = [&all, &alone].map(crate::site::SiteMap::from_world);
            for y in -2..height + 2 {
                for x in (y & 1..width).step_by(2) {
                    let t = if y < 0 { y } else { here(y) };
                    assert_eq!(all.index(x, t).is_some(), alone.index(x, y).is_some());
                    assert_eq!(all.on_map(x, t), alone.on_map(x, y));
                    assert_eq!(all.is_ocean_tile(x, t), alone.is_ocean_tile(x, y));
                    assert_eq!(sites[0].inside(x, t), sites[1].inside(x, y));
                    assert_eq!(sites[0].record(x, t, 0), sites[1].record(x, y, 0));
                    assert_eq!(sites[0].city_owner(x, t, 0), sites[1].city_owner(x, y, 0));
                    assert_eq!(sites[0].unit_owner(x, t, 0), sites[1].unit_owner(x, y, 0));
                    let head =
                        [(&all, t), (&alone, y)].map(|(w, y)| w.head_of((x, y)).map(|u| u.id));
                    assert_eq!(head[0], head[1], "({x}, {y}) on map {map}");
                    let city = [(&all, t), (&alone, y)].map(|(w, y)| w.any_city((x, y)));
                    assert_eq!(city[0], city[1]);
                }
            }
            // What a civ sees of this map is what it would see there.
            for civ in 0..8 {
                let sees = |w: &WorldState, rules: &tot_kit::Rules| {
                    let mut w = w.clone();
                    w.reveal(civ);
                    w.observe(rules, civ, None)
                };
                let (one, mine) = (sees(&all, &ours).on_map(map), sees(&alone, &its).on_map(0));
                assert_eq!((one.w2, one.h), (mine.w2, mine.h));
                assert_eq!(one.seen, mine.seen, "civ {civ}, map {map}");
                assert_eq!(one.improvements, mine.improvements);
                assert_eq!((one.units, one.cities), (mine.units, mine.cities));
            }
            use crate::region::RegionCache;
            let regions = [(&all, &ours), (&alone, &its)]
                .map(|(w, r)| RegionCache::lazy().get(w, r).cloned().unwrap());
            let blocks = regions[1].land.len();
            let mine = map * blocks..(map + 1) * blocks;
            assert!(regions[1]
                .land
                .iter()
                .chain(&regions[1].sea)
                .any(|&b| b != 0));
            assert_eq!(regions[0].land[mine.clone()], regions[1].land);
            assert_eq!(regions[0].sea[mine], regions[1].sea);
            for (i, city) in alone
                .cities
                .iter()
                .enumerate()
                .filter(|(_, c)| c.city_id != 0)
            {
                assert_eq!(
                    all.city_output(&ours, i),
                    alone.city_output(&its, i),
                    "{}",
                    city.name
                );
            }
        }
    }

    /// A game takes the other maps in once, before anything has happened, and only where somebody lives there.
    #[test]
    fn a_game_asks_for_the_other_maps() {
        let Some(home) = std::env::var_os("CIVTOT_HOME").map(std::path::PathBuf::from) else {
            eprintln!("skipping: no installation");
            return;
        };
        let game = |file: &str, rules: &str| {
            let rules = std::fs::read(home.join(rules)).ok()?;
            let rules = tot_kit::parse_rules(&String::from_utf8_lossy(&rules));
            crate::player::Game::new(file, &std::fs::read(home.join(file)).ok()?, 3, rules, None)
                .ok()
        };
        let Some(mut midgard) = game("Midgard/Midgard.SCN", "Midgard/Rules.txt") else {
            eprintln!("skipping: Midgard not installed");
            return;
        };
        let alive = |g: &crate::player::Game| (1..8).filter(|&c| g.world.civ_alive(c)).count();
        assert_eq!((midgard.world.map.maps(), alive(&midgard)), (1, 3));
        assert_eq!(
            midgard.useful_corrections() & ALL_MAPS,
            0,
            "nobody is offered it yet"
        );
        midgard.correct(1, ALL_MAPS).unwrap();
        assert_eq!((midgard.world.map.maps(), alive(&midgard)), (4, 7));
        let far = |u: &&Unit| u.id != 0 && map_of(u.y) > 0 && u.y < 4 * ROWS_APART;
        let far: Vec<_> = midgard.world.units.iter().filter(far).collect();
        assert_eq!(far.len(), 19);
        assert!(far.iter().any(|u| u.moves_left > 0));
        assert!(midgard.correct(1, ALL_MAPS).is_err(), "once");
        if let Some(mut rome) = game(
            "Scenario/FallRome/ROMFALL.scn",
            "Scenario/FallRome/Rules.txt",
        ) {
            assert!(rome.correct(1, ALL_MAPS).is_err());
        }
    }

    fn midgard() -> Option<(tot_kit::SaveFile, tot_kit::Rules)> {
        let home = std::path::PathBuf::from(std::env::var_os("CIVTOT_HOME")?);
        let read = |rel: &str| std::fs::read(home.join(rel)).ok();
        let rules = tot_kit::parse_rules(&String::from_utf8_lossy(&read("Midgard/Rules.txt")?));
        Some((
            tot_kit::parse_sav(&read("Midgard/Midgard.SCN")?).unwrap(),
            rules,
        ))
    }

    /// The search for a road's end (`0x48c9c5`), with a net of roads and railroads laid over every map.
    #[test]
    fn roads_lead_on_every_map_as_on_that_map_alone() {
        let Some((sav, rules)) = midgard() else {
            eprintln!("skipping: Midgard not installed");
            return;
        };
        let mut ours = rules.clone();
        add_ground(&mut ours);
        for map in 0..4 {
            let (mut alone, its) = only(&sav, &rules, map);
            let mut all = boot_all_maps(&sav, 1);
            for i in 0..alone.map.terrain.len() {
                let (x, y) = alone.map.place(i);
                let j = all.map.stored_index(x, row_on(map, y)).unwrap();
                let (road, rail) = (i % 41 != 0, i % 17 != 0 && i % 41 != 0);
                (alone.map.road[i], alone.map.rail[i]) = (road, rail);
                (all.map.road[j], all.map.rail[j]) = (road, rail);
                let bits = (0x10 * u8::from(road)) | (0x20 * u8::from(rail));
                alone.map.improvements[i] |= bits;
                all.map.improvements[j] |= bits;
            }
            let mut answers = [0; 3];
            let land: Vec<_> = (0..alone.map.terrain.len())
                .filter(|&i| alone.map.terrain[i] != crate::movement::OCEAN_TERRAIN)
                .map(|i| alone.map.place(i))
                .collect();
            for (n, &from) in land.iter().enumerate().step_by(7) {
                let to = land[(n + 1 + n % 60) % land.len()];
                let far = |(x, y): (u16, u16)| (x, row_on(map, y));
                let one = alone.road_connection(&its, 1, from, to);
                assert_eq!(
                    all.road_connection(&ours, 1, far(from), far(to)),
                    one,
                    "{from:?}, {to:?}, map {map}"
                );
                answers[one as usize] += 1;
                // Never to the same place on another map.
                let other = (to.0, row_on((map + 1) % 4, to.1));
                assert_eq!(all.road_connection(&ours, 1, far(from), other), 0);
            }
            eprintln!("map {map}: {answers:?}");
            assert!(answers.iter().all(|&n| n > 0), "map {map}: {answers:?}");
        }
    }

    /// Barbarians on every map do what they would do with that map alone.
    #[test]
    fn barbarians_march_on_every_map_as_on_that_map_alone() {
        let Some((sav, rules)) = midgard() else {
            eprintln!("skipping: Midgard not installed");
            return;
        };
        let mut ours = rules.clone();
        add_ground(&mut ours);
        for map in 0..4 {
            let (mut alone, its) = only(&sav, &rules, map);
            let mut all = boot_all_maps(&sav, 1);
            (alone.turn, all.turn) = (30, 30);
            let open = |i: usize| {
                let (x, y) = alone.map.place(i);
                let ground = alone.map.ground(i);
                alone.map.terrain[i] != crate::movement::OCEAN_TERRAIN
                    && !crate::terrain_work::impassable(&its, ground)
                    && alone.city_at(x, y).is_none()
                    && !alone
                        .units
                        .iter()
                        .any(|u| u.id != 0 && (u.x, u.y) == (x, y))
            };
            let places: Vec<_> = (0..alone.map.terrain.len())
                .filter(|&i| i % 97 == 0 && open(i))
                .map(|i| alone.map.place(i))
                .take(12)
                .collect();
            let mut troop = Vec::new();
            for &(x, y) in &places {
                // In the same slot in both: the rules count with it.
                let mut unit = {
                    let mut w = alone.clone();
                    let made = w.spawn_unit(&its, 2, 0, x, y).unwrap();
                    w.units[made].clone()
                };
                unit.id = 9000 + troop.len() as u32;
                let one = alone.units.len();
                assert_eq!(one, all.units.len());
                alone.units.push(unit.clone());
                (unit.x, unit.y) = (x, row_on(map, y));
                all.units.push(unit);
                let same = one;
                troop.push((one, same));
            }
            let mut steps = 0;
            for _ in 0..6 {
                alone.start_turn(&its);
                all.start_turn(&ours);
                for &(unit, same) in &troop {
                    for _ in 0..3 {
                        if alone.units[unit].id == 0 || alone.units[unit].moves_left == 0 {
                            break;
                        }
                        let before = (alone.units[unit].x, alone.units[unit].y);
                        alone.visit_barbarian(&its, None, unit);
                        all.visit_barbarian(&ours, None, same);
                        let (a, b) = (&alone.units[unit], &all.units[same]);
                        assert_eq!(
                            (a.id != 0, a.x, row_on(map, a.y), a.moves_left, a.orders),
                            (b.id != 0, b.x, b.y, b.moves_left, b.orders),
                            "unit {unit} from {before:?}, map {map}"
                        );
                        steps += usize::from(before != (a.x, a.y));
                    }
                }
            }
            eprintln!("map {map}: {} barbarians, {steps} steps", troop.len());
            assert!(steps > 5, "map {map}");
        }
    }
}
