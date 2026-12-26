//! The replay of `docs/evidence/site-fertility-vectors.txt` and `site-claims-vectors.txt`: the case
//! generators of `tools/site_fertility_check.py`, draw for draw.
use super::*;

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

fn random_worth(g: &mut Lcg) -> [i32; 22] {
    let top = 1 + g.below(4);
    let rows: Vec<([i32; 3], [i8; 2])> = (0..22)
        .map(|_| {
            let yields = [g.below(top + 1), g.below(top), g.below(top)].map(|v| v as i32);
            let mut result = || {
                let other = g.below(11) as i8;
                [-2, -1, other][g.below(3) as usize]
            };
            (yields, [result(), result()])
        })
        .collect();
    std::array::from_fn(|row| worth(row % 11, rows[row].0, rows[row % 11].1))
}

/// Tile records, as the original stores them.
fn random_map(g: &mut Lcg, tiles: u32, wild: bool) -> Vec<[u8; 6]> {
    let land = 1 + g.below(6);
    (0..tiles)
        .map(|_| {
            let mut terrain = if g.below(6) >= land / 2 {
                g.below(11)
            } else {
                1 + g.below(2)
            };
            terrain |= if g.below(4) == 0 { 0x80 } else { 0 };
            terrain |= if g.below(9) == 0 { 0x40 } else { 0 };
            let mut tile = [terrain as u8, 0, 0, 0, 0, 0];
            if wild {
                for byte in &mut tile[1..] {
                    *byte = g.below(256) as u8;
                }
            } else {
                tile[3] = g.below(64) as u8;
                tile[5] = g.below(256) as u8;
            }
            tile
        })
        .collect()
}

#[test]
fn native_site_values_of_whole_maps() {
    let mut maps = 0;
    for line in include_str!("../../../../docs/evidence/site-fertility-vectors.txt")
        .lines()
        .filter(|l| !l.starts_with('#'))
    {
        let mut fields = line.split_whitespace();
        let mut g = Lcg(fields.next().unwrap().parse().unwrap());
        let width = 2 * (6 + g.below(20));
        let height = 8 + g.below(24);
        let flat = g.below(3) == 0;
        let resource_seed = g.below(65536) as u16;
        let worth = random_worth(&mut g);
        let tiles = random_map(&mut g, width / 2 * height, false);
        let map = Terrain {
            width: width as i32,
            height: height as i32,
            flat,
            resource_seed,
            tiles: &tiles.iter().map(|t| t[0]).collect::<Vec<_>>(),
            landmass: &tiles.iter().map(|t| t[3]).collect::<Vec<_>>(),
        };
        let (fertility, land) = map_fertility(&map, &worth);
        let nibbles: String = fertility.iter().map(|v| format!("{v:x}")).collect();
        assert_eq!(nibbles, fields.next().unwrap(), "{line}");
        let mut expected = vec![0i16; 256];
        for entry in fields.next().unwrap().split(',') {
            if let Some((i, n)) = entry.split_once(':') {
                expected[i.parse::<usize>().unwrap()] = n.parse().unwrap();
            }
        }
        assert_eq!(land, expected, "{line}");
        maps += 1;
    }
    assert_eq!(maps, 60);
}

fn digest(world: &WorldState, records: &[[u8; 6]]) -> u64 {
    let m = &world.map;
    let mut h = 0xcbf2_9ce4_8422_2325u64;
    for (i, r) in records.iter().enumerate() {
        let bytes = [
            r[0],
            m.improvements[i],
            (r[2] & 0x1f) | (m.site_bits[i] << 5),
            m.landmass[i],
            (m.owner[i] << 4) | m.fertility[i],
        ];
        for b in bytes {
            h = (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3);
        }
    }
    h
}

#[test]
fn native_site_claims() {
    let mut cases = [0; 3];
    for line in include_str!("../../../../docs/evidence/site-claims-vectors.txt")
        .lines()
        .filter(|l| !l.starts_with('#'))
    {
        let fields: Vec<&str> = line.split_whitespace().collect();
        let mut g = Lcg(fields[0].parse().unwrap());
        let kind = g.below(3) as usize;
        assert_eq!(["found", "work", "take"][kind], fields[1]);
        let (width, height) = (2 * (5 + g.below(8)), 6 + g.below(12));
        let y = g.below(height);
        let flat = g.below(3) == 0;
        let x = 2 * g.below(width / 2) + (y & 1);
        let (civ, tile) = (g.below(8) as u8, g.below(21));
        let records = random_map(&mut g, width / 2 * height, true);

        let mut w = crate::boot(&crate::tests_support::synthetic_save(), 1);
        w.units.clear();
        w.cities.truncate(1);
        w.game_flags = if flat { 0x8000 } else { 0 };
        w.map.stored_w = width as usize / 2;
        w.map.stored_h = height as usize;
        let byte = |k: usize| records.iter().map(move |r| r[k]);
        w.map.terrain = byte(0).map(|b| b & 0xf).collect();
        w.map.improvements = byte(1).collect();
        w.map.site_bits = byte(2).map(|b| b >> 5).collect();
        w.map.landmass = byte(3).collect();
        w.map.owner = byte(5).map(|b| b >> 4).collect();
        w.map.fertility = byte(5).map(|b| b & 0xf).collect();
        let at = (x as u16, y as u16);
        match kind {
            0 => w.claim_founded_tiles(at, civ),
            1 => {
                let offset = std::iter::once((RADIUS_DX[tile as usize], RADIUS_DY[tile as usize]));
                for i in w.map.around(flat, at, offset) {
                    // The original asks the tile's own unit bit.
                    let owned = w.map.owner[i] != 0xf;
                    let held = owned
                        && (w.map.improvements[i] & 0xc2 == 2 || w.map.improvements[i] & 1 != 0);
                    w.map.claim_worked_tile(i, civ, held);
                }
            }
            _ => w.claim_captured_tiles(at, civ),
        }
        assert_eq!(
            format!("{:016x}", digest(&w, &records)),
            fields[2],
            "{line}"
        );
        cases[kind] += 1;
    }
    assert!(cases.iter().all(|&n| n >= 1000), "{cases:?}");
}

/// The runtime's caller of the worked tiles: the city's citizens, and the units that really stand there.
#[test]
fn worked_tiles_are_claimed_and_held_ones_keep_their_owner() {
    let mut w = crate::boot(&crate::tests_support::synthetic_save(), 1);
    let (width, height) = (24u16, 16u16);
    w.map.stored_w = usize::from(width) / 2;
    w.map.stored_h = usize::from(height);
    let area = w.map.stored_w * w.map.stored_h;
    for bytes in [
        &mut w.map.site_bits,
        &mut w.map.owner,
        &mut w.map.improvements,
    ] {
        *bytes = vec![0; area];
    }
    w.units.truncate(1);
    w.cities.truncate(1);
    (w.cities[0].x, w.cities[0].y) = (0, 8);
    w.cities[0].worked = 1 << CENTRE | 1 << 1 | 1 << 2;
    let at = (w.cities[0].x, w.cities[0].y);
    let owner = (w.cities[0].owner & 0xf) as u8;
    let tiles = w.radius(at);
    assert_eq!(tiles.len(), 21, "the city's whole radius is on the map");
    let foreign = owner % 7 + 1;
    w.map.site_bits.fill(0);
    w.map.owner.fill(foreign);
    w.map.improvements.fill(1);
    w.map.improvements[tiles[CENTRE]] = 2;
    let unit = &mut w.units[0];
    unit.id = 9;
    unit.x = (at.0 + RADIUS_DX[1] as u16) % width;
    unit.y = at.1;
    w.claim_worked_tiles(0);
    let claimed: Vec<usize> = (0..21)
        .filter(|&k| w.map.site_bits[tiles[k]] == owner)
        .collect();
    assert_eq!(claimed, [1, 2, CENTRE]);
    let owned: Vec<usize> = (0..21)
        .filter(|&k| w.map.owner[tiles[k]] == owner)
        .collect();
    assert_eq!(
        owned,
        [2],
        "the city's and the unit's tiles keep their owner"
    );
}

const CAMPAIGN: &str = include_str!("../../tests/fixtures/campaign-rules.txt");

/// A new world whose land is poorer than the fixture's, on which almost every site is the best.
fn generated() -> (WorldState, Rules) {
    let mut rules = tot_kit::parse_rules(CAMPAIGN);
    for row in &mut rules.sections.get_mut("TERRAIN").unwrap().rows {
        let food: i32 = row[3].trim().parse().unwrap();
        (row[3], row[5]) = ((food / 2).to_string(), "0".into());
    }
    let world = crate::newgame::generate(Default::default(), &rules).unwrap();
    (world, rules)
}

/// A new map holds the pass over its own terrain, and nothing is claimed.
#[test]
fn a_new_map_has_the_passes_site_values() {
    let (w, rules) = generated();
    let m = &w.map;
    let tiles: Vec<u8> = (0..m.terrain.len())
        .map(|i| m.terrain[i] | if m.river[i] { RIVER } else { 0 })
        .collect();
    let map = Terrain {
        width: 2 * m.stored_w as i32,
        height: m.stored_h as i32,
        flat: false,
        resource_seed: m.resource_seed,
        tiles: &tiles,
        landmass: &m.landmass,
    };
    let (fertility, land) = map_fertility(&map, &terrain_worth(&rules));
    assert_eq!((&m.fertility, &m.fertile_land), (&fertility, &land));
    assert!(m.site_bits.iter().all(|&b| b == 0));
    let kinds: std::collections::BTreeSet<_> = fertility.iter().collect();
    assert!(kinds.len() > 4, "{kinds:?}");
    for (i, &t) in m.terrain.iter().enumerate() {
        assert_eq!(fertility[i] >= 8, matches!(t, PLAINS | GRASSLAND));
    }
    // The Settlers start on sites the original would found on.
    for u in &w.units {
        let sites = crate::site::SiteMap::from_world(&w);
        assert!(sites.quality(i32::from(u.x), i32::from(u.y)) >= 8);
    }
}

/// Foundings, worked tiles and captures reach the map through the engine's own calls.
#[test]
fn cities_claim_their_tiles_in_play() {
    let (mut w, rules) = generated();
    let (unit, civ) = (0, w.units[0].owner);
    let at = (w.units[unit].x, w.units[unit].y);
    let before = w.map.clone();
    let city = w.found_city(&rules, unit).unwrap();
    let radius = w.radius(at);
    let outer = w.map.around(false, at, OUTER.into_iter());
    for i in 0..before.terrain.len() {
        let near = radius.contains(&i) || outer.contains(&i);
        let left = before.fertility[i] & if near { 7 } else { 15 };
        assert_eq!(w.map.fertility[i], left);
        let claim = if radius.contains(&i) { civ } else { 0 };
        assert_eq!(w.map.site_bits[i], claim);
    }

    // The assignment claims what the citizens work, and nothing else.
    w.map.site_bits.fill(0);
    w.refresh_city_totals(&rules, city, false).unwrap();
    let worked = w.cities[city].worked;
    let claimed = w.map.site_bits.iter().filter(|&&b| b == civ).count();
    assert_eq!(claimed as u32, (worked & 0x1f_ffff).count_ones());

    // A city that survives its capture claims its radius for the captor.
    let captor = civ % 5 + 1;
    w.cities[city].size = 5;
    w.capture_for_incite(&rules, city, captor, 1);
    assert_eq!(w.cities[city].owner, u16::from(captor));
    assert!(radius.iter().all(|&i| w.map.site_bits[i] == captor));
}
