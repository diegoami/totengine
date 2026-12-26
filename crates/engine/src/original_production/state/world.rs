use super::{
    founding_flags, unit_totals, validate_scope, work_request, CachedCityTotals, FoundingTile,
    HomeUnit, StateError, WorkInputs, WorkRequest, WorkScratch, WorkSite,
};
use crate::city_phase::CityTotals as RefreshedTotals;
use crate::movement::OCEAN_TERRAIN;
use crate::original_production::situation::{CityTotals, Scope};
use crate::yields::{CENTRE, RADIUS_DX, RADIUS_DY};
use crate::{City, Unit, WorldState};
use tot_kit::Rules;

impl WorldState {
    /// Gather the chooser's cache immediately after a successful refresh of
    /// `index`. The engine's economy supplies net trade and corruption
    /// separately. The original retains pre-corruption trade as well.
    pub fn production_totals_snapshot(
        &self,
        scope: Scope,
        rules: &Rules,
        index: usize,
        refreshed: &RefreshedTotals,
    ) -> Result<CachedCityTotals, StateError> {
        validate_scope(scope)?;
        let city = surface_city(self, index)?;
        let owner = owner_of(city)?;
        let units = unit_totals(
            self.game_mode,
            self.units
                .iter()
                .filter(|unit| {
                    unit.id != 0 && unit.owner == owner && usize::from(unit.home) == index
                })
                .map(|unit| {
                    let kind = usize::from(unit.type_id);
                    let role = rules.unit_role(kind).unwrap_or(0) as i8;
                    let armed = rules.unit_attack(kind).unwrap_or(0) != 0;
                    let air = rules.unit_domain(kind) == Some(1);
                    let sheltered = armed && role < 6 && !air && is_sheltered(self, city, unit);
                    HomeUnit {
                        live_owned_and_homed: true,
                        role,
                        armed,
                        air,
                        sheltered,
                    }
                }),
        );
        Ok(CachedCityTotals {
            economy: CityTotals {
                food: refreshed.output.food,
                settler_food: refreshed.settler_food,
                settlers: refreshed.settlers,
                shields: refreshed.output.shields,
                support: refreshed.support,
                trade: refreshed
                    .output
                    .trade
                    .wrapping_add(refreshed.output.corruption),
                trade_lost: refreshed.output.corruption,
                happy: refreshed.mood.happy,
                unhappy: refreshed.mood.unhappy,
                shield_row: self.shield_rows(rules, owner),
            },
            waste: refreshed.output.waste,
            aggressive_units: units.aggressive,
            supported_units: units.supported,
        })
    }

    /// Project the original founding flags for a surface location. This
    /// reads the sea size word from the retained landmass table.
    pub fn production_founding_flags(
        &self,
        scope: Scope,
        x: u16,
        y: u16,
        flags: u32,
    ) -> Result<u32, StateError> {
        validate_scope(scope)?;
        if self.map.stored_index(x, y).is_none() {
            return Err(StateError::InvalidRecord);
        }
        let mut tiles = [None; 9];
        for (slot, radius) in (0..8).chain(std::iter::once(CENTRE)).enumerate() {
            let Some((x, y)) = self.offset_tile(x, y, RADIUS_DX[radius], RADIUS_DY[radius]) else {
                continue;
            };
            let index = self
                .map
                .stored_index(x, y)
                .ok_or(StateError::InvalidRecord)?;
            let terrain = *self
                .map
                .terrain
                .get(index)
                .ok_or(StateError::InvalidRecord)?
                & 0x0f;
            let river = *self.map.river.get(index).ok_or(StateError::InvalidRecord)?;
            let region = *self
                .map
                .landmass
                .get(index)
                .ok_or(StateError::InvalidRecord)?;
            let sea_size = if terrain == OCEAN_TERRAIN {
                self.map
                    .landmass_values
                    .get(usize::from(region))
                    .copied()
                    .ok_or(StateError::MissingSeaSize)?
            } else {
                0
            };
            tiles[slot] = Some(FoundingTile {
                terrain,
                river,
                region,
                sea_size,
            });
        }
        Ok(founding_flags(flags, tiles))
    }

    /// Read the city and map facts for the work-request routine. The
    /// caller supplies the cached work scratch and the site search, and
    /// receives the flag and note updates without mutating the world.
    pub fn production_work_request(
        &self,
        scope: Scope,
        index: usize,
        scratch: WorkScratch,
        mut search: impl FnMut() -> Option<WorkSite>,
    ) -> Result<WorkRequest, StateError> {
        validate_scope(scope)?;
        if scratch.site.is_some_and(|site| site.map != 0) {
            return Err(StateError::SeveralMaps);
        }
        let city = surface_city(self, index)?;
        let owner = owner_of(city)?;
        let mut pollution = Vec::new();
        for radius in 0..CENTRE {
            let Some((x, y)) =
                self.offset_tile(city.x, city.y, RADIUS_DX[radius], RADIUS_DY[radius])
            else {
                continue;
            };
            let tile = self
                .map
                .stored_index(x, y)
                .ok_or(StateError::InvalidRecord)?;
            let bits = *self
                .map
                .improvements
                .get(tile)
                .ok_or(StateError::InvalidRecord)?;
            if bits & 0x82 == 0x80 {
                pollution.push(WorkSite {
                    x: i32::from(x),
                    y: i32::from(y),
                    map: 0,
                });
            }
        }
        let advance = 67;
        let mut other_map = false;
        let request = work_request(
            WorkInputs {
                flags: city.flags,
                size: city.size as u8 as i8,
                human: self.human_mask & (1 << owner) != 0,
                knows_advance_67: owner != 0
                    && self.techs[usize::from(owner)][advance / 8] & (1 << (advance % 8)) != 0,
                palace: city.has_building(crate::founding::PALACE),
                pollution: &pollution,
            },
            scratch,
            || {
                let result = search();
                other_map |= result.is_some_and(|site| site.map != 0);
                result
            },
        );
        if other_map {
            return Err(StateError::SeveralMaps);
        }
        Ok(request)
    }
}

fn surface_city(world: &WorldState, index: usize) -> Result<&City, StateError> {
    let city = world
        .cities
        .get(index)
        .filter(|city| city.city_id != 0)
        .ok_or(StateError::InvalidRecord)?;
    if city.map_id != 0 {
        return Err(StateError::SeveralMaps);
    }
    Ok(city)
}

fn owner_of(city: &City) -> Result<u8, StateError> {
    let owner = (city.owner & 0xf) as u8;
    if owner >= 8 {
        return Err(StateError::InvalidRecord);
    }
    Ok(owner)
}

/// `0x566c40`: half the sum of the offsets, x the short way round.
fn halved_distance(world: &WorldState, a: (u16, u16), b: (u16, u16)) -> i32 {
    let width = (2 * world.map.stored_w) as i32;
    let mut dx = (i32::from(a.0) - i32::from(b.0)).abs();
    if world.wraps() && width / 2 < dx {
        dx = width - dx;
    }
    (dx + (i32::from(a.1) - i32::from(b.1)).abs()) >> 1
}

fn is_sheltered(world: &WorldState, home: &City, unit: &Unit) -> bool {
    if (unit.x, unit.y) == (home.x, home.y) {
        return true;
    }
    let Some(tile) = world.map.stored_index(unit.x, unit.y) else {
        return false;
    };
    let bits = world.map.improvements.get(tile).copied().unwrap_or(0);
    if bits & 0xc2 == 2
        && world.cities.iter().any(|city| {
            city.city_id != 0 && city.map_id == 0 && (city.x, city.y) == (unit.x, unit.y)
        })
    {
        return true;
    }
    bits & 0x42 == 0x40
        && world.cities.iter().any(|city| {
            city.city_id != 0
                && city.map_id == 0
                && city.owner == home.owner
                && halved_distance(world, (unit.x, unit.y), (city.x, city.y)) <= 3
        })
}
