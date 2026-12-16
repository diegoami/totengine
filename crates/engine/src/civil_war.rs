//! The civil war's helpers (#566): the central-city search `0x53b6ba` and the city transfer
//! `0x53b87a`, ported from the unpatched `civ2.bak` (`tools/central_city_check.py`, 2,000 native
//! contexts, evidence §Central city and city transfer).
//!
//! The civil war itself, `0x53b99f` (a computer civ that loses its Palace with more than four
//! cities splits in two), is not ported: it creates a new civ (`0x488499`) and sweeps tile
//! owners, units and treaties (see `AGENTS.md`, step 40). Its two helpers are used by the capture
//! dispatcher after the war to put the Palace back in the victim's most central city, and by the
//! war to hand cities over.

use crate::WorldState;

/// The start of the best sum in `0x53b6ba` (`0x7fff`): a civ whose every city is that far from
/// the rest has no central city.
const NO_CITY_SUM: i32 = 0x7fff;

impl WorldState {
    /// `0x53b6ba(civ)`: the slot of the civ's city on the surface map with the smallest summed
    /// distance (`0x566dad`) to all the civ's cities (itself counts 0), the lower slot on a tie;
    /// `None` when the civ has no city or every sum reaches `0x7fff`.
    pub fn central_city(&self, civ: u8) -> Option<usize> {
        let ours: Vec<usize> = self
            .cities
            .iter()
            .enumerate()
            .filter(|(_, c)| c.city_id != 0 && c.map_id == 0 && c.owner as u8 == civ)
            .map(|(i, _)| i)
            .collect();
        let mut best = (NO_CITY_SUM, None);
        for &i in &ours {
            let total: i32 = ours
                .iter()
                .map(|&j| {
                    crate::placement::diamond_distance(
                        2 * self.map.stored_w as i32,
                        self.game_flags & 0x8000 != 0,
                        i32::from(self.cities[i].x),
                        i32::from(self.cities[i].y),
                        i32::from(self.cities[j].x),
                        i32::from(self.cities[j].y),
                    )
                })
                .sum();
            if total < best.0 {
                best = (total, Some(i));
            }
        }
        best.1
    }

    /// `0x53b87a(city, from, to)`: the city changes owner with the civs' city counts
    /// (`0x5f6910`) and population words (`0x5f6914`, by the city's size byte read signed). The
    /// original then refreshes the tile claims (`0x57145c(x, y, to, 1, map)`), reported as
    /// `claim:x:y:to:1:0`. Nothing checks that `city` belongs to `from`.
    pub fn transfer_city_counts(&mut self, city: usize, from: u8, to: u8) -> String {
        let (f, t) = (usize::from(from & 7), usize::from(to & 7));
        let size = i16::from(self.cities[city].size as u8 as i8);
        self.city_counts[f] = self.city_counts[f].wrapping_sub(1);
        self.city_counts[t] = self.city_counts[t].wrapping_add(1);
        self.ai_state.population[f] = self.ai_state.population[f].wrapping_sub(size);
        self.ai_state.population[t] = size.wrapping_add(self.ai_state.population[t]);
        self.cities[city].owner = u16::from(to);
        let c = &self.cities[city];
        format!("claim:{}:{}:{to}:1:0", c.x, c.y)
    }
}

#[cfg(test)]
mod tests {
    const VECTORS: &str = include_str!("../../../docs/evidence/central-city-vectors.txt");

    fn list<T: std::str::FromStr>(t: &str) -> Vec<T>
    where
        T::Err: std::fmt::Debug,
    {
        t.split('+').map(|v| v.parse().unwrap()).collect()
    }

    /// `tools/central_city_check.py`: both routines on 2,000 random worlds (1,000 central-city
    /// searches, 687 of them finding a city, and 1,000 transfers).
    #[test]
    fn native_central_city_and_transfer_vectors() {
        let base = crate::boot(&crate::tests_support::synthetic_save(), 1);
        let (mut found, mut none, mut moved) = (0, 0, 0);
        for line in VECTORS.lines().filter(|l| !l.starts_with('#')) {
            let (input, output) = line.split_once(" -> ").unwrap();
            let f: Vec<&str> = input.split(' ').collect();
            let mut w = base.clone();
            w.map.stored_w = f[2].parse::<usize>().unwrap() / 2;
            w.game_flags = if f[3] == "1" { 0x8000 } else { 0 };
            let template = w.cities[0].clone();
            w.cities.clear();
            if f[4] != "-" {
                for (i, c) in f[4].split('+').enumerate() {
                    let v: Vec<i64> = c.split(':').map(|v| v.parse().unwrap()).collect();
                    let mut city = template.clone();
                    (city.x, city.y, city.owner, city.size) =
                        (v[0] as u16, v[1] as u16, v[2] as u16, v[3] as u16);
                    city.city_id = if v[4] == 1 { 1000 + i as u32 } else { 0 };
                    city.map_id = v[5] as u16;
                    w.cities.push(city);
                }
            }
            let civ: u8 = f[1].parse().unwrap();
            let counts: Vec<i16> = list(f[5]);
            let pops: Vec<i16> = list(f[6]);
            w.city_counts.copy_from_slice(&counts);
            w.ai_state.population.copy_from_slice(&pops);
            if f[0] == "central" {
                let expect: i32 = output.parse().unwrap();
                let got = w.central_city(civ).map_or(-1, |i| i as i32);
                assert_eq!(got, expect, "{line}");
                if got < 0 {
                    none += 1;
                } else {
                    found += 1;
                }
                continue;
            }
            let (city, to): (usize, u8) = (f[7].parse().unwrap(), f[8].parse().unwrap());
            if w.cities.is_empty() {
                // The probe's slot 0 is an empty record then: nothing to transfer.
                continue;
            }
            let o: Vec<&str> = output.split(' ').collect();
            let claim = w.transfer_city_counts(city, civ, to);
            assert_eq!(list::<i16>(o[0]), w.city_counts.to_vec(), "{line}");
            assert_eq!(list::<i16>(o[1]), w.ai_state.population.to_vec(), "{line}");
            assert_eq!(o[2].parse::<u16>().unwrap(), w.cities[city].owner, "{line}");
            assert_eq!(o[3], claim, "{line}");
            moved += 1;
        }
        assert!(
            found > 600 && none > 250 && moved > 900,
            "{found} {none} {moved}"
        );
    }
}
