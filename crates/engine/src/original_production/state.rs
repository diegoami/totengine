//! Transient city and civilization state for the original production chooser.
//! The experimental native policy retains this tracker between city phases.

use super::situation::{CityTotals, Scope, NATIVE_UNIT_TYPES, UNIT_TYPES};

mod work_sites;
mod world;

pub const SHORE: u32 = 0x80;
pub const HYDRO_SITE: u32 = 0x800;
pub const WORK_REQUEST: u32 = 0x80000;
pub const SEA_ACCESS: u32 = 0x200000;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StateError {
    NetworkGame,
    SeveralMaps,
    SpaceRace,
    InvalidRecord,
    MissingSeaSize,
    MissingTotals,
}

fn validate_scope(scope: Scope) -> Result<(), StateError> {
    if scope.network_game {
        return Err(StateError::NetworkGame);
    }
    if scope.several_maps {
        return Err(StateError::SeveralMaps);
    }
    if scope.space_race {
        return Err(StateError::SpaceRace);
    }
    Ok(())
}

#[derive(Clone, Copy, Debug, Default)]
pub struct CachedCityTotals {
    pub economy: CityTotals,
    /// Waste remains separate from the after-waste shield output.
    pub waste: i32,
    pub aggressive_units: i32,
    /// The support ordinal, including units that paid no shield.
    pub supported_units: i32,
}

#[derive(Clone, Copy, Debug)]
pub struct ComputedCity {
    pub slot: usize,
    pub totals: CachedCityTotals,
}

/// A civilization's byte counts of cities producing each unit type.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ProductionCounts([u8; UNIT_TYPES]);

impl Default for ProductionCounts {
    fn default() -> Self {
        Self([0; UNIT_TYPES])
    }
}

/// The counts by unit type as the checksum of a game has them: the original's 80, and ToTPP's further ones if any is set,
/// so that a game without them keeps the checksum it always had.
pub(crate) fn in_digest(row: &[u8; UNIT_TYPES]) -> &[u8] {
    let more = row[NATIVE_UNIT_TYPES..].iter().any(|&n| n != 0);
    &row[..if more { UNIT_TYPES } else { NATIVE_UNIT_TYPES }]
}

impl ProductionCounts {
    /// Accept the strategy pass's `CivTables::building` row or the wrapper's
    /// returned row. A pass refreshes the counts, which then persist between
    /// answers rather than being rebuilt for every city.
    pub fn from_row(row: [u8; UNIT_TYPES]) -> Self {
        Self(row)
    }

    pub fn row(&self) -> &[u8; UNIT_TYPES] {
        &self.0
    }

    /// A temporary snapshot for the chooser, excluding this city's current
    /// unit. The original subtracts using byte arithmetic, including from 0.
    pub fn without_current(mut self, current: i8) -> Result<Self, StateError> {
        if current >= 0 {
            let count = self
                .0
                .get_mut(current as usize)
                .ok_or(StateError::InvalidRecord)?;
            *count = count.wrapping_sub(1);
        }
        Ok(self)
    }

    /// Add the actual remaining production after the answer. A refusal or
    /// unchanged answer adds the old item back. Use this on the temporary
    /// row only when the wrapper itself did not apply that increment.
    pub fn with_result(mut self, current: i8) -> Result<Self, StateError> {
        if current >= 0 {
            let count = self
                .0
                .get_mut(current as usize)
                .ok_or(StateError::InvalidRecord)?;
            *count = count.wrapping_add(1);
        }
        Ok(self)
    }
}

#[derive(Clone, Debug, Default)]
pub struct ProductionState {
    /// Provenance of the retained values, independent of the native marker.
    latest: Option<ComputedCity>,
    active_city: Option<usize>,
    best: [i16; 8],
    queues: [ProductionCounts; 8],
}

impl ProductionState {
    pub fn new(scope: Scope) -> Result<Self, StateError> {
        validate_scope(scope)?;
        Ok(Self::default())
    }

    /// Publish after a successful forced city computation. The chooser's
    /// unforced call reads [`Self::totals_for_chooser`] even for a different
    /// city, due to the self-comparison in the original `0x4c5268`.
    pub fn record_refresh(&mut self, city: usize, totals: CachedCityTotals) {
        self.latest = Some(ComputedCity { slot: city, totals });
        self.active_city = Some(city);
    }

    pub fn totals_for_chooser(&self) -> Result<ComputedCity, StateError> {
        self.latest.ok_or(StateError::MissingTotals)
    }

    /// The `0x5d75b8` computation marker. City finalization clears it while
    /// retaining the numeric globals and the source of the cached values.
    pub fn active_city(&self) -> Option<usize> {
        self.active_city
    }

    pub fn begin_civ_round(&mut self, civ: u8) -> Result<(), StateError> {
        *self
            .best
            .get_mut(usize::from(civ))
            .ok_or(StateError::InvalidRecord)? = 0;
        Ok(())
    }

    pub fn best_production(&self, civ: u8) -> Result<i16, StateError> {
        self.best
            .get(usize::from(civ))
            .copied()
            .ok_or(StateError::InvalidRecord)
    }

    /// End the city phase using the last totals, as at `0x4cb6f4`. The
    /// candidate is compared as a signed dword and written as a low word.
    pub fn finish_city_phase(&mut self, civ: u8) -> Result<(), StateError> {
        let totals = self.totals_for_chooser()?.totals.economy;
        let best = self
            .best
            .get_mut(usize::from(civ))
            .ok_or(StateError::InvalidRecord)?;
        let strength = totals.shields.wrapping_mul(2).wrapping_sub(totals.support);
        if i32::from(*best) <= strength {
            *best = strength as i16;
        }
        self.active_city = None;
        Ok(())
    }

    pub fn production_counts(&self, civ: u8) -> Result<ProductionCounts, StateError> {
        self.queues
            .get(usize::from(civ))
            .copied()
            .ok_or(StateError::InvalidRecord)
    }

    pub fn keep_production_counts(
        &mut self,
        civ: u8,
        row: ProductionCounts,
    ) -> Result<(), StateError> {
        *self
            .queues
            .get_mut(usize::from(civ))
            .ok_or(StateError::InvalidRecord)? = row;
        Ok(())
    }

    /// State carried from one replayed decision to the next.
    pub(crate) fn append_digest(&self, out: &mut Vec<u8>) {
        out.extend((self.active_city.map_or(u32::MAX, |slot| slot as u32)).to_le_bytes());
        out.push(u8::from(self.latest.is_some()));
        if let Some(ComputedCity { slot, totals }) = self.latest {
            let e = totals.economy;
            out.extend((slot as u32).to_le_bytes());
            for value in [
                e.food,
                e.settler_food,
                e.settlers,
                e.shields,
                e.support,
                e.trade,
                e.trade_lost,
                e.happy,
                e.unhappy,
                e.shield_row,
                totals.waste,
                totals.aggressive_units,
                totals.supported_units,
            ] {
                out.extend(value.to_le_bytes());
            }
        }
        for (best, counts) in self.best.into_iter().zip(&self.queues) {
            out.extend(best.to_le_bytes());
            out.extend(in_digest(counts.row()));
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct FoundingTile {
    pub terrain: u8,
    pub river: bool,
    pub region: u8,
    pub sea_size: i16,
}

/// Apply the native founding bits in the eight-neighbour order, followed
/// by the city tile itself. Off-map positions are `None`.
pub fn founding_flags(mut flags: u32, tiles: [Option<FoundingTile>; 9]) -> u32 {
    for tile in tiles.into_iter().flatten() {
        if tile.terrain == 10 {
            if tile.sea_size > 1 && (tile.region != 255 || flags & SHORE != 0) {
                flags |= SEA_ACCESS;
            }
            flags |= SHORE;
        }
        if tile.river || tile.terrain == 5 {
            flags |= HYDRO_SITE;
        }
    }
    flags
}

#[derive(Clone, Copy, Debug)]
pub struct HomeUnit {
    pub live_owned_and_homed: bool,
    pub role: i8,
    pub armed: bool,
    pub air: bool,
    /// At home, on a city tile, or in a qualifying nearby fortress.
    pub sheltered: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct UnitTotals {
    pub supported: i32,
    pub aggressive: i32,
}

pub fn unit_totals(game_family: u8, units: impl IntoIterator<Item = HomeUnit>) -> UnitTotals {
    let mut totals = UnitTotals::default();
    for unit in units {
        if !unit.live_owned_and_homed || unit.role >= 6 {
            continue;
        }
        totals.supported += 1;
        if unit.armed {
            totals.aggressive += i32::from(if unit.air {
                unit.role != 3 && (game_family != 2 || unit.role == 0)
            } else {
                !unit.sheltered
            });
        }
    }
    totals
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WorkSite {
    pub x: i32,
    pub y: i32,
    pub map: i32,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct WorkScratch {
    pub site: Option<WorkSite>,
    pub value: i32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WorkNote {
    pub site: WorkSite,
    pub value: i32,
}

pub struct WorkInputs<'a> {
    pub flags: u32,
    pub size: i8,
    pub human: bool,
    pub knows_advance_67: bool,
    pub palace: bool,
    /// City-radius tiles with `(improvements & 0x82) == 0x80`, in native
    /// radius order. The city tile is outside this scan.
    pub pollution: &'a [WorkSite],
}

#[derive(Debug, PartialEq, Eq)]
pub struct WorkRequest {
    pub flags: u32,
    pub scratch: WorkScratch,
    /// Requests to insert AI-note kind `0x15` for this city's owner.
    pub notes: Vec<WorkNote>,
}

/// Project the work-request flag and its AI-note calls (`0x4cad56`).
/// `search` supplies newly found sites from `0x4ca873`. A failed search
/// leaves the prior found site alone, as in the original scratch globals.
pub fn work_request(
    input: WorkInputs<'_>,
    mut scratch: WorkScratch,
    mut search: impl FnMut() -> Option<WorkSite>,
) -> WorkRequest {
    let mut flags = input.flags;
    if !input.pollution.is_empty() {
        let notes = input
            .pollution
            .iter()
            .copied()
            .map(|site| WorkNote { site, value: 6 })
            .collect();
        return WorkRequest {
            flags: flags | WORK_REQUEST,
            scratch,
            notes,
        };
    }

    if input.knows_advance_67 && (!input.human || scratch.site.is_none()) {
        scratch.value = scratch.value.max(3);
        scratch.site = search().or(scratch.site);
        if scratch.site.is_none() {
            return WorkRequest {
                flags,
                scratch,
                notes: Vec::new(),
            };
        }
    }

    scratch.value = scratch.value.wrapping_add(2);
    if scratch.site.is_none() {
        scratch.value = 2;
        scratch.site = search();
    }
    let mut notes = Vec::new();
    if let Some(site) = scratch.site {
        if scratch.value > 2 {
            scratch.value = scratch
                .value
                .wrapping_add(i32::from(input.size >= 5) + i32::from(input.palace));
        }
        scratch.value = scratch.value.wrapping_sub(i32::from(input.size <= 3));
        flags |= WORK_REQUEST;
        notes.push(WorkNote {
            site,
            value: scratch.value,
        });
    } else {
        flags &= !WORK_REQUEST;
    }
    WorkRequest {
        flags,
        scratch,
        notes,
    }
}

#[cfg(test)]
mod tests;
