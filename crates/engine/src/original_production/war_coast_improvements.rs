//! Raw improvement points for the war and coastal cases of the production
//! chooser. The shared loop weighs these points and resolves the best score.

use super::situation::Scope;

const NO_SCORE: i32 = 999;
const PALACE: u8 = 1;
const FACTORY: u8 = 15;
const MANUFACTURING_PLANT: u8 = 16;
const RESTRICTED_AIR_DEFENCE_SITE: u32 = 0x4_0000;

#[derive(Clone, Copy, Debug, Default)]
pub struct CivThreat {
    /// Counts for types 28, 29, 31 and 44, in that order.
    pub aircraft: [u8; 4],
    /// Counts for types 36 through 40, in that order.
    pub ships: [u8; 5],
    pub reputation: u8,
    /// The focal city's owner's treaty towards this civ.
    pub treaty_from_owner: u32,
    /// The treaty in the opposite direction.
    pub treaty_to_owner: u32,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct City {
    pub buildings: u64,
    pub flags: u32,
    pub in_disorder: bool,
    pub weighted_ocean_tiles: i32,
    pub food_surplus: i32,
    pub shields: i32,
    pub shield_support: i32,
    /// Size at the inherited loop slot, which can differ from this city.
    /// A zeroed empty slot contributes zero.
    pub inherited_city_size: i8,
    /// The native neighbour query asks for the particular sea with ID 1.
    pub touches_sea_one: bool,
    pub nearest_port_distance: i32,
    pub local_ship_weight: i32,
}

impl City {
    fn has(self, building: u8) -> bool {
        self.buildings & (1 << building) != 0
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Region {
    pub cities: u8,
    pub policy: u8,
    pub marked: bool,
    pub airports: i32,
    pub transporters: i32,
    pub ports: i32,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Inputs {
    pub scope: Scope,
    pub city: City,
    pub region: Region,
    pub civs: [CivThreat; 8],
    pub owner: u8,
    pub human_mask: u8,
    pub leading_human: u8,
    pub at_war: bool,
    pub leader_aggression: i8,
    pub leader_civilization: i8,
    pub advance_zero_known: bool,
    pub game_family: u8,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WarCoastPoints {
    pub points: i32,
    pub marked: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Request {
    Improvement(u8),
    PlayerPreferences,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    NetworkGame,
    SeveralMaps,
    SpaceRace,
    PlayerPreferences,
    OtherImprovement,
    InvalidCivilization,
}

/// Score an eligible item before the shared weighting step. Eligibility,
/// weighting and strict comparison with the running best are separate.
pub fn points(request: Request, input: &Inputs) -> Result<WarCoastPoints, Error> {
    if input.scope.network_game {
        return Err(Error::NetworkGame);
    }
    if input.scope.several_maps {
        return Err(Error::SeveralMaps);
    }
    if input.scope.space_race {
        return Err(Error::SpaceRace);
    }
    if input.owner >= 8 || input.leading_human >= 8 {
        return Err(Error::InvalidCivilization);
    }
    let Request::Improvement(item) = request else {
        return Err(Error::PlayerPreferences);
    };
    let city = input.city;
    let (points, marked) = match item {
        27 => {
            let threat = threat_weight(input, air_weight);
            let mut points = (12 - threat).clamp(1, 12);
            if city.flags & RESTRICTED_AIR_DEFENCE_SITE != 0 {
                points -= 3;
            }
            (points, defence_mark(input))
        }
        28 if city.touches_sea_one => {
            let threat = threat_weight(input, sea_weight);
            ((12 - threat).clamp(1, 12), defence_mark(input))
        }
        30 | 31 if city.in_disorder => (NO_SCORE, false),
        30 => {
            let points = sea_tiles_points(city);
            let points = if city.food_surplus <= 0 {
                points / 2
            } else {
                points
            };
            (points, false)
        }
        31 => (offshore_points(city), false),
        32 => (airport_points(input), input.at_war),
        34 if city.touches_sea_one => (port_points(input), false),
        35 if input.game_family != 0 => (transporter_points(input), input.at_war),
        28 | 34 | 35 | 39 => (NO_SCORE, false),
        36..=38 => return Err(Error::SpaceRace),
        _ => return Err(Error::OtherImprovement),
    };
    Ok(WarCoastPoints { points, marked })
}

fn threat_weight(input: &Inputs, weight: fn(CivThreat, bool) -> i32) -> i32 {
    if input.human_mask & (1 << input.owner) == 0 {
        return weight(input.civs[usize::from(input.leading_human)], false);
    }
    input
        .civs
        .iter()
        .copied()
        .enumerate()
        .skip(1)
        .filter(|(index, _)| *index != usize::from(input.owner))
        .map(|(_, civ)| {
            let points = weight(civ, true);
            if civ.treaty_from_owner & 0x2000 != 0 || civ.treaty_to_owner & 0x10 != 0 {
                points
            } else {
                points / 2
            }
        })
        .sum()
}

fn air_weight(civ: CivThreat, human: bool) -> i32 {
    let [a, b, c, d] = civ.aircraft.map(i32::from);
    if human {
        a + b + c + d
    } else {
        2 * (2 * a + b + 2 * c + d)
    }
}

fn sea_weight(civ: CivThreat, human: bool) -> i32 {
    let [a, b, c, d, e] = civ.ships.map(i32::from);
    if human {
        a / 2 + b / 2 + c + d + 2 * e
    } else {
        a + b + 3 * c + 3 * d + 5 * e
    }
}

fn defence_mark(input: &Inputs) -> bool {
    input.at_war
        || !input.civs.iter().enumerate().skip(1).any(|(index, civ)| {
            input.human_mask & (1 << index) != 0
                && (civ.reputation > 4 || civ.treaty_from_owner & 0x2000 != 0)
        })
}

fn sea_tiles_points(city: City) -> i32 {
    (16 - city.weighted_ocean_tiles).clamp(2, 16)
}

fn offshore_points(city: City) -> i32 {
    let mut points = sea_tiles_points(city);
    if city.has(FACTORY) {
        points /= 2;
    }
    if city.has(MANUFACTURING_PLANT) {
        points /= 2;
    }
    let half_size = i32::from(city.inherited_city_size) / 2;
    let production_low = city.shields - city.shield_support <= city.shields / 3;
    if (production_low || half_size > city.shields) && half_size <= city.weighted_ocean_tiles / 4 {
        points -= 2;
    }
    points
}

fn airport_points(input: &Inputs) -> i32 {
    let region = input.region;
    let mut points = 4 * region.airports + 4 - i32::from(input.leader_aggression);
    if region.policy == 4 {
        points /= 2;
    }
    if !input.advance_zero_known {
        points *= 2;
    }
    regional_infrastructure(points, region.airports, input)
}

fn transporter_points(input: &Inputs) -> i32 {
    let region = input.region;
    let mut points = 4 * region.transporters + 5 - i32::from(input.leader_aggression);
    if region.policy == 4 {
        points /= 3;
    }
    regional_infrastructure(points, region.transporters, input)
}

fn regional_infrastructure(mut points: i32, count: i32, input: &Inputs) -> i32 {
    let region = input.region;
    if region.cities == 1 || region.marked && count == 0 {
        points = points.min(i32::from(region.cities));
    }
    if input.city.has(PALACE) {
        points = points.min(0);
    }
    points
}

fn port_points(input: &Inputs) -> i32 {
    let city = input.city;
    let ports = input.region.ports;
    let raw = 11 - (city.nearest_port_distance.min(40) >> 2) - 5 * city.local_ship_weight
        + 2 * ports
        - i32::from(input.leader_aggression)
        + i32::from(input.leader_civilization);
    let points = raw.clamp(2, 15);
    if input.leader_aggression < 0 {
        points + ports
    } else {
        points
    }
}

#[cfg(test)]
mod tests;
