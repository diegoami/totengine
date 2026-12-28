//! `scenario_facts HOME [PART]`: what a scenario guide has to know of each scenario of an installation, a line of JSON
//! each: when it plays, its civs, whose objectives decide and by what thresholds, and whether the original's AI can
//! play it. Names and numbers only. PART keeps the paths that contain it. The scenarios are opened as the clients do.
//! `tools/scenario_guide.py` reads it.
use engine::campaign::AiPolicy;
use engine::victory::ObjectiveCountRule;
use serde_json::{json, Value};
use std::path::Path;
use totui::resources::list_scenarios;
use totui::watched::Watched;

/// As the arena counts, and the clients where ToTPP is installed with its major objectives.
const RULE: ObjectiveCountRule = ObjectiveCountRule::TotppMajorObjectives;

fn facts(home: &Path, path: &str) -> Result<Value, String> {
    let scenario = Watched::load(home, &home.join(path))?;
    let (sav, resources) = (&scenario.saved, scenario.resources());
    let preflight = scenario.preflight()?;
    let labels = resources.labels.as_ref();
    let date = |d: Option<(i32, _)>| d.map(|(n, s)| engine::calendar::date_text(n, s, labels));
    let civs = preflight.civs.iter().map(|c| {
        let (units, cities) = (c.units, c.cities);
        json!({"civ": c.civ, "name": c.name, "units": units, "cities": cities})
    });
    // As a watched game counts them; `None` where no objectives decide.
    let game = scenario.session(AiPolicy::BuiltIn1.into(), None, 1)?;
    let objectives = game.watched_objectives(RULE).map(|score| {
        let o = score.thresholds;
        json!({
            "protagonist": o.protagonist(),
            "thresholds": [o.decisive_victory, o.marginal_victory, o.marginal_defeat, o.decisive_defeat],
            "total": score.total,
        })
    });
    let blocker = engine::native_ai::seat_blocker(
        sav,
        &resources.rules,
        scenario.events(),
        scenario.viewer,
        scenario.on_all_maps(),
    );
    Ok(json!({
        "old": tot_kit::old_save::old_number(scenario.bytes()),
        "key": format!("{:016x}", engine::character::scenario_key(sav)),
        "maps": sav.maps.len(),
        "turn": sav.turn,
        "limit": sav.calendar.map_or(0, |c| c.maximum_turns),
        "from": date(preflight.date),
        "to": date(preflight.ends),
        "seat": scenario.viewer,
        "civs": civs.collect::<Vec<_>>(),
        "objectives": objectives,
        "winnable": totui::watched::can_be_won(sav),
        "original": blocker,
        "gaps": preflight.gaps,
    }))
}

fn main() -> Result<(), String> {
    let mut args = std::env::args().skip(1);
    let home = args.next().ok_or("usage: scenario_facts HOME [PART]")?;
    let part = args.next().unwrap_or_default();
    let home = Path::new(&home);
    for path in list_scenarios(home) {
        if !path.to_ascii_lowercase().ends_with(".scn") || !path.contains(&part) {
            continue;
        }
        let mut line = facts(home, &path).unwrap_or_else(|why| json!({ "error": why }));
        line["path"] = path.into();
        println!("{line}");
    }
    Ok(())
}
