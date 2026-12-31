//! What each civ last saw of the foreign cities it knows. A computer player that looks at an [`Observation`] is told of a city
//! under the fog what it was when somebody of its own last had it in sight, as a person's map is (`HumanSession::remember`):
//! whose it is, how large, with walls or without. A city that is gone stays until its place is seen again. The original's AI
//! asks for no observation and may see everything.
use crate::player::{CityView, Observation};
use crate::WorldState;
use std::collections::BTreeMap;

const WALLS: usize = 8;

#[derive(Debug, Clone)]
struct Seen {
    id: u32,
    view: CityView,
    walls: bool,
}

/// By civ the cities by slot, and how often the civ's tribe had begun anew: another tribe remembers nothing.
#[derive(Debug, Clone, Default)]
pub(crate) struct Recall([(u32, BTreeMap<usize, Seen>); 8]);

impl Recall {
    /// Puts what the civ remembers in the place of what it cannot see now.
    pub(crate) fn tell(
        &mut self,
        rules: &tot_kit::Rules,
        world: &WorldState,
        tribe: u32,
        obs: &mut Observation,
    ) {
        let (civ, known) = (obs.civ, &mut self.0[usize::from(obs.civ & 7)]);
        if known.0 != tribe {
            *known = (tribe, BTreeMap::new());
        }
        let known = &mut known.1;
        let sight = world.visible_indices(rules, civ);
        let sees = |x: u16, y: u16| match world.map.stored_index(x, y) {
            Some(i) => sight.binary_search(&i).is_ok(),
            None => world.sees_now(rules, civ, x, y),
        };
        known.retain(|&slot, seen| {
            let (x, y) = (seen.view.x, seen.view.y);
            let there = (world.cities.get(slot))
                .is_some_and(|c| c.city_id == seen.id && (c.x, c.y) == (x, y));
            there || !sees(x, y) && seen.view.owner != civ
        });
        let mut walled = Vec::new();
        for c in &mut obs.cities {
            let city = &world.cities[c.index];
            let old = known.get(&c.index).filter(|old| old.id == city.city_id);
            // Whoever loses a city knows who has it, as the news tells a person.
            let lost = old.is_some_and(|old| old.view.owner == civ);
            if c.owner == civ || lost || sees(c.x, c.y) {
                let seen = Seen {
                    id: city.city_id,
                    view: c.clone(),
                    walls: city.has_building(WALLS),
                };
                known.insert(c.index, seen);
            } else if let Some(old) = old {
                (c.owner, c.size) = (old.view.owner, old.view.size);
                c.name.clone_from(&old.view.name);
            } else {
                // Known since before the game began here: the size that the file remembers for the civ, and no word of walls.
                c.size = u16::from(city.known_sizes[usize::from(civ & 7)]).max(1);
                let (view, id) = (c.clone(), city.city_id);
                let walls = false;
                known.insert(c.index, Seen { id, view, walls });
            }
            if known[&c.index].walls {
                walled.push(c.index);
            }
        }
        let told = obs.cities.len();
        for (&slot, seen) in known.iter() {
            let is_told = (obs.cities[..told]).binary_search_by_key(&slot, |c| c.index);
            if slot < world.cities.len() && is_told.is_err() {
                obs.cities.push(seen.view.clone());
                walled.extend(seen.walls.then_some(slot));
            }
        }
        obs.cities.sort_by_key(|c| c.index);
        walled.sort_unstable();
        if let Some(closer) = &mut obs.closer {
            closer.walled = walled;
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::player::{Game, Observation, Order, Player};
    use std::sync::{Arc, Mutex};

    type Told = Arc<Mutex<Vec<Observation>>>;

    /// Keeps what it is told, and does nothing.
    struct Looks(Told);

    impl Player for Looks {
        fn act(&mut self, obs: &Observation) -> Order {
            self.0.lock().unwrap().push(obs.clone());
            Order::EndTurn
        }

        fn looks_closer(&self) -> bool {
            true
        }

        fn fresh(&self) -> Box<dyn Player> {
            Box::new(Looks(self.0.clone()))
        }
    }

    /// 32 by 32 squares, all plains and known to civ 1, which has a unit at (4, 4) and a city at (4, 6). Civ 2 has a city at (20, 20).
    fn game() -> (Game, Told) {
        let save = crate::tests_support::synthetic_save_bytes();
        let rules = tot_kit::parse_rules(include_str!("../tests/fixtures/campaign-rules.txt"));
        let mut g = Game::new("test.sav", &save, 1, rules, None).unwrap();
        let w = &mut g.world;
        (w.map.stored_w, w.map.stored_h) = (16, 32);
        let n = 16 * 32;
        w.map.terrain = vec![1; n];
        for flags in [
            &mut w.map.river,
            &mut w.map.special,
            &mut w.map.road,
            &mut w.map.rail,
        ] {
            *flags = vec![false; n];
        }
        for bytes in [
            &mut w.map.improvements,
            &mut w.map.fertility,
            &mut w.map.site_bits,
            &mut w.map.landmass,
        ] {
            *bytes = vec![0; n];
        }
        w.map.visible = vec![2; n];
        w.map.owner = vec![0xf; n];
        w.map.known_improvements = std::array::from_fn(|_| vec![0; n]);
        w.cities.truncate(3);
        let own = &mut w.cities[1];
        (own.x, own.y, own.owner, own.city_id, own.size) = (4, 6, 1, 8, 2);
        let other = &mut w.cities[2];
        (other.x, other.y, other.owner, other.city_id, other.size) = (28, 28, 2, 9, 2);
        let c = &mut w.cities[0];
        (c.x, c.y, c.owner, c.city_id) = (20, 20, 2, 7);
        (c.size, c.known_sizes, c.buildings) = (3, [3; 8], [0; 5]);
        w.units.truncate(1);
        let u = &mut w.units[0];
        (u.x, u.y, u.owner, u.id, u.type_id) = (4, 4, 1, 1, 1);
        w.ai_state.alive_mask = 0b111;
        let told = Told::default();
        g.players[1] = Some(Box::new(Looks(told.clone())));
        (g, told)
    }

    /// Owner, size and walls of the city as civ 1 is told in the next round; `None` where it hears of none.
    fn hears(g: &mut Game, told: &Told) -> Option<(u8, u16, bool)> {
        told.lock().unwrap().clear();
        g.play_turn();
        let all = told.lock().unwrap();
        let obs = all.first().expect("civ 1 is asked");
        let city = obs.cities.iter().find(|c| (c.x, c.y) == (20, 20))?;
        let walls = obs.closer.as_ref().unwrap().walled.contains(&city.index);
        Some((city.owner, city.size, walls))
    }

    fn walls(g: &mut Game) {
        g.world.cities[0].buildings[1] |= 1;
        assert!(g.world.cities[0].has_building(super::WALLS));
    }

    #[test]
    fn a_city_in_the_fog_is_what_was_last_seen_of_it() {
        // Issue 998: the file's remembered size, whatever the city is now, and no word of its walls.
        for grown in [false, true] {
            let (mut g, told) = game();
            if grown {
                g.world.cities[0].size = 7;
                walls(&mut g);
            }
            assert_eq!(hears(&mut g, &told), Some((2, 3, false)));
        }
        // Seen from beside it, then left, then changed.
        let (mut g, told) = game();
        g.world.cities[0].size = 5;
        walls(&mut g);
        (g.world.units[0].x, g.world.units[0].y) = (19, 19);
        assert_eq!(hears(&mut g, &told), Some((2, 5, true)));
        (g.world.units[0].x, g.world.units[0].y) = (4, 4);
        let c = &mut g.world.cities[0];
        (c.size, c.owner, c.buildings) = (9, 3, [0; 5]);
        assert_eq!(hears(&mut g, &told), Some((2, 5, true)));
        // Gone, but nobody has been there; then somebody has.
        g.world.cities[0].city_id = 0;
        assert_eq!(hears(&mut g, &told), Some((2, 5, true)));
        (g.world.units[0].x, g.world.units[0].y) = (19, 19);
        assert_eq!(hears(&mut g, &told), None);
    }

    #[test]
    fn who_loses_a_city_knows_its_new_owner() {
        let (mut g, told) = game();
        g.world.cities[0].owner = 1;
        assert_eq!(hears(&mut g, &told).map(|c| c.0), Some(1));
        let size = {
            let c = &mut g.world.cities[0];
            (c.owner, c.size) = (2, 6);
            c.size
        };
        assert_eq!(hears(&mut g, &told), Some((2, size, false)));
        g.world.cities[0].size = 8;
        assert_eq!(hears(&mut g, &told), Some((2, size, false)));
    }

    #[test]
    fn another_tribe_in_the_slot_remembers_nothing() {
        let (mut g, told) = game();
        (g.world.units[0].x, g.world.units[0].y) = (19, 19);
        g.world.cities[0].size = 5;
        assert_eq!(hears(&mut g, &told), Some((2, 5, false)));
        (g.world.units[0].x, g.world.units[0].y) = (4, 4);
        let mut obs = g.world.observe(&g.rules, 1, None);
        g.recall.tell(&g.rules, &g.world, 1, &mut obs);
        assert_eq!(obs.cities[0].size, 3);
    }
}
