//! `engine` — world state model + deterministic turn kernel skeleton (T1-2).
//!
//! [`boot`] turns a parsed scenario/save ([`tot_kit::SaveFile`]) into a
//! [`WorldState`]; [`WorldState::checksum`] is the reproducibility anchor
//! (same input ⇒ same checksum, independent of process, time, or hash-map
//! ordering); [`WorldState::advance_turn`] is the kernel skeleton — turn
//! sequencing plus a seeded [`GameRng`], with per-phase work landing in
//! T1-3..T1-7.

mod accelerated;
pub mod ai;
pub mod ai_caravan;
pub mod ai_diplomat;
pub mod ai_ferry;
pub mod ai_map_way;
pub mod ai_missile;
pub mod ai_purchase;
pub mod ai_research;
pub mod ai_rest;
pub mod air;
pub mod airdrop;
mod allocation;
pub mod automate;
mod barbarian_limit;
mod barbarian_turn;
pub mod barbarian_unit;
pub mod barbarians;
pub mod bribe;
pub mod calendar;
pub mod campaign;
pub mod capital;
pub mod capture;
pub mod capture_effects;
pub mod capture_notices;
pub mod capture_partisans;
pub mod capture_production;
pub mod capture_units;
pub mod caravan;
pub mod cascade;
pub mod character;
pub mod citizens;
pub mod city_info;
pub mod city_look;
pub mod city_names;
pub mod city_phase;
pub mod city_production;
pub mod city_sources;
pub mod city_told;
pub mod city_transporter;
pub mod civil_war;
pub mod coast_goto;
pub mod combat;
pub mod connections;
pub mod conquest_tech;
pub mod crossing;
pub mod deadline;
pub mod demographics;
pub mod diplomat;
pub mod effects;
pub mod events;
pub mod expel;
pub mod explore;
pub mod ferry_helpers;
pub mod ferry_search;
pub mod fertility;
pub mod fights;
pub mod file_sets;
mod filed;
pub mod finance;
mod first_round;
pub mod forecast;
pub mod founding;
pub mod further_maps;
pub mod go_home;
pub mod goto;
pub mod goto_list;
pub mod government;
pub mod growth;
pub mod happiness;
pub mod human;
pub mod huts;
pub mod incident;
pub mod incite;
pub mod join_city;
mod journey;
pub mod kinds;
pub mod lineup;
pub mod losses;
pub mod map_building;
pub mod map_choice;
pub mod map_crossing;
pub mod map_select;
pub mod map_transit;
pub mod map_transporter;
pub mod movement;
pub mod native_ai;
pub mod negotiation;
pub mod new_civ;
pub mod newgame;
pub mod no_schism;
pub mod nuclear;
pub mod observer;
mod odd_rules;
pub mod open_water;
pub mod order_help;
pub mod original_production;
pub mod palette;
pub mod pathfinder;
pub mod pillage;
pub mod placement;
pub mod player;
pub mod poison;
pub mod pollution;
pub mod power;
pub mod production;
pub mod rates;
mod recall;
pub mod refresh;
pub mod region;
pub mod reinforce;
pub mod removal;
pub mod research;
mod restart;
pub mod rng;
pub mod sabotage;
pub mod saved_knowledge;
pub mod scenario;
pub mod scripts;
pub mod several_maps;
pub mod site;
mod skills;
pub mod spaceship;
pub mod stack_integrity;
pub mod stack_walk;
pub mod start_balance;
pub mod statistics;
pub mod steal;
pub mod step_finder;
pub mod stored_values;
pub mod strategy_missions;
pub mod strategy_tables;
mod submarines;
pub mod supply_demand;
pub mod support;
pub mod terrain_work;
pub mod totpp;
pub mod trade_route;
pub mod trade_routes;
pub mod transport;
pub mod treasury;
pub mod treaty_break;
pub mod treatymove;
pub mod tribes;
pub mod turn;
pub mod unit_ai;
pub mod unit_create;
pub mod unit_orders;
pub mod unit_place;
pub mod units;
pub mod upkeep;
pub mod victory;
pub mod warnings;
pub mod wonders;
pub mod workers;
pub mod worldgen;
pub mod yields;

use std::fmt::Write as _;

use rng::{GameRng, Lcg64};
use tot_kit::{CityRecord, SaveFile, UnitRecord};

/// A civilization slot: the 7 name blocks are players `1..7` in unit
/// `owner` encoding; owner 0 is the barbarians (no name block).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Civ {
    /// Owner id: 1..=7.
    pub id: u8,
    /// Printable strings of the civ-name block, file order (slot
    /// semantics unproven; ROMFALL reads leader, plural, adjective…).
    pub names: Vec<String>,
    /// Plural name from the block's fixed slot @24 ("West Romans") — the
    /// name macro events match civs by.
    pub plural: String,
    /// Unit count at boot (measured, not yet a maintained roster).
    pub unit_count: usize,
    /// The city style of a generated game with tribes ([`tribes`]); `None` otherwise.
    pub style: Option<u8>,
}

/// Engine-side unit: the proven 40-B record fields, keyed by stable data
/// (coordinates + type + owner) rather than the per-save re-assigned id.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Unit {
    pub type_id: u8,
    pub owner: u8,
    pub x: u16,
    pub y: u16,
    pub is_leader: bool,
    /// Movement left this turn, in thirds of a point (T1-3). 0 until the
    /// first `start_turn` (movement rates come from Rules).
    pub moves_left: u32,
    /// Veteran (record attr bit 0x2000), damage taken (HP lost, HP = Rules
    /// `h`·10) and orders (0xff none, 2 fortified) — evidence §T1-6 combat.
    pub veteran: bool,
    pub damage: u8,
    pub orders: u8,
    /// Position in its tile's stack list (from the save's +0x1a/+0x1c
    /// links; 0 = head). Defender ties go to the highest position. A unit
    /// entering a tile goes to the head of its stack, a ship with its cargo
    /// behind it (`transport`, #563; native `0x569856`).
    pub stack_pos: u16,
    /// Turns of terrain work done on the current job, record +0x0f
    /// (`terrain_work`, `0x4a2560`). Not part of round checksums.
    pub work: u8,
    /// The unit tried to move this turn: record flag `0x40`, set by the move
    /// routine (`0x54c69b`, every direction but Skip Turn) and cleared by
    /// the owner's turn-start upkeep (`0x471cdf`, [`crate::upkeep`]). Not
    /// part of round checksums.
    pub moved: bool,
    /// The unit paradropped this turn: record flag `0x10`, set by the
    /// paradrop executor (`0x4a9014`) and cleared with [`Self::moved`] by
    /// the owner's turn-start upkeep (`0x471cdf`); it bars a second drop
    /// (`airdrop`, #564). Not part of round checksums.
    pub paradropped: bool,
    /// The unit is automated: record flag `0x8000` of word `+6`, set by the Automate
    /// Settler command ([`crate::automate`], `0x549c81`) and tested by the human's unit
    /// loop `0x473127`, which then runs the unit AI for it. Not in the checksum.
    pub automated: bool,
    /// Go To destination, record +0x14/+0x16 (`goto`, #562); `None` when the
    /// record holds -1. Not part of round checksums.
    pub goto: Option<(u16, u16)>,
    /// The carrying ship of sentried cargo: record +0x14 while the orders
    /// are 3 (`transport`, #563). `None` when the word holds -1. Not part of
    /// round checksums.
    pub carrier: Option<u16>,
    /// Home city index (record u8@18, a word in ToTPP's files; none = [`NO_HOME`]). Supported settlers eat
    /// from their home city (evidence §T1-4 growth replay).
    pub home: u16,
    /// Transient unit identity (record u32@30); 0 = a deleted slot.
    pub id: u32,
}

/// Engine-side city: identity, coordinates and the proven economics
/// fields (§T1-4). `size` is the record's u8@11.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct City {
    pub map_id: u16,
    pub name: String,
    pub x: u16,
    pub y: u16,
    pub size: u16,
    pub owner: u16,
    pub city_id: u32,
    /// Ownership-history byte +12; capture records the previous owner here.
    pub original_owner: u8,
    /// Saved city knowledge mask +14 and per-civ remembered sizes +15..23.
    pub known_to: u8,
    pub known_sizes: [u8; 8],
    /// Gross food/shields/trade (the City Status report's columns).
    pub gross_food: u8,
    pub gross_shields: u8,
    pub gross_trade: u16,
    /// Net science/taxes after the rate split and improvements.
    pub net_science: u16,
    pub net_taxes: u16,
    /// City record bytes @84/@85.
    pub happy: u8,
    pub unhappy: u8,
    /// Sixteen two-bit specialist slots (record u32@24).
    pub specialists: u32,
    /// Cached trade after corruption, before routes (record i16@32).
    pub route_trade: i16,
    pub route_count: i8,
    pub route_commodities: [i8; 3],
    pub route_partners: [i16; 3],
    /// Commodities the city supplies and demands (record @61..63 / @64..66,
    /// refreshed natively by `0x430232`, not ported; zeros for founded
    /// cities). Not part of the checksum. See [`crate::trade_route`].
    pub route_supply: [i8; 3],
    pub route_demand: [i8; 3],
    /// Raw food/shield box words (record +28/+30). Native food arithmetic
    /// interprets its word as signed i16, including next-turn starvation debt.
    pub food_box: u16,
    pub shield_box: u16,
    /// Worked tiles (record u32@50; bit k = radius tile k, bit 20 = centre).
    pub worked: u32,
    /// Improvements bitfield (record @54; bit n = improvement n).
    pub buildings: [u8; 5],
    /// City flags (record u32@6; `0x2` = celebrating, `0x1` = disorder:
    /// the production step adds nothing).
    pub flags: u32,
    /// Build item (record i8@59): unit type ≥ 0, improvement `-v` < 0.
    pub building: i8,
}

impl City {
    /// The city has improvement `n` (`0x43002e`).
    pub fn has_building(&self, n: usize) -> bool {
        self.buildings
            .get(n >> 3)
            .is_some_and(|b| b >> (n & 7) & 1 != 0)
    }
}

/// Terrain grid state: the decoded surface map block in stored order,
/// with logical→stored access via the proven diamond mapping.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MapState {
    pub stored_w: usize,
    pub stored_h: usize,
    /// One entry per stored tile: terrain id (`& 0x0F`, tile byte +0).
    pub terrain: Vec<u8>,
    /// Tile byte +3, used by the original connection routine.
    pub landmass: Vec<u8>,
    /// Original per-landmass word +4, used for sea-arrival admission.
    pub landmass_values: Vec<i16>,
    /// Original per-landmass word +0 (table `0x61bca8`), the landmass's land tiles as the game
    /// last counted them: a game keeps the saved numbers (scenario games carry zeros for some
    /// landmasses). Empty when the map has no table: then [`WorldState::landmass_tiles`]
    /// counts the live map.
    pub landmass_sizes: Vec<i16>,
    /// Original per-landmass word +2: the plains and grassland counted when the map was made
    /// ([`crate::fertility::map_fertility`]); terrain changed later leaves it alone. Empty when
    /// the map has no table: then the live map is counted.
    pub fertile_land: Vec<i16>,
    pub site_bits: Vec<u8>,
    pub fertility: Vec<u8>,
    pub special: Vec<bool>,
    pub river: Vec<bool>,
    pub road: Vec<bool>,
    pub rail: Vec<bool>,
    /// Tile byte +1, raw: `0x01` unit, `0x02` city, `0x04` irrigation,
    /// `0x08` mine (`0x0C` farmland), `0x10` road, `0x20` railroad, `0x80`
    /// pollution (as the tile-yield code `0x4c22a7` tests it).
    pub improvements: Vec<u8>,
    /// Per-civ visibility bits (tile byte +4; bit c = civ c has seen the
    /// tile). The player interface reveals tiles around units and cities
    /// (decision 0003; the original's reveal rules are not decoded).
    pub visible: Vec<u8>,
    /// Seven surface arrays in civ 1..7 order, from the map 7-byte block.
    pub known_improvements: [Vec<u8>; 7],
    /// Tile owner nibble (tile byte +5 `>> 4`; `0xF` = none). Any unit
    /// entering a tile makes its civ the owner, and the tile stays owned
    /// after the unit leaves (oracle, evidence §RG-2 goody huts).
    pub owner: Vec<u8>,
    /// The map's resource seed (header `raw[4]`); huts derive from it.
    pub resource_seed: u16,
    /// Huts on this map. The original keeps a per-map enable bit at RAM
    /// `0x5f5ed6` whose save location is not found yet; the engine
    /// assumes enabled.
    pub huts_enabled: bool,
    /// The seeds of the maps after the first ([`several_maps`]).
    pub other_seeds: Vec<u16>,
}

impl MapState {
    /// A goody hut stands on (x, y): land, unowned, and selected by the
    /// seed hash ([`crate::placement::hut_hash`]). Taking a hut is just the
    /// tile becoming owned. Oracle: the one predicted hut in view of a
    /// pinned start paid 100 gold when entered; a predicted hut-free
    /// neighbour gave nothing (evidence §RG-2 goody huts).
    pub fn hut_at(&self, x: u16, y: u16) -> bool {
        let Some(i) = self.stored_index(x, y) else {
            return false;
        };
        self.huts_enabled
            && self.terrain[i] != crate::movement::OCEAN_TERRAIN
            && self.owner[i] == 0xF
            && crate::placement::hut_hash(
                self.seed(several_maps::map_of(y)),
                x as i32,
                several_maps::without_map(y) as i32,
            )
    }
    /// Logical (x, y) → stored index `y * stored_w + x / 2`: the game's
    /// own accessor (`0x56fff0`), with `x < 2 * stored_w`, `y < stored_h`
    /// (`0x4030f0`). Evidence §Map tile framing.
    pub fn stored_index(&self, x: u16, y: u16) -> Option<usize> {
        let (x, y) = (x as usize, y as usize);
        if x >= 2 * self.stored_w {
            return None;
        }
        if y >= self.stored_h {
            return self.index_beyond(x, y);
        }
        Some(y * self.stored_w + x / 2)
    }
    pub fn terrain_at(&self, x: u16, y: u16) -> Option<u8> {
        self.stored_index(x, y).map(|i| self.terrain[i])
    }
}

/// The turn kernel's state. Boot is a pure function of the parsed file;
/// every later transition is a pure function of (state, orders, rng).
#[derive(Debug, Clone)]
pub struct WorldState {
    pub game_over: Option<events::EventGameOver>,
    pub(crate) production_context: Option<city_production::ProductionContext>,
    pub turn: i16,
    pub year: i16,
    pub difficulty: u8,
    pub rivals: u8,
    pub seed_word: u16,
    /// Game-flags word (save @652); bit 0x10 = damage persists (T1-6).
    pub game_flags: u16,
    /// Human-players bitmask (save @687; bit n = civ n).
    pub human_mask: u8,
    pub power_order: [u8; 8],
    pub game_mode: u8,
    pub ai_state: tot_kit::SavedAiState,
    pub calendar: Option<tot_kit::CalendarSettings>,
    /// The scenario's protagonist and objective thresholds (#888), as the file stores them;
    /// `None` where there are none to read: an ordinary or generated game, a cut-short file.
    pub scenario_objectives: Option<tot_kit::ScenarioObjectives>,
    pub city_counts: [i16; 8],
    pub wonders: [i16; 28],
    /// Treasury per civ, index = owner (0 = barbarians); save i32@10 of
    /// each civ-properties block (oracle-proven, evidence §T1-7 treasury).
    pub treasury: [i32; 8],
    /// Government per civ (civ block @29; 0 anarchy, 1 despotism, …).
    pub governments: [u8; 8],
    /// Science and tax rates in tenths (civ block @27/@28).
    pub science_rates: [u8; 8],
    pub tax_rates: [u8; 8],
    pub diplomacy: [[u32; 8]; 8],
    pub research: [tot_kit::ResearchState; 8],
    /// Unspent wonder-granted advances awaiting player research choices.
    /// This is engine interaction state, not a new save-format field.
    pub free_research: [u8; 8],
    pub research_settings: tot_kit::ResearchSettings,
    /// Known advances per civ (civ block @96 bitfield).
    pub techs: [tot_kit::KnownAdvances; 8],
    pub civs: Vec<Civ>,
    pub units: units::Units,
    pub(crate) next_unit_id: u32,
    pub cities: Vec<City>,
    pub(crate) next_city_id: u32,
    pub map: MapState,
    pub rng: Lcg64,
    /// Combat's generator: the original's MSVC CRT `rand()`, which it seeds
    /// from the wall clock at startup (`srand(time())`, VA 0x598423) — so a
    /// save does not determine combat, and the engine seeds it from
    /// `rng_seed`.
    pub combat_rng: combat::CrtRand,
    rng_seed: u64,
    /// The state of the original's unit AI ([`native_ai`]); none until a civ of the policy
    /// `original-units-1` runs its units.
    pub native_ai: Option<Box<native_ai::NativeAi>>,
    /// Settings of ours for civs of the policy `character-1` ([`character`]); empty in every other game.
    pub(crate) cast: character::Cast,
    /// The automated units of people ([`native_ai`]'s `automated`), where a session has asked for their work.
    pub(crate) automation: native_ai::automated::Automation,
    /// The barbarians' turn, where a session has asked for it.
    pub(crate) barbarians: barbarian_turn::Barbarians,
    /// What happened to cities since the scenario's events were last asked.
    pub(crate) city_news: Vec<events::CityNews>,
    /// The states of advance groups that a scenario has changed (EnableTechnology), by leader number
    /// and group; all others are the rules' (`@LEADERS2`).
    pub(crate) tech_groups: std::collections::BTreeMap<(usize, usize), u8>,
    /// Pollution and global warming counters ([`pollution`]).
    pub warming: pollution::Warming,
    /// Civs whose turn-start order pass ran this round (bit n = civ n;
    /// `unit_orders`). Cleared when the round closes, so it is always 0 at
    /// round checksums and is not part of them.
    pub(crate) turn_begun: u8,
    /// Who is asked "Continue moving unit?" and the walk that waits for the answer
    /// ([`goto`]); not part of the checksum, no round closes over a question.
    pub(crate) long_moves: goto::LongMoves,
    /// Units keep off terrain the rules close ([`human::Command::CloseTerrain`]); not part of the checksum.
    pub(crate) terrain_closed: bool,
    /// The corrections this game has asked for ([`WorldState::corrected`]); not part of the checksum.
    pub(crate) corrections: u64,
    /// The barbarians' units on each landmass as their cities last left them ([`barbarian_limit`]). Not part of the checksum:
    /// it follows from what was played.
    pub(crate) barbarians_ashore: Option<Box<[u16; 256]>>,
    /// The units that MOVEUNIT has sent and that are still under way, by slot and own number. Not part of the checksum:
    /// it follows from the events, and where the units stand is.
    pub(crate) sent: Vec<(usize, u32)>,
    /// Units whose Go To has come to an empty foreign city, by slot and own number, with the city: they take it as soon as the
    /// walk is over ([`goto::TAKES_TOWNS`]). Never kept between two orders.
    pub(crate) at_gates: Vec<(usize, u32, usize)>,
    /// Parts of the person's spaceship that wait to become a kind ([`spaceship`]), by their group, the oldest first.
    pub(crate) ship_parts_owed: Vec<u8>,
    /// Submarines that a civ has come upon, by their own number, with the tile and the civs' bits: seen until they move
    /// ([`submarines`]). Not part of the checksum: it follows from what was played.
    pub(crate) found_submarines: Vec<(u32, (u16, u16), u8)>,
    /// What has happened to spaceships and has not been told; not part of the checksum.
    pub(crate) ship_news: Vec<spaceship::News>,
    /// What a client shows of the battles, if one asked; not part of the checksum.
    pub(crate) fight_notes: Option<fights::Notes>,
    /// How many cities each leader has named, from the save; only a game with `city_lists` goes on counting.
    pub(crate) name_counters: [u8; 21],
    /// The lists new cities are named from ([`human::Command::CityNames`]); not part of the checksum, as names are not.
    pub(crate) city_lists: Option<std::sync::Arc<city_names::CityNames>>,
    /// What the file has on its other maps, until a game asks for it ([`several_maps`]); not part of the checksum.
    pub(crate) elsewhere: Option<std::sync::Arc<several_maps::Elsewhere>>,
    /// The transporters of a game on all maps ([`crossing`]); those built and lost show on the tiles, and in the checksum.
    pub(crate) transporters: Vec<map_transporter::Transporter>,
    /// By slot, a person's units under a Go To to another map ([`journey`]).
    pub(crate) journeys: std::collections::BTreeMap<usize, journey::Journey>,
    /// By slot, the map and the kind (`<< 4`) of the transporter a unit began last (`+0x26`).
    pub(crate) to_build: std::collections::BTreeMap<usize, u8>,
    /// By unit type and field of `@UNITS_ADVANCED`, the links that events have changed
    /// ([`WorldState::links_of`]); empty in every game on one map.
    pub(crate) ways: std::collections::BTreeMap<(u8, u8), u16>,
    /// The scenario's own scripts, where the game has asked for them ([`scripts`]); not part of the checksum.
    pub(crate) scripts: scripts::Scripts,
}

/// Boot a world from a parsed scenario/save. `rng_seed` seeds the kernel's
/// generator — deliberately independent of the file's replay-seed word
/// (that word is the original game's combat/event seed, whose generator is
/// unidentified; T1-6).
///
/// The engine plays map 0 only. In multi-map files (Midgard, #331) the units
/// and cities on the other maps boot as dead slots (`id`/`city_id` 0), so
/// every record index stays valid and nothing lands on map 0 by mistake.
pub fn boot(sav: &SaveFile, rng_seed: u64) -> WorldState {
    let first = (sav.maps.first()).expect("decodable saves carry at least the surface map block");
    let civs = sav
        .civ_names
        .iter()
        .enumerate()
        .map(|(i, names)| Civ {
            id: i as u8 + 1,
            names: names.strings.clone(),
            plural: names.plural.clone(),
            unit_count: sav
                .units
                .iter()
                .filter(|u| u.owner() & 0x0F == i as u8 + 1 && u.map_id() == 0)
                .count(),
            style: None,
        })
        .collect();
    WorldState {
        game_over: None,
        production_context: None,
        turn: sav.turn,
        year: sav.year,
        difficulty: sav.difficulty,
        rivals: sav.rivals,
        seed_word: sav.seed_word,
        game_flags: sav.game_flags,
        human_mask: sav.human_mask,
        power_order: sav.power_order,
        game_mode: sav.game_mode,
        ai_state: sav.ai_state.clone(),
        calendar: sav.calendar,
        scenario_objectives: sav.objectives,
        city_counts: sav.city_counts,
        wonders: sav.wonders,
        treasury: sav.treasury,
        governments: sav.governments,
        science_rates: sav.science_rates,
        tax_rates: sav.tax_rates,
        diplomacy: sav.diplomacy,
        research: sav.research,
        free_research: [0; 8],
        research_settings: tot_kit::ResearchSettings {
            flags: loaded_flags(sav.research_settings.flags),
            ..sav.research_settings
        },
        techs: sav.techs,
        civs,
        units: units_from(sav).into(),
        next_unit_id: sav
            .units
            .iter()
            .map(UnitRecord::id)
            .max()
            .unwrap_or(0)
            .wrapping_add(1),
        cities: sav
            .cities
            .iter()
            .map(|r| {
                let mut c = city_from(r);
                // The engine plays map 0 only (#331): cities on the other
                // maps become dead slots, keeping record indices (homes,
                // routes, wonders) stable.
                if c.map_id != 0 {
                    c.city_id = 0;
                }
                c
            })
            .collect(),
        next_city_id: sav
            .cities
            .iter()
            .map(|c| c.city_id())
            .max()
            .unwrap_or(0)
            .wrapping_add(1),
        map: map_from(sav, first),
        rng: Lcg64::new(rng_seed as u32),
        combat_rng: combat::CrtRand::new(rng_seed as u32),
        rng_seed,
        native_ai: None,
        cast: Default::default(),
        automation: Default::default(),
        barbarians: Default::default(),
        city_news: Vec::new(),
        tech_groups: Default::default(),
        warming: pollution::Warming::load(&sav.warming, sav.maps.len()),
        turn_begun: 0,
        long_moves: Default::default(),
        terrain_closed: false,
        corrections: 0,
        barbarians_ashore: None,
        sent: Vec::new(),
        at_gates: Vec::new(),
        ship_parts_owed: Vec::new(),
        found_submarines: Vec::new(),
        ship_news: Vec::new(),
        fight_notes: None,
        name_counters: sav.name_counters,
        city_lists: None,
        elsewhere: several_maps::Elsewhere::of(sav),
        transporters: Vec::new(),
        ways: Default::default(),
        to_build: Default::default(),
        journeys: Default::default(),
        scripts: scripts::Scripts::default(),
    }
}

/// One map of the file.
fn map_from(sav: &SaveFile, m: &tot_kit::sav::MapBlock) -> MapState {
    let surface = sav.map_header.surface();
    let mut terrain = Vec::with_capacity(surface);
    let mut special = Vec::with_capacity(surface);
    let mut river = Vec::with_capacity(surface);
    let mut road = Vec::with_capacity(surface);
    let mut rail = Vec::with_capacity(surface);
    let mut owner = Vec::with_capacity(surface);
    let mut improvements = Vec::with_capacity(surface);
    let mut visible = Vec::with_capacity(surface);
    for t in 0..surface {
        owner.push(m.owner(t).unwrap_or(0xF));
        terrain.push(m.terrain(t));
        special.push(m.is_special(t));
        river.push(m.is_river(t));
        road.push(m.has_road(t));
        improvements.push(m.improvements(t));
        visible.push(m.visible_to(t));
        rail.push(m.has_rail(t));
    }
    MapState {
        stored_w: sav.map_header.stored_w(),
        stored_h: sav.map_header.stored_h(),
        terrain,
        landmass: (0..surface).map(|t| m.landmass(t)).collect(),
        landmass_values: sav
            .landmass_table
            .as_chunks::<40>()
            .0
            .iter()
            .map(|e| i16::from_le_bytes([e[4], e[5]]))
            .collect(),
        landmass_sizes: sav
            .landmass_table
            .as_chunks::<40>()
            .0
            .iter()
            .map(|e| i16::from_le_bytes([e[0], e[1]]))
            .collect(),
        fertile_land: sav
            .landmass_table
            .as_chunks::<40>()
            .0
            .iter()
            .map(|e| i16::from_le_bytes([e[2], e[3]]))
            .collect(),
        site_bits: (0..surface).map(|t| m.site_bits(t)).collect(),
        fertility: (0..surface).map(|t| m.fertility(t)).collect(),
        special,
        river,
        road,
        rail,
        improvements,
        visible,
        known_improvements: std::array::from_fn(|c| {
            m.visibility[c * surface..(c + 1) * surface].to_vec()
        }),
        owner,
        resource_seed: sav.map_header.raw[4] as u16,
        huts_enabled: true,
        other_seeds: Vec::new(),
    }
}

/// Map records to engine units and number each tile stack by walking the
/// save's links from every head (prev = −1). Link values are unit
/// indices (= record indices since the 2026-11-03 framing fix).
fn units_from(sav: &SaveFile) -> Vec<Unit> {
    let recs = &sav.units;
    let mut units: Vec<Unit> = recs.iter().map(unit_from).collect();
    // ToTPP's files have a word for the home; only there can a city's number be beyond a byte.
    if sav.version == 0x33 {
        for (unit, r) in units.iter_mut().zip(recs) {
            unit.home = u16::from_le_bytes([r.raw[18], r.raw[19]]);
        }
    }
    for (i, r) in recs.iter().enumerate() {
        if r.stack_prev() >= 0 {
            continue;
        }
        let (mut cur, mut pos) = (i, 0u16);
        loop {
            units[cur].stack_pos = pos;
            let next = recs[cur].stack_next();
            if next < 0 || next as usize >= recs.len() || pos == u16::MAX {
                break;
            }
            cur = next as usize;
            pos += 1;
        }
    }
    units
}

fn goto_target(r: &UnitRecord) -> Option<(u16, u16)> {
    let x = i16::from_le_bytes([r.raw[20], r.raw[21]]);
    let y = i16::from_le_bytes([r.raw[22], r.raw[23]]);
    (x >= 0 && y >= 0).then_some((x as u16, y as u16))
}

/// Record +0x14 of a sentried unit names its carrying ship (#563).
fn carrier_word(r: &UnitRecord) -> Option<u16> {
    let word = i16::from_le_bytes([r.raw[20], r.raw[21]]);
    (r.orders() == crate::unit_orders::SENTRY && word >= 0).then_some(word as u16)
}

/// No home city: 255 in the original's record of a unit, -1 in ToTPP's word at that place (*static*, `0x1000d5d0`).
pub const NO_HOME: u16 = 0xffff;

/// The home city of an original record's byte.
pub fn home_of_byte(home: u8) -> u16 {
    match home {
        0xff => NO_HOME,
        home => home.into(),
    }
}

fn unit_from(r: &UnitRecord) -> Unit {
    // Units on maps other than 0 are dead slots in this map-0 engine (#331).
    let id = if r.map_id() == 0 { r.id() } else { 0 };
    Unit {
        type_id: r.type_id(),
        owner: r.owner() & 0x0F,
        x: r.x(),
        y: r.y(),
        is_leader: r.is_leader(),
        moves_left: 0,
        veteran: r.is_veteran(),
        damage: r.damage(),
        orders: r.orders(),
        stack_pos: 0,
        // Settler work done on the current job, record +0x0f (`terrain_work`).
        work: r.raw[15],
        moved: r.attr() & crate::upkeep::MOVED != 0,
        paradropped: r.attr() & crate::airdrop::PARADROPPED != 0,
        automated: r.attr() & crate::automate::AUTOMATED != 0,
        goto: goto_target(r),
        carrier: carrier_word(r),
        home: home_of_byte(r.home()),
        id,
    }
}

fn city_from(r: &CityRecord) -> City {
    City {
        map_id: r.map_id(),
        name: r.name(),
        x: r.x(),
        y: r.y(),
        size: r.size(),
        owner: r.owner(),
        city_id: r.city_id(),
        original_owner: r.original_owner(),
        known_to: r.raw[14],
        known_sizes: r.raw[15..23].try_into().unwrap(),
        gross_food: r.gross_food(),
        gross_shields: r.gross_shields(),
        gross_trade: r.gross_trade(),
        net_science: r.net_science(),
        net_taxes: r.net_taxes(),
        happy: r.raw[84],
        unhappy: r.raw[85],
        specialists: r.specialists(),
        route_trade: r.route_trade(),
        route_count: r.route_count(),
        route_commodities: r.route_commodities(),
        route_partners: r.route_partners(),
        route_supply: r.route_supply(),
        route_demand: r.route_demand(),
        food_box: r.food_box(),
        shield_box: r.shield_box(),
        worked: r.worked(),
        buildings: r.buildings(),
        flags: r.flags(),
        building: r.build_item(),
    }
}

/// The game flags word (file @660) as the original's loader leaves it
/// (`0x4615b4..0x46164a`): a file marked 0x40 (a scenario not yet started,
/// e.g. AE 1200 BC's `.scn`) or 0x80 runs as a scenario (0x80); 0x40 also
/// clears 0x10; 0x40 never survives the load. The same 0x40 branch clears
/// RAM `0x60763a` bit 15 and byte `0x607657`, which the engine does not
/// model.
pub fn loaded_flags(flags: u16) -> u16 {
    let mut f = flags;
    if f & 0xc0 != 0 {
        f |= 0x80;
    }
    if f & 0x40 != 0 {
        f &= !0x10;
    }
    f & !0x40
}

/// What one kernel tick did (skeleton: turn sequencing only — per-phase
/// simulation reports grow in T1-3..T1-7).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TurnReport {
    pub turn: i16,
    pub year: i16,
    pub rng_draws: u64,
}

impl WorldState {
    /// The name events use for `owner`: the civ's plural; owner 0 is
    /// "Barbarians" (an engine label — no name block exists for it, and
    /// FallRome's events only ever match barbarians via ANYBODY).
    pub fn civ_name(&self, owner: u8) -> String {
        if owner == 0 {
            return "Barbarians".into();
        }
        self.civs
            .iter()
            .find(|c| c.id == owner)
            .map(|c| c.plural.clone())
            .unwrap_or_default()
    }

    /// Advance the turn and apply the original calendar when its settings
    /// are decoded. Files without a located calendar retain their year.
    pub fn advance_turn(&mut self) -> TurnReport {
        self.turn = self.turn.wrapping_add(1);
        if let Some(settings) = self.calendar {
            self.year = calendar::year(
                self.turn,
                self.difficulty,
                self.research_settings.flags,
                settings,
            ) as i16;
        }
        TurnReport {
            turn: self.turn,
            year: self.year,
            rng_draws: self.rng.draws(),
        }
    }

    /// Reproducibility anchor: FNV-1a over the canonical field order —
    /// settings, wonders, civs, map bytes, units, cities, turn/year and
    /// the RNG seed (NOT the RNG state: the checksum pins *game* state;
    /// draw-sequence reproducibility is tested separately).
    pub fn checksum(&self) -> u64 {
        let mut h: u64 = 0xcbf2_9ce4_8422_2325;
        let mix = |h: &mut u64, bytes: &[u8]| {
            for &b in bytes {
                *h ^= b as u64;
                *h = h.wrapping_mul(0x0000_0100_0000_01b3);
            }
        };
        let mut buf = String::new();
        // Preserve existing non-terminal replay fingerprints. A terminal
        // outcome adds an explicit domain and both outcome fields.
        if let Some(over) = self.game_over {
            mix(&mut h, b"event-game-over|");
            mix(&mut h, &over.turn.to_le_bytes());
            mix(&mut h, &[u8::from(over.endscreens)]);
        }
        // Only a world whose pollution counters were used has them in its fingerprint.
        if self.warming.is_used() {
            self.warming
                .maps
                .iter()
                .chain([&self.warming.live])
                .for_each(|c| {
                    let _ = write!(
                        buf,
                        "warming|{}|{}|{}|{}|",
                        c.pressure, c.warmed, c.tally, c.polluted
                    );
                });
        }
        let _ = write!(
            buf,
            "v2|turn|{}|year|{}|diff|{}|riv|{}|seed|{}|rngseed|{}|flags|{}|human|{}",
            self.turn,
            self.year,
            self.difficulty,
            self.rivals,
            self.seed_word,
            self.rng_seed,
            self.game_flags,
            self.human_mask
        );
        if let Some(c) = self.production_context {
            let _ = write!(
                buf,
                "|production-context|{}|{}|{}|{}|{}",
                c.civ, c.city, c.city_id, c.initial_item, c.initial_shields
            );
        }
        mix(&mut h, buf.as_bytes());
        buf.clear();
        for w in self.wonders {
            let _ = write!(buf, "{w},");
        }
        mix(&mut h, &self.governments);
        mix(&mut h, &self.science_rates);
        mix(&mut h, &self.tax_rates);
        for row in self.diplomacy {
            for flags in row {
                mix(&mut h, &flags.to_le_bytes());
            }
        }
        if self.has_ships() {
            let _ = write!(
                buf,
                "ships|{:?}|{:?}|",
                self.ai_state.ships, self.ship_parts_owed
            );
            mix(&mut h, buf.as_bytes());
            buf.clear();
        }
        for (map, own) in self.scripts.resources().iter().enumerate() {
            if let Some(own) = own {
                mix(&mut h, b"resources|");
                mix(&mut h, &[map as u8]);
                mix(&mut h, own);
            }
        }
        let settings = self.research_settings;
        mix(&mut h, &settings.flags.to_le_bytes());
        mix(&mut h, &settings.advance_count.to_le_bytes());
        mix(&mut h, &[settings.reference_civ]);
        match settings.scenario {
            Some((p, s)) => {
                mix(&mut h, &[1]);
                mix(&mut h, &p.to_le_bytes());
                mix(&mut h, &s.to_le_bytes());
            }
            None => mix(&mut h, &[0]),
        }
        for r in &self.research {
            mix(&mut h, &r.progress.to_le_bytes());
            mix(&mut h, &r.target.to_le_bytes());
            mix(&mut h, &[r.acquired, r.future, r.adjustment]);
        }
        for t in &self.techs {
            // The original's hundred, as ever, and more only where somebody knows more.
            mix(&mut h, &t[..13]);
            if t[13..] != [0; 19] {
                mix(&mut h, b"advances|");
                mix(&mut h, &t[13..]);
            }
        }
        mix(&mut h, &self.power_order);
        mix(&mut h, &self.next_unit_id.to_le_bytes());
        mix(&mut h, &self.next_city_id.to_le_bytes());
        mix(&mut h, &[self.game_mode, self.ai_state.power_reference]);
        mix(&mut h, &self.ai_state.power_ranks);
        mix(&mut h, &[self.ai_state.alive_mask]);
        if let Some(flags) = self.ai_state.scenario_flags {
            mix(&mut h, &[1]);
            mix(&mut h, &flags.to_le_bytes());
        } else {
            mix(&mut h, &[0]);
        }
        if let Some(calendar) = self.calendar {
            mix(&mut h, &[1]);
            // `maximum_turns` stays out, so that old fingerprints hold: nothing in play changes
            // it, and a scenario session is bound to its file's bytes. So does
            // `scenario_objectives`.
            for value in [
                calendar.launch_turn,
                calendar.increment,
                calendar.start_year,
            ] {
                mix(&mut h, &value.to_le_bytes());
            }
        } else {
            mix(&mut h, &[0]);
        }
        // Nothing for a game no scenario has changed, so that old fingerprints hold.
        if !self.to_build.is_empty() {
            for (&unit, &aim) in &self.to_build {
                mix(&mut h, &[b't', unit as u8, (unit >> 8) as u8, aim]);
            }
            for site in &self.transporters {
                mix(
                    &mut h,
                    &[site.ends[0].2 as u8, site.ends[1].2 as u8, site.tag as u8],
                );
            }
        }
        for (&(kind, field), &links) in &self.ways {
            mix(
                &mut h,
                &[b'w', kind, field, links as u8, (links >> 8) as u8],
            );
        }
        for (&(leader, group), &state) in &self.tech_groups {
            mix(&mut h, &[leader as u8, group as u8, state]);
        }
        for civ in 0..8 {
            mix(&mut h, &self.ai_state.leader_ids[civ].to_le_bytes());
            mix(&mut h, &self.ai_state.population[civ].to_le_bytes());
            mix(&mut h, &self.ai_state.civ_flags[civ].to_le_bytes());
            mix(&mut h, &[self.ai_state.reputation[civ]]);
            mix(&mut h, &self.ai_state.attitudes[civ]);
            mix(&mut h, &self.ai_state.city_landmasses[civ]);
            mix(&mut h, &self.ai_state.landmass_flags[civ]);
        }
        mix(&mut h, &self.free_research);
        for count in self.city_counts {
            mix(&mut h, &count.to_le_bytes());
        }
        mix(&mut h, &self.map.improvements);
        mix(&mut h, &self.map.visible);
        for t in self.treasury {
            let _ = write!(buf, "${t},");
        }
        mix(&mut h, buf.as_bytes());
        for c in &self.civs {
            buf.clear();
            let _ = write!(buf, "civ|{}|{}|{}|", c.id, c.names.join("\x1f"), c.plural);
            mix(&mut h, buf.as_bytes());
            mix(&mut h, &c.unit_count.to_le_bytes());
            // Only games with tribes have a style: other fingerprints are unchanged.
            if let Some(style) = c.style {
                mix(&mut h, b"style");
                mix(&mut h, &[style]);
            }
        }
        mix(&mut h, &self.map.stored_w.to_le_bytes());
        mix(&mut h, &self.map.stored_h.to_le_bytes());
        mix(&mut h, &self.map.resource_seed.to_le_bytes());
        mix(&mut h, &self.map.landmass);
        for value in &self.map.landmass_values {
            mix(&mut h, &value.to_le_bytes());
        }
        for cache in &self.map.known_improvements {
            mix(&mut h, cache);
        }
        mix(&mut h, &self.map.site_bits);
        mix(&mut h, &self.map.fertility);
        for t in 0..self.map.terrain.len() {
            let flags = (self.map.special[t] as u8)
                | ((self.map.river[t] as u8) << 1)
                | ((self.map.road[t] as u8) << 2)
                | ((self.map.rail[t] as u8) << 3);
            mix(&mut h, &[self.map.terrain[t], flags, self.map.owner[t]]);
        }
        for u in &self.units {
            buf.clear();
            let _ = write!(
                buf,
                "u|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|",
                u.type_id,
                u.owner,
                u.x,
                u.y,
                u.is_leader as u8,
                u.moves_left,
                u.veteran as u8,
                u.damage,
                u.orders,
                u.stack_pos,
                // One byte, as in the original; a home beyond it (ToTPP's many cities) is mixed whole below.
                u.home as u8,
                u.id
            );
            mix(&mut h, buf.as_bytes());
            if u.home >= 255 && u.home != NO_HOME {
                mix(&mut h, &u.home.to_le_bytes());
            }
        }
        for c in &self.cities {
            mix(&mut h, &c.map_id.to_le_bytes());
            mix(&mut h, &[c.original_owner, c.known_to]);
            mix(&mut h, &c.known_sizes);
            mix(&mut h, &[c.happy, c.unhappy]);
            buf.clear();
            let _ = write!(
                buf,
                "city|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|",
                c.name,
                c.x,
                c.y,
                c.size,
                c.owner,
                c.city_id,
                c.gross_food,
                c.gross_shields,
                c.gross_trade,
                c.net_science,
                c.net_taxes,
                c.food_box,
                c.shield_box
            );
            mix(&mut h, buf.as_bytes());
            mix(&mut h, &c.worked.to_le_bytes());
            mix(&mut h, &c.specialists.to_le_bytes());
            mix(&mut h, &c.route_trade.to_le_bytes());
            mix(&mut h, &[c.route_count as u8]);
            mix(&mut h, &c.route_commodities.map(|v| v as u8));
            for partner in c.route_partners {
                mix(&mut h, &partner.to_le_bytes());
            }
            mix(&mut h, &c.buildings);
            mix(&mut h, &c.flags.to_le_bytes());
            mix(&mut h, &[c.building as u8]);
        }
        // Only games with the original's unit AI have the block: other fingerprints are unchanged.
        if let Some(ai) = &self.native_ai {
            mix(&mut h, b"native-ai|");
            mix(&mut h, &ai.digest(self));
        }
        if let Some(cast) = self.cast.digest() {
            mix(&mut h, b"characters|");
            mix(&mut h, cast.as_bytes());
        }
        if let Some(automation) = self.automation_digest() {
            mix(&mut h, b"automation|");
            mix(&mut h, &automation);
        }
        h
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn synthetic_sav() -> tot_kit::SaveFile {
        // reuse tot-kit's own synthetic fixture logic minimally: build a
        // small decodable file via the crate's test helpers is not public,
        // so boot from a hand-built SaveFile via parse of the same bytes
        // is overkill here — instead construct via parse on fixture bytes
        // produced by the same recipe (kept in sync by the boot test in
        // totctl). Here: a tiny hand-built state suffices for kernel laws.
        crate::tests_support::synthetic_save()
    }

    #[test]
    fn boot_is_pure_and_checksum_reproducible() {
        let sav = synthetic_sav();
        let a = boot(&sav, 1);
        let b = boot(&sav, 1);
        assert_eq!(a.checksum(), b.checksum());
        // different rng seed changes the checksum (it is part of state)
        let c = boot(&sav, 2);
        assert_ne!(a.checksum(), c.checksum());
    }

    #[test]
    fn turn_kernel_is_deterministic_given_seed() {
        let sav = synthetic_sav();
        let mut a = boot(&sav, 7);
        let mut b = boot(&sav, 7);
        for _ in 0..10 {
            assert_eq!(a.advance_turn(), b.advance_turn());
        }
        assert_eq!(a.checksum(), b.checksum());
        assert_eq!(a.turn, sav.turn + 10);
    }

    #[test]
    fn civ_unit_counts_match_owner_bytes() {
        let sav = synthetic_sav();
        let w = boot(&sav, 1);
        let total: usize = w.civs.iter().map(|c| c.unit_count).sum();
        let owned = w
            .units
            .iter()
            .filter(|u| (1..=7).contains(&u.owner))
            .count();
        assert_eq!(total, owned);
        assert_eq!(w.units.len(), sav.units.len());
        assert_eq!(w.cities.len(), sav.cities.len());
    }

    /// Reviewer finding #63: every modelled gameplay field reaches the
    /// fingerprint (mutate one field at a time, the checksum must move).
    #[test]
    fn checksum_covers_every_modelled_field() {
        let w = boot(&synthetic_sav(), 1);
        let base = w.checksum();
        type Mutation = fn(&mut WorldState);
        let muts: &[(&str, Mutation)] = &[
            ("game_flags", |w| w.game_flags ^= 1),
            ("human_mask", |w| w.human_mask ^= 1),
            ("treasury", |w| w.treasury[1] += 1),
            ("government", |w| w.governments[1] ^= 1),
            ("science rate", |w| w.science_rates[1] ^= 1),
            ("tax rate", |w| w.tax_rates[1] ^= 1),
            ("connection diplomacy", |w| w.diplomacy[1][2] ^= 8),
            ("tile landmass", |w| w.map.landmass[0] ^= 1),
            ("landmass value", |w| w.map.landmass_values[0] ^= 1),
            ("population cache", |w| w.ai_state.population[1] ^= 1),
            ("alive mask", |w| w.ai_state.alive_mask ^= 1),
            ("civ flags", |w| w.ai_state.civ_flags[1] ^= 1),
            ("reputation", |w| w.ai_state.reputation[1] ^= 1),
            ("attitude", |w| w.ai_state.attitudes[1][2] ^= 1),
            ("scenario flags", |w| w.ai_state.scenario_flags = Some(2)),
            ("city map", |w| w.cities[0].map_id ^= 1),
            ("city knowledge", |w| w.cities[0].known_to ^= 1),
            ("remembered city size", |w| w.cities[0].known_sizes[1] ^= 1),
            ("remembered improvements", |w| {
                w.map.known_improvements[0][0] ^= 1
            }),
            ("research progress", |w| w.research[1].progress ^= 1),
            ("research target", |w| w.research[1].target ^= 1),
            ("research count", |w| w.research[1].acquired ^= 1),
            ("future tech count", |w| w.research[1].future ^= 1),
            ("research adjustment", |w| w.research[1].adjustment ^= 1),
            ("research flags", |w| w.research_settings.flags ^= 1),
            ("enabled advance count", |w| {
                w.research_settings.advance_count ^= 1
            }),
            ("research reference", |w| {
                w.research_settings.reference_civ ^= 1
            }),
            ("research scenario", |w| {
                w.research_settings.scenario = Some((10, 0))
            }),
            ("specialists", |w| w.cities[0].specialists ^= 1),
            ("route trade", |w| w.cities[0].route_trade ^= 1),
            ("route count", |w| w.cities[0].route_count ^= 1),
            ("route commodity", |w| w.cities[0].route_commodities[0] ^= 1),
            ("route partner", |w| w.cities[0].route_partners[0] ^= 1),
            ("power order", |w| w.power_order[7] ^= 1),
            ("game mode", |w| w.game_mode ^= 1),
            ("leader id", |w| w.ai_state.leader_ids[1] ^= 1),
            ("landmass city count", |w| {
                w.ai_state.city_landmasses[1][2] ^= 1
            }),
            ("landmass flags", |w| w.ai_state.landmass_flags[1][2] ^= 1),
            ("power rank", |w| w.ai_state.power_ranks[1] ^= 1),
            ("power reference", |w| w.ai_state.power_reference ^= 1),
            ("calendar limit", |w| {
                w.calendar.as_mut().unwrap().launch_turn ^= 1
            }),
            ("calendar increment", |w| {
                w.calendar.as_mut().unwrap().increment ^= 1
            }),
            ("calendar start", |w| {
                w.calendar.as_mut().unwrap().start_year ^= 1
            }),
            ("calendar presence", |w| w.calendar = None),
            ("site bits", |w| w.map.site_bits[0] ^= 1),
            ("fertility", |w| w.map.fertility[0] ^= 1),
            ("free research", |w| w.free_research[1] ^= 1),
            ("tech groups", |w| {
                w.tech_groups.insert((1, 2), 0);
            }),
            ("to_build", |w| {
                w.to_build.insert(1, 2);
            }),
            ("ways", |w| {
                w.ways.insert((1, 4), 0);
            }),
            ("city count", |w| w.city_counts[1] ^= 1),
            ("city happy", |w| w.cities[0].happy ^= 1),
            ("city unhappy", |w| w.cities[0].unhappy ^= 1),
            ("techs", |w| w.techs[1][0] ^= 1),
            ("tile improvements", |w| w.map.improvements[0] ^= 4),
            ("tile visibility", |w| w.map.visible[0] ^= 2),
            ("unit id", |w| w.units[0].id ^= 1),
            ("next unit id", |w| w.next_unit_id ^= 1),
            ("next city id", |w| w.next_city_id ^= 1),
            ("original city owner", |w| w.cities[0].original_owner ^= 1),
            ("city worked", |w| w.cities[0].worked ^= 1),
            ("city buildings", |w| w.cities[0].buildings[0] ^= 1),
            ("city flags", |w| w.cities[0].flags ^= 2),
            ("city build item", |w| w.cities[0].building ^= 1),
            ("wonders", |w| w.wonders[0] = 3),
            ("civ plural", |w| w.civs[0].plural.push('x')),
            ("unit type", |w| w.units[0].type_id ^= 1),
            ("unit owner", |w| w.units[0].owner ^= 1),
            ("unit x", |w| w.units[0].x += 2),
            ("unit leader", |w| w.units[0].is_leader ^= true),
            ("unit moves", |w| w.units[0].moves_left += 1),
            ("unit veteran", |w| w.units[0].veteran ^= true),
            ("unit damage", |w| w.units[0].damage += 1),
            ("unit orders", |w| w.units[0].orders ^= 1),
            ("unit stack_pos", |w| w.units[0].stack_pos += 1),
            ("unit home", |w| w.units[0].home ^= 1),
            ("city size", |w| w.cities[0].size += 1),
            ("city owner", |w| w.cities[0].owner ^= 1),
            ("city id", |w| w.cities[0].city_id += 1),
            ("city food", |w| w.cities[0].gross_food += 1),
            ("city shields", |w| w.cities[0].gross_shields += 1),
            ("city trade", |w| w.cities[0].gross_trade += 1),
            ("city science", |w| w.cities[0].net_science += 1),
            ("city taxes", |w| w.cities[0].net_taxes += 1),
            ("city food box", |w| w.cities[0].food_box += 1),
            ("city shield box", |w| w.cities[0].shield_box += 1),
            ("terrain", |w| w.map.terrain[0] ^= 1),
            ("tile owner", |w| w.map.owner[0] ^= 1),
            ("resource seed", |w| w.map.resource_seed ^= 1),
            ("turn", |w| w.turn += 1),
        ];
        for (name, m) in muts {
            let mut c = w.clone();
            m(&mut c);
            assert_ne!(c.checksum(), base, "{name} is not fingerprinted");
        }
    }
}

/// Test fixtures shared with the doc tests (not public API).
pub mod tests_support {
    use crate::goto;
    /// The correction by which a game runs its scenario's scripts ([`crate::scripts`]).
    pub fn plays_by_scripts(world: &mut crate::WorldState) {
        world.corrections |= crate::scripts::SCRIPTS;
    }

    /// The correction by which units have their number of attacks a turn.
    pub fn limits_attacks(world: &mut crate::WorldState) {
        world.corrections |= crate::totpp::SCENARIO_ATTACKS;
    }

    /// The correction by which a game has more than a hundred advances.
    pub fn has_all_advances(world: &mut crate::WorldState) {
        world.corrections |= crate::research::MORE_ADVANCES;
    }

    /// The correction by which resources are read by sixteen grounds.
    pub fn reads_sixteen_grounds(world: &mut crate::WorldState) {
        world.corrections |= crate::several_maps::SIXTEEN_GROUNDS;
    }

    /// Small named two-seat scenario for testing SDK and client peace talks.
    pub fn synthetic_peace_save(attitude: u8) -> Vec<u8> {
        let mut bytes = synthetic_save_bytes();
        let civ_two = tot_kit::OFF_CIV_NAMES + 242 + 26;
        bytes[civ_two..civ_two + 9].copy_from_slice(b"Neighbors");
        let civ_one = tot_kit::OFF_CIV_PROPS + 3348;
        let civ_two = civ_one + 3348;
        let treaty = (1u32 | 0x2000).to_le_bytes();
        bytes[civ_one + 48..civ_one + 52].copy_from_slice(&treaty);
        bytes[civ_two + 44..civ_two + 48].copy_from_slice(&treaty);
        bytes[civ_two + 73] = attitude;
        bytes
    }

    /// A minimal decodable 0x32 file (mirrors tot-kit's unit test fixture
    /// recipe): 4×4 stored map, 2 units, 8-slot city grid.
    pub fn synthetic_save() -> tot_kit::SaveFile {
        tot_kit::parse_sav(&synthetic_save_bytes()).expect("synthetic fixture parses")
    }

    /// A save whose civ 1 has a one-move unit on a railroad that leads a Go To round in circles, and
    /// where that Go To heads: a map and a walk of `tools/goto_loop_check.py`, found by its start
    /// and goal. `standing`: the save is civ 1's open turn and the unit has that Go To already. Civ 1 has a second unit behind it, civ 2 one far away; there are no cities.
    pub fn rail_loop_save(from: (u16, u16), to: (u16, u16), standing: bool) -> Vec<u8> {
        let walk = format!("{},{} {},{} 1 0 ", from.0, from.1, to.0, to.1);
        let (mut letters, mut circle) = ("", from);
        for line in include_str!("../../../docs/evidence/goto-loop-vectors.txt").lines() {
            if let Some(map) = line.strip_prefix("map ") {
                letters = map.split(' ').nth(1).unwrap();
            } else if line.starts_with(&walk) {
                let (x, y) = line.split(' ').nth(8).unwrap().split_once(',').unwrap();
                circle = (x.parse().unwrap(), y.parse().unwrap());
                break;
            }
        }
        let base = synthetic_save_bytes();
        let mut out = base[..tot_kit::OFF_TRANSPORTERS + 172].to_vec();
        let (w, h) = (25usize, 34usize);
        let n = w * h;
        assert_eq!(letters.len(), n);
        out[698..700].copy_from_slice(&3u16.to_le_bytes());
        out[700..702].copy_from_slice(&0u16.to_le_bytes());
        if standing {
            (out[678], out[680], out[687]) = (0, 1, 0x02);
        }
        for v in [2 * w as i16, h as i16, n as i16, 1, 0, 0, 0, 0] {
            out.extend_from_slice(&v.to_le_bytes());
        }
        out.extend(std::iter::repeat_n(0u8, 7 * n));
        for c in letters.bytes() {
            let (terrain, body) = match c {
                b'o' => (10, 2),
                b'h' | b's' | b'H' => (4, 1),
                _ => (2, 1),
            };
            let laid = match c {
                b'G' | b'H' => 0x30,
                b'r' | b's' => 0x10,
                _ => 0,
            };
            // Owned tiles hold no huts, whose finds would change the walk with the seed.
            out.extend_from_slice(&[terrain, laid, 0, body, 0xff, 0x10]);
        }
        out.extend_from_slice(&[0, 0]);
        out.extend(std::iter::repeat_n(0u8, 10240));
        let land =
            |x: u16, y: u16| letters.as_bytes()[usize::from(y) * w + usize::from(x) / 2] != b'o';
        let far = (0..h as u16)
            .flat_map(|y| (0..w as u16).map(move |i| (2 * i + y % 2, y)))
            .filter(|&(x, y)| land(x, y))
            .max_by_key(|&(x, y)| {
                [from, to, circle]
                    .map(|t| x.abs_diff(t.0).min(50 - x.abs_diff(t.0)) + y.abs_diff(t.1))
                    .into_iter()
                    .min()
            })
            .unwrap();
        for (i, ((x, y), owner)) in [(from, 1u8), (from, 1), (far, 2)].into_iter().enumerate() {
            let mut r = [0u8; 40];
            r[0..2].copy_from_slice(&x.to_le_bytes());
            r[2..4].copy_from_slice(&y.to_le_bytes());
            (r[8], r[9], r[17], r[18]) = (2, owner, 0xff, 0xff);
            r[26..30].copy_from_slice(&[0xff; 4]);
            if standing && i == 0 {
                r[17] = goto::GOTO;
                r[20..22].copy_from_slice(&to.0.to_le_bytes());
                r[22..24].copy_from_slice(&to.1.to_le_bytes());
            }
            r[30..32].copy_from_slice(&(i as u16 + 1).to_le_bytes());
            out.extend_from_slice(&r);
        }
        out
    }

    /// The same map with Settlers (type 0) for civ 1's two units, the first automated already when `marked`;
    /// without its railroads and roads when not on `rails`.
    pub fn automated_save(marked: bool, rails: bool) -> Vec<u8> {
        let mut out = rail_loop_save((23, 7), (40, 32), false);
        let units = out.len() - 3 * 40;
        let tiles = units - 10240 - 2 - 6 * 850;
        for tile in out[tiles..tiles + 6 * 850].chunks_mut(6).filter(|_| !rails) {
            tile[1] = 0;
        }
        (out[units + 8], out[units + 48]) = (0, 0);
        if marked {
            out[units + 7] |= 0x80;
        }
        out
    }

    /// The same with Settlers for civ 1, which has money, Apollo built, and a spaceship of these parts, in this year.
    pub fn ship_save(parts: [i16; 6], date: i16) -> Vec<u8> {
        let mut save = automated_save(false, true);
        let block = tot_kit::OFF_CIV_PROPS + 3348;
        save[block + 10..block + 14].copy_from_slice(&20_000i32.to_le_bytes());
        save[block + 29] = 1;
        save[block + 0xafe] = u8::from(parts != [0; 6]);
        let year = |turn| crate::calendar::year(turn, save[684], 0, Default::default());
        let turn = (1..600).find(|&t| year(t) >= i32::from(date)).unwrap();
        // Turn, year, that nobody has launched, and the city of Apollo.
        let mut words = vec![(668, turn), (670, date), (672, -1), (956, 0)];
        words.extend((0..6).map(|k| (block + 0xb06 + 2 * k, parts[k])));
        for (at, value) in words {
            save[at..at + 2].copy_from_slice(&value.to_le_bytes());
        }
        save
    }

    /// The original's thirteen bytes of a civ's advances, as a world holds them.
    pub fn known(bytes: &[u8]) -> tot_kit::KnownAdvances {
        let mut known = [0; 32];
        known[..bytes.len()].copy_from_slice(bytes);
        known
    }

    /// The bytes of [`synthetic_save`].
    pub fn synthetic_save_bytes() -> Vec<u8> {
        let stored_w = 4usize;
        let stored_h = 4usize;
        let surface = stored_w * stored_h;
        let mut d = vec![0u8; tot_kit::OFF_TRANSPORTERS + 172];
        d[..8].copy_from_slice(tot_kit::MAGIC);
        d[10..12].copy_from_slice(&0x0032u16.to_le_bytes());
        d[668..670].copy_from_slice(&1i16.to_le_bytes());
        d[670..672].copy_from_slice(&(-4000i16).to_le_bytes());
        d[684] = 4;
        d[685..689].copy_from_slice(&[0xdb, 0x02, 0xdb, 0x02]);
        d[689] = 4;
        d[698..700].copy_from_slice(&2u16.to_le_bytes()); // unit count
        d[700..702].copy_from_slice(&8u16.to_le_bytes()); // city count
                                                          // civ 1's plural ("Testers") in its name block's fixed slot @26
        let b1 = tot_kit::OFF_CIV_NAMES + 26;
        d[b1..b1 + 7].copy_from_slice(b"Testers");
        let hdr: [i16; 8] = [
            (2 * stored_w) as i16,
            stored_h as i16,
            surface as i16,
            1,
            0,
            0,
            0,
            0,
        ];
        let mut out = d;
        for v in hdr {
            out.extend_from_slice(&v.to_le_bytes());
        }
        out.extend(std::iter::repeat_n(0u8, 7 * surface));
        for t in 0..surface {
            let mut f = [0u8; 6];
            f[0] = if t == 2 { 1 | 0x80 } else { 1 };
            f[5] = 0xF0;
            out.extend_from_slice(&f);
        }
        out.extend_from_slice(&[0, 0]); // trailer
        out.extend(std::iter::repeat_n(0u8, 10240));
        // units, game framing: (x, y, type, owner, home city)
        let unit_specs: [(u16, u16, u8, u8, u8); 2] = [(3, 4, 0, 1, 0), (5, 6, 1, 2, 0xff)];
        for (i, &(x, y, typ, owner, home)) in unit_specs.iter().enumerate() {
            let mut r = [0u8; 40];
            r[0..2].copy_from_slice(&x.to_le_bytes());
            r[2..4].copy_from_slice(&y.to_le_bytes());
            r[8] = typ;
            r[9] = owner;
            r[17] = 0xff; // no orders
            r[18] = home;
            r[26..28].copy_from_slice(&(-1i16).to_le_bytes());
            r[28..30].copy_from_slice(&(-1i16).to_le_bytes());
            r[30..32].copy_from_slice(&(i as u16 + 1).to_le_bytes());
            out.extend_from_slice(&r);
        }
        // cities, game framing: x@0 y@2 owner@10 size@11 box@28 name@34
        // gross food@82 — size 1, F 4 (surplus 2, or 1 with a settler)
        for i in 0..8 {
            let mut r = [0u8; 92];
            r[0..2].copy_from_slice(&((i + 1) as u16).to_le_bytes());
            r[2..4].copy_from_slice(&((i + 2) as u16).to_le_bytes());
            r[10] = 1;
            r[11] = 1;
            let name = format!("City{i}");
            r[34..34 + name.len()].copy_from_slice(name.as_bytes());
            r[82] = 4;
            out.extend_from_slice(&r);
        }
        out
    }
}
