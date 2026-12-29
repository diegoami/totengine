//! Read-only eligibility for the production chooser. Rule slots and item
//! numbers use ToT's layout, including its extra improvement at index 35.

use super::situation::{Scope, UNIT_TYPES, WONDERS};

const FIRST_WONDER: usize = 40;
const MANHATTAN: usize = 23;
const LAND: i8 = 0;
const SEA: i8 = 2;
const ATTACK: i8 = 0;
const DEFEND: i8 = 1;
const MUSKETEER: usize = 7;
const FANATIC: usize = 8;
const KNIGHT: usize = 19;
const POWER_PLANT: usize = 19;
const HYDRO_PLANT: usize = 20;
const NUCLEAR_PLANT: usize = 21;
const SOLAR_PLANT: usize = 29;

#[derive(Clone, Copy, Debug)]
pub struct UnitRule {
    pub role: i8,
    pub domain: i8,
    pub moves: i8,
    pub attack: i8,
    pub defence: i8,
    pub prerequisite: i16,
    pub obsolete: i16,
    pub civ_mask: u8,
    /// One prohibition bit per map.
    pub forbidden_maps: u8,
}

impl Default for UnitRule {
    fn default() -> Self {
        Self {
            role: ATTACK,
            domain: LAND,
            moves: 0,
            attack: 0,
            defence: 0,
            prerequisite: -2,
            obsolete: -1,
            civ_mask: 0,
            forbidden_maps: 0,
        }
    }
}

pub struct Rules<'a> {
    pub units: &'a [UnitRule; UNIT_TYPES],
    pub item_advances: &'a [i16; FIRST_WONDER + WONDERS],
    /// Each slot is the wonder's city, -1 if unbuilt, or -2 if destroyed.
    pub wonder_places: &'a [i16; WONDERS],
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Civ {
    pub id: u8,
    pub human: bool,
    pub government: u8,
    /// The acting civilization's advance bitset.
    pub advances: tot_kit::KnownAdvances,
    /// So many there are: nobody knows one beyond.
    pub count: i16,
    /// Wonders both owned and still active for this civilization.
    pub active_wonders: u32,
}

impl Civ {
    fn knows(self, advance: i16) -> bool {
        match advance {
            -2 | 89 => false,
            id if id >= self.count => false,
            ..=-1 => true,
            id => self.id != 0 && self.advances[id as usize / 8] & (1 << (id % 8)) != 0,
        }
    }

    fn wonder_works(self, wonder: usize) -> bool {
        self.active_wonders & (1 << wonder) != 0
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct CitySite {
    pub flags: u32,
    pub buildings: u64,
}

impl CitySite {
    fn has(self, item: usize) -> bool {
        self.buildings & (1 << item) != 0
    }

    fn coastal(self) -> bool {
        self.flags & 0x80 != 0
    }

    fn has_open_water(self) -> bool {
        self.flags & 0x20_0000 != 0
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Settings {
    pub scope: Scope,
    pub road_multiplier: u8,
    pub scenario: bool,
    pub scenario_flags: u16,
    /// The local player, which can differ from the civilization being queried.
    pub player_civ: u8,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EligibilityError {
    NetworkGame,
    SeveralMaps,
    SpaceRace,
    InvalidCivilization,
    InvalidItem,
}

pub struct Eligibility<'a> {
    rules: Rules<'a>,
    civ: Civ,
    settings: Settings,
}

impl<'a> Eligibility<'a> {
    pub fn new(rules: Rules<'a>, civ: Civ, settings: Settings) -> Result<Self, EligibilityError> {
        if settings.scope.network_game {
            return Err(EligibilityError::NetworkGame);
        }
        if settings.scope.several_maps {
            return Err(EligibilityError::SeveralMaps);
        }
        if settings.scope.space_race {
            return Err(EligibilityError::SpaceRace);
        }
        if civ.id >= 8 || settings.player_civ >= 8 {
            return Err(EligibilityError::InvalidCivilization);
        }
        Ok(Self {
            rules,
            civ,
            settings,
        })
    }

    /// Whether this type can be built in a specific city, or by the civ in
    /// general with `None`. In either case only the single map, map 0, exists.
    pub fn unit(&self, item: usize, site: Option<CitySite>) -> Result<bool, EligibilityError> {
        let Some(unit) = self.rules.units.get(item).copied() else {
            return Err(EligibilityError::InvalidItem);
        };
        let civ = self.civ;
        if unit.civ_mask & (1 << civ.id) == 0
            || unit.forbidden_maps & 1 != 0
            || unit.prerequisite <= -2
            || !civ.knows(unit.prerequisite)
            || unit.obsolete >= 0 && civ.knows(unit.obsolete)
        {
            return Ok(false);
        }

        let musketeer = self.rules.units[MUSKETEER];
        if unit.role == DEFEND && unit.defence < musketeer.defence && civ.knows(35) {
            return Ok(false);
        }
        let knight = self.rules.units[KNIGHT];
        let road = i16::from(self.settings.road_multiplier);
        if unit.role == ATTACK
            && i16::from(unit.moves) == 2 * road
            && unit.attack <= knight.attack
            && unit.defence < knight.defence
            && civ.knows(knight.prerequisite)
        {
            return Ok(false);
        }
        if unit.attack >= 99 && (self.rules.wonder_places[MANHATTAN] == -1 || !civ.knows(58)) {
            return Ok(false);
        }
        if unit.domain == SEA && site.is_some_and(|city| !city.has_open_water() || !city.coastal())
        {
            return Ok(false);
        }
        if !civ.human
            && i16::from(unit.moves) > road
            && unit.domain == LAND
            && self.has_stronger_peer(item, unit, road)
        {
            return Ok(false);
        }
        Ok(item != FANATIC || civ.government == 4)
    }

    fn has_stronger_peer(&self, item: usize, unit: UnitRule, road: i16) -> bool {
        self.rules.units.iter().enumerate().any(|(index, other)| {
            index != item
                && other.civ_mask & (1 << self.civ.id) != 0
                && other.role == unit.role
                && other.domain == unit.domain
                && i16::from(other.moves) > road
                && self.civ.knows(other.prerequisite)
                && other.attack >= unit.attack
                && other.defence >= unit.defence
                && (other.attack > unit.attack || other.defence > unit.defence)
        })
    }

    /// Whether an improvement or wonder can be built. With no city the
    /// original asks only the rule-table prerequisite for an improvement.
    pub fn improvement(
        &self,
        item: usize,
        site: Option<CitySite>,
    ) -> Result<bool, EligibilityError> {
        if item >= FIRST_WONDER {
            return self.wonder(item - FIRST_WONDER);
        }
        if item == 0 {
            return Err(EligibilityError::InvalidItem);
        }
        if (36..=38).contains(&item) {
            return Err(EligibilityError::SpaceRace);
        }
        let civ = self.civ;
        if !civ.knows(self.rules.item_advances[item]) {
            return Ok(false);
        }
        let Some(city) = site else {
            return Ok(true);
        };
        if item < 36 && city.has(item) {
            return Ok(false);
        }
        let prerequisite = match item {
            10 => Some(5),
            12 => Some(6),
            16 => Some(15),
            22 => Some(10),
            26 => Some(12),
            _ => None,
        };
        if let Some(first) = prerequisite {
            if !city.has(first) || !civ.knows(self.rules.item_advances[first]) {
                return Ok(false);
            }
        }
        Ok(match item {
            3 => !civ.wonder_works(0),
            7 => !city.has(1),
            11 => !civ.wonder_works(10),
            POWER_PLANT..=NUCLEAR_PLANT | SOLAR_PLANT => self.power_plant(item, city),
            23 => city.has(9),
            26 => !civ.wonder_works(26),
            28 | 34 => city.has_open_water() && city.coastal(),
            30 | 31 => city.coastal(),
            33 => !civ.wonder_works(21),
            _ => true,
        })
    }

    fn power_plant(&self, item: usize, city: CitySite) -> bool {
        if !city.has(15) && !city.has(16) {
            return false;
        }
        if item == SOLAR_PLANT {
            return true;
        }
        let hydro = item == HYDRO_PLANT;
        (!hydro || city.flags & 0x800 != 0)
            && !self.civ.wonder_works(22)
            && !city.has(HYDRO_PLANT)
            && (hydro || !city.has(NUCLEAR_PLANT))
            && !city.has(SOLAR_PLANT)
    }

    /// Wonder slot 0 is improvement item 40.
    pub fn wonder(&self, wonder: usize) -> Result<bool, EligibilityError> {
        let Some(&place) = self.rules.wonder_places.get(wonder) else {
            return Err(EligibilityError::InvalidItem);
        };
        let flags = self.settings.scenario_flags;
        if self.settings.scenario
            && flags & 4 != 0
            && self.settings.player_civ == 0
            && !(flags & 0x8000 != 0 && wonder == MANHATTAN)
        {
            return Ok(false);
        }
        Ok(place == -1
            && self
                .civ
                .knows(self.rules.item_advances[FIRST_WONDER + wonder]))
    }
}

#[cfg(test)]
mod tests;
