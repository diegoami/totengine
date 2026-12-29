//! City-total refresh boundary, following original `0x4c5268`.
//! Growth, collection, production and income are separate caller phases.
use crate::city_told::{self, food_low, CityTold};
use crate::production::Built;
use crate::{finance::CityFinance, happiness::Happiness, workers, yields::CityOutput, WorldState};
use tot_kit::Rules;

const FIRST_WONDER: i32 = 40;

#[derive(Debug, Clone, Copy)]
pub struct CityTotals {
    pub output: CityOutput,
    pub finance: CityFinance,
    pub mood: Happiness,
    pub support: i32,
    pub settlers: i32,
    pub settler_food: i32,
    /// [`workers::WorkerResult::looks`].
    pub looks: [[u16; 3]; 21],
}

impl WorldState {
    /// Reassign workers, claim their tiles and refresh the city's cached totals. `processing`
    /// selects the original post-production worker adjustment (`0x5d75ac`).
    /// Surface single-player context; this does not update disorder flags.
    pub fn refresh_city_totals(
        &mut self,
        rules: &Rules,
        index: usize,
        processing: bool,
    ) -> Option<CityTotals> {
        let totals = self.city_totals(rules, index, processing)?;
        // Every tile the assignment gave a citizen went through `0x4c2b1f(city, tile, 1)`.
        self.claim_worked_tiles(index);
        Some(totals)
    }

    /// [`WorldState::refresh_city_totals`] without the claims: the staged scenario rounds, whose
    /// recordings compare the saved map.
    pub(crate) fn city_totals(
        &mut self,
        rules: &Rules,
        index: usize,
        processing: bool,
    ) -> Option<CityTotals> {
        let city = self.cities.get(index)?;
        if city.city_id == 0 || city.map_id != 0 {
            return None;
        }
        let owner = (city.owner & 15) as u8;
        let settlers = self
            .units
            .iter()
            .filter(|u| {
                u.id != 0
                    && u.owner == owner
                    && u.home as usize == index
                    && rules.unit_role(u.type_id as usize) == Some(5)
            })
            .count() as i32;
        let support = self.unit_support(rules, index);
        let settler_food = rules.cosmic_settler_food(self.governments[owner as usize] > 2) as i32;
        let result = workers::allocate(&workers::WorkerContext {
            size: city.size as u8,
            worked: city.worked,
            flags: city.flags,
            human: self.human_mask & (1 << owner) != 0,
            phase_turn: self.turn as i32 + index as i32,
            processing,
            food_each: rules.cosmic_food_per_citizen() as i32,
            settlers,
            settler_food,
            support,
            food_box: city.food_box as i16,
            unavailable: self.worker_availability(rules, index),
            yields: std::array::from_fn(|k| self.tile_yield(rules, index, k)),
        });
        let city = &mut self.cities[index];
        city.worked = result.worked;
        city.flags = result.flags;
        city.food_box = result.food_box as u16;
        city.specialists = workers::normalize_specialists(city.specialists, city.worked);
        self.count_with_scripts(rules, index);
        self.cities[index].route_trade = self.pre_route_trade(rules, index);
        let output = self.city_output(rules, index);
        let finance = self.split_city_trade(rules, index, output.trade, output.shields - support);
        let mood = self.city_happiness_with_luxuries(rules, index, finance.luxuries);
        let city = &mut self.cities[index];
        city.gross_food = output.food as u8;
        city.gross_shields = output.shields as u8;
        city.gross_trade = output.trade as u16;
        city.net_science = finance.science as u16;
        city.net_taxes = finance.taxes as u16;
        city.happy = mood.happy as u8;
        city.unhappy = mood.unhappy as u8;
        // The totals pass ends with the supply/demand refresh (0x4c46b7 -> 0x430232): due
        // when the refresh flag is set or on the city's turn in sixteen; it clears the flag.
        self.refresh_supply_demand(rules, index);
        Some(CityTotals {
            output,
            finance,
            mood,
            support,
            settlers,
            settler_food,
            looks: result.looks,
        })
    }
}

/// Original transient food-route inputs consumed by growth/starvation.
/// The headless round starts with no preceding city calculation.
#[derive(Debug, Clone, Copy)]
pub struct FoodRouteState {
    pub outgoing: i32,
    pub partner: i16,
}
impl Default for FoodRouteState {
    fn default() -> Self {
        Self {
            outgoing: 0,
            partner: -1,
        }
    }
}
impl FoodRouteState {
    pub fn refresh(&mut self, city: &crate::City) {
        self.outgoing = 0;
        self.partner = -1;
        for k in 0..city.route_count.clamp(0, 3) as usize {
            if city.route_commodities[k] < 0 {
                self.outgoing += 1;
                self.partner = city.route_partners[k];
            }
        }
    }
}

#[derive(Debug, Default)]
pub struct CityStep {
    pub grew: bool,
    pub famined: bool,
    pub destroyed: bool,
    pub built: Option<crate::production::Built>,
    pub disbanded: Vec<usize>,
    pub discovery: Option<(u8, usize)>,
    pub account: crate::treasury::CityAccount,
    pub revolution: bool,
    /// What a human civ's city polluted ([`crate::pollution`]).
    pub pollution: crate::pollution::CityPollution,
    /// For a person's city alone.
    pub told: Vec<CityTold>,
}

impl WorldState {
    /// Surface city phase: prepare growth, refresh/collect, produce, enforce
    /// support, refresh again, then resolve mood, science, a human civ's pollution
    /// ([`crate::pollution`], `0x4cb2d3..0x4cb6f1`) and upkeep.
    /// The experimental native policy can ask for production at the city-phase
    /// call sites. Settler-job planning and sea cargo are separate.
    pub fn run_city_phase(
        &mut self,
        rules: &Rules,
        index: usize,
        food_routes: &mut FoodRouteState,
    ) -> Option<CityStep> {
        self.city_phase(rules, index, food_routes, true)
    }

    /// [`WorldState::run_city_phase`]; staged scenario rounds keep the city pass
    /// without pollution, the claims on worked tiles or the experimental production hooks.
    pub(crate) fn city_phase(
        &mut self,
        rules: &Rules,
        index: usize,
        food_routes: &mut FoodRouteState,
        pollution: bool,
    ) -> Option<CityStep> {
        let city = self.cities.get(index)?;
        if city.city_id == 0 || city.map_id != 0 {
            return None;
        }
        let mut step = CityStep::default();
        let civ = (city.owner & 15) as u8;
        // The ordinary city pass can publish totals even for a human builder:
        // the computer rivals that lose its wonder read that same cache.
        let production_active = pollution && self.native_ai.is_some();
        let chooses_production = production_active && self.runs_native_production(civ);
        self.cities[index].flags &= 0xdfbeffbb;
        let context = self.city_growth_context(rules, index)?;
        let person = self.human_mask & (1 << civ) != 0;
        if context.food_box < 0 {
            step.famined = true;
            let settler = self.units.iter().position(|u| {
                u.id != 0
                    && u.home as usize == index
                    && rules.unit_role(u.type_id as usize) == Some(5)
            });
            match crate::growth::famine_action(
                self.human_mask,
                civ,
                self.cities[index].known_to,
                food_routes.outgoing,
                food_routes.partner,
                settler,
            ) {
                crate::growth::FamineAction::CancelFoodRoutes(partner) => {
                    if person {
                        let partner = usize::try_from(partner).unwrap_or_default();
                        step.told.push(CityTold::FoodRouteStops(partner));
                    }
                    let c = &mut self.cities[index];
                    if crate::growth::cancel_food_routes(
                        &mut c.route_count,
                        &mut c.route_commodities,
                        &mut c.route_partners,
                        partner,
                    ) {
                        c.flags |= crate::founding::CITY_REFRESH;
                    }
                }
                crate::growth::FamineAction::RemoveSettler(unit) => {
                    if person {
                        let kind = self.units[unit].type_id;
                        step.told.push(CityTold::Hunger(Some(kind)));
                    }
                    self.remove_land_unit(unit);
                    step.disbanded.push(unit);
                }
                crate::growth::FamineAction::RetainSettler => (),
                crate::growth::FamineAction::LosePopulation => {
                    if person {
                        step.told.push(CityTold::Hunger(None));
                    }
                    self.cities[index].size =
                        (self.cities[index].size as u8).wrapping_sub(1) as u16;
                    if self.cities[index].size as u8 as i8 <= 0 {
                        step.destroyed = self.destroy_surface_city(rules, index);
                        return Some(step);
                    }
                }
            }
            self.cities[index].food_box = 0;
        } else {
            let growth = crate::growth::prepare_growth(context);
            step.grew = growth.size > context.size;
            // Not while the city builds it.
            let missing = growth.blocked_by.filter(|_| person);
            let missing = missing.filter(|&i| self.cities[index].building != -(i as i8));
            step.told.extend(missing.map(CityTold::NeedsToGrow));
            self.cities[index].size = growth.size as u16;
            self.cities[index].food_box = growth.food_box as u16;
        }
        // The size-two request `0x4c5f20` is inside growth `0x4c596b`.
        // The city pass's first forced refresh comes after growth returns.
        if chooses_production && step.grew && self.cities[index].size == 2 {
            self.ask_production(rules, index);
        }
        let refresh = if pollution {
            Self::refresh_city_totals
        } else {
            Self::city_totals
        };
        let pre = refresh(self, rules, index, false)?;
        if production_active {
            self.publish_production_totals(rules, index, &pre);
        }
        food_routes.refresh(&self.cities[index]);
        let surplus = pre.output.food
            - self.cities[index].size as u8 as i8 as i32 * rules.cosmic_food_per_citizen() as i32
            - pre.settlers * pre.settler_food;
        self.cities[index].food_box = (self.cities[index].food_box as i16 as i32 + surplus) as u16;
        let stores = i32::from(self.cities[index].food_box as i16);
        if person && food_low(i32::from(context.food_box), stores, surplus) {
            step.told.push(CityTold::FoodLow);
        }
        let rows = self.shield_rows(rules, civ);
        let old_item = self.cities[index].building;
        let flying = self.ship_launched(civ);
        step.built = self.production_step(rules, index);
        if let Some(built) = &step.built {
            let item = match *built {
                Built::Unit(unit) => i32::from(self.units[unit].type_id),
                Built::Improvement(id) => -i32::from(id),
                Built::Wonder(slot) => -40 - i32::from(slot),
            };
            self.city_news
                .push(crate::events::CityNews::Built { item, builder: civ });
            // At once, as the original asks its events (`0x4c660f`, `0x4c66aa`, `0x4c6f33`).
            let unit = match *built {
                Built::Unit(unit) => Some(unit),
                _ => None,
            };
            self.tell_scripts(crate::scripts::Hook::CityProduction {
                city: index,
                item,
                unit,
            });
        }
        // Check the production that just ran before a later chooser can change it.
        let holds_settler = chooses_production
            && step.built.is_none()
            && self.retained_size_one_settler(rules, index, rows);
        if chooses_production && self.cities[index].building != old_item {
            self.track_production_change(index, old_item);
        }
        if chooses_production && self.builds_ships(civ) && !flying && self.ship_launched(civ) {
            // `0x551eb9`: a ship under way needs no more parts, and every city of its civ chooses anew.
            for city in 0..self.cities.len() {
                if self.cities[city].owner & 15 == u16::from(civ) {
                    self.ask_production(rules, city);
                }
            }
        }
        match step.built {
            Some(Built::Wonder(wonder)) if production_active => {
                if chooses_production {
                    self.ask_production(rules, index);
                }
                self.choose_after_wonder(rules, index, wonder);
            }
            Some(Built::Unit(_) | Built::Improvement(_)) if chooses_production => {
                self.ask_production(rules, index);
            }
            None if chooses_production
                && (self.unavailable_wonder_is_funded(rules, index, rows)
                    || self.useless_part_is_funded(rules, index, rows)) =>
            {
                self.ask_production(rules, index);
            }
            _ => {}
        }
        if chooses_production && !holds_settler {
            self.buy_native_production(rules, index, &pre, rows);
        }
        let gone = self.disband_city_units(rules, index, pre.output.shields, rows);
        if person {
            let kinds = gone.iter().map(|&unit| self.units[unit].type_id);
            step.told.extend(kinds.map(CityTold::Unsupported));
        }
        step.disbanded.extend(gone);
        let post = refresh(self, rules, index, true)?;
        if production_active {
            self.publish_production_totals(rules, index, &post);
            self.like_governments(rules, index, &post);
        }
        food_routes.refresh(&self.cities[index]);
        // The original asks for a person's cities too (`0x4cb6ec`); only automated units would hear it.
        let asks_for_work = chooses_production || pollution && self.automation_works(civ);
        let work_scratch = asks_for_work.then(|| self.production_work_scratch(rules, index));
        // `0x5d75a8` is on from this totals pass to the end of the phase: a computer civ's city
        // tallies the pollution around it (`0x4c11bd`).
        if pollution {
            self.count_tally(index);
        }
        let mut intensity = self.pollution_intensity(rules, index).unwrap_or(0);
        let city = &self.cities[index];
        let transition = crate::happiness::transition(&crate::happiness::MoodTransitionInput {
            size: city.size as u8,
            owner: civ,
            government: self.governments[civ as usize],
            human: self.human_mask & (1 << civ) != 0,
            flags: city.flags,
            happy: post.mood.happy,
            unhappy: post.mood.unhappy,
            food: post.output.food,
            eaten: city.size as u8 as i8 as i32 * rules.cosmic_food_per_citizen() as i32
                + post.settlers * post.settler_food,
            net_shields: post.output.shields - post.support,
            surplus,
            taxes: post.finance.taxes,
            scenario: self.research_settings.flags & 128 != 0,
            scenario_flags: self.ai_state.scenario_flags.unwrap_or(0),
            growth_blocked: self
                .city_growth_context(rules, index)?
                .blocking_improvement()
                .is_some(),
        });
        step.grew |= transition.size > city.size as u8;
        let old_flags = city.flags;
        if person {
            step.told.extend(city_told::mood(old_flags, &transition));
        }
        let asks_in_disorder = old_flags & transition.flags & 1 != 0;
        let asks_for_mood = chooses_production && transition.choose_production;
        if asks_for_mood && asks_in_disorder {
            // `0x4c9ae7` asks before applying the repeated-disorder bits. Keep
            // chooser effects on flags unrelated to this mood transition.
            self.ask_production(rules, index);
            let changed = old_flags ^ transition.flags;
            let flags = &mut self.cities[index].flags;
            *flags = (*flags & !changed) | (transition.flags & changed);
        } else {
            self.cities[index].flags = transition.flags;
        }
        self.cities[index].size = transition.size as u16;
        if asks_for_mood && !asks_in_disorder {
            self.ask_production(rules, index);
        }
        if transition.revolution {
            self.ai_state.civ_flags[civ as usize] &= !1;
            step.revolution = self.force_human_anarchy(rules, civ);
            self.ai_state.civ_flags[civ as usize] |= 1;
            if let Some(last) = self
                .cities
                .iter()
                .rfind(|c| c.city_id != 0 && c.map_id == 0 && c.owner & 15 == civ as u16)
            {
                food_routes.refresh(last);
            }
            // The refresh `0x5253be` of every own city leaves the last one's intensity.
            if step.revolution {
                intensity = (0..self.cities.len())
                    .rfind(|&k| {
                        let c = &self.cities[k];
                        c.city_id != 0 && c.map_id == 0 && c.owner & 15 == civ as u16
                    })
                    .and_then(|k| self.pollution_intensity(rules, k))
                    .unwrap_or(intensity);
            }
        }
        // 0x4ca000: anarchy contributes no research. The Chieftain human
        // bonus doubles science toward an advance known by another civ.
        // In fear of a person's ship a computer learns twice as fast until it can build every part.
        if self.governments[civ as usize] != 0 {
            let mut science = post.finance.science;
            let target = self.research[civ as usize].target;
            if self.difficulty == 0
                && self.human_mask & (1 << civ) != 0
                && (0..tot_kit::MOST_ADVANCES as i16).contains(&target)
                && target != 89
                && self
                    .techs
                    .iter()
                    .any(|b| b[target as usize / 8] & (1 << (target as usize % 8)) != 0)
            {
                science *= 2;
            }
            if self.hurries_to_space(rules, civ) {
                science *= 2;
            }
            step.discovery = self.add_research(rules, civ, science).map(|t| (civ, t));
            if chooses_production && step.discovery.is_some() {
                self.choose_production_after_discovery(rules, civ);
            }
        }
        if pollution && self.human_mask & (1 << civ) != 0 {
            step.pollution = self.pollute_from_city(rules, index, intensity);
        }
        step.account = self.process_city_treasury(rules, index, post.finance.taxes);
        for &improvement in &step.account.sold {
            let cost = rules.improvement_cost(improvement).unwrap_or(0) as i32;
            let told = CityTold::Sold(improvement as u8, cost.wrapping_mul(rows));
            step.told.push(told);
        }
        if let Some(scratch) = work_scratch {
            // `0x4cb6ec` asks for work after mood, research and upkeep.
            self.production_city_work_requests(rules, index, scratch);
        }
        if production_active {
            self.note_city_mood(index, post.mood.happy - post.mood.unhappy);
            self.finish_production_city(civ, index);
        }
        Some(step)
    }

    fn unavailable_wonder_is_funded(&self, rules: &Rules, index: usize, rows: i32) -> bool {
        let city = &self.cities[index];
        let improvement = -i32::from(city.building);
        let Ok(wonder) = usize::try_from(improvement - FIRST_WONDER) else {
            return false;
        };
        // `0x4c7967` only asks after the existing box reaches the wonder cost.
        self.wonders.get(wonder).is_some_and(|&place| place != -1)
            && rules
                .improvement_cost(improvement as usize)
                .is_some_and(|cost| i32::from(city.shield_box) >= cost as i32 * rows)
    }

    fn choose_after_wonder(&mut self, rules: &Rules, builder: usize, wonder: u8) {
        let item = -(FIRST_WONDER as i8 + wonder as i8);
        let active_civ = (self.cities[builder].owner & 15) as u8;
        // `0x4c8117` scans in slot order and all rivals see the builder's
        // retained totals. A previous chooser can already have changed a rival.
        for index in 0..self.cities.len() {
            let city = &self.cities[index];
            if index != builder
                && city.city_id != 0
                && city.map_id == 0
                && city.building == item
                && self.runs_native_production((city.owner & 15) as u8)
            {
                self.ask_production_during(rules, index, active_civ);
            }
        }
    }
}
