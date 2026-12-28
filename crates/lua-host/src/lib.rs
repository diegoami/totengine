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
use std::collections::HashMap;
use std::sync::atomic::{AtomicU32, Ordering::Relaxed};
use std::sync::{Arc, Mutex};

use engine::scripts::{
    Answer, Board, Dice, Hook, Rolled, Round, ScriptFiles, ScriptHost, ScriptNews, ScriptSource,
};
use engine::WorldState;
use mlua::thread::ThreadStatus;
use mlua::{Function, IntoLuaMulti, Lua, MultiValue, Table, Thread, Value};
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

/// The last wonder's number as a city's item, below 0.
const LAST_WONDER: i32 = 67;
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

/// A battle a script takes round by round.
struct Fight {
    rounds: Thread,
    dice: Dice,
    units: (usize, usize),
}

pub struct LuaHost {
    shared: Arc<Shared>,
    lua: Lua,
    /// Where the prelude finds the functions that reach the world, while a hook runs.
    way: Table,
    hooks: Table,
    /// The functions a script gets handed for what the game would do.
    defaults: Table,
    /// The battles under way that scripts take round by round, the innermost last.
    fights: Mutex<Vec<Fight>>,
    /// What onCanBuild has said of each item of a city, from item -67 on, until something happens.
    may_build: Mutex<HashMap<usize, Vec<Option<bool>>>>,
    depth: AtomicU32,
    failures: Mutex<std::collections::BTreeMap<&'static str, u32>>,
}

impl LuaHost {
    pub fn new(files: Arc<ScriptFiles>, seed: u64) -> Self {
        let shared = Arc::new(Shared::new(files, seed));
        let (lua, way, hooks, defaults) = machine::build(&shared).expect("our own prelude runs");
        Self {
            shared,
            lua,
            way,
            hooks,
            defaults,
            fights: Mutex::default(),
            may_build: Mutex::default(),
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

    /// Lets the script of the battle under way say what the next round is to be (`0x10013418`).
    fn round(&self, last: Option<Rolled>) -> mlua::Result<Round> {
        let mut fights = self.fights.lock().unwrap();
        let Some(Fight {
            rounds,
            dice,
            units,
        }) = fights.pop()
        else {
            return Ok(Round::Over);
        };
        // The script's own code may bring about another battle.
        drop(fights);
        let lua = &self.lua;
        let unit = |slot: usize| wrap(lua, Obj::Unit(slot as u16));
        let given = match last {
            None => MultiValue::new(),
            Some(last) => {
                let result = lua.create_table()?;
                let winner = if last.attacker_won { units.0 } else { units.1 };
                result.set("winner", unit(winner)?)?;
                result.set("attackerRoll", last.attacker)?;
                result.set("defenderRoll", last.defender)?;
                result.set("reroll", last.reroll)?;
                MultiValue::from_vec(vec![Value::Table(result)])
            }
        };
        let said: MultiValue = rounds.resume(given)?;
        if rounds.status() != ThreadStatus::Resumable {
            return Ok(Round::Over);
        }
        let value = |at: usize| said.get(at).unwrap_or(&Value::Nil);
        let round = if objects::truth(value(0)) {
            Round::Own
        } else {
            // What it leaves out stays as the battle began.
            let number = |at: usize, or: i32| match value(at) {
                Value::Nil => Ok(or),
                given => {
                    objects::whole(given).map(|n| n.clamp(i32::MIN.into(), i32::MAX.into()) as i32)
                }
            };
            Round::Fight(Dice {
                attacker: number(1, dice.attacker)?,
                attacker_power: number(2, dice.attacker_power)?,
                defender: number(3, dice.defender)?,
                defender_power: number(4, dice.defender_power)?,
            })
        };
        self.fights.lock().unwrap().push(Fight {
            rounds,
            dice,
            units,
        });
        Ok(round)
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
            Hook::TribeTurnBegin { turn, civ } => call(
                "onTribeTurnBegin",
                two(Value::Integer(turn.into()), tribe(civ)?),
            )?,
            Hook::CitiesDone { turn, civ } => {
                let args = two(Value::Integer(turn.into()), tribe(civ)?);
                call("onCityProcessingComplete", args)?
            }
            Hook::TribeTurnEnd { turn, civ } => call(
                "onTribeTurnEnd",
                two(Value::Integer(turn.into()), tribe(civ)?),
            )?,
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
            Hook::ActivateUnit { unit: at, repeats } => {
                // The game chose it, not a key or the mouse.
                let args = [unit(at)?, Value::Boolean(false), Value::Boolean(repeats)];
                call("onActivateUnit", MultiValue::from_vec(args.into()))?
            }
            // To give nothing back is to say no, as in ToTPP (`0x1001367a`).
            Hook::GameEnds(reason) => {
                let answer = call("onGameEnds", one(Value::Integer(reason.into())))?;
                return Ok(Answer::Yes(objects::truth(&answer)));
            }
            Hook::CanBuild { city: at, item } => {
                let args = MultiValue::from_vec(vec![
                    Value::Function(self.defaults.raw_get("canBuild")?),
                    city(at)?,
                    wrap(lua, objects::item(item))?,
                ]);
                let answer = call("onCanBuild", args)?;
                return Ok(Answer::Yes(objects::truth(&answer)));
            }
            Hook::InitiateCombat {
                attacker,
                defender,
                dice,
                surprise,
            } => {
                let args = MultiValue::from_vec(vec![
                    unit(attacker)?,
                    unit(defender)?,
                    Value::Integer(dice.attacker.into()),
                    Value::Integer(dice.attacker_power.into()),
                    Value::Integer(dice.defender.into()),
                    Value::Integer(dice.defender_power.into()),
                    Value::Boolean(surprise),
                ]);
                // Anything but a coroutine leaves the battle to the game.
                let Value::Thread(rounds) = call("onInitiateCombat", args)? else {
                    return Ok(Answer::Yes(false));
                };
                let mut fights = self.fights.lock().unwrap();
                if self.depth.load(Relaxed) == 1 {
                    // One the game has broken off is over.
                    fights.clear();
                }
                fights.push(Fight {
                    rounds,
                    dice,
                    units: (attacker, defender),
                });
                return Ok(Answer::Yes(true));
            }
            Hook::Round(last) => return self.round(last).map(Answer::Round),
            // The game's own function says whether both live (`0x1000939a`).
            Hook::ResolveCombat { attacker, defender } => {
                let args = MultiValue::from_vec(vec![
                    Value::Function(self.defaults.raw_get("resolveCombat")?),
                    unit(defender)?,
                    unit(attacker)?,
                ]);
                let answer = call("onResolveCombat", args)?;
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
        Hook::TribeTurnBegin { .. } => "onTribeTurnBegin",
        Hook::CitiesDone { .. } => "onCityProcessingComplete",
        Hook::TribeTurnEnd { .. } => "onTribeTurnEnd",
        Hook::UnitKilled { .. } => "onUnitKilled",
        Hook::CityTaken { .. } => "onCityTaken",
        Hook::CityProduction { .. } => "onCityProduction",
        Hook::CityFounded { .. } => "onCityFounded",
        Hook::CityDestroyed { .. } => "onCityDestroyed",
        Hook::BribeUnit { .. } => "onBribeUnit",
        Hook::Negotiation { .. } => "onNegotiation",
        Hook::Schism(_) => "onSchism",
        Hook::InitiateCombat { .. } | Hook::Round(_) => "onInitiateCombat",
        Hook::ResolveCombat { .. } => "onResolveCombat",
        Hook::CanBuild { .. } => "onCanBuild",
        Hook::ActivateUnit { .. } => "onActivateUnit",
        Hook::GameEnds(_) => "onGameEnds",
    }
}

impl ScriptHost for LuaHost {
    fn call(&self, board: Board<'_>, hook: Hook<'_>) -> Answer {
        let name = hook_name(&hook);
        if let Hook::ActivateUnit { unit, .. } = hook {
            self.shared.active_unit.store(unit as i64, Relaxed);
        }
        if !name.is_empty() && self.hooks.raw_get::<Value>(name).is_ok_and(|f| f.is_nil()) {
            return Answer::None;
        }
        if matches!(board, Board::Play(_)) {
            self.forget();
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

    fn may_build(&self, world: &WorldState, city: usize, item: i32) -> Option<bool> {
        if self
            .hooks
            .raw_get::<Value>("onCanBuild")
            .is_ok_and(|f| f.is_nil())
        {
            return None;
        }
        let at = usize::try_from(item + LAST_WONDER).ok()?;
        if let Some(said) = self.may_build.lock().unwrap().get(&city) {
            return said.get(at).copied().flatten();
        }
        // All items of the city at once: to open the way to the world costs more than most answers.
        let count = LAST_WONDER as usize + self.shared.rules().unit_names().len();
        let moment = self.shared.moment();
        self.shared.begin();
        let depth = self.depth.fetch_add(1, Relaxed);
        let mut said = vec![None; count];
        let answers = self.with_world(Board::Look(world), || {
            for (at, said) in said.iter_mut().enumerate() {
                let item = at as i32 - LAST_WONDER;
                if depth < DEEP {
                    if let Answer::Yes(may) = self.run(Hook::CanBuild { city, item })? {
                        *said = Some(may);
                    }
                }
            }
            Ok(())
        });
        self.depth.fetch_sub(1, Relaxed);
        self.shared.back_to(moment);
        if let Err(why) = answers {
            self.trouble("onCanBuild", &why);
        }
        let answer = said.get(at).copied().flatten();
        self.may_build.lock().unwrap().insert(city, said);
        answer
    }

    fn forget(&self) {
        self.may_build.lock().unwrap().clear();
    }

    fn turn_of(&self, civ: u8) {
        self.forget();
        self.shared.current_tribe.store(civ.into(), Relaxed);
        self.shared.active_unit.store(-1, Relaxed);
    }

    fn news(&self) -> Vec<ScriptNews> {
        std::mem::take(&mut self.shared.news.lock().unwrap())
    }
}
