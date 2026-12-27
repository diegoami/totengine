//! `scenario_table HOME [SECONDS] [PART]`: every scenario of an installation, opened as the clients do and watched with each AI to
//! its deadline. One line for each: path, the edition's number, civs, units, cities, first turn, limit, AI, how it ended,
//! last turn, seconds. A game that takes longer than SECONDS (300) is left. PART keeps the paths that contain it.
use engine::campaign::AiPolicy;
use engine::human::{HumanSession, ScenarioInput};
use std::io::Write;
use std::path::Path;
use std::time::Instant;
use totui::resources::{list_scenarios, Resources};

fn watch(home: &Path, path: &str, bot: AiPolicy, patience: u64) -> Result<String, String> {
    let (mut resources, mut files) = Resources::load_scenario(home, path)?;
    let saved = tot_kit::parse_sav(&files.bytes).map_err(|e| e.to_string())?;
    resources.use_events_of(&mut files, saved.player_civ);
    let limit = saved.calendar.map_or(0, |c| c.maximum_turns);
    let viewer = saved.player_civ.clamp(1, 7);
    if bot == AiPolicy::OriginalUnits1 {
        let events = files.events.as_ref();
        if let Some(why) = engine::native_ai::seat_blocker(&saved, &resources.rules, events, viewer)
        {
            return Err(format!("not offered: {why}"));
        }
    }
    let input = ScenarioInput {
        path: &files.path,
        snapshot: &files.bytes,
        rules: resources.rules.clone(),
        events: files.events.map(engine::events::EventEngine::new),
    };
    let mut game = HumanSession::watch_scenario(input, viewer, bot, 1)?;
    let start = Instant::now();
    let ended = loop {
        if game.advance(64) == 0 {
            break "over";
        }
        let turn = game.view().observation.turn;
        if limit > 0 && turn >= limit {
            break "deadline";
        }
        // Without a limit a hundred turns are enough to say that it plays.
        if limit <= 0 && turn >= saved.turn + 100 {
            break "100 turns";
        }
        if start.elapsed().as_secs() > patience {
            break "still playing";
        }
    };
    let turn = game.view().observation.turn;
    Ok(format!("{ended}|{turn}|{}", start.elapsed().as_secs()))
}

fn main() -> Result<(), String> {
    let mut args = std::env::args().skip(1);
    let home = args
        .next()
        .ok_or("usage: scenario_table HOME [SECONDS] [PART]")?;
    let patience = args.next().and_then(|s| s.parse().ok()).unwrap_or(300);
    let part = args.next().unwrap_or_default();
    let home = Path::new(&home);
    std::panic::set_hook(Box::new(|_| ()));
    for path in list_scenarios(home) {
        if !path.to_ascii_lowercase().ends_with(".scn") || !path.contains(&part) {
            continue;
        }
        let facts = Resources::load_scenario(home, &path).and_then(|(_, files)| {
            let s = tot_kit::parse_sav(&files.bytes).map_err(|e| e.to_string())?;
            let civs = (1..8)
                .filter(|c| s.cities.iter().any(|k| k.owner() == *c))
                .count();
            let number = tot_kit::old_save::old_number(&files.bytes).unwrap_or(s.version);
            let limit = s.calendar.map_or(0, |c| c.maximum_turns);
            let (units, cities) = (s.units.len(), s.cities.len());
            Ok(format!(
                "0x{number:x}|{civs}|{units}|{cities}|{}|{limit}",
                s.turn
            ))
        });
        let facts = facts.unwrap_or_else(|e| format!("does not open: {e}"));
        for bot in [AiPolicy::BuiltIn1, AiPolicy::OriginalUnits1] {
            let run = std::panic::catch_unwind(|| watch(home, &path, bot, patience));
            let run = match run {
                Ok(Ok(line)) => line,
                Ok(Err(why)) => why,
                Err(what) => {
                    let text = what.downcast_ref::<String>().cloned();
                    let text = text.or(what.downcast_ref::<&str>().map(|s| s.to_string()));
                    format!("PANIC: {}", text.unwrap_or_default())
                }
            };
            println!("{path}|{facts}|{bot:?}|{run}");
            std::io::stdout().flush().ok();
        }
    }
    Ok(())
}
