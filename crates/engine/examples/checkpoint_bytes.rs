//! `checkpoint_bytes HOME DIR write|read [all-maps]`: three games with a person (`builtin-1` behind a person's commands)
//! are saved midway, in a round and after it, to DIR; `read` loads the files of another build there, plays the same
//! games itself (with the scenarios' events), and compares files and order logs byte by byte. With `all-maps` Midgard is played on all its maps.
#[path = "../tests/pilot/mod.rs"]
mod pilot;

use engine::campaign::AiPolicy;
use engine::events::EventEngine;
use engine::human::{HumanSession, Phase, ScenarioInput};
use engine::newgame::NewGameConfig;
use std::path::Path;
use tot_kit::parse_events;

const RESOURCES: &str = "totengine-scenario-dependencies 1\n";

fn begin(
    path: &str,
    save: &[u8],
    rules: tot_kit::Rules,
    events: Option<EventEngine>,
    policy: AiPolicy,
    all_maps: bool,
) -> Result<HumanSession, String> {
    if !all_maps {
        return HumanSession::scenario(path, save, rules, events, 1, policy, 9);
    }
    let input = ScenarioInput {
        path,
        snapshot: save,
        rules,
        events,
    };
    HumanSession::scenario_on_all_maps(input, 1, policy, 9, RESOURCES)
}

fn main() -> Result<(), String> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [home, dir, mode] = &args[..3] else {
        return Err("usage: checkpoint_bytes HOME DIR write|read [all-maps]".into());
    };
    let (home, dir) = (Path::new(home), Path::new(dir));
    let read = |rel: &str| std::fs::read(home.join(rel)).map_err(|e| format!("{rel}: {e}"));
    let rules = |rel: &str| Ok::<_, String>(tot_kit::parse_rules(&tot_kit::latin1(&read(rel)?)));
    let games = [
        ("generated", "Rules.txt", "", AiPolicy::OriginalUnits1, 60),
        (
            "Midgard/Midgard.SCN",
            "Midgard/Rules.txt",
            "midgard",
            AiPolicy::BuiltIn1,
            40,
        ),
        (
            "Scenario/FallRome/ROMFALL.scn",
            "Scenario/FallRome/Rules.txt",
            "rome",
            AiPolicy::OriginalUnits1,
            12,
        ),
    ];
    for (path, table, name, policy, rounds) in games {
        let rules = rules(table)?;
        let mut events = None;
        let all_maps = name == "midgard" && args.get(3).is_some_and(|a| a == "all-maps");
        let engine = |e: &Option<tot_kit::EventFile>| e.clone().map(EventEngine::new);
        let (mut s, save) = if name.is_empty() {
            let config = NewGameConfig {
                gameplay_seed: 9,
                ..Default::default()
            };
            (
                HumanSession::generated_with_policy(config, rules.clone(), 1, policy)?,
                None,
            )
        } else {
            let save = read(path)?;
            events = read(&path.replace(path.rsplit('/').next().unwrap(), "Events.txt"))
                .ok()
                .map(|text| parse_events(&tot_kit::latin1(&text)))
                .transpose()
                .map_err(|e| format!("{path}: {e:?}"))?;
            (
                begin(
                    path,
                    &save,
                    rules.clone(),
                    engine(&events),
                    policy,
                    all_maps,
                )?,
                Some(save),
            )
        };
        s.ask_corrections()?;
        let mut pilot = pilot::Pilot::new(&rules, 1, |_, id| id % 2 == 0);
        let last = s.view().observation.turn + rounds;
        let mut midway = None;
        while s.view().observation.turn < last {
            match s.phase() {
                Phase::Opponents => {
                    s.advance(7);
                    if s.view().observation.turn + 1 == last && s.phase() == Phase::Opponents {
                        midway = Some(s.checkpoint("x"));
                    }
                }
                Phase::Human => pilot.step(&mut s),
                _ => break,
            }
        }
        for (when, text) in [("midway", midway), ("after", Some(s.checkpoint("x")))] {
            let Some(text) = text else { continue };
            let file = dir.join(format!(
                "{}-{when}.txt",
                if name.is_empty() { path } else { name }
            ));
            if mode == "write" {
                std::fs::write(&file, &text).map_err(|e| e.to_string())?;
                println!(
                    "{}: turn {}, {} bytes",
                    file.display(),
                    s.view().observation.turn,
                    text.len()
                );
                continue;
            }
            let theirs =
                std::fs::read_to_string(&file).map_err(|e| format!("{}: {e}", file.display()))?;
            let given = save.as_ref().map(|save| (&save[..], engine(&events)));
            let loaded = HumanSession::restore_with(
                rules.clone(),
                if all_maps { RESOURCES } else { "x" },
                &theirs,
                given,
            )?;
            println!(
                "{}: {} bytes, the same file {}, loaded and saved again the same {}",
                file.display(),
                text.len(),
                text == theirs,
                loaded.checkpoint("x") == theirs
            );
            if when == "after" {
                println!(
                    "  the same order log {}",
                    loaded.order_log() == s.order_log()
                );
            }
        }
    }
    Ok(())
}
