//! Original unit-slot selection (`0x56a2d9..0x56a3d7`).
use crate::{Unit, WorldState};
use tot_kit::Rules;

/// As many units as any game can have: ToTPP's `MaxUnits` in the installed `TOTPP.ini`. A slot fits the 16 bits of
/// [`crate::Unit::carrier`] and of the stacks.
pub(crate) const MOST_UNITS: usize = 4096;
/// The number of cities of ToTPP's own settings (`MaxCities`).
pub(crate) const MOST_CITIES: usize = 1024;

impl WorldState {
    /// The units this game can have. ToTPP writes its number over the original's 2,048 and, by the same steps, over what
    /// stays free for military units and computers (*static*, `0x10002e13`). Here games with scripts have it.
    pub(crate) fn most_units(&self) -> usize {
        if self.corrections & crate::scripts::SCRIPTS != 0 {
            MOST_UNITS
        } else {
            2048
        }
    }

    /// The cities this game can have: the original's 255, or ToTPP's number in games with scripts (`0x10002e13` too).
    pub(crate) fn most_cities(&self) -> usize {
        if self.corrections & crate::scripts::SCRIPTS != 0 {
            MOST_CITIES
        } else {
            255
        }
    }

    pub(crate) fn available_unit_slot(
        &self,
        rules: &Rules,
        owner: u8,
        type_id: usize,
    ) -> Option<usize> {
        let civ = owner as usize;
        if civ >= 8 || type_id >= rules.unit_names().len() {
            return None;
        }
        let free = self.units.iter().position(|u| u.id == 0);
        if free.is_none() {
            let military = self
                .units
                .iter()
                .filter(|u| {
                    u.id != 0
                        && u.owner == owner
                        && rules.unit_role(u.type_id as usize).unwrap_or(0) <= 4
                })
                .count();
            let limit = self.most_units();
            if self.units.len() >= limit
                || military > limit - 100
                || (self.human_mask & (1 << civ) == 0 && self.units.len() >= limit - 8)
            {
                return None;
            }
        }
        Some(free.unwrap_or(self.units.len()))
    }

    /// Reuse the first deleted slot before appending. Capacity checks only
    /// apply to new slots; the original reserves the final eight for humans.
    /// Engine identities preserve the imported values and advance monotonically
    /// rather than reproducing the original loader's transient renumbering.
    pub(crate) fn allocate_unit(&mut self, rules: &Rules, mut unit: Unit) -> Option<usize> {
        let idx = self.available_unit_slot(rules, unit.owner, unit.type_id as usize)?;
        let max = self.units.iter().map(|u| u.id).max().unwrap_or(0);
        self.next_unit_id = self.next_unit_id.max(max.wrapping_add(1));
        unit.id = self.next_unit_id;
        self.next_unit_id = self.next_unit_id.wrapping_add(1);
        // The placement `0x569856` gives the tile to a new unit's owner when no unit of that owner
        // stands there yet (an owner byte outside 0..8 leaves the nibble 0xf).
        let stacked = self
            .units
            .iter()
            .any(|u| u.id != 0 && (u.x, u.y) == (unit.x, unit.y) && u.owner == unit.owner);
        if !stacked {
            let nibble = if unit.owner <= 8 { unit.owner } else { 0xf };
            if let Some(tile) = self
                .map
                .stored_index(unit.x, unit.y)
                .and_then(|t| self.map.owner.get_mut(t))
            {
                *tile = nibble;
            }
        }
        // Original creation inserts at the stack head (live hut fixture).
        for existing in self
            .units
            .iter_mut()
            .filter(|u| u.id != 0 && (u.x, u.y) == (unit.x, unit.y))
        {
            existing.stack_pos = existing.stack_pos.saturating_add(1);
        }
        unit.stack_pos = 0;
        if let Some(slot) = self.units.get_mut(idx) {
            *slot = unit;
        } else {
            self.units.push(unit);
        }
        self.track_production_unit_allocation(rules, idx);
        let owner = self.units[idx].owner;
        self.refresh_native_unit_notes(rules, idx, owner);
        Some(idx)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const RULES: &str = "@UNITS\nWarrior,nil,0,1.,0,1a,1d,1h,1f,1,0,1,nil,000000000000000\nSettler,nil,0,1.,0,0a,1d,1h,1f,1,0,5,nil,000000000000000\n";

    #[test]
    fn original_slot_decisions_and_wide_live_ids() {
        let rules = tot_kit::parse_rules(RULES);
        let mut cases = 0;
        for line in include_str!("../../../docs/evidence/unit-slot-vectors.txt")
            .lines()
            .filter(|l| !l.starts_with('#'))
        {
            let v: Vec<i32> = line
                .split_whitespace()
                .map(|s| s.parse().unwrap())
                .collect();
            let mut w = crate::boot(&crate::tests_support::synthetic_save(), 1);
            let template = w.units[0].clone();
            w.units = (0..v[0])
                .map(|i| Unit {
                    id: if i == v[3] { 0 } else { 65536 + i as u32 },
                    owner: 1,
                    type_id: if i < v[2] { 0 } else { 1 },
                    ..template.clone()
                })
                .collect();
            w.human_mask = if v[1] != 0 { 2 } else { 0 };
            assert_eq!(
                w.available_unit_slot(&rules, 1, 0).map_or(-1, |i| i as i32),
                v[4],
                "{line}"
            );
            cases += 1;
        }
        assert_eq!(cases, 124);
    }

    /// ToTPP's many cities: a number beyond a byte is a home like any other, alone where scripts play.
    #[test]
    fn a_home_can_be_beyond_a_byte() {
        let rules = tot_kit::parse_rules(RULES);
        let mut save = crate::tests_support::synthetic_save();
        let third = save.units[0].clone();
        save.units.push(third);
        for (slot, word) in [(0, 300u16), (1, 255), (2, 0xffff)] {
            save.units[slot].raw[18..20].copy_from_slice(&word.to_le_bytes());
        }
        let homes = |save: &tot_kit::SaveFile| {
            let world = crate::boot(save, 1);
            [0, 1, 2].map(|u| world.units[u].home)
        };
        save.version = 0x32;
        assert_eq!(homes(&save), [300 & 0xff, crate::NO_HOME, crate::NO_HOME]);
        save.version = 0x33;
        assert_eq!(homes(&save), [300, 255, crate::NO_HOME]);

        let mut w = crate::boot(&save, 1);
        let mut marks = std::collections::HashSet::new();
        for home in [0, 44, 254, 255, 256, 300, 511, 1023, crate::NO_HOME] {
            w.units[0].home = home;
            assert!(marks.insert(w.checksum()), "home {home} looks like another");
        }

        for (bits, most) in [(0, 255), (crate::scripts::SCRIPTS, MOST_CITIES)] {
            w.corrections = bits;
            let mut town = w.cities[0].clone();
            town.city_id = 5;
            w.cities = vec![town.clone(); most - 1];
            assert_eq!(w.available_city_slot(), Some(most - 1));
            w.cities.push(town);
            assert_eq!(w.available_city_slot(), None);
        }
        w.map.improvements.fill(2);
        w.map.owner.fill(1);
        // A caravan's new home is the last of them, whole.
        let last = MOST_CITIES - 1;
        for c in &mut w.cities {
            c.city_id = 0;
        }
        (w.cities[last].city_id, w.cities[last].owner) = (9, 1);
        let (x, y) = (w.cities[last].x, w.cities[last].y);
        assert_eq!(w.original_home(1, x, y), last as u16);
        let u = &mut w.units[0];
        (u.owner, u.x, u.y, u.type_id, u.id) = (1, x, y, 2, 77);
        u.home = crate::NO_HOME;
        assert_eq!(w.rehome_unit(&rules, 1, 0), Ok(last));
        assert_eq!(w.units[0].home, last as u16);
    }

    #[test]
    fn deleted_slots_reuse_indices_without_reusing_identities() {
        let rules = tot_kit::parse_rules(RULES);
        let mut w = crate::boot(&crate::tests_support::synthetic_save(), 1);
        let mut unit = w.units[0].clone();
        unit.owner = 1;
        unit.type_id = 0;
        w.units = vec![unit.clone()].into();
        w.units[0].id = 65536;
        w.next_unit_id = 65537;
        assert_eq!(w.allocate_unit(&rules, unit.clone()), Some(1));
        assert_eq!(w.units[1].id, 65537);
        w.units[1].id = 0;
        assert_eq!(w.allocate_unit(&rules, unit), Some(1));
        assert_eq!(w.units[1].id, 65538);
        assert_eq!(w.units.len(), 2);
        let mut record = tot_kit::UnitRecord { raw: [0; 40] };
        record.raw[30..34].copy_from_slice(&65536u32.to_le_bytes());
        assert_eq!(record.id(), 65536);
        let mut city = tot_kit::CityRecord { raw: [0; 92] };
        city.raw[86..90].copy_from_slice(&65536u32.to_le_bytes());
        assert_eq!(city.city_id(), 65536);
    }
}
