//! The original production chooser's unit scoring, for roles 0–5 (#119).
//! Eligibility, census tables, cached city totals and the sea lookup are
//! caller inputs. Scoring only updates the chooser's candidate records.

use super::situation::{Scope, UNIT_TYPES};
use std::num::NonZeroU8;

const NO_CHOICE: i32 = 999;
const CAPITALIZATION: i32 = -39;

#[derive(Clone, Copy, Debug)]
pub struct UnitRule {
    pub role: i8,
    pub domain: i8,
    pub attack: i8,
    pub defence: i8,
    pub moves: i16,
    pub cost: i8,
    pub hits: i8,
    pub firepower: i8,
    pub flags: u16,
}

impl Default for UnitRule {
    fn default() -> Self {
        Self {
            role: 7,
            domain: 0,
            attack: 0,
            defence: 0,
            moves: 0,
            cost: 0,
            hits: 0,
            firepower: 0,
            flags: 0,
        }
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct UnitCount {
    pub local_queued: u16,
    pub local_present: u16,
    pub global_queued: u8,
    pub global_active: u8,
}

impl UnitCount {
    fn local_load(self) -> i32 {
        2 * i32::from(self.local_queued) + i32::from(self.local_present)
    }

    fn global_load(self) -> i32 {
        2 * i32::from(self.global_queued) + i32::from(self.global_active)
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Leader {
    pub aggression: i8,
    pub expansion: i8,
    pub civilization: i8,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Economy {
    pub food_surplus: i32,
    pub settler_food: i32,
    pub settlers: i32,
    pub shields: i32,
    pub support: i32,
    pub supported_units: i32,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Defence {
    pub shortage: u8,
    pub serious_shortage: u8,
    pub defender_notes: i32,
    /// Mood classification prepared by the situation part.
    pub mood: u8,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Land {
    pub policy: u8,
    pub cities: u8,
    pub military: u16,
    pub tiles: i16,
    pub marks: u8,
    pub at_war: bool,
    pub enemy_without_local_city: bool,
    pub room_for_founder: i32,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct City {
    pub size: i8,
    pub flags: u32,
    pub buildings: u64,
    pub pyramids_active: bool,
}

impl City {
    fn has(self, item: u8) -> bool {
        self.buildings & (1 << item) != 0
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Sea {
    /// The original city sea lookup may return its sentinel rather than a sea.
    pub id: i32,
    pub touches_landmasses: i32,
    pub tiles: i16,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct OpponentAir {
    /// The leading human civilization's active counts of types 28, 29 and 31.
    pub active: [u8; 3],
    /// The leading human civilization's active count of type 41.
    pub type_41_active: u8,
    /// Treaty mask 0x04 from this owner towards the leading human civilization.
    pub treaty_bit_4: bool,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct KnownAdvances {
    /// The advance prerequisites of these rule slots, as answered by `0x49c820`.
    pub type_3: bool,
    pub type_5: bool,
    pub type_16: bool,
    pub type_17: bool,
    pub type_18: bool,
    pub type_19: bool,
    pub type_43: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Choices {
    pub item: i32,
    pub score: i32,
    pub best_unit: i32,
    pub best_unit_score: i32,
}

pub struct Inputs<'a> {
    pub scope: Scope,
    pub city: City,
    pub land: Land,
    pub defence: Defence,
    pub economy: Economy,
    pub leader: Leader,
    pub sea: Sea,
    pub opponent_air: OpponentAir,
    pub known: KnownAdvances,
    pub starting_choices: Choices,
    pub types: &'a [UnitRule; UNIT_TYPES],
    pub counts: &'a [UnitCount; UNIT_TYPES],
    /// The civilization unit-total word `0x5f690e` for the ceiling check.
    pub military_units: u16,
    /// From so many on the civ turns to Capitalization ([`crate::WorldState::unit_limit`]).
    pub unit_limit: i32,
    /// The census count of this owner's units, before any moves in this call.
    pub own_units: u16,
    pub flagged_settlers: i32,
    pub homeless_settlers: i32,
    pub government: u8,
    pub human: bool,
    pub human_defence_preference: bool,
    /// Mask 0x02 of the civilization's flags at the scoring seam.
    pub civ_support_flag: bool,
    pub game_variant: u8,
    pub combat_option: bool,
    pub naval_game_flag: bool,
    pub movement_multiplier: NonZeroU8,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UnitsError {
    NetworkGame,
    SeveralMaps,
    SpaceRace,
    InvalidArithmetic,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CandidateSeams {
    /// The initial role-specific gates passed and land or nonland counting begins.
    pub counting: bool,
    pub counted: Option<i32>,
    pub adjusted: Option<i32>,
    pub before_price: Option<i32>,
    pub priced: Option<i32>,
    pub score: Option<i32>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct UnitScores {
    pub choices: Choices,
    /// The unit ceiling branches straight to the chooser's return.
    pub returns_early: bool,
}

pub fn score_units(
    input: &Inputs<'_>,
    mut eligible: impl FnMut(usize) -> bool,
    mut observe: impl FnMut(usize, CandidateSeams),
) -> Result<UnitScores, UnitsError> {
    if input.scope.network_game {
        return Err(UnitsError::NetworkGame);
    }
    if input.scope.several_maps {
        return Err(UnitsError::SeveralMaps);
    }
    if input.scope.space_race {
        return Err(UnitsError::SpaceRace);
    }
    let mut choices = input.starting_choices;
    if i32::from(input.military_units as i16) >= input.unit_limit {
        if choices.item == NO_CHOICE {
            choices.item = CAPITALIZATION;
        }
        return Ok(UnitScores {
            choices,
            returns_early: true,
        });
    }
    for (id, &rule) in input.types.iter().enumerate() {
        if rule.role > 5 || !eligible(id) {
            continue;
        }
        let mut seams = CandidateSeams::default();
        score_candidate(input, id, rule, &mut seams)?;
        observe(id, seams);
        if let Some(score) = seams.score {
            if score < choices.score || urgently_needs_unit(input, choices.item) {
                choices.item = id as i32;
                choices.score = score;
            }
            if score < choices.best_unit_score {
                choices.best_unit = id as i32;
                choices.best_unit_score = score;
            }
        }
    }
    Ok(UnitScores {
        choices,
        returns_early: false,
    })
}

fn urgently_needs_unit(input: &Inputs<'_>, item: i32) -> bool {
    item < 0
        && input.city.flags & 1 == 0
        && (input.defence.shortage > 1
            || input.defence.serious_shortage != 0
                && input.defence.mood < 2
                && input.land.marks & 0x10 != 0)
}

fn score_candidate(
    input: &Inputs<'_>,
    id: usize,
    rule: UnitRule,
    seams: &mut CandidateSeams,
) -> Result<(), UnitsError> {
    if !passes_initial_gates(input, id, rule) {
        return Ok(());
    }
    seams.counting = true;
    let Some(points) = count_units(input, id, rule) else {
        return Ok(());
    };
    seams.counted = Some(points);
    let role = if rule.flags & 0x0100 != 0 {
        0
    } else {
        rule.role
    };
    let Some(points) = adjust_units(input, id, role, rule.domain, points) else {
        return Ok(());
    };
    seams.adjusted = Some(points);
    let points = if role == 5 {
        settler_points(input, id, points)
    } else {
        points.wrapping_mul(16)
    };
    seams.before_price = Some(points);
    let points = price(input, id, rule, points)?;
    seams.priced = Some(points);
    seams.score = Some(finish(input, id, rule.domain, role, points)?);
    Ok(())
}

fn passes_initial_gates(input: &Inputs<'_>, id: usize, rule: UnitRule) -> bool {
    let count = input.counts[id];
    if id == 42 || id == 2 && input.government > 1 {
        return false;
    }
    if rule.role == 5 {
        let economy = input.economy;
        if economy.food_surplus < economy.settler_food
            && (economy.settlers != 0
                || i32::from(input.counts[0].global_active)
                    + i32::from(input.counts[1].global_active)
                    != input.flagged_settlers
                || i32::from(input.counts[0].local_queued)
                    + i32::from(input.counts[1].local_queued)
                    > 1)
        {
            return false;
        }
        if input.city.size < 2 {
            return false;
        }
    }
    if rule.attack >= 99 && (count.global_active >= 4 || count.global_queued >= 2) {
        return false;
    }
    if rule.role == 3 {
        let capacity = input
            .opponent_air
            .active
            .into_iter()
            .map(i32::from)
            .sum::<i32>()
            + 2;
        let own = [27, 30]
            .into_iter()
            .map(|id| {
                i32::from(input.counts[id].global_active)
                    + i32::from(input.counts[id].global_queued)
            })
            .sum::<i32>();
        if own >= capacity
            || input.opponent_air.treaty_bit_4
                && (count.global_active != 0 || count.global_queued != 0)
        {
            return false;
        }
    }
    let known = input.known;
    if input.human
        && match id {
            2 => known.type_3,
            4 => known.type_5,
            15 => known.type_16 || known.type_17,
            _ => false,
        }
    {
        return false;
    }
    match id {
        16 => !known.type_19 && !known.type_18,
        17 => !known.type_19,
        _ => true,
    }
}

fn count_units(input: &Inputs<'_>, id: usize, rule: UnitRule) -> Option<i32> {
    let land = input.land;
    let count = input.counts[id];
    let local_count = rule.domain == 0
        || input.game_variant == 2 && rule.domain == 1 && (rule.role == 1 || rule.role >= 4);
    if !local_count {
        let minimum = if land.cities <= 1 { 4 } else { 8 };
        if land.military < minimum {
            return None;
        }
        let mut points =
            count.global_load() * i32::from(land.military) / (i32::from(input.own_units) + 1);
        if rule.flags & 0x4000 != 0 {
            points = (points - i32::from(input.opponent_air.type_41_active)).max(0);
        }
        return Some(points);
    }

    let mut points = count.local_load();
    if input.human {
        points /= 2;
        if matches!(id, 9 | 10 | 12) {
            points += 2;
        }
    }
    if id == 4 {
        points += input.counts[5].local_load();
    }
    if id == 18 && input.leader.aggression >= 0 {
        points += input.counts[19].local_load();
    } else if id == 19 && input.leader.aggression < 0 {
        points += input.counts[18].local_load();
    }
    if rule.role == 0 && rule.attack == 0 {
        let limit = if land.policy == 4 {
            1
        } else {
            (i32::from(land.tiles) + 199) / 200
        };
        if matches!(land.policy, 0 | 1) || count.local_load() > limit || count.global_active > 1 {
            return None;
        }
    }
    if land.policy == 4 {
        let mut bias = 1 - i32::from(input.leader.expansion);
        if rule.role != 5 {
            bias *= 2;
        }
        if land.enemy_without_local_city {
            bias /= 2;
        }
        points += bias;
        if land.enemy_without_local_city && rule.role == 0 {
            let attack_bias =
                (i32::from(input.leader.aggression) + 1) * if input.known.type_43 { 2 } else { 1 };
            points = (points - attack_bias).clamp(0, 99);
        }
    }
    Some(points)
}

fn adjust_units(
    input: &Inputs<'_>,
    id: usize,
    role: i8,
    domain: i8,
    mut points: i32,
) -> Option<i32> {
    let shortage = input.defence.shortage;
    if shortage != 0 && (!input.human || !input.human_defence_preference) {
        if role == 1 {
            points = 2 / i32::from(shortage);
            if shortage == 2 && input.defence.mood < 2 {
                points = -points;
            }
        } else if shortage == 2 {
            return None;
        }
    }
    if !matches!(role, 1 | 5) {
        points = points.wrapping_mul(if i16::from(input.land.policy) == i16::from(role) {
            2
        } else {
            4
        });
    }
    if id == 9 && (shortage != 0 || input.land.marks & 0x10 == 0) {
        return None;
    }
    if domain == 2 {
        let sea_number = input.sea.id & 0x3f;
        if sea_number == 63
            || input.city.flags & 0x80 == 0
            || sea_number == 0
            || (input.sea.touches_landmasses < 2 && (role == 4 || input.sea.tiles < 48))
        {
            return None;
        }
    }
    if role == 4 {
        match input.land.policy {
            4 => points = points.wrapping_mul(3) / 2,
            1 => return None,
            _ if input.counts[id].global_active != 0 => return None,
            _ if id != 43 => points = points.wrapping_mul(if input.land.at_war { 4 } else { 2 }),
            _ => {}
        }
    }
    Some(points)
}

fn settler_points(input: &Inputs<'_>, id: usize, mut points: i32) -> i32 {
    let count = input.counts[id];
    let present = i32::from(count.local_present);
    let leader = input.leader;
    let trait_value = if (i32::from(input.government) + 1) / 2 <= present {
        i32::from(leader.expansion)
    } else {
        i32::from(leader.civilization)
    };
    let base_cost = if input.city.has(3) || input.city.pyramids_active {
        4
    } else {
        6
    };
    points =
        points.wrapping_mul((base_cost - trait_value).wrapping_sub(input.land.room_for_founder));
    let settlers = i64::from(input.economy.settlers.max(0));
    let cumulative = (settlers * (settlers + 1) / 2) as i32;
    points = points.wrapping_add(cumulative.wrapping_mul(if input.city.size < 4 { 16 } else { 8 }));
    if input.city.size < 2 {
        points = points.wrapping_mul(2);
    }
    if present == 0 && input.economy.food_surplus == input.economy.settler_food {
        points -= points / 2;
    }
    if input.defence.shortage >= 2 {
        return points;
    }
    let cities = i32::from(input.land.cities);
    if count.local_queued == 0 {
        let limits = match input.government {
            5.. => Some(((cities - 1).clamp(1, 6), cities / 4)),
            2..=4 => Some(((cities / 2).clamp(1, 3), cities / 5)),
            _ => None,
        };
        if let Some((first, second)) = limits {
            if first > present {
                points /= 2;
            }
            if second > present {
                points /= 2;
            }
        }
        if present == 0 {
            points /= 2;
            let target = 3 + i32::from(leader.expansion) - i32::from(input.land.policy == 1)
                + i32::from(input.land.policy == 5);
            if input.land.policy != 4 && cities < target {
                points = 0;
            }
        }
    }
    points
}

fn price(input: &Inputs<'_>, id: usize, rule: UnitRule, points: i32) -> Result<i32, UnitsError> {
    if rule.attack == 0 && rule.defence == 0 {
        return Ok(0);
    }
    let quality = if input.combat_option {
        (i32::from(rule.hits) / 10 + i32::from(rule.firepower)).clamp(2, 4)
    } else {
        2
    };
    let strength = (i32::from(rule.attack) + i32::from(rule.defence)) * quality
        + i32::from(rule.flags & 0x0400 != 0)
        + i32::from(id == 9);
    let speed = i32::from(rule.moves) / i32::from(input.movement_multiplier.get()) + 1;
    points
        .wrapping_mul(i32::from(rule.cost) + 2)
        .checked_div(strength * speed / 2)
        .ok_or(UnitsError::InvalidArithmetic)
}

fn finish(
    input: &Inputs<'_>,
    id: usize,
    domain: i8,
    role: i8,
    mut points: i32,
) -> Result<i32, UnitsError> {
    if role == 2 {
        if input.naval_game_flag {
            points -= points / 4;
        }
        if input.land.policy == 4 && points > 0 {
            points -= points / 4;
        }
        points = points.wrapping_mul(if input.land.at_war { 4 } else { 2 });
        if input.city.has(34) {
            points -= points / 4;
        }
    }
    if domain == 1 {
        points = points.wrapping_mul(2);
        if input.city.has(32) {
            points -= points / 4;
        }
    }
    if role == 1 {
        points = points.wrapping_sub(input.defence.defender_notes.wrapping_add(1) >> 1);
    }
    if input.own_units >= 120 {
        points = points.wrapping_mul(4);
    }
    if input.defence.shortage == 0 {
        points = account_for_support(input, id, role, points)?;
    }
    if role == 1 && input.human && input.human_defence_preference {
        return Ok(NO_CHOICE);
    }
    Ok(points)
}

fn account_for_support(
    input: &Inputs<'_>,
    id: usize,
    role: i8,
    mut points: i32,
) -> Result<i32, UnitsError> {
    let economy = input.economy;
    let mut penalty = if economy.support != 0 && economy.shields != 0 {
        (3 - i32::from(input.land.at_war))
            .wrapping_mul(economy.support.wrapping_add(1))
            .wrapping_mul(points)
            .checked_div(economy.shields)
            .ok_or(UnitsError::InvalidArithmetic)?
    } else {
        0
    };
    if role == 5 {
        let count = input.counts[id];
        let founders = i32::from(count.global_active)
            .wrapping_sub(input.homeless_settlers)
            .wrapping_add(i32::from(count.local_queued));
        let expansion = i32::from(input.leader.expansion);
        if founders != 0 || i32::from(input.city.size) <= 3 - expansion {
            penalty /= 2;
        } else {
            penalty = 0;
            if economy
                .support
                .wrapping_mul(2)
                .wrapping_add(i32::from(expansion >= 0))
                >= economy.shields
            {
                points -= points / 3;
            }
        }
    } else if !input.civ_support_flag
        || (!input.land.at_war && economy.shields <= economy.supported_units)
    {
        points = points.wrapping_mul(2);
    }
    Ok(points.wrapping_add(penalty))
}

#[cfg(test)]
mod tests;
