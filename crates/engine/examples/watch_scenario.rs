//! Lets an installed scenario play itself ([`HumanSession::watch_scenario`]) and prints how it went:
//! the time of each turn, what there was to see, the state it ended in, and the count of objectives
//! at the deadline.
//!
//! cargo run --release -p engine --example watch_scenario -- SCENARIO [BOT] [SEED] [TURNS]
//!
//! `Rules.txt` and `Events.txt` are read from the scenario's folder.
use engine::campaign::AiPolicy;
use engine::events::EventEngine;
use engine::human::{HumanSession, ScenarioInput, Sight};
use engine::victory::{objective_score, ObjectiveCountRule};
use std::path::Path;
use std::time::Instant;

fn beside(file: &Path, wanted: &str) -> Option<String> {
    let entry = std::fs::read_dir(file.parent()?)
        .ok()?
        .flatten()
        .find(|e| e.file_name().to_string_lossy().eq_ignore_ascii_case(wanted))?;
    Some(tot_kit::latin1(&std::fs::read(entry.path()).ok()?))
}

fn main() -> Result<(), String> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let path = args.first().ok_or("which scenario?")?;
    let bot = AiPolicy::parse(args.get(1).map_or("builtin-1", String::as_str))?;
    let number = |at: usize, or: i64| args.get(at).map_or(Ok(or), |a| a.parse());
    let seed = number(2, 7).map_err(|_| "seed")? as u64;
    let turns = number(3, 113).map_err(|_| "turns")?;
    let file = Path::new(path);
    let bytes = std::fs::read(file).map_err(|e| e.to_string())?;
    let rules = beside(file, "Rules.txt").ok_or("no Rules.txt beside it")?;
    let events = beside(file, "Events.txt").and_then(|t| tot_kit::parse_events(&t).ok());
    let saved = tot_kit::parse_sav(&bytes).map_err(|e| e.to_string())?;
    let viewer = u8::try_from(saved.player_civ).ok().filter(|c| *c > 0);
    let mut s = HumanSession::watch_scenario(
        ScenarioInput {
            path: "scenario",
            snapshot: &bytes,
            rules: tot_kit::parse_rules(&rules),
            events: events.map(EventEngine::new),
        },
        viewer.unwrap_or(1),
        bot,
        seed,
    )?;
    let first = s.view().observation.turn;
    let (start, mut round) = (Instant::now(), Instant::now());
    let (mut steps, mut moves, mut fights, mut taken, mut slowest) = (0, 0, 0, 0, (0., 0));
    while let Some(step) = s.watch_step() {
        steps += 1;
        fights += usize::from(step.fought);
        for sight in &step.sights {
            match sight {
                Sight::Moved { .. } => moves += 1,
                Sight::City { from: Some(_), .. } => taken += 1,
                _ => {}
            }
        }
        if step.civ.is_none() {
            let turn = s.view().observation.turn;
            let took = round.elapsed().as_secs_f64();
            round = Instant::now();
            if took > slowest.0 {
                slowest = (took, turn);
            }
            if turn % 10 == 0 {
                let civs: Vec<String> = s.watched_civs().into_iter().map(|c| c.1).collect();
                println!("turn {turn}: {took:.2} s, {}", civs.join(", "));
            }
            if i64::from(turn) >= i64::from(first) + turns {
                break;
            }
        }
    }
    let view = s.view();
    println!(
        "{path} {} seed {seed}: turn {}, {:?}, {:.0} s, slowest turn {} with {:.2} s; {steps} steps, {moves} moves, {fights} attacks, {taken} cities changed hands",
        bot.id(),
        view.observation.turn,
        view.phase,
        start.elapsed().as_secs_f64(),
        slowest.1,
        slowest.0
    );
    if let Some(d) = s.deadline() {
        for rule in [
            ObjectiveCountRule::Original,
            ObjectiveCountRule::TotppMajorObjectives,
        ] {
            let seat = view.observation.civ;
            if let Some(o) = objective_score(&d.board, seat, rule) {
                let (own, all, verdict) = (o.own, o.total, o.verdict.name());
                println!(
                    "turn {}: civ {seat} {own} of {all}, {verdict} ({rule:?})",
                    d.turn
                );
            }
        }
    }
    Ok(())
}
