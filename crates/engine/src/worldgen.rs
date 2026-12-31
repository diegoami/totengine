//! Engine-designed seeded surface worlds (#90), algorithm version 2.
//!
//! This is not a port of the original generator. Integer smoothing, ranked
//! sea level and latitude/moisture biomes are engine policy. `.MP` export
//! uses the already decoded stock slot layout; original-game import is not
//! claimed by a successful round trip through our format decoder.
//!
//! [`Shape`] carries the choices of the original's "Customize World" boxes (#567). Only the
//! questions are the original's: what each setting does here is our own shift of this
//! generator's parameters, and the neutral setting is exactly the unshaped world.
use crate::rng::{GameRng, OrigRng};
use std::cmp::Reverse;
use std::collections::BinaryHeap;

/// Changes whenever the deterministic generation policy changes.
pub const ALGORITHM_VERSION: u32 = 2;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WorldConfig {
    /// Logical diamond-grid width (twice the stored width).
    pub width: u16,
    pub height: u16,
    pub seed: u32,
    /// Requested percentage of real tiles above sea level.
    pub land_percent: u8,
}

impl Default for WorldConfig {
    fn default() -> Self {
        Self {
            width: 80,
            height: 50,
            seed: 1,
            land_percent: 47,
        }
    }
}

/// The world-shape choices, each -1, 0 (today's world) or 1, in the order of the original's boxes.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Shape {
    /// Archipelago, varied, continents.
    pub form: i8,
    /// Arid, normal, wet.
    pub climate: i8,
    /// Cool, temperate, warm.
    pub temperature: i8,
    /// 3, 4 or 5 billion years: a young world is rough, an old one worn down.
    pub age: i8,
    /// The original's "Flat World": the east and the west do not meet.
    pub flat: bool,
}

impl Shape {
    pub fn validate(&self) -> Result<(), String> {
        if [self.form, self.climate, self.temperature, self.age]
            .iter()
            .any(|v| !(-1..=1).contains(v))
        {
            return Err("world shape settings are -1, 0 or 1".into());
        }
        Ok(())
    }
}

/// Elevation smoothing passes for archipelago, varied and continents: more passes give fewer,
/// larger landmasses.
const FORM_PASSES: [usize; 3] = [4, 12, 40];
/// Moisture (0..1000) added per step of climate.
const CLIMATE_MOISTURE: i32 = 150;
/// Latitude (0 at the equator, 1000 at the poles) removed per step of temperature.
const TEMPERATURE_LATITUDE: i32 = 100;
/// Relief (0..1000) removed per step of age.
const AGE_RELIEF: i32 = 90;

fn shift(value: u32, delta: i32) -> u32 {
    (value as i32 + delta).clamp(0, 1000) as u32
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GeneratedWorld {
    pub config: WorldConfig,
    /// Dense rows, indexed as y * (width / 2) + x / 2, as in saves.
    pub terrain: Vec<u8>,
    pub river: Vec<bool>,
}

const DIRECTIONS: [(i32, i32); 8] = [
    (1, -1),
    (2, 0),
    (1, 1),
    (0, 2),
    (-1, 1),
    (-2, 0),
    (-1, -1),
    (0, -2),
];

pub(crate) fn neighbors(
    config: WorldConfig,
    flat: bool,
    index: usize,
) -> impl Iterator<Item = usize> {
    let width = i32::from(config.width);
    let stride = width / 2;
    let y = index as i32 / stride;
    let x = 2 * (index as i32 % stride) + (y & 1);
    DIRECTIONS.into_iter().filter_map(move |(dx, dy)| {
        let ny = y + dy;
        (ny >= 0 && ny < i32::from(config.height) && !(flat && !(0..width).contains(&(x + dx))))
            .then(|| (ny * stride + (x + dx).rem_euclid(width) / 2) as usize)
    })
}

fn field(config: WorldConfig, flat: bool, rng: &mut OrigRng, passes: usize) -> Vec<u32> {
    let count = usize::from(config.width / 2) * usize::from(config.height);
    let mut values: Vec<u32> = (0..count).map(|_| rng.next_u32() >> 16).collect();
    for _ in 0..passes {
        values = (0..count)
            .map(|i| {
                let mut sum = 2 * values[i];
                let mut n = 2;
                for j in neighbors(config, flat, i) {
                    sum += values[j];
                    n += 1;
                }
                sum / n
            })
            .collect();
    }
    let lo = *values.iter().min().unwrap();
    let hi = *values.iter().max().unwrap();
    values
        .iter_mut()
        .for_each(|v| *v = (*v - lo) * 1000 / (hi - lo).max(1));
    values
}

pub fn generate(config: WorldConfig) -> Result<GeneratedWorld, String> {
    generate_shaped(config, Shape::default())
}

pub fn generate_shaped(config: WorldConfig, shape: Shape) -> Result<GeneratedWorld, String> {
    shape.validate()?;
    if !(32..=500).contains(&config.width)
        || !config.width.is_multiple_of(2)
        || !(16..=256).contains(&config.height)
        || !(10..=80).contains(&config.land_percent)
    {
        return Err(
            "world requires even width 32..500, height 16..256, land percentage 10..80".into(),
        );
    }
    let mut rng = OrigRng::new(config.seed);
    let elevation = field(
        config,
        shape.flat,
        &mut rng,
        FORM_PASSES[(shape.form + 1) as usize],
    );
    let moisture = field(config, shape.flat, &mut rng, 5);
    let relief = field(config, shape.flat, &mut rng, 2);
    let moisture: Vec<u32> = moisture
        .into_iter()
        .map(|m| shift(m, CLIMATE_MOISTURE * i32::from(shape.climate)))
        .collect();
    let relief: Vec<u32> = relief
        .into_iter()
        .map(|r| shift(r, -AGE_RELIEF * i32::from(shape.age)))
        .collect();
    let count = elevation.len();
    let land_count = (count * usize::from(config.land_percent) + 50) / 100;
    let mut order: Vec<usize> = (0..count).collect();
    order.sort_by_key(|&i| (elevation[i], i));
    let mut terrain = vec![10; count];
    for &i in &order[count - land_count..] {
        let y = i / usize::from(config.width / 2);
        let latitude = (2 * y as i32 + 1 - i32::from(config.height)).unsigned_abs() * 1000
            / u32::from(config.height);
        let latitude = shift(
            latitude,
            -TEMPERATURE_LATITUDE * i32::from(shape.temperature),
        );
        terrain[i] = if latitude > 940 || (latitude > 900 && moisture[i] > 500) {
            7
        } else if latitude > 880 {
            6
        } else if relief[i] > 710 {
            5
        } else if relief[i] > 580 {
            4
        } else if latitude < 350 && moisture[i] > 660 {
            9
        } else if moisture[i] > 760 {
            8
        } else if moisture[i] > 570 {
            3
        } else if moisture[i] < 280 && latitude < 650 {
            0
        } else if moisture[i] > 440 {
            2
        } else {
            1
        };
    }
    let river = drainage(config, shape.flat, &terrain, &elevation, &moisture);
    Ok(GeneratedWorld {
        config,
        terrain,
        river,
    })
}

/// Flood outward from every ocean tile, raising inland sinks to their lowest
/// spill height. Every land tile receives an already visited downstream parent,
/// so even flat basins drain without cycles. This is engine policy, not a claim
/// about the original game's rivers. Heap ties use dense tile index.
fn drainage(
    config: WorldConfig,
    flat: bool,
    terrain: &[u8],
    elevation: &[u32],
    moisture: &[u32],
) -> Vec<bool> {
    let count = terrain.len();
    let mut frontier = BinaryHeap::new();
    let mut visited = vec![false; count];
    let mut downstream = vec![None; count];
    let mut order = Vec::with_capacity(count);
    for i in 0..count {
        if terrain[i] == 10 {
            frontier.push(Reverse((elevation[i], i)));
            visited[i] = true;
        }
    }
    while let Some(Reverse((height, i))) = frontier.pop() {
        order.push(i);
        for j in neighbors(config, flat, i) {
            if !visited[j] {
                visited[j] = true;
                downstream[j] = Some(i);
                frontier.push(Reverse((height.max(elevation[j]), j)));
            }
        }
    }
    // Rainfall contributes one to five integer units per land tile. Accumulated
    // flow increases downstream, ensuring a river continues to an ocean mouth.
    let mut flow: Vec<u32> = moisture.iter().map(|&m| 1 + m / 250).collect();
    let mut river = vec![false; count];
    for &i in order.iter().rev() {
        if let Some(parent) = downstream[i] {
            river[i] = terrain[i] != 10 && flow[i] >= 12;
            flow[parent] += flow[i];
        }
    }
    river
}

impl GeneratedWorld {
    pub fn terrain_histogram(&self) -> [usize; 11] {
        let mut result = [0; 11];
        for &t in &self.terrain {
            result[t as usize] += 1;
        }
        result
    }

    /// Stock .MP-shaped export: eight-byte header, three bytes per display
    /// slot, alternating padding slots (as observed in World.mp). No unknown
    /// 90-byte scenario metadata or original assets are copied.
    pub fn mp_bytes(&self) -> Vec<u8> {
        let c = self.config;
        let mut bytes = Vec::with_capacity(8 + usize::from(c.width) * usize::from(c.height) * 3);
        bytes.extend(c.width.to_le_bytes());
        bytes.extend(c.height.to_le_bytes());
        bytes.extend((self.terrain.len() as u32).to_le_bytes());
        for y in 0..usize::from(c.height) {
            for x in 0..usize::from(c.width) {
                if (x + y).is_multiple_of(2) {
                    bytes.extend([0xff, 0xff, 0xf0]);
                } else {
                    let i = y * usize::from(c.width / 2) + x / 2;
                    bytes.extend([self.terrain[i] | (u8::from(self.river[i]) << 7), 0, 0]);
                }
            }
        }
        bytes
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn assert_river_mouths(config: WorldConfig, terrain: &[u8], river: &[bool]) {
        // Walk upstream from the sea through river cells. Every marked cell
        // must be reachable; an isolated inland network cannot pass.
        let mut reached = vec![false; terrain.len()];
        let mut stack: Vec<_> = terrain
            .iter()
            .enumerate()
            .filter_map(|(i, &t)| (t == 10).then_some(i))
            .collect();
        while let Some(i) = stack.pop() {
            for j in neighbors(config, false, i) {
                if river[j] && !reached[j] {
                    reached[j] = true;
                    stack.push(j);
                }
            }
        }
        for i in 0..terrain.len() {
            assert!(!river[i] || (terrain[i] != 10 && reached[i]));
        }
    }

    #[test]
    fn drainage_crosses_inland_sinks_and_flat_spillways() {
        let config = WorldConfig {
            width: 32,
            height: 16,
            ..WorldConfig::default()
        };
        let mut terrain = vec![2; 256];
        let mut elevation = vec![900; 256];
        // A depression separated from the sea by a level ridge. Pure downhill
        // walking strands its rain; the filled basin must have an outlet.
        terrain[..16].fill(10);
        elevation[..16].fill(0);
        elevation[64..192].fill(100);
        let river = drainage(config, false, &terrain, &elevation, &vec![1000; 256]);
        assert!(river[64..192].iter().any(|&r| r));
        assert_river_mouths(config, &terrain, &river);
    }

    #[test]
    fn generated_rivers_reach_the_sea_across_sizes_and_seeds() {
        for (width, height, land_percent) in [(32, 16, 10), (80, 50, 47), (256, 256, 80)] {
            for seed in [0, 7, 31, u32::MAX] {
                let config = WorldConfig {
                    width,
                    height,
                    land_percent,
                    seed,
                };
                let w = generate(config).unwrap();
                assert_river_mouths(config, &w.terrain, &w.river);
            }
        }
    }
    #[test]
    fn seeds_export_through_the_real_mp_decoder() {
        for seed in [0, 1, 7, u32::MAX] {
            let config = WorldConfig {
                seed,
                ..WorldConfig::default()
            };
            let w = generate(config).unwrap();
            assert_eq!(w, generate(config).unwrap());
            let parsed = tot_kit::parse_mp(&w.mp_bytes()).unwrap();
            assert_eq!(parsed.real_tile_count(), 2000);
            assert_eq!(parsed.declared_real_tiles, Some(2000));
            let mut hist = [0; 11];
            for y in 0..usize::from(config.height) {
                for x in 0..usize::from(config.width) {
                    let slot = y * usize::from(config.width) + x;
                    if let Some(t) = parsed.terrain(slot) {
                        let i = y * usize::from(config.width / 2) + x / 2;
                        assert_eq!(t, w.terrain[i]);
                        assert_eq!(parsed.is_river(slot), w.river[i]);
                        hist[t as usize] += 1;
                    }
                }
            }
            assert_eq!(hist, w.terrain_histogram());
            assert_eq!(hist[10], 1060);
            assert!(!w.river.iter().zip(&w.terrain).any(|(&r, &t)| r && t == 10));
        }
        assert_ne!(
            generate(WorldConfig::default()).unwrap(),
            generate(WorldConfig {
                seed: 2,
                ..WorldConfig::default()
            })
            .unwrap()
        );
    }
    #[test]
    fn dimensions_and_land_targets_are_checked() {
        for (width, height, land_percent) in [
            (31, 50, 35),
            (33, 50, 35),
            (80, 0, 35),
            (80, 257, 35),
            (80, 50, 0),
        ] {
            assert!(generate(WorldConfig {
                width,
                height,
                land_percent,
                ..WorldConfig::default()
            })
            .is_err());
        }
        for land_percent in [10, 35, 80] {
            let w = generate(WorldConfig {
                width: 32,
                height: 16,
                land_percent,
                ..WorldConfig::default()
            })
            .unwrap();
            assert_eq!(
                256 - w.terrain_histogram()[10],
                (256 * usize::from(land_percent) + 50) / 100
            );
        }
    }

    fn shaped(seed: u32, shape: Shape) -> GeneratedWorld {
        let config = WorldConfig {
            seed,
            ..WorldConfig::default()
        };
        generate_shaped(config, shape).unwrap()
    }

    /// The land tiles of the four terrains, summed over eight seeds.
    fn count(shape: Shape, terrains: &[u8]) -> usize {
        (1..=8)
            .map(|seed| {
                let h = shaped(seed, shape).terrain_histogram();
                terrains.iter().map(|&t| h[usize::from(t)]).sum::<usize>()
            })
            .sum()
    }

    /// The land regions, and the share of the land in the largest one, over eight seeds.
    fn regions(shape: Shape) -> (usize, usize) {
        let (mut regions, mut largest) = (0, 0);
        for seed in 1..=8 {
            let world = shaped(seed, shape);
            let mut seen: Vec<bool> = world.terrain.iter().map(|&t| t == 10).collect();
            let mut biggest = 0;
            for i in 0..seen.len() {
                if seen[i] {
                    continue;
                }
                seen[i] = true;
                regions += 1;
                let (mut stack, mut size) = (vec![i], 0);
                while let Some(at) = stack.pop() {
                    size += 1;
                    for j in neighbors(world.config, false, at) {
                        if !seen[j] {
                            seen[j] = true;
                            stack.push(j);
                        }
                    }
                }
                biggest = biggest.max(size);
            }
            let land = world.terrain.iter().filter(|&&t| t != 10).count();
            largest += biggest * 100 / land;
        }
        (regions, largest / 8)
    }

    fn with(edit: impl Fn(&mut Shape)) -> Shape {
        let mut shape = Shape::default();
        edit(&mut shape);
        shape
    }

    #[test]
    fn the_neutral_shape_is_the_unshaped_world() {
        for seed in [0, 1, 7, u32::MAX] {
            let config = WorldConfig {
                seed,
                ..WorldConfig::default()
            };
            assert_eq!(
                generate(config).unwrap(),
                generate_shaped(config, Shape::default()).unwrap()
            );
        }
        assert!(generate_shaped(WorldConfig::default(), with(|s| s.age = 2)).is_err());
    }

    #[test]
    fn land_form_moves_the_landmasses() {
        let (arch, mid, continents) = (
            regions(with(|s| s.form = -1)),
            regions(Shape::default()),
            regions(with(|s| s.form = 1)),
        );
        assert!(
            arch.0 > mid.0 && mid.0 > continents.0,
            "{arch:?} {mid:?} {continents:?}"
        );
        assert!(
            arch.1 < mid.1 && mid.1 < continents.1,
            "{arch:?} {mid:?} {continents:?}"
        );
    }

    /// Desert and plains are dry, forest, jungle and swamp wet; tundra and glacier cold;
    /// hills and mountains rough.
    #[test]
    fn climate_temperature_and_age_move_the_terrain_mix() {
        const DRY: &[u8] = &[0, 1];
        const WET: &[u8] = &[3, 8, 9];
        const COLD: &[u8] = &[6, 7];
        const ROUGH: &[u8] = &[4, 5];
        for (set, rising, falling) in [
            (
                (|s: &mut Shape, v| s.climate = v) as fn(&mut Shape, i8),
                WET,
                DRY,
            ),
            (|s: &mut Shape, v| s.temperature = v, &[9][..], COLD),
        ] {
            let at = |v| with(|s| set(s, v));
            for (low, high) in [(-1, 0), (0, 1)] {
                assert!(count(at(low), rising) < count(at(high), rising));
                assert!(count(at(low), falling) > count(at(high), falling));
            }
        }
        let age = |v: i8| with(|s| s.age = v);
        assert!(count(age(-1), ROUGH) > count(age(0), ROUGH));
        assert!(count(age(0), ROUGH) > count(age(1), ROUGH));
    }

    /// The two edges of a flat world do not meet: no neighbours across, another map, and no river that leaves by one side.
    #[test]
    fn a_flat_world_has_an_east_and_a_west() {
        let config = WorldConfig::default();
        let stride = usize::from(config.width / 2);
        let across = |flat| {
            (0..stride * usize::from(config.height))
                .flat_map(|i| neighbors(config, flat, i).map(move |j| (i % stride, j % stride)))
                .filter(|(a, b)| a.abs_diff(*b) > 1)
                .count()
        };
        assert!(across(false) > 0);
        assert_eq!(across(true), 0);
        let shape = with(|s| s.flat = true);
        let flat = generate_shaped(config, shape).unwrap();
        assert_ne!(flat.terrain, generate(config).unwrap().terrain);
        // Every river reaches the sea without the seam.
        let mut reached = vec![false; flat.terrain.len()];
        let mut stack: Vec<_> = (0..reached.len())
            .filter(|&i| flat.terrain[i] == 10)
            .collect();
        while let Some(i) = stack.pop() {
            for j in neighbors(config, true, i) {
                if flat.river[j] && !reached[j] {
                    reached[j] = true;
                    stack.push(j);
                }
            }
        }
        assert_eq!(reached, flat.river);
        assert!(flat.river.contains(&true));
        // The widest and the narrowest of one's own.
        for (width, height) in [(500, 40), (40, 250), (200, 100)] {
            let config = WorldConfig {
                width,
                height,
                ..config
            };
            assert!(generate_shaped(config, shape).is_ok());
        }
    }
}
