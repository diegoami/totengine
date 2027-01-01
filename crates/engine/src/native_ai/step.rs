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
//! * a strong attacker's or a Diplomat's go-to waits a square off (`0x54ed2a`);
//! * no attack with less than two thirds of a move left (`0x54e34b`, static);
//! * a refused step clears the orders (or fortifies a unit with flag `0x100`), and the twentieth in a
//!   turn spends the movement (`0x550f3b`);
//! * a won attack leaves as a step does: the direction is written and the orders stay (`0x54e40a`);
//! * a treaty is kept or broken where the original's step does it ([`WorldState::treaty_on_step`]);
//! * arriving clears the orders, and spends the movement of a ship, or of a unit refused ten times this
//!   turn with no rival beside it (`0x4a34a0`).

use super::lent::Told;
use super::run::refused_orders;
use super::{ARRIVED, FORTIFY};
use crate::caravan::ROLE_CARAVAN;
use crate::diplomat::ROLE_DIPLOMAT;
use crate::events::EventEngine;
use crate::goto::GOTO;
use crate::movement::{NEIGHBOURS, OCEAN_TERRAIN};
use crate::player::{Order, OrderResult};
use crate::region::RegionCache;
use crate::reinforce::{Reinforcement, MISSION};
use crate::step_finder::StepRequest;
use crate::unit_orders::{NEARBY, NONE};
use crate::WorldState;
use tot_kit::Rules;

/// Refusals in a turn that spend the unit's movement.
const PATIENCE: u8 = 0x14;
/// Refusals after which arriving ends the turn.
const TIRED: u8 = 10;
/// The type role of ships that carry units.
const ROLE_TRANSPORT: u8 = 4;
/// Type flag: the unit sees two squares.
const TWO_SQUARES: u32 = 0x01;
/// Bit of the orders `0x1c`: a step the unit AI chose, not a journey.
const ONE_STEP: u8 = 0x10;
/// Treaty word: cease-fire or peace; an alliance.
const TREATY: u32 = 6;
const ALLIANCE: u32 = 8;
/// Governments from here on have a Senate; the wonder that spares a Democracy half of its trouble.
const REPUBLIC: u8 = 5;
const STATUE: usize = 24;
/// What a Palace adds to a city's size as a home for the expelled.
const PALACE_WORTH: i32 = 50;

/// What the step of a computer civ's unit onto a tile of others comes to, by the treaty word of its civ.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum TreatyStep {
    /// Nothing stands in the way of an ordinary step or capture.
    Free,
    /// An ally's city: the unit rests before it (`0x54d1ca`).
    Rest,
    /// A lone Diplomat of a civ it has a treaty with, in the mover's own country, is sent home (`0x54d7cd`).
    Expel { envoy: usize },
    /// An ally's units: no battle, but the move is spent (`0x541ec4`).
    Ally,
    /// An empty city of a civ it has a treaty with: the unit stops there (`0x54e905`).
    Stop,
    /// A battle, which ends every treaty (`0x541ef8`, `0x5424cc`).
    Fight,
}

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
            flag_8000: self.units[unit].automated && self.is_human(civ),
        };
        // The search's cost map and the region maps are globals of the original and outlive the call.
        let seed = self.rng_seed as u32;
        let ai = self
            .native_ai
            .get_or_insert_with(|| Box::new(super::NativeAi::new(seed)));
        let (mut paths, mut regions) = (
            std::mem::take(&mut ai.paths),
            std::mem::replace(&mut ai.regions, RegionCache::absent()),
        );
        let found = self.asking_live_units(|w| {
            w.step_finder_regions(rules, &mut paths, &mut regions, unit, &request)
        });
        if let Some(ai) = &mut self.native_ai {
            (ai.paths, ai.regions) = (paths, regions);
        }
        if found.direction < 0 {
            self.units[unit].orders = NONE;
            self.stamp_transport(rules, unit);
            if found.spend_movement {
                self.units[unit].moves_left = 0;
            }
            if found.clear_flag {
                // `0x48ef6b`: a person's automated unit without a way is the person's again.
                self.units[unit].automated = false;
            }
            return false;
        }
        if self.is_human(civ) {
            self.take_automated_step(rules, events, civ, unit, found.direction as u8);
            return false;
        }
        self.take_step(rules, events, civ, unit, found.direction as u8)
    }

    /// The step the finder named: `0x54c69b(unit, direction, 3)` for a computer civ's unit, and what
    /// `0x4a3369` does after it.
    pub(super) fn take_step(
        &mut self,
        rules: &Rules,
        mut events: Option<&mut EventEngine>,
        civ: u8,
        unit: usize,
        direction: u8,
    ) -> bool {
        let id = self.units[unit].id;
        let u = &self.units[unit];
        let (type_id, at) = (u.type_id, (u.x, u.y));
        let role = rules.unit_role(usize::from(type_id));
        let (dx, dy) = NEIGHBOURS[usize::from(direction)];
        let to = self.offset_tile(u.x, u.y, dx, dy);
        // Units of another civ in the open: the envoy bribes a lone one and steps on, or it stays
        // (`0x54d106..0x54d12f`, `0x54d5ed`). No treaty is asked and none is broken.
        if let Some(to) = to.filter(|&to| self.meets_in_the_open(rules, unit, to)) {
            self.units[unit].moved = true;
            if !self.computer_bribes(rules, events.as_deref_mut(), civ, to) {
                self.tally(|t| t.refused += 1);
                self.turned_back(rules, unit);
                return false;
            }
            self.tally(|t| t.bribes += 1);
            self.tells(Told::Bribe(to));
            // An event may have taken the envoy.
            if self.units[unit].id != id {
                return false;
            }
        }
        // The move routine offers a trade delivery or a diplomatic mission before
        // a normal step can be refused, turn into combat or occupy an empty city.
        let envoy_arrival = to.is_some_and(|to| match role {
            Some(ROLE_CARAVAN) => self.caravan_route_on_step(rules, unit, to).is_some(),
            Some(ROLE_DIPLOMAT) => self.diplomat_target(rules, unit, to).is_some(),
            _ => false,
        });
        // Every try at a tile of the map marks the unit (`0x54cbfe`), refused or not.
        self.units[unit].moved |= to.is_some();
        let open = |to: &(u16, u16)| {
            !self.closed_to(rules, unit, *to)
                && (envoy_arrival || !self.computer_refuses(rules, unit, direction, *to))
        };
        let Some(to) = to.filter(open) else {
            self.tally(|t| t.refused += 1);
            self.turned_back(rules, unit);
            return false;
        };
        let rival = self
            .units
            .iter()
            .find(|o| o.id != 0 && (o.x, o.y) == to && o.owner != civ)
            .map(|o| o.owner);
        let treaty = if envoy_arrival {
            TreatyStep::Free
        } else {
            self.treaty_on_step(rules, unit, to)
        };
        // A unit without an attack is turned back before the original asks whose friends they are (`0x54d644`).
        let harmless = rules.unit_attack(usize::from(type_id)) == Some(0);
        let ship = rules.unit_domain(usize::from(type_id)) == Some(2)
            && self.corrections & super::SHIPS_AS_ORIGINAL != 0;
        let envoy_ship = ship && role == Some(ROLE_DIPLOMAT);
        let sub_ashore = self.submarine_refused(rules, unit, to.0, to.1);
        let treaty = match treaty {
            TreatyStep::Ally | TreatyStep::Expel { .. } if harmless => TreatyStep::Stop,
            // A submarine is turned back from units on land first of all (`0x54d4b5`).
            TreatyStep::Ally | TreatyStep::Expel { .. } | TreatyStep::Fight if sub_ashore => {
                TreatyStep::Stop
            }
            // Nor does a ship of an envoy's role fight (`0x54d5ed`); a land unit has asked for a bribe before.
            TreatyStep::Ally | TreatyStep::Fight if envoy_ship => TreatyStep::Stop,
            treaty => treaty,
        };
        match treaty {
            TreatyStep::Rest => {
                self.allied_rest(rules, unit, to);
                self.turned_back(rules, unit);
                return false;
            }
            TreatyStep::Expel { envoy } => {
                self.expel_envoy(rules, civ, envoy);
                self.tells(Told::Expel(to));
                self.turned_back(rules, unit);
                return false;
            }
            TreatyStep::Stop => {
                self.tally(|t| t.refused += 1);
                self.turned_back(rules, unit);
                return false;
            }
            TreatyStep::Free | TreatyStep::Ally | TreatyStep::Fight => {}
        }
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
        // An attack needs one road step less than a move (`0x54e37b`).
        let parts = self.movement_parts(rules);
        if !envoy_arrival && rival.is_some() && self.units[unit].moves_left < parts - 1 {
            self.tally(|t| t.refused += 1);
            self.turned_back(rules, unit);
            return false;
        }
        let orders = self.units[unit].orders;
        if treaty == TreatyStep::Ally {
            let u = &mut self.units[unit];
            (u.moves_left, u.moved) = (u.moves_left.saturating_sub(parts), true);
            self.memory_mut(unit).flags &= !FORTIFY;
            self.arrive(rules, unit, civ, orders);
            return false;
        }
        if let (TreatyStep::Fight, Some(rival)) = (treaty, rival) {
            self.fight_ends_treaties(rules, unit, rival, to);
        }
        // The city the battle routine found on the tile (`0x65b470`) counts even when the battle ends it.
        let city = self.city_at(to.0, to.1).is_some();
        let count = self.unit_count();
        let persons_city =
            rival_city.is_some_and(|c| self.is_human(self.cities[c].owner as u8 & 15));
        self.tells(Told::Step(order));
        let result = self.apply_order(rules, events.as_deref_mut(), civ, order);
        if let Some(ai) = &mut self.native_ai {
            ai.surprise = false;
        }
        if let OrderResult::MissionDone { detail, .. } = result {
            self.tells(Told::Mission(detail));
        }
        let fought = matches!(result, OrderResult::Attacked { .. });
        if let Some(rival) = rival.filter(|&o| self.is_human(o)) {
            self.tell_of_blow(civ, type_id, rival, to, &result);
        }
        if let (OrderResult::MissionDone { detail, .. }, Some(city)) = (&result, rival_city) {
            if persons_city {
                self.tell_of_deed(civ, city, *detail);
            }
        }
        if fought && self.units[unit].id == id {
            // Before the battle (`0x54e3a5`), so whatever comes of it.
            self.memory_mut(unit).flags &= !FORTIFY;
        }
        self.tally(|t| match result {
            OrderResult::Attacked { .. } => t.attacks += 1,
            OrderResult::Occupied { .. } => t.captures += 1,
            OrderResult::Moved => t.steps += 1,
            OrderResult::RouteEstablished(_) => t.caravan_routes += 1,
            OrderResult::MissionDone { .. } => t.diplomat_missions += 1,
            _ => {}
        });
        // A tile a won battle emptied, with a city on it: the civ calls up its units near by, and the
        // attack counts as a refusal, not as a step (`0x545088..0x5451c8`). So does a missile that
        // burst over a defended city (`0x54394a`).
        let called = city
            && match result {
                OrderResult::Attacked { won: true } => {
                    !self.units.iter().any(|u| u.id != 0 && (u.x, u.y) == to)
                        && !self.aloft_too_long(rules, unit, id)
                }
                OrderResult::MissileStrike { intercepted: false } => rival.is_some(),
                _ => false,
            };
        if called {
            self.call_up(rules, events, civ, to);
        }
        if let OrderResult::OutOfFuel { after_attack } = result {
            // It crashed on the tile it had entered or fought from, and had seen what lies there
            // (`0x5500e2`, before the crash at `0x5504ac`).
            self.see_from(rules, type_id, civ, if after_attack { at } else { to });
            if self.units[unit].id == 0 {
                self.units[unit].id = id;
                self.refresh_native_unit_notes(rules, unit, civ);
                self.units[unit].id = 0;
            }
        }
        if self.units[unit].id != id {
            return fought && rival.is_some_and(|o| o != 0);
        }
        let counted = self.unit_count() != count;
        match result {
            OrderResult::Rejected(_) => {
                self.tally(|t| t.refused += 1);
                self.turned_back(rules, unit);
            }
            // The count of units changed, as when the battle took the last slot's: the routine answers 0
            // at once (`0x550e5c`), and the loop ends the visit.
            _ if counted => {
                if !called {
                    self.look_about(rules, unit, civ, fought);
                    self.memory_mut(unit).step = direction;
                }
            }
            _ if called => {
                self.tally(|t| t.call_ups += 1);
                self.turned_back(rules, unit);
            }
            // It stayed, short of movement (`0x54ec23`): no direction is written.
            OrderResult::MovementExhausted => {
                self.memory_mut(unit).flags &= !FORTIFY;
                self.arrive(rules, unit, civ, orders);
            }
            _ => {
                self.look_about(rules, unit, civ, fought);
                let memory = self.memory_mut(unit);
                memory.flags &= !FORTIFY;
                memory.step = direction;
                self.arrive(rules, unit, civ, orders);
            }
        }
        fought && rival.is_some_and(|o| o != 0)
    }

    /// A won attack leaves as a step does (`0x54e40a` to `0x55006a`): the unit looks about where it stands
    /// (`0x5500e2`), keeps its orders and has the direction written.
    /// A step has done that already, but for the far sight.
    pub(super) fn look_about(&mut self, rules: &Rules, unit: usize, civ: u8, fought: bool) {
        self.see_far(rules, unit);
        if fought {
            self.wake_orders_after_move(rules, unit);
            self.refresh_native_unit_notes(rules, unit, civ);
        }
    }

    /// What the unit sees where it stands ([`Self::see_from`]).
    pub(crate) fn see_far(&mut self, rules: &Rules, unit: usize) {
        let u = &self.units[unit];
        self.see_from(rules, u.type_id, u.owner, (u.x, u.y));
    }

    /// The tiles beside `at`, and for a type that sees two squares (type flag `0x01`, `0x41f910..0x41f951`)
    /// the second ring: an aircraft sees all of it, a ship the ocean and a ground unit the land.
    /// [`WorldState::reveal`] shows everybody one square.
    fn see_from(&mut self, rules: &Rules, type_id: u8, owner: u8, at: (u16, u16)) {
        let t = usize::from(type_id);
        let far = rules.unit_flags(t).unwrap_or(0) & TWO_SQUARES != 0;
        let domain = rules.unit_domain(t);
        for (k, (dx, dy)) in NEARBY.into_iter().enumerate() {
            let Some(tile) = self
                .offset_tile(at.0, at.1, dx, dy)
                .and_then(|(x, y)| self.map.stored_index(x, y))
            else {
                continue;
            };
            let ocean = self.map.terrain[tile] == OCEAN_TERRAIN;
            let near = k < 8 || k == 20;
            if near || far && (domain == Some(1) || ocean == (domain == Some(2))) {
                self.map.visible[tile] |= 1 << (owner & 7);
            }
        }
    }

    /// `0x545125..0x5451a7`: the attack that empties a city counts a turn aloft, and an aircraft that has
    /// none left calls nobody.
    fn aloft_too_long(&mut self, rules: &Rules, unit: usize, id: u32) -> bool {
        let t = usize::from(self.units[unit].type_id);
        let range = rules.unit_range(t).unwrap_or(0);
        if self.units[unit].id != id || rules.unit_domain(t) != Some(1) || range == 0 {
            return false;
        }
        let work = &mut self.units[unit].work;
        *work = work.wrapping_add(1);
        range <= u32::from(*work)
    }

    /// `0x540f35(civ, x, y)`: a paratrooper drops on the tile, or the land units near by go there.
    fn call_up(
        &mut self,
        rules: &Rules,
        events: Option<&mut EventEngine>,
        civ: u8,
        to: (u16, u16),
    ) {
        let seed = self.rng_seed as u32;
        let ai = self
            .native_ai
            .get_or_insert_with(|| Box::new(super::NativeAi::new(seed)));
        let mut paths = std::mem::take(&mut ai.paths);
        let answer = self.asking_live_units(|w| {
            let flagged = |unit: usize| w.memory_of(unit).flags & FORTIFY != 0;
            w.reinforcement(rules, civ, to, &flagged, &mut |q| {
                w.reinforcement_search(rules, &mut paths, q)
            })
        });
        if let Some(ai) = &mut self.native_ai {
            ai.paths = paths;
        }
        match answer {
            Reinforcement::Drop { unit } => {
                let done = self.paradrop_called(rules, events, civ, unit, to, true);
                self.tally(|t| t.drops += u64::from(!matches!(done, OrderResult::Rejected(_))));
            }
            Reinforcement::GoTo(units) => {
                self.order_reinforcements(&units, to);
                for unit in units {
                    self.memory_mut(unit).mission = MISSION;
                }
            }
        }
    }

    /// What treaties make of the step (native: `tools/civ_talks_step_check.py`).
    pub(super) fn treaty_on_step(&self, rules: &Rules, unit: usize, to: (u16, u16)) -> TreatyStep {
        if self.would_rest(rules, unit, to) {
            return TreatyStep::Rest;
        }
        let civ = self.units[unit].owner;
        let word = |other: u8| self.diplomacy[usize::from(civ & 7)][usize::from(other & 7)];
        let mut there = self
            .units
            .iter()
            .enumerate()
            .filter(|(_, o)| o.id != 0 && (o.x, o.y) == to && o.owner != civ);
        if let Some((first, stranger)) = there.next() {
            let envoy = rules.unit_role(usize::from(stranger.type_id)) == Some(ROLE_DIPLOMAT);
            if envoy
                && there.next().is_none()
                && word(stranger.owner) & TREATY != 0
                && self
                    .nearest_city_of(to, &[0, 1, 2, 3, 4, 5, 6, 7])
                    .is_some_and(|c| self.cities[c].owner as u8 == civ)
            {
                return TreatyStep::Expel { envoy: first };
            }
            return if word(stranger.owner) & ALLIANCE != 0 {
                TreatyStep::Ally
            } else {
                TreatyStep::Fight
            };
        }
        let owner = self
            .city_at(to.0, to.1)
            .map(|c| (self.cities[c].owner & 0x0f) as u8)
            .filter(|&o| o != civ);
        match owner {
            Some(owner) if word(owner) & (TREATY | ALLIANCE) != 0 => TreatyStep::Stop,
            _ => TreatyStep::Free,
        }
    }

    /// Who is alone at `to` and would be sent home by `unit`.
    pub(crate) fn lone_envoy_on_step(
        &self,
        rules: &Rules,
        unit: usize,
        to: (u16, u16),
    ) -> Option<usize> {
        match self.treaty_on_step(rules, unit, to) {
            TreatyStep::Expel { envoy } => Some(envoy),
            _ => None,
        }
    }

    /// The same for a person ([`crate::expel`]).
    pub(crate) fn send_envoy_home(&mut self, rules: &Rules, person: u8, envoy: usize) {
        self.expel_envoy(rules, person, envoy);
    }

    /// `0x54daa9..0x54dcb9` between computer civs: the envoy goes to its civ's largest city, the capital before
    /// others. (After a person's step its civ also takes offence.)
    pub(super) fn expel_envoy(&mut self, rules: &Rules, civ: u8, envoy: usize) {
        let owner = self.units[envoy].owner;
        let worth = |city: &crate::City| {
            let palace = city.has_building(crate::capital::PALACE);
            i32::from(city.size as u8 as i8) + if palace { PALACE_WORTH } else { 0 }
        };
        let home = (0..self.cities.len())
            .filter(|&k| self.cities[k].city_id != 0 && self.cities[k].owner == u16::from(owner))
            .max_by_key(|&k| (worth(&self.cities[k]), std::cmp::Reverse(k)));
        if let Some(home) = home {
            let at = (self.cities[home].x, self.cities[home].y);
            self.place_at_head(&[envoy], at);
            self.set_noticed(envoy, 0);
        }
        self.tally(|t| t.expelled += 1);
        self.refresh_native_unit_notes(rules, envoy, civ);
    }

    /// The battle's first act: the two have fought, no treaty is left, and those who have met are at war
    /// (`0x541ef8`, MAKEAGGRESSION `0x5424cc`, which the barbarians are spared). A nuclear missile on units is
    /// a battle too (`0x543829` comes later). An attack that does not come to a battle leaves the words.
    pub(super) fn fight_ends_treaties(
        &mut self,
        rules: &Rules,
        unit: usize,
        rival: u8,
        to: (u16, u16),
    ) {
        let civ = self.units[unit].owner;
        let type_id = usize::from(self.units[unit].type_id);
        if rules.unit_attack(type_id).unwrap_or(0) == 0
            || self.attack_from_ship_refused(rules, unit)
            || self.air_attack_refused(rules, unit, to.0, to.1)
        {
            return;
        }
        let before = self.diplomacy[usize::from(civ)][usize::from(rival)];
        self.treaty_set(civ, rival, super::relations::FOUGHT);
        self.break_faith(rules, civ, rival);
        if civ == 0 || rival == 0 {
            return;
        }
        self.ally_attacked(civ, rival);
        self.make_aggression_with(Some(rules), civ, rival);
        self.tally(|t| t.relations.broken += u64::from(before & TREATY != 0));
    }

    /// `0x541f00..0x542226`: an attack on a person who has a treaty with the civ, or knows it and is not at war, is a
    /// surprise. It counts double and is remembered; a Republic or Democracy may fall over it.
    fn break_faith(&mut self, rules: &Rules, civ: u8, rival: u8) {
        if !self.surprise_attack(civ, rival) {
            return;
        }
        if self.breach_costs_government(rules, civ, rival) && !self.is_human(civ) {
            let roll = self.combat_rng.rand() as i32;
            self.government_falls(rules, civ, rival, roll);
        }
        let (c, turn) = (usize::from(civ), self.turn);
        if let Some(ai) = &mut self.native_ai {
            ai.plans[usize::from(rival)].stamps[c] = turn;
            ai.surprise = true;
        }
    }

    /// `0x541fa9..0x54203e`: whether a Republic or Democracy falls over a surprise attack on `rival`; it throws for it.
    /// A Republic, and a Democracy with the Statue, get off half the time, and the worse the rival's own name the easier.
    pub(crate) fn breach_costs_government(&mut self, rules: &Rules, civ: u8, rival: u8) -> bool {
        let government = self.governments[usize::from(civ)];
        if government < REPUBLIC {
            return false;
        }
        let mut die = self.combat_rng.rand() as i32 % 100;
        if government == REPUBLIC || self.has_active_wonder(rules, civ, STATUE) {
            die -= 50;
        }
        die >= 10 * i32::from(self.ai_state.reputation[usize::from(rival)])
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
            self.stamp_transport(rules, unit);
        }
    }

    /// A transport that arrived, was refused or found no way takes the turn's last three bits as its work
    /// byte (`0x4a355a`, `0x550ede`, `0x4a35b0`): the port search leaves places by it.
    fn stamp_transport(&mut self, rules: &Rules, unit: usize) {
        if rules.unit_role(usize::from(self.units[unit].type_id)) == Some(ROLE_TRANSPORT) {
            self.units[unit].work = self.turn as u8 & 7;
        }
    }

    /// The exit of the move routine for a computer civ's unit that did not move (`0x550e8a..0x550f73`).
    fn turned_back(&mut self, rules: &Rules, unit: usize) {
        self.stamp_transport(rules, unit);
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

    /// The refusals only a computer civ's unit gets once its step is paid for, in the original's order
    /// (`0x54eca7..0x54ef5d`):
    ///
    /// * a cautious one's go-to waits a square off ([`Self::waits_a_square_off`]): it stays, and what the
    ///   step cost is gone;
    /// * straight back after a move, and onto an own tile in the open that holds four units, or two when the
    ///   step uses up the movement: it stays and its movement is spent.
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
        let role = rules.unit_role(t);
        let (whole, spent) = self.movement_spent(rules, unit);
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
            && role != Some(ROLE_DIPLOMAT);
        // `0x54eca7..0x54ed41`: a Diplomat, or an attacker with more than twice its defence, that has moved.
        let byte = |v: Option<u32>| i32::from(v.unwrap_or(0) as u8 as i8);
        let cautious = u.orders == GOTO
            && spent != 0
            && (role == Some(ROLE_DIPLOMAT)
                || role == Some(0) && 2 * byte(rules.unit_defense(t)) < byte(rules.unit_attack(t)));
        if !straight_back && !crowd && !cautious {
            return false;
        }
        // The copy goes without the AI's own state: nobody it meets is talked to.
        let ai = self.native_ai.take();
        let mut tried = self.clone();
        self.native_ai = ai;
        // A refused step enters no village.
        tried.map.huts_enabled = false;
        let step = tried.step_unit(rules, unit, to.0, to.1);
        if !step.moved {
            return false;
        }
        let left = tried.units[unit].moves_left;
        let waits = cautious
            && left <= u32::from(role != Some(ROLE_DIPLOMAT))
            && u32::from(whole) > step.cost_thirds
            && self.waits_a_square_off(rules, unit, to);
        let room = if left < 1 { 2 } else { 4 };
        if !waits && !straight_back && !(crowd && mates >= room) {
            return false;
        }
        self.combat_rng = tried.combat_rng;
        let u = &mut self.units[unit];
        (u.moves_left, u.moved) = (if waits { left } else { 0 }, true);
        true
    }

    /// `0x54ed97..0x54ee4b`: the step would end beside the go-to's goal with the movement gone; or in sight
    /// of a rival or a person, from a tile no rival is near.
    fn waits_a_square_off(&mut self, rules: &Rules, unit: usize, to: (u16, u16)) -> bool {
        let u = &self.units[unit];
        let (at, civ) = ((u.x, u.y), u.owner);
        let tile = |(x, y): (u16, u16)| (i32::from(x), i32::from(y));
        let goal = u.goto.map_or((-1, -1), tile);
        if self.half_distance(tile(to), goal) == 1 {
            return true;
        }
        let noticed = self.noticed_by(rules, unit) & self.human_mask != 0;
        self.asking_live_units(|w| {
            let near = |(x, y)| w.ferry_site_rival(x, y, civ).is_some();
            (near(to) || noticed) && !near(at)
        })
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

#[cfg(test)]
mod treaty_tests;
