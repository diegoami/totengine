//! Observation-only settlement for the opt-in `settler-1` campaign policy.
//! Civs evaluate local expansion and development, then issue ordinary orders.

use super::{NEIGHBOURS, ROLE_SETTLE};
use crate::movement::OCEAN_TERRAIN;
use crate::placement::diamond_distance;
use crate::player::{Observation, Order, OrderResult, TileView, UnitView};
use crate::terrain_work::{self, JobTile, TerrainRow, Worker, IRRIGATE, MINE, POLLUTION, ROAD};
use crate::unit_orders::SENTRY;
use std::cmp::Reverse;
use std::collections::{HashSet, VecDeque};
use tot_kit::Rules;

type Point = (u16, u16);

const SEARCH_STEPS: u8 = 8;
const CITY_SPACING: i32 = 4;
const WORK_RADIUS: i32 = 2;

#[derive(Clone, Copy)]
struct Ground {
    food: i32,
    shields: i32,
    irrigation: i32,
    mine: i32,
}

#[derive(Clone)]
pub(super) struct Settlement {
    workers: Vec<Option<Worker>>,
    ground: Vec<Ground>,
    terrain_rows: Vec<TerrainRow>,
    food_per_citizen: i32,
    turn: Option<i16>,
    done: HashSet<usize>,
    avoided: HashSet<(usize, Point)>,
    pending_step: Option<(usize, Point)>,
}

impl Settlement {
    pub(super) fn new(rules: &Rules) -> Self {
        Self {
            workers: (0..rules.unit_names().len().min(256))
                .map(|kind| {
                    (rules.unit_domain(kind) == Some(0)
                        && rules.unit_role(kind) == Some(ROLE_SETTLE))
                    .then(|| Worker::of(rules, kind as u8))
                })
                .collect(),
            ground: (0..=usize::from(OCEAN_TERRAIN))
                .map(|kind| Ground {
                    food: rules.terrain_yield(kind, 0).unwrap_or_default(),
                    shields: rules.terrain_yield(kind, 1).unwrap_or_default(),
                    irrigation: rules.irrigation_bonus(kind).unwrap_or_default(),
                    mine: rules.mine_bonus(kind).unwrap_or_default(),
                })
                .collect(),
            terrain_rows: terrain_work::terrain_rows(rules),
            food_per_citizen: rules.cosmic_food_per_citizen() as i32,
            turn: None,
            done: HashSet::new(),
            avoided: HashSet::new(),
            pending_step: None,
        }
    }

    pub(super) fn fresh(&self) -> Self {
        Self {
            turn: None,
            done: HashSet::new(),
            avoided: HashSet::new(),
            pending_step: None,
            ..self.clone()
        }
    }

    pub(super) fn handles(&self, type_id: u8) -> bool {
        self.workers
            .get(usize::from(type_id))
            .is_some_and(Option::is_some)
    }

    pub(super) fn observe_result(&mut self, obs: &Observation) {
        if self.turn != Some(obs.turn) {
            self.turn = Some(obs.turn);
            self.done.clear();
            self.avoided.clear();
            self.pending_step = None;
        }
        if let Some(step) = self.pending_step.take() {
            if matches!(obs.last_result, Some(OrderResult::Rejected(_))) {
                self.avoided.insert(step);
            }
        }
    }

    pub(super) fn order(&mut self, obs: &Observation) -> Option<Order> {
        let eligible = obs.units.iter().filter(|u| {
            u.owner == obs.civ
                && u.moves_left != 0
                && self.handles(u.type_id)
                && !obs.unit_orders.iter().any(|&(slot, standing)| {
                    slot == u.index && (standing == SENTRY || terrain_work::is_job(standing))
                })
        });
        // Collect the eligible units once, before recording the orders of this turn.
        let units: Vec<_> = eligible.filter(|u| !self.done.contains(&u.index)).collect();
        if units.is_empty() {
            return None;
        }
        let map = PlanningMap::new(obs);
        for unit in units {
            let from = (unit.x, unit.y);
            let order = self.best_order(&map, unit);
            if let Some(Order::Move { to, .. }) = order {
                self.avoided.insert((unit.index, from));
                self.pending_step = Some((unit.index, to));
            } else {
                // Starting work can leave movement available. The next unit-order
                // pass will progress the job, so there is no second order this turn.
                self.done.insert(unit.index);
            }
            if order.is_some() {
                return order;
            }
        }
        None
    }

    fn best_order(&self, map: &PlanningMap<'_>, unit: &UnitView) -> Option<Order> {
        let from = (unit.x, unit.y);
        if !map.is_land(from) {
            return None;
        }
        let worker = self.workers[usize::from(unit.type_id)]?;
        let towns = map
            .obs
            .cities
            .iter()
            .filter(|c| c.owner == map.obs.civ)
            .count();
        let routes = map.reachable(from, |point| self.avoided.contains(&(unit.index, point)));
        let index = unit.index;
        routes
            .into_iter()
            .filter_map(|route| {
                let goals = [
                    self.founding_score(map, route.at, towns)
                        .map(|score| (score, Order::FoundCity { unit: index })),
                    self.joining_goal(map, route.at, towns)
                        .map(|(score, city)| (score, Order::JoinCity { unit: index, city })),
                    (towns != 0)
                        .then(|| self.work_goal(map, worker, route.at, index))
                        .flatten()
                        .map(|(score, job)| (score, Order::TerrainJob { unit: index, job })),
                ];
                let best = goals.into_iter().flatten().max_by_key(|&(score, _)| score);
                if let Some((score, action)) = best {
                    let order = route
                        .step
                        .map_or(action, |to| Order::Move { unit: index, to });
                    return Some((
                        score - i32::from(route.distance) * 5,
                        Reverse(route.at),
                        order,
                    ));
                }
                let to = route.step?;
                // Travel to an explored tile that could reveal new land.
                let frontier = map
                    .neighbours(route.at)
                    .filter(|&p| map.tile(p).is_none())
                    .count();
                (frontier != 0).then_some((
                    frontier as i32 * 2 - i32::from(route.distance),
                    Reverse(route.at),
                    Order::Move { unit: index, to },
                ))
            })
            .max_by_key(|&(score, at, _)| (score, at))
            .map(|(_, _, order)| order)
    }

    fn founding_score(&self, map: &PlanningMap<'_>, at: Point, towns: usize) -> Option<i32> {
        if map.obs.cities.iter().any(|city| {
            map.distance(at, (city.x, city.y)) < if towns == 0 { 2 } else { CITY_SPACING }
        }) {
            return None;
        }
        let here = self.ground.get(usize::from(map.tile(at)?.terrain))?;
        let mut neighbours: Vec<i32> = map
            .neighbours(at)
            .filter_map(|p| self.ground.get(usize::from(map.tile(p)?.terrain)))
            .map(|tile| 2 * tile.food + tile.shields)
            .collect();
        neighbours.sort_unstable_by_key(|&yield_score| Reverse(yield_score));
        if towns != 0 && (here.food == 0 || !neighbours.iter().any(|&value| value >= 3)) {
            return None;
        }
        let potential: i32 = neighbours.into_iter().take(3).sum();
        Some(54 + 4 * here.food + 2 * here.shields + potential)
    }

    fn joining_goal(&self, map: &PlanningMap<'_>, at: Point, towns: usize) -> Option<(i32, usize)> {
        if towns < 2 {
            return None;
        }
        let city = map
            .obs
            .cities
            .iter()
            .find(|c| c.owner == map.obs.civ && (c.x, c.y) == at && c.size < 6)?;
        let economy = map
            .obs
            .city_economy
            .iter()
            .find(|e| e.index == city.index)?;
        if economy.growth_block.is_some() || economy.food_surplus < self.food_per_citizen {
            return None;
        }
        Some((
            33 + (6 - i32::from(city.size)) * 3 + economy.food_surplus.min(6),
            city.index,
        ))
    }

    fn work_goal(
        &self,
        map: &PlanningMap<'_>,
        worker: Worker,
        at: Point,
        unit: usize,
    ) -> Option<(i32, u8)> {
        if map.obs.cities.iter().any(|c| (c.x, c.y) == at)
            || !map
                .obs
                .cities
                .iter()
                .any(|c| c.owner == map.obs.civ && map.distance(at, (c.x, c.y)) <= WORK_RADIUS)
            || map.obs.units.iter().any(|u| {
                u.index != unit
                    && u.owner == map.obs.civ
                    && (u.x, u.y) == at
                    && self.handles(u.type_id)
            })
        {
            return None;
        }
        let tile = map.tile(at)?;
        let ground = self.ground.get(usize::from(tile.terrain))?;
        let row = self.terrain_rows.get(usize::from(tile.terrain))?;
        let improvements = map.improvements(at);
        let water = [(0, 0), (1, 1), (-1, 1), (1, -1), (-1, -1)]
            .into_iter()
            .filter_map(|(dx, dy)| map.offset(at, dx, dy))
            .any(|p| {
                map.tile(p)
                    .is_some_and(|t| t.river || t.terrain == OCEAN_TERRAIN)
                    || map.improvements(p) & 0x04 != 0
            });
        let facts = JobTile {
            terrain: tile.terrain,
            river: tile.river,
            improvements,
            city: false,
            water,
        };
        let knows =
            |advance: u8| map.obs.techs[usize::from(advance / 8)] & (1 << (advance % 8)) != 0;
        [
            (POLLUTION, (improvements & 0x80 != 0).then_some(85)),
            (
                IRRIGATE,
                (improvements & 0x0c == 0 && row.results[0] == -2 && ground.irrigation > 0)
                    .then_some(30 + 6 * ground.irrigation),
            ),
            (
                MINE,
                (improvements & 0x0c == 0 && row.results[1] == -2 && ground.mine > 0)
                    .then_some(28 + 6 * ground.mine),
            ),
            (
                ROAD,
                (!tile.road).then_some(24 + ground.food + ground.shields),
            ),
        ]
        .into_iter()
        .filter_map(|(job, score)| Some((score?, job)))
        .filter(|&(_, job)| {
            terrain_work::job_refusal(job, worker, facts, &self.terrain_rows, knows).is_none()
        })
        .max()
    }
}

#[derive(Clone, Copy)]
struct Route {
    at: Point,
    step: Option<Point>,
    distance: u8,
}

struct PlanningMap<'a> {
    obs: &'a Observation,
    danger: HashSet<Point>,
}

impl<'a> PlanningMap<'a> {
    fn new(obs: &'a Observation) -> Self {
        let mut map = Self {
            obs,
            danger: HashSet::new(),
        };
        for u in obs.units.iter().filter(|u| u.owner != obs.civ) {
            let at = (u.x, u.y);
            map.danger.insert(at);
            let ring: Vec<_> = map.neighbours(at).collect();
            map.danger.extend(ring);
        }
        map.danger.extend(
            obs.cities
                .iter()
                .filter(|c| c.owner != obs.civ)
                .map(|c| (c.x, c.y)),
        );
        map
    }

    fn index(&self, (x, y): Point) -> usize {
        usize::from(y) * (usize::from(self.obs.w2) / 2) + usize::from(x) / 2
    }

    fn tile(&self, at: Point) -> Option<TileView> {
        self.obs.seen.get(self.index(at)).copied().flatten()
    }

    fn improvements(&self, at: Point) -> u8 {
        self.obs
            .improvements
            .get(self.index(at))
            .copied()
            .unwrap_or_default()
    }

    fn is_land(&self, at: Point) -> bool {
        self.tile(at)
            .is_some_and(|tile| tile.terrain != OCEAN_TERRAIN)
    }

    fn distance(&self, (x, y): Point, (tx, ty): Point) -> i32 {
        diamond_distance(
            i32::from(self.obs.w2),
            !self.obs.wraps,
            x.into(),
            y.into(),
            tx.into(),
            ty.into(),
        )
    }

    fn offset(&self, (x, y): Point, dx: i32, dy: i32) -> Option<Point> {
        let x = self.obs.wrap_x(i32::from(x) + dx);
        let y = i32::from(y) + dy;
        ((0..i32::from(self.obs.w2)).contains(&x) && (0..i32::from(self.obs.h)).contains(&y))
            .then_some((x as u16, y as u16))
    }

    fn neighbours(&self, at: Point) -> impl Iterator<Item = Point> + '_ {
        NEIGHBOURS
            .into_iter()
            .filter_map(move |(dx, dy)| self.offset(at, dx, dy))
    }

    fn reachable(&self, start: Point, avoid: impl Fn(Point) -> bool) -> Vec<Route> {
        let mut queue = VecDeque::from([Route {
            at: start,
            step: None,
            distance: 0,
        }]);
        let mut seen = HashSet::from([start]);
        let mut routes = Vec::new();
        while let Some(route) = queue.pop_front() {
            if !self.danger.contains(&route.at) {
                routes.push(route);
            }
            if route.distance >= SEARCH_STEPS {
                continue;
            }
            for next in self.neighbours(route.at) {
                if self.is_land(next)
                    && !self.danger.contains(&next)
                    && !avoid(next)
                    && seen.insert(next)
                {
                    queue.push_back(Route {
                        at: next,
                        step: route.step.or(Some(next)),
                        distance: route.distance + 1,
                    });
                }
            }
        }
        routes
    }
}
