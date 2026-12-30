//! What a script runs in: Lua's harmless libraries, our own stand-ins for the others, and a count of what it has used.

use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::sync::atomic::{AtomicBool, AtomicI64, AtomicU64, Ordering::Relaxed};
use std::sync::{Arc, Mutex};
use std::time::Instant;

use engine::combat::CrtRand;
use engine::scripts::{ScriptFiles, ScriptNews, ScriptPicture, ScriptQuestion};
use mlua::{
    chunk::ChunkMode, Error, Function, HookTriggers, Lua, MultiValue, Result, Table, Value, VmState,
};
use tot_kit::Rules;

use crate::objects;
use crate::pattern::{self, Capture};

/// The most instructions, or as much work in Lua's libraries, of one call from the game. Warring States needs 180 million
/// for its heaviest turn; this is some seconds.
pub const ALLOWANCE: u64 = 1_000_000_000;
/// The most memory of a script. Warring States comes to 205 MB in 40 turns, the three others stay below 13.
const MEMORY: usize = 512 * 1024 * 1024;
/// How often the count is looked at.
const EVERY: u32 = 1_000;
/// Work that cannot be counted ends by the clock: a few instructions that join or compare texts of many megabytes, again and
/// again. How long that takes hangs on the computer and on what else it does, so it must never decide how a game goes: a
/// saved game is played again when it is loaded, perhaps on a slower one. So the game ends there with a sentence
/// ([`GAVE_UP`]), and nothing of it goes on. Everything else is stopped by its count, which is the same everywhere. The
/// longest call seen in an honest scenario takes 3 seconds, and 16 on a computer that did ten things at once.
const SECONDS: u64 = if cfg!(debug_assertions) { 1200 } else { 120 };
/// The folders a script believes in. Nothing of the kind has to exist.
pub const HOME: &str = "C:\\ToT";
const FOLDER: &str = "C:\\ToT\\Scenario\\";
const LIBRARY: &str = "C:\\ToT\\lua\\";
/// Lines a script has printed that are kept.
const PRINTED: usize = 500;

/// A value of the interface that the engine does not use; a script finds what it has left there.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Kept {
    /// A tribe's `reputation` with another.
    Reputation,
    /// A city's `turnsSinceCapture`.
    Held,
    /// `civ.game.peaceTurns`.
    Peace,
}

#[derive(Debug, Clone, Default)]
pub struct Dialog {
    pub title: String,
    pub width: i64,
    pub height: i64,
    pub text: Vec<String>,
    pub options: Vec<(i64, String)>,
    pub boxes: Vec<(i64, String, bool)>,
    pub pictures: Vec<ScriptPicture>,
    pub shown: bool,
    /// The place of the option the person has chosen.
    pub chosen: Option<usize>,
}

impl Dialog {
    /// Whether there is anything to answer: one option is a button.
    pub fn asks(&self) -> bool {
        !self.shown && self.chosen.is_none() && (self.options.len() > 1 || !self.boxes.is_empty())
    }

    pub fn question(&self) -> ScriptQuestion {
        ScriptQuestion {
            title: self.title.trim().into(),
            text: self.text.clone(),
            options: self.options.iter().map(|o| o.1.clone()).collect(),
            boxes: self.boxes.iter().map(|b| (b.1.clone(), b.2)).collect(),
            pictures: self.pictures.clone(),
        }
    }
}

/// How many different pictures a script can name, and a box can hold.
const IMAGES: usize = 1000;
pub const PICTURES: usize = 8;

pub struct Shared {
    pub files: Arc<ScriptFiles>,
    seed: u64,
    spent: AtomicU64,
    allowance: AtomicU64,
    /// When the call began, in milliseconds since `awake`.
    awake: Instant,
    began: AtomicU64,
    patience: AtomicU64,
    gave_up: AtomicBool,
    random: Mutex<CrtRand>,
    clock: AtomicI64,
    rules: Mutex<Arc<Rules>>,
    rules_changed: AtomicBool,
    kept: Mutex<BTreeMap<(Kept, usize, usize), i64>>,
    pub news: Mutex<Vec<ScriptNews>>,
    pub printed: Mutex<VecDeque<String>>,
    pub dialogs: Mutex<BTreeMap<u32, Dialog>>,
    pub next_dialog: AtomicI64,
    /// The pictures named so far, each once.
    images: Mutex<Vec<ScriptPicture>>,
    /// The two sheets chosen for the ground of each map.
    pub grounds: Mutex<BTreeMap<usize, [String; 2]>>,
    /// Cities as they were before a script did away with them or they fell: their records can still be read.
    pub lost_cities: Mutex<BTreeMap<u16, engine::City>>,
    pub every_move: AtomicBool,
    /// Whose turn it is, and the unit whose turn it is within it; -1 for nobody.
    pub current_tribe: AtomicI64,
    pub active_unit: AtomicI64,
    pub troubles: Mutex<BTreeSet<String>>,
}

/// The game's own bytes for a text: ToTPP's scripts and files are Windows-1252, of which the engine keeps Latin-1.
pub fn bytes_of(text: &str) -> Vec<u8> {
    let byte = |c: char| u8::try_from(u32::from(c)).unwrap_or(b'?');
    text.chars().map(byte).collect()
}

pub fn text_of(bytes: &[u8]) -> String {
    tot_kit::latin1(bytes)
}

/// Mixes numbers into a seed (splitmix64).
fn mix(a: u64, b: u64) -> u64 {
    let mut z = (a ^ b.wrapping_mul(0x9e37_79b9_7f4a_7c15)).wrapping_add(0x9e37_79b9_7f4a_7c15);
    z = (z ^ z >> 30).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    z = (z ^ z >> 27).wrapping_mul(0x94d0_49bb_1331_11eb);
    z ^ z >> 31
}

const TOO_LONG: &str = "the script ran too long";

/// What the person is told where a call has gone on beyond [`SECONDS`].
pub const GAVE_UP: &str = "A script of this scenario has run for minutes without an end. The game cannot go on from here, as it would go otherwise on another computer. Your last saved game is as it was.";

impl Shared {
    pub fn new(files: Arc<ScriptFiles>, seed: u64) -> Self {
        Self {
            files,
            seed,
            spent: AtomicU64::new(0),
            allowance: AtomicU64::new(ALLOWANCE),
            awake: Instant::now(),
            began: AtomicU64::new(0),
            patience: AtomicU64::new(1000 * SECONDS),
            gave_up: AtomicBool::new(false),
            random: Mutex::new(CrtRand::new(mix(seed, 1) as u32)),
            // A day between 2001 and 2033, by the seed: scripts draw their own seed from the clock.
            clock: AtomicI64::new(1_000_000_000 + (mix(seed, 2) % 1_000_000_000) as i64),
            rules: Mutex::default(),
            rules_changed: AtomicBool::new(false),
            kept: Mutex::default(),
            news: Mutex::default(),
            printed: Mutex::default(),
            dialogs: Mutex::default(),
            next_dialog: AtomicI64::new(0),
            images: Mutex::default(),
            grounds: Mutex::default(),
            lost_cities: Mutex::default(),
            every_move: AtomicBool::new(false),
            current_tribe: AtomicI64::new(-1),
            active_unit: AtomicI64::new(-1),
            troubles: Mutex::default(),
        }
    }

    /// A new call from the game begins.
    pub fn begin(&self) {
        self.spent.store(0, Relaxed);
        self.began.store(self.now_in_ms(), Relaxed);
    }

    #[cfg(test)]
    pub fn allow(&self, work: u64) {
        self.allowance.store(work, Relaxed);
    }

    fn now_in_ms(&self) -> u64 {
        self.awake.elapsed().as_millis() as u64
    }

    #[cfg(test)]
    pub fn allow_ms(&self, patience: u64) {
        self.patience.store(patience, Relaxed);
    }

    pub fn spent(&self) -> u64 {
        self.spent.load(Relaxed)
    }

    /// Counts work; past the allowance nothing goes on.
    pub fn charge(&self, work: u64) -> std::result::Result<(), String> {
        let before = self.spent.fetch_add(work, Relaxed);
        let took = self.now_in_ms().saturating_sub(self.began.load(Relaxed));
        if took > self.patience.load(Relaxed) {
            self.gave_up.store(true, Relaxed);
        }
        if self.gave_up() || before.saturating_add(work) > self.allowance.load(Relaxed) {
            // So that it stays past, however little comes after.
            self.spent.store(u64::MAX / 2, Relaxed);
            return Err(TOO_LONG.into());
        }
        Ok(())
    }

    /// The clock has stopped a call: from then on no script is called any more, and the game is over.
    pub fn gave_up(&self) -> bool {
        self.gave_up.load(Relaxed)
    }

    pub fn exhausted(&self) -> bool {
        self.spent() > self.allowance.load(Relaxed)
    }

    pub fn rules(&self) -> Arc<Rules> {
        self.rules.lock().unwrap().clone()
    }

    pub fn set_rules(&self, rules: Rules) {
        *self.rules.lock().unwrap() = Arc::new(rules);
        self.rules_changed.store(false, Relaxed);
    }

    pub fn new_rules(&self) -> Option<Rules> {
        let changed = self.rules_changed.swap(false, Relaxed);
        changed.then(|| (*self.rules()).clone())
    }

    /// Writes a cell of the rules, if that changes it.
    pub fn write_cell(&self, section: &str, row: usize, column: usize, text: String) {
        let mut rules = self.rules.lock().unwrap();
        if crate::cells::cell(&rules, section, row, column) != Some(text.as_str()) {
            crate::cells::set(Arc::make_mut(&mut rules), section, row, column, text);
            self.rules_changed.store(true, Relaxed);
        }
    }

    /// A row more in a table, which is made if there is none; its number.
    pub fn add_row(&self, section: &str, row: Vec<String>) -> usize {
        let mut rules = self.rules.lock().unwrap();
        self.rules_changed.store(true, Relaxed);
        let tables = &mut *Arc::make_mut(&mut rules).sections;
        let table = tables.entry(section.to_string());
        let table = table.or_insert_with(|| crate::cells::no_rows(section));
        table.rows.push(row);
        table.comments.push(String::new());
        table.rows.len() - 1
    }

    pub fn kept(&self, what: Kept, a: usize, b: usize) -> i64 {
        let kept = self.kept.lock().unwrap();
        kept.get(&(what, a, b)).copied().unwrap_or(0)
    }

    pub fn keep(&self, what: Kept, a: usize, b: usize, value: i64) {
        self.kept.lock().unwrap().insert((what, a, b), value);
    }

    /// The draws, the clock and how much has been told, and back to them: a mere question leaves no trace.
    pub fn moment(&self) -> (CrtRand, i64, usize) {
        (
            self.random.lock().unwrap().clone(),
            self.clock.load(Relaxed),
            self.news.lock().unwrap().len(),
        )
    }

    pub fn back_to(&self, (random, clock, told): (CrtRand, i64, usize)) {
        *self.random.lock().unwrap() = random;
        self.clock.store(clock, Relaxed);
        self.news.lock().unwrap().truncate(told);
    }

    /// Each look at the clock finds it a second on, so that a script that waits for it comes to an end.
    fn now(&self) -> i64 {
        self.clock.fetch_add(1, Relaxed)
    }

    /// Keeps a city's record for scripts that still hold it when it is gone.
    pub fn remember_city(&self, w: &engine::WorldState, slot: usize) {
        if let Some(city) = w.cities.get(slot).filter(|c| c.city_id != 0) {
            let mut lost = self.lost_cities.lock().unwrap();
            lost.insert(slot as u16, city.clone());
        }
    }

    /// Something for the person's screen; an endless script cannot fill it.
    /// The number of a picture; `None` if a script has named too many.
    pub fn image(&self, picture: ScriptPicture) -> Option<u32> {
        let mut all = self.images.lock().unwrap();
        let known = all.iter().position(|p| *p == picture);
        if known.is_none() && (all.len() == IMAGES || picture.file.len() > 1000) {
            return None;
        }
        let at = known.unwrap_or_else(|| {
            all.push(picture);
            all.len() - 1
        });
        Some(at as u32)
    }

    pub fn picture(&self, id: u32) -> Option<ScriptPicture> {
        self.images.lock().unwrap().get(id as usize).cloned()
    }

    pub fn tell(&self, news: ScriptNews) {
        let mut all = self.news.lock().unwrap();
        if all.len() < PRINTED {
            all.push(news);
        }
    }

    fn print(&self, line: String) {
        let mut printed = self.printed.lock().unwrap();
        if printed.len() == PRINTED {
            printed.pop_front();
        }
        printed.push_back(line);
    }
}

fn error(text: impl Into<String>) -> Error {
    Error::runtime(text.into())
}

/// Sets up a new Lua. Gives back the table by which prelude functions reach the world, the hooks of the script, and the
/// functions it is handed for what the game would do.
pub fn build(shared: &Arc<Shared>) -> Result<(Lua, Table, Table, Table)> {
    use mlua::{LuaOptions, StdLib};
    let libraries =
        StdLib::TABLE | StdLib::STRING | StdLib::MATH | StdLib::UTF8 | StdLib::COROUTINE;
    let lua = Lua::new_with(libraries, LuaOptions::default())?;
    lua.set_memory_limit(MEMORY)?;
    let counted = shared.clone();
    let often = HookTriggers::new().every_nth_instruction(EVERY);
    lua.set_global_hook(often, move |_, _| {
        counted.charge(EVERY.into()).map_err(error)?;
        Ok(VmState::Continue)
    })?;
    libraries_of(&lua, shared)?;
    let way = lua.create_table()?;
    let host = host_functions(&lua, shared)?;
    let prelude = lua.load(include_str!("lua/prelude.lua"));
    let (meta, hooks, defaults, waits): (Table, Table, Table, Table) =
        prelude.set_name("=game").call((&way, host))?;
    lua.set_named_registry_value(objects::META, meta)?;
    defaults.raw_set("waits", waits)?;
    Ok((lua, way, hooks, defaults))
}

/// The keys of a table in our order: truths, numbers, texts, objects of the interface, and last what has no order of its own;
/// and how many have one. The prelude puts the others in order.
fn keys(t: &Table) -> Result<(Vec<Value>, usize)> {
    let mut keys = Vec::new();
    for pair in t.pairs::<Value, Value>() {
        keys.push(pair?.0);
    }
    keys.sort_by(before);
    let ordered = |v: &Value| {
        use Value::{Boolean, Integer, Number, String, UserData};
        matches!(
            v,
            Boolean(_) | Integer(_) | Number(_) | String(_) | UserData(_)
        )
    };
    let plain = keys.partition_point(ordered);
    Ok((keys, plain))
}

fn before(a: &Value, b: &Value) -> std::cmp::Ordering {
    let class = |v: &Value| match v {
        Value::Boolean(_) => 0,
        Value::Integer(_) | Value::Number(_) => 1,
        Value::String(_) => 2,
        Value::UserData(_) => 3,
        _ => 4,
    };
    let number = |v: &Value| match v {
        Value::Integer(n) => *n as f64,
        Value::Number(n) => *n,
        _ => 0.0,
    };
    match (a, b) {
        (Value::Integer(a), Value::Integer(b)) => a.cmp(b),
        (Value::Boolean(a), Value::Boolean(b)) => a.cmp(b),
        (Value::String(a), Value::String(b)) => (*a.as_bytes()).cmp(&*b.as_bytes()),
        (Value::UserData(_), Value::UserData(_)) => objects::order(a).cmp(&objects::order(b)),
        _ => (class(a).cmp(&class(b))).then_with(|| number(a).total_cmp(&number(b))),
    }
}

fn host_functions(lua: &Lua, shared: &Arc<Shared>) -> Result<Table> {
    let host = lua.create_table()?;
    let s = shared.clone();
    host.set(
        "check",
        lua.create_function(move |_, ()| match s.exhausted() {
            true => Err(error(TOO_LONG)),
            false => Ok(()),
        })?,
    )?;
    let s = shared.clone();
    host.set(
        "charge",
        lua.create_function(move |_, n: i64| s.charge(n.max(0) as u64).map_err(error))?,
    )?;
    let s = shared.clone();
    host.set(
        "keys",
        lua.create_function(move |lua, t: Table| {
            let (keys, plain) = keys(&t)?;
            s.charge(4 * keys.len() as u64).map_err(error)?;
            Ok((lua.create_sequence_from(keys)?, plain))
        })?,
    )?;
    host.set(
        "where",
        lua.create_function(|_, f: mlua::Function| {
            let info = f.info();
            let part = |n: Option<usize>| n.map_or(-1, |n| n as i64);
            Ok(format!(
                "{} {} {}",
                info.source.unwrap_or_default(),
                part(info.line_defined),
                part(info.last_line_defined)
            ))
        })?,
    )?;
    let s = shared.clone();
    host.set(
        "print",
        lua.create_function(move |_, line: mlua::LuaString| {
            s.print(text_of(&line.as_bytes()));
            Ok(())
        })?,
    )?;
    // ToTPP's own folder alone: a script looks whether its own is there and adds all of its folders if not.
    host.set("path", format!("{LIBRARY}?.lua"))?;
    let s = shared.clone();
    host.set(
        "find",
        lua.create_function(move |lua, (name, path): (String, String)| {
            module(lua, &s, &name, &path)
        })?,
    )?;
    let s = shared.clone();
    host.set(
        "load",
        lua.create_function(move |lua, args| load(lua, &s, args))?,
    )?;
    // A text of the scenario's folder, from the copy made when the game was opened: no script ever touches the disk, so
    // there is no way out of the folder by any path.
    let s = shared.clone();
    host.set(
        "text",
        lua.create_function(move |lua, path: String| {
            let bytes = place(&path).ok().and_then(|p| s.files.get(p));
            let Some((_, bytes)) = bytes else {
                return Ok(Value::Nil);
            };
            s.charge(bytes.len() as u64 / 16).map_err(error)?;
            Ok(Value::String(lua.create_string(bytes)?))
        })?,
    )?;
    host.set(
        "words",
        lua.create_function(|lua, which: String| {
            let words: &'static [&'static str] = match which.as_str() {
                "acts" => &crate::acts::ACTS,
                "ui" => &crate::acts::SCREEN,
                "hooks" => &crate::HOOKS,
                _ => &crate::acts::METHODS,
            };
            let mut words = words.iter();
            lua.create_function_mut(move |_, _: MultiValue| Ok(words.next().copied()))
        })?,
    )?;
    Ok(host)
}

/// Where a path of a script's leads: into the scenario's folder, or to one of our own modules.
fn place(path: &str) -> std::result::Result<&str, &str> {
    let within = |folder: &str| {
        let head = path.get(..folder.len())?;
        head.eq_ignore_ascii_case(folder)
            .then(|| &path[folder.len()..])
    };
    if let Some(name) = within(LIBRARY) {
        return Err(name);
    }
    Ok(within(FOLDER).or(within(".\\")).unwrap_or(path))
}

/// `require`: only what the scenario brings, and what ToTPP does.
fn module(lua: &Lua, shared: &Shared, name: &str, path: &str) -> Result<Function> {
    let file = name.replace('.', "\\");
    let mut tried: Vec<String> = path.split(';').map(|p| p.replace('?', &file)).collect();
    // A script that has set the path to its own folder alone still finds ToTPP's, and one that has set none its own.
    tried.extend([LIBRARY, FOLDER].map(|folder| format!("{folder}{file}.lua")));
    for path in &tried {
        let bytes = match place(path) {
            Err("civlua.lua") => include_bytes!("lua/civlua.lua").to_vec(),
            Err("functions.lua") => include_bytes!("lua/functions.lua").to_vec(),
            Err(_) => continue,
            Ok(path) => match shared.files.get(path) {
                Some((_, bytes)) => bytes.to_vec(),
                None => continue,
            },
        };
        return chunk(lua, shared, bytes, &format!("@{path}"));
    }
    Err(error(format!(
        "module '{name}' is not in the scenario's folder"
    )))
}

/// A text of Lua made a function. Never a compiled one: those can break out of the machine.
fn chunk(lua: &Lua, shared: &Shared, bytes: Vec<u8>, name: &str) -> Result<Function> {
    shared.charge(bytes.len() as u64).map_err(error)?;
    let bytes = bytes
        .strip_prefix(b"\xef\xbb\xbf")
        .map_or(bytes.clone(), <[u8]>::to_vec);
    lua.load(bytes)
        .set_name(name)
        .set_mode(ChunkMode::Text)
        .into_function()
}

/// The scenario's own first file.
pub fn entry(lua: &Lua, shared: &Shared) -> Result<Function> {
    let (_, bytes) = shared
        .files
        .get(ScriptFiles::ENTRY)
        .ok_or_else(|| error("there is no events.lua"))?;
    // By this very name, however the disk writes it: scripts cut it off to find their folder.
    chunk(
        lua,
        shared,
        bytes.to_vec(),
        &format!("@{FOLDER}{}", ScriptFiles::ENTRY),
    )
}

fn load(
    lua: &Lua,
    shared: &Shared,
    (source, name, _mode, environment): (Value, Option<String>, Value, Option<Table>),
) -> Result<(Value, Value)> {
    let bytes = match &source {
        Value::String(s) => s.as_bytes().to_vec(),
        Value::Function(f) => {
            let mut all = Vec::new();
            loop {
                match f.call::<Value>(())? {
                    Value::String(s) if !s.as_bytes().is_empty() => {
                        shared.charge(s.as_bytes().len() as u64).map_err(error)?;
                        all.extend_from_slice(&s.as_bytes());
                    }
                    _ => break all,
                }
            }
        }
        _ => return Err(error("bad argument #1 to 'load' (function expected)")),
    };
    let name = name.unwrap_or_else(|| "=(load)".into());
    match chunk(lua, shared, bytes, &name) {
        Ok(f) => {
            if let Some(environment) = environment {
                f.set_environment(environment)?;
            }
            Ok((Value::Function(f), Value::Nil))
        }
        Err(why) => {
            let why = Value::String(lua.create_string(bytes_of(&first_line(&why)))?);
            Ok((Value::Nil, why))
        }
    }
}

/// What an error says, without the list of calls behind it.
pub fn first_line(why: &Error) -> String {
    let mut inner = why;
    while let Error::CallbackError { cause, .. } | Error::WithContext { cause, .. } = inner {
        inner = cause;
    }
    let text = match inner {
        Error::RuntimeError(text) | Error::SyntaxError { message: text, .. } => text.clone(),
        other => other.to_string(),
    };
    let text = text
        .split("\nstack traceback:")
        .next()
        .unwrap_or("")
        .replace(FOLDER, "")
        .replace(LIBRARY, "");
    text.trim().to_string()
}

/// `math.random`, the clock, the patterns and what is left of `debug` and `io`.
fn libraries_of(lua: &Lua, shared: &Arc<Shared>) -> Result<()> {
    let globals = lua.globals();
    let math: Table = globals.get("math")?;
    let s = shared.clone();
    math.set(
        "random",
        lua.create_function(move |_, args: MultiValue| random(&s, &args))?,
    )?;
    let s = shared.clone();
    math.set(
        "randomseed",
        lua.create_function(move |_, seed: Value| {
            let own = match seed {
                Value::Integer(n) => n as u64,
                Value::Number(n) => n.to_bits(),
                _ => 0,
            };
            // The game's seed stays in it: another game is another game.
            *s.random.lock().unwrap() = CrtRand::new(mix(mix(s.seed, 3), own) as u32);
            Ok(())
        })?,
    )?;
    let string: Table = globals.get("string")?;
    for (name, one) in [("find", true), ("match", false)] {
        let s = shared.clone();
        string.set(
            name,
            lua.create_function(move |lua, args| find(lua, &s, args, one))?,
        )?;
    }
    let s = shared.clone();
    string.set(
        "gmatch",
        lua.create_function(move |lua, args| gmatch(lua, &s, args))?,
    )?;
    let s = shared.clone();
    string.set(
        "gsub",
        lua.create_function(move |lua, args| gsub(lua, &s, args))?,
    )?;

    let os = lua.create_table()?;
    let s = shared.clone();
    os.set(
        "time",
        lua.create_function(move |_, of: Option<Table>| match of {
            None => Ok(s.now()),
            Some(t) => {
                let field = |name: &str, or: Option<i64>| -> Result<i64> {
                    let value: Option<i64> = t.get(name)?;
                    value
                        .or(or)
                        .ok_or_else(|| error(format!("field '{name}' missing in date table")))
                };
                let days = days_from(
                    field("year", None)?,
                    field("month", None)?,
                    field("day", None)?,
                );
                Ok(days * 86_400
                    + field("hour", Some(12))? * 3600
                    + field("min", Some(0))? * 60
                    + field("sec", Some(0))?)
            }
        })?,
    )?;
    let s = shared.clone();
    os.set(
        "clock",
        lua.create_function(move |_, ()| Ok(s.now() as f64 / 1000.0))?,
    )?;
    os.set(
        "difftime",
        lua.create_function(|_, (a, b): (f64, Option<f64>)| Ok(a - b.unwrap_or(0.0)))?,
    )?;
    let s = shared.clone();
    os.set(
        "date",
        lua.create_function(move |lua, (form, at): (Option<String>, Option<i64>)| {
            let at = at.unwrap_or_else(|| s.now());
            date(lua, form.as_deref().unwrap_or("%c"), at)
        })?,
    )?;
    globals.set("os", os)?;

    let debug = lua.create_table()?;
    debug.set("getinfo", lua.create_function(getinfo)?)?;
    debug.set("traceback", lua.create_function(|_, text: Value| Ok(text))?)?;
    globals.set("debug", debug)?;
    Ok(())
}

/// As Lua 5.3 does it with the generator of Windows, which gives 15 bits a time.
fn random(shared: &Shared, args: &MultiValue) -> Result<Value> {
    let mut whole = args.iter().map(objects::whole);
    let (low, high) = match (whole.next().transpose()?, whole.next().transpose()?) {
        (None, _) => (None, 0),
        (Some(high), None) => (Some(1), high),
        (Some(low), Some(high)) => (Some(low), high),
    };
    let r = f64::from(shared.random.lock().unwrap().rand()) / 32768.0;
    let Some(low) = low else {
        return Ok(Value::Number(r));
    };
    if low > high {
        return Err(error(format!(
            "bad argument #{} to 'random' (interval is empty)",
            args.len().min(2)
        )));
    }
    let width = high
        .checked_sub(low)
        .ok_or_else(|| error("bad argument to 'random' (interval too large)"))?;
    Ok(Value::Integer(low + (r * (width as f64 + 1.0)) as i64))
}

/// Of `debug.getinfo` what a script needs to find its folder and to say where it is.
fn getinfo(lua: &Lua, (of, _what): (Value, Value)) -> Result<Value> {
    let info = lua.create_table()?;
    let (source, line) = match &of {
        Value::Function(f) => {
            let info = f.info();
            (info.source, info.line_defined)
        }
        other => {
            let level = objects::whole(other)?.max(0) as usize;
            let there = lua.inspect_stack(level, |d| {
                (d.source().source.map(|s| s.into_owned()), d.current_line())
            });
            match there {
                Some(there) => there,
                None => return Ok(Value::Nil),
            }
        }
    };
    let source = source.unwrap_or_else(|| "=[C]".into());
    info.set("short_src", source.trim_start_matches(['@', '=']))?;
    info.set("source", source)?;
    info.set("currentline", line.map_or(-1, |l| l as i64))?;
    Ok(Value::Table(info))
}

/// Days since 1970 of a date (the usual formula of the Gregorian calendar).
fn days_from(year: i64, month: i64, day: i64) -> i64 {
    let (year, month) = (
        year + (month - 1).div_euclid(12),
        (month - 1).rem_euclid(12) + 1,
    );
    let y = year - i64::from(month <= 2);
    let era = y.div_euclid(400);
    let of_era = y.rem_euclid(400);
    let of_year = (153 * ((month + 9) % 12) + 2) / 5 + day - 1;
    era * 146_097 + of_era * 365 + of_era / 4 - of_era / 100 + of_year - 719_468
}

fn date(lua: &Lua, form: &str, at: i64) -> Result<Value> {
    const DAYS: [&str; 7] = [
        "Sunday",
        "Monday",
        "Tuesday",
        "Wednesday",
        "Thursday",
        "Friday",
        "Saturday",
    ];
    const MONTHS: [&str; 12] = [
        "January",
        "February",
        "March",
        "April",
        "May",
        "June",
        "July",
        "August",
        "September",
        "October",
        "November",
        "December",
    ];
    let form = form.trim_start_matches('!');
    let (days, of_day) = (at.div_euclid(86_400), at.rem_euclid(86_400));
    let year = (1970 + days / 366 - 1..)
        .find(|&y| days_from(y + 1, 1, 1) > days)
        .unwrap_or(1970);
    let month = (1..12)
        .find(|&m| days_from(year, m + 1, 1) > days)
        .unwrap_or(12);
    let day = days - days_from(year, month, 1) + 1;
    let of_year = days - days_from(year, 1, 1) + 1;
    let of_week = (days + 4).rem_euclid(7);
    let (hour, minute, second) = (of_day / 3600, of_day / 60 % 60, of_day % 60);
    if form.starts_with("*t") {
        let t = lua.create_table()?;
        let fields = [
            ("year", year),
            ("month", month),
            ("day", day),
            ("hour", hour),
            ("min", minute),
            ("sec", second),
            ("wday", of_week + 1),
            ("yday", of_year),
        ];
        for (name, value) in fields {
            t.set(name, value)?;
        }
        t.set("isdst", false)?;
        return Ok(Value::Table(t));
    }
    let mut out = String::new();
    let mut letters = form.chars();
    while let Some(c) = letters.next() {
        if c != '%' {
            out.push(c);
            continue;
        }
        let (weekday, name) = (DAYS[of_week as usize], MONTHS[month as usize - 1]);
        out += &match letters.next() {
            Some('c') => format!(
                "{} {} {day:2} {hour:02}:{minute:02}:{second:02} {year}",
                &weekday[..3],
                &name[..3]
            ),
            Some('x') | Some('D') => format!("{month:02}/{day:02}/{:02}", year % 100),
            Some('X') | Some('T') => format!("{hour:02}:{minute:02}:{second:02}"),
            Some('Y') => year.to_string(),
            Some('y') => format!("{:02}", year % 100),
            Some('m') => format!("{month:02}"),
            Some('d') => format!("{day:02}"),
            Some('H') => format!("{hour:02}"),
            Some('I') => format!("{:02}", (hour + 11) % 12 + 1),
            Some('M') => format!("{minute:02}"),
            Some('S') => format!("{second:02}"),
            Some('p') => if hour < 12 { "AM" } else { "PM" }.to_string(),
            Some('j') => format!("{of_year:03}"),
            Some('w') => of_week.to_string(),
            Some('a') => weekday[..3].to_string(),
            Some('A') => weekday.to_string(),
            Some('b') => name[..3].to_string(),
            Some('B') => name.to_string(),
            Some('%') => "%".into(),
            _ => {
                return Err(error(
                    "bad argument #1 to 'date' (invalid conversion specifier)",
                ))
            }
        };
    }
    Ok(Value::String(lua.create_string(out)?))
}

/// Text or number, as Lua's string functions take it.
fn bytes(lua: &Lua, value: Value) -> Result<Vec<u8>> {
    let name = value.type_name();
    let text = lua.coerce_string(value)?;
    let text = text.ok_or_else(|| error(format!("string expected, got {name}")))?;
    let bytes = text.as_bytes().to_vec();
    Ok(bytes)
}

fn captured(lua: &Lua, text: &[u8], capture: Capture) -> Result<Value> {
    Ok(match capture {
        Capture::Text(from, to) => Value::String(lua.create_string(&text[from..to])?),
        Capture::Place(at) => Value::Integer(at as i64),
        Capture::Open => return Err(error("unfinished capture")),
    })
}

/// What a match gives: its captures, or all of it.
fn values(lua: &Lua, text: &[u8], (from, to, captures): &pattern::Match) -> Result<Vec<Value>> {
    if captures.is_empty() {
        return Ok(vec![captured(lua, text, Capture::Text(*from, *to))?]);
    }
    captures.iter().map(|&c| captured(lua, text, c)).collect()
}

fn find(
    lua: &Lua,
    shared: &Shared,
    (text, pattern, from, plain): (Value, Value, Option<i64>, Option<bool>),
    places: bool,
) -> Result<MultiValue> {
    let (text, wanted) = (bytes(lua, text)?, bytes(lua, pattern)?);
    let mut charge = |n| shared.charge(n);
    charge(text.len() as u64 / 16).map_err(error)?;
    let start = match from.unwrap_or(1) {
        n if n > 0 => n - 1,
        n => (text.len() as i64 + n)
            .max(if n == 0 { 0 } else { i64::MIN })
            .max(0),
    } as usize;
    let start = if from == Some(0) { 0 } else { start };
    let nothing = || Ok(MultiValue::from_vec(vec![Value::Nil]));
    if start > text.len() {
        return nothing();
    }
    let special = |c: &u8| b"^$*+?.([%-".contains(c);
    if places && (plain == Some(true) || !wanted.iter().any(special)) {
        charge(text.len() as u64).map_err(error)?;
        let mut windows = text[start..].windows(wanted.len().max(1));
        let at = if wanted.is_empty() {
            Some(0)
        } else {
            windows.position(|w| w == &wanted[..])
        };
        let Some(at) = at else {
            return nothing();
        };
        let from = (start + at) as i64;
        return Ok(MultiValue::from_vec(vec![
            Value::Integer(from + 1),
            Value::Integer(from + wanted.len() as i64),
        ]));
    }
    let (anchored, wanted) = anchor(&wanted);
    let found = pattern::search(&text, wanted, start, anchored, &mut charge).map_err(error)?;
    let Some(found) = found else {
        return nothing();
    };
    if !places {
        return Ok(MultiValue::from_vec(values(lua, &text, &found)?));
    }
    let mut out = vec![
        Value::Integer(found.0 as i64 + 1),
        Value::Integer(found.1 as i64),
    ];
    for &capture in &found.2 {
        out.push(captured(lua, &text, capture)?);
    }
    Ok(MultiValue::from_vec(out))
}

fn anchor(pattern: &[u8]) -> (bool, &[u8]) {
    match pattern.strip_prefix(b"^") {
        Some(rest) => (true, rest),
        None => (false, pattern),
    }
}

fn gmatch(lua: &Lua, shared: &Arc<Shared>, (text, pattern): (Value, Value)) -> Result<Function> {
    let (text, wanted) = (bytes(lua, text)?, bytes(lua, pattern)?);
    let (shared, mut at, mut last) = (shared.clone(), 0, None);
    lua.create_function_mut(move |lua, _: MultiValue| {
        let mut charge = |n| shared.charge(n);
        while at <= text.len() {
            let found = pattern::search(&text, &wanted, at, true, &mut charge).map_err(error)?;
            // An empty match right behind the last one is none.
            if let Some(found) = found.filter(|f| Some(f.1) != last) {
                (at, last) = (found.1, Some(found.1));
                return Ok(MultiValue::from_vec(values(lua, &text, &found)?));
            }
            at += 1;
        }
        Ok(MultiValue::from_vec(vec![Value::Nil]))
    })
}

fn gsub(
    lua: &Lua,
    shared: &Shared,
    (text, pattern, by, most): (Value, Value, Value, Option<i64>),
) -> Result<(mlua::LuaString, i64)> {
    let (text, wanted) = (bytes(lua, text)?, bytes(lua, pattern)?);
    let form = match &by {
        Value::Table(_) | Value::Function(_) => None,
        Value::String(_) | Value::Integer(_) | Value::Number(_) => Some(bytes(lua, by.clone())?),
        other => {
            let name = other.type_name();
            return Err(error(format!(
                "bad argument #3 to 'gsub' (string/function/table expected, got {name})"
            )));
        }
    };
    let (anchored, wanted) = anchor(&wanted);
    let most = most.unwrap_or(i64::MAX);
    let (mut out, mut at, mut count, mut last) = (Vec::new(), 0, 0, None);
    let mut charge = |n| shared.charge(n);
    while count < most {
        let found = pattern::search(&text, wanted, at, true, &mut charge).map_err(error)?;
        // An empty match right behind the last one is none.
        if let Some(found) = found.filter(|f| Some(f.1) != last) {
            count += 1;
            let all = Capture::Text(found.0, found.1);
            let new = match (&form, &by) {
                (Some(form), _) => Some(replaced(lua, &text, form, &found)?),
                (None, by) => {
                    let first = found.2.first().copied().unwrap_or(all);
                    let value = match by {
                        Value::Table(t) => t.get::<Value>(captured(lua, &text, first)?)?,
                        Value::Function(f) => {
                            f.call(MultiValue::from_vec(values(lua, &text, &found)?))?
                        }
                        _ => Value::Nil,
                    };
                    match value {
                        Value::Nil | Value::Boolean(false) => None,
                        Value::String(_) | Value::Integer(_) | Value::Number(_) => {
                            Some(bytes(lua, value)?)
                        }
                        other => {
                            return Err(error(format!(
                                "invalid replacement value (a {})",
                                other.type_name()
                            )));
                        }
                    }
                }
            };
            out.extend_from_slice(new.as_deref().unwrap_or(&text[found.0..found.1]));
            (at, last) = (found.1, Some(found.1));
        } else if let Some(&c) = text.get(at) {
            out.push(c);
            at += 1;
        } else {
            break;
        }
        if anchored {
            break;
        }
    }
    out.extend_from_slice(text.get(at..).unwrap_or(&[]));
    charge(out.len() as u64 / 16).map_err(error)?;
    Ok((lua.create_string(out)?, count))
}

/// The replacement text with its `%0` to `%9`.
fn replaced(lua: &Lua, text: &[u8], form: &[u8], found: &pattern::Match) -> Result<Vec<u8>> {
    let mut out = Vec::new();
    let mut at = 0;
    while let Some(&c) = form.get(at) {
        at += 1;
        if c != b'%' {
            out.push(c);
            continue;
        }
        let which = form.get(at).copied();
        at += 1;
        let capture = match which {
            Some(b'%') => {
                out.push(b'%');
                continue;
            }
            Some(b'0') => Capture::Text(found.0, found.1),
            Some(n) if n.is_ascii_digit() => match found.2.get(usize::from(n - b'1')) {
                Some(&capture) => capture,
                None if n == b'1' && found.2.is_empty() => Capture::Text(found.0, found.1),
                None => {
                    let n = char::from(n);
                    return Err(error(format!(
                        "invalid capture index %{n} in replacement string"
                    )));
                }
            },
            _ => return Err(error("invalid use of '%' in replacement string")),
        };
        out.extend_from_slice(&bytes(lua, captured(lua, text, capture)?)?);
    }
    Ok(out)
}
