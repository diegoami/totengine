//! Lets a scenario play itself to its end and prints how each side came out, a line of JSON: for `tools/standard_results.py`, which
//! makes `docs/play/standard.json` of it.
//!
//! cargo run --release -p totui --example results -- SCENARIO LINEUP SEED [difficulty=0..5] [barbarians=0..3] [seat=person|idle [civ=1..7] [governs]]
//!
//! With `seat=person` the AI leads one side by a person's rules ([`engine::human::Standard`]), the one that its author means if none is named;
//! and with `governs` it may change the government, which it does not without (the results from before 2027-01-02 are so);
//! with `seat=idle` nobody gives an order there, which shows what the side is worth by itself.
//!
//! With the word `names` it prints the sides' names, the side that the author means and who says so, and plays nothing; with `titles` the
//! titles of all scenarios of the installation, as the start page has them.
//!
//! On all maps of the file where the game can play them so, as the clients do. Civs are numbers, and no name of the installation is in the
//! output. Without a limit of turns a game goes on to the end of the calendar, or is stopped after RESULTS_TURNS rounds (600) or
//! RESULTS_SECONDS (3600).
use engine::human::{Command, HumanSession, Phase, Standard};
use engine::lineup::LineUp;
use engine::victory::{final_score, objective_score, score_inputs, ObjectiveCountRule};
use engine::WorldState;
use serde_json::{json, Value};
use std::path::Path;
use std::time::Instant;
use totui::resources::{Resources, ScenarioFiles};
use totui::seat::{self, Asked};
use totui::watched::{can_be_won, from_words};

const RULE: ObjectiveCountRule = ObjectiveCountRule::TotppMajorObjectives;

fn cities(w: &WorldState, civ: u8) -> usize {
    let own = |c: &&engine::City| c.city_id != 0 && c.owner & 15 == u16::from(civ);
    w.cities.iter().filter(own).count()
}

/// The game nobody plays, and whether it is on all maps of the file.
fn watched(
    path: &str,
    lineup: LineUp,
    seed: u64,
    levels: Levels,
) -> Result<(HumanSession, bool), String> {
    let (mut scenario, _) = from_words(path, None)?;
    scenario.at_levels(levels.0, levels.1);
    scenario.play_all_maps()?;
    let all = scenario.on_all_maps();
    Ok((scenario.session(lineup, None, seed)?, all))
}

type Levels = (Option<u8>, Option<u8>);

/// The side that a client chooses when it opens the file: its author's, where the rules, a ReadMe or the file say so.
fn meant(resources: &Resources, files: &ScenarioFiles) -> Result<(u8, &'static str), String> {
    let all = files.all_maps;
    let (events, lua) = (files.events_of_a_new_game(), files.lua);
    let unread = files.events.unreadable;
    let rules = &resources.rules;
    let civs = engine::scenario::preflight_on(&files.bytes, rules, events, unread, lua, all)?.civs;
    let names: Vec<&str> = civs.iter().map(|c| c.name.as_str()).collect();
    let ruled = engine::totpp::meant_for_people(rules).filter(|_| files.lent_by.is_none());
    let meant: Vec<usize> = match ruled {
        Some(bits) => (0..civs.len())
            .filter(|&n| bits >> civs[n].civ & 1 != 0)
            .collect(),
        None => totui::resources::meant::meant(&files.path, &names),
    };
    let filed = civs.iter().position(|c| c.human_in_file).unwrap_or(0);
    let side = match meant.first() {
        Some(&best) if !meant.contains(&filed) => best,
        _ => filed,
    };
    let why = match (ruled.is_some(), meant.contains(&side), civs.get(side)) {
        (true, true, _) => "rules",
        (false, true, _) => "text",
        (_, _, Some(civ)) if civ.human_in_file => "file",
        _ => "first",
    };
    Ok((civs.get(side).ok_or("no side")?.civ, why))
}

/// A person's game, begun as the clients begin it, and the side.
fn seated(
    path: &str,
    lineup: LineUp,
    seed: u64,
    levels: Levels,
    civ: Option<u8>,
) -> Result<(HumanSession, bool, u8), String> {
    let home = std::env::var("CIVTOT_HOME").map_err(|_| "set CIVTOT_HOME")?;
    let home = Path::new(&home);
    let inside = Path::new(path)
        .strip_prefix(home)
        .map_err(|e| e.to_string())?;
    let inside = inside.to_string_lossy();
    let (resources, mut files) = Resources::load_scenario(home, &inside)?;
    let maps = engine::scenario::has_all_maps(
        &tot_kit::parse_sav(&files.bytes).map_err(|e| e.to_string())?,
    );
    // The sides are those of the game on all maps, as in the clients.
    files.all_maps = maps;
    let civ = match civ {
        Some(civ) => civ,
        None => meant(&resources, &files)?.0,
    };
    let (mut resources, mut files) = Resources::load_scenario(home, &inside)?;
    resources.use_events_of(&mut files, civ);
    resources.for_scripts(home, &mut files)?;
    let settings = seat::Settings {
        all_maps: maps,
        ..Default::default()
    };
    settings.take(home, &mut resources, &mut files, civ, seed)?;
    (files.difficulty, files.barbarians) = levels;
    seat::refuses(lineup, &resources, &files, civ)?;
    let identity = resources.scenario_identity();
    let s = seat::begin(&resources, &files, civ, lineup, seed, &identity)?;
    Ok((s, files.all_maps, civ))
}

/// The others move, and what the game asks is answered as the AI would, or as the game proposes.
fn settle(s: &mut HumanSession, ai: &mut Standard) -> Result<(), String> {
    loop {
        while s.phase() == Phase::Opponents {
            if s.deadline().is_some() {
                return Ok(());
            }
            if s.advance(256) == 0 {
                return Err("the round does not go on".into());
            }
        }
        if s.deadline().is_some() || s.phase() != Phase::Human {
            return Ok(());
        }
        if seat::goes_on(s)? {
            continue;
        }
        let Some(asked) = seat::asked(s) else {
            return Ok(());
        };
        let own = ai.answer(s).filter(|_| matches!(asked, Asked::Decision(_)));
        let taken = own.is_some_and(|command| seat::submit(s, command).is_ok());
        if !taken {
            seat::reply(s, &asked, &json!({}))?;
        }
    }
}

/// A turn of the person's side by the AI.
fn led(s: &mut HumanSession, ai: &mut Standard) -> Result<(), String> {
    while let Some(advice) = ai.next(s) {
        match seat::submit(s, advice.command) {
            Ok(_) => settle(s, ai)?,
            Err(_) => ai.leave(),
        }
        if s.deadline().is_some() || s.phase() != Phase::Human {
            return Ok(());
        }
    }
    seat::submit(s, Command::EndTurn)?;
    settle(s, ai)
}

fn main() -> Result<(), String> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [path, lineup, seed, levels @ ..] = args.as_slice() else {
        return Err("results SCENARIO LINEUP SEED [difficulty=0..5] [barbarians=0..3]".into());
    };
    let (lineup, seed) = (LineUp::parse(lineup)?, seed.parse().map_err(|_| "SEED")?);
    let word = |name: &str| levels.iter().find_map(|w| w.strip_prefix(name));
    if word("titles").is_some() {
        let home = std::env::var("CIVTOT_HOME").map_err(|_| "set CIVTOT_HOME")?;
        let all = totui::resources::gallery::catalogue(Path::new(&home));
        let titles: serde_json::Map<String, Value> = (all.scenarios.iter())
            .flat_map(|s| {
                s.starts
                    .iter()
                    .map(|t| (t.path.clone(), s.title.clone().into()))
            })
            .collect();
        println!("{}", Value::from(titles));
        return Ok(());
    }
    if word("names").is_some() {
        let (mut scenario, _) = from_words(path, None)?;
        scenario.play_all_maps()?;
        let civs = scenario.preflight()?.civs;
        let names: Vec<Value> = civs.iter().map(|c| json!([c.civ, c.name.trim()])).collect();
        let home = std::env::var("CIVTOT_HOME").map_err(|_| "set CIVTOT_HOME")?;
        let inside = Path::new(path)
            .strip_prefix(&home)
            .map_err(|e| e.to_string())?;
        let (resources, mut files) =
            Resources::load_scenario(Path::new(&home), &inside.to_string_lossy())?;
        files.all_maps = scenario.on_all_maps();
        let (side, why) = meant(&resources, &files)?;
        println!(
            "{}",
            json!({ "names": names, "meant": side, "why": why,
            "defeat": scenario.saved.objectives.map(|o| o.marginal_defeat) })
        );
        return Ok(());
    }
    let number = |name: &str| {
        let n = word(name).map(|n| n.parse::<u8>().map_err(|_| format!("{name}{n}")));
        n.transpose()
    };
    let at = (number("difficulty=")?, number("barbarians=")?);
    let began = Instant::now();
    let (mut s, all_maps, person) = match word("seat=") {
        Some("person" | "idle") => {
            let (s, all, civ) = seated(path, lineup, seed, at, number("civ=")?)?;
            (s, all, Some(civ))
        }
        _ => {
            let (s, all) = watched(path, lineup, seed, at)?;
            (s, all, None)
        }
    };
    let (scenario, _) = from_words(path, None)?;
    let board = s.whole_board();
    let first = board.turn;
    let sides: Vec<u8> = (1..8).filter(|&c| board.civ_alive(c)).collect();
    let before: Vec<usize> = sides.iter().map(|&c| cities(board, c)).collect();
    let longest = std::env::var("RESULTS_TURNS").map_or(Ok(600), |n| n.parse());
    let longest: u32 = longest.map_err(|_| "RESULTS_TURNS is a number")?;
    let seconds = std::env::var("RESULTS_SECONDS").map_or(Ok(3600), |n| n.parse());
    let seconds: u64 = seconds.map_err(|_| "RESULTS_SECONDS is a number")?;
    let mut rounds = 0;
    let mut ai = person.map(|_| s.standard(false)).transpose()?;
    ai = ai.map(|ai| ai.governing(word("governs").is_some()));
    if let Some(ai) = &mut ai {
        settle(&mut s, ai)?;
    }
    while rounds < longest && began.elapsed().as_secs() < seconds && s.deadline().is_none() {
        if let Some(ai) = &mut ai {
            if s.phase() != Phase::Human {
                break;
            }
            if word("seat=") == Some("idle") {
                seat::submit(&mut s, Command::EndTurn)?;
                settle(&mut s, ai)?;
            } else {
                led(&mut s, ai)?;
            }
            rounds += 1;
            continue;
        }
        let ends_round = s.watched_mover().is_none();
        if s.advance(1) == 0 {
            break;
        }
        rounds += u32::from(ends_round);
    }
    let deadline = s.deadline().map(|d| d.board.clone());
    let now = s.whole_board();
    let person_out = person.is_some() && !matches!(s.phase(), Phase::Human | Phase::Opponents);
    let over = now.game_over.is_some() || person_out;
    let end: &WorldState = deadline.as_deref().unwrap_or(now);
    let rules = &scenario.resources().rules;
    let counts = can_be_won(&scenario.saved);
    let set = scenario.saved.objectives.filter(|_| counts);
    let out: Vec<Value> = (sides.iter().zip(&before))
        .map(|(&civ, before)| {
            let won = objective_score(end, civ, RULE).filter(|_| counts);
            json!({"civ": civ, "points": won.as_ref().map(|o| o.own), "verdict": won.map(|o| o.verdict.rank()),
                "cities": [before, cities(end, civ)], "alive": end.civ_alive(civ),
                "score": final_score(&score_inputs(end, rules, civ, 0)).final_score()})
        })
        .collect();
    let bytes = std::fs::read(path).map_err(|e| e.to_string())?;
    let mark = totui::resources::edition::known_by(&bytes);
    let ended = match (deadline.is_some(), over) {
        (true, _) => "deadline",
        (_, true) => "over",
        _ => "stopped",
    };
    // The boxes before the end: where the author's event ends the game, its words say who has won.
    let told = s.glance().event_texts.clone();
    let told = &told[told.len().saturating_sub(4)..];
    println!(
        "{}",
        json!({"mark": mark.map(|m| format!("{m:016x}")), "seed": seed, "person": person, "lineup": lineup.to_string(), "difficulty": s.difficulty(), "barbarians": s.barbarian_level(),
            "needed": set.map(|o| o.marginal_victory), "decides": set.and_then(|o| o.protagonist()), "all_maps": all_maps,
            "told": over.then_some(told), "first": first, "turn": end.turn, "rounds": rounds, "ended": ended,
            "gaps": s.unported_reads(), "sides": out, "seconds": began.elapsed().as_secs_f64().round()})
    );
    Ok(())
}
