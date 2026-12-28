//! The Lua scripts of scenarios made with ToTPP, the Test of Time Patch Project by TheNamelessOne: Lua 5.3 in a sandbox
//! (`machine`) and the `civ.*` interface (`objects`, `acts`), whose contract is `docs/refs/totpp-api-zerobrane.lua`.
//! Where the description is silent the behaviour was read in `TOTPP.dll`; such places say *static*. All code is ours, the
//! modules `civlua` and `functions` too.
//!
//! **Safety.** Scripts are strangers'. They get Lua's `string`, `table`, `math`, `utf8` and `coroutine`; no files, no
//! programs, no native or compiled code; a bound on instructions and on memory. A script that fails or runs over ends
//! with a sentence to the player, and the game goes on.
//!
//! **The same game twice.** Draws and the clock come from the game's seed, and `pairs` has one order, so a checkpoint that
//! replays the inputs finds the scripts where they were.

#![forbid(unsafe_code)]

mod acts;
mod cells;
mod machine;
mod objects;
mod pattern;
#[cfg(test)]
mod tests;

use std::cell::RefCell;
use std::sync::atomic::{AtomicU32, Ordering::Relaxed};
use std::sync::{Arc, Mutex};

use engine::scripts::{Answer, Board, Hook, ScriptFiles, ScriptHost, ScriptNews, ScriptSource};
use mlua::{Function, IntoLuaMulti, Lua, MultiValue, Table, Value};
use tot_kit::Rules;

use acts::Ground;
use machine::Shared;
use objects::{wrap, Obj};

/// The hooks a script may take, as it names them.
pub(crate) const HOOKS: [&str; 31] = [
    "onTurn",
    "onUnitKilled",
    "onSave",
    "onLoad",
    "onScenarioLoaded",
    "onNegotiation",
    "onSchism",
    "onCityTaken",
    "onCityProduction",
    "onCentauriArrival",
    "onCityDestroyed",
    "onBribeUnit",
    "onGameEnds",
    "onKeyPress",
    "onActivateUnit",
    "onCanFoundCity",
    "onCityFounded",
    "onInitiateCombat",
    "onResolveCombat",
    "onCanBuild",
    "onDrawTile",
    "onCalculateCityYield",
    "onChooseDefender",
    "onCaravanArrives",
    "onGetRushBuyCost",
    "onGetFormattedDate",
    "onUseNuclearWeapon",
    "onSelectMusic",
    "onTribeTurnBegin",
    "onTribeTurnEnd",
    "onCityProcessingComplete",
];

/// How deep hooks may call for each other.
const DEEP: u32 = 16;
/// After so many failures a hook is left alone.
const FAILURES: u32 = 50;

/// The scripts of `files` for an engine's game.
pub fn source(files: ScriptFiles) -> ScriptSource {
    ScriptSource {
        files: Arc::new(files),
        start: |files, seed| Arc::new(LuaHost::new(files, seed)),
    }
}

pub struct LuaHost {
    shared: Arc<Shared>,
    lua: Lua,
    /// Where the prelude finds the functions that reach the world, while a hook runs.
    way: Table,
    hooks: Table,
    depth: AtomicU32,
    failures: Mutex<std::collections::BTreeMap<&'static str, u32>>,
}

impl LuaHost {
    pub fn new(files: Arc<ScriptFiles>, seed: u64) -> Self {
        let shared = Arc::new(Shared::new(files, seed));
        let (lua, way, hooks) = machine::build(&shared).expect("our own prelude runs");
        Self {
            shared,
            lua,
            way,
            hooks,
            depth: AtomicU32::new(0),
            failures: Mutex::default(),
        }
    }

    /// What the scripts have printed, the last lines of it.
    pub fn printed(&self) -> Vec<String> {
        self.shared
            .printed
            .lock()
            .unwrap()
            .iter()
            .cloned()
            .collect()
    }

    /// The instructions the last call took.
    pub fn work(&self) -> u64 {
        self.shared.spent()
    }

    /// Runs `f` with the way to the world open.
    fn with_world<R>(
        &self,
        board: Board<'_>,
        f: impl FnOnce() -> mlua::Result<R>,
    ) -> mlua::Result<R> {
        let ground = RefCell::new(match board {
            Board::Play(w) => Ground::Play(w),
            Board::Look(w) => Ground::Look(w),
        });
        let (ground, shared) = (&ground, &*self.shared);
        let names = ["get", "set", "act", "can", "name"];
        let mut before = Vec::new();
        for name in names {
            before.push(self.way.raw_get::<Value>(name)?);
        }
        let result = self.lua.scope(|scope| {
            let way = &self.way;
            way.raw_set(
                "get",
                scope.create_function(move |lua, (of, key): (Value, Value)| {
                    objects::get(shared, lua, ground.borrow().look(), &of, &key)
                })?,
            )?;
            way.raw_set(
                "set",
                scope.create_function(move |lua, (of, key, value): (Value, Value, Value)| {
                    let mut ground = ground.borrow_mut();
                    objects::set(shared, lua, ground.play()?, &of, &key, &value)
                })?,
            )?;
            way.raw_set(
                "act",
                scope.create_function(move |lua, (name, args): (String, MultiValue)| {
                    acts::act(shared, lua, &mut ground.borrow_mut(), &name, &args)
                })?,
            )?;
            way.raw_set(
                "can",
                scope.create_function(move |_, (of, name): (Value, String)| {
                    Ok(objects::object(&of).is_some_and(|o| o.has_method(&name)))
                })?,
            )?;
            way.raw_set(
                "name",
                scope.create_function(move |lua, of: Value| {
                    let name = objects::name(shared, lua, ground.borrow().look(), &of)?;
                    acts::string(lua, &name)
                })?,
            )?;
            f()
        });
        for (name, value) in names.into_iter().zip(before) {
            self.way.raw_set(name, value)?;
        }
        result
    }

    /// The sentence to the player, once for each trouble.
    fn trouble(&self, hook: &'static str, why: &mlua::Error) {
        let what = machine::first_line(why);
        let place = if hook.is_empty() {
            "at the start"
        } else {
            hook
        };
        let mut failures = self.failures.lock().unwrap();
        let count = failures.entry(hook).or_insert(0);
        *count += 1;
        let gone = !hook.is_empty() && (self.shared.exhausted() || *count >= FAILURES);
        if gone {
            let _ = self.hooks.raw_set(hook, Value::Nil);
        }
        let end = if gone {
            "The game goes on without it."
        } else {
            "The game goes on."
        };
        if self
            .shared
            .troubles
            .lock()
            .unwrap()
            .insert(format!("{place} {what} {gone}"))
        {
            let text = format!("A script of this scenario failed ({place}): {what}\n{end}");
            self.shared.tell(ScriptNews::Trouble(text));
        }
    }

    fn run(&self, hook: Hook<'_>) -> mlua::Result<Answer> {
        let lua = &self.lua;
        let tribe = |id: u8| wrap(lua, Obj::Tribe(id));
        let unit = |slot: usize| wrap(lua, Obj::Unit(slot as u16));
        let city = |slot: usize| wrap(lua, Obj::City(slot as u16));
        let two = |a: Value, b: Value| MultiValue::from_vec(vec![a, b]);
        let one = |a: Value| MultiValue::from_vec(vec![a]);
        let call = |name: &str, args: MultiValue| -> mlua::Result<Value> {
            let f: Option<Function> = self.hooks.raw_get(name)?;
            f.map_or(Ok(Value::Nil), |f| f.call(args))
        };
        let nothing = || ().into_lua_multi(lua);
        let value = match hook {
            Hook::Start => {
                machine::entry(lua, &self.shared)?.call::<()>(())?;
                return Ok(Answer::None);
            }
            Hook::ScenarioLoaded => call("onScenarioLoaded", nothing()?)?,
            Hook::Load(text) => call("onLoad", acts::string(lua, text)?.into_lua_multi(lua)?)?,
            Hook::Save => call("onSave", nothing()?)?,
            Hook::Turn(turn) => call("onTurn", turn.into_lua_multi(lua)?)?,
            Hook::UnitKilled { loser, winner } => {
                call("onUnitKilled", two(unit(loser)?, unit(winner)?))?
            }
            Hook::CityTaken { city: taken, from } => {
                call("onCityTaken", two(city(taken)?, tribe(from)?))?
            }
            Hook::CityProduction {
                city: at,
                item,
                unit: made,
            } => {
                let made = match made {
                    Some(made) => unit(made)?,
                    None => wrap(lua, objects::item(item))?,
                };
                call("onCityProduction", two(city(at)?, made))?
            }
            // The function it may give back is for a founding that is called off; here the city is only founded once it
            // has its name.
            Hook::CityFounded { city: new } => call("onCityFounded", one(city(new)?))?,
            Hook::CityDestroyed { city: lost } => call("onCityDestroyed", one(city(lost)?))?,
            Hook::BribeUnit { unit: bought, from } => {
                call("onBribeUnit", two(unit(bought)?, tribe(from)?))?
            }
            // To give nothing back is to say no, as in ToTPP (*static*, `0x100137ad`, `0x10013b22`).
            Hook::Negotiation { talker, listener } => {
                let answer = call("onNegotiation", two(tribe(talker)?, tribe(listener)?))?;
                return Ok(Answer::Yes(objects::truth(&answer)));
            }
            Hook::Schism(victim) => {
                let answer = call("onSchism", one(tribe(victim)?))?;
                return Ok(Answer::Yes(objects::truth(&answer)));
            }
        };
        Ok(acts::answer(&value))
    }
}

/// The name of a hook in the scripts; none for the files themselves.
fn hook_name(hook: &Hook<'_>) -> &'static str {
    match hook {
        Hook::Start => "",
        Hook::ScenarioLoaded => "onScenarioLoaded",
        Hook::Load(_) => "onLoad",
        Hook::Save => "onSave",
        Hook::Turn(_) => "onTurn",
        Hook::UnitKilled { .. } => "onUnitKilled",
        Hook::CityTaken { .. } => "onCityTaken",
        Hook::CityProduction { .. } => "onCityProduction",
        Hook::CityFounded { .. } => "onCityFounded",
        Hook::CityDestroyed { .. } => "onCityDestroyed",
        Hook::BribeUnit { .. } => "onBribeUnit",
        Hook::Negotiation { .. } => "onNegotiation",
        Hook::Schism(_) => "onSchism",
    }
}

impl ScriptHost for LuaHost {
    fn call(&self, board: Board<'_>, hook: Hook<'_>) -> Answer {
        let name = hook_name(&hook);
        if !name.is_empty() && self.hooks.raw_get::<Value>(name).is_ok_and(|f| f.is_nil()) {
            return Answer::None;
        }
        let depth = self.depth.fetch_add(1, Relaxed);
        if depth == 0 {
            self.shared.begin();
        }
        if let (Hook::CityDestroyed { city }, Board::Play(world)) = (hook, &board) {
            self.shared.remember_city(world, city);
        }
        let moment = matches!(board, Board::Look(_)).then(|| self.shared.moment());
        let answer = if depth >= DEEP {
            Ok(Answer::None)
        } else {
            self.with_world(board, || self.run(hook))
        };
        if let Some(moment) = moment {
            self.shared.back_to(moment);
        }
        let answer = answer.unwrap_or_else(|why| {
            self.trouble(name, &why);
            Answer::None
        });
        self.depth.fetch_sub(1, Relaxed);
        answer
    }

    fn set_rules(&self, rules: &Rules) {
        self.shared.set_rules(rules.clone());
    }

    fn new_rules(&self) -> Option<Rules> {
        self.shared.new_rules()
    }

    fn turn_of(&self, civ: u8) {
        self.shared.current_tribe.store(civ.into(), Relaxed);
    }

    fn news(&self) -> Vec<ScriptNews> {
        std::mem::take(&mut self.shared.news.lock().unwrap())
    }
}
