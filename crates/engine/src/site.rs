//! The map helpers of the new-civ start-position search (`0x488499`, #566), whole.
//!
//! Every routine here reads the original's 6-byte tile record through the accessor `0x56fff0`
//! (which answers the static outside tile `0x672860` when the bounds test `0x4030f0` fails):
//! byte `+0` terrain (low nibble), `+1` the occupancy flags (`0x01` unit, `0x02` city), `+2` the
//! quality bits (`>> 5`), `+3` the landmass, `+5` the fertility (low nibble) and the owner (high
//! nibble, `0xf` none). The routines are:
//!
//! * [`SiteMap::inside`] `0x4030f0`, [`SiteMap::record`] `0x56fff0`, [`SiteMap::terrain`]
//!   `0x5700ff`, [`SiteMap::is_ocean`] `0x57012c` (terrain 10), [`SiteMap::landmass`]
//!   `0x5701d1`, [`SiteMap::quality_bits`] `0x57024c`, [`SiteMap::fertility`] `0x570390`;
//! * [`SiteMap::quality`] `0x5703be`: the quality bits, else the fertility raised to at least 8;
//! * [`SiteMap::owner`] `0x570169`, [`SiteMap::city_owner`] `0x57042e` (a city tile only),
//!   [`SiteMap::unit_owner`] `0x57054f` (a unit tile only), [`SiteMap::site_b`] `0x570599` (the
//!   first that is not negative);
//! * [`SiteMap::site_c`] `0x5706e4` (the per-map, per-terrain table `0x66f8c6` holds -2) and
//!   [`SiteMap::hut`] `0x57093f` (the goody-hut tile test, the seed pattern of
//!   [`crate::placement::hut_hash`] included);
//! * [`SiteMap::nearest_city`] `0x42fffc(x, y, -1, -1, -1)` = `0x435dd0` with every filter off.
//!
//! Evidence: `tools/site_helpers_check.py` (2,000 native contexts, evidence §Map helpers of the
//! start-position search). Engine policy (not the original's): [`SiteMap::from_world`] fills the
//! landing table with "ocean only" (as `engine::airdrop`) and the hut-enable bit with the map's
//! `huts_enabled`; the map selector `0x56e2c3` is not ported (the engine has the surface map
//! only).

use crate::new_civ::StartHelpers;
use crate::placement::{diamond_distance, hut_hash};

/// One tile record, as the original stores it.
pub type Record = [u8; 6];

/// A city as the nearest-city search reads it: its tile, its map and whether the slot is live
/// (the record's dword `+0x56`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SiteCity {
    pub x: i32,
    pub y: i32,
    pub map: usize,
    pub live: bool,
}

/// What the helpers read: the map size words `0x6705a0`/`0x6705a2`, the active map `0x6762f8`
/// with its tile buffer `0x5deaa8`, the other maps' buffers (`0x6762e8`), the outside tile, the
/// landing table, the hut-enable byte `0x5f5ed6`, the seed words and the city table.
#[derive(Debug, Clone)]
pub struct SiteMap<'w> {
    pub width: i32,
    pub height: i32,
    pub active: usize,
    pub outside: Record,
    /// The buffer `0x5deaa8` points at: what a lookup on the active map reads.
    pub active_tiles: Vec<Record>,
    /// A world whose surface is the active map and stands in for `active_tiles` and `maps[0]`: a visit of a
    /// computer unit asks for a [`SiteMap`] many times, mostly for a few tiles.
    pub(crate) live: Option<&'w crate::MapState>,
    /// The four buffers of `0x6762e8`: what a lookup on any other map reads.
    pub maps: [Vec<Record>; 4],
    /// The byte `0x66f8c6 + 792 * map + 24 * terrain`, per map and terrain.
    pub landing: [[i8; 16]; 4],
    /// The byte `0x5f5ed6`: bit `map` allows huts on that map.
    pub map_mask: u8,
    /// The word `0x6705a8` (the active map's seed) and the words `0x670518 + 36 * map`.
    pub active_seed: u16,
    pub seeds: [u16; 4],
    pub cities: Vec<SiteCity>,
    /// The flat-world flag (`[0x607638] & 0x8000`), which the distance reads.
    pub flat: bool,
}

/// The distance `0x435dd0` starts from in `0x5e6f70`: a city further away never counts.
const NEAREST_START: i32 = 0x270f;

impl<'w> SiteMap<'w> {
    fn tiles(&self) -> usize {
        (self.live).map_or(self.active_tiles.len(), |m| m.terrain.len())
    }

    /// `0x4030f0`: the tile is inside the map.
    pub fn inside(&self, x: i32, y: i32) -> bool {
        crate::several_maps::tile_index(self.width, self.height, self.tiles(), x, y).is_some()
    }

    /// `0x56fff0`: the tile's record, the outside tile when not [`inside`](Self::inside). The
    /// active map reads `0x5deaa8`, any other the `0x6762e8` table; a row holds `width / 2`
    /// records and the column is `x >> 1`.
    pub fn record(&self, x: i32, y: i32, map: usize) -> Record {
        let index = crate::several_maps::tile_index(self.width, self.height, self.tiles(), x, y);
        let Some(index) = index else {
            return self.outside;
        };
        if let Some(m) = self.live.filter(|_| map == 0) {
            return if index < m.terrain.len() {
                live_record(m, index)
            } else {
                [0; 6]
            };
        }
        let tiles = if map == self.active {
            Some(&self.active_tiles)
        } else {
            self.maps.get(map)
        };
        tiles.and_then(|t| t.get(index).copied()).unwrap_or([0; 6])
    }

    /// `0x5700ff`: the terrain (low nibble of byte `+0`).
    pub fn terrain(&self, x: i32, y: i32, map: usize) -> u8 {
        self.record(x, y, map)[0] & 0xf
    }

    /// `0x57012c`: the tile is ocean (terrain 10).
    pub fn is_ocean(&self, x: i32, y: i32, map: usize) -> bool {
        self.terrain(x, y, map) == 10
    }

    /// `0x5701d1`: the landmass (byte `+3`).
    pub fn landmass(&self, x: i32, y: i32, map: usize) -> usize {
        self.record(x, y, map)[3] as usize
    }

    /// `0x57024c`: the quality bits (byte `+2 >> 5`).
    pub fn quality_bits(&self, x: i32, y: i32, map: usize) -> i32 {
        i32::from(self.record(x, y, map)[2] >> 5)
    }

    /// `0x570390`: the fertility (byte `+5` low nibble).
    pub fn fertility(&self, x: i32, y: i32, map: usize) -> i32 {
        i32::from(self.record(x, y, map)[5] & 0xf)
    }

    /// `0x5703be(x, y)` on the active map: the quality bits, else the fertility raised to at
    /// least 8 when it is not 0.
    pub fn quality(&self, x: i32, y: i32) -> i32 {
        let bits = self.quality_bits(x, y, self.active);
        if bits != 0 {
            return bits;
        }
        match self.fertility(x, y, self.active) {
            0 => 0,
            f => f.max(8),
        }
    }

    /// `0x570169`: the tile's owner (byte `+5 >> 4`), -1 for none (`0xf`) or an outside tile.
    pub fn owner(&self, x: i32, y: i32, map: usize) -> i32 {
        if !self.inside(x, y) {
            return -1;
        }
        match self.record(x, y, map)[5] >> 4 {
            0xf => -1,
            o => i32::from(o),
        }
    }

    /// `0x57042e`: the owner of a city tile (byte `+1 & 0xc2 == 2`), else -1.
    pub fn city_owner(&self, x: i32, y: i32, map: usize) -> i32 {
        if !self.inside(x, y) || self.record(x, y, map)[1] & 0xc2 != 2 {
            return -1;
        }
        self.owner(x, y, map)
    }

    /// `0x57054f`: the owner of a tile with a unit (byte `+1 & 1`), else -1. No bounds test of
    /// its own: an outside tile reads the outside record's flags.
    pub fn unit_owner(&self, x: i32, y: i32, map: usize) -> i32 {
        if self.record(x, y, map)[1] & 1 == 0 {
            return -1;
        }
        self.owner(x, y, map)
    }

    /// `0x570599`: the city tile's owner, else the unit tile's.
    pub fn site_b(&self, x: i32, y: i32, map: usize) -> i32 {
        match self.city_owner(x, y, map) {
            o if o >= 0 => o,
            _ => self.unit_owner(x, y, map),
        }
    }

    /// `0x5706e4`: the landing table holds -2 for the tile's terrain on `map`.
    pub fn site_c(&self, x: i32, y: i32, map: usize) -> bool {
        let terrain = usize::from(self.terrain(x, y, map));
        // A place of the engine's says its map by itself.
        let map = map + crate::several_maps::map_of(y.max(0) as u16);
        self.landing.get(map).is_some_and(|row| row[terrain] == -2)
    }

    /// `0x57093f`: a goody hut can stand here: inside the map, not ocean, unowned, not -2 in the
    /// landing table, the map's bit set in `0x5f5ed6`, and the seed pattern matches.
    pub fn hut(&self, x: i32, y: i32, map: usize) -> bool {
        if !self.inside(x, y)
            || self.is_ocean(x, y, map)
            || self.owner(x, y, map) >= 0
            || self.site_c(x, y, map)
            || i32::from(self.map_mask as i8) & (1 << (map & 31)) == 0
        {
            return false;
        }
        let far = crate::several_maps::map_of(y as u16);
        let seed = if map == self.active && far == 0 {
            self.active_seed
        } else {
            self.seeds.get(map + far).copied().unwrap_or(0)
        };
        hut_hash(seed, x, crate::several_maps::without_map(y as u16).into())
    }

    /// `0x42fffc(x, y, -1, -1, -1)`: the live city on the active map nearest to (x, y) by the
    /// diamond distance, with that distance; a tie goes to the later slot (`0x435dd0` keeps a
    /// city whose distance is not above the best), and a city further than 9999 never counts.
    pub fn nearest_city(&self, x: i32, y: i32) -> Option<(usize, i32)> {
        nearest_city_in(&self.cities, self.width, self.flat, self.active, x, y)
    }
}

/// `0x42ffcc(x, y, map, -1, -1, -1)` = `0x435dd0` with every filter off: see
/// [`SiteMap::nearest_city`]; `width` is the map width word and `map` the map searched.
pub fn nearest_city_in(
    cities: &[SiteCity],
    width: i32,
    flat: bool,
    map: usize,
    x: i32,
    y: i32,
) -> Option<(usize, i32)> {
    let mut best = NEAREST_START;
    let mut found = None;
    for (slot, c) in cities.iter().enumerate() {
        let here = |y: i32| crate::several_maps::map_of(y.max(0) as u16);
        if !c.live || c.map != map || here(c.y) != here(y) {
            continue;
        }
        let d = diamond_distance(width, flat, x, y, c.x, c.y);
        if best >= d {
            best = d;
            found = Some((slot, d));
        }
    }
    found
}

/// [`live_record`] of every tile; of one length, so that none is looked up by its number.
fn live_records(m: &crate::MapState) -> Vec<Record> {
    let n = m.terrain.len();
    let (terrain, special, river) = (&m.terrain[..n], &m.special[..n], &m.river[..n]);
    let (improvements, site_bits) = (&m.improvements[..n], &m.site_bits[..n]);
    let (landmass, visible) = (&m.landmass[..n], &m.visible[..n]);
    let (owner, fertility) = (&m.owner[..n], &m.fertility[..n]);
    let one = |t: usize| {
        [
            terrain[t] & 0xf | u8::from(special[t]) << 6 | u8::from(river[t]) << 7,
            improvements[t],
            site_bits[t] << 5,
            landmass[t],
            visible[t],
            owner[t] << 4 | fertility[t] & 0xf,
        ]
    };
    (0..n).map(one).collect()
}

/// The record of tile `t` as the original keeps it.
fn live_record(m: &crate::MapState, t: usize) -> Record {
    let mut r = [0u8; 6];
    r[0] = (m.terrain[t] & 0xf)
        | if m.special[t] { 0x40 } else { 0 }
        | if m.river[t] { 0x80 } else { 0 };
    r[1] = m.improvements[t];
    r[2] = m.site_bits[t] << 5;
    r[3] = m.landmass[t];
    r[4] = m.visible[t];
    r[5] = (m.owner[t] << 4) | (m.fertility[t] & 0xf);
    r
}

/// The lines of `tools/barred_ground_check.py` of one kind: the line of the older tool, the rules with the terrains
/// barred, and the seed of the villages.
#[cfg(test)]
pub(crate) fn barred_ground(kind: &'static str) -> impl Iterator<Item = (String, u16, u16)> {
    let lines = include_str!("../../../docs/evidence/barred-ground-vectors.txt").lines();
    lines.filter_map(move |line| {
        let (case, outcome) = (line.strip_prefix(kind)?.strip_prefix(' ')?).split_once(" -> ")?;
        let (case, tail) = case.split_once(" bars:").unwrap();
        let (bars, seed) = tail.split_once(" seed:").unwrap_or((tail, "0"));
        let bars = u16::from_str_radix(bars, 16).unwrap();
        Some((format!("{case} -> {outcome}"), bars, seed.parse().unwrap()))
    })
}

/// `rules` with these terrains barred to units.
#[cfg(test)]
pub(crate) fn barring(mut rules: tot_kit::Rules, bars: u16) -> tot_kit::Rules {
    let closed = crate::nuclear::tests::rules_closing(bars);
    let terrain = closed.section("TERRAIN").unwrap().clone();
    rules.sections.insert("TERRAIN".into(), terrain);
    rules
}

impl<'w> SiteMap<'w> {
    /// The helpers' view of a world: the surface map's tiles as the original's 6-byte records
    /// (the bytes the helpers read are exact; the unread bits of bytes `+0`, `+2` are the
    /// engine's flags), the live cities, and the engine's policies: the landing table holds -2
    /// for ocean only, and the hut-enable bit of the surface map is `huts_enabled`.
    pub fn from_world(world: &'w crate::WorldState) -> SiteMap<'w> {
        SiteMap::of(&world.map, &world.cities, world.game_flags)
    }

    /// [`Self::from_world`] with the ground the rules bar to units: no village stands there (`0x57093f`) and no unit
    /// of the original's AI looks at it (`0x57073a`). A unit lent to a person in a game whose opponents have
    /// another AI goes on without, as it always has.
    pub(crate) fn of_the_ai(world: &'w crate::WorldState, rules: &tot_kit::Rules) -> SiteMap<'w> {
        let mut sites = SiteMap::from_world(world);
        if !world.native_ai.as_ref().is_some_and(|ai| ai.lent) {
            for (map, row) in sites.landing.iter_mut().enumerate() {
                let closed = crate::terrain_work::closed_terrains(rules, map);
                for (t, landing) in row.iter_mut().enumerate() {
                    if closed >> t & 1 != 0 {
                        *landing = -2;
                    }
                }
            }
        }
        sites
    }

    /// [`Self::from_world`] for a caller that changes units meanwhile.
    pub(crate) fn of(
        m: &'w crate::MapState,
        cities: &[crate::City],
        game_flags: u16,
    ) -> SiteMap<'w> {
        let mut landing = [[0i8; 16]; 4];
        for row in &mut landing {
            row[crate::movement::OCEAN_TERRAIN as usize] = -2;
        }
        SiteMap {
            width: 2 * m.stored_w as i32,
            height: m.stored_h as i32,
            active: 0,
            outside: [0; 6],
            active_tiles: Vec::new(),
            live: Some(m),
            maps: Default::default(),
            landing,
            map_mask: u8::from(m.huts_enabled),
            active_seed: m.resource_seed,
            seeds: std::array::from_fn(|map| m.seed(map)),
            cities: cities
                .iter()
                .map(|c| SiteCity {
                    x: i32::from(c.x),
                    y: i32::from(c.y),
                    map: usize::from(c.map_id),
                    live: c.city_id != 0,
                })
                .collect(),
            flat: game_flags & 0x8000 != 0,
        }
    }

    /// One map of a world with several as the active one, in its own rows.
    pub(crate) fn alone(self, map: usize) -> SiteMap<'w> {
        if map == 0 {
            return self;
        }
        let surface = (self.width / 2 * self.height) as usize;
        let of = |y: i32| crate::several_maps::map_of(y.max(0) as u16);
        let tiles = self.live.map_or(Vec::new(), |m| {
            let tiles = map * surface..((map + 1) * surface).min(m.terrain.len());
            tiles.map(|t| live_record(m, t)).collect()
        });
        SiteMap {
            active: map,
            active_tiles: tiles,
            active_seed: self.seeds[map],
            live: None,
            cities: (self.cities.iter())
                .map(|c| SiteCity {
                    y: crate::several_maps::without_map(c.y.max(0) as u16).into(),
                    map: c.map + of(c.y),
                    ..*c
                })
                .collect(),
            ..self
        }
    }

    /// The same with the tiles copied, for a reader that changes them or the world meanwhile.
    pub fn held(self) -> SiteMap<'static> {
        let tiles: Vec<Record> = self.live.map_or(self.active_tiles, |m| live_records(m));
        SiteMap {
            maps: [tiles.clone(), Vec::new(), Vec::new(), Vec::new()],
            active_tiles: tiles,
            live: None,
            width: self.width,
            height: self.height,
            active: self.active,
            outside: self.outside,
            landing: self.landing,
            map_mask: self.map_mask,
            active_seed: self.active_seed,
            seeds: self.seeds,
            cities: self.cities,
            flat: self.flat,
        }
    }
}

impl crate::WorldState {
    /// [`SiteMap::quality_bits`] of one surface tile, without a copy of the map.
    pub(crate) fn tile_claim(&self, x: i32, y: i32) -> i32 {
        self.index(x, y)
            .map_or(0, |tile| i32::from(self.map.site_bits[tile] & 7))
    }
}

impl StartHelpers for SiteMap<'_> {
    /// The map selector `0x56e2c3` is not ported: the surface map is the only one.
    fn select_map(&mut self, _arg: i32) {}

    fn tile_quality(&self, x: i32, y: i32) -> i32 {
        self.quality(x, y)
    }

    fn landmass(&self, x: i32, y: i32) -> usize {
        SiteMap::landmass(self, x, y, self.active)
    }

    fn is_ocean(&self, x: i32, y: i32) -> bool {
        SiteMap::is_ocean(self, x, y, self.active)
    }

    fn site_a(&self, x: i32, y: i32) -> bool {
        self.hut(x, y, self.active)
    }

    fn site_b(&self, x: i32, y: i32) -> i32 {
        SiteMap::site_b(self, x, y, self.active)
    }

    fn site_c(&self, x: i32, y: i32) -> bool {
        SiteMap::site_c(self, x, y, self.active)
    }

    fn nearest_city_distance(&self, x: i32, y: i32) -> Option<i32> {
        self.nearest_city(x, y).map(|(_, d)| d)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The case generator of `tools/site_helpers_check.py` (`Lcg`, `random_case`), draw for draw.
    struct Lcg(u32);

    impl Lcg {
        fn next(&mut self) -> u32 {
            self.0 = self.0.wrapping_mul(1664525).wrapping_add(1013904223);
            self.0 >> 16
        }

        fn below(&mut self, n: u32) -> u32 {
            self.next() % n
        }
    }

    const NAMES: [&str; 14] = [
        "quality",
        "landmass",
        "ocean",
        "hut",
        "siteb",
        "sitec",
        "owner",
        "cityowner",
        "unitowner",
        "fertility",
        "qbits",
        "terrain",
        "bounds",
        "nearest",
    ];
    const PICK: [usize; 24] = [
        0, 1, 2, 3, 3, 3, 3, 3, 3, 4, 4, 4, 5, 6, 7, 7, 8, 8, 9, 10, 11, 12, 13, 13,
    ];
    const FLAGS: [u8; 8] = [0x01, 0x02, 0x02, 0x03, 0x42, 0xC2, 0x82, 0x22];

    fn tile_record(g: &mut Lcg) -> Record {
        let t = if g.below(8) == 0 { 10 } else { g.below(16) };
        let terrain = t | (g.below(4) << 6);
        let flags = if g.below(2) != 0 {
            FLAGS[g.below(8) as usize] as u32
        } else {
            g.below(256)
        };
        let site = if g.below(3) == 0 {
            g.below(32)
        } else {
            g.below(256)
        };
        let landmass = g.below(256);
        let seen = g.below(256);
        let mut last = if g.below(2) == 0 {
            0xf0 | g.below(16)
        } else {
            g.below(256)
        };
        if g.below(4) == 0 {
            last &= 0xf0;
        }
        [
            terrain as u8,
            flags as u8,
            site as u8,
            landmass as u8,
            seen as u8,
            last as u8,
        ]
    }

    fn hut_need(x: i32, y: i32) -> u32 {
        let a = (x + y) >> 1;
        let b = x - a;
        ((a & 3) + 4 * (b & 3) - 13 * (b >> 2) - 11 * (a >> 2) - 8) as u32 & 31
    }

    struct Case {
        kind: usize,
        x: i32,
        y: i32,
        map: usize,
        world: SiteMap<'static>,
    }

    fn case(seed: u32) -> Case {
        let mut g = Lcg(seed);
        let kind = PICK[g.below(PICK.len() as u32) as usize];
        let w = 2 * (2 + g.below(7)) as i32;
        let h = 2 + g.below(7) as i32;
        let edge = g.below(8) == 0;
        let x = if edge {
            g.below(w as u32 + 5) as i32 - 2
        } else {
            g.below(w as u32) as i32
        };
        let y = if edge {
            g.below(h as u32 + 5) as i32 - 2
        } else {
            g.below(h as u32) as i32
        };
        let map = g.below(4) as usize;
        let active = g.below(4) as usize;
        let mut outside = [0u8; 6];
        for b in &mut outside {
            *b = g.below(256) as u8;
        }
        let mut mask = g.below(256);
        if g.below(8) != 0 {
            mask |= 1 << map;
        }
        let fix = g.below(4) != 0;
        let word = |g: &mut Lcg| -> u16 {
            let high = g.below(2048) << 5;
            let low = if fix { hut_need(x, y) } else { g.below(32) };
            (high | low) as u16
        };
        let active_seed = word(&mut g);
        let seeds = [word(&mut g), word(&mut g), word(&mut g), word(&mut g)];
        let mut landing = [[0i8; 16]; 4];
        for row in &mut landing {
            for v in row.iter_mut() {
                *v = if g.below(4) == 0 {
                    0xfe_u8 as i8
                } else {
                    g.below(256) as u8 as i8
                };
            }
        }
        let count = (h * (w / 2) + w / 2 + 2) as usize;
        let mut buffers: Vec<Vec<Record>> = Vec::new();
        for _ in 0..5 {
            buffers.push((0..count).map(|_| tile_record(&mut g)).collect());
        }
        let mut cities = Vec::new();
        let mut flat = false;
        if kind == 13 {
            flat = g.below(3) == 0;
            for _ in 0..g.below(7) {
                let cx = g.below(w as u32) as i32;
                let cy = g.below(h as u32) as i32;
                let cmap = if g.below(3) != 0 { active } else { active ^ 1 };
                let live = g.below(5) != 0;
                cities.push(SiteCity {
                    x: cx,
                    y: cy,
                    map: cmap,
                    live,
                });
            }
        }
        let mut it = buffers.into_iter();
        let active_tiles = it.next().unwrap();
        let maps = [
            it.next().unwrap(),
            it.next().unwrap(),
            it.next().unwrap(),
            it.next().unwrap(),
        ];
        Case {
            kind,
            x,
            y,
            map,
            world: SiteMap {
                live: None,
                width: w,
                height: h,
                active,
                outside,
                active_tiles,
                maps,
                landing,
                map_mask: mask as u8,
                active_seed,
                seeds,
                cities,
                flat,
            },
        }
    }

    /// The answer of one kind, as the probe records it: the low byte for `terrain`/`sitec`.
    fn answer(c: &Case) -> (i64, Option<i64>) {
        let (w, x, y, m) = (&c.world, c.x, c.y, c.map);
        let v = match NAMES[c.kind] {
            "quality" => i64::from(w.quality(x, y)),
            "landmass" => w.landmass(x, y, m) as i64,
            "ocean" => i64::from(w.is_ocean(x, y, m)),
            "hut" => i64::from(w.hut(x, y, m)),
            "siteb" => i64::from(w.site_b(x, y, m)),
            "sitec" => i64::from(w.site_c(x, y, m)),
            "owner" => i64::from(w.owner(x, y, m)),
            "cityowner" => i64::from(w.city_owner(x, y, m)),
            "unitowner" => i64::from(w.unit_owner(x, y, m)),
            "fertility" => i64::from(w.fertility(x, y, m)),
            "qbits" => i64::from(w.quality_bits(x, y, m)),
            "terrain" => i64::from(w.terrain(x, y, m)),
            "bounds" => i64::from(w.inside(x, y)),
            "nearest" => {
                return match w.nearest_city(x, y) {
                    Some((slot, d)) => (slot as i64, Some(i64::from(d))),
                    None => (-1, Some(9999)),
                }
            }
            other => panic!("kind {other}"),
        };
        (v, None)
    }

    /// The wiring: the hut test of a world's helpers is the engine's own `hut_at` on every tile,
    /// for several seeds and owner patterns, and the surface map reads as the engine's tiles.
    #[test]
    fn a_worlds_helpers_agree_with_the_engine() {
        let mut world = crate::boot(&crate::tests_support::synthetic_save(), 1);
        world.map.huts_enabled = true;
        for t in 0..world.map.terrain.len() {
            world.map.terrain[t] = ((t * 7 + 3) % 16) as u8;
            world.map.improvements[t] = ((t * 37 + 5) % 256) as u8;
            world.map.site_bits[t] = (t % 8) as u8;
            world.map.fertility[t] = ((t * 5 + 1) % 16) as u8;
            world.map.landmass[t] = (t % 5) as u8;
            world.map.visible[t] = (t % 256) as u8;
        }
        let (w, h) = (2 * world.map.stored_w, world.map.stored_h);
        let mut seen = 0;
        for seed in (0u16..64).chain([4242, 65535]) {
            world.map.resource_seed = seed;
            for t in 0..world.map.owner.len() {
                world.map.owner[t] = if (t + seed as usize).is_multiple_of(3) {
                    0
                } else {
                    0xf
                };
            }
            let site = SiteMap::from_world(&world);
            let mut huts = 0;
            for y in 0..h {
                for x in 0..w {
                    let engine = world.map.hut_at(x as u16, y as u16);
                    assert_eq!(
                        site.hut(x as i32, y as i32, 0),
                        engine,
                        "{x},{y} seed {seed}"
                    );
                    huts += usize::from(engine);
                    let i = world.map.stored_index(x as u16, y as u16).unwrap();
                    assert_eq!(
                        site.terrain(x as i32, y as i32, 0),
                        world.map.terrain[i] & 0xf
                    );
                    assert_eq!(
                        site.landmass(x as i32, y as i32, 0),
                        world.map.landmass[i] as usize
                    );
                    let ocean = world.map.terrain[i] == crate::movement::OCEAN_TERRAIN;
                    assert_eq!(site.site_c(x as i32, y as i32, 0), ocean);
                    assert_eq!(site.is_ocean(x as i32, y as i32, 0), ocean);
                    assert_eq!(
                        site.record(x as i32, y as i32, 0)[1],
                        world.map.improvements[i]
                    );
                    assert_eq!(
                        site.quality_bits(x as i32, y as i32, 0),
                        i32::from(world.map.site_bits[i])
                    );
                    assert_eq!(
                        site.fertility(x as i32, y as i32, 0),
                        i32::from(world.map.fertility[i])
                    );
                    assert_eq!(
                        site.owner(x as i32, y as i32, 0),
                        if world.map.owner[i] == 0xf {
                            -1
                        } else {
                            i32::from(world.map.owner[i])
                        }
                    );
                }
            }
            seen += huts;
        }
        assert!(seen > 0, "the check must see a hut");
        // Huts off: the map's bit is clear and no tile takes one.
        world.map.huts_enabled = false;
        let site = SiteMap::from_world(&world).held();
        for y in 0..h as i32 {
            for x in 0..w as i32 {
                assert!(!site.hut(x, y, 0));
            }
        }
        // The cities: live slots are those with an id, and a city is its own nearest.
        assert_eq!(site.cities.len(), world.cities.len());
        assert!(!world.cities.is_empty());
        assert_eq!(site.width, w as i32);
        for flags in [0u16, 0x8000] {
            world.game_flags = flags;
            assert_eq!(SiteMap::from_world(&world).flat, flags != 0);
        }
        for (i, c) in world.cities.iter().enumerate() {
            assert_eq!(site.cities[i].live, c.city_id != 0);
            if c.city_id != 0 && c.map_id == 0 {
                let (slot, d) = site.nearest_city(i32::from(c.x), i32::from(c.y)).unwrap();
                assert_eq!(d, 0);
                assert_eq!(
                    (site.cities[slot].x, site.cities[slot].y),
                    (i32::from(c.x), i32::from(c.y))
                );
            }
        }
    }

    #[test]
    fn native_site_helper_vectors() {
        let text = include_str!("../../../docs/evidence/site-helpers-vectors.txt");
        let (mut n, mut huts, mut nearest) = (0, 0, 0);
        for line in text.lines().filter(|l| !l.starts_with('#')) {
            let (head, tail) = line.split_once(" -> ").unwrap();
            let f: Vec<&str> = head.split(' ').collect();
            let c = case(f[0].parse().unwrap());
            assert_eq!(NAMES[c.kind], f[1], "{line}");
            assert_eq!(
                (c.x, c.y, c.map),
                (
                    f[2].parse().unwrap(),
                    f[3].parse().unwrap(),
                    f[4].parse().unwrap()
                ),
                "{line}"
            );
            let want: Vec<i64> = tail.split(' ').map(|v| v.parse().unwrap()).collect();
            let (v, d) = answer(&c);
            assert_eq!(v, want[0], "{line}");
            assert_eq!(d, want.get(1).copied(), "{line}");
            // The search's view: the same answers on the active map.
            let (w, a) = (&c.world, c.world.active);
            let h: &dyn StartHelpers = w;
            let (x, y) = (c.x, c.y);
            assert_eq!(h.tile_quality(x, y), w.quality(x, y), "{line}");
            assert_eq!(h.landmass(x, y), w.landmass(x, y, a), "{line}");
            assert_eq!(h.is_ocean(x, y), w.is_ocean(x, y, a), "{line}");
            assert_eq!(h.site_a(x, y), w.hut(x, y, a), "{line}");
            assert_eq!(h.site_b(x, y), w.site_b(x, y, a), "{line}");
            assert_eq!(h.site_c(x, y), w.site_c(x, y, a), "{line}");
            assert_eq!(
                h.nearest_city_distance(x, y),
                w.nearest_city(x, y).map(|(_, d)| d),
                "{line}"
            );
            n += 1;
            if f[1] == "hut" && want[0] == 1 {
                huts += 1;
            }
            if f[1] == "nearest" && want[0] >= 0 {
                nearest += 1;
            }
        }
        assert_eq!(n, 2000);
        assert!(
            huts >= 100 && nearest >= 100,
            "{huts} huts, {nearest} cities found"
        );
    }
}
