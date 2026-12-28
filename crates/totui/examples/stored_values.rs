//! `stored_values HOME [PART [FOLDER]]`: every city of every scenario of an installation, with what its file says it brings in and
//! what the engine works out ([`engine::stored_values`]), a line of JSON for each scenario. PART keeps the paths that
//! contain it. With FOLDER each scenario is written there too, as the engine has it, a file of an older edition converted:
//! `N/file.scn` and `N/Rules.txt`, for the original to work the same cities out. `tools/stored_values.py` sums it up.
use engine::stored_values::{compare, NAMES};
use serde_json::json;
use std::path::Path;
use totui::resources::list_scenarios;
use totui::watched::Watched;

/// The file with every city called "City": the probes' reader takes a record for a city's by its name, and some authors gave
/// one letter or none.
fn with_plain_names(bytes: &[u8], save: &tot_kit::SaveFile) -> Vec<u8> {
    let mut bytes = bytes.to_vec();
    let Some(first) = save.cities.first() else {
        return bytes;
    };
    let whole = first.raw.len();
    let found = bytes.windows(whole).position(|w| w == first.raw);
    for k in 0..found.map_or(0, |_| save.cities.len()) {
        let name = found.unwrap_or(0) + whole * k + 34;
        bytes[name..name + 16].copy_from_slice(b"City\0\0\0\0\0\0\0\0\0\0\0\0");
    }
    bytes
}

fn main() -> Result<(), String> {
    let mut args = std::env::args().skip(1);
    let home = args.next().ok_or("which installation?")?;
    let part = args.next().unwrap_or_default();
    let folder = args.next();
    let home = Path::new(&home);
    let mut number = 0;
    for path in list_scenarios(home) {
        if !path.to_ascii_lowercase().ends_with(".scn") || !path.contains(&part) {
            continue;
        }
        let line = match Watched::load(home, &home.join(&path)) {
            Err(why) => json!({"path": path, "error": why}),
            Ok(scenario) => {
                let cities = compare(&scenario.saved, &scenario.resources().rules);
                let cities = cities.iter().map(|c| {
                    json!({"slot": c.slot, "name": c.name, "owner": c.owner, "map": c.map,
                           "stored": c.stored, "ours": c.ours})
                });
                number += 1;
                if let Some(folder) = &folder {
                    let own = Path::new(folder).join(number.to_string());
                    let rules = tot_kit::emit_rules(&scenario.resources().rules);
                    let bytes = with_plain_names(scenario.bytes(), &scenario.saved);
                    std::fs::create_dir_all(&own)
                        .and_then(|()| std::fs::write(own.join("file.scn"), bytes))
                        .and_then(|()| std::fs::write(own.join("Rules.txt"), rules))
                        .map_err(|e| format!("{}: {e}", own.display()))?;
                }
                json!({"path": path, "number": number, "names": NAMES, "turn": scenario.saved.turn,
                       "maps": scenario.saved.maps.len(), "cities": cities.collect::<Vec<_>>()})
            }
        };
        println!("{line}");
    }
    Ok(())
}
