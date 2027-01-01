//! The original's coarse region maps and Go To's coarse-region fallback
//! (#562), from the unpatched `civ2.bak` routines executed headlessly by
//! `tools/region_check.py` (`docs/evidence/region*`, evidence README
//! §Coarse regions and the Go To fallback).
//!
//! Two byte maps cover the world in blocks of 4 x 4 tiles (`ceil(width/4)` by
//! `ceil(height/4)`, [`WorldState::coarse_size`]): `0x5deaf0` for land and
//! `0x5deaf4` for sea. A cell's byte has bit `d` set when the block holds a
//! tile of that kind from which the block next to it in direction `d` (the
//! ordinary eight neighbours, [`COARSE`]) can be reached within four steps.
//! The original keeps them in the saved game (the `2 * w * h` block before the
//! landmass table) and builds them with `0x523e40` at a new game and after a
//! load; [`WorldState::build_region_maps`] is that builder.
//!
//! The fallback `0x48dd22` ([`WorldState::region_fallback`]) is what the Go To
//! step finder `0x48e615` asks when the destination is 23 steps or more away
//! or the route search failed: it picks a waypoint in the next block towards
//! the destination (a breadth-first flood over the coarse cells from the
//! destination's block, then the neighbour of the start's block with the
//! smallest flood number, ties to the nearer one by distance), and the finder
//! searches for that waypoint when it is near.
//!
//! # Quirks kept
//!
//! * The distance routine `0x48dbe4` answers the search's global `0x628be0`
//!   ([`crate::pathfinder::RouteAnswer::cost`]): the start's cost, or **0 when
//!   the cache answered**. It substitutes a unit type (2 for land, `0x21` for
//!   sea) in the global `0x5d5848` and does **not** restore it, so the route
//!   search the finder asks afterwards runs with that type
//!   ([`Fallback::search_type`]).
//! * `0x48e33b` scans the neighbouring blocks with the offsets of the *tile*
//!   steps `0x5d1600`/`0x5d1610` (`(1,-1) (2,0) (1,1) (0,2)` ...) used as block
//!   offsets, where the builder and the flood use the ordinary neighbours
//!   `0x5d1680`/`0x5d1690`.
//! * The flood's queue is a ring of 256 entries (indices masked with `0xff`).
//! * The builder runs its route searches with the counting-steps flag
//!   `0x5d584c` set, and leaves the cost cache as they leave it.
//!
//! Engine policy: the builder builds the one active map (the original loops
//! over every map of the file); the debug word `0x5d585c` is 0.

use crate::pathfinder::{PathCache, Route};
use crate::WorldState;
use tot_kit::Rules;

/// `0x5d1680`/`0x5d1690`: the ordinary eight neighbours of a block.
pub const COARSE: [(i32, i32); 8] = [
    (0, -1),
    (1, -1),
    (1, 0),
    (1, 1),
    (0, 1),
    (-1, 1),
    (-1, 0),
    (-1, -1),
];

/// `0x5d1600`/`0x5d1610`: the tile steps, index 8 being no step at all.
const TILE_STEPS: [(i32, i32); 9] = [
    (1, -1),
    (2, 0),
    (1, 1),
    (0, 2),
    (-1, 1),
    (-2, 0),
    (-1, -1),
    (0, -2),
    (0, 0),
];

/// The unit types `0x48dbe4` puts in `0x5d5848` for a land and a sea search.
const LAND_STAND_IN: u8 = 2;
const SEA_STAND_IN: u8 = 0x21;
/// `0x48e615`'s and `0x48dbe4`'s distance limit.
const FAR: i32 = 0x17;

/// The two region maps of one map.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct RegionMaps {
    pub width: i32,
    pub height: i32,
    /// `0x5deaf0`.
    pub land: Vec<u8>,
    /// `0x5deaf4`.
    pub sea: Vec<u8>,
}

impl RegionMaps {
    /// Maps with no link at all, which is what a world without them looks like
    /// (the fallback then answers 0).
    pub fn empty(width: i32, height: i32) -> Self {
        let n = (width * height).max(0) as usize;
        RegionMaps {
            width,
            height,
            land: vec![0; n],
            sea: vec![0; n],
        }
    }

    /// The block's place in the lists; `None` outside the maps. The blocks of the maps lie one after another as their
    /// tiles do, and a block's y says its map ([`crate::several_maps`]).
    fn cell(&self, x: i32, y: i32) -> Option<usize> {
        crate::several_maps::block_index(self.width, self.height, self.land.len(), x, y)
    }

    fn mask(&self, sea: bool, x: i32, y: i32) -> u8 {
        let map = if sea { &self.sea } else { &self.land };
        self.cell(x, y)
            .and_then(|i| map.get(i).copied())
            .unwrap_or(0)
    }
}

/// The region maps a walk reads, built when first needed.
///
/// The original builds them once, at a new game and after a load, and a search
/// cache that lives for the whole game; the engine builds them from the map
/// the first time a Go To walk needs the fallback, with a search cache of
/// their own so the walk's cost map is untouched (engine policy).
#[derive(Debug, Clone, Default)]
pub struct RegionCache {
    maps: Option<RegionMaps>,
    build: bool,
    /// The worlds of a game on several maps whose part is built, a bit each.
    built: u8,
}

impl RegionCache {
    /// No maps and none to build: the fallback answers 0, as on empty maps.
    pub fn absent() -> Self {
        RegionCache::default()
    }

    /// Maps built from the world on first use.
    pub fn lazy() -> Self {
        RegionCache {
            maps: None,
            build: true,
            built: 0,
        }
    }

    /// Maps given (the saved block, or a replay's).
    pub fn given(maps: RegionMaps) -> Self {
        RegionCache {
            maps: Some(maps),
            build: false,
            built: 0,
        }
    }

    /// The maps, built now if they are lazy and not yet there; in a game on several maps the part of `map` alone, the one
    /// a walk is on.
    pub fn get(&mut self, world: &WorldState, rules: &Rules, map: usize) -> Option<&RegionMaps> {
        if self.build && self.built >> map & 1 == 0 {
            self.built |= 1 << map;
            let maps = self.maps.get_or_insert_with(|| world.no_region_maps());
            world.build_region_map(rules, &mut PathCache::default(), map, maps);
        }
        self.maps.as_ref()
    }

    /// Whether the maps are there (a test's view of the aircraft Go To fix
    /// #727: its call leaves a lazy cache unbuilt).
    #[cfg(test)]
    pub(crate) fn maps_built(&self) -> bool {
        self.maps.is_some()
    }
}

/// What `0x48dd22` answers.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Fallback {
    /// The return value: a block path from the start to the destination exists.
    pub found: bool,
    /// The globals `0x628bc0`/`0x628bc4` the finder reads after it: the
    /// waypoint, or the destination itself.
    pub target: (i32, i32),
    /// The unit type the distance routine left in `0x5d5848`, when it ran a
    /// search: the finder's next route search uses it.
    pub search_type: Option<u8>,
    /// The flood's numbers by block (`0x5deaf8`), all 0 when no flood ran.
    pub flood: Vec<u8>,
}

impl WorldState {
    /// `0x6705aa`/`0x6705ac`: the size of a region map.
    pub fn coarse_size(&self) -> (i32, i32) {
        (
            (self.logical_width() + 3) >> 2,
            (self.map.stored_h as i32 + 3) >> 2,
        )
    }

    /// `0x566b40`: a block's x brought back into the map on a wrapping world.
    fn wrap_coarse(&self, x: i32) -> i32 {
        let (cw, _) = self.coarse_size();
        if !self.wraps() {
            x
        } else if x < 0 {
            cw + x
        } else if cw > x {
            x
        } else {
            x - cw
        }
    }

    /// `0x4030f0`: the tile is inside the map.
    pub(crate) fn on_map(&self, x: i32, y: i32) -> bool {
        self.index(x, y).is_some()
    }

    /// `0x57012c`: whether the tile is ocean.
    pub(crate) fn is_ocean_tile(&self, x: i32, y: i32) -> bool {
        self.index(x, y)
            .is_some_and(|i| self.map.terrain[i] == crate::pathfinder::OCEAN)
    }

    /// `0x48e297`: of the tile and the one below-right of it (x wrapped), the
    /// first on the map that is of the kind (`sea`: ocean).
    fn first_of_kind(&self, x: i32, y: i32, sea: bool) -> Option<(i32, i32)> {
        (0..=1).find_map(|i| {
            let (tx, ty) = (self.wrap_x(x + i), y + i);
            (self.on_map(tx, ty) && self.is_ocean_tile(tx, ty) == sea).then_some((tx, ty))
        })
    }

    /// `0x524143`: the landmass of [`Self::first_of_kind`] and its tile.
    fn anchor(&self, x: i32, y: i32, sea: bool) -> Option<(u8, (i32, i32))> {
        let at = self.first_of_kind(x, y, sea)?;
        let i = self.index(at.0, at.1)?;
        Some((self.map.landmass[i], at))
    }

    /// `0x48dbe4(from, to, kind, budget)`: the cost of the way between two
    /// tiles, from a route search with the stand-in type; 0 for the same tile,
    /// -1 from 23 steps away. See the module documentation for what it leaves
    /// behind.
    #[allow(clippy::too_many_arguments)]
    fn region_distance(
        &self,
        rules: &Rules,
        cache: &mut PathCache,
        from: (i32, i32),
        to: (i32, i32),
        sea: bool,
        budget: i32,
        by_steps: bool,
        left: &mut Option<u8>,
    ) -> i32 {
        let half = self.half_distance(from, to);
        if half == 0 {
            return 0;
        }
        if half >= FAR {
            return -1;
        }
        let type_id = if sea { SEA_STAND_IN } else { LAND_STAND_IN };
        *left = Some(type_id);
        let (Ok(fx), Ok(fy), Ok(tx), Ok(ty)) = (
            u16::try_from(from.0),
            u16::try_from(from.1),
            u16::try_from(to.0),
            u16::try_from(to.1),
        ) else {
            return -1;
        };
        let answer = self.route_search(
            rules,
            cache,
            &Route {
                type_id,
                civ: None,
                from: (fx, fy),
                to: (tx, ty),
                budget,
                by_steps,
                roads_only: false,
            },
        );
        if answer.direction < 0 {
            answer.direction
        } else {
            answer.cost
        }
    }

    /// The builder `0x523e40` for the active map: both region maps, with the
    /// route searches' cost cache left as they leave it.
    pub fn build_region_maps(&self, rules: &Rules, cache: &mut PathCache) -> RegionMaps {
        let mut maps = self.no_region_maps();
        for map in 0..self.map.maps() {
            self.build_region_map(rules, cache, map, &mut maps);
        }
        maps
    }

    fn no_region_maps(&self) -> RegionMaps {
        let (cw, ch) = self.coarse_size();
        let mut maps = RegionMaps::empty(cw, ch * self.map.maps() as i32);
        maps.height = ch;
        maps
    }

    /// The part of one map of a game on several.
    fn build_region_map(
        &self,
        rules: &Rules,
        cache: &mut PathCache,
        world: usize,
        maps: &mut RegionMaps,
    ) {
        let (cw, ch) = self.coarse_size();
        let mut left = None;
        for sea in [false, true] {
            let mut map = std::mem::take(if sea { &mut maps.sea } else { &mut maps.land });
            let blocks = (maps.width, maps.height, map.len());
            let cell = |x: i32, y: i32| {
                crate::several_maps::block_index(blocks.0, blocks.1, blocks.2, x, y)
            };
            for cx in 0..cw {
                for cy in crate::several_maps::block_rows(world, ch) {
                    let (x4, y4) = ((cx << 2) + 1, (cy << 2) + 1);
                    let Some((id, a)) = self.anchor(x4, y4, sea) else {
                        continue;
                    };
                    for (d, &(dx, dy)) in COARSE.iter().enumerate().take(4) {
                        let (nx, ny) = (self.wrap_x((dx << 2) + x4), (dy << 2) + y4);
                        if !self.on_map(nx, ny) {
                            continue;
                        }
                        let Some((id2, b)) = self.anchor(nx, ny, sea) else {
                            continue;
                        };
                        if id2 != id {
                            continue;
                        }
                        let way = self.region_distance(rules, cache, a, b, sea, 5, true, &mut left);
                        if way <= 0 || way > 4 {
                            continue;
                        }
                        if let Some(i) = cell(cx, cy) {
                            map[i] |= 1 << d;
                        }
                        if let Some(i) = cell(self.wrap_coarse(dx + cx), dy + cy) {
                            map[i] |= 1 << ((d + 4) & 7);
                        }
                    }
                }
            }
            *(if sea { &mut maps.sea } else { &mut maps.land }) = map;
        }
    }

    /// `0x48e33b(x, y, kind)`: the block to use for a tile, as its coordinates
    /// (the answer is whether the tile's own block or a neighbour was good).
    #[allow(clippy::too_many_arguments)]
    fn region_block(
        &self,
        rules: &Rules,
        cache: &mut PathCache,
        regions: &RegionMaps,
        at: (i32, i32),
        sea: bool,
        left: &mut Option<u8>,
    ) -> (bool, (i32, i32)) {
        let (cx, cy) = (at.0 >> 2, at.1 >> 2);
        let mut pick: i32 = -1;
        if regions.mask(sea, cx, cy) != 0 {
            pick = 8;
        }
        if pick == 8 {
            match self.first_of_kind((cx << 2) + 1, (cy << 2) + 1, sea) {
                None => pick = -1,
                Some(o) => {
                    if self.region_distance(rules, cache, o, at, sea, 0x12, false, left) < 0 {
                        pick = -1;
                    }
                }
            }
        }
        if pick < 0 {
            let mut best = 99;
            for (i, &(dx, dy)) in TILE_STEPS.iter().enumerate().take(8) {
                let (nx, ny) = (self.wrap_coarse(dx + cx), dy + cy);
                if regions.mask(sea, nx, ny) == 0 {
                    continue;
                }
                let tile = ((nx << 2) + 1, (ny << 2) + 1);
                if !self.on_map(tile.0, tile.1) {
                    continue;
                }
                let way = self.step_distance(at, tile);
                if way >= best {
                    continue;
                }
                let Some(o) = self.first_of_kind(tile.0, tile.1, sea) else {
                    continue;
                };
                if self.region_distance(rules, cache, o, at, sea, 0x12, false, left) >= 0 {
                    best = way;
                    pick = i as i32;
                }
            }
        }
        let i = if pick < 0 { 8 } else { pick as usize };
        let (dx, dy) = TILE_STEPS[i];
        ((pick >= 0), (self.wrap_coarse(dx + cx), dy + cy))
    }

    /// The fallback `0x48dd22(from, goal)` for a unit of the type (the kind of
    /// regions follows its domain), with the region maps.
    pub fn region_fallback(
        &self,
        rules: &Rules,
        cache: &mut PathCache,
        regions: &RegionMaps,
        from: (i32, i32),
        goal: (i32, i32),
        type_id: u8,
    ) -> Fallback {
        let sea = rules.unit_domain(usize::from(type_id)) == Some(2);
        let mut left = None;
        let (good, start) = self.region_block(rules, cache, regions, from, sea, &mut left);
        let nothing = |left| Fallback {
            found: false,
            target: goal,
            search_type: left,
            flood: vec![0; regions.land.len()],
        };
        if !good {
            return nothing(left);
        }
        // The destination's block, whether or not it was a good one.
        let (_, end) = self.region_block(rules, cache, regions, goal, sea, &mut left);
        let mut flood = vec![0u8; regions.land.len()];
        let mut ring = [(0i32, 0i32); 256];
        let (mut head, mut tail) = (0usize, 0usize);
        ring[tail] = end;
        tail += 1;
        if let Some(i) = regions.cell(end.0, end.1) {
            flood[i] = 1;
        }
        let mut found = false;
        loop {
            let (px, py) = ring[head];
            head = (head + 1) & 0xFF;
            if px == start.0 && py == start.1 {
                found = true;
                break;
            }
            let number = regions.cell(px, py).map_or(0, |i| flood[i]);
            let mask = regions.mask(sea, px, py);
            for (i, &(dx, dy)) in COARSE.iter().enumerate() {
                if mask & (1 << i) == 0 {
                    continue;
                }
                let (nx, ny) = (self.wrap_coarse(dx + px), dy + py);
                let Some(i) = regions.cell(nx, ny) else {
                    continue;
                };
                let v = &mut flood[i];
                if *v != 0 {
                    continue;
                }
                *v = number.wrapping_add(1);
                ring[tail] = (nx, ny);
                tail = (tail + 1) & 0xFF;
            }
            if head == tail {
                break;
            }
        }
        let mut target = goal;
        if found {
            let mask = regions.mask(sea, start.0, start.1);
            let mut best = 0x63;
            let mut pick: i32 = -1;
            let mut near = 0;
            for (i, &(dx, dy)) in COARSE.iter().enumerate() {
                if mask & (1 << i) == 0 {
                    continue;
                }
                let (nx, ny) = (self.wrap_coarse(dx + start.0), dy + start.1);
                let v = regions.cell(nx, ny).map_or(0, |i| i32::from(flood[i]));
                if v == 0 {
                    continue;
                }
                let way = self.step_distance(goal, ((nx << 2) + 1, (ny << 2) + 1));
                if v < best {
                    best = v;
                    pick = i as i32;
                    near = way;
                } else if v == best && way < near {
                    pick = i as i32;
                    near = way;
                }
            }
            if pick >= 0 {
                let (dx, dy) = COARSE[pick as usize];
                let (wx, wy) = (
                    (self.wrap_coarse(dx + start.0) << 2) + 1,
                    ((dy + start.1) << 2) + 1,
                );
                target = self.first_of_kind(wx, wy, sea).unwrap_or((wx, wy));
            }
        }
        Fallback {
            found,
            target,
            search_type: left,
            flood,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pathfinder::tests::{crc32, list, numbers, rules as probe_rules, type_field};
    use crate::step_finder::StepRequest;

    /// The probe's types in the order of its zone-of-control column.
    const ZOC_TYPES: [i64; 8] = [20, 21, 22, 23, 30, 31, 32, 40];
    const STORED_W: usize = 25;
    const STORED_H: usize = 34;

    fn bytes_crc(bytes: &[u8]) -> u32 {
        let mut crc = !0u32;
        for &byte in bytes {
            crc ^= u32::from(byte);
            for _ in 0..8 {
                crc = if crc & 1 != 0 {
                    (crc >> 1) ^ 0xEDB8_8320
                } else {
                    crc >> 1
                };
            }
        }
        !crc
    }

    fn hex_bytes(s: &str) -> Vec<u8> {
        (0..s.len())
            .step_by(2)
            .map(|i| u8::from_str_radix(&s[i..i + 2], 16).unwrap())
            .collect()
    }

    /// The probe's 50 x 34 world.
    fn world(base: &WorldState, f: &[&str]) -> WorldState {
        let n = STORED_W * STORED_H;
        let tiles = f[4].as_bytes();
        assert_eq!(tiles.len(), 8 * n);
        let mut w = base.clone();
        let (mut terrain, mut river, mut special) = (vec![0u8; n], vec![false; n], vec![false; n]);
        let (mut improvements, mut site, mut landmass) = (vec![0u8; n], vec![0u8; n], vec![0u8; n]);
        let mut owner = vec![0xFFu8; n];
        for (i, t) in tiles.chunks(8).enumerate() {
            let t = std::str::from_utf8(t).unwrap();
            let b0 = u8::from_str_radix(&t[0..2], 16).unwrap();
            terrain[i] = b0 & 0x0F;
            river[i] = b0 & 0x80 != 0;
            special[i] = b0 & 0x40 != 0;
            improvements[i] = u8::from_str_radix(&t[2..4], 16).unwrap();
            site[i] = t[4..5].parse().unwrap();
            landmass[i] = u8::from_str_radix(&t[5..7], 16).unwrap();
            owner[i] = u8::from_str_radix(&t[7..8], 16).unwrap();
        }
        w.map = crate::MapState {
            stored_w: STORED_W,
            stored_h: STORED_H,
            terrain,
            landmass,
            landmass_values: vec![0i16; 256],
            landmass_sizes: Vec::new(),
            fertile_land: Vec::new(),
            site_bits: site,
            fertility: vec![0; n],
            special,
            river,
            road: vec![false; n],
            rail: vec![false; n],
            improvements,
            visible: vec![0; n],
            known_improvements: std::array::from_fn(|_| vec![0; n]),
            owner,
            resource_seed: 0,
            huts_enabled: false,
            other_seeds: Vec::new(),
        };
        (w.human_mask, w.game_flags) = (f[0].parse::<u8>().unwrap(), 0x10);
        w.diplomacy = [[0; 8]; 8];
        for t in list(f[2]) {
            if t == "-" {
                continue;
            }
            let (pair, word) = t.split_once(':').unwrap();
            let (a, b) = pair.split_once('>').unwrap();
            w.diplomacy[a.parse::<usize>().unwrap()][b.parse::<usize>().unwrap()] =
                u32::from_str_radix(word.trim_start_matches("0x"), 16).unwrap();
        }
        w.cities.clear();
        let mut unit = w.units[0].clone();
        unit.id = 0;
        w.units = vec![unit; 16].into();
        for s in list(f[3]) {
            let r = numbers(s);
            let slot = r[0] as usize;
            let u = &mut w.units[slot];
            (u.type_id, u.owner, u.id) = (r[1] as u8, r[2] as u8, 100 + slot as u32);
            (u.x, u.y) = (r[3] as u16, r[4] as u16);
            let i = w.map.stored_index(r[3] as u16, r[4] as u16).unwrap();
            w.map.improvements[i] |= 1;
        }
        w
    }

    fn cache_state(cache: &PathCache) -> String {
        let (x, y) = cache.target().unwrap_or((-1, -1));
        let count = cache.costs().iter().filter(|&&c| c != 0).count();
        format!("{x},{y},{count},{:08x}", crc32(cache.costs()))
    }

    #[test]
    fn native_region_vectors() {
        let base = crate::boot(&crate::tests_support::synthetic_save(), 1);
        let mut seen = std::collections::BTreeMap::<String, usize>::new();
        let text = include_str!("../../../docs/evidence/region-vectors.txt");
        for line in text
            .lines()
            .filter(|l| !l.starts_with('#') && !l.is_empty())
        {
            let f: Vec<&str> = line.split_whitespace().collect();
            assert_eq!(f.len(), 12, "{}", &line[..60]);
            let zoc: Vec<i64> = numbers(f[5]);
            let types: Vec<String> = list(f[1])
                .iter()
                .map(|t| {
                    let v = numbers(&type_field(t));
                    let bit = ZOC_TYPES
                        .iter()
                        .position(|&z| z == v[0])
                        .map_or(0, |i| zoc[i] << 1);
                    format!("{},{},{},{},{}", v[0], v[1] | bit, v[2], v[3], v[4])
                })
                .collect();
            let rules = probe_rules(&types.iter().map(String::as_str).collect::<Vec<_>>());
            let mut w = world(&base, &f);
            w.map.visible.fill(0);
            let (cw, ch) = w.coarse_size();
            assert_eq!((cw, ch), (13, 9));
            let mut cache = PathCache::default();

            // The builder.
            let maps = w.build_region_maps(&rules, &mut cache);
            let (land, sea) = f[6].split_once('/').unwrap();
            assert_eq!(hex_bytes(land), maps.land, "land map\n{}", &line[..80]);
            assert_eq!(hex_bytes(sea), maps.sea, "sea map\n{}", &line[..80]);
            assert_eq!(cache_state(&cache), f[7], "cache after the build");
            *seen.entry("links".into()).or_default() += maps
                .land
                .iter()
                .chain(&maps.sea)
                .map(|b| b.count_ones() as usize)
                .sum::<usize>();

            // The fallback, on the native maps.
            let native = RegionMaps {
                width: cw,
                height: ch,
                land: hex_bytes(land),
                sea: hex_bytes(sea),
            };
            let mut given = RegionCache::given(native.clone());
            let queries = list(f[8]);
            let answers = list(f[9]);
            assert_eq!(queries.len(), answers.len());
            for (q, want) in queries.iter().zip(&answers) {
                let v = numbers(q);
                let type_id = v[4] as u8;
                let fb = w.region_fallback(
                    &rules,
                    &mut cache,
                    &native,
                    (v[0] as i32, v[1] as i32),
                    (v[2] as i32, v[3] as i32),
                    type_id,
                );
                let got = format!(
                    "{},{},{},{},{},{:x},{}",
                    u8::from(fb.found),
                    fb.target.0,
                    fb.target.1,
                    fb.search_type.unwrap_or(type_id),
                    v[5],
                    bytes_crc(&fb.flood),
                    cache_state(&cache),
                );
                assert_eq!(&got, want, "fallback {q}\n{}", &line[..80]);
                *seen.entry("fallback".into()).or_default() += 1;
                *seen.entry("found".into()).or_default() += usize::from(fb.found);
                *seen.entry("waypoint".into()).or_default() +=
                    usize::from(fb.target != (v[2] as i32, v[3] as i32));
                *seen.entry("clobbered".into()).or_default() +=
                    usize::from(fb.search_type.is_some());
            }

            // The step finder with those maps.
            let queries = list(f[10]);
            let answers = list(f[11]);
            assert_eq!(queries.len(), answers.len());
            for (q, want) in queries.iter().zip(&answers) {
                let v = numbers(q);
                let slot = v[0] as usize;
                w.units[slot].goto = (v[1] >= 0).then_some((v[1] as u16, v[2] as u16));
                let req = StepRequest {
                    civ: u8::try_from(v[3]).ok(),
                    last_direction: u8::try_from(v[4]).ok(),
                    spent: v[5] != 0,
                    flag_8000: v[6] != 0,
                };
                let a = w.step_finder_regions(&rules, &mut cache, &mut given, slot, &req);
                let got = format!(
                    "{},{},{},{}",
                    a.direction,
                    if a.clear_orders { "ff" } else { "c" },
                    u8::from(a.spend_movement),
                    u8::from(req.flag_8000 && !a.clear_flag),
                );
                assert_eq!(&got, want, "step {q}\n{}", &line[..80]);
                *seen.entry("steps".into()).or_default() += 1;
                *seen.entry(format!("dir{}", a.direction)).or_default() += 1;
            }
            *seen.entry("cases".into()).or_default() += 1;
        }
        eprintln!("{seen:?}");
        assert_eq!(seen.get("cases").copied().unwrap_or(0), 300, "{seen:?}");
    }

    /// A 50 x 34 world of grassland (landmass 1) with an ocean wall (landmass 2)
    /// where `wall` says, explored by civ 1, with a Warriors as unit 0 at `at`.
    fn walled(at: (u16, u16), wall: impl Fn(usize, usize) -> bool) -> WorldState {
        let mut w = crate::boot(&crate::tests_support::synthetic_save(), 1);
        let (sw, sh) = (STORED_W, STORED_H);
        let n = sw * sh;
        w.map.stored_w = sw;
        w.map.stored_h = sh;
        w.map.terrain = vec![2; n];
        w.map.landmass = vec![1; n];
        for y in 0..sh {
            for x in 0..sw {
                let (tx, ty) = (2 * x + (y & 1), y);
                if wall(tx, ty) {
                    w.map.terrain[y * sw + x] = 10;
                    w.map.landmass[y * sw + x] = 2;
                }
            }
        }
        for v in [
            &mut w.map.improvements,
            &mut w.map.site_bits,
            &mut w.map.fertility,
        ] {
            *v = vec![0; n];
        }
        w.map.visible = vec![0xff; n];
        w.map.owner = vec![0x0f; n];
        w.map.road = vec![false; n];
        w.map.rail = vec![false; n];
        w.map.river = vec![false; n];
        w.map.special = vec![false; n];
        w.map.landmass_values = vec![0; 256];
        for k in &mut w.map.known_improvements {
            *k = vec![0; n];
        }
        for u in &mut w.units {
            u.id = 0;
        }
        let u = &mut w.units[0];
        (u.id, u.owner, u.type_id, u.x, u.y, u.orders) = (9, 1, 1, at.0, at.1, 0xff);
        w.human_mask = 1 << 1;
        w.game_flags |= crate::movement::GAME_FLAG_FLAT;
        w.start_turn(&probe_rules(&[]));
        w
    }

    /// Walk the Go To one turn at a time until the unit stops moving.
    fn walk(w: &mut WorldState, to: (u16, u16)) -> ((u16, u16), usize) {
        let rules = probe_rules(&[]);
        let mut turns = 0;
        while turns < 120 {
            turns += 1;
            w.start_turn(&rules);
            w.turn_begun = 0;
            w.begin_civ_turn(&rules, 1);
            let u = &w.units[0];
            if (u.x, u.y) == to || u.goto.is_none() {
                break;
            }
        }
        let u = &w.units[0];
        ((u.x, u.y), turns)
    }

    /// The fallback makes a Go To through a gap in a wall of ocean work: with
    /// the destination 23 steps away the finder's greedy choice alone runs
    /// into the wall and gives up, and the waypoints lead through the gap.
    #[test]
    fn far_go_to_finds_the_gap_in_a_wall() {
        let rules = probe_rules(&[]);
        // A wall across the middle, a gap in rows 26..=30.
        let wall = |x: usize, y: usize| (24..=29).contains(&x) && !(26..=30).contains(&y);
        let to = (48, 14);
        let mut w = walled((2, 14), wall);
        w.start_goto(&rules, 1, 0, to).unwrap();
        let (at, turns) = walk(&mut w, to);
        assert_eq!(at, to, "after {turns} turns");

        // Closed, there is no way: the unit gives up beside the wall.
        let mut w = walled((2, 14), |x, _| (24..=29).contains(&x));
        let started = w.start_goto(&rules, 1, 0, to);
        let (at, _) = walk(&mut w, to);
        assert_ne!(at, to, "{started:?}");
    }
}
