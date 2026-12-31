//! The objects of the interface: what each is, and what its names mean (`docs/refs/totpp-api-zerobrane.lua`). Values are
//! read and written as ToTPP does it, as the fields of the original's records with their signs (*static*, `TOTPP.dll`
//! 0.18.4, the tables at `0x100276b8` onward): a byte that is above 127 reads as a negative number.

use engine::several_maps::row_on;
use engine::WorldState;
use mlua::{Error, Lua, Result, Table, UserData, UserDataRegistry, Value};
use tot_kit::Rules;

use crate::cells::{self, column as c};
use crate::machine::{bytes_of, text_of, Kept, Shared};

/// A unit and a city are the slot they stand in, as in ToTPP.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Obj {
    Tile {
        x: u16,
        y: u16,
        z: u8,
    },
    Terrain {
        map: u8,
        kind: u8,
        resource: u8,
    },
    BaseTerrain {
        map: u8,
        kind: u8,
    },
    Map(u8),
    Unit(u16),
    City(u16),
    Tribe(u8),
    UnitType(u8),
    Improvement(u8),
    Tech(u8),
    Leader(u8),
    Wonder(u8),
    Spaceship(u8),
    Commodity(i8),
    Route {
        city: u16,
        at: u8,
    },
    /// A tribe's `treaties` (0), `attitude` (1), `reputation` (2), by the other tribe.
    Relation {
        tribe: u8,
        which: u8,
    },
    /// A tile's `visibleImprovements`, by tribe.
    Seen {
        x: u16,
        y: u16,
        z: u8,
    },
    /// A city's `sizeForTribe`, by tribe, and `tradeRoutes`, by number.
    Sizes(u16),
    Routes(u16),
    Dialog(u32),
    Image(u32),
}

impl Obj {
    /// One number for each object: the same object is the same value in Lua.
    fn code(self) -> i64 {
        let place = |x: u16, y: u16, z: u8| i64::from(z) << 32 | i64::from(y) << 16 | i64::from(x);
        let (kind, of) = match self {
            Obj::Tile { x, y, z } => (1, place(x, y, z)),
            Obj::Terrain {
                map,
                kind,
                resource,
            } => (
                2,
                i64::from(map) << 16 | i64::from(kind) << 8 | i64::from(resource),
            ),
            Obj::BaseTerrain { map, kind } => (3, i64::from(map) << 8 | i64::from(kind)),
            Obj::Map(id) => (4, id.into()),
            Obj::Unit(id) => (5, id.into()),
            Obj::City(id) => (6, id.into()),
            Obj::Tribe(id) => (7, id.into()),
            Obj::UnitType(id) => (8, id.into()),
            Obj::Improvement(id) => (9, id.into()),
            Obj::Tech(id) => (10, id.into()),
            Obj::Leader(id) => (11, id.into()),
            Obj::Wonder(id) => (12, id.into()),
            Obj::Spaceship(id) => (13, id.into()),
            Obj::Commodity(id) => (14, i64::from(id) + 1),
            Obj::Route { city, at } => (15, i64::from(city) << 8 | i64::from(at)),
            Obj::Relation { tribe, which } => (16, i64::from(tribe) << 8 | i64::from(which)),
            Obj::Seen { x, y, z } => (17, place(x, y, z)),
            Obj::Sizes(id) => (18, id.into()),
            Obj::Routes(id) => (19, id.into()),
            Obj::Dialog(id) => (20, id.into()),
            Obj::Image(id) => (21, id.into()),
        };
        kind << 48 | of
    }

    /// What the description calls such an object.
    pub fn kind(self) -> &'static str {
        match self {
            Obj::Tile { .. } => "tile",
            Obj::Terrain { .. } => "terrain",
            Obj::BaseTerrain { .. } => "baseterrain",
            Obj::Map(_) => "map",
            Obj::Unit(_) => "unit",
            Obj::City(_) => "city",
            Obj::Tribe(_) => "tribe",
            Obj::UnitType(_) => "unittype",
            Obj::Improvement(_) => "improvement",
            Obj::Tech(_) => "tech",
            Obj::Leader(_) => "leader",
            Obj::Wonder(_) => "wonder",
            Obj::Spaceship(_) => "spaceship",
            Obj::Commodity(_) => "commodity",
            Obj::Route { .. } => "traderoute",
            Obj::Relation { .. } => "relations of a tribe",
            Obj::Seen { .. } => "improvements known",
            Obj::Sizes(_) => "sizes known",
            Obj::Routes(_) => "trade routes",
            Obj::Dialog(_) => "dialog",
            Obj::Image(_) => "image",
        }
    }

    /// The methods an object has, called with a colon.
    pub fn has_method(self, name: &str) -> bool {
        let methods: &[&str] = match self {
            Obj::Map(_) => &["getTerrain", "getBaseTerrain", "copyDefaultResources"],
            Obj::BaseTerrain { .. } => &["getTerrain"],
            Obj::City(_) => &[
                "hasImprovement",
                "addImprovement",
                "removeImprovement",
                "relocate",
                "canBuild",
                "addTradeRoute",
                "popTradeRoute",
                "removeTradeRoute",
            ],
            Obj::Route { .. } => &["remove"],
            Obj::Unit(_) => &["activate", "teleport"],
            Obj::Tribe(_) => &["hasTech", "giveTech", "takeTech", "kill", "enableTechGroup"],
            Obj::UnitType(_) => &["canEnter"],
            Obj::Wonder(_) => &["destroy"],
            Obj::Dialog(_) => &DIALOG,
            Obj::Image(_) => &["getPixel"],
            _ => &[],
        };
        methods.contains(&name)
    }
}

pub const DIALOG: [&str; 6] = [
    "addText",
    "addCheckbox",
    "addOption",
    "addImage",
    "getCheckboxState",
    "show",
];

/// The registry's names of the table of metamethods and of the objects made so far.
pub const META: &str = "scenario objects";

/// The objects made so far, by their number.
struct Made(Table);

impl UserData for Obj {
    fn register(registry: &mut UserDataRegistry<Self>) {
        use mlua::UserDataFields;
        for name in ["__index", "__newindex", "__tostring", "__len"] {
            registry.add_meta_field_with(name, move |lua| {
                lua.named_registry_value::<Table>(META)?.get::<Value>(name)
            });
        }
        // No `__eq`: there is one value for each object ([`wrap`]), so two of them are never the same thing. Warring States
        // compares a million times a round.
    }
}

pub fn object(value: &Value) -> Option<Obj> {
    match value {
        Value::UserData(u) => u.borrow::<Obj>().ok().map(|o| *o),
        _ => None,
    }
}

/// The object as Lua has it; the same one each time, so that it can be a key.
pub fn wrap(lua: &Lua, obj: Obj) -> Result<Value> {
    if lua.app_data_ref::<Made>().is_none() {
        lua.set_app_data(Made(lua.create_table()?));
    }
    let made = lua.app_data_ref::<Made>().expect("set just now");
    let found: Value = made.0.raw_get(obj.code())?;
    if !found.is_nil() {
        return Ok(found);
    }
    let new = Value::UserData(lua.create_userdata(obj)?);
    made.0.raw_set(obj.code(), &new)?;
    Ok(new)
}

/// The place of an object among a table's keys.
pub fn order(value: &Value) -> Option<i64> {
    object(value).map(Obj::code)
}

/// An object or nothing.
fn some(lua: &Lua, obj: Option<Obj>) -> Result<Value> {
    obj.map_or(Ok(Value::Nil), |o| wrap(lua, o))
}

fn int(n: impl Into<i64>) -> Result<Value> {
    Ok(Value::Integer(n.into()))
}

fn text(lua: &Lua, s: &str) -> Result<Value> {
    Ok(Value::String(lua.create_string(bytes_of(s))?))
}

/// A whole number as ToTPP takes it: `2.0` is one, `2.5` is refused.
pub fn whole(value: &Value) -> Result<i64> {
    let n = match value {
        Value::Integer(n) => Some(*n),
        Value::Number(n) if n.fract() == 0.0 && n.abs() < 9e15 => Some(*n as i64),
        Value::Number(_) => {
            return Err(Error::runtime("number has no integer representation"));
        }
        Value::String(s) => text_of(&s.as_bytes()).trim().parse().ok(),
        _ => None,
    };
    n.ok_or_else(|| Error::runtime(format!("number expected, got {}", value.type_name())))
}

pub fn truth(value: &Value) -> bool {
    !matches!(value, Value::Nil | Value::Boolean(false))
}

pub fn tribe_of(value: &Value) -> Result<u8> {
    match object(value) {
        Some(Obj::Tribe(id)) => Ok(id),
        _ => Err(expected("tribe", value)),
    }
}

pub fn expected(what: &str, value: &Value) -> Error {
    let got = object(value).map_or(value.type_name(), Obj::kind);
    Error::runtime(format!("{what} expected, got {got}"))
}

pub fn no_such(name: &str, of: &str) -> Error {
    Error::runtime(format!("Cannot set `{name}' key of {of}"))
}

/// The world's index of a tile.
pub fn index(w: &WorldState, x: u16, y: u16, z: u8) -> Option<usize> {
    let maps = w.map.maps().max(1);
    if usize::from(z) >= maps || usize::from(y) >= w.map.stored_h {
        return None;
    }
    w.map.stored_index(x, row_on(z.into(), y))
}

/// The object of a place of the world.
pub fn tile_at(x: u16, y: u16) -> Obj {
    Obj::Tile {
        x,
        y: engine::several_maps::without_map(y),
        z: engine::several_maps::map_of(y) as u8,
    }
}

fn tribe(id: u16) -> Option<Obj> {
    (id < 8).then_some(Obj::Tribe(id as u8))
}

/// What a city builds, by the number of the record: below -67 it is a unit type past the 127th (*static*, `0x100037c3`).
pub fn item(number: i32) -> Obj {
    match if number < -67 { number + 256 } else { number } {
        n @ 0.. => Obj::UnitType(n as u8),
        n @ -39..=-1 => Obj::Improvement(-n as u8),
        n => Obj::Wonder((-n - 40) as u8),
    }
}

/// The number of an item in the record, the reverse of [`item`].
pub fn item_number(value: &Value) -> Option<i8> {
    match object(value)? {
        Obj::UnitType(id) => Some(id as i8),
        Obj::Improvement(id) => Some(-(id as i8)),
        Obj::Wonder(id) => Some((-40 - i32::from(id)) as i8),
        _ => None,
    }
}

/// A unit's word of attributes, of the bits the engine keeps.
fn attributes(u: &engine::Unit) -> i64 {
    let bit = |on: bool, bit: i64| if on { bit } else { 0 };
    bit(u.paradropped, 0x10)
        | bit(u.moved, 0x40)
        | bit(u.veteran, 0x2000)
        | bit(u.automated, 0x8000)
}

/// The record of a unit's slot. One that is gone can still be read, as in ToTPP, until another takes its place.
pub fn unit(w: &WorldState, slot: u16) -> Result<engine::Unit> {
    let found = w.units.get(usize::from(slot)).cloned();
    found.ok_or_else(|| Error::runtime(format!("there is no unit {slot}")))
}

/// What is left of a unit's hit points, never less than none (`0x568d3e`).
pub fn hit_points(rules: &Rules, u: &engine::Unit) -> i64 {
    let whole = 10 * cells::number(rules, "UNITS", u.type_id.into(), c::UNIT_HITS);
    (whole - i64::from(u.damage)).max(0)
}

/// The city of a slot: the living one, or the one that was there last.
pub fn city(shared: &Shared, w: &WorldState, slot: u16) -> Result<engine::City> {
    let found = w.cities.get(usize::from(slot));
    if let Some(city) = found.filter(|c| c.city_id != 0) {
        return Ok(city.clone());
    }
    let lost = shared.lost_cities.lock().unwrap().get(&slot).cloned();
    lost.or_else(|| found.cloned())
        .ok_or_else(|| Error::runtime(format!("there is no city {slot}")))
}

/// The row of a terrain in the rules.
fn ground_row(map: u8, kind: u8) -> usize {
    engine::several_maps::ground_row(map.into()) + usize::from(kind)
}

/// The row of a terrain with a resource, as the cities of this game read it.
fn yield_row(rules: &Rules, w: &WorldState, (map, kind, resource): (u8, u8, u8)) -> usize {
    w.resource_row(rules, resource.into(), ground_row(map, kind))
}

/// One name of an object, or of one of the shelves that `civ` and `totpp` hold.
pub fn get(shared: &Shared, lua: &Lua, w: &WorldState, of: &Value, key: &Value) -> Result<Value> {
    let rules = shared.rules();
    let rules = &*rules;
    // The names are plain ASCII.
    let name = match key {
        Value::String(s) => Some(s.as_bytes()),
        _ => None,
    };
    let name = (name.as_deref()).map_or("", |s| std::str::from_utf8(s).unwrap_or(""));
    let Some(obj) = object(of) else {
        let shelf = match of {
            Value::String(s) => text_of(&s.as_bytes()),
            _ => return Err(expected("object", of)),
        };
        return shelf_get(shared, lua, w, rules, &shelf, name);
    };
    let truth = |b: bool| Ok(Value::Boolean(b));
    match obj {
        Obj::Tile { x, y, z } => {
            let i = index(w, x, y, z).ok_or_else(|| Error::runtime("the tile is on no map"))?;
            let map = &w.map;
            let at = row_on(z.into(), y);
            match name {
                "x" => int(x),
                "y" => int(y),
                "z" => int(z),
                "terrainType" => {
                    let byte = map.terrain[i] | u8::from(map.special[i]) << 6;
                    int((byte | u8::from(map.river[i]) << 7) as i8)
                }
                "baseTerrain" => wrap(
                    lua,
                    Obj::BaseTerrain {
                        map: z,
                        kind: map.terrain[i] & 15,
                    },
                ),
                "terrain" => {
                    let resource = w.script_resource(i) as u8;
                    wrap(
                        lua,
                        Obj::Terrain {
                            map: z,
                            kind: map.terrain[i] & 15,
                            resource,
                        },
                    )
                }
                "river" => truth(map.river[i]),
                "grasslandShield" => truth(w.script_grassland_shield(x, at)),
                "hasGoodieHut" => truth(map.hut_at(x, at)),
                "owner" => some(lua, tribe(map.owner[i].into())),
                "improvements" => int(map.improvements[i] as i8),
                "visibleImprovements" => wrap(lua, Obj::Seen { x, y, z }),
                "fertility" => int(map.fertility.get(i).copied().unwrap_or(0) & 15),
                "landmass" => int(map.landmass[i] as i8),
                "visibility" => int(map.visible[i] as i8),
                "city" => some(lua, w.script_city_at(x, at).map(|c| Obj::City(c as u16))),
                "units" => {
                    let units = w.tile_stack(x, at).into_iter();
                    let units: Vec<Value> = units
                        .map(|u| wrap(lua, Obj::Unit(u as u16)))
                        .collect::<Result<_>>()?;
                    let mut left = units.into_iter();
                    Ok(Value::Function(lua.create_function_mut(move |_, ()| {
                        Ok(left.next().unwrap_or(Value::Nil))
                    })?))
                }
                "defender" => {
                    let first = w.tile_stack(x, at).first().map(|&u| w.units[u].owner);
                    some(lua, first.and_then(|c| tribe(c.into())))
                }
                _ => Ok(Value::Nil),
            }
        }
        Obj::Terrain {
            map,
            kind,
            resource,
        } => {
            let row = yield_row(rules, w, (map, kind, resource));
            match name {
                "map" => int(map),
                "type" => int(kind),
                "resource" => int(resource),
                "name" => text(lua, cells::cell(rules, "TERRAIN", row, 0).unwrap_or("")),
                "baseTerrain" => wrap(lua, Obj::BaseTerrain { map, kind }),
                "food" => int(cells::number(rules, "TERRAIN", row, c::GROUND_YIELD)),
                "shields" => int(cells::number(rules, "TERRAIN", row, c::GROUND_YIELD + 1)),
                "trade" => int(cells::number(rules, "TERRAIN", row, c::GROUND_YIELD + 2)),
                _ => Ok(Value::Nil),
            }
        }
        Obj::BaseTerrain { map, kind } => {
            let row = ground_row(map, kind);
            let cell = |column| cells::cell(rules, "TERRAIN", row, column).unwrap_or("");
            // `yes`, `no`, or the letters of the terrain it becomes.
            let becomes = |column| {
                let raw = cell(column);
                let kinds = 0..16u8;
                let mut like = kinds.filter(|&k| {
                    let letters = cells::ground_letters(rules, ground_row(map, k));
                    !letters.is_empty() && letters.eq_ignore_ascii_case(raw)
                });
                some(lua, like.next().map(|kind| Obj::BaseTerrain { map, kind }))
            };
            let yes = |column| truth(cell(column).eq_ignore_ascii_case("yes"));
            let number = |column| int(cells::number(rules, "TERRAIN", row, column));
            match name {
                "map" => int(map),
                "type" => int(kind),
                "name" => text(lua, cell(0)),
                "abbrev" => text(lua, &cells::ground_letters(rules, row)),
                "moveCost" => number(c::GROUND_MOVE),
                "defense" => number(c::GROUND_DEFENSE),
                "canIrrigate" => yes(c::IRRIGATE),
                "irrigateTo" => becomes(c::IRRIGATE),
                "irrigateBonus" => number(c::IRRIGATE + 1),
                "irrigateTurns" => number(c::IRRIGATE + 2),
                "irrigateAI" => number(c::IRRIGATE + 3),
                "canMine" => yes(c::MINE),
                "mineTo" => becomes(c::MINE),
                "mineBonus" => number(c::MINE + 1),
                "mineTurns" => number(c::MINE + 2),
                "mineAI" => number(c::MINE + 3),
                "transformTo" => becomes(c::TRANSFORM),
                "impassable" => yes(c::CLOSED),
                _ => Ok(Value::Nil),
            }
        }
        Obj::Map(id) => match name {
            "id" => int(id),
            "width" => int(2 * w.map.stored_w as i64),
            "height" => int(w.map.stored_h as i64),
            "customResources" => truth(w.script_has_resources(id.into())),
            _ => Ok(Value::Nil),
        },
        Obj::Unit(slot) => {
            let u = unit(w, slot)?;
            let kind = usize::from(u.type_id);
            match name {
                "id" => int(slot),
                "type" => wrap(lua, Obj::UnitType(u.type_id)),
                "typeId" => int(u.type_id),
                "location" => wrap(lua, tile_at(u.x, u.y)),
                "x" => int(u.x),
                "y" => int(engine::several_maps::without_map(u.y)),
                "z" => int(engine::several_maps::map_of(u.y) as i64),
                "owner" => some(lua, tribe(u.owner.into())),
                "ownerId" => int(u.owner),
                "homeCity" => some(
                    lua,
                    (u.home != engine::NO_HOME).then_some(Obj::City(u.home)),
                ),
                "damage" => int(u.damage as i8),
                "hitpoints" => int(hit_points(rules, &u)),
                "moveSpent" => {
                    let all = w.movement_allowance(rules, kind, u.owner, u.damage);
                    int(all.saturating_sub(u.moves_left) as i8)
                }
                "attackSpent" => int(w.attacks_made(slot.into())),
                "order" => int(u.orders as i8),
                "attributes" => int(attributes(&u)),
                "carriedBy" => {
                    let ship = u
                        .carrier
                        .filter(|_| u.orders == engine::unit_orders::SENTRY);
                    some(lua, ship.map(Obj::Unit))
                }
                "gotoTile" => some(
                    lua,
                    u.goto
                        .filter(|_| u.orders == engine::goto::GOTO)
                        .map(|t| tile_at(t.0, t.1)),
                ),
                "veteran" => truth(u.veteran),
                "domainSpec" => int(u.work as i8),
                "visibility" => int(w.script_noticed(rules, slot.into()) as i8),
                _ => Ok(Value::Nil),
            }
        }
        Obj::City(slot) => {
            let c = city(shared, w, slot)?;
            match name {
                "id" => int(slot),
                "location" => wrap(lua, tile_at(c.x, c.y)),
                "x" => int(c.x),
                "y" => int(engine::several_maps::without_map(c.y)),
                "z" => int(engine::several_maps::map_of(c.y) as i64),
                "attributes" => int(c.flags),
                "owner" => some(lua, tribe(c.owner & 15)),
                "size" => int(c.size),
                "sizeForTribe" => wrap(lua, Obj::Sizes(slot)),
                "originalOwner" => some(lua, tribe(u16::from(c.original_owner) & 15)),
                "currentProduction" => wrap(lua, item(c.building.into())),
                "turnsSinceCapture" => int(shared.kept(Kept::Held, slot.into(), 0)),
                "knownTo" => int(c.known_to as i8),
                "specialists" => int(c.specialists),
                "food" => int(c.food_box as i16),
                "shields" => int(c.shield_box as i16),
                "baseTrade" => int(c.route_trade),
                "name" => text(lua, &c.name),
                "workers" => int(c.worked),
                "numTradeRoutes" => int(c.route_count),
                "tradeRoutes" => wrap(lua, Obj::Routes(slot)),
                "science" => int(c.net_science),
                "tax" => int(c.net_taxes),
                "totalTrade" => int(c.gross_trade),
                "totalFood" => int(c.gross_food as i8),
                "totalShield" => int(c.gross_shields as i8),
                "numHappy" => int(c.happy as i8),
                "numUnhappy" => int(c.unhappy as i8),
                "coastal" => truth(c.flags & 0x80 != 0),
                _ => Ok(Value::Nil),
            }
        }
        Obj::Tribe(id) => {
            let t = usize::from(id);
            let research = &w.research[t];
            let names = w.civs.iter().find(|c| c.id == id);
            match name {
                "id" => int(id),
                "active" => truth(w.ai_state.alive_mask >> id & 1 != 0),
                "isHuman" => truth(w.human_mask >> id & 1 != 0),
                "name" if id == 0 => text(lua, "Barbarians"),
                "name" => text(lua, names.map_or("", |c| &c.plural)),
                "adjective" if id == 0 => text(lua, "Barbarian"),
                "adjective" => {
                    let own = names.and_then(|c| c.names.get(2));
                    text(lua, own.map_or("", |n| n))
                }
                "leader" if id == 0 => Ok(Value::Nil),
                "leader" => {
                    let leader = u8::try_from(w.ai_state.leader_ids[t]).ok();
                    some(lua, leader.map(Obj::Leader))
                }
                "leaderId" => int(w.ai_state.leader_ids[t]),
                "money" => int(w.treasury[t]),
                "numCities" => int(count(
                    w.cities
                        .iter()
                        .map(|c| c.city_id != 0 && c.owner & 15 == u16::from(id)),
                )),
                "numUnits" => int(count(w.units.iter().map(|u| u.id != 0 && u.owner == id))),
                "numTechs" => int(research.acquired),
                "government" => int(w.governments[t]),
                "betrayals" => int(w.ai_state.reputation[t] as i8),
                "patience" => int(w.script_patience(id)),
                "treaties" => wrap(
                    lua,
                    Obj::Relation {
                        tribe: id,
                        which: 0,
                    },
                ),
                "attitude" => wrap(
                    lua,
                    Obj::Relation {
                        tribe: id,
                        which: 1,
                    },
                ),
                "reputation" => wrap(
                    lua,
                    Obj::Relation {
                        tribe: id,
                        which: 2,
                    },
                ),
                "researching" => {
                    let target = u8::try_from(research.target).ok();
                    some(lua, target.map(Obj::Tech))
                }
                "researchProgress" => int(research.progress),
                "researchCost" => int(w.research_cost(rules, id).unwrap_or(0)),
                "futureTechs" => int(research.future as i8),
                "scienceRate" => int(w.science_rates[t] as i8),
                "taxRate" => int(w.tax_rates[t] as i8),
                "spaceship" => wrap(lua, Obj::Spaceship(id)),
                _ => Ok(Value::Nil),
            }
        }
        Obj::UnitType(id) => unit_type(lua, w, rules, id.into(), name),
        Obj::Improvement(id) => {
            let row = usize::from(id);
            match name {
                "id" => int(id),
                "name" => text(lua, cells::cell(rules, "IMPROVE", row, 0).unwrap_or("")),
                "cost" => int(cells::number(rules, "IMPROVE", row, 1)),
                "upkeep" => int(cells::number(rules, "IMPROVE", row, 2)),
                "prereq" => tech(lua, cells::advance(rules, "IMPROVE", row, 3)),
                "cantSell" => truth(false),
                "onCapture" => int(0),
                _ => Ok(Value::Nil),
            }
        }
        Obj::Tech(id) => {
            let row = usize::from(id);
            let number = |column| int(cells::number(rules, "CIVILIZE", row, column));
            match name {
                "id" => int(id),
                "name" => text(lua, cells::cell(rules, "CIVILIZE", row, 0).unwrap_or("")),
                "aiValue" => number(1),
                "modifier" => number(2),
                "prereq1" => tech(lua, cells::advance(rules, "CIVILIZE", row, 3)),
                "prereq2" => tech(lua, cells::advance(rules, "CIVILIZE", row, 4)),
                "epoch" => number(5),
                "category" => number(6),
                "group" => int(engine::research::tech_group(rules, row).unwrap_or(0) as i64),
                "researched" => truth(w.techs.iter().any(|t| t[row / 8] >> (row % 8) & 1 != 0)),
                _ => Ok(Value::Nil),
            }
        }
        Obj::Leader(id) => leader(lua, w, rules, id, name),
        Obj::Wonder(id) => {
            let at = usize::from(id);
            match name {
                "id" => int(id),
                "name" => text(lua, cells::cell(rules, "IMPROVE", 40 + at, 0).unwrap_or("")),
                "cost" => int(cells::number(rules, "IMPROVE", 40 + at, 1)),
                "prereq" => tech(lua, cells::advance(rules, "IMPROVE", 40 + at, 3)),
                "expires" => tech(lua, rules.wonder_expiry(at)),
                "city" => some(lua, u16::try_from(w.wonders[at]).ok().map(Obj::City)),
                "destroyed" => truth(w.wonders[at] == -2),
                _ => Ok(Value::Nil),
            }
        }
        // There are no ships in the engine: none is under way and none has parts.
        Obj::Spaceship(_) => match name {
            "launched" => truth(false),
            "" => Ok(Value::Nil),
            _ => int(0),
        },
        Obj::Commodity(id) => match name {
            "id" => int(id),
            "name" => {
                let goods = rules.caravan_commodities();
                let own = usize::try_from(id).ok().and_then(|i| goods.get(i).copied());
                text(lua, own.unwrap_or("Food Supplies"))
            }
            _ => Ok(Value::Nil),
        },
        Obj::Route { city: from, at } => {
            let c = city(shared, w, from)?;
            let at = usize::from(at).min(2);
            match name {
                "from" => wrap(lua, Obj::City(from)),
                "to" => some(lua, u16::try_from(c.route_partners[at]).ok().map(Obj::City)),
                "commodity" => wrap(lua, Obj::Commodity(c.route_commodities[at])),
                _ => Ok(Value::Nil),
            }
        }
        Obj::Relation { tribe, which } => {
            let (a, b) = (usize::from(tribe), usize::from(tribe_of(key)?));
            match which {
                0 => int(w.diplomacy[a][b] as i32),
                1 => int(w.ai_state.attitudes[a][b] as i8),
                _ => int(shared.kept(Kept::Reputation, a, b)),
            }
        }
        Obj::Seen { x, y, z } => {
            let i = index(w, x, y, z).ok_or_else(|| Error::runtime("the tile is on no map"))?;
            let civ = usize::from(tribe_of(key)?);
            let civ = civ.checked_sub(1);
            let civ = civ.ok_or_else(|| Error::runtime("Cannot get map data for tribe 0"))?;
            int(w.map.known_improvements[civ].get(i).copied().unwrap_or(0) as i8)
        }
        Obj::Sizes(slot) => {
            int(city(shared, w, slot)?.known_sizes[usize::from(tribe_of(key)?)] as i8)
        }
        Obj::Routes(slot) => {
            let count = i64::from(city(shared, w, slot)?.route_count);
            if name == "#" {
                return int(count);
            }
            let at = whole(key)?;
            some(
                lua,
                (0..count).contains(&at).then_some(Obj::Route {
                    city: slot,
                    at: at as u8,
                }),
            )
        }
        Obj::Dialog(id) => {
            let dialogs = shared.dialogs.lock().unwrap();
            let dialog = dialogs.get(&id);
            let Some(d) = dialog else {
                return Ok(Value::Nil);
            };
            match name {
                "title" => text(lua, &d.title),
                "width" => int(d.width),
                "height" => int(d.height),
                _ => Ok(Value::Nil),
            }
        }
        Obj::Image(_) => match name {
            "width" | "height" => int(0),
            _ => Ok(Value::Nil),
        },
    }
}

fn count(of: impl Iterator<Item = bool>) -> i64 {
    of.filter(|&b| b).count() as i64
}

fn tech(lua: &Lua, advance: Option<usize>) -> Result<Value> {
    some(lua, advance.map(|a| Obj::Tech(a as u8)))
}

fn unit_type(lua: &Lua, w: &WorldState, rules: &Rules, id: usize, name: &str) -> Result<Value> {
    let number = |column| int(cells::number(rules, "UNITS", id, column));
    let mask = |column, without| int(cells::bits(rules, "UNITS_ADVANCED", id, column, without));
    match name {
        "id" => int(id as i64),
        "name" => text(lua, cells::cell(rules, "UNITS", id, 0).unwrap_or("")),
        "domain" => number(c::UNIT_DOMAIN),
        // The original keeps the moves times the road multiplier, and the hit points times ten.
        "move" => {
            int(cells::number(rules, "UNITS", id, c::UNIT_MOVE)
                * i64::from(w.movement_parts(rules)))
        }
        "range" => number(c::UNIT_RANGE),
        "attack" => number(c::UNIT_ATTACK),
        "defense" => number(c::UNIT_DEFENSE),
        "hitpoints" => int(10 * cells::number(rules, "UNITS", id, c::UNIT_HITS)),
        "firepower" => number(c::UNIT_FIRE),
        "cost" => number(c::UNIT_COST),
        "hold" => number(c::UNIT_HOLD),
        "role" => number(c::UNIT_ROLE),
        "flags" => int(rules.unit_flags(id).unwrap_or(0)),
        "prereq" => tech(lua, cells::advance(rules, "UNITS", id, c::UNIT_PREREQ)),
        "expires" => tech(lua, cells::advance(rules, "UNITS", id, c::UNIT_UNTIL)),
        "tribeMayBuild" => mask(c::MASK_TRIBES, 255),
        "notAllowedOnMap" => mask(c::MASK_MAPS, 0),
        "minimumBribe" => int(cells::number(rules, "UNITS_ADVANCED", id, c::MIN_BRIBE)),
        "buildTransport" => mask(c::TRANSPORT_BUILD, 0),
        "useTransport" => mask(c::TRANSPORT_USE, 0),
        "nativeTransport" => mask(c::TRANSPORT_OWN, 0),
        "advancedFlags" => mask(c::FURTHER_FLAGS, 0),
        // Nil where the rules have no such table (*static*, `0x1000dd9c`), and then it cannot be set either.
        "attacksPerTurn" if rules.section("ATTACKS").is_some() => {
            int(cells::number(rules, "ATTACKS", id / 10, id % 10))
        }
        _ => Ok(Value::Nil),
    }
}

fn leader(lua: &Lua, w: &WorldState, rules: &Rules, id: u8, name: &str) -> Result<Value> {
    let row = usize::from(id);
    let civ = (1..8usize).find(|&c| w.ai_state.leader_ids[c] == i16::from(id));
    let entry = civ.and_then(|civ| w.civs.iter().find(|c| usize::from(c.id) == civ));
    let female = civ.is_some_and(|c| w.ai_state.civ_flags[c] & 0x200 != 0);
    let number = |column| int(cells::number(rules, "LEADERS", row, column));
    match name {
        "id" => int(id),
        "name" => {
            let own = entry.and_then(|c| c.names.first().map(String::as_str));
            let table = cells::cell(rules, "LEADERS", row, usize::from(female));
            text(lua, own.or(table).unwrap_or(""))
        }
        "female" => Ok(Value::Boolean(female)),
        "color" => number(3),
        "cityStyle" => number(4),
        "attack" => number(7),
        "expand" => number(8),
        "civilize" => number(9),
        _ => Ok(Value::Nil),
    }
}

/// Of a game without a scenario's parameters.
const NO_GOALS: tot_kit::ScenarioObjectives = tot_kit::ScenarioObjectives {
    protagonist_word: 0,
    decisive_victory: 0,
    marginal_victory: 0,
    marginal_defeat: 0,
    decisive_defeat: 0,
};

/// The names of `@COSMIC`, by their row.
const COSMIC: [&str; 22] = [
    "roadMultiplier",
    "triremeLost",
    "foodEaten",
    "foodRows",
    "shieldRows",
    "settlersEatLow",
    "settlersEatHigh",
    "sizeUnhappiness",
    "riotFactor",
    "sizeAquaduct",
    "sizeSewer",
    "techParadigm",
    "transformBase",
    "supportMonarchy",
    "supportCommunism",
    "supportFundamentalism",
    "communismPalaceDistance",
    "scienceLostFundamentalism",
    "prodChangePenalty",
    "paradropRange",
    "massThrustParadigm",
    "scienceRateFundamentalism",
];

/// The rows of `@COSMIC2` that hold the movement multipliers.
fn multiplier(name: &str) -> Option<&'static str> {
    match name {
        "road" => Some("RoadMultiplier"),
        "railroad" => Some("RailroadMultiplier"),
        "river" => Some("RiverMultiplier"),
        "alpine" => Some("AlpineMultiplier"),
        _ => None,
    }
}

/// The row of `@COSMIC2` that begins with `key`.
fn further(rules: &Rules, key: &str) -> Option<usize> {
    let rows = &rules.section("COSMIC2")?.rows;
    rows.iter()
        .position(|r| r.first().is_some_and(|c| c.trim() == key))
}

fn shelf_get(
    shared: &Shared,
    lua: &Lua,
    w: &WorldState,
    rules: &Rules,
    shelf: &str,
    name: &str,
) -> Result<Value> {
    let calendar = w.calendar.unwrap_or_default();
    let goals = w.scenario_objectives.unwrap_or(NO_GOALS);
    match (shelf, name) {
        ("cosmic", "numberOfUnitTypes") => int(rules.unit_names().len() as i64),
        ("cosmic", "roadMultiplier") | ("multipliers", "aggregate") => int(w.movement_parts(rules)),
        ("cosmic", _) => {
            let row = COSMIC.iter().position(|n| *n == name);
            row.map_or(Ok(Value::Nil), |r| {
                int(cells::number(rules, "COSMIC", r, 0))
            })
        }
        ("multipliers", _) => {
            let row = multiplier(name).and_then(|key| further(rules, key));
            row.map_or(Ok(Value::Nil), |r| {
                int(cells::number(rules, "COSMIC2", r, 2))
            })
        }
        ("game", _) => match name {
            "turnsElapsed" => int(w.turn),
            "gameYear" => int(w.year),
            "gameType" => int(w.game_mode),
            "humanTribe" => some(lua, w.script_person().map(Obj::Tribe)),
            "revealMap" => Ok(Value::Boolean(false)),
            "difficulty" => int(w.difficulty),
            "barbarianActivity" => int(w.seed_word as u8),
            "activeTribes" => int(w.ai_state.alive_mask),
            "humanPlayers" => int(w.human_mask),
            "globalWarming" => int(w.warming.live.warmed),
            "pollution" => int(w.warming.live.polluted),
            "peaceTurns" => int(shared.kept(Kept::Peace, 0, 0)),
            _ => Ok(Value::Nil),
        },
        ("gameRules", "flatWorld") => Ok(Value::Boolean(w.game_flags & 0x8000 != 0)),
        ("params", _) => match name {
            "flags" => int(w.ai_state.scenario_flags.unwrap_or(0) as i16),
            "techParadigm" => int(w.research_settings.scenario.map_or(0, |(p, _)| p)),
            "startingYear" => int(calendar.start_year),
            "yearIncrement" => int(calendar.increment),
            "maxTurns" => int(calendar.maximum_turns),
            "objectivesProtagonist" => some(lua, goals.protagonist().and_then(|p| tribe(p as u16))),
            "decisiveVictory" => int(goals.decisive_victory),
            "marginalVictory" => int(goals.marginal_victory),
            "marginalDefeat" => int(goals.marginal_defeat),
            "decisiveDefeat" => int(goals.decisive_defeat),
            "name" => text(lua, ""),
            _ => Ok(Value::Nil),
        },
        ("compatibility", "activateUnitEveryMove") => {
            let every = shared.every_move.load(std::sync::atomic::Ordering::Relaxed);
            Ok(Value::Boolean(every))
        }
        // The fixes of ToTPP that the engine has as a matter of course; what it lacks reads as not there.
        ("patches", _) => Ok(Value::Boolean(matches!(
            name,
            "LuaScripting" | "LuaScenario" | "MoveUnitEvent" | "Units"
        ))),
        ("mod", "premadeMap") => Ok(Value::Boolean(true)),
        _ => Ok(Value::Nil),
    }
}

/// How an object is printed, with ToTPP's own words.
pub fn name(shared: &Shared, lua: &Lua, w: &WorldState, of: &Value) -> Result<String> {
    let Some(obj) = object(of) else {
        return Ok(String::new());
    };
    let of = wrap(lua, obj)?;
    let field = |key: &str| -> Result<String> {
        let key = Value::String(lua.create_string(key)?);
        Ok(match get(shared, lua, w, &of, &key)? {
            Value::Integer(n) => n.to_string(),
            Value::String(s) => text_of(&s.as_bytes()),
            inner => match object(&inner) {
                Some(Obj::Tribe(id)) => id.to_string(),
                Some(_) => {
                    let key = Value::String(lua.create_string("name")?);
                    match get(shared, lua, w, &inner, &key)? {
                        Value::String(s) => text_of(&s.as_bytes()),
                        _ => "nil".into(),
                    }
                }
                None => "nil".into(),
            },
        })
    };
    let (kind, fields): (&str, &[&str]) = match obj {
        Obj::Tile { .. } => (
            "Tile",
            &["x", "y", "z", "terrainType", "owner", "improvements"],
        ),
        Obj::Terrain { .. } => (
            "Terrain",
            &[
                "name", "map", "type", "resource", "food", "shields", "trade",
            ],
        ),
        Obj::BaseTerrain { .. } => (
            "BaseTerrain",
            &["name", "abbrev", "map", "type", "moveCost", "defense"],
        ),
        Obj::Map(_) => ("Map", &["id", "width", "height"]),
        Obj::Unit(_) => (
            "Unit",
            &["type", "owner", "damage", "moveSpent", "x", "y", "z"],
        ),
        Obj::City(_) => ("City", &["name", "size", "x", "y", "z"]),
        Obj::Tribe(_) => ("Tribe", &["id", "name", "leader", "money"]),
        Obj::UnitType(_) => ("UnitType", &["id", "name", "domain", "attack", "defense"]),
        Obj::Improvement(_) => ("Improvement", &["id", "name", "cost"]),
        Obj::Tech(_) => ("Tech", &["id", "name"]),
        Obj::Leader(_) => ("Leader", &["id", "name"]),
        Obj::Wonder(_) => ("Wonder", &["id", "name", "cost"]),
        Obj::Commodity(_) => ("Commodity", &["id", "name"]),
        _ => (obj.kind(), &[]),
    };
    let mut parts = Vec::new();
    for name in fields {
        parts.push(format!("{name}={}", field(name)?));
    }
    Ok(format!("{kind}<{}>", parts.join(", ")))
}

/// Sets one name of an object or a shelf.
pub fn set(
    shared: &Shared,
    lua: &Lua,
    w: &mut WorldState,
    of: &Value,
    key: &Value,
    value: &Value,
) -> Result<()> {
    // The names are plain ASCII.
    let name = match key {
        Value::String(s) => Some(s.as_bytes()),
        _ => None,
    };
    let name = (name.as_deref()).map_or("", |s| std::str::from_utf8(s).unwrap_or(""));
    let Some(obj) = object(of) else {
        let shelf = match of {
            Value::String(s) => text_of(&s.as_bytes()),
            _ => return Err(expected("object", of)),
        };
        return shelf_set(shared, w, &shelf, name, value);
    };
    let refused = || Err(no_such(name, obj.kind()));
    let number = || whole(value);
    let mut city_changed = None;
    match obj {
        Obj::Tile { x, y, z } => {
            let i = index(w, x, y, z).ok_or_else(|| Error::runtime("the tile is on no map"))?;
            match name {
                "terrainType" => w.map.terrain[i] = (number()? & 15) as u8,
                "baseTerrain" | "terrain" => {
                    let (map, kind, resource) = match object(value) {
                        Some(Obj::BaseTerrain { map, kind }) if name == "baseTerrain" => {
                            (map, kind, None)
                        }
                        Some(Obj::Terrain {
                            map,
                            kind,
                            resource,
                        }) if name == "terrain" => (map, kind, Some(resource)),
                        _ => return Err(expected(name, value)),
                    };
                    if map != z {
                        return Err(Error::runtime("Terrain is not valid for this map"));
                    }
                    // The ground changes only if the resource can (`0x1000c8b8`).
                    let other = |r: u8| usize::from(r) != w.script_resource(i);
                    let own = w.script_has_resources(z.into());
                    if !own && resource.is_some_and(other) {
                        return Err(Error::runtime("Custom resources are not enabled"));
                    }
                    w.map.terrain[i] = kind;
                    if let Some(resource) = resource {
                        w.script_set_resource(i, resource);
                    }
                }
                "river" => w.map.river[i] = truth(value),
                "owner" => {
                    w.map.owner[i] = match value {
                        Value::Nil => 0xf,
                        _ => tribe_of(value)?,
                    }
                }
                "improvements" => w.script_improvements(i, number()? as u8),
                "fertility" => {
                    w.map.fertility[i] = w.map.fertility[i] & 0xf0 | (number()? & 15) as u8
                }
                "landmass" => w.map.landmass[i] = number()? as u8,
                "visibility" => w.map.visible[i] = number()? as u8,
                _ => return refused(),
            }
        }
        Obj::Terrain {
            map,
            kind,
            resource,
        } => {
            let column = match name {
                "food" => c::GROUND_YIELD,
                "shields" => c::GROUND_YIELD + 1,
                "trade" => c::GROUND_YIELD + 2,
                _ => return refused(),
            };
            let amount = number()?;
            // Found first: the rules are copied to be changed while somebody else holds them.
            let row = yield_row(&shared.rules(), w, (map, kind, resource));
            shared.write_cell("TERRAIN", row, column, amount.to_string());
        }
        Obj::BaseTerrain { map, kind } => {
            let row = ground_row(map, kind);
            let yes = |on: bool| if on { "yes" } else { "no" }.to_string();
            let becomes = || match (value, object(value)) {
                (Value::Nil, _) => Ok("no".to_string()),
                (_, Some(Obj::BaseTerrain { map: other, kind })) if other == map => Ok(
                    cells::ground_letters(&shared.rules(), ground_row(map, kind)),
                ),
                _ => Err(Error::runtime("Terrain is not valid for this map")),
            };
            let (column, text) = match name {
                "moveCost" => (c::GROUND_MOVE, number()?.to_string()),
                "defense" => (c::GROUND_DEFENSE, number()?.to_string()),
                "canIrrigate" => (c::IRRIGATE, yes(truth(value))),
                "irrigateTo" => (c::IRRIGATE, becomes()?),
                "irrigateBonus" => (c::IRRIGATE + 1, number()?.to_string()),
                "irrigateTurns" => (c::IRRIGATE + 2, number()?.to_string()),
                "irrigateAI" => (c::IRRIGATE + 3, number()?.to_string()),
                "canMine" => (c::MINE, yes(truth(value))),
                "mineTo" => (c::MINE, becomes()?),
                "mineBonus" => (c::MINE + 1, number()?.to_string()),
                "mineTurns" => (c::MINE + 2, number()?.to_string()),
                "mineAI" => (c::MINE + 3, number()?.to_string()),
                "transformTo" => (c::TRANSFORM, becomes()?),
                "impassable" => (c::CLOSED, yes(truth(value))),
                _ => return refused(),
            };
            shared.write_cell("TERRAIN", row, column, text);
        }
        Obj::Unit(slot) => {
            let slot = usize::from(slot);
            let rules = shared.rules();
            let Some(u) = w.units.get(slot).filter(|u| u.id != 0) else {
                // The one just lost: its record is read a last time, and what is written there is gone with it.
                return Ok(());
            };
            let all = w.movement_allowance(&rules, u.type_id.into(), u.owner, u.damage);
            let u = &mut w.units[slot];
            match name {
                "veteran" => u.veteran = truth(value),
                "homeCity" => {
                    u.home = match (value, object(value)) {
                        (Value::Nil, _) => engine::NO_HOME,
                        (_, Some(Obj::City(id))) => id,
                        _ => return Err(expected("city", value)),
                    }
                }
                "owner" => u.owner = tribe_of(value)?,
                // A script can heal more than was hurt; the record would go below zero, here it stops there (*policy*).
                "damage" => u.damage = number()?.clamp(0, 255) as u8,
                "moveSpent" => u.moves_left = (i64::from(all) - number()?.max(0)).max(0) as u32,
                "order" => u.orders = number()? as u8,
                "attributes" => {
                    let bits = number()?;
                    (u.paradropped, u.moved) = (bits & 0x10 != 0, bits & 0x40 != 0);
                    (u.veteran, u.automated) = (bits & 0x2000 != 0, bits & 0x8000 != 0);
                }
                "carriedBy" => {
                    u.carrier = match (value, object(value)) {
                        (Value::Nil, _) => None,
                        (_, Some(Obj::Unit(ship))) => Some(ship),
                        _ => return Err(expected("unit", value)),
                    }
                }
                "gotoTile" => {
                    let Some(Obj::Tile { x, y, .. }) = object(value) else {
                        return Err(expected("tile", value));
                    };
                    // Both words are the unit's own map's.
                    let map = engine::several_maps::map_of(u.y);
                    (u.orders, u.goto) = (engine::goto::GOTO, Some((x, row_on(map, y))));
                }
                "domainSpec" => u.work = number()? as u8,
                "visibility" => w.script_set_noticed(slot, number()? as u8),
                "attackSpent" => w.set_attacks_made(slot, number()? as u8),
                _ => return refused(),
            }
        }
        Obj::City(slot) => {
            let i = usize::from(slot);
            let Some(c) = w.cities.get_mut(i).filter(|c| c.city_id != 0) else {
                return Ok(());
            };
            match name {
                "name" => match value {
                    Value::String(s) => c.name = text_of(&s.as_bytes()).chars().take(15).collect(),
                    _ => return Err(expected("string", value)),
                },
                "size" => {
                    c.size = u16::from(number()? as u8);
                    city_changed = Some(i);
                }
                "owner" => c.owner = u16::from(tribe_of(value)?),
                "originalOwner" => c.original_owner = tribe_of(value)?,
                "currentProduction" => {
                    c.building = item_number(value)
                        .ok_or_else(|| expected("unittype, improvement or wonder", value))?
                }
                "turnsSinceCapture" => shared.keep(Kept::Held, i, 0, number()?),
                "knownTo" => c.known_to = number()? as u8,
                "attributes" => c.flags = number()? as u32,
                "shields" => c.shield_box = number()? as u16,
                "food" => c.food_box = number()? as u16,
                "specialists" => c.specialists = number()? as u32,
                "workers" => c.worked = number()? as u32,
                _ => return refused(),
            }
        }
        Obj::Tribe(id) => {
            let t = usize::from(id);
            match name {
                "isHuman" => {
                    return Err(Error::runtime(
                        "the seats of a game are not a script's to change",
                    ))
                }
                "money" => w.treasury[t] = number()? as i32,
                "numTechs" => w.research[t].acquired = number()? as u8,
                "government" => w.script_government(&shared.rules(), id, number()? as u8),
                "betrayals" => w.ai_state.reputation[t] = number()? as u8,
                "patience" => w.script_set_patience(id, number()? as i8),
                "researching" => {
                    w.research[t].target = match (value, object(value)) {
                        (Value::Nil, _) => -1,
                        (_, Some(Obj::Tech(id))) => id.into(),
                        _ => return Err(expected("tech", value)),
                    }
                }
                "researchProgress" => w.research[t].progress = number()? as i16,
                "futureTechs" => w.research[t].future = number()? as u8,
                "name" | "adjective" => {
                    let Value::String(s) = value else {
                        return Err(expected("string", value));
                    };
                    let own = text_of(&s.as_bytes());
                    let Some(civ) = w.civs.iter_mut().find(|c| c.id == id) else {
                        return Ok(());
                    };
                    let at = if name == "name" { 1 } else { 2 };
                    if let Some(entry) = civ.names.get_mut(at) {
                        *entry = own.clone();
                    }
                    if at == 1 {
                        civ.plural = own;
                    }
                }
                _ => return refused(),
            }
        }
        Obj::UnitType(id) => return set_unit_type(shared, w, id.into(), name, value),
        Obj::Improvement(id) => {
            let (column, text) = match name {
                "cost" => (1, number()?.to_string()),
                "upkeep" => (2, number()?.to_string()),
                "prereq" => (3, letters(value)?),
                _ => return refused(),
            };
            shared.write_cell("IMPROVE", id.into(), column, text);
        }
        Obj::Wonder(id) => {
            let row = usize::from(id);
            let (table, row, column, text) = match name {
                "cost" => ("IMPROVE", 40 + row, 1, number()?.to_string()),
                "prereq" => ("IMPROVE", 40 + row, 3, letters(value)?),
                "expires" => ("ENDWONDER", row, 0, letters(value)?),
                "city" => {
                    w.wonders[row] = match (value, object(value)) {
                        (Value::Nil, _) => -1,
                        (_, Some(Obj::City(id))) => id as i16,
                        _ => return Err(expected("city", value)),
                    };
                    return Ok(());
                }
                _ => return refused(),
            };
            shared.write_cell(table, row, column, text);
        }
        Obj::Tech(id) => {
            let row = usize::from(id);
            let (table, column, text) = match name {
                "aiValue" => ("CIVILIZE", 1, number()?.to_string()),
                "modifier" => ("CIVILIZE", 2, number()?.to_string()),
                "prereq1" => ("CIVILIZE", 3, letters(value)?),
                "prereq2" => ("CIVILIZE", 4, letters(value)?),
                "epoch" => ("CIVILIZE", 5, number()?.to_string()),
                "category" => ("CIVILIZE", 6, number()?.to_string()),
                "group" => ("CIVILIZE2", 0, number()?.to_string()),
                _ => return refused(),
            };
            shared.write_cell(table, row, column, text);
        }
        Obj::Leader(id) => {
            let row = usize::from(id);
            let column = match name {
                "color" => 3,
                "cityStyle" => 4,
                "attack" => 7,
                "expand" => 8,
                "civilize" => 9,
                "name" => {
                    let Value::String(s) = value else {
                        return Err(expected("string", value));
                    };
                    let civ = (1..8usize).find(|&c| w.ai_state.leader_ids[c] == i16::from(id));
                    let entry =
                        civ.and_then(|n| w.civs.iter_mut().find(|c| usize::from(c.id) == n));
                    if let Some(own) = entry.and_then(|c| c.names.first_mut()) {
                        *own = text_of(&s.as_bytes());
                    }
                    return Ok(());
                }
                _ => return refused(),
            };
            shared.write_cell("LEADERS", row, column, number()?.to_string());
        }
        Obj::Relation { tribe, which } => {
            let (a, b) = (usize::from(tribe), usize::from(tribe_of(key)?));
            match which {
                0 => w.diplomacy[a][b] = number()? as u32,
                1 => w.ai_state.attitudes[a][b] = number()? as u8,
                _ => shared.keep(Kept::Reputation, a, b, i64::from(number()? as i8)),
            }
        }
        Obj::Seen { x, y, z } => {
            let i = index(w, x, y, z).ok_or_else(|| Error::runtime("the tile is on no map"))?;
            let civ = usize::from(tribe_of(key)?).checked_sub(1);
            let civ = civ.ok_or_else(|| Error::runtime("Cannot set map data for tribe 0"))?;
            if let Some(byte) = w.map.known_improvements[civ].get_mut(i) {
                *byte = number()? as u8;
            }
        }
        Obj::Sizes(slot) => {
            let civ = usize::from(tribe_of(key)?);
            if let Some(c) = w.cities.get_mut(usize::from(slot)) {
                c.known_sizes[civ] = number()? as u8;
            }
        }
        Obj::Dialog(id) => {
            let mut dialogs = shared.dialogs.lock().unwrap();
            let Some(d) = dialogs.get_mut(&id) else {
                return Ok(());
            };
            match name {
                "title" => match value {
                    Value::String(s) => d.title = text_of(&s.as_bytes()),
                    _ => return Err(expected("string", value)),
                },
                "width" => d.width = whole(value)?,
                "height" => d.height = whole(value)?,
                _ => return refused(),
            }
        }
        _ => return refused(),
    }
    if let Some(city) = city_changed {
        // The citizens find work again, as after growth.
        w.refresh_city_totals(&shared.rules(), city, false);
    }
    let _ = lua;
    Ok(())
}

fn letters(value: &Value) -> Result<String> {
    match (value, object(value)) {
        (Value::Nil, _) => Ok("nil".into()),
        (_, Some(Obj::Tech(id))) => Ok(cells::letters(Some(id.into()))),
        _ => Err(expected("tech", value)),
    }
}

fn set_unit_type(
    shared: &Shared,
    w: &WorldState,
    id: usize,
    name: &str,
    value: &Value,
) -> Result<()> {
    let number = || whole(value);
    let mask = |wide: usize| -> Result<String> { Ok(format!("{:0wide$b}", number()? as u16)) };
    let (table, column, text) = match name {
        "domain" => ("UNITS", c::UNIT_DOMAIN, number()?.to_string()),
        "move" => {
            let steps = i64::from(w.movement_parts(&shared.rules())).max(1);
            ("UNITS", c::UNIT_MOVE, format!("{}.", number()? / steps))
        }
        "range" => ("UNITS", c::UNIT_RANGE, number()?.to_string()),
        "attack" => ("UNITS", c::UNIT_ATTACK, format!("{}a", number()?)),
        "defense" => ("UNITS", c::UNIT_DEFENSE, format!("{}d", number()?)),
        "hitpoints" => ("UNITS", c::UNIT_HITS, format!("{}h", number()? / 10)),
        "firepower" => ("UNITS", c::UNIT_FIRE, format!("{}f", number()?)),
        "cost" => ("UNITS", c::UNIT_COST, number()?.to_string()),
        "hold" => ("UNITS", c::UNIT_HOLD, number()?.to_string()),
        "role" => ("UNITS", c::UNIT_ROLE, number()?.to_string()),
        "flags" => ("UNITS", c::UNIT_FLAGS, mask(15)?),
        "prereq" => ("UNITS", c::UNIT_PREREQ, letters(value)?),
        "expires" => ("UNITS", c::UNIT_UNTIL, letters(value)?),
        "tribeMayBuild" => ("UNITS_ADVANCED", c::MASK_TRIBES, mask(8)?),
        "notAllowedOnMap" => ("UNITS_ADVANCED", c::MASK_MAPS, mask(8)?),
        "minimumBribe" => ("UNITS_ADVANCED", c::MIN_BRIBE, number()?.to_string()),
        "buildTransport" => ("UNITS_ADVANCED", c::TRANSPORT_BUILD, mask(16)?),
        "useTransport" => ("UNITS_ADVANCED", c::TRANSPORT_USE, mask(16)?),
        "nativeTransport" => ("UNITS_ADVANCED", c::TRANSPORT_OWN, mask(16)?),
        "advancedFlags" => ("UNITS_ADVANCED", c::FURTHER_FLAGS, mask(8)?),
        "attacksPerTurn" if shared.rules().section("ATTACKS").is_some() => {
            let attacks = (number()? as u8).to_string();
            shared.write_cell("ATTACKS", id / 10, id % 10, attacks);
            return Ok(());
        }
        _ => return Err(no_such(name, "unit type")),
    };
    shared.write_cell(table, id, column, text);
    Ok(())
}

fn shelf_set(
    shared: &Shared,
    w: &mut WorldState,
    shelf: &str,
    name: &str,
    value: &Value,
) -> Result<()> {
    let number = || whole(value);
    let refused = || Err(no_such(name, &format!("civ.{shelf}")));
    match (shelf, name) {
        ("cosmic", _) => {
            let Some(row) = COSMIC.iter().position(|n| *n == name) else {
                return refused();
            };
            shared.write_cell("COSMIC", row, 0, number()?.to_string());
        }
        // Kept in the rules' own table; a file that has no such row gets one.
        ("multipliers", _) => {
            let Some(key) = multiplier(name) else {
                return refused();
            };
            let row = further(&shared.rules(), key);
            let row =
                row.unwrap_or_else(|| shared.add_row("COSMIC2", vec![key.into(), "1".into()]));
            shared.write_cell("COSMIC2", row, 2, number()?.to_string());
        }
        ("game", _) => match name {
            "turnsElapsed" => w.turn = number()? as i16,
            "gameYear" => w.year = number()? as i16,
            "difficulty" => w.difficulty = number()? as u8,
            "barbarianActivity" => w.seed_word = w.seed_word & 0xff00 | number()? as u8 as u16,
            "peaceTurns" => shared.keep(Kept::Peace, 0, 0, number()?),
            "revealMap" => {
                if truth(value) {
                    w.map.visible.iter_mut().for_each(|v| *v = 0xff);
                }
            }
            _ => return refused(),
        },
        ("gameRules", "flatWorld") => {
            w.game_flags = w.game_flags & 0x7fff | u16::from(truth(value)) << 15;
        }
        ("params", _) => {
            let mut calendar = w.calendar.unwrap_or_default();
            let mut goals = w.scenario_objectives.unwrap_or(NO_GOALS);
            match name {
                "flags" => w.ai_state.scenario_flags = Some(number()? as u16),
                "maxTurns" => calendar.maximum_turns = number()? as i16,
                "yearIncrement" => calendar.increment = number()? as i16,
                "decisiveVictory" => goals.decisive_victory = number()? as i16,
                "marginalVictory" => goals.marginal_victory = number()? as i16,
                "marginalDefeat" => goals.marginal_defeat = number()? as i16,
                "decisiveDefeat" => goals.decisive_defeat = number()? as i16,
                "objectivesProtagonist" => goals.protagonist_word = tribe_of(value)?.into(),
                "techParadigm" => {
                    if let Some((paradigm, _)) = &mut w.research_settings.scenario {
                        *paradigm = number()? as i16;
                    }
                }
                "name" => {}
                _ => return refused(),
            }
            if w.calendar.is_some() {
                w.calendar = Some(calendar);
            }
            if w.scenario_objectives.is_some() {
                w.scenario_objectives = Some(goals);
            }
        }
        ("compatibility", "activateUnitEveryMove") => {
            let on = truth(value);
            shared
                .every_move
                .store(on, std::sync::atomic::Ordering::Relaxed);
        }
        _ => return refused(),
    }
    Ok(())
}
