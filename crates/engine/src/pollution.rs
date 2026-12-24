//! Pollution and global warming (W05, #23), from the unpatched `civ2.bak`
//! (`tools/pollution_check.py`: 2,000 native contexts, evidence §Pollution and global warming).
//!
//! 1. **Intensity** `0x4c3919`: a city's shields before waste, over a divisor that cleaner power
//!    raises, less 20, plus a share of its size that grows with industrial advances
//!    ([`intensity`]).
//! 2. **City** `0x4ca17c`, called for a human civ's cities only, after disorder and research and
//!    before the upkeep: a risk draw against twice the intensity, one candidate tile out of the
//!    city radius (no second try), then the Nuclear Plant's meltdown in a city in disorder
//!    ([`WorldState::city_pollution`]).
//! 3. **Tally** `0x4c109f`: each worker pass over a computer civ's city, while the turn processes
//!    cities, counts the polluted tiles in its radius that its civ has seen, again and again
//!    ([`WorldState::tally_pollution`]); half of them are forgiven in 4.
//! 4. **Pressure** `0x46fa3e`, once a turn before the turn number grows, map by map: it moves one
//!    step towards its target, warns at 12 and warms the map above 16 ([`Warming::update`]).
//! 5. **Terrain** `0x46f6a7`: coast becomes swamp or jungle, some of the rest dries out
//!    ([`WorldState::warm_terrain`]).
//!
//! **Not called by the turn yet**: the counters have no place in the engine's saved state. Not
//! ported: notices, view moves and redraws (reported in the results), the network messages and
//! the blast's animation.
use crate::yields::{RADIUS_DX, RADIUS_DY};
use crate::{City, WorldState};

/// Tile bits (byte +1, `0x570f15`): a polluted tile is `& 0x82 == 0x80`; `0x02` marks a city, or with
/// `0x40` or `0x80` an airbase or a transporter.
const POLLUTION: u8 = 0x80;
const BUILT: u8 = 0x02;
const IRRIGATION: u8 = 0x04;
const MINE: u8 = 0x08;
const IRRIGATION_OR_MINE: u8 = IRRIGATION | MINE;
const RAIL: u8 = 0x20;
const FORTRESS: u8 = 0x40;
/// A city's tile, as opposed to an airbase, a transporter or a polluted tile (`0x57042e`).
const CITY_TEST: u8 = 0xC2;
const OCEAN: u8 = 10;

const MASS_TRANSIT: usize = 13;
const RECYCLING_CENTER: usize = 18;
const HYDRO_PLANT: usize = 20;
const NUCLEAR_PLANT: usize = 21;
const SOLAR_PLANT: usize = 29;
/// The wonder that counts as a clean power plant.
const HOOVER_DAM: usize = 22;

/// Industrialization, Automobile, Mass Production, Plastics.
const INDUSTRIAL: [usize; 4] = [37, 5, 48, 62];
const SANITATION: usize = 74;
const ENVIRONMENTALISM: usize = 26;
const FUSION_POWER: usize = 32;

/// `0x607640` bit `0x80`: the game is a scenario; `0x5f5e50` bit `0x40`: it has no pollution.
const SCENARIO: u16 = 0x80;
const NO_POLLUTION: u16 = 0x40;
const DISORDER: u32 = 1;

/// The pressure that warns, and the highest one that does not yet warm (`0x46fc41`, `0x46fcb8`).
const WARNING: i8 = 12;
const WARMS_ABOVE: i8 = 16;

/// Pollution intensity of a city (`0x653804`), from its shields after the factories and before
/// waste (`shields`); `hoover` when its civ has a working Hoover Dam and `knows` its civ's
/// advances. It can be negative.
pub fn intensity(city: &City, shields: i32, hoover: bool, knows: impl Fn(usize) -> bool) -> i32 {
    let solar = city.has_building(SOLAR_PLANT);
    let mut factor = 0;
    if !city.has_building(MASS_TRANSIT) {
        factor = INDUSTRIAL.iter().filter(|&&a| knows(a)).count() as i32;
        if factor != 0 && !knows(SANITATION) {
            factor += 1;
        }
        if factor != 0 && knows(ENVIRONMENTALISM) {
            factor -= 1;
        }
        if factor != 0 && solar {
            factor -= 1;
        }
    }
    let industry = if solar {
        0
    } else {
        let clean = hoover || city.has_building(HYDRO_PLANT) || city.has_building(NUCLEAR_PLANT);
        let divisor = match (city.has_building(RECYCLING_CENTER), clean) {
            (true, _) => 3,
            (false, true) => 2,
            (false, false) => 1,
        };
        shields / divisor - 20
    };
    industry + ((i32::from(city.size as u8 as i8) * factor) >> 2)
}

/// Who watches: the civ at the screen (`0x67a6e0`), and whether notices are off (`0x6031b8`, a
/// game that plays itself).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Watch {
    pub civ: u8,
    pub quiet: bool,
}

/// A Nuclear Plant that blew up.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Meltdown {
    /// The watching civ has seen the city's tile (the view moves there).
    pub seen: bool,
    /// The `CHERNOBYL` notice.
    pub notice: bool,
    /// Cities on the nine tiles, the plant's own among them, that lost half their size.
    pub cities_hit: Vec<usize>,
}

/// What [`WorldState::city_pollution`] did.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CityPollution {
    /// The tile that got polluted.
    pub polluted: Option<(u16, u16)>,
    /// The watching civ has seen that tile (the view moves there).
    pub seen: bool,
    /// The `POLLUTION` notice, unless switched off by the message option `0x100` of `0x607642`.
    pub notice: bool,
    pub meltdown: Option<Meltdown>,
    /// How much the map's polluted-tile counter grows ([`Counters::polluted`]).
    pub counted: u16,
}

impl WorldState {
    /// The pollution intensity of city `index` now; `None` for a dead slot.
    pub fn pollution_intensity(&self, rules: &tot_kit::Rules, index: usize) -> Option<i32> {
        let city = self.cities.get(index).filter(|c| c.city_id != 0)?;
        let civ = (city.owner & 15) as u8;
        let output = self.city_output(rules, index);
        Some(intensity(
            city,
            output.shields + output.waste,
            self.has_active_wonder(rules, civ, HOOVER_DAM),
            |a| self.knows_advance_native(civ, a),
        ))
    }

    /// `0x4ca17c`: the pollution and the meltdown of city `index`, whose intensity is `intensity`
    /// (the last one computed, [`WorldState::pollution_intensity`]). `impassable` has bit `t` set
    /// for a terrain `t` the rules close to all (`0x5706e4`); `message` is the pollution message
    /// option. Draws from [`WorldState::combat_rng`], the original's `rand()`.
    pub fn city_pollution(
        &mut self,
        index: usize,
        intensity: i32,
        impassable: u16,
        watch: Watch,
        message: bool,
    ) -> CityPollution {
        let mut out = CityPollution::default();
        let Some(city) = self.cities.get(index).filter(|c| c.city_id != 0) else {
            return out;
        };
        let (x, y, civ) = (city.x, city.y, city.owner & 15);
        let (solar, unrest) = (
            city.has_building(SOLAR_PLANT),
            city.flags & DISORDER != 0 && city.has_building(NUCLEAR_PLANT),
        );
        let mut intensity = intensity;
        let acquired = self.research[usize::from(civ & 7)].acquired;
        let mut cover = (i32::from(acquired) * i32::from(self.difficulty)) >> 1;
        if self.research_settings.flags & SCENARIO != 0
            && self.ai_state.scenario_flags.unwrap_or(0) & NO_POLLUTION != 0
        {
            (cover, intensity) = (0, 0);
        }
        if solar {
            while cover >= 256 {
                cover /= 2;
            }
        }
        let risk = self.draw_below(256 - cover);
        if risk < intensity.wrapping_mul(2) {
            let k = self.draw_below(20) as usize;
            if let Some((tx, ty)) = self.offset_tile(x, y, RADIUS_DX[k], RADIUS_DY[k]) {
                let i = usize::from(ty) * self.map.stored_w + usize::from(tx) / 2;
                let terrain = self.map.terrain[i] & 15;
                if self.map.improvements[i] & (POLLUTION | BUILT) == 0
                    && terrain != OCEAN
                    && impassable >> terrain & 1 == 0
                {
                    out.counted += u16::from(self.place_pollution(tx, ty));
                    out.polluted = Some((tx, ty));
                    out.seen = self.map.visible[i] >> watch.civ & 1 != 0;
                    out.notice = out.seen && message;
                }
            }
        }
        if unrest
            && !self.knows_advance_native(civ as u8, FUSION_POWER)
            && self.draw_below(6 - i32::from(self.difficulty)) == 0
        {
            let (cities_hit, fallout) = self.blast_tiles_around(x, y, impassable);
            out.counted += fallout;
            self.cities[index].buildings[NUCLEAR_PLANT / 8] &= !(1 << (NUCLEAR_PLANT % 8));
            out.meltdown = Some(Meltdown {
                seen: self
                    .map
                    .stored_index(x, y)
                    .is_some_and(|i| self.map.visible[i] >> watch.civ & 1 != 0),
                notice: !watch.quiet,
                cities_hit,
            });
        }
        out
    }

    /// `rand() % n`, or 0 without a draw when `n` leaves no choice.
    fn draw_below(&mut self, n: i32) -> i32 {
        if n > 1 {
            self.combat_rng.rand() as i32 % n
        } else {
            0
        }
    }

    /// `0x570aba`: pollute the tile and show it to the seven civs. `false` when it is off the
    /// map or polluted already.
    pub fn place_pollution(&mut self, x: u16, y: u16) -> bool {
        let Some(i) = self.map.stored_index(x, y) else {
            return false;
        };
        if self.map.improvements[i] & (POLLUTION | BUILT) == POLLUTION {
            return false;
        }
        self.map.improvements[i] |= POLLUTION;
        self.remember_tile(i);
        true
    }

    /// `0x57027a` for civs 1..=7.
    fn remember_tile(&mut self, i: usize) {
        for known in &mut self.map.known_improvements {
            if let Some(cell) = known.get_mut(i) {
                *cell = self.map.improvements[i];
            }
        }
    }

    /// `0x570b62`: the tile effects of a blast at `(x, y)`, on the eight neighbours and then the
    /// tile itself, for a meltdown and, behind the units' deaths, for [`WorldState::detonate`].
    /// Impassable land gets no fallout. The road (`0x10`) always stays, so `map.road` does too.
    /// Returns the cities that lost half their size and how many tiles were polluted.
    pub(crate) fn blast_tiles_around(
        &mut self,
        x: u16,
        y: u16,
        impassable: u16,
    ) -> (Vec<usize>, u16) {
        let (mut cities, mut fallout) = (Vec::new(), 0);
        for &(dx, dy) in crate::movement::NEIGHBOURS.iter().chain(&[(0, 0)]) {
            let Some((tx, ty)) = self.offset_tile(x, y, dx, dy) else {
                continue;
            };
            let Some(i) = self.map.stored_index(tx, ty) else {
                continue;
            };
            let city_tile =
                self.map.improvements[i] & CITY_TEST == BUILT && self.map.owner[i] & 15 != 15;
            if let Some(city) = self.city_at(tx, ty).filter(|_| city_tile) {
                let size = self.cities[city].size as u8 as i8;
                self.cities[city].size = u16::from((size - (size >> 1)) as u8);
                cities.push(city);
                continue;
            }
            let terrain = self.map.terrain[i] & 15;
            if terrain == OCEAN {
                continue;
            }
            if self.map.improvements[i] & (FORTRESS | BUILT) == FORTRESS {
                self.map.improvements[i] &= !FORTRESS;
            }
            self.lose_half_the_time(i, RAIL);
            if self.map.improvements[i] & IRRIGATION_OR_MINE == IRRIGATION_OR_MINE {
                self.lose_half_the_time(i, MINE);
            } else {
                self.lose_half_the_time(i, MINE);
                self.lose_half_the_time(i, IRRIGATION);
            }
            self.map.rail[i] = self.map.improvements[i] & RAIL != 0;
            self.remember_tile(i);
            if impassable >> terrain & 1 == 0 {
                fallout += u16::from(self.place_pollution(tx, ty));
            }
        }
        (cities, fallout)
    }

    fn lose_half_the_time(&mut self, i: usize, bit: u8) {
        if self.combat_rng.rand() & 1 != 0 {
            self.map.improvements[i] &= !bit;
        }
    }

    /// `0x4c11bd..0x4c1208` of the worker pass `0x4c109f`: the polluted tiles in the radius of
    /// city `index` that its civ has seen, when that civ is a computer's (0 otherwise). The
    /// original adds this to [`Counters::tally`] at every worker pass of the city phase.
    pub fn tally_pollution(&self, index: usize) -> u16 {
        let Some(city) = self.cities.get(index).filter(|c| c.city_id != 0) else {
            return 0;
        };
        let civ = city.owner & 15;
        if self.human_mask >> civ & 1 != 0 {
            return 0;
        }
        (0..21)
            .filter_map(|k| self.offset_tile(city.x, city.y, RADIUS_DX[k], RADIUS_DY[k]))
            .filter_map(|(x, y)| self.map.stored_index(x, y))
            .filter(|&i| {
                self.map.visible[i] >> civ & 1 != 0
                    && self.map.improvements[i] & (POLLUTION | BUILT) == POLLUTION
            })
            .count() as u16
    }

    /// `0x46f6a7`: warm the map, `severity` being how often it warmed before. Desert, plains,
    /// grassland and forest with enough sea around them turn to swamp (forest: jungle) and lose
    /// irrigation and mines; of the rest a pattern of tiles dries to desert or plains. Returns
    /// the tiles redrawn for `watcher`.
    pub fn warm_terrain(&mut self, severity: i8, watcher: u8) -> Vec<(u16, u16)> {
        let severity = i32::from(severity);
        let mut drawn = Vec::new();
        for i in 0..self.map.terrain.len() {
            let row = i / self.map.stored_w;
            let (x, y) = (2 * (i % self.map.stored_w) + (row & 1), row);
            let at = (x as u16, y as u16);
            let terrain = self.map.terrain[i] & 15;
            if terrain > 3 {
                continue;
            }
            let coast = self.sea_around(at) >= 7 - severity;
            if !coast && (3 * x as i32 - 3 * y as i32) & 7 != severity {
                continue;
            }
            if self.map.owner[i] & 15 == 15 {
                self.map.owner[i] = 0;
            }
            if !coast {
                self.map.terrain[i] = u8::from(terrain > 1);
                if self.map.visible[i] >> watcher & 1 != 0 {
                    drawn.push(at);
                }
                continue;
            }
            self.map.terrain[i] = if terrain == 3 { 9 } else { 8 };
            self.map.improvements[i] &= !IRRIGATION_OR_MINE;
            for civ in 1..8u8 {
                let known = &mut self.map.known_improvements[usize::from(civ) - 1][i];
                if self.map.visible[i] >> civ & 1 != 0 && *known & IRRIGATION_OR_MINE != 0 {
                    *known = self.map.improvements[i];
                    if civ == watcher {
                        drawn.push(at);
                    }
                }
            }
        }
        drawn
    }

    /// The sea tiles around `at` as `0x46f750` counts them. It reads twenty entries of the
    /// eight-neighbour tables: past the neighbours come the tile itself, always land here, and then
    /// four of them again, so the tiles at (-1, 1), (0, 2), (1, 1) and (2, 0) count twice.
    fn sea_around(&self, at: (u16, u16)) -> i32 {
        crate::movement::NEIGHBOURS
            .iter()
            .filter_map(|&(dx, dy)| {
                let (x, y) = self.offset_tile(at.0, at.1, dx, dy)?;
                let sea = self.map.terrain_at(x, y)? & 15 == OCEAN;
                let twice = matches!((dx, dy), (-1, 1) | (0, 2) | (1, 1) | (2, 0));
                Some(i32::from(sea) * if twice { 2 } else { 1 })
            })
            .sum()
    }

    /// `0x46fa3e` for this world: the pressure of every map, then the terrain of the played map
    /// (map 0, the only one the engine holds) when it warms. Returns the maps' steps and the
    /// tiles redrawn.
    pub fn global_warming(
        &mut self,
        warming: &mut Warming,
        watch: Watch,
    ) -> (Vec<MapWarming>, Vec<(u16, u16)>) {
        let mut solar = vec![0; warming.maps.len()];
        for city in self.cities.iter().filter(|c| c.city_id != 0) {
            if let Some(count) = solar.get_mut(usize::from(city.map_id)) {
                *count += i32::from(city.has_building(SOLAR_PLANT));
            }
        }
        let steps = warming.update(self.human_mask.count_ones() as i32, &solar, watch.quiet);
        let mut drawn = Vec::new();
        for severity in steps.iter().filter(|s| s.map == 0).filter_map(|s| s.warmed) {
            drawn = self.warm_terrain(severity, watch.civ);
        }
        (steps, drawn)
    }
}

/// The warming counters of one map.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Counters {
    /// `0x607784`: the pressure, 0..=99.
    pub pressure: i8,
    /// `0x607788`: how often the map warmed.
    pub warmed: i8,
    /// `0x60778c`: what [`WorldState::tally_pollution`] counted since the last update.
    pub tally: i16,
    /// `0x607794`: the polluted tiles, counted up by pollution and down by the clean-up.
    pub polluted: i16,
}

/// The counters of all maps. The original works on a live copy of the current map's
/// (`0x60765e`..`0x607662`) and writes it back when the current map changes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Warming {
    pub live: Counters,
    pub current: usize,
    /// One entry per map, never empty; the current map's is behind `live`.
    pub maps: Vec<Counters>,
}

/// One map's step in [`Warming::update`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MapWarming {
    pub map: usize,
    /// The `FEARWARMING` notice.
    pub feared: bool,
    /// The map warmed; the severity for [`WorldState::warm_terrain`].
    pub warmed: Option<i8>,
}

impl Warming {
    pub fn new(maps: usize) -> Self {
        Self {
            live: Counters::default(),
            current: 0,
            maps: vec![Counters::default(); maps.max(1)],
        }
    }

    /// The counters' part of the map switch `0x56e2c3`: the live copy goes to the map left. It
    /// is a turn's old copy during [`Warming::update`], so there the map left loses its step.
    fn show(&mut self, map: usize) {
        if map != self.current {
            self.maps[self.current] = self.live;
            self.live = self.maps[map];
            self.current = map;
        }
    }

    /// `0x46fa3e`: one step for every map. `humans` is how many civs people play, `solar` the
    /// Solar Plants on each map, `quiet` as in [`Watch`].
    pub fn update(&mut self, humans: i32, solar: &[i32], quiet: bool) -> Vec<MapWarming> {
        self.maps[self.current] = self.live;
        let mut steps = Vec::new();
        for map in 0..self.maps.len() {
            let c = &mut self.maps[map];
            let tally = i32::from(c.tally);
            let mut polluted = i32::from(c.polluted) - tally + tally / 2;
            if humans > 1 {
                polluted = (polluted + humans - 1) / humans;
            }
            let target =
                2 * polluted - 4 * i32::from(c.warmed) - solar.get(map).copied().unwrap_or(0);
            let step = (target - i32::from(c.pressure)).signum() as i8;
            c.pressure = c.pressure.wrapping_add(step).clamp(0, 99);
            let mut done = MapWarming {
                map,
                feared: c.pressure == WARNING && polluted > 6 && !quiet,
                warmed: None,
            };
            let warms = c.pressure > WARMS_ABOVE;
            if done.feared || warms {
                self.show(map);
            }
            let c = &mut self.maps[map];
            if warms {
                done.warmed = Some(c.warmed);
                c.warmed = c.warmed.wrapping_add(1);
                c.pressure = 0;
            }
            c.tally = 0;
            steps.push(done);
        }
        self.live = self.maps[self.current];
        steps
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    type Fields<'a> = HashMap<&'a str, &'a str>;

    fn fields(text: &str) -> Fields<'_> {
        text.split(' ').filter_map(|f| f.split_once('=')).collect()
    }

    fn num(f: &Fields, key: &str) -> i64 {
        f[key].parse().unwrap()
    }

    fn list(text: &str) -> Vec<i64> {
        text.split(',')
            .filter(|v| !matches!(*v, "" | "-"))
            .map(|v| v.parse().unwrap())
            .collect()
    }

    fn bytes(text: &str, digits: usize) -> Vec<u8> {
        (0..text.len() / digits)
            .map(|i| u8::from_str_radix(&text[digits * i..digits * (i + 1)], 16).unwrap())
            .collect()
    }

    fn base() -> WorldState {
        let mut w = crate::boot(&crate::tests_support::synthetic_save(), 1);
        w.units.clear();
        w
    }

    /// The map of a context, over the clean `base` world.
    fn world(base: &WorldState, f: &Fields) -> WorldState {
        let mut w = base.clone();
        let n = f["ter"].len();
        let improvements = bytes(f["imp"], 2);
        let known = match (f.get("known"), f.get("memory")) {
            (Some(k), _) => bytes(k, 2),
            (None, Some(m)) => list(m).iter().flat_map(|&b| vec![b as u8; n]).collect(),
            (None, None) => vec![0; 7 * n],
        };
        w.game_flags = if f["flat"] == "1" { 0x8000 } else { 0 };
        w.map = crate::MapState {
            stored_w: num(f, "w") as usize / 2,
            stored_h: num(f, "h") as usize,
            terrain: bytes(f["ter"], 1),
            landmass: vec![1; n],
            landmass_values: vec![100; 2],
            landmass_sizes: Vec::new(),
            site_bits: vec![0; n],
            fertility: vec![0; n],
            special: vec![false; n],
            river: vec![false; n],
            road: improvements.iter().map(|b| b & 0x10 != 0).collect(),
            rail: improvements.iter().map(|b| b & 0x20 != 0).collect(),
            improvements,
            visible: bytes(f["vis"], 2),
            known_improvements: std::array::from_fn(|c| known[c * n..(c + 1) * n].to_vec()),
            owner: bytes(f["own"], 1),
            resource_seed: 0,
            huts_enabled: false,
        };
        let blank = base.cities[0].clone();
        w.cities = f
            .get("cities")
            .map_or("", |c| c)
            .split(';')
            .filter(|c| !c.is_empty())
            .enumerate()
            .map(|(i, c)| {
                let v = list(c);
                let mut city = blank.clone();
                (city.city_id, city.map_id) = (100 + i as u32, 0);
                (city.x, city.y) = (v[0] as u16, v[1] as u16);
                (city.owner, city.size) = (v[2] as u16, v[3] as u16);
                (city.buildings, city.flags) = ([0; 5], 0);
                city
            })
            .collect();
        w
    }

    fn five(bits: i64) -> [u8; 5] {
        bits.to_le_bytes()[..5].try_into().unwrap()
    }

    /// The map after must differ from the one before in exactly the recorded places.
    fn check_map(before: &WorldState, after: &WorldState, o: &Fields, line: &str) {
        let diff = |a: &[u8], b: &[u8]| -> String {
            let changed: Vec<String> = a
                .iter()
                .zip(b)
                .enumerate()
                .filter(|(_, (a, b))| a != b)
                .map(|(i, (_, b))| format!("{i}:{b}"))
                .collect();
            if changed.is_empty() {
                "-".into()
            } else {
                changed.join(",")
            }
        };
        let (a, b) = (&before.map, &after.map);
        assert_eq!(diff(&a.terrain, &b.terrain), o["ter"], "terrain: {line}");
        assert_eq!(diff(&a.improvements, &b.improvements), o["imp"], "{line}");
        assert_eq!(diff(&a.owner, &b.owner), o["own"], "owner: {line}");
        assert_eq!(
            diff(
                &a.known_improvements.concat(),
                &b.known_improvements.concat()
            ),
            o["known"],
            "known: {line}"
        );
        assert_eq!(a.visible, b.visible);
    }

    fn joined(events: Vec<String>) -> String {
        if events.is_empty() {
            "-".into()
        } else {
            events.join(";")
        }
    }

    fn draws(tiles: &[(u16, u16)]) -> impl Iterator<Item = String> + '_ {
        tiles.iter().map(|(x, y)| format!("DRAW:{x}:{y}"))
    }

    fn counters(text: &str) -> Counters {
        let v = list(text);
        Counters {
            pressure: v[0] as i8,
            warmed: v[1] as i8,
            tally: v[2] as i16,
            polluted: v[3] as i16,
        }
    }

    fn contexts(kind: &str) -> Vec<(&'static str, Fields<'static>, Fields<'static>)> {
        include_str!("../../../docs/evidence/pollution-vectors.txt")
            .lines()
            .filter(|l| l.split(' ').next() == Some(kind))
            .map(|l| {
                let (input, output) = l.split_once(" -> ").unwrap();
                (l, fields(input), fields(output))
            })
            .collect()
    }

    #[test]
    fn native_pollution_intensity_vectors() {
        let mut city = base().cities[0].clone();
        let all = contexts("shield");
        assert_eq!(all.len(), 300);
        for (line, f, o) in all {
            city.size = num(&f, "size") as u16;
            city.buildings = five(num(&f, "buildings"));
            let civ = num(&f, "owner");
            let bits: u128 = f["advances"].parse().unwrap();
            let got = intensity(&city, num(&o, "gross") as i32, f["hoover"] == "1", |a| {
                civ > 0 && bits >> a & 1 != 0
            });
            assert_eq!(i64::from(got), num(&o, "intensity"), "{line}");
        }
    }

    #[test]
    fn native_city_pollution_vectors() {
        let base = base();
        let (mut polluted, mut melted) = (0, 0);
        let all = contexts("city");
        assert_eq!(all.len(), 800);
        for (line, f, o) in all {
            let mut w = world(&base, &f);
            let civ = usize::from(w.cities[0].owner);
            w.cities[0].buildings = five(num(&f, "buildings"));
            w.cities[0].flags = num(&f, "cityflags") as u32;
            w.difficulty = num(&f, "difficulty") as u8;
            w.research[civ].acquired = num(&f, "acquired") as u8;
            let bits: u128 = f["advances"].parse().unwrap();
            w.techs[civ] = bits.to_le_bytes()[..13].try_into().unwrap();
            w.research_settings.flags = num(&f, "flags") as u16;
            w.ai_state.scenario_flags = Some(num(&f, "scenario") as u16);
            w.combat_rng = crate::combat::CrtRand::new(num(&f, "seed") as u32);
            // The meltdown must not touch a unit.
            let mut unit = base_unit();
            (unit.x, unit.y) = (w.cities[0].x, w.cities[0].y);
            w.units = vec![unit];
            let before = w.clone();
            let watch = Watch {
                civ: num(&f, "observer") as u8,
                quiet: f["quiet"] == "1",
            };
            let got = w.city_pollution(
                0,
                num(&f, "intensity") as i32,
                num(&f, "impassable") as u16,
                watch,
                num(&f, "options") & 0x100 == 0,
            );
            check_map(&before, &w, &o, line);
            let mut events = Vec::new();
            if let Some((x, y)) = got.polluted {
                polluted += 1;
                if got.seen {
                    events.push(format!("CENTER:{x}:{y}"));
                }
                if got.notice {
                    events.push("NOTICE:POLLUTION:1".into());
                }
            }
            if let Some(m) = &got.meltdown {
                melted += 1;
                let (x, y) = (w.cities[0].x, w.cities[0].y);
                if m.seen {
                    events.push(format!("SHOW:{x}:{y}:{civ}"));
                }
                events.push(format!("BLAST:{x}:{y}"));
                if m.notice {
                    events.push("CITYNOTICE:CHERNOBYL:1".into());
                }
            }
            assert_eq!(joined(events), o["events"], "{line}");
            let sizes: Vec<i64> = w.cities.iter().map(|c| i64::from(c.size)).collect();
            assert_eq!(sizes, list(o["sizes"]), "{line}");
            assert_eq!(w.cities[0].buildings, five(num(&o, "buildings")), "{line}");
            assert_eq!(i64::from(w.combat_rng.state()), num(&o, "rand"), "{line}");
            let counter = (num(&f, "polluted") as i16).wrapping_add(got.counted as i16);
            assert_eq!(i64::from(counter), num(&o, "polluted"), "{line}");
            assert_eq!(w.units, before.units, "{line}");
            for (i, now) in w.map.improvements.iter().enumerate() {
                assert_eq!(w.map.rail[i], now & RAIL != 0, "rail {i}: {line}");
                assert_eq!(w.map.road[i], now & 0x10 != 0, "road {i}: {line}");
            }
        }
        assert!(polluted > 100 && melted > 100, "{polluted} {melted}");
    }

    fn base_unit() -> crate::Unit {
        let w = crate::boot(&crate::tests_support::synthetic_save(), 1);
        w.units.iter().find(|u| u.id != 0).unwrap().clone()
    }

    #[test]
    fn native_pollution_tally_vectors() {
        let base = base();
        let mut counted = 0;
        let all = contexts("tally");
        assert_eq!(all.len(), 150);
        for (line, f, o) in all {
            let mut w = world(&base, &f);
            w.human_mask = num(&f, "humans") as u8;
            // Only the turn's city phase counts; the caller knows whether it is one.
            let seen = if f["processing"] == "1" {
                w.tally_pollution(0)
            } else {
                0
            };
            let tally = (num(&f, "tally") as i16).wrapping_add(seen as i16);
            assert_eq!(i64::from(tally), num(&o, "tally"), "{line}");
            counted += seen;
        }
        assert!(counted > 100);
    }

    #[test]
    fn native_warming_pressure_vectors() {
        let (mut feared, mut warmed, mut lost) = (0, 0, 0);
        let all = contexts("update");
        assert_eq!(all.len(), 350);
        for (line, f, o) in all {
            let mut w = Warming {
                live: counters(f["live"]),
                current: num(&f, "current") as usize,
                maps: f["maps"].split(';').map(counters).collect(),
            };
            let mut solar = vec![0; w.maps.len()];
            for plant in f["plants"].split(';').map(list).filter(|p| !p.is_empty()) {
                solar[plant[0] as usize] += (plant[1] * plant[2]) as i32;
            }
            let steps = w.update(
                (num(&f, "humans") as u8).count_ones() as i32,
                &solar,
                f["quiet"] == "1",
            );
            let mut events = Vec::new();
            for s in steps {
                if s.feared {
                    feared += 1;
                    events.push("BOX:FEARWARMING".to_string());
                }
                if let Some(severity) = s.warmed {
                    warmed += 1;
                    events.push(format!("EVENT:{severity}:{}", s.map));
                    lost += usize::from(w.maps[s.map].pressure != 0);
                }
            }
            assert_eq!(joined(events), o["events"], "{line}");
            assert_eq!(w.live, counters(o["live"]), "{line}");
            assert_eq!(w.current as i64, num(&o, "current"), "{line}");
            let maps: Vec<Counters> = o["maps"].split(';').map(counters).collect();
            assert_eq!(w.maps, maps, "{line}");
        }
        assert!(
            feared > 10 && warmed > 100 && lost > 10,
            "{feared} {warmed} {lost}"
        );
    }

    #[test]
    fn native_warming_terrain_vectors() {
        let base = base();
        let all = contexts("terrain");
        assert_eq!(all.len(), 300);
        for (line, f, o) in all {
            let before = world(&base, &f);
            let mut w = before.clone();
            let drawn = w.warm_terrain(num(&f, "severity") as i8, num(&f, "observer") as u8);
            check_map(&before, &w, &o, line);
            let notice = (f["quiet"] == "0").then(|| "BOX:GLOBALWARMING".to_string());
            let events = notice.into_iter().chain(draws(&drawn)).collect();
            assert_eq!(joined(events), o["events"], "{line}");
        }
    }

    #[test]
    fn native_global_warming_vectors() {
        let base = base();
        let all = contexts("warm");
        assert_eq!(all.len(), 100);
        for (line, f, o) in all {
            let mut before = world(&base, &f);
            before.human_mask = num(&f, "humans") as u8;
            let mut w = before.clone();
            let mut warming = Warming::new(1);
            warming.live = counters(f["live"]);
            let watch = Watch {
                civ: num(&f, "observer") as u8,
                quiet: f["quiet"] == "1",
            };
            let (steps, drawn) = w.global_warming(&mut warming, watch);
            check_map(&before, &w, &o, line);
            assert_eq!(warming.live, counters(o["live"]), "{line}");
            let mut events = Vec::new();
            if let Some(severity) = steps[0].warmed {
                events.push(format!("EVENT:{severity}:0"));
                if !watch.quiet {
                    events.push("BOX:GLOBALWARMING".into());
                }
                events.extend(draws(&drawn));
            }
            assert_eq!(joined(events), o["events"], "{line}");
        }
    }

    /// The world's own inputs: gross shields, Hoover Dam and the Solar Plants of living cities.
    #[test]
    fn the_worlds_intensity_and_solar_plants() {
        let rules = tot_kit::parse_rules(include_str!("../tests/fixtures/campaign-rules.txt"));
        let mut w = crate::boot(&crate::tests_support::synthetic_save(), 1);
        let (i, civ) = (0, 1);
        let city = &mut w.cities[i];
        (city.city_id, city.map_id, city.x, city.y) = (9, 0, 3, 1);
        (city.owner, city.size, city.worked) = (u16::from(civ), 6, 1 << 20 | 0b111);
        w.cities[i].buildings = [0; 5];
        // One wonder: none, then the city's own Hoover Dam.
        for dam in [-1, 0] {
            w.wonders = [-1; 28];
            w.wonders[HOOVER_DAM] = dam;
            let out = w.city_output(&rules, i);
            let want = intensity(&w.cities[i], out.shields + out.waste, dam == 0, |a| {
                w.knows_advance_native(civ, a)
            });
            assert_eq!(w.pollution_intensity(&rules, i), Some(want));
        }
        w.cities[i].buildings[3] = 1 << 5;
        let watch = Watch {
            civ: 1,
            quiet: true,
        };
        w.human_mask = 2;
        let mut one = Warming::new(1);
        (one.live.polluted, one.live.pressure) = (6, 11);
        w.global_warming(&mut one, watch);
        assert_eq!(one.live.pressure, 11); // 2 x 6 less one plant
        w.cities[i].city_id = 0;
        w.global_warming(&mut one, watch);
        assert_eq!(one.live.pressure, 12);
        assert_eq!(w.pollution_intensity(&rules, i), None);
    }
}
