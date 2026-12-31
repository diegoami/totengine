//! One seat of a scenario played by orders in JSON: how it is opened and begun, what an order means, and a finished game
//! read back from its orders (`*.orders`). `examples/seat.rs` takes the orders from another program, the clients from a
//! recorded game to show it again. The words are in `docs/play/protocol.md`.

use crate::resources::{Resources, ScenarioFiles};
use engine::human::{
    Command, Decision, Entity, HumanSession, Phase, Request, ScenarioInput, TalksReply,
};
use engine::lineup::LineUp;
use engine::player::OrderResult;
use serde_json::Value;
use std::collections::VecDeque;
use std::io::Read;
use std::path::Path;

type At = (u16, u16);

/// Begins a person's game of a scenario as both clients do. `opponents` is one policy for all, or who plays whom.
pub fn begin(
    resources: &Resources,
    files: &ScenarioFiles,
    civ: u8,
    opponents: impl Into<LineUp>,
    seed: u64,
    identity: &str,
) -> Result<HumanSession, String> {
    let input = ScenarioInput {
        path: &files.path,
        snapshot: &files.bytes,
        rules: resources.rules.clone(),
        events: files.event_engine(),
    };
    let mut s = HumanSession::scenario_begun(input, civ, opponents, seed, identity, files.start())?;
    // First, for an event of the opening turn may need one.
    s.ask_corrections_but(files.unwanted())?;
    // The events of the turn the scenario begins on, as in the original.
    if s.may_run_opening_events() {
        submit(&mut s, Command::OpeningEvents)?;
    }
    // Units keep off terrain the scenario's rules close, as in the original.
    if s.may_close_terrain() {
        submit(&mut s, Command::CloseTerrain)?;
    }
    s.ask_city_names()?;
    Ok(s)
}

pub fn submit(s: &mut HumanSession, command: Command) -> Result<Option<OrderResult>, &'static str> {
    let v = s.view();
    let request = Request {
        civ: v.observation.civ,
        revision: v.revision,
        id: s.next_request_id()?,
        command,
    };
    s.submit(request).map(|r| r.result)
}

fn number(v: &Value, key: &str) -> Result<i64, String> {
    v[key].as_i64().ok_or(format!("{key}: a number is missing"))
}

fn place(v: &Value) -> Result<At, String> {
    let part = |i: usize| v["to"][i].as_u64().and_then(|n| u16::try_from(n).ok());
    Ok((part(0).ok_or("to: [x, y]")?, part(1).ok_or("to: [x, y]")?))
}

fn entity(list: &[Entity], index: i64) -> Result<Entity, String> {
    let wanted = usize::try_from(index).map_err(|_| "a negative index")?;
    let found = list.iter().copied().find(|e| e.slot == wanted);
    found.ok_or(format!("{index} is not there"))
}

/// The answer the game itself proposes, by its number in the question.
pub fn proposed(d: &Decision) -> i64 {
    match d {
        Decision::Research {
            available, default, ..
        } => default.or(available.first().copied()).unwrap_or(0) as i64,
        Decision::Government { eligible, .. } => eligible.last().map_or(0, |g| i64::from(*g)),
        Decision::Founding { .. } => 1,
        Decision::ShipPart { open, .. } => open.first().map_or(0, |k| i64::from(*k)),
        _ => 0,
    }
}

/// The command that gives this answer. Where it leaves something open, what the game proposes is taken.
pub fn answer(s: &HumanSession, d: &Decision, a: &Value) -> Result<Command, String> {
    let given = a["answer"].as_i64().unwrap_or_else(|| proposed(d));
    let yes = given == 1;
    Ok(match d {
        Decision::Research { id, .. } => Command::Research {
            decision: *id,
            advance: given as usize,
        },
        Decision::Government { id, .. } => Command::Government {
            decision: *id,
            government: given as u8,
        },
        Decision::Rates { id, opening, .. } => Command::ReviewRates {
            decision: *id,
            science: a["science"].as_u64().map_or(opening[2], |n| n as u8),
            tax: a["tax"].as_u64().map_or(opening[0], |n| n as u8),
        },
        Decision::Founding { id, .. } if !yes => Command::CancelFound { decision: *id },
        Decision::Founding { id, .. } => {
            let proposed = s.proposed_city_name();
            let proposed = proposed.as_deref().unwrap_or("New City");
            let name = a["text"].as_str().unwrap_or(proposed);
            Command::NameCity {
                decision: *id,
                name: engine::player::CityName::new(name)?,
            }
        }
        Decision::Ransom { id, .. } => Command::AnswerRansom {
            decision: *id,
            pay: yes,
        },
        Decision::ShipPart { id, .. } => Command::ShipPart {
            decision: *id,
            kind: given as u8,
        },
        Decision::Emissary { id, .. } => Command::AnswerEmissary { decision: *id, yes },
        Decision::Audience { id, choices, .. } => Command::AnswerAudience {
            decision: *id,
            choice: usize::try_from(given)
                .ok()
                .filter(|&n| n < choices.len())
                .unwrap_or(0),
        },
        // The place of the option; the boxes stay as they are.
        Decision::Script { id, question } => Command::AnswerScript {
            decision: *id,
            option: given as u16,
            boxes: question.first_answer().1,
        },
        Decision::Talks { id, .. } => Command::ReplyToTalks {
            decision: *id,
            reply: match given {
                1 => TalksReply::PreviewPeace,
                2 => TalksReply::OfferPeace,
                3 => TalksReply::Back,
                _ => TalksReply::Leave,
            },
        },
    })
}

/// ToTPP's number of a key: `code`, or `key`, a letter or digit as it stands on the keyboard.
fn key_code(a: &Value) -> Result<u16, String> {
    if let Some(code) = a["code"].as_u64() {
        return u16::try_from(code).map_err(|_| "no such code".into());
    }
    match a["key"].as_str().map(str::as_bytes) {
        Some([key]) if key.is_ascii_alphanumeric() => Ok(key.to_ascii_uppercase().into()),
        _ => Err("key: a letter or digit, or code: a number".into()),
    }
}

fn command(s: &HumanSession, a: &Value) -> Result<Command, String> {
    let v = s.view();
    let unit = || entity(&v.units, number(a, "unit")?);
    let in_hand = || {
        let can = unit().map(|unit| s.may_be_in_hand(unit).then_some(unit))?;
        can.ok_or("this unit has no movement left, so nobody has it in hand".to_string())
    };
    let city = || entity(&v.cities, number(a, "city")?);
    let any_city = || entity(&v.known_cities, number(a, "city")?);
    let job = |job: u8| Ok::<_, String>(Command::TerrainJob { unit: unit()?, job });
    let sure = a["sure"].as_bool().unwrap_or(false);
    use engine::terrain_work as work;
    Ok(match a["action"].as_str().unwrap_or("") {
        "move" => {
            let (unit, to) = (unit()?, place(a)?);
            if sure {
                return Ok(Command::MoveSure { unit, to });
            }
            if let Ok(engine::transport::Landfall::Unit(_)) = s.preview_landfall(unit, to) {
                return Ok(Command::Landfall { unit, to });
            }
            if let Some((city, items)) = s.preview_caravan(unit, to)? {
                return Err(format!(
                    "caravan options {items:?} at city {}: help_wonder or trade_route",
                    city.slot
                ));
            }
            Command::Move { unit, to }
        }
        "goto" => Command::GoTo {
            unit: unit()?,
            to: place(a)?,
        },
        "found_city" => Command::BeginFound { unit: unit()? },
        "road" => job(work::ROAD)?,
        "irrigation" => job(work::IRRIGATE)?,
        "mine" => job(work::MINE)?,
        "transform" => job(work::TRANSFORM)?,
        "airbase" => job(work::AIRBASE)?,
        "fortress" => job(work::FORTRESS)?,
        "pollution" => job(work::POLLUTION)?,
        "pillage" => Command::Pillage {
            unit: unit()?,
            choice: a["choice"].as_u64().unwrap_or(0) as u8,
            sure,
        },
        "fortify" => Command::Fortify { unit: unit()? },
        // To another map by the ways that begin here: `map`, or the first that is open.
        "cross" => {
            let unit = unit()?;
            let ways = s.ways_across(unit)?;
            let open = ways.iter().find(|w| w.1).map(|w| w.0);
            let map = a["map"].as_u64().map(|map| map as usize).or(open);
            let map = map.ok_or("no way to another map is open to it here now")?;
            Command::Cross { unit, map }
        }
        "launch_ship" => Command::LaunchShip,
        "sentry" => Command::Sentry { unit: unit()? },
        "disband" => Command::Disband { unit: unit()? },
        "unload" => Command::Unload { unit: unit()? },
        "join_city" => Command::JoinCity { unit: unit()? },
        "home_city" => Command::SetHomeCity { unit: unit()? },
        "automate" => Command::Automate { unit: unit()? },
        "wake" => Command::ClearOrders { unit: unit()? },
        "skip" => Command::Skip { unit: unit()? },
        "airlift" => {
            let city = entity(&v.cities, number(a, "to_city")?)?;
            Command::Airlift {
                unit: unit()?,
                city,
                risk: sure,
            }
        }
        "expel" => Command::Expel {
            unit: unit()?,
            to: place(a)?,
        },
        "paradrop" => Command::Paradrop {
            unit: unit()?,
            to: place(a)?,
            sure,
        },
        "help_wonder" => Command::HelpWonder {
            unit: unit()?,
            city: city()?,
        },
        "trade_route" => Command::EstablishRoute {
            unit: unit()?,
            city: any_city()?,
        },
        "bribe" => Command::BribeUnit {
            unit: unit()?,
            to: place(a)?,
            sabotage: false,
        },
        "mission" => {
            let mission = number(a, "mission")? as u8;
            Command::DiplomatMission {
                unit: unit()?,
                city: any_city()?,
                mission,
                sure,
            }
        }
        "incite" => Command::InciteRevolt {
            unit: unit()?,
            city: any_city()?,
            choice: 1,
        },
        "build" => {
            let item = match (a["unit_type"].as_i64(), a["improvement"].as_i64()) {
                (Some(k), _) => k,
                (_, Some(i)) => i.checked_neg().ok_or("build: no such improvement")?,
                _ => return Err("build: unit_type or improvement".into()),
            };
            Command::Production {
                city: city()?,
                item: item as i8,
            }
        }
        "buy" => {
            let city = city()?;
            let p = v.city_production.iter().find(|p| p.index == city.slot);
            Command::Buy {
                city,
                quote: p.ok_or("no production")?.hurry?,
            }
        }
        "sell" => {
            let city = city()?;
            let id = number(a, "improvement")?;
            let p = v
                .city_production
                .iter()
                .find(|p| p.index == city.slot)
                .ok_or("no production")?;
            let quote = p
                .improvements
                .iter()
                .find(|i| i64::from(i.0) == id)
                .ok_or("not there")?;
            Command::Sell {
                city,
                quote: quote.1?,
            }
        }
        "work" => Command::Worker {
            city: city()?,
            tile: number(a, "square")? as u8,
        },
        "specialist" => Command::Specialist {
            city: city()?,
            slot: number(a, "index")? as u8,
        },
        "rates" => Command::Rates {
            science: number(a, "science")? as u8,
            tax: number(a, "tax")? as u8,
        },
        "research_goal" => Command::Goal {
            advance: a["advance"].as_u64().map(|n| n as usize),
        },
        "revolution" => Command::Revolution,
        "talk" => Command::BeginTalks {
            other: number(a, "civ")? as u8,
        },
        // For the scenario's scripts: the unit in hand, and a key that they listen to.
        "pick" => Command::PickUnit {
            unit: in_hand()?,
            chosen: true,
        },
        "key" => Command::PressKey {
            code: key_code(a)?,
            unit: a["unit"].as_i64().map(|_| in_hand()).transpose()?,
        },
        "end_turn" => Command::EndTurn,
        other => return Err(format!("no action {other:?}")),
    })
}

/// A step into a city nobody defends is an order of its own; the clients choose it as this does.
fn walk_in(s: &mut HumanSession, c: Command, why: &str) -> Result<Option<OrderResult>, String> {
    let (Command::Move { unit, to } | Command::MoveSure { unit, to }) = c else {
        return Err(why.into());
    };
    let v = s.view();
    let there = v.observation.cities.iter().find(|k| (k.x, k.y) == to);
    let there = there.filter(|_| why.contains("occupy it instead"));
    let city = there.and_then(|k| v.known_cities.iter().find(|e| e.slot == k.index));
    let city = *city.ok_or(why.to_string())?;
    let order = match c {
        Command::MoveSure { .. } => Command::OccupySure { unit, city },
        _ => Command::Occupy { unit, city },
    };
    Ok(submit(s, order)?)
}

/// The questions a person's client can show, asked for before the first order that needs them.
fn prepare(s: &mut HumanSession, command: &Command) -> Result<(), String> {
    if matches!(
        command,
        Command::GoTo { .. } | Command::Automate { .. } | Command::SetHomeCity { .. }
    ) && !s.asks_live_units()
    {
        submit(s, Command::LiveUnits)?;
    }
    if *command == Command::EndTurn && !s.barbarians_move() && s.may_wake_barbarians() {
        submit(s, Command::WakeBarbarians)?;
    }
    Ok(())
}

/// Gives an order: with the questions it needs first, and as the order of its own that a step into an empty city is.
pub fn order(s: &mut HumanSession, a: &Value) -> Result<Option<OrderResult>, String> {
    let c = command(s, a)?;
    prepare(s, &c)?;
    match submit(s, c) {
        Ok(done) => Ok(done),
        Err(why) => walk_in(s, c, why),
    }
}

/// The commit this build was made from, if it knows.
pub fn own_commit() -> Option<&'static str> {
    Some(env!("TOTENGINE_BUILD")).filter(|c| is_commit(c))
}

fn is_commit(text: &str) -> bool {
    (7..=40).contains(&text.len()) && text.bytes().all(|b| b.is_ascii_hexdigit())
}

/// More orders than any game has, and more text.
const MOST_ORDERS: usize = 1_000_000;
const MOST_BYTES: u64 = 64 << 20;

/// A finished game by its orders, as `tools/player/seat.py` writes it. Anybody may have written the file.
#[derive(Debug, Clone, PartialEq)]
pub struct Recorded {
    pub scenario: String,
    /// The seat that was played.
    pub civ: u8,
    pub seed: u64,
    /// Who played the others: one policy for all, or with others for single civs.
    pub opponents: LineUp,
    /// The mark of the characters' settings ([`HumanSession::sheet_mark`]), if any of them played.
    pub characters: Option<u64>,
    /// The checksum of the board it ended on; older files do not name it.
    pub board: Option<u64>,
    /// The commit of the build it was made with, if the file names one.
    pub commit: Option<String>,
    /// The corrections it was played by, if the file names them ([`HumanSession::corrections_in_force`]): a later build asks
    /// for no others.
    pub corrections: Option<u64>,
    /// The level it was played at, if the file names it: the scenario's own or the one chosen instead.
    pub difficulty: Option<u8>,
    /// The barbarians' level likewise.
    pub barbarians: Option<u8>,
    /// The orders, and apart from them the answers: the file has an answer before the order that brought the question.
    orders: VecDeque<Value>,
    answers: VecDeque<Value>,
    given: usize,
}

impl Recorded {
    pub fn load(path: &Path) -> Result<Self, String> {
        let file = std::fs::File::open(path).map_err(|e| e.to_string())?;
        let mut text = String::new();
        let read = file.take(MOST_BYTES + 1).read_to_string(&mut text);
        read.map_err(|e| e.to_string())?;
        if text.len() as u64 > MOST_BYTES {
            return Err("it is too large for a recorded game".into());
        }
        Self::parse(&text)
    }

    pub fn parse(text: &str) -> Result<Self, String> {
        let v: Value =
            serde_json::from_str(text).map_err(|e| format!("it is no recorded game: {e}"))?;
        let word = |key: &str| {
            let word = v[key].as_str().map(str::to_string);
            word.ok_or(format!("it is no recorded game: {key} is missing"))
        };
        let count = |key: &str| {
            let count = v[key].as_u64();
            count.ok_or(format!("it is no recorded game: {key} is no whole number"))
        };
        let civ = u8::try_from(count("civ")?).ok();
        let civ = civ.filter(|c| (1..8).contains(c));
        let opponents = LineUp::parse(&word("policy")?)?;
        let characters = match &v["characters"] {
            Value::Null => None,
            mark => {
                let mark = mark.as_str().filter(|m| m.len() == 16);
                let mark = mark.and_then(|m| u64::from_str_radix(m, 16).ok());
                Some(mark.ok_or("the mark of its characters is none")?)
            }
        };
        let all = (v["orders"].as_array()).ok_or("it is no recorded game: orders are missing")?;
        if all.len() > MOST_ORDERS {
            return Err("it has too many orders for a recorded game".into());
        }
        let (mut orders, mut answers) = (VecDeque::new(), VecDeque::new());
        for (i, o) in all.iter().enumerate() {
            match (o["action"].is_string(), o["answer"].is_i64()) {
                (true, _) => orders.push_back(o.clone()),
                (_, true) => answers.push_back(o.clone()),
                _ => return Err(format!("its order {} is neither one nor an answer", i + 1)),
            }
        }
        let board = match &v["board"] {
            Value::Null => None,
            board => {
                let sum = board.as_str().and_then(|b| u64::from_str_radix(b, 16).ok());
                Some(sum.ok_or("its board is no checksum")?)
            }
        };
        let commit = match &v["commit"] {
            Value::Null => None,
            commit => {
                let named = commit.as_str().filter(|c| is_commit(c));
                Some(named.ok_or("its commit is none")?.to_string())
            }
        };
        let corrections = match &v["corrections"] {
            Value::Null => None,
            number => {
                // Beyond this a program that reads JSON's numbers as floating ones would change it.
                let number = number.as_u64().filter(|n| *n < 1 << 53);
                Some(number.ok_or("its corrections are no number")?)
            }
        };
        // Older files name neither, and mean the scenario's own.
        let level = |key: &str| match &v[key] {
            Value::Null => Ok(None),
            level => {
                let level = level.as_u64().and_then(|d| u8::try_from(d).ok());
                level.map(Some).ok_or(format!("its {key} is no level"))
            }
        };
        let (difficulty, barbarians) = (level("difficulty")?, level("barbarian_level")?);
        Ok(Self {
            scenario: word("scenario")?,
            civ: civ.ok_or("its civilization is not one from 1 to 7")?,
            seed: count("seed")?,
            opponents,
            characters,
            board,
            commit,
            corrections,
            difficulty,
            barbarians,
            orders,
            answers,
            given: 0,
        })
    }

    /// The game at its beginning, against the opponents it was played against and no others.
    pub fn begin(
        &self,
        resources: &Resources,
        files: &ScenarioFiles,
        civ: u8,
        identity: &str,
    ) -> Result<HumanSession, String> {
        let s = begin(resources, files, civ, self.opponents, self.seed, identity)?;
        same_characters(&s, self.characters)?;
        Ok(s)
    }

    /// The next thing to happen: an item of the others' moves, an answer or an order. False when the game is over, or
    /// the orders are; and what went wrong where this build does not take one of them.
    pub fn step(&mut self, s: &mut HumanSession) -> Result<bool, String> {
        if s.deadline().is_some() {
            return Ok(false);
        }
        match s.phase() {
            Phase::Opponents if s.advance(1) == 0 => return Err("the round does not go on".into()),
            Phase::Opponents => return Ok(true),
            Phase::Human => {}
            _ => return Ok(false),
        }
        if let Some(unit) = s.long_move_question() {
            submit(s, Command::LongMove { unit, go_on: true })?;
            return Ok(true);
        }
        if let Some(d) = s.view().decision {
            let Some(a) = self.answers.pop_front() else {
                return Err("the game asks something that nobody asked then".into());
            };
            let c = answer(s, &d, &a)?;
            submit(s, c)?;
            return Ok(true);
        }
        let Some(o) = self.orders.pop_front() else {
            return Ok(false);
        };
        self.given += 1;
        let named = o["action"].as_str().unwrap_or("?").to_string();
        order(s, &o).map_err(|why| format!("its order {}, {named}: {why}", self.given))?;
        Ok(true)
    }

    /// Orders or answers are left over.
    pub fn unfinished(&self) -> bool {
        !self.orders.is_empty() || !self.answers.is_empty()
    }
}

/// Whether the characters of a game are those a record names, by the mark of their settings.
pub fn same_characters(s: &HumanSession, named: Option<u64>) -> Result<(), String> {
    match (s.sheet_mark(), named) {
        (now, then) if now == then => Ok(()),
        (Some(_), None) => Err("it does not say which settings its characters played by".into()),
        _ => Err(
            "it was played against a character of ToTEngine whose settings are others now".into(),
        ),
    }
}

/// Why these opponents do not play against a person in this seat.
pub fn refuses(
    opponents: impl Into<LineUp>,
    resources: &Resources,
    files: &ScenarioFiles,
    civ: u8,
) -> Result<(), String> {
    if !opponents.into().against(civ).has_the_originals() {
        return Ok(());
    }
    let saved = tot_kit::parse_sav(&files.bytes).map_err(|e| e.to_string())?;
    let events = files.events_of_a_new_game();
    let why =
        engine::native_ai::seat_blocker(&saved, &resources.rules, events, civ, files.all_maps);
    why.map_or(Ok(()), |why| {
        Err(format!("the original's AI does not play this seat: {why}"))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_key_is_a_letter_a_digit_or_a_number_of_totpps() {
        let code = |a: Value| key_code(&a);
        assert_eq!(code(serde_json::json!({"key": "k"})), Ok(75));
        assert_eq!(code(serde_json::json!({"key": "1"})), Ok(49));
        assert_eq!(code(serde_json::json!({"code": 178})), Ok(178));
        for wrong in ["F3", "", "é", "-"] {
            assert!(
                code(serde_json::json!({ "key": wrong })).is_err(),
                "{wrong}"
            );
        }
        assert!(code(serde_json::json!({"code": 70_000})).is_err());
        assert!(code(serde_json::json!({})).is_err());
    }

    #[test]
    fn a_record_names_its_levels() {
        for key in ["difficulty", "barbarian_level"] {
            let record = |level: Value| {
                let mut game = serde_json::json!({
                    "scenario": "a.scn", "civ": 1, "seed": 2, "policy": "builtin-1", "orders": [],
                });
                game[key] = level;
                let levels = |r: Recorded| (r.difficulty, r.barbarians);
                Recorded::parse(&game.to_string()).map(levels)
            };
            let named = match key {
                "difficulty" => (Some(2), None),
                _ => (None, Some(2)),
            };
            assert_eq!(record(2.into()), Ok(named));
            assert_eq!(
                record(Value::Null),
                Ok((None, None)),
                "older files name none"
            );
            for wrong in [Value::from("hard"), (-1).into(), 300.into(), 1.5.into()] {
                assert!(record(wrong.clone()).is_err(), "{wrong}");
            }
        }
    }

    #[test]
    fn a_record_names_who_played_whom() {
        use engine::campaign::AiPolicy::{Character1, OriginalUnits1};
        let record = |policy: &str, characters: Value| {
            let game = serde_json::json!({
                "scenario": "a.scn", "civ": 1, "seed": 2, "policy": policy, "orders": [], "characters": characters,
            });
            Recorded::parse(&game.to_string()).map(|r| (r.opponents, r.characters))
        };
        let odd = LineUp::from(OriginalUnits1).with(6, Character1);
        let mark = "00000000000000ab";
        let line = "original-units-1,6=character-1";
        assert_eq!(record(line, mark.into()), Ok((odd, Some(0xab))));
        let all = LineUp::from(OriginalUnits1);
        assert_eq!(record("original-units-1", Value::Null), Ok((all, None)));
        assert!(record("nobody", Value::Null).is_err());
        for wrong in [Value::from("ab"), 171.into(), "x0000000000000ab".into()] {
            assert!(record(line, wrong.clone()).is_err(), "{wrong}");
        }
    }
}
