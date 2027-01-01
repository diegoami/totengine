//! The original's G command: a list of cities to Go To (#623).
//!
//! Native-verified (`tools/goto_check.py`, `docs/evidence/goto-vectors.txt`,
//! evidence §Go To): the Orders > Go To command and the **G** key call
//! `0x5493c7`, which builds a "which city?" list (dialog key `GOTO`) for the
//! active unit and writes orders `0x0c` and the chosen city's tile, with no
//! step. The list is built by one loop over the city slots, run again with
//! the "show all" toggle set when the first run listed nothing:
//!
//! * a slot counts when its name word `+0x56` is set and it is on the
//!   current map;
//! * without "show all" only the unit owner's cities (byte `+0x0a`) count;
//!   with it any city does, but a foreign one must be known to the owner
//!   (byte `+0x0f + owner`) unless the debug flag `0x607657` is set (the
//!   engine does not model that flag);
//! * a land unit (domain 0) needs a city on its own landmass (tile byte
//!   `+3`);
//! * an air unit (domain 1) with a range needs the city within the fuel
//!   figure of the unit panel ([`WorldState::unit_fuel`]);
//! * a sea unit (domain 2) on an ocean tile needs a city that touches the
//!   same body of water (`0x4358f8`: one of its eight neighbours is ocean
//!   with that body number, a number below 255); in a port it needs a city
//!   that touches a body of water the port city touches (`0x435ca5`).
//!
//! Each listed city also carries the native list item's decoration
//! ([`CityMarks`], `0x549859..0x5499e8`): for a unit whose type has the
//! Settlers role (5) the count of polluted tiles in the city's work area
//! (the twenty outer squares of `0x5d1620`/`0x5d1650`, tile flags
//! `& 0x82 == 0x80`), and, for a city of the unit's own civilization, a
//! marker when it has an Airport. The wording and layout of the decoration
//! are presentation; the clients' text is their own.
//!
//! Declared limits: a sea unit on land outside any city makes the original read the
//! city slot before slot 0 (`0x435ca5` is given -1); the engine lists
//! nothing for it. Slot order is the list order.

use tot_kit::Rules;

use crate::movement::{NEIGHBOURS, OCEAN_TERRAIN};
use crate::WorldState;

/// The sea domain of a unit type (`@UNITS` domain 2).
const DOMAIN_SEA: u8 = 2;

/// The G command's list.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CityList {
    /// City slots in list order.
    pub cities: Vec<usize>,
    /// Whether "show all" is set: the owner has no listed city, or the
    /// player asked for every known city.
    pub show_all: bool,
}

/// The decoration of one G list item (`0x5493c7`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct CityMarks {
    /// Polluted tiles in the city's work area; only counted for a unit with
    /// the Settlers role (5), else 0.
    pub polluted: u8,
    /// An Airport in a city of the unit's own civilization.
    pub airport: bool,
}

/// The AI role of Settlers-like unit types (`@UNITS` role 5).
const ROLE_SETTLERS: u8 = 5;

impl WorldState {
    /// The decoration the G list shows for `city` when `unit` asks
    /// (`0x549859..0x5499e8`; see the module notes).
    pub fn goto_city_marks(&self, rules: &Rules, unit: usize, city: usize) -> CityMarks {
        let (Some(u), Some(c)) = (
            self.units.get(unit).filter(|u| u.id != 0),
            self.cities.get(city),
        ) else {
            return CityMarks::default();
        };
        let mut marks = CityMarks::default();
        if rules.unit_role(usize::from(u.type_id)) == Some(ROLE_SETTLERS) {
            for k in 0..crate::yields::CENTRE {
                let Some((x, y)) = self.offset_tile(
                    c.x,
                    c.y,
                    crate::yields::RADIUS_DX[k],
                    crate::yields::RADIUS_DY[k],
                ) else {
                    continue;
                };
                if self
                    .map
                    .stored_index(x, y)
                    .is_some_and(|i| self.map.improvements[i] & 0x82 == 0x80)
                {
                    marks.polluted += 1;
                }
            }
        }
        marks.airport = c.owner as u8 == u.owner && c.has_building(crate::airdrop::AIRPORT);
        marks
    }

    /// The city slot at `(x, y)` when the tile shows a city (`0x42fe9b`).
    fn city_slot_at(&self, x: u16, y: u16) -> Option<usize> {
        let t = self.map.stored_index(x, y)?;
        if self.map.improvements[t] & 0xc2 != 0x02 {
            return None;
        }
        self.cities
            .iter()
            .position(|c| c.city_id != 0 && c.map_id == 0 && (c.x, c.y) == (x, y))
    }

    /// The numbers of the bodies of water the city touches, in the order of
    /// its eight neighbours (`0x4358f8`, `0x435ca5`): ocean tiles only.
    pub(crate) fn city_waters(&self, city: usize) -> Vec<u8> {
        let c = &self.cities[city];
        let mut bodies = Vec::new();
        for &(dx, dy) in &NEIGHBOURS {
            let Some((nx, ny)) = self.offset_tile(c.x, c.y, dx, dy) else {
                continue;
            };
            let Some(i) = self.map.stored_index(nx, ny) else {
                continue;
            };
            if self.map.terrain[i] & 0x0f == OCEAN_TERRAIN {
                bodies.push(self.map.landmass[i]);
            }
        }
        bodies
    }

    /// `0x4358f8`: whether `city` touches the body of water `body`.
    pub(crate) fn touches_water(&self, city: usize, body: u8) -> bool {
        body != 0xff && self.city_waters(city).contains(&body)
    }

    /// One run of the list loop of `0x5493c7` for `unit` (see the module
    /// notes).
    fn goto_city_run(&self, rules: &Rules, unit: usize, show_all: bool) -> Vec<usize> {
        let Some(u) = self.units.get(unit).filter(|u| u.id != 0) else {
            return Vec::new();
        };
        let (owner, here) = (u.owner, (u.x, u.y));
        let type_id = usize::from(u.type_id);
        let domain = rules.unit_domain(type_id).unwrap_or(0);
        let tile = self.map.stored_index(here.0, here.1);
        let landmass = |x: u16, y: u16| self.map.stored_index(x, y).map(|i| self.map.landmass[i]);
        let on_ocean = tile.is_some_and(|i| self.map.terrain[i] & 0x0f == OCEAN_TERRAIN);
        let port = self.city_slot_at(here.0, here.1);
        let fuel = if domain == crate::air::DOMAIN_AIR {
            self.unit_fuel(rules, unit)
        } else {
            None
        };
        let mut flood = None;
        let mut list = Vec::new();
        for (i, c) in self.cities.iter().enumerate() {
            if c.city_id == 0 || c.map_id != 0 {
                continue;
            }
            let own = c.owner as u8 == owner;
            if !own && !show_all {
                continue;
            }
            let reachable = match domain {
                // Our own addition: the original lists the map the unit is on.
                _ if !crate::several_maps::same_map(here.1, c.y) => {
                    let flood = flood.get_or_insert_with(|| self.flood(rules, unit));
                    let tile = self.map.stored_index(c.x, c.y);
                    self.is_human(owner) && tile.is_some_and(|i| flood.reaches(i))
                }
                0 => landmass(c.x, c.y) == landmass(here.0, here.1),
                crate::air::DOMAIN_AIR => {
                    fuel.is_none_or(|f| f >= self.air_distance(here, (c.x, c.y)))
                }
                DOMAIN_SEA if on_ocean => {
                    landmass(here.0, here.1).is_some_and(|b| self.touches_water(i, b))
                }
                DOMAIN_SEA => port.is_some_and(|p| {
                    self.city_waters(p)
                        .iter()
                        .any(|&b| self.touches_water(i, b))
                }),
                _ => true,
            };
            if !reachable {
                continue;
            }
            // 0x549838: a foreign city must be known to the owner.
            if !own
                && c.known_sizes
                    .get(usize::from(owner))
                    .is_none_or(|&k| k == 0)
            {
                continue;
            }
            list.push(i);
        }
        list
    }

    /// The cities the G command lists for `unit`. `show_all` is the dialog's
    /// toggle: set, every known city; clear, the owner's cities, or every
    /// known city when the owner has none for this unit.
    pub fn goto_city_list(&self, rules: &Rules, unit: usize, show_all: bool) -> CityList {
        let cities = self.goto_city_run(rules, unit, show_all);
        if cities.is_empty() && !show_all {
            return CityList {
                cities: self.goto_city_run(rules, unit, true),
                show_all: true,
            };
        }
        CityList { cities, show_all }
    }

    /// Choose `city` from the G list: orders `0x0c` and the city's tile in
    /// the destination words, nothing moves (`0x5493c7`). The unit starts
    /// walking at its next order pass.
    pub fn goto_city_choose(
        &mut self,
        rules: &Rules,
        civ: u8,
        unit: usize,
        city: usize,
    ) -> Result<(), &'static str> {
        self.units
            .get(unit)
            .filter(|u| u.id != 0 && u.owner == civ)
            .ok_or("not your unit")?;
        let listed = self.goto_city_list(rules, unit, true);
        if !listed.cities.contains(&city) {
            return Err("city not on the list");
        }
        let at = (self.cities[city].x, self.cities[city].y);
        let at = self.plan_journey(rules, unit, at)?;
        let u = &mut self.units[unit];
        u.orders = crate::goto::GOTO;
        u.goto = Some(at);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rules(domain: u8, moves: u8, range: u8, role: u8) -> Rules {
        tot_kit::parse_rules(&format!(
            "@COSMIC\n3\n\n@UNITS\n\
             Unit,nil,{domain},{moves},{range},1,1,1,1,1,0,{role},nil,000000000000000\n\n"
        ))
    }

    /// The body numbers of the probe (`bodies`): connected land and water
    /// from 1, eight neighbours, wrapping in x unless the world is flat.
    fn bodies(land: &[bool], flat: bool) -> Vec<u8> {
        let tiles: Vec<(i32, i32)> = (0..20)
            .flat_map(|y| {
                (0..20)
                    .filter(move |x| (x + y) % 2 == 0)
                    .map(move |x| (x, y))
            })
            .collect();
        let at = |x: i32, y: i32| usize::try_from(y * 10 + x / 2).unwrap();
        let mut number = vec![0u8; 200];
        let mut next = 1u8;
        for &(sx, sy) in &tiles {
            if number[at(sx, sy)] != 0 {
                continue;
            }
            let kind = land[at(sx, sy)];
            number[at(sx, sy)] = next;
            let mut stack = vec![(sx, sy)];
            while let Some((x, y)) = stack.pop() {
                for &(dx, dy) in &NEIGHBOURS {
                    let (mut nx, ny) = (x + dx, y + dy);
                    if !flat {
                        nx = nx.rem_euclid(20);
                    }
                    if !(0..20).contains(&nx) || !(0..20).contains(&ny) {
                        continue;
                    }
                    let i = at(nx, ny);
                    if number[i] == 0 && land[i] == kind {
                        number[i] = next;
                        stack.push((nx, ny));
                    }
                }
            }
            next += 1;
        }
        number
    }

    /// Every native G list (`tools/goto_check.py`, 200 `city` and 400 `list`
    /// contexts): the listed city slots of `0x5493c7` for land, air and sea
    /// units.
    #[test]
    fn native_g_list_vectors() {
        let base = crate::boot(&crate::tests_support::synthetic_save(), 1);
        let template = base.units.iter().find(|u| u.id != 0).unwrap().clone();
        let city_template = base.cities[0].clone();
        let num = |s: &str| s.parse::<i64>().unwrap();
        // [domain 0/1/2] x [no list, a list]
        let mut seen = [[0usize; 2]; 3];
        let (mut port_runs, mut numbered_255) = (0, 0);
        let (mut settlers, mut polluted_items, mut airports) = (0, 0, 0);
        for line in include_str!("../../../docs/evidence/goto-vectors.txt")
            .lines()
            .filter(|l| l.starts_with("list "))
        {
            let f: Vec<&str> = line.split_whitespace().collect();
            let (flat, domain) = (num(f[4]) != 0, num(f[5]) as u8);
            let (moves, range, spent) = (num(f[6]) as u8, num(f[7]) as u8, num(f[10]) as u32);
            let (fuel, want) = (num(f[17]) as u8, f[18]);
            let at = f[2]
                .split(',')
                .map(|v| v.parse::<u16>().unwrap())
                .collect::<Vec<_>>();
            let role = num(f[12]) as u8;
            let rules = rules(domain, moves, range, role);
            let mut w = base.clone();
            let n = 200;
            let mut terrain = vec![10u8; n];
            let mut land = vec![false; n];
            let mut polluted = vec![false; n];
            for (y, row) in f[1].split('/').enumerate() {
                for (k, c) in row.chars().enumerate() {
                    let i = y * 10 + k;
                    land[i] = !matches!(c, 'o' | 'w');
                    terrain[i] = if land[i] { 2 } else { 10 };
                    if matches!(c, 'w' | 'q' | 's') {
                        polluted[i] = true;
                    }
                }
            }
            let mut landmass = bodies(&land, flat);
            if f[14] == "255" {
                // The probe numbers every body of water 255 (the unit byte is unused).
                for (n, &l) in landmass.iter_mut().zip(&land) {
                    if !l {
                        *n = 255;
                    }
                }
                numbered_255 += 1;
            }
            let mut improvements: Vec<u8> =
                polluted.iter().map(|&p| if p { 0x80 } else { 0 }).collect();
            w.cities = (0..8)
                .map(|_| {
                    let mut c = city_template.clone();
                    c.city_id = 0;
                    c
                })
                .collect();
            if f[16] != "-" {
                for (slot, r) in f[16].split('+').enumerate() {
                    let p: Vec<i64> = r.split(',').map(num).collect();
                    let c = &mut w.cities[slot];
                    (c.x, c.y, c.owner, c.map_id) = (p[0] as u16, p[1] as u16, p[2] as u16, 0);
                    c.city_id = 901 + slot as u32;
                    c.known_sizes = [0; 8];
                    c.known_sizes[1] = p[3] as u8;
                    c.buildings = [0; 5];
                    if p[4] != 0 {
                        c.buildings[crate::airdrop::AIRPORT / 8] |=
                            1 << (crate::airdrop::AIRPORT % 8);
                    }
                    improvements[p[1] as usize * 10 + p[0] as usize / 2] |= 0x02;
                }
            }
            w.map = crate::MapState {
                stored_w: 10,
                stored_h: 20,
                terrain,
                landmass,
                landmass_values: vec![100; 2 * n],
                landmass_sizes: Vec::new(),
                fertile_land: Vec::new(),
                site_bits: vec![0; n],
                fertility: vec![0; n],
                special: vec![false; n],
                river: vec![false; n],
                road: vec![false; n],
                rail: vec![false; n],
                improvements,
                visible: vec![0; n],
                known_improvements: std::array::from_fn(|_| vec![0; n]),
                owner: vec![15; n],
                resource_seed: 0,
                huts_enabled: false,
                other_seeds: Vec::new(),
            };
            w.human_mask = 1 << 1;
            w.techs = [[0; 32]; 8];
            w.diplomacy = [[0; 8]; 8];
            w.wonders.iter_mut().for_each(|c| *c = -1);
            w.game_flags = 0x10 | if flat { 0x8000 } else { 0 };
            let mut dead = template.clone();
            dead.id = 0;
            w.units = vec![dead; 16].into();
            let allowance = w.movement_allowance(&rules, 0, 1, 0);
            let u = &mut w.units[0];
            (u.id, u.type_id, u.owner, u.x, u.y) = (100, 0, 1, at[0], at[1]);
            (u.damage, u.work, u.orders, u.goto) = (0, fuel, 0xff, None);
            u.moves_left = allowance.saturating_sub(spent);
            let expected: Vec<usize> = if want == "-" {
                Vec::new()
            } else {
                want.split('+').map(|v| v.parse().unwrap()).collect()
            };
            let listed = w.goto_city_list(&rules, 0, false);
            assert_eq!(listed.cities, expected, "{line}");
            // The decoration of each listed item (`pollution`, then `a` for an Airport).
            let marks: Vec<String> = listed
                .cities
                .iter()
                .map(|&c| {
                    let m = w.goto_city_marks(&rules, 0, c);
                    format!("{}{}", m.polluted, if m.airport { "a" } else { "" })
                })
                .collect();
            let want_marks = if marks.is_empty() {
                "-".to_string()
            } else {
                marks.join("+")
            };
            assert_eq!(want_marks, f[20], "{line}");
            if role == 5 {
                settlers += 1;
                polluted_items += f[20].split('+').filter(|t| !t.starts_with('0')).count();
            }
            airports += f[20].matches('a').count();
            let tile = at[1] as usize * 10 + at[0] as usize / 2;
            if domain == 2 && w.map.terrain[tile] == 2 {
                port_runs += 1;
                // Engine policy: a ship on land outside any city lists nothing (the
                // original reads the city slot before slot 0 here).
                w.map.improvements[tile] &= !0x02;
                assert!(
                    w.goto_city_list(&rules, 0, false).cities.is_empty(),
                    "{line}"
                );
            }
            seen[domain as usize][usize::from(!expected.is_empty())] += 1;
        }
        assert!(seen.iter().flatten().all(|&n| n >= 15), "{seen:?}");
        assert!(
            port_runs >= 20 && numbered_255 >= 20,
            "{port_runs} {numbered_255}"
        );
        assert!(
            settlers >= 30 && polluted_items >= 30 && airports >= 30,
            "{settlers} {polluted_items} {airports}"
        );
    }
}
