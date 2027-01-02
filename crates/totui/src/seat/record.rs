//! The record of a person's game: an `*.orders` file like those of the player programs, with who gave each order, what was
//! refused and what the person remarked (`docs/play/together.md`). It is made from the game's own inputs, so that nothing a
//! person can order is missing, and it has numbers and places where the installation has names.

use super::world::World;
use super::{own_commit, words, Settings};
use crate::resources::edition::Edition;
use engine::human::{Command, HumanSession, Phase};
use engine::lineup::LineUp;
use serde_json::{json, Map, Value};
use std::path::{Path, PathBuf};

/// Whose game it is a record of.
#[derive(Debug, Clone, PartialEq)]
pub struct Game {
    pub scenario: String,
    pub civ: u8,
    pub seed: u64,
    /// Who plays the others.
    pub opponents: LineUp,
    pub settings: Settings,
    /// A new game on a generated world, and no scenario: `scenario` is its word then ([`World::word`]).
    pub world: Option<World>,
}

/// How far the game's inputs went after an order, and their mark: by both the record is found again after loading.
type Mark = (usize, u32);

#[derive(Debug, Clone)]
pub struct Record {
    pub game: Game,
    /// The edition of the scenario that it began with; a record of an older build does not name it, and stays so.
    edition: Option<Edition>,
    orders: Vec<Value>,
    marks: Vec<Mark>,
    /// Up to where the inputs are taken up.
    seen: Mark,
    programs: Vec<Value>,
    refused: Vec<Value>,
    remarks: Vec<Value>,
    turns: Vec<Value>,
    /// The plans of the day that the person has had carried out.
    plans: Vec<Value>,
    /// Where the program played on by itself, without asking: from which order on, and up to which.
    alone: Vec<Value>,
    /// Numbers of the proposals so far.
    pub proposals: u64,
    /// The proposal that the person's next order comes instead of.
    pub instead_of: Option<u64>,
}

fn mixed(sum: u32, command: &Command) -> u32 {
    let text = format!("{command:?}");
    text.bytes()
        .fold(sum, |h, b| (h ^ u32::from(b)).wrapping_mul(0x0100_0193))
}

const FIRST: Mark = (0, 0x811c_9dc5);

impl Record {
    pub fn new(game: Game, edition: Option<Edition>) -> Self {
        Self {
            game,
            edition,
            orders: Vec::new(),
            marks: Vec::new(),
            seen: FIRST,
            programs: Vec::new(),
            refused: Vec::new(),
            remarks: Vec::new(),
            turns: Vec::new(),
            plans: Vec::new(),
            alone: Vec::new(),
            proposals: 0,
            instead_of: None,
        }
    }

    /// How many orders and answers there are.
    pub fn len(&self) -> usize {
        self.orders.len()
    }

    /// How much there is: orders, and refusals with remarks. Neither ever becomes less.
    pub fn size(&self) -> (usize, usize) {
        (
            self.orders.len(),
            self.refused.len() + self.remarks.len() + self.plans.len() + self.alone.len(),
        )
    }

    /// How many orders are the program's, and how many the person's.
    pub fn shares(&self) -> (usize, usize) {
        let by = |who: &str| self.orders.iter().filter(|o| o["by"] == who).count();
        (by("program"), by("person"))
    }

    /// Up to where the game's inputs are in it.
    pub fn taken_up(&self) -> usize {
        self.seen.0
    }

    pub fn is_empty(&self) -> bool {
        self.orders.is_empty()
    }

    fn push(&mut self, mut order: Value, by: &str, mark: Mark) {
        order["by"] = json!(by);
        self.orders.push(order);
        self.marks.push(mark);
    }

    /// Takes up what the person has ordered since the last look.
    pub fn person(&mut self, s: &HumanSession) {
        if s.inputs() == self.seen.0 {
            return;
        }
        let inputs: Vec<Option<Command>> = s.given(self.seen.0).collect();
        // What was ordered while a question stood open is known as such when its answer comes.
        if inputs.first().is_some_and(|c| c.is_some_and(is_answer)) {
            let mut at = self.seen.0;
            for (order, mark) in self.orders.iter_mut().zip(&self.marks).rev() {
                let open = ["research_goal", "close_production"].map(Value::from);
                if mark.0 != at || !open.contains(&order["action"]) {
                    break;
                }
                order["during"] = json!(true);
                at -= 1;
            }
        }
        for (i, input) in inputs.iter().enumerate() {
            self.seen.0 += 1;
            let Some(command) = input else { continue };
            self.seen.1 = mixed(self.seen.1, command);
            if let Some(mut order) = words::of(&inputs, i) {
                if let Some(proposal) = self.instead_of.take() {
                    order["instead_of"] = json!(proposal);
                }
                self.push(order, "person", self.seen);
            }
        }
    }

    /// Takes up an order or answer of the program's, which the person has let pass, in its own words.
    pub fn program(&mut self, s: &HumanSession, order: &Value, proposal: Option<u64>) {
        for command in s.given(self.seen.0).flatten() {
            self.seen.1 = mixed(self.seen.1, &command);
        }
        self.seen.0 = s.inputs();
        let mut order = order.clone();
        if let Some(proposal) = proposal {
            order["proposal"] = json!(proposal);
        }
        // From here on the person's orders come instead of something else.
        self.instead_of = None;
        self.push(order, "program", self.seen);
    }

    /// The program that sits beside the person from here on, by its name in the table.
    pub fn program_on(&mut self, s: &HumanSession, name: &str) {
        let turn = s.glance().observation.turn;
        self.programs
            .push(json!({"name": name, "from_turn": turn, "from_order": self.len()}));
    }

    /// `how`: "no", or "by hand" where the person has gone on without a word about it. `about` is where it stood as it was
    /// proposed ([`whereabouts`]).
    pub fn refused(&mut self, about: &Map<String, Value>, proposal: u64, order: &Value, how: &str) {
        let mut out = about.clone();
        out.insert("proposal".into(), json!(proposal));
        out.insert("order".into(), order.clone());
        out.insert("answer".into(), json!(how));
        out.insert("after_order".into(), json!(self.len()));
        self.refused.push(out.into());
        self.instead_of = Some(proposal);
    }

    /// What the person says at this moment, about a unit, a place and a proposal if there are such.
    pub fn remark(
        &mut self,
        s: &HumanSession,
        text: &str,
        unit: Option<usize>,
        place: Option<(u16, u16)>,
        proposal: Option<(u64, &Value)>,
    ) {
        let mut out = whereabouts(s, &json!({"unit": unit}));
        if let Some((x, y)) = place {
            out.insert("place".into(), json!([x, y]));
        }
        if let Some((number, order)) = proposal {
            out.insert("proposal".into(), json!(number));
            out.insert("order".into(), order.clone());
        }
        out.insert("text".into(), json!(text));
        out.insert("after_order".into(), json!(self.len()));
        self.remarks.push(out.into());
    }

    /// A plan as it is carried out: how much was in it, what the person left out, and whom they have taken over.
    pub fn plan(&mut self, s: &HumanSession, mut plan: Value) {
        plan["turn"] = json!(s.glance().observation.turn);
        plan["after_order"] = json!(self.len());
        self.plans.push(plan);
    }

    /// The program plays on by itself from here. `how` far: "this turn", "until something important", "until stopped", or
    /// "watched" where the person only looks on. Its orders in between had nobody's yes.
    pub fn plays_on(&mut self, s: &HumanSession, how: &str) {
        self.plays_no_more(s);
        let turn = s.glance().observation.turn;
        let orders = self.len();
        (self.alone).push(json!({"how": how, "from_turn": turn, "from_order": orders}));
    }

    /// It asks again, or the person plays.
    pub fn plays_no_more(&mut self, s: &HumanSession) {
        let orders = self.orders.len();
        if let Some(last) = self.alone.last_mut().filter(|l| l["to_order"].is_null()) {
            last["to_turn"] = json!(s.glance().observation.turn);
            last["to_order"] = json!(orders);
        }
    }

    pub fn remarks(&self) -> usize {
        self.remarks.len()
    }

    /// The person's side as a turn begins, once a turn. `points` are the objectives held.
    pub fn turn(&mut self, s: &HumanSession, points: i64) {
        let v = s.view();
        let o = &v.observation;
        if self.turns.last().is_some_and(|t| t["turn"] == o.turn) {
            return;
        }
        let mut army = std::collections::BTreeMap::<u8, usize>::new();
        for u in o.units.iter().filter(|u| u.owner == o.civ) {
            *army.entry(u.type_id).or_default() += 1;
        }
        let army: Vec<_> = army.into_iter().map(|(k, n)| json!([k, n])).collect();
        self.turns.push(json!({
            "turn": o.turn, "gold": o.treasury, "points": points, "cities": v.cities.len(),
            "units": army, "after_order": self.len(),
        }));
    }

    /// The file: what the readers of `*.orders` know, and all else under `together`.
    pub fn text(&self, s: &HumanSession) -> String {
        let v = s.view();
        let hex = |sum: u64| format!("{sum:016x}");
        let mut out = json!({
            "scenario": self.game.scenario, "civ": self.game.civ, "seed": self.game.seed,
            "policy": self.game.opponents.to_string(), "corrections": s.corrections_in_force(),
            "difficulty": s.difficulty(), "barbarian_level": s.barbarian_level(), "orders": self.orders,
        });
        if let Some(mark) = s.sheet_mark() {
            out["characters"] = json!(hex(mark));
        }
        if let Some(commit) = own_commit() {
            out["commit"] = json!(commit);
        }
        if let Some(edition) = &self.edition {
            out["edition"] = edition.words();
        }
        if let Some(world) = &self.game.world {
            out["world"] = world.words();
        }
        if let Some(settings) = self.game.settings.words() {
            out["settings"] = settings;
        }
        match s.deadline() {
            Some(d) => out["board"] = json!(hex(d.board.checksum())),
            None => {
                out["position"] = json!(hex(s.board()));
                out["unfinished"] = json!(matches!(v.phase, Phase::Human | Phase::Opponents));
            }
        }
        out["together"] = json!({
            "version": 1, "turn": v.observation.turn, "programs": self.programs, "refused": self.refused,
            "remarks": self.remarks, "turns": self.turns, "proposals": self.proposals,
            "marks": self.marks,
        });
        if !self.plans.is_empty() {
            out["together"]["plans"] = json!(self.plans);
        }
        if !self.alone.is_empty() {
            out["together"]["plays_on"] = json!(self.alone);
        }
        out.to_string()
    }

    /// The record of a game that has been loaded: from the file `text`, as far as that is about this game, and from the game
    /// itself. With how many of the file's orders are in it, and how many were left out: they were given on another way that the
    /// game has not gone.
    pub fn again(text: &str, game: &Game, s: &HumanSession) -> Option<(Self, usize, usize)> {
        let v: Value = serde_json::from_str(text).ok()?;
        let same = v["scenario"] == game.scenario.as_str()
            && v["civ"] == game.civ
            && v["seed"] == game.seed
            && v["policy"] == game.opponents.to_string()
            && v["world"] == game.world.map_or(Value::Null, |w| w.words());
        let t = v["together"].as_object().filter(|_| same)?;
        let list = |key: &str| t.get(key).and_then(Value::as_array).cloned();
        let marks: Vec<Mark> = serde_json::from_value(t.get("marks")?.clone()).ok()?;
        let orders = v["orders"].as_array().filter(|o| o.len() == marks.len())?;
        let mut game = game.clone();
        game.settings = Settings::parse(&v["settings"]).ok()?;
        let mut out = Self::new(game, Edition::parse(&v["edition"]).ok()?);
        let mut inputs = s.given(0);
        let mut at = FIRST;
        for (order, mark) in orders.iter().zip(&marks) {
            while at.0 < mark.0 {
                let Some(input) = inputs.next() else { break };
                at = (at.0 + 1, input.map_or(at.1, |c| mixed(at.1, &c)));
            }
            if at != *mark {
                break;
            }
            out.orders.push(order.clone());
            out.marks.push(*mark);
            out.seen = at;
        }
        let kept = out.len();
        let before = |list: Option<Vec<Value>>, key: &str| {
            let list = list.unwrap_or_default().into_iter();
            let within = |v: &Value| v[key].as_u64().is_some_and(|n| n <= kept as u64);
            list.filter(within).collect::<Vec<Value>>()
        };
        out.programs = before(list("programs"), "from_order");
        out.refused = before(list("refused"), "after_order");
        out.remarks = before(list("remarks"), "after_order");
        out.turns = before(list("turns"), "after_order");
        out.plans = before(list("plans"), "after_order");
        out.alone = before(list("plays_on"), "from_order");
        for played in &mut out.alone {
            // It went on after this, on another way.
            if played["to_order"].as_u64().is_none_or(|n| n > kept as u64) {
                played["to_order"] = json!(kept);
            }
        }
        out.proposals = t.get("proposals").and_then(Value::as_u64).unwrap_or(0);
        // What the file has not, or not yet: a game that was gone on with elsewhere.
        out.person(s);
        Some((out, kept, orders.len() - kept))
    }

    /// Writes the file whole or not at all.
    pub fn write(&self, s: &HumanSession, path: &Path) -> Result<(), String> {
        let folder = path.parent().ok_or("no folder")?;
        std::fs::create_dir_all(folder).map_err(|e| e.to_string())?;
        let beside = path.with_extension("orders.part");
        std::fs::write(&beside, self.text(s)).map_err(|e| e.to_string())?;
        std::fs::rename(&beside, path).map_err(|e| e.to_string())
    }

    /// A name for the file of this game in `folder` that is not taken: scenario, side and seed, and a number if need be.
    pub fn free_path(game: &Game, folder: &Path) -> PathBuf {
        let stem = game.stem();
        let name = |n: usize| match n {
            1 => format!("{stem}.orders"),
            n => format!("{stem}-{n}.orders"),
        };
        let mut paths = (1..).map(|n| folder.join(name(n)));
        paths
            .find(|p| !p.exists())
            .unwrap_or_else(|| folder.join(name(1)))
    }

    /// The files there may be of this game in `folder`.
    pub fn files_of(game: &Game, folder: &Path) -> Vec<PathBuf> {
        let stem = game.stem();
        let all = std::fs::read_dir(folder).into_iter().flatten().flatten();
        let own = |p: &PathBuf| {
            let name = p
                .file_name()
                .and_then(|n| n.to_str())
                .and_then(|n| n.strip_suffix(".orders"));
            let rest = name.and_then(|n| n.strip_prefix(&stem));
            rest.is_some_and(|r| {
                r.is_empty()
                    || r.strip_prefix('-')
                        .is_some_and(|n| n.parse::<u32>().is_ok())
            })
        };
        let mut paths: Vec<PathBuf> = all.map(|e| e.path()).filter(own).collect();
        paths.sort();
        paths
    }
}

impl Game {
    fn stem(&self) -> String {
        let file = self.scenario.rsplit('/').next().unwrap_or("game");
        let file = file.rsplit_once('.').map_or(file, |(stem, _)| stem);
        let clean = |c: char| if c.is_ascii_alphanumeric() { c } else { '-' };
        let file: String = file.chars().map(clean).collect();
        format!("{file}-civ{}-seed{}", self.civ, self.seed)
    }
}

fn is_answer(c: Command) -> bool {
    words::answers(&c)
}

/// Turn, place and kind of the unit or city that an order is for, by numbers.
pub fn whereabouts(s: &HumanSession, order: &Value) -> Map<String, Value> {
    let v = s.glance();
    let o = &v.observation;
    let mut out = Map::new();
    out.insert("turn".into(), json!(o.turn));
    let index = |key: &str| order[key].as_u64().map(|n| n as usize);
    if let Some(u) = index("unit").and_then(|n| o.units.iter().find(|u| u.index == n)) {
        out.insert("unit".into(), json!(u.index));
        out.insert("unit_type".into(), json!(u.type_id));
        out.insert("place".into(), json!([u.x, u.y]));
    } else if let Some(c) = index("city").and_then(|n| o.cities.iter().find(|c| c.index == n)) {
        out.insert("city".into(), json!(c.index));
        out.insert("place".into(), json!([c.x, c.y]));
    }
    out
}
