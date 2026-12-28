//! What a scenario's file knows better than its Rules, or than a count of its own that has grown old, as the original has it.
//!
//! * **How each unit type goes from map to map.** The original reads the folder's Rules and then puts the four masks of each
//!   type back that the file holds (*static*, `0x461401..0x461485`; the links between maps stay those of the Rules, for
//!   nothing in the loader writes `0x5f5380`). An author may have changed them in the file alone: Napoléon's Rules let no unit
//!   cross, its file all the French on foot and horse and their allies.
//! * **How many people the player's civ has.** The original counts a civ's cities in its strategy pass at the start of its turn
//!   (`0x505df1`; the sum `0x507794..0x507908`, native, `docs/evidence/README.md`), the player's as well. Here that pass runs
//!   on a copy, so the number in the file would hold through the first round. The loot of a city goes by it (`0x53adc6`): in
//!   Napoléon, whose file says 1 for France, the first city lost would cost all her gold.
//!
//! New games of scenario files alone, where one of the two makes a difference.
use crate::player::Game;
use crate::WorldState;
use tot_kit::Rules;

/// The correction by which a new game goes by both.
pub(crate) const AS_FILED: u32 = 268435456;

impl WorldState {
    /// The size of all cities of `civ` together, as the original adds them.
    fn people(&self, civ: usize) -> i16 {
        let own = |c: &&crate::City| {
            c.city_id != 0
                && usize::from(c.owner & 15) == civ
                && self.map.stored_index(c.x, c.y).is_some()
        };
        let sizes = self.cities.iter().filter(own);
        sizes.fold(0i16, |sum, c| sum.wrapping_add((c.size as u8 as i8).into()))
    }

    /// The civs of persons whose people are counted wrongly, and how many they are.
    fn miscounted(&self) -> impl Iterator<Item = (usize, i16)> + '_ {
        let persons = (1..8usize).filter(|&c| self.is_human(c as u8));
        persons
            .map(|c| (c, self.people(c)))
            .filter(|&(c, people)| people != self.ai_state.population[c])
    }
}

impl Game {
    /// The masks of the file on the Rules of a game on several maps; on one map nobody crosses.
    pub(crate) fn go_as_filed(&self, rules: &mut Rules) {
        if self.world.map.maps() > 1 {
            rules.set_unit_transports(&self.filed_transports);
        }
    }

    /// Whether the file's masks let some type go another way than the Rules do: by a link between two maps of this game.
    fn crosses_otherwise(&self) -> bool {
        let maps = self.world.map.maps();
        let links = self.rules.transport_relationships();
        let joins = |&(a, b): &(u8, u8)| a != b && usize::from(a.max(b)) < maps;
        let links = links.iter().enumerate().filter(|(_, link)| joins(link));
        let of_use = links.fold(0u16, |all, (i, _)| all | 1 << i);
        let types = (self.filed_transports.iter().enumerate()).take(self.rules.unit_count());
        let mut differing = types.flat_map(|(id, masks)| {
            let ruled = (3..6).map(move |field| self.rules.unit_map_field(id, field));
            ruled.zip(&masks[1..])
        });
        differing.any(|(ruled, filed)| (ruled ^ filed) & of_use != 0)
    }

    /// Whether [`AS_FILED`] makes a difference.
    pub(crate) fn is_filed_otherwise(&self) -> bool {
        self.opening && (self.world.miscounted().next().is_some() || self.crosses_otherwise())
    }

    pub(crate) fn begin_as_filed(&mut self) {
        let mut rules = std::mem::take(&mut self.rules);
        self.go_as_filed(&mut rules);
        self.rules = rules;
        // Who has read them already reads them again.
        self.rules_news = 0xff;
        let counted: Vec<_> = self.world.miscounted().collect();
        for (civ, people) in counted {
            self.world.ai_state.population[civ] = people;
        }
    }
}

#[cfg(test)]
mod tests;
