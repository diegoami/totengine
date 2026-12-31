//! Whether a city reaches open water, as the original asks before it offers a person a ship (`0x49ed55`, called by the list
//! of production at `0x4ec239`; static). It asks two flags of the city, set when it is founded (`0x4331ea..0x43334a`): one of
//! its eight neighbours is the sea ([`SHORE`]), and that water has more than one square ([`SEA_ACCESS`]). A city of an
//! original file has them; one founded here has the first alone, so the map answers for the second.
use crate::movement::NEIGHBOURS;
use crate::original_production::state::{SEA_ACCESS, SHORE};
use crate::WorldState;

/// The correction ([`WorldState::corrections`]) by which a city that does not reach open water can build no ship at all, by
/// whatever way it is ordered and whoever plays; an order for one was taken though no list offered it.
pub(crate) const SHIPS_ON_THE_SHORE: u64 = 1 << 42;

impl WorldState {
    /// Whether the city must do without this unit type, a ship, because it lies inland.
    pub(crate) fn too_far_inland(&self, rules: &tot_kit::Rules, city: usize, unit: usize) -> bool {
        self.corrections & SHIPS_ON_THE_SHORE != 0
            && rules.unit_domain(unit) == Some(2)
            && !self.reaches_open_water(city)
    }

    pub fn reaches_open_water(&self, city: usize) -> bool {
        let Some(c) = self.cities.get(city).filter(|c| c.city_id != 0) else {
            return false;
        };
        c.flags & SHORE != 0 && (c.flags & SEA_ACCESS != 0 || self.open_water_beside((c.x, c.y)))
    }

    /// One of the eight neighbours is a square of the sea that has another beside it.
    fn open_water_beside(&self, at: (u16, u16)) -> bool {
        self.sea_beside(at)
            .any(|sea| self.sea_beside(sea).next().is_some())
    }

    fn sea_beside(&self, (x, y): (u16, u16)) -> impl Iterator<Item = (u16, u16)> + '_ {
        let near = NEIGHBOURS.iter();
        let near = near.filter_map(move |&(dx, dy)| self.offset_tile(x, y, dx, dy));
        near.filter(|&(x, y)| {
            let terrain = self.map.terrain_at(x, y);
            terrain.is_some_and(|t| t & 0x0f == crate::movement::OCEAN_TERRAIN)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// In the cities of the installed scenarios the answer is that of the original's two flags, 2,911 of them. In nine
    /// the first flag stands alone although the lake beside them has two squares and more: it bears the number 63, which
    /// stood for all small waters together in the older game those files come from.
    #[test]
    fn the_map_answers_as_the_saved_flags() {
        let Ok(home) = std::env::var("CIVTOT_HOME") else {
            return;
        };
        let (mut same, mut other) = (0, Vec::new());
        let mut files = Vec::new();
        let mut folders = vec![std::path::PathBuf::from(home)];
        while let Some(folder) = folders.pop() {
            for entry in std::fs::read_dir(folder).into_iter().flatten().flatten() {
                let path = entry.path();
                let scenario = path.to_string_lossy().to_lowercase().ends_with(".scn");
                if path.is_dir() {
                    folders.push(path);
                } else if scenario {
                    files.push(path);
                }
            }
        }
        for path in files {
            let Ok(save) = tot_kit::parse_sav(&std::fs::read(&path).unwrap()) else {
                continue;
            };
            let w = crate::boot(&save, 1);
            let path = path.file_name().unwrap().to_string_lossy().to_string();
            for (i, c) in w.cities.iter().enumerate().filter(|c| c.1.city_id != 0) {
                let saved = c.flags & (SHORE | SEA_ACCESS) == SHORE | SEA_ACCESS;
                match w.reaches_open_water(i) == saved {
                    true => same += 1,
                    false => {
                        let small = |(x, y)| {
                            let i = w.map.stored_index(x, y);
                            i.is_some_and(|i| w.map.landmass[i] == 63)
                        };
                        let old = !saved && w.sea_beside((c.x, c.y)).all(small);
                        assert!(old, "{path}: {}", c.name);
                        other.push((path.clone(), c.name.clone()));
                    }
                }
            }
        }
        eprintln!("{same} the same, {} not: {other:?}", other.len());
        assert!(same > 100 * other.len(), "{same}: {other:?}");
    }

    /// Beside a lake of one square no ship is offered; a second square of water, or the flags of the original, change that.
    #[test]
    fn a_lake_of_one_square_is_no_open_water() {
        let mut w = crate::boot(&crate::tests_support::synthetic_save(), 1);
        w.map.terrain.fill(1);
        (w.cities[0].city_id, w.cities[0].flags) = (1, SHORE);
        let at = (w.cities[0].x, w.cities[0].y);
        assert!(!w.reaches_open_water(0));
        let flood = |w: &mut WorldState, from: (u16, u16)| {
            let next = NEIGHBOURS.iter().find_map(|&(dx, dy)| {
                let to = w.offset_tile(from.0, from.1, dx, dy)?;
                let i = w.map.stored_index(to.0, to.1)?;
                (to != at && w.map.terrain[i] != 10).then_some((to, i))
            });
            let (to, i) = next.unwrap();
            w.map.terrain[i] = 10;
            to
        };
        let lake = flood(&mut w, at);
        assert!(!w.reaches_open_water(0));
        flood(&mut w, lake);
        assert!(w.reaches_open_water(0));
        // By any order: a ship is refused inland, and nothing else is. Without the correction it was taken.
        let rules = tot_kit::parse_rules(
            "@UNITS\nSettlers, nil, 0, 1., 0, 0a, 1d, 1h, 1f, 3, 0, 5, nil, 000000000000000\n\
            Trireme, nil, 2, 3., 0, 1a, 1d, 1h, 1f, 4, 2, 4, nil, 000000000000000\n",
        );
        w.cities[0].owner = 1;
        let order = |w: &WorldState, item| {
            let mut w = w.clone();
            let order = crate::player::Order::SetProduction { city: 0, item };
            w.apply_order(&rules, None, 1, order)
        };
        let set = crate::player::OrderResult::ProductionSet;
        let mut inland = w.clone();
        inland.map.terrain.fill(1);
        for (corrections, refused) in [(0, false), (SHIPS_ON_THE_SHORE, true)] {
            (w.corrections, inland.corrections) = (corrections, corrections);
            assert_eq!(order(&inland, 0), set);
            assert_eq!(order(&inland, 1) != set, refused);
            assert_eq!(inland.can_build_by_rules(&rules, 1, 0, 1), !refused);
            assert_eq!(order(&w, 1), set);
        }
        // One that is under way is finished: the city's own step does not ask (`0x4c6210`).
        (inland.cities[0].building, inland.cities[0].shield_box) = (1, 900);
        let built = inland.production_step(&rules, 0);
        assert!(matches!(built, Some(crate::production::Built::Unit(_))));
        // The original looks once, when the city is founded.
        w.cities[0].flags = 0;
        assert!(!w.reaches_open_water(0));
        w.map.terrain.fill(1);
        w.cities[0].flags = SHORE;
        assert!(!w.reaches_open_water(0));
        w.cities[0].flags |= SEA_ACCESS;
        assert!(w.reaches_open_water(0));
    }
}
