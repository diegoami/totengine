//! What a player of ours can do besides moving armies: skills that any policy may call.
//!
//! **Engine policy, not the original's AI.** A skill sees the [`Observation`] of its civ, [`Closer`] included, and gives
//! ordinary orders at ordinary prices. No name, place or turn of a scenario stands in one: such numbers are the
//! caller's, for a character those of its sheet ([`crate::character::Plan`]).
//!
//! * [`purse`]: buildings that do not earn their keep become gold.
//! * [`odds`]: the chance of a battle, and who defends; asked, not ordered.
//! * [`envoys`]: Diplomats buy cities, first those that were lost.
//!
//! [`Closer`]: crate::player::Closer

pub(crate) mod envoys;
pub(crate) mod odds;
pub(crate) mod purse;

use crate::player::{Observation, Order};

/// Something a player can do.
pub(crate) trait Skill {
    /// The next order of this turn, or `None` when nothing is left to do.
    fn order(&mut self, obs: &Observation) -> Option<Order>;
}

#[cfg(test)]
mod tests;
