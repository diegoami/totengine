//! The original production wrapper's application plan (#119).
//!
//! The chooser sees a copy of the owner's production counts with the old
//! unit removed. Its effects belong to a caller-owned snapshot. This module
//! returns only the wrapper's ordered writes and notice requests.

use super::situation::{Scope, UNIT_TYPES, WONDERS};
use crate::city_production::retained_shields;

const FIRST_WONDER: i8 = -40;
const LAST_WONDER: i8 = -67;
const ASK_CHOOSER: i32 = 99;
const WONDER_GROUPS: usize = 4;
const STARTED: u8 = 1;
const ABANDONED: u8 = 2;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refusal {
    NetworkGame,
    SeveralMaps,
    SpaceRace,
    SpaceshipProduction,
    HumanAutomaticProduction,
    InvalidCity,
    InvalidProduction(i32),
    MissingHumanSwitchContext,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Error<E> {
    Refused(Refusal),
    Chooser(E),
}

impl<E> From<Refusal> for Error<E> {
    fn from(refusal: Refusal) -> Self {
        Self::Refused(refusal)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Production(i8);

impl Production {
    pub fn from_code(code: i32) -> Result<Self, Refusal> {
        if (-38..=-36).contains(&code) {
            return Err(Refusal::SpaceshipProduction);
        }
        if !(i32::from(LAST_WONDER)..UNIT_TYPES as i32).contains(&code) {
            return Err(Refusal::InvalidProduction(code));
        }
        Ok(Self(code as i8))
    }

    pub fn code(self) -> i8 {
        self.0
    }

    fn unit(self) -> Option<usize> {
        usize::try_from(self.0).ok()
    }

    fn wonder(self) -> Option<usize> {
        (self.0 <= FIRST_WONDER).then(|| (FIRST_WONDER - self.0) as usize)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Request {
    Choose,
    Apply(Production),
}

#[derive(Clone, Copy, Debug)]
pub struct CitySlot {
    pub live: bool,
    pub owner: u8,
    pub production: i8,
    pub shields: i16,
}

#[derive(Clone, Copy, Debug)]
pub enum ProductionCategory {
    Unit,
    Improvement,
    Special,
}

impl ProductionCategory {
    fn example(self) -> i8 {
        match self {
            Self::Unit => 0,
            Self::Improvement => -1,
            Self::Special => -39,
        }
    }
}

/// The stock and category captured by the original before opening the
/// production selector. The wrapper can bypass the penalty routine entirely.
#[derive(Clone, Copy, Debug)]
pub enum HumanSwitch {
    Bypass,
    Captured {
        category: ProductionCategory,
        shields: i16,
        penalty: u8,
    },
}

pub struct Inputs<'a> {
    pub scope: Scope,
    pub city: usize,
    pub cities: &'a [CitySlot],
    pub production_counts: &'a [u8; UNIT_TYPES],
    /// Original wonder-city table (-1 means available, -2 destroyed).
    pub wonder_places: &'a [i16; WONDERS],
    /// Notice flags for the queried city's owner.
    pub wonder_notices: &'a [u8; WONDERS],
    pub wonder_costs: &'a [u8; WONDERS],
    pub wonder_groups: &'a [[u8; WONDER_GROUPS]; 8],
    pub human_mask: u8,
    pub difficulty: u8,
    pub autoplay: bool,
    pub human_switch: Option<HumanSwitch>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Notice {
    Started {
        wonder: usize,
    },
    Switched {
        old_wonder: usize,
        new_wonder: usize,
    },
    Abandoned {
        wonder: usize,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Effect {
    SetProduction { city: usize, production: Production },
    SetShields { city: usize, shields: i16 },
    SetWonderNotice { wonder: usize, flags: u8 },
    ShowNotice(Notice),
}

#[derive(Debug, PartialEq, Eq)]
pub struct Outcome {
    pub production: Production,
    pub production_counts: [u8; UNIT_TYPES],
    /// In native application order, after the chooser has returned.
    pub effects: Vec<Effect>,
}

/// Plan a production change from an immutable caller snapshot. The chooser
/// callback runs only for `Choose`. The wonder callback runs only when the
/// original asks whether the owner still holds a potentially abandoned wonder.
pub fn wrap<E>(
    input: &Inputs<'_>,
    request: Request,
    choose: impl FnOnce(&[u8; UNIT_TYPES]) -> Result<i32, E>,
    active_wonder: impl FnOnce(u8, usize) -> bool,
) -> Result<Outcome, Error<E>> {
    if input.scope.network_game {
        return Err(Refusal::NetworkGame.into());
    }
    if input.scope.several_maps {
        return Err(Refusal::SeveralMaps.into());
    }
    if input.scope.space_race {
        return Err(Refusal::SpaceRace.into());
    }
    let target = input
        .cities
        .get(input.city)
        .filter(|city| city.live && city.owner < 8)
        .ok_or(Refusal::InvalidCity)?;
    let before = Production::from_code(i32::from(target.production))?;
    let human = input.human_mask & (1 << target.owner) != 0;
    if human && request == Request::Choose {
        return Err(Refusal::HumanAutomaticProduction.into());
    }

    let mut counts = *input.production_counts;
    if let Some(unit) = before.unit() {
        counts[unit] = counts[unit].wrapping_sub(1);
    }
    let selected = match request {
        Request::Choose => {
            let answer = choose(&counts).map_err(Error::Chooser)?;
            if answer < ASK_CHOOSER {
                Some(Production::from_code(answer)?)
            } else {
                None
            }
        }
        Request::Apply(production) => Some(production),
    };
    let mut effects = Vec::new();
    if let Some(production) = selected {
        if human {
            match input
                .human_switch
                .ok_or(Refusal::MissingHumanSwitchContext)?
            {
                HumanSwitch::Bypass => {}
                HumanSwitch::Captured {
                    category,
                    shields,
                    penalty,
                } => {
                    let shields = retained_shields(
                        category.example(),
                        production.code(),
                        shields,
                        input.difficulty,
                        penalty,
                    );
                    effects.push(Effect::SetShields {
                        city: input.city,
                        shields: shields as i16,
                    });
                }
            }
        }
        effects.push(Effect::SetProduction {
            city: input.city,
            production,
        });
    }
    let production = selected.unwrap_or(before);
    if production != before && !human {
        wonder_effects(
            input,
            target,
            before,
            production,
            active_wonder,
            &mut effects,
        );
    }
    if let Some(unit) = production.unit() {
        counts[unit] = counts[unit].wrapping_add(1);
    }
    Ok(Outcome {
        production,
        production_counts: counts,
        effects,
    })
}

fn wonder_effects(
    input: &Inputs<'_>,
    target: &CitySlot,
    before: Production,
    after: Production,
    active_wonder: impl FnOnce(u8, usize) -> bool,
    effects: &mut Vec<Effect>,
) {
    let old = before.wonder();
    let new = after.wonder();
    if old.is_none() && new.is_none() {
        return;
    }
    let peers =
        || {
            input.cities.iter().enumerate().filter(|(slot, city)| {
                *slot != input.city && city.live && city.owner == target.owner
            })
        };
    let follows_old = peers().filter(|(_, city)| city.production == before.code());
    let has_old_followers = follows_old.clone().next().is_some();
    if let Some(wonder) = new {
        let mut shields = target.shields;
        if old.is_none() {
            shields /= 2;
            effects.push(Effect::SetShields {
                city: input.city,
                shields,
            });
        }
        if !peers().any(|(_, city)| city.production == after.code()) {
            if let Some(old_wonder) =
                old.filter(|&old| !has_old_followers || input.wonder_places[old] != -1)
            {
                for (city, _) in follows_old {
                    effects.push(Effect::SetProduction {
                        city,
                        production: after,
                    });
                }
                show(
                    input,
                    Notice::Switched {
                        old_wonder,
                        new_wonder: wonder,
                    },
                    effects,
                );
            } else {
                mark_and_show(input, wonder, STARTED, Notice::Started { wonder }, effects);
            }
        }
        let group = wonder / 7;
        if shields == 0
            && input.wonder_groups[usize::from(target.owner)][group] == 0
            && (1..8).all(|civ| {
                input.human_mask & (1 << civ) == 0 || input.wonder_groups[civ][group] != 0
            })
        {
            let shields =
                (u16::from(input.difficulty) * u16::from(input.wonder_costs[wonder])) as i16;
            effects.push(Effect::SetShields {
                city: input.city,
                shields,
            });
        }
    } else if let Some(wonder) = old {
        if !has_old_followers
            && usize::try_from(input.wonder_places[wonder]).ok() != Some(input.city)
            && !active_wonder(target.owner, wonder)
        {
            mark_and_show(
                input,
                wonder,
                ABANDONED,
                Notice::Abandoned { wonder },
                effects,
            );
        }
    }
}

fn mark_and_show(
    input: &Inputs<'_>,
    wonder: usize,
    bit: u8,
    notice: Notice,
    effects: &mut Vec<Effect>,
) {
    let flags = input.wonder_notices[wonder];
    if flags & bit == 0 {
        effects.push(Effect::SetWonderNotice {
            wonder,
            flags: flags | bit,
        });
        show(input, notice, effects);
    }
}

fn show(input: &Inputs<'_>, notice: Notice, effects: &mut Vec<Effect>) {
    if !input.autoplay {
        effects.push(Effect::ShowNotice(notice));
    }
}

#[cfg(test)]
pub(in crate::original_production) mod tests;
