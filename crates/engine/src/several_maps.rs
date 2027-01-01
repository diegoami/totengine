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
//! **Offered by no client yet.** [`crate::boot`] loads the first map alone and keeps the others aside; a game on all maps
//! ([`ALL_MAPS`]) takes them in before its first turn. Units go from one map to another by [`crate::crossing`].

use crate::player::Observation;
use crate::{City, MapState, Unit, WorldState};
use std::sync::Arc;

/// The bit of [`WorldState::corrections`] of a game that is played on all maps of its file, not on the first alone. It
/// is set at the start, by the word `all-maps` of its setup ([`crate::human::HumanSession::scenario_on_all_maps`]), and
/// cannot be asked for later. **No client offers it yet.**
pub(crate) const ALL_MAPS: u64 = 256;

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

/// The place with its map, as a view or a message has it, split into the map and the plain place.
pub fn split(at: (u16, u16)) -> (usize, (u16, u16)) {
    (map_of(at.1), (at.0, without_map(at.1)))
}

/// The place on `map` for a command, from the plain one.
pub fn place_on(map: usize, at: (u16, u16)) -> (u16, u16) {
    (at.0, row_on(map, at.1))
}

impl crate::human::HumanView {
    /// The view for a client that shows one map: the observation of it ([`Observation::on_map`]), and the tiles and
    /// places of the cities plain. A message about a place keeps the map in it: [`split`] it. A command names a place by
    /// [`place_on`].
    pub fn on_map(&self, map: usize) -> Self {
        let mut one = self.clone();
        one.observation = self.observation.on_map(map);
        for tile in one.city_citizens.iter_mut().flat_map(|c| &mut c.radius) {
            if let Some(at) = &mut tile.position {
                *at = split(*at).1;
            }
        }
        for city in &mut one.city_info {
            for unit in city.supported.iter_mut().chain(&mut city.present) {
                unit.position = split(unit.position).1;
            }
        }
        one
    }
}

impl crate::human::HumanSession {
    /// How many maps the game is played on.
    pub fn maps(&self) -> usize {
        self.world_maps()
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

/// [`row_on`] for the rows that events name, which may lie off every map.
pub(crate) fn tall(map: i32, y: i32) -> i32 {
    y + i32::from(ROWS_APART) * map
}

/// Two places on one map.
pub(crate) fn same_map(a: u16, b: u16) -> bool {
    map_of(a) == map_of(b)
}

impl City {
    /// On the map of a place with the row `y`. The original's unit AI, and what the computer builds, look at the cities
    /// and units of the current map alone: static, each of its loops compares the record's map with `0x6762f8`.
    pub(crate) fn lies_by(&self, y: u16) -> bool {
        self.map_id == 0 && same_map(self.y, y)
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
    // The original's eleven grounds and their two resources each.
    add_rows(rules, 33);
}

/// The same with all rows of the maps that have ToTPP's sixteen grounds, for games with [`SIXTEEN_GROUNDS`].
pub(crate) fn add_sixteen_grounds(rules: &mut tot_kit::Rules) {
    add_rows(rules, 48);
}

fn add_rows(rules: &mut tot_kit::Rules, count: usize) {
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
            all.rows.extend(rows.into_iter().take(count));
        }
    }
}

/// Resources are read by the grounds of the rules, up to sixteen, where they have more than eleven ([`WorldState::resource_row`]). Older games go on
/// as they began, by the original's eleven.
pub(crate) const SIXTEEN_GROUNDS: u64 = 33_554_432;

/// How many grounds a map has ([`tot_kit::Rules::grounds_in`]): Napoleon has two maps with sixteen and two with eleven, the
/// Korean War Redux one with fourteen.
fn grounds_of(rules: &tot_kit::Rules, map: usize) -> usize {
    grounds_from(rules, ground_row(map))
}

/// The same for the map whose terrains begin at row `first`.
pub(crate) fn grounds_from(rules: &tot_kit::Rules, first: usize) -> usize {
    let rows = rules.section("TERRAIN").map_or(&[][..], |s| &s.rows);
    let own = rows.iter().skip(first).take(GROUND_APART);
    let own = own.take_while(|row| !row.is_empty()).count();
    rules.grounds_in(own, first / GROUND_APART)
}

/// Whether [`SIXTEEN_GROUNDS`] is of use to a game on so many maps.
pub(crate) fn any_sixteen(rules: &tot_kit::Rules, maps: usize) -> bool {
    let table = |map: usize| rules.section(&format!("TERRAIN{map}"));
    let more = |map| table(map).is_some_and(|s| rules.grounds_in(s.rows.len(), map) > 11);
    grounds_of(rules, 0) > 11 || (1..maps).any(more)
}

impl WorldState {
    /// The row of a resource in `@TERRAIN`: after the grounds of a map stand their first resources, then their second ones.
    /// `ground` is the row of the ground itself. The original's grounds are eleven (`0x4c22a7`), ToTPP's can be up to sixteen; the
    /// yields that are stored in the files say so: all 102 cities of Hannibal agree with them this way, 52 by elevens.
    pub fn resource_row(&self, rules: &tot_kit::Rules, resource: usize, ground: usize) -> usize {
        let grounds = match self.corrections & SIXTEEN_GROUNDS {
            0 => 11,
            _ => grounds_of(rules, ground / GROUND_APART),
        };
        // Games that began when twelve to fifteen were not known: those of Vietnam on all its maps.
        let known = matches!(grounds, 11 | 16) || self.mood_as_original();
        ground + resource * if known { grounds } else { 11 }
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
        let count = self.terrain.len().checked_div(self.surface());
        count.unwrap_or(0).max(1)
    }

    /// Of a place that is not on the first map: its index.
    pub(crate) fn index_beyond(&self, x: usize, y: usize) -> Option<usize> {
        let apart = usize::from(ROWS_APART);
        let (map, row) = (y / apart, y % apart);
        let there = map * self.surface() + row * self.stored_w + x / 2;
        // Every map is whole, so that what lies within the list lies on one.
        (self.stored_h <= apart && row < self.stored_h && there < self.terrain.len())
            .then_some(there)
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
    warming: Vec<crate::pollution::Counters>,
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
            warming: crate::pollution::Warming::elsewhere(&sav.warming, sav.maps.len()),
            maps: Vec::new(),
            units: Vec::new(),
            cities: Vec::new(),
        };
        for map in sav.maps.iter().skip(1) {
            let mut tiles = crate::map_from(sav, map);
            tiles.resource_seed = map.seed;
            e.maps.push(tiles);
        }
        let stacks = crate::units_from(sav);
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
        self.warming.join(&e.warming);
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
    pub(crate) fn append(&mut self, mut other: MapState) {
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
mod tests;
