//! A person's seat of a scenario for another program: JSON lines over standard input and output, near to OpenCiv2's
//! protocol for bots (`docs/BOTS.md` of <https://github.com/openciv2/openciv2>), with what differs in
//! `docs/play/protocol.md`. The scenario is opened and begun as the clients do it, and nothing goes out that the seat
//! does not see ([`HumanSession::view`]), besides which cities are the scenario's objectives and its thresholds.
//!
//! cargo run --release -p totui --example seat -- SCENARIO CIV SEED [POLICY [totpp=off] [difficulty=0..5] [barbarians=0..3]]
//!
//! SCENARIO lies in the installation of `CIVTOT_HOME`, CIV is a number, POLICY plays every other seat
//! (`original-units-1` without one). `new:original:normal:5` in its place is a new game on a generated world
//! ([`totui::seat::world`]), and `pack=NAME` plays it with that modpack, from the installation's `Mods` or the folder that TOTENGINE_MODS names. `tally=FILE` writes there after each round how all sides stand, for a judge: the player is told nothing of it. `tools/player/seat.py` is the other end, for a person at a prompt too.
use engine::events::EventEngine;
use engine::human::{HumanSession, Phase};
use engine::lineup::LineUp;
use engine::newgame::NewGameConfig;
use serde_json::{json, Value};
use std::io::{BufRead, Write};
use std::path::Path;
use tot_kit::Rules;
use totui::resources::edition::Edition;
use totui::resources::{recorded_start, Resources, ScenarioFiles};
use totui::seat::{self, standard::Adviser, voice::Voice, world, world::World};

#[allow(
    clippy::large_enum_variant,
    reason = "there is one in the program's life"
)]
enum Start {
    Scenario(ScenarioFiles),
    /// A generated world, and the only corrections its game may ask for, where a recording names them.
    World(World, Option<u64>),
}

struct Files {
    resources: Resources,
    start: Start,
    identity: String,
}

impl Files {
    fn load(path: &str, civ: u8, seed: u64) -> Result<Self, String> {
        let home = std::env::var("CIVTOT_HOME").map_err(|_| "set CIVTOT_HOME")?;
        if world::is_one(path) {
            let config = world::parse(path, seed)?;
            let resources = world::load(Path::new(&home), &config)?;
            let identity = resources.identity();
            let names = true;
            let start = Start::World(World { config, names }, None);
            return Ok(Self {
                resources,
                start,
                identity,
            });
        }
        let (mut resources, mut files) = Resources::load_scenario(Path::new(&home), path)?;
        resources.use_events_of(&mut files, civ);
        resources.for_scripts(Path::new(&home), &mut files)?;
        let identity = resources.scenario_identity();
        Ok(Self {
            resources,
            start: Start::Scenario(files),
            identity,
        })
    }

    fn choose(&mut self, text: &str, civ: u8, seed: u64) -> Result<(), String> {
        let home = std::env::var("CIVTOT_HOME").map_err(|_| "set CIVTOT_HOME")?;
        let settings = serde_json::from_str(text).map_err(|e| e.to_string())?;
        let settings = seat::Settings::parse(&settings)?;
        let (resources, Start::Scenario(files)) = (&mut self.resources, &mut self.start) else {
            return Err("a generated world has no such settings".into());
        };
        settings.take(Path::new(&home), resources, files, civ, seed)?;
        self.identity = self.resources.scenario_identity();
        Ok(())
    }

    fn rules(&self) -> &Rules {
        &self.resources.rules
    }

    fn events(&self) -> Option<EventEngine> {
        match &self.start {
            Start::Scenario(files) => files.event_engine(),
            Start::World(..) => self.resources.kind_events(),
        }
    }

    fn start(&self, civ: u8, opponents: LineUp, seed: u64) -> Result<HumanSession, String> {
        match &self.start {
            Start::Scenario(files) => {
                seat::begin(&self.resources, files, civ, opponents, seed, &self.identity)
            }
            Start::World(world, only) => {
                let unwanted = only.map_or(0, |only| !only);
                world::begin(&self.resources, *world, civ, opponents, unwanted)
            }
        }
    }

    fn restore(&self, text: &str) -> Result<HumanSession, String> {
        let bytes = match &self.start {
            Start::Scenario(files) => files.bytes.as_slice(),
            Start::World(..) => &[],
        };
        let source = Some((bytes, self.events()));
        HumanSession::restore_with(self.rules().clone(), &self.identity, text, source)
    }
}

struct Seat {
    f: Files,
    adviser: Adviser,
    voice: Voice,
    s: HumanSession,
    over: bool,
    /// Where a judge reads after each round how all stand.
    tally: Option<std::fs::File>,
    /// A recorded game is given again: its reader may ask for the board's checksum where the record stops.
    again: bool,
}

impl Seat {
    fn say(&self, value: &Value) {
        let mut out = std::io::stdout().lock();
        let _ = writeln!(out, "{value}");
        let _ = out.flush();
    }

    fn say_board(&self) {
        let board = format!("{:016x}", self.s.board());
        self.say(&json!({"type": "result", "action": "board", "ok": true, "board": board}));
    }

    fn say_tally(&mut self) -> Result<(), String> {
        let Some(file) = &mut self.tally else {
            return Ok(());
        };
        let rows = self.s.tally().into_iter().map(|t| {
            json!({"civ": t.civ, "score": t.score, "cities": t.cities, "citizens": t.citizens, "advances": t.advances,
                "wonders": t.wonders, "gold": t.gold, "soldiers": t.soldiers, "settlers": t.settlers,
                "disorder": t.disorder, "ship": t.ship})
        });
        let rows: Vec<Value> = rows.collect();
        let turn = self.s.glance().observation.turn;
        writeln!(file, "{}", json!({"turn": turn, "civs": rows})).map_err(|e| e.to_string())
    }

    fn say_state(&mut self, kind: &str) {
        let state = self.voice.state(&self.s, kind);
        self.say(&state);
    }

    /// Lets the others move and asks what is to be asked, until the person may give an order or the game is over.
    fn settle(&mut self, lines: &mut Lines) -> Result<Vec<Value>, String> {
        let mut told = Vec::new();
        loop {
            while self.s.phase() == Phase::Opponents {
                if self.s.advance(256) == 0 {
                    return Err("the round does not go on".into());
                }
            }
            told.extend(self.voice.news(&self.s));
            if self.s.deadline().is_some() || self.s.phase() != Phase::Human {
                return Ok(told);
            }
            if seat::goes_on(&mut self.s)? {
                continue;
            }
            let Some(asked) = seat::asked(&self.s) else {
                return Ok(told);
            };
            let mut q = asked.said(&self.voice, &self.s);
            // What was said before the question belongs to it.
            q["messages"] = json!(std::mem::take(&mut told));
            if let Some(answer) = self.adviser.answer(&self.s) {
                q["standard"] = answer;
            }
            loop {
                self.say(&q);
                let a = lines.next()?;
                if self.again && a["action"] == "board" {
                    self.say_board();
                    return Err("end".into());
                }
                match seat::reply(&mut self.s, &asked, &a) {
                    Ok(()) => break,
                    Err(why) => self.say(&json!({"type": "error", "error": why})),
                }
            }
        }
    }

    fn act(&mut self, a: &Value, lines: &mut Lines) -> Result<(), String> {
        let action = a["action"].as_str().unwrap_or("").to_string();
        let error =
            |why: String| json!({"type": "result", "action": action, "ok": false, "error": why});
        match action.as_str() {
            "state" => {
                self.say_state("state");
                return Ok(());
            }
            "save" => {
                let done = a["file"].as_str().ok_or("file".to_string()).and_then(|f| {
                    std::fs::write(f, self.s.checkpoint(&self.f.identity))
                        .map_err(|e| e.to_string())
                });
                self.say(&match done {
                    Ok(()) => json!({"type": "result", "action": action, "ok": true}),
                    Err(why) => error(why),
                });
                return Ok(());
            }
            "load" => {
                let text = a["file"].as_str().ok_or("file".to_string());
                let text = text.and_then(|f| std::fs::read_to_string(f).map_err(|e| e.to_string()));
                match text.and_then(|t| self.f.restore(&t)) {
                    Ok(s) => {
                        self.s = s;
                        self.adviser.forget();
                        self.voice.heard(&self.s);
                        self.over = false;
                        self.say(&json!({"type": "result", "action": action, "ok": true}));
                        self.settle(lines)?;
                        self.say_state("turn");
                    }
                    Err(why) => self.say(&error(why)),
                }
                return Ok(());
            }
            // What the price menu of Incite a Revolt shows a Diplomat beside the city.
            "price" => {
                self.say(&match self.voice.price(&self.s, a) {
                    Ok(v) => v,
                    Err(why) => error(why),
                });
                return Ok(());
            }
            "would_rates" => {
                self.say(&match self.voice.rates(&self.s, a) {
                    Ok(v) => v,
                    Err(why) => error(why),
                });
                return Ok(());
            }
            // What the standard AI would order now.
            "standard" => {
                let out = self.adviser.hear(&self.s, a);
                self.say(&out);
                return Ok(());
            }
            "board" if self.again => {
                self.say_board();
                return Ok(());
            }
            "keep_playing" => self.over = false,
            _ if self.over => {
                self.say(&error("the game is over".into()));
                return Ok(());
            }
            _ => {}
        }
        let done = match seat::order(&mut self.s, a) {
            Ok(done) => done,
            Err(why) => {
                self.say(&error(why));
                return Ok(());
            }
        };
        let told = self.settle(lines)?;
        if action == "end_turn" {
            self.say_tally()?;
        }
        self.say(&self.voice.result(&self.s, a, done.as_ref(), told));
        if let Some(over) = self.voice.result_of_game(&self.s) {
            self.over = true;
            self.say(&over);
        } else if action == "end_turn" {
            self.say_state("turn");
        }
        Ok(())
    }
}

struct Lines(std::io::StdinLock<'static>);

impl Lines {
    /// The next message of the other program; an error ends the game.
    fn next(&mut self) -> Result<Value, String> {
        loop {
            let mut line = String::new();
            if self.0.read_line(&mut line).map_err(|e| e.to_string())? == 0 {
                return Err("end".into());
            }
            match serde_json::from_str::<Value>(&line) {
                Ok(v) if v.is_object() => return Ok(v),
                _ if line.trim().is_empty() => {}
                _ => println!("{}", json!({"type": "error", "error": "not a JSON object"})),
            }
        }
    }
}

/// The levels that a word may set: the corrections, the difficulty and the barbarians.
type Levels = [Option<u64>; 3];

fn set(files: &mut ScenarioFiles, level: Levels) -> bool {
    match level {
        [Some(only), ..] => files.only = Some(only),
        [_, Some(level @ 0..=5), _] => files.difficulty = Some(level as u8),
        [_, _, Some(level @ 0..=3)] => files.barbarians = Some(level as u8),
        _ => return false,
    }
    true
}

fn set_world(config: &mut NewGameConfig, only: &mut Option<u64>, level: Levels) -> bool {
    match level {
        [Some(those), ..] => *only = Some(those),
        [_, Some(level @ 0..=5), _] => config.difficulty = level as u8,
        [_, _, Some(level @ 0..=3)] => config.options.barbarians = level as u8,
        _ => return false,
    }
    true
}

fn main() -> Result<(), String> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [path, civ, seed, rest @ ..] = args.as_slice() else {
        return Err(
            "seat SCENARIO CIV SEED [POLICY [totpp=off] [corrections=NUMBER] [difficulty=0..5] [barbarians=0..3] [characters=MARK]]"
                .into(),
        );
    };
    let civ: u8 = civ.parse().map_err(|_| "CIV is a number")?;
    let seed: u64 = seed.parse().map_err(|_| "SEED is a number")?;
    let opponents = LineUp::parse(rest.first().map_or("original-units-1", String::as_str))?;
    let mut f = Files::load(path, civ, seed).or_else(|why| {
        // A recorded game's: whoever recorded it may call the scenario's folder otherwise.
        let edition = rest.iter().find_map(|w| w.strip_prefix("edition="));
        let edition = edition.and_then(|e| serde_json::from_str(e).ok());
        let edition = edition.and_then(|e| Edition::parse(&e).ok().flatten());
        let home = std::env::var("CIVTOT_HOME").unwrap_or_default();
        match edition.and_then(|e| recorded_start(Path::new(&home), path, &e)) {
            Some(found) if found != *path => Files::load(&found, civ, seed),
            _ => Err(why),
        }
    })?;
    let (mut again, mut characters, mut recorded, mut tally) = (false, None, None, None);
    for word in rest.iter().skip(1) {
        // What a person had chosen besides, as a record of their game has it.
        if let Some(text) = word.strip_prefix("settings=") {
            f.choose(text, civ, seed)?;
            continue;
        }
        if let Some(mark) = word.strip_prefix("characters=") {
            let mark = u64::from_str_radix(mark, 16);
            characters = Some(mark.map_err(|_| "characters=MARK, as a recorded game has it")?);
            continue;
        }
        // The edition of the scenario that a record was made with: `hello` says if it is another here.
        if let Some(text) = word.strip_prefix("edition=") {
            let named = serde_json::from_str(text).map_err(|e| e.to_string())?;
            recorded = Edition::parse(&named)?;
            continue;
        }
        // A modpack for the new game, by its name.
        if let Some(name) = word.strip_prefix("pack=") {
            let Start::World(world, _) = &mut f.start else {
                return Err("a modpack goes with a new game, not with a scenario".into());
            };
            let home = std::env::var("CIVTOT_HOME").map_err(|_| "set CIVTOT_HOME")?;
            f.resources = world::with_pack(Path::new(&home), &mut world.config, name)?;
            f.identity = f.resources.identity();
            continue;
        }
        // All settings of a person's new game, as its record has them.
        if let Some(text) = word.strip_prefix("world=") {
            let world = serde_json::from_str(text).map_err(|e| e.to_string())?;
            let Start::World(of_the_word, _) = &mut f.start else {
                return Err("a scenario has no world of its own".into());
            };
            *of_the_word = World::parse(&world)?;
            f.resources = {
                let home = std::env::var("CIVTOT_HOME").map_err(|_| "set CIVTOT_HOME")?;
                world::load(Path::new(&home), &of_the_word.config)?
            };
            f.identity = f.resources.identity();
            continue;
        }
        if let Some(path) = word.strip_prefix("tally=") {
            tally = Some(std::fs::File::create(path).map_err(|e| format!("{path}: {e}"))?);
            continue;
        }
        if word == "again" {
            again = true;
            continue;
        }
        let number = |name: &str| word.strip_prefix(name).and_then(|n| n.parse::<u64>().ok());
        let level = ["corrections=", "difficulty=", "barbarians="].map(number);
        let known = match (word.as_str(), &mut f.start) {
            ("totpp=scenario", _) => true,
            ("totpp=off", Start::Scenario(files)) => {
                files.totpp_rules = false;
                true
            }
            (_, Start::Scenario(files)) => set(files, level),
            (_, Start::World(world, only)) => set_world(&mut world.config, only, level),
        };
        if !known {
            return Err(format!(
                        "{word}: totpp=off, totpp=scenario, corrections=NUMBER, difficulty=0..5, barbarians=0..3 or tally=FILE"
                    ));
        }
    }
    let edition = f.resources.edition();
    let other = recorded.and_then(|r: Edition| r.against(&edition));
    let edition = (matches!(f.start, Start::Scenario(_))).then_some(edition);
    // What does not even begin may be refused for that.
    let known = |why: String| match &other {
        Some(other) => format!("{} {why}", other.said),
        None => why,
    };
    if let Start::Scenario(files) = &f.start {
        seat::refuses(opponents, &f.resources, files, civ).map_err(known)?;
    }
    let s = f.start(civ, opponents, seed).map_err(known)?;
    seat::same_characters(&s, characters.or(s.sheet_mark())).map_err(known)?;
    let voice = match &f.start {
        Start::Scenario(files) => Voice::new(&f.resources, &files.path, &files.bytes, civ)?,
        Start::World(..) => Voice::of_a_world(&f.resources, &Default::default(), civ),
    };
    let mut seat = Seat {
        f,
        adviser: Adviser::default(),
        voice,
        s,
        over: false,
        tally,
        again,
    };
    let mut lines = Lines(std::io::stdin().lock());
    let mut hello = seat.voice.hello(&seat.s);
    if let Some(edition) = &edition {
        hello["edition"] = edition.words();
    }
    // Only with these words does a game with a modpack begin again.
    if let Start::World(world, _) = &seat.f.start {
        if world.config.options.pack.is_some() {
            hello["world"] = world.words();
        }
    }
    if let Some(other) = other {
        hello["other_edition"] = json!({"said": other.said, "cause": other.cause});
    }
    seat.say(&hello);
    let run = |seat: &mut Seat, lines: &mut Lines| -> Result<(), String> {
        let told = seat.settle(lines)?;
        let mut first = seat.voice.state(&seat.s, "turn");
        first["messages"] = json!(told);
        seat.say(&first);
        loop {
            let a = lines.next()?;
            seat.act(&a, lines)?;
        }
    };
    match run(&mut seat, &mut lines) {
        Err(why) if why == "end" => Ok(()),
        other => other,
    }
}
