//! Home improvement scores at the production chooser's improvement seam.
//! The caller supplies the cached totals, preceding chooser results and
//! eligibility answers. This kernel has no simulation caller.

use super::situation::{Mood, Scope, SituationError};

const HOME_ITEMS: [u8; 28] = [
    1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26,
    29, 33,
];
pub(super) const NO_CANDIDATE: i32 = 999;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ImprovementPoints {
    pub points: i32,
    pub marked: bool,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct ImprovementWeights {
    pub at_war: bool,
    pub leader_civilization: i8,
    pub local_barracks: i32,
    pub has_barracks: bool,
    pub shakespeare_here: bool,
}

impl ImprovementWeights {
    /// Scale points using the leader and this city's facilities. The leader
    /// trait admits any signed byte except -3 (the native zero divisor), and
    /// the Barracks count must be nonnegative.
    pub fn score(self, raw: ImprovementPoints) -> i32 {
        let mut score = if raw.points >= 400 {
            16_383
        } else {
            let weight = if raw.marked == self.at_war { 10 } else { 20 };
            raw.points * weight * 3 / (3 + i32::from(self.leader_civilization))
        };
        if self.has_barracks {
            score += score / (3 + self.local_barracks / 2);
        }
        if self.shakespeare_here {
            score += score / 3;
        }
        score
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Candidate {
    /// Native chooser value (negative improvement ID, or 999 for none).
    pub choice: i32,
    pub score: i32,
}

impl Default for Candidate {
    fn default() -> Self {
        Self {
            choice: NO_CANDIDATE,
            score: NO_CANDIDATE,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ImprovementBest {
    pub overall: Candidate,
    pub building: Candidate,
}

impl ImprovementBest {
    pub fn consider(&mut self, item: u8, score: i32) {
        let candidate = Candidate {
            choice: -i32::from(item),
            score,
        };
        if score < self.overall.score {
            self.overall = candidate;
        }
        if score < self.building.score {
            self.building = candidate;
        }
    }
}

pub struct HomeImprovementInputs {
    pub weights: ImprovementWeights,
    pub policy: u8,
    pub human_owner: bool,
    pub difficulty: u8,
    pub government: u8,
    pub science_rate: u8,
    pub leader_aggression: i8,
    pub city_size: i8,
    /// The signed size byte at the census loop's final index. This can
    /// differ from either the scored city's size or the largest Palace city.
    pub size_past_last_city: i8,
    pub palace_cities: i32,
    pub largest_palace_city: i32,
    pub city_has_palace: bool,
    pub mood: Mood,
    pub shields: i32,
    pub shield_waste: i32,
    pub trade_lost: i32,
    pub net_trade: i32,
    pub happy: i32,
    pub unhappy: i32,
    pub food_surplus: i32,
    pub farmland: i32,
    pub aqueduct_limit: u8,
    pub sewer_limit: u8,
    pub aggressive_units: i32,
    /// Signed civ word at native offset `0x5f68c4` for the leading human.
    pub leading_human_temple_adjustment: i16,
    /// Civ byte `0x5f69ad` for the leading human, tested for zero by SDI.
    pub leading_human_sdi_flag: u8,
    pub manhattan_exists: bool,
    /// Active wonders belonging to the owner, indexed from native wonder 0.
    pub active_wonders: u32,
    pub human_civs: u8,
    pub owner_treaties: [u32; 8],
    pub civs_with_city_on_landmass: u8,
    /// Number of the three City Walls advance bytes with any knower.
    pub wall_advances_known: u8,
    /// `0x5537c9(owner) + 0x55376f()`, the chooser's local `-0x54`: 0 without a space race, 1 while there is one, 2 for a
    /// computer civ that fears a person will win it.
    pub race: u8,
    /// Advance 76, Space Flight, by the owner.
    pub knows_space_flight: bool,
}

pub struct HomeImprovementScorer<'a> {
    input: &'a HomeImprovementInputs,
}

impl<'a> HomeImprovementScorer<'a> {
    pub fn new(scope: Scope, input: &'a HomeImprovementInputs) -> Result<Self, SituationError> {
        if scope.network_game {
            return Err(SituationError::NetworkGame);
        }
        if scope.several_maps {
            return Err(SituationError::SeveralMaps);
        }
        if input.weights.leader_civilization == -3 || input.weights.local_barracks < 0 {
            return Err(SituationError::InvalidRecord);
        }
        Ok(Self { input })
    }

    /// Raw points for a home improvement. Coastal, military and spaceship
    /// improvements belong to the other slices.
    pub fn points(&self, item: u8) -> Option<ImprovementPoints> {
        let input = self.input;
        let size = i32::from(input.city_size);
        let mood = input.mood;
        let trade = input.net_trade;
        let mut marked = false;
        let points = match item {
            1 => {
                let stale_size = i32::from(input.size_past_last_city);
                let would_move = input.palace_cities == 1
                    && !input.human_owner
                    && stale_size > 2 * input.largest_palace_city;
                if (input.palace_cities == 0 || would_move)
                    && (matches!(input.policy, 0 | 4 | 5) || input.shield_waste > 3)
                {
                    marked = input.shield_waste > 3 && input.weights.at_war;
                    2 - i32::from(stale_size >= 10) - i32::from(stale_size >= 15)
                } else {
                    NO_CANDIDATE
                }
            }
            2 => {
                marked = true;
                self.barracks()
            }
            3 if !self.wonder_works(0) => {
                let base = if input.shields >= 3 { 4 } else { 8 };
                let unhappiness = 2 * i32::from(input.unhappy >= input.happy);
                let human = if input.human_owner {
                    (i32::from(input.difficulty) + 4 - i32::from(input.size_past_last_city)).max(0)
                } else {
                    0
                };
                base + unhappiness + human
            }
            4 => mood_points(mood, 9, -5, NO_CANDIDATE),
            5 => {
                let base = (10 - (trade >> 1)).clamp(1, 10);
                mood_points(mood, base - 1, -4, base)
            }
            6 => (10 - trade / 3).clamp(1, 10),
            7 => {
                let base = 14 - 2 * input.shield_waste - input.trade_lost;
                if input.government == 6 {
                    if mood == Mood::Disorder {
                        -1
                    } else {
                        base
                    }
                } else if input.human_owner {
                    base
                } else {
                    base - i32::from(input.leading_human_temple_adjustment) / 2
                }
            }
            8 if !self.wonder_works(6) => {
                marked = true;
                self.city_walls()
            }
            9 => self.growth_limit(input.aqueduct_limit),
            10 => {
                let base = (10 - trade / 3).clamp(1, 10);
                mood_points(mood, base - 1, 0, base)
            }
            11 if !self.wonder_works(10) => mood_points(mood, 8, -3, NO_CANDIDATE),
            12 if input.science_rate != 0 && !self.has_enough_science() => {
                (10 - (trade >> 2)).clamp(2, 10)
            }
            14 if mood == Mood::Disorder => -2,
            15 | 20 => (14 - input.shields).clamp(1, 14),
            16 | 18 | 21 => (12 - input.shields / 4).clamp(2, 12),
            17 => {
                marked = true;
                self.sdi()
            }
            19 => (12 - input.shields / 5).clamp(2, 14),
            // In fear of losing the race, only a mood is a reason for a Stock Exchange (`0x4812bd`).
            22 if input.race < 2 || mood != Mood::Ordinary => {
                let base = (11 - (trade >> 2)).clamp(2, 11);
                mood_points(mood, base - 1, 0, base)
            }
            23 if input.race < 2 => self.growth_limit(input.sewer_limit),
            24 => (14 - (size >> 1) - 2 * input.farmland
                + 2 * i32::from(input.race)
                + (input.food_surplus >> 1))
                .clamp(2, 14),
            25 => (15 - (size >> 1) + 6 * i32::from(input.race)).clamp(2, 15),
            26 if input.science_rate != 0 && !self.has_enough_science() => {
                (11 - (trade >> 2)).clamp(2, 10)
            }
            33 if !self.wonder_works(21) => self.police_station(),
            1..=26 | 29 | 33 => NO_CANDIDATE,
            _ => return None,
        };
        Some(ImprovementPoints { points, marked })
    }

    pub fn choose(&self, mut eligible: impl FnMut(u8) -> bool) -> ImprovementBest {
        let mut best = ImprovementBest::default();
        for item in HOME_ITEMS.into_iter().filter(|item| eligible(*item)) {
            let raw = self.points(item).expect("home improvement ID");
            best.consider(item, self.input.weights.score(raw));
        }
        best
    }

    /// In a space race the civ that knows Space Flight builds no more for science (`0x481334`, `0x48137c`).
    fn has_enough_science(&self) -> bool {
        self.input.race != 0 && self.input.knows_space_flight
    }

    fn wonder_works(&self, wonder: u8) -> bool {
        self.input.active_wonders & (1 << wonder) != 0
    }

    fn barracks(&self) -> i32 {
        let input = self.input;
        let civilization = i32::from(input.weights.leader_civilization);
        let aggression = i32::from(input.leader_aggression);
        let local = input.weights.local_barracks;
        let mut points = civilization + local + 4 - aggression;
        if (aggression < 0 || civilization > 0) && civilization + aggression != 0 {
            points += local;
        }
        if input.human_owner {
            match input.difficulty {
                3 => points = points * 3 / 2,
                4.. => points *= 2,
                _ => {}
            }
        }
        points
    }

    fn city_walls(&self) -> i32 {
        let input = self.input;
        let mut points = 10 - (i32::from(input.city_size) >> 1);
        for civ in 1..8 {
            if input.human_civs & (1 << civ) != 0 {
                points -= 2 * i32::from(input.owner_treaties[civ] & 0x2010 != 0);
                points -= i32::from(input.civs_with_city_on_landmass & (1 << civ) != 0);
            }
        }
        points += 2 * i32::from(input.wall_advances_known);
        points.clamp(1, 10) - 4 * i32::from(input.city_has_palace)
    }

    fn growth_limit(&self, limit: u8) -> i32 {
        let remaining =
            i32::from(limit) - i32::from(self.input.city_size) - (self.input.food_surplus >> 1);
        if remaining <= 0 {
            (remaining + 4).clamp(1, 20)
        } else {
            NO_CANDIDATE
        }
    }

    fn sdi(&self) -> i32 {
        let input = self.input;
        if input.mood == Mood::Disorder {
            return NO_CANDIDATE;
        }
        let size = i32::from(input.city_size);
        let mut points = ((15 - size).clamp(1, 15) + 1) / 2;
        if !input.manhattan_exists {
            points *= 2;
        }
        if input.leading_human_sdi_flag == 0 {
            points *= 2;
        }
        points -= i32::from(size >= 10);
        if input.city_has_palace {
            0
        } else {
            points
        }
    }

    fn police_station(&self) -> i32 {
        let input = self.input;
        let mut units = input.aggressive_units;
        if input.government >= 6 {
            units *= 2;
        }
        if input.government >= 5 && units != 0 && input.happy - input.unhappy <= 1 {
            units += 2;
        }
        10 - units
    }
}

fn mood_points(mood: Mood, balanced: i32, disorder: i32, ordinary: i32) -> i32 {
    match mood {
        Mood::Balanced => balanced,
        Mood::Disorder => disorder,
        Mood::Ordinary => ordinary,
    }
}

#[cfg(test)]
mod tests;
