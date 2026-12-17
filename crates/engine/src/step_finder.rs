//! The original's Go To step finder (#562, eleventh slice), from the unpatched
//! `civ2.bak` routine `0x48e615(unit)` executed headlessly by
//! `tools/gotostep_check.py` (`docs/evidence/gotostep*`, evidence README
//! §Go To step finder).
//!
//! It is the routine behind the human's Go To step (`0x4a3369`) and the AI's
//! move planner (`0x50a87f`): it reads the unit's destination (record
//! `+0x14`/`+0x16`, [`crate::Unit::goto`]) and answers the direction `0..7` of
//! the next step ([`crate::movement::NEIGHBOURS`] order), or -1, and when it
//! gives up it also changes the unit ([`StepAnswer`]). The caller leaves the
//! unit's civ for the route search in `0x5d5850`: its owner, or -1 for the
//! orders with bit `0x10` ([`StepRequest::civ`]); the counting-steps and
//! roads-only flags `0x5d584c`/`0x5d5854` are 0.
//!
//! # What it does
//!
//! 1. No answer (and no change) for a destination off the map or on the unit's
//!    own tile.
//! 2. A destination one step away: the direction by the signs of the offset
//!    (`0x48c880`), the x offset corrected through the seam.
//! 3. An air unit goes straight on to the greedy choice. Any other unit asks
//!    the route search ([`crate::pathfinder`], `0x48c9c5`) with budget 999
//!    when the destination is under 23 steps away (`0x566c40`, half the sum
//!    of the offsets), and an answer of 0 or more is the result. The rest
//!    (too far, or the search failed) is the coarse-region fallback `0x48dd22`.
//! 4. The greedy choice: for each of the eight neighbours a score of
//!    `((straight << 2) + |rest dx| + |rest dy| + cost) << 2`, plus 1 when
//!    the neighbour holds units and `straight` is not 0; the lowest wins, the
//!    first on a tie. `straight` is `2 * long - (half - short + 1)` of the
//!    offset that remains after the step (`long`, `short` the larger and the
//!    smaller of `|dx|`, `|dy|`, `half` their half sum), and a human's unit
//!    skips a neighbour whose `straight` exceeds the current tile's. A
//!    neighbour must be on the map; an air unit avoids known cities except
//!    the destination; a tile with units of another civ is refused unless
//!    the unit is on its own domain and either does not start in a
//!    zone of control (`0x56b307`: units of a civ that is not an ally
//!    beside the tile, on the same kind of terrain, the tile not a city), or
//!    ignores it (type flag `0x02`), or is an air unit; and an own city on a
//!    tile owned by another civ is allowed only as the destination. A
//!    land unit's step costs: 1 along rail (the unit's tile and the next),
//!    4 along road, 4 along a river for a diagonal step, and otherwise the
//!    terrain's move cost times the road multiplier times 4 when the unit
//!    has more than one move (`0x568da2`), else the multiplier times 4; a
//!    sea or air unit pays the multiplier times 4.
//! 5. When the step is the reverse of the planner's last direction
//!    ([`StepRequest::last_direction`], record `+0x0d`) for an air-free unit
//!    that has moved, or no neighbour was found, the unit's orders are
//!    cleared (`+0x11 = 0xff`); a human's unit then only spends its movement
//!    (`0x56cddc`) if the record flag `0x8000` is set (and clears it); any
//!    other civ's unit always does; the answer is -1.
//!
//! # Verified, and what is not
//!
//! 800 native contexts (2,355 queries, 48 of 55 mutations killed; the seven
//! survivors cannot change an answer) match the answer and the three changes.
//! Declared limits of the port:
//!
//! * The coarse-region fallback `0x48dd22` is ported ([`crate::region`],
//!   `tools/region_check.py`, 50 x 34 worlds where a destination can be 23 or
//!   more steps away) and runs when the finder is given region maps
//!   ([`WorldState::step_finder_regions`]). [`WorldState::step_finder`] passes
//!   none, which is what the 20 x 20 probe above did (empty maps answer 0 and
//!   leave the destination alone). The human's Go To builds the maps on first
//!   use ([`crate::region::RegionCache::lazy`]).
//! * Tile facts come from the real world (the original reads the live map
//!   with map index `0x6762f8`); the record's `+0x0d` and flag `0x8000` are
//!   request inputs because the engine keeps neither.
//! * The route search keeps the declared limits of [`crate::pathfinder`].

use crate::movement::NEIGHBOURS;
use crate::pathfinder::{PathCache, Route};
use crate::region::RegionCache;
use crate::WorldState;
use tot_kit::Rules;

/// Destinations this far (`0x17` steps) or farther skip the route search.
const FAR: i32 = 0x17;
/// The route search's budget (`0x3e7`).
const BUDGET: i32 = 999;
const OCEAN: u8 = 10;
const FLAG_ROAD: u8 = 0x10;
const FLAG_RAIL: u8 = 0x20;
/// Type flag `+4 & 2`: the unit ignores zones of control.
const IGNORES_ZOC: u32 = 0x02;
/// The initial best score (`0x270f`).
const WORST: i32 = 9999;
const ALLIED: u32 = 8;

/// What the callers leave for the step finder besides the unit itself.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct StepRequest {
    /// `0x5d5850`: the civ for the route search, or none (-1).
    pub civ: Option<u8>,
    /// Record `+0x0d` when it is not negative: the planner's last direction.
    pub last_direction: Option<u8>,
    /// Whether the unit has spent movement this turn (record `+0x0a != 0`).
    pub spent: bool,
    /// Record flag `0x8000`.
    pub flag_8000: bool,
}

/// The direction and what the routine did to the unit.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StepAnswer {
    /// The direction `0..7`, or -1.
    pub direction: i32,
    /// The unit's orders were cleared (`+0x11 = 0xff`).
    pub clear_orders: bool,
    /// The rest of the unit's movement was spent (`0x56cddc`).
    pub spend_movement: bool,
    /// The record flag `0x8000` was cleared.
    pub clear_flag: bool,
}

impl StepAnswer {
    fn quiet(direction: i32) -> Self {
        StepAnswer {
            direction,
            clear_orders: false,
            spend_movement: false,
            clear_flag: false,
        }
    }
}

/// `0x48c880`: the direction whose offset has the signs of `(dx, dy)`.
fn direction_of(dx: i32, dy: i32) -> i32 {
    let mut found = 8;
    for (i, &(nx, ny)) in NEIGHBOURS.iter().enumerate() {
        if nx.signum() == dx.signum() && ny.signum() == dy.signum() {
            found = i as i32;
        }
    }
    found
}

/// How far an offset is from a straight line: `2 * long - (half - short + 1)`.
fn straightness(dx: i32, dy: i32) -> i32 {
    let (a, b) = (dx.abs(), dy.abs());
    let half = (a + b) >> 1;
    if b < a {
        2 * a - (half - b + 1)
    } else {
        2 * b - (half - a + 1)
    }
}

impl WorldState {
    /// `0x566c40`: half the sum of the offsets, x the short way round.
    pub(crate) fn half_distance(&self, a: (i32, i32), b: (i32, i32)) -> i32 {
        (self.x_distance(a.0, b.0) + (a.1 - b.1).abs()) >> 1
    }

    /// `0x57042e`: the owner of the city on a tile.
    pub(crate) fn city_owner_at(&self, i: usize) -> Option<u8> {
        let owner = self.map.owner[i] & 0x0F;
        (self.map.improvements[i] & 0xC2 == 2 && owner != 0x0F).then_some(owner)
    }

    /// `0x57054f`: the owner of the units on a tile.
    pub(crate) fn unit_owner_at(&self, i: usize) -> Option<u8> {
        let owner = self.map.owner[i] & 0x0F;
        (self.map.improvements[i] & 1 != 0 && owner != 0x0F).then_some(owner)
    }

    /// `0x56b307`: units of a civ that is neither `civ` nor its ally on a
    /// neighbour of the same kind of terrain, the tile itself not a city.
    fn zone_of_control(&self, at: (i32, i32), civ: u8) -> bool {
        let Some(i) = self.index(at.0, at.1) else {
            return false;
        };
        if self.city_owner_at(i).is_some() {
            return false;
        }
        let ocean = self.map.terrain[i] == OCEAN;
        NEIGHBOURS.iter().any(|&(dx, dy)| {
            self.index(self.wrap_x(at.0 + dx), at.1 + dy)
                .is_some_and(|n| {
                    self.unit_owner_at(n).is_some_and(|owner| {
                        owner != civ
                            && (self.map.terrain[n] == OCEAN) == ocean
                            && self.diplomacy[usize::from(civ & 7)][usize::from(owner & 7)] & ALLIED
                                == 0
                    })
                })
        })
    }

    /// The original's Go To step finder `0x48e615`: see the module
    /// documentation. `cache` is the route search's cost map.
    pub fn step_finder(
        &self,
        rules: &Rules,
        cache: &mut PathCache,
        unit: usize,
        req: &StepRequest,
    ) -> StepAnswer {
        self.step_finder_regions(rules, cache, &mut RegionCache::absent(), unit, req)
    }

    /// [`Self::step_finder`] with the coarse region maps the fallback reads
    /// (absent: maps with no link, where the fallback answers 0 and leaves the
    /// destination alone).
    pub fn step_finder_regions(
        &self,
        rules: &Rules,
        cache: &mut PathCache,
        regions: &mut RegionCache,
        unit: usize,
        req: &StepRequest,
    ) -> StepAnswer {
        let Some(u) = self.units.get(unit).filter(|u| u.id != 0) else {
            return StepAnswer::quiet(-1);
        };
        let from = (i32::from(u.x), i32::from(u.y));
        let goal = u
            .goto
            .map_or((-1, -1), |g| (i32::from(g.0), i32::from(g.1)));
        if self.index(goal.0, goal.1).is_none() || goal == from {
            return StepAnswer::quiet(-1);
        }
        let t = usize::from(u.type_id);
        let owner = u.owner;
        let domain = rules.unit_domain(t);
        let (air, sea) = (domain == Some(1), domain == Some(2));
        let human = self.human_mask & (1 << (owner & 7)) != 0;
        let width = self.logical_width();
        // The offset, corrected through the seam at the map's edge columns.
        let mut dx = goal.0 - from.0;
        if self.wraps() {
            if width - 2 <= goal.0 && from.0 <= 1 {
                dx = -1;
            }
            if goal.0 <= 1 && width - 2 <= from.0 {
                dx = 1;
            }
        }
        let dy = goal.1 - from.1;
        if self.half_distance(from, goal) <= 1 {
            return StepAnswer::quiet(direction_of(dx, dy));
        }
        if !air && self.half_distance(from, goal) < FAR {
            let found = self.route_search(
                rules,
                cache,
                &Route {
                    type_id: u.type_id,
                    civ: req.civ,
                    from: (u.x, u.y),
                    to: (goal.0 as u16, goal.1 as u16),
                    budget: BUDGET,
                    by_steps: false,
                    roads_only: false,
                },
            );
            if found.direction >= 0 {
                return StepAnswer::quiet(found.direction);
            }
        }
        // The coarse-region fallback 0x48dd22: a waypoint through the region
        // maps, searched for when it is near; the greedy choice then heads for
        // it (the finder's destination global is the waypoint). An aircraft
        // skips it, so the ask is guarded by the domain and its cache stays
        // unbuilt (#727).
        let mut goal = goal;
        if !air {
            if let Some(regions) = regions.get(self, rules) {
                let fb = self.region_fallback(rules, cache, regions, from, goal, u.type_id);
                if fb.found {
                    goal = fb.target;
                    if self.half_distance(from, goal) < FAR {
                        let found = self.route_search(
                            rules,
                            cache,
                            &Route {
                                // The distance routine leaves its stand-in type in the global.
                                type_id: fb.search_type.unwrap_or(u.type_id),
                                civ: req.civ,
                                from: (u.x, u.y),
                                to: (goal.0 as u16, goal.1 as u16),
                                budget: BUDGET - 1,
                                by_steps: false,
                                roads_only: false,
                            },
                        );
                        if found.direction >= 0 {
                            return StepAnswer::quiet(found.direction);
                        }
                    }
                }
            }
        }
        self.greedy_step(rules, unit, req, goal, human, sea, air)
    }

    /// The greedy choice among the eight neighbours (`0x48e8e9`..`0x48f001`).
    #[allow(clippy::too_many_arguments)]
    fn greedy_step(
        &self,
        rules: &Rules,
        unit: usize,
        req: &StepRequest,
        goal: (i32, i32),
        human: bool,
        sea: bool,
        air: bool,
    ) -> StepAnswer {
        let u = &self.units[unit];
        let from = (i32::from(u.x), i32::from(u.y));
        let t = usize::from(u.type_id);
        let owner = u.owner;
        let width = self.logical_width();
        let mult = rules.road_multiplier().unwrap_or(3) as i32;
        let mut dx = goal.0 - from.0;
        let dy = goal.1 - from.1;
        let mut a = dx.abs();
        if self.wraps() && width >> 1 < a {
            a = width - a;
            dx = if dx < 0 { a } else { -a };
        }
        if dx == 0 && dy == 0 {
            return StepAnswer {
                direction: -1,
                clear_orders: true,
                spend_movement: true,
                clear_flag: false,
            };
        }
        let bound = straightness(dx, dy);
        let Some(start) = self.index(from.0, from.1) else {
            return StepAnswer::quiet(-1);
        };
        let start_flags = self.map.improvements[start];
        let (start_road, start_rail) = (start_flags & FLAG_ROAD != 0, start_flags & FLAG_RAIL != 0);
        let start_river = self.map.river[start];
        let start_zoc = self.zone_of_control(from, owner);
        let ignores_zoc = rules.unit_flags(t).unwrap_or(0) & IGNORES_ZOC != 0;
        let enough_moves = || {
            let thirds = self.movement_allowance(rules, t, owner, u.damage) as i32;
            thirds * mult / 3 > mult
        };
        let mut best = WORST;
        let mut direction = 8;
        for (i, &(sx, sy)) in NEIGHBOURS.iter().enumerate() {
            let (nx, ny) = (self.wrap_x(from.0 + sx), from.1 + sy);
            let (rx, ry) = (dx - sx, dy - sy);
            let straight = straightness(rx, ry);
            if human && straight > bound {
                continue;
            }
            let Some(n) = self.index(nx, ny) else {
                continue;
            };
            if air && self.map.improvements[n] & 0x42 == 0x42 && self.map.owner[n] & 0x0F != 0x0F {
                // A known city (0x5704a5) is avoided unless it is the target.
                if (nx, ny) != goal {
                    continue;
                }
            }
            let terrain = self.map.terrain[n] & 0x0F;
            let present = self.unit_owner_at(n);
            let own_or_free = present.is_none_or(|o| o == owner);
            let mut passes = false;
            if own_or_free {
                // 0x48ec47: the same kind of terrain, outside a zone of control
                // or ignoring it; any terrain for an air unit (0x48eca3).
                passes = if (terrain == OCEAN) == sea {
                    !start_zoc || !self.zone_of_control((nx, ny), owner) || ignores_zoc || air
                } else {
                    air
                };
            }
            if !passes {
                // 0x48ecc6: an own city may be entered when it is the goal.
                passes = self.city_owner_at(n) == Some(owner) && (nx, ny) == goal;
            }
            if !passes {
                continue;
            }
            let flags = self.map.improvements[n];
            let step = if sea || air {
                mult << 2
            } else if start_rail && flags & FLAG_RAIL != 0 {
                1
            } else if (start_road && flags & FLAG_ROAD != 0)
                // A diagonal step along a river costs the same as a road step.
                || (start_river
                    && self.map.river[n]
                    && self.x_distance(from.0, nx) == 1
                    && (from.1 - ny).abs() == 1)
            {
                4
            } else if enough_moves() {
                (rules.terrain_move_cost(usize::from(terrain)).unwrap_or(0) as i32 * mult) << 2
            } else {
                mult << 2
            };
            let mut score = ((straight << 2) + ry.abs() + rx.abs() + step) << 2;
            if straight != 0 && present.is_some() {
                score += 1;
            }
            if best > score {
                best = score;
                direction = i as i32;
            }
        }
        let oscillates = req
            .last_direction
            .is_some_and(|last| i32::from(last ^ 4) == direction)
            && !air
            && req.spent;
        if oscillates || direction == 8 {
            let spend = !human || req.flag_8000;
            return StepAnswer {
                direction: -1,
                clear_orders: true,
                spend_movement: spend,
                clear_flag: human && req.flag_8000,
            };
        }
        StepAnswer::quiet(direction)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pathfinder::tests::{list, numbers, rules, type_field, world};

    /// The probe's types in the order of its zone-of-control column.
    const ZOC_TYPES: [i64; 8] = [20, 21, 22, 23, 30, 31, 32, 40];

    #[test]
    fn native_step_finder_vectors() {
        let base = crate::boot(&crate::tests_support::synthetic_save(), 1);
        let mut seen = std::collections::BTreeMap::<String, usize>::new();
        for line in include_str!("../../../docs/evidence/gotostep-vectors.txt")
            .lines()
            .filter(|l| !l.starts_with('#') && !l.is_empty())
        {
            let f: Vec<&str> = line.split_whitespace().collect();
            assert_eq!(f.len(), 9, "{line}");
            let zoc: Vec<i64> = numbers(f[7]);
            let types: Vec<String> = list(f[2])
                .iter()
                .map(|t| {
                    let v = numbers(&type_field(t));
                    let bit = ZOC_TYPES
                        .iter()
                        .position(|&z| z == v[0])
                        .map_or(0, |i| zoc[i] << 1);
                    format!("{},{},{},{},{}", v[0], v[1] | bit, v[2], v[3], v[4])
                })
                .collect();
            let rules = rules(&types.iter().map(String::as_str).collect::<Vec<_>>());
            let mut w = world(&base, &f);
            let mut cache = PathCache::default();
            let queries = list(f[6]);
            let answers = list(f[8]);
            assert_eq!(queries.len(), answers.len(), "{line}");
            for (q, want) in queries.iter().zip(&answers) {
                let v = numbers(q);
                let slot = v[0] as usize;
                w.units[slot].goto = (v[1] >= 0).then_some((v[1] as u16, v[2] as u16));
                let req = StepRequest {
                    civ: u8::try_from(v[3]).ok(),
                    last_direction: u8::try_from(v[4]).ok(),
                    spent: v[5] != 0,
                    flag_8000: v[6] != 0,
                };
                let a = w.step_finder(&rules, &mut cache, slot, &req);
                let got = format!(
                    "{},{},{},{}",
                    a.direction,
                    if a.clear_orders { "ff" } else { "c" },
                    u8::from(a.spend_movement),
                    u8::from(req.flag_8000 && !a.clear_flag),
                );
                assert_eq!(&got, want, "{q}\n{line}");
                *seen.entry(format!("dir{}", a.direction)).or_default() += 1;
                *seen.entry("queries".into()).or_default() += 1;
                *seen.entry("cleared".into()).or_default() += usize::from(a.clear_orders);
                *seen.entry("spent".into()).or_default() += usize::from(a.spend_movement);
                *seen.entry("flag".into()).or_default() += usize::from(a.clear_flag);
            }
            *seen.entry("cases".into()).or_default() += 1;
        }
        let count = |k: &str| seen.get(k).copied().unwrap_or(0);
        assert_eq!(count("cases"), 800, "{seen:?}");
        eprintln!("{seen:?}");
    }

    /// #727: an aircraft's Go To never enters the coarse-region fallback, so
    /// a lazy region cache stays unbuilt and the answer is the plain finder's
    /// (the greedy step). The issue's repro: an air-domain stand-in type on a
    /// flat land map, seven steps from its destination.
    #[test]
    fn aircraft_go_to_leaves_the_region_maps_unbuilt() {
        let base = crate::boot(&crate::tests_support::synthetic_save(), 1);
        // `rules(&[])`: the stand-in types of the probe, 40 the air one
        // (domain 1, 10 moves).
        let rules = rules(&[]);
        let (w_s, h_s) = (10usize, 20usize);
        let n = w_s * h_s;
        let mut w = base.clone();
        w.map = crate::MapState {
            stored_w: w_s,
            stored_h: h_s,
            terrain: vec![1; n],
            landmass: vec![1; n],
            landmass_values: vec![0; 256],
            landmass_sizes: Vec::new(),
            site_bits: vec![0; n],
            fertility: vec![0; n],
            special: vec![false; n],
            river: vec![false; n],
            road: vec![false; n],
            rail: vec![false; n],
            improvements: vec![0; n],
            visible: vec![0; n],
            known_improvements: std::array::from_fn(|_| vec![0; n]),
            owner: vec![0xff; n],
            resource_seed: 0,
            huts_enabled: false,
        };
        (w.human_mask, w.game_flags) = (1, 0x10);
        w.diplomacy = [[0; 8]; 8];
        w.cities.clear();
        let mut unit = w.units[0].clone();
        unit.id = 0;
        w.units = vec![unit; 16];
        {
            let u = &mut w.units[0];
            (u.type_id, u.owner, u.id) = (40, 1, 100);
            (u.x, u.y) = (2, 2);
            u.goto = Some((9, 2));
        }
        // The probe's setup flags the unit's tile as occupied.
        let tile = w.map.stored_index(2, 2).unwrap();
        w.map.improvements[tile] = 1;
        let req = StepRequest {
            civ: Some(1),
            last_direction: None,
            spent: false,
            flag_8000: false,
        };
        let mut cache = PathCache::default();
        let mut regions = RegionCache::lazy();
        let a = w.step_finder_regions(&rules, &mut cache, &mut regions, 0, &req);
        assert!(
            !regions.maps_built(),
            "an aircraft's Go To must not build the region maps"
        );
        let control = w.step_finder(&rules, &mut PathCache::default(), 0, &req);
        assert_eq!(a, control, "{a:?} vs {control:?}");
        assert!(a.direction >= 0, "{a:?}");
    }
}
