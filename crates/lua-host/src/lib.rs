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
use std::collections::{HashMap, VecDeque};
use std::sync::atomic::{AtomicU32, AtomicUsize, Ordering::Relaxed};
use std::sync::{Arc, Mutex};

use engine::scripts::{
    Answer, Board, Dice, Hook, Rolled, Round, ScriptFiles, ScriptHost, ScriptNews, ScriptQuestion,
    ScriptSource, Whom,
};
use engine::WorldState;
use mlua::thread::ThreadStatus;
use mlua::{FromLua, Function, IntoLuaMulti, Lua, MultiValue, Table, Thread, Value};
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

/// A hook that has asked the person something.
struct Waiting {
    thread: Thread,
    hook: &'static str,
    /// The city whose yield it is to say.
    city: Option<usize>,
    dialog: u32,
    /// Whose turn it was and which unit was the active one.
    tribe: i64,
    unit: i64,
}

#[derive(Default)]
struct Failures {
    count: std::collections::BTreeMap<&'static str, u32>,
    gone: std::collections::BTreeSet<&'static str>,
}

/// Answers that need not be asked for twice.
#[derive(Default)]
struct Kept {
    /// Of onCanBuild, for each item of a city from -67 on.
    may_build: HashMap<usize, Vec<Option<bool>>>,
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
    /// What was answered until something happens, for each of [`Whom`].
    kept: [Mutex<Kept>; 3],
    /// For whom the scripts are asked, as its place in `kept`.
    whom: AtomicUsize,
    /// The hooks that wait for the person's answer, the oldest first.
    waiting: Mutex<VecDeque<Waiting>>,
    depth: AtomicU32,
    /// How often each hook has failed, and those left alone since: when a person asks, and in the game itself.
    failures: [Mutex<Failures>; 2],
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
            waiting: Mutex::default(),
            kept: Default::default(),
            whom: AtomicUsize::new(0),
            depth: AtomicU32::new(0),
            failures: Default::default(),
        }
    }

    /// Runs a hook from its start or from where it asked something, up to its end, with what it gives back, or its next
    /// question.
    fn go_on(
        &self,
        hook: &'static str,
        city: Option<usize>,
        thread: Thread,
        args: MultiValue,
    ) -> mlua::Result<Option<MultiValue>> {
        let before: Value = self.way.raw_get("thread")?;
        self.way.raw_set("thread", thread.clone())?;
        let said = thread.resume::<MultiValue>(args);
        self.way.raw_set("thread", before)?;
        let said = said?;
        if thread.status() != ThreadStatus::Resumable {
            return Ok(Some(said));
        }
        let ours: Table = self.defaults.raw_get("waits")?;
        let dialog = match (said.front(), said.get(1).map(objects::object)) {
            (Some(Value::Table(mark)), Some(Some(Obj::Dialog(id)))) if *mark == ours => id,
            // As Lua says of a hook that is no coroutine, which it is not in ToTPP.
            _ => {
                return Err(mlua::Error::runtime(
                    "attempt to yield from outside a coroutine",
                ))
            }
        };
        let mut waiting = self.waiting.lock().unwrap();
        waiting.push_back(Waiting {
            thread,
            hook,
            city,
            dialog,
            tribe: self.shared.current_tribe.load(Relaxed),
            unit: self.shared.active_unit.load(Relaxed),
        });
        Ok(None)
    }

    /// Whether the scripts have a function for this hook that is not left alone.
    fn listens(&self, part: usize, hook: &str) -> bool {
        // The files themselves are no hook.
        hook.is_empty()
            || !self.failures[part].lock().unwrap().gone.contains(hook)
                && (self.hooks.raw_get::<Value>(hook)).is_ok_and(|f| !f.is_nil())
    }

    /// The place in `failures`. What an order is asked for counts with the looks: it may be refused, and then a replay does
    /// not know of it.
    fn part(&self) -> usize {
        usize::from(self.whom.load(Relaxed) == Whom::Game as usize)
    }

    /// Something happens, and what cities may build can be another thing after it. Battles, deaths and units taken in hand
    /// leave the answers as they are, for the eyes and for the computer players, who fight before they build: it is asked
    /// anew where it is ordered, for each city as its turn comes, and when a civ's turn begins or a city changes.
    fn forget_after(&self, hook: &Hook<'_>) {
        use Hook::*;
        self.forget(Whom::Order);
        let passing = matches!(
            hook,
            ActivateUnit { .. }
                | InitiateCombat { .. }
                | Round(_)
                | ResolveCombat { .. }
                | UnitKilled { .. }
                | ChooseDefender { .. }
                | CityYield { .. }
                | Negotiation { .. }
        );
        if !passing {
            self.forget(Whom::Game);
            self.forget(Whom::Looks);
        }
    }

    fn forget_all(&self) {
        for kept in &self.kept {
            *kept.lock().unwrap() = Kept::default();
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
                scope.create_function(
                    move |lua, (name, args): (mlua::LuaString, MultiValue)| {
                        let name = name.to_str()?;
                        acts::act(shared, lua, &mut ground.borrow_mut(), &name, &args)
                    },
                )?,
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
        self.way.raw_set("stale", true)?;
        result
    }

    /// The sentence to the player, once for each trouble.
    fn trouble(&self, part: usize, hook: &'static str, why: &mlua::Error) {
        let what = machine::first_line(why);
        let place = if hook.is_empty() {
            "at the start"
        } else {
            hook
        };
        let mut failures = self.failures[part].lock().unwrap();
        let count = failures.count.entry(hook).or_insert(0);
        *count += 1;
        let gone = !hook.is_empty() && (self.shared.exhausted() || *count >= FAILURES);
        if gone {
            failures.gone.insert(hook);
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

    fn run(&self, hook: Hook<'_>, asks: bool) -> mlua::Result<Answer> {
        let lua = &self.lua;
        let tribe = |id: u8| wrap(lua, Obj::Tribe(id));
        let unit = |slot: usize| wrap(lua, Obj::Unit(slot as u16));
        let city = |slot: usize| wrap(lua, Obj::City(slot as u16));
        let two = |a: Value, b: Value| MultiValue::from_vec(vec![a, b]);
        let one = |a: Value| MultiValue::from_vec(vec![a]);
        let call = |name: &'static str, args: MultiValue| -> mlua::Result<Value> {
            let f: Option<Function> = self.hooks.raw_get(name)?;
            let Some(f) = f else {
                return Ok(Value::Nil);
            };
            // Whoever waits for what the hook gives back cannot wait for the person as well.
            if asks && hook_tells(&hook) {
                self.go_on(name, None, lua.create_thread(f)?, args)?;
                return Ok(Value::Nil);
            }
            f.call(args)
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
            Hook::UseNuclearWeapon {
                unit: at,
                at: place,
            } => {
                let tile = wrap(lua, objects::tile_at(place.0, place.1))?;
                let answer = call("onUseNuclearWeapon", two(unit(at)?, tile))?;
                return Ok(Answer::Yes(objects::truth(&answer)));
            }
            Hook::ActivateUnit {
                unit: at,
                chosen,
                repeats,
            } => {
                let args = [unit(at)?, Value::Boolean(chosen), Value::Boolean(repeats)];
                call("onActivateUnit", MultiValue::from_vec(args.into()))?
            }
            Hook::FormattedDate { turn, text } => {
                let args = two(Value::Integer(turn.into()), acts::string(lua, text)?);
                call("onGetFormattedDate", args)?
            }
            Hook::SelectMusic(track) => call("onSelectMusic", one(Value::Integer(track.into())))?,
            Hook::KeyPress(code) => call("onKeyPress", one(Value::Integer(code.into())))?,
            // To give nothing back is to say no, as in ToTPP (`0x1001367a`).
            Hook::GameEnds(reason) => {
                let answer = call("onGameEnds", one(Value::Integer(reason.into())))?;
                return Ok(Answer::Yes(objects::truth(&answer)));
            }
            Hook::CityYield { city: at, base } => {
                let mut args = vec![city(at)?];
                args.extend(base.map(|n| Value::Integer(n.into())));
                let args = MultiValue::from_vec(args);
                let f: Function = self.hooks.raw_get("onCalculateCityYield")?;
                let said = if asks {
                    self.go_on(hook_name(&hook), Some(at), lua.create_thread(f)?, args)?
                } else {
                    Some(f.call(args)?)
                };
                // If it waits for the person, the city stays as it was counted last.
                return said.map_or(Ok(Answer::None), |said| {
                    five_numbers(lua, &said).map(Answer::Yield)
                });
            }
            Hook::ChooseDefender {
                at,
                attacker,
                battle,
            } => {
                let args = MultiValue::from_vec(vec![
                    Value::Function(self.defaults.raw_get("chooseDefender")?),
                    wrap(lua, objects::tile_at(at.0, at.1))?,
                    unit(attacker)?,
                    Value::Boolean(battle),
                ]);
                let answer = call("onChooseDefender", args)?;
                // Anything but a unit is a failure, and the game chooses (`0x10012ccf`).
                let Some(objects::Obj::Unit(unit)) = objects::object(&answer) else {
                    return Err(mlua::Error::runtime("the answer is no unit"));
                };
                return Ok(Answer::Unit(unit.into()));
            }
            Hook::CanFoundCity { unit: at, tribe } => {
                let answer = call("onCanFoundCity", two(unit(at)?, Value::Boolean(tribe)))?;
                return Ok(Answer::Yes(objects::truth(&answer)));
            }
            Hook::RushPrice { city: at, price } => {
                let args = two(city(at)?, Value::Integer(price.into()));
                let answer = call("onGetRushBuyCost", args)?;
                return Ok(Answer::Number(i32::from_lua(answer, lua)?));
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

/// What onCalculateCityYield gives back: all five have to be numbers (`0x10012b49`).
fn five_numbers(lua: &Lua, said: &MultiValue) -> mlua::Result<[i32; 5]> {
    let mut numbers = [0; 5];
    for (at, number) in numbers.iter_mut().enumerate() {
        let said = said.get(at).cloned().unwrap_or(Value::Nil);
        *number = i32::from_lua(said, lua)?;
    }
    Ok(numbers)
}

/// Whether a hook only tells something, so that nobody waits for its end.
fn hook_tells(hook: &Hook<'_>) -> bool {
    matches!(
        hook,
        Hook::ScenarioLoaded
            | Hook::Turn(_)
            | Hook::TribeTurnBegin { .. }
            | Hook::CitiesDone { .. }
            | Hook::TribeTurnEnd { .. }
            | Hook::UnitKilled { .. }
            | Hook::CityTaken { .. }
            | Hook::CityProduction { .. }
            | Hook::CityFounded { .. }
            | Hook::CityDestroyed { .. }
            | Hook::BribeUnit { .. }
            | Hook::ActivateUnit { .. }
            | Hook::KeyPress(_)
    )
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
        Hook::CityYield { .. } => "onCalculateCityYield",
        Hook::ChooseDefender { .. } => "onChooseDefender",
        Hook::CanFoundCity { .. } => "onCanFoundCity",
        Hook::RushPrice { .. } => "onGetRushBuyCost",
        Hook::SelectMusic(_) => "onSelectMusic",
        Hook::KeyPress(_) => "onKeyPress",
        Hook::FormattedDate { .. } => "onGetFormattedDate",
        Hook::ActivateUnit { .. } => "onActivateUnit",
        Hook::UseNuclearWeapon { .. } => "onUseNuclearWeapon",
        Hook::GameEnds(_) => "onGameEnds",
    }
}

impl ScriptHost for LuaHost {
    fn call(&self, board: Board<'_>, hook: Hook<'_>) -> Answer {
        let name = hook_name(&hook);
        let look = matches!(board, Board::Look(_));
        let part = if look { self.part() } else { 1 };
        if let Hook::ActivateUnit { unit, .. } = hook {
            self.shared.active_unit.store(unit as i64, Relaxed);
        }
        if self.shared.gave_up() || !self.listens(part, name) {
            return Answer::None;
        }
        if !look {
            self.forget_after(&hook);
        }
        let depth = self.depth.fetch_add(1, Relaxed);
        if depth == 0 {
            self.shared.begin();
        }
        if let (Hook::CityDestroyed { city }, Board::Play(world)) = (hook, &board) {
            self.shared.remember_city(world, city);
        }
        let moment = look.then(|| self.shared.moment());
        let answer = if depth >= DEEP {
            Ok(Answer::None)
        } else {
            // In a game of computers there is nobody to ask.
            let asks = matches!(&board, Board::Play(world) if world.is_played());
            self.with_world(board, || self.run(hook, asks))
        };
        if let Some(moment) = moment {
            self.shared.back_to(moment);
        }
        let answer = answer.unwrap_or_else(|why| {
            if self.shared.gave_up() {
                let end = ScriptNews::Trouble(machine::GAVE_UP.into());
                self.shared.news.lock().unwrap().push(end);
            } else {
                self.trouble(part, name, &why);
            }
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
        let part = self.part();
        if !self.listens(part, "onCanBuild") {
            return None;
        }
        // A type of unit beyond the byte's numbers above 0.
        let item = if item < -LAST_WONDER {
            item + 256
        } else {
            item
        };
        let at = usize::try_from(item + LAST_WONDER).ok()?;
        let kept = &self.kept[self.whom.load(Relaxed)];
        if let Some(said) = kept.lock().unwrap().may_build.get(&city) {
            return said.get(at).copied().flatten();
        }
        // All items of the city at once: to open the way to the world costs more than most answers. The eyes look at all
        // cities of a civ, and what a script has asked for the first (Warring States goes through all units) serves the
        // others too. The game's own questions are asked city by city, when they come up, as they always were.
        let mut cities = vec![city];
        if self.whom.load(Relaxed) == Whom::Looks as usize {
            let owner = world.cities.get(city).map(|c| c.owner);
            let known = kept.lock().unwrap();
            cities.extend((world.cities.iter().enumerate()).filter_map(|(i, c)| {
                let more = c.city_id != 0 && Some(c.owner) == owner && i != city;
                (more && !known.may_build.contains_key(&i)).then_some(i)
            }));
        }
        let count = LAST_WONDER as usize + self.shared.rules().unit_names().len();
        let moment = self.shared.moment();
        let depth = self.depth.fetch_add(1, Relaxed);
        let mut said = vec![vec![None; count]; cities.len()];
        let answers = self.with_world(Board::Look(world), || {
            for (&city, said) in cities.iter().zip(&mut said) {
                if depth == 0 {
                    self.shared.begin();
                }
                for (at, said) in said.iter_mut().enumerate() {
                    let item = at as i32 - LAST_WONDER;
                    if depth < DEEP {
                        if let Answer::Yes(may) = self.run(Hook::CanBuild { city, item }, false)? {
                            *said = Some(may);
                        }
                    }
                }
            }
            Ok(())
        });
        self.depth.fetch_sub(1, Relaxed);
        self.shared.back_to(moment);
        if let Err(why) = answers {
            self.trouble(part, "onCanBuild", &why);
        }
        let answer = said[0].get(at).copied().flatten();
        (kept.lock().unwrap().may_build).extend(cities.into_iter().zip(said));
        answer
    }

    fn forget(&self, whom: Whom) {
        *self.kept[whom as usize].lock().unwrap() = Kept::default();
    }

    fn question(&self) -> Option<ScriptQuestion> {
        let waiting = self.waiting.lock().unwrap();
        let dialog = waiting.front()?.dialog;
        let dialogs = self.shared.dialogs.lock().unwrap();
        Some(dialogs.get(&dialog)?.question())
    }

    fn answer(&self, world: &mut WorldState, option: u16, boxes: u64) {
        let Some(waiting) = self.waiting.lock().unwrap().pop_front() else {
            return;
        };
        if let Some(d) = (self.shared.dialogs.lock().unwrap()).get_mut(&waiting.dialog) {
            d.chosen = Some(option.into());
            for (i, ticked) in d.boxes.iter_mut().enumerate().take(64) {
                ticked.2 = boxes >> i & 1 != 0;
            }
        }
        let others = self.waiting.lock().unwrap().len();
        let (tribe, unit) = (&self.shared.current_tribe, &self.shared.active_unit);
        let now = (tribe.load(Relaxed), unit.load(Relaxed));
        tribe.store(waiting.tribe, Relaxed);
        unit.store(waiting.unit, Relaxed);
        self.forget_all();
        self.shared.begin();
        self.depth.fetch_add(1, Relaxed);
        let gone_on = self.with_world(Board::Play(world), || {
            let said = self.go_on(
                waiting.hook,
                waiting.city,
                waiting.thread,
                MultiValue::new(),
            )?;
            let city = waiting.city.zip(said);
            city.map(|(city, said)| Ok((city, five_numbers(&self.lua, &said)?)))
                .transpose()
        });
        self.depth.fetch_sub(1, Relaxed);
        match gone_on {
            Ok(Some((city, changes))) => world.script_yield(city, changes),
            Ok(None) => {}
            Err(why) => self.trouble(1, waiting.hook, &why),
        }
        tribe.store(now.0, Relaxed);
        if unit.load(Relaxed) == waiting.unit {
            unit.store(now.1, Relaxed);
        }
        // Its next question comes before those of others that waited behind it.
        let mut waiting = self.waiting.lock().unwrap();
        waiting.rotate_left(others);
    }

    fn gave_up(&self) -> Option<&'static str> {
        self.shared.gave_up().then_some(machine::GAVE_UP)
    }

    fn hold(&self, unit: Option<usize>) {
        let unit = unit.map_or(-1, |unit| unit as i64);
        self.shared.active_unit.store(unit, Relaxed);
    }

    fn held(&self) -> Option<usize> {
        usize::try_from(self.shared.active_unit.load(Relaxed)).ok()
    }

    fn hears_keys(&self) -> bool {
        self.listens(1, "onKeyPress")
    }

    fn ground_pictures(&self, map: usize) -> Option<[String; 2]> {
        self.shared.grounds.lock().unwrap().get(&map).cloned()
    }

    fn hears_units(&self) -> bool {
        self.listens(1, "onActivateUnit")
    }

    fn asks_for(&self, whom: Whom) {
        self.whom.store(whom as usize, Relaxed);
    }

    fn turn_of(&self, civ: u8) {
        self.forget_all();
        self.shared.current_tribe.store(civ.into(), Relaxed);
        self.shared.active_unit.store(-1, Relaxed);
    }

    fn news(&self) -> Vec<ScriptNews> {
        std::mem::take(&mut self.shared.news.lock().unwrap())
    }
}
