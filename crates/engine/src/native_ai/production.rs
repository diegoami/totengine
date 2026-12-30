//! Opt-in city production for the order-replayed `original-units-1` policy.
//! The chooser reads a private view, then the wrapper's successful plan is
//! committed in order. The unit AI's RNG is also committed only on success.

pub(super) mod inputs;
mod purchases;
mod queries;
#[cfg(test)]
mod tests;

use super::NativeAi;
use crate::city_phase::CityTotals;
use crate::original_production::chooser_wrapper::{self, Outcome};
use crate::original_production::effects::AirliftNotice;
use crate::original_production::situation::{Scope, WONDERS};
use crate::original_production::state::{ProductionCounts, ProductionState, WorkScratch};
use crate::original_production::wrapper::Effect;
use crate::WorldState;
use tot_kit::Rules;

#[derive(Clone, Debug, Default)]
pub(super) struct State {
    pub(super) cities: ProductionState,
    notices: [[u8; WONDERS]; 8],
}

impl State {
    pub(super) fn append_digest(&self, out: &mut Vec<u8>) {
        self.cities.append_digest(out);
        for notices in &self.notices {
            out.extend(notices);
        }
    }

    pub(super) fn reset_civ(&mut self, civ: u8) {
        self.cities.begin_civ_round(civ).expect("civilization slot");
        self.keep_counts(civ, ProductionCounts::default());
        self.notices[usize::from(civ)] = [0; WONDERS];
    }

    fn keep_counts(&mut self, civ: u8, counts: ProductionCounts) {
        self.cities
            .keep_production_counts(civ, counts)
            .expect("civilization slot");
    }
}

impl NativeAi {
    pub(super) fn seed_production_counts(&mut self, civ: u8) {
        let counts = ProductionCounts::from_row(self.tables[usize::from(civ)].building);
        self.production.keep_counts(civ, counts);
    }

    fn keep_production_counts(&mut self, civ: u8, counts: ProductionCounts) {
        self.production.keep_counts(civ, counts);
        self.tables[usize::from(civ)].building = *counts.row();
    }
}

use crate::allocation::MOST_UNITS;

impl WorldState {
    /// Native allocation increments these counters before a completed city's
    /// next production question (`0x56a1c0`). The next strategy pass reseeds them.
    pub(crate) fn track_production_unit_allocation(&mut self, rules: &Rules, slot: usize) {
        let unit = &self.units[slot];
        if slot >= MOST_UNITS || !self.runs_native_production(unit.owner) {
            return;
        }
        let table = &mut self.native_ai.as_mut().unwrap().tables[usize::from(unit.owner)];
        let kind = usize::from(unit.type_id);
        if let Some(count) = table.types.get_mut(kind) {
            *count = count.wrapping_add(1);
        }
        table.units = table.units.wrapping_add(1);
        if rules.unit_role(kind).is_some_and(|role| role <= 4) {
            table.military_units = table.military_units.wrapping_add(1);
        }
    }

    /// A unit changed sides (`0x4a8471`, `0x4a8497`): only the count of its type moves with it.
    pub(crate) fn count_type(&mut self, civ: u8, kind: usize, gained: bool) {
        let Some(ai) = &mut self.native_ai else {
            return;
        };
        if let Some(count) = ai.tables[usize::from(civ & 7)].types.get_mut(kind) {
            *count = count.wrapping_add(if gained { 1 } else { u8::MAX });
        }
    }

    pub(crate) fn runs_native_production(&self, civ: u8) -> bool {
        (1..8).contains(&civ)
            && !self.is_human(civ)
            && self
                .native_ai
                .as_ref()
                .is_some_and(|ai| ai.civs & (1 << civ) != 0)
    }

    pub(crate) fn begin_production_round(&mut self, civ: u8) {
        if let Some(ai) = self.native_ai.as_mut() {
            ai.production
                .cities
                .begin_civ_round(civ)
                .expect("civilization slot");
            ai.begin_civ_pass(civ);
        }
    }

    pub(crate) fn publish_production_totals(
        &mut self,
        rules: &Rules,
        city: usize,
        totals: &CityTotals,
    ) {
        if self.native_ai.is_none() {
            return;
        }
        if let Ok(snapshot) = self.production_totals_snapshot(Scope::default(), rules, city, totals)
        {
            self.native_ai
                .as_mut()
                .unwrap()
                .production
                .cities
                .record_refresh(city, snapshot);
        }
    }

    pub(crate) fn finish_production_city(&mut self, civ: u8, city: usize) {
        if let Some(ai) = self.native_ai.as_mut() {
            let state = &mut ai.production.cities;
            if state.active_city() == Some(city) {
                state
                    .finish_city_phase(civ)
                    .expect("city phase published its totals");
            }
        }
    }

    /// A newly founded city has not been through the next strategy count yet.
    pub(crate) fn track_production_foundation(&mut self, city: usize) {
        let owner = (self.cities[city].owner & 15) as u8;
        if !self.runs_native_production(owner) {
            return;
        }
        let c = &self.cities[city];
        if let Ok(flags) = self.production_founding_flags(Scope::default(), c.x, c.y, c.flags) {
            self.cities[city].flags = flags;
        }
        self.add_production_queue(owner, self.cities[city].building);
    }

    fn add_production_queue(&mut self, owner: u8, item: i8) {
        let ai = self.native_ai.as_mut().unwrap();
        let counts = ai
            .production
            .cities
            .production_counts(owner)
            .expect("civilization slot");
        if let Ok(counts) = counts.with_result(item) {
            ai.keep_production_counts(owner, counts);
        }
    }

    pub(crate) fn remove_production_queue(&mut self, owner: u8, item: i8) {
        if !self.runs_native_production(owner) {
            return;
        }
        let ai = self.native_ai.as_mut().unwrap();
        let counts = ai
            .production
            .cities
            .production_counts(owner)
            .expect("civilization slot");
        if let Ok(counts) = counts.without_current(item) {
            ai.keep_production_counts(owner, counts);
        }
    }

    /// Once the captured queues have changed hands, the new owner can ask
    /// with the last city cache, without a new forced refresh.
    pub(crate) fn choose_captured_production(
        &mut self,
        rules: &Rules,
        city: usize,
        old_owner: u8,
        old_item: i8,
    ) {
        self.transfer_production_queue(city, old_owner, old_item);
        let owner = (self.cities[city].owner & 15) as u8;
        if self.runs_native_production(owner) {
            self.ask_production(rules, city);
        }
    }

    /// Once the city has changed hands, maintain both cached queue rows.
    pub(crate) fn transfer_production_queue(&mut self, city: usize, old_owner: u8, old_item: i8) {
        self.remove_production_queue(old_owner, old_item);
        let owner = (self.cities[city].owner & 15) as u8;
        if self.runs_native_production(owner) {
            self.add_production_queue(owner, self.cities[city].building);
        }
    }

    pub(crate) fn choose_production_after_discovery(&mut self, rules: &Rules, civ: u8) {
        if !self.runs_native_production(civ) {
            return;
        }
        for city in 0..self.cities.len() {
            if self.cities[city].owner & 15 == u16::from(civ) {
                self.ask_production(rules, city);
            }
        }
    }

    /// Production can upgrade an obsolete unit even when the box falls short.
    pub(crate) fn track_production_change(&mut self, city: usize, old_item: i8) {
        let city = &self.cities[city];
        let owner = (city.owner & 15) as u8;
        if city.building == old_item || !self.runs_native_production(owner) {
            return;
        }
        let ai = self.native_ai.as_mut().unwrap();
        let counts = ai
            .production
            .cities
            .production_counts(owner)
            .expect("civilization slot");
        if let Ok(counts) = counts
            .without_current(old_item)
            .and_then(|row| row.with_result(city.building))
        {
            ai.keep_production_counts(owner, counts);
        }
    }

    /// The city phase writes its work request into the owning AI table.
    pub(crate) fn production_city_work_requests(
        &mut self,
        rules: &Rules,
        city: usize,
        scratch: WorkScratch,
    ) {
        let owner = (self.cities[city].owner & 15) as u8;
        if self.runs_native_production(owner) {
            self.note_city_work(rules, city, owner, scratch);
        } else if self.automation_works(owner) {
            self.with_unit_ai(owner, |w| w.note_city_work(rules, city, owner, scratch));
        }
    }

    fn note_city_work(&mut self, rules: &Rules, city: usize, owner: u8, scratch: WorkScratch) {
        let request = self.asking_live_units(|world| {
            world.production_work_request(Scope::default(), city, scratch, || {
                world.production_land_work_site(rules, city)
            })
        });
        let Ok(request) = request else {
            return;
        };
        self.cities[city].flags = request.flags;
        self.with_native_ai_notes(owner, |world, notes| {
            for note in request.notes {
                world.ai_note(
                    rules,
                    notes,
                    i32::from(owner),
                    (note.site.x, note.site.y),
                    0x15,
                    note.value,
                    note.site.map,
                    i32::from(owner),
                    &[],
                );
            }
        });
    }

    pub(crate) fn ask_production(&mut self, rules: &Rules, city: usize) {
        if let Some(record) = self.cities.get(city) {
            self.ask_production_during(rules, city, (record.owner & 15) as u8);
        }
    }

    pub(crate) fn ask_production_during(&mut self, rules: &Rules, city: usize, active_civ: u8) {
        let Some(c) = self
            .cities
            .get(city)
            .filter(|c| c.city_id != 0 && c.map_id == 0)
        else {
            return;
        };
        let owner = (c.owner & 15) as u8;
        if !self.runs_native_production(owner) {
            return;
        }
        let old_item = c.building;
        let mut ai = self.native_ai.take().unwrap();
        let plan =
            self.asking_live_units(|w| w.plan_production(rules, &mut ai, city, owner, active_civ));
        match plan {
            Ok(outcome) => {
                ai.tally.production_choices += 1;
                ai.tally.production_switches +=
                    u64::from(outcome.application.production.code() != old_item);
                ai.tally.production_unresolved_wonder_overlap +=
                    u64::from(outcome.choice.trace.unresolved_wonder_overlap);
                self.commit_production(rules, &mut ai, city, owner, outcome);
            }
            Err("MissingTotals") => ai.tally.production_without_totals += 1,
            Err(reason) => {
                ai.tally.production_refusals += 1;
                ai.tally.last_production_refusal = Some(reason);
                ai.tally.note_gap(reason, 0);
            }
        }
        self.native_ai = Some(ai);
    }

    fn plan_production(
        &self,
        rules: &Rules,
        ai: &mut NativeAi,
        city: usize,
        owner: u8,
        active_civ: u8,
    ) -> Result<Outcome, &'static str> {
        let state = &ai.production.cities;
        let totals = state
            .totals_for_chooser()
            .map_err(|_| "MissingTotals")?
            .totals;
        let best = state.best_production(owner).expect("civilization slot");
        let facts =
            inputs::Facts::new(self, rules, ai, city, totals, best).map_err(choice_refusal)?;
        let counts = state.production_counts(owner).expect("civilization slot");
        let application =
            facts.application(counts.row(), &ai.production.notices[usize::from(owner)]);
        let stacks = queries::StackIndex::new(self);
        let mut queries = queries::WorldQueries::new(self, rules, ai, &stacks);
        let mut rng = ai.rng.clone();
        let mut input = facts.inputs();
        input.game.current_civ = active_civ;
        let result = chooser_wrapper::choose_and_apply(input, &application, &mut queries, &mut rng)
            .map_err(wrapper_refusal)?;
        #[cfg(test)]
        super::tests::production_live::asked(
            self,
            rules,
            (ai, crate::rng::GameRng::state(&rng)),
            &facts,
            city,
            active_civ,
            &result,
        );
        ai.rng = rng;
        Ok(result)
    }

    fn commit_production(
        &mut self,
        rules: &Rules,
        ai: &mut NativeAi,
        city: usize,
        owner: u8,
        outcome: Outcome,
    ) {
        let trace = outcome.choice.trace;
        if let Some(gift) = trace.ring.gift {
            if let Some(tile) = queries::ring_tile(self, city, gift.ring_slot) {
                self.map.improvements[tile] |= gift.improvement_bits;
                self.map.road[tile] = self.map.improvements[tile] & 0x10 != 0;
            }
        }
        if let Some(effects) = trace.effects {
            if !effects.sales.is_empty() {
                self.cities[city]
                    .buildings
                    .copy_from_slice(&effects.destination_buildings.to_le_bytes()[..5]);
                self.treasury[usize::from(owner)] = effects.treasury;
            }
            let fetched = effects.fetched;
            if let Some(airlift) = effects.airlift {
                self.transfer_airlift(airlift.unit, airlift.source, airlift.destination);
                if airlift.notice == Some(AirliftNotice::ShotDown) {
                    let unit = &self.units[airlift.unit];
                    if airlift.unit < MOST_UNITS {
                        let table = &mut ai.tables[usize::from(unit.owner)];
                        let kind = usize::from(unit.type_id);
                        if let Some(count) = table.types.get_mut(kind) {
                            *count = count.saturating_sub(1);
                        }
                        table.units = table.units.saturating_sub(1);
                        if rules.unit_role(kind).is_some_and(|role| role <= 4) {
                            table.military_units = table.military_units.saturating_sub(1);
                        }
                    }
                    self.remove_land_unit(airlift.unit);
                }
            }
            if let Some(from) = fetched {
                self.fetch_by_city(from.unit, from.source, from.destination);
            }
        }
        for effect in outcome.application.effects {
            match effect {
                Effect::SetProduction { city, production } => {
                    self.cities[city].building = production.code()
                }
                Effect::SetShields { city, shields } => {
                    self.cities[city].shield_box = shields as u16
                }
                Effect::SetWonderNotice { wonder, flags } => {
                    ai.production.notices[usize::from(owner)][wonder] = flags
                }
                // This headless policy runs with autoplay presentation suppressed.
                Effect::ShowNotice(_) => {}
            }
        }
        ai.keep_production_counts(
            owner,
            ProductionCounts::from_row(outcome.application.production_counts),
        );
    }
}

fn choice_refusal(error: crate::original_production::chooser::Error) -> &'static str {
    use crate::original_production::chooser::Error;
    match error {
        Error::NetworkGame => "NetworkGame",
        Error::SeveralMaps => "SeveralMaps",
        Error::SpaceRace => "SpaceRace",
        Error::PlayerPreferences => "HumanAutomaticProduction",
        Error::InvalidFacts => "InvalidFacts",
        Error::InvalidArithmetic => "InvalidArithmetic",
    }
}

fn wrapper_refusal(
    error: crate::original_production::wrapper::Error<crate::original_production::chooser::Error>,
) -> &'static str {
    use crate::original_production::wrapper::{Error, Refusal};
    match error {
        Error::Refused(Refusal::NetworkGame) => "NetworkGame",
        Error::Refused(Refusal::SeveralMaps) => "SeveralMaps",
        Error::Refused(Refusal::SpaceRace) => "SpaceRace",
        Error::Refused(Refusal::HumanAutomaticProduction | Refusal::MissingHumanSwitchContext) => {
            "HumanAutomaticProduction"
        }
        Error::Refused(Refusal::InvalidCity | Refusal::InvalidProduction(_)) => "InvalidFacts",
        Error::Chooser(error) => choice_refusal(error),
    }
}
