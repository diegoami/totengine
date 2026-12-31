//! The barbarians' turn (#876): the unit loop `0x51b414` and its dispatcher `0x51b2bf` for civ 0,
//! at the head of the round (`0x4745a5`), around the unit AI `0x509a51` ([`crate::barbarian_unit`]).
//!
//! No older game had such a turn, so a session asks for it ([`Game::wake_barbarians`]); a game that
//! never does plays as before. The question to a person stops the turn until
//! [`Game::answer_ransom`].
//!
//! Static, not probed: the loop and the dispatcher. Engine policy: the draws come from the
//! world's gameplay generator; a refused step ends the unit's turn; a person hears of a landing
//! only by seeing it.
use crate::barbarian_unit::{End, Memory, Oracle, Plan, Ransom, CITY_RING, ORDERS_NONE};
use crate::events::EventEngine;
use crate::movement::NEIGHBOURS;
use crate::pathfinder::PathCache;
use crate::player::{Game, Order, OrderResult};
use crate::region::RegionCache;
use crate::rng::GameRng;
use crate::step_finder::StepRequest;
use crate::WorldState;
use std::collections::{BTreeMap, HashSet};
use tot_kit::Rules;

const BARBARIANS: u8 = 0;
const SENTRY: u8 = 3;
const GOTO: u8 = 0x0C;
const STEP: u8 = 0x1C;
/// Visits a unit gets in a pass, a unit on a journey twice as many (`0x51b64c`).
const PATIENCE: u8 = 0x14;
/// Less than two thirds of a move is too little to attack with (`0x54e34b`).
const ATTACK_MOVE: u32 = 2;

/// Interaction state like the box "Continue moving unit?": not in the world's checksum; a
/// checkpoint rebuilds it from its commands.
#[derive(Debug, Clone, Default)]
pub(crate) struct Barbarians {
    awake: bool,
    memory: BTreeMap<u32, Memory>,
    /// Where the loop stands.
    pass: u8,
    next: Option<usize>,
    visits: u8,
    waiting: Option<Waiting>,
}

#[derive(Debug, Clone, Copy)]
struct Waiting {
    unit: usize,
    plan: Plan,
    ransom: Ransom,
}

/// What one visit did.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Visit {
    Acted,
    /// A person is asked for a ransom.
    Asks,
    /// The turn is over.
    Over,
}

struct Live<'a> {
    rules: &'a Rules,
    rng: crate::rng::Lcg64,
    shores: Option<HashSet<(u8, u8)>>,
}

impl Oracle for Live<'_> {
    fn draw(&mut self, low: i32, high: i32) -> i32 {
        self.rng.next_between(low, high)
    }

    fn way(&mut self, world: &WorldState, unit: usize, to: (u16, u16)) -> i8 {
        world.barbarian_way(self.rules, unit, to)
    }

    fn touches(&mut self, world: &WorldState, landmass: u8, water: u8) -> bool {
        self.shores
            .get_or_insert_with(|| world.shores())
            .contains(&(landmass, water))
    }
}

impl WorldState {
    /// Every pair of a landmass and a body of water that lie side by side.
    fn shores(&self) -> HashSet<(u8, u8)> {
        let mut pairs = HashSet::new();
        for i in 0..self.map.terrain.len() {
            let (x, y) = self.map.place(i);
            let (x, y) = (i32::from(x), i32::from(y));
            if self.is_ocean_tile(x, y) {
                continue;
            }
            for (dx, dy) in NEIGHBOURS {
                let to = (self.wrap_x(x + dx), y + dy);
                if let Some(j) = self.index(to.0, to.1) {
                    if self.is_ocean_tile(to.0, to.1) {
                        pairs.insert((self.map.landmass[i], self.map.landmass[j]));
                    }
                }
            }
        }
        pairs
    }

    /// The step finder's way to `to`, asked of a copy whose unit bits tell the truth: ordinary
    /// moves do not keep them, and correcting them for good would change every fingerprint.
    fn barbarian_way(&self, rules: &Rules, unit: usize, to: (u16, u16)) -> i8 {
        let mut w = self.clone();
        w.show_live_units();
        w.units[unit].goto = Some(to);
        let request = StepRequest {
            civ: Some(BARBARIANS),
            last_direction: u8::try_from(self.barbarian_memory(unit).last).ok(),
            spent: false,
            flag_8000: false,
        };
        let (mut paths, mut regions) = (PathCache::default(), RegionCache::lazy());
        w.step_finder_regions(rules, &mut paths, &mut regions, unit, &request)
            .direction as i8
    }

    fn barbarian_memory(&self, unit: usize) -> Memory {
        let memory = &self.barbarians.memory;
        memory
            .get(&self.units[unit].id)
            .copied()
            .unwrap_or_default()
    }

    /// `0x56ca80`: the unit can act.
    fn barbarian_ready(&self, unit: usize) -> bool {
        self.units.get(unit).is_some_and(|u| {
            u.id != 0 && u.owner == BARBARIANS && u.orders != SENTRY && u.moves_left > 0
        })
    }

    /// One visit of the loop: the next unit that can act, higher slots first, in two passes.
    fn barbarian_visit(&mut self, rules: &Rules, events: Option<&mut EventEngine>) -> Visit {
        loop {
            let b = &mut self.barbarians;
            if b.pass >= 2 {
                return Visit::Over;
            }
            let unit = match b.next {
                Some(unit) => unit,
                None => self.units.len().saturating_sub(1),
            };
            self.barbarians.next = Some(unit);
            if self.barbarians.visits <= PATIENCE && self.barbarian_ready(unit) {
                return self.visit_barbarian(rules, events, unit);
            }
            if self.barbarians.visits > PATIENCE && self.barbarian_ready(unit) {
                self.units[unit].moves_left = 0;
            }
            let b = &mut self.barbarians;
            b.visits = 0;
            if unit == 0 {
                (b.pass, b.next) = (b.pass + 1, None);
            } else {
                b.next = Some(unit - 1);
            }
        }
    }

    /// The dispatcher `0x51b2bf`: the unit AI, then the step it chose.
    pub(crate) fn visit_barbarian(
        &mut self,
        rules: &Rules,
        events: Option<&mut EventEngine>,
        unit: usize,
    ) -> Visit {
        let u = &self.units[unit];
        let t = usize::from(u.type_id);
        let fresh = u.moves_left >= self.movement_allowance(rules, t, u.owner, u.damage);
        let journey = u.orders == GOTO;
        self.barbarians.visits += 1 + u8::from(!journey && rules.unit_domain(t) != Some(1));
        // A unit on its way goes on; only a ship with a hold thinks again.
        if fresh || !journey || rules.unit_hold(t).unwrap_or(0) != 0 {
            let memory = self.barbarian_memory(unit);
            let mut live = Live {
                rules,
                rng: self.rng.clone(),
                shores: None,
            };
            let plan = self.barbarian_plan(rules, unit, memory, &mut live);
            self.rng = live.rng;
            if let End::Ransom(ransom) = plan.end {
                self.barbarians.waiting = Some(Waiting { unit, plan, ransom });
                return Visit::Asks;
            }
            if !self.carry_out(rules, unit, plan) {
                return Visit::Acted;
            }
        }
        self.barbarian_step(rules, events, unit);
        Visit::Acted
    }

    /// The plan's record and what its end does. Whether a step may follow.
    fn carry_out(&mut self, rules: &Rules, unit: usize, plan: Plan) -> bool {
        if matches!(plan.end, End::Removed { .. }) {
            // A ship goes down with all aboard.
            let u = &self.units[unit];
            let at = (u.x, u.y);
            let sunk: Vec<usize> = if self.is_ocean_tile(at.0.into(), at.1.into()) {
                let here = |i: &usize| {
                    self.units[*i].id != 0 && (self.units[*i].x, self.units[*i].y) == at
                };
                (0..self.units.len()).filter(here).collect()
            } else {
                vec![unit]
            };
            self.kill_units(&sunk);
            return false;
        }
        if plan.end == End::Pillage {
            // The unit may have nothing left to spoil by the engine's own rules.
            let _ = self.pillage_by_barbarian(rules, unit);
        }
        if let End::Cross { map } = plan.end {
            // Whoever is not let in stays, and its orders end (`0x571fa0`).
            let id = self.units[unit].id;
            if self.let_in(rules, unit, map) {
                self.go_across_by_itself(rules, BARBARIANS, unit, map);
            }
            if self.units[unit].id != id {
                return false;
            }
            self.units[unit].orders = ORDERS_NONE;
            self.barbarians.memory.insert(id, plan.memory);
            // Without orders the dispatcher spends the rest of its movement.
            return true;
        }
        if matches!(plan.end, End::Land { .. }) {
            let at = (self.units[unit].x, self.units[unit].y);
            for u in self.units.iter_mut() {
                if u.id != 0 && (u.x, u.y) == at && u.orders == SENTRY {
                    (u.orders, u.carrier) = (ORDERS_NONE, None);
                }
            }
        }
        let u = &mut self.units[unit];
        u.orders = plan.orders;
        if matches!(plan.orders, GOTO | STEP) {
            u.goto = plan.goto;
        }
        if plan.spent {
            u.moves_left = 0;
        }
        let id = u.id;
        self.barbarians.memory.insert(id, plan.memory);
        if plan.end == End::Home {
            // Where there is no home it stays without orders, and the dispatcher spends the rest of its movement.
            self.go_home(rules, unit);
        }
        self.units[unit].moves_left > 0
    }

    /// `0x4a399a` for the orders the unit AI leaves: one step, which may be an attack or the
    /// capture of a city.
    fn barbarian_step(&mut self, rules: &Rules, events: Option<&mut EventEngine>, unit: usize) {
        let (orders, goto, at) = {
            let u = &self.units[unit];
            (u.orders, u.goto, (u.x, u.y))
        };
        let direction = goto
            .filter(|_| matches!(orders, GOTO | STEP))
            .and_then(|to| {
                let beside = |d: &(i32, i32)| self.offset_tile(at.0, at.1, d.0, d.1) == Some(to);
                if orders == STEP {
                    NEIGHBOURS.iter().position(beside)
                } else {
                    usize::try_from(self.barbarian_way(rules, unit, to)).ok()
                }
            });
        let to = direction.and_then(|k| {
            let (dx, dy) = NEIGHBOURS[k];
            self.offset_tile(at.0, at.1, dx, dy)
        });
        let (Some(k), Some(to)) = (direction, to) else {
            return self.end_barbarian(unit);
        };
        let id = self.units[unit].id;
        let defended = self
            .units
            .iter()
            .any(|u| u.id != 0 && u.owner != BARBARIANS && (u.x, u.y) == to);
        if defended && self.units[unit].moves_left < ATTACK_MOVE {
            return self.end_barbarian(unit);
        }
        let city = self
            .city_at(to.0, to.1)
            .filter(|&c| !defended && self.cities[c].owner & 15 != u16::from(BARBARIANS));
        let order = match city {
            Some(city) => Order::OccupyCity { unit, city },
            None => Order::Move { unit, to },
        };
        let result = self.apply_order(rules, events, BARBARIANS, order);
        if self.units[unit].id != id {
            return;
        }
        match result {
            OrderResult::Rejected(_) => self.end_barbarian(unit),
            OrderResult::Moved | OrderResult::Occupied { .. } => {
                self.barbarians.memory.entry(id).or_default().last = k as i8;
                let u = &mut self.units[unit];
                if orders == STEP || u.goto == Some((u.x, u.y)) {
                    u.orders = ORDERS_NONE;
                }
            }
            _ => self.units[unit].orders = ORDERS_NONE,
        }
    }

    fn end_barbarian(&mut self, unit: usize) {
        let u = &mut self.units[unit];
        (u.orders, u.moves_left) = (ORDERS_NONE, 0);
    }

    /// The ransom is paid (`0x50af5a..0x50b06a`): the gold goes, and with it every barbarian
    /// stack on the twenty tiles around the city.
    pub(crate) fn pay_ransom(&mut self, ransom: Ransom) {
        let c = &self.cities[ransom.city];
        let (x, y, owner) = (c.x, c.y, usize::from(c.owner & 15));
        self.treasury[owner] -= ransom.gold;
        let ring: Vec<(u16, u16)> = CITY_RING
            .iter()
            .filter_map(|&(dx, dy)| self.offset_tile(x, y, dx, dy))
            .collect();
        let bought: Vec<usize> = (0..self.units.len())
            .filter(|&i| {
                let u = &self.units[i];
                u.id != 0 && u.owner == BARBARIANS && ring.contains(&(u.x, u.y))
            })
            .collect();
        self.kill_units(&bought);
    }
}

impl Game {
    /// From the next round on the barbarians have their turn. The log gets a line, so that a
    /// game without one replays without them.
    pub(crate) fn wake_barbarians(&mut self, civ: u8) -> Result<(), &'static str> {
        if !self.begin_turn(civ) {
            return Err("no turn to play");
        }
        if self.world.barbarians.awake {
            return Err("the barbarians move already");
        }
        self.world.barbarians.awake = true;
        self.log_line(&format!("Q {} {civ} wake-barbarians", self.world.turn));
        Ok(())
    }

    pub(crate) fn barbarians_move(&self) -> bool {
        self.world.barbarians.awake
    }

    /// The barbarians' turn starts: called once after a round close.
    pub(crate) fn begin_barbarians(&mut self) {
        let b = &mut self.world.barbarians;
        (b.pass, b.next, b.visits, b.waiting) = (0, None, 0, None);
        let alive: HashSet<u32> = self.world.units.iter().map(|u| u.id).collect();
        self.world
            .barbarians
            .memory
            .retain(|id, _| alive.contains(id));
        self.log_line(&format!("Q {} 0 barbarian-turn", self.world.turn));
    }

    /// One visit of their turn, logged as a line that replays it.
    pub(crate) fn barbarian_visit(&mut self) -> Visit {
        let visit = self.visit_barbarian();
        self.settle_city_news();
        visit
    }

    fn visit_barbarian(&mut self) -> Visit {
        if self.world.barbarians.waiting.is_some() {
            return Visit::Asks;
        }
        let visit = self
            .world
            .barbarian_visit(&self.rules, self.events.as_mut());
        if visit != Visit::Over {
            self.log_line(&format!("Q {} 0 barbarian-visit", self.world.turn));
            self.check_endings();
        }
        visit
    }

    /// The city whose owner is asked for a ransom.
    pub(crate) fn ransom_question(&self) -> Option<Ransom> {
        self.world.barbarians.waiting.map(|w| w.ransom)
    }

    /// The answer to `RANSOMCITY`: pay, or "Do your worst!", and the unit walks in.
    pub(crate) fn answer_ransom(&mut self, pay: bool) -> Result<(), &'static str> {
        let Some(w) = self.world.barbarians.waiting.take() else {
            return Err("nobody asks for a ransom");
        };
        if pay {
            self.world.pay_ransom(w.ransom);
        } else if self.world.carry_out(&self.rules, w.unit, w.plan) {
            self.world
                .barbarian_step(&self.rules, self.events.as_mut(), w.unit);
        }
        let answer = if pay { "pay" } else { "refuse" };
        self.log_line(&format!("Q {} 0 ransom {answer}", self.world.turn));
        self.check_endings();
        Ok(())
    }
}
