//! What a player of ours can do besides moving armies: skills that any policy may call.
//!
//! **Engine policy, not the original's AI.** A skill sees the [`Observation`] of its civ, [`Closer`] included, and gives
//! ordinary orders at ordinary prices. No name, place or turn of a scenario stands in one: such numbers are the
//! caller's, for a character those of its sheet ([`crate::character::Plan`]).
//!
//! * [`purse`]: buildings that do not earn their keep become gold.
//! * [`strike`]: aircraft strike what they can beat and fly home; helicopters take a city that is empty.
//! * [`odds`]: the chance of a battle, and who defends; asked, not ordered.
//! * [`landing`]: soldiers go over the sea in waves, and the ships come back for the next.
//! * [`keep`]: a unit whose death loses the game stays far from the enemy.
//! * [`envoys`]: Diplomats buy cities, first those that were lost.
//!
//! [`Closer`]: crate::player::Closer

pub(crate) mod envoys;
pub(crate) mod keep;
#[allow(dead_code)] // For the characters.
pub(crate) mod landing;
pub(crate) mod odds;
pub(crate) mod purse;
pub(crate) mod strike;
pub(crate) mod tiles;

use crate::placement::diamond_distance;
use crate::player::{Observation, Order, UnitView};

/// A place on the map.
pub(crate) type Tile = (u16, u16);

const NEIGHBOURS: [(i32, i32); 8] = [
    (1, -1),
    (2, 0),
    (1, 1),
    (0, 2),
    (-1, 1),
    (-2, 0),
    (-1, -1),
    (0, -2),
];

/// Where the observation keeps the tile.
pub(crate) fn at(obs: &Observation, tile: Tile) -> Option<usize> {
    obs.index(tile.0.into(), tile.1.into())
}

pub(crate) fn apart(obs: &Observation, a: Tile, b: Tile) -> i32 {
    let (ax, ay, bx, by) = (a.0.into(), a.1.into(), b.0.into(), b.1.into());
    diamond_distance(obs.w2.into(), !obs.wraps, ax, ay, bx, by)
}

pub(crate) fn around(obs: &Observation, tile: Tile) -> impl Iterator<Item = Tile> + '_ {
    (NEIGHBOURS.iter()).filter_map(move |&step| obs.beside(tile, step))
}

/// Whether the game ends when this unit of ours dies ([`crate::player::Closer::vital`]).
pub(crate) fn vital(obs: &Observation, u: &UnitView) -> bool {
    let closer = obs.closer.as_ref();
    u.owner == obs.civ && closer.is_some_and(|c| c.vital.contains(&u.type_id))
}

/// Something a player can do.
pub(crate) trait Skill {
    /// The next order of this turn, or `None` when nothing is left to do.
    fn order(&mut self, obs: &Observation) -> Option<Order>;
}

#[cfg(test)]
mod tests;
