//! The functions of `civ`, and the methods that are the same by another name.

use std::sync::atomic::Ordering::Relaxed;

use engine::scripts::ScriptNews;
use engine::several_maps::row_on;
use engine::WorldState;
use mlua::{Error, Lua, MultiValue, Result, Value};

use crate::machine::{bytes_of, text_of, Dialog, Shared, HOME};
use crate::objects::{expected, index, object, tribe_of, truth, whole, wrap, Obj};

pub const ACTS: [&str; 58] = [
    "addImprovement",
    "canEnter",
    "captureCity",
    "createCity",
    "createUnit",
    "deleteCity",
    "deleteUnit",
    "destroyWonder",
    "enableTechGroup",
    "endGame",
    "getActiveUnit",
    "getAtlasDimensions",
    "getBaseTerrain",
    "getCity",
    "getCommodity",
    "getCurrentTile",
    "getCurrentTribe",
    "getGameYear",
    "getImprovement",
    "getMap",
    "getOpenCity",
    "getPlayerTribe",
    "getTech",
    "getTerrain",
    "getTile",
    "getToTDir",
    "getTribe",
    "getTurn",
    "getUnit",
    "getUnitType",
    "getWonder",
    "giveTech",
    "hasImprovement",
    "hasTech",
    "isBaseTerrain",
    "isCity",
    "isDialog",
    "isImage",
    "isImprovement",
    "isLeader",
    "isMap",
    "isTech",
    "isTerrain",
    "isTile",
    "isTradeRoute",
    "isTribe",
    "isUnit",
    "isUnitType",
    "isWonder",
    "killTribe",
    "makeAggression",
    "playMusic",
    "playSound",
    "playVideo",
    "removeImprovement",
    "sleep",
    "takeTech",
    "teleportUnit",
];

/// `civ.ui`.
pub const SCREEN: [&str; 10] = [
    "centerView",
    "createDialog",
    "loadImage",
    "loadTerrain",
    "redrawMap",
    "redrawTile",
    "setZoom",
    "text",
    "zoomIn",
    "zoomOut",
];

/// Methods, by the name they have on their object.
pub const METHODS: [&str; 27] = [
    "getBaseTerrain",
    "copyDefaultResources",
    "hasImprovement",
    "addImprovement",
    "removeImprovement",
    "relocate",
    "canBuild",
    "addTradeRoute",
    "popTradeRoute",
    "removeTradeRoute",
    "remove",
    "activate",
    "teleport",
    "hasTech",
    "giveTech",
    "takeTech",
    "kill",
    "enableTechGroup",
    "canEnter",
    "destroy",
    "getPixel",
    "addText",
    "addCheckbox",
    "addOption",
    "addImage",
    "getCheckboxState",
    "show",
];

fn error(text: impl Into<String>) -> Error {
    Error::runtime(text.into())
}

/// The world as an act finds it: the game's own, or one that may only be looked at.
pub enum Ground<'a> {
    Play(&'a mut WorldState),
    Look(&'a WorldState),
}

impl Ground<'_> {
    pub fn look(&self) -> &WorldState {
        match self {
            Ground::Play(w) => w,
            Ground::Look(w) => w,
        }
    }

    pub fn play(&mut self) -> Result<&mut WorldState> {
        match self {
            Ground::Play(w) => Ok(w),
            Ground::Look(_) => Err(error("the game only asks here: nothing can be changed")),
        }
    }
}

struct Args<'a>(&'a MultiValue);

impl Args<'_> {
    fn value(&self, at: usize) -> &Value {
        self.0.get(at).unwrap_or(&Value::Nil)
    }
    fn object(&self, at: usize) -> Option<Obj> {
        object(self.value(at))
    }
    fn whole(&self, at: usize) -> Result<i64> {
        whole(self.value(at)).map_err(|e| error(format!("bad argument #{} ({e})", at + 1)))
    }
    fn wrong<T>(&self, at: usize, what: &str) -> Result<T> {
        Err(error(format!(
            "bad argument #{}: {}",
            at + 1,
            expected(what, self.value(at))
        )))
    }
    fn tribe(&self, at: usize) -> Result<u8> {
        tribe_of(self.value(at)).or_else(|_| self.wrong(at, "tribe"))
    }
    fn city(&self, w: &WorldState, at: usize) -> Result<usize> {
        match self.object(at) {
            Some(Obj::City(id)) if usize::from(id) < w.cities.len() => Ok(id.into()),
            _ => self.wrong(at, "city"),
        }
    }
    fn unit(&self, at: usize) -> Result<usize> {
        match self.object(at) {
            Some(Obj::Unit(id)) => Ok(id.into()),
            _ => self.wrong(at, "unit"),
        }
    }
    fn unit_type(&self, at: usize) -> Result<u8> {
        match self.object(at) {
            Some(Obj::UnitType(id)) => Ok(id),
            _ => self.wrong(at, "unittype"),
        }
    }
    fn tech(&self, at: usize) -> Result<usize> {
        match self.object(at) {
            Some(Obj::Tech(id)) => Ok(id.into()),
            _ => self.wrong(at, "tech"),
        }
    }
    fn wonder(&self, at: usize) -> Result<usize> {
        match self.object(at) {
            Some(Obj::Wonder(id)) => Ok(id.into()),
            _ => self.wrong(at, "wonder"),
        }
    }
    fn improvement(&self, at: usize) -> Result<usize> {
        match self.object(at) {
            Some(Obj::Improvement(id)) => Ok(id.into()),
            _ => self.wrong(at, "improvement"),
        }
    }
    /// A place of the world.
    fn place(&self, at: usize) -> Result<(u16, u16)> {
        match self.object(at) {
            Some(Obj::Tile { x, y, z }) => Ok((x, row_on(z.into(), y))),
            _ => self.wrong(at, "tile"),
        }
    }
    /// A map, by itself or by its number.
    fn map(&self, w: &WorldState, at: usize) -> Result<u8> {
        let id = match self.object(at) {
            Some(Obj::Map(id)) => id.into(),
            Some(_) => return self.wrong(at, "map"),
            None => self.whole(at)?,
        };
        match u8::try_from(id) {
            Ok(id) if usize::from(id) < w.map.maps().max(1) => Ok(id),
            _ => Err(error(format!("there is no map {id}"))),
        }
    }
    fn dialog(&self) -> Result<u32> {
        match self.object(0) {
            Some(Obj::Dialog(id)) => Ok(id),
            _ => self.wrong(0, "dialog"),
        }
    }
    fn text(&self, lua: &Lua, at: usize) -> Result<String> {
        match lua.coerce_string(self.value(at).clone())? {
            Some(s) => Ok(text_of(&s.as_bytes())),
            None => self.wrong(at, "string"),
        }
    }
}

/// The number of a kind, for `isCity` and the others; `None` for a name that is no such question.
fn is_kind(name: &str, of: Option<Obj>) -> Option<bool> {
    let kind = name.strip_prefix("is")?;
    Some(of.is_some_and(|o| o.kind().eq_ignore_ascii_case(kind)))
}

type Many = Result<MultiValue>;

fn one(value: Value) -> Many {
    Ok(MultiValue::from_vec(vec![value]))
}

/// A void function gives nothing back.
fn none() -> Many {
    Ok(MultiValue::new())
}

pub fn act(
    shared: &Shared,
    lua: &Lua,
    ground: &mut Ground<'_>,
    name: &str,
    args: &MultiValue,
) -> Many {
    let a = Args(args);
    let w = ground.look();
    let give = |obj: Option<Obj>| one(obj.map_or(Ok(Value::Nil), |o| wrap(lua, o))?);
    let yes = |b: bool| one(Value::Boolean(b));
    let int = |n: i64| one(Value::Integer(n));
    // An object by its number, or nothing where there is none.
    let numbered = |below: usize, make: fn(u8) -> Obj| {
        let id = a.whole(0)?;
        give((0..below as i64).contains(&id).then(|| make(id as u8)))
    };
    if let Some(is) = is_kind(name, a.object(0)) {
        return yes(is);
    }
    match name {
        "getTile" => {
            let (x, y, z) = (a.whole(0)?, a.whole(1)?, a.whole(2)?);
            let place = (u16::try_from(x), u16::try_from(y), u8::try_from(z));
            let (Ok(x), Ok(y), Ok(z)) = place else {
                return give(None);
            };
            // Two tiles beside each other in a row are two apart: the others do not exist.
            let there = (x ^ y) & 1 == 0 && index(w, x, y, z).is_some();
            give(there.then_some(Obj::Tile { x, y, z }))
        }
        "getUnit" => {
            let id = usize::try_from(a.whole(0)?).ok();
            let id = id.filter(|&i| w.units.get(i).is_some_and(|u| u.id != 0));
            give(id.map(|i| Obj::Unit(i as u16)))
        }
        "getCity" => {
            let id = usize::try_from(a.whole(0)?).ok();
            let id = id.filter(|&i| w.cities.get(i).is_some_and(|c| c.city_id != 0));
            give(id.map(|i| Obj::City(i as u16)))
        }
        "nextUnit" => {
            let from = (a.whole(0)? + 1) as usize;
            let next = (from..w.units.len()).find(|&i| w.units[i].id != 0);
            step(lua, next, |i| Obj::Unit(i as u16))
        }
        "nextCity" => {
            let from = (a.whole(0)? + 1) as usize;
            let next = (from..w.cities.len()).find(|&i| w.cities[i].city_id != 0);
            step(lua, next, |i| Obj::City(i as u16))
        }
        "getTribe" => numbered(8, Obj::Tribe),
        "getUnitType" => numbered(shared.rules().unit_names().len(), Obj::UnitType),
        "getImprovement" => numbered(40, Obj::Improvement),
        "getTech" => numbered(w.advances(&shared.rules()).max(100), Obj::Tech),
        "getWonder" => numbered(28, Obj::Wonder),
        "getMap" => numbered(w.map.maps().max(1), Obj::Map),
        "getCommodity" => {
            let id = a.whole(0)?;
            give((-1..16).contains(&id).then_some(Obj::Commodity(id as i8)))
        }
        "getBaseTerrain" => {
            let (map, kind) = (a.map(w, 0)?, a.whole(1)?);
            give((0..16).contains(&kind).then_some(Obj::BaseTerrain {
                map,
                kind: kind as u8,
            }))
        }
        "getTerrain" => {
            let (map, kind, resource) = (a.map(w, 0)?, a.whole(1)?, a.whole(2)?);
            terrain(lua, map, kind, resource)
        }
        "terrainOf" => match a.object(0) {
            Some(Obj::Map(map)) => terrain(lua, map, a.whole(1)?, a.whole(2)?),
            Some(Obj::BaseTerrain { map, kind }) => terrain(lua, map, kind.into(), a.whole(1)?),
            _ => a.wrong(0, "map"),
        },
        "copyDefaultResources" => {
            let map = a.map(w, 0)?;
            ground.play()?.script_own_resources(map.into());
            none()
        }
        "getAtlasDimensions" => Ok(MultiValue::from_vec(vec![
            Value::Integer(2 * w.map.stored_w as i64),
            Value::Integer(w.map.stored_h as i64),
            Value::Integer(w.map.maps().max(1) as i64),
        ])),
        "getToTDir" => one(Value::String(lua.create_string(HOME)?)),
        "getTurn" => int(w.turn.into()),
        "getGameYear" => int(w.year.into()),
        "getPlayerTribe" => give(w.script_person().map(Obj::Tribe)),
        "getCurrentTribe" => {
            let current = shared.current_tribe.load(Relaxed);
            give(
                u8::try_from(current)
                    .ok()
                    .filter(|c| *c < 8)
                    .map(Obj::Tribe),
            )
        }
        "getActiveUnit" => {
            let active = usize::try_from(shared.active_unit.load(Relaxed)).ok();
            let active = active.filter(|&i| w.units.get(i).is_some_and(|u| u.id != 0));
            give(active.map(|i| Obj::Unit(i as u16)))
        }
        // The tile the active unit stands on; nobody's cursor is known here.
        "getCurrentTile" => {
            let active = usize::try_from(shared.active_unit.load(Relaxed)).ok();
            let unit = active.and_then(|i| w.units.get(i)).filter(|u| u.id != 0);
            give(unit.map(|u| crate::objects::tile_at(u.x, u.y)))
        }
        "getOpenCity" => give(None),
        "hasImprovement" => {
            let city = a.city(w, 0)?;
            yes(w.cities[city].has_building(a.improvement(1)?))
        }
        "hasTech" => {
            let (civ, tech) = (usize::from(a.tribe(0)?), a.tech(1)?);
            yes(w.techs[civ]
                .get(tech / 8)
                .is_some_and(|b| b >> (tech % 8) & 1 != 0))
        }
        "canEnter" => {
            // Whether the rules leave the ground open to the type (`0x57073a`), and nothing more.
            let (kind, (x, y)) = (a.unit_type(0)?, a.place(1)?);
            let rules = shared.rules();
            let anywhere = rules.unit_advanced_flags(kind.into()) & 0x10 != 0;
            let tile = w.map.stored_index(x, y);
            let open = |i| !engine::terrain_work::impassable(&rules, w.map.ground(i));
            yes(anywhere || tile.is_some_and(open))
        }
        "resolveCombat" => {
            let lives = |at: usize| -> Result<bool> {
                let u = crate::objects::unit(w, a.unit(at)? as u16)?;
                Ok(crate::objects::hit_points(&shared.rules(), &u) > 0)
            };
            yes(lives(0)? && lives(1)?)
        }
        // What onChooseDefender is handed (`0x100093ec`).
        "chooseDefender" => {
            let at = a.place(0)?;
            let attacker = match a.value(1) {
                Value::Nil => None,
                _ => Some(a.unit(1)?),
            };
            let unit = w.script_default_defender(&shared.rules(), at, attacker);
            give(unit.map(|i| Obj::Unit(i as u16)))
        }
        "canBuild" => {
            let city = a.city(w, 0)?;
            let Some(item) = crate::objects::item_number(a.value(1)) else {
                return a.wrong(1, "unittype, improvement or wonder");
            };
            let civ = (w.cities[city].owner & 15) as u8;
            // The rules alone: what onCanBuild is handed too (`0x10009455`).
            yes(w.can_build_by_rules(&shared.rules(), civ, city, item))
        }

        "createUnit" => {
            let (kind, civ, at) = (a.unit_type(0)?, a.tribe(1)?, a.place(2)?);
            let made = ground
                .play()?
                .script_create_unit(&shared.rules(), kind, civ, at);
            give(made.map(|i| Obj::Unit(i as u16)))
        }
        "deleteUnit" | "teleportUnit" | "teleport" | "activate" => {
            let unit = a.unit(0)?;
            let w = ground.play()?;
            match name {
                "deleteUnit" => w.script_delete_unit(unit),
                "activate" => {
                    if let Some(u) = w.units.get_mut(unit).filter(|u| u.id != 0) {
                        u.orders = engine::unit_orders::NONE;
                        u.automated = false;
                        shared.active_unit.store(unit as i64, Relaxed);
                    }
                }
                _ => w.script_teleport(&shared.rules(), unit, a.place(1)?),
            }
            none()
        }
        "giveTech" | "takeTech" => {
            let (civ, tech) = (a.tribe(0)?, a.tech(1)?);
            let w = ground.play()?;
            match name {
                "giveTech" => w.script_give_advance(&shared.rules(), civ, tech),
                _ => w.script_take_advance(&shared.rules(), civ, tech, truth(a.value(2))),
            }
            none()
        }
        "enableTechGroup" => {
            let (civ, group, state) = (a.tribe(0)?, a.whole(1)?, a.whole(2)?);
            if !(0..8).contains(&group) {
                return Err(error("`techGroup` value should be between 0 and 7."));
            }
            if !(0..3).contains(&state) {
                return Err(error("`techCode` value should be between 0 and 2."));
            }
            ground
                .play()?
                .script_tech_group(civ, group as usize, state as u8);
            none()
        }
        "makeAggression" => {
            let (who, whom) = (a.tribe(0)?, a.tribe(1)?);
            ground.play()?.script_aggression(&shared.rules(), who, whom);
            none()
        }
        "killTribe" | "kill" => {
            let civ = a.tribe(0)?;
            ground.play()?.script_kill_civ(civ);
            none()
        }
        "createCity" => {
            let (civ, at) = (a.tribe(0)?, a.place(1)?);
            let made = ground.play()?.script_create_city(&shared.rules(), civ, at);
            give(made.map(|i| Obj::City(i as u16)))
        }
        "captureCity" => {
            let (city, civ) = (a.city(w, 0)?, a.tribe(1)?);
            shared.remember_city(w, city);
            ground
                .play()?
                .script_capture_city(&shared.rules(), city, civ);
            none()
        }
        "deleteCity" => {
            let city = a.city(w, 0)?;
            shared.remember_city(w, city);
            ground.play()?.script_delete_city(&shared.rules(), city);
            none()
        }
        "addImprovement" | "removeImprovement" => {
            let (city, building) = (a.city(w, 0)?, a.improvement(1)?);
            let stands = name == "addImprovement";
            ground.play()?.script_building(city, building, stands);
            none()
        }
        "destroyWonder" | "destroy" => {
            let wonder = a.wonder(0)?;
            ground.play()?.wonders[wonder] = -2;
            none()
        }
        "endGame" => {
            let screens = truth(a.value(0));
            ground.play()?.script_end_game(screens);
            none()
        }
        "relocate" => {
            let (city, at) = (a.city(w, 0)?, a.place(1)?);
            yes(ground.play()?.script_relocate_city(city, at))
        }
        "addTradeRoute" => {
            let (from, to) = (a.city(w, 0)?, a.city(w, 1)?);
            let Some(Obj::Commodity(goods)) = a.object(2) else {
                return a.wrong(2, "commodity");
            };
            if !ground.play()?.script_add_route(from, to, goods) {
                return Err(error(
                    "Cannot add trade route, the maximum number per city is 3.",
                ));
            }
            none()
        }
        "popTradeRoute" | "removeTradeRoute" | "remove" => {
            let (city, at) = match (name, a.object(0)) {
                ("remove", Some(Obj::Route { city, at })) => (usize::from(city), at.into()),
                ("removeTradeRoute", _) => (a.city(w, 0)?, a.whole(1)?),
                _ => {
                    let city = a.city(w, 0)?;
                    (city, i64::from(w.cities[city].route_count) - 1)
                }
            };
            // To take the last of none is no failure.
            if !ground.play()?.script_remove_route(city, at) && name != "popTradeRoute" {
                return Err(error(format!(
                    "Cannot remove trade route {at}, it is not in use."
                )));
            }
            none()
        }

        "playSound" => {
            shared.tell(ScriptNews::Sound(a.text(lua, 0)?));
            none()
        }
        "playMusic" => {
            use engine::events::Music;
            let music = match a.value(0) {
                Value::String(_) => Music::File(a.text(lua, 0)?),
                _ => Music::Track(i32::try_from(a.whole(0)?).unwrap_or(0)),
            };
            shared.tell(ScriptNews::Music(music));
            none()
        }
        // Nobody hears or sees these here.
        "sleep" | "playVideo" | "ui.centerView" | "ui.redrawMap" | "ui.redrawTile"
        | "ui.setZoom" | "ui.zoomIn" | "ui.zoomOut" => none(),
        "ui.loadTerrain" => {
            let map = a.whole(0)?;
            let sheets = [a.text(lua, 1)?, a.text(lua, 2)?];
            let map = usize::try_from(map).ok().filter(|&map| map < 4);
            let map = map.ok_or_else(|| error("there is no such map"))?;
            if sheets.iter().all(|s| s.len() <= 1000) {
                shared.grounds.lock().unwrap().insert(map, sheets);
            }
            none()
        }
        // Whether there is such a picture is the client's to say: ToTPP stops the script where there is none, here the box
        // comes without it.
        "ui.loadImage" => {
            let file = a.text(lua, 0)?;
            let given = (1..5).any(|i| !matches!(a.value(i), Value::Nil));
            let part = if given {
                let mut part = [0; 4];
                for (i, n) in part.iter_mut().enumerate() {
                    *n = u32::try_from(a.whole(i + 1)?).or_else(|_| a.wrong(i + 1, "size"))?;
                }
                Some(part)
            } else {
                None
            };
            let picture = engine::scripts::ScriptPicture { file, part };
            let id = shared.image(picture);
            let id = id.ok_or_else(|| error("too many pictures"))?;
            give(Some(Obj::Image(id)))
        }
        "getPixel" => int(0),
        // Each text begins a line of its own (*static*, `0x1000aada`).
        "ui.text" => {
            let lines = (0..args.len())
                .map(|i| a.text(lua, i))
                .collect::<Result<Vec<_>>>()?;
            shared.tell(ScriptNews::Text(lines.join("\n")));
            none()
        }
        "ui.createDialog" => {
            let id = shared.next_dialog.fetch_add(1, Relaxed) as u32;
            shared.dialogs.lock().unwrap().insert(id, Dialog::default());
            give(Some(Obj::Dialog(id)))
        }
        "addText" | "addOption" | "addCheckbox" | "addImage" | "getCheckboxState" | "asks"
        | "show" => dialog(shared, lua, name, &a),
        _ => Err(error(format!("civ.{name} is not known here"))),
    }
}

fn step(lua: &Lua, found: Option<usize>, make: fn(usize) -> Obj) -> Many {
    let Some(i) = found else {
        return Ok(MultiValue::from_vec(vec![
            Value::Integer(i64::MAX / 2),
            Value::Nil,
        ]));
    };
    Ok(MultiValue::from_vec(vec![
        Value::Integer(i as i64),
        wrap(lua, make(i))?,
    ]))
}

fn terrain(lua: &Lua, map: u8, kind: i64, resource: i64) -> Many {
    let there = (0..16).contains(&kind) && (0..3).contains(&resource);
    if !there {
        return Err(error("No such resource"));
    }
    one(wrap(
        lua,
        Obj::Terrain {
            map,
            kind: kind as u8,
            resource: resource as u8,
        },
    )?)
}

/// The boxes of a script (*static*, `0x1000b137` onward). `show` gives the number of the option chosen, 0 where there is
/// none. Where nobody can be asked the first option is taken, as the box has it marked when it opens. How the person is
/// asked is in the prelude: the hook waits there, and comes here with the answer.
fn dialog(shared: &Shared, lua: &Lua, name: &str, a: &Args<'_>) -> Many {
    let id = a.dialog()?;
    let mut dialogs = shared.dialogs.lock().unwrap();
    let d = dialogs
        .get_mut(&id)
        .ok_or_else(|| error("Dialog is already closed"))?;
    match name {
        "addText" => d.text.push(a.text(lua, 1)?),
        "addOption" => d.options.push((a.whole(2)?, a.text(lua, 1)?)),
        "addCheckbox" => d
            .boxes
            .push((a.whole(2)?, a.text(lua, 1)?, truth(a.value(3)))),
        "addImage" => {
            let Some(Obj::Image(id)) = a.object(1) else {
                return a.wrong(1, "image");
            };
            if d.pictures.len() < super::machine::PICTURES {
                d.pictures.extend(shared.picture(id));
            }
        }
        "asks" => return one(Value::Boolean(d.asks())),
        "getCheckboxState" => {
            let which = a.whole(1)?;
            let state = d.boxes.iter().find(|b| b.0 == which).is_some_and(|b| b.2);
            return one(Value::Boolean(state));
        }
        _ => {
            if d.shown {
                return Err(error("Dialog is already closed"));
            }
            d.shown = true;
            if let Some(chosen) = d.chosen {
                d.pictures = Vec::new();
                let answer = d.options.get(chosen).map_or(0, |o| o.0);
                (d.text, d.options) = (Vec::new(), Vec::new());
                return one(Value::Integer(answer));
            }
            let answer = d.options.first().map_or(0, |o| o.0);
            let title = Some(d.title.trim()).filter(|t| !t.is_empty());
            let lines = title.into_iter().chain(d.text.iter().map(String::as_str));
            let mut told = lines.collect::<Vec<_>>().join("\n");
            if let Some((_, chosen)) = d.options.first().filter(|_| d.options.len() > 1) {
                told += &format!("\n{chosen}");
            }
            // What it holds is no longer needed; only its boxes can still be asked.
            (d.text, d.options) = (Vec::new(), Vec::new());
            let pictures = std::mem::take(&mut d.pictures);
            drop(dialogs);
            shared.tell(if pictures.is_empty() {
                ScriptNews::Text(told)
            } else {
                ScriptNews::Pictured(told, pictures)
            });
            return one(Value::Integer(answer));
        }
    }
    none()
}

/// A value as a hook gives it back.
pub fn answer(value: &Value) -> engine::scripts::Answer {
    use engine::scripts::Answer;
    match value {
        Value::Boolean(b) => Answer::Yes(*b),
        Value::String(s) => Answer::Text(text_of(&s.as_bytes())),
        _ => Answer::None,
    }
}

/// A text for Lua.
pub fn string(lua: &Lua, text: &str) -> Result<Value> {
    Ok(Value::String(lua.create_string(bytes_of(text))?))
}
