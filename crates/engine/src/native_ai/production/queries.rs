//! Read the chooser's native helper inputs from the surface world. Staged
//! changes are local to this adapter until the caller accepts the full plan.

use std::collections::BTreeMap;

use tot_kit::Rules;

use crate::movement::{NEIGHBOURS, OCEAN_TERRAIN};
use crate::native_ai::NativeAi;
use crate::original_production::{chooser, effects, situation, units};
use crate::site::SiteMap;
use crate::stack_walk::SUM_LIMIT;
use crate::yields::{special, RADIUS_DX, RADIUS_DY};
use crate::WorldState;

const PORT_FACILITY: usize = 34;
const NO_CITY_DISTANCE: i32 = 9999;
const NATIVE_UNIT_COUNT_LIMIT: usize = 0x800;

/// Native tile lookup selects the lowest live slot and follows its owner's
/// stack. Retain the members outside `WorldQueries` so its airlift city
/// records can borrow their slices without borrowing themselves.
pub(super) struct StackIndex(BTreeMap<(u16, u16), Vec<usize>>);

impl StackIndex {
    pub(super) fn new(world: &WorldState) -> Self {
        let mut stacks = BTreeMap::<_, Vec<usize>>::new();
        for (slot, unit) in world.units.iter().enumerate().filter(|(_, u)| u.id != 0) {
            stacks.entry((unit.x, unit.y)).or_default().push(slot);
        }
        for slots in stacks.values_mut() {
            let owner = world.units[slots[0]].owner;
            slots.retain(|&slot| world.units[slot].owner == owner);
            slots.sort_by_key(|&slot| (world.units[slot].stack_pos, slot));
        }
        Self(stacks)
    }

    fn at(&self, x: u16, y: u16) -> &[usize] {
        self.0.get(&(x, y)).map_or(&[], Vec::as_slice)
    }
}

fn ring_position(world: &WorldState, city: usize, slot: usize) -> Option<(u16, u16)> {
    let city = world.cities.get(city)?;
    if slot >= effects::RING_TILES {
        return None;
    }
    world.offset_tile(city.x, city.y, RADIUS_DX[slot], RADIUS_DY[slot])
}

/// The chooser's native twenty outer radius slots use the city-worker order.
pub(super) fn ring_tile(world: &WorldState, city: usize, slot: usize) -> Option<usize> {
    let (x, y) = ring_position(world, city, slot)?;
    world.map.stored_index(x, y)
}

struct StagedFlight {
    unit: usize,
    source: usize,
    destination: usize,
    lost: bool,
}

pub(super) struct WorldQueries<'a> {
    world: &'a WorldState,
    rules: &'a Rules,
    ai: &'a NativeAi,
    stacks: &'a StackIndex,
    airlift_cities: Vec<effects::City<'a>>,
    airlift_units: Vec<Option<effects::AirUnit>>,
    gift: Option<(usize, u8)>,
    flight: Option<StagedFlight>,
}

impl<'a> WorldQueries<'a> {
    pub(super) fn new(
        world: &'a WorldState,
        rules: &'a Rules,
        ai: &'a NativeAi,
        stacks: &'a StackIndex,
    ) -> Self {
        Self {
            world,
            rules,
            ai,
            stacks,
            airlift_cities: Vec::new(),
            airlift_units: Vec::new(),
            gift: None,
            flight: None,
        }
    }

    fn role(&self, slot: usize) -> i8 {
        self.rules
            .unit_role(usize::from(self.world.units[slot].type_id))
            .unwrap_or(0) as i8
    }

    fn count_role(&self, stack: &[usize], role: i8) -> i32 {
        stack
            .iter()
            .filter(|&&slot| self.role(slot) == role)
            .count() as i32
    }

    fn nearest_port(&self, x: u16, y: u16, owner: u8) -> i32 {
        self.world
            .cities
            .iter()
            .filter(|c| {
                c.city_id != 0
                    && c.map_id == 0
                    && c.owner & 0x0f == u16::from(owner)
                    && c.has_building(PORT_FACILITY)
            })
            .map(|c| {
                self.world.step_distance(
                    (i32::from(x), i32::from(y)),
                    (i32::from(c.x), i32::from(c.y)),
                )
            })
            .min()
            .unwrap_or(NO_CITY_DISTANCE)
            .min(NO_CITY_DISTANCE)
    }

    fn prepare_airlift(&mut self, owner: u8) {
        let policy = &self.ai.tables[usize::from(owner)].policy;
        self.airlift_cities = self
            .world
            .cities
            .iter()
            .map(|city| {
                let live = city.city_id != 0 && city.map_id == 0;
                let tile = self.world.map.stored_index(city.x, city.y);
                let landmass = tile.map_or(0, |i| self.world.map.landmass[i]);
                let members = self.stacks.at(city.x, city.y);
                let mut buildings = [0; 8];
                buildings[..city.buildings.len()].copy_from_slice(&city.buildings);
                effects::City {
                    live,
                    owner: (city.owner & 0x0f) as u8,
                    buildings: u64::from_le_bytes(buildings),
                    flags: city.flags,
                    landmass,
                    policy: policy[usize::from(landmass)],
                    foreign_neighbour: live
                        && self
                            .world
                            .neighbour_foreign((i32::from(city.x), i32::from(city.y)), owner.into())
                            .0,
                    stack: (live && !members.is_empty()).then(|| effects::SourceStack {
                        defenders: self.count_role(members, 1),
                        units: (members.len() as i32).min(SUM_LIMIT),
                        members,
                    }),
                }
            })
            .collect();
        self.airlift_units = self
            .world
            .units
            .iter()
            .enumerate()
            .map(|(slot, u)| {
                (u.id != 0).then(|| effects::AirUnit {
                    owner: u.owner,
                    role: self.role(slot),
                    flags: if u.veteran { 0x2000 } else { 0 },
                    movement: self.world.movement_allowance(
                        self.rules,
                        usize::from(u.type_id),
                        u.owner,
                        u.damage,
                    ) as i32,
                })
            })
            .collect();
    }

    fn sea_for_city(&self, city: usize) -> u8 {
        let city = &self.world.cities[city];
        let mut sea = 0;
        let mut next = 0;
        for (slot, (dx, dy)) in NEIGHBOURS.into_iter().enumerate() {
            if slot < next {
                continue;
            }
            let Some((x, y)) = self.world.offset_tile(city.x, city.y, dx, dy) else {
                continue;
            };
            let Some(tile) = self.world.map.stored_index(x, y) else {
                continue;
            };
            if self.world.map.terrain[tile] & 15 == OCEAN_TERRAIN {
                // The native helper returns the last visited sea. Its separate
                // largest-sea size output is not requested by the chooser.
                sea = self.world.map.landmass[tile];
                next = slot + 3 - slot % 2;
            }
        }
        sea
    }

    fn sea_facts(&self, sea: u8) -> units::Sea {
        let map = &self.world.map;
        let mut bordering = [false; 256];
        let mut size = 0i16;
        let valid_sea = (1..63).contains(&(sea & 63));
        let stored_tiles = map.landmass_values.get(usize::from(sea)).copied();
        if valid_sea || stored_tiles.is_none() {
            for (tile, (&terrain, &region)) in map.terrain.iter().zip(&map.landmass).enumerate() {
                if terrain & 15 != OCEAN_TERRAIN || region != sea {
                    continue;
                }
                size = size.saturating_add(1);
                if !valid_sea {
                    continue;
                }
                // Generated maps have no original coast bit table. Recover its
                // distinct land neighbours from the live map instead.
                let y = tile / map.stored_w;
                let x = 2 * (tile % map.stored_w) + y % 2;
                for (dx, dy) in NEIGHBOURS {
                    let Some((x, y)) = self.world.offset_tile(x as u16, y as u16, dx, dy) else {
                        continue;
                    };
                    if let Some(near) = map
                        .stored_index(x, y)
                        .filter(|&near| map.terrain[near] & 15 != OCEAN_TERRAIN)
                    {
                        bordering[usize::from(map.landmass[near])] = true;
                    }
                }
            }
        }
        units::Sea {
            id: i32::from(sea),
            touches_landmasses: bordering[1..255].iter().filter(|&&seen| seen).count() as i32,
            tiles: stored_tiles.unwrap_or(size),
        }
    }
}

impl chooser::Queries for WorldQueries<'_> {
    fn ring(&mut self, city: usize, owner: u8) -> chooser::RingQueries {
        let record = &self.world.cities[city];
        let mut sites = SiteMap::from_world(self.world);
        if let Some((tile, bits)) = self.gift {
            sites.active_tiles[tile][1] |= bits;
        }
        // The original compares the government with the one a computer irrigates from (the last two of the work
        // bytes); this hands over the turns the work takes, so hardly any city gets its tile. A change of its own.
        let work: Vec<_> = crate::native_ai::frame::work_bytes(self.rules)
            .into_iter()
            .zip(crate::terrain_work::terrain_rows(self.rules))
            .map(|(b, row)| {
                [
                    b[0],
                    b[1],
                    b[2],
                    b[3],
                    row.turns[0] as i8,
                    row.turns[1] as i8,
                ]
            })
            .collect();
        let government = self.world.governments[usize::from(owner)];
        chooser::RingQueries {
            nearest_port_distance: self.nearest_port(record.x, record.y, owner),
            tiles: std::array::from_fn(|slot| {
                let (x, y) = ring_position(self.world, city, slot)?;
                let tx = i32::from(x);
                let ty = i32::from(y);
                let tile = sites.record(tx, ty, 0);
                let terrain = tile[0] & 15;
                let stack = self.stacks.at(x, y);
                Some(effects::RingTile {
                    terrain,
                    worked: record.worked & (1 << slot) != 0,
                    // The native getter reads the raw marker and owner; the
                    // actual stack is a second, independent question.
                    advertised_unit_owner: u8::try_from(sites.unit_owner(tx, ty, 0)).ok(),
                    stack: stack.first().map(|&head| effects::StackHead {
                        owner: self.world.units[head].owner,
                        units: (stack.len() as i32).min(SUM_LIMIT),
                    }),
                    improvements: tile[1],
                    irrigation: self.world.work_value(
                        &sites,
                        owner,
                        (tx, ty),
                        &work,
                        i32::from(government),
                    ) as u8,
                    irrigation_rule: work.get(usize::from(terrain)).map_or(-1, |row| row[1]),
                    resource: special(sites.active_seed, tile[0], tx, ty) != 0,
                    visible_to: tile[4],
                    river: tile[0] & 0x80 != 0,
                })
            }),
        }
    }

    fn stage_irrigation(&mut self, city: usize, gift: effects::IrrigationGift) {
        self.gift =
            ring_tile(self.world, city, gift.ring_slot).map(|tile| (tile, gift.improvement_bits));
    }

    fn defence(&mut self, city: usize, owner: u8) -> situation::DefenceInputs {
        self.prepare_airlift(owner);
        let record = &self.world.cities[city];
        let stack = self.stacks.at(record.x, record.y);
        situation::DefenceInputs {
            defenders: self.count_role(stack, 1),
            naval_attackers: self.count_role(stack, 2),
            transports: self.count_role(stack, 4),
            foreign_neighbour: self.world.adjacent_enemy(
                (i32::from(record.x), i32::from(record.y)),
                usize::from(owner),
            ) >= 0,
        }
    }

    fn airlift(&self) -> chooser::AirliftQueries<'_> {
        chooser::AirliftQueries {
            cities: &self.airlift_cities,
            units: &self.airlift_units,
        }
    }

    fn fighter_distance(&self, unit: usize, city: usize) -> i32 {
        let fighter = &self.world.units[unit];
        let city = &self.world.cities[city];
        self.world
            .air_distance((fighter.x, fighter.y), (city.x, city.y))
    }

    fn stage_post_defence(&mut self, effects: &effects::PostDefenceEffects) {
        // The chooser takes the new buildings and treasury from `effects`
        // itself. Only the flight can change a later adapter answer.
        self.flight = effects.airlift.as_ref().map(|lift| StagedFlight {
            unit: lift.unit,
            source: lift.source,
            destination: lift.destination,
            lost: lift.notice == Some(effects::AirliftNotice::ShotDown),
        });
    }

    fn army_after_effects(&mut self, owner: u8, mut prior: chooser::Army) -> chooser::Army {
        if let Some(lift) = &self.flight {
            let unit = &self.world.units[lift.unit];
            if lift.lost && unit.owner == owner && lift.unit < NATIVE_UNIT_COUNT_LIMIT {
                if self.role(lift.unit) <= 4 && prior.units != 0 {
                    prior.units = prior.units.wrapping_sub(1);
                }
                if let Some(count) = prior.by_type.get_mut(usize::from(unit.type_id)) {
                    *count = count.saturating_sub(1);
                }
            }
        }
        prior
    }

    fn touches_sea_one(&mut self, city: usize) -> bool {
        self.world.touches_water(city, 1)
    }

    fn city_sea(&mut self, city: usize) -> units::Sea {
        self.sea_facts(self.sea_for_city(city))
    }

    fn final_defenders(&mut self, city: usize) -> i32 {
        let city_record = &self.world.cities[city];
        let stack = self.stacks.at(city_record.x, city_record.y);
        let Some(lift) = self
            .flight
            .as_ref()
            .filter(|lift| lift.source == city || lift.destination == city)
        else {
            return self.count_role(stack, 1);
        };
        // A different owner's stack can become the first after the transfer.
        // Apply the one staged relocation to the live tile lookup's slot order.
        let mut at = self.world.units.iter().enumerate().filter(|&(slot, unit)| {
            if slot == lift.unit {
                !lift.lost && lift.destination == city
            } else {
                unit.id != 0 && (unit.x, unit.y) == (city_record.x, city_record.y)
            }
        });
        let Some((head_slot, head)) = at.next() else {
            return 0;
        };
        i32::from(self.role(head_slot) == 1)
            + at.filter(|&(slot, unit)| unit.owner == head.owner && self.role(slot) == 1)
                .count() as i32
    }
}
