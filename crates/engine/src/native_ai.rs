//! The original's unit AI as an opponent policy, `original-units-1` (#117, decision 0010, slice E1).
//!
//! Research and production stay `builtin-1`'s. The land fighters and defenders (type roles 0 and 1)
//! are run by the ported unit AI `0x50ee31` through its dispatcher `0x51b2bf` and the computer
//! civ's unit loop `0x51b414`; every other kind keeps `builtin-1`'s orders.
//!
//! * **The loop is an order.** [`OriginalUnits`] answers [`Order::UnitAi`] until the engine says it is
//!   done. Each such order runs one visit: the loop's next unit and all its dispatcher runs
//!   (`run`). The order log gets one line a visit and replays without the player.
//! * **The state is in the world**, [`crate::WorldState::native_ai`], created by the first such order. It
//!   joins the checksum only when it exists, so games without this policy keep their fingerprints.
//! * **The unit AI decides, the ordinary orders act.** Its steps, attacks, captures, drops and pillages go
//!   through [`crate::WorldState::apply_order`] (`step`).
//! * **It sees the whole world**, as the original's does (owner, 2026-12-24; decision 0003 as amended).
//!   What it reads stays here: an order's result names the visited unit and nothing else, and no
//!   observation reads this block.
//!
//! # Native, and engine policy
//!
//! Native, by the kernels' own replays: every decision block, the odds, the finder and the step rules. Static
//! (read in the disassembly, not replayed): the glue between the blocks up to `0x517c24`, the loop's and the
//! dispatcher's calls, the arrival rule. **Engine policy:**
//!
//! * the tables hold a new civ's starting values until the strategy pass is ported ([`strategy_pass`]);
//! * the byte `+0x0b` (who has noticed the unit) is answered by the engine's own sight rule;
//! * the draws come from a generator of this block's own, so they never move the battle stream;
//! * the capture of a lone stack (`0x4a7eb3`), the senate and the water bodies are not ported: the first is
//!   counted and not done, the others are not reached by the kinds covered;
//! * a frame local that was never written ends the visit and spends the unit. The campaigns require none.

mod frame;
mod run;
mod step;

use crate::ai::BuiltInAi;
use crate::ai_ferry::AiSlot;
use crate::events::EventEngine;
use crate::player::{Observation, Order, OrderResult, Player};
use crate::rng::{GameRng, OrigRng};
use crate::WorldState;
use tot_kit::Rules;

/// Word `+6`: the unit reached its go-to.
pub const ARRIVED: u16 = 0x80;
/// Word `+6`: the unit is to stand fortified (`0x550f21`, the finishing block); the strategy pass sets it.
pub const FORTIFY: u16 = 0x100;
/// Notes a civ holds: AI notes `0x5f73b2` and plan notes `0x5f7532`.
const AI_NOTES: usize = 48;
const PLAN_NOTES: usize = 16;

/// The words of a unit record the engine does not otherwise keep. An entry belongs to the unit with
/// its `id`; a slot used again starts anew.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UnitMemory {
    pub id: u32,
    /// Bits `0x8`, `0x80`, `0x100` and `0x200` of word `+6`.
    pub flags: u16,
    /// Byte `+0x0d`: the direction of the last step, `0xff` for none.
    pub step: u8,
    /// Byte `+0x0e`: the mission.
    pub mission: u8,
    /// Byte `+0x10`: refusals in a row; 0 again at each turn's start (`0x47023e`).
    pub wait: u8,
}

impl UnitMemory {
    /// What unit creation writes (`0x56a4d5..0x56a5a2`).
    pub fn new(id: u32) -> Self {
        UnitMemory {
            id,
            flags: 0,
            step: 0xff,
            mission: 0x58,
            wait: 0,
        }
    }
}

/// A civ's tables of the unit AI and the strategy pass, by the original's addresses (civ record
/// stride 3348).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CivTables {
    /// `0x5f7270`: the policy of each landmass.
    pub policy: [u8; 256],
    /// `0x5f7070` and `0x5f6f70`, per landmass.
    pub b7070: [u8; 256],
    pub b6f70: [u8; 256],
    /// `0x5f6a70` and `0x5f6c70`, per landmass.
    pub wants: [i16; 256],
    pub fears: [i16; 256],
    /// `0x5f73b2` and `0x5f7532`.
    pub ai_notes: Vec<AiSlot>,
    pub plan_notes: Vec<AiSlot>,
    /// `0x5f6916` and `0x5f6918`.
    pub w6916: i16,
    pub w6918: i16,
    /// `0x5f68bf`: wonders per group.
    pub wonders: [u8; 4],
    /// `0x5f6980`, `0x5f69d0` and `0x5f6a20`: counts per unit type.
    pub type_counts: [[u8; 80]; 3],
    /// `0x5f68f0`: the pair counters towards the other civs.
    pub pair: [i8; 8],
    /// `0x5f7380`: turn stamps.
    pub stamps: [i16; 8],
}

impl Default for CivTables {
    /// What the new-civ initializer writes (`0x488499`, native: [`crate::new_civ`]): policy 5
    /// everywhere, no notes, counters 0, stamps -1.
    fn default() -> Self {
        let empty = AiSlot {
            x: 0,
            y: 0,
            map: 0,
            kind: -1,
            value: 0,
        };
        CivTables {
            policy: [5; 256],
            b7070: [0; 256],
            b6f70: [0; 256],
            wants: [0; 256],
            fears: [0; 256],
            ai_notes: vec![empty; AI_NOTES],
            plan_notes: vec![empty; PLAN_NOTES],
            w6916: 0,
            w6918: 0,
            wonders: [0; 4],
            type_counts: [[0; 80]; 3],
            pair: [0; 8],
            stamps: [-1; 8],
        }
    }
}

/// What the runs did, for reports and tests. Not state: play does not read it and the checksum
/// leaves it out.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Tally {
    /// Visits, and dispatcher runs in them.
    pub visits: u64,
    pub runs: u64,
    /// Visits ended by the run count (`0x14`).
    pub cut_offs: u64,
    /// Reads of a frame local nothing had written, and the last one's offset.
    pub missing: u64,
    pub last_missing: u32,
    /// Exits to code that is not ported: the ship section, asked for by a kind not covered.
    pub off_the_map: u64,
    /// Steps taken, attacks made, cities entered, steps refused.
    pub steps: u64,
    pub attacks: u64,
    pub captures: u64,
    pub refused: u64,
    pub pillages: u64,
    pub drops: u64,
    /// Calls of the capture of a lone stack `0x4a7eb3`, which is not ported.
    pub lone_stacks: u64,
}

/// Where the civ's unit loop stands.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Cursor {
    turn: i16,
    civ: u8,
    /// 0 and 1; 2 when the loop is done.
    pass: u8,
    /// The next slot to look at, going down.
    slot: i32,
}

/// The state of the original's unit AI ([`crate::WorldState::native_ai`]).
#[derive(Debug, Clone)]
pub struct NativeAi {
    /// The civs it runs, one bit each.
    pub civs: u8,
    cursor: Cursor,
    pub(crate) units: Vec<UnitMemory>,
    /// One per civ, 0 for the barbarians (unused).
    pub(crate) tables: Vec<CivTables>,
    /// Who held each civ slot when it last ran ([`WorldState::tribe_mark`]) and on which turn.
    tribes: [(u64, i16); 8],
    rng: OrigRng,
    pub tally: Tally,
}

impl NativeAi {
    fn new(seed: u32) -> Self {
        NativeAi {
            civs: 0,
            cursor: Cursor {
                turn: i16::MIN,
                civ: 0,
                pass: 2,
                slot: -1,
            },
            units: Vec::new(),
            tables: vec![CivTables::default(); 8],
            tribes: [(0, i16::MIN); 8],
            // Its own stream: another start than the world's generators.
            rng: OrigRng::new(seed ^ 0x0055_4aa0),
            tally: Tally::default(),
        }
    }

    /// The memory of the unit `id` in `slot`, begun anew when the slot held another unit.
    pub(crate) fn memory(&mut self, slot: usize, id: u32) -> &mut UnitMemory {
        if self.units.len() <= slot {
            self.units.resize(slot + 1, UnitMemory::new(0));
        }
        let memory = &mut self.units[slot];
        if memory.id != id {
            *memory = UnitMemory::new(id);
        }
        memory
    }

    /// Everything play depends on, in a fixed order, for the checksum: this block, and the fields of
    /// these civs' units that the checksum's unit lines leave out.
    pub(crate) fn digest(&self, world: &WorldState) -> Vec<u8> {
        let mut out = Vec::with_capacity(8 * 2400 + 24 * world.units.len());
        let c = self.cursor;
        out.extend([self.civs, c.civ, c.pass]);
        out.extend(c.turn.to_le_bytes());
        out.extend(c.slot.to_le_bytes());
        out.extend(self.rng.state().to_le_bytes());
        for (mark, turn) in self.tribes {
            out.extend(mark.to_le_bytes());
            out.extend(turn.to_le_bytes());
        }
        for (civ, t) in self.tables.iter().enumerate() {
            if self.civs >> civ & 1 == 0 {
                continue;
            }
            out.extend(t.policy);
            out.extend(t.b7070);
            out.extend(t.b6f70);
            for w in t.wants.iter().chain(&t.fears).chain(&t.stamps) {
                out.extend(w.to_le_bytes());
            }
            for n in t.ai_notes.iter().chain(&t.plan_notes) {
                for w in [n.x, n.y, n.map] {
                    out.extend(w.to_le_bytes());
                }
                out.extend([n.kind as u8, n.value as u8]);
            }
            out.extend(t.w6916.to_le_bytes());
            out.extend(t.w6918.to_le_bytes());
            out.extend(t.wonders);
            out.extend(t.type_counts.iter().flatten());
            out.extend(t.pair.map(|v| v as u8));
        }
        for (slot, u) in world.units.iter().enumerate() {
            if u.id == 0 || self.civs >> (u.owner & 7) & 1 == 0 {
                continue;
            }
            let m = match self.units.get(slot) {
                Some(m) if m.id == u.id => *m,
                _ => UnitMemory::new(u.id),
            };
            out.extend((slot as u32).to_le_bytes());
            out.extend(m.flags.to_le_bytes());
            out.extend([m.step, m.mission, m.wait, u.work]);
            out.extend([u8::from(u.moved), u8::from(u.paradropped)]);
            let (x, y) = u.goto.unwrap_or((u16::MAX, u16::MAX));
            for w in [x, y, u.carrier.unwrap_or(u16::MAX)] {
                out.extend(w.to_le_bytes());
            }
        }
        out
    }
}

/// The original's turn-start strategy pass `0x505df1`, which writes most of [`CivTables`] and the
/// units' missions. **Not ported yet**: the tables keep a new civ's starting values. This is the one
/// place for the calls of slices E3 (the tables) and E5 (the missions); it runs once in a civ's turn,
/// after its research and production and before its units, as the original does
/// (`0x4725c8` calls `0x505df1`, then `0x51b414`).
fn strategy_pass(_world: &mut WorldState, _rules: &Rules, _civ: u8) {}

impl WorldState {
    /// Whether the original's unit AI runs units of this type: land fighters and defenders (roles 0
    /// and 1) that carry nothing and are no missile (attack below `0x63`, `0x50fe30`).
    pub(crate) fn native_kind(rules: &Rules, type_id: u8) -> bool {
        let t = usize::from(type_id);
        rules.unit_domain(t) == Some(0)
            && rules.unit_role(t).is_some_and(|role| role <= 1)
            && rules.unit_hold(t).unwrap_or(0) == 0
            && rules.unit_attack(t).unwrap_or(0) < 0x63
    }

    /// Whether the unit in `slot` is the original's unit AI's: its dispatcher carries out the
    /// standing orders, so the turn-start order pass leaves them alone.
    pub(crate) fn runs_natively(&self, rules: &Rules, slot: usize) -> bool {
        let u = &self.units[slot];
        self.native_ai
            .as_ref()
            .is_some_and(|ai| ai.civs >> (u.owner & 7) & 1 != 0)
            && Self::native_kind(rules, u.type_id)
    }

    /// Who holds a civ slot: its names and leader. A tribe restarted in the slot changes it, except in a
    /// game whose civs are only numbered.
    fn tribe_mark(&self, civ: u8) -> u64 {
        let mut text = self.civ_name(civ);
        for names in self.civs.iter().filter(|c| c.id == civ) {
            text.push_str(&names.names.join("\x1f"));
        }
        text.push_str(&self.ai_state.leader_ids[usize::from(civ)].to_string());
        crate::player::fnv64(text.as_bytes())
    }

    /// The start of the civ's unit loop in this turn: a new tribe's tables are reset, the refusal
    /// counters are 0 again (`0x47023e`), the strategy pass runs, the loop stands before the last slot.
    fn begin_native_units(&mut self, rules: &Rules, civ: u8) {
        let (turn, mark) = (self.turn, self.tribe_mark(civ));
        let own: Vec<(usize, u32)> = self
            .units
            .iter()
            .enumerate()
            .filter(|(_, u)| u.id != 0 && u.owner == civ)
            .map(|(i, u)| (i, u.id))
            .collect();
        let seed = self.rng_seed as u32;
        let last = self.units.len() as i32 - 1;
        let ai = self
            .native_ai
            .get_or_insert_with(|| Box::new(NativeAi::new(seed)));
        let c = usize::from(civ);
        // A living civ runs every turn: a missed one means the slot was dead in between.
        let (held_by, ran) = ai.tribes[c];
        if held_by != mark || turn.wrapping_sub(ran) > 1 {
            ai.tables[c] = CivTables::default();
            for t in &mut ai.tables {
                (t.pair[c], t.stamps[c]) = (0, -1);
            }
        }
        ai.tribes[c] = (mark, turn);
        ai.civs |= 1 << civ;
        for (slot, id) in own {
            ai.memory(slot, id).wait = 0;
        }
        ai.cursor = Cursor {
            turn,
            civ,
            pass: 0,
            slot: last,
        };
        strategy_pass(self, rules, civ);
    }

    /// Carry out [`Order::UnitAi`] for `civ`: the next visit of its unit loop `0x51b414`.
    pub(crate) fn run_unit_ai(
        &mut self,
        rules: &Rules,
        events: Option<&mut EventEngine>,
        civ: u8,
    ) -> OrderResult {
        if !(1..8).contains(&civ) || self.is_human(civ) {
            return OrderResult::Rejected("only a computer civilization's units run by themselves");
        }
        if !supported(rules) {
            return OrderResult::Rejected(ROAD_MULTIPLIER);
        }
        let begun = self
            .native_ai
            .as_ref()
            .is_some_and(|ai| (ai.cursor.turn, ai.cursor.civ) == (self.turn, civ));
        if !begun {
            self.begin_native_units(rules, civ);
        }
        match self.next_native_unit(rules, civ) {
            None => OrderResult::UnitAiDone,
            Some(unit) => {
                let fought = self.visit_unit(rules, events, civ, unit);
                OrderResult::UnitAi { unit, fought }
            }
        }
    }

    /// The next unit the loop runs: two passes over the slots from the highest down (`0x51b414`).
    fn next_native_unit(&mut self, rules: &Rules, civ: u8) -> Option<usize> {
        let last = self.units.len() as i32 - 1;
        let mut at = self.native_ai.as_ref()?.cursor;
        let mut found = None;
        while found.is_none() && at.pass < 2 {
            if at.slot < 0 {
                at.pass += 1;
                at.slot = last;
                continue;
            }
            let slot = at.slot as usize;
            at.slot -= 1;
            if self
                .units
                .get(slot)
                .is_some_and(|u| u.owner == civ && Self::native_kind(rules, u.type_id))
                && self.can_act(slot)
            {
                found = Some(slot);
            }
        }
        self.native_ai.as_mut()?.cursor = at;
        found
    }

    /// `0x56ca80`: the unit lives, is on the map, is not asleep (orders 3) and has moves left.
    fn can_act(&self, slot: usize) -> bool {
        self.units.get(slot).is_some_and(|u| {
            u.id != 0
                && self.map.stored_index(u.x, u.y).is_some()
                && u.orders != crate::unit_orders::SENTRY
                && u.moves_left != 0
        })
    }
}

/// Why other Rules are refused.
pub(crate) const ROAD_MULTIPLIER: &str =
    "original-units-1 needs Rules with a road multiplier of 3 (@COSMIC row 1)";

/// Whether the policy plays under these Rules: the original counts movement in road steps and the
/// engine in thirds, which agree for a road multiplier of 3.
pub(crate) fn supported(rules: &Rules) -> bool {
    rules.road_multiplier().unwrap_or(3) == 3
}

/// The player of the policy `original-units-1`: `builtin-1` for research, production and the kinds
/// the original's unit AI does not run here, [`Order::UnitAi`] for the rest.
pub struct OriginalUnits {
    inner: Box<dyn Player>,
    /// The types whose units are not `inner`'s to order.
    native: Vec<bool>,
    turn: i16,
    stage: Stage,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Stage {
    /// Research and production.
    Civ,
    /// The unit loop runs, one order a visit.
    Units,
    /// The kinds not covered.
    Rest,
}

impl OriginalUnits {
    pub const POLICY: &'static str = "original-units-1";

    pub fn new(rules: &Rules, seed: u64, civ: u8) -> Result<Self, String> {
        if !supported(rules) {
            return Err(ROAD_MULTIPLIER.into());
        }
        Ok(OriginalUnits {
            inner: Box::new(BuiltInAi::new(rules, seed, civ)?),
            native: (0..rules.unit_names().len())
                .map(|t| u8::try_from(t).is_ok_and(|t| WorldState::native_kind(rules, t)))
                .collect(),
            turn: i16::MIN,
            stage: Stage::Civ,
        })
    }

    /// The view for `inner`: units it must not order have no movement in it, which is how it knows
    /// them from those that wait for an order.
    fn masked(&self, obs: &Observation, all: bool) -> Observation {
        let mut view = obs.clone();
        for u in &mut view.units {
            let native = self.native.get(usize::from(u.type_id)) == Some(&true);
            if u.owner == view.civ && (all || native) {
                u.moves_left = 0;
            }
        }
        if matches!(
            view.last_result,
            Some(OrderResult::UnitAi { .. } | OrderResult::UnitAiDone)
        ) {
            view.last_result = None;
        }
        view
    }
}

impl Player for OriginalUnits {
    fn act(&mut self, obs: &Observation) -> Order {
        if self.turn != obs.turn {
            (self.turn, self.stage) = (obs.turn, Stage::Civ);
        }
        if self.stage == Stage::Civ {
            match self.inner.act(&self.masked(obs, true)) {
                Order::EndTurn => {
                    self.stage = Stage::Units;
                    return Order::UnitAi;
                }
                order => return order,
            }
        }
        // The loop's own orders are given in `blind`; any other answer than a visit ends it.
        self.stage = Stage::Rest;
        self.inner.act(&self.masked(obs, false))
    }

    fn blind(&mut self, last: Option<&OrderResult>) -> Option<Order> {
        (self.stage == Stage::Units && matches!(last, Some(OrderResult::UnitAi { .. })))
            .then_some(Order::UnitAi)
    }

    fn fresh(&self) -> Box<dyn Player> {
        Box::new(OriginalUnits {
            inner: self.inner.fresh(),
            native: self.native.clone(),
            turn: i16::MIN,
            stage: Stage::Civ,
        })
    }
}

#[cfg(test)]
mod tests;
