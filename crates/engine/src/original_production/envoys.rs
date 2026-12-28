//! Production scores for roles 6 and 7. The caller supplies the cached
//! city data, the census, diplomacy and unit eligibility. This kernel has
//! no simulation caller.

use super::situation::{Scope, SituationError, UNIT_TYPES};

const NO_CANDIDATE: i32 = 999;
const CAPITALIZATION: i32 = -39;
const DIPLOMACY: i8 = 6;
const TRADE: i8 = 7;
const SPY: u8 = 47;

#[derive(Clone, Copy, Debug, Default)]
pub struct EnvoyCivilization {
    pub human: bool,
    pub rank: u8,
    pub advances: u8,
    pub government: u8,
    pub gold: i32,
    pub military: u16,
    pub cities_here: u8,
    /// Word `0x5f6a70` for this civilization and the subject's landmass.
    pub military_here: u16,
    /// Word `0x5f6c70` for this civilization and the subject's landmass.
    pub attack_here: u16,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct EnvoyType {
    pub role: i8,
    pub queued_here: i32,
    pub present_here: i32,
    pub active: u8,
    pub queued: u8,
}

pub struct EnvoyInputs<'a> {
    pub owner: u8,
    pub leading_human: u8,
    pub civs: &'a [EnvoyCivilization; 8],
    pub treaties: &'a [u32; 8],
    /// The post-loop native treaty read is at index 8. This is the first
    /// attitude byte in the owner's table, normally 100.
    pub attitude_at_treaty_tail: u8,
    pub types: &'a [EnvoyType; UNIT_TYPES],
    pub owner_unit_count: i16,
    /// From so many on the civ turns to Capitalization ([`crate::WorldState::unit_limit`]).
    pub unit_limit: i32,
    pub owner_city_count: i16,
    pub landmass_trade_units: u8,
    pub policy: u8,
    pub difficulty: u8,
    pub at_war: bool,
    pub city_flags: u32,
    pub city_has_barracks: bool,
    pub trade_routes: i8,
    pub gross_trade: i32,
    pub leader_expansion: i8,
    /// The signed trait enters the denominator as `3 + trait`. Value -3
    /// is refused, since the original would divide by zero.
    pub leader_civilization: i8,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EnvoyScored {
    pub points: i32,
    pub marked: bool,
    pub score: i32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EnvoySlot {
    /// Native chooser value: unit ID, negative improvement ID, or 999.
    pub choice: i32,
    pub score: i32,
}

impl Default for EnvoySlot {
    fn default() -> Self {
        Self {
            choice: NO_CANDIDATE,
            score: NO_CANDIDATE,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct EnvoyBest {
    pub overall: EnvoySlot,
    pub building: EnvoySlot,
    pub unit: EnvoySlot,
}

impl EnvoyBest {
    fn consider(&mut self, unit: u8, score: i32) {
        let slot = EnvoySlot {
            choice: i32::from(unit),
            score,
        };
        if slot.score < self.overall.score {
            self.overall = slot;
        }
        if slot.score < self.building.score {
            self.building = slot;
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EnvoyPass {
    pub best: EnvoyBest,
    /// The native unit-limit gate jumps directly to final choice.
    pub stop_before_units: bool,
}

pub struct EnvoyScorer<'a> {
    input: &'a EnvoyInputs<'a>,
}

impl<'a> EnvoyScorer<'a> {
    pub fn new(scope: Scope, input: &'a EnvoyInputs<'a>) -> Result<Self, SituationError> {
        if scope.network_game {
            return Err(SituationError::NetworkGame);
        }
        if scope.several_maps {
            return Err(SituationError::SeveralMaps);
        }
        if scope.space_race {
            return Err(SituationError::SpaceRace);
        }
        if input.owner >= 8 || input.leading_human >= 8 || input.leader_civilization == -3 {
            return Err(SituationError::InvalidRecord);
        }
        Ok(Self { input })
    }

    /// Score an already eligible unit, or return no score when its role or
    /// the city flags exclude it from the envoy pass.
    pub fn score(&self, unit: u8) -> Option<EnvoyScored> {
        if i32::from(self.input.owner_unit_count) >= self.input.unit_limit {
            return None;
        }
        let kind = *self.input.types.get(usize::from(unit))?;
        let me = self.input.civs[usize::from(self.input.owner)];
        if me.human && self.input.city_flags & 0x10 != 0 {
            return None;
        }
        let (points, marked) = match kind.role {
            DIPLOMACY => self.diplomacy(unit, kind, me),
            TRADE if self.input.city_flags & 0x1000 == 0 => (self.trade(), false),
            _ => return None,
        };
        Some(EnvoyScored {
            points,
            marked,
            score: self.weight(points, marked),
        })
    }

    /// Visit envoy roles in ascending type order. Unit recommendations are
    /// carried through untouched; envoys compete for the building slot.
    pub fn choose(&self, mut best: EnvoyBest, mut eligible: impl FnMut(u8) -> bool) -> EnvoyPass {
        if i32::from(self.input.owner_unit_count) >= self.input.unit_limit {
            if best.overall.choice == NO_CANDIDATE {
                best.overall.choice = CAPITALIZATION;
            }
            return EnvoyPass {
                best,
                stop_before_units: true,
            };
        }

        for (index, kind) in self.input.types.iter().enumerate() {
            if !matches!(kind.role, DIPLOMACY | TRADE) || !eligible(index as u8) {
                continue;
            }
            if let Some(scored) = self.score(index as u8) {
                best.consider(index as u8, scored.score);
            }
        }
        EnvoyPass {
            best,
            stop_before_units: false,
        }
    }

    fn weight(&self, points: i32, marked: bool) -> i32 {
        let input = self.input;
        let mut score = if points >= 400 {
            16_383
        } else {
            let weight = if marked == input.at_war { 10 } else { 20 };
            points * weight * 3 / (3 + i32::from(input.leader_civilization))
        };
        if input.city_has_barracks {
            score += score / 4;
        }
        score
    }

    fn diplomacy(&self, unit: u8, kind: EnvoyType, me: EnvoyCivilization) -> (i32, bool) {
        if kind.queued_here > 0 || kind.present_here >= i32::from(me.cities_here) {
            return (NO_CANDIDATE, false);
        }

        let (mut points, marked) = if let Some(target) = self.neighbour(unit, me) {
            let mut points = (10 - advance_lead(target, me)).clamp(2, 10);
            if self.input.attitude_at_treaty_tail & 6 != 0 {
                points += 1;
                if kind.present_here != 0 {
                    points = NO_CANDIDATE;
                }
            }
            (points, me.military >= target.military && self.input.at_war)
        } else {
            self.expansion(kind, me)
        };
        if me.government == 3 {
            points -= 1;
        }
        (points, marked)
    }

    fn neighbour(&self, unit: u8, me: EnvoyCivilization) -> Option<EnvoyCivilization> {
        let input = self.input;
        let mut target = None;
        for civ in 1..8 {
            let other = input.civs[civ];
            if civ == usize::from(input.owner) || other.cities_here == 0 {
                continue;
            }
            let treaty = input.treaties[civ];
            if treaty & 6 != 0 {
                if !other.human || other.rank < me.rank {
                    continue;
                }
                if unit != SPY && advance_lead(other, me) < 8 && other.rank != 7 {
                    continue;
                }
                if treaty & 8 == 0
                    && other.government >= 5
                    && me.military_here < other.attack_here
                    && me.cities_here != 0
                {
                    continue;
                }
            }
            target = Some(other);
        }
        target
    }

    fn expansion(&self, kind: EnvoyType, me: EnvoyCivilization) -> (i32, bool) {
        let input = self.input;
        let expand = input.policy == 4 && input.difficulty != 0;
        let mut points = if expand { 8 } else { 11 };
        let assigned = i32::from(kind.active) + i32::from(kind.queued);
        if expand && assigned < (i32::from(input.owner_city_count) + 3) / 4 {
            let lead = input.civs[usize::from(input.leading_human)];
            points -= i32::from(lead.gold < me.gold);
            points -= i32::from(lead.gold.wrapping_mul(2) < me.gold);
            let ahead = advance_lead(lead, me);
            if ahead > 0 {
                if kind.queued_here + kind.present_here == 0 {
                    points -= 3;
                }
                points -= ahead;
            }
            points = points.max(i32::from(kind.active) + 1).min(10);
        }
        if kind.present_here != 0 {
            points = NO_CANDIDATE;
        }
        (points, expand && input.at_war)
    }

    fn trade(&self) -> i32 {
        let input = self.input;
        let routes = i32::from(input.trade_routes);
        let provision = if routes < 3 {
            (5 - i32::from(input.leader_expansion)) * input.gross_trade / 10
        } else {
            0
        };
        (10 - provision + 2 * routes).max(2) + i32::from(input.landmass_trade_units)
    }
}

fn advance_lead(rival: EnvoyCivilization, me: EnvoyCivilization) -> i32 {
    i32::from(rival.advances) - i32::from(me.advances)
}

#[cfg(test)]
mod tests;
