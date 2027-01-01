//! The original's four games: Original, Science Fiction, Fantasy and Extended Original, as its menu has them (`0x4191ab`), and
//! the start of the three that have more than one map. What happens afterwards is the play on several maps
//! ([`crate::several_maps`]); what wins is in each game's `Events.txt`.
//!
//! * **Maps.** The first one comes from [`crate::worldgen`], as in the Original game. Each further one is made by the
//!   original's routine from a copy of it ([`crate::further_maps`]); an ordinary one, as Centaurus is, by our generator
//!   again. All have the first one's seed for resources and villages (the installed `Ya_Auto.SAV`).
//! * **Starts.** `@INITIAL_SETTINGS` gives each leader a map, a settler and a defender. The search for a place is the
//!   original's ([`crate::placement`]), on that map.
//! * **Fantasy** has a unit of the barbarians in its underworld from the first turn (`0x488e71`).
//!
//! *Policy:* the lot that makes the maps is a stream of its own from the world's seed, so that it changes nothing in what is
//! drawn for the starts.

use tot_kit::Rules;

use crate::combat::CrtRand;
use crate::fertility::{fertile_grounds, fertility_of, terrain_worth_from, Terrain};
use crate::further_maps::{self, Lands, Setting};
use crate::map_transporter::Transporter;
use crate::newgame::{self, NewGameConfig};
use crate::placement::{place_starts_on, StartMap};
use crate::several_maps::{ground_row, row_on, ALL_MAPS};
use crate::terrain_work::closed_terrains;
use crate::worldgen::{self, WorldConfig};
use crate::{MapState, Unit, WorldState};

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Kind {
    #[default]
    Original,
    Extended,
    ScienceFiction,
    Fantasy,
}

impl Kind {
    pub const ALL: [Kind; 4] = [
        Kind::Original,
        Kind::Extended,
        Kind::ScienceFiction,
        Kind::Fantasy,
    ];

    /// The word of a setup line.
    pub fn word(self) -> &'static str {
        match self {
            Kind::Original => "original",
            Kind::Extended => "extended",
            Kind::ScienceFiction => "scifi",
            Kind::Fantasy => "fantasy",
        }
    }

    /// The folder of the installation that has its files; spelled as the original asks for it.
    pub fn folder(self) -> &'static str {
        match self {
            Kind::Original => "Original",
            Kind::Extended => "ExtendedOriginal",
            Kind::ScienceFiction => "SciFi",
            Kind::Fantasy => "Fantasy",
        }
    }

    /// The byte `0x607782`, which the two original games share.
    pub fn family(self) -> u8 {
        match self {
            Kind::Original | Kind::Extended => 0,
            Kind::ScienceFiction => 1,
            Kind::Fantasy => 2,
        }
    }

    /// Whether these rules can be those of the kind: the tables that its start reads.
    pub fn check(self, rules: &Rules) -> Result<(), String> {
        let missing = |what: &str| Err(format!("this kind of game needs {what} in its Rules"));
        let rows = |name: &str| rules.section(name).map_or(0, |s| s.rows.len());
        let maps = further_maps::recipes(rules).len() + 1;
        if maps < 2 {
            return missing("@SECONDARY_MAPS");
        }
        if rows("TERRAIN") < 11 || (1..maps).any(|m| rows(&format!("TERRAIN{m}")) < 11) {
            return missing("a table of terrains for each map");
        }
        if rows("INITIAL_SETTINGS") < crate::restart::LEADERS {
            return missing("@INITIAL_SETTINGS for every leader");
        }
        Ok(())
    }
}

/// The least rows of each table that a new game reads.
const TABLES: [(&str, usize); 6] = [
    ("COSMIC", 1),
    ("CIVILIZE", 1),
    ("IMPROVE", 68),
    ("UNITS", 3),
    ("TERRAIN", 11),
    ("LEADERS", crate::restart::LEADERS),
];

impl Kind {
    /// Whether a modpack's rules can be those of a new game of this kind. What they lack was taken from the kind's own before.
    /// Terrain 10 is the sea and the numbers before it are land, whatever they are called.
    pub fn check_pack(self, rules: &Rules) -> Result<(), String> {
        for (name, least) in TABLES {
            let rows = rules.section(name).map_or(0, |s| s.rows.len());
            if rows < least {
                return Err(format!(
                    "its table @{name} has {rows} rows and needs {least}"
                ));
            }
        }
        if self != Kind::Original {
            self.check(rules)?;
        } else if !further_maps::recipes(rules).is_empty() {
            return Err("its rules are for several worlds, and the Original game has one".into());
        }
        crate::ai_research::ValueRules::from_rules(rules)?;
        let maps = further_maps::recipes(rules).len() + 1;
        for leader in 0..crate::restart::LEADERS {
            let [map, settler, _] = beginning(rules, leader as i16);
            let settles = rules.unit_role(settler) == Some(crate::founding::ROLE_SETTLE)
                && rules.unit_domain(settler) == Some(0)
                && rules.unit_move(settler).is_some_and(|m| m > 0);
            if settler >= 80 || !settles {
                return Err(format!(
                    "leader {leader} begins with a unit that founds no cities"
                ));
            }
            if map >= maps {
                return Err(format!(
                    "leader {leader} begins on a world that is not there"
                ));
            }
        }
        Ok(())
    }
}

/// The row of `@INITIAL_SETTINGS` of a leader: the map, the settler and the defender.
fn beginning(rules: &Rules, leader: i16) -> [usize; 3] {
    let row = usize::try_from(leader)
        .ok()
        .and_then(|l| rules.section("INITIAL_SETTINGS")?.rows.get(l));
    std::array::from_fn(|n| {
        let word = row.and_then(|r| r.get(n)?.trim().parse().ok());
        word.unwrap_or(0)
    })
}

/// The seed of an ordinary further map: another world than the first, by the same settings.
fn another(seed: u32, map: usize) -> u32 {
    seed ^ 0x9E37_79B9u32.wrapping_mul(map as u32)
}

/// The lot that makes the further maps.
const MAPS_STREAM: u32 = 0x4D61_7073;
/// The barbarians' unit in the underworld of a Fantasy game, and the ground it stands on.
const GIANT: u8 = 0x3b;
const GIANTS_MAP: usize = 2;
const GIANTS_GROUND: u8 = 2;

/// A new game of a kind with several maps. `rules` are those of the kind, with the terrains of every map
/// ([`crate::several_maps::add_ground`]).
pub(crate) fn generate(
    config: NewGameConfig,
    rules: &Rules,
    human: Option<u8>,
    slots: &[u8],
) -> Result<WorldState, String> {
    let recipes = further_maps::recipes(rules);
    let (w, shape) = (config.world, config.options.shape);
    let (width, height, flat) = (i32::from(w.width), i32::from(w.height), shape.flat);
    let family = config.options.kind.family();
    let seed = w.seed as u16;
    let closed: Vec<u16> = (0..=recipes.len())
        .map(|m| closed_terrains(rules, m))
        .collect();
    let drawn = |config: WorldConfig| -> Result<Vec<u8>, String> {
        let made = worldgen::generate_shaped(config, shape)?;
        let tiles = made.terrain.iter().zip(&made.river);
        Ok(tiles.map(|(t, r)| t | u8::from(*r) << 7).collect())
    };
    let lands = |map: usize, tiles: &[u8]| further_maps::lands(width, height, flat, map, tiles);

    let first = drawn(w)?;
    let first_lands = lands(0, &first);
    let mut rng = CrtRand::new(w.seed ^ MAPS_STREAM);
    let setting = Setting {
        width,
        height,
        flat,
        resource_seed: seed,
        mass: match w.land_percent {
            0..39 => -1,
            39..57 => 0,
            _ => 1,
        },
        climate: shape.climate.into(),
        temperature: shape.temperature.into(),
        age: shape.age.into(),
        free_above: rng.rand() & 1 != 0,
        family,
        closed: &closed,
    };
    let (mut grounds, mut ways) = (vec![first], Vec::new());
    for (n, recipe) in recipes.iter().enumerate() {
        let map = n + 1;
        let made = further_maps::make(&setting, recipe, map, &grounds[0], &first_lands, &mut rng)?;
        grounds.push(match made {
            Some(made) => {
                ways.extend(made.way);
                made.terrain
            }
            None => drawn(WorldConfig {
                seed: another(w.seed, map),
                ..w
            })?,
        });
    }

    let mut starts = Vec::new();
    let mut whole: Option<MapState> = None;
    let mut tables = [vec![0i16; 256], vec![0; 256], vec![0; 256]];
    for (map, tiles) in grounds.iter().enumerate() {
        let of = lands(map, tiles);
        let (fertility, fertile) = fertility_of(
            &Terrain {
                width,
                height,
                flat,
                resource_seed: seed,
                tiles,
                landmass: &of.of,
            },
            &terrain_worth_from(rules, ground_row(map)),
            fertile_grounds(family, map),
        );
        for id in 0..64 {
            let at = 64 * map + id;
            tables[0][at] = of.sea[id] as i16;
            tables[1][at] = of.land[id] as i16;
            tables[2][at] = fertile[at];
        }
        starts.push(StartMap {
            w2: width,
            h: height,
            seed,
            flat,
            huts: true,
            tiles: (tiles.iter().zip(&of.of).zip(&fertility))
                .map(|((&t, &land), &f)| [t, 0, 0, land, 0, 0xf0 | f])
                .collect(),
            landmass_value: fertile,
            closed: closed[map],
        });
        let one = map_state(w, tiles, of, fertility);
        match &mut whole {
            None => whole = Some(one),
            Some(all) => all.append(one),
        }
    }
    let mut map = whole.ok_or("a world has a map")?;
    let [seas, sizes, fertile] = tables;
    (map.landmass_values, map.landmass_sizes, map.fertile_land) = (seas, sizes, fertile);

    let mut world = newgame::begun(config, rules, human, slots, map, Vec::new());
    if grounds.len() > 1 {
        world.corrections |= ALL_MAPS;
    }
    world.warming = crate::pollution::Warming::new(grounds.len());
    world.transporters = (ways.iter())
        .map(|way| {
            let (x, y) = (way.at.0 as i16, way.at.1 as i16);
            Transporter {
                ends: [(x, y, way.map as i8), (x, y, 0)],
                tag: way.kind as i8,
            }
        })
        .collect();
    for way in &ways {
        for map in [0, way.map] {
            let at = (way.at.0 as u16, row_on(map, way.at.1 as u16));
            if let Some(i) = world.map.stored_index(at.0, at.1) {
                world.map.improvements[i] |= 0x82;
            }
        }
    }
    crate::tribes::apply(&mut world, rules, &config, slots)?;
    let mut rng = CrtRand::new(config.gameplay_seed);
    world.wake_the_giant();
    let current = world.settle(rules, &mut starts, slots, &mut rng)?;
    world.balance_starts_on(rules, current, &mut rng);
    newgame::finish(&mut world, rules, &config, human, &mut rng);
    Ok(world)
}

impl WorldState {
    /// `0x488e71..0x488ea1`, when the barbarians are set up: a Frost Giant on the first square of the hidden hall.
    fn wake_the_giant(&mut self) {
        if self.game_mode != Kind::Fantasy.family() || self.map.maps() <= GIANTS_MAP {
            return;
        }
        let tiles = GIANTS_MAP * self.map.surface()..(GIANTS_MAP + 1) * self.map.surface();
        let hall = tiles
            .into_iter()
            .find(|&i| self.map.terrain[i] == GIANTS_GROUND);
        if let Some(i) = hall {
            self.put_first(GIANT, 0, self.map.place(i));
        }
    }

    /// Everybody's first settler (`0x489235..0x489b05`), on the map of the leader. Answers with the map that is the current one
    /// afterwards: that of the last civ.
    fn settle(
        &mut self,
        rules: &Rules,
        starts: &mut [StartMap],
        slots: &[u8],
        rng: &mut CrtRand,
    ) -> Result<usize, String> {
        let begins = |civ: u8| beginning(rules, self.ai_state.leader_ids[usize::from(civ & 7)]);
        let homes: [usize; 8] = std::array::from_fn(|civ| begins(civ as u8)[0]);
        let settlers: [usize; 8] = std::array::from_fn(|civ| begins(civ as u8)[1]);
        let mask = slots.iter().fold(0u8, |m, &c| m | 1 << c);
        let last = starts.len() - 1;
        let home = |civ: u8| homes[usize::from(civ & 7)].min(last);
        for start in place_starts_on(starts, home, 0, mask, rng) {
            let map = home(start.civ);
            let at = (start.x as u16, row_on(map, start.y as u16));
            let i = self.map.stored_index(at.0, at.1);
            let free = i.is_some_and(|i| self.map.terrain[i] != 10);
            if !free || self.units.iter().any(|u| (u.x, u.y) == at) {
                return Err(
                    "placement could not find distinct land starts; change setup/seed".into(),
                );
            }
            self.put_first(settlers[usize::from(start.civ)] as u8, start.civ, at);
        }
        let current = slots.iter().max().map_or(0, |&civ| home(civ));
        for civ in &mut self.civs {
            civ.unit_count = self.units.iter().filter(|u| u.owner == civ.id).count();
        }
        Ok(current)
    }

    /// One of the units that are there when the game begins.
    fn put_first(&mut self, type_id: u8, owner: u8, (x, y): (u16, u16)) {
        if let Some(i) = self.map.stored_index(x, y) {
            self.map.improvements[i] |= 1;
            self.map.owner[i] = owner;
        }
        self.units.push(Unit {
            type_id,
            owner,
            x,
            y,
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
            id: self.next_unit_id,
        });
        self.next_unit_id += 1;
    }
}

fn map_state(w: WorldConfig, tiles: &[u8], of: Lands, fertility: Vec<u8>) -> MapState {
    let n = tiles.len();
    MapState {
        stored_w: usize::from(w.width) / 2,
        stored_h: usize::from(w.height),
        terrain: tiles.iter().map(|t| t & 15).collect(),
        landmass: of.of,
        landmass_values: Vec::new(),
        landmass_sizes: Vec::new(),
        fertile_land: Vec::new(),
        site_bits: vec![0; n],
        fertility,
        special: tiles.iter().map(|t| t & 0x40 != 0).collect(),
        river: tiles.iter().map(|t| t & 0x80 != 0).collect(),
        road: vec![false; n],
        rail: vec![false; n],
        improvements: vec![0; n],
        visible: vec![0; n],
        known_improvements: std::array::from_fn(|_| vec![0; n]),
        owner: vec![0xf; n],
        resource_seed: w.seed as u16,
        huts_enabled: true,
        other_seeds: Vec::new(),
    }
}

#[cfg(test)]
mod tests;
