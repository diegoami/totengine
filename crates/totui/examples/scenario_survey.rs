//! What becomes of a scenario file here, in one line of JSON: its version, maps, limit and civs, what the
//! preflight says is missing (on all its maps, as the clients open it), why the original's AI refuses it, and with a bot how far a game with nobody in any
//! seat comes in the time given.
//!
//! cargo run --release -p totui --example scenario_survey -- SCENARIO [BOT SECONDS [SEED]]
//!
//! SCENARIO lies in the installation of `CIVTOT_HOME` and is opened as the clients open it ([`totui::watched`]).
//! `tools/scenario_survey.py` asks for many files.
use engine::lineup::LineUp;
use std::time::{Duration, Instant};
use totui::watched::{from_words, Watched};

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

fn describe(files: &Watched) -> Result<String, String> {
    let sav = &files.saved;
    let look = files.preflight()?;
    let blocker = engine::native_ai::scenario_blocker(sav, files.on_all_maps());
    let (units, cities) = (look.civs.iter()).fold((0, 0), |n, c| (n.0 + c.units, n.1 + c.cities));
    Ok(format!(
        "\"rules_above\":{},\"version\":{},\"maps\":{},\"width\":{},\"height\":{},\"turn\":{},\"limit\":{},\"options\":{},\"scenario\":{},\"difficulty\":{},\"barbarian_level\":{},\"objectives\":{},\"civs\":{},\"units\":{units},\"cities\":{cities},\"refused\":{},\"gaps\":{}",
        files.lent_by().is_some(),
        sav.version,
        sav.maps.len(),
        look.width,
        look.height,
        look.turn,
        sav.calendar.map_or(0, |c| c.maximum_turns),
        sav.ai_state.scenario_flags.unwrap_or(0),
        engine::scenario::is_scenario_file(sav),
        sav.difficulty,
        sav.barbarian_level,
        sav.objectives.is_some(),
        list(&look.civs.iter().map(|c| c.name.clone()).collect::<Vec<_>>()),
        blocker.map_or("null".into(), |b| quoted(&b)),
        list(&look.gaps),
    ))
}

fn play(files: &Watched, bot: &str, limit: Duration, seed: u64) -> Result<String, String> {
    let began = Instant::now();
    let lineup = LineUp::parse(bot)?;
    let mut s = files.session(lineup, None, seed)?;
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
    let kinds = s.unported_kinds();
    let kinds: Vec<_> = (kinds.iter())
        .map(|(what, detail, times)| format!("{what} {detail:#x}: {times}"))
        .collect();
    let slow = slowest.2.map_or("null".into(), |c: u8| c.to_string());
    Ok(format!(
        "\"bot\":{},\"difficulty\":{},\"barbarian_level\":{},\"end\":{},\"first\":{first},\"reached\":{turn},\"orders\":{orders},\"seconds\":{:.1},\"slowest\":{:.1},\"slowest_turn\":{},\"slowest_civ\":{slow},\"unported\":{},\"unported_kinds\":{}",
        quoted(bot),
        s.difficulty(),
        s.barbarian_level(),
        quoted(end),
        began.elapsed().as_secs_f64(),
        slowest.0,
        slowest.1,
        s.unported_reads(),
        list(&kinds)
    ))
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    let path = args.first().copied().unwrap_or_default();
    let seconds = |t: &str| t.parse().map(Duration::from_secs).map_err(|_| "SECONDS");
    let opened = from_words(path, None).and_then(|(mut files, _)| {
        // As the clients do.
        files.play_all_maps()?;
        Ok(files)
    });
    let line = opened.and_then(|files| match args[..] {
        [_] => describe(&files),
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
