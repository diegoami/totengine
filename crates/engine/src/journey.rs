//! Go To across maps (#331), for a person's units in games on all maps. **Policy throughout:** the original's G lists the
//! cities of the current map alone, and its Go To knows no other.
//!
//! A journey is an ordinary Go To ([`crate::goto`]) to the next passage, in parts, the command to cross ([`crate::crossing`])
//! there, and so on to the place. The way is the one with the fewest steps over all maps ([`WorldState::flood`]), and it is
//! looked for again after every crossing. Passages are the transporters on tiles the civ has seen that the unit may use,
//! and every place where the unit crosses by itself. Like the original's own search it goes by the true map, not by what
//! the person has seen, but for the transporters.
//!
//! A crossing takes movement left, as the command does: a unit that comes to the passage without waits there until the
//! next turn. Where it is not let in, its orders end; so they do for all that ends an ordinary Go To. Like the Go To itself
//! a journey is not part of the round's checksum.

use std::collections::VecDeque;
use tot_kit::Rules;

use crate::goto::{is_goto, GOTO};
use crate::movement::{NEIGHBOURS, OCEAN_TERRAIN};
use crate::several_maps::{map_of, row_on, same_map, without_map};
use crate::unit_orders::NONE;
use crate::WorldState;

pub(crate) const NO_WAY_THERE: &str = "no known way to that world";

/// Where a unit is bound for by way of another map. It counts as long as the unit is under a Go To to `passage`, the end of
/// the part it walks now.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Journey {
    unit: u32,
    pub(crate) passage: (u16, u16),
    pub(crate) to: (u16, u16),
}

/// The walk is given to the step finder in parts of so many steps: it searches no farther than 23, and is lost now and then
/// where it has to guess.
const PART: usize = 15;
const NOWHERE: u32 = u32::MAX;

/// Every tile a unit can come to, by its place in the map's lists, with the one before it on the way; the first has itself.
pub(crate) struct Flood(Vec<u32>);

impl Flood {
    pub(crate) fn reaches(&self, tile: usize) -> bool {
        self.0.get(tile).is_some_and(|&from| from != NOWHERE)
    }

    /// The tiles of the way there, the first one and the last included; empty where there is none.
    fn way(&self, mut tile: usize) -> Vec<usize> {
        let mut way = Vec::new();
        while self.reaches(tile) {
            way.push(tile);
            let from = self.0[tile] as usize;
            if from == tile {
                break;
            }
            tile = from;
        }
        way.reverse();
        way
    }
}

/// How a type goes from map to map.
struct Passes {
    /// The pairs of maps by a transporter, and by itself.
    by_site: Vec<(usize, usize)>,
    by_itself: Vec<(usize, usize)>,
}

impl WorldState {
    fn place_of(&self, tile: usize) -> (u16, u16) {
        let (row, column) = (tile / self.map.stored_w, tile % self.map.stored_w);
        let y = (row % self.map.stored_h) as u16;
        let x = 2 * column as u16 + (y & 1);
        (x, row_on(row / self.map.stored_h, y))
    }

    fn passes(&self, rules: &Rules, kind: usize) -> Passes {
        let links = rules.transport_relationships();
        let barred = rules.unit_map_field(kind, 1);
        let pairs = |field: usize| -> Vec<(usize, usize)> {
            let may = self.links_of(rules, kind, field);
            let links = links.iter().take(16).enumerate();
            let links = links.filter(|(i, _)| may >> i & 1 != 0);
            links
                .flat_map(|(_, &(a, b))| [(a, b), (b, a)])
                .map(|(a, b)| (usize::from(a), usize::from(b)))
                .collect()
        };
        let mut by_itself = pairs(5);
        by_itself.retain(|&(_, to)| barred >> to & 1 == 0);
        Passes {
            by_site: pairs(4),
            by_itself,
        }
    }

    /// Where the unit can come to from here over all maps, by the fewest steps.
    pub(crate) fn flood(&self, rules: &Rules, unit: usize) -> Flood {
        let map = &self.map;
        let u = &self.units[unit];
        let kind = usize::from(u.type_id);
        let domain = rules.unit_domain(kind).unwrap_or(0);
        let anywhere = rules.unit_advanced_flags(kind) & crate::coast_goto::STANDS_ANYWHERE != 0;
        let closed: Vec<u16> = (0..map.maps())
            .map(|m| crate::terrain_work::closed_terrains(rules, m))
            .collect();
        let mut cities = std::collections::HashMap::new();
        for c in self.cities.iter().filter(|c| c.city_id != 0) {
            if let Some(i) = map.stored_index(c.x, c.y) {
                cities.insert(i, (c.owner & 15) as u8);
            }
        }
        let sea = |i: usize| map.terrain[i] & 15 == OCEAN_TERRAIN;
        let stands = |i: usize| {
            let on = i / (map.stored_w * map.stored_h);
            let shut = closed[on] >> (map.terrain[i] & 15) & 1 != 0 && !anywhere;
            let city = cities.get(&i);
            city.is_none_or(|&owner| owner == u.owner)
                && match domain {
                    0 => !sea(i) && !shut,
                    2 => (sea(i) && !shut) || city.is_some(),
                    _ => true,
                }
        };
        let passes = self.passes(rules, kind);
        let mut sites = std::collections::HashMap::new();
        for site in self.transporters.iter().filter(|s| s.tag != -1) {
            let (x, y, _) = site.ends[0];
            for (_, _, on) in site.ends {
                let (Ok(from), Ok(to)) = (usize::try_from(on), usize::try_from(site.far_end(on)))
                else {
                    continue;
                };
                let near = map.stored_index(x as u16, row_on(from, y as u16));
                let near = near.filter(|&i| map.improvements[i] & 0x82 == 0x82);
                if let Some(i) = near.filter(|&i| map.visible[i] >> u.owner & 1 != 0) {
                    sites.entry(i).or_insert((from, to));
                }
            }
        }
        let mut found = Flood(vec![NOWHERE; map.terrain.len()]);
        let Some(start) = map.stored_index(u.x, u.y) else {
            return found;
        };
        found.0[start] = start as u32;
        let mut next = VecDeque::from([start]);
        while let Some(i) = next.pop_front() {
            let (x, y) = self.place_of(i);
            for (dx, dy) in NEIGHBOURS {
                let beside = self.offset_tile(x, y, dx, dy);
                let beside = beside.and_then(|(x, y)| map.stored_index(x, y));
                if let Some(j) = beside.filter(|&j| !found.reaches(j)) {
                    // A place is come to where the unit cannot stay, too: a Go To may lead to a rival's city.
                    found.0[j] = i as u32;
                    if stands(j) {
                        next.push_back(j);
                    }
                }
            }
            if cities.contains_key(&i) {
                continue;
            }
            let here = map_of(y);
            let mut across = |to: usize, by_itself: bool| {
                let there = map.stored_index(x, row_on(to, without_map(y)));
                let Some(j) = there.filter(|&j| !found.reaches(j)) else {
                    return;
                };
                let shut = closed[to] >> (map.terrain[j] & 15) & 1 != 0 && !anywhere;
                let alike = !by_itself || !matches!(domain, 0 | 2) || sea(i) == sea(j);
                if !shut && alike && !(by_itself && cities.contains_key(&j)) {
                    found.0[j] = i as u32;
                    next.push_back(j);
                }
            };
            if let Some(&(_, to)) = sites.get(&i).filter(|pair| passes.by_site.contains(pair)) {
                across(to, false);
            } else {
                for &(_, to) in passes.by_itself.iter().filter(|p| p.0 == here) {
                    if to != here && to < map.maps() {
                        across(to, true);
                    }
                }
            }
        }
        found
    }

    /// The next part of the way to a place: up to where the unit walks, and the map it crosses to from where it stands now.
    /// `None` where there is no way.
    fn next_part(
        &self,
        rules: &Rules,
        unit: usize,
        to: (u16, u16),
    ) -> Option<((u16, u16), Option<usize>)> {
        let tile = self.map.stored_index(to.0, to.1)?;
        let way = self.flood(rules, unit).way(tile);
        let way: Vec<(u16, u16)> = way.into_iter().map(|i| self.place_of(i)).collect();
        let start = *way.first()?;
        let on = way.iter().take_while(|at| same_map(at.1, start.1)).count();
        let across = way.get(on).filter(|_| on == 1).map(|at| map_of(at.1));
        Some((way[(on - 1).min(PART)], across))
    }

    /// Whether a Go To there needs a passage: to another map, or over water for a unit of the land.
    fn needs_a_passage(&self, rules: &Rules, unit: usize, to: (u16, u16)) -> bool {
        let u = &self.units[unit];
        if self.map.maps() < 2 || !self.is_human(u.owner) {
            return false;
        }
        let ground = |at: (u16, u16)| {
            let i = self.map.stored_index(at.0, at.1)?;
            Some(self.map.landmass[i])
        };
        !same_map(u.y, to.1)
            || rules.unit_domain(u.type_id.into()) == Some(0) && ground((u.x, u.y)) != ground(to)
    }

    /// The journey the unit is on, if it goes on with it.
    pub(crate) fn journey_of(&self, unit: usize) -> Option<Journey> {
        let j = *self.journeys.get(&unit)?;
        let u = &self.units[unit];
        (u.id == j.unit && is_goto(u.orders) && u.goto == Some(j.passage)).then_some(j)
    }

    /// The first part of a Go To: where the unit has to walk now. With a passage on the way the journey is kept.
    pub(crate) fn plan_journey(
        &mut self,
        rules: &Rules,
        unit: usize,
        to: (u16, u16),
    ) -> Result<(u16, u16), &'static str> {
        self.journeys.remove(&unit);
        if !self.needs_a_passage(rules, unit, to) {
            return Ok(to);
        }
        let here = self.units[unit].y;
        match self.set_out(rules, unit, to) {
            None if same_map(here, to.1) => Ok(to),
            way => way.ok_or(NO_WAY_THERE),
        }
    }

    fn set_out(&mut self, rules: &Rules, unit: usize, to: (u16, u16)) -> Option<(u16, u16)> {
        let (passage, _) = self.next_part(rules, unit, to)?;
        let journey = Journey {
            unit: self.units[unit].id,
            passage,
            to,
        };
        self.journeys.insert(unit, journey);
        Some(passage)
    }

    /// A unit under a Go To has come to the end of a part of its journey: it crosses if the next one is on another map, and
    /// has that part, or its orders end. False where there is nothing of that kind to do. The unit has movement left.
    pub(crate) fn go_through(&mut self, rules: &Rules, unit: usize) -> bool {
        let u = &self.units[unit];
        let (id, civ) = (u.id, u.owner);
        let journey = self.journey_of(unit);
        let Some(j) = journey.filter(|j| (u.x, u.y) == j.passage) else {
            return false;
        };
        self.journeys.remove(&unit);
        let orders = u.orders;
        // What was built or lost since is known now.
        let goes = match self.next_part(rules, unit, j.to) {
            Some((_, Some(map))) => self.cross_to(rules, civ, unit, map).is_ok(),
            Some(_) => true,
            None => false,
        };
        if self.units[unit].id != id {
            return true;
        }
        let u = &mut self.units[unit];
        // Whoever meets somebody there wakes, as at a step.
        if !goes || u.orders != orders || (u.x, u.y) == j.to {
            u.orders = NONE;
            return true;
        }
        let next = self.set_out(rules, unit, j.to);
        let u = &mut self.units[unit];
        u.orders = if next.is_some() { GOTO } else { NONE };
        u.goto = next.or(u.goto);
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn midgard() -> Option<(WorldState, Rules)> {
        let home = std::path::PathBuf::from(std::env::var_os("CIVTOT_HOME")?);
        let read = |rel: &str| std::fs::read(home.join(rel)).ok();
        let mut rules = tot_kit::parse_rules(&String::from_utf8_lossy(&read("Midgard/Rules.txt")?));
        crate::several_maps::add_ground(&mut rules);
        let sav = tot_kit::parse_sav(&read("Midgard/Midgard.SCN")?).unwrap();
        let mut w = crate::several_maps::boot_all_maps(&sav, 5);
        w.start_turn(&rules);
        Some((w, rules))
    }

    /// Nobody is there but the unit, of a person who has seen everything.
    fn alone(w: &mut WorldState, rules: &Rules, kind: usize, at: (u16, u16)) -> usize {
        for u in &mut w.units {
            u.id = 0;
        }
        w.human_mask = 1 << 3;
        w.map.visible.fill(0xFF);
        let unit = w.spawn_unit(rules, kind, 3, at.0, at.1).unwrap();
        w.units[unit].moves_left = 3;
        unit
    }

    /// Turns until the orders end, and the maps the unit was on.
    fn walk(w: &mut WorldState, rules: &Rules, unit: usize) -> (usize, Vec<usize>) {
        let mut maps = vec![map_of(w.units[unit].y)];
        let mut turns = 1;
        while is_goto(w.units[unit].orders) {
            turns += 1;
            assert!(turns < 200, "a journey without end: {:?}", w.units[unit]);
            w.units[unit].moves_left = 3;
            w.advance_goto(rules, unit);
            let map = map_of(w.units[unit].y);
            if maps.last() != Some(&map) {
                maps.push(map);
            }
        }
        (turns, maps)
    }

    /// From near each transporter of the first map a walker goes to places around its other end, through it, and back.
    #[test]
    fn a_person_goes_to_another_map() {
        let Some((world, rules)) = midgard() else {
            eprintln!("skipping: Midgard not installed");
            return;
        };
        // The H Warrior goes by transporters alone.
        let kind = 2;
        let (mut came, mut none, mut through, mut longest) = (0, 0, 0, 0);
        for site in world.transporters.clone() {
            let (x, y, _) = site.ends[0];
            let (x, y) = (x as u16, y as u16);
            for (from, to) in [(0, 2), (2, 0)] {
                let at = (x, row_on(from, y));
                let mut w = world.clone();
                let unit = alone(&mut w, &rules, kind, at);
                // The farthest places that can be come to from here on each of the two maps.
                let flood = w.flood(&rules, unit);
                let find = |map: usize, straight: bool| {
                    (0..w.map.terrain.len()).rev().find(|&i| {
                        let place = w.place_of(i);
                        let open = w.map.terrain[i] & 15 != OCEAN_TERRAIN
                            && !crate::terrain_work::impassable(&rules, w.map.ground(i))
                            && w.city_at(place.0, place.1).is_none();
                        map_of(place.1) == map
                            && open
                            && flood.reaches(i)
                            && straight
                                == flood
                                    .way(i)
                                    .iter()
                                    .all(|&i| map_of(w.place_of(i).1) == from)
                    })
                };
                let (Some(start), Some(goal)) = (find(from, true), find(to, false)) else {
                    none += 1;
                    continue;
                };
                let (start, goal) = (w.place_of(start), w.place_of(goal));
                w.units[unit].x = start.0;
                w.units[unit].y = start.1;
                // As a step to the place leaves it.
                let i = w.map.stored_index(start.0, start.1).unwrap();
                w.map.owner[i] = 3;
                w.start_goto(&rules, 3, unit, goal).unwrap();
                let (turns, maps) = walk(&mut w, &rules, unit);
                assert_eq!(
                    (w.units[unit].x, w.units[unit].y),
                    goal,
                    "{start:?} {maps:?}"
                );
                through += usize::from(maps.len() > 1);
                longest = longest.max(turns);
                assert!(w.journeys.is_empty());
                came += 1;
            }
        }
        println!(
            "{came} journeys, {none} places without a way, {through} over turns, up to {longest}"
        );
        assert!(came >= 10 && through >= 5);
    }

    /// What is not known does not help, a rival's stone in the way ends the orders, and a new order the journey.
    #[test]
    fn a_journey_ends_with_its_orders() {
        let Some((mut w, rules)) = midgard() else {
            eprintln!("skipping: Midgard not installed");
            return;
        };
        let (x, y, _) = w.transporters[3].ends[0];
        let at = (x as u16, y as u16);
        let below = (at.0, row_on(2, at.1));
        let unit = alone(&mut w, &rules, 2, at);
        let i = w.map.stored_index(at.0, at.1).unwrap();
        let mut unseen = w.clone();
        unseen.map.visible[i] = 0;
        for t in &mut unseen.transporters {
            t.tag = if t.ends[0].0 == x { t.tag } else { -1 };
        }
        assert_eq!(unseen.start_goto(&rules, 3, unit, below), Err(NO_WAY_THERE));
        assert!(!is_goto(unseen.units[unit].orders));

        // It stands on the passage: it goes through at once, or waits for a turn with movement.
        let mut tired = w.clone();
        tired.units[unit].moves_left = 0;
        tired.start_goto(&rules, 3, unit, below).unwrap();
        assert_eq!((tired.units[unit].x, tired.units[unit].y), at);
        assert!(tired.journey_of(unit).is_some());
        let mut stopped = tired.clone();
        stopped.units[unit].orders = crate::unit_orders::SENTRY;
        assert!(stopped.journey_of(unit).is_none(), "another order ends it");
        tired.units[unit].moves_left = 3;
        tired.advance_goto(&rules, unit);
        assert_eq!((tired.units[unit].x, tired.units[unit].y), below);
        assert!(!is_goto(tired.units[unit].orders));

        let mut barred = w.clone();
        barred.spawn_unit(&rules, 2, 5, below.0, below.1).unwrap();
        assert!(barred.start_goto(&rules, 3, unit, below).is_err());
        assert_eq!((barred.units[unit].x, barred.units[unit].y), at);
        assert!(barred.journeys.is_empty());
    }

    /// Who crosses by itself needs no transporter; and a computer's Go To knows no other map.
    #[test]
    fn a_flier_goes_through_the_clouds() {
        let Some((mut w, rules)) = midgard() else {
            eprintln!("skipping: Midgard not installed");
            return;
        };
        let city = w.cities.iter().find(|c| c.city_id != 0 && map_of(c.y) == 3);
        let goal = city.map(|c| (c.x, c.y)).unwrap();
        for c in &mut w.cities {
            if (c.x, c.y) == goal {
                c.owner = 3;
            }
        }
        w.transporters.clear();
        let unit = alone(&mut w, &rules, 70, (68, 86));
        let list = w.goto_city_list(&rules, unit, false);
        assert!(list
            .cities
            .iter()
            .any(|&c| (w.cities[c].x, w.cities[c].y) == goal));
        let mut computer = w.clone();
        computer.human_mask = 0;
        let list = computer.goto_city_list(&rules, unit, true).cities;
        assert!(list.iter().all(|&c| map_of(computer.cities[c].y) == 0));
        assert!(computer.start_goto(&rules, 3, unit, goal).is_err());
        assert!(computer.journeys.is_empty());
        w.start_goto(&rules, 3, unit, goal).unwrap();
        let (_, maps) = walk(&mut w, &rules, unit);
        assert_eq!((w.units[unit].x, w.units[unit].y), goal);
        assert!(maps.ends_with(&[3]) || map_of(goal.1) == 3, "{maps:?}");
    }
}
