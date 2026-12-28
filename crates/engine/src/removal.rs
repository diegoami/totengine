//! Surface city destruction (`0x43456d`), for the retained engine state.
//! Civilization elimination and sea-transport cargo removal are separate.
use crate::fertility::OUTER;
use crate::WorldState;
use tot_kit::Rules;

pub(crate) fn remove_route(city: &mut crate::City, slot: usize) {
    for k in slot..city.route_count as usize - 1 {
        city.route_partners[k] = city.route_partners[k + 1];
        city.route_commodities[k] = city.route_commodities[k + 1];
    }
    city.route_count -= 1;
    city.flags |= crate::founding::CITY_REFRESH;
}

impl WorldState {
    /// Remove one land unit, retaining its dead slot and clearing a now-empty
    /// surface unit marker. Stack order is represented by `stack_pos` here.
    pub(crate) fn remove_land_unit(&mut self, index: usize) {
        let Some(unit) = self.units.get(index).filter(|u| u.id != 0) else {
            return;
        };
        let (x, y, pos) = (unit.x, unit.y, unit.stack_pos);
        self.units[index].id = 0;
        for u in self
            .units
            .iter_mut()
            .filter(|u| u.id != 0 && (u.x, u.y) == (x, y) && u.stack_pos > pos)
        {
            u.stack_pos -= 1;
        }
        if !self.units.iter().any(|u| u.id != 0 && (u.x, u.y) == (x, y)) {
            if let Some(tile) = self.map.stored_index(x, y) {
                self.map.improvements[tile] &= !1;
            }
        }
    }

    pub(crate) fn displace_city_units(&mut self, rules: &Rules, index: usize, owner: Option<u8>) {
        for k in (0..self.units.len()).rev() {
            let unit = &self.units[k];
            if unit.id == 0 || unit.home as usize != index || owner.is_some_and(|c| c != unit.owner)
            {
                continue;
            }
            if unit.type_id == 9 {
                self.units[k].home = crate::NO_HOME;
                continue;
            }
            if self.human_mask & (1 << unit.owner) == 0 {
                let other = self.cities.iter().position(|c| {
                    c.city_id != 0 && c.map_id == 0 && (c.x, c.y) == (unit.x, unit.y)
                });
                if let Some(other) = other.filter(|&c| c != index) {
                    let defenders = self
                        .units
                        .iter()
                        .filter(|u| {
                            // The original counts the unit's own stack (`0x56b92f`), and a stack
                            // holds one owner's units (`engine::unit_place`).
                            u.id != 0
                                && (u.x, u.y) == (unit.x, unit.y)
                                && u.owner == unit.owner
                                && rules.unit_role(u.type_id as usize) == Some(1)
                        })
                        .count();
                    if rules.unit_role(unit.type_id as usize) == Some(1) && defenders == 1 {
                        self.units[k].home = other as u16;
                        continue;
                    }
                    self.cities[other].flags |= 0x20;
                }
            }
            self.remove_land_unit(k);
        }
    }

    /// Surface city record, homed units, incoming routes, wonders and nearby
    /// fertility/site invalidation. Interior dead slots remain available for
    /// reuse; deleting the last slot reduces the native extent by exactly one.
    pub fn destroy_surface_city(&mut self, rules: &Rules, index: usize) -> bool {
        let stands = |w: &Self| {
            let city = w.cities.get(index);
            city.is_some_and(|c| c.city_id != 0 && c.map_id == 0)
        };
        if !stands(self) {
            return false;
        }
        // `0x4348f8`; not for the cities of a civ that is wiped out, which the original takes by another way.
        self.tell_scripts(crate::scripts::Hook::CityDestroyed { city: index });
        if !stands(self) {
            return true;
        }
        let city = &self.cities[index];
        let owner = (city.owner & 15) as u8;
        self.remove_production_queue(owner, city.building);
        self.city_counts[owner as usize] = self.city_counts[owner as usize].wrapping_sub(1);
        self.displace_city_units(rules, index, None);
        self.erase_city(index);
        true
    }

    /// What is left of a city's removal once its units are seen to: the record, incoming routes, wonders, the tile and
    /// the land around.
    fn erase_city(&mut self, index: usize) {
        let city = &self.cities[index];
        let (x, y, owner) = (city.x, city.y, (city.owner & 15) as u8);
        self.cities[index].city_id = 0;
        self.city_news
            .push(crate::events::CityNews::Destroyed { slot: index, owner });
        for city in self.cities.iter_mut().filter(|c| c.city_id != 0) {
            for slot in (0..city.route_count.clamp(0, 3) as usize).rev() {
                if city.route_partners[slot] == index as i16 {
                    remove_route(city, slot);
                }
            }
        }
        for wonder in self.wonders.iter_mut().filter(|w| **w == index as i16) {
            *wonder = -2;
        }
        if let Some(i) = self.map.stored_index(x, y) {
            self.map.improvements[i] &= !2;
        }
        let mut near = 0;
        for (k, i) in self.tiles_around(x, y) {
            if self.map.terrain[i] == crate::movement::OCEAN_TERRAIN {
                continue;
            }
            self.map.fertility[i] |= 8;
            if k < 21 && self.map.site_bits[i] == owner {
                self.map.site_bits[i] = 0;
            }
            if k < 21 {
                near |= self.holder_at(i).map_or(0, |civ| 1 << civ) & !1 & !(1 << owner);
            }
        }
        // The units that stood in the city are noticed by all who were in its reach (`0x434b48..0x434ba8`).
        for unit in self.tile_stack(x, y) {
            self.set_noticed(unit, self.noticed_by(unit) | near);
        }
        if index + 1 == self.cities.len() {
            self.cities.pop();
        }
    }

    /// The 45 places around a tile (`0x5d1620`, `0x5d1650`) that are on the map, with their numbers; the first 21 are a
    /// city's.
    fn tiles_around(&self, x: u16, y: u16) -> Vec<(usize, usize)> {
        let (x, y) = (i32::from(x), i32::from(y));
        let width = (2 * self.map.stored_w) as i32;
        let mut tiles = Vec::with_capacity(45);
        for (k, (dx, dy)) in crate::yields::RADIUS_DX
            .into_iter()
            .zip(crate::yields::RADIUS_DY)
            .chain(OUTER)
            .enumerate()
        {
            let tx = if self.game_flags & 0x8000 != 0 {
                x + dx
            } else {
                (x + dx).rem_euclid(width.max(1))
            };
            let ty = y + dy;
            if tx < 0 || ty < 0 {
                continue;
            }
            if let Some(i) = self.map.stored_index(tx as u16, ty as u16) {
                tiles.push((k, i));
            }
        }
        tiles
    }

    /// `0x4bc2d3(civ, 1, ..)`: a civilization is wiped out, with its units and cities. What the original does to the
    /// spaceship and to the windows has no counterpart; the new tribe or the person's defeat follows in
    /// [`crate::player::Game::check_endings`], as when a civ falls in war.
    ///
    /// At the end the original goes through all city slots left, the empty ones too, and enters the *fallen* civ around
    /// each as the one that has the land (`0x4bcc14`), with fertility bit 8 off; so the land around everybody else's
    /// cities counts as its.
    pub(crate) fn wipe_out(&mut self, civ: u8) {
        let own = |u: &crate::Unit| u.id != 0 && u.owner == civ;
        let units: Vec<usize> = (0..self.units.len())
            .filter(|&i| own(&self.units[i]))
            .collect();
        // From the first unit on that does not stand alone, the original no longer clears a tile's mark (`0x4bc6fe`: the
        // flag `-0x28` is never reset), so marks without a unit stay behind.
        let mut stacked = false;
        for unit in units {
            let (x, y) = (self.units[unit].x, self.units[unit].y);
            stacked |= self.tile_stack(x, y).len() > 1;
            let tile = self.map.stored_index(x, y);
            let mark = tile.map_or(0, |i| self.map.improvements[i] & 1);
            self.remove_land_unit(unit);
            if let Some(i) = tile.filter(|_| stacked) {
                self.map.improvements[i] |= mark;
            }
        }
        let mut slot = 0;
        while slot < self.cities.len() {
            let city = &self.cities[slot];
            if city.city_id != 0 && city.map_id == 0 && (city.owner & 15) as u8 == civ {
                let count = &mut self.city_counts[usize::from(civ)];
                *count = count.wrapping_sub(1);
                self.erase_city(slot);
            }
            slot += 1;
        }
        for slot in 0..self.cities.len() {
            let (x, y) = (self.cities[slot].x, self.cities[slot].y);
            for (k, i) in self.tiles_around(x, y) {
                self.map.fertility[i] &= 7;
                if k < 21 {
                    self.map.site_bits[i] = civ;
                }
            }
        }
        self.ai_state.alive_mask &= !(1 << civ);
        crate::restart::hide_map(self, civ);
    }
}

#[cfg(test)]
mod wipe_out_tests {
    fn fnv(data: &[u8]) -> u64 {
        data.iter().fold(0xcbf2_9ce4_8422_2325, |h, &b| {
            (h ^ u64::from(b)).wrapping_mul(0x100_0000_01b3)
        })
    }

    /// `tools/destroy_civ_check.py`: every living civ of installed worlds, wiped out by the original's `0x4bc2d3`. Self-skips
    /// without CIVTOT_HOME.
    #[test]
    fn native_civs_wiped_out() {
        let Ok(home) = std::env::var("CIVTOT_HOME") else {
            eprintln!("skipping: CIVTOT_HOME unset");
            return;
        };
        let vectors = include_str!("../../../docs/evidence/destroy-civ-vectors.txt");
        let (mut civs, mut worlds) = (0, std::collections::BTreeMap::new());
        for line in vectors.lines().filter(|l| !l.starts_with('#')) {
            let f: Vec<&str> = line.split('|').collect();
            let base = worlds.entry(f[0].to_string()).or_insert_with(|| {
                let bytes = std::fs::read(std::path::Path::new(&home).join(f[0])).unwrap();
                crate::boot(&tot_kit::parse_sav(&bytes).unwrap(), 1)
            });
            let mut w = base.clone();
            let civ: u8 = f[1].parse().unwrap();
            w.wipe_out(civ);
            let list = |v: Vec<i64>| v.iter().map(i64::to_string).collect::<Vec<_>>().join(" ");
            let live = |ids: &mut dyn Iterator<Item = u32>| -> Vec<i64> {
                (ids.zip(0..))
                    .filter(|(id, _)| *id != 0)
                    .map(|(_, i)| i)
                    .collect()
            };
            let hash = |v: Vec<i64>| format!("{} {:016x}", v.len(), fnv(list(v).as_bytes()));
            let at = |what: &str| format!("{} civ {civ}: {what}", f[0]);
            let counts = w.city_counts.iter().map(|&n| i64::from(n)).collect();
            assert_eq!(list(counts), f[2], "{}", at("cities of each civ"));
            assert_eq!(
                hash(live(&mut w.cities.iter().map(|c| c.city_id))),
                f[3],
                "{}",
                at("cities")
            );
            assert_eq!(
                hash(live(&mut w.units.iter().map(|u| u.id))),
                f[4],
                "{}",
                at("units")
            );
            let wonders = w.wonders.iter().map(|&n| i64::from(n)).collect();
            assert_eq!(list(wonders), f[5], "{}", at("wonders"));
            let routes = (w.cities.iter().filter(|c| c.city_id != 0))
                .map(|c| i64::from(c.route_count))
                .collect();
            assert_eq!(hash(routes), f[6], "{}", at("routes"));
            for (bytes, want, what) in [
                (&w.map.site_bits, f[7], "whose land"),
                (&w.map.visible, f[8], "seen by"),
            ] {
                assert_eq!(format!("{:016x}", fnv(bytes)), want, "{}", at(what));
            }
            let marks: Vec<u8> = w.map.improvements.iter().map(|i| i & 3).collect();
            assert_eq!(
                format!("{:016x}", fnv(&marks)),
                f[9],
                "{}",
                at("units and cities on the map")
            );
            assert_eq!(
                format!("{:016x}", fnv(&w.map.fertility)),
                f[10],
                "{}",
                at("fertility")
            );
            assert_eq!(w.ai_state.alive_mask.to_string(), f[11], "{}", at("alive"));
            civs += 1;
        }
        assert!(civs > 20, "{civs}");
    }
}

#[cfg(test)]
mod dispatcher_tests {
    //! `displace_city_units` against the native-verified unit pass of the capture dispatcher
    //! (`capture_units`, `tools/capture_units_check.py`) on random worlds: the engine's version of the
    //! pass must leave every unit's home and life and every city's flag word as the kernel does.
    use crate::capture_units::{capture_units, CapCity, CapUnit, UnitInputs};
    use crate::site::SiteMap;

    struct Lcg(u32);

    impl Lcg {
        fn below(&mut self, n: u32) -> u32 {
            self.0 = self.0.wrapping_mul(1664525).wrapping_add(1013904223);
            (self.0 >> 16) % n
        }
    }

    const CITIES: u32 = 0x5fd150;
    const UNITS: u32 = 0x607c58;

    #[test]
    fn the_engines_unit_pass_follows_the_dispatchers() {
        let rules = tot_kit::parse_rules(include_str!("../tests/fixtures/campaign-rules.txt"));
        let base = crate::boot(&crate::tests_support::synthetic_save(), 1);
        let unit_t = base.units[0].clone();
        let city_t = base.cities[0].clone();
        let (victim, other, captor) = (2u8, 3u8, 1u8);
        let city_tiles = [(2u16, 2u16), (4, 2), (6, 2)];
        let plain_tiles = [(3u16, 1u16), (5, 1), (4, 0)];
        let (mut cases, mut deleted, mut rehomed, mut flagged) = (0, 0, 0, 0);
        for seed in 0..600u32 {
            let mut g = Lcg(seed * 7 + 1);
            let mut w = base.clone();
            let human = g.below(4) == 0;
            w.human_mask = if human { 1 << victim } else { 0 };
            w.cities = city_tiles
                .iter()
                .enumerate()
                .map(|(k, &(x, y))| {
                    let mut c = city_t.clone();
                    c.city_id = 100 + k as u32;
                    c.map_id = 0;
                    c.owner = u16::from([victim, other, victim][k]);
                    (c.x, c.y) = (x, y);
                    c.flags = 0;
                    c
                })
                .collect();
            for (k, &(x, y)) in city_tiles.iter().enumerate() {
                let t = w.map.stored_index(x, y).unwrap();
                w.map.improvements[t] = 2;
                w.map.owner[t] = [victim, other, victim][k];
            }
            for &(x, y) in &plain_tiles {
                let t = w.map.stored_index(x, y).unwrap();
                w.map.improvements[t] = 0;
            }
            let tiles: Vec<(u16, u16)> = city_tiles.iter().chain(&plain_tiles).copied().collect();
            let mut units = Vec::new();
            let mut homed_defenders = std::collections::BTreeSet::new();
            for k in 0..8 {
                let (x, y) = tiles[g.below(6) as usize];
                let owner = if g.below(3) == 0 { other } else { victim };
                let kind = [0u8, 1, 2, 2, 2, 9, 3][g.below(7) as usize];
                let home = [0u8, 1, 2, 255, 0, 0][g.below(6) as usize];
                let role = rules.unit_role(usize::from(kind)).unwrap_or(0);
                // One homed defender to a stack (the kernel's model leaves a deleted unit linked).
                if role == 1 && home == 0 && !homed_defenders.insert((x, y, owner)) {
                    continue;
                }
                let mut u = unit_t.clone();
                u.id = 500 + k;
                (u.x, u.y, u.owner, u.type_id, u.home) =
                    (x, y, owner, kind, crate::home_of_byte(home));
                units.push(u);
            }
            // Stack positions per tile in slot order.
            for i in 0..units.len() {
                let pos = units[..i]
                    .iter()
                    .filter(|o| (o.x, o.y) == (units[i].x, units[i].y))
                    .count();
                units[i].stack_pos = pos as u16;
            }
            w.units = units;
            // The kernel's world: stacks are chains of one owner's units on a tile.
            let n = w.units.len();
            let mut cu: Vec<CapUnit> = w
                .units
                .iter()
                .map(|u| CapUnit {
                    x: i32::from(u.x),
                    y: i32::from(u.y),
                    map: 0,
                    owner: u.owner as i8,
                    kind: u.type_id,
                    home: u.home as u8,
                    live: true,
                    prev: -1,
                    next: -1,
                })
                .collect();
            for a in 0..n {
                if let Some(b) = (a + 1..n)
                    .find(|&b| (cu[a].x, cu[a].y, cu[a].owner) == (cu[b].x, cu[b].y, cu[b].owner))
                {
                    cu[a].next = b as i16;
                    cu[b].prev = a as i16;
                }
            }
            let mut domains = [0i8; 16];
            for (t, d) in domains.iter_mut().enumerate() {
                *d = rules.unit_role(t).unwrap_or(0) as i8;
            }
            let inputs = UnitInputs {
                city: 0,
                captor: usize::from(captor),
                victim: usize::from(victim),
                humans: w.human_mask,
                option_a: 0,
                option_b: 0,
                domains,
                cities: w
                    .cities
                    .iter()
                    .map(|c| CapCity {
                        x: i32::from(c.x),
                        y: i32::from(c.y),
                        map: 0,
                        live: true,
                        flags: 0,
                    })
                    .collect(),
                units: cu,
            };
            let kernel = capture_units(&inputs, &SiteMap::from_world(&w));
            w.displace_city_units(&rules, 0, Some(victim));
            for (i, u) in w.units.iter().enumerate() {
                let live_at = UNITS + 40 * i as u32 + 0x1e;
                let dead = (0..4).all(|k| kernel.writes.get(&(live_at + k)) == Some(&0));
                assert_eq!(u.id == 0, dead, "seed {seed}: unit {i} life");
                if u.id != 0 {
                    let home = kernel
                        .writes
                        .get(&(UNITS + 40 * i as u32 + 0x12))
                        .copied()
                        .unwrap_or(inputs.units[i].home);
                    let home = crate::home_of_byte(home);
                    assert_eq!(u.home, home, "seed {seed}: unit {i} home");
                    rehomed +=
                        usize::from(u.home as u8 != inputs.units[i].home && home != crate::NO_HOME);
                } else {
                    deleted += 1;
                }
            }
            for (c, city) in w.cities.iter().enumerate() {
                let at = CITIES + 92 * c as u32 + 6;
                let flags = u32::from_le_bytes(std::array::from_fn(|k| {
                    kernel.writes.get(&(at + k as u32)).copied().unwrap_or(0)
                }));
                assert_eq!(city.flags, flags, "seed {seed}: city {c} flags");
                flagged += usize::from(flags & 0x20 != 0);
            }
            cases += 1;
        }
        assert!(
            cases == 600 && deleted > 300 && rehomed > 20 && flagged > 100,
            "{cases} {deleted} {rehomed} {flagged}"
        );
    }
}
