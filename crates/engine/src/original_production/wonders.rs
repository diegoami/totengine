//! Wonder scoring at the original production chooser's wonder seam.
//! Inputs are state from the earlier parts and answers from the eligibility
//! and obsolescence queries.

use super::situation::{Scope, WONDERS};

const FIRST_WONDER: i8 = 40;
const MANHATTAN: usize = 23;

#[derive(Clone, Copy, Debug, Default)]
pub struct Leader {
    pub aggression: i8,
    pub expansion: i8,
    pub civilization: i8,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Civilization {
    pub cities: i16,
    pub known_advance_count: u8,
    pub government: u8,
    pub gold: i32,
    pub wonder_groups: [u8; 4],
    pub government_score: i16,
    pub reputation: u8,
    pub military_strength: u16,
    pub knows_advance_73: bool,
    pub rank: u8,
    pub owner_treaty: u32,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct City {
    /// Signed production item. Wonders are -40 through -67.
    pub production: i8,
    pub size: i8,
    pub flags: u32,
    pub buildings: u64,
    pub shield_box: i16,
    pub shield_row: u16,
    /// 2 x cached shields minus cached support.
    pub production_strength: i32,
    pub net_trade: i32,
    pub cached_shields: i32,
    pub wonders: u8,
    pub wonder_under_way: bool,
}

impl City {
    fn building(self, item: u8) -> bool {
        self.buildings & (1 << item) != 0
    }

    fn current_wonder(self) -> Option<usize> {
        let production = -i16::from(self.production);
        (40..=67)
            .contains(&production)
            .then(|| (production - i16::from(FIRST_WONDER)) as usize)
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Situation {
    pub landmass_flags: u8,
    pub cities_on_landmass: u8,
    pub city_size_sum_on_landmass: u8,
    pub policy: u8,
    pub at_war: bool,
    pub other_local_wonders: u16,
    pub foreign_units: u16,
    pub foreign_same_production: u16,
    pub own_same_with_more_output: u16,
    pub serious_defender_shortage: u8,
    pub best_production_strength: i16,
    pub civ_wonders: u8,
    pub barracks_on_landmass: u16,
    pub owned_sea_units: u16,
}

#[derive(Clone, Copy, Debug)]
pub struct Wonder {
    /// Eligibility for this owner's city, including prerequisite and availability.
    pub eligible: bool,
    /// The actual wonder-location sentinel, independent of eligibility.
    pub unbuilt: bool,
    pub obsolete: bool,
    pub cost: u8,
    pub required_advance: i8,
    /// The global advance-knowers table, as a civ bitmask.
    pub required_advance_knowers: u8,
    pub human_building: bool,
    pub rivalry: u8,
}

impl Default for Wonder {
    fn default() -> Self {
        Self {
            eligible: false,
            unbuilt: true,
            obsolete: false,
            cost: 0,
            required_advance: -1,
            required_advance_knowers: 0,
            human_building: false,
            rivalry: 0,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum StrayRivalry {
    Defined(u8),
    #[default]
    Undefined,
    /// Ask the composed chooser to project the byte from live locals.
    Unprojected,
    /// One byte of the counter that wonder 12 sets to 80 when scored.
    TypeCounter {
        before: u8,
        after: u8,
    },
}

impl StrayRivalry {
    fn byte(self, counter_reset: bool) -> u8 {
        match self {
            Self::Defined(byte) => byte,
            Self::Undefined | Self::Unprojected => 0,
            Self::TypeCounter { before, after } => {
                if counter_reset {
                    after
                } else {
                    before
                }
            }
        }
    }
}

pub struct Inputs<'a> {
    pub scope: Scope,
    pub city: City,
    pub situation: Situation,
    pub leader: Leader,
    pub owner: u8,
    pub human_mask: u8,
    pub first_human: u8,
    pub strongest_civ: u8,
    pub difficulty: u8,
    pub turn: i16,
    pub knows_advance_15: bool,
    pub advance_73_knowers: u8,
    /// Counts for the two unit slots 32 and 33.
    pub galley_types: [u8; 2],
    pub civs: &'a [Civilization; 8],
    pub human_group_minimum: [u8; 4],
    pub wonders: &'a [Wonder; WONDERS],
    /// For non-wonder production, the overlapping local is read afresh for
    /// each candidate. Supply it when the state defines it and use
    /// `Undefined` for the owner-approved zero fallback.
    pub stray_rivalry: &'a [StrayRivalry; WONDERS],
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Best {
    pub choice: i32,
    pub choice_score: i32,
    pub improvement: i32,
    pub improvement_score: i32,
    /// Raw points belonging to the current choice, once it is a wonder.
    pub wonder_points: Option<i32>,
}

impl Default for Best {
    fn default() -> Self {
        Self {
            choice: 999,
            choice_score: 999,
            improvement: 999,
            improvement_score: 999,
            wonder_points: None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CandidateScore {
    pub raw_points: i32,
    pub raw_marked: bool,
    pub marked: bool,
    pub weighted_score: i32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Outcome {
    pub best: Best,
    pub candidates: [Option<CandidateScore>; WONDERS],
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    NetworkGame,
    SeveralMaps,
    SpaceRace,
    InvalidFacts,
}

pub fn score(input: &Inputs<'_>, best: Best) -> Result<Outcome, Error> {
    if input.scope.network_game {
        return Err(Error::NetworkGame);
    }
    if input.scope.several_maps {
        return Err(Error::SeveralMaps);
    }
    if input.scope.space_race || (-38..=-36).contains(&input.city.production) {
        return Err(Error::SpaceRace);
    }
    let current = input.city.current_wonder();
    if input.owner >= 8
        || input.first_human >= 8
        || input.strongest_civ >= 8
        || input.leader.civilization == -3
        || !(-67..super::situation::UNIT_TYPES as i32).contains(&i32::from(input.city.production))
        || input.city.wonder_under_way && current.is_none()
        || best.choice <= -40 && best.wonder_points.is_none()
    {
        return Err(Error::InvalidFacts);
    }
    let mut result = Outcome {
        best,
        candidates: [None; WONDERS],
    };
    if !opens(input) {
        return Ok(result);
    }
    let mut counter_reset = false;
    for (index, wonder) in input.wonders.iter().copied().enumerate() {
        if !allowed(input, wonder, current, index) {
            continue;
        }
        let group = index / 7;
        let civ = input.civs[usize::from(input.owner)];
        let mut points =
            (8 + i32::from(input.city.wonders) + i32::from(input.situation.civ_wonders)
                - civ.gold / 200)
                .max(1);
        let own_group = civ.wonder_groups[group];
        let human_group = input.civs[usize::from(input.first_human)].wonder_groups[group];
        points += i32::from(own_group)
            + 2 * i32::from(own_group > input.human_group_minimum[group])
            - i32::from(human_group > own_group);

        // On the easiest levels the native city scan also declines when the
        // accumulated points already equal its sentinel.
        if index != MANHATTAN && input.difficulty < 2 && points == 999 {
            continue;
        }
        let Some(adjustment) = adjustment(input, index) else {
            continue;
        };
        // The naval-unit count used by this wonder wrote the type counter
        // before the rivalry read (`0x483acf`). A skipped wonder does not.
        counter_reset |= index == 12;
        points += adjustment;
        let raw_marked = (input.situation.policy == 4 || index == 14) && input.situation.at_war;
        let stray = input.stray_rivalry[index].byte(counter_reset);
        let raw_points = rivalry_points(input, current, index, points, own_group, stray);
        let (weighted_score, marked) = weight(input, wonder, raw_points, raw_marked, own_group);
        let candidate = CandidateScore {
            raw_points,
            raw_marked,
            marked,
            weighted_score,
        };
        result.candidates[index] = Some(candidate);
        result
            .best
            .consider(i32::from(FIRST_WONDER) + index as i32, candidate);
    }
    Ok(result)
}

fn opens(input: &Inputs<'_>) -> bool {
    let city = input.city;
    let situation = input.situation;
    let civ = input.civs[usize::from(input.owner)];
    let minimum = 4 - i16::from(input.leader.civilization);
    city.wonder_under_way
        || (situation.landmass_flags & 0x10 == 0
            && city.size >= 3
            && city.flags & 0xc000 != 0xc000
            && (i16::from(situation.cities_on_landmass) >= minimum
                || situation.landmass_flags == 0 && civ.cities >= minimum))
}

fn allowed(input: &Inputs<'_>, wonder: Wonder, current: Option<usize>, index: usize) -> bool {
    if !wonder.eligible {
        return false;
    }
    if let Some(old) = current.filter(|&old| input.city.wonder_under_way && old != index) {
        let incumbent = input.wonders[old];
        if incumbent.rivalry & 1 != 0
            || incumbent.rivalry & input.human_mask != 0
                && incumbent.unbuilt
                && i32::from(input.city.shield_box)
                    >= i32::from(incumbent.cost) * i32::from(input.city.shield_row) / 2
        {
            return false;
        }
    }
    if input.difficulty < 2
        && wonder.required_advance >= 0
        && wonder.required_advance_knowers & input.human_mask == 0
    {
        return false;
    }
    index == MANHATTAN
        || ((input.difficulty >= 2 || !wonder.human_building)
            && (!input.civs[usize::from(input.owner)].knows_advance_73
                || input.advance_73_knowers & input.human_mask != 0))
}

fn adjustment(input: &Inputs<'_>, index: usize) -> Option<i32> {
    let civ = input.civs[usize::from(input.owner)];
    let strongest = input.civs[usize::from(input.strongest_civ)];
    let leader = input.leader;
    let civ_trait = i32::from(leader.civilization);
    let aggression = i32::from(leader.aggression);
    let expansion = i32::from(leader.expansion);
    let regional_size = i32::from(input.situation.city_size_sum_on_landmass);
    let city = input.city;
    let palace = i32::from(city.building(1));
    let size = i32::from(city.size);
    let cities = i32::from(civ.cities);
    let strongest_human = input.human_mask & (1 << input.strongest_civ) != 0;
    Some(match index {
        0 => -3 * civ_trait - 2,
        1 => -(cities / 3 + 1),
        2 => -palace - i32::from(city.building(5)) - size / 3,
        3 => -((i32::from(input.galley_types[0]) + i32::from(input.galley_types[1]) + 2) / 4),
        4 => library_adjustment(input, civ.known_advance_count),
        5 => i32::from(input.turn) / 25 - cities / 4,
        6 => -2 * civ_trait,
        7 => -3 * aggression - expansion + 2 * civ_trait - 1,
        8 => -(city.cached_shields.wrapping_mul(2) / 3).clamp(0, 3),
        9 => treaty_adjustment(input),
        10 | 17 => -(cities / 4),
        11 => -(city.net_trade / 8) - 1 - palace,
        12 => -((i32::from(input.situation.owned_sea_units) + 3) / 4),
        13 => -(size / 5),
        14 => -4,
        15 => -(regional_size / 16) - palace,
        16 => -(size / 6) - palace,
        18 => -3,
        19 => {
            if input.knows_advance_15 {
                -1
            } else {
                -2
            }
        }
        20 if strongest_human => {
            let large = strongest.cities >= 8;
            -1 - i32::from(strongest.reputation >= 4)
                - i32::from(large)
                - i32::from(large && civ.rank == 6)
        }
        20 => 0,
        21 => {
            -1 - i32::from(expansion >= 0 && civ_trait >= 0 && aggression >= 0)
                - i32::from(civ.government_score > 0)
                - i32::from(civ.government >= 5)
                - i32::from(civ.government >= 6)
        }
        22 => -(regional_size / 20),
        MANHATTAN => {
            let stronger_than_a_person = input.civs.iter().enumerate().skip(1).any(|(i, other)| {
                input.human_mask & (1 << i) != 0
                    && other.knows_advance_73
                    && civ.military_strength > other.military_strength
            });
            if !civ.knows_advance_73 || stronger_than_a_person {
                return None;
            }
            2 * civ_trait
                - aggression
                - i32::from(strongest_human)
                - i32::from(strongest_human && !strongest.knows_advance_73)
        }
        24 => 2 * aggression - civ_trait - i32::from(civ.rank == 7),
        25 => 2 * aggression - 3 * civ_trait,
        26 => -2 * civ_trait - 2,
        27 => -aggression - 2,
        _ => unreachable!("only the 28 wonder slots reach the switch"),
    })
}

fn library_adjustment(input: &Inputs<'_>, advances: u8) -> i32 {
    input
        .civs
        .iter()
        .enumerate()
        .skip(1)
        .map(|(i, other)| {
            let human = input.human_mask & (1 << i) != 0;
            if other.known_advance_count >= advances {
                -1 - 2 * i32::from(
                    human && i32::from(other.known_advance_count) > i32::from(advances) + 5,
                )
            } else {
                i32::from(human)
            }
        })
        .sum()
}

fn treaty_adjustment(input: &Inputs<'_>) -> i32 {
    input
        .civs
        .iter()
        .enumerate()
        .skip(1)
        .filter(|(i, _)| input.human_mask & (1 << i) != 0)
        .map(|(_, civ)| {
            -i32::from(civ.owner_treaty & 8 != 0) - i32::from(civ.owner_treaty & 6 != 0)
        })
        .sum()
}

fn rivalry_points(
    input: &Inputs<'_>,
    current: Option<usize>,
    index: usize,
    mut points: i32,
    own_group: u8,
    stray: u8,
) -> i32 {
    let situation = input.situation;
    if input.wonders[index].obsolete {
        points = 3 * points + 50 * i32::from(input.difficulty);
    }
    points += 5 * i32::from(situation.other_local_wonders);
    if (situation.other_local_wonders == 0 || input.city.wonder_under_way) && own_group == 0 {
        points -= 2;
    }
    let foreign = i32::from(situation.foreign_units);
    points += if situation.policy == 1 {
        foreign + 1
    } else {
        foreign / 2
    };
    if current == Some(index) {
        if situation.foreign_same_production != 0 {
            points /= 2;
        }
        let rivals = i32::from(situation.own_same_with_more_output);
        return points.wrapping_mul(rivals + 1).wrapping_add(rivals);
    }
    let rivalry = current
        .map(|slot| input.wonders[slot].rivalry)
        .unwrap_or(stray);
    if rivalry & (1 << input.owner) != 0 {
        points = points.wrapping_mul(2).wrapping_add(1);
    }
    points
}

fn weight(
    input: &Inputs<'_>,
    wonder: Wonder,
    mut points: i32,
    mut marked: bool,
    own_group: u8,
) -> (i32, bool) {
    let city = input.city;
    let situation = input.situation;
    let shields = i32::from(city.shield_box);
    let cost = i32::from(wonder.cost) * i32::from(city.shield_row) + 1;
    if city.wonder_under_way && situation.serious_defender_shortage == 0 && !wonder.obsolete {
        if situation.other_local_wonders == 0 {
            if marked == situation.at_war {
                points /= 2;
            } else {
                marked = situation.at_war;
            }
        }
        if shields >= 3 * cost / 4
            || marked != situation.at_war
                && shields >= cost / 2
                && situation.other_local_wonders < 3
        {
            marked = situation.at_war;
        }
    }
    let production_best = i32::from(situation.best_production_strength);
    if !city.wonder_under_way
        && ((production_best >> 1) >= city.production_strength
            || input.human_mask & (1 << input.owner) != 0
                && production_best != city.production_strength
                && city.production_strength < 6)
    {
        points = points.wrapping_mul(2);
    }
    if production_best == city.production_strength {
        points -= points / 3;
    }

    let multiplier = if marked == situation.at_war { 30 } else { 60 };
    points = points.wrapping_mul(multiplier) / (3 + i32::from(input.leader.civilization));
    if city.building(2) {
        points += points / (3 + i32::from(situation.barracks_on_landmass >> 1));
    }
    if city.building(1) {
        points -= points / 3;
        if city.wonders == 0 || own_group == 0 {
            points /= 2;
        }
    }
    if city.flags & 0x100 != 0 {
        points = points.wrapping_mul(3);
    } else if city.wonder_under_way && !wonder.obsolete {
        let remaining = (cost - shields).wrapping_mul(points.wrapping_mul(3) / 4);
        points = (remaining / cost).wrapping_add(points / 4) / 3;
    }
    (points, marked)
}

impl Best {
    fn consider(&mut self, item: i32, candidate: CandidateScore) {
        if self.choice > -40 {
            if candidate.weighted_score < self.choice_score {
                self.choice = -item;
                self.choice_score = candidate.weighted_score;
                self.wonder_points = Some(candidate.raw_points);
            }
            if candidate.weighted_score < self.improvement_score {
                self.improvement = -item;
                self.improvement_score = candidate.weighted_score;
            }
        } else if self
            .wonder_points
            .is_some_and(|points| candidate.raw_points < points)
        {
            self.wonder_points = Some(candidate.raw_points);
            self.choice = -item;
            self.improvement = -item;
            self.choice_score = self.choice_score.min(candidate.weighted_score);
            self.improvement_score = self.improvement_score.min(candidate.weighted_score);
        }
    }
}

#[cfg(test)]
mod tests;
