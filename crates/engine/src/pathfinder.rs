//! The original's route search (#562, tenth slice), from the unpatched
//! `civ2.bak` routine `0x48c9c5(x, y, budget)` executed headlessly by
//! `tools/pathfinder_check.py` (`docs/evidence/pathfinder*`, evidence README
//! §Pathfinder).
//!
//! It is the search under the Go To step finder `0x48e615`, the AI's route
//! tests and the reinforcement `0x540f35` ([`crate::reinforce`]). The caller
//! leaves the unit's type (`0x5d5848`), its civ (`0x5d5850`, -1 for none), the
//! destination (`0x628bc0`/`c4`) and two flag words (`0x5d584c`, `0x5d5854`)
//! in globals ([`Route`]); the arguments are the start `(x, y)` and a cost
//! budget. The answer is the direction `0..7` of the best first step from the
//! start ([`crate::movement::NEIGHBOURS`] order), or -1.
//!
//! # How it searches
//!
//! * It floods outward from the **destination** over a 48 x 48 cost map (one
//!   dword a cell, [`PathCache::costs`]; the cell of a tile `(rx, ry)` away
//!   from the destination is `a = (rx + ry) >> 1`, `b = rx - a`, at
//!   `(b + 24) * 48 + a + 24`) with a first-in first-out ring queue of 0x900
//!   entries. The destination costs 1; a neighbour's cost is the popped
//!   cell's plus the step cost, and a cell is queued again whenever its cost
//!   improves. An entry costlier than the budget is popped but not expanded;
//!   popping the start shrinks the budget to the start's cost and does not
//!   expand it. The flood ends when the queue empties, when the head wraps to
//!   0, or when the tail meets the head.
//! * The cost map and its destination are **cached** between calls
//!   ([`PathCache`], `0x62d3ec`/`0x628bd8`). A call for the same destination
//!   whose start already has a cost floods nothing, whatever the budget, the
//!   unit type or the civ of the flood that filled the map. The reinforcement
//!   asks for many units of one civ in a row; the cache is why its answers
//!   depend on call order.
//! * The first step is the neighbour of the start with a cost below the
//!   start's that minimises its cost plus the step cost from the start, ties
//!   going to the one nearer to the destination (`0x566dad`). It runs only
//!   when the flood left a budget below the argument: the start was reached
//!   with a cost under the budget (or the map was cached and the budget is
//!   above 0).
//!
//! # Costs
//!
//! A step costs 1 with the `by_steps` flag; 1 along rail (the popped tile and
//! the next are rail or cities); 4 for a type with flag `0x200`; 4 along road
//! (or through cities); nothing is passable with `roads_only` beyond those; 4
//! for a diagonal river step; `mult << 2` for a slow unit (move at most the
//! road multiplier) and `terrain cost * mult << 2` for the others, `mult`
//! being the road multiplier. A type with flag `0x20` pays another `mult << 2`
//! to enter a tile with a resource. A civ's own tile with a lone foreign
//! neighbour costs the number of units of the same role stacked there times
//! 16 (8 in the first-step choice); territory of a civ at peace with the unit's
//! civ costs `mult << 2` for roles under 5. A tile held by another civ is
//! impassable to a unit with a civ.
//!
//! With `by_steps` the first-step choice adds 1 and none of the charges (the
//! routine jumps past them) where the flood still adds the resource, own-tile
//! and treaty charges.
//!
//! Which tiles the search may enter: on the map, landable (`0x57073a`), on the
//! unit's domain (ocean for a sea unit, land otherwise) except for the start
//! and the destination, and for a sea unit that stands on land, not a
//! landmass `0x3f` or one whose word `+4` is 1.
//!
//! # Verified, and what is not
//!
//! 800 native contexts (1,566 searches, 80 of 81 mutations killed): [`WorldState::route_search`] matches
//! the answer, whether it flooded, and the cost map's non-zero cell count and
//! CRC after every call. Declared limits of the port:
//!
//! * `0x57073a` reads the landing table `0x66f8c6`, the `@TERRAIN` rows' last
//!   column (loader `0x41440b`): a terrain the rules close is entered only by
//!   a type with the advanced flag `0x10`. No installed rules close the ocean.
//!   The probe did, so its ships never searched the sea; they do so in
//!   `tools/ai_visit_live_check.py`, on whole maps.
//! * The original never bounds-checks the cost map. A tile `(rx, ry)` of
//!   odd parity would index outside it; tiles have even parity, and the
//!   routine's window (`|rx| + |ry| < 0x30`) keeps every cell inside.
//! * The first-step choice reads a stale stack slot when the civ is -1 and
//!   it meets a tile whose civ test depends on it; the probe zeroes the
//!   frame, and the port treats a civ of -1 as holding no tile.
//! * The debug drawing at the routine's end (`0x5d5858`) is off.

use crate::movement::NEIGHBOURS;
use crate::WorldState;
use tot_kit::Rules;

/// Cells in the cost map: 48 x 48.
pub const CELLS: usize = 48 * 48;
/// Entries in the ring queue.
const QUEUE: usize = 0x900;
/// The window `((|dx| + |dy|) & !1) < 0x30` the flood and the first-step choice stay in.
const WINDOW: i32 = 0x30;
/// The terrain id of the ocean.
pub(crate) const OCEAN: u8 = 10;
const FLAG_ROAD: u8 = 0x10;
const FLAG_RAIL: u8 = 0x20;
/// Unit type flags `+4 & 0x20` and `+5 & 2` (the engine's `unit_flags` bits).
const TYPE_RESOURCE: u32 = 0x20;
const TYPE_FLAT: u32 = 0x200;
/// The advanced flag that lets a type enter any terrain.
const ADVANCED_ANY_TERRAIN: u8 = 0x10;
/// Treaty diplomacy bits: peace, alliance.
const PEACE: u32 = 4;
const ALLIED: u32 = 8;

/// The search's persistent state: the destination of the last flood and the
/// cost map (`0x62d3ec`/`0x628bd8`, `0x66d4b0`). A real game has one.
#[derive(Debug, Clone)]
pub struct PathCache {
    target: Option<(i32, i32)>,
    costs: Vec<i32>,
}

impl Default for PathCache {
    fn default() -> Self {
        PathCache {
            target: None,
            costs: vec![0; CELLS],
        }
    }
}

impl PathCache {
    /// The cost map, in memory order.
    pub fn costs(&self) -> &[i32] {
        &self.costs
    }

    /// The destination the cost map was flooded for.
    pub fn target(&self) -> Option<(i32, i32)> {
        self.target
    }
}

/// One call: the globals and the arguments.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Route {
    /// `0x5d5848`: the unit type.
    pub type_id: u8,
    /// `0x5d5850`: the unit's civ, or none (-1).
    pub civ: Option<u8>,
    pub from: (u16, u16),
    pub to: (u16, u16),
    pub budget: i32,
    /// `0x5d584c`: every step costs 1 (counting steps).
    pub by_steps: bool,
    /// `0x5d5854`: refuse steps that are not rail, road, cities or flat types.
    pub roads_only: bool,
}

/// What a call answers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RouteAnswer {
    /// The direction `0..7` of the first step, or -1.
    pub direction: i32,
    /// Whether the search flooded (false: the cache answered).
    pub flooded: bool,
    /// The global `0x628be0` as the call leaves it: 0 when the cache answered,
    /// else the start's cost when the flood popped the start, else the call's
    /// budget. The distance routine `0x48dbe4` returns it as its answer.
    pub cost: i32,
}

/// The unit-type facts the search reads.
struct Mover {
    sea: bool,
    slow: bool,
    role: i32,
    flags: u32,
    advanced: u8,
}

struct Search<'a> {
    w: &'a WorldState,
    rules: &'a Rules,
    q: &'a Route,
    unit: Mover,
    civ: i32,
    /// `0x5f5eb8`: the road multiplier.
    mult: i32,
    target: (i32, i32),
    /// Whether a sea unit starts on land (`ebp-0x34`).
    sea_on_land: bool,
    /// The terrains the rules close to units, a bit each (`0x66f8c6`).
    closed: u16,
}

/// What the search needs to know about the tile it pops (or starts on).
struct From {
    road: bool,
    rail: bool,
    river: bool,
}

impl WorldState {
    /// The original's route search `0x48c9c5`: see the module documentation.
    pub fn route_search(&self, rules: &Rules, cache: &mut PathCache, q: &Route) -> RouteAnswer {
        let t = usize::from(q.type_id);
        let mult = self.search_steps(rules);
        let sea = rules.unit_domain(t) == Some(2);
        let s = Search {
            w: self,
            rules,
            q,
            unit: Mover {
                sea,
                // The type record's move byte `+0x0a` is the rules' move times the multiplier.
                slow: rules.unit_move(t).unwrap_or(0) as i32 * mult <= mult,
                role: i32::from(rules.unit_role(t).unwrap_or(0)),
                flags: rules.unit_flags(t).unwrap_or(0),
                advanced: rules.unit_advanced_flags(t),
            },
            civ: q.civ.map_or(-1, i32::from),
            mult,
            target: (i32::from(q.to.0), i32::from(q.to.1)),
            sea_on_land: sea
                && self
                    .index(i32::from(q.from.0), i32::from(q.from.1))
                    .is_some_and(|i| self.map.terrain[i] != OCEAN),
            closed: crate::terrain_work::closed_terrains(
                rules,
                crate::several_maps::map_of(q.from.1),
            ),
        };
        s.run(cache)
    }

    /// `0x4030f0` and the stored index: the tile on the map.
    pub(crate) fn index(&self, x: i32, y: i32) -> Option<usize> {
        let (x, y) = (u16::try_from(x).ok()?, u16::try_from(y).ok()?);
        self.map.stored_index(x, y)
    }

    /// The map's logical width, `0x6705a0`.
    pub(crate) fn logical_width(&self) -> i32 {
        2 * self.map.stored_w as i32
    }

    /// `0x566b9e`: the distance in x, the short way round on a wrapping world.
    pub(crate) fn x_distance(&self, a: i32, b: i32) -> i32 {
        let d = (a - b).abs();
        let w = self.logical_width();
        if self.wraps() && w >> 1 < d {
            w - d
        } else {
            d
        }
    }

    /// `0x566dad`: the distance between two tiles in steps.
    pub(crate) fn step_distance(&self, a: (i32, i32), b: (i32, i32)) -> i32 {
        let x = self.x_distance(a.0, b.0);
        let y = (a.1 - b.1).abs();
        let half = (x + y) >> 1;
        if y < x {
            x - ((half - y + 1) >> 1)
        } else {
            y - ((half - x + 1) >> 1)
        }
    }
}

impl Search<'_> {
    fn run(&self, cache: &mut PathCache) -> RouteAnswer {
        let w = self.w;
        let from = (i32::from(self.q.from.0), i32::from(self.q.from.1));
        // The start's x as the flood sees it: the copy nearest the destination.
        let mut dx = from.0 - self.target.0;
        if w.wraps() {
            let width = w.logical_width();
            if dx < 0 {
                dx += width;
            }
            if width >> 1 <= dx {
                dx -= width;
            }
        }
        let near = (dx + self.target.0, from.1);
        let hit = cache.target == Some(self.target) && self.get(cache, near) != 0;
        let mut budget = 0;
        if !hit {
            budget = self.flood(cache);
        }
        let mut direction = -1;
        if budget < self.q.budget {
            direction = self.first_step(cache, near);
        }
        RouteAnswer {
            direction,
            flooded: !hit,
            cost: budget,
        }
    }

    /// The cost map's index for a tile, relative to the destination.
    fn cell(&self, at: (i32, i32)) -> Option<usize> {
        let (rx, ry) = (at.0 - self.target.0, at.1 - self.target.1);
        let a = (rx + ry) >> 1;
        let b = rx - a;
        let (row, col) = (b + 24, a + 24);
        ((0..48).contains(&row) && (0..48).contains(&col)).then(|| (row * 48 + col) as usize)
    }

    fn get(&self, cache: &PathCache, at: (i32, i32)) -> i32 {
        self.cell(at).map_or(0, |i| cache.costs[i])
    }

    fn put(&self, cache: &mut PathCache, at: (i32, i32), cost: i32) {
        if let Some(i) = self.cell(at) {
            cache.costs[i] = cost;
        }
    }

    /// `0x57042e`: the owner of a city tile.
    fn city(&self, i: usize) -> Option<u8> {
        let owner = self.w.map.owner[i] & 0x0F;
        (self.w.map.improvements[i] & 0xC2 == 2 && owner != 0x0F).then_some(owner)
    }

    /// `0x570599`: the owner of the city on a tile, else of the units on it.
    fn holder(&self, i: usize) -> Option<u8> {
        let owner = self.w.map.owner[i] & 0x0F;
        self.city(i)
            .or_else(|| (self.w.map.improvements[i] & 1 != 0 && owner != 0x0F).then_some(owner))
    }

    /// `0x5705e9`: the owner of a land tile at peace with the unit's civ.
    fn treaty_owner(&self, i: usize) -> Option<u8> {
        let civ = u8::try_from(self.civ).ok().filter(|&c| c > 0)?;
        if self.w.map.terrain[i] == OCEAN {
            return None;
        }
        let owner = self.w.map.site_bits[i];
        if owner == 0 || owner == civ {
            return None;
        }
        let word = self.w.diplomacy[usize::from(civ & 7)][usize::from(owner & 7)];
        (word & ALLIED == 0 && word & PEACE != 0).then_some(owner)
    }

    /// `0x56b0d3`: whether a neighbour of the tile holds units of a civ that
    /// is neither `civ` nor its ally.
    fn foreign_neighbour(&self, at: (i32, i32), civ: u8) -> bool {
        NEIGHBOURS.iter().any(|&(dx, dy)| {
            let (x, y) = (self.w.wrap_x(at.0 + dx), at.1 + dy);
            self.w.index(x, y).is_some_and(|i| {
                let owner = self.w.map.owner[i] & 0x0F;
                self.w.map.improvements[i] & 1 != 0
                    && owner != 0x0F
                    && owner != civ
                    && self.w.diplomacy[usize::from(civ & 7)][usize::from(owner & 7)] & ALLIED == 0
            })
        })
    }

    /// `0x56b92f(0x5691ed(tile), role)`: the units stacked on the tile whose
    /// type has the mover's role.
    fn same_role(&self, at: (i32, i32)) -> i32 {
        self.w
            .units
            .iter()
            .filter(|u| {
                u.id != 0
                    && i32::from(u.x) == at.0
                    && i32::from(u.y) == at.1
                    && i32::from(self.rules.unit_role(usize::from(u.type_id)).unwrap_or(0))
                        == self.unit.role
            })
            .count() as i32
    }

    /// `0x57073a`: whether the type may enter the tile.
    fn landable(&self, i: usize) -> bool {
        self.unit.advanced & ADVANCED_ANY_TERRAIN != 0
            || self.closed >> (self.w.map.terrain[i] & 0x0F) & 1 == 0
    }

    /// The tile's facts the popped (or starting) tile hands to its neighbours.
    fn leaving(&self, at: (i32, i32)) -> From {
        let i = self.w.index(at.0, at.1).expect("a tile on the map");
        let city = self.city(i).is_some();
        let flags = self.w.map.improvements[i];
        From {
            road: flags & FLAG_ROAD != 0 || city,
            rail: flags & FLAG_RAIL != 0 || city,
            river: self.w.map.river[i],
        }
    }

    /// The window `((|dx| + |dy|) & !1) < 0x30` from the destination.
    fn in_window(&self, at: (i32, i32)) -> bool {
        (((at.0 - self.target.0).abs() + (at.1 - self.target.1).abs()) & !1) < WINDOW
    }

    /// Whether the unit's domain allows the tile (the start and the
    /// destination are always allowed) and, for a sea unit that starts on
    /// land, the landmass.
    fn admits(&self, i: usize, at: (i32, i32)) -> bool {
        let from = (i32::from(self.q.from.0), i32::from(self.q.from.1));
        if (self.w.map.terrain[i] == OCEAN) != self.unit.sea && at != from && at != self.target {
            return false;
        }
        if self.sea_on_land {
            let lm = self.w.map.landmass[i];
            if lm & 0x3F == 0x3F || self.w.map.landmass_values.get(usize::from(lm)) == Some(&1) {
                return false;
            }
        }
        true
    }

    /// The cost of the step into tile `i` at `at` from a tile with `from`'s
    /// facts, or `None` when the search refuses it. `x_from` is the x the
    /// river rule measures from (the popped tile's, or the start's).
    fn step(&self, i: usize, at: (i32, i32), from: &From, x_from: i32, y_from: i32) -> Option<i32> {
        let w = self.w;
        let flags = w.map.improvements[i];
        let city = self.city(i).is_some();
        let m = self.mult;
        // The routine's chain, branch by branch: counting steps, rail to rail,
        // a flat type, road to road, the roads-only refusal, rivers, the rest.
        let mut cost = if self.q.by_steps || (from.rail && (flags & FLAG_RAIL != 0 || city)) {
            1
        } else if self.unit.flags & TYPE_FLAT != 0
            || (from.road && (flags & FLAG_ROAD != 0 || city))
        {
            4
        } else if self.q.roads_only {
            return None;
        } else if from.river
            && w.map.river[i]
            && w.x_distance(x_from, at.0) == 1
            && (y_from - at.1).abs() == 1
        {
            4
        } else if self.unit.slow {
            m << 2
        } else {
            let terrain = i64::from(self.rules.terrain_move_cost(w.map.ground(i)).unwrap_or(1));
            (terrain as i32 * m) << 2
        };
        if self.unit.flags & TYPE_RESOURCE != 0 && w.map.special[i] {
            cost += m << 2;
        }
        Some(cost)
    }

    /// The costs a civ's own and treaty tiles add (`shift` is 4 in the flood
    /// and 3 in the first-step choice).
    fn surcharge(&self, i: usize, at: (i32, i32), shift: u32) -> i32 {
        let w = self.w;
        let mut cost = 0;
        if let Some(civ) = u8::try_from(self.civ)
            .ok()
            .filter(|&c| self.holder(i) == Some(c))
        {
            if w.human_mask & (1 << (civ & 7)) == 0
                && w.map.improvements[i] & 0x43 == 1
                && self.foreign_neighbour(at, civ)
            {
                cost += self.same_role(at) << shift;
            }
        }
        if self.treaty_owner(i).is_some() && self.unit.role < 5 {
            cost += self.mult << 2;
        }
        cost
    }

    /// The flood from the destination; the final budget.
    fn flood(&self, cache: &mut PathCache) -> i32 {
        let w = self.w;
        cache.target = Some(self.target);
        cache.costs.fill(0);
        let from = (i32::from(self.q.from.0), i32::from(self.q.from.1));
        let mut queue = vec![(0, 0); QUEUE];
        queue[0] = self.target;
        let (mut head, mut tail) = (0usize, 1usize);
        self.put(cache, self.target, 1);
        let mut budget = self.q.budget;
        loop {
            let (px, py) = queue[head];
            head += 1;
            if head >= QUEUE {
                head = 0;
            }
            let wx = w.wrap_x(px);
            let cost = self.get(cache, (px, py));
            if budget >= cost {
                if (wx, py) == from {
                    budget = cost;
                } else if !self.expand(cache, (px, py), cost, &mut queue, &mut tail, head) {
                    break;
                }
            }
            if tail == head || head == 0 {
                break;
            }
        }
        budget
    }

    /// Expand one popped entry; false when the queue is full.
    fn expand(
        &self,
        cache: &mut PathCache,
        at: (i32, i32),
        base: i32,
        queue: &mut [(i32, i32)],
        tail: &mut usize,
        head: usize,
    ) -> bool {
        let w = self.w;
        let wx = w.wrap_x(at.0);
        let leaving = self.leaving((wx, at.1));
        for &(dx, dy) in &NEIGHBOURS {
            let (nx, ny) = (at.0 + dx, at.1 + dy);
            let wn = w.wrap_x(nx);
            if !self.in_window((nx, ny)) {
                continue;
            }
            let Some(i) = w.index(wn, ny) else { continue };
            if !self.landable(i) || !self.admits(i, (wn, ny)) {
                continue;
            }
            let mut cost = base;
            if self.civ >= 0 {
                if let Some(h) = self.holder(i) {
                    if i32::from(h) != self.civ {
                        continue;
                    }
                }
            }
            cost += self.surcharge(i, (wn, ny), 4);
            let Some(step) = self.step(i, (wn, ny), &leaving, wx, at.1) else {
                continue;
            };
            cost += step;
            let old = self.get(cache, (nx, ny));
            if old != 0 && old <= cost {
                continue;
            }
            self.put(cache, (nx, ny), cost);
            queue[*tail] = (nx, ny);
            *tail += 1;
            if *tail >= QUEUE {
                *tail = 0;
            }
            if head == *tail {
                return false;
            }
        }
        true
    }

    /// The first-step choice from the start.
    fn first_step(&self, cache: &PathCache, near: (i32, i32)) -> i32 {
        let w = self.w;
        let from = (i32::from(self.q.from.0), i32::from(self.q.from.1));
        let leaving = self.leaving(from);
        let start_cell = self.get(cache, near);
        let (mut best, mut best_distance, mut direction) = (0x4e1f, 0x4e1f, -1);
        for (d, &(dx, dy)) in NEIGHBOURS.iter().enumerate() {
            let (nx, ny) = (from.0 + dx, from.1 + dy);
            let wn = w.wrap_x(nx);
            if !self.in_window((nx, ny)) {
                continue;
            }
            let Some(i) = w.index(wn, ny) else { continue };
            if !self.landable(i) || !self.admits(i, (wn, ny)) {
                continue;
            }
            let mut rx = nx - self.target.0;
            if w.wraps() {
                let width = w.logical_width();
                if rx < 0 {
                    rx += width;
                }
                if width >> 1 <= rx {
                    rx -= width;
                }
            }
            let cell = self.get(cache, (self.target.0 + rx, ny));
            if cell != 0 && self.civ >= 0 {
                if let Some(h) = self.holder(i) {
                    if i32::from(h) != self.civ {
                        continue;
                    }
                }
            }
            if cell == 0 || cell >= start_cell {
                continue;
            }
            // Counting steps costs 1 and nothing more in the choice: the
            // routine jumps past the resource, own-tile and treaty charges.
            let total = if self.q.by_steps {
                cell + 1
            } else {
                let Some(step) = self.step(i, (wn, ny), &leaving, from.0, from.1) else {
                    continue;
                };
                cell + step + self.surcharge(i, (wn, ny), 3)
            };
            if total > best {
                continue;
            }
            let distance = w.step_distance(self.target, (nx, ny));
            if total < best {
                (best, direction, best_distance) = (total, d as i32, distance);
            } else if distance < best_distance {
                (direction, best_distance) = (d as i32, distance);
            }
        }
        direction
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    /// The probe's base unit types (`tools/air_units_check.py`): id, domain,
    /// moves. Role, the two type flags, the advanced flag and optionally the
    /// move byte come from the case.
    const TYPES: [(u8, u8, u32); 10] = [
        // The stand-ins of the distance routine 0x48dbe4 (land 2, sea 0x21).
        (2, 0, 1),
        (0x21, 2, 5),
        (20, 0, 1),
        (21, 0, 1),
        (22, 0, 2),
        (23, 0, 1),
        (30, 2, 4),
        (31, 2, 5),
        (32, 2, 3),
        (40, 1, 10),
    ];
    /// The terrain move costs of the native default table (`0x5d11f0`).
    const MOVE_COST: [u32; 11] = [1, 1, 1, 2, 2, 3, 1, 2, 2, 2, 1];

    pub(crate) fn numbers(field: &str) -> Vec<i64> {
        field
            .split(',')
            .map(|v| match v.strip_prefix("0x") {
                Some(hex) => i64::from_str_radix(hex, 16).unwrap(),
                None => v.parse().unwrap(),
            })
            .collect()
    }

    pub(crate) fn list(field: &str) -> Vec<&str> {
        if field == "-" {
            Vec::new()
        } else {
            field.split('+').collect()
        }
    }

    pub(crate) fn crc32(cells: &[i32]) -> u32 {
        let mut crc = !0u32;
        for byte in cells.iter().flat_map(|c| c.to_le_bytes()) {
            crc ^= u32::from(byte);
            for _ in 0..8 {
                crc = if crc & 1 != 0 {
                    (crc >> 1) ^ 0xEDB8_8320
                } else {
                    crc >> 1
                };
            }
        }
        !crc
    }

    /// The case's rules: types as probed, the native terrain costs.
    pub(crate) fn rules(types: &[&str]) -> Rules {
        let mut text = String::from("@COSMIC\n3 ; Road movement multiplier\n\n@UNITS\n");
        let mut advanced = String::from("@UNITS_ADVANCED\n");
        for id in 0..50u8 {
            let probed = types
                .iter()
                .map(|t| numbers(t))
                .find(|v| v[0] == i64::from(id));
            let (domain, base) = TYPES
                .iter()
                .find(|t| t.0 == id)
                .map_or((0, 1), |t| (t.1, t.2));
            let (role, flags, moves, adv) = probed.map_or((0, 0, base, 0), |v| {
                // The record's move byte is the rules' move times the multiplier 3.
                let moves = if v[3] < 0 { base } else { v[3] as u32 / 3 };
                (v[2], v[1], moves, v[4])
            });
            let bits: String = (0..15)
                .rev()
                .map(|b| if flags & (1 << b) != 0 { '1' } else { '0' })
                .collect();
            text += &format!("Unit{id},nil,{domain},{moves},0,1a,1d,1h,1f,1,0,{role},nil,{bits}\n");
            advanced += &format!("11111111,0,0,0,0,0,{adv:08b}\n");
        }
        text += "\n@TERRAIN\n";
        for (terrain, cost) in MOVE_COST.into_iter().enumerate() {
            // The probe closed the ocean in the landing table.
            let closed = if terrain == 10 { "yes" } else { "no" };
            text += &format!("T,{cost},1,0,0,0,no,0,0,0,no,0,0,0,no,{closed}\n");
        }
        text += "\n";
        text += &advanced;
        tot_kit::parse_rules(&text)
    }

    /// The vector's `-` stands for a missing move byte: parse it as -1.
    pub(crate) fn type_field(t: &str) -> String {
        t.replace(",-,", ",-1,")
    }

    pub(crate) fn world(base: &WorldState, f: &[&str]) -> WorldState {
        let n = 200;
        let h = numbers(f[1]);
        let tiles = f[5].as_bytes();
        assert_eq!(tiles.len(), 7 * n, "{}", f[5].len());
        let mut w = base.clone();
        let (mut terrain, mut river, mut special) = (vec![0u8; n], vec![false; n], vec![false; n]);
        let (mut improvements, mut site, mut landmass) = (vec![0u8; n], vec![0u8; n], vec![0u8; n]);
        let mut owner = vec![0xFFu8; n];
        for (i, t) in tiles.chunks(7).enumerate() {
            let t = std::str::from_utf8(t).unwrap();
            let b0 = u8::from_str_radix(&t[0..2], 16).unwrap();
            terrain[i] = b0 & 0x0F;
            river[i] = b0 & 0x80 != 0;
            special[i] = b0 & 0x40 != 0;
            improvements[i] = u8::from_str_radix(&t[2..4], 16).unwrap();
            site[i] = t[4..5].parse().unwrap();
            landmass[i] = match &t[5..6] {
                "f" => 0x3F,
                c => c.parse().unwrap(),
            };
            owner[i] = u8::from_str_radix(&t[6..7], 16).unwrap();
        }
        let mut values = vec![0i16; 256];
        if h[1] != 0 {
            values[4] = 1;
        }
        w.map = crate::MapState {
            stored_w: 10,
            stored_h: 20,
            terrain,
            landmass,
            landmass_values: values,
            landmass_sizes: Vec::new(),
            fertile_land: Vec::new(),
            site_bits: site,
            fertility: vec![0; n],
            special,
            river,
            road: vec![false; n],
            rail: vec![false; n],
            improvements,
            visible: vec![0; n],
            known_improvements: std::array::from_fn(|_| vec![0; n]),
            owner,
            resource_seed: 0,
            huts_enabled: false,
            other_seeds: Vec::new(),
        };
        (w.human_mask, w.game_flags) = (h[0] as u8, 0x10);
        w.diplomacy = [[0; 8]; 8];
        for t in list(f[3]) {
            let (pair, word) = t.split_once(':').unwrap();
            let (a, b) = pair.split_once('>').unwrap();
            w.diplomacy[a.parse::<usize>().unwrap()][b.parse::<usize>().unwrap()] =
                u32::from_str_radix(word.trim_start_matches("0x"), 16).unwrap();
        }
        w.cities.clear();
        let mut unit = w.units[0].clone();
        unit.id = 0;
        w.units = vec![unit; 16].into();
        for s in list(f[4]) {
            let r = numbers(s);
            let slot = r[0] as usize;
            let u = &mut w.units[slot];
            (u.type_id, u.owner, u.id) = (r[1] as u8, r[2] as u8, 100 + slot as u32);
            (u.x, u.y) = (r[3] as u16, r[4] as u16);
            // The probe's setup flags the tile of every unit as occupied.
            let i = w.map.stored_index(r[3] as u16, r[4] as u16).unwrap();
            w.map.improvements[i] |= 1;
        }
        w
    }

    #[test]
    fn native_pathfinder_vectors() {
        let base = crate::boot(&crate::tests_support::synthetic_save(), 1);
        let mut seen = std::collections::BTreeMap::<String, usize>::new();
        for line in include_str!("../../../docs/evidence/pathfinder-vectors.txt")
            .lines()
            .filter(|l| !l.starts_with('#') && !l.is_empty())
        {
            let f: Vec<&str> = line.split_whitespace().collect();
            assert_eq!(f.len(), 9, "{line}");
            let types: Vec<String> = list(f[2]).iter().map(|t| type_field(t)).collect();
            let rules = rules(&types.iter().map(String::as_str).collect::<Vec<_>>());
            let w = world(&base, &f);
            let mut cache = PathCache::default();
            let queries = list(f[6]);
            let answers = list(f[8]);
            assert_eq!(queries.len(), answers.len(), "{line}");
            for (q, a) in queries.iter().zip(&answers) {
                let parts: Vec<&str> = q.split(',').collect();
                let v = numbers(&parts[..5].join(","));
                let (flags, to) = (parts[5], numbers(&parts[6..8].join(",")));
                let route = Route {
                    type_id: v[2] as u8,
                    civ: u8::try_from(v[3]).ok(),
                    from: (v[0] as u16, v[1] as u16),
                    to: (to[0] as u16, to[1] as u16),
                    budget: v[4] as i32,
                    by_steps: flags.as_bytes()[0] == b'1',
                    roads_only: flags.as_bytes()[1] == b'1',
                };
                let got = w.route_search(&rules, &mut cache, &route);
                let non_zero = cache.costs().iter().filter(|&&c| c != 0).count();
                let got = format!(
                    "{},{},{},{:08x}",
                    got.direction,
                    u8::from(got.flooded),
                    non_zero,
                    crc32(cache.costs())
                );
                if &got != a {
                    let cells: Vec<(i32, i32, i32)> = cache
                        .costs()
                        .iter()
                        .enumerate()
                        .filter(|(_, &c)| c != 0)
                        .map(|(i, &c)| (i as i32 / 48 - 24, i as i32 % 48 - 24, c))
                        .collect();
                    panic!("{q} -> {got} want {a}: cells {cells:?}\n{line}");
                }
                *seen
                    .entry(format!("dir{}", got.split(',').next().unwrap()))
                    .or_default() += 1;
                *seen
                    .entry(
                        if got.split(',').nth(1) == Some("1") {
                            "flood"
                        } else {
                            "hit"
                        }
                        .into(),
                    )
                    .or_default() += 1;
            }
            *seen.entry("cases".into()).or_default() += 1;
        }
        let count = |k: &str| seen.get(k).copied().unwrap_or(0);
        assert_eq!(
            ["cases", "flood", "hit"].map(count),
            [800, 1383, 183],
            "{seen:?}"
        );
    }

    /// A ship searches the open sea unless the rules close it (`0x57073a`). The probe's rules did; no installed
    /// rules do, and the original's ships sail then (`native_staged_visits`, kinds 0, 1 and 7).
    #[test]
    fn a_ship_finds_its_way_over_the_sea_unless_the_rules_close_it() {
        let base = crate::boot(&crate::tests_support::synthetic_save(), 1);
        let tiles = "0a0001f".repeat(200);
        let w = world(
            &base,
            &["0,0", "0,0", "-", "-", "2,22,1,6,8", tiles.as_str()],
        );
        let line = |closed: &str| {
            let mut text = String::from("@COSMIC\n3 ; Road movement multiplier\n\n@UNITS\n");
            text += &"Ship,nil,2,5,0,1a,1d,1h,1f,1,0,2,nil,000000000000000\n".repeat(50);
            text += "\n@TERRAIN\n";
            text += &"T,1,1,0,0,0,no,0,0,0,no,0,0,0,no,no\n".repeat(10);
            text += &format!("T,1,1,0,0,0,no,0,0,0,no,0,0,0,no,{closed}\n");
            let route = Route {
                type_id: 22,
                civ: Some(1),
                from: (6, 8),
                to: (6, 2),
                budget: 60,
                by_steps: false,
                roads_only: false,
            };
            w.route_search(
                &tot_kit::parse_rules(&text),
                &mut PathCache::default(),
                &route,
            )
            .direction
        };
        assert_eq!(line("yes"), -1);
        assert_ne!(line("no"), -1);
    }

    /// The reinforcement asks the search with twice the movement left and one
    /// cost map for the whole pass: a unit that could not reach the tile alone
    /// is sent when an earlier unit's flood already reached it, and a unit
    /// whose best step is direction 0 is never sent.
    #[test]
    fn reinforcement_uses_the_search_and_its_cache() {
        use crate::reinforce::Reinforcement;
        let base = crate::boot(&crate::tests_support::synthetic_save(), 1);
        let tiles = "000001f".repeat(200);
        let rules = rules(&[]);
        let at = (6u16, 6u16);
        let go = |units: &str, moves: &[(usize, u32)]| {
            let f = ["0,0", "0,0", "-", "-", units, tiles.as_str()];
            let mut w = world(&base, &f);
            for &(slot, left) in moves {
                w.units[slot].moves_left = left;
            }
            let mut cache = PathCache::default();
            let got = w.reinforcement(&rules, 1, at, &|_| false, &mut |q| {
                w.reinforcement_search(&rules, &mut cache, q)
            });
            (got, cache)
        };
        // Armor-like unit two rows below: direction 7, budget 18 >= 13.
        let (got, _) = go("2,22,1,6,8", &[(2, 9)]);
        assert_eq!(got, Reinforcement::GoTo(vec![2]));
        // One row up and left of it, the same step is direction 0: not sent.
        let (got, _) = go("2,22,1,5,7", &[(2, 9)]);
        assert_eq!(got, Reinforcement::GoTo(vec![]));
        // Too little movement for the first cost step (budget 6 < 13).
        let (got, _) = go("2,22,1,6,8", &[(2, 3)]);
        assert_eq!(got, Reinforcement::GoTo(vec![]));
        // Alone, a unit with budget 2 cannot reach the tile beside the target;
        // after the first unit's flood it can: the cached cost map answers.
        let (alone, _) = go("3,22,1,7,7", &[(3, 1)]);
        assert_eq!(alone, Reinforcement::GoTo(vec![]));
        let (both, cache) = go("2,22,1,6,8+3,22,1,7,7", &[(2, 9), (3, 1)]);
        assert_eq!(both, Reinforcement::GoTo(vec![2, 3]));
        assert_eq!(cache.target(), Some((6, 6)));
    }
}
