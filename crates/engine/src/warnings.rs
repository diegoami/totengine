//! What the next turn will bring the person's cities if nothing changes, said in time. An addition of ours; the original tells
//! most of it when it has happened.
//!
//! Nothing is guessed: the civ's own next city pass ([`WorldState::civ_city_phases`]) runs on a copy of the world, and what it
//! tells is read off. The copy's scripts are quiet and its lots are its own, so the game is the same one afterwards. The
//! others' moves in between are not foreseen.
use crate::city_told::CityTold;
use crate::production::Built;
use crate::WorldState;
use tot_kit::Rules;

const DISORDER: u32 = 1;
const FIRST_WONDER: i32 = 40;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Warning {
    /// The stores are empty already: more food comes too late (`0x4c59b9`).
    Starves,
    /// They will be empty after this turn, and then it is too late: there must be more food now.
    StoresRunOut,
    Disorder,
    /// It would grow but for this improvement.
    NeedsToGrow(u8),
    /// This is finished, and the city has nothing else to build.
    NothingFollows(Built),
}

impl WorldState {
    /// The warnings for the cities of a person's `civ`, city by city.
    pub(crate) fn city_warnings(&self, rules: &Rules, civ: u8) -> Vec<(usize, Warning)> {
        let mut next = self.clone();
        let mut sum = crate::turn::TurnSummary::default();
        next.civ_city_phases(rules, civ, &mut Default::default(), &mut sum, true);
        let own = |k: &usize| {
            let c = &self.cities[*k];
            c.city_id != 0 && c.map_id == 0 && (c.owner & 15) as u8 == civ
        };
        let mut out = Vec::new();
        for city in (0..self.cities.len()).filter(own) {
            let told = |f: &dyn Fn(&CityTold) -> Option<Warning>| {
                let mut said = sum.told.iter().filter(|t| t.0 == city);
                said.find_map(|t| f(&t.1))
            };
            let hunger = told(&|t| matches!(t, CityTold::Hunger(_)).then_some(Warning::Starves));
            let empty = next.cities[city].city_id != 0 && (next.cities[city].food_box as i16) < 0;
            let hunger = hunger.or(empty.then_some(Warning::StoresRunOut));
            // One that riots already says so itself.
            let calm = self.cities[city].flags & DISORDER == 0;
            let disorder =
                told(&|t| (calm && *t == CityTold::Disorder).then_some(Warning::Disorder));
            let growth = told(&|t| match t {
                CityTold::NeedsToGrow(improvement) => Some(Warning::NeedsToGrow(*improvement)),
                _ => None,
            });
            let built = sum.built.iter().find(|b| b.0 == city).map(|b| b.1);
            let idle = built.filter(|_| next.has_nothing_to_build(city));
            let idle = idle.map(Warning::NothingFollows);
            let all = [hunger, disorder, growth, idle].into_iter().flatten();
            out.extend(all.map(|w| (city, w)));
        }
        out
    }

    /// The city goes on with an improvement that it has or a wonder that stands. Units it goes on with, and coins are never
    /// finished.
    fn has_nothing_to_build(&self, city: usize) -> bool {
        let c = &self.cities[city];
        match -i32::from(c.building) {
            ..=0 => false,
            improvement if improvement < FIRST_WONDER => c.has_building(improvement as usize),
            wonder => (self.wonders.get((wonder - FIRST_WONDER) as usize)).is_none_or(|&w| w != -1),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Thirty passes of The Fall of Rome, each foretold for its two empires and then done: hunger, empty stores, disorder,
    /// growth held up and work at an end come exactly where they were said to.
    #[test]
    fn the_next_pass_brings_what_was_said() {
        let Some(home) = std::env::var_os("CIVTOT_HOME") else {
            return;
        };
        let dir = std::path::Path::new(&home).join("FallRome");
        let Ok(save) = std::fs::read(dir.join("ROMFALL.scn")) else {
            return;
        };
        let rules = std::fs::read(dir.join("Rules.txt")).unwrap();
        let rules = tot_kit::parse_rules(&tot_kit::latin1(&rules));
        let mut w = crate::boot(&tot_kit::parse_sav(&save).unwrap(), 1);
        w.human_mask = 1 << 1 | 1 << 6;
        let mut seen = [0; 5];
        for round in 0..30 {
            if round % 10 == 5 {
                // Some have grown to where an aqueduct is needed, with full stores, and some are too large to be content.
                for (k, c) in w
                    .cities
                    .iter_mut()
                    .enumerate()
                    .filter(|(_, c)| c.city_id != 0)
                {
                    match k % 5 {
                        0 => {
                            (c.size, c.food_box) = (8, 400);
                            c.buildings[9 / 8] &= !(1 << (9 % 8));
                        }
                        1 => (c.size, c.food_box) = (14, 60),
                        _ => {}
                    }
                }
            }
            let said: Vec<_> = [1, 6].map(|civ| w.city_warnings(&rules, civ)).concat();
            let before = w.checksum();
            assert_eq!(
                [1, 6].map(|civ| w.city_warnings(&rules, civ)).concat(),
                said
            );
            assert_eq!(w.checksum(), before, "asking changes nothing");
            let riots: Vec<bool> = w.cities.iter().map(|c| c.flags & DISORDER != 0).collect();
            let sum = w.city_passes(&rules);
            w.turn += 1;
            let mut came = Vec::new();
            for (k, c) in w.cities.iter().enumerate() {
                if c.city_id == 0 || ![1, 6].contains(&(c.owner & 15)) {
                    continue;
                }
                for (_, told) in sum.told.iter().filter(|t| t.0 == k) {
                    came.extend(match told {
                        CityTold::Hunger(_) => Some((k, Warning::Starves)),
                        CityTold::Disorder if !riots[k] => Some((k, Warning::Disorder)),
                        CityTold::NeedsToGrow(i) => Some((k, Warning::NeedsToGrow(*i))),
                        _ => None,
                    });
                }
                let starves = came.contains(&(k, Warning::Starves));
                if (c.food_box as i16) < 0 && !starves {
                    came.push((k, Warning::StoresRunOut));
                }
                let built = sum.built.iter().find(|b| b.0 == k);
                if let Some(&(_, built)) = built.filter(|_| w.has_nothing_to_build(k)) {
                    came.push((k, Warning::NothingFollows(built)));
                }
            }
            let sorted = |mut all: Vec<(usize, Warning)>| {
                all.sort_by_key(|w| format!("{w:?}"));
                all
            };
            for (_, warning) in &said {
                seen[match warning {
                    Warning::Starves => 0,
                    Warning::StoresRunOut => 1,
                    Warning::Disorder => 2,
                    Warning::NeedsToGrow(_) => 3,
                    Warning::NothingFollows(_) => 4,
                }] += 1;
            }
            assert_eq!(sorted(said), sorted(came), "turn {}", w.turn);
        }
        assert!(seen.iter().all(|&n| n > 0), "{seen:?}");
    }

    #[test]
    fn a_wonder_is_built_once() {
        let mut w = crate::boot(&crate::tests_support::synthetic_save(), 1);
        w.wonders = [-1; 28];
        w.cities[0].building = -45;
        assert!(!w.has_nothing_to_build(0));
        w.wonders[5] = 0;
        assert!(w.has_nothing_to_build(0));
        w.cities[0].building = 3;
        assert!(!w.has_nothing_to_build(0), "a unit");
    }
}
