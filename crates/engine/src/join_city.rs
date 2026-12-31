//! A person's Settlers join the city they stand in: `0x547631`, which the key `B` and the menu call, in a city.
//! *Native*: `tools/join_city_check.py`, 1,500 cases.
//!
//! Only units of the role 5, and only below the Rules' number "Aqueduct needed to exceed this size", whether or not the
//! city has an aqueduct. It is not asked whose city it is. The city has one citizen more and the unit is gone; its food
//! stays as it is. The computers' own way into a city has another limit ([`crate::ai_ferry::join`]).
//!
//! The original gives this order to the unit whose turn it is, which has moves left (*static*, `0x40fb4a`); here they are
//! asked for.
use crate::WorldState;
use tot_kit::Rules;

const ROLE_SETTLE: u8 = 5;
/// The row of `@COSMIC` with the size that needs an aqueduct to grow (`0x5f5ec1`).
const AQUEDUCT_SIZE: usize = 9;

/// Why settlers are refused, where the original has a box for it.
pub const ONLY_SETTLERS: &str = "only Settlers and Engineers can join a city";
pub const TOO_LARGE: &str = "Settlers cannot make this city larger";

impl WorldState {
    /// The size from which on no settlers may join (`@ONLY10`).
    pub fn join_limit(rules: &Rules) -> u16 {
        rules.cosmic_row(AQUEDUCT_SIZE).unwrap_or(8) as u8 as u16
    }

    /// The city that the unit would join.
    pub fn join_city_problem(
        &self,
        rules: &Rules,
        civ: u8,
        unit: usize,
    ) -> Result<usize, &'static str> {
        let u = (self.units.get(unit))
            .filter(|u| u.id != 0 && u.owner == civ)
            .ok_or("not your unit")?;
        if rules.unit_role(u.type_id.into()) != Some(ROLE_SETTLE) {
            return Err(ONLY_SETTLERS);
        }
        if self.map.terrain_at(u.x, u.y) == Some(crate::movement::OCEAN_TERRAIN) {
            return Err("not on land");
        }
        let city = self.city_at(u.x, u.y).ok_or("no city here")?;
        if u.moves_left == 0 {
            return Err("no movement left");
        }
        if self.cities[city].size >= Self::join_limit(rules) {
            return Err(TOO_LARGE);
        }
        Ok(city)
    }

    /// The city and its new size.
    pub(crate) fn join_city(
        &mut self,
        rules: &Rules,
        civ: u8,
        unit: usize,
    ) -> Result<(usize, u16), &'static str> {
        let city = self.join_city_problem(rules, civ, unit)?;
        self.cities[city].size += 1;
        self.remove_land_unit(unit);
        if (self.cities[city].owner & 0x0f) as u8 == civ {
            // The city window works it out anew (`0x4ee094`): the new citizen has a tile.
            self.refresh_city_totals(rules, city, false);
        }
        Ok((city, self.cities[city].size))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::human::{Command, HumanSession, Request};

    fn numbers(s: &str) -> Vec<i32> {
        s.split(':').map(|n| n.parse().unwrap()).collect()
    }

    #[test]
    fn native_join_city_vectors() {
        let text = include_str!("../../../docs/evidence/join-city-vectors.txt");
        let plain = format!(
            "{}\n{}",
            include_str!("../tests/fixtures/campaign-rules.txt"),
            include_str!("../tests/fixtures/builtin-settings.txt")
        );
        let world = crate::fights::tests::session(1, &[0], &[])
            .game_mut()
            .world
            .clone();
        let saved = crate::boot(&crate::tests_support::synthetic_save(), 1).cities[0].clone();
        let (mut cases, mut joined, mut foreign, mut named) = (0, 0, 0, 0);
        for line in text.lines().filter(|l| !l.starts_with('#')) {
            let f: Vec<&str> = line.split(' ').collect();
            let [x, y, role, sea, limit, spent] = numbers(f[0])[..] else {
                panic!("{line}")
            };
            // The Rules' number and the unit's role are the case's.
            let words = plain.replacen(
                "1h, 1f, 2, 0, 5, nil",
                &format!("1h, 1f, 2, 0, {role}, nil"),
                1,
            );
            let mut rules = tot_kit::parse_rules(&words);
            rules.set_cosmic_row(9, limit.into());
            assert_eq!(i32::from(WorldState::join_limit(&rules)), limit, "{line}");
            assert_eq!(rules.unit_role(0), Some(role as u8), "{line}");
            let mut w = world.clone();
            let at = (x as u16, y as u16);
            (w.units[0].x, w.units[0].y) = at;
            w.units[0].moves_left = (3 - spent) as u32;
            if sea != 0 {
                let i = w.map.stored_index(at.0, at.1).unwrap();
                w.map.terrain[i] = crate::movement::OCEAN_TERRAIN;
            }
            w.cities = (f[1].split(',').map(numbers).enumerate())
                .map(|(i, c)| {
                    let mut city = saved.clone();
                    (city.city_id, city.map_id) = (901 + i as u32, 0);
                    (city.x, city.y, city.owner, city.size) =
                        (c[0] as u16, c[1] as u16, c[2] as u16, c[3] as u16);
                    city
                })
                .collect();
            let here = w.city_at(at.0, at.1);
            let was: Vec<u16> = w.cities.iter().map(|c| c.size).collect();
            // The name of the menu's row, as the client asks for it.
            let settlers = w.join_city_problem(&rules, 1, 0) != Err(ONLY_SETTLERS);
            let joins = settlers && here.is_some();
            named += usize::from(joins);
            assert_eq!(f[4].starts_with("join"), joins, "{line}");
            let got = w.join_city(&rules, 1, 0);
            let does = match got {
                Ok((city, size)) => {
                    joined += 1;
                    foreign += usize::from(w.cities[city].owner != 1);
                    assert_eq!((Some(city), w.units[0].id), (here, 0));
                    assert_eq!(size, w.cities[city].size);
                    format!("LOST+city{city}")
                }
                Err(TOO_LARGE) => format!("={limit}+ONLY10"),
                Err(ONLY_SETTLERS) => "ONLYSETTLERS".into(),
                Err("not on land") => "CITYATSEA".into(),
                // Then it is about founding one, and that is another order.
                Err("no city here") => match f[2] {
                    other @ ("ADJACENTCITY" | "FOUND") => other.into(),
                    other => panic!("{line}: {other}"),
                },
                // Never given to such a unit.
                Err("no movement left") if spent == 3 => {
                    cases += 1;
                    continue;
                }
                Err(why) => panic!("{line}: {why}"),
            };
            let sizes: Vec<String> = w.cities.iter().map(|c| c.size.to_string()).collect();
            assert_eq!(
                (does.as_str(), sizes.join(",").as_str()),
                (f[2], f[3]),
                "{line}"
            );
            if got.is_err() {
                assert_eq!(was, w.cities.iter().map(|c| c.size).collect::<Vec<_>>());
                assert_ne!(w.units[0].id, 0);
            }
            cases += 1;
        }
        assert_eq!((cases, named), (1500, 949));
        assert!(joined > 150 && foreign > 60, "{joined} {foreign}");
    }

    /// The order through a session: a citizen more with a tile to work, one unit less, and the game replays.
    #[test]
    fn a_person_s_settlers_join_a_city() {
        let mut s = crate::fights::tests::session(1, &[0, 5], &[]);
        s.edit_world_for_tests(|w, _| {
            let mut city =
                crate::boot(&crate::tests_support::synthetic_save(), 1).cities[0].clone();
            (city.city_id, city.owner, city.map_id) = (900, 1, 0);
            (city.x, city.y, city.size, city.worked) = (10, 10, 3, 1 << 20);
            w.cities = vec![city];
        });
        s.game_mut().rules.set_cosmic_row(9, 8);
        let give = |s: &mut HumanSession, slot: usize| {
            let v = s.view();
            let unit = v.units.iter().copied().find(|e| e.slot == slot).unwrap();
            let request = Request {
                civ: 1,
                revision: v.revision,
                id: s.next_request_id().unwrap(),
                command: Command::JoinCity { unit },
            };
            s.submit(request).map(|done| done.result)
        };
        assert_eq!(give(&mut s, 1), Err(ONLY_SETTLERS));
        let game = s.game_mut();
        let others = game.world.join_city_problem(&game.rules, 2, 0);
        assert_eq!(others, Err("not your unit"));
        s.edit_world_for_tests(|w, _| w.units[0].moves_left = 0);
        assert_eq!(give(&mut s, 0), Err("no movement left"));
        s.edit_world_for_tests(|w, _| w.units[0].moves_left = 1);
        let done = give(&mut s, 0).unwrap();
        let joined = crate::player::OrderResult::JoinedCity { city: 0, size: 4 };
        assert_eq!(done, Some(joined));
        let w = &s.game_mut().world;
        assert_eq!((w.cities[0].size, w.units[0].id), (4, 0));
        let citizens = w.cities[0].worked & 0x1f_ffff;
        assert_eq!(citizens.count_ones(), 5, "the centre and four");
        let order = crate::player::Order::JoinCity { unit: 7 };
        assert_eq!(crate::player::Order::parse(&order.to_string()), Some(order));
    }
}
