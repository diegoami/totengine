//! One step of a computer civ's unit on go-to orders (`0x4a3369`): the original's step finder
//! names a direction, and the step is an ordinary order.
//!
//! `goto::advance_goto` is a person's walk: it goes on until the unit is spent and never attacks.
//! This takes one step a call and does what the tile asks for: a rival's units are attacked, a rival's
//! empty city is occupied, anything else is entered, all through [`WorldState::apply_order`].
//!
//! Around the order stand the rules only a computer civ's unit meets, which no person's step and
//! `builtin-1`'s neither have:
//!
//! * a step straight back after a move (`0x54ee56`) and one onto a crowded own tile in the open
//!   (`0x54eec4`) are refused and spend the unit's movement;
//! * no attack with less than two thirds of a move left (`0x54e34b`, static);
//! * a refused step clears the orders (or fortifies a unit with flag `0x100`), and the twentieth in a
//!   turn spends the movement (`0x550f3b`); a won attack leaves by the same exit (`0x54e442`, static);
//! * arriving clears the orders, and spends the movement of a ship, or of a unit refused ten times this
//!   turn with no rival beside it (`0x4a34a0`).
//!
//! Not modelled: a strong attacker's or a Diplomat's go-to that waits a square away (`0x54ed2a`, static;
//! it needs the unported site test `0x56af1f`).

use super::run::refused_orders;
use super::{ARRIVED, FORTIFY};
use crate::caravan::ROLE_CARAVAN;
use crate::diplomat::ROLE_DIPLOMAT;
use crate::events::EventEngine;
use crate::movement::NEIGHBOURS;
use crate::pathfinder::PathCache;
use crate::player::{Order, OrderResult};
use crate::region::RegionCache;
use crate::step_finder::StepRequest;
use crate::unit_orders::NONE;
use crate::WorldState;
use tot_kit::Rules;

/// Refusals in a turn that spend the unit's movement.
const PATIENCE: u8 = 0x14;
/// An attack needs this much movement, in thirds: one road step less than a move.
const ATTACK_MOVE: u32 = 2;
/// Refusals after which arriving ends the turn.
const TIRED: u8 = 10;
/// Bit of the orders `0x1c`: a step the unit AI chose, not a journey.
const ONE_STEP: u8 = 0x10;

impl WorldState {
    /// `0x4a3369(unit)`. Whether the unit attacked another civ (the barbarians are none).
    pub(super) fn native_step(
        &mut self,
        rules: &Rules,
        events: Option<&mut EventEngine>,
        civ: u8,
        unit: usize,
    ) -> bool {
        let last = self.memory_of(unit).step;
        let (_, spent) = self.movement_spent(rules, unit);
        let request = StepRequest {
            civ: (self.units[unit].orders & ONE_STEP == 0).then_some(civ),
            last_direction: (last < 8).then_some(last),
            spent: spent != 0,
            flag_8000: false,
        };
        let found = self.asking_live_units(|w| {
            let (mut paths, mut regions) = (PathCache::default(), RegionCache::lazy());
            w.step_finder_regions(rules, &mut paths, &mut regions, unit, &request)
        });
        if found.direction < 0 {
            self.units[unit].orders = NONE;
            if found.spend_movement {
                self.units[unit].moves_left = 0;
            }
            return false;
        }
        self.take_step(rules, events, civ, unit, found.direction as u8)
    }

    /// The step the finder named: `0x54c69b(unit, direction, 3)` for a computer civ's unit, and what
    /// `0x4a3369` does after it.
    pub(super) fn take_step(
        &mut self,
        rules: &Rules,
        events: Option<&mut EventEngine>,
        civ: u8,
        unit: usize,
        direction: u8,
    ) -> bool {
        let id = self.units[unit].id;
        let u = &self.units[unit];
        let role = rules.unit_role(usize::from(u.type_id));
        let (dx, dy) = NEIGHBOURS[usize::from(direction)];
        let to = self.offset_tile(u.x, u.y, dx, dy);
        // The move routine offers a trade delivery or a diplomatic mission before
        // a normal step can be refused, turn into combat or occupy an empty city.
        let envoy_arrival = to.is_some_and(|to| match role {
            Some(ROLE_CARAVAN) => self.caravan_route_on_step(rules, unit, to).is_some(),
            Some(ROLE_DIPLOMAT) => self.diplomat_target(rules, unit, to).is_some(),
            _ => false,
        });
        let Some(to) =
            to.filter(|&to| envoy_arrival || !self.computer_refuses(rules, unit, direction, to))
        else {
            self.tally(|t| t.refused += 1);
            self.turned_back(unit);
            return false;
        };
        let rival = self
            .units
            .iter()
            .find(|o| o.id != 0 && (o.x, o.y) == to && o.owner != civ)
            .map(|o| o.owner);
        let rival_city = self
            .city_at(to.0, to.1)
            .filter(|&c| (self.cities[c].owner & 0x0f) as u8 != civ);
        let order = match rival_city {
            Some(city)
                if rival.is_none()
                    && !envoy_arrival
                    && !self.missile_strike_applies(rules, unit, to.0, to.1) =>
            {
                Order::OccupyCity { unit, city }
            }
            _ => Order::Move { unit, to },
        };
        if !envoy_arrival && rival.is_some() && self.units[unit].moves_left < ATTACK_MOVE {
            self.tally(|t| t.refused += 1);
            self.turned_back(unit);
            return false;
        }
        let orders = self.units[unit].orders;
        let result = self.apply_order(rules, events, civ, order);
        let fought = matches!(result, OrderResult::Attacked { .. });
        self.tally(|t| match result {
            OrderResult::Attacked { .. } => t.attacks += 1,
            OrderResult::Occupied { .. } => t.captures += 1,
            OrderResult::Moved => t.steps += 1,
            OrderResult::RouteEstablished(_) => t.caravan_routes += 1,
            OrderResult::MissionDone { .. } => t.diplomat_missions += 1,
            _ => {}
        });
        if self.units[unit].id != id {
            return fought && rival.is_some_and(|o| o != 0);
        }
        match result {
            OrderResult::Rejected(_) => {
                self.tally(|t| t.refused += 1);
                self.turned_back(unit);
            }
            // It stayed, short of movement (`0x54ec23`): no direction is written.
            OrderResult::MovementExhausted => self.memory_mut(unit).flags &= !FORTIFY,
            OrderResult::Attacked { .. } => {
                self.memory_mut(unit).flags &= !FORTIFY;
                self.turned_back(unit);
            }
            _ => {
                let memory = self.memory_mut(unit);
                memory.flags &= !FORTIFY;
                memory.step = direction;
                self.arrive(rules, unit, civ, orders);
            }
        }
        fought && rival.is_some_and(|o| o != 0)
    }

    /// After a step (`0x4a33fe..0x4a3570`): the go-to is reached or goes on. `orders` are those the
    /// step began with; a rival sighted on the way may have cleared them.
    fn arrive(&mut self, rules: &Rules, unit: usize, civ: u8, orders: u8) {
        self.memory_mut(unit).flags &= !ARRIVED;
        let u = &self.units[unit];
        if orders & ONE_STEP != 0 || u.goto != Some((u.x, u.y)) {
            return;
        }
        let at = (i32::from(u.x), i32::from(u.y));
        let ship = rules.unit_domain(usize::from(u.type_id)) == Some(2);
        self.units[unit].orders = NONE;
        let memory = self.memory_mut(unit);
        memory.flags |= ARRIVED;
        let tired = memory.wait >= TIRED;
        if ship
            || tired
                && !self
                    .asking_live_units(|w| w.neighbour_foreign(at, usize::from(civ)))
                    .0
        {
            self.units[unit].moves_left = 0;
        }
    }

    /// The exit of the move routine for a computer civ's unit that did not move (`0x550e8a..0x550f73`).
    fn turned_back(&mut self, unit: usize) {
        let memory = self.memory_mut(unit);
        memory.wait += 1;
        let spent = memory.wait >= PATIENCE;
        if spent {
            memory.wait = 0;
        }
        let orders = refused_orders(memory.flags);
        self.units[unit].orders = orders;
        if spent {
            self.units[unit].moves_left = 0;
        }
    }

    /// The two refusals only a computer civ's unit gets, once its step is paid for: straight back after a
    /// move, and onto an own tile in the open that holds four units, or two when the step uses up the
    /// movement. The unit stays and its movement is spent.
    ///
    /// The original asks them after the zone of control, the step's cost and the partial-move roll, so
    /// the step is tried on a copy: the roll's draws and the movement left are the ordinary step's own.
    pub(super) fn computer_refuses(
        &mut self,
        rules: &Rules,
        unit: usize,
        direction: u8,
        to: (u16, u16),
    ) -> bool {
        let u = &self.units[unit];
        let t = usize::from(u.type_id);
        let (_, spent) = self.movement_spent(rules, unit);
        let straight_back = self.memory_of(unit).step ^ 4 == direction
            && spent != 0
            && rules.unit_domain(t) != Some(1)
            && self.stack_sum(rules, unit as i32, 2) <= 2;
        let mates = self
            .units
            .iter()
            .filter(|o| o.id != 0 && (o.x, o.y) == to)
            .count();
        let own = self
            .units
            .iter()
            .all(|o| o.id == 0 || (o.x, o.y) != to || o.owner == u.owner);
        let open = self.city_at(to.0, to.1).is_none();
        let crowd = mates >= 2
            && own
            && open
            && rules.unit_domain(t) == Some(0)
            && rules.unit_role(t) != Some(6);
        if !straight_back && !crowd {
            return false;
        }
        let mut tried = self.clone();
        if !tried.step_unit(rules, unit, to.0, to.1).moved {
            return false;
        }
        let room = if tried.units[unit].moves_left < 1 {
            2
        } else {
            4
        };
        if !straight_back && mates < room {
            return false;
        }
        self.combat_rng = tried.combat_rng;
        let u = &mut self.units[unit];
        (u.moves_left, u.moved) = (0, true);
        true
    }

    pub(super) fn memory_of(&self, unit: usize) -> super::UnitMemory {
        let id = self.units[unit].id;
        self.native_ai
            .as_ref()
            .and_then(|ai| ai.units.get(unit).filter(|m| m.id == id).copied())
            .unwrap_or(super::UnitMemory::new(id))
    }

    pub(super) fn memory_mut(&mut self, unit: usize) -> &mut super::UnitMemory {
        let (id, seed) = (self.units[unit].id, self.rng_seed as u32);
        self.native_ai
            .get_or_insert_with(|| Box::new(super::NativeAi::new(seed)))
            .memory(unit, id)
    }
}
