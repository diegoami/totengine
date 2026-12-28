//! A person's seat in a scenario with Lua scripts, played without a will: each question gets its first answer or a drawn one,
//! some keys are pressed for each unit, then the turn ends. Says what was asked, and whether the saved game comes out the same.
//!
//! cargo run --release -p totui --example scripts_seat -- SCENARIO CIV [BOT] [SEED] [TURNS] [KEY,KEY...]
use engine::campaign::AiPolicy;
use engine::human::{Command, Decision, HumanSession, Phase};
use std::path::Path;
use std::time::Instant;
use totui::resources::Resources;
use totui::seat;

fn main() -> Result<(), String> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let word = |at: usize| args.get(at).map(String::as_str);
    let home = std::env::var("CIVTOT_HOME").map_err(|_| "set CIVTOT_HOME to the installation")?;
    let path = word(0).ok_or("which scenario?")?;
    let number =
        |at: usize, or: u64| word(at).map_or(Ok(or), |a| a.parse().map_err(|_| "a number"));
    let civ = number(1, 1)? as u8;
    let policy = AiPolicy::parse(word(2).unwrap_or("builtin-1"))?;
    let (seed, turns) = (number(3, 1)?, number(4, 10)? as i16);
    let keys: Vec<u16> = (word(5).unwrap_or("").split(','))
        .filter_map(|k| k.parse().ok())
        .collect();
    let (mut resources, mut files) = Resources::load_scenario(Path::new(&home), path)?;
    resources.use_events_of(&mut files, civ);
    resources.for_scripts(Path::new(&home), &mut files)?;
    let identity = resources.scenario_identity();
    let mut s = seat::begin(&resources, &files, civ, policy, seed, &identity)?;
    let start = Instant::now();
    let (first, mut heard, mut asked) = (s.view().observation.turn, 0, 0u64);
    let (mut looks, mut looked) = (0u32, std::time::Duration::ZERO);
    loop {
        let look = Instant::now();
        let v = s.view();
        if v.phase == Phase::Human {
            (looks, looked) = (looks + 1, looked + look.elapsed());
        }
        let new = (v.event_serial - heard).min(v.event_texts.len() as u64) as usize;
        for text in &v.event_texts[v.event_texts.len() - new..] {
            println!("[{}] {}", v.observation.turn, text.replace('\n', " | "));
        }
        heard = v.event_serial;
        if v.phase != Phase::Human {
            if v.phase != Phase::Opponents || s.advance(1) == 0 {
                break;
            }
            continue;
        }
        if let Some(decision) = v.decision {
            let answer = if let Decision::Script { question, .. } = &decision {
                asked += 1;
                let option = (seed + asked) % (question.options.len() as u64).max(1);
                println!(
                    "[{}] ? {} | {} | {:?} {:?} -> {option}",
                    v.observation.turn,
                    question.title,
                    question.text.join(" | "),
                    question.options,
                    question.boxes
                );
                serde_json::json!({"answer": option})
            } else {
                serde_json::json!({})
            };
            let command = seat::answer(&s, &decision, &answer)?;
            seat::submit(&mut s, command)?;
            continue;
        }
        if let Some(unit) = s.long_move_question() {
            seat::submit(&mut s, Command::LongMove { unit, go_on: true })?;
            continue;
        }
        if v.observation.turn >= first + turns {
            break;
        }
        let picking = Instant::now();
        press(&mut s, &keys, &mut asked)?;
        println!(
            "[{}] units and keys: {:.1} s",
            v.observation.turn,
            picking.elapsed().as_secs_f64()
        );
        if s.phase() == Phase::Human && s.view().decision.is_none() {
            seat::submit(&mut s, Command::EndTurn)?;
        }
    }
    let turn = s.view().observation.turn;
    println!(
        "turn {turn}, phase {:?}, {asked} questions, {:.1} s",
        s.phase(),
        start.elapsed().as_secs_f64()
    );
    println!(
        "a look of the person takes {:.0} ms",
        looked.as_secs_f64() * 1e3 / f64::from(looks.max(1))
    );
    let text = s.checkpoint(&identity);
    let source = Some((files.bytes.as_slice(), files.event_engine()));
    let again = HumanSession::restore_with(resources.rules.clone(), &identity, &text, source)?;
    println!(
        "the saved game comes out the same: {}",
        again.checkpoint(&identity) == text
    );
    Ok(())
}

/// Presses each key with each of the first units in hand, and answers what comes of it.
fn press(s: &mut HumanSession, keys: &[u16], asked: &mut u64) -> Result<(), String> {
    let units: Vec<_> = s.view().units.iter().copied().take(6).collect();
    // Without a key: each unit is only taken in hand, as a person looks for the one to move.
    let hears = s.scripts_hear_units().then_some(None);
    for code in hears.into_iter().chain(keys.iter().copied().map(Some)) {
        for &unit in &units {
            if s.phase() != Phase::Human || !s.view().units.contains(&unit) {
                continue;
            }
            let (chosen, held) = (true, Some(unit));
            let command = match code {
                None => Command::PickUnit { unit, chosen },
                Some(code) => Command::PressKey { code, unit: held },
            };
            seat::submit(s, command)?;
            for _ in 0..20 {
                let Some(decision) = s.view().decision else {
                    break;
                };
                if let Decision::Script { question, .. } = &decision {
                    println!("key {code:?}: {} | {:?}", question.title, question.options);
                }
                *asked += 1;
                let command = seat::answer(s, &decision, &serde_json::json!({"answer": 0}))?;
                seat::submit(s, command)?;
            }
        }
    }
    Ok(())
}
