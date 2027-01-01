//! A unit leaves a city by its Transporter (improvement 35) to a city on another map (#331), from the unpatched `civ2.bak`
//! (`tools/city_transporter_check.py`: 800 native contexts): the command `0x549ce7` where the unit stands in a city, and
//! the executor `0x4a8bdf`.
//!
//! * The targets are the civ's other cities on other maps that have a Transporter. A city sends or takes one unit a turn:
//!   both get the mark `0x20000000`, which the owner's city pass clears with that of the airlift (`0x470b5a`).
//! * Any unit goes, ships and aircraft too. **Native quirk, ported:** it keeps its movement and its orders, for the
//!   executor jumps over the call that would spend them.
//! * The routine does not ask for a Transporter in the unit's own city; the original's menu does (`0x4c0224`, *static*).
//! * **Native quirk, ported:** enemy units can never interrupt it. The original counts those who stand on the map of the
//!   one city and on that of the other at once.
//!
//! **Policy.** As with every command, a unit without movement does not go. A ship leaves its cargo behind in the city,
//! awake; the original leaves it asleep on a ship that is gone.

use crate::airdrop::CITY_AIRLIFTED;
use crate::several_maps::same_map;
use crate::WorldState;
use tot_kit::Rules;

/// City record flag: its Transporter has worked this turn.
pub const CITY_TRANSPORTED: u32 = 0x2000_0000;
pub const TRANSPORTER: usize = 35;
const USED: &str = "a city sends or takes only one unit a turn by its Transporter";

impl WorldState {
    /// The cities the unit can go to, in the order of the list (slots).
    pub(crate) fn transporter_cities(&self, unit: usize) -> Result<Vec<usize>, &'static str> {
        let u = self.units.get(unit).filter(|u| u.id != 0);
        let u = u.ok_or("no such unit")?;
        let source = self.city_at(u.x, u.y).ok_or("not in a city")?;
        if self.map.maps() < 2 || !self.cities[source].has_building(TRANSPORTER) {
            return Err(crate::crossing::IN_A_CITY);
        }
        if u.moves_left == 0 {
            return Err(crate::crossing::SPENT);
        }
        if self.cities[source].flags & CITY_TRANSPORTED != 0 {
            return Err(USED);
        }
        let list: Vec<usize> = (self.cities.iter().enumerate())
            .filter(|(i, c)| {
                *i != source
                    && c.city_id != 0
                    && c.owner & 0xFF == u16::from(u.owner)
                    && !same_map(c.y, u.y)
                    && c.has_building(TRANSPORTER)
            })
            .map(|(i, _)| i)
            .collect();
        match list.is_empty() {
            true => Err("no city of yours on another map has a Transporter"),
            false => Ok(list),
        }
    }

    pub(crate) fn go_by_city(
        &mut self,
        rules: &Rules,
        civ: u8,
        unit: usize,
        to: usize,
    ) -> Result<(), &'static str> {
        if !(self.units.get(unit)).is_some_and(|u| u.id != 0 && u.owner == civ) {
            return Err("not your unit");
        }
        if !self.transporter_cities(unit)?.contains(&to) {
            return Err("the unit cannot go to that city");
        }
        if self.cities[to].flags & CITY_TRANSPORTED != 0 {
            return Err(USED);
        }
        let from = (self.units[unit].x, self.units[unit].y);
        let source = self.city_at(from.0, from.1).expect("asked for");
        let at = (self.cities[to].x, self.cities[to].y);
        for city in [source, to] {
            self.cities[city].flags |= CITY_TRANSPORTED;
        }
        for u in &mut self.units {
            if u.id != 0 && u.carrier == Some(unit as u16) && (u.x, u.y) == from {
                (u.carrier, u.orders) = (None, crate::unit_orders::NONE);
            }
        }
        self.units[unit].carrier = None;
        self.place_at_head(&[unit], at);
        self.settle_tiles(from, at, civ);
        self.refresh_native_unit_notes(rules, unit, civ);
        self.reveal(rules, civ);
        Ok(())
    }

    /// A computer's city takes a unit out of another one ([`crate::original_production::effects::Fetched`]): its movement
    /// is spent, its orders stay. A Go To names a place, not a map, and so leads to the place on the new one.
    pub(crate) fn fetch_by_city(&mut self, unit: usize, source: usize, to: usize) {
        let from = (self.units[unit].x, self.units[unit].y);
        let at = (self.cities[to].x, self.cities[to].y);
        for city in [source, to] {
            self.cities[city].flags |= CITY_TRANSPORTED;
        }
        let map = crate::several_maps::map_of(at.1);
        let u = &mut self.units[unit];
        (u.moves_left, u.carrier) = (0, None);
        let there = |y| crate::several_maps::row_on(map, crate::several_maps::without_map(y));
        u.goto = u.goto.map(|(x, y)| (x, there(y)));
        let civ = u.owner;
        self.place_at_head(&[unit], at);
        self.settle_tiles(from, at, civ);
    }

    /// The marks of one turn that the owner's city pass clears.
    pub(crate) fn day_marks(&self) -> u32 {
        match self.map.maps() {
            0 | 1 => CITY_AIRLIFTED,
            _ => CITY_AIRLIFTED | CITY_TRANSPORTED,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rows(text: &str) -> Vec<Vec<i64>> {
        let rows = text.split(',').filter(|r| *r != "-");
        rows.map(|r| r.split(':').map(|n| n.parse().unwrap()).collect())
            .collect()
    }

    #[test]
    fn native_city_transporter_vectors() {
        let home = std::env::var_os("CIVTOT_HOME").map(std::path::PathBuf::from);
        let read = |rel: &str| std::fs::read(home.as_ref()?.join(rel)).ok();
        let (Some(save), Some(rules)) = (read("Midgard/Midgard.SCN"), read("Midgard/Rules.txt"))
        else {
            eprintln!("skipping: Midgard not installed");
            return;
        };
        let rules = tot_kit::parse_rules(&String::from_utf8_lossy(&rules));
        let sav = tot_kit::parse_sav(&save).unwrap();
        let world = crate::several_maps::boot_all_maps(&sav, 5);
        let (city, soldier) = (world.cities[0].clone(), world.units[0].clone());
        // A type of each domain.
        let kinds = [0, 1, 2].map(|d| {
            let mut types = 0..rules.unit_names().len();
            types.find(|&t| rules.unit_domain(t) == Some(d)).unwrap() as u8
        });
        let text = include_str!("../../../docs/evidence/city-transporter-vectors.txt");
        let (mut went, mut used, mut nowhere, mut without) = (0, 0, 0, 0);
        for line in text.lines().filter(|l| !l.starts_with('#')) {
            let f: Vec<&str> = line.split(' ').collect();
            let (case, cities, others) = (&rows(f[0])[0], rows(f[1]), rows(f[2]));
            let row = |y: i64, map: i64| crate::several_maps::row_on(map as usize, y as u16);
            let mut w = world.clone();
            w.native_ai = None;
            w.cities = (cities.iter().enumerate())
                .map(|(i, c)| {
                    let mut new = city.clone();
                    (new.x, new.y, new.owner) = (c[0] as u16, row(c[1], c[2]), c[3] as u16);
                    new.city_id = (c[6] * (901 + i as i64)) as u32;
                    new.buildings = [0; 5];
                    new.buildings[TRANSPORTER / 8] = (c[4] as u8) << (TRANSPORTER % 8);
                    new.flags = CITY_TRANSPORTED * c[5] as u32;
                    new
                })
                .collect();
            let unit = |x: i64, y: i64, map: i64, owner: i64, id: u32| {
                let mut u = soldier.clone();
                (u.x, u.y, u.owner, u.id) = (x as u16, row(y, map), owner as u8, id);
                (u.carrier, u.moves_left) = (None, 9);
                u
            };
            let c = &cities[0];
            w.units = vec![unit(c[0], c[1], c[2], 1, 100)].into();
            let mut others = others.iter().zip(101..);
            w.units.extend(
                others
                    .by_ref()
                    .map(|(u, id)| unit(u[0], u[1], u[2], u[3], id)),
            );
            let me = &mut w.units[0];
            (me.type_id, me.orders) = (kinds[case[1] as usize], case[3] as u8);
            let has = c[4] == 1;
            if !has {
                assert_eq!(w.transporter_cities(0), Err(crate::crossing::IN_A_CITY));
                w.cities[0].buildings[TRANSPORTER / 8] = 1 << (TRANSPORTER % 8);
                without += 1;
            }
            let list = w.transporter_cities(0);
            let (listed, keys) = (f[3], f[4]);
            let pick = case[5];
            match (&list, listed) {
                (Err(why), "-") if *why == USED => {
                    assert_eq!(keys, "ALREADYTRANSPORTERED", "{line}");
                    used += 1;
                    continue;
                }
                (Err(_), "-") => {
                    assert_eq!(keys, "NOTRANSPORTER2", "{line}");
                    nowhere += 1;
                    continue;
                }
                _ => (),
            }
            let list = list.unwrap();
            let named: Vec<String> = list.iter().map(usize::to_string).collect();
            assert_eq!(named.join("+"), listed, "{line}");
            if pick < 0 {
                assert_eq!(keys, "-", "{line}");
                continue;
            }
            let to = list[pick as usize % list.len()];
            let went_there = w.go_by_city(&rules, 1, 0, to);
            assert_eq!(went_there.is_ok(), keys == "TRANSPORT", "{line}");
            let u = &w.units[0];
            let place = &rows(f[5])[0];
            let native = (place[0] as u16, row(place[1], place[2]), place[3] as u8);
            assert_eq!((u.x, u.y, u.orders), native, "{line}");
            assert_eq!((u.moves_left, place[4]), (9, case[2]), "{line}");
            let marks: String = (w.cities.iter())
                .map(|c| {
                    if c.flags == CITY_TRANSPORTED {
                        '1'
                    } else {
                        '0'
                    }
                })
                .collect();
            assert_eq!(marks, f[6], "{line}");
            if went_there.is_ok() {
                went += 1;
                w.clear_airlift_marks(1);
                assert!(w
                    .cities
                    .iter()
                    .all(|c| c.owner != 1 || c.city_id == 0 || c.flags == 0));
            } else {
                used += 1;
            }
        }
        assert_eq!((went, used, nowhere, without), (228, 193, 316, 240));
    }

    /// Without movement nobody goes, a ship leaves its cargo, and on one map there is nothing of it.
    #[test]
    fn a_ship_leaves_its_cargo_in_the_city() {
        let home = std::env::var_os("CIVTOT_HOME").map(std::path::PathBuf::from);
        let read = |rel: &str| std::fs::read(home.as_ref()?.join(rel)).ok();
        let (Some(save), Some(rules)) = (read("Midgard/Midgard.SCN"), read("Midgard/Rules.txt"))
        else {
            eprintln!("skipping: Midgard not installed");
            return;
        };
        let rules = tot_kit::parse_rules(&String::from_utf8_lossy(&rules));
        let sav = tot_kit::parse_sav(&save).unwrap();
        let mut w = crate::several_maps::boot_all_maps(&sav, 5);
        let place = |w: &WorldState, map: usize| {
            let on = |c: &crate::City| c.city_id != 0 && crate::several_maps::map_of(c.y) == map;
            w.cities.iter().position(on).unwrap()
        };
        let (a, b) = (place(&w, 0), place(&w, 2));
        for city in [a, b] {
            w.cities[city].owner = 1;
            w.cities[city].buildings[TRANSPORTER / 8] |= 1 << (TRANSPORTER % 8);
        }
        let kind = |d: u8| (0..80).find(|&t| rules.unit_domain(t) == Some(d)).unwrap();
        let at = (w.cities[a].x, w.cities[a].y);
        let ship = w.spawn_unit(&rules, kind(2), 1, at.0, at.1).unwrap();
        let load = w.spawn_unit(&rules, kind(0), 1, at.0, at.1).unwrap();
        w.units[load].carrier = Some(ship as u16);
        w.units[load].orders = crate::unit_orders::SENTRY;
        w.units[ship].moves_left = 0;
        assert_eq!(
            w.go_by_city(&rules, 1, ship, b),
            Err(crate::crossing::SPENT)
        );
        w.units[ship].moves_left = 5;
        assert!(w.go_by_city(&rules, 2, ship, b).is_err());
        assert!(w.go_by_city(&rules, 1, ship, a).is_err());
        w.go_by_city(&rules, 1, ship, b).unwrap();
        assert_eq!(
            (w.units[ship].x, w.units[ship].y),
            (w.cities[b].x, w.cities[b].y)
        );
        assert_eq!(
            ((w.units[load].x, w.units[load].y), w.units[load].carrier),
            (at, None)
        );
        assert_eq!(w.units[load].orders, crate::unit_orders::NONE);
        let alone = crate::boot(&sav, 5);
        let there = alone.city_at(at.0, at.1).unwrap();
        assert_eq!(alone.day_marks(), CITY_AIRLIFTED);
        assert!(alone.cities[there].city_id != 0);
    }
}
