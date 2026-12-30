//! What a file says of its cities beside what the engine works out for them, for `tools/stored_values.py`: a scenario whose
//! cities all differ in the same way shows a rule that ours lacks.
//!
//! The original writes these values when it goes through a city, not when the file is saved. An author who has changed the map
//! or the Rules since leaves old ones, so a single difference proves nothing.

use tot_kit::{Rules, SaveFile};

/// The values compared, by their names.
pub const NAMES: [&str; 7] = [
    "food", "shields", "trade", "science", "taxes", "happy", "unhappy",
];

/// A living city of the file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CityValues {
    pub slot: usize,
    pub name: String,
    pub owner: u8,
    pub map: u16,
    /// By [`NAMES`]: the file's and ours.
    pub stored: [i32; 7],
    pub ours: [i32; 7],
}

/// The cities on all maps of the file, as a new game by these Rules has them on its first turn.
pub fn compare(save: &SaveFile, rules: &Rules) -> Vec<CityValues> {
    let mut rules = rules.clone();
    let maps = save.maps.len();
    let sixteen = crate::several_maps::any_sixteen(&rules, maps);
    let mut corrections =
        crate::air::useful_corrections(&rules) | crate::totpp::useful_corrections(&rules);
    let odd = crate::odd_rules::useful_corrections(&rules);
    if odd != 0 {
        corrections |= odd;
        crate::odd_rules::keep_bounds(&mut rules);
    }
    if sixteen {
        corrections |= crate::several_maps::SIXTEEN_GROUNDS;
    }
    let mut world = if maps > 1 {
        if sixteen {
            crate::several_maps::add_sixteen_grounds(&mut rules);
        } else {
            crate::several_maps::add_ground(&mut rules);
        }
        crate::several_maps::boot_all_maps(save, 1)
    } else {
        crate::boot(save, 1)
    };
    world.corrections = corrections;
    let slots = save.cities.iter().enumerate();
    slots
        .filter(|&(slot, _)| world.cities.get(slot).is_some_and(|c| c.city_id != 0))
        .map(|(slot, city)| {
            let output = world.city_output(&rules, slot);
            let money = world.city_finance(&rules, slot);
            let mood = world.city_happiness_with_luxuries(&rules, slot, money.luxuries);
            let word = |at: usize| i32::from(i16::from_le_bytes([city.raw[at], city.raw[at + 1]]));
            let byte = |at: usize| i32::from(city.raw[at]);
            CityValues {
                slot,
                name: city.name(),
                owner: city.raw[10],
                map: city.map_id(),
                stored: [
                    byte(82),
                    byte(83),
                    word(80),
                    word(76),
                    word(78),
                    byte(84),
                    byte(85),
                ],
                ours: [
                    output.food,
                    output.shields,
                    output.trade,
                    money.science,
                    money.taxes,
                    mood.happy,
                    mood.unhappy,
                ],
            }
        })
        .collect()
}
