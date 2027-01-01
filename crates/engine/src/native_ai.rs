//! The original's unit AI as an opponent policy, `original-units-1` (#117, decision 0010, slice E1).
//!
//! Governments and rates are those of the city pass and the strategy pass (`civ_pass`), an advance is taken
//! up when science arrives ([`crate::WorldState::add_research`]), and the cities' production runs through
//! `production`. The units of [`WorldState::native_kind`] are run by the ported unit AI `0x50ee31` through
//! its dispatcher `0x51b2bf` and the computer civ's unit loop `0x51b414`. `builtin-1` orders what is left:
//! land units that carry others and kinds of unusual roles, of which the Rules of the game have none. In a new game
//! the land units of the roles 2 to 4 ([`EVERY_LAND_ROLE`]), those that carry others ([`LAND_CARRIERS`]) and ships of every role
//! ([`SHIPS_AS_ORIGINAL`]) are the original's too.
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
//! * what the strategy pass does for a person's civ, the barbarians and the kinds not covered, and which of its
//!   calls are counted and not done (`strategy`);
//! * the draws come from a generator of this block's own, so they never move the battle stream;
//! * the senate and the water bodies are not ported, and not reached by the kinds covered;
//! * a frame local that was never written ends the visit and spends the unit. The campaigns require none.

pub(crate) mod automated;
pub(crate) mod civ_pass;
mod frame;
pub(crate) mod lent;
mod mixed;
mod notes;
mod noticed;
pub mod parley;
mod production;
mod refresh;
mod relations;
mod run;
mod saved;
mod space;
mod step;
pub(crate) mod strategy;

#[cfg(test)]
pub(crate) use run::village_beside;
pub(crate) use saved::RESTARTS;
pub use saved::{scenario_blocker, seat_blocker};

use crate::ai::BuiltInAi;
use crate::ai_ferry::AiSlot;
use crate::events::EventEngine;
use crate::original_production::state::in_digest;
use crate::pathfinder::PathCache;
use crate::player::{Observation, Order, OrderResult, Player};
use crate::region::RegionCache;
use crate::rng::{GameRng, OrigRng};
use crate::strategy_tables::CivTables;
use crate::WorldState;
use tot_kit::Rules;

/// Word `+6`: the unit reached its go-to.
pub const ARRIVED: u16 = 0x80;
/// Word `+6`: the unit is to stand fortified (`0x550f21`, the finishing block); the strategy pass sets it.
pub const FORTIFY: u16 = 0x100;

/// The words of a unit record the engine does not otherwise keep. An entry belongs to the unit with
/// its `id`; a slot used again starts anew.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UnitMemory {
    pub id: u32,
    /// Bits `0x1`, `0x2`, `0x8`, `0x80`, `0x100` and `0x200` of word `+6`.
    pub flags: u16,
    /// Byte `+0x0d`: the direction of the last step, `0xff` for none.
    pub step: u8,
    /// Byte `+0x0e`: the mission.
    pub mission: u8,
    /// Byte `+0x10`: refusals in a row; 0 again at each turn's start (`0x47023e`).
    pub wait: u8,
    /// Byte `+0x0b`: the civs that have noticed it ([`noticed`]).
    pub noticed: u8,
    /// Word `+0x18`, the map of a Go To: written only when a unit is sent to a transporter (`0x516d85`), -1 before.
    pub sent_on: i16,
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
            noticed: 0,
            sent_on: -1,
        }
    }
}

/// What the unit AI keeps for a civ besides the strategy pass's own tables
/// ([`crate::strategy_tables::CivTables`]).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CivPlans {
    /// `0x5f7532`: the plan notes.
    pub notes: [AiSlot; 16],
    /// `0x5f68f0`: the pair counters towards the other civs.
    pub pair: [i8; 8],
    /// `0x5f7380`: turn stamps.
    pub stamps: [i16; 8],
}

impl Default for CivPlans {
    /// What the new-civ initializer writes (`0x488499`, native: [`crate::new_civ`]).
    fn default() -> Self {
        let empty = AiSlot {
            x: 0,
            y: 0,
            map: 0,
            kind: -1,
            value: 0,
        };
        CivPlans {
            notes: [empty; 16],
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
    /// Won attacks that emptied a city and called up the units near by (`0x540f35`).
    pub call_ups: u64,
    /// Steps taken, attacks made, cities entered, steps refused.
    pub steps: u64,
    pub attacks: u64,
    pub captures: u64,
    pub refused: u64,
    pub pillages: u64,
    pub drops: u64,
    /// Settler decisions and successful effects in the live world.
    pub settler_decisions: u64,
    pub settler_foundings: u64,
    pub settler_joins: u64,
    pub settler_job_turns: u64,
    /// Units that went to another map.
    pub crossings: u64,
    pub settler_jobs_completed: u64,
    /// Sea decisions and passenger movement through the engine's actual transport order.
    pub ship_decisions: u64,
    pub ship_extra_runs: u64,
    pub ship_steps: u64,
    pub loaded_water_steps: u64,
    pub passenger_water_steps: u64,
    /// Calls to the aircraft routine, and nuclear missile placement.
    pub aircraft_decisions: u64,
    pub missile_decisions: u64,
    pub missile_launches: u64,
    /// Land envoy decisions and their effects through the normal move order.
    pub diplomat_decisions: u64,
    pub caravan_decisions: u64,
    pub envoy_disbands: u64,
    pub diplomat_missions: u64,
    pub bribes: u64,
    pub caravan_routes: u64,
    /// Units the unit AI asked for from afar (`0x4a7eb3`), bribed or not.
    pub lone_stacks: u64,
    /// Runs of the strategy pass, those for a civ's tables alone not counted; go-to orders it gave (those
    /// for kinds not covered are put back), units it brought up for a drop, disbanded and upgraded.
    pub passes: u64,
    pub sent: u64,
    pub brought_up: u64,
    pub disbanded: u64,
    pub upgraded: u64,
    /// Cities asked for a new item during the strategy pass, government requests, and ends of a civ.
    pub asks: u64,
    pub governments: u64,
    pub destroyed: u64,
    /// Changes of government; choices of an advance, and choices without a candidate; city passes that set
    /// the rates.
    pub government_changes: u64,
    pub research_choices: u64,
    pub research_without_choice: u64,
    pub rates: u64,
    pub production_choices: u64,
    pub production_switches: u64,
    /// An early request before any city has published its totals.
    pub production_without_totals: u64,
    pub production_refusals: u64,
    pub last_production_refusal: Option<&'static str>,
    /// What was missing, for the three counts above: a name, a detail (the local's offset) and how often. The first eight.
    pub gaps: [(&'static str, u32, u64); 8],
    /// Choices that used zero for an unresolved wonder-overlap byte.
    pub production_unresolved_wonder_overlap: u64,
    /// City purchase payments, gold spent/refunded and payments on wonders.
    pub production_payments: u64,
    pub production_gold_spent: u64,
    pub production_gold_refunded: u64,
    pub production_wonder_payments: u64,
    /// Diplomats sent home from the country of a civ they have a treaty with.
    pub expelled: u64,
    /// Treaties among the civs.
    pub relations: relations::Relations,
    /// Native almost-finished wonder results, suppressed in autoplay.
    pub production_almost_wonders: u64,
}

impl Tally {
    fn note_gap(&mut self, what: &'static str, detail: u32) {
        let same = |g: &&mut (&str, u32, u64)| g.2 == 0 || (g.0, g.1) == (what, detail);
        if let Some(gap) = self.gaps.iter_mut().find(same) {
            *gap = (what, detail, gap.2 + 1);
        }
    }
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
    /// Computer civs that another policy plays beside it ([`mixed`]); 0 in every game of one policy.
    pub(crate) others: u8,
    cursor: Cursor,
    pub(crate) units: Vec<UnitMemory>,
    /// The strategy pass's tables and the unit AI's own, one per civ.
    pub(crate) tables: Box<[CivTables; 8]>,
    pub(crate) plans: [CivPlans; 8],
    /// Who held each civ slot when it last ran ([`WorldState::tribe_mark`]) and on which turn.
    tribes: [(u64, i16); 8],
    /// The last turn in which the tables of a person's civ and the barbarians were worked out.
    watched: i16,
    pub(crate) rng: OrigRng,
    production: production::State,
    /// What each civ's city pass gathered; the liked governments stay until its next pass.
    pub(crate) passes: [civ_pass::CivPass; 8],
    /// The route search's cost map (`0x66d4b0`), which stays from one unit's step to the next's: a search
    /// for the same destination is answered from it.
    pub(crate) paths: PathCache,
    /// `0x5f68be`: each civ's die for a Senate, thrown at its turn's start; `0x5f68c7`: how often a person has
    /// tried its patience. Only talks with a person read them.
    pub(crate) senate: [u8; 8],
    pub(crate) patience: [i8; 8],
    /// Lent to a person's automated units in a game whose opponents have no such state
    /// ([`automated`]): nobody there holds a talk with a person.
    pub(crate) lent: bool,
    /// Talks with a person that are due, in the order they came up.
    pub(crate) waiting: Vec<parley::Meeting>,
    /// Pairs, by speaker and listener, that a scenario's events forbid to talk ([`crate::negotiation`]): it
    /// follows from the events and is looked up again each round.
    pub(crate) barred: [u8; 8],
    /// The battle about to be fought is a surprise ([`WorldState::surprise_attack`]); false outside a step.
    pub(crate) surprise: bool,
    /// Attacks on a person's units since they were last taken: news, not state.
    pub(crate) blows: Vec<parley::Blow>,
    /// Missions of Diplomats at a person's cities, by civ and city: news too.
    pub(crate) deeds: Vec<(u8, usize, crate::diplomat::Detail)>,
    /// The coarse region maps, built once from the land and the sea as at a game's start (`0x523e40`).
    pub(crate) regions: RegionCache,
    /// Only where a person asks it what it would do ([`lent`]): what the last run did, and each visit stops after a run.
    pub(crate) told: Option<Vec<lent::Told>>,
    pub tally: Tally,
}

impl NativeAi {
    /// The loop goes on with this unit.
    #[cfg(test)]
    pub(crate) fn next_is_for_tests(&mut self, slot: usize) {
        (self.cursor.pass, self.cursor.slot) = (1, slot as i32);
    }

    pub(crate) fn new(seed: u32) -> Self {
        NativeAi {
            civs: 0,
            others: 0,
            cursor: Cursor {
                turn: i16::MIN,
                civ: 0,
                pass: 2,
                slot: -1,
            },
            units: Vec::new(),
            tables: Box::default(),
            plans: Default::default(),
            tribes: [(0, i16::MIN); 8],
            watched: i16::MIN,
            // Its own stream: another start than the world's generators.
            rng: OrigRng::new(seed ^ 0x0055_4aa0),
            production: production::State::default(),
            passes: Default::default(),
            paths: PathCache::default(),
            senate: [0; 8],
            patience: [0; 8],
            lent: false,
            waiting: Vec::new(),
            barred: [0; 8],
            surprise: false,
            blows: Vec::new(),
            deeds: Vec::new(),
            regions: RegionCache::lazy(),
            told: None,
            tally: Tally::default(),
        }
    }

    /// Takes note of a deed, where somebody wants to hear of it.
    fn tells(&mut self, deed: lent::Told) {
        if let Some(told) = &mut self.told {
            told.push(deed);
        }
    }

    /// A new tribe begins in the slot: nothing is left of the old one's plans, nor of the others' with it.
    fn forget(&mut self, civ: u8) {
        let c = usize::from(civ);
        (self.tables[c], self.plans[c]) = Default::default();
        self.production.reset_civ(civ);
        self.begin_civ_pass(civ);
        for plans in &mut self.plans {
            (plans.pair[c], plans.stamps[c]) = (0, -1);
        }
        self.patience[c] = 0;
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
        let mut out = Vec::with_capacity(8 * 2700 + 24 * world.units.len());
        let c = self.cursor;
        out.extend([self.civs, c.civ, c.pass]);
        out.extend(c.turn.to_le_bytes());
        out.extend(c.slot.to_le_bytes());
        out.extend(self.rng.state().to_le_bytes());
        out.extend(self.watched.to_le_bytes());
        for (mark, turn) in self.tribes {
            out.extend(mark.to_le_bytes());
            out.extend(turn.to_le_bytes());
        }
        for (civ, t) in self.tables.iter().enumerate() {
            for bytes in [&t.policy, &t.caravans, &t.sizes] {
                out.extend(bytes);
            }
            for w in t.military.iter().chain(&t.strength) {
                out.extend(w.to_le_bytes());
            }
            out.extend(t.wonders);
            out.extend(in_digest(&t.types));
            out.extend(in_digest(&t.building));
            out.extend(t.units.to_le_bytes());
            for w in [t.military_units, t.ships, t.attack, t.attack_defence] {
                out.extend(w.to_le_bytes());
            }
            let plans = &self.plans[civ];
            for n in t.notes.iter().chain(&plans.notes) {
                for w in [n.x, n.y, n.map] {
                    out.extend(w.to_le_bytes());
                }
                out.extend([n.kind as u8, n.value as u8]);
            }
            out.extend(plans.pair.map(|v| v as u8));
            for w in plans.stamps {
                out.extend(w.to_le_bytes());
            }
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
            out.extend([m.step, m.mission, m.wait, m.noticed, u.work]);
            out.extend([u8::from(u.moved), u8::from(u.paradropped)]);
            let (x, y) = u.goto.unwrap_or((u16::MAX, u16::MAX));
            for w in [x, y, u.carrier.unwrap_or(u16::MAX)] {
                out.extend(w.to_le_bytes());
            }
            // Never on one map.
            if m.sent_on >= 0 {
                out.extend(m.sent_on.to_le_bytes());
            }
        }
        self.production.append_digest(&mut out);
        for pass in &self.passes {
            pass.append_digest(&mut out);
        }
        if self.others != 0 {
            out.push(self.others);
        }
        if world.human_mask != 0 {
            out.extend(self.senate);
            out.extend(self.patience.map(|v| v as u8));
        }
        // The region maps follow from the terrain; the cost map from the searches made.
        if let Some((x, y)) = self.paths.target() {
            for value in [x, y].iter().chain(self.paths.costs()) {
                out.extend(value.to_le_bytes());
            }
        }
        out
    }
}

/// The correction ([`WorldState::corrections`]) by which the original's unit AI orders the land units of the roles it knows
/// from ships and aeroplanes too (2, 3 and 4), as it does whatever a scenario calls them. In older games `builtin-1`
/// orders them, which knows no treaties. The barbarians' limit ([`crate::barbarian_limit`]) goes with it, so every new game
/// has it.
pub(crate) const EVERY_LAND_ROLE: u64 = 262144;

/// The correction by which the original's unit AI orders land units that carry others too, as it does any land unit: a
/// computer's takes nobody along on land. When a carrier falls in battle, those asleep for it wake, a ship's or not
/// (`WorldState::release_cargo`). In older games `builtin-1` orders them and a land carrier's sleep on.
pub(crate) const LAND_CARRIERS: u64 = 4194304;

/// The correction by which the original's unit AI orders ships of every role it knows, not only warships (2) and
/// transports (4); in older games `builtin-1` orders them. And by which everybody's submarines keep off units on land
/// ([`WorldState::submarine_refused`]).
pub(crate) const SHIPS_AS_ORIGINAL: u64 = 16777216;

/// Ships of a role of [`SHIPS_AS_ORIGINAL`].
fn odd_ship(rules: &Rules, type_id: u8) -> bool {
    let t = usize::from(type_id);
    rules.unit_domain(t) == Some(2) && matches!(rules.unit_role(t), Some(0 | 1 | 3 | 5..=7))
}

/// Whether these rules have such types.
pub(crate) fn has_odd_ships(rules: &Rules) -> bool {
    (0..rules.unit_types())
        .filter_map(|t| u8::try_from(t).ok())
        .any(|t| odd_ship(rules, t))
}

/// Land types that carry others, of a role the original knows.
fn land_carrier(rules: &Rules, type_id: u8) -> bool {
    let t = usize::from(type_id);
    rules.unit_domain(t) == Some(0)
        && matches!(rules.unit_role(t), Some(0..=7))
        && rules.unit_hold(t).unwrap_or(0) > 0
}

/// Whether these rules have such types.
pub(crate) fn has_land_carriers(rules: &Rules) -> bool {
    (0..rules.unit_types())
        .filter_map(|t| u8::try_from(t).ok())
        .any(|t| land_carrier(rules, t))
}

/// Land types that carry nothing and have a role of [`EVERY_LAND_ROLE`].
fn odd_land_kind(rules: &Rules, type_id: u8) -> bool {
    let t = usize::from(type_id);
    rules.unit_domain(t) == Some(0)
        && matches!(rules.unit_role(t), Some(2..=4))
        && rules.unit_hold(t).unwrap_or(0) == 0
}

pub(crate) fn admits(rules: &Rules, corrections: u64, type_id: u8) -> bool {
    WorldState::native_kind(rules, type_id)
        || corrections & EVERY_LAND_ROLE != 0 && odd_land_kind(rules, type_id)
        || corrections & LAND_CARRIERS != 0 && land_carrier(rules, type_id)
        || corrections & SHIPS_AS_ORIGINAL != 0 && odd_ship(rules, type_id)
}

impl WorldState {
    /// Whether the original's unit AI orders this type's units in this game.
    pub(crate) fn orders_kind(&self, rules: &Rules, type_id: u8) -> bool {
        admits(rules, self.corrections, type_id)
    }

    /// The types admitted in every game. Surface land roles carry nothing and naval roles
    /// include ships with holds. Aircraft and missile types have their own
    /// dispatch before the land and sea roles.
    pub(crate) fn native_kind(rules: &Rules, type_id: u8) -> bool {
        let t = usize::from(type_id);
        let domain = rules.unit_domain(t);
        let missile = rules.unit_attack(t).unwrap_or(0) as i8 >= 0x63;
        if domain == Some(1) || (missile && matches!(domain, Some(0 | 2))) {
            return true;
        }
        if domain == Some(2) {
            return matches!(rules.unit_role(t), Some(2 | 4));
        }
        domain == Some(0)
            && matches!(rules.unit_role(t), Some(0 | 1 | 5 | 6 | 7))
            && rules.unit_hold(t).unwrap_or(0) == 0
    }

    /// Whether the unit in `slot` is the original's unit AI's: its dispatcher carries out the
    /// standing orders, so the turn-start order pass leaves them alone.
    pub(crate) fn runs_natively(&self, rules: &Rules, slot: usize) -> bool {
        let u = &self.units[slot];
        self.native_ai
            .as_ref()
            .is_some_and(|ai| ai.civs >> (u.owner & 7) & 1 != 0)
            && self.orders_kind(rules, u.type_id)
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
        let corrections = self.corrections;
        self.begin_native_units_for(rules, civ, |kind| admits(rules, corrections, kind));
    }

    fn begin_native_units_for(&mut self, rules: &Rules, civ: u8, runs: impl Fn(u8) -> bool) {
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
        if self.native_ai.is_none() {
            self.native_ai = Some(Box::new(NativeAi::new(seed)));
            self.first_attitudes();
        }
        let ai = self.native_ai.as_mut().unwrap();
        let c = usize::from(civ);
        // A living civ runs every turn: a missed one means the slot was dead in between.
        let (held_by, ran) = ai.tribes[c];
        if held_by != mark || turn.wrapping_sub(ran) > 1 {
            ai.forget(civ);
            // A character is written for the civ the scenario begins with.
            if held_by != 0 {
                self.cast.forget(civ);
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
        self.others_turn(rules);
        let viewer = self.viewer();
        self.computer_government_step(rules, civ, viewer);
        self.relations_step(rules, civ);
        self.strategy_pass(rules, civ, runs);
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
        if !self.counts_as_original(rules) {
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
                self.activate_for_scripts(unit);
                // A script may have taken it, or its moves.
                let acts = self.units[unit].owner == civ && self.can_act(unit);
                let fought = acts && self.visit_unit(rules, events, civ, unit);
                OrderResult::UnitAi { unit, fought }
            }
        }
    }

    /// The next unit the loop runs: two passes over the slots from the highest down (`0x51b414`).
    fn next_native_unit(&mut self, rules: &Rules, civ: u8) -> Option<usize> {
        let last = self.units.len() as i32 - 1;
        let air_first = self.aircraft_go_first(civ);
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
                .is_some_and(|u| u.owner == civ && self.orders_kind(rules, u.type_id))
                && (!air_first || at.pass != 0 || self.is_air(rules, slot))
                && self.can_act(slot)
                && !self.is_the_plans(rules, slot)
            {
                found = Some(slot);
            }
        }
        self.native_ai.as_mut()?.cursor = at;
        found
    }

    /// `0x51b42e..0x51b46e`: the first turn of the civ a scenario with the option [`relations::STAGED`] is
    /// about begins with its aircraft.
    fn aircraft_go_first(&self, civ: u8) -> bool {
        self.staged(relations::STAGED)
            && self.turn == 1
            && self
                .scenario_objectives
                .is_some_and(|o| o.protagonist_word == i16::from(civ))
    }

    /// Whether movement is counted here as the original's unit AI takes it: in road steps, or in the parts of a move that
    /// ToTPP writes in the place of their number (`0x5f5eb8`).
    pub(crate) fn counts_as_original(&self, rules: &Rules) -> bool {
        self.corrections & crate::totpp::SCENARIO_MOVEMENT != 0
            || self.movement_parts(rules) == crate::movement::road_steps(rules)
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

/// Whether the policy plays a generated game under these Rules, which counts movement in thirds: the original counts
/// in road steps, and they agree for a road multiplier of 3. A scenario counts as the original does
/// ([`WorldState::count_in_road_steps`]).
pub(crate) fn supported(rules: &Rules) -> bool {
    crate::movement::road_steps(rules) == 3
}

/// Which types the original's unit AI orders in a game with these corrections.
fn admitted(rules: &Rules, corrections: u64) -> Vec<bool> {
    (0..rules.unit_names().len())
        .map(|t| u8::try_from(t).is_ok_and(|t| admits(rules, corrections, t)))
        .collect()
}

#[cfg(test)]
pub(crate) fn seed_for_tests(rules: &Rules, w: &WorldState, unit: usize) -> u16 {
    frame::Bytes::for_visit(rules, w, unit).seed
}

/// The player of the policy `original-units-1`: `builtin-1` for the kinds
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
    /// Nothing is left to order for the civ itself since research is the original's; `inner` sees the turn.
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
        Self::counting(rules, seed, civ)
    }

    /// For a world that counts movement as the original does.
    pub(crate) fn counting(rules: &Rules, seed: u64, civ: u8) -> Result<Self, String> {
        Ok(OriginalUnits {
            inner: Box::new(BuiltInAi::new(rules, seed, civ)?.without_economy()),
            native: admitted(rules, 0),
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

    fn reads_economy(&self, turn: i16) -> bool {
        self.inner.reads_economy(turn)
    }

    fn learn_rules(&mut self, rules: &Rules) {
        self.inner.learn_rules(rules);
    }

    fn corrected(&mut self, rules: &Rules, corrections: u64) {
        self.native = admitted(rules, corrections);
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
mod campaign_tests;
#[cfg(test)]
pub(crate) mod tests;
