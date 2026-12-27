//! What becomes of a scenario file here, in one line of JSON: its version, maps, limit and civs, what the
//! preflight says is missing, why the original's AI refuses it, and with a bot how far a game with nobody in any
//! seat comes in the time given.
//!
//! cargo run --release -p engine --example scenario_survey -- SCENARIO [BOT SECONDS [SEED]]
//!
//! Rules and events are found as `shared/files.rs` does. `tools/scenario_survey.py` asks for many files.
#[path = "shared/files.rs"]
mod files;

use engine::human::HumanSession;
use engine::lineup::LineUp;
use std::path::Path;
use std::time::{Duration, Instant};

/// A scenario without a limit of its own counts as played to its end here.
const LONGEST: i16 = 400;

fn quoted(text: &str) -> String {
    let mut out = String::from("\"");
    for c in text.chars() {
        match c {
            '"' | '\\' => out.extend(['\\', c]),
            c if c.is_control() => out.push(' '),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

fn list(items: &[String]) -> String {
    let items: Vec<String> = items.iter().map(|i| quoted(i)).collect();
    format!("[{}]", items.join(","))
}

/// Lua scripts beside the file or in a folder "lua", as the client looks for them.
fn has_lua(file: &Path) -> bool {
    let entries = file.parent().and_then(|d| std::fs::read_dir(d).ok());
    entries.into_iter().flatten().flatten().any(|e| {
        let name = e.file_name().to_string_lossy().to_lowercase();
        name.ends_with(".lua") || (name == "lua" && e.path().is_dir())
    })
}

fn describe(path: &str, files: &files::Files) -> Result<String, String> {
    let sav = &files.saved;
    let look = engine::scenario::preflight(
        &files.bytes,
        &files.rules,
        files.events(),
        files.events_unreadable,
        has_lua(Path::new(path)),
    )?;
    let blocker = engine::native_ai::scenario_blocker(sav);
    let (units, cities) = (look.civs.iter()).fold((0, 0), |n, c| (n.0 + c.units, n.1 + c.cities));
    Ok(format!(
        "\"rules_above\":{},\"version\":{},\"maps\":{},\"width\":{},\"height\":{},\"turn\":{},\"limit\":{},\"options\":{},\"scenario\":{},\"objectives\":{},\"civs\":{},\"units\":{units},\"cities\":{cities},\"refused\":{},\"gaps\":{}",
        files.lent_by.is_some(),
        sav.version,
        sav.maps.len(),
        look.width,
        look.height,
        look.turn,
        sav.calendar.map_or(0, |c| c.maximum_turns),
        sav.ai_state.scenario_flags.unwrap_or(0),
        engine::scenario::is_scenario_file(sav),
        sav.objectives.is_some(),
        list(&look.civs.iter().map(|c| c.name.clone()).collect::<Vec<_>>()),
        blocker.map_or("null".into(), |b| quoted(&b)),
        list(&look.gaps),
    ))
}

fn play(files: &files::Files, bot: &str, limit: Duration, seed: u64) -> Result<String, String> {
    let began = Instant::now();
    let viewer = files.saved.player_civ.max(1);
    let lineup = LineUp::parse(bot)?;
    let mut s = HumanSession::watch_scenario(files.input(), viewer, lineup, seed)?;
    let first = s.view().observation.turn;
    let (mut turn, mut orders, mut slowest) = (first, 0u64, (0., first, None));
    let mut step = Instant::now();
    let end = loop {
        let mover = s.watched_mover();
        if s.advance(1) == 0 {
            break "over";
        }
        orders += 1;
        if mover.is_none() || s.watched_mover() != mover {
            let took = step.elapsed().as_secs_f64();
            if took > slowest.0 {
                slowest = (took, turn, mover);
            }
            step = Instant::now();
        }
        if mover.is_none() {
            turn = s.view().observation.turn;
            if s.deadline().is_some() {
                break "deadline";
            }
            if turn - first >= LONGEST {
                break "no limit";
            }
        }
        if began.elapsed() > limit {
            let took = step.elapsed().as_secs_f64();
            if took > slowest.0 {
                slowest = (took, turn, mover);
            }
            break "time";
        }
    };
    let slow = slowest.2.map_or("null".into(), |c: u8| c.to_string());
    Ok(format!(
        "\"bot\":{},\"end\":{},\"first\":{first},\"reached\":{turn},\"orders\":{orders},\"seconds\":{:.1},\"slowest\":{:.1},\"slowest_turn\":{},\"slowest_civ\":{slow},\"unported\":{}",
        quoted(bot),
        quoted(end),
        began.elapsed().as_secs_f64(),
        slowest.0,
        slowest.1,
        s.unported_reads()
    ))
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    let path = args.first().copied().unwrap_or_default();
    let seconds = |t: &str| t.parse().map(Duration::from_secs).map_err(|_| "SECONDS");
    let line = files::Files::load(path).and_then(|files| match args[..] {
        [_] => describe(path, &files),
        [_, bot, time] => play(&files, bot, seconds(time)?, 1),
        [_, bot, time, seed] => play(
            &files,
            bot,
            seconds(time)?,
            seed.parse().map_err(|_| "SEED")?,
        ),
        _ => Err("scenario_survey SCENARIO [BOT SECONDS [SEED]]".into()),
    });
    match line {
        Ok(line) => println!("{{{line}}}"),
        Err(why) => println!("{{\"error\":{}}}", quoted(&why)),
    }
}
