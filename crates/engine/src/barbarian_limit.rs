//! The barbarians' cities stop where their army is large enough (`0x4c62e8..0x4c63b0`).
//!
//! While more than 16 of their units of role 4 or less are on a landmass, their cities there that have a unit in them lose
//! all their shields before anything is completed; an empty city goes on. The count (`0x5f6a70`) is that of the strategy pass
//! `0x506bb1`, which runs after the civ's cities, so production goes by the army of the turn before. ToTPP's row
//! `BarbOffensiveUnitLimit` puts another number in the place of 16, and none for -1.
//!
//! Native: `tools/totpp_limits_check.py` for the block, `strategy_tables` for the count. It holds in games that have
//! the correction [`crate::native_ai::EVERY_LAND_ROLE`]; in older ones there is no limit.
//!
//! Engine policy: before the barbarians' first turn here nothing has been counted, so nothing stops. The original adds 1 where
//! one of them steps onto a landmass that had none, which cannot pass a limit above 0 and is left out.

use tot_kit::Rules;

use crate::native_ai::EVERY_LAND_ROLE;
use crate::WorldState;

const BARBARIANS: u16 = 0;
/// The last role that counts as military.
const TRANSPORT: usize = 4;

impl WorldState {
    /// Count the barbarians' army on each landmass, when their cities have had their turn.
    pub(crate) fn count_barbarians(&mut self, rules: &Rules) {
        if self.corrections & EVERY_LAND_ROLE == 0 {
            return;
        }
        let mut army = Box::new([0u16; 256]);
        for u in self.units.iter().filter(|u| u.id != 0 && u.owner == 0) {
            let kind = usize::from(u.type_id);
            let military = rules
                .unit_role(kind)
                .is_some_and(|r| usize::from(r) <= TRANSPORT)
                && rules.unit_attack(kind).unwrap_or(0) < 99;
            let ashore = self
                .map
                .stored_index(u.x, u.y)
                .filter(|&t| self.map.terrain[t] & 0x0f != crate::movement::OCEAN_TERRAIN);
            if let (true, Some(tile)) = (military, ashore) {
                let on = &mut army[usize::from(self.map.landmass[tile])];
                *on = on.wrapping_add(1);
            }
        }
        self.barbarians_ashore = Some(army);
    }

    /// Whether city `index` loses its shields to the limit.
    pub(crate) fn barbarians_are_enough(&self, rules: &Rules, index: usize) -> bool {
        let city = &self.cities[index];
        if city.owner & 15 != BARBARIANS || self.corrections & EVERY_LAND_ROLE == 0 {
            return false;
        }
        let (Some(army), Some(tile)) = (
            &self.barbarians_ashore,
            self.map.stored_index(city.x, city.y),
        ) else {
            return false;
        };
        let Some(limit) = self.barbarian_limit(rules) else {
            return false;
        };
        u32::from(army[usize::from(self.map.landmass[tile])]) > limit
            && self.map.owner[tile] & 15 != 15
            && self.unit_head_at(i32::from(city.x), i32::from(city.y), false) >= 0
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::totpp::SCENARIO_LIMITS;

    /// A city of civ 1's that wants far more than it holds, with a unit in it.
    fn world(row: &str) -> (WorldState, Rules) {
        let (mut w, mut rules) = crate::city_production::tests::authored_city(20, 10);
        if !row.is_empty() {
            crate::totpp::tests::add(&mut rules, row);
        }
        w.corrections = EVERY_LAND_ROLE | SCENARIO_LIMITS;
        w.cities[1].building = 0;
        w.cities[1].shield_box = 37;
        let (x, y) = (w.cities[1].x, w.cities[1].y);
        let save = crate::tests_support::synthetic_save();
        let mut unit = crate::boot(&save, 1).units[0].clone();
        (unit.id, unit.type_id, unit.owner, unit.stack_pos) = (1, 0, 1, 0);
        (unit.x, unit.y) = (x, y);
        w.units.push(unit);
        let tile = w.map.stored_index(x, y).unwrap();
        (w.map.terrain[tile], w.map.landmass[tile]) = (2, 9);
        w.map.improvements[tile] |= 1;
        w.map.owner[tile] = 1;
        (w, rules)
    }

    /// Every native line of `tools/totpp_limits_check.py` about barbarians, in a whole production of the city.
    #[test]
    fn native_barbarian_limit() {
        let report = include_str!("../../../docs/evidence/totpp-limits.json");
        let key = "\"barbarians: row, owner, units there, guarded, shields left of 37\":";
        let lines = report.split_once(key).unwrap().1;
        let lines: String = lines.chars().filter(|c| !c.is_whitespace()).collect();
        let lines = lines[2..].split_once("]]").unwrap().0;
        let (mut stopped, mut all) = (0, 0);
        for line in lines.split("],[") {
            let f: Vec<&str> = line.split(',').collect();
            let row = match f[0] {
                "null" => String::new(),
                row => format!("BarbOffensiveUnitLimit, {row}"),
            };
            let (mut w, rules) = world(&row);
            let owner: u16 = f[1].parse().unwrap();
            w.cities[1].owner = owner;
            w.units[0].owner = owner as u8;
            if f[3] == "false" {
                w.remove_land_unit(0);
            }
            w.barbarians_ashore = Some(Box::new([f[2].parse().unwrap(); 256]));
            let ends = f[4] == "0";
            assert_eq!(w.barbarians_are_enough(&rules, 1), ends, "{line}");
            let mut old = w.clone();
            w.production_step(&rules, 1);
            assert_eq!(w.cities[1].shield_box == 0, ends, "{line}");
            // No older game has the limit.
            old.corrections = SCENARIO_LIMITS;
            old.production_step(&rules, 1);
            assert!(old.cities[1].shield_box >= 37, "{line}");
            (stopped, all) = (stopped + usize::from(ends), all + 1);
        }
        assert_eq!((stopped, all), (20, 180));
    }

    /// Who is counted: the barbarians' units of role 4 or less ashore, but for missiles, landmass by landmass, and when: at
    /// the end of their cities' turn.
    #[test]
    fn the_army_is_counted_ashore() {
        let (mut w, mut rules) = world("");
        let at = (w.units[0].x, w.units[0].y);
        let tile = w.map.stored_index(at.0, at.1).unwrap();
        let land = usize::from(w.map.landmass[tile]);
        w.units[0].owner = 0;
        let count = |w: &mut WorldState, rules: &Rules| {
            w.count_barbarians(rules);
            w.barbarians_ashore.as_ref().map(|a| a[land])
        };
        assert_eq!(count(&mut w, &rules), Some(1));
        for (column, value, counted) in [(11, "4", 1), (11, "5", 0), (11, "0", 1), (5, "99a", 0)] {
            rules.sections.get_mut("UNITS").unwrap().rows[0][column] = value.into();
            assert_eq!(count(&mut w, &rules), Some(counted), "{column} {value}");
        }
        rules.sections.get_mut("UNITS").unwrap().rows[0][5] = "1a".into();
        w.units[0].owner = 1;
        assert_eq!(count(&mut w, &rules), Some(0));
        w.units[0].owner = 0;
        let terrain = std::mem::replace(&mut w.map.terrain[tile], crate::movement::OCEAN_TERRAIN);
        assert_eq!(count(&mut w, &rules), Some(0));
        w.map.terrain[tile] = terrain;
        w.barbarians_ashore = None;
        w.city_passes(&rules);
        assert_eq!(w.barbarians_ashore.as_ref().map(|a| a[land]), Some(1));
        (w.barbarians_ashore, w.corrections) = (None, 0);
        w.city_passes(&rules);
        assert!(w.barbarians_ashore.is_none());
    }
}
