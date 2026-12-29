//! The original's search for a suitable road or railway work site between cities (`0x4ca873`).

use super::{WorkScratch, WorkSite};
use crate::movement::OCEAN_TERRAIN;
use crate::pathfinder::{PathCache, Route};
use crate::yields::{RADIUS_DX, RADIUS_DY, TRADE};
use crate::WorldState;
use tot_kit::Rules;

impl WorldState {
    /// The work scratch left by the worked-tile yields at the city's post-production refresh.
    pub(crate) fn production_work_scratch(&self, rules: &Rules, index: usize) -> WorkScratch {
        let city = &self.cities[index];
        let owner = (city.owner & 0x0f) as u8;
        let mut scratch = WorkScratch::default();
        let bridge = self.civ_has_tech(owner, 7);
        let railroad = self.civ_has_tech(owner, 67);
        for (radius, (&dx, &dy)) in RADIUS_DX.iter().zip(&RADIUS_DY).enumerate() {
            if city.worked >> radius & 1 == 0 {
                continue;
            }
            let Some((x, y)) = self.offset_tile(city.x, city.y, dx, dy) else {
                continue;
            };
            let tile = self.map.stored_index(x, y).unwrap();
            let flags = self.map.improvements[tile];
            let (x, y) = (i32::from(x), i32::from(y));
            let site = WorkSite { x, y, map: 0 };
            if flags & 0x82 == 0x80 {
                scratch.site = Some(site);
                scratch.value += 3;
                continue;
            }
            let terrain = self.map.terrain[tile];
            let river = self.map.river[tile];
            if scratch.site.is_some()
                || flags & 0xc2 == 2
                || terrain == OCEAN_TERRAIN
                || (river && !bridge)
            {
                continue;
            }
            let terrain_byte = terrain | (u8::from(self.map.special[tile]) << 6);
            let row = self.resource_row(
                rules,
                self.resource_at(terrain_byte, x, y),
                self.map.ground(tile),
            );
            let trade = rules.terrain_yield(row, TRADE).unwrap_or(0) + i32::from(river);
            if (railroad && flags & 0x20 == 0)
                || (flags & 0x10 == 0 && (terrain <= 2 || trade != 0))
            {
                scratch.site = Some(site);
            }
        }
        scratch
    }

    /// A surface-city search with the native city census and live tile unit bits.
    pub(crate) fn production_land_work_site(
        &self,
        rules: &Rules,
        index: usize,
    ) -> Option<WorkSite> {
        let source = self.cities.get(index)?;
        let owner = usize::from(source.owner & 0x0f);
        let source_at = (source.x, source.y);
        let land = self.map.stored_index(source.x, source.y)?;
        if source.city_id == 0 || source.map_id != 0 || self.map.terrain[land] == OCEAN_TERRAIN {
            return None;
        }
        let landmass = self.map.landmass[land];
        if self.ai_state.city_landmasses.get(owner)?[usize::from(landmass)] < 2 {
            return None;
        }

        let mut path = PathCache::default();
        for allow_foreign in [false, true] {
            for (slot, city) in self.cities.iter().enumerate() {
                let other = usize::from(city.owner & 0x0f);
                if slot == index || city.city_id == 0 || !city.lies_by(source.y) || other >= 8 {
                    continue;
                }
                if other != owner && !(allow_foreign && self.diplomacy[owner][other] & 0x0c != 0) {
                    continue;
                }
                let to = (city.x, city.y);
                let Some(tile) = self.map.stored_index(to.0, to.1) else {
                    continue;
                };
                if self.map.terrain[tile] == OCEAN_TERRAIN || self.map.landmass[tile] != landmass {
                    continue;
                }
                let (x, y) = (i32::from(source.x), i32::from(source.y));
                if self.half_distance((x, y), (i32::from(city.x), i32::from(city.y))) >= 23 {
                    continue;
                }
                let Some(at) =
                    self.work_site_along_route(rules, &mut path, owner as u8, source_at, to)
                else {
                    continue;
                };
                let tile = self.index(at.x, at.y)?;
                let holder = self
                    .city_owner_at(tile)
                    .or_else(|| self.unit_owner_at(tile));
                if holder.is_some_and(|civ| usize::from(civ) != owner) {
                    continue;
                }
                let claimed = usize::from(self.map.site_bits[tile]);
                if self.map.terrain[tile] != OCEAN_TERRAIN
                    && claimed != 0
                    && claimed != owner
                    && self.diplomacy[owner][claimed & 7] & 0x0c == 4
                {
                    continue;
                }
                return Some(at);
            }
        }
        None
    }

    fn work_site_along_route(
        &self,
        rules: &Rules,
        path: &mut PathCache,
        owner: u8,
        from: (u16, u16),
        to: (u16, u16),
    ) -> Option<WorkSite> {
        let mut route = Route {
            type_id: 2,
            civ: None,
            from,
            to,
            budget: 99,
            by_steps: true,
            roads_only: false,
        };
        let bridge = self.civ_has_tech(owner, 7);
        let railroad = self.civ_has_tech(owner, 67);
        for _ in 0..=50 {
            let step = self.route_search(rules, path, &route).direction;
            let (dx, dy) = *crate::movement::NEIGHBOURS.get(usize::try_from(step).ok()?)?;
            let (x, y) = self.offset_tile(route.from.0, route.from.1, dx, dy)?;
            route.from = (x, y);
            if route.from == to {
                return None;
            }
            let tile = self.map.stored_index(x, y)?;
            if self.city_owner_at(tile).is_some() {
                continue;
            }
            let improvement = self.map.improvements[tile];
            let needs_work = if improvement & 0x10 == 0 {
                !self.map.river[tile] || bridge
            } else {
                improvement & 0x20 == 0 && railroad
            };
            if needs_work {
                return Some(WorkSite {
                    x: i32::from(x),
                    y: i32::from(y),
                    map: 0,
                });
            }
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pathfinder::tests::{list, numbers};

    fn test_work_world(base: &WorldState, uniform: &[i64]) -> WorldState {
        let mut world = base.clone();
        let area = 24 * 24;
        world.map = crate::MapState {
            stored_w: 24,
            stored_h: 24,
            terrain: vec![(uniform[0] & 15) as u8; area],
            landmass: vec![uniform[3] as u8; area],
            landmass_values: vec![0; 256],
            landmass_sizes: Vec::new(),
            fertile_land: Vec::new(),
            site_bits: vec![(uniform[2] >> 5) as u8; area],
            fertility: vec![0; area],
            special: vec![uniform[0] & 0x40 != 0; area],
            river: vec![uniform[0] & 0x80 != 0; area],
            road: vec![uniform[1] & 0x10 != 0; area],
            rail: vec![uniform[1] & 0x20 != 0; area],
            improvements: vec![uniform[1] as u8; area],
            visible: vec![0xff; area],
            known_improvements: std::array::from_fn(|_| vec![0; area]),
            owner: vec![(uniform[4] >> 4) as u8; area],
            resource_seed: 0,
            huts_enabled: false,
            other_seeds: Vec::new(),
        };
        world
    }

    #[test]
    fn native_e6_worked_tiles_supply_the_city_work_scratch() {
        let mut rules = crate::pathfinder::tests::rules(&[]);
        let terrain = &mut rules.sections.get_mut("TERRAIN").unwrap().rows;
        for (i, row) in terrain.iter_mut().take(11).enumerate() {
            row[5] = (i % 3).to_string();
        }
        let base = crate::boot(&crate::tests_support::synthetic_save(), 1);
        let mut count = 0;
        let mut found = 0;
        let mut pollution = 0;
        for line in include_str!("../../../../../docs/evidence/ai-work-scratch-vectors.txt")
            .lines()
            .filter(|line| !line.starts_with('#') && !line.is_empty())
        {
            let fields: Vec<&str> = line.split_whitespace().collect();
            let mut world = test_work_world(&base, &[0x42, 0, 0, 1, 0xf0]);
            let owner = fields[1].parse::<usize>().unwrap();
            world.techs = [[0; 32]; 8];
            if fields[2] != "-" {
                for advance in numbers(fields[2]) {
                    world.techs[owner][advance as usize / 8] |= 1 << (advance % 8);
                }
            }
            world.cities[0].x = 16;
            world.cities[0].y = 12;
            world.cities[0].owner = owner as u16;
            world.cities[0].worked = 0;
            for record in list(fields[3]) {
                let a = numbers(record);
                let radius = a[0] as usize;
                world.cities[0].worked |= 1 << radius;
                let at = world
                    .offset_tile(16, 12, RADIUS_DX[radius], RADIUS_DY[radius])
                    .unwrap();
                let tile = world.map.stored_index(at.0, at.1).unwrap();
                world.map.terrain[tile] = (a[1] & 15) as u8;
                world.map.special[tile] = a[1] & 0x40 != 0;
                world.map.river[tile] = a[1] & 0x80 != 0;
                world.map.improvements[tile] = a[2] as u8;
            }
            let outcome = numbers(fields[5]);
            let expected = WorkScratch {
                value: outcome[0] as i32,
                site: (outcome.len() == 4).then(|| WorkSite {
                    x: outcome[1] as i32,
                    y: outcome[2] as i32,
                    map: outcome[3] as i32,
                }),
            };
            assert_eq!(world.production_work_scratch(&rules, 0), expected, "{line}");
            count += 1;
            found += usize::from(expected.site.is_some());
            pollution += usize::from(expected.value != 0);
        }
        assert_eq!((count, found, pollution), (2000, 1784, 846));
    }

    #[test]
    fn native_e6_land_work_sites() {
        let rules = crate::pathfinder::tests::rules(&[]);
        let base = crate::boot(&crate::tests_support::synthetic_save(), 1);
        let mut count = 0;
        let mut found = 0;
        for line in include_str!("../../../../../docs/evidence/ai-work-site-vectors.txt")
            .lines()
            .filter(|line| !line.starts_with('#') && !line.is_empty())
        {
            let fields: Vec<&str> = line.split_whitespace().collect();
            let inputs = numbers(fields[2]);
            let owner = inputs[1] as usize;
            let other = inputs[2] as usize;
            let tiles = list(fields[5]);
            let uniform = numbers(tiles[0]);
            let mut world = test_work_world(&base, &uniform);
            for patch in &tiles[1..] {
                let patch = numbers(patch);
                let i = patch[0] as usize;
                world.map.terrain[i] = (patch[1] & 15) as u8;
                world.map.river[i] = patch[1] & 0x80 != 0;
                world.map.improvements[i] = patch[2] as u8;
                world.map.road[i] = patch[2] & 0x10 != 0;
                world.map.rail[i] = patch[2] & 0x20 != 0;
                world.map.site_bits[i] = (patch[3] >> 5) as u8;
                world.map.landmass[i] = patch[4] as u8;
                world.map.owner[i] = (patch[5] >> 4) as u8;
            }
            world.game_flags = if inputs[0] != 0 { 0x8000 } else { 0 };
            world.diplomacy = [[0; 8]; 8];
            world.diplomacy[owner][other] = inputs[3] as u32;
            world.ai_state.city_landmasses[owner][1] = inputs[4] as u8;
            world.techs = [[0; 32]; 8];
            if fields[3] != "-" {
                for advance in numbers(fields[3]) {
                    world.techs[owner][advance as usize / 8] |= 1 << (advance % 8);
                }
            }
            world.cities = list(fields[4])
                .into_iter()
                .enumerate()
                .map(|(slot, f)| {
                    let a = numbers(f);
                    crate::City {
                        x: a[0] as u16,
                        y: a[1] as u16,
                        owner: a[2] as u16,
                        map_id: 0,
                        city_id: 100 + slot as u32,
                        ..base.cities[0].clone()
                    }
                })
                .collect();
            world.units.clear();
            let expected = (fields[7] != "-").then(|| {
                let a = numbers(fields[7]);
                WorkSite {
                    x: a[0] as i32,
                    y: a[1] as i32,
                    map: a[2] as i32,
                }
            });
            assert_eq!(
                world.production_land_work_site(&rules, 0),
                expected,
                "{} {}",
                fields[0],
                fields[1]
            );
            count += 1;
            found += usize::from(expected.is_some());
        }
        assert_eq!(count, 2000);
        assert!(found > 500, "only {found} positive sites");
    }
}
