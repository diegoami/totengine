//! Who moves first in a scenario that begins: the player, and the civs before the player's not at all in that round.
//!
//! The original's round goes through the civs in their order and passes over those before the one in `0x5d1570`
//! (`0x4745a5`; *native probe* up to the choice of the first civ, `tools/scenario_opening_check.py`). The loader of a file
//! puts its player there (`0x461d6c`), and who chooses another civ for a scenario that one (*static*, `0x4fb596`). Once that civ has
//! had its turn the word is 0 again (`0x474cde`), so each later round is whole. The barbarians, civ 0, are passed over too.
//!
//! A game nobody plays begins with the player whom the file names. New games of scenario files alone.
use crate::player::Game;

/// The correction by which the player begins.
pub(crate) const PLAYER_BEGINS: u64 = 536870912;

impl Game {
    /// The civ that would begin, if the round of this scenario has yet to start and another one would move before it.
    pub(crate) fn who_begins(&self) -> Option<u8> {
        let person = (1..8).find(|&c| self.world.is_human(c));
        let first = person.unwrap_or(self.about);
        let alive = |c: u8| self.world.civ_alive(c);
        let others = (1..first).any(alive);
        (self.opening && (1..8).contains(&first) && alive(first) && others).then_some(first)
    }

    /// Whether `civ` has no turn in this round.
    pub(crate) fn is_passed_over(&self, civ: u8) -> bool {
        civ < self.begins
    }
}

#[cfg(test)]
mod tests;
