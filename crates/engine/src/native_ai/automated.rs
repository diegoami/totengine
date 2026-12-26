//! A person's automated Settlers (Orders > Automate Settler, #560): the person's unit loop `0x473127` runs
//! the unit AI's dispatcher `0x51b2bf` for a unit with the mark [`crate::Unit::automated`].
//!
//! Native by the replay of whole turns `0x47355b` (`tools/automate_visit_check.py`):
//!
//! * **The rounds.** A run follows a run while the unit awaits orders. The twenty-first run of one loop spends
//!   the unit's movement. A go-to step ends the loop, and the turn begins another with a new count, unless the
//!   step was on go-to orders and free, as along a railroad.
//! * **The steps** are a person's: none of the refusals only computer civs' units get. Any refusal clears the
//!   orders and spends the movement (`0x550ea6`).
//! * **Long journeys ask.** Each step counts, one straight back sixteen, and at 48 the box "Continue moving
//!   unit?" comes up as for a Go To ([`crate::goto`]); "No" clears the orders and the mark.
//! * **They work the land.** The strategy pass marks every Settlers unit of a person at each turn's start
//!   (word `+6` bit `0x200`, `0x506850`), and the unit AI looks for no city site for a marked unit.
//! * **What ends it**: that answer; the step finder giving up, which also spends the movement (`0x48ef6b`); and
//!   the person activating the unit (`0x5492bb`, static), here every order to it.
//!
//! The cities of a person with automated units ask for work as the computer's do (`0x4cb6ec`, static: the
//! original asks for every civ), and the pass sends the units there.
//!
//! **Engine policy.** The automated units have their turn when the person's turn begins, in slot order with the
//! standing orders, where the original comes to them one by one as it chooses units. The state of the unit AI is
//! the one of the computer civs' policy where the game has it; else it is kept apart
//! ([`Automation::block`]), so nothing else of the game sees it. The strategy pass `0x505df1` runs for the
//! person's civ on a copy, and only the automated units take what it gave.

use super::frame::Bytes;
use super::{NativeAi, UnitMemory, ARRIVED, FORTIFY};
use crate::events::EventEngine;
use crate::goto::GOTO;
use crate::movement::NEIGHBOURS;
use crate::player::{Order, OrderResult};
use crate::unit_orders::{FORTIFIED, NONE, SENTRY};
use crate::WorldState;
use std::collections::BTreeSet;
use tot_kit::Rules;

/// Steps after which the box comes up, and what a step straight back counts besides itself (`0x550d2d`).
const LONG_MOVE: u8 = 0x30;
const TURN_BACK: u8 = 0x0f;

/// What the automated units of people need between their turns.
#[derive(Debug, Clone, Default)]
pub(crate) struct Automation {
    /// The civs whose automated units work, one bit each.
    on: u8,
    /// The turn the civ's strategy pass last ran.
    passed: Option<i16>,
    /// The state of the unit AI, in a game whose computer civs have none.
    pub(super) block: Option<Box<NativeAi>>,
    /// The step the last run took.
    step: Option<Step>,
    /// The tiles the working unit has been on this turn, and whether it came back to one.
    been: BTreeSet<(u16, u16)>,
    came_back: bool,
}

#[cfg(test)]
impl WorldState {
    /// The state kept apart becomes the game's, where the visits' probe looks for it.
    pub(crate) fn share_automation_state(&mut self) {
        self.native_ai = self.automation.block.take();
    }
}

#[cfg(test)]
impl Automation {
    pub(crate) fn state(&self) -> Option<&NativeAi> {
        self.block.as_deref()
    }
}

/// A go-to step tried in a run.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Step {
    /// It cost nothing and was on go-to orders: the loop goes on (`0x54f402`).
    free: bool,
    /// "Continue moving unit?" came up.
    asks: bool,
}

/// Where the unit loop `0x473127` stands.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Rounds {
    runs: u32,
    /// `0x5d1574`, `0x5dd1c4` = 2, and the loop's own mark that it was resumed.
    waiting: bool,
    resume: bool,
    resumed: bool,
}

impl Rounds {
    const FIRST: Self = Rounds {
        runs: 0,
        waiting: true,
        resume: false,
        resumed: false,
    };
}

/// How the unit's work ended for now.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Work {
    Done,
    /// The person is asked "Continue moving unit?"; the loop goes on from here after a yes.
    Asks(Rounds),
}

impl WorldState {
    /// Whether the automated units of the person of `civ` work.
    pub(crate) fn automation_works(&self, civ: u8) -> bool {
        civ < 8 && self.automation.on & self.human_mask & (1 << civ) != 0
    }

    /// Whether this unit works by itself at its owner's turn.
    pub(crate) fn works_by_itself(&self, slot: usize) -> bool {
        let u = &self.units[slot];
        u.id != 0 && u.automated && self.automation_works(u.owner)
    }

    /// From here on the automated units of `civ` work.
    pub(crate) fn let_automation_work(&mut self, civ: u8) {
        self.automation.on |= 1 << (civ & 7);
    }

    /// Do `work` with the unit AI's state at hand, and the civ among those it keeps notes for.
    pub(super) fn with_unit_ai<T>(&mut self, civ: u8, work: impl FnOnce(&mut Self) -> T) -> T {
        let shared = self.native_ai.is_some();
        let kept = self.automation.block.take();
        if !shared {
            let seed = self.rng_seed as u32;
            let mut ai = kept.unwrap_or_else(|| Box::new(NativeAi::new(seed)));
            ai.lent = true;
            self.native_ai = Some(ai);
        }
        let ai = self.native_ai.as_mut().unwrap();
        let civs = ai.civs;
        ai.civs |= 1 << civ;
        let done = work(self);
        if shared {
            self.native_ai.as_mut().unwrap().civs = civs;
        } else {
            self.automation.block = self.native_ai.take();
        }
        done
    }

    /// The civ's strategy pass at its turn's start: its tables and notes, and for the automated units the
    /// orders and missions it gives them. `late`: the turn is under way, and the pass only makes up for the
    /// tables; no unit gets orders by it.
    pub(crate) fn begin_automation(&mut self, rules: &Rules, civ: u8, late: bool) {
        if !self.automation_works(civ) || self.automation.passed == Some(self.turn) {
            return;
        }
        self.automation.passed = Some(self.turn);
        self.with_unit_ai(civ, |w| w.persons_pass(rules, civ, late));
    }

    fn persons_pass(&mut self, rules: &Rules, civ: u8, late: bool) {
        let mut ai = self.native_ai.take().unwrap();
        let (mut world, mut copy) = (self.clone(), ai.clone());
        world.watch_pass(rules, &mut copy, civ);
        let c = usize::from(civ);
        ai.tables[c] = copy.tables[c].clone();
        ai.plans[c].notes = copy.plans[c].notes;
        for (slot, unit) in self.units.iter_mut().enumerate() {
            let passed = &world.units[slot];
            if unit.id == 0 || unit.owner != civ || passed.id != unit.id {
                continue;
            }
            let theirs = *copy.memory(slot, unit.id);
            let kept = ai.memory(slot, unit.id);
            // The mark of a worker is every Settlers unit's, automated or not (`0x506850`).
            kept.flags = theirs.flags;
            if !late {
                // `0x47023e`.
                kept.wait = 0;
            }
            if unit.automated && !late {
                kept.mission = theirs.mission;
                (unit.orders, unit.goto, unit.carrier) =
                    (passed.orders, passed.goto, passed.carrier);
            }
        }
        self.native_ai = Some(ai);
    }

    /// The unit test `0x56c960` for a unit in the person's loop.
    fn awaits_a_run(&self, unit: usize, id: u32) -> bool {
        let u = &self.units[unit];
        u.id == id
            && u.moves_left != 0
            && !matches!(u.orders, SENTRY | FORTIFIED)
            && self.map.stored_index(u.x, u.y).is_some()
    }

    /// The turn chooses the unit (`0x4728c3`): its count of steps is 0 again, and one that has not moved yet
    /// looks about, which wakes a unit on its way beside another civ's.
    fn choose_automated(&mut self, rules: &Rules, civ: u8, unit: usize) {
        if matches!(self.units[unit].orders, NONE | GOTO..=0x7f) {
            self.memory_mut(unit).wait = 0;
        }
        if self.movement_spent(rules, unit).1 == 0 {
            self.look_about(rules, unit, civ, true);
        }
    }

    /// The automated `unit` works until it is spent, waits or is gone. `chosen`: the turn comes to it now;
    /// else the person has just given the command. `from` goes on after an answered box.
    pub(crate) fn work_automated(
        &mut self,
        rules: &Rules,
        events: Option<&mut EventEngine>,
        civ: u8,
        unit: usize,
        chosen: bool,
        from: Option<Rounds>,
    ) -> Work {
        if from.is_none() {
            let u = &self.units[unit];
            self.automation.been = BTreeSet::from([(u.x, u.y)]);
            self.automation.came_back = false;
        }
        self.with_unit_ai(civ, |w| {
            w.automated_rounds(rules, events, civ, unit, chosen, from)
        })
    }

    fn automated_rounds(
        &mut self,
        rules: &Rules,
        mut events: Option<&mut EventEngine>,
        civ: u8,
        unit: usize,
        chosen: bool,
        from: Option<Rounds>,
    ) -> Work {
        let id = self.units[unit].id;
        #[cfg(test)]
        if from.is_none() {
            super::tests::visits_live::begin(self, rules, unit);
        }
        if chosen && self.awaits_a_run(unit, id) {
            self.choose_automated(rules, civ, unit);
        }
        let bytes = Bytes::for_visit(rules, self, unit);
        let mut at = from.unwrap_or(Rounds::FIRST);
        while self.awaits_a_run(unit, id) && self.units[unit].automated {
            if !at.waiting && !at.resume {
                // `0x473127` is over, and the turn `0x47355b` calls it again for the same unit.
                at = Rounds::FIRST;
            }
            if at.resume {
                (at.waiting, at.resume, at.resumed) = (true, false, true);
            }
            if at.resumed && self.units[unit].orders != GOTO {
                (at.waiting, at.resumed) = (false, false);
            }
            let count = self.unit_count();
            self.automation.step = None;
            self.tally(|t| t.runs += 1);
            self.dispatch_unit(rules, events.as_deref_mut(), civ, unit, &bytes);
            at.runs += 1;
            #[cfg(test)]
            super::tests::visits_live::ran(self, rules, unit, id);
            if at.runs > super::run::RUN_LIMIT && self.units[unit].id == id {
                self.units[unit].moves_left = 0;
                self.tally(|t| t.cut_offs += 1);
                #[cfg(test)]
                super::tests::visits_live::cut_off();
            }
            if self.game_over.is_some() || !self.civ_lives(civ) {
                break;
            }
            let step = self.automation.step.take();
            if let Some(step) = step {
                (at.waiting, at.resume) = (false, step.free);
            }
            if self.unit_count() != count {
                // Chosen anew: the count of units ends the loop.
                at = Rounds::FIRST;
                if self.awaits_a_run(unit, id) {
                    self.choose_automated(rules, civ, unit);
                }
            }
            if step.is_some_and(|step| step.asks) && self.units[unit].id == id {
                if self.asks_long_moves(civ) {
                    return Work::Asks(at);
                }
                // Nobody is asked: "No" once the way has come back to a tile, else "Yes" (`crate::goto`).
                if self.automation.came_back {
                    self.stop_automation(unit);
                }
            }
        }
        Work::Done
    }

    /// The step the finder named, for a person's automated unit: `0x54c69b(unit, direction, 3)` and what
    /// `0x4a3369` does after it.
    pub(super) fn take_automated_step(
        &mut self,
        rules: &Rules,
        events: Option<&mut EventEngine>,
        civ: u8,
        unit: usize,
        direction: u8,
    ) {
        let u = &self.units[unit];
        let (id, orders, left) = (u.id, u.orders, u.moves_left);
        let (dx, dy) = NEIGHBOURS[usize::from(direction)];
        let to = self.offset_tile(u.x, u.y, dx, dy);
        self.units[unit].moved |= to.is_some();
        let result = match to {
            Some(to) => self.apply_order(rules, events, civ, Order::Move { unit, to }),
            None => OrderResult::Rejected("not on the map"),
        };
        self.automation.step = Some(Step {
            free: false,
            asks: false,
        });
        if self.units[unit].id != id {
            return;
        }
        if matches!(result, OrderResult::Rejected(_)) {
            // `0x550e90..0x550eb3`.
            self.tally(|t| t.refused += 1);
            let u = &mut self.units[unit];
            (u.orders, u.moves_left) = (NONE, 0);
            return;
        }
        let at = (self.units[unit].x, self.units[unit].y);
        let moved = result != OrderResult::MovementExhausted;
        let mut asks = false;
        if moved {
            self.tally(|t| t.steps += 1);
            self.automation.came_back |= !self.automation.been.insert(at);
        }
        let memory = self.memory_mut(unit);
        memory.flags &= !(FORTIFY | ARRIVED);
        if moved {
            memory.wait = memory.wait.wrapping_add(1);
            if memory.step ^ 4 == direction {
                memory.wait = memory.wait.wrapping_add(TURN_BACK);
            }
            asks = memory.wait >= LONG_MOVE;
            if asks {
                memory.wait = 0;
            }
            memory.step = direction;
        }
        if orders == GOTO && self.units[unit].goto == Some(at) {
            self.units[unit].orders = NONE;
            self.memory_mut(unit).flags |= ARRIVED;
        }
        self.automation.step = Some(Step {
            free: moved && orders == GOTO && self.units[unit].moves_left == left,
            asks,
        });
    }

    /// What the fingerprint of a game with working automation holds besides: nothing without.
    pub(crate) fn automation_digest(&self) -> Option<Vec<u8>> {
        if self.automation.on == 0 {
            return None;
        }
        let mut out = vec![self.automation.on];
        out.extend(self.automation.passed.unwrap_or(-1).to_le_bytes());
        let ai = self
            .native_ai
            .as_deref()
            .or(self.automation.block.as_deref());
        for (slot, u) in self.units.iter().enumerate() {
            if u.id == 0 || !u.automated || self.automation.on >> (u.owner & 7) & 1 == 0 {
                continue;
            }
            let m = ai
                .and_then(|ai| ai.units.get(slot).filter(|m| m.id == u.id).copied())
                .unwrap_or(UnitMemory::new(u.id));
            out.extend((slot as u32).to_le_bytes());
            out.extend(m.flags.to_le_bytes());
            out.extend([m.step, m.mission, m.wait, u.work, u8::from(u.moved)]);
            let (x, y) = u.goto.unwrap_or((u16::MAX, u16::MAX));
            for w in [x, y, u.carrier.unwrap_or(u16::MAX)] {
                out.extend(w.to_le_bytes());
            }
        }
        if let Some(block) = &self.automation.block {
            out.extend(block.digest(self));
        }
        Some(out)
    }
}
