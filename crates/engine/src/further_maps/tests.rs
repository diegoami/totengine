//! The replay of `docs/evidence/further-maps-vectors.txt`: the case generator of `tools/further_maps_check.py`, draw for draw.
use super::*;
use crate::fertility::{fertile_grounds, fertility_of, worth, Terrain};
use crate::player::fnv64;

const VECTORS: &str = include_str!("../../../../docs/evidence/further-maps-vectors.txt");

struct Lcg(u32);

impl Lcg {
    fn below(&mut self, n: u32) -> i32 {
        self.0 = self.0.wrapping_mul(1664525).wrapping_add(1013904223);
        ((self.0 >> 16) % n) as i32
    }
}

/// The rows of the installed games, numbers only.
const SHIPPED: [[i32; 18]; 6] = [
    [3, 15, 22, 18, 2, 0, 0, 0, 0, 3, 1, 50, 6, 1, 50, 0, 0, 0],
    [4, 25, 30, 0, 0, 0, 0, 0, 0, 12, 1, 50, 8, 1, 50, 3, 1, 50],
    [5, 15, 17, 25, 3, 0, 0, 0, 17, 8, 3, 50, 0, 0, 0, 0, 0, 0],
    [1, 70, 90, 3, 2, 0, 0, 0, 0, 9, 4, 30, 15, 10, 50, 0, 0, 0],
    [2, 0, 0, 38, 2, 30, 30, 60, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
    [3, 15, 30, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
];

fn recipe(row: &[i32; 18]) -> Recipe {
    Recipe {
        kind: row[0],
        numbers: std::array::from_fn(|n| row[1 + n]),
        ranges: std::array::from_fn(|r| std::array::from_fn(|n| row[9 + 3 * r + n])),
    }
}

fn first_map(g: &mut Lcg, w: i32, h: i32) -> Vec<u8> {
    let stride = w / 2;
    let mut tiles = vec![10u8; (stride * h) as usize];
    for _ in 0..6 + g.below(14) {
        let (cx, cy, r, t) = (
            g.below(w as u32),
            g.below(h as u32),
            2 + g.below(9),
            g.below(10) as u8,
        );
        let river = if g.below(4) == 0 { 0x80 } else { 0 };
        for y in (cy - r).max(0)..h.min(cy + r + 1) {
            for c in 0..stride {
                if (2 * c + (y & 1) - cx).abs() + (y - cy).abs() <= r {
                    tiles[(y * stride + c) as usize] = t | river;
                }
            }
        }
    }
    tiles
}

#[test]
fn native_further_maps() {
    let mut kinds = [0; 6];
    for line in VECTORS.lines().filter(|l| !l.starts_with('#')) {
        let words: Vec<&str> = line.split(' ').collect();
        let mut g = Lcg(words[0].parse().unwrap());
        let (width, height) = (2 * (24 + g.below(40)), 24 + g.below(50));
        let (flat, free_above) = (g.below(4) == 0, g.below(2) == 1);
        let family = 1 + g.below(2) as u8;
        let resource_seed = 1 + g.below(0x7FFF) as u16;
        let state = 1 + g.below(0x7FFFFFF) as u32;
        let [mass, climate, temperature, age] = std::array::from_fn(|_| g.below(3) - 1);
        let rows: Vec<[i32; 18]> = (0..1 + g.below(3))
            .map(|_| {
                let mut row = SHIPPED[g.below(6) as usize];
                if g.below(2) != 0 {
                    for n in &mut row[1..] {
                        *n = (*n * (1 + g.below(6)) / 4).min(127);
                    }
                }
                row
            })
            .collect();
        let closed: Vec<u16> = (0..4)
            .map(|_| match g.below(3) {
                0 => 1 << g.below(10),
                _ => 0,
            })
            .collect();
        let worths: Vec<[i32; 22]> = (0..4)
            .map(|_| {
                std::array::from_fn(|t| {
                    worth(t % 11, std::array::from_fn(|_| g.below(4)), [-1, -1])
                })
            })
            .collect();
        let first = first_map(&mut g, width, height);
        let setting = Setting {
            width,
            height,
            flat,
            resource_seed,
            mass,
            climate,
            temperature,
            age,
            free_above,
            family,
            closed: &closed,
        };
        let mut rng = CrtRand::new(state);
        let of_first = lands(width, height, flat, 0, &first);
        let (mut maps, mut ways) = (vec![first.clone()], Vec::new());
        for (n, row) in rows.iter().enumerate() {
            kinds[row[0] as usize] += 1;
            let made = make(&setting, &recipe(row), n + 1, &first, &of_first, &mut rng);
            let Made { terrain, way } = made.unwrap().unwrap();
            maps.push(terrain);
            ways.extend(way.map(|p| format!("{},{},{},0,{}", p.at.0, p.at.1, p.map, p.kind)));
        }
        let digests = maps.iter().enumerate().map(|(n, t)| {
            let of = lands(width, height, flat, n, t).of;
            let map = Terrain {
                width,
                height,
                flat,
                resource_seed,
                tiles: t,
                landmass: &of,
            };
            let fertile = fertility_of(&map, &worths[n], fertile_grounds(family, n)).0;
            format!(
                "{:016x}:{:016x}:{:016x}",
                fnv64(t),
                fnv64(&of),
                fnv64(&fertile)
            )
        });
        let ways = match ways.is_empty() {
            true => "-".into(),
            false => ways.join(";"),
        };
        let digests: Vec<String> = digests.collect();
        let ours = format!(
            "{} {:08x} {ways} {}",
            words[0],
            rng.state(),
            digests.join(" ")
        );
        let rows: Vec<i32> = rows.iter().map(|r| r[0]).collect();
        assert_eq!(ours, line, "kinds {rows:?}, {width}x{height}, flat {flat}");
    }
    assert!(kinds[1..].iter().all(|&n| n > 3), "{kinds:?}");
}

/// With all 63 numbers taken, a sea met later gets one that came free, but for the small ones (`0x494515`): no case of the
/// vectors has one of just sixteen tiles.
#[test]
fn native_further_maps_number_a_late_sea_by_its_size() {
    let (width, height) = (160, 60);
    let stride = (width / 2) as usize;
    let mut tiles = vec![2u8; stride * height as usize];
    // 63 ponds of one tile and one more, whose number 64 reads as none at all; then a sea of sixteen and one of seventeen in a row of their own each.
    for pond in 0..64 {
        tiles[(2 + 4 * (pond / 30)) * stride + 2 * (pond % 30)] = 10;
    }
    for (row, long) in [(30, 16), (40, 17)] {
        tiles[row * stride..][..long].fill(10);
    }
    let of = lands(width, height, true, 0, &tiles).of;
    assert_eq!(of[2 * stride], 63);
    assert_eq!(of[10 * stride + 2 * 3], 0);
    assert_eq!(of[30 * stride], 63);
    assert_eq!(of[40 * stride], 1);
}
