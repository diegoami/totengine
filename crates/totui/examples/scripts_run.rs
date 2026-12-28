//! Lets a scenario play itself with its Lua scripts and says what they printed, told and could not do.
//!
//! cargo run --release -p totui --example scripts_run -- SCENARIO [BOT] [SEED] [TURNS]
use engine::lineup::LineUp;
use std::time::Instant;
use totui::watched::from_words;

fn main() -> Result<(), String> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let path = args.first().ok_or("which scenario?")?;
    let bot = LineUp::parse(args.get(1).map_or("builtin-1", String::as_str))?;
    let number = |at: usize, or: i64| args.get(at).map_or(Ok(or), |a| a.parse());
    let seed = number(2, 1).map_err(|_| "seed")? as u64;
    let turns = number(3, 10).map_err(|_| "turns")?;
    let (scenario, sheet) = from_words(path, None)?;
    let mut s = scenario.session(bot, sheet, seed)?;
    let first = i64::from(s.view().observation.turn);
    let start = Instant::now();
    let mut heard = 0;
    loop {
        let view = s.view();
        let new = (view.event_serial - heard).min(view.event_texts.len() as u64) as usize;
        for text in &view.event_texts[view.event_texts.len() - new..] {
            println!("[{}] {}", view.observation.turn, text.replace('\n', " | "));
        }
        heard = view.event_serial;
        // The scenario's last turn has come: here the clients show how it ended.
        if let Some(end) = s.deadline() {
            for rule in [
                engine::victory::ObjectiveCountRule::Original,
                engine::victory::ObjectiveCountRule::TotppMajorObjectives,
            ] {
                let aim = end.board.scenario_objectives.and_then(|o| o.protagonist());
                let civ = aim.and_then(|c| u8::try_from(c).ok()).unwrap_or(1);
                match engine::victory::objective_score(&end.board, civ, rule) {
                    Some(score) => {
                        println!("{rule:?}: civ {civ} has {}, {:?}", score.own, score.verdict)
                    }
                    None => println!("{rule:?}: no objectives decide"),
                }
            }
            break;
        }
        if i64::from(view.observation.turn) >= first + turns || s.watch_step().is_none() {
            break;
        }
    }
    let turn = s.view().observation.turn;
    for (civ, name) in s.watched_civs() {
        let units = s
            .view()
            .observation
            .units
            .iter()
            .filter(|u| u.owner == civ)
            .count();
        println!("civ {civ} {name}: {units} units");
    }
    let all = s.view().observation.units.len();
    let cities = s.view().observation.cities.len();
    println!("{all} units in all, with the barbarians', and {cities} cities");
    // The orders, their results and a checksum of the world for each round: two builds that play alike have the same.
    let log = s.order_log().as_bytes();
    let mark = log.iter().fold(0xcbf2_9ce4_8422_2325_u64, |h, b| {
        (h ^ u64::from(*b)).wrapping_mul(0x0000_0100_0000_01b3)
    });
    println!("log of {} bytes, mark {mark:016x}", log.len());
    println!("turn {turn} after {:.1} s", start.elapsed().as_secs_f64());
    Ok(())
}
