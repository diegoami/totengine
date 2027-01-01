//! Three small helpers of the original AI's ferrying blocks (#114): `0x435ca5`, `0x50cd73` and
//! `0x5691ed`, from the unpatched `civ2.bak` routines executed by `tools/ferry_helpers_check.py`
//! (`docs/evidence/ferry-helpers*`, evidence README §Ferrying helpers).
//!
//! * `0x435ca5(city, other)` ([`WorldState::cities_share_water`]): whether `other` touches a body of
//!   water (`0x4358f8`, [`WorldState::touches_water`]) that is the landmass number of an ocean
//!   neighbour of `city`.
//! * `0x50cd73(civ, landmass)` ([`landmass_city_weight`]): a weight of the civ's city count `n` on the
//!   landmass (the byte `0x5f6e70[civ][landmass]`, which the engine does not model: an input): 3 for each of
//!   the first five cities, 2 for each of the next five, 1 for each of the next five.
//! * `0x5691ed(x, y, map)` ([`WorldState::unit_head_at`]): the head of the stack of the first unit (lowest
//!   slot) on the tile, -1 for none; when the global `0x5de648` is set a tile whose flag byte says it holds
//!   no unit answers -1 at once.

use crate::site::SiteMap;
use crate::WorldState;

/// `0x50cd73`'s weight of `n` cities on one landmass.
pub fn landmass_city_weight(n: u8) -> i32 {
    let (mut n, mut k, mut total) = (i32::from(n), 3, 0);
    loop {
        let t = n.min(5);
        n -= t;
        total += k * t;
        k -= 1;
        if n == 0 || k <= 0 {
            return total;
        }
    }
}

impl WorldState {
    /// `0x435ca5(city, other)`: see the module documentation.
    pub fn cities_share_water(&self, city: usize, other: usize) -> bool {
        self.city_waters(city)
            .into_iter()
            .any(|body| self.touches_water(other, body))
    }

    /// `0x5691ed(x, y, 0)`: see the module documentation; `fast` is the global `0x5de648`.
    pub fn unit_head_at(&self, x: i32, y: i32, fast: bool) -> i32 {
        if fast && SiteMap::from_world(self).unit_owner(x, y, 0) < 0 {
            return -1;
        }
        let (Ok(x), Ok(y)) = (u16::try_from(x), u16::try_from(y)) else {
            return -1;
        };
        let first = self.units.on(x, y).first().copied();
        first.map_or(-1, |i| self.stack_head(i as i32))
    }
}

/// The result and the two optional outputs of `0x4359f9`.
#[derive(Debug, Default, PartialEq, Eq)]
pub(crate) struct CoastalWater {
    pub last_region: u8,
    pub widest_size: i16,
    pub end_direction: usize,
}

impl WorldState {
    /// `0x56af1f` leaves the first rival at the site beside a unit or city.
    /// The caller projects the occupied-tile flags when it asks about live play.
    pub(crate) fn ferry_site_rival(&self, x: u16, y: u16, civ: u8) -> Option<u8> {
        let at = self.map.stored_index(x, y)?;
        let mut ocean = self.map.terrain[at] == crate::movement::OCEAN_TERRAIN;
        let in_city = self.city_owner_at(at).is_some();
        for (dx, dy) in crate::movement::NEIGHBOURS {
            let Some((nx, ny)) = self.offset_tile(x, y, dx, dy) else {
                continue;
            };
            let i = self.map.stored_index(nx, ny).expect("an adjacent map tile");
            let neighbour_ocean = if in_city {
                ocean
            } else {
                self.map.terrain[i] == crate::movement::OCEAN_TERRAIN
            };
            let city = self.city_owner_at(i);
            if city.is_some() {
                ocean = neighbour_ocean;
            }
            if let Some(owner) = city.or_else(|| self.unit_owner_at(i)) {
                if owner != civ
                    && ocean == neighbour_ocean
                    && self.diplomacy[usize::from(civ & 7)][usize::from(owner & 7)] & 8 == 0
                {
                    return Some(owner);
                }
            }
        }
        None
    }

    /// `0x4359f9` skips directions after a water tile. The return is the last
    /// region it saw, while the size output records the maximum it found.
    pub(crate) fn coastal_water(&self, city: usize) -> CoastalWater {
        use crate::movement::{NEIGHBOURS, OCEAN_TERRAIN};

        let mut result = CoastalWater::default();
        let Some(city) = self
            .cities
            .get(city)
            .filter(|c| c.city_id != 0 && c.map_id == 0)
        else {
            return result;
        };
        let mut dir = 0;
        while let Some(&(dx, dy)) = NEIGHBOURS.get(dir) {
            if let Some((nx, ny)) = self.offset_tile(city.x, city.y, dx, dy) {
                let tile = self.map.stored_index(nx, ny).expect("an adjacent map tile");
                if self.map.terrain[tile] == OCEAN_TERRAIN {
                    let region = self.map.landmass[tile];
                    let size = if region == 255 {
                        1
                    } else {
                        self.map
                            .landmass_values
                            .get(usize::from(region))
                            .copied()
                            .unwrap_or(0)
                    };
                    result.last_region = region;
                    result.widest_size = result.widest_size.max(size);
                    dir += 2 - (dir & 1);
                }
            }
            dir += 1;
        }
        result.end_direction = dir;
        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pathfinder::tests::{list, numbers};
    use crate::unit_ai::tests::build_world;

    #[test]
    fn native_ship_support_vectors() {
        use crate::ai_ferry::ring::tests::ring_world;
        use crate::movement::NEIGHBOURS;

        let booted = crate::boot(&crate::tests_support::synthetic_save(), 1);
        let treaties = ["0"; 64].join(",");
        let base = ring_world(
            &booted,
            "0,0,1,0,3,-",
            "0,0,1,0,0,0,0,255",
            "00f201",
            &treaties,
        );
        let corpus = include_str!("../../../docs/evidence/ai-ship-support-vectors.txt");
        let mut count = 0;
        let mut positive = 0;
        for (index, row) in corpus.lines().skip(1).enumerate() {
            let [at, cells, words, regions, _, site, water]: [&str; 7] = row
                .split_whitespace()
                .collect::<Vec<_>>()
                .try_into()
                .unwrap();
            let [x, y, civ]: [i32; 3] = at
                .split(',')
                .map(|s| s.parse().unwrap())
                .collect::<Vec<_>>()
                .try_into()
                .unwrap();
            let (x, y, civ) = (x as u16, y as u16, civ as u8);
            let mut world = base.clone();
            (world.cities[1].x, world.cities[1].y) = (x, y);
            for (record, at) in cells.split(',').zip(
                std::iter::once(Some((x, y)))
                    .chain(NEIGHBOURS.map(|(dx, dy)| world.offset_tile(x, y, dx, dy))),
            ) {
                let Some((tx, ty)) = at else {
                    assert_eq!(record, "-", "case {index}");
                    continue;
                };
                let tile = world.map.stored_index(tx, ty).unwrap();
                let hex = |field: &str| u8::from_str_radix(field, 16).unwrap();
                world.map.terrain[tile] = hex(&record[..1]);
                world.map.improvements[tile] = hex(&record[1..2]);
                world.map.landmass[tile] = hex(&record[2..4]);
                world.map.owner[tile] = hex(&record[4..]);
            }
            for (dst, value) in world.diplomacy[usize::from(civ)]
                .iter_mut()
                .zip(words.split(','))
            {
                *dst = value.parse().unwrap();
            }
            for entry in regions.split(',') {
                let (region, size) = entry.split_once(':').unwrap();
                world.map.landmass_values[region.parse::<usize>().unwrap()] = size.parse().unwrap();
            }
            let result = world.ferry_site_rival(x, y, civ);
            let encoded = format!(
                "{},{}",
                u8::from(result.is_some()),
                result.map_or(-1, i32::from)
            );
            assert_eq!(encoded, site, "case {index}");
            positive += usize::from(result.is_some());
            let coastal = world.coastal_water(1);
            assert_eq!(
                format!(
                    "{},{},{}",
                    coastal.last_region, coastal.widest_size, coastal.end_direction
                ),
                water,
                "case {index}"
            );
            count += 1;
        }
        assert_eq!((count, positive), (2_000, 1_043));
    }

    #[test]
    fn native_ferry_helper_vectors() {
        let base = crate::boot(&crate::tests_support::synthetic_save(), 1);
        let (mut shares, mut heads) = (0usize, 0usize);
        for line in include_str!("../../../docs/evidence/ferry-helpers-vectors.txt")
            .lines()
            .filter(|l| !l.starts_with('#') && !l.is_empty())
        {
            let f: Vec<&str> = line.split_whitespace().collect();
            assert_eq!(f.len(), 8, "{}", &line[..60]);
            let units: Vec<Vec<i64>> = list(f[0]).iter().map(|u| numbers(u)).collect();
            let first = units[0][0] as usize;
            let mut w = build_world(&base, f[2], f[1], f[0], first, 0, 0xFF, 0, 0, false);
            for (i, t) in f[2].split(',').enumerate() {
                w.map.landmass[i] = u8::from_str_radix(&t[4..6], 16).unwrap();
            }
            // Unused slots are zeroed records, standing at (0, 0).
            let mut proto = w.units[first].clone();
            (proto.id, proto.x, proto.y) = (0, 0, 0);
            w.units = vec![proto; 16].into();
            for u in &units {
                let s = &mut w.units[u[0] as usize];
                (s.id, s.type_id, s.owner) = (100 + u[0] as u32, u[1] as u8, u[2] as u8);
                (s.x, s.y) = (u[3] as u16, u[4] as u16);
            }
            // The stacks, from the native links.
            let links: Vec<Vec<i64>> = f[3]
                .split('+')
                .map(|l| l.split(':').map(|v| v.parse().unwrap()).collect())
                .collect();
            for l in links.iter().filter(|l| l[1] == -1) {
                let (mut at, mut pos) = (l[0], 0u16);
                while at >= 0 {
                    w.units[at as usize].stack_pos = pos;
                    pos += 1;
                    at = links.iter().find(|x| x[0] == at).map_or(-1, |x| x[2]);
                }
            }
            for p in f[5].split('+').filter(|p| *p != "-") {
                let v: Vec<i64> = p.split(':').map(|v| v.parse().unwrap()).collect();
                assert_eq!(
                    i64::from(w.cities_share_water(v[0] as usize, v[1] as usize)),
                    v[2],
                    "share {p}\n{}",
                    &line[..60]
                );
                shares += 1;
            }
            for p in f[6].split('+') {
                let v: Vec<i64> = p.split(':').map(|v| v.parse().unwrap()).collect();
                assert_eq!(
                    i64::from(landmass_city_weight(v[2] as u8)),
                    v[3],
                    "weight {p}"
                );
            }
            for p in f[7].split('+') {
                let v: Vec<i64> = p.split(':').map(|v| v.parse().unwrap()).collect();
                assert_eq!(
                    i64::from(w.unit_head_at(v[0] as i32, v[1] as i32, v[2] != 0)),
                    v[3],
                    "head {p}\n{}",
                    &line[..60]
                );
                heads += usize::from(v[3] >= 0);
            }
        }
        eprintln!("shares {shares} heads {heads}");
    }
}
