//! `totctl boot` says what a file holds on the maps the engine does not play
//! (#864). Re-derived from the installed files; skipped without them.

use std::path::PathBuf;
use std::process::Command;

fn install(rel: &str) -> Option<PathBuf> {
    let path = PathBuf::from(std::env::var_os("CIVTOT_HOME")?).join(rel);
    path.exists().then_some(path)
}

fn boot(rel: &str) -> Option<Vec<String>> {
    let Some(path) = install(rel) else {
        eprintln!("skipping {rel}: not installed");
        return None;
    };
    let out = Command::new(env!("CARGO_BIN_EXE_totctl"))
        .arg("boot")
        .arg(path)
        .output()
        .unwrap();
    assert!(out.status.success(), "{rel}");
    Some(
        String::from_utf8_lossy(&out.stdout)
            .lines()
            .map(str::to_string)
            .collect(),
    )
}

/// The lines between `units / cities` and `city[0]`.
fn added(lines: &[String]) -> Vec<&str> {
    lines
        .iter()
        .map(String::as_str)
        .skip_while(|l| !l.starts_with("units / cities"))
        .skip(1)
        .take_while(|l| !l.starts_with("city[0]"))
        .collect()
}

#[test]
fn boot_maps_warring_states_cities_are_counted_on_the_map_they_stand_on() {
    // Units on each map, cities, cities on a tile with the city bit, Lua state.
    for (file, first, second, flagged, lua) in [
        ("Warring States.scn", 1321, 120, 116, None),
        ("Hu_Auto.SAV", 1305, 120, 116, None),
        ("deiYan.sav", 1318, 122, 122, Some(5_472_530)),
        ("deiQin.sav", 1503, 132, 132, Some(5_477_285)),
    ] {
        let Some(lines) = boot(&format!("Scenario/china/{file}")) else {
            continue;
        };
        let mut want = vec![
            format!("map 0 in file : {first} live units, 0 cities"),
            format!("map 1 in file : {second} live units, {second} cities ({flagged} on a city tile, {second} on their owner's tile)"),
            format!("not supported : playing more than one map; map 0 is played, {second} units and {second} cities on the other maps are left out"),
            "not supported : ToTPP section UNIT, 10585 bytes (extended unit types)".into(),
            "not supported : ToTPP section LAND, 273 bytes (place names)".into(),
        ];
        want.extend(lua.map(|n: usize| {
            format!(
                "not supported : ToTPP section LUAE, {n} bytes (the saved state of the Lua events)"
            )
        }));
        want.push("not supported : Lua events (events.lua beside the file is not run)".into());
        assert_eq!(added(&lines), want, "{file}");
    }
}

#[test]
fn boot_maps_a_classic_file_with_several_maps_says_so_and_one_with_one_map_adds_nothing() {
    if let Some(lines) = boot("Midgard/Midgard.SCN") {
        let lines = added(&lines);
        assert_eq!(lines.len(), 5, "{lines:?}");
        assert!(lines[0].starts_with("map 0 in file : 51 live units, 4 cities"));
        assert!(
            lines[4]
                .ends_with("map 0 is played, 19 units and 4 cities on the other maps are left out"),
            "{lines:?}"
        );
    }
    if let Some(lines) = boot("FallRome/ROMFALL.scn") {
        assert_eq!(added(&lines), Vec::<&str>::new());
    }
}

#[test]
fn boot_maps_leaves_dead_slots_out() {
    let Some(path) = install("Scenario/china/deiQin.sav") else {
        eprintln!("skipping: not installed");
        return;
    };
    let mut sav = tot_kit::parse_sav_file(&path).unwrap();
    let before = sav.records_by_map();
    // A dead slot's map byte is fill; let it name a real map.
    let dead: Vec<_> = sav.units.iter_mut().filter(|u| u.id() == 0).collect();
    assert_eq!(dead.len(), 11);
    dead.into_iter().for_each(|u| u.raw[4] = 0);
    assert_eq!(sav.records_by_map(), before);
    // A city slot without an id is dead too, wherever it stands.
    sav.cities[0].raw[86..90].fill(0);
    assert_eq!(sav.records_by_map()[1].cities, before[1].cities - 1);
}
