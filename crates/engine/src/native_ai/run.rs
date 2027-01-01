//! One visit of the computer civ's unit loop (`0x51b414`), its dispatcher runs (`0x51b2bf`), and the
//! unit AI itself (`0x50ee31`) for admitted units, in the original's order.
//!
//! The chain, with the address each block starts at (exits are the `jmp`s of `0x51b0c6..0x51b2b5`,
//! decision 0010, §What is ported):
//!
//! `50ee31` prologue A..F, `50fd77` aircraft and missiles, `50fe86` diplomats,
//! `51073e` caravans, `510ee4` rest head,
//! `5110d3` site search, `511491` founding near a human city, `5115e7` paratroopers,
//! `511bc6` Partisans' rest, `511e58` claims, `511f4c` gates, `512067` garrison and healing,
//! `5125a8` ships and ferrying, `515af3` pillage,
//! `515d07` Partisans' hunt and step, `5161da` site look, `516d97` Settler jobs on the surface, and
//! [`WorldState::unit_ai_from`] from `517c24`.
//!
//! `516a6e` the way to another map stands between the site look and the jobs.

use super::frame::{Answers, Bytes};
use super::lent::Told;
use super::{CivPlans, FORTIFY};
use crate::ai_caravan::CaravanInputs;
use crate::ai_diplomat::DiplomatInputs;
use crate::ai_ferry::compose::{Callees, CityJoin, Entry, UnitAiFrame, UnitRecord};
use crate::ai_ferry::notes::{plan_clear, plan_note};
use crate::ai_ferry::pickers::{PartisanInputs as HuntInputs, PartisanStepInputs};
use crate::ai_ferry::settler::SettlerSiteInputs;
use crate::ai_map_way::{Step, TO_A_TRANSPORTER};
use crate::ai_rest::{
    ClaimInputs, GateInputs, HealInputs, PartisanInputs, RestInputs, SiteInputs, SITE_RING,
};
use crate::airdrop::FLAG_PARATROOPER;
use crate::events::EventEngine;
use crate::goto::GOTO;
use crate::map_building::BUILDING;
use crate::pillage::{AiPillage, AiPillageFrame, PARTISANS};
use crate::player::OrderResult;
use crate::several_maps::{map_of, row_on};
use crate::site::SiteMap;
use crate::strategy_tables::CivTables;
use crate::terrain_work::is_job;
use crate::unit_ai::{
    PartBInputs, PartCInputs, PartDInputs, PartEInputs, PartFInputs, PrologueEnv, PART_STOP,
};
use crate::unit_orders::{begin_turn_orders, FORTIFIED, FORTIFYING, NONE};
use crate::WorldState;
use std::cell::Cell;
use std::collections::BTreeMap;
use tot_kit::Rules;

mod flight;
mod naval;

/// A visit ends when its runs count for more than this (`0x14`).
pub(super) const RUN_LIMIT: u32 = 0x14;

/// What one dispatcher run counts for: aircraft and Go To cost one run.
pub(super) fn run_weight(orders: u8, air: bool) -> u32 {
    if orders == GOTO || air {
        1
    } else {
        2
    }
}

/// Locals the original copies before anything wrote them, whose copy it then does not use; a kernel that
/// takes them as inputs needs a value. `-0xa8` goes to `-0x60` with every new best tile (`0x51abc0`), and
/// `-0x60` counts only when that tile held a rival (`-0x4c`, `0x51abec`), which writes `-0xa8` first.
const STALE: [(u32, u32); 2] = [(0xa8, 0), (0x60, 0)];

/// The mission byte of a caravan that steps ashore (`0x510983`).
const ASHORE: u8 = 0x74;

/// The frame before the routine writes anything.
fn first_locals() -> BTreeMap<u32, u32> {
    #[cfg(test)]
    if super::tests::STALE_LEFT_OUT.get() {
        return BTreeMap::new();
    }
    BTreeMap::from(STALE)
}

/// The locals a ship's section begins with: what the walk wrote, and still [`STALE`]'s where it wrote none. A
/// ship that comes through the walk a second time in one run copies them again before anything wrote them.
fn locals_on_to_the_sea(writes: BTreeMap<u32, u32>) -> BTreeMap<u32, u32> {
    let mut locals = first_locals();
    locals.extend(writes);
    locals
}

#[cfg(test)]
#[test]
fn a_ship_keeps_the_stand_ins_the_walk_did_not_write() {
    let locals = locals_on_to_the_sea(BTreeMap::from([(0x60, 7), (0x4c, 3)]));
    assert_eq!(locals, BTreeMap::from([(0x4c, 3), (0x60, 7), (0xa8, 0)]));
}

/// How the unit AI ends for the unit.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Verdict {
    /// The routine returned this answer (`-0xe8`).
    Answer(i32),
    /// The worker `0x4a35da` is called, then the finishing block.
    Pillage,
    /// The crossing `0x571fa0` is called, then the finishing block.
    Cross(Crossing),
    /// The paradrop `0x4a9014` is called and the routine returns 0.
    Drop((u16, u16)),
    /// A terminal settler decision needs the attached AI and the live world.
    Settle(SettlerEffect),
    /// The original removes the envoy and returns without doing order work.
    DisbandEnvoy,
    /// A local was read before anything wrote it.
    Missing(u32),
    /// The ship section was asked for.
    Ship,
}

/// To another map, by itself or through a transporter, which ends the unit's orders.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Crossing {
    to: usize,
    passes: bool,
}

/// Where the blocks before `0x517c24` leave for.
enum Exit {
    Composed(Entry),
    Return(i32),
    Pillage,
    Cross(Crossing),
    Drop((u16, u16)),
    FoundCity,
    DisbandEnvoy,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum SettlerEffect {
    FoundCity,
    JoinCity(CityJoin),
}

impl WorldState {
    /// One visit: the dispatcher runs for `unit` until it is spent, asleep or gone, or was run too
    /// often. Whether it attacked another civ.
    pub(super) fn visit_unit(
        &mut self,
        rules: &Rules,
        mut events: Option<&mut EventEngine>,
        civ: u8,
        unit: usize,
    ) -> bool {
        let mut bytes = Bytes::for_visit(rules, self, unit);
        let mut map = map_of(self.units[unit].y);
        let id = self.units[unit].id;
        let mut fought = false;
        let mut runs = 0;
        self.tally(|t| t.visits += 1);
        #[cfg(test)]
        super::tests::visits_live::begin(self, rules, unit);
        while self.units[unit].id == id && self.can_act(unit) {
            let count = self.unit_count();
            self.tally(|t| t.runs += 1);
            fought |= self.dispatch_unit(rules, events.as_deref_mut(), civ, unit, &bytes);
            #[cfg(test)]
            super::tests::visits_live::ran(self, rules, unit, id);
            // It went to another map: that one's terrains count from now on.
            if self.units[unit].id == id && map_of(self.units[unit].y) != map {
                map = map_of(self.units[unit].y);
                bytes = Bytes::for_visit(rules, self, unit);
            }
            // Somebody wants to hear of each run, and lets the loop go on with the same unit.
            if let Some(ai) = self.native_ai.as_mut().filter(|ai| ai.told.is_some()) {
                ai.cursor.slot = unit as i32;
                return fought;
            }
            // A run that changes the count of units ends the visit, as do the game's end and the civ's.
            if self.unit_count() != count || self.game_over.is_some() || !self.civ_lives(civ) {
                return fought;
            }
            runs += run_weight(self.units[unit].orders, self.is_air(rules, unit));
            if runs > RUN_LIMIT {
                if self.units[unit].id == id {
                    self.units[unit].moves_left = 0;
                }
                self.tally(|t| t.cut_offs += 1);
                #[cfg(test)]
                super::tests::visits_live::cut_off();
                return fought;
            }
            // A talk is due: the visit goes on after it, its runs counted anew (engine policy).
            if self.talk_is_due() && self.units[unit].id == id && self.can_act(unit) {
                if let Some(ai) = &mut self.native_ai {
                    ai.cursor.slot = unit as i32;
                }
                return fought;
            }
        }
        if runs != 0 && self.ship_gets_one_more_run(rules, civ, unit, id) {
            self.tally(|t| {
                t.runs += 1;
                t.ship_extra_runs += 1;
            });
            fought |= self.dispatch_unit(rules, events, civ, unit, &bytes);
            #[cfg(test)]
            super::tests::visits_live::ran(self, rules, unit, id);
        }
        fought
    }

    /// The first pass of `0x51b414` checks a spent transport at sea once more.
    fn ship_gets_one_more_run(&mut self, rules: &Rules, civ: u8, unit: usize, id: u32) -> bool {
        let u = &self.units[unit];
        let (x, y) = (u.x, u.y);
        let kind = usize::from(u.type_id);
        if civ == 0
            || u.id != id
            || u.moves_left != 0
            || rules.unit_hold(kind).unwrap_or(0) == 0
            || self.native_ai.as_ref().is_none_or(|ai| ai.cursor.pass != 0)
            || self.map.terrain_at(x, y) != Some(crate::movement::OCEAN_TERRAIN)
            || self.tile_stack(x, y).len() < 2
        {
            return false;
        }
        self.noticed_by(rules, unit) & self.human_mask != 0
            || self.asking_live_units(|w| w.ferry_site_rival(x, y, civ).is_some())
    }

    /// The word `0x607666`: the slots up to the last unit. The original drops a dead last slot, but not one
    /// that died before it; that rest is not kept here.
    pub(super) fn unit_count(&self) -> usize {
        self.units
            .iter()
            .rposition(|u| u.id != 0)
            .map_or(0, |last| last + 1)
    }

    pub(super) fn civ_lives(&self, civ: u8) -> bool {
        self.units.iter().any(|u| u.id != 0 && u.owner == civ)
            || self
                .cities
                .iter()
                .any(|c| c.city_id != 0 && (c.owner & 0x0f) as u8 == civ)
    }

    pub(super) fn tells(&mut self, deed: Told) {
        if let Some(ai) = &mut self.native_ai {
            ai.tells(deed);
        }
    }

    pub(super) fn tally(&mut self, count: impl FnOnce(&mut super::Tally)) {
        if let Some(ai) = &mut self.native_ai {
            count(&mut ai.tally);
        }
    }

    /// The dispatcher `0x51b2bf`: the unit AI, unless the unit has moved on go-to orders; then, when it
    /// answers 0 and movement is left, the order's work `0x4a399a`, and without work the end of the turn.
    pub(super) fn dispatch_unit(
        &mut self,
        rules: &Rules,
        mut events: Option<&mut EventEngine>,
        civ: u8,
        unit: usize,
        bytes: &Bytes,
    ) -> bool {
        let id = self.units[unit].id;
        let u = &self.units[unit];
        let kind = usize::from(u.type_id);
        let walking = u.orders == GOTO
            && self.movement_spent(rules, unit).1 != 0
            && rules.unit_hold(kind).unwrap_or(0) == 0;
        let (x, y) = (u.x, u.y);
        let site = (walking && rules.unit_role(kind) == Some(2))
            .then(|| self.asking_live_units(|w| w.ferry_site_rival(x, y, civ).is_some()));
        #[cfg(test)]
        let before = super::tests::DispatcherCheck::before(self, rules, unit);
        let answer = (!walking || site == Some(true))
            .then(|| self.run_native_ai(rules, events.as_deref_mut(), civ, unit, bytes));
        #[cfg(test)]
        before.agrees(
            self,
            unit,
            id,
            answer,
            self.native_order_works(unit, id, answer),
            site,
        );
        self.finish_native_order(rules, events, civ, unit, id, answer)
    }

    fn native_order_works(&self, unit: usize, id: u32, answer: Option<i32>) -> bool {
        answer.is_none_or(|answer| {
            self.units[unit].id == id && answer == 0 && self.units[unit].moves_left != 0
        })
    }

    pub(crate) fn finish_native_order(
        &mut self,
        rules: &Rules,
        events: Option<&mut EventEngine>,
        civ: u8,
        unit: usize,
        id: u32,
        answer: Option<i32>,
    ) -> bool {
        if !self.native_order_works(unit, id, answer) {
            return false;
        }
        // `0x4a399a`: the order's work; without any the rest of the movement is spent.
        match self.units[unit].orders {
            // Unreachable natively too: the finishing block spends a fortifying unit's movement.
            FORTIFYING => self.units[unit].orders = begin_turn_orders(FORTIFYING),
            GOTO | 0x1c => return self.native_step(rules, events, civ, unit),
            work if is_job(work) => {
                self.tells(Told::Job(work));
                self.work_terrain_job(rules, unit, work);
                // 0x4a399a spends movement even when the job stays on the unit.
                self.units[unit].moves_left = 0;
                let completed = self.units[unit].orders != work;
                self.tally(|t| {
                    t.settler_job_turns += 1;
                    t.settler_jobs_completed += u64::from(completed);
                });
            }
            _ => self.units[unit].moves_left = 0,
        }
        false
    }

    /// `0x50ee31` for `unit`, with what it calls for: its answer.
    pub(super) fn run_native_ai(
        &mut self,
        rules: &Rules,
        events: Option<&mut EventEngine>,
        civ: u8,
        unit: usize,
        bytes: &Bytes,
    ) -> i32 {
        self.run_native_ai_from(rules, events, civ, unit, bytes, None)
    }

    /// The same, or with the frame of a unit that has just been to another map, its finishing block alone.
    fn run_native_ai_from(
        &mut self,
        rules: &Rules,
        mut events: Option<&mut EventEngine>,
        civ: u8,
        unit: usize,
        bytes: &Bytes,
        crossed: Option<UnitAiFrame>,
    ) -> i32 {
        let id = self.units[unit].id;
        #[cfg(test)]
        super::tests::settler_live::watch(self, rules, unit);
        // The kernels take the world and the block's generator and notes at once.
        let Some(mut ai) = self.native_ai.take() else {
            return 0;
        };
        let kind = usize::from(self.units[unit].type_id);
        let begins = crossed.is_none();
        if begins && rules.unit_role(kind) == Some(5) {
            ai.tally.settler_decisions += 1;
        }
        if begins && rules.unit_domain(kind) == Some(2) {
            ai.tally.ship_decisions += 1;
        }
        let memory = *ai.memory(unit, id);
        let keeps_noticed = self.keeps_noticed_in(&ai);
        let me = usize::from(civ);
        let tables = std::mem::take(&mut ai.tables[me]);
        let plans = std::mem::take(&mut ai.plans[me]);
        let mut thought = Thought {
            unit,
            me,
            bytes,
            frame: crossed.unwrap_or_else(|| UnitAiFrame::new(first_locals())),
            rec: UnitRecord {
                flags: memory.flags,
                spent: self.movement_spent(rules, unit).1,
                b0b: self.noticed_in(rules, keeps_noticed.then_some(&ai.units), unit),
                step: memory.step,
                mission: memory.mission,
                goto: self.units[unit]
                    .goto
                    .map_or((-1, -1), |(x, y)| (x as i16, y as i16)),
            },
            wait: memory.wait,
            sent_on: memory.sent_on,
            tables,
            foreign_tables: &ai.tables,
            plans,
            foreign_plans: &ai.plans,
            unit_memories: &ai.units,
            keeps_noticed,
            ask: Answers {
                rng: &mut ai.rng,
                ai_notes: &[],
                missing: Cell::new(None),
                submarine_notes: Vec::new(),
                asked: 0,
                bribed: Vec::new(),
                events: events.as_deref_mut(),
            },
            envoy_role: None,
            flight: flight::Effects::default(),
        };
        let notes = thought.tables.notes;
        thought.ask.ai_notes = &notes;
        let mut verdict = self.asking_live_units(|w| match begins {
            true => thought.decide(w, rules),
            false => thought.compose(w, rules, Entry::Finish),
        });
        let mut acted = false;
        if verdict == Verdict::Pillage {
            // The worker's own pick. The unit's movement is spent by it; the finishing block follows.
            // The thought holds the mover's table until the finishing block returns.
            if self.units[unit].owner == civ {
                let at = (self.units[unit].x, self.units[unit].y);
                if let Ok(pillage) = self.pillage_by_itself(rules, unit) {
                    acted = true;
                    if pillage.ai_note {
                        self.note_pillage(rules, &mut thought.tables.notes, civ, at);
                    }
                }
            }
            thought.rec.spent = self.movement_spent(rules, unit).1;
            verdict = self.asking_live_units(|w| thought.compose(w, rules, Entry::Finish));
        }
        let Thought {
            frame,
            rec,
            wait,
            sent_on,
            tables,
            plans,
            ask,
            envoy_role,
            flight,
            ..
        } = thought;
        let (submarine_notes, bribed, asked) = (ask.submarine_notes, ask.bribed, ask.asked);
        (ai.tables[me], ai.plans[me]) = (tables, plans);
        let kept = ai.memory(unit, id);
        (kept.flags, kept.step, kept.mission, kept.wait) = (rec.flags, rec.step, rec.mission, wait);
        kept.sent_on = sent_on;
        if keeps_noticed {
            kept.noticed = rec.b0b;
        }
        ai.tally.pillages += u64::from(acted);
        if acted {
            ai.tells(Told::Pillage);
        }
        ai.tally.lone_stacks += asked;
        ai.tally.aircraft_decisions += u64::from(flight.aircraft);
        ai.tally.missile_decisions += u64::from(flight.missile);
        ai.tally.missile_launches += u64::from(flight.launched);
        if let Some((victim, value)) = flight.stamp {
            ai.plans[victim].stamps[me] = value;
        }
        match envoy_role {
            Some(6) => ai.tally.diplomat_decisions += 1,
            Some(7) => ai.tally.caravan_decisions += 1,
            _ => {}
        }
        self.native_ai = Some(ai);
        // The counts of types, which the run held apart from the world.
        for &(owner, kind, target) in &bribed {
            self.notice(target, owner);
            self.count_type(owner, kind, false);
            self.count_type(civ, kind, true);
            self.tally(|t| t.bribes += 1);
        }
        for (owner, at) in submarine_notes {
            self.note_submarine_contact(owner, at);
        }
        if verdict == Verdict::DisbandEnvoy {
            self.remove_land_unit(unit);
            self.tally(|t| t.envoy_disbands += 1);
            return 1;
        }
        if let Verdict::Settle(effect) = verdict {
            // Founding feeds the production queue of the attached AI. Join also has to remove
            // the live unit, outside the decision's temporary map projection.
            self.apply_settler_effect(rules, civ, unit, id, effect);
            // `51b224`, `51b21a`, and `51b0da` all return 1, so the dispatcher does no order work.
            return 1;
        }
        let (whole, _) = self.movement_spent(rules, unit);
        let u = &mut self.units[unit];
        u.moves_left = u32::from(whole.saturating_sub(rec.spent));
        u.goto =
            (rec.goto.0 >= 0 && rec.goto.1 >= 0).then_some((rec.goto.0 as u16, rec.goto.1 as u16));
        match verdict {
            Verdict::Answer(answer) => answer,
            Verdict::Drop(to) => {
                self.tells(Told::Drop(to));
                match self.paradrop_called(rules, events, civ, unit, to, true) {
                    OrderResult::Rejected(_) => self.units[unit].moves_left = 0,
                    _ => self.tally(|t| t.drops += 1),
                }
                0
            }
            Verdict::Missing(off) => {
                self.units[unit].moves_left = 0;
                self.tally(|t| {
                    (t.missing, t.last_missing) = (t.missing + 1, off);
                    t.note_gap("unwritten local", off);
                });
                0
            }
            Verdict::Cross(crossing) => {
                self.tells(Told::Cross(crossing.to));
                self.cross_by_itself(rules, civ, unit, crossing);
                if self.units[unit].id != id {
                    return 0;
                }
                // The square of the decision, on the map it is on now.
                let mut frame = frame;
                frame.set(0xe4, i32::from(self.units[unit].y));
                self.run_native_ai_from(rules, events, civ, unit, bytes, Some(frame))
            }
            Verdict::Ship | Verdict::Pillage => {
                self.units[unit].moves_left = 0;
                self.tally(|t| {
                    t.off_the_map += 1;
                    t.note_gap("section of another kind", 0);
                });
                0
            }
            Verdict::Settle(_) => unreachable!("settler effects finish before writing the record"),
            Verdict::DisbandEnvoy => {
                unreachable!("envoy removal finishes before writing the record")
            }
        }
    }

    /// `0x571fa0(unit, map, 2)` for the unit AI, and the end of the orders that led to a transporter (`0x516c74`).
    fn cross_by_itself(&mut self, rules: &Rules, civ: u8, unit: usize, crossing: Crossing) {
        let id = self.units[unit].id;
        if self.let_in(rules, unit, crossing.to) {
            self.go_across_by_itself(rules, civ, unit, crossing.to);
            self.tally(|t| t.crossings += 1);
            if self.units[unit].id != id {
                return;
            }
            let memory = self.memory_mut(unit);
            memory.flags &= !FORTIFY;
            memory.step = crossing.to as u8;
        } else {
            // A crossing tried marks the unit, as a step does.
            self.units[unit].moved = true;
            let memory = self.memory_mut(unit);
            memory.wait = memory.wait.wrapping_add(1);
            let orders = match memory.flags & FORTIFY {
                0 => NONE,
                _ => FORTIFIED,
            };
            let spent = memory.wait >= 20;
            if spent {
                memory.wait = 0;
                self.units[unit].moves_left = 0;
            }
            self.units[unit].orders = orders;
        }
        if crossing.passes {
            self.units[unit].orders = NONE;
        }
    }

    fn apply_settler_effect(
        &mut self,
        rules: &Rules,
        civ: u8,
        unit: usize,
        id: u32,
        effect: SettlerEffect,
    ) {
        // The founding `0x4a3201` looks at no domain: flying Settlers, the Buteos', found and join as others do. In a
        // game on the first map alone they are refused, as they were in older games.
        let flying = self.corrections & crate::several_maps::ALL_MAPS != 0;
        let Some(u) = self.units.get(unit).filter(|u| {
            u.id == id
                && id != 0
                && u.owner == civ
                && rules.unit_role(u.type_id.into()) == Some(crate::founding::ROLE_SETTLE)
                && (rules.unit_domain(u.type_id.into()) == Some(0)
                    || flying && rules.unit_domain(u.type_id.into()) == Some(1))
        }) else {
            return;
        };
        match effect {
            SettlerEffect::FoundCity => {
                if self.found_native_city(rules, unit).is_ok() {
                    self.tells(Told::Found);
                    self.reveal(rules, civ);
                    self.tally(|t| t.settler_foundings += 1);
                }
            }
            SettlerEffect::JoinCity(join) => {
                let Some(city) = self.cities.get_mut(join.city).filter(|c| {
                    c.city_id != 0
                        && c.map_id == 0
                        && c.owner & 0x0f == u16::from(civ)
                        && (c.x, c.y) == (u.x, u.y)
                        && (1..10).contains(&c.size)
                        && u16::from(join.size) == c.size + 1
                }) else {
                    return;
                };
                city.size = u16::from(join.size);
                self.remove_land_unit(unit);
                self.tells(Told::Join);
                self.tally(|t| t.settler_joins += 1);
                // `0x4ee094` refreshes an open city window. `0x467c89` redraws the map.
            }
        }
    }
}

/// One run of the unit AI: the unit's record and frame, the civ's tables, and who answers.
struct Thought<'a> {
    unit: usize,
    me: usize,
    bytes: &'a Bytes,
    frame: UnitAiFrame,
    rec: UnitRecord,
    wait: u8,
    /// The map word of the Go To ([`super::UnitMemory::sent_on`]).
    sent_on: i16,
    tables: CivTables,
    foreign_tables: &'a [CivTables; 8],
    plans: CivPlans,
    foreign_plans: &'a [CivPlans; 8],
    unit_memories: &'a [super::UnitMemory],
    /// Whether they tell who has noticed a unit ([`super::noticed`]).
    keeps_noticed: bool,
    ask: Answers<'a>,
    envoy_role: Option<u8>,
    flight: flight::Effects,
}

impl Thought<'_> {
    fn noticed(&self, rules: &Rules, w: &WorldState, unit: usize) -> u8 {
        w.noticed_in(
            rules,
            self.keeps_noticed.then_some(self.unit_memories),
            unit,
        )
    }

    fn f(&self, off: u32) -> i32 {
        self.frame.get(off).unwrap_or_else(|| self.ask.missing(off))
    }

    fn set(&mut self, off: u32, value: i32) {
        self.frame.writes.insert(off, value as u32);
    }

    fn take(&mut self, writes: &BTreeMap<u32, u32>) {
        #[cfg(test)]
        super::tests::visits_live::path(|| {
            let locals = writes.iter().map(|(k, v)| format!("{k:x}={}", *v as i32));
            format!("[{}]", locals.collect::<Vec<_>>().join(" "))
        });
        self.frame.writes.extend(writes);
    }

    /// The record's movement and go-to after a routine that changed the engine's unit.
    fn read_back(&mut self, w: &WorldState, rules: &Rules) {
        self.rec.spent = w.movement_spent(rules, self.unit).1;
        self.rec.goto = w.units[self.unit]
            .goto
            .map_or((-1, -1), |(x, y)| (x as i16, y as i16));
    }

    /// `0x505b1f(unit, mission, x, y)`.
    fn go_to(&mut self, w: &mut WorldState, mission: u8, (x, y): (i32, i32)) {
        w.units[self.unit].orders = GOTO;
        self.rec.mission = mission;
        self.rec.goto = (x as i16, y as i16);
    }

    /// The whole routine.
    fn decide(&mut self, w: &mut WorldState, rules: &Rules) -> Verdict {
        let mut exit = self.before_the_walk(w, rules);
        loop {
            if let Some(off) = self.ask.missing.get() {
                return Verdict::Missing(off);
            }
            return match exit {
                Exit::Return(answer) => Verdict::Answer(answer),
                Exit::Pillage => Verdict::Pillage,
                Exit::Cross(crossing) => Verdict::Cross(crossing),
                Exit::Drop(to) => Verdict::Drop(to),
                Exit::FoundCity => Verdict::Settle(SettlerEffect::FoundCity),
                Exit::DisbandEnvoy => Verdict::DisbandEnvoy,
                Exit::Composed(entry) => match self.compose(w, rules, entry) {
                    // `0x5125af`: all but ships go on at `0x515af3`.
                    Verdict::Ship if self.f(0x144) == 2 || w.knows_odd_rules() => {
                        exit = self.sea_then_rest(w, rules);
                        continue;
                    }
                    verdict => verdict,
                },
            };
        }
    }

    /// The land envoy decisions reached after prologue F. Their kernels return the native
    /// exits, while the caller owns the mission record, removal and the shared tails.
    fn envoy(&mut self, w: &mut WorldState, rules: &Rules) -> Option<Exit> {
        let role = self.f(0xe0);
        if role == 6 {
            self.envoy_role = Some(6);
            let landmass = self.f(0xfc) as usize & 0xff;
            let result = w.diplomat_city_choice(
                self.unit,
                &DiplomatInputs {
                    // It only succeeds for a person who knows Space Flight.
                    // Generated all-computer games supply zero, as in the admitted native runs.
                    advisor: i32::from(w.fears_the_space_race(rules, self.me as u8)),
                    rank: w.ai_state.power_ranks,
                    governments: w.governments,
                    byte_68b8: w.research.map(|research| research.acquired),
                    wants: self.tables.military[landmass].cast_signed(),
                    fears: std::array::from_fn(|civ| {
                        if civ == self.me {
                            self.tables.strength[landmass].cast_signed()
                        } else {
                            self.foreign_tables[civ].strength[landmass].cast_signed()
                        }
                    }),
                    landmass_count: w.ai_state.city_landmasses[self.me][landmass],
                    city_count: w.cities.len(),
                    record_b12: w.units[self.unit].home,
                },
            );
            self.take(&result.frame);
            if let Some(to) = result.goto {
                self.go_to(w, 0x53, to);
            }
            return Some(match result.stop {
                "51b24c" => Exit::DisbandEnvoy,
                "51b251" => Exit::Composed(Entry::Finish),
                _ => Exit::Composed(Entry::Walk),
            });
        }
        if role == 7 {
            let u = &w.units[self.unit];
            let sea =
                (w.map.stored_index(u.x, u.y)).map_or(0, |tile| usize::from(w.map.landmass[tile]));
            let size = self.tables.sizes[sea];
            let own = &w.ai_state.landmass_flags[self.me];
            if let Some(j) = w.caravan_ashore(rules, self.unit, self.bytes.landing, own, size) {
                self.rec.mission = ASHORE;
                self.take(&BTreeMap::from([(0xc4, j as u32), (0x160, j as u32)]));
                return Some(Exit::Composed(Entry::Apply));
            }
            self.envoy_role = Some(7);
            let result = w.caravan_city_choice(
                self.unit,
                &CaravanInputs {
                    own_nearest: self.f(0x3c),
                    nearest: self.f(0x84),
                    nearest_lm: self.f(0x100),
                    city_count: w.cities.len(),
                },
            );
            self.take(&result.frame);
            if let Some(to) = result.goto {
                self.go_to(w, 0x63, to);
            }
            return match result.stop {
                "51b233" => Some(Exit::DisbandEnvoy),
                "510ee4" => None,
                _ => Some(Exit::Composed(Entry::Finish)),
            };
        }
        None
    }

    /// `0x517c24`, `0x518a71`, `0x51aca2` or `0x51add9` to the return.
    fn compose(&mut self, w: &mut WorldState, rules: &Rules, entry: Entry) -> Verdict {
        // The finishing block and the direction read no table of the landmass; before the prologue's
        // tile there is none.
        let landmass = self.frame.get(0xfc).unwrap_or(0) as usize & 0xff;
        let pair = self.plans.pair;
        let mut inp = w.compose_inputs(rules, self.bytes, self.unit, landmass, pair);
        if inp.domain == 2 {
            if let Some(own) = self
                .frame
                .get(0x3c)
                .and_then(|slot| usize::try_from(slot).ok())
            {
                inp.water = i32::from(w.coastal_water(own).last_region);
            }
        }
        let frame = std::mem::take(&mut self.frame);
        let run = w.unit_ai_from(
            rules,
            self.unit,
            entry,
            frame,
            self.rec.clone(),
            &inp,
            &mut self.ask,
        );
        self.rec = run.record;
        for call in &run.calls {
            let mut parts = call.split(':');
            let name = parts.next().unwrap_or("");
            let n: Vec<i32> = parts.filter_map(|v| v.parse().ok()).collect();
            // `0x4792e5(me, kind, x, y, radius)`.
            if let ("req", &[_, kind, x, y, radius]) = (name, n.as_slice()) {
                plan_clear(w, &mut self.plans.notes, kind, (x, y), radius);
            }
        }
        if let Some(off) = self.ask.missing.get() {
            return Verdict::Missing(off);
        }
        if let Some(join) = run.join {
            return Verdict::Settle(SettlerEffect::JoinCity(join));
        }
        if let Some(answer) = run.answer {
            Verdict::Answer(answer)
        } else {
            self.frame = UnitAiFrame::new(locals_on_to_the_sea(run.writes));
            Verdict::Ship
        }
    }

    /// `0x50ee31..0x517c24`.
    fn before_the_walk(&mut self, w: &mut WorldState, rules: &Rules) -> Exit {
        use Entry::{Apply, Finish, Walk};
        let (unit, me) = (self.unit, self.me);
        let t = usize::from(w.units[unit].type_id);

        // Part A. The globals `0x6673f4` and `0x5e6f70` are written before anything reads them.
        let mut counters = vec![Vec::new(); 8];
        counters[me] = self.tables.policy.to_vec();
        let env = PrologueEnv {
            flags: self.rec.flags,
            rank: w.ai_state.power_ranks,
            counters,
            enemy: -1,
            nearest_distance: 9999,
        };
        let a = w.unit_ai_prologue(rules, unit, &env, &mut |lo, hi| {
            use crate::ai_ferry::strike::StrikeCallees;
            self.ask.rand(lo, hi)
        });
        self.take(&a.frame);
        self.rec.flags = a.flags;
        if a.stop != PART_STOP {
            // `51b2b5`: a job's orders. The finishing block does not read the domain for them.
            self.set(0x144, 0);
            return Exit::Composed(Finish);
        }
        let mut enemy = a.enemy;

        // Part B.
        let mut pair_counters = [[0; 8]; 8];
        pair_counters[me] = self.plans.pair;
        let b = w.unit_ai_part_b(
            rules,
            unit,
            enemy,
            &PartBInputs {
                distance: self.f(0x178),
                city: self.f(0x84),
                own: self.f(0x3c),
                busy: self.f(0x128),
                domain: self.f(0x144),
                reputation: w.ai_state.reputation,
                pair_counters,
                moves: w.units[unit].moves_left as i32,
            },
        );
        self.take(&b.frame);
        enemy = b.enemy;
        match b.stop {
            "50f716" => {}
            "51b2a6" => return self.garrison(w, rules, enemy),
            "goto" => {
                let at = city_tile(w, self.f(0x84));
                self.go_to(w, 100, at);
                return Exit::Composed(Finish);
            }
            "51b2ab" if matches!(self.f(0x144), 1 | 2) => return self.sea_then_rest(w, rules),
            _ => return Exit::Return(0),
        }

        // Parts C and D. `-0xec` is written, and read, for a damaged unit only.
        let health = self.f(0xd4);
        let reputation_flag = if health != 0 { self.f(0xec) } else { 0 };
        let c = w.unit_ai_part_c(
            rules,
            unit,
            &PartCInputs {
                health,
                reputation_flag,
                domain: self.f(0x144),
                own_distance: self.f(0x38),
                distance: self.f(0x178),
                spent: self.rec.spent,
                byte_b: self.rec.b0b,
                flags: self.rec.flags,
            },
        );
        self.take(&c.frame);
        self.rec.flags = c.flags;
        if c.stop != "50f88e" {
            self.rec.mission = c.byte_e;
            return Exit::Composed(Apply);
        }
        let d = w.unit_ai_part_d(
            rules,
            unit,
            &PartDInputs {
                health,
                reputation_flag,
                domain: self.f(0x144),
                own_distance: self.f(0x38),
                zoc: self.f(0x158),
                counter: self.f(0xf4),
                spent: self.rec.spent,
                byte_b: self.rec.b0b,
                damage: w.units[unit].damage,
            },
        );
        self.take(&d.frame);
        if d.stop != "50fa48" {
            self.rec.mission = d.byte_e;
            return Exit::Composed(Apply);
        }

        // Part E.
        let terrain = self.f(0x7c) as usize & 15;
        let e = w.unit_ai_part_e(
            rules,
            unit,
            &PartEInputs {
                health,
                domain: self.f(0x144),
                role: self.f(0xe0),
                zoc: self.f(0x158),
                own_distance: self.f(0x38),
                reputation_flag,
                fortress: self.f(0xb8),
                terrain_defense: i32::from(self.bytes.terrain[1][terrain]),
                flags: self.rec.flags,
                allowance: i32::from(w.movement_spent(rules, unit).0),
                move_unit: w.movement_parts(rules) as i32,
            },
        );
        self.take(&e.frame);
        self.rec.mission = e.byte_e.unwrap_or(self.rec.mission);
        self.read_back(w, rules);
        match e.stop {
            "50fc6d" => {}
            "51b28d" => return Exit::Composed(Walk),
            "51b288" | "51b283" => return Exit::Composed(Apply),
            _ => return Exit::Composed(Finish),
        }

        // Part F.
        let f = w.unit_ai_part_f(
            unit,
            &PartFInputs {
                options: w.research_settings.flags,
                rules_word: w.ai_state.scenario_flags.unwrap_or(0),
                turn: i32::from(w.turn),
                domain: self.f(0x144),
                own_distance: self.f(0x38),
                own: self.f(0x3c),
                role: self.f(0xe0),
                counter: self.f(0xf4),
                flags: self.rec.flags,
            },
        );
        self.take(&f.frame);
        match f.stop {
            "51b279" => return Exit::Composed(Apply),
            "51b274" => return self.partisan_rest(w, rules, enemy),
            _ => {}
        }

        if let Some(exit) = self.flight_dispatch(w, rules, t) {
            return exit;
        }

        if let Some(exit) = self.envoy(w, rules) {
            return exit;
        }

        // `0x510ee4`, the rest block's head.
        let head = w.rest_head(
            unit,
            &RestInputs {
                role: self.f(0xe0),
                nearest_dist: self.f(0x178),
                nearest_lm: self.f(0x100),
                type_role: rules.unit_role(t).unwrap_or(0) as i8,
                civ_city_count: cities_of(w, me),
                // Read for a founder only.
                leader_preset: (-1, -1),
            },
        );
        self.take(&head.frame);
        if self.f(0x150) != 0 {
            let u = &w.units[unit];
            plan_clear(
                w,
                &mut self.plans.notes,
                5,
                (i32::from(u.x), i32::from(u.y)),
                0,
            );
        }
        if head.founded {
            return Exit::FoundCity;
        }
        if let Some(exit) = self.site_search(w, rules, head.tile_value) {
            return exit;
        }
        if self.f(0x150) != 0 {
            let founding = w.rest_city_founder(
                unit,
                &crate::ai_rest::FounderInputs {
                    role5: true,
                    nearest_slot: self.f(0x84),
                    near_dist: self.f(0x178),
                    busy_city: self.f(0x158),
                    difficulty: w.difficulty,
                    rates: w.research.map(|research| research.acquired),
                },
            );
            self.take(&founding.frame);
            if founding.founded {
                return Exit::FoundCity;
            }
        }
        if let Some(exit) = self.paratrooper(w, rules, t) {
            return exit;
        }
        self.partisan_rest(w, rules, enemy)
    }

    /// `0x5110d3`: a village or a good city site beside the unit.
    fn site_search(&mut self, w: &mut WorldState, rules: &Rules, value: i32) -> Option<Exit> {
        let landmass = self.f(0xfc);
        let village = village_beside(w, rules, self.unit, landmass);
        let out = w.rest_site_search(
            rules,
            self.unit,
            &SiteInputs {
                role: self.f(0xe0),
                role5: self.f(0x150) != 0,
                type_role5: self.f(0x154) != 0,
                busy: self.f(0x128),
                head_value: value,
                nearest_slot: self.f(0x84),
                near_dist: self.f(0x178),
                busy_city: self.f(0x158),
                unit_lm: landmass,
                counter: self.wait as i8,
                land_count: w.ai_state.city_landmasses[self.me][landmass as usize & 0xff],
                hut: village.is_some(),
            },
        );
        self.take(&out.frame);
        self.rec.mission = out.orders_byte.unwrap_or(self.rec.mission);
        if out.counter_inc {
            self.wait = self.wait.wrapping_add(1);
        }
        if out.founded {
            return Some(Exit::FoundCity);
        }
        if out.stop == "51b215" {
            return Some(Exit::Composed(Entry::Apply));
        }
        if let Some((x, y)) = out.goto {
            self.rec.goto = (x as i16, y as i16);
        }
        if out.stop == "51b21f" {
            // The kernel has one answer for all tiles and stops at the first it may enter; the original
            // asks each tile (`0x57093f`). The direction is the village's. The locals written
            // meanwhile are not read again: the direction is applied at once.
            self.set(0xc4, village.map_or(8, |j| j as i32));
            return Some(Exit::Composed(Entry::Apply));
        }
        if out.plan_write {
            let u = &w.units[self.unit];
            let (dx, dy) = SITE_RING[self.f(0xc4) as usize % SITE_RING.len()];
            let at = (
                w.wrap_x(i32::from(u.x) + i32::from(dx)),
                i32::from(u.y) + i32::from(dy),
            );
            plan_note(&mut self.plans.notes, at, 0, 5, 2);
        }
        None
    }

    /// `0x5115e7`: a paratrooper drops, waits in its city, goes home or holds its fortress (static but
    /// for the drop's target).
    fn paratrooper(&mut self, w: &mut WorldState, rules: &Rules, t: usize) -> Option<Exit> {
        if rules.unit_flags(t).unwrap_or(0) & FLAG_PARATROOPER == 0 {
            return None;
        }
        let u = &w.units[self.unit];
        let at = (i32::from(u.x), i32::from(u.y));
        if self.f(0x38) == 0 {
            if let Some(to) = w.ai_paradrop_target(rules, self.unit) {
                return Some(Exit::Drop(to));
            }
            if u.orders == GOTO {
                return None;
            }
            self.set(0x8c, 1);
            return Some(Exit::Composed(Entry::Walk));
        }
        let nearest = self.f(0x84);
        if self.f(0x3c) == nearest
            && self.f(0xfc) == self.f(0x54)
            && !w.neighbour_foreign(at, self.me).0
        {
            let home = city_tile(w, nearest);
            self.go_to(w, 0x63, home);
            return Some(Exit::Composed(Entry::Finish));
        }
        if self.f(0xb8) != 0 && w.stack_sum(rules, self.unit as i32, 2) == 1 {
            self.rec.mission = 0x46;
            self.set(0xc4, 8);
            return Some(Exit::Composed(Entry::Finish));
        }
        None
    }

    /// `0x511bc6..0x512067`: Partisans' rest, the foreign claim, the gates.
    fn partisan_rest(&mut self, w: &mut WorldState, rules: &Rules, enemy: i32) -> Exit {
        let rest = w.rest_partisan_gate(
            self.unit,
            &PartisanInputs {
                type_seed: self.f(0x104),
                rec_a: i32::from(self.rec.spent),
                busy_city: self.f(0x158),
                fort: self.f(0xb8),
                near_slot: self.f(0x84),
                own_near: self.f(0x3c),
                counter: i32::from(w.units[self.unit].work),
                landmass: self.f(0xfc),
                city_count: w.cities.len() as i32,
            },
        );
        self.take(&rest.frame);
        w.units[self.unit].work = rest.counter_after as u8;
        let unit = &w.units[self.unit];
        let claim = w.tile_claim(i32::from(unit.x), i32::from(unit.y));
        let claim = w.rest_claim_exception(
            self.unit,
            &ClaimInputs {
                fort: self.f(0xb8),
                own_dist: self.f(0x38),
                pair_counter: i32::from(self.plans.pair[claim as usize & 7]),
            },
        );
        self.take(&claim.frame);
        if claim.stop == "511f4c" {
            let gates = w.rest_block_gates(
                rules,
                self.unit,
                &GateInputs {
                    settle: self.f(0xe0),
                    busy_city: self.f(0x158),
                },
            );
            self.take(&gates.frame);
            self.rec.mission = gates.hold_write.unwrap_or(self.rec.mission);
            if gates.stop != "512067" {
                return Exit::Composed(Entry::Walk);
            }
        }
        self.garrison(w, rules, enemy)
    }

    /// `0x512067..0x517c24`: garrison and healing, pillage, Partisans, the site look.
    fn garrison(&mut self, w: &mut WorldState, rules: &Rules, enemy: i32) -> Exit {
        let heal = w.rest_heal_defence(
            rules,
            self.unit,
            &HealInputs {
                own_dist: self.f(0x38),
                role: self.f(0xe0),
                own_slot: self.f(0x3c),
                counter: self.f(0xf4),
                type_role5: self.f(0x154),
                flag44: self.f(0x44),
                flag8c: self.f(0x8c),
                flag12c: self.f(0x12c),
                word6: self.rec.flags & FORTIFY,
                civ_city_count: cities_of(w, self.me),
                enemy,
            },
        );
        self.take(&heal.frame);
        self.rec.mission = heal.mission_write.unwrap_or(self.rec.mission);
        for note in &heal.notes {
            let n: Vec<i32> = note.split(':').filter_map(|v| v.parse().ok()).collect();
            if let &[civ, x, y, kind, value, map] = n.as_slice() {
                let left: Vec<i32> = w.units.iter().map(|u| u.moves_left as i32).collect();
                let notes = &mut self.tables.notes;
                // Kind 1: a note alone, no unit is sent.
                w.ai_note(rules, notes, civ, (x, y), kind, value, map, civ, &left);
            }
        }
        match heal.stop {
            "5125a8" => {}
            "51b1de" => return Exit::Composed(Entry::Apply),
            _ => return Exit::Composed(Entry::Walk),
        }

        self.sea_then_rest(w, rules)
    }

    fn sea_then_rest(&mut self, w: &mut WorldState, rules: &Rules) -> Exit {
        if self.f(0x144) == 2 {
            if let Some(exit) = self.naval(w, rules) {
                return exit;
            }
        }
        // `0x515af3`.
        let pillage = w.ai_pillage_block_2(
            rules,
            &AiPillageFrame {
                unit: self.unit,
                civ: self.me as u8,
                city: self.f(0x84),
                tile: (self.f(0xd0), self.f(0xe4)),
                landmass: self.f(0xfc) as usize & 0xff,
                unit_type: self.f(0x104),
                busy: self.f(0x128) != 0,
                distance: self.f(0x178),
            },
        );
        if pillage == AiPillage::Pillage {
            return Exit::Pillage;
        }

        // `0x515d07` and `0x515f49`, for Partisans alone.
        if self.f(0x104) == i32::from(PARTISANS) {
            let visible = (0..w.units.len())
                .filter(|&i| w.units[i].id != 0)
                .map(|i| (i, self.noticed(rules, w, i)))
                .collect();
            let hunt = w.ferry_partisan_scan(
                rules,
                self.unit,
                &HuntInputs {
                    type_id: self.f(0x104),
                    landmass: self.f(0xfc),
                    found: self.f(0xa0),
                    unit_count: w.units.len() as i32,
                    // Who is on another map is further than the three steps it looks.
                    other_map: Vec::new(),
                    visible,
                },
            );
            self.take(&hunt.frame);
            if let Some(&at) = hunt.goto_calls.last() {
                self.go_to(w, 0x50, at);
            }
            if hunt.stop == "51b1b6" {
                return Exit::Composed(Entry::Walk);
            }
            let step = w.ferry_partisan_step(
                rules,
                self.unit,
                &PartisanStepInputs {
                    type_id: self.f(0x104),
                    city: self.f(0x134),
                    landing: self.bytes.landing,
                },
            );
            self.take(&step.frame);
            self.rec.mission = step.mission_write.unwrap_or(self.rec.mission);
            if step.stop == "51b1b1" {
                return Exit::Composed(Entry::Apply);
            }
        }

        // `0x5161da`: a defender marks a site for a fortress.
        let look = w.settler_site(
            rules,
            self.unit,
            &SettlerSiteInputs {
                f154: self.f(0x154),
                role: self.f(0xe0),
                own_dist: self.f(0x38),
                own_slot: self.f(0x3c),
                nearest: self.f(0x84),
                b8: self.f(0xb8),
                map: self.f(0x10c),
                landing: self.bytes.landing,
                ai_slots: self.tables.notes.to_vec(),
            },
        );
        self.take(&look.frame);
        if let Some((_, x, y, map, kind, value)) = look.plan {
            plan_note(&mut self.plans.notes, (x, y), map, kind, value);
        }
        // `0x51696c`: only for a type that stands on any terrain.
        let aboard = w.settler_found_aboard(rules, self.unit, self.bytes.landing);
        self.rec.mission = aboard.mission_write.unwrap_or(self.rec.mission);
        if aboard.stop == "51b175" {
            return Exit::Composed(Entry::Finish);
        }
        if let Some(exit) = self.another_map(w, rules) {
            return exit;
        }
        if self.f(0x154) != 0 {
            return self.settler_work(w, rules);
        }
        Exit::Composed(Entry::SettlerCity)
    }

    /// The block `0x516a6e..0x516d97` ([`crate::ai_map_way`]), where there are maps to go to.
    fn another_map(&mut self, w: &mut WorldState, rules: &Rules) -> Option<Exit> {
        if w.map.maps() < 2 {
            return None;
        }
        let asks = crate::crossing::Asks {
            going: w.units[self.unit].orders == GOTO,
            goal: (self.rec.goto, self.sent_on),
            expands: usize::try_from(self.f(0xfc))
                .ok()
                .and_then(|land| self.tables.policy.get(land))
                == Some(&crate::strategy_tables::EXPAND),
        };
        match w.computer_way(rules, self.unit, &asks) {
            Step::On => None,
            Step::Crosses(to) => Some(Exit::Cross(Crossing { to, passes: false })),
            Step::Passes(to) => Some(Exit::Cross(Crossing { to, passes: true })),
            Step::Sent(x, y) => {
                let map = map_of(w.units[self.unit].y);
                let at = (x.into(), row_on(map, y as u16).into());
                self.go_to(w, TO_A_TRANSPORTER, at);
                self.sent_on = map as i16;
                Some(Exit::Composed(Entry::Finish))
            }
        }
    }

    /// The role-5 worker on the surface, from the empty map-link table to city work.
    fn settler_work(&mut self, w: &mut WorldState, rules: &Rules) -> Exit {
        use crate::ai_ferry::settler::{SettlerAskInputs, SettlerDestInputs, SettlerJobInputs};

        let job = w.settler_job_gate(
            self.unit,
            &SettlerJobInputs {
                type_mask: 0xf,
                map: 0,
                own_dist: self.f(0x38),
                own_slot: self.f(0x3c),
                nearest: self.f(0x84),
                landing: self.bytes.landing,
            },
        );
        self.take(&job.frame);
        if w.map.maps() > 1 {
            let u = &w.units[self.unit];
            let ground = w.map.stored_index(u.x, u.y).map(|i| w.map.ground(i));
            let asks = crate::crossing::Founds {
                distance: self.f(0x38),
                own: self.f(0x3c) == self.f(0x84),
                closed: ground.is_some_and(|g| crate::terrain_work::impassable(rules, g)),
            };
            if w.computer_builds(rules, self.unit, asks) {
                let orders = Some(crate::terrain_work::TRANSPORTER);
                self.apply_settler_work_orders(w, orders, Some(BUILDING.into()));
                return Exit::Composed(Entry::Finish);
            }
        }
        let ask = w.settler_ask(
            rules,
            self.unit,
            &SettlerAskInputs {
                role: self.f(0xe0),
                f154: self.f(0x154),
                f128: self.f(0x128),
                b0: self.f(0xb0),
                landing: self.bytes.landing,
                goto: (i32::from(self.rec.goto.0), i32::from(self.rec.goto.1)),
            },
        );
        self.take(&ask.frame);
        if let Some((civ, x, y)) = ask.note {
            w.ai_note(
                rules,
                &mut self.tables.notes,
                civ,
                (x, y),
                1,
                2,
                0,
                civ,
                &[],
            );
        }
        if let Some((_, x, y)) = ask.request {
            plan_clear(w, &mut self.plans.notes, 0x15, (x, y), 0);
        }
        self.apply_settler_work_orders(w, ask.orders_write, ask.mission_write);
        match ask.stop {
            "51b15c" => return Exit::Composed(Entry::Finish),
            "517352" => {}
            _ => return Exit::Composed(Entry::SettlerCity),
        }

        let mut inputs = SettlerDestInputs {
            f0: self.f(0xf0),
            f150: self.f(0x150),
            own_dist: self.f(0x38),
            own_slot: self.f(0x3c),
            f7c: self.f(0x7c),
            f4: self.f(0xf4),
            map: 0,
            uflags: i32::from(self.rec.flags),
            seed: self.bytes.seed,
            civ_byte: i32::from(w.governments[self.me]),
            terrain: self.bytes.work.clone(),
            landing: self.bytes.landing,
            ai_slots: self.tables.notes.to_vec(),
            landmass: self.f(0xfc),
            role: self.f(0xe0),
            f128: self.f(0x128),
            b0: self.f(0xb0),
            f158: self.f(0x158),
            civ_word: i32::from(w.ai_state.leader_ids[self.me]),
            rotation: i32::from(w.turn),
            city_table: self.bytes.expansion,
            lm_words: self.bytes.fertile_land,
            counts: w.ai_state.city_landmasses,
        };
        let destination = w.settler_dest(rules, self.unit, &inputs);
        self.take(&destination.frame);
        self.apply_settler_work_orders(w, destination.orders_write, destination.mission_write);
        match destination.stop {
            "51b14d" => return Exit::Composed(Entry::SettlerCity),
            "5177f4" => {}
            _ => return Exit::Composed(Entry::Finish),
        }
        inputs.f0 = self.f(0xf0);
        let site = w.settler_work_site(rules, self.unit, &inputs);
        self.take(&site.frame);
        self.apply_settler_work_orders(w, site.orders_write, site.mission_write);
        Exit::Composed(match site.stop {
            "51b12a" => Entry::Apply,
            "517c24" => Entry::SettlerCity,
            _ => Entry::Finish,
        })
    }

    fn apply_settler_work_orders(
        &mut self,
        w: &mut WorldState,
        orders: Option<u8>,
        mission: Option<i32>,
    ) {
        if let Some(orders) = orders {
            w.units[self.unit].orders = orders;
        }
        if let Some(mission) = mission {
            self.rec.mission = mission as u8;
        }
    }
}

/// The tile of a city slot.
fn city_tile(w: &WorldState, slot: i32) -> (i32, i32) {
    usize::try_from(slot)
        .ok()
        .and_then(|s| w.cities.get(s))
        .map_or((-1, -1), |c| (i32::from(c.x), i32::from(c.y)))
}

/// The word `0x5f6910` of a civ: its cities.
fn cities_of(w: &WorldState, civ: usize) -> i32 {
    w.cities
        .iter()
        .filter(|c| c.city_id != 0 && usize::from(c.owner & 0x0f) == civ)
        .count() as i32
}

/// The first of the eight neighbours, in the original's order, that `unit` may enter on its landmass
/// and that holds a village: the tests of [`WorldState::rest_site_search`] with `0x57093f` asked per tile.
pub(crate) fn village_beside(
    w: &WorldState,
    rules: &Rules,
    unit: usize,
    landmass: i32,
) -> Option<usize> {
    let u = &w.units[unit];
    let sites = SiteMap::of_the_ai(w, rules);
    let anywhere = rules.unit_advanced_flags(usize::from(u.type_id)) & 0x10 != 0;
    (0..8).find(|&j| {
        let (dx, dy) = SITE_RING[j];
        let x = w.wrap_x(i32::from(u.x) + i32::from(dx));
        let y = i32::from(u.y) + i32::from(dy);
        sites.inside(x, y)
            && !sites.is_ocean(x, y, 0)
            && (anywhere || !sites.site_c(x, y, 0))
            && sites.landmass(x, y, 0) as i32 == landmass
            && sites.hut(x, y, 0)
    })
}

/// The orders a refused step leaves (`0x550e90`, `0x550f21`).
pub(super) fn refused_orders(flags: u16) -> u8 {
    if flags & FORTIFY != 0 {
        FORTIFIED
    } else {
        NONE
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::native_ai::tests::{config, rules};
    use crate::player::Game;

    /// A ship's second look round reads the locals nothing has written, like its first: a game of the Roman Civil
    /// Wars came to it (seed 7, turn 78), and the ship lost its movement.
    #[test]
    fn a_second_walk_keeps_the_first_locals() {
        let frame = UnitAiFrame::new(locals_on_to_the_sea(BTreeMap::from([(0x60, 5), (0x34, 7)])));
        assert_eq!(
            [0xa8, 0x60, 0x34].map(|off| frame.get(off)),
            [Some(0), Some(5), Some(7)]
        );
    }

    #[test]
    fn settler_whole_founding_uses_the_native_callback_beside_a_city() {
        let rules = rules();
        let mut world = Game::generated(config(1), rules.clone()).unwrap().world;
        let u = &world.units[0];
        let (civ, id, x, y) = (u.owner, u.id, u.x, u.y);
        world.begin_native_units(&rules, civ);
        let (nx, ny) = world.offset_tile(x, y, 1, -1).unwrap();
        let neighbour = world.create_city(&rules, civ, nx, ny).unwrap();
        let neighbour_id = world.cities[neighbour].city_id;
        assert_eq!(
            world.found_city_problem(&rules, 0),
            Some("too close to a city")
        );

        world.apply_settler_effect(&rules, civ, 0, id, SettlerEffect::FoundCity);
        assert_eq!(world.units[0].id, 0);
        assert_eq!(world.cities[neighbour].city_id, neighbour_id);
        let founded = world.original_city_at(x, y).unwrap();
        assert_eq!(
            (world.cities[founded].owner, world.cities[founded].size),
            (u16::from(civ), 1)
        );
        assert_eq!(world.native_ai.as_ref().unwrap().tally.settler_foundings, 1);
    }

    #[test]
    fn settler_whole_declines_stale_join_effect() {
        let rules = rules();
        let mut world = Game::generated(config(1), rules.clone()).unwrap().world;
        let u = &world.units[0];
        let (civ, id, x, y) = (u.owner, u.id, u.x, u.y);
        world.begin_native_units(&rules, civ);
        let city = world.create_city(&rules, civ, x, y).unwrap();

        for (expected_unit, requested_size) in [(id, 3), (id + 1, 2)] {
            world.apply_settler_effect(
                &rules,
                civ,
                0,
                expected_unit,
                SettlerEffect::JoinCity(CityJoin {
                    city,
                    size: requested_size,
                }),
            );
            assert_eq!(world.cities[city].size, 1);
            assert_eq!(world.units[0].id, id);
        }
    }
}
