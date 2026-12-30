//! Project the generated game's retained records into one owned chooser input.
//! Slot order and the strategy pass's cached bytes matter to this call.

use super::super::NativeAi;
use crate::original_production::{
    chooser, chooser_wrapper, eligibility,
    situation::{
        self, CitySlot, PlanNote, Scope, Site, UnitSlot, UnitType, ADVANCES, PLAN_NOTES,
        UNIT_TYPES, WONDERS,
    },
    state::CachedCityTotals,
    units, wonders,
};
use crate::{strategy_tables::human_wonder_range, WorldState};
use std::num::NonZeroU8;
use tot_kit::Rules;

const WONDER_START: usize = 40;
const ITEM_COUNT: usize = WONDER_START + WONDERS;
const SALE_ITEMS: [usize; 4] = [3, 26, 33, 11];

pub(in crate::native_ai) struct Facts {
    city: usize,
    cities: Vec<CitySlot>,
    units: Vec<UnitSlot>,
    census_types: [UnitType; UNIT_TYPES],
    more_types: Vec<UnitType>,
    eligibility_types: [eligibility::UnitRule; UNIT_TYPES],
    score_types: [units::UnitRule; UNIT_TYPES],
    item_advances: [i16; ITEM_COUNT],
    wonder_places: [i16; WONDERS],
    wonder_obsolete: [bool; WONDERS],
    wonders: [situation::Wonder; WONDERS],
    advance_knowers: [u8; ADVANCES],
    plan_notes: [PlanNote; PLAN_NOTES],
    totals: CachedCityTotals,
    map_width: i16,
    flat_map: bool,
    human_mask: u8,
    game_flags: u16,
    difficulty: u8,
    food_per_citizen: u8,
    policy: u8,
    leader: wonders::Leader,
    civs: [chooser::Civ; 8],
    landmass: chooser::Landmass,
    owner_advances: tot_kit::KnownAdvances,
    active_unit_counts: [[u8; UNIT_TYPES]; 8],
    owner_treaty_tail_attitude: u8,
    owner_treaties: [u32; 8],
    treaties_towards_owner: [u32; 8],
    cities_on_landmass: [u8; 8],
    human_wonder_group_minimum: [u8; 4],
    trade_routes: i8,
    best_production_strength: i16,
    movement_multiplier: NonZeroU8,
    unit_limit: i32,
    limits: [u8; 2],
    sale_costs: [u8; 4],
    game: chooser::Game,
    ships: Option<crate::original_production::space::Ships>,
}

impl Facts {
    pub(super) fn new(
        world: &WorldState,
        rules: &Rules,
        ai: &NativeAi,
        city: usize,
        totals: CachedCityTotals,
        best_production_strength: i16,
    ) -> Result<Self, chooser::Error> {
        let target = world
            .cities
            .get(city)
            .filter(|city| city.city_id != 0)
            .ok_or(chooser::Error::InvalidFacts)?;
        let owner = usize::from(target.owner & 0x0f);
        if owner >= 8 || world.human_mask & (1 << owner) != 0 {
            return Err(chooser::Error::InvalidFacts);
        }
        if world
            .cities
            .iter()
            .any(|city| city.city_id != 0 && city.map_id != 0)
        {
            return Err(chooser::Error::SeveralMaps);
        }
        let map_width = i16::try_from(world.map.stored_w.saturating_mul(2))
            .map_err(|_| chooser::Error::InvalidFacts)?;
        let landmass_at = |x, y| {
            world
                .map
                .stored_index(x, y)
                .and_then(|tile| world.map.landmass.get(tile).copied())
        };
        let landmass_id = landmass_at(target.x, target.y).ok_or(chooser::Error::InvalidFacts)?;
        let region = usize::from(landmass_id);
        // The byte `0x5f5eb8`, where ToTPP writes the parts of a move.
        let movement_multiplier = u8::try_from(
            if world.corrections & crate::totpp::SCENARIO_MOVEMENT != 0 {
                world.movement_parts(rules)
            } else {
                rules
                    .cosmic_row(0)
                    .or_else(|| rules.road_multiplier())
                    .unwrap_or(3)
            },
        )
        .ok()
        .and_then(NonZeroU8::new)
        .ok_or(chooser::Error::InvalidFacts)?;
        // The original keeps -3 for the name of no advance; older games took it for `no`.
        let unknown = match world.corrections & crate::research::MORE_ADVANCES {
            0 => -2,
            _ => -3,
        };
        let lookup = |raw: &str| match raw.trim() {
            "nil" => -1,
            "no" => -2,
            raw => rules
                .advance_slot(raw)
                .map_or(unknown, |advance| advance as i16),
        };
        let mut census_types = [UnitType::default(); UNIT_TYPES];
        let mut eligibility_types = [eligibility::UnitRule::default(); UNIT_TYPES];
        let mut score_types = [units::UnitRule::default(); UNIT_TYPES];
        let rule_count = rules
            .section("UNITS")
            .map_or(0, |section| section.rows.len());
        let more_kinds = match world.knows_odd_rules() {
            true => UNIT_TYPES..rule_count,
            false => 0..0,
        };
        // Nobody builds them, so only their roles are asked for.
        let more_types: Vec<_> = (more_kinds.into_iter())
            .map(|kind| UnitType {
                role: rules.unit_role(kind).unwrap_or_default() as i8,
                ..UnitType::default()
            })
            .collect();
        for kind in 0..rule_count.min(UNIT_TYPES) {
            let parts = u32::from(movement_multiplier.get());
            let moves = (rules.unit_move(kind).unwrap_or_default()).wrapping_mul(parts);
            let rule = units::UnitRule {
                role: rules.unit_role(kind).unwrap_or_default() as i8,
                domain: rules.unit_domain(kind).unwrap_or_default() as i8,
                moves: match world.knows_odd_rules() {
                    true => crate::odd_rules::whole_moves(moves, parts) as i16,
                    false => i16::from(moves as u8 as i8),
                },
                attack: signed_byte(rules.unit_attack(kind)),
                defence: signed_byte(rules.unit_defense(kind)),
                cost: signed_byte(rules.unit_cost(kind)),
                hits: signed_byte(rules.unit_hits(kind).map(|hits| hits.wrapping_mul(10))),
                firepower: signed_byte(rules.unit_firepower(kind)),
                flags: rules.unit_flags(kind).unwrap_or_default() as u16,
            };
            let prerequisite = match rules.unit_prereq_raw(kind).map_or(-1, lookup) {
                -3 if world.units_of_nobodys_advance(rules) => -1,
                prerequisite => prerequisite,
            };
            let obsolete = rules.unit_until_raw(kind).map_or(-1, lookup);
            let civ_mask = rules.unit_civ_mask(kind);
            let forbidden_maps = rules
                .section("UNITS_ADVANCED")
                .and_then(|section| section.rows.get(kind))
                .and_then(|row| row.get(1))
                .and_then(|bits| u8::from_str_radix(bits.trim(), 2).ok())
                .unwrap_or_default()
                >> crate::several_maps::map_of(target.y);
            census_types[kind] = UnitType {
                role: rule.role,
                flags: rule.flags,
                prerequisite,
                obsolete,
                civ_mask,
            };
            eligibility_types[kind] = eligibility::UnitRule {
                role: rule.role,
                domain: rule.domain,
                moves: rule.moves,
                attack: rule.attack,
                defence: rule.defence,
                prerequisite,
                obsolete,
                civ_mask,
                forbidden_maps,
            };
            score_types[kind] = rule;
        }

        let cities = world
            .cities
            .iter()
            .map(|city| CitySlot {
                live: city.city_id != 0,
                site: Site {
                    x: city.x as i16,
                    y: city.y as i16,
                    landmass: landmass_at(city.x, city.y).unwrap_or_default(),
                },
                owner: (city.owner & 0x0f) as u8,
                founder: city.original_owner,
                size: city.size as u8 as i8,
                flags: city.flags,
                production: if world.computers_have_ships() {
                    without_far_unit(city.building)
                } else {
                    without_ship(city.building)
                },
                shield_box: city.shield_box as i16,
                shield_output: city.gross_shields,
                buildings: u64::from_le_bytes([
                    city.buildings[0],
                    city.buildings[1],
                    city.buildings[2],
                    city.buildings[3],
                    city.buildings[4],
                    0,
                    0,
                    0,
                ]),
            })
            .collect();
        let units = world
            .units
            .iter()
            .enumerate()
            .map(|(slot, unit)| UnitSlot {
                live: unit.id != 0,
                owner: unit.owner,
                kind: unit.type_id,
                landmass: landmass_at(unit.x, unit.y).unwrap_or_default(),
                flags: unit_flags(world, ai, slot),
                home: unit.home,
            })
            .collect();
        // The build question can immediately follow a unit's creation, and
        // combat and captures can change owners between strategy passes.
        let mut active_unit_counts = [[0u8; UNIT_TYPES]; 8];
        let mut active_military = [0i16; 8];
        for unit in world
            .units
            .iter()
            .take(crate::allocation::MOST_UNITS)
            .filter(|unit| unit.id != 0 && unit.owner < 8)
        {
            let civ = usize::from(unit.owner);
            let kind = usize::from(unit.type_id);
            if let Some(count) = active_unit_counts[civ].get_mut(kind) {
                *count = count.wrapping_add(1);
                if census_types[kind].role <= 4 {
                    active_military[civ] = active_military[civ].wrapping_add(1);
                }
            } else if (more_types.get(kind - UNIT_TYPES)).is_some_and(|rule| rule.role <= 4) {
                active_military[civ] = active_military[civ].wrapping_add(1);
            }
        }
        let plan_notes = ai.plans[owner].notes.map(|note| PlanNote {
            kind: note.kind,
            landmass: u16::try_from(note.x)
                .ok()
                .zip(u16::try_from(note.y).ok())
                .filter(|_| note.map == 0)
                .and_then(|(x, y)| landmass_at(x, y))
                .unwrap_or_default(),
        });

        let advance_knowers: [u8; ADVANCES] = std::array::from_fn(|advance| {
            world.techs.iter().enumerate().fold(0, |mask, (civ, bits)| {
                let knows = bits[advance / 8] >> (advance % 8) & 1;
                mask | (knows << civ)
            })
        });
        let mut item_advances =
            std::array::from_fn(|item| match rules.improvement_prereq_raw(item) {
                Some(raw) if world.computers_have_ships() || !SHIP.contains(&item) => lookup(raw),
                _ => -2,
            });
        let improvement_rows = rules
            .section("IMPROVE")
            .map(|section| section.rows.as_slice());
        let cost = |item: usize| {
            improvement_rows
                .and_then(|rows| rows.get(item))
                .and_then(|row| row.get(1))
                .and_then(|field| field.trim().parse::<i32>().ok())
                .unwrap_or_default() as u8
        };
        let end_wonder = rules
            .section("ENDWONDER")
            .map(|section| section.rows.as_slice());
        let wonder_obsolete: [bool; WONDERS] = std::array::from_fn(|wonder| {
            let expiry = end_wonder
                .and_then(|rows| rows.get(wonder))
                .and_then(|row| row.first())
                .map_or(-1, |field| lookup(field));
            usize::try_from(expiry)
                .ok()
                .filter(|&advance| advance != 89)
                .and_then(|advance| advance_knowers.get(advance))
                .is_some_and(|mask| mask & 0xfe != 0)
        });
        let wonder_places = world.wonders;
        let wonders = std::array::from_fn(|wonder| {
            let active_city = usize::try_from(wonder_places[wonder]).ok().filter(|&slot| {
                !wonder_obsolete[wonder]
                    && world.cities.get(slot).is_some_and(|city| city.city_id != 0)
            });
            situation::Wonder {
                active_city,
                works_for_owner: active_city
                    .is_some_and(|slot| usize::from(world.cities[slot].owner & 0x0f) == owner),
                cost: cost(WONDER_START + wonder),
            }
        });

        let owner_treaties = world.diplomacy[owner];
        let civs = std::array::from_fn(|civ| chooser::Civ {
            scoring: wonders::Civilization {
                cities: world.city_counts[civ],
                known_advance_count: world.research[civ].acquired,
                government: world.governments[civ],
                gold: world.treasury[civ],
                wonder_groups: ai.tables[civ].wonders,
                // `0x5f737c`: how the civ likes the Republic.
                government_score: ai.passes[civ].liked[5],
                reputation: world.ai_state.reputation[civ],
                military_strength: ai.tables[civ].attack_defence,
                knows_advance_73: civ != 0 && advance_knowers[73] & (1 << civ) != 0,
                rank: world.ai_state.power_ranks[civ],
                owner_treaty: owner_treaties[civ],
            },
            unit_count: active_military[civ],
            flags: world.ai_state.civ_flags[civ],
            science_rate: world.science_rates[civ],
            temple_adjustment: world.ai_state.civ_word_1c[civ],
            // The unmodeled native civ byte 0x5f69ad starts at zero.
            sdi_flag: 0,
        });
        let human_wonder_group_minimum =
            human_wonder_range(world.human_mask, &civs.map(|civ| civ.scoring.wonder_groups)).0;

        let leader = leader_of(world, rules, owner);
        let landmass = chooser::Landmass {
            marks: world.ai_state.landmass_flags[owner][region],
            city_size_sum: ai.tables[owner].sizes[region],
            terrain_tiles: world.landmass_tiles(landmass_id) as i16,
            trade_units: ai.tables[owner].caravans[region],
            military: std::array::from_fn(|civ| ai.tables[civ].military[region]),
            attack: std::array::from_fn(|civ| ai.tables[civ].strength[region]),
        };
        let game = chooser::Game {
            turn: world.turn,
            // The approved callers run in this computer city's own turn.
            current_civ: owner as u8,
            // These are the retained native bytes. The engine's power
            // kernel writes rank indexes in the two reference slots.
            leading_human: world.research_settings.reference_civ,
            first_human: world.ai_state.power_reference,
            strongest_civ: world.power_order[7],
            // No debug seat override or Citypref inputs in generated games.
            player_civ: 0,
            family: world.game_mode,
            scenario: world.research_settings.flags & 0x80 != 0,
            scenario_flags: world.ai_state.scenario_flags.unwrap_or_default(),
            combat_option: world.game_flags & 0x10 != 0,
            naval_game_flag: world.research_settings.flags & 4 != 0,
            human_defence_preference: false,
            player_preferences_present: false,
            race: u8::from(world.space_race())
                + u8::from(world.fears_the_space_race(rules, owner as u8)),
        };
        if world.has_scripts() {
            // What the scenario's scripts say goes before the rules, as in ToTPP, which asks them for each item.
            // An advance nobody ever knows, and none.
            let (never, always) = (-2, -1);
            for (kind, rule) in eligibility_types.iter_mut().enumerate().take(rule_count) {
                let by_rules = world.can_build_unit_at(rules, owner as u8, target.y, kind);
                let may = world.scripts_let_build(city, kind as i32, by_rules);
                if !may {
                    rule.prerequisite = never;
                } else if !by_rules {
                    (rule.prerequisite, rule.obsolete, rule.civ_mask) = (always, always, 0xff);
                }
            }
            for (item, advance) in item_advances.iter_mut().enumerate().skip(1) {
                let Ok(code) = i8::try_from(-(item as i32)) else {
                    break;
                };
                let by_rules = if world.computers_have_ships() && SHIP.contains(&item) {
                    // Its block is on loan while a city is asked, so the world does not know it for one that builds.
                    world.may_build_ship(owner as u8)
                        && world.knows(rules, owner as u8, rules.improvement_prereq_raw(item))
                } else {
                    world.can_build_by_rules(rules, owner as u8, city, code)
                };
                let may = world.scripts_let_build(city, code.into(), by_rules);
                if may != by_rules {
                    *advance = if may { always } else { never };
                }
            }
        }
        Ok(Self {
            city,
            cities,
            units,
            census_types,
            more_types,
            eligibility_types,
            score_types,
            item_advances,
            wonder_places,
            wonder_obsolete,
            wonders,
            advance_knowers,
            plan_notes,
            totals,
            map_width,
            flat_map: !world.wraps(),
            human_mask: world.human_mask,
            game_flags: world.research_settings.flags,
            difficulty: world.difficulty,
            food_per_citizen: rules.cosmic_food_per_citizen() as u8,
            policy: ai.tables[owner].policy[region],
            leader,
            civs,
            landmass,
            owner_advances: world.techs[owner],
            active_unit_counts,
            owner_treaty_tail_attitude: world.ai_state.attitudes[owner][0],
            owner_treaties,
            treaties_towards_owner: std::array::from_fn(|civ| world.diplomacy[civ][owner]),
            cities_on_landmass: std::array::from_fn(|civ| {
                world.ai_state.city_landmasses[civ][region]
            }),
            human_wonder_group_minimum,
            trade_routes: target.route_count,
            best_production_strength,
            movement_multiplier,
            unit_limit: world.unit_limit(rules),
            limits: [
                rules.cosmic_row(9).unwrap_or(8) as u8,
                rules.cosmic_row(10).unwrap_or(12) as u8,
            ],
            sale_costs: SALE_ITEMS.map(cost),
            game,
            ships: world.ships_for_the_choice(rules, owner as u8),
        })
    }

    pub(in crate::native_ai) fn inputs(&self) -> chooser::Inputs<'_> {
        let owner = usize::from(self.cities[self.city].owner);
        chooser::Inputs {
            situation: situation::Inputs {
                // The caller gates generated single-player games. The
                // constructor rejects off-map cities and live ship parts.
                scope: Scope::default(),
                cities: &self.cities,
                units: &self.units,
                unit_types: &self.census_types,
                more_types: &self.more_types,
                wonders: &self.wonders,
                advance_knowers: &self.advance_knowers,
                plan_notes: &self.plan_notes,
                totals: self.totals.economy,
                map_width: self.map_width,
                flat_map: self.flat_map,
                human_mask: self.human_mask,
                game_flags: self.game_flags,
                food_per_citizen: self.food_per_citizen,
                difficulty: self.difficulty,
                city_index: self.city,
                policy: self.policy,
                landmass_marked: self.landmass.marks != 0,
                aggression: self.leader.aggression,
                government: self.civs[owner].scoring.government,
                owner_city_count: self.civs[owner].scoring.cities,
                treaties: self.owner_treaties,
                cities_on_landmass: self.cities_on_landmass,
                recommendations: situation::Recommendations::default(),
            },
            cached: chooser::CachedExtras {
                shield_waste: self.totals.waste,
                aggressive_units: self.totals.aggressive_units,
                supported_units: self.totals.supported_units,
            },
            rules: chooser::Rules {
                eligibility: eligibility::Rules {
                    units: &self.eligibility_types,
                    item_advances: &self.item_advances,
                    wonder_places: &self.wonder_places,
                },
                units: &self.score_types,
                movement_multiplier: self.movement_multiplier,
                unit_limit: self.unit_limit,
                aqueduct_limit: self.limits[0],
                sewer_limit: self.limits[1],
                sale_costs: self.sale_costs,
            },
            game: self.game,
            leader: self.leader,
            landmass: self.landmass,
            civs: &self.civs,
            owner_advances: self.owner_advances,
            active_unit_counts: &self.active_unit_counts,
            owner_treaty_tail_attitude: self.owner_treaty_tail_attitude,
            treaties_towards_owner: self.treaties_towards_owner,
            // No engine city record exists past the end of the table.
            size_past_last_city: 0,
            trade_routes: self.trade_routes,
            best_production_strength: self.best_production_strength,
            human_wonder_group_minimum: self.human_wonder_group_minimum,
            wonder_obsolete: &self.wonder_obsolete,
            // Derive the supported live overlap lanes in the chooser, which
            // has the census and intermediate locals. Count the rest there.
            stray_rivalry: &[wonders::StrayRivalry::Unprojected; WONDERS],
            ships: self.ships,
        }
    }

    pub(super) fn application<'a>(
        &'a self,
        counts: &'a [u8; UNIT_TYPES],
        notices: &'a [u8; WONDERS],
    ) -> chooser_wrapper::Application<'a> {
        chooser_wrapper::Application {
            production_counts: counts,
            wonder_places: &self.wonder_places,
            wonder_notices: notices,
            // This policy is headless. Notice bits still latch.
            autoplay: true,
        }
    }
}

/// The parts of a spaceship. In games without [`crate::spaceship::COMPUTERS_SHIPS`] nobody can build them for these questions and the original's
/// next choice holds (engine policy). In a game without the space race, option 0x80, as most scenarios are, the original
/// builds none either (*native*, `spaceship_controls` of `tools/original_production_eligibility_check.py`).
const SHIP: std::ops::RangeInclusive<usize> = 36..=38;

/// A city whose item is a part of a ship, as a scenario's file can have it, is at the Capitalization. So is one that a
/// script has set to a unit type beyond those the original's tables hold.
fn without_ship(item: i8) -> i8 {
    if item < 0 && SHIP.contains(&usize::from(item.unsigned_abs())) {
        -39
    } else {
        without_far_unit(item)
    }
}

fn without_far_unit(item: i8) -> i8 {
    let far = item < 0 && crate::scripts::unit_in_item(item).is_some();
    if far {
        -39
    } else {
        item
    }
}

fn signed_byte(value: Option<u32>) -> i8 {
    value.unwrap_or_default() as u8 as i8
}

/// The leader's three traits, or the civ's own temper.
pub(super) fn leader_of(world: &WorldState, rules: &Rules, civ: usize) -> wonders::Leader {
    match world.temper(civ) {
        Some(t) => wonders::Leader {
            aggression: t.attack,
            expansion: t.expand,
            civilization: t.civilize,
        },
        None => leader_at(rules, world.ai_state.leader_ids[civ]),
    }
}

fn leader_at(rules: &Rules, leader: i16) -> wonders::Leader {
    let row = usize::try_from(leader).ok().and_then(|slot| {
        rules
            .section("LEADERS")
            .and_then(|section| section.rows.get(slot))
    });
    let field = |index: usize| {
        row.and_then(|row| row.get(index))
            .and_then(|value| value.trim().parse().ok())
            .unwrap_or_default()
    };
    wonders::Leader {
        aggression: field(7),
        expansion: field(8),
        civilization: field(9),
    }
}

pub(super) fn unit_flags(world: &WorldState, ai: &NativeAi, slot: usize) -> u16 {
    let unit = &world.units[slot];
    let retained = ai
        .units
        .get(slot)
        .filter(|memory| memory.id == unit.id)
        .map_or(0, |memory| memory.flags);
    retained
        | (u16::from(unit.moved) * 0x40)
        | (u16::from(unit.paradropped) * 0x10)
        | (u16::from(unit.veteran) * 0x2000)
        | (u16::from(unit.automated) * 0x8000)
}
