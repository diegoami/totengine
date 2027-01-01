//! The original's site values: what its Settlers, its start positions and its huts read of a tile
//! (`0x5703be`: the site bits, else the fertility), and everything that writes them.
//!
//! * [`map_fertility`] is the pass `0x40328f` that ends a map's making: 8..15 on plains and grassland, from
//!   the 21 tiles of a city radius, 0 on every other terrain, and the plains and grassland of
//!   each landmass (the word `0x61bcaa`), which nothing counts again.
//! * [`WorldState::claim_founded_tiles`] is `0x4326d7`, called by the city creation `0x432810`: bit 8 of the
//!   fertility goes on the 45 tiles around the city, the site bits of the first 21 become its owner. A
//!   CHANGETERRAIN event clears the site bits of its tiles and then runs it for every city of the map (`0x4d2d75`).
//! * [`WorldState::claim_worked_tiles`] is what the worker assignment `0x4c2c14` leaves through
//!   `0x4c2b1f(city, tile, 1)`: the site bits of every tile it gives a citizen, and the owner of those where no
//!   city and no unit stands.
//! * [`WorldState::claim_captured_tiles`] is `0x53dc97..0x53dd54` of the capture routine.
//!
//! A city's removal (`0x434a0b`, [`crate::removal`]) sets bit 8 on the 45 land tiles and clears the
//! owner's site bits. The other callers of the setters `0x57131f` and `0x5716d5` are the removal of
//! a whole civ (`0x4bc2d3`, [`WorldState::wipe_out`]), a treaty's city transfer (`0x4b98db`) and the network's receivers.
//! No terrain job, pollution or civil war writes either value (static).
//!
//! Evidence: `tools/site_fertility_check.py`, `docs/evidence/site-fertility.json`.

use crate::terrain_work::terrain_rows_from;
use crate::yields::{grassland_shield, special, CENTRE, RADIUS_DX, RADIUS_DY};
use crate::{MapState, WorldState};
use tot_kit::Rules;

/// The tiles 21..44 of the offset tables `0x5d1620`/`0x5d1650`, after the 21 of a city radius.
pub(crate) const OUTER: [(i32, i32); 24] = [
    (4, 0),
    (-4, 0),
    (0, 4),
    (0, -4),
    (1, -5),
    (2, -4),
    (3, -3),
    (4, -2),
    (5, -1),
    (5, 1),
    (4, 2),
    (3, 3),
    (2, 4),
    (1, 5),
    (-1, 5),
    (-2, 4),
    (-3, 3),
    (-4, 2),
    (-5, 1),
    (-5, -1),
    (-4, -2),
    (-3, -3),
    (-2, -4),
    (-1, -5),
];

const PLAINS: u8 = 1;
const GRASSLAND: u8 = 2;
const HILLS: usize = 4;
/// A terrain result "yes": the job improves the tile and keeps its terrain.
const IN_PLACE: i8 = -2;
const RIVER: u8 = 0x80;

/// The map as the pass reads it: its size, whether it is flat, the resource seed, and per tile the
/// terrain byte `+0` and the landmass.
#[derive(Debug, Clone, Copy)]
pub struct Terrain<'a> {
    pub width: i32,
    pub height: i32,
    pub flat: bool,
    pub resource_seed: u16,
    pub tiles: &'a [u8],
    pub landmass: &'a [u8],
}

/// The worth of the 11 terrains and of their first specials (`0x40331f..0x4033ed`).
pub fn terrain_worth(rules: &Rules) -> [i32; 22] {
    terrain_worth_from(rules, 0)
}

/// The same for the map whose terrains begin at row `first` of `@TERRAIN` ([`crate::several_maps::ground_row`]).
pub(crate) fn terrain_worth_from(rules: &Rules, first: usize) -> [i32; 22] {
    let jobs = terrain_rows_from(rules, first);
    std::array::from_fn(|row| {
        let terrain = row % 11;
        let yields = |kind| i32::from(rules.terrain_yield(first + row, kind).unwrap_or(0) as i8);
        let results = jobs.get(terrain).map_or([-1; 2], |job| job.results);
        worth(terrain, std::array::from_fn(yields), results)
    })
}

pub(crate) fn worth(
    terrain: usize,
    [food, shields, trade]: [i32; 3],
    [water, mine]: [i8; 2],
) -> i32 {
    let shields = if terrain == usize::from(GRASSLAND) {
        0
    } else {
        2 * shields
    };
    let job = match (mine, water) {
        (IN_PLACE, _) if terrain == HILLS => 3,
        (IN_PLACE, _) => 1,
        (_, IN_PLACE) => 2,
        _ => 0,
    };
    3 * food + trade + shields + job
}

/// The grounds that have a fertility on a map (`0x4033f2..0x40348a`): plains and grassland, but in a fantasy game other
/// ones under the ground and in the sky.
pub(crate) fn fertile_grounds(family: u8, map: usize) -> &'static [u8] {
    match (family, map) {
        (2, 2) => &[5, 3],
        (2, 3) => &[5, 4, 3],
        _ => &[PLAINS, GRASSLAND],
    }
}

/// The fertility of every tile and the plains and grassland of every landmass (`0x40328f`).
pub fn map_fertility(map: &Terrain, worth: &[i32; 22]) -> (Vec<u8>, Vec<i16>) {
    fertility_of(map, worth, fertile_grounds(0, 0))
}

/// The same for a map with these fertile grounds.
pub(crate) fn fertility_of(
    map: &Terrain,
    worth: &[i32; 22],
    grounds: &[u8],
) -> (Vec<u8>, Vec<i16>) {
    let mut fertility = vec![0; map.tiles.len()];
    let mut fertile_land = vec![0i16; 256];
    for (i, value) in fertility.iter_mut().enumerate() {
        if !grounds.contains(&(map.tiles[i] & 0xf)) {
            continue;
        }
        *value = tile_fertility(map, worth, i);
        let count = &mut fertile_land[usize::from(map.landmass[i])];
        *count = count.wrapping_add(1);
    }
    (fertility, fertile_land)
}

fn tile_fertility(map: &Terrain, worth: &[i32; 22], tile: usize) -> u8 {
    let row = map.width / 2;
    let y = tile as i32 / row;
    let x = 2 * (tile as i32 % row) + (y & 1);
    let mut sum = 0;
    for k in 0..=CENTRE {
        let ty = y + RADIUS_DY[k];
        let mut tx = x + RADIUS_DX[k];
        if !map.flat {
            tx = tx.rem_euclid(map.width);
        }
        if !(0..map.width).contains(&tx) || !(0..map.height).contains(&ty) {
            continue;
        }
        let byte = map.tiles[(ty * row + tx / 2) as usize];
        let terrain = usize::from(byte & 0xf);
        let first_special = k != CENTRE && special(map.resource_seed, byte, tx, ty) != 0;
        let mut value = worth[terrain + if first_special { 11 } else { 0 }];
        if terrain == usize::from(GRASSLAND) && grassland_shield(tx, ty) {
            value += 2;
        }
        let river = byte & RIVER != 0;
        value += i32::from(river);
        if k < 8 || k == CENTRE {
            value *= 2;
        }
        if k == CENTRE {
            value *= 2;
            if river {
                value += value / 2;
            }
        }
        sum += value;
    }
    if map.tiles[tile] & 0xf != PLAINS && !grassland_shield(x, y) {
        sum -= 16;
    }
    let step = ((sum - 120) >> 3).clamp(1, 15);
    8 + (step >> 1) as u8
}

impl MapState {
    /// The tiles of `offsets` around (x, y) that are on the map.
    fn around(
        &self,
        flat: bool,
        (x, y): (u16, u16),
        offsets: impl Iterator<Item = (i32, i32)>,
    ) -> Vec<usize> {
        let width = 2 * self.stored_w as i32;
        offsets
            .filter_map(|(dx, dy)| {
                let mut tx = i32::from(x) + dx;
                if !flat {
                    tx = tx.rem_euclid(width.max(1));
                }
                let ty = i32::from(y) + dy;
                self.stored_index(u16::try_from(tx).ok()?, u16::try_from(ty).ok()?)
            })
            .collect()
    }
}

impl WorldState {
    fn radius(&self, at: (u16, u16)) -> Vec<usize> {
        let radius = RADIUS_DX.into_iter().zip(RADIUS_DY);
        self.map.around(self.flat_map(), at, radius)
    }

    fn flat_map(&self) -> bool {
        self.game_flags & 0x8000 != 0
    }

    /// A founding's writes (`0x4326d7`).
    pub fn claim_founded_tiles(&mut self, at: (u16, u16), owner: u8) {
        let outer = self.map.around(self.flat_map(), at, OUTER.into_iter());
        for i in outer {
            self.map.fertility[i] &= 7;
        }
        for i in self.radius(at) {
            self.map.fertility[i] &= 7;
            self.map.site_bits[i] = owner & 7;
        }
    }

    /// The captor's claim on the radius of a city that survives its capture (`0x53dc97`).
    pub(crate) fn claim_captured_tiles(&mut self, at: (u16, u16), captor: u8) {
        for i in self.radius(at) {
            self.map.site_bits[i] = captor & 7;
        }
    }

    /// The claims of a city on the tiles its citizens have just been given (`0x4c236f`, `0x4c23a5`).
    pub(crate) fn claim_worked_tiles(&mut self, city: usize) {
        let owner = (self.cities[city].owner & 0xf) as u8;
        for i in self.worked_tiles(city) {
            let held = self.tile_is_held(i);
            self.map.claim_worked_tile(i, owner, held);
        }
    }

    fn worked_tiles(&self, city: usize) -> Vec<usize> {
        let c = &self.cities[city];
        let offsets = (0..=CENTRE)
            .filter(|k| c.worked >> k & 1 != 0)
            .map(|k| (RADIUS_DX[k], RADIUS_DY[k]));
        self.map.around(self.flat_map(), (c.x, c.y), offsets)
    }

    /// Whose the tiles are once `civ`'s cities have been worked, as the original does at the start of its turn
    /// (`0x4725c8`, `0x4709d1`). Here the first round of a scenario begins without that.
    pub(crate) fn owners_after_the_pass_of(&self, civ: u8) -> Vec<u8> {
        let mut owners = self.map.owner.clone();
        for (k, city) in self.cities.iter().enumerate() {
            if city.city_id != 0 && city.map_id == 0 && (city.owner & 0xf) as u8 == civ {
                let free = self.worked_tiles(k).into_iter();
                for i in free.filter(|&i| !self.tile_is_held(i)) {
                    owners[i] = civ;
                }
            }
        }
        owners
    }

    /// `0x570599` answers a civ: a city or a unit stands on the tile. The engine asks the live units, for
    /// ordinary moves do not keep the tile's unit bit.
    fn tile_is_held(&self, tile: usize) -> bool {
        self.map.improvements[tile] & 0xc2 == 2
            || self
                .units
                .iter()
                .any(|u| u.id != 0 && self.map.stored_index(u.x, u.y) == Some(tile))
    }
}

impl MapState {
    fn claim_worked_tile(&mut self, tile: usize, owner: u8, held: bool) {
        self.site_bits[tile] = owner & 7;
        if !held {
            self.owner[tile] = owner;
        }
    }
}

#[cfg(test)]
mod tests;
