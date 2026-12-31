//! The original's turn-start strategy pass `0x505df1`, called for the policy `original-units-1`: once in a
//! civ's turn, after its research and production and before its units, as the original does (`0x4725c8` calls
//! `0x505df1`, then `0x51b414` runs the units).
//!
//! The pass itself is ported ([`WorldState::strategy_drops`], [`WorldState::strategy_tables`],
//! [`WorldState::strategy_missions`]; native by their replays). This module hands it the world and the
//! block, in the original's order, and keeps what it leaves. **Engine policy** here:
//!
//! * **A person's civ, one another policy plays ([`super::mixed`]) and the barbarians: tables only.** The pass is worked out for them on a copy of the world, and
//!   their tables and notes are kept; no unit, order, city or government of theirs is touched, though the original
//!   touches some. It happens before the first computer civ's pass of a turn, not in a turn of their own.
//! * **Orders only for the kinds the unit AI runs.** The pass also gives ships and aircraft orders.
//!   Those orders are put back for `builtin-1`. That it disbands and upgrades them stays.
//! * **A chosen government is taken at once**, before the missions read it ([`super::civ_pass`]).
//!   Production requests are dispatched in report order after the pass, with the retained city totals.
//! * **A civ destroyed in the pass** (its last settler disbanded) is the endings' to find, after the order.
//! * **The civ on screen** (`0x67a6e0`) is the person's; without a person it is nobody's. The person's civ of
//!   `0x607653` only bears on the choice of a government.
//! * **The one draw**, in a branch for one scenario that this policy refuses, comes from the block's generator.

use super::{NativeAi, UnitMemory};
use crate::rng::GameRng;
use crate::strategy_missions::{Calls, MissionCall, MissionInputs, MissionReport, MissionState};
use crate::strategy_tables::{LandmassRecords, StrategyInputs, StrategyReport, UnitMarks};
use crate::WorldState;
use tot_kit::Rules;

/// The barbarians.
const BARBARIANS: u8 = 0;
/// The unit type whose count in the last pass opens the drops.
const PARATROOPERS: usize = 13;

/// What the pass reads besides the world and its own state; the fields are those of [`StrategyInputs`] and
/// [`MissionInputs`].
#[derive(Debug, Clone, Copy)]
pub(crate) struct PassInputs<'a> {
    pub civ: usize,
    pub active: i32,
    pub viewer: usize,
    pub player: usize,
    pub expansion: i32,
    pub landmasses: &'a LandmassRecords,
}

/// What the pass did besides the state.
#[derive(Debug)]
pub(crate) struct PassReport {
    /// Units brought up for a drop, with the city each went to.
    pub dropped: Vec<(usize, usize)>,
    pub tables: StrategyReport,
    pub missions: MissionReport,
}

/// What the round's close would count anew and the civ's own pass has counted already.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct OwnCounts {
    civ: usize,
    cities: i16,
    population: i16,
    city_landmasses: [u8; 256],
    landmass_flags: [u8; 256],
}

impl WorldState {
    /// The pass for `civ`, whose units are about to move; before the turn's first one, the tables of those who have
    /// no pass of their own.
    pub(super) fn strategy_pass(&mut self, rules: &Rules, civ: u8, runs: impl Fn(u8) -> bool) {
        // The kernels take the world and the block at once.
        let Some(mut ai) = self.native_ai.take() else {
            return;
        };
        let lands = self.landmass_records();
        if ai.watched != self.turn {
            ai.watched = self.turn;
            // A person with automated units has a pass of the own turn.
            let others = ai.others;
            let watched = |&c: &u8| {
                c == BARBARIANS
                    || self.is_human(c) && !self.automation_works(c)
                    || others >> c & 1 != 0 && self.civ_alive(c)
            };
            for other in (BARBARIANS..8).filter(watched) {
                self.watch(rules, &mut ai, other, &lands);
            }
        }
        let orders: Vec<_> = (0..self.units.len())
            .filter(|&u| {
                let unit = &self.units[u];
                unit.id != 0 && unit.owner == civ && !runs(unit.type_id)
            })
            .map(|u| {
                let unit = &self.units[u];
                (u, unit.id, unit.orders, unit.goto, unit.carrier)
            })
            .collect();
        let asks = self.asking_live_units(|w| w.run_pass(rules, &mut ai, civ, &lands));
        for (u, id, orders, goto, carrier) in orders {
            // Nobody sleeps on in a ship the pass has disbanded.
            let sunk = carrier.is_some_and(|ship| self.units[usize::from(ship)].id == 0);
            let unit = &mut self.units[u];
            if unit.id == id && !sunk {
                (unit.orders, unit.goto, unit.carrier) = (orders, goto, carrier);
            }
        }
        ai.seed_production_counts(civ);
        self.native_ai = Some(ai);
        for (_, city) in asks {
            self.ask_production(rules, city);
        }
    }

    /// The tables and notes of a civ this policy does not run, and nothing else.
    fn watch(&self, rules: &Rules, ai: &mut NativeAi, civ: u8, lands: &LandmassRecords) {
        let (mut world, mut copy) = (self.clone(), ai.clone());
        world.asking_live_units(|w| w.run_pass(rules, &mut copy, civ, lands));
        let c = usize::from(civ);
        ai.tables[c] = copy.tables[c].clone();
        ai.plans[c].notes = copy.plans[c].notes;
    }

    /// The pass of a person's civ on this copy of the world: the units of its automated Settlers are run.
    pub(super) fn watch_pass(&mut self, rules: &Rules, ai: &mut NativeAi, civ: u8) {
        let lands = self.landmass_records();
        self.asking_live_units(|w| w.run_pass(rules, ai, civ, &lands));
    }

    /// The civ on screen: the person's, or nobody's.
    pub(super) fn viewer(&self) -> u8 {
        (1..8).find(|&v| self.is_human(v)).unwrap_or(BARBARIANS)
    }

    /// `0x505df1(civ)` with the block's state, and the engine's answers for what the world does not hold.
    fn run_pass(
        &mut self,
        rules: &Rules,
        ai: &mut NativeAi,
        civ: u8,
        lands: &LandmassRecords,
    ) -> Vec<(usize, usize)> {
        let c = usize::from(civ);
        let viewer = self.viewer();
        let (mut marks, mut missions) = self.unit_marks(rules, ai, civ, viewer);
        let inputs = PassInputs {
            civ: c,
            active: i32::from(civ),
            viewer: usize::from(viewer),
            player: usize::from(viewer),
            expansion: self.leader_expansion(rules, c),
            landmasses: lands,
        };
        let mut state = MissionState {
            tables: &mut ai.tables,
            plan: &mut ai.plans[c].notes,
            marks: &mut marks,
            missions: &mut missions,
            governments: &mut ai.passes[c].liked,
        };
        let rng = &mut ai.rng;
        let (mut governments, mut changes, mut destroyed) = (0, 0, 0);
        let did = self.whole_pass(
            rules,
            inputs,
            &mut state,
            &mut || rng.next_between(0, 0x7fff),
            &mut |world, _, call| match call {
                MissionCall::Government(chosen) => {
                    governments += 1;
                    let changed = world.change_computer_government(rules, civ, chosen, viewer);
                    changes += u64::from(changed);
                }
                MissionCall::Destroyed { .. } => destroyed += 1,
            },
        );
        for u in 0..self.units.len() {
            let unit = &self.units[u];
            if unit.id != 0 && unit.owner == civ {
                let memory = ai.memory(u, unit.id);
                (memory.flags, memory.mission) = (marks[u].flags, missions[u]);
                memory.noticed = marks[u].seen;
            }
        }
        let t = &mut ai.tally;
        t.passes += 1;
        t.governments += governments;
        t.government_changes += changes;
        t.destroyed += destroyed;
        t.asks += did.tables.asks.len() as u64;
        t.sent += (did.tables.sent.len() + did.missions.sent.len()) as u64;
        t.brought_up += did.dropped.len() as u64;
        t.disbanded += did.missions.disbanded.len() as u64;
        t.upgraded += did.missions.upgraded.len() as u64;
        did.tables.asks
    }

    /// `0x505df1(civ)` whole, in the original's order: the drops, the tables, the missions (native:
    /// the contexts `whole` of `strategy-missions-vectors.txt` run through here).
    pub(crate) fn whole_pass(
        &mut self,
        rules: &Rules,
        inputs: PassInputs,
        state: &mut MissionState,
        rand: &mut dyn FnMut() -> i32,
        calls: &mut Calls,
    ) -> PassReport {
        let civ = inputs.civ;
        let count = state.tables[civ].types[PARATROOPERS];
        let dropped = self.strategy_drops(rules, civ, count, state.marks);
        // Taken now: a unit brought up has none left.
        let left: Vec<i32> = self.units.iter().map(|u| u.moves_left as i32).collect();
        let tables = self.strategy_tables(
            rules,
            StrategyInputs {
                civ,
                active: inputs.active,
                expansion: inputs.expansion,
                landmasses: inputs.landmasses,
                moves_left: &left,
            },
            state.tables,
            state.marks,
        );
        let missions = self.strategy_missions(
            rules,
            MissionInputs {
                civ,
                active: inputs.active,
                viewer: inputs.viewer,
                player: inputs.player,
                settlers: tables.settlers,
            },
            state,
            rand,
            calls,
        );
        PassReport {
            dropped,
            tables,
            missions,
        }
    }

    /// Word `+6`, byte `+0x0b` and byte `+0x0e` of every unit, as far as the civ's pass reads them. Of the
    /// second that is whether the civ sees a damaged foreign unit, and whether `viewer` sees one of its own.
    fn unit_marks(
        &self,
        rules: &Rules,
        ai: &NativeAi,
        civ: u8,
        viewer: u8,
    ) -> (Vec<UnitMarks>, Vec<u8>) {
        let kept = self.keeps_noticed_in(ai);
        self.units
            .iter()
            .enumerate()
            .map(|(slot, u)| {
                if u.id == 0 {
                    return (UnitMarks::default(), UnitMemory::new(0).mission);
                }
                let memory = match ai.units.get(slot) {
                    Some(m) if m.id == u.id => *m,
                    _ => UnitMemory::new(u.id),
                };
                let who = if u.owner == civ { viewer } else { civ };
                let asked = u.owner == civ && viewer != civ || u.owner != civ && u.damage != 0;
                // Where the policy plays no civ, but lends itself to automated units: [`super::noticed`].
                let sees = || asked && who != BARBARIANS && self.sees_now(rules, who, u.x, u.y);
                let marks = UnitMarks {
                    flags: memory.flags,
                    seen: if kept {
                        memory.noticed
                    } else {
                        u8::from(sees()) << who
                    },
                };
                (marks, memory.mission)
            })
            .unzip()
    }

    /// The records `0x61bca8`: land tiles, and plains and grassland, per landmass.
    fn landmass_records(&self) -> LandmassRecords {
        LandmassRecords {
            size: std::array::from_fn(|i| self.landmass_tiles(i as u8) as i16),
            open: crate::restart::fertile_landmass_tiles(self),
        }
    }

    /// The counts of the civs whose pass ran this turn: the original counts them there and nowhere else, so
    /// the round's close leaves them (and with them the mark `0x80`, which the unit AI sets).
    pub(crate) fn own_counts(&self) -> Vec<OwnCounts> {
        let Some(ai) = &self.native_ai else {
            return Vec::new();
        };
        (1..8u8)
            .filter(|&civ| ai.tribes[usize::from(civ)] == (self.tribe_mark(civ), self.turn))
            .map(|civ| {
                let civ = usize::from(civ);
                OwnCounts {
                    civ,
                    cities: self.city_counts[civ],
                    population: self.ai_state.population[civ],
                    city_landmasses: self.ai_state.city_landmasses[civ],
                    landmass_flags: self.ai_state.landmass_flags[civ],
                }
            })
            .collect()
    }

    /// Put [`WorldState::own_counts`] back.
    pub(crate) fn keep_own_counts(&mut self, own: Vec<OwnCounts>) {
        for o in own {
            self.city_counts[o.civ] = o.cities;
            self.ai_state.population[o.civ] = o.population;
            self.ai_state.city_landmasses[o.civ] = o.city_landmasses;
            self.ai_state.landmass_flags[o.civ] = o.landmass_flags;
        }
    }
}

#[cfg(test)]
mod tests;
