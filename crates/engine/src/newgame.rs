//! Fresh generated surface games (#91). No reference save is used.
//!
//! Initialization policy v1 is deliberately explicit: one unhomed land settler
//! each, Despotism, zero treasury, 60/40 science/tax, no improvements/cities; then the
//! original's advances and second settlers for the worse starts ([`crate::start_balance`]). Names are engine labels unless tribes are
//! chosen ([`crate::tribes`]). Land/sea components
//! are engine-defined regions, not a port of original landmass assignment.
//! Start placement uses the decoded original sampler over the original's own
//! site values ([`crate::fertility::map_fertility`]) of the engine's map.
use tot_kit::{CalendarSettings, ResearchSettings, ResearchState, Rules, SavedAiState};

use crate::combat::CrtRand;
use crate::fertility::{map_fertility, terrain_worth, Terrain};
use crate::kinds::{self, Kind};
use crate::placement::{place_starts, StartMap};
use crate::tribes::{self, Options};
use crate::worldgen::{self, WorldConfig};
use crate::{Civ, MapState, Unit, WorldState};

pub const INITIALIZATION_VERSION: u32 = 1;
/// The descriptor version of a game with new-game choices.
pub const OPTIONS_VERSION: u32 = 2;
pub(crate) const SETUP_RANGE: &str = "new game requires 2..7 civilizations and difficulty 0..5";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NewGameConfig {
    pub world: WorldConfig,
    pub gameplay_seed: u32,
    pub civilizations: u8,
    pub difficulty: u8,
    /// The new-game choices; the default is today's game.
    pub options: Options,
}

impl Default for NewGameConfig {
    fn default() -> Self {
        Self {
            world: WorldConfig::default(),
            gameplay_seed: 1,
            civilizations: 5,
            difficulty: 2,
            options: Options::default(),
        }
    }
}

impl NewGameConfig {
    /// Version 1 is the nine-field text of a game with no new-game choice; any choice gives
    /// version 2: the same fields followed by `key=value` words for the choices, in a fixed
    /// order.
    pub fn descriptor(self) -> String {
        let words = self.options.words();
        let version = if words.is_empty() {
            INITIALIZATION_VERSION
        } else {
            OPTIONS_VERSION
        };
        let mut text = format!(
            "{} {} {} {} {} {} {} {} {}",
            version,
            worldgen::ALGORITHM_VERSION,
            self.world.width,
            self.world.height,
            self.world.land_percent,
            self.world.seed,
            self.gameplay_seed,
            self.civilizations,
            self.difficulty
        );
        for word in words {
            text.push(' ');
            text.push_str(&word);
        }
        text
    }

    pub fn from_descriptor(text: &str) -> Result<Self, String> {
        let unsupported = || "unsupported generated-game setup version".to_string();
        let fields: Vec<_> = text.split_whitespace().collect();
        let options_form = fields.first() == Some(&OPTIONS_VERSION.to_string().as_str());
        if fields.len() < 9
            || (!options_form
                && (fields.len() != 9 || fields[0] != INITIALIZATION_VERSION.to_string()))
            || fields[1] != worldgen::ALGORITHM_VERSION.to_string()
        {
            return Err(unsupported());
        }
        let bad = || "invalid generated-game setup".to_string();
        let mut options = Options::default();
        for word in &fields[9..] {
            let (key, value) = word.split_once('=').ok_or_else(bad)?;
            if !options.set(key, value)? {
                return Err(bad());
            }
        }
        options.validate()?;
        let config = Self {
            world: WorldConfig {
                width: fields[2].parse().map_err(|_| bad())?,
                height: fields[3].parse().map_err(|_| bad())?,
                land_percent: fields[4].parse().map_err(|_| bad())?,
                seed: fields[5].parse().map_err(|_| bad())?,
            },
            gameplay_seed: fields[6].parse().map_err(|_| bad())?,
            civilizations: fields[7].parse().map_err(|_| bad())?,
            difficulty: fields[8].parse().map_err(|_| bad())?,
            options,
        };
        // One spelling per game: version 2 text is canonical, byte for byte (#784).
        if options_form && config.descriptor() != text {
            return Err(bad());
        }
        Ok(config)
    }
}

/// The correction ([`WorldState::corrected`]) by which a generated game begins as the original's do:
/// * the size of the world sets a bit of `0x607640` ([`size_flags`]): the years of the turns, the price of advances, the
///   trade of caravans, the unhappiness of large empires and the score go by it;
/// * bit 1 of the options `0x607638` is set, as the standard and the customized rules have it: barbarians land later with
///   Pikemen, Musketeers and the like;
/// * communism's palace distance keeps the bound of the original's reader, which the game's own Rules are below.
pub(crate) const AS_ORIGINAL: u64 = 1 << 36;
const GUNPOWDER_LANDINGS: u16 = 1;

/// What a world of so many squares sets in `0x607640` (`0x417988..0x4179ec`).
pub fn size_flags(squares: usize) -> u16 {
    match squares {
        0..3000 => 8,
        3000..6000 => 0,
        _ => 4,
    }
}

/// [`AS_ORIGINAL`] in a game that has just begun.
pub(crate) fn begin_as_original(world: &mut WorldState, rules: &mut Rules) {
    let squares = world.map.stored_w * world.map.stored_h;
    world.research_settings.flags |= size_flags(squares);
    world.game_flags |= GUNPOWDER_LANDINGS;
    crate::odd_rules::keep_palace_distance(rules);
}

/// A game among computer players.
pub fn generate(config: NewGameConfig, rules: &Rules) -> Result<WorldState, String> {
    generate_for(config, rules, None)
}

/// A game in which `human` is a person's civilization. The map, the starts and the leaders do not
/// depend on it; what the civs start with does ([`crate::start_balance`]).
pub(crate) fn generate_for(
    config: NewGameConfig,
    rules: &Rules,
    human: Option<u8>,
) -> Result<WorldState, String> {
    if !(2..=7).contains(&config.civilizations) || config.difficulty > 5 {
        return Err(SETUP_RANGE.into());
    }
    let kind = config.options.kind;
    let own_rules = config.options.pack.is_some_and(|p| p.rules());
    if own_rules {
        kind.check_pack(rules)?;
    } else if kind != Kind::Original {
        kind.check(rules)?;
    } else if !rules.terrain_semantic_ok() {
        return Err("generated surface games require the standard 11 base terrain IDs".into());
    }
    // The permissive Rules reader retains trailing annotation rows (including
    // one after Original's 80 unit definitions). Only extra actual unit rows
    // exceed our classic capacity; a text-only footer is not a unit type.
    // A modpack's further types are ToTPP's: they are there and nobody builds them.
    let most = if own_rules {
        crate::scripts::UNIT_TYPES
    } else {
        80
    };
    if (most..rules.unit_names().len())
        .any(|t| rules.unit_domain(t).is_some() && rules.unit_role(t).is_some())
    {
        return Err("generated games support at most 80 unit types".into());
    }
    config.options.validate()?;
    let slots = config.slots(rules)?;
    let mask = slots.iter().fold(0u8, |m, &c| m | 1 << c);
    if kind != Kind::Original || own_rules {
        let mut rules = rules.clone();
        crate::several_maps::add_ground(&mut rules);
        return kinds::generate(config, &rules, human, &slots);
    }
    let settler = (0..rules.unit_names().len().min(80))
        .find(|&t| {
            rules.unit_role(t) == Some(crate::founding::ROLE_SETTLE)
                && rules.unit_domain(t) == Some(0)
                && matches!(rules.unit_prereq_raw(t), None | Some("nil"))
                && rules.unit_civ_mask(t) & mask == mask
                && rules.unit_move(t).is_some_and(|m| m > 0)
        })
        .ok_or("Rules need an initially available land settler for all active civs")?;
    let generated = worldgen::generate_shaped(config.world, config.options.shape)?;
    let flat = config.options.shape.flat;
    let n = generated.terrain.len();
    let mut landmass = vec![0u8; n];
    let mut values = vec![0i16; 256];
    let mut next_region = 1usize;
    for i in 0..n {
        if landmass[i] != 0 {
            continue;
        }
        if next_region >= 255 {
            return Err("generated world exceeds 254 engine land/sea regions".into());
        }
        let sea = generated.terrain[i] == 10;
        let mut stack = vec![i];
        landmass[i] = next_region as u8;
        while let Some(at) = stack.pop() {
            if sea {
                values[next_region] += 1;
            }
            for j in worldgen::neighbors(config.world, flat, at) {
                if landmass[j] == 0 && (generated.terrain[j] == 10) == sea {
                    landmass[j] = next_region as u8;
                    stack.push(j);
                }
            }
        }
        next_region += 1;
    }
    let tiles: Vec<u8> = (0..n)
        .map(|i| generated.terrain[i] | (u8::from(generated.river[i]) << 7))
        .collect();
    let (fertility, fertile_land) = map_fertility(
        &Terrain {
            width: config.world.width as i32,
            height: config.world.height as i32,
            flat,
            resource_seed: config.world.seed as u16,
            tiles: &tiles,
            landmass: &landmass,
        },
        &terrain_worth(rules),
    );
    let mut start_map = StartMap {
        w2: config.world.width as i32,
        h: config.world.height as i32,
        seed: config.world.seed as u16,
        flat,
        huts: true,
        tiles: (0..n)
            .map(|i| [tiles[i], 0, 0, landmass[i], 0, 0xf0 | fertility[i]])
            .collect(),
        landmass_value: fertile_land.clone(),
        closed: 0,
    };
    // A separate stream: generator draws cannot change placement or gameplay.
    let mut placement_rng = CrtRand::new(config.gameplay_seed);
    let starts = place_starts(&mut start_map, 0, mask, &mut placement_rng);
    let mut units = Vec::new();
    for start in starts {
        let i = start.y as usize * (config.world.width as usize / 2) + start.x as usize / 2;
        // The original's late placement relaxations can accept ocean. An
        // unsupported setup must fail explicitly rather than boot invalid units.
        if generated.terrain[i] == 10
            || units
                .iter()
                .any(|u: &Unit| u.x == start.x as u16 && u.y == start.y as u16)
        {
            return Err("placement could not find distinct land starts; change setup/seed".into());
        }
        units.push(Unit {
            type_id: settler as u8,
            owner: start.civ,
            x: start.x as u16,
            y: start.y as u16,
            is_leader: false,
            moves_left: 0,
            veteran: false,
            damage: 0,
            orders: 0xff,
            stack_pos: 0,
            work: 0,
            moved: false,
            paradropped: false,
            automated: false,
            goto: None,
            carrier: None,
            home: crate::NO_HOME,
            id: units.len() as u32 + 1,
        });
    }
    let map = MapState {
        stored_w: config.world.width as usize / 2,
        stored_h: config.world.height as usize,
        terrain: generated.terrain,
        landmass,
        landmass_values: values,
        landmass_sizes: Vec::new(),
        fertile_land,
        site_bits: vec![0; n],
        fertility,
        special: vec![false; n],
        river: generated.river,
        road: vec![false; n],
        rail: vec![false; n],
        improvements: start_map.tiles.iter().map(|t| t[1]).collect(),
        visible: vec![0; n],
        known_improvements: std::array::from_fn(|_| vec![0; n]),
        owner: start_map.tiles.iter().map(|t| t[5] >> 4).collect(),
        resource_seed: config.world.seed as u16,
        huts_enabled: true,
        other_seeds: Vec::new(),
    };
    let mut world = begun(config, rules, human, &slots, map, units);
    tribes::apply(&mut world, rules, &config, &slots)?;
    // After the last placement, from the same generator, as in the original (`0x48c663`).
    world.balance_starts(rules, &mut placement_rng);
    finish(&mut world, rules, &config, human, &mut placement_rng);
    Ok(world)
}

/// What the original does after it has balanced the starts, and the figures that are counted.
pub(crate) fn finish(
    world: &mut WorldState,
    rules: &Rules,
    config: &NewGameConfig,
    human: Option<u8>,
    rng: &mut CrtRand,
) {
    if let Some(civ) = human.filter(|_| config.difficulty == 0) {
        world.treasury[usize::from(civ)] = 50; // `0x48c72f`
    }
    if config.options.start > 0 {
        world.start_later(rules, config.options.start, rng); // `0x417601`
    }
    world.refresh_city_statistics();
    world.refresh_power();
    world.refresh_landmass_flags(rules);
}

/// The world of a game that begins, before its civs have names.
pub(crate) fn begun(
    config: NewGameConfig,
    rules: &Rules,
    human: Option<u8>,
    slots: &[u8],
    map: MapState,
    units: Vec<Unit>,
) -> WorldState {
    let mask = slots.iter().fold(0u8, |m, &c| m | 1 << c);
    WorldState {
        game_over: None,
        production_context: None,
        turn: 1,
        year: -4000,
        difficulty: config.difficulty,
        rivals: config.civilizations - 1,
        seed_word: u16::from(config.options.barbarians),
        game_flags: config.options.game_flags(),
        human_mask: human.map_or(0, |civ| 1 << civ),
        power_order: std::array::from_fn(|i| i as u8),
        game_mode: config.options.kind.family(),
        ai_state: SavedAiState {
            alive_mask: mask,
            ..SavedAiState::default()
        },
        calendar: Some(CalendarSettings::default()),
        scenario_objectives: None,
        city_counts: [0; 8],
        wonders: [-1; 28],
        treasury: [0; 8],
        governments: [1; 8],
        science_rates: [6; 8],
        tax_rates: [4; 8],
        diplomacy: [[0; 8]; 8],
        // The placement of a civ counts one advance, though it knows none (`0x5f68b8 = 1`, slice C of
        // `0x488499`).
        research: std::array::from_fn(|civ| ResearchState {
            acquired: u8::from(slots.iter().any(|&s| usize::from(s) == civ)),
            ..ResearchState::default()
        }),
        free_research: [0; 8],
        research_settings: ResearchSettings {
            advance_count: rules
                .section("CIVILIZE")
                .map(|s| {
                    s.rows
                        .iter()
                        .take(100)
                        .filter(|r| {
                            r.get(3).is_some_and(|p| p != "no")
                                && r.get(4).is_some_and(|p| p != "no")
                        })
                        .count() as i16
                })
                .unwrap_or(0),
            ..ResearchSettings::default()
        },
        techs: [[0; 32]; 8],
        civs: slots
            .iter()
            .map(|&id| Civ {
                id,
                names: vec![format!("Civilization {id}")],
                plural: format!("Civilization {id}"),
                unit_count: 1,
                style: None,
            })
            .collect(),
        next_unit_id: units.len() as u32 + 1,
        units: units.into(),
        cities: Vec::new(),
        next_city_id: 1,
        map,
        rng: crate::rng::Lcg64::new(config.gameplay_seed),
        combat_rng: CrtRand::new(config.gameplay_seed),
        rng_seed: config.gameplay_seed as u64,
        native_ai: None,
        cast: Default::default(),
        automation: Default::default(),
        barbarians: Default::default(),
        city_news: Vec::new(),
        tech_groups: Default::default(),
        warming: crate::pollution::Warming::new(1),
        turn_begun: 0,
        long_moves: Default::default(),
        terrain_closed: false,
        // Rules with more advances could not be played before, so there is no older game to keep.
        corrections: match rules.advances() > tot_kit::ADVANCE_IDS.len() {
            true => crate::research::MORE_ADVANCES,
            false => 0,
        },
        barbarians_ashore: None,
        sent: Vec::new(),
        at_gates: Vec::new(),
        ship_parts_owed: Vec::new(),
        found_submarines: Vec::new(),
        ship_news: Vec::new(),
        fight_notes: None,
        name_counters: [0; 21],
        city_lists: None,
        elsewhere: None,
        transporters: Vec::new(),
        ways: Default::default(),
        to_build: Default::default(),
        journeys: Default::default(),
        scripts: Default::default(),
    }
}

#[cfg(test)]
mod descriptor_tests {
    use super::NewGameConfig;

    #[test]
    fn version_two_has_one_spelling() {
        let line = "2 2 80 50 47 7 7 3 2 barbarians=2 tribe=9";
        assert_eq!(
            NewGameConfig::from_descriptor(line).unwrap().descriptor(),
            line
        );
        for other in [
            line.replace("80 50", "80  50"),
            line.replace("=2 tribe", "=2\ttribe"),
            format!(" {line}"),
            format!("{line} "),
            format!("{line}\n"),
            line.replace(' ', "\u{a0}"),
        ] {
            assert!(NewGameConfig::from_descriptor(&other).is_err(), "{other:?}");
        }
    }

    #[test]
    fn every_written_version_two_form_is_still_read() {
        for line in [
            "2 2 80 50 47 7 7 3 2 barbarians=2",
            "2 2 80 50 47 7 7 3 2 tribes=1",
            "2 2 80 50 47 7 7 3 2 barbarians=3 tribe=11 female=1 style=2 name=Ada%20Lovelace",
            "2 2 80 50 65 7 7 3 2 form=-1 climate=1 temperature=-1 age=1",
        ] {
            let read = NewGameConfig::from_descriptor(line).unwrap();
            assert_eq!(read.descriptor(), line);
        }
    }

    #[test]
    fn version_one_keeps_accepting_other_spacing() {
        let plain = NewGameConfig::from_descriptor("1 2 80 50 47 7 7 3 2").unwrap();
        assert_eq!(
            NewGameConfig::from_descriptor(" 1 2  80 50 47 7 7 3\t2 "),
            Ok(plain)
        );
    }
}

#[cfg(test)]
mod original_tests {
    use super::*;

    const VECTORS: &str = include_str!("../../../docs/evidence/new-game-size-vectors.txt");

    #[test]
    fn native_size_flags() {
        let mut count = 0;
        for line in VECTORS.lines() {
            let (word, rest) = line.split_once(' ').unwrap();
            if word == "options" {
                // Both kinds of rules land the later barbarians.
                assert!(rest
                    .split(',')
                    .all(|o| o.parse::<u16>().unwrap() & GUNPOWDER_LANDINGS != 0));
                continue;
            }
            let n: Vec<usize> = rest.split(' ').map(|n| n.parse().unwrap()).collect();
            assert_eq!(usize::from(size_flags(n[0] * n[1])), n[2], "{line}");
            count += 1;
        }
        assert_eq!(count, 20);
    }
}
