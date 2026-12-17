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
        let first = (0..self.units.len()).find(|&i| {
            let u = &self.units[i];
            u.id != 0 && (i32::from(u.x), i32::from(u.y)) == (x, y)
        });
        first.map_or(-1, |i| self.stack_head(i as i32))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pathfinder::tests::{list, numbers};
    use crate::unit_ai::tests::build_world;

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
            w.units = vec![proto; 16];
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
