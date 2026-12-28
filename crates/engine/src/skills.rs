//! What a player of ours can do besides moving armies: skills that any policy may call.
//!
//! **Engine policy, not the original's AI.** A skill sees the [`Observation`] of its civ, [`Closer`] included, and gives
//! ordinary orders at ordinary prices. No name, place or turn of a scenario stands in one: such numbers are the
//! caller's, for a character those of its sheet ([`crate::character::Plan`]).
//!
//! * [`purse`]: buildings that do not earn their keep become gold.
//! * [`envoys`]: Diplomats buy cities, first those that were lost.
//!
//! [`Closer`]: crate::player::Closer

pub(crate) mod envoys;
pub(crate) mod purse;

use crate::player::{Observation, Order};

/// The end of a game with a deadline: what is worth nothing after it goes while it still buys something.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct End {
    /// The last turn with orders.
    pub last: i16,
    /// How many turns, that one among them, belong to it.
    pub turns: i16,
}

impl End {
    /// The turns after this one, if the end has come.
    pub(crate) fn left(self, turn: i16) -> Option<i16> {
        let left = self.last - turn;
        (0..self.turns).contains(&left).then_some(left)
    }
}

/// Something a player can do.
pub(crate) trait Skill {
    /// The next order of this turn, or `None` when nothing is left to do.
    fn order(&mut self, obs: &Observation) -> Option<Order>;
}

#[cfg(test)]
mod tests;
