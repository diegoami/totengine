//! Targets: a setting of a civ's character ([`crate::character`]). **Engine policy, ours: the original's AI does not
//! know which cities are objectives.** No line of it runs for a civ without the setting.
//!
//! The strategy pass writes notes of places to attack (kind 0), worth 2 to 4, and sends each idle attacker to the
//! one with the least way for its worth. With `target K V` the civ gets such notes worth V, once its own pass is
//! done, for the K enemy objective cities nearest to a city of its own. The next pass sends its armies by them,
//! by its own arithmetic. Enemies are those it is at war with, and the barbarians.

use crate::WorldState;
use tot_kit::Rules;

/// City flags: an objective and a major objective.
const OBJECTIVES: u32 = 0x1400_0000;
/// The kind of the notes attackers go by, which is their role.
const ATTACK: i32 = 0;

impl WorldState {
    pub(super) fn note_targets(&mut self, rules: &Rules, civ: u8) {
        let Some(targets) = self.cast.of(usize::from(civ)).target else {
            return;
        };
        let places = self.enemy_objectives(civ);
        self.with_native_ai_notes(civ, |world, notes| {
            for (x, y) in places.into_iter().take(usize::from(targets.count)) {
                let (at, worth) = ((i32::from(x), i32::from(y)), i32::from(targets.worth));
                let civ = i32::from(civ);
                // A note of this kind sends nobody by itself.
                world.ai_note(rules, notes, civ, at, ATTACK, worth, 0, civ, &[]);
            }
        });
    }

    /// The objective cities of the civ's enemies, the nearest to a city of its own first.
    fn enemy_objectives(&self, civ: u8) -> Vec<(u16, u16)> {
        let tile = |(x, y): (u16, u16)| (i32::from(x), i32::from(y));
        let live = || self.cities.iter().filter(|c| c.city_id != 0);
        let own: Vec<_> = (live().filter(|c| c.owner & 15 == u16::from(civ)))
            .map(|c| tile((c.x, c.y)))
            .collect();
        let enemy = |owner: u8| {
            let word = self.diplomacy[usize::from(civ)][usize::from(owner & 7)];
            owner != civ && (owner == 0 || word & super::relations::WAR != 0)
        };
        let mut out: Vec<_> = live()
            .filter(|c| c.flags & OBJECTIVES != 0 && enemy((c.owner & 15) as u8))
            .filter_map(|c| {
                let at = (c.x, c.y);
                let way = own.iter().map(|&o| self.half_distance(o, tile(at))).min()?;
                Some((way, at))
            })
            .collect();
        out.sort_unstable();
        out.into_iter().map(|c| c.1).collect()
    }
}

#[cfg(test)]
mod tests;
