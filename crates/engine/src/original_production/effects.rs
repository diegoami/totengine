//! The production chooser's ring, sales, airlift, and what a city fetches by its Transporter from another map
//! (`tools/city_fetch_check.py`: 1,200 native contexts on three maps).
//! Outputs describe effects for the caller to apply. Map lookups, stack
//! accessors, movement and the eventual writes belong to the caller.

use super::situation::Scope;
use crate::rng::GameRng;

pub const RING_TILES: usize = 20;
const AIRPORT: u64 = 1 << 32;
const TRANSPORTER: u64 = 1 << 35;
const AIRLIFT_USED: u32 = 0x10000;
const TRANSPORTER_USED: u32 = 0x20000000;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EffectsError {
    NetworkGame,
    MultipleMapsTransporter,
    SpaceRace,
    InvalidDestination,
}

fn check_scope(scope: Scope) -> Result<(), EffectsError> {
    if scope.network_game {
        return Err(EffectsError::NetworkGame);
    }
    if scope.several_maps {
        return Err(EffectsError::MultipleMapsTransporter);
    }
    if scope.space_race {
        return Err(EffectsError::SpaceRace);
    }
    Ok(())
}

fn is_human(owner: u8, human_mask: u8) -> bool {
    owner < 8 && human_mask & (1 << owner) != 0
}

#[derive(Clone, Copy, Debug)]
pub struct StackHead {
    pub owner: u8,
    /// Total returned by the native stack counter (mode 2).
    pub units: i32,
}

#[derive(Clone, Copy, Debug)]
pub struct RingTile {
    pub terrain: u8,
    pub worked: bool,
    /// Tile accessor's owner, independently of the real stack.
    pub advertised_unit_owner: Option<u8>,
    pub stack: Option<StackHead>,
    pub improvements: u8,
    /// Return value of the irrigation question `0x56cf7a`.
    pub irrigation: u8,
    pub irrigation_rule: i8,
    pub resource: bool,
    pub visible_to: u8,
    pub river: bool,
}

pub struct RingInputs<'a> {
    pub scope: Scope,
    pub owner: u8,
    pub human_mask: u8,
    pub city_flags: u32,
    pub food_surplus: i32,
    pub settlers: i32,
    /// Last distance left by the native nearest-port query.
    pub nearest_port_distance: i32,
    /// Native ring order; `None` is off the map.
    pub tiles: &'a [Option<RingTile>; RING_TILES],
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct IrrigationGift {
    pub ring_slot: usize,
    pub improvement_bits: u8,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RingEffects {
    pub food_surplus: i32,
    pub nearest_port_distance: i32,
    pub weighted_ocean: i32,
    pub foreign_units: i32,
    pub farmland: i32,
    pub gift: Option<IrrigationGift>,
}

pub fn ring(input: RingInputs<'_>) -> Result<RingEffects, EffectsError> {
    check_scope(input.scope)?;
    let mut look_for_gift = input.food_surplus == 0
        && !is_human(input.owner, input.human_mask)
        && input.city_flags & 0x40 == 0
        && input.settlers == 0;
    let mut candidate = None;
    let mut out = RingEffects {
        food_surplus: input.food_surplus,
        nearest_port_distance: input.nearest_port_distance,
        weighted_ocean: 0,
        foreign_units: 0,
        farmland: 0,
        gift: None,
    };
    for (ring_slot, tile) in input.tiles.iter().enumerate() {
        let Some(tile) = tile else { continue };
        if tile.terrain == 10 {
            out.weighted_ocean += if tile.worked { 4 } else { 1 };
        }
        if tile
            .advertised_unit_owner
            .is_some_and(|owner| owner != input.owner)
        {
            if let Some(head) = tile.stack.filter(|head| head.owner != input.owner) {
                out.foreign_units += head.units;
            }
        }
        if tile.improvements & 0x0c == 0x0c {
            out.farmland += 1;
        }
        if look_for_gift
            && tile.irrigation == 1
            && tile.improvements & 4 == 0
            && tile.irrigation_rule < 0
        {
            candidate = Some((ring_slot, tile));
            if tile.terrain == 1 && tile.resource {
                look_for_gift = false;
            }
        }
    }
    if let Some((ring_slot, tile)) = candidate.filter(|(_, t)| t.visible_to & input.human_mask == 0)
    {
        out.gift = Some(IrrigationGift {
            ring_slot,
            improvement_bits: if tile.river { 4 } else { 0x14 },
        });
        out.food_surplus += 1;
    }
    Ok(out)
}

/// The fields needed from one city, including stack answers outside this slice.
#[derive(Clone, Copy, Debug)]
pub struct City<'a> {
    pub live: bool,
    pub owner: u8,
    pub buildings: u64,
    pub flags: u32,
    pub landmass: u8,
    pub policy: u8,
    pub foreign_neighbour: bool,
    /// It lies on another map than the choosing city.
    pub elsewhere: bool,
    pub stack: Option<SourceStack<'a>>,
}

#[derive(Clone, Copy, Debug)]
pub struct SourceStack<'a> {
    pub defenders: i32,
    pub units: i32,
    /// The units returned in native stack traversal order. Unit slots index
    /// `PostDefenceInputs::units`.
    pub members: &'a [usize],
}

#[derive(Clone, Copy, Debug)]
pub struct AirUnit {
    pub owner: u8,
    pub role: i8,
    pub flags: u16,
    /// The movement allowance returned by `0x568da2`, before division by
    /// the movement multiplier.
    pub movement: i32,
    /// On another map than the choosing city.
    pub elsewhere: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReplacedBuilding {
    Granary = 3,
    ResearchLab = 26,
    PoliceStation = 33,
    Cathedral = 11,
}

const SALES: [(ReplacedBuilding, usize); 4] = [
    (ReplacedBuilding::Granary, 0),
    (ReplacedBuilding::ResearchLab, 26),
    (ReplacedBuilding::PoliceStation, 21),
    (ReplacedBuilding::Cathedral, 10),
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sale {
    pub building: ReplacedBuilding,
    pub refund: i32,
}

pub struct PostDefenceInputs<'a> {
    pub scope: Scope,
    pub human_mask: u8,
    pub current_civ: u8,
    pub destination: usize,
    pub cities: &'a [City<'a>],
    /// The global unit table, in slot order, with absent slots as `None`.
    pub units: &'a [Option<AirUnit>],
    /// From each other civilization towards the destination's owner.
    pub war_on_owner: u8,
    pub active_wonders: u32,
    /// Shield costs of the four improvements in sale order.
    pub sale_costs: [u8; 4],
    pub shield_row: i32,
    pub treasury: i32,
    pub defender_shortage: i32,
    /// Slot left by the census before the airlift and transporter scans.
    pub comparison_city_slot: usize,
    pub movement_multiplier: std::num::NonZeroU8,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Interception {
    pub fighter: usize,
    pub low: i32,
    pub high: i32,
    pub value: i32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AirliftNotice {
    SurvivedAttack,
    ShotDown,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Airlift {
    /// Spend this unit's movement and move it from `source` to `destination`.
    /// Set the two cities' airlift-used flags even if the unit is then lost.
    pub unit: usize,
    pub source: usize,
    pub destination: usize,
    pub interceptions: Vec<Interception>,
    pub notice: Option<AirliftNotice>,
}

/// The unit comes from the city on another map by the Transporters of both; nobody interrupts. Its movement is spent, and
/// both cities are marked.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Fetched {
    pub unit: usize,
    pub source: usize,
    pub destination: usize,
}

#[derive(Debug, PartialEq, Eq)]
pub struct PostDefenceEffects {
    pub sales: Vec<Sale>,
    pub treasury: i32,
    pub destination_buildings: u64,
    pub airlift: Option<Airlift>,
    /// The city has a Transporter that may work, and has looked at the cities of other maps.
    pub transporter_scanned: bool,
    pub fetched: Option<Fetched>,
    /// The counter carried into scoring, which can read the referenced city's size.
    pub comparison_city_slot: usize,
}

pub fn after_defence(
    input: PostDefenceInputs<'_>,
    mut distance: impl FnMut(usize, usize) -> i32,
    rng: &mut impl GameRng,
) -> Result<PostDefenceEffects, EffectsError> {
    check_scope(input.scope)?;
    let dest = input
        .cities
        .get(input.destination)
        .filter(|city| city.live && city.owner < 8)
        .ok_or(EffectsError::InvalidDestination)?;
    let mut out = PostDefenceEffects {
        sales: Vec::new(),
        treasury: input.treasury,
        destination_buildings: dest.buildings,
        airlift: None,
        transporter_scanned: false,
        fetched: None,
        comparison_city_slot: input.comparison_city_slot,
    };
    if is_human(dest.owner, input.human_mask) {
        return Ok(out);
    }

    for ((building, wonder), cost) in SALES.into_iter().zip(input.sale_costs) {
        if input.active_wonders & (1 << wonder) != 0 && dest.buildings & (1 << building as u8) != 0
        {
            let refund = i32::from(cost).wrapping_mul(input.shield_row);
            out.sales.push(Sale { building, refund });
            out.treasury = out.treasury.wrapping_add(refund);
            out.destination_buildings &= !(1 << building as u8);
        }
    }

    if input.current_civ == dest.owner && dest.policy != 4 && dest.policy != 5 {
        if dest.buildings & AIRPORT != 0 && dest.flags & AIRLIFT_USED == 0 {
            find_airlift(&input, dest, &mut out, &mut distance, rng);
        }
        if dest.buildings & TRANSPORTER != 0 && dest.flags & TRANSPORTER_USED == 0 {
            out.transporter_scanned = true;
            fetch(&input, dest, &mut out);
        }
    }
    Ok(out)
}

fn find_airlift(
    input: &PostDefenceInputs<'_>,
    dest: &City<'_>,
    out: &mut PostDefenceEffects,
    distance: &mut impl FnMut(usize, usize) -> i32,
    rng: &mut impl GameRng,
) {
    out.comparison_city_slot = input.cities.len();
    for (source, city) in input.cities.iter().enumerate() {
        if !city.live
            || city.owner != dest.owner
            || source == input.destination
            || city.buildings & AIRPORT == 0
            || city.elsewhere
            || city.flags & AIRLIFT_USED != 0
            || city.foreign_neighbour
        {
            continue;
        }
        let useful_source = if city.landmass == dest.landmass {
            input.defender_shortage >= 2
        } else {
            city.policy != dest.policy
        };
        let Some(stack) = city.stack.filter(|_| useful_source) else {
            continue;
        };
        let minimum = if city.policy == 4 { 2 } else { 3 };
        if (dest.policy == 1 && stack.defenders < 2) || stack.units < minimum {
            continue;
        }

        out.comparison_city_slot = source;
        // The first suitable city ends the search even if its stack has no
        // unit of the required role.
        if let Some(unit) = stack.members.iter().copied().find(|&slot| {
            input
                .units
                .get(slot)
                .and_then(|u| *u)
                .is_some_and(|u| i16::from(u.role) == i16::from(dest.policy))
        }) {
            out.airlift = Some(intercept(input, source, unit, distance, rng));
        }
        return;
    }
}

/// `0x4805bf..0x480c63`: from the first city of the owner on another map that can spare one.
fn fetch(input: &PostDefenceInputs<'_>, dest: &City<'_>, out: &mut PostDefenceEffects) {
    let mut cities = input.cities.iter().enumerate();
    let found = cities.find_map(|(source, city)| {
        let ready = city.live
            && city.elsewhere
            && city.owner == dest.owner
            && city.buildings & TRANSPORTER != 0
            && city.flags & TRANSPORTER_USED == 0;
        let stack = city.stack.filter(|_| ready)?;
        let minimum = if city.policy == 4 { 2 } else { 3 };
        let spares = (dest.policy != 1 || stack.defenders >= 2) && stack.units >= minimum;
        spares.then_some((source, stack))
    });
    out.comparison_city_slot = found.map_or(input.cities.len(), |(source, _)| source);
    // As with the airlift, a city without the wanted kind ends the search.
    let Some((source, stack)) = found else {
        return;
    };
    let wanted = |slot: &usize| {
        let unit = input.units.get(*slot).and_then(|u| *u);
        unit.is_some_and(|u| i16::from(u.role) == i16::from(dest.policy))
    };
    out.fetched = (stack.members.iter().copied().find(wanted)).map(|unit| Fetched {
        unit,
        source,
        destination: input.destination,
    });
}

fn intercept(
    input: &PostDefenceInputs<'_>,
    source: usize,
    unit: usize,
    distance: &mut impl FnMut(usize, usize) -> i32,
    rng: &mut impl GameRng,
) -> Airlift {
    let mut interceptions = Vec::new();
    let mut notice = None;
    for (fighter, candidate) in input.units.iter().enumerate() {
        let Some(candidate) = candidate else { continue };
        if candidate.role != 3
            || candidate.elsewhere
            || !is_human(candidate.owner, input.human_mask)
            || input.war_on_owner & (1 << candidate.owner) == 0
        {
            continue;
        }
        let reach = candidate.movement / i32::from(input.movement_multiplier.get());
        if reach < distance(fighter, input.destination) && reach < distance(fighter, source) {
            continue;
        }
        let high = if candidate.flags & 0x2000 != 0 { 2 } else { 5 };
        let value = rng.next_between(0, high);
        interceptions.push(Interception {
            fighter,
            low: 0,
            high,
            value,
        });
        if value == 0 {
            notice = Some(AirliftNotice::ShotDown);
            break;
        }
        notice = Some(AirliftNotice::SurvivedAttack);
    }
    Airlift {
        unit,
        source,
        destination: input.destination,
        interceptions,
        notice,
    }
}

#[cfg(test)]
mod tests;
