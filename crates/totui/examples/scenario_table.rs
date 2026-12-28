//! `scenario_table HOME [SECONDS] [PART]`: every scenario of an installation, opened as the clients do and watched with each AI in
//! every seat, seed 1, to its deadline; a line of data for each (`HEADER`). A game that takes longer than SECONDS (300) is left.
//! PART keeps the paths that contain it.
use engine::campaign::AiPolicy;
use engine::human::{HumanSession, ScenarioInput};
use engine::victory::{objective_score, ObjectiveCountRule};
use std::io::Write;
use std::path::Path;
use std::time::Instant;
use totui::resources::{list_scenarios, Resources, ScenarioFiles};

const HEADER: &str = "# path | the file's number | begins | ends | civs | units | cities | first turn | last turn | the file's player | \
protagonist | thresholds: decisive victory, marginal victory, marginal defeat, decisive defeat | the original's AI | ToTEngine's own AI \
(each: how it ended; turn; seconds; at the end each civ's cities, or cities/objectives; the verdict for the protagonist, or the player; \
hash of the last view)";
const RULE: ObjectiveCountRule = ObjectiveCountRule::Original;

fn open(home: &Path, path: &str) -> Result<(Resources, ScenarioFiles, tot_kit::SaveFile), String> {
    let (mut resources, mut files) = Resources::load_scenario(home, path)?;
    let saved = tot_kit::parse_sav(&files.bytes).map_err(|e| e.to_string())?;
    resources.use_events_of(&mut files, saved.player_civ);
    Ok((resources, files, saved))
}

fn facts(home: &Path, path: &str) -> Result<String, String> {
    let (resources, files, saved) = open(home, path)?;
    let events = files.events_of_a_new_game();
    let p = engine::scenario::preflight(&files.bytes, &resources.rules, events, false, false)?;
    let date = |d: Option<(i32, engine::calendar::DateStyle)>| {
        d.map_or("-".into(), |(n, style)| {
            engine::calendar::date_text(n, style, resources.labels.as_ref())
        })
    };
    let names: Vec<_> = p.civs.iter().map(|c| c.name.clone()).collect();
    let named = |civ: Option<u8>| {
        let civ = p.civs.iter().find(|c| Some(c.civ) == civ);
        civ.map_or("-".to_string(), |c| c.name.clone())
    };
    let aim = saved.objectives;
    let protagonist = aim.and_then(|o| o.protagonist());
    let thresholds = aim.map_or("-".to_string(), |o| {
        let four = [
            o.decisive_victory,
            o.marginal_victory,
            o.marginal_defeat,
            o.decisive_defeat,
        ];
        four.map(|n| n.to_string()).join(",")
    });
    let number = tot_kit::old_save::old_number(&files.bytes).unwrap_or(saved.version);
    let limit = saved.calendar.map_or(0, |c| c.maximum_turns);
    Ok(format!(
        "0x{number:x}|{}|{}|{}|{}|{}|{}|{limit}|{}|{}|{thresholds}",
        date(p.date),
        date(p.ends),
        names.join(", "),
        saved.units.len(),
        saved.cities.len(),
        saved.turn,
        named(Some(saved.player_civ)),
        named(protagonist.and_then(|c| u8::try_from(c).ok())),
    ))
}

fn watch(home: &Path, path: &str, bot: AiPolicy, patience: u64) -> Result<String, String> {
    let (resources, files, saved) = open(home, path)?;
    let live = |first: bool| {
        let there = |c: &&tot_kit::CityRecord| c.city_id() != 0 && (c.map_id() == 0) == first;
        saved.cities.iter().filter(there).count()
    };
    if live(true) == 0 && live(false) > 0 {
        let elsewhere = live(false);
        return Err(format!(
            "no game: all {elsewhere} cities are on another map than the first, the only one played"
        ));
    }
    let limit = saved.calendar.map_or(0, |c| c.maximum_turns);
    let viewer = saved.player_civ.clamp(1, 7);
    if bot == AiPolicy::OriginalUnits1 {
        let events = files.events_of_a_new_game();
        if let Some(why) =
            engine::native_ai::seat_blocker(&saved, &resources.rules, events, viewer, false)
        {
            return Err(format!("not offered: {why}"));
        }
    }
    let input = ScenarioInput {
        path: &files.path,
        snapshot: &files.bytes,
        rules: resources.rules.clone(),
        events: files.event_engine(),
    };
    let mut game = HumanSession::watch_scenario(input, viewer, bot, 1)?;
    let start = Instant::now();
    let mut turn = saved.turn;
    let ended = loop {
        if game.advance(1) == 0 {
            break "over";
        }
        if game.deadline().is_some() {
            break "deadline";
        }
        if game.watched_mover().is_none() {
            turn = game.view().observation.turn;
        }
        // Without a limit a hundred turns are enough to say that it plays.
        if limit <= 0 && turn >= saved.turn + 100 {
            break "100 turns";
        }
        if start.elapsed().as_secs() > patience {
            break "still playing";
        }
    };
    let took = start.elapsed().as_secs();
    let view = game.view();
    let hash = format!("{view:?}")
        .bytes()
        .fold(0xcbf2_9ce4_8422_2325u64, |h, b| {
            (h ^ u64::from(b)).wrapping_mul(0x100_0000_01b3)
        });
    let names: Vec<(u8, String)> = game.watched_civs();
    let ended = match &names[..] {
        [(_, last)] if ended == "over" => format!("conquest by {last}"),
        _ => ended.to_string(),
    };
    let table = |c: u8, cities: usize, own: Option<i32>| {
        let name = names.iter().find(|n| n.0 == c);
        let name = name.map_or_else(|| format!("civ {c}"), |n| n.1.clone());
        match own {
            Some(own) => format!("{name} {cities}/{own}"),
            None => format!("{name} {cities}"),
        }
    };
    let rows: Vec<String> = match game.deadline() {
        Some(d) => (1..8)
            .map(|c| {
                let own = |k: &&engine::City| k.city_id != 0 && k.owner & 7 == u16::from(c);
                let cities = d.board.cities.iter().filter(own).count();
                (c, cities, objective_score(&d.board, c, RULE).map(|o| o.own))
            })
            .filter(|(_, cities, _)| *cities > 0)
            .map(|(c, cities, own)| table(c, cities, own))
            .collect(),
        None => (game.watched_table(RULE).into_iter())
            .filter(|(c, ..)| *c != 0)
            .map(|(c, cities, own)| table(c, cities, own))
            .collect(),
    };
    let verdict = game.deadline().and_then(|d| {
        let aim = d.board.scenario_objectives?.protagonist();
        let seat = aim.and_then(|c| u8::try_from(c).ok()).unwrap_or(viewer);
        objective_score(&d.board, seat, RULE)
    });
    let verdict = verdict.map_or("-".to_string(), |o| format!("{:?}", o.verdict));
    let turn = view.observation.turn;
    let rows = rows.join(", ");
    Ok(format!(
        "{ended}; {turn}; {took}; {rows}; {verdict}; {hash:016x}"
    ))
}

fn main() -> Result<(), String> {
    let mut args = std::env::args().skip(1);
    let usage = "usage: scenario_table HOME [SECONDS] [PART]";
    let home = args.next().ok_or(usage)?;
    let patience = args.next().and_then(|s| s.parse().ok()).unwrap_or(300);
    let part = args.next().unwrap_or_default();
    let home = Path::new(&home);
    std::panic::set_hook(Box::new(|_| ()));
    println!("{HEADER}");
    for path in list_scenarios(home) {
        if !path.to_ascii_lowercase().ends_with(".scn") || !path.contains(&part) {
            continue;
        }
        let mut line = match facts(home, &path) {
            Ok(facts) => format!("{path}|{facts}"),
            Err(why) => {
                println!("{path}|does not open: {why}");
                continue;
            }
        };
        for bot in [AiPolicy::OriginalUnits1, AiPolicy::BuiltIn1] {
            let run = std::panic::catch_unwind(|| watch(home, &path, bot, patience));
            let run = run.unwrap_or_else(|what| {
                let text = what.downcast_ref::<String>().cloned();
                let text = text.or(what.downcast_ref::<&str>().map(|s| s.to_string()));
                Err(format!("panics: {}", text.unwrap_or_default()))
            });
            line += &format!("|{}", run.unwrap_or_else(|why| why));
        }
        println!("{line}");
        std::io::stdout().flush().ok();
    }
    Ok(())
}
