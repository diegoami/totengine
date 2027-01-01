//! What the original gives a civ whose start is worse than the best one: `0x487ea9`, called once by the
//! new game (`0x48c663`) when every civ has its unit. Each start is scored by its room, its rivals on the
//! same landmass and its rivers or grassland; for each point behind the best start a civ knows one advance,
//! and one that lies more than three points behind has a second starting unit, which counts for three.
//!
//! Evidence: `docs/evidence/start-balance.json`, by `tools/start_balance_check.py`.
use tot_kit::Rules;

use crate::ai_research::{choose, Context};
use crate::combat::CrtRand;
use crate::placement::diamond_distance;
use crate::several_maps::{map_of, row_on, without_map};
use crate::yields::{RADIUS_DX, RADIUS_DY};
use crate::WorldState;

const GRASSLAND: u8 = 2;
const DEITY: u8 = 5;
/// What the second unit counts for; a person's on the highest difficulty counts for one.
const UNIT_WORTH: i32 = 3;

/// A civ's start: the unit it is scored by, and the score.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Start {
    pub unit: usize,
    pub score: i32,
}

impl WorldState {
    /// The score of each civ's start (`0x487efe..0x4882fb`); `None` without a unit.
    pub fn start_scores(&self) -> [Option<Start>; 8] {
        self.start_scores_on(0)
    }

    /// The same for who stands on `map`, the map that is the current one as the original counts.
    fn start_scores_on(&self, map: usize) -> [Option<Start>; 8] {
        let (width, height) = (2 * self.map.stored_w as i32, self.map.stored_h as i32);
        let flat = self.game_flags & 0x8000 != 0;
        let far = |a: (i32, i32), b: (i32, i32)| diamond_distance(width, flat, a.0, a.1, b.0, b.1);
        let at = |unit: usize| {
            let (x, y) = (self.units[unit].x, without_map(self.units[unit].y));
            (i32::from(x), i32::from(y))
        };
        // The land a tile is on (`0x5701fc`); none for the ocean.
        let land = |(x, y): (i32, i32)| {
            let tile = self.map.stored_index(x as u16, row_on(map, y as u16))?;
            (self.map.terrain[tile] & 15 != 10).then(|| self.map.landmass[tile])
        };
        // `0x56ce0c`: the civ's unit nearest to the middle of the map, the last one on a tie.
        let units: [Option<usize>; 8] = std::array::from_fn(|civ| {
            let own = |u: &usize| {
                let unit = &self.units[*u];
                unit.id != 0 && usize::from(unit.owner) == civ && map_of(unit.y) == map
            };
            (0..self.units.len())
                .rev()
                .filter(own)
                .min_by_key(|&u| far((width >> 1, height >> 1), at(u)))
        });
        std::array::from_fn(|civ| {
            let unit = units[civ].filter(|_| civ != 0)?;
            let (x, y) = at(unit);
            // Off the land the original goes on with landmass 0.
            let home = land((x, y)).unwrap_or(0);
            let room = i32::from(self.landmass_size(home)) / 50;
            let rival = (1..8)
                .filter(|&other| other != civ)
                .filter_map(|other| units[other].map(at))
                .filter(|&there| land(there) == Some(home))
                .map(|there| far((x, y), there))
                .min();
            let mut score = match rival {
                Some(..10) => 0,
                Some(10..20) => 1,
                Some(_) => 2,
                None => room.clamp(3, 6),
            };
            let (mut rivers, mut grass) = (0, 0);
            for (dx, dy) in RADIUS_DX.into_iter().zip(RADIUS_DY) {
                let (mut tx, ty) = (x + dx, y + dy);
                if !flat {
                    tx = tx.rem_euclid(width);
                }
                if !(0..width).contains(&tx) || !(0..height).contains(&ty) {
                    continue;
                }
                let Some(tile) = self.map.stored_index(tx as u16, row_on(map, ty as u16)) else {
                    continue;
                };
                grass += i32::from(self.map.terrain[tile] & 15 == GRASSLAND);
                rivers += i32::from(self.map.river[tile]);
            }
            score += match (rivers, grass) {
                (4.., _) => 4,
                (_, 4..) => 2,
                _ => 0,
            };
            score += if (0..3).contains(&room) { room } else { 3 };
            Some(Start { unit, score })
        })
    }

    /// The word `0x61bca8` of a landmass: its tiles.
    fn landmass_size(&self, id: u8) -> i16 {
        if let Some(&size) = self.map.landmass_sizes.get(usize::from(id)) {
            return size;
        }
        self.map.landmass.iter().filter(|&&l| l == id).count() as i16
    }

    /// `0x487ea9`: the second units and the first advances. Draws from `rng` as the original does.
    pub(crate) fn balance_starts(&mut self, rules: &Rules, rng: &mut CrtRand) {
        self.balance_starts_on(rules, 0, rng);
    }

    /// A native quirk of games on several maps: the routine asks no map, so it looks at the one that is current since the last
    /// civ was placed (`0x489290`, *static*), and whoever begins elsewhere is neither measured nor helped.
    pub(crate) fn balance_starts_on(&mut self, rules: &Rules, map: usize, rng: &mut CrtRand) {
        let starts = self.start_scores_on(map);
        let best = starts.iter().flatten().map(|s| s.score).fold(0, i32::max);
        for civ in 1..8u8 {
            let Some(Start { unit, mut score }) = starts[usize::from(civ)] else {
                continue;
            };
            let hard = self.difficulty == DEITY;
            let person = self.human_mask & (1 << civ) != 0;
            if best - score > 3 || hard && (person || self.game_mode > 0) {
                let second = crate::Unit {
                    id: 0,
                    ..self.units[unit].clone()
                };
                self.allocate_unit(rules, second);
                score += if hard && person { 1 } else { UNIT_WORTH };
            }
            for _ in score..best {
                if let Some(advance) = self.first_advance(rules, civ, person, rng) {
                    // `0x49dedf` at turn 0: known, and not counted.
                    self.techs[usize::from(civ)][advance / 8] |= 1 << (advance % 8);
                }
            }
        }
    }

    /// `0x4a1436(civ)` before the first turn: `0x49f98b`'s pick, for a person without the box.
    pub(crate) fn first_advance(
        &self,
        rules: &Rules,
        civ: u8,
        human: bool,
        rng: &mut CrtRand,
    ) -> Option<usize> {
        let candidates = self.native_research_candidates(rules, civ).ok()?;
        let context = Context {
            human,
            difficulty: self.difficulty,
            acquired: self.research[usize::from(civ)].acquired,
        };
        choose(&candidates, context, rng)
    }
}

#[cfg(test)]
pub(crate) mod tests;
