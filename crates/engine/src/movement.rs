//! Movement kernel (T1-3): terrain costs, roads/railroads, domains, zone
//! of control.
//!
//! Movement is tracked in **thirds of a movement point** (`moves_left`):
//! a unit with rate 1 starts each turn with 3.
//!
//! # An ordinary step
//!
//! [`WorldState::step_unit`] is the step of every ordinary order, for people
//! and computer civs alike: the rules of the original's move routine
//! `0x54c69b`, native-checked (`tools/movement_step_check.py`, 2,000
//! contexts, evidence README §What an ordinary step costs; #803, the owner's
//! decision of 2026-12-24).
//!
//! * **Zone of control** (`0x54ccd3`): a land unit's step from land onto an
//!   empty tile is refused when both tiles lie in a zone
//!   ([`WorldState::zone_of_control`]) and its type does not ignore zones
//!   (flag `0x02`). It spends nothing and clears the unit's orders.
//! * **Cost** (`0x54e93b`) of a land unit's step: nothing along a railroad (a
//!   railroad or a city at both ends), a third for a type that treats all
//!   squares as road, along a road (a road or a city at both ends) and for a
//!   diagonal step along a river; else the entered terrain's cost. An airbase
//!   is no city here. Ships and aircraft pay one point.
//! * **The partial-move roll** (`0x54eb47`): a land unit that has already
//!   spent movement this turn and has less left than the step costs enters
//!   only when `rand() % cost` is below what it has; otherwise it stays, keeps
//!   its orders and loses the rest of its movement.
//!
//! Three things the routine does only to a computer civ's unit are not
//! modelled (the probe records them): it refuses a step straight back after
//! a move and a step onto its own crowded tile, each spending the unit's
//! movement, and it spends the movement of a unit refused 20 times in a row.
//!
//! The staged scenario code keeps [`WorldState::move_unit`] and
//! `move_unit_with_routes`, whose results its witnesses pin.
//!
//! Rules source: the *scenario's* Rules.txt (never the global one —
//! scenarios override @UNITS/@TERRAIN; issue #30). Column identifications
//! are evidence-backed in `tot_kit::rules` (`unit_move` field 3,
//! `terrain_move_cost` field 1, `road_multiplier` @COSMIC).

use crate::totpp::ways::{ways, Cost, Ways};
use tot_kit::Rules;

use crate::WorldState;

#[derive(Clone, Copy)]
pub(crate) struct MovementRoute {
    pub road: bool,
    pub rail: bool,
}

/// Why an ordinary step was refused by a zone of control: the original's
/// `@ZOC` box (`0x54cda7`).
/// Why an ordinary step onto terrain the rules close is refused ([`WorldState::closed_to`]).
pub const CLOSED_REFUSED: &str = "this scenario closes that terrain to the unit";

pub const ZONE_REFUSED: &str = "a zone of control bars that step";

/// Type flag `+4 & 2`: the unit ignores zones of control.
const IGNORES_ZONES: u32 = 0x02;
/// Type flag `+5 & 2`: the unit treats all squares as road.
const ALL_AS_ROAD: u32 = 0x200;
/// The alliance bit of a diplomacy word.
const ALLIED: u32 = 8;

/// The rules a step runs under.
#[derive(Clone, Copy)]
enum StepRules {
    /// The original's, for every ordinary order.
    Ordinary,
    /// The staged scenario code's: the caller's route or the entered tile's,
    /// and the partial-move roll when asked for.
    Staged {
        route: Option<MovementRoute>,
        roll: bool,
    },
}

/// Outcome of a single [`WorldState::move_unit`] attempt.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct MoveOutcome {
    pub moved: bool,
    /// Cost charged, in thirds of a movement point. A checked native
    /// step can spend more than the unit's remaining allowance.
    pub cost_thirds: u32,
    /// Movement was terminated by zone of control (staged steps only).
    pub zoc_ended: bool,
    /// An ordinary step refused by a zone of control ([`ZONE_REFUSED`]).
    pub zone_refused: bool,
    /// An ordinary step refused by closed terrain ([`CLOSED_REFUSED`]).
    pub closed_refused: bool,
    /// The partial-move roll failed: the unit stayed and has no movement
    /// left (`cost_thirds` is what it lost).
    pub exhausted: bool,
    /// The destination held another civ's units: the move became an
    /// attack (T1-6, [`WorldState::attack`]); the unit did not move.
    pub battle: Option<crate::combat::Battle>,
    /// The unit entered a goody hut ([`crate::MapState::hut_at`]). The hut
    /// is gone: the tile is now owned.
    pub hut: bool,
    /// What the hut gave ([`WorldState::enter_hut`]; partly decoded, #79).
    pub hut_outcome: Option<crate::huts::HutOutcome>,
    /// A Trireme lost at sea after this step or attack, with its cargo
    /// (the ship first; [`crate::losses`]). Empty when nothing sank.
    pub lost_at_sea: Vec<crate::Unit>,
    /// An air unit's fuel check after this step or attack (#564,
    /// [`crate::air`]); `None` for other units, or when nothing happened.
    pub landing: Option<crate::air::Landing>,
    /// A missile's strike on a defended tile or an undefended foreign city
    /// ([`WorldState::missile_strike`]); the missile is gone either way.
    pub strike: Option<crate::nuclear::Blast>,
}

/// Ocean terrain id in every Rules.txt observed (id 10 — the #44 lesson:
/// an off-by-one parser shifts this; `Rules::terrain_semantic_ok` guards).
pub const OCEAN_TERRAIN: u8 = 10;

/// Neighbouring tiles on the logical diamond grid (x + y is even for every
/// tile): the 8 offsets (±1, ±1), (±2, 0), (0, ±2). Oracle battles used
/// three of them: NE (21,31)→(22,30), N (21,31)→(21,29), E (24,34)→(26,34).
/// This is the plain grid test; on a world that wraps east-west use
/// [`WorldState::adjacent`], which also joins the seam.
pub fn is_adjacent(a: (u16, u16), b: (u16, u16)) -> bool {
    let dx = (a.0 as i32 - b.0 as i32).abs();
    let dy = (a.1 as i32 - b.1 as i32).abs();
    matches!((dx, dy), (1, 1) | (2, 0) | (0, 2))
}

/// Original 0x568da2 inputs, in the parts of a move the game counts in.
#[derive(Debug, Clone, Copy)]
pub struct MovementInput {
    pub moves: u32,
    /// The parts a move is counted in ([`WorldState::movement_parts`]).
    pub part: u32,
    pub domain: u8,
    pub flags: u32,
    pub max_hp: i32,
    pub damage: u8,
    pub persistent_damage: bool,
    pub nuclear_power: bool,
    pub lighthouse: bool,
    pub magellan: bool,
}

pub fn movement_allowance(c: &MovementInput) -> u32 {
    if c.moves == 0 {
        return 0;
    }
    let part = c.part;
    let mut value = c.moves.saturating_mul(part);
    if c.domain == 2 {
        value += part * u32::from(c.nuclear_power) + 2 * part * u32::from(c.magellan);
        if c.lighthouse && c.flags & 32 == 0 {
            value += part;
        }
    }
    if c.damage != 0 && c.persistent_damage && c.domain != 1 {
        let hp = c.max_hp.max(1);
        value =
            (i64::from(value) * i64::from((hp - c.damage as i32).max(0)) / i64::from(hp)) as u32;
        value = value.next_multiple_of(part);
        value = value.max(if c.domain == 2 { 2 * part } else { part });
    }
    value
}

/// Game-flags word bit `0x8000` (`0x607638`): the world does not wrap.
pub const GAME_FLAG_FLAT: u16 = 0x8000;

pub(crate) const NEIGHBOURS: [(i32, i32); 8] = [
    (1, -1),
    (2, 0),
    (1, 1),
    (0, 2),
    (-1, 1),
    (-2, 0),
    (-1, -1),
    (0, -2),
];

/// The road steps to a move, `@COSMIC` row 1 (`0x5f5eb8`), by its place: a scenario may leave out the comment that
/// names the row.
pub fn road_steps(rules: &Rules) -> u32 {
    rules.cosmic_row(0).filter(|&n| n > 0).unwrap_or(3)
}

/// [`WorldState::corrected`]: movement is counted in road steps, as in the original, and not in thirds. It is the same
/// where three road steps make a move.
pub(crate) const ROAD_STEPS: u64 = 2;

/// A step along a road: one part where a game counts in road steps, else thirds, M road tiles to a move.
fn road_cost(rules: &Rules, parts: u32) -> u32 {
    (parts / rules.road_multiplier().unwrap_or(3).max(1)).max(1)
}

/// A step onto open ground of `terrain`.
fn terrain_cost(rules: &Rules, terrain: usize, parts: u32) -> u32 {
    parts * rules.terrain_move_cost(terrain).unwrap_or(1).max(1)
}

/// The correction ([`WorldState::corrections`]) by which the edges of a flat world do not meet for the city's radius, for
/// what a civ sees, and for a new city's ocean and first worked tile either: the original takes every column there
/// through `0x566ae2`, which leaves it as it is on a flat world. Only flat worlds ask for it.
pub(crate) const FLAT_EDGES: u64 = 1 << 37;

impl WorldState {
    /// A column beside a unit or city: past the edge of a flat world there is none, with [`FLAT_EDGES`].
    pub(crate) fn column(&self, x: i32) -> i32 {
        if !self.wraps() && self.corrections & FLAT_EDGES != 0 {
            x
        } else {
            x.rem_euclid((2 * self.map.stored_w as i32).max(1))
        }
    }

    /// [`WorldState::reveal`] as a game begins, before it may ask for [`FLAT_EDGES`]: what a civ then knows of a flat world
    /// over its edge alone.
    pub(crate) fn reveal_first(&mut self, rules: &tot_kit::Rules, civ: u8) -> Vec<usize> {
        let bit = 1u8 << (civ & 7);
        let knew: Vec<bool> = self.map.visible.iter().map(|v| v & bit != 0).collect();
        self.reveal(rules, civ);
        if self.wraps() {
            return Vec::new();
        }
        let all = self.visible_indices(rules, civ);
        let asked = std::mem::replace(&mut self.corrections, FLAT_EDGES);
        let rightly = self.visible_indices(rules, civ);
        self.corrections = asked;
        let over = |i: &usize| !knew[*i] && rightly.binary_search(i).is_err();
        all.into_iter().filter(over).collect()
    }

    /// Whether the world wraps east-west (the game-flags flat bit is clear).
    pub fn wraps(&self) -> bool {
        self.game_flags & GAME_FLAG_FLAT == 0
    }

    /// The original's x correction `0x566ae2`: on a wrapping world one step
    /// past either edge comes back by the logical width; a flat world leaves
    /// `x` alone (callers then reject it as off the map).
    pub fn wrap_x(&self, x: i32) -> i32 {
        let w2 = 2 * self.map.stored_w as i32;
        if !self.wraps() {
            x
        } else if x < 0 {
            x + w2
        } else if x >= w2 {
            x - w2
        } else {
            x
        }
    }

    /// The tile `(dx, dy)` away from `(x, y)`, through the seam on a wrapping
    /// world, or `None` off the map.
    pub fn offset_tile(&self, x: u16, y: u16, dx: i32, dy: i32) -> Option<(u16, u16)> {
        let nx = self.wrap_x(i32::from(x) + dx);
        let ny = i32::from(y) + dy;
        let (nx, ny) = (u16::try_from(nx).ok()?, u16::try_from(ny).ok()?);
        self.map.stored_index(nx, ny).map(|_| (nx, ny))
    }

    /// Whether `b` is one of `a`'s eight neighbours, across the seam on a
    /// wrapping world (#565).
    pub fn adjacent(&self, a: (u16, u16), b: (u16, u16)) -> bool {
        NEIGHBOURS
            .iter()
            .any(|&(dx, dy)| self.offset_tile(a.0, a.1, dx, dy) == Some(b))
    }

    /// The parts of a move this game counts movement in: `Unit::moves_left`, allowances and costs.
    pub fn movement_parts(&self, rules: &Rules) -> u32 {
        if self.corrections & crate::totpp::SCENARIO_MOVEMENT != 0 {
            return ways(rules).parts;
        }
        match self.corrections & ROAD_STEPS {
            0 => 3,
            _ => road_steps(rules),
        }
    }

    /// The road steps to a move as the searches take them.
    pub(crate) fn search_steps(&self, rules: &Rules) -> i32 {
        if self.corrections & crate::totpp::SCENARIO_MOVEMENT != 0 {
            return self.movement_parts(rules) as i32;
        }
        match self.corrections & ROAD_STEPS {
            0 => rules.road_multiplier().unwrap_or(3) as i32,
            _ => self.movement_parts(rules) as i32,
        }
    }

    /// The Rules have come to count so many parts to a move where they counted `before`; what the units have left stays the
    /// same share of a move.
    pub(crate) fn count_in_other_parts(&mut self, before: u32, rules: &Rules) {
        let parts = self.movement_parts(rules);
        for u in self.units.iter_mut().filter(|_| parts != before) {
            u.moves_left = u.moves_left * parts / before;
        }
    }

    /// Count movement in road steps from here on; what the units have left stays the same share of a move.
    pub(crate) fn count_in_road_steps(&mut self, rules: &Rules) {
        let parts = road_steps(rules);
        if parts == 3 || self.corrections & ROAD_STEPS != 0 {
            return;
        }
        self.corrections |= ROAD_STEPS;
        for u in &mut self.units {
            u.moves_left = u.moves_left * parts / 3;
        }
    }

    /// Count movement as the scenario asks ToTPP to from here on; what the units have left stays the same share of a move.
    pub(crate) fn count_in_ways(&mut self, rules: &Rules) {
        let before = self.movement_parts(rules);
        self.corrections |= crate::totpp::SCENARIO_MOVEMENT;
        let parts = self.movement_parts(rules);
        for u in &mut self.units {
            u.moves_left = u.moves_left * parts / before;
        }
    }

    /// What a land unit's step costs along each way in this game.
    pub fn ways(&self, rules: &Rules) -> Ways {
        if self.corrections & crate::totpp::SCENARIO_MOVEMENT != 0 {
            return ways(rules);
        }
        let parts = self.movement_parts(rules);
        let road = Cost::Parts(road_cost(rules, parts));
        Ways {
            parts,
            rail: Cost::Parts(0),
            river: road,
            alpine: road,
            road,
        }
    }

    pub fn movement_allowance(&self, rules: &Rules, type_id: usize, owner: u8, damage: u8) -> u32 {
        let domain = rules.unit_domain(type_id).unwrap_or(0);
        movement_allowance(&MovementInput {
            moves: self.whole_moves_of(rules, type_id),
            part: self.movement_parts(rules),
            domain,
            flags: rules.unit_flags(type_id).unwrap_or(0),
            max_hp: rules.unit_hits(type_id).unwrap_or(1) as i32 * 10,
            damage,
            persistent_damage: self.game_flags & crate::combat::GAME_FLAG_PERSISTENT_DAMAGE != 0,
            nuclear_power: domain == 2
                && owner > 0
                && self
                    .techs
                    .get(owner as usize)
                    .is_some_and(|bits| bits[59 / 8] & (1 << (59 % 8)) != 0),
            lighthouse: domain == 2 && self.has_active_wonder(rules, owner, 3),
            magellan: domain == 2 && self.has_active_wonder(rules, owner, 12),
        })
    }

    /// Reset movement using original naval bonuses and damage rounding.
    /// Unknown unit types get 0 (they cannot move until the rules table
    /// is fixed — loud in tests via the boot summary).
    pub fn start_turn(&mut self, rules: &Rules) {
        let allowances: Vec<_> = self
            .units
            .iter()
            .map(|u| self.movement_allowance(rules, u.type_id as usize, u.owner, u.damage))
            .collect();
        for (u, moves) in self.units.iter_mut().zip(allowances) {
            u.moves_left = moves;
        }
    }

    /// One ordinary step of `unit_idx` to logical tile (x, y), under the
    /// original's rules (module notes): what every move order, Go To,
    /// landfall and occupation runs. The unit stays put when the step is
    /// illegal (domain, a zone of control, or no movement left) or when it
    /// fails the partial-move roll.
    pub fn step_unit(&mut self, rules: &Rules, unit_idx: usize, x: u16, y: u16) -> MoveOutcome {
        self.resolve_step(rules, unit_idx, x, y, StepRules::Ordinary)
    }

    /// The staged scenario code's step without a route: the entered tile's
    /// road or railroad, no partial-move roll, and a zone of control that ends
    /// the movement. Not the original's rules; an order uses
    /// [`Self::step_unit`].
    pub fn move_unit(&mut self, rules: &Rules, unit_idx: usize, x: u16, y: u16) -> MoveOutcome {
        self.move_unit_with_routes(rules, unit_idx, x, y, None, false)
    }

    /// Use a checked route connection when the caller supplies one. The
    /// original field-departure rule can spend movement without moving.
    pub(crate) fn move_unit_with_routes(
        &mut self,
        rules: &Rules,
        unit_idx: usize,
        x: u16,
        y: u16,
        route: Option<MovementRoute>,
        partial_movement_roll: bool,
    ) -> MoveOutcome {
        self.resolve_step(
            rules,
            unit_idx,
            x,
            y,
            StepRules::Staged {
                route,
                roll: partial_movement_roll,
            },
        )
    }

    fn resolve_step(
        &mut self,
        rules: &Rules,
        unit_idx: usize,
        x: u16,
        y: u16,
        by: StepRules,
    ) -> MoveOutcome {
        let none = MoveOutcome::default();
        let Some(unit) = self.units.get(unit_idx) else {
            return none;
        };
        // one step per request: the destination must be a neighbour
        // (reviewer finding #62 — no teleporting moves or attacks)
        if unit.id == 0 || !self.adjacent((unit.x, unit.y), (x, y)) || unit.moves_left == 0 {
            return none;
        }
        let owner = unit.owner;
        // The move routine marks every attempt that reaches it, refused or
        // not (`0x54cbfe`); the owner's next turn-start upkeep reads and
        // clears the mark.
        self.units[unit_idx].moved = true;
        if matches!(by, StepRules::Ordinary) && self.refuse_closed(rules, unit_idx, (x, y)) {
            return MoveOutcome {
                closed_refused: true,
                ..none
            };
        }
        if matches!(by, StepRules::Ordinary) && self.zone_refuses_step(rules, unit_idx, (x, y)) {
            if self.human_mask & (1 << (owner & 7)) != 0 {
                self.show_zone_units(owner, (x, y));
            }
            // The refusal exit (`0x550e90`).
            self.units[unit_idx].orders = crate::unit_orders::NONE;
            return MoveOutcome {
                zone_refused: true,
                ..none
            };
        }
        let unit = &self.units[unit_idx];
        if self
            .units
            .iter()
            .any(|u| u.id != 0 && (u.x, u.y) == (x, y) && u.owner != owner)
        {
            if self.attack_from_ship_refused(rules, unit_idx) {
                // `AMPHIB` (#563): refused, but the unit is woken.
                self.units[unit_idx].orders = crate::unit_orders::NONE;
                self.units[unit_idx].carrier = None;
                return none;
            }
            // A land unit does not attack onto the ocean (no message; seen
            // with ships and aircraft there, #564).
            if rules.unit_domain(usize::from(unit.type_id)).unwrap_or(0) == 0
                && self.map.terrain_at(x, y) == Some(OCEAN_TERRAIN)
            {
                return none;
            }
            if self.submarine_refused(rules, unit_idx, x, y) {
                return none;
            }
            if self.air_attack_refused(rules, unit_idx, x, y) {
                return none; // `FIGHTER` (#564)
            }
            if !self.may_attack_again(rules, unit_idx) {
                return none;
            }
            self.count_attack(unit_idx);
            if self.nuclear_attack(rules, unit_idx) {
                if self.defender_against(rules, unit_idx, (x, y)).is_none() {
                    return none;
                }
                return MoveOutcome {
                    strike: Some(self.missile_strike(rules, unit_idx, x, y)),
                    ..none
                };
            }
            let battle = self.attack(rules, unit_idx, x, y);
            let mut landing = None;
            let lost_at_sea = if battle.is_some() {
                // A surviving air attacker: its charge, a missile spent, and
                // the fuel check on its own tile (#564).
                if self.units[unit_idx].id != 0 && !self.after_attack(rules, unit_idx) {
                    landing = self.air_landing(rules, unit_idx, true);
                }
                self.trireme_check(rules, unit_idx)
            } else {
                Vec::new()
            };
            return MoveOutcome {
                battle,
                lost_at_sea,
                landing,
                ..none
            };
        }
        if self.missile_strike_applies(rules, unit_idx, x, y) {
            let strike = self.missile_strike(rules, unit_idx, x, y);
            return MoveOutcome {
                strike: Some(strike),
                ..none
            };
        }
        if self.occupy_refused(rules, unit_idx, x, y) {
            // `OCCUPY` (#564); the refusal exit wakes the unit (`0x550e90`).
            self.units[unit_idx].orders = crate::unit_orders::NONE;
            return none;
        }
        let domain = rules.unit_domain(unit.type_id as usize).unwrap_or(0);
        let Some(dest) = self.map.stored_index(x, y) else {
            return none; // outside the decodable grid
        };
        let (dest_terrain, dest_ground) = (self.map.terrain[dest], self.map.ground(dest));
        let is_ocean = dest_terrain == OCEAN_TERRAIN;
        // Domain gating (#563, `0x54c69b`): a ship enters ocean or its own
        // city (landfall is [`WorldState::landfall`]); a land unit enters an
        // ocean tile only to board an own ship with room.
        let city = self.city_at(x, y);
        let own_city = city.is_some_and(|c| self.cities[c].owner == u16::from(owner));
        let boarding = domain == 0 && is_ocean;
        match domain {
            2 if !is_ocean && !own_city => return none,
            0 if is_ocean && self.cargo_room(rules, owner, x, y) <= 0 => return none,
            _ => {}
        }
        let Some(dest_idx) = self.map.stored_index(x, y) else {
            return none;
        };
        let from = (unit.x, unit.y);
        let remaining = unit.moves_left;
        let (cost, zoc_ended, roll) = match by {
            StepRules::Ordinary => (self.step_cost(rules, unit_idx, (x, y)), false, true),
            StepRules::Staged { route, roll } => {
                let route = route.unwrap_or(MovementRoute {
                    road: self.map.road[dest_idx],
                    rail: self.map.rail[dest_idx],
                });
                let cost = if domain == 2 || domain == crate::air::DOMAIN_AIR {
                    self.movement_parts(rules)
                } else if route.rail {
                    0
                } else if route.road {
                    road_cost(rules, self.movement_parts(rules))
                } else {
                    terrain_cost(rules, dest_ground, self.movement_parts(rules))
                };
                // Leaving an enemy-adjacent tile into another one ended the
                // movement here; air units ignore zones of control (#564).
                let ended = domain != crate::air::DOMAIN_AIR
                    && self.beside_foreign(owner, from.0, from.1)
                    && self.beside_foreign(owner, x, y);
                (cost, ended, roll)
            }
        };
        // The partial-move roll is for land units only (`0x54eb47`).
        if roll && domain == 0 && !zoc_ended && remaining < cost {
            let unit = &self.units[unit_idx];
            let allowance =
                self.movement_allowance(rules, usize::from(unit.type_id), owner, unit.damage);
            // A cost of one asks no draw, and never comes here: something is left.
            if remaining < allowance && self.combat_rng.rand() % cost >= remaining {
                self.units[unit_idx].moves_left = 0;
                return MoveOutcome {
                    cost_thirds: remaining,
                    exhausted: true,
                    ..none
                };
            }
        }
        let charge = if roll { cost } else { cost.min(remaining) };
        // Entering a tile puts the unit (with a ship, its cargo) at the head
        // of the stack there (#563).
        let ground = self.ground_owner(x, y);
        let movers = if domain == 2 {
            self.sail(rules, unit_idx, (x, y))
        } else {
            self.place_at_head(&[unit_idx], (x, y));
            vec![unit_idx]
        };
        self.stepped_unnoticed(&movers, ground);
        let unit = &mut self.units[unit_idx];
        let civ = unit.owner;
        unit.moves_left = if zoc_ended {
            0
        } else {
            unit.moves_left.saturating_sub(charge)
        };
        if boarding {
            self.board(rules, unit_idx, (x, y));
        }
        let hut = self.village_at(rules, x, y);
        self.map.owner[dest_idx] = civ & 0x0F;
        // Arrival observation's order writes: nearby sentries/goto units wake
        // (`unit_orders`). Visibility and contact stay with their own code.
        self.wake_orders_after_move(rules, unit_idx);
        let hut_outcome = hut.then(|| self.enter_hut(rules, unit_idx));
        let lost_at_sea = self.trireme_check(rules, unit_idx);
        let landing = self.air_landing(rules, unit_idx, false);
        if matches!(by, StepRules::Ordinary) && (city.is_none() || own_city) {
            // `0x5500e2` refreshes the surviving mover. Foreign cities are
            // refreshed by occupation after their ownership changes.
            self.refresh_native_unit_notes(rules, unit_idx, civ);
        }
        MoveOutcome {
            moved: true,
            cost_thirds: charge,
            zoc_ended,
            hut,
            hut_outcome,
            lost_at_sea,
            landing,
            ..none
        }
    }

    /// What an ordinary step of `unit_idx` onto its neighbour `to` costs, in
    /// parts of a move (`0x54e93b`).
    pub(crate) fn step_cost(&self, rules: &Rules, unit_idx: usize, to: (u16, u16)) -> u32 {
        let u = &self.units[unit_idx];
        let t = usize::from(u.type_id);
        let parts = self.movement_parts(rules);
        if rules.unit_domain(t).unwrap_or(0) != 0 {
            return parts;
        }
        let (Some(a), Some(b)) = (
            self.map.stored_index(u.x, u.y),
            self.map.stored_index(to.0, to.1),
        ) else {
            return 0;
        };
        // An airbase (`0x42`) is no city.
        let city = |i: usize| self.map.improvements[i] & 0xC2 == 0x02;
        let along = |way: &[bool]| (way[a] || city(a)) && (way[b] || city(b));
        let diagonal =
            self.x_distance(i32::from(u.x), i32::from(to.0)) == 1 && u.y.abs_diff(to.1) == 1;
        let ways = self.ways(rules);
        let cost = if along(&self.map.rail) {
            ways.rail
        } else if rules.unit_flags(t).unwrap_or(0) & ALL_AS_ROAD != 0 {
            ways.alpine
        } else if along(&self.map.road) {
            ways.road
        } else if diagonal && self.map.river[a] && self.map.river[b] {
            ways.river
        } else {
            Cost::Ground
        };
        match cost {
            Cost::Parts(n) => n,
            Cost::Ground => terrain_cost(rules, self.map.ground(b), parts),
        }
    }

    /// `0x54cc29`: a unit that does not fly stays off terrain the rules close, unless its type stands
    /// anywhere. It comes before all else the step could be: a zone, an attack, a landing, a city taken, a route, a
    /// mission. Only scenarios close any terrain.
    pub fn closed_to(&self, rules: &Rules, unit: usize, to: (u16, u16)) -> bool {
        let t = usize::from(self.units[unit].type_id);
        let terrain = self.map.stored_index(to.0, to.1);
        (rules.unit_domain(t) != Some(1) || self.closes_the_air(rules))
            && rules.unit_advanced_flags(t) & crate::coast_goto::STANDS_ANYWHERE == 0
            && terrain.is_some_and(|i| crate::terrain_work::impassable(rules, self.map.ground(i)))
    }

    /// The refusal of a step onto closed terrain, in a game that has asked for it: the unit is marked as
    /// moved and loses its orders, an automated one its movement too (`0x550e90`). A step that is not
    /// refused changes nothing.
    pub(crate) fn refuse_closed(&mut self, rules: &Rules, unit: usize, to: (u16, u16)) -> bool {
        if !self.terrain_closed || !self.closed_to(rules, unit, to) {
            return false;
        }
        let u = &mut self.units[unit];
        u.moved = true;
        u.orders = crate::unit_orders::NONE;
        if u.automated {
            u.moves_left = 0;
        }
        true
    }

    /// Whether a zone of control refuses the step of `unit_idx` onto its
    /// neighbour `to` (`0x54ccd3`): a land unit on land whose type does not
    /// ignore zones, an empty tile, and both tiles in a zone. A tile with
    /// units, the civ's own among them, is never refused.
    pub fn zone_refuses_step(&self, rules: &Rules, unit_idx: usize, to: (u16, u16)) -> bool {
        let u = &self.units[unit_idx];
        let t = usize::from(u.type_id);
        rules.unit_domain(t).unwrap_or(0) == 0
            && rules.unit_flags(t).unwrap_or(0) & IGNORES_ZONES == 0
            && self.map.terrain_at(u.x, u.y) != Some(OCEAN_TERRAIN)
            && !self.units.iter().any(|o| o.id != 0 && (o.x, o.y) == to)
            && self.zone_of_control((u.x, u.y), u.owner)
            && self.zone_of_control(to, u.owner)
    }

    /// Whether the tile lies in a zone of control against `civ` (`0x56b307`):
    /// it is not a city, and a neighbour on the same kind of ground (ocean or
    /// land) holds units of a civ that is neither `civ` nor, by `civ`'s own
    /// diplomacy word, its ally. The original reads a tile's unit bit and
    /// owner; the engine keeps no live unit bit and asks the units.
    pub fn zone_of_control(&self, at: (u16, u16), civ: u8) -> bool {
        let Some(i) = self.map.stored_index(at.0, at.1) else {
            return false;
        };
        if self.city_owner_at(i).is_some() {
            return false;
        }
        let ocean = self.map.terrain[i] == OCEAN_TERRAIN;
        self.units.iter().any(|u| {
            u.id != 0
                && u.owner != civ
                && self.diplomacy[usize::from(civ & 7)][usize::from(u.owner & 7)] & ALLIED == 0
                && self.adjacent(at, (u.x, u.y))
                && (self.map.terrain_at(u.x, u.y) == Some(OCEAN_TERRAIN)) == ocean
        })
    }

    /// A refused person sees the tiles beside the refused one that hold units
    /// on the same kind of ground (`0x54bde1`).
    fn show_zone_units(&mut self, civ: u8, at: (u16, u16)) {
        let ocean = self.map.terrain_at(at.0, at.1) == Some(OCEAN_TERRAIN);
        let shown: Vec<usize> = self
            .units
            .iter()
            .filter(|u| u.id != 0 && self.adjacent(at, (u.x, u.y)))
            .filter_map(|u| self.map.stored_index(u.x, u.y))
            .filter(|&i| (self.map.terrain[i] == OCEAN_TERRAIN) == ocean)
            .collect();
        for i in shown {
            self.map.visible[i] |= 1 << (civ & 7);
            self.shown(i, civ);
        }
    }

    /// True when (x, y) is adjacent ([`WorldState::adjacent`]) to any unit of
    /// another civilization: the staged steps' zone test.
    fn beside_foreign(&self, owner: u8, x: u16, y: u16) -> bool {
        self.units
            .iter()
            .any(|u| u.id != 0 && u.owner != owner && self.adjacent((u.x, u.y), (x, y)))
    }
}

#[cfg(test)]
mod tests {
    fn records(field: &str) -> Vec<Vec<i64>> {
        if matches!(field, "-" | "*") {
            return Vec::new();
        }
        field
            .split('+')
            .map(|r| r.split(',').map(|v| v.parse().unwrap()).collect())
            .collect()
    }

    /// The world of one line of `movement-step-vectors.txt`, with the mover
    /// as unit 0, and its Rules: bare grassland but for the listed tiles.
    fn native_step_world(base: &WorldState, f: &[&str]) -> (WorldState, Rules) {
        let t: Vec<i64> = records(f[3])[0].clone();
        // Only `road-steps-vectors.txt` says how many road steps make a move, and `totpp-movement-vectors.txt`, which
        // goes on with the rows of ToTPP and the parts of a move they make.
        let road_steps: u32 = f.get(25).map_or(3, |f| f.parse().unwrap());
        let parts = f.get(27).map_or(road_steps, |f| f.parse().unwrap());
        let mut text = format!("@COSMIC\n{road_steps}\n\n@COSMIC2\n");
        for row in f.get(26).iter().flat_map(|f| f.split('/')) {
            text += &format!("{}\n", row.replace(':', ", "));
        }
        text += "\n@UNITS\n";
        for i in 0..24 {
            text += &match i {
                20 => format!(
                    "Mover, nil, {}, {}., {}, 2a, 2d, {}h, 1f, 4, 0, {}, nil, {:015b}\n",
                    t[0], t[1], t[4], t[2], t[5], t[3]
                ),
                22 => "Ship, nil, 2, 3., 0, 2a, 2d, 1h, 1f, 4, 2, 4, nil, 000000000000000\n".into(),
                23 => {
                    "Plane, nil, 1, 6., 2, 2a, 2d, 1h, 1f, 4, 0, 3, nil, 000000000000000\n".into()
                }
                _ => "Land, nil, 0, 1., 0, 2a, 2d, 1h, 1f, 4, 0, 1, nil, 000000000000000\n".into(),
            };
        }
        text += "\n@TERRAIN\n";
        for cost in [1, 1, 1, 2, 2, 3, 1, 2, 2, 2, 1] {
            text += &format!("Ground, {cost}, 2, 1, 1, 1\n");
        }
        let rules = tot_kit::parse_rules(&text);
        let (stored_w, stored_h) = (20usize, 24usize);
        let n = stored_w * stored_h;
        let mut w = base.clone();
        w.map = crate::MapState {
            stored_w,
            stored_h,
            terrain: vec![2; n],
            landmass: vec![1; n],
            landmass_values: vec![0; 2 * n],
            landmass_sizes: Vec::new(),
            fertile_land: Vec::new(),
            site_bits: vec![0; n],
            fertility: vec![0; n],
            special: vec![false; n],
            river: vec![false; n],
            road: vec![false; n],
            rail: vec![false; n],
            improvements: vec![0; n],
            visible: vec![0; n],
            known_improvements: std::array::from_fn(|_| vec![0; n]),
            owner: vec![0x0f; n],
            resource_seed: 0,
            huts_enabled: false,
            other_seeds: Vec::new(),
        };
        for r in records(f[8]) {
            let i = w.map.stored_index(r[0] as u16, r[1] as u16).unwrap();
            w.map.terrain[i] = r[2] as u8;
            w.map.river[i] = r[3] != 0;
            w.map.improvements[i] = r[4] as u8;
            w.map.road[i] = r[4] & 0x10 != 0;
            w.map.rail[i] = r[4] & 0x20 != 0;
        }
        let civ: u8 = f[1].parse().unwrap();
        w.turn_begun = 0xff; // the turn-start upkeep is not part of a step
        w.count_in_road_steps(&rules);
        if f.len() == 28 {
            w.count_in_ways(&rules);
        }
        assert_eq!(w.movement_parts(&rules), parts, "{f:?}");
        w.human_mask = 1 << 1;
        w.game_flags = 0x10 | if f[2] == "1" { GAME_FLAG_FLAT } else { 0 };
        w.techs = [[0; 32]; 8];
        w.wonders.iter_mut().for_each(|c| *c = -1);
        w.diplomacy = [[0x2001; 8]; 8];
        for (other, ours, theirs) in [
            (4usize, 0x2009, 0x2009),
            (5, 0x2005, 0x2005),
            (6, 0x2001, 0x2009),
            (7, 0x2009, 0x2001),
        ] {
            w.diplomacy[usize::from(civ)][other] = ours;
            w.diplomacy[other][usize::from(civ)] = theirs;
        }
        let city = w.cities[0].clone();
        w.cities.clear();
        for (k, r) in records(f[10]).iter().enumerate() {
            let (x, y) = (r[0] as u16, r[1] as u16);
            let i = w.map.stored_index(x, y).unwrap();
            w.map.owner[i] = r[2] as u8;
            w.cities.push(crate::City {
                x,
                y,
                owner: r[2] as u16,
                size: 3,
                map_id: 0,
                city_id: 900 + k as u32,
                ..city.clone()
            });
        }
        let blank = w.units[0].clone();
        w.units.clear();
        let at = &records(f[7])[0];
        let mut units = vec![vec![at[0], at[1], i64::from(civ), 20]];
        units.extend(records(f[9]));
        for (i, r) in units.iter().enumerate() {
            let (x, y) = (r[0] as u16, r[1] as u16);
            let stack_pos = w.units.iter().filter(|u| (u.x, u.y) == (x, y)).count() as u16;
            let tile = w.map.stored_index(x, y).unwrap();
            w.map.owner[tile] = r[2] as u8;
            w.units.push(crate::Unit {
                type_id: r[3] as u8,
                owner: r[2] as u8,
                x,
                y,
                id: 100 + i as u32,
                damage: 0,
                orders: 0xff,
                goto: None,
                carrier: None,
                home: crate::NO_HOME,
                stack_pos,
                moved: false,
                veteran: false,
                ..blank.clone()
            });
        }
        w.units[0].damage = f[4].parse().unwrap();
        w.units[0].orders = u8::from_str_radix(f[6], 16).unwrap();
        w.units[0].goto = (f[6] == "c").then_some((4, 12));
        w.units[0].moves_left = w
            .movement_allowance(&rules, 20, civ, w.units[0].damage)
            .saturating_sub(f[5].parse().unwrap());
        w.combat_rng = crate::combat::CrtRand::new(f[11].parse().unwrap());
        (w, rules)
    }

    /// Every context of `tools/closed_terrain_check.py`: who the original refuses closed terrain, given as every
    /// order that steps there, and what the refusal leaves; and in a game that has not asked for the rule
    /// nothing is refused for it.
    #[test]
    fn native_closed_terrain_vectors() {
        use crate::player::{Order, OrderResult};
        let base = crate::boot(&crate::tests_support::synthetic_save(), 1);
        let (mut refused, mut passed, mut spent_all, mut exempt) = (0, 0, 0, 0);
        for line in include_str!("../../../docs/evidence/closed-terrain-vectors.txt")
            .lines()
            .filter(|l| !l.starts_with('#'))
        {
            let mut f: Vec<&str> = line.split_whitespace().collect();
            let extra: Vec<&str> = f[11].split(',').collect();
            let closed = u16::from_str_radix(extra[0], 16).unwrap();
            let (anywhere, automated) = (extra[1] == "1", extra[2] == "1");
            f[11] = "0";
            let (mut w, mut rules) = native_step_world(&base, &f);
            let terrain = &mut rules.sections.get_mut("TERRAIN").unwrap().rows;
            for (t, row) in terrain.iter_mut().enumerate() {
                row.resize(16, String::new());
                row[15] = if closed >> t & 1 != 0 { "yes" } else { "no" }.into();
            }
            if anywhere {
                let types: String = (0..24)
                    .map(|i| format!("0,0,0,0,0,0,{}\n", if i == 20 { "00010000" } else { "0" }))
                    .collect();
                let advanced = tot_kit::parse_rules(&format!("@UNITS_ADVANCED\n{types}"));
                let types = advanced.section("UNITS_ADVANCED").unwrap().clone();
                rules.sections.insert("UNITS_ADVANCED".into(), types);
            }
            w.units[0].automated = automated;
            let at = &records(f[7])[0];
            let (dx, dy) = NEIGHBOURS[at[2] as usize];
            let to = w.offset_tile(at[0] as u16, at[1] as u16, dx, dy).unwrap();
            let native = f[12] == "refused";
            let ground = usize::from(w.map.terrain_at(to.0, to.1).unwrap());
            let shut = crate::terrain_work::impassable(&rules, ground);
            assert_eq!(shut, closed >> ground & 1 != 0, "{line}");
            exempt += usize::from(shut && anywhere);
            assert_eq!(w.closed_to(&rules, 0, to), native, "{line}");
            let mut old = w.clone();
            assert!(!old.refuse_closed(&rules, 0, to), "not asked for: {line}");
            assert_eq!(old.checksum(), w.checksum());
            if w.units[0].moves_left == 0 {
                continue;
            }
            w.terrain_closed = true;
            let mut orders = vec![Order::Move { unit: 0, to }, Order::MoveSure { unit: 0, to }];
            if let Some(city) = w.city_at(to.0, to.1) {
                orders.push(Order::OccupyCity { unit: 0, city });
                orders.push(Order::OccupySure { unit: 0, city });
            }
            let closed = OrderResult::Rejected(CLOSED_REFUSED);
            for order in orders {
                let (mut now, civ) = (w.clone(), w.units[0].owner);
                now.human_mask = 0; // nobody is asked anything
                assert_eq!(
                    now.apply_order(&rules, None, civ, order) == closed,
                    native,
                    "{order:?} {line}"
                );
                assert!(!native || now.units[0].moved, "{order:?} {line}");
            }
            if !native {
                passed += 1;
                continue;
            }
            refused += 1;
            let out = w.step_unit(&rules, 0, to.0, to.1);
            assert!(out.closed_refused && !out.moved, "{line}");
            let after: Vec<&str> = f[13].split(',').collect();
            let u = &w.units[0];
            assert_eq!(
                (format!("{:x}", u.orders).as_str(), u.moved),
                (after[1], true),
                "{line}"
            );
            // The original counts what is spent, up to the whole allowance.
            let all = after[0] != f[5];
            assert_eq!(u.moves_left == 0, all, "{line}");
            spent_all += usize::from(all);
        }
        assert!(
            refused > 700 && passed > 600 && spent_all > 100 && exempt > 100,
            "{refused} {passed} {spent_all}"
        );
    }

    /// A unit's whole movement where a move is 1, 2, 4 or 5 road steps (`tools/road_steps_check.py`).
    #[test]
    fn native_road_steps_allowances() {
        let mut checked = 0;
        for line in include_str!("../../../docs/evidence/road-steps-vectors.txt")
            .lines()
            .filter_map(|l| l.strip_prefix("allowance "))
        {
            let v: Vec<u32> = line.split(' ').map(|x| x.parse().unwrap()).collect();
            let whole = movement_allowance(&MovementInput {
                part: v[0],
                moves: v[1],
                domain: v[2] as u8,
                flags: v[3],
                max_hp: v[4] as i32,
                damage: v[5] as u8,
                persistent_damage: v[6] != 0,
                nuclear_power: v[7] != 0,
                lighthouse: v[8] != 0,
                magellan: v[9] != 0,
            });
            assert_eq!(whole, v[10], "{line}");
            checked += 1;
        }
        assert_eq!(checked, 800);
    }

    /// Every native step of `tools/movement_step_check.py` (#803), given as
    /// the order a player gives ([`crate::player::Order::Move`]; a foreign
    /// city's is the entry of `OccupyCity`, up to the capture the probe
    /// replaced): where the unit is, its movement left and orders, the CRT
    /// draws and state, the reason a person is told, and the tiles a refusal
    /// shows. What only a computer civ's step meets and the engine does not
    /// model is counted, not compared.
    #[test]
    fn native_movement_step_vectors() {
        // And those of `tools/road_steps_check.py` (#117), where another number of road steps makes a move.
        let others = include_str!("../../../docs/evidence/road-steps-vectors.txt");
        let lines = include_str!("../../../docs/evidence/movement-step-vectors.txt").lines();
        let seen = replay_steps(
            lines
                .chain(others.lines().filter(|l| !l.starts_with("allowance")))
                .filter(|l| !l.starts_with('#') && !l.is_empty()),
        );
        assert_eq!(seen.values().sum::<usize>(), 3360, "{seen:?}");
    }

    /// The same under the rows of `@COSMIC2` about movement: the original with ToTPP's own patches in it
    /// (`tools/totpp_movement_check.py`).
    #[test]
    fn native_movement_steps_under_totpps_rows() {
        let text = include_str!("../../../docs/evidence/totpp-movement-vectors.txt");
        let seen = replay_steps(text.lines().filter(|l| !l.starts_with('#')));
        assert_eq!(seen.values().sum::<usize>(), 3520, "{seen:?}");
        assert!(seen["person roll-failed"] > 100, "{seen:?}");
    }

    /// Steps in the form of `movement-step-vectors.txt`, given as the order a player gives: how many of each kind.
    fn replay_steps<'a>(
        lines: impl Iterator<Item = &'a str>,
    ) -> std::collections::BTreeMap<String, usize> {
        use crate::player::{Order, OrderResult};
        let base = crate::boot(&crate::tests_support::synthetic_save(), 1);
        let mut seen = std::collections::BTreeMap::<String, usize>::new();
        for line in lines {
            let f: Vec<&str> = line.split_whitespace().collect();
            assert!(matches!(f.len(), 25 | 26 | 28), "{line}");
            let (mut w, rules) = native_step_world(&base, &f);
            let (kind, branch) = (f[0], f[14]);
            let civ: u8 = f[1].parse().unwrap();
            let who = if civ == 1 { "person" } else { "computer" };
            let mut count = |k: String| *seen.entry(k).or_default() += 1;
            if matches!(branch, "straight-back" | "crowded")
                || f[12].split(',').nth(1).unwrap().parse::<u8>().unwrap() >= 19 && branch == "zone"
            {
                assert_eq!((who, f[17]), ("computer", "0"), "{line}");
                count("not modelled".into());
                continue;
            }
            let at = &records(f[7])[0];
            let from = (at[0] as u16, at[1] as u16);
            let (dx, dy) = NEIGHBOURS[at[2] as usize];
            let Some(to) = w.offset_tile(from.0, from.1, dx, dy) else {
                assert_eq!(branch, "off-map", "{line}");
                count("off-map".into());
                continue;
            };
            assert_ne!(branch, "off-map", "{line}");
            if w.units[0].moves_left == 0 {
                // No order reaches the step with nothing left; the original's
                // routine stays put too, after its zone test.
                assert!(matches!(branch, "no-moves" | "zone" | "no-ship"), "{line}");
                let order = w.apply_order(&rules, None, civ, Order::Move { unit: 0, to });
                assert_eq!(order, OrderResult::Rejected("no moves left"), "{line}");
                assert_eq!((w.units[0].x, w.units[0].y, f[17]), (from.0, from.1, "0"));
                count("nothing left".into());
                continue;
            }
            count(format!("{who} {branch}"));
            // An order given by hand clears the unit's standing orders before the
            // step; a Go To walk steps with them, so they are compared there.
            let mut walk = w.clone();
            let walked = walk.step_unit(&rules, 0, to.0, to.1);
            let result = if kind == "capture" {
                let city = w.city_at(to.0, to.1).unwrap();
                match w.occupation_entry(&rules, 0, city) {
                    Ok(_) => OrderResult::Moved,
                    Err(crate::capture::ENTRY_EXHAUSTED) => OrderResult::MovementExhausted,
                    Err(why) => OrderResult::Rejected(why),
                }
            } else {
                w.apply_order(&rules, None, civ, Order::Move { unit: 0, to })
            };
            let u = &w.units[0];
            let place = records(f[15])[0].clone();
            assert_eq!(
                (i64::from(u.x), i64::from(u.y)),
                (place[0], place[1]),
                "{result:?} {line}"
            );
            assert_eq!(u.moves_left.to_string(), f[17], "{result:?} left: {line}");
            assert_eq!(w.combat_rng.draws().to_string(), f[19], "draws: {line}");
            assert_eq!(w.combat_rng.state().to_string(), f[20], "CRT state: {line}");
            let told = f[21].split('+').any(|m| m == "ZOC");
            match branch {
                "moved" => assert_eq!(result, OrderResult::Moved, "{line}"),
                "roll-failed" => assert_eq!(result, OrderResult::MovementExhausted, "{line}"),
                "zone" => {
                    assert_eq!(result, OrderResult::Rejected(ZONE_REFUSED), "{line}");
                    // The box opens with the tutorial on, the sound always.
                    assert_eq!(told, civ == 1 && f[12].ends_with(",1"), "{line}");
                    let mut shown: Vec<usize> =
                        w.visible_indices(&rules, civ).into_iter().collect();
                    shown.extend(
                        records(f[22])
                            .iter()
                            .filter_map(|r| w.map.stored_index(r[0] as u16, r[1] as u16)),
                    );
                    shown.sort_unstable();
                    shown.dedup();
                    let bit = 1 << civ;
                    let sees: Vec<usize> = (0..w.map.visible.len())
                        .filter(|&i| w.map.visible[i] & bit != 0)
                        .collect();
                    assert_eq!(sees, shown, "{line}");
                }
                "no-ship" => {
                    assert!(matches!(result, OrderResult::Rejected(_)), "{line}")
                }
                _ => panic!("{line}"),
            }
            assert!(!told || branch == "zone", "{line}");
            // No room at sea: the original clears the orders on its way out
            // (`0x550e90`); that exit is not the step's rule.
            if branch != "no-ship" {
                let v = &walk.units[0];
                if branch != "moved" {
                    // Orders written on arrival are the sighting's, not the step's.
                    assert_eq!(format!("{:x}", v.orders), f[18], "orders: {line}");
                }
                assert!(u.moved && v.moved, "{line}");
                assert_eq!(walked.zone_refused, branch == "zone", "{line}");
                assert_eq!(walked.exhausted, branch == "roll-failed", "{line}");
            }
        }
        seen
    }

    /// #565: the native x correction 0x566ae2 joins the seam on a wrapping
    /// world and leaves a flat world's edges closed.
    #[test]
    fn adjacency_and_moves_cross_the_seam_only_on_wrapping_worlds() {
        let mut w = world_with_map();
        let w2 = 2 * w.map.stored_w as i32;
        assert_eq!((w.wrap_x(-1), w.wrap_x(w2), w.wrap_x(3)), (w2 - 1, 0, 3));
        assert!(w.wraps());
        let east = (w2 as u16 - 1, 1);
        assert!(w.adjacent((0, 0), east), "diagonal across the seam");
        assert!(w.adjacent((1, 1), (w2 as u16 - 1, 1)), "two columns across");
        assert!(
            !is_adjacent((0, 0), east),
            "the plain grid test stays closed"
        );
        // A knight walks east off the map onto column 0 of the same world.
        let rules = tot_kit::parse_rules(rules_text());
        w.start_turn(&rules);
        (w.units[0].x, w.units[0].y) = (w2 as u16 - 1, 1);
        w.units[2].id = 0; // no enemy ZOC in the way
        let out = w.step_unit(&rules, 0, 0, 2);
        assert!(out.moved, "{out:?}");
        assert_eq!((w.units[0].x, w.units[0].y), (0, 2));
        w.game_flags |= GAME_FLAG_FLAT;
        assert!(!w.wraps());
        assert!(!w.adjacent((0, 0), east));
        assert_eq!(w.offset_tile(0, 0, -1, 1), None);
        assert!(
            !w.step_unit(&rules, 0, w2 as u16 - 1, 1).moved,
            "a flat edge is closed"
        );
    }

    use super::*;
    use crate::rng::Lcg64;
    use crate::Unit;

    #[test]
    fn original_maximum_movement_and_world_adapter() {
        let advances: String = (0..100)
            .map(|n| format!("Advance{n},0,0,nil,nil,0,0 ; {}\n", tot_kit::ADVANCE_IDS[n]))
            .collect();
        let mut cases = 0;
        for line in include_str!("../../../docs/evidence/movement-allowance-vectors.txt")
            .lines()
            .filter(|l| !l.starts_with('#'))
        {
            let v: Vec<i32> = line
                .split_whitespace()
                .map(|x| x.parse().unwrap())
                .collect();
            let input = MovementInput {
                part: 3,
                moves: v[0] as u32,
                domain: v[1] as u8,
                flags: v[2] as u32,
                max_hp: v[3],
                damage: v[4] as u8,
                persistent_damage: v[5] != 0,
                nuclear_power: v[6] != 0,
                lighthouse: v[7] != 0 && v[9] == 0,
                magellan: v[8] != 0,
            };
            assert_eq!(movement_allowance(&input), v[10] as u32, "pure {line}");
            let rules = tot_kit::parse_rules(&format!(
                "@UNITS\nTest,nil,{},{}.,0,1a,1d,{}h,1f,1,0,0,nil,{:015b}\n@CIVILIZE\n{}@ENDWONDER\nnil\nnil\nnil\nAFl\nnil\nnil\nnil\nnil\nnil\nnil\nnil\nnil\nnil\n",
                v[1], v[0], v[3]/10, v[2], advances));
            let mut w = crate::boot(&crate::tests_support::synthetic_save(), 1);
            w.techs = [[0; 32]; 8];
            w.wonders = [-1; 28];
            w.cities[0].city_id = 1;
            w.cities[0].owner = 1;
            if v[6] != 0 {
                w.techs[1][59 / 8] |= 1 << (59 % 8);
            }
            if v[7] != 0 {
                w.wonders[3] = 0;
            }
            if v[8] != 0 {
                w.wonders[12] = 0;
            }
            if v[9] != 0 {
                w.techs[7][0] |= 1;
            }
            w.game_flags = if v[5] != 0 { 16 } else { 0 };
            w.units.truncate(1);
            w.units[0].type_id = 0;
            w.units[0].owner = 1;
            w.units[0].damage = v[4] as u8;
            assert_eq!(
                w.movement_allowance(&rules, 0, 1, v[4] as u8),
                v[10] as u32,
                "world {line}"
            );
            w.start_turn(&rules);
            assert_eq!(w.units[0].moves_left, v[10] as u32, "turn {line}");
            cases += 1;
        }
        assert_eq!(cases, 1024);
    }

    #[test]
    fn dead_slots_cannot_move_or_exert_zone_of_control() {
        let rules = tot_kit::parse_rules(rules_text());
        let mut w = world_with_map();
        w.units.truncate(1);
        w.units[0].x = 0;
        w.units[0].y = 0;
        let mut corpse = w.units[0].clone();
        corpse.id = 0;
        corpse.owner = 2;
        corpse.x = 1;
        corpse.y = 1;
        w.units.push(corpse);
        let dest = w.map.stored_index(2, 0).unwrap();
        w.map.terrain[dest] = 1;
        w.start_turn(&rules);
        assert!(!w.step_unit(&rules, 1, 3, 1).moved);
        let out = w.step_unit(&rules, 0, 2, 0);
        assert!(out.moved && !out.zone_refused);
        assert_eq!(w.units[0].moves_left, 3);
    }

    fn rules_text() -> &'static str {
        "@COSMIC\r\n3       ; Road movement multiplier\r\n\
         @TERRAIN\r\nDesert,  1, 2,  0,1,0,  no, 0, 0, 0,  no, 0, 0, 0,  no, no\r\n\
         Plains,  1, 2,  1,1,0,  yes, 1, 5, 1,  For, 0,15, 0,  Grs, no\r\n\
         Grassland,  1, 2,  2,1,0,  yes, 1, 5, 2,  For, 0,10, 0,  Hil, no\r\n\
         Forest,  2, 3,  1,2,0,  Pln, 0, 5, 5,  no,  0, 5, 0,  Grs, no\r\n\
         Hills,   2, 4,  1,0,0,  yes, 1,10, 0,  yes, 3,10, 1,  Pln, no\r\n\
         Mountains,3,6,  0,1,0,  no,  0, 0, 0,  yes, 1,10, 6,  Hil, no\r\n\
         Tundra,  1, 2,  1,0,0,  yes, 1,10, 1,  no,  0, 0, 0,  Drt, no\r\n\
         Glacier, 2, 2,  0,0,0,  no,  0, 0, 0,  yes, 1,15, 3,  Tun, no\r\n\
         Swamp,   2, 3,  1,0,0,  Grs, 0,15, 6,  For, 0,15, 0,  Pln, no\r\n\
         Jungle,  2, 3,  1,0,0,  Grs, 0,15, 6,  For, 0,15, 0,  Pln, no\r\n\
         Ocean,   1, 2,  1,0,2,  no,  0, 0, 0,  no,  0, 0, 0,  no, no\r\n\
         @UNITS\r\n\
         Settlers,     Exp, 0,  1.,0,  0a,1d,  2h,1f,  4,0,  5, nil, 000000000000000\r\n\
         Knights,      Ldr, 0,  2.,0,  4a,2d,  1h,1f,  4,0,  0, Chi, 000000000000000\r\n\
         Trireme,      Nav, 2,  3.,0,  1a,1d,  1h,1f,  4,2,  4, Map, 000000000100000\r\n"
    }

    fn world_with_map() -> WorldState {
        // 4x4 stored grid. Logical (x, y) maps to stored y*4 + x/2 (the
        // game's accessor, evidence §Map tile framing).
        //   tile (2,0) [stored 1]  = ocean
        //   stored row 2           = road strip (logical y=2)
        let surface = 16usize;
        let mut terrain = vec![1u8; surface];
        let mut road = vec![false; surface];
        terrain[1] = OCEAN_TERRAIN;
        for r in road.iter_mut().take(12).skip(8) {
            *r = true;
        }
        let improvements = road.iter().map(|&r| if r { 0x10 } else { 0 }).collect();
        WorldState {
            cast: Default::default(),
            game_over: None,
            production_context: None,
            power_order: [0; 8],
            game_mode: 0,
            ai_state: tot_kit::SavedAiState::default(),
            calendar: Some(tot_kit::CalendarSettings::default()),
            scenario_objectives: None,
            free_research: [0; 8],
            city_counts: [0; 8],
            next_unit_id: 2,
            next_city_id: 1,
            turn: 1,
            year: -4000,
            difficulty: 4,
            rivals: 1,
            seed_word: 0x0200,
            game_flags: 0x10,
            human_mask: 0x02,
            wonders: [-1; 28],
            treasury: [0; 8],
            governments: [0; 8],
            science_rates: [0; 8],
            tax_rates: [0; 8],
            diplomacy: [[0; 8]; 8],
            research: [tot_kit::ResearchState::default(); 8],
            research_settings: tot_kit::ResearchSettings::default(),
            techs: [[0; 32]; 8],
            civs: vec![],
            units: vec![
                Unit {
                    type_id: 1, // Knights, move 2
                    owner: 1,
                    x: 5,
                    y: 1,
                    is_leader: false,
                    moves_left: 6,
                    veteran: false,
                    damage: 0,
                    orders: 0xff,
                    stack_pos: 0,
                    work: 0,
                    moved: false,
                    paradropped: false,
                    automated: false,
                    goto: None,
                    carrier: None,
                    home: crate::NO_HOME,
                    id: 1,
                },
                Unit {
                    type_id: 2, // Trireme, sea on (2,0)=ocean
                    owner: 1,
                    x: 2,
                    y: 0,
                    is_leader: false,
                    moves_left: 9,
                    veteran: false,
                    damage: 0,
                    orders: 0xff,
                    stack_pos: 0,
                    work: 0,
                    moved: false,
                    paradropped: false,
                    automated: false,
                    goto: None,
                    carrier: None,
                    home: crate::NO_HOME,
                    id: 1,
                },
                Unit {
                    type_id: 1,
                    owner: 2, // enemy knight for ZOC
                    x: 7,
                    y: 3,
                    is_leader: false,
                    moves_left: 6,
                    veteran: false,
                    damage: 0,
                    orders: 0xff,
                    stack_pos: 0,
                    work: 0,
                    moved: false,
                    paradropped: false,
                    automated: false,
                    goto: None,
                    carrier: None,
                    home: crate::NO_HOME,
                    id: 1,
                },
            ]
            .into(),
            cities: vec![],
            map: crate::MapState {
                stored_w: 4,
                stored_h: 4,
                terrain,
                landmass: vec![1; surface],
                landmass_values: vec![100; 256],
                landmass_sizes: Vec::new(),
                fertile_land: Vec::new(),
                site_bits: vec![0; surface],
                fertility: vec![0; surface],
                special: vec![false; surface],
                river: vec![false; surface],
                road,
                rail: vec![false; surface],
                improvements,
                visible: vec![0; surface],
                known_improvements: std::array::from_fn(|_| Vec::new()),
                owner: vec![0xF; surface],
                resource_seed: 0,
                huts_enabled: false,
                other_seeds: Vec::new(),
            },
            rng: Lcg64::new(1),
            combat_rng: crate::combat::CrtRand::new(1),
            rng_seed: 1,
            native_ai: None,
            automation: Default::default(),
            barbarians: Default::default(),
            city_news: Vec::new(),
            tech_groups: Default::default(),
            warming: crate::pollution::Warming::new(1),
            turn_begun: 0,
            long_moves: Default::default(),
            terrain_closed: false,
            corrections: 0,
            barbarians_ashore: None,
            sent: Vec::new(),
            at_gates: Vec::new(),
            ship_parts_owed: Vec::new(),
            found_submarines: Vec::new(),
            ship_news: Vec::new(),
            fight_notes: None,
            name_counters: [0; 21],
            city_lists: None,
            elsewhere: None,
            transporters: Vec::new(),
            ways: Default::default(),
            to_build: Default::default(),
            journeys: Default::default(),
            scripts: Default::default(),
        }
    }

    #[test]
    fn start_turn_sets_moves_from_rules() {
        let rules = tot_kit::parse_rules(rules_text());
        let mut w = world_with_map();
        w.start_turn(&rules);
        assert_eq!(w.units[0].moves_left, 6, "Knights move 2 ⇒ 6 thirds");
        assert_eq!(w.units[1].moves_left, 9, "Trireme move 3 ⇒ 9 thirds");
    }

    #[test]
    fn plains_cost_one_point_three_thirds() {
        let rules = tot_kit::parse_rules(rules_text());
        let mut w = world_with_map();
        w.start_turn(&rules);
        // (5,1) → (6,0) NE: plains, no road (road only on stored row 2)
        let out = w.step_unit(&rules, 0, 6, 0);
        assert!(out.moved);
        assert_eq!(out.cost_thirds, 3);
        assert_eq!(w.units[0].moves_left, 3);
    }

    #[test]
    fn road_costs_one_third() {
        let rules = tot_kit::parse_rules(rules_text());
        let mut w = world_with_map();
        w.start_turn(&rules);
        // Row 2 is road. Stepping onto it from open ground costs the ground,
        // one point: `0x54ea25` asks a road or a city at both ends (#803;
        // before, the entered tile alone gave the third).
        let out = w.step_unit(&rules, 0, 6, 2); // SE
        assert!(out.moved);
        assert_eq!(out.cost_thirds, 3);
        w.units[2].id = 0; // the enemy's zone of control is no part of it
        let out = w.step_unit(&rules, 0, 4, 2); // W, along the road
        assert!(out.moved);
        assert_eq!(out.cost_thirds, 1);
    }

    /// The staged scenario code's step keeps its own rules: the entered
    /// tile's road, and a zone of control that ends the movement.
    #[test]
    fn the_staged_step_keeps_its_rules() {
        let rules = tot_kit::parse_rules(rules_text());
        let mut w = world_with_map();
        w.start_turn(&rules);
        assert_eq!(w.move_unit(&rules, 0, 6, 2).cost_thirds, 1);
        let mut w = world_with_map();
        w.start_turn(&rules);
        (w.units[0].x, w.units[0].y) = (5, 3);
        let out = w.move_unit(&rules, 0, 6, 2);
        assert!(out.moved && out.zoc_ended && !out.zone_refused);
        assert_eq!(w.units[0].moves_left, 0);
    }

    #[test]
    fn terrain_cost_scales_and_min_charge() {
        let rules = tot_kit::parse_rules(rules_text());
        let mut w = world_with_map();
        // forest (cost 2 ⇒ 6 thirds) at (6,0); unit has 6 ⇒ lands with 0
        let idx = w.map.stored_index(6, 0).unwrap();
        w.map.terrain[idx] = 3; // Forest
        let out = w.step_unit(&rules, 0, 6, 0);
        assert!(out.moved);
        assert_eq!(out.cost_thirds, 6);
        assert_eq!(w.units[0].moves_left, 0);
    }

    #[test]
    fn entering_a_hut_takes_it() {
        let rules = tot_kit::parse_rules(rules_text());
        let mut w = world_with_map();
        w.start_turn(&rules);
        w.map.huts_enabled = true;
        // pick the first seed that puts a hut on (6,0), NE of the knight
        w.map.resource_seed = (0..u16::MAX)
            .find(|&s| crate::placement::hut_hash(s, 6, 0))
            .unwrap();
        assert!(w.map.hut_at(6, 0));
        let out = w.step_unit(&rules, 0, 6, 0);
        assert!(out.moved && out.hut);
        let i = w.map.stored_index(6, 0).unwrap();
        assert_eq!(w.map.owner[i], 1, "entering makes the tile the civ's");
        assert!(!w.map.hut_at(6, 0), "an owned tile holds no hut");
        // back and forth: the hut does not come back
        w.units[0].moves_left = 6;
        assert!(!w.step_unit(&rules, 0, 5, 1).hut);
        assert!(!w.step_unit(&rules, 0, 6, 0).hut);
    }

    #[test]
    fn domain_gating() {
        let rules = tot_kit::parse_rules(rules_text());
        // Without a ship, a land unit at (3,1) cannot step onto ocean (2,0).
        let mut w = world_with_map();
        w.start_turn(&rules);
        w.units[0].x = 3;
        w.units[1].id = 0;
        assert!(!w.step_unit(&rules, 0, 2, 0).moved);
        // With the own Trireme (hold 2) there it boards (#563): sentried,
        // carried by the Trireme, its movement spent; the Trireme is woken.
        let mut w = world_with_map();
        w.start_turn(&rules);
        w.units[0].x = 3;
        w.units[1].orders = crate::unit_orders::SENTRY;
        assert!(w.step_unit(&rules, 0, 2, 0).moved);
        let knight = &w.units[0];
        assert_eq!((knight.x, knight.y), (2, 0));
        assert_eq!(knight.orders, crate::unit_orders::SENTRY);
        assert_eq!((knight.carrier, knight.moves_left), (Some(1), 0));
        assert_eq!(w.units[1].orders, crate::unit_orders::NONE);
        assert_eq!(
            w.tile_stack(2, 0),
            vec![0, 1],
            "the newcomer heads the stack"
        );
        // A ship cannot steer onto land without a city: (2,0) -> (4,0).
        assert!(!w.step_unit(&rules, 1, 4, 0).moved);
    }

    #[test]
    fn a_step_between_zones_of_control_is_refused() {
        let rules = tot_kit::parse_rules(rules_text());
        let mut w = world_with_map();
        w.start_turn(&rules);
        // enemy knight at (7,3). Put our knight adjacent at (5,3) (E of
        // it is the enemy) and move NE to (6,2) — also adjacent: refused,
        // spending nothing (`0x54ccd3`, `0x550dd7`; #803. Before, the unit
        // moved and lost its remaining movement).
        w.units[0].x = 5;
        w.units[0].y = 3;
        let out = w.step_unit(&rules, 0, 6, 2);
        assert!(!out.moved && out.zone_refused && !out.zoc_ended);
        let u = &w.units[0];
        assert_eq!((u.x, u.y, u.moves_left), (5, 3, 6));
    }

    #[test]
    fn no_moves_left_means_no_move() {
        let rules = tot_kit::parse_rules(rules_text());
        let mut w = world_with_map();
        w.start_turn(&rules);
        w.units[0].moves_left = 0;
        assert!(!w.step_unit(&rules, 0, 6, 0).moved);
    }

    /// Reviewer finding #62: one request moves or attacks one step only.
    #[test]
    fn non_adjacent_destinations_are_refused() {
        let rules = tot_kit::parse_rules(rules_text());
        let mut w = world_with_map();
        w.start_turn(&rules);
        // empty land two steps away (E of E)
        let out = w.step_unit(&rules, 0, 9, 1);
        assert!(!out.moved && out.battle.is_none());
        assert_eq!(
            (w.units[0].x, w.units[0].y, w.units[0].moves_left),
            (5, 1, 6)
        );
        // the enemy at (7,3) is two steps away: no battle, either entry point
        assert!(w.step_unit(&rules, 0, 7, 3).battle.is_none());
        assert!(w.attack(&rules, 0, 7, 3).is_none());
        assert_eq!(w.units.len(), 3);
        // the eight diamond neighbours, and nothing else
        let n: Vec<_> = (0..12u16)
            .flat_map(|x| (0..8u16).map(move |y| (x, y)))
            .filter(|&t| is_adjacent((5, 3), t))
            .collect();
        assert_eq!(
            n,
            [
                (3, 3),
                (4, 2),
                (4, 4),
                (5, 1),
                (5, 5),
                (6, 2),
                (6, 4),
                (7, 3)
            ]
        );
    }

    /// At the west edge of a flat world a unit and a city see nothing of the east, and the city works nothing there
    /// ([`FLAT_EDGES`]). A round world, and a flat one that began without the correction, has them meet.
    #[test]
    fn the_edges_of_a_flat_world_do_not_meet() {
        let rules = tot_kit::parse_rules(include_str!("../tests/fixtures/campaign-rules.txt"));
        let look = |flags: u16, corrections: u64| {
            let mut w = crate::newgame::generate(Default::default(), &rules).unwrap();
            w.game_flags = flags;
            w.corrections = corrections;
            w.map.terrain.fill(2);
            let u = w.units.iter().position(|u| u.owner == 1).unwrap();
            for other in 0..w.units.len() {
                if other != u {
                    w.units[other].id = 0;
                }
            }
            (w.units[u].x, w.units[u].y) = (0, 20);
            let east = |w: &crate::WorldState| {
                let stride = w.map.stored_w;
                let seen = w.visible_indices(&rules, 1);
                seen.iter().any(|i| i % stride > stride / 2)
            };
            let by_unit = (east(&w), w.sees_now(&rules, 1, 78, 20));
            let city = w.found_city(&rules, u).unwrap();
            let k = (0..21)
                .find(|&k| (crate::yields::RADIUS_DX[k], crate::yields::RADIUS_DY[k]) == (-2, 0))
                .unwrap();
            let food = w.tile_yield(&rules, city, k)[0];
            (by_unit, east(&w), w.sees_now(&rules, 1, 78, 20), food > 0)
        };
        let meet = ((true, true), true, true, true);
        assert_eq!(look(0x10, 0), meet);
        assert_eq!(look(0x10, FLAT_EDGES), meet);
        assert_eq!(look(0x8010, 0), meet);
        assert_eq!(
            look(0x8010, FLAT_EDGES),
            ((false, false), false, false, false)
        );
    }
}
