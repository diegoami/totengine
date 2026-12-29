//! Compose the read-only kernels and plan the effects of one native
//! production choice. The experimental native policy supplies the generated-world inputs.

use super::{
    effects, eligibility, envoys,
    home_improvements::{self, HomeImprovementScorer, ImprovementBest, ImprovementPoints},
    situation::{self, CitySlot, Scope, UNIT_TYPES, WONDERS},
    space, units, war_coast_improvements, wonders,
};
use crate::rng::GameRng;
use std::num::NonZeroU8;

const NO_RECOMMENDATION: i32 = 999;
const NO_OPINION: i32 = 99;

#[derive(Clone, Copy, Debug, Default)]
pub struct CachedExtras {
    pub shield_waste: i32,
    pub aggressive_units: i32,
    pub supported_units: i32,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Landmass {
    pub marks: u8,
    pub city_size_sum: u8,
    pub terrain_tiles: i16,
    pub trade_units: u8,
    pub military: [u16; 8],
    pub attack: [u16; 8],
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Civ {
    /// Economic, diplomatic and rank fields shared by the scoring passes.
    pub scoring: wonders::Civilization,
    pub unit_count: i16,
    pub flags: u16,
    pub science_rate: u8,
    pub temple_adjustment: i16,
    pub sdi_flag: u8,
}

pub struct Rules<'a> {
    pub eligibility: eligibility::Rules<'a>,
    pub units: &'a [units::UnitRule; UNIT_TYPES],
    pub movement_multiplier: NonZeroU8,
    pub unit_limit: i32,
    pub aqueduct_limit: u8,
    pub sewer_limit: u8,
    /// Granary, Research Lab, Police Station, Cathedral.
    pub sale_costs: [u8; 4],
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Game {
    pub turn: i16,
    pub current_civ: u8,
    pub leading_human: u8,
    pub first_human: u8,
    pub strongest_civ: u8,
    pub player_civ: u8,
    pub family: u8,
    pub scenario: bool,
    pub scenario_flags: u16,
    pub combat_option: bool,
    pub naval_game_flag: bool,
    pub human_defence_preference: bool,
    pub player_preferences_present: bool,
    /// See [`home_improvements::HomeImprovementInputs::race`].
    pub race: u8,
}

pub struct Inputs<'a> {
    pub situation: situation::Inputs<'a>,
    pub cached: CachedExtras,
    pub rules: Rules<'a>,
    pub game: Game,
    pub leader: wonders::Leader,
    pub landmass: Landmass,
    pub civs: &'a [Civ; 8],
    pub owner_advances: tot_kit::KnownAdvances,
    pub active_unit_counts: &'a [[u8; UNIT_TYPES]; 8],
    pub owner_treaty_tail_attitude: u8,
    /// Treaty words from each civilization to the queried city's owner.
    pub treaties_towards_owner: [u32; 8],
    /// The signed size of the record immediately after the active city table.
    pub size_past_last_city: i8,
    pub trade_routes: i8,
    pub best_production_strength: i16,
    pub human_wonder_group_minimum: [u8; 4],
    pub wonder_obsolete: &'a [bool; WONDERS],
    /// Facts from overlapping carried state, indexed by wonder, for a
    /// non-wonder currently in production. The fixed policy/landmass/Palace/
    /// ring cases are taken from the composed state itself.
    pub stray_rivalry: &'a [wonders::StrayRivalry; WONDERS],
    /// The spaceships, in a game whose computers build them. Without them the parts must not be asked for.
    pub ships: Option<space::Ships>,
}

pub struct RingQueries {
    pub nearest_port_distance: i32,
    pub tiles: [Option<effects::RingTile>; effects::RING_TILES],
}

pub struct AirliftQueries<'a> {
    pub cities: &'a [effects::City<'a>],
    pub units: &'a [Option<effects::AirUnit>],
}

#[derive(Clone, Copy)]
pub struct Army {
    pub units: i16,
    pub by_type: [u8; UNIT_TYPES],
}

/// A disposable, privately staged view of the world. The effects methods may
/// update this view for later queries. They must never write through to the
/// caller's real world, including when a later scoring check fails.
pub trait Queries {
    fn ring(&mut self, city: usize, owner: u8) -> RingQueries;
    fn stage_irrigation(&mut self, city: usize, gift: effects::IrrigationGift);
    fn defence(&mut self, city: usize, owner: u8) -> situation::DefenceInputs;
    fn airlift(&self) -> AirliftQueries<'_>;
    fn fighter_distance(&self, unit: usize, city: usize) -> i32;
    fn stage_post_defence(&mut self, effects: &effects::PostDefenceEffects);
    /// Read the civilization's recorded total and counts after any airlift loss.
    fn army_after_effects(&mut self, owner: u8, prior: Army) -> Army;
    fn touches_sea_one(&mut self, city: usize) -> bool;
    fn city_sea(&mut self, city: usize) -> units::Sea;
    fn final_defenders(&mut self, city: usize) -> i32;
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    NetworkGame,
    SeveralMaps,
    SpaceRace,
    PlayerPreferences,
    InvalidFacts,
    InvalidArithmetic,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum End {
    EarlyUnit,
    UnitCeiling,
    Scored,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Scores {
    pub overall: envoys::EnvoySlot,
    pub improvement: envoys::EnvoySlot,
    pub unit: envoys::EnvoySlot,
}

impl From<envoys::EnvoyBest> for Scores {
    fn from(best: envoys::EnvoyBest) -> Self {
        Self {
            overall: best.overall,
            improvement: best.building,
            unit: best.unit,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ImprovementScore {
    pub item: u8,
    pub raw: ImprovementPoints,
    pub weighted: i32,
}

#[derive(Debug)]
pub struct Outcome {
    /// The native signed choice code.
    pub choice: i32,
    pub unit_recommendation: Option<i32>,
    pub improvement_recommendation: Option<i32>,
    pub end: End,
    pub scores: Option<Scores>,
    pub trace: Trace,
}

#[derive(Debug)]
pub struct Trace {
    pub ring: effects::RingEffects,
    pub census: situation::Census,
    pub room: situation::Room,
    pub defence: Option<situation::Defence>,
    pub effects: Option<effects::PostDefenceEffects>,
    pub improvements: Vec<ImprovementScore>,
    /// A part of a ship made the choice until then be forgotten.
    pub forgot: bool,
    pub wonders: [Option<wonders::CandidateScore>; WONDERS],
    /// An admitted wonder used the zero policy for an unresolved runtime overlap.
    pub unresolved_wonder_overlap: bool,
    pub envoys: Vec<(u8, envoys::EnvoyScored)>,
    pub units: Vec<(u8, units::CandidateSeams)>,
}

#[derive(Clone, Copy)]
struct Stage {
    city: CitySlot,
    inherited_city_size: i8,
    active_wonders: u32,
    defence: situation::Defence,
    treasury: i32,
    army: Army,
}

pub fn choose(
    input: Inputs<'_>,
    queued: &[u8; UNIT_TYPES],
    queries: &mut impl Queries,
    rng: &mut (impl GameRng + Clone),
) -> Result<Outcome, Error> {
    let mut staged_rng = rng.clone();
    let result = choose_staged(input, queued, queries, &mut staged_rng)?;
    *rng = staged_rng;
    Ok(result)
}

fn choose_staged(
    input: Inputs<'_>,
    queued: &[u8; UNIT_TYPES],
    queries: &mut impl Queries,
    rng: &mut impl GameRng,
) -> Result<Outcome, Error> {
    let baseline = &input.situation;
    let scope = baseline.scope;
    validate_scope(scope)?;
    let index = baseline.city_index;
    let city = *baseline.cities.get(index).ok_or(Error::InvalidFacts)?;
    let owner = usize::from(city.owner);
    if owner >= 8
        || input.game.current_civ >= 8
        || input.game.first_human >= 8
        || input.game.leading_human >= 8
        || input.game.strongest_civ >= 8
        || input.game.player_civ >= 8
        || baseline.cities.len() > u16::MAX as usize
        || baseline.units.len() > u16::MAX as usize
    {
        return Err(Error::InvalidFacts);
    }
    if input.ships.is_none()
        && ((-38..=-36).contains(&city.production)
            || input.rules.eligibility.wonder_places[25] != -1
                && (36..=38).any(|id| {
                    advance_known(
                        city.owner,
                        &input.owner_advances,
                        input.rules.eligibility.item_advances[id],
                    )
                }))
    {
        return Err(Error::SpaceRace);
    }
    let human = baseline.human_mask & (1 << owner) != 0;
    if human && input.game.player_preferences_present {
        return Err(Error::PlayerPreferences);
    }
    let cached = baseline.totals;
    let initial =
        situation::Situation::new(situation::Inputs { ..*baseline }).map_err(situation_error)?;
    let active_wonders = baseline
        .wonders
        .iter()
        .enumerate()
        .fold(0, |mask, (i, w)| mask | (u32::from(w.works_for_owner) << i));
    let eligible = eligibility::Eligibility::new(
        eligibility::Rules {
            ..input.rules.eligibility
        },
        eligibility::Civ {
            id: city.owner,
            human,
            government: baseline.government,
            advances: input.owner_advances,
            count: situation::ADVANCES_END,
            active_wonders,
        },
        eligibility::Settings {
            scope,
            road_multiplier: input.rules.movement_multiplier.get(),
            scenario: input.game.scenario,
            scenario_flags: input.game.scenario_flags,
            player_civ: input.game.player_civ,
        },
    )
    .map_err(eligibility_error)?;
    let ring_queries = queries.ring(index, city.owner);
    let ring = effects::ring(effects::RingInputs {
        scope,
        owner: city.owner,
        human_mask: baseline.human_mask,
        city_flags: city.flags,
        food_surplus: initial.food_surplus,
        settlers: cached.settlers,
        nearest_port_distance: ring_queries.nearest_port_distance,
        tiles: &ring_queries.tiles,
    })
    .map_err(effects_error)?;
    if let Some(gift) = ring.gift {
        queries.stage_irrigation(index, gift);
    }
    let census = initial.census();
    let room = initial.room(situation::Ring {
        food_surplus: ring.food_surplus,
        foreign_units: ring.foreign_units,
    });
    let mut trace = Trace {
        ring,
        census,
        room,
        defence: None,
        effects: None,
        improvements: Vec::new(),
        forgot: false,
        wonders: [None; WONDERS],
        unresolved_wonder_overlap: false,
        envoys: Vec::new(),
        units: Vec::new(),
    };
    let before = eligibility_site(city);
    if let Some(unit) = initial.early(&trace.census, |unit| {
        unit_allowed(&eligible, before, usize::from(unit))
    }) {
        return Ok(Outcome {
            choice: i32::from(unit),
            unit_recommendation: baseline.recommendations.unit.then_some(NO_RECOMMENDATION),
            improvement_recommendation: baseline
                .recommendations
                .improvement
                .then_some(NO_RECOMMENDATION),
            end: End::EarlyUnit,
            scores: None,
            trace,
        });
    }
    let defence = initial.defence(queries.defence(index, city.owner));
    trace.defence = Some(defence);
    let airlift = queries.airlift();
    if airlift.cities.len() != baseline.cities.len()
        || airlift.cities.get(index).is_none_or(|rec| {
            rec.owner != city.owner
                || rec.buildings != city.buildings
                || rec.flags != city.flags
                || rec.policy != baseline.policy
        })
    {
        return Err(Error::InvalidFacts);
    }
    let effects = effects::after_defence(
        effects::PostDefenceInputs {
            scope,
            human_mask: baseline.human_mask,
            current_civ: input.game.current_civ,
            destination: index,
            cities: airlift.cities,
            units: airlift.units,
            war_on_owner: input
                .treaties_towards_owner
                .iter()
                .enumerate()
                .fold(0, |mask, (i, &treaty)| {
                    mask | (u8::from(treaty & 0x2000 != 0) << i)
                }),
            active_wonders,
            sale_costs: input.rules.sale_costs,
            shield_row: cached.shield_row,
            treasury: input.civs[owner].scoring.gold,
            defender_shortage: defence.shortage,
            comparison_city_slot: trace.census.city_slots_scanned,
            movement_multiplier: input.rules.movement_multiplier,
        },
        |unit, city| queries.fighter_distance(unit, city),
        rng,
    )
    .map_err(effects_error)?;
    queries.stage_post_defence(&effects);
    let mut after = city;
    after.buildings = effects.destination_buildings;
    if effects.airlift.is_some() {
        after.flags |= 0x10000;
    }
    if effects.fetched.is_some() {
        after.flags |= crate::city_transporter::CITY_TRANSPORTED;
    }
    let inherited_city_size = baseline
        .cities
        .get(effects.comparison_city_slot)
        .map_or(input.size_past_last_city, |slot| slot.size);
    let treasury = effects.treasury;
    trace.effects = Some(effects);

    let site = eligibility_site(after);
    let army = queries.army_after_effects(
        city.owner,
        Army {
            units: input.civs[owner].unit_count,
            by_type: input.active_unit_counts[owner],
        },
    );
    if army.units < 0 {
        return Err(Error::InvalidFacts);
    }
    let stage = Stage {
        city: after,
        inherited_city_size,
        active_wonders,
        defence,
        treasury,
        army,
    };
    let best = score_improvements(&input, &initial, &eligible, &mut trace, stage, queries)?;
    let counts = std::array::from_fn(|id| units::UnitCount {
        local_queued: trace.census.queued[id] as u16,
        local_present: trace.census.present[id] as u16,
        global_queued: queued[id],
        global_active: army.by_type[id],
    });
    let best = score_wonders(&input, &initial, &eligible, &mut trace, stage, best)?;
    let pass = score_envoys(
        &input, &initial, &eligible, &mut trace, &counts, stage, best,
    )?;
    let mut best = pass.best;
    let end = if pass.stop_before_units {
        End::UnitCeiling
    } else {
        let sea = queries.city_sea(index);
        let out = units::score_units(
            &unit_inputs(&input, &initial, &trace, stage, &counts, sea, best),
            |id| unit_allowed(&eligible, site, id),
            |id, seams| trace.units.push((id as u8, seams)),
        )
        .map_err(units_error)?;
        best.overall = envoys::EnvoySlot {
            choice: out.choices.item,
            score: out.choices.score,
        };
        best.unit = envoys::EnvoySlot {
            choice: out.choices.best_unit,
            score: out.choices.best_unit_score,
        };
        End::Scored
    };
    let choice = final_choice(
        stage,
        human,
        best,
        &trace.census,
        &input.rules.eligibility,
        input.wonder_obsolete,
        || queries.final_defenders(index),
    );
    Ok(Outcome {
        choice,
        unit_recommendation: baseline.recommendations.unit.then_some(best.unit.choice),
        improvement_recommendation: baseline
            .recommendations
            .improvement
            .then_some(best.building.choice),
        end,
        scores: Some(best.into()),
        trace,
    })
}

fn validate_scope(scope: Scope) -> Result<(), Error> {
    if scope.network_game {
        return Err(Error::NetworkGame);
    }
    if scope.several_maps {
        return Err(Error::SeveralMaps);
    }
    if scope.space_race {
        return Err(Error::SpaceRace);
    }
    Ok(())
}

fn eligibility_site(city: CitySlot) -> eligibility::CitySite {
    eligibility::CitySite {
        flags: city.flags,
        buildings: city.buildings,
    }
}

fn unit_allowed(
    eligible: &eligibility::Eligibility<'_>,
    city: eligibility::CitySite,
    id: usize,
) -> bool {
    eligible
        .unit(id, Some(city))
        .expect("unit slot from a checked full table")
}

fn advance_known(owner: u8, advances: &tot_kit::KnownAdvances, advance: i16) -> bool {
    match advance {
        -2 | 89 | situation::ADVANCES_END.. => false,
        ..=-1 => true,
        id => owner != 0 && advances[id as usize / 8] & (1 << (id % 8)) != 0,
    }
}

fn score_improvements(
    input: &Inputs<'_>,
    initial: &situation::Situation<'_>,
    eligible: &eligibility::Eligibility<'_>,
    trace: &mut Trace,
    stage: Stage,
    queries: &mut impl Queries,
) -> Result<ImprovementBest, Error> {
    let baseline = &input.situation;
    let owner = usize::from(stage.city.owner);
    let leading = usize::from(input.game.leading_human);
    let site = eligibility_site(stage.city);
    let cached = baseline.totals;
    let census = &trace.census;
    let weights = home_improvements::ImprovementWeights {
        at_war: initial.at_war,
        leader_civilization: input.leader.civilization,
        local_barracks: census.barracks,
        has_barracks: stage.city.buildings & (1 << 2) != 0,
        shakespeare_here: baseline.wonders[13].active_city == Some(baseline.city_index),
    };
    let home = home_improvements::HomeImprovementInputs {
        weights,
        policy: baseline.policy,
        human_owner: baseline.human_mask & (1 << owner) != 0,
        difficulty: baseline.difficulty,
        government: baseline.government,
        science_rate: input.civs[owner].science_rate,
        leader_aggression: input.leader.aggression,
        city_size: stage.city.size,
        size_past_last_city: stage.inherited_city_size,
        palace_cities: census.palaces,
        largest_palace_city: census.largest_palace_city,
        city_has_palace: stage.city.buildings & (1 << 1) != 0,
        mood: initial.mood,
        shields: cached.shields,
        shield_waste: input.cached.shield_waste,
        trade_lost: cached.trade_lost,
        net_trade: initial.net_trade,
        happy: cached.happy,
        unhappy: cached.unhappy,
        food_surplus: trace.ring.food_surplus,
        farmland: trace.ring.farmland,
        aqueduct_limit: input.rules.aqueduct_limit,
        sewer_limit: input.rules.sewer_limit,
        aggressive_units: input.cached.aggressive_units,
        leading_human_temple_adjustment: input.civs[leading].temple_adjustment,
        leading_human_sdi_flag: input.civs[leading].sdi_flag,
        manhattan_exists: input.rules.eligibility.wonder_places[23] != -1,
        active_wonders: stage.active_wonders,
        human_civs: baseline.human_mask,
        owner_treaties: baseline.treaties,
        civs_with_city_on_landmass: baseline
            .cities_on_landmass
            .iter()
            .enumerate()
            .fold(0, |mask, (i, &cities)| mask | (u8::from(cities != 0) << i)),
        wall_advances_known: [72, 0, 73]
            .into_iter()
            .filter(|&id| baseline.advance_knowers[id] != 0)
            .count() as u8,
        race: input.game.race,
        knows_space_flight: advance_known(stage.city.owner, &input.owner_advances, 76),
    };
    let home = HomeImprovementScorer::new(baseline.scope, &home).map_err(situation_error)?;
    let mut coastal = war_coast_improvements::Inputs {
        scope: baseline.scope,
        city: war_coast_improvements::City {
            buildings: stage.city.buildings,
            flags: stage.city.flags,
            in_disorder: initial.mood == situation::Mood::Disorder,
            weighted_ocean_tiles: trace.ring.weighted_ocean,
            food_surplus: trace.ring.food_surplus,
            shields: cached.shields,
            shield_support: cached.support,
            inherited_city_size: stage.inherited_city_size,
            touches_sea_one: false,
            nearest_port_distance: trace.ring.nearest_port_distance,
            local_ship_weight: stage.defence.ships,
        },
        region: war_coast_improvements::Region {
            cities: baseline.cities_on_landmass[owner],
            policy: baseline.policy,
            marked: input.landmass.marks & 0x10 != 0,
            airports: census.airports,
            transporters: census.transporters,
            ports: census.ports,
        },
        civs: std::array::from_fn(|i| {
            let active = if i == owner {
                &stage.army.by_type
            } else {
                &input.active_unit_counts[i]
            };
            war_coast_improvements::CivThreat {
                aircraft: [28, 29, 31, 44].map(|id| active[id]),
                ships: [36, 37, 38, 39, 40].map(|id| active[id]),
                reputation: input.civs[i].scoring.reputation,
                treaty_from_owner: baseline.treaties[i],
                treaty_to_owner: input.treaties_towards_owner[i],
            }
        }),
        owner: stage.city.owner,
        human_mask: baseline.human_mask,
        leading_human: input.game.leading_human,
        at_war: initial.at_war,
        leader_aggression: input.leader.aggression,
        leader_civilization: input.leader.civilization,
        advance_zero_known: advance_known(stage.city.owner, &input.owner_advances, 0),
        game_family: input.game.family,
    };
    let mut best = ImprovementBest::default();
    let part = input.ships.filter(|ships| ships.open).map(|ships| {
        let at_work = |who: &dyn Fn(u8) -> bool| {
            let cities = baseline.cities.iter().enumerate();
            let parts = cities.filter(|(i, c)| {
                c.live
                    && who(c.owner)
                    && *i != baseline.city_index
                    && (-38..=-36).contains(&c.production)
            });
            parts.count() as i32
        };
        let own = stage.city.owner;
        let site = space::Site {
            policy: baseline.policy as i8,
            landmass_marked: input.landmass.marks & 0x10 != 0,
            at_war: initial.at_war,
            race: input.game.race,
            difficulty: baseline.difficulty,
            undefended: stage.defence.serious_shortage != 0,
            own_cities: at_work(&|civ| civ == own),
            persons_cities: at_work(&|civ| civ != own && baseline.human_mask & (1 << civ) != 0),
            disorder: stage.city.flags & 1 != 0,
            shields: initial.productive_shields,
            best_shields: i32::from(input.best_production_strength),
        };
        space::points(&ships, &site)
    });
    for item in 1..=39 {
        if (36..=38).contains(&item) {
            let advance = input.rules.eligibility.item_advances[usize::from(item)];
            let known = advance_known(stage.city.owner, &input.owner_advances, advance);
            let Some((structural, forget)) = part.filter(|_| known) else {
                continue;
            };
            let (raw, forget) = if item == 36 {
                (structural, forget)
            } else {
                let none = ImprovementPoints {
                    points: home_improvements::NO_CANDIDATE,
                    marked: false,
                };
                (none, false)
            };
            if forget {
                best.forget();
                trace.forgot = true;
            }
            let weighted = weights.score(raw);
            trace.improvements.push(ImprovementScore {
                item,
                raw,
                weighted,
            });
            best.consider(item, weighted);
            continue;
        }
        if !eligible
            .improvement(usize::from(item), Some(site))
            .map_err(eligibility_error)?
        {
            continue;
        }
        let raw = if let Some(raw) = home.points(item) {
            raw
        } else {
            if matches!(item, 28 | 34) {
                coastal.city.touches_sea_one = queries.touches_sea_one(baseline.city_index);
            }
            let raw = war_coast_improvements::points(
                war_coast_improvements::Request::Improvement(item),
                &coastal,
            )
            .map_err(coastal_error)?;
            ImprovementPoints {
                points: raw.points,
                marked: raw.marked,
            }
        };
        let weighted = weights.score(raw);
        trace.improvements.push(ImprovementScore {
            item,
            raw,
            weighted,
        });
        best.consider(item, weighted);
    }
    Ok(best)
}

fn score_wonders(
    input: &Inputs<'_>,
    initial: &situation::Situation<'_>,
    eligible: &eligibility::Eligibility<'_>,
    trace: &mut Trace,
    stage: Stage,
    best: ImprovementBest,
) -> Result<wonders::Best, Error> {
    let baseline = &input.situation;
    let owner = usize::from(stage.city.owner);
    let civs = std::array::from_fn(|i| wonders::Civilization {
        gold: if i == owner {
            stage.treasury
        } else {
            input.civs[i].scoring.gold
        },
        owner_treaty: baseline.treaties[i],
        ..input.civs[i].scoring
    });
    let rules = &input.rules.eligibility;
    let mut wonders = [wonders::Wonder::default(); WONDERS];
    for (i, wonder) in wonders.iter_mut().enumerate() {
        let required = rules.item_advances[40 + i];
        *wonder = wonders::Wonder {
            eligible: eligible.wonder(i).map_err(eligibility_error)?,
            unbuilt: rules.wonder_places[i] == -1,
            obsolete: input.wonder_obsolete[i],
            cost: baseline.wonders[i].cost,
            required_advance: required,
            required_advance_knowers: usize::try_from(required)
                .ok()
                .and_then(|id| baseline.advance_knowers.get(id))
                .copied()
                .unwrap_or_default(),
            human_building: baseline.cities.iter().any(|city| {
                city.live
                    && baseline.human_mask & (1 << city.owner) != 0
                    && i32::from(city.production) == -40 - i as i32
            }),
            rivalry: trace.census.wonder_rivals[i],
        };
    }
    let stable = match stage.city.production {
        8 => Some(baseline.policy),
        12 => Some(initial.landmass),
        20 => Some(trace.census.largest_palace_city as u8),
        -32 => Some(trace.ring.foreign_units as u8),
        -4 => Some(trace.census.own_same_production as u8),
        _ => None,
    };
    let stray = if let Some(byte) = stable {
        [wonders::StrayRivalry::Defined(byte); WONDERS]
    } else {
        input.stray_rivalry.map(|overlap| match overlap {
            wonders::StrayRivalry::Unprojected => {
                live_wonder_overlap(stage.city, baseline, trace, initial.landmass)
            }
            supplied => supplied,
        })
    };
    let w = wonders::Inputs {
        scope: baseline.scope,
        city: wonders::City {
            production: stage.city.production,
            size: stage.city.size,
            flags: stage.city.flags,
            buildings: stage.city.buildings,
            shield_box: stage.city.shield_box,
            shield_row: baseline
                .totals
                .shield_row
                .try_into()
                .map_err(|_| Error::InvalidFacts)?,
            production_strength: initial.productive_shields,
            net_trade: initial.net_trade,
            cached_shields: baseline.totals.shields,
            wonders: initial.city_wonders as u8,
            wonder_under_way: initial.wonder_under_way,
        },
        situation: wonders::Situation {
            landmass_flags: input.landmass.marks,
            cities_on_landmass: baseline.cities_on_landmass[owner],
            city_size_sum_on_landmass: input.landmass.city_size_sum,
            policy: baseline.policy,
            at_war: initial.at_war,
            other_local_wonders: trace.census.other_local_wonders as u16,
            foreign_units: trace
                .ring
                .foreign_units
                .try_into()
                .map_err(|_| Error::InvalidFacts)?,
            foreign_same_production: trace.census.foreign_same_production as u16,
            own_same_with_more_output: trace.census.own_same_with_more_output as u16,
            serious_defender_shortage: stage.defence.serious_shortage as u8,
            best_production_strength: input.best_production_strength,
            civ_wonders: initial.civ_wonders as u8,
            barracks_on_landmass: trace
                .census
                .barracks
                .try_into()
                .map_err(|_| Error::InvalidFacts)?,
            owned_sea_units: input
                .rules
                .units
                .iter()
                .zip(stage.army.by_type)
                .filter(|(rule, _)| rule.domain == 2)
                .map(|(_, count)| u16::from(count))
                .sum(),
        },
        leader: input.leader,
        owner: stage.city.owner,
        human_mask: baseline.human_mask,
        first_human: input.game.first_human,
        strongest_civ: input.game.strongest_civ,
        difficulty: baseline.difficulty,
        turn: input.game.turn,
        knows_advance_15: advance_known(stage.city.owner, &input.owner_advances, 15),
        advance_73_knowers: baseline.advance_knowers[73],
        galley_types: [stage.army.by_type[32], stage.army.by_type[33]],
        civs: &civs,
        human_group_minimum: input.human_wonder_group_minimum,
        wonders: &wonders,
        stray_rivalry: &stray,
    };
    let result = wonders::score(
        &w,
        wonders::Best {
            choice: best.overall.choice,
            choice_score: best.overall.score,
            improvement: best.building.choice,
            improvement_score: best.building.score,
            wonder_points: None,
        },
    )
    .map_err(wonder_error)?;
    trace.unresolved_wonder_overlap = stage.city.production > -40
        && stray
            .iter()
            .zip(&result.candidates)
            .any(|(overlap, score)| {
                *overlap == wonders::StrayRivalry::Unprojected && score.is_some()
            });
    trace.wonders = result.candidates;
    Ok(result.best)
}

/// Byte lanes of the native locals overlapping the wonder rivalry table.
/// Other lanes require more of the native frame than the live adapter holds.
fn live_wonder_overlap(
    city: CitySlot,
    input: &situation::Inputs<'_>,
    trace: &Trace,
    landmass: u8,
) -> wonders::StrayRivalry {
    use wonders::StrayRivalry;
    let item = city.production;
    let byte = match item {
        1..=4 => {
            // Reaching wonders after entering the early scan means the scan
            // exhausted, since finding a defender returns from the chooser.
            let exhausted = trace.census.own_units == 0
                && input.human_mask & (1 << city.owner) == 0
                && input.government <= 1
                && !input.recommendations.unit
                && !input.recommendations.improvement;
            let before = if exhausted {
                -1_i32
            } else {
                situation::NATIVE_UNIT_TYPES as i32
            };
            let lane = (4 - item) as usize;
            return StrayRivalry::TypeCounter {
                before: before.to_le_bytes()[lane],
                after: (situation::NATIVE_UNIT_TYPES as i32).to_le_bytes()[lane],
            };
        }
        5..=8 => i32::from(input.policy).to_le_bytes()[(8 - item) as usize],
        9..=12 => i32::from(landmass).to_le_bytes()[(12 - item) as usize],
        13..=16 => trace.room.room_for_founder.to_le_bytes()[(16 - item) as usize],
        17..=20 => trace.census.largest_palace_city.to_le_bytes()[(20 - item) as usize],
        -7..=-4 => trace.census.own_same_production.to_le_bytes()[(-4 - item) as usize],
        -31 => 0, // High byte of the nonnegative mood enum.
        -35..=-32 => trace.ring.foreign_units.to_le_bytes()[(-32 - item) as usize],
        _ => return StrayRivalry::Unprojected,
    };
    StrayRivalry::Defined(byte)
}

fn score_envoys(
    input: &Inputs<'_>,
    initial: &situation::Situation<'_>,
    eligible: &eligibility::Eligibility<'_>,
    trace: &mut Trace,
    counts: &[units::UnitCount; UNIT_TYPES],
    stage: Stage,
    best: wonders::Best,
) -> Result<envoys::EnvoyPass, Error> {
    let baseline = &input.situation;
    let owner = usize::from(stage.city.owner);
    let civs = std::array::from_fn(|i| {
        let civ = input.civs[i].scoring;
        envoys::EnvoyCivilization {
            human: baseline.human_mask & (1 << i) != 0,
            rank: civ.rank,
            advances: civ.known_advance_count,
            government: civ.government,
            gold: if i == owner { stage.treasury } else { civ.gold },
            military: civ.military_strength,
            cities_here: baseline.cities_on_landmass[i],
            military_here: input.landmass.military[i],
            attack_here: input.landmass.attack[i],
        }
    });
    let types = std::array::from_fn(|id| envoys::EnvoyType {
        role: input.rules.units[id].role,
        queued_here: i32::from(counts[id].local_queued),
        present_here: i32::from(counts[id].local_present),
        active: counts[id].global_active,
        queued: counts[id].global_queued,
    });
    let info = envoys::EnvoyInputs {
        owner: stage.city.owner,
        leading_human: input.game.leading_human,
        civs: &civs,
        treaties: &baseline.treaties,
        attitude_at_treaty_tail: input.owner_treaty_tail_attitude,
        types: &types,
        owner_unit_count: stage.army.units,
        unit_limit: input.rules.unit_limit,
        owner_city_count: baseline.owner_city_count,
        landmass_trade_units: input.landmass.trade_units,
        policy: baseline.policy,
        difficulty: baseline.difficulty,
        at_war: initial.at_war,
        city_flags: stage.city.flags,
        city_has_barracks: stage.city.buildings & (1 << 2) != 0,
        trade_routes: input.trade_routes,
        gross_trade: baseline.totals.trade,
        leader_expansion: input.leader.expansion,
        leader_civilization: input.leader.civilization,
    };
    let scorer = envoys::EnvoyScorer::new(baseline.scope, &info).map_err(situation_error)?;
    let site = eligibility_site(stage.city);
    Ok(scorer.choose(
        envoys::EnvoyBest {
            overall: envoys::EnvoySlot {
                choice: best.choice,
                score: best.choice_score,
            },
            building: envoys::EnvoySlot {
                choice: best.improvement,
                score: best.improvement_score,
            },
            unit: envoys::EnvoySlot::default(),
        },
        |id| {
            let allowed = unit_allowed(eligible, site, usize::from(id));
            if allowed {
                if let Some(scored) = scorer.score(id) {
                    trace.envoys.push((id, scored));
                }
            }
            allowed
        },
    ))
}

fn unit_inputs<'a>(
    input: &Inputs<'a>,
    initial: &situation::Situation<'_>,
    trace: &Trace,
    stage: Stage,
    counts: &'a [units::UnitCount; UNIT_TYPES],
    sea: units::Sea,
    best: envoys::EnvoyBest,
) -> units::Inputs<'a> {
    let baseline = &input.situation;
    let cached = baseline.totals;
    let owner = usize::from(stage.city.owner);
    let leading_human = usize::from(input.game.leading_human);
    let leading_active = if owner == leading_human {
        &stage.army.by_type
    } else {
        &input.active_unit_counts[leading_human]
    };
    let known = |id: usize| {
        advance_known(
            stage.city.owner,
            &input.owner_advances,
            input.rules.eligibility.units[id].prerequisite,
        )
    };
    units::Inputs {
        scope: baseline.scope,
        city: units::City {
            size: stage.city.size,
            flags: stage.city.flags,
            buildings: stage.city.buildings,
            pyramids_active: stage.active_wonders & 1 != 0,
        },
        land: units::Land {
            policy: baseline.policy,
            cities: baseline.cities_on_landmass[owner],
            military: input.landmass.military[owner],
            tiles: input.landmass.terrain_tiles,
            marks: input.landmass.marks,
            at_war: initial.at_war,
            enemy_without_local_city: stage.defence.enemy_without_local_city,
            room_for_founder: trace.room.room_for_founder,
        },
        defence: units::Defence {
            shortage: stage.defence.shortage as u8,
            serious_shortage: stage.defence.serious_shortage as u8,
            defender_notes: trace.room.defender_notes,
            mood: initial.mood as u8,
        },
        economy: units::Economy {
            food_surplus: trace.ring.food_surplus,
            settler_food: cached.settler_food,
            settlers: cached.settlers,
            shields: cached.shields,
            support: cached.support,
            supported_units: input.cached.supported_units,
        },
        leader: units::Leader {
            aggression: input.leader.aggression,
            expansion: input.leader.expansion,
            civilization: input.leader.civilization,
        },
        sea,
        opponent_air: units::OpponentAir {
            active: [28, 29, 31].map(|id| leading_active[id]),
            type_41_active: leading_active[41],
            treaty_bit_4: baseline.treaties[leading_human] & 4 != 0,
        },
        known: units::KnownAdvances {
            type_3: known(3),
            type_5: known(5),
            type_16: known(16),
            type_17: known(17),
            type_18: known(18),
            type_19: known(19),
            type_43: known(43),
        },
        starting_choices: units::Choices {
            item: best.overall.choice,
            score: best.overall.score,
            best_unit: best.unit.choice,
            best_unit_score: best.unit.score,
        },
        types: input.rules.units,
        counts,
        military_units: stage.army.units as u16,
        unit_limit: input.rules.unit_limit,
        own_units: trace.census.own_units as u16,
        flagged_settlers: trace.census.flagged_settlers,
        homeless_settlers: trace.census.homeless_settlers,
        government: baseline.government,
        human: baseline.human_mask & (1 << owner) != 0,
        human_defence_preference: input.game.human_defence_preference,
        civ_support_flag: input.civs[owner].flags & 2 != 0,
        game_variant: input.game.family,
        combat_option: input.game.combat_option,
        naval_game_flag: input.game.naval_game_flag,
        movement_multiplier: input.rules.movement_multiplier,
    }
}

fn final_choice(
    stage: Stage,
    human: bool,
    best: envoys::EnvoyBest,
    census: &situation::Census,
    rules: &eligibility::Rules<'_>,
    obsolete: &[bool; WONDERS],
    final_defenders: impl FnOnce() -> i32,
) -> i32 {
    let city = stage.city;
    let defence = stage.defence;
    let overall = best.overall;
    if human && city.flags & 0x10 != 0 {
        let unit_only = city.flags & 0x1000000 != 0;
        let improvement_only = city.flags & 0x2000000 != 0;
        let candidate = if unit_only {
            best.unit
        } else if improvement_only {
            best.building
        } else {
            overall
        };
        return if candidate.score <= 500
            && (!unit_only && !improvement_only || candidate.choice < NO_OPINION)
        {
            candidate.choice
        } else {
            NO_OPINION
        };
    }
    if !human && city.production == -1 {
        return -1;
    }
    if overall.choice <= -40 && city.buildings & (1 << 4) == 0 {
        return -4;
    }
    if city.production <= -40
        && census.own_same_production == 0
        && overall.choice > -40
        && city.flags & 0x2000 == 0
        && defence.shortage < 2
    {
        let current = (-i32::from(city.production) - 40) as usize;
        if !obsolete[current]
            && rules.wonder_places[current] == -1
            && (defence.serious_shortage == 0 || city.flags & 0x20 == 0)
            && final_defenders() > 1
        {
            return i32::from(city.production);
        }
    }
    overall.choice
}

fn situation_error(error: situation::SituationError) -> Error {
    match error {
        situation::SituationError::NetworkGame => Error::NetworkGame,
        situation::SituationError::SeveralMaps => Error::SeveralMaps,
        situation::SituationError::SpaceRace => Error::SpaceRace,
        situation::SituationError::InvalidRecord => Error::InvalidFacts,
    }
}

fn eligibility_error(error: eligibility::EligibilityError) -> Error {
    match error {
        eligibility::EligibilityError::NetworkGame => Error::NetworkGame,
        eligibility::EligibilityError::SeveralMaps => Error::SeveralMaps,
        eligibility::EligibilityError::SpaceRace => Error::SpaceRace,
        _ => Error::InvalidFacts,
    }
}

fn effects_error(error: effects::EffectsError) -> Error {
    match error {
        effects::EffectsError::NetworkGame => Error::NetworkGame,
        effects::EffectsError::MultipleMapsTransporter => Error::SeveralMaps,
        effects::EffectsError::SpaceRace => Error::SpaceRace,
        effects::EffectsError::InvalidDestination => Error::InvalidFacts,
    }
}

fn coastal_error(error: war_coast_improvements::Error) -> Error {
    match error {
        war_coast_improvements::Error::NetworkGame => Error::NetworkGame,
        war_coast_improvements::Error::SeveralMaps => Error::SeveralMaps,
        war_coast_improvements::Error::SpaceRace => Error::SpaceRace,
        war_coast_improvements::Error::PlayerPreferences => Error::PlayerPreferences,
        _ => Error::InvalidFacts,
    }
}

fn wonder_error(error: wonders::Error) -> Error {
    match error {
        wonders::Error::NetworkGame => Error::NetworkGame,
        wonders::Error::SeveralMaps => Error::SeveralMaps,
        wonders::Error::SpaceRace => Error::SpaceRace,
        wonders::Error::InvalidFacts => Error::InvalidFacts,
    }
}

fn units_error(error: units::UnitsError) -> Error {
    match error {
        units::UnitsError::NetworkGame => Error::NetworkGame,
        units::UnitsError::SeveralMaps => Error::SeveralMaps,
        units::UnitsError::SpaceRace => Error::SpaceRace,
        units::UnitsError::InvalidArithmetic => Error::InvalidArithmetic,
    }
}

#[cfg(test)]
pub(super) mod tests;
