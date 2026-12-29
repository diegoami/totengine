//! Calls the computer purchase block of the original production routine
//! (`0x4c821f..0x4c8b65`) in generated `original-units-1` turns.

use crate::ai_purchase::{
    Buyer, City, Item, Purchase, DEFENDER_LOST, FIRST_WONDER, NUCLEAR_MISSILE,
};
use crate::city_phase::CityTotals;
use crate::founding::ROLE_SETTLE;
use crate::movement::OCEAN_TERRAIN;
use crate::original_production::wrapper::Production;
use crate::strategy_tables::human_wonder_range;
use crate::WorldState;
use tot_kit::Rules;

impl WorldState {
    /// `0x4c65dd` returns before the purchase and its defender-loss flag clear
    /// when a size-one city holds a funded Settler at difficulty zero.
    pub(crate) fn retained_size_one_settler(&self, rules: &Rules, index: usize, rows: i32) -> bool {
        let city = &self.cities[index];
        if self.difficulty != 0 || city.size != 1 {
            return false;
        }
        let Some(unit) = self.unit_item(city.building) else {
            return false;
        };
        rules.unit_role(unit) == Some(ROLE_SETTLE)
            && rules
                .unit_cost(unit)
                .is_some_and(|cost| i32::from(city.shield_box as i16) >= cost as i32 * rows)
    }

    pub(crate) fn buy_native_production(
        &mut self,
        rules: &Rules,
        index: usize,
        totals: &CityTotals,
        rows: i32,
    ) {
        let city = &self.cities[index];
        let civ = (city.owner & 15) as u8;
        let Some(tile) = self.map.stored_index(city.x, city.y) else {
            return;
        };
        if city.city_id == 0 || city.map_id != 0 || !self.runs_native_production(civ) {
            return;
        }
        let net = if city.flags & 1 == 0 {
            (totals.output.shields - totals.support).max(0)
        } else {
            0
        };
        let owner = usize::from(civ);
        let mut city = self.purchase_city(index, tile, owner, totals, net);
        if city.asks_for_a_new_item() {
            self.ask_production(rules, index);
            // The chooser may switch the item, reset its stock, sell buildings
            // or bring a defender by airlift. The purchase reads the new state.
            city = self.purchase_city(index, tile, owner, totals, net);
        }
        if let Some(result) = self.native_purchase(rules, owner, &city, rows) {
            let paid = i64::from(self.purse(owner)) - i64::from(result.gold);
            self.cities[index].shield_box = result.stock as u16;
            self.treasury[owner] = (i64::from(self.treasury[owner]) - paid) as i32;
            let tally = &mut self.native_ai.as_mut().unwrap().tally;
            if paid > 0 {
                tally.production_payments += 1;
                tally.production_gold_spent += paid as u64;
                tally.production_wonder_payments +=
                    u64::from(-i32::from(city.item) >= FIRST_WONDER);
            } else {
                tally.production_gold_refunded += (-paid) as u64;
            }
            tally.production_almost_wonders += u64::from(result.almost_wonder);
        }
        // The epilogue keeps the lost-defender flag through the budget test.
        self.cities[index].flags &= !DEFENDER_LOST;
    }

    pub(in crate::native_ai) fn purchase_city(
        &self,
        index: usize,
        tile: usize,
        owner: usize,
        totals: &CityTotals,
        net: i32,
    ) -> City {
        let city = &self.cities[index];
        let policy = if self.map.terrain[tile] == OCEAN_TERRAIN {
            0
        } else {
            let ai = self.native_ai.as_ref().unwrap();
            ai.tables[owner].policy[usize::from(self.map.landmass[tile])]
        };
        // As at 0x57054f, any occupied tile with an owner counts. Ordinary
        // movement can leave the stored unit bit stale, so use the live stack.
        let defended = self.map.owner[tile] & 15 != 15
            && self.unit_head_at(i32::from(city.x), i32::from(city.y), false) >= 0;
        City {
            item: city.building,
            stock: city.shield_box as i16,
            flags: city.flags,
            defended,
            policy,
            net,
            shields: totals.output.shields,
            support: totals.support,
        }
    }

    pub(in crate::native_ai) fn native_purchase(
        &self,
        rules: &Rules,
        owner: usize,
        city: &City,
        rows: i32,
    ) -> Option<Purchase> {
        // Share the chooser's item-range and spaceship boundary.
        Production::from_code(i32::from(city.item)).ok()?;
        let ships = self.builds_ships(owner as u8);
        if (-38..=-36).contains(&city.item) && !ships {
            return None;
        }
        let mut item = Item {
            cost: 0,
            rows,
            role: -1,
            active: 0,
            unbuilt: false,
            group: [0; 3],
        };
        let cost = if let Ok(unit) = usize::try_from(city.item) {
            item.role = rules.unit_role(unit)? as i8;
            if city.item == NUCLEAR_MISSILE {
                // The native counter is a byte. Use live slots, as the
                // production chooser does for removals outside its own path.
                item.active = self
                    .units
                    .iter()
                    .take(crate::allocation::MOST_UNITS)
                    .filter(|u| {
                        u.id != 0 && usize::from(u.owner) == owner && usize::from(u.type_id) == unit
                    })
                    .count() as u8;
            }
            rules.unit_cost(unit)?
        } else {
            let improvement = -i32::from(city.item);
            if improvement >= FIRST_WONDER {
                let wonder = (improvement - FIRST_WONDER) as usize;
                let group = wonder / 7;
                let ai = self.native_ai.as_ref().unwrap();
                let wonders = std::array::from_fn(|civ| ai.tables[civ].wonders);
                let (fewest, most) = human_wonder_range(self.human_mask, &wonders);
                item.unbuilt = self.wonders[wonder] == -1;
                item.group = [wonders[owner][group], fewest[group], most[group]];
            }
            rules.improvement_cost(improvement as usize)?
        };
        item.cost = u8::try_from(cost).ok()?;
        let buyer = Buyer {
            gold: self.purse(owner),
            rival_gold: self.treasury[usize::from(self.research_settings.reference_civ)],
            rank: self.ai_state.power_ranks[usize::from(self.ai_state.power_reference)],
            difficulty: self.difficulty,
            human_ship: ships && (1..8).any(|c| self.is_human(c) && self.ship_begun(c)),
            space_race: ships && self.fears_a_ship(rules, owner as u8),
        };
        Some(city.purchase(&item, &buyer))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::city_phase::FoodRouteState;
    use crate::native_ai::tests::{config, rules};
    use crate::player::Order;
    use crate::production::Built;

    fn setup() -> (WorldState, Rules, u8, usize) {
        let rules = rules();
        let mut world = crate::newgame::generate(config(3), &rules).unwrap();
        let owner = world.living_civs()[0];
        let unit = world.units.iter().find(|unit| unit.owner == owner).unwrap();
        let city = world.create_city(&rules, owner, unit.x, unit.y).unwrap();
        world.start_turn(&rules);
        (world, rules, owner, city)
    }

    #[test]
    fn native_purchase_fills_the_wonder_box_for_the_next_city_phase() {
        let (mut world, rules, owner, city) = setup();
        world.begin_native_units(&rules, owner);
        let cost = world.shield_rows(&rules, owner) * rules.improvement_cost(40).unwrap() as i32;
        world.cities[city].building = -40;
        world.cities[city].shield_box = (cost - 10) as u16;
        world.treasury[usize::from(owner)] = 640;

        let mut baseline = world.clone();
        baseline.native_ai = None;
        let mut food_routes = FoodRouteState::default();
        let ordinary = baseline
            .run_city_phase(&rules, city, &mut FoodRouteState::default())
            .unwrap();
        let bought = world
            .run_city_phase(&rules, city, &mut food_routes)
            .unwrap();
        assert_eq!((ordinary.built, bought.built), (None, None));
        assert_eq!((world.wonders[0], baseline.wonders[0]), (-1, -1));
        assert!(i32::from(baseline.cities[city].shield_box) < cost);
        assert_eq!(i32::from(world.cities[city].shield_box), cost);
        assert!(world.treasury[usize::from(owner)] < baseline.treasury[usize::from(owner)]);
        let tally = world.native_ai.as_ref().unwrap().tally;
        assert_eq!(tally.production_payments, 1);
        assert_eq!(tally.production_wonder_payments, 1);
        assert_eq!(tally.production_almost_wonders, 1);
        let following = world
            .run_city_phase(&rules, city, &mut food_routes)
            .unwrap();
        assert_eq!(following.built, Some(Built::Wonder(0)));
        assert_eq!(world.wonders[0], city as i16);
    }

    /// The purchase counts what a plan leaves it, and is paid out of the whole.
    #[test]
    fn native_purchase_leaves_a_plans_reserve_alone() {
        let buy = |gold: i32, reserve: i32| {
            let (mut world, rules, owner, city) = setup();
            world.begin_native_units(&rules, owner);
            let cost =
                world.shield_rows(&rules, owner) * rules.improvement_cost(40).unwrap() as i32;
            world.cities[city].building = -40;
            world.cities[city].shield_box = (cost - 10) as u16;
            world.treasury[usize::from(owner)] = gold;
            let text = format!("character-1\nscenario 0123456789abcdef\n{owner} purse {reserve}");
            world.cast = crate::character::Sheet::parse(&text).unwrap().cast;
            world
                .run_city_phase(&rules, city, &mut FoodRouteState::default())
                .unwrap();
            let tally = world.native_ai.as_ref().unwrap().tally;
            let left = world.treasury[usize::from(owner)];
            (left, tally.production_gold_spent)
        };
        let (left, spent) = buy(640, 0);
        assert!(spent > 0);
        assert_eq!(buy(640 + 500, 500), (left + 500, spent));
        assert_eq!(buy(640, 640).1, 0);
    }

    #[test]
    fn native_purchase_reprices_the_chooser_answer_in_an_empty_city() {
        let (mut world, rules, owner, city) = setup();
        for slot in 0..world.units.len() {
            if world.units[slot].id != 0 && world.units[slot].owner == owner {
                world.remove_land_unit(slot);
            }
        }
        world.apply_order(&rules, None, owner, Order::UnitAi);
        world.cities[city].building = -40;
        world.cities[city].shield_box = 4;
        world.cities[city].flags &= !DEFENDER_LOST;
        world.treasury[usize::from(owner)] = 128;
        world.difficulty = 0;
        let totals = world.refresh_city_totals(&rules, city, false).unwrap();
        world.publish_production_totals(&rules, city, &totals);
        let rows = world.shield_rows(&rules, owner);
        world.buy_native_production(&rules, city, &totals, rows);

        // The undefended city chooses Guards (2), and the starting stock is
        // eligible for the emergency budget of 128 / 8 rather than 128 / 64.
        assert_eq!(world.cities[city].building, 2);
        assert_eq!(world.cities[city].shield_box, 20);
        assert_eq!(world.treasury[usize::from(owner)], 112);
        let tally = world.native_ai.as_ref().unwrap().tally;
        assert_eq!(tally.production_switches, 1);
        assert_eq!(tally.production_payments, 1);
        assert_eq!(tally.production_gold_spent, 16);
    }

    #[test]
    fn native_purchase_keeps_defender_loss_through_the_budget_test() {
        let (mut world, rules, owner, city) = setup();
        world.begin_native_units(&rules, owner);
        world.cities[city].building = 2;
        world.cities[city].shield_box = 4;
        world.cities[city].flags |= DEFENDER_LOST;
        world.treasury[usize::from(owner)] = 128;
        world.difficulty = 0;
        let totals = world.refresh_city_totals(&rules, city, false).unwrap();
        world.publish_production_totals(&rules, city, &totals);
        let rows = world.shield_rows(&rules, owner);
        let point = &world.cities[city];
        let tile = world.map.stored_index(point.x, point.y).unwrap();
        assert!(
            world
                .purchase_city(city, tile, usize::from(owner), &totals, 1)
                .defended
        );

        world.buy_native_production(&rules, city, &totals, rows);

        assert_eq!(world.cities[city].building, 2);
        assert_eq!(world.cities[city].shield_box, 20);
        assert_eq!(world.treasury[usize::from(owner)], 112);
        assert_eq!(world.cities[city].flags & DEFENDER_LOST, 0);
    }

    #[test]
    fn native_purchase_skips_a_funded_settler_held_at_size_one_on_chieftain() {
        let (mut world, rules, owner, city) = setup();
        world.apply_order(&rules, None, owner, Order::UnitAi);
        let cost = world.shield_rows(&rules, owner) * rules.unit_cost(0).unwrap() as i32;
        let stock = (cost + 10) as u16;
        world.cities[city].building = 0;
        world.cities[city].shield_box = stock;
        world.cities[city].flags |= DEFENDER_LOST;
        world.treasury[usize::from(owner)] = 128;
        let mut higher_difficulty = world.clone();
        world.difficulty = 0;
        let choices = world.native_ai.as_ref().unwrap().tally.production_choices;
        let mut baseline = world.clone();
        baseline.native_ai = None;

        let ordinary = baseline
            .run_city_phase(&rules, city, &mut FoodRouteState::default())
            .unwrap();
        let experimental = world
            .run_city_phase(&rules, city, &mut FoodRouteState::default())
            .unwrap();

        assert_eq!((ordinary.built, experimental.built), (None, None));
        let held = &world.cities[city];
        assert_eq!((held.size, held.building), (1, 0));
        assert_eq!(held.flags & DEFENDER_LOST, DEFENDER_LOST);
        assert_eq!(held.shield_box, baseline.cities[city].shield_box);
        assert!(held.shield_box >= stock);
        assert_eq!(world.treasury, baseline.treasury);
        let tally = world.native_ai.as_ref().unwrap().tally;
        assert_eq!(tally.production_choices, choices);
        assert_eq!(tally.production_payments, 0);
        assert_eq!(tally.production_gold_refunded, 0);

        higher_difficulty
            .run_city_phase(&rules, city, &mut FoodRouteState::default())
            .unwrap();
        assert_eq!(higher_difficulty.cities[city].flags & DEFENDER_LOST, 0);
    }
}
