//! The read-only parts of `0x47e26b..0x47fc61`. Inputs belong to the last
//! computed city where the original reads cached totals. The ring may adjust
//! food and count foreign units before the room check. Both are explicit inputs.

const NO_RECOMMENDATION: i32 = 999;
/// The rows of the tables by unit type: ToTPP allows 127, the original has [`NATIVE_UNIT_TYPES`]. The rows past the
/// Rules' own are those of a type nobody can build, so a game of 80 types is played as if the tables ended there.
pub const UNIT_TYPES: usize = 127;
pub const NATIVE_UNIT_TYPES: usize = 80;

/// A table by unit type from a native vector, which has the original's rows; `rest` stands in the others.
#[cfg(test)]
pub(super) fn native_rows<T: Copy>(rest: T, mut read: impl FnMut(usize) -> T) -> [T; UNIT_TYPES] {
    let mut rows = [rest; UNIT_TYPES];
    for (at, row) in rows[..NATIVE_UNIT_TYPES].iter_mut().enumerate() {
        *row = read(at);
    }
    rows
}
pub const WONDERS: usize = 28;
pub const ADVANCES: usize = tot_kit::MOST_ADVANCES;
pub(super) const ADVANCES_END: i16 = ADVANCES as i16;
pub const PLAN_NOTES: usize = 16;

#[derive(Clone, Copy, Debug, Default)]
pub struct Site {
    pub x: i16,
    pub y: i16,
    /// The map accessor's landmass at this point.
    pub landmass: u8,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct CitySlot {
    pub live: bool,
    pub site: Site,
    pub owner: u8,
    pub founder: u8,
    pub size: i8,
    pub flags: u32,
    pub production: i8,
    pub shield_box: i16,
    /// The last computed shield output, separate from the shield box.
    pub shield_output: u8,
    pub buildings: u64,
}

impl CitySlot {
    fn has(self, building: u8) -> bool {
        self.buildings & (1 << building) != 0
    }

    fn wonder(self) -> Option<usize> {
        (self.production <= -40).then(|| (-(i32::from(self.production) + 40)) as usize)
    }

    fn spaceship_part(self) -> bool {
        (-38..=-36).contains(&self.production)
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct UnitSlot {
    pub live: bool,
    pub owner: u8,
    pub kind: u8,
    pub landmass: u8,
    pub flags: u16,
    pub home: u16,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct UnitType {
    pub role: i8,
    pub flags: u16,
    pub prerequisite: i16,
    pub obsolete: i16,
    pub civ_mask: u8,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct CityTotals {
    pub food: i32,
    pub settler_food: i32,
    pub settlers: i32,
    pub shields: i32,
    pub support: i32,
    pub trade: i32,
    pub trade_lost: i32,
    pub happy: i32,
    pub unhappy: i32,
    pub shield_row: i32,
}

/// Answers to the active-wonder accessors for this city and its owner.
#[derive(Clone, Copy, Debug)]
pub struct Wonder {
    pub active_city: Option<usize>,
    pub works_for_owner: bool,
    pub cost: u8,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct PlanNote {
    pub kind: i8,
    pub landmass: u8,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Recommendations {
    pub unit: bool,
    pub improvement: bool,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Scope {
    pub network_game: bool,
    pub several_maps: bool,
    pub space_race: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SituationError {
    NetworkGame,
    SeveralMaps,
    SpaceRace,
    InvalidRecord,
}

pub struct Inputs<'a> {
    pub scope: Scope,
    pub cities: &'a [CitySlot],
    pub units: &'a [UnitSlot],
    pub unit_types: &'a [UnitType; UNIT_TYPES],
    /// The kinds past them, which no city builds: ToTPP lets a scenario place units of 189 kinds.
    pub more_types: &'a [UnitType],
    pub wonders: &'a [Wonder; WONDERS],
    pub advance_knowers: &'a [u8; ADVANCES],
    pub plan_notes: &'a [PlanNote; PLAN_NOTES],
    pub totals: CityTotals,
    pub map_width: i16,
    pub flat_map: bool,
    pub human_mask: u8,
    pub game_flags: u16,
    pub food_per_citizen: u8,
    pub difficulty: u8,
    pub city_index: usize,
    /// The queried owner's facts for the queried landmass.
    pub policy: u8,
    pub landmass_marked: bool,
    pub aggression: i8,
    pub government: u8,
    pub owner_city_count: i16,
    pub treaties: [u32; 8],
    pub cities_on_landmass: [u8; 8],
    pub recommendations: Recommendations,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mood {
    Ordinary = 0,
    Balanced = 1,
    Disorder = 2,
}

pub struct Situation<'a> {
    input: Inputs<'a>,
    pub owner: u8,
    pub landmass: u8,
    pub at_war: bool,
    pub captured_by_people: i32,
    pub food_surplus: i32,
    pub productive_shields: i32,
    pub net_trade: i32,
    pub wonder_under_way: bool,
    pub city_wonders: i32,
    pub civ_wonders: i32,
    pub mood: Mood,
    pub unit_recommendation: Option<i32>,
    pub improvement_recommendation: Option<i32>,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Census {
    pub queued: [i32; UNIT_TYPES],
    pub present: [i32; UNIT_TYPES],
    /// Wonder builders' civ bits, with bit 0 also marking an own city
    /// that has reached the shield threshold.
    pub wonder_rivals: [u8; WONDERS],
    pub barracks: i32,
    pub airports: i32,
    pub transporters: i32,
    pub ports: i32,
    pub palaces: i32,
    pub largest_palace_city: i32,
    pub own_ship_parts: i32,
    pub foreign_human_ship_parts: i32,
    pub own_same_production: i32,
    pub own_same_with_more_output: i32,
    pub foreign_same_production: i32,
    pub other_local_wonders: i32,
    pub own_units: i32,
    pub flagged_settlers: i32,
    pub homeless_settlers: i32,
    pub city_slots_scanned: usize,
}

#[derive(Clone, Copy, Debug)]
pub struct Ring {
    pub food_surplus: i32,
    pub foreign_units: i32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Room {
    pub room_for_founder: i32,
    /// The search is skipped when the city does not qualify.
    pub nearest_own_city: Option<i32>,
    pub defender_notes: i32,
}

/// Answers to the native stack and neighbour questions, outside this slice.
#[derive(Clone, Copy, Debug)]
pub struct DefenceInputs {
    pub defenders: i32,
    pub naval_attackers: i32,
    pub transports: i32,
    pub foreign_neighbour: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Defence {
    pub enemy_without_local_city: bool,
    pub ships: i32,
    pub wanted: Option<i32>,
    /// 2 if there are no defenders, 1 if there are some but too few.
    pub shortage: i32,
    /// 2 if there are none, 1 if more than one is missing, otherwise 0.
    pub serious_shortage: i32,
}

impl<'a> Situation<'a> {
    /// Initial situation and the advisor outputs before the ring pass.
    pub fn new(input: Inputs<'a>) -> Result<Self, SituationError> {
        if input.scope.network_game {
            return Err(SituationError::NetworkGame);
        }
        if input.scope.several_maps {
            return Err(SituationError::SeveralMaps);
        }
        if input.scope.space_race {
            return Err(SituationError::SpaceRace);
        }
        let city = *input
            .cities
            .get(input.city_index)
            .filter(|city| city.live)
            .ok_or(SituationError::InvalidRecord)?;
        if input
            .cities
            .iter()
            .filter(|c| c.live)
            .any(|c| c.owner >= 8 || !(-67..UNIT_TYPES as i32).contains(&i32::from(c.production)))
            || input
                .units
                .iter()
                .any(|u| u.live && usize::from(u.kind) >= UNIT_TYPES + input.more_types.len())
        {
            return Err(SituationError::InvalidRecord);
        }

        let captured_by_people = input
            .cities
            .iter()
            .filter(|other| {
                other.live
                    && other.founder == city.owner
                    && other.owner != city.owner
                    && other.site.landmass == city.site.landmass
                    && (input.human_mask >> other.owner) & 1 != 0
            })
            .count() as i32;
        let at_war = input.policy <= 1
            || (input.policy == 4 && input.game_flags & 1 != 0)
            || captured_by_people > i32::from(input.aggression) + 1;
        let t = input.totals;
        let mood = if city.flags & 1 != 0 || city.flags & 0xc000 == 0xc000 {
            Mood::Disorder
        } else if t.happy == t.unhappy {
            Mood::Balanced
        } else {
            Mood::Ordinary
        };

        Ok(Self {
            owner: city.owner,
            landmass: city.site.landmass,
            at_war,
            captured_by_people,
            food_surplus: t.food
                - i32::from(city.size) * i32::from(input.food_per_citizen)
                - t.settlers * t.settler_food,
            productive_shields: 2 * t.shields - t.support,
            net_trade: t.trade - t.trade_lost,
            wonder_under_way: city.production <= -40 && city.shield_box >= 40,
            city_wonders: input
                .wonders
                .iter()
                .filter(|w| w.active_city == Some(input.city_index))
                .count() as i32,
            civ_wonders: input.wonders.iter().filter(|w| w.works_for_owner).count() as i32,
            mood,
            unit_recommendation: input.recommendations.unit.then_some(NO_RECOMMENDATION),
            improvement_recommendation: input
                .recommendations
                .improvement
                .then_some(NO_RECOMMENDATION),
            input,
        })
    }

    pub fn census(&self) -> Census {
        let input = &self.input;
        let city = input.cities[input.city_index];
        let mut out = Census {
            queued: [0; UNIT_TYPES],
            present: [0; UNIT_TYPES],
            wonder_rivals: [0; WONDERS],
            barracks: if input.wonders[7].works_for_owner {
                4
            } else {
                0
            },
            airports: 0,
            transporters: 0,
            ports: 0,
            palaces: 0,
            largest_palace_city: 0,
            own_ship_parts: 0,
            foreign_human_ship_parts: 0,
            own_same_production: 0,
            own_same_with_more_output: 0,
            foreign_same_production: 0,
            other_local_wonders: 0,
            own_units: 0,
            flagged_settlers: 0,
            homeless_settlers: 0,
            city_slots_scanned: input.cities.len(),
        };
        for (index, other) in input
            .cities
            .iter()
            .copied()
            .enumerate()
            .filter(|(_, c)| c.live)
        {
            let same_production = other.production == city.production;
            if other.owner != self.owner {
                out.foreign_same_production += i32::from(same_production);
                if let Some(wonder) = other.wonder() {
                    out.wonder_rivals[wonder] |= 1 << other.owner;
                }
                out.foreign_human_ship_parts +=
                    i32::from(other.spaceship_part() && input.human_mask & (1 << other.owner) != 0);
                continue;
            }

            if other.has(1) || other.production == -1 {
                out.palaces += 1;
                out.largest_palace_city = out.largest_palace_city.max(i32::from(other.size));
            }
            if index == input.city_index {
                continue;
            }
            let more_output = other.shield_output > city.shield_output;
            out.own_same_production += i32::from(same_production);
            out.own_same_with_more_output += i32::from(same_production && more_output);
            out.own_ship_parts += i32::from(other.spaceship_part());
            if other.site.landmass != self.landmass {
                continue;
            }

            out.barracks += i32::from(other.has(2)) + i32::from(other.production == -2);
            out.airports += i32::from(other.has(32));
            out.transporters += i32::from(other.has(35));
            out.ports += i32::from(other.has(34));
            if let Some(wonder) = other.wonder() {
                out.other_local_wonders += 1;
                if more_output {
                    out.wonder_rivals[wonder] |= 1 << self.owner;
                }
                if i32::from(other.shield_box)
                    >= i32::from(input.wonders[wonder].cost) * input.totals.shield_row
                {
                    out.wonder_rivals[wonder] |= 1;
                }
            }
            if let Ok(kind) = usize::try_from(other.production) {
                out.queued[kind] += 1;
            }
        }
        for unit in input
            .units
            .iter()
            .filter(|u| u.live && u.owner == self.owner)
        {
            out.own_units += 1;
            let kind = usize::from(unit.kind);
            let more = kind.checked_sub(UNIT_TYPES);
            let rule = more.map_or_else(|| input.unit_types[kind], |more| input.more_types[more]);
            if rule.role == 5 {
                out.flagged_settlers += i32::from(unit.flags & 0x0200 != 0);
                if unit.home == crate::NO_HOME {
                    out.homeless_settlers += 1;
                    continue;
                }
            }
            if unit.landmass == self.landmass && more.is_none() {
                out.present[kind] += 1;
            }
        }
        out
    }

    pub fn room(&self, ring: Ring) -> Room {
        let input = &self.input;
        let city = input.cities[input.city_index];
        let mut room_for_founder = 0;
        let mut nearest_own_city = None;
        if city.flags & 0x80040 == 0x80000
            && ring.foreign_units == 0
            && input.totals.settlers == 0
            && input.policy != 1
            && city.size >= 3
        {
            let nearest = input
                .cities
                .iter()
                .enumerate()
                .filter(|&(index, other)| {
                    index != input.city_index && other.live && other.owner == self.owner
                })
                .map(|(_, other)| self.distance(city.site, other.site))
                .min()
                .unwrap_or(9999);
            nearest_own_city = Some(nearest);
            room_for_founder = i32::from(nearest > 8);
            if city.size > 6 && input.government >= 5 && ring.food_surplus > 0 && input.policy != 0
            {
                room_for_founder += 1;
            }
        }
        let notes = input
            .plan_notes
            .iter()
            .filter(|n| n.kind == 1 && n.landmass == self.landmass)
            .count() as i32;
        Room {
            room_for_founder,
            nearest_own_city,
            defender_notes: notes + if self.at_war { notes / 2 } else { 0 },
        }
    }

    /// The `0x566c40` distance, with the short way round the world when it wraps.
    fn distance(&self, a: Site, b: Site) -> i32 {
        let mut dx = (i32::from(a.x) - i32::from(b.x)).abs();
        let width = i32::from(self.input.map_width);
        if !self.input.flat_map && dx > width / 2 {
            dx = width - dx;
        }
        (dx + (i32::from(a.y) - i32::from(b.y)).abs()) / 2
    }

    /// A returned unit type ends the chooser. The callback answers the unit
    /// eligibility routine `0x49ed55` for this city, in the order it is called.
    pub fn early(&self, census: &Census, mut eligible: impl FnMut(u8) -> bool) -> Option<u8> {
        let input = &self.input;
        if census.own_units == 0
            && input.human_mask & (1 << self.owner) == 0
            && input.government <= 1
            && !input.recommendations.unit
            && !input.recommendations.improvement
        {
            for (kind, kind_rules) in input.unit_types.iter().enumerate().rev() {
                if kind_rules.role == 1 && kind_rules.flags & 0x0100 == 0 && eligible(kind as u8) {
                    return Some(kind as u8);
                }
            }
        }
        if self.owner != 0 {
            return None;
        }

        let production = input.cities[input.city_index].production;
        if production <= 0 {
            return Some(if input.advance_knowers[28] != 0 {
                19
            } else {
                5
            });
        }
        let kind = input.unit_types[production as usize];
        let Some(&knowers) = usize::try_from(kind.obsolete)
            .ok()
            .and_then(|i| input.advance_knowers.get(i))
        else {
            return Some(production as u8);
        };
        if input.difficulty == 0
            || knowers.count_ones() < 2
            || (knowers & input.human_mask == 0 && input.difficulty < 4)
        {
            return Some(production as u8);
        }
        let upgrade = input.unit_types.iter().position(|candidate| {
            candidate.civ_mask & 1 != 0
                && candidate.prerequisite == kind.obsolete
                && candidate.role == kind.role
        });
        Some(upgrade.map_or(production as u8, |kind| kind as u8))
    }

    pub fn defence(&self, stack: DefenceInputs) -> Defence {
        let input = &self.input;
        let city = input.cities[input.city_index];
        let enemy_without_local_city = input.policy == 4
            && (1..8).any(|c| input.treaties[c] & 0x2000 != 0 && input.cities_on_landmass[c] == 0);
        let mut out = Defence {
            enemy_without_local_city,
            ships: stack.naval_attackers + stack.transports / 2,
            wanted: None,
            shortage: 2,
            serious_shortage: 2,
        };
        if stack.defenders < 1 {
            return out;
        }
        let palace = city.has(1);
        let mut divisor = if stack.foreign_neighbour { 3 } else { 4 };
        if palace {
            divisor -= 1;
        } else if input.policy == 5 {
            divisor += 1;
        }
        let mut wanted =
            i32::from(city.size) / divisor + i32::from(self.at_war || input.landmass_marked);
        if palace {
            let minimum = if input.owner_city_count >= 12 {
                4
            } else if input.owner_city_count >= 8 {
                3
            } else if city.size >= 4 {
                2
            } else {
                1
            };
            wanted = wanted.max(minimum);
        }
        out.wanted = Some(wanted);
        out.shortage = i32::from(stack.defenders < wanted);
        out.serious_shortage = i32::from(stack.defenders + 1 < wanted);
        out
    }
}

#[cfg(test)]
mod tests;
