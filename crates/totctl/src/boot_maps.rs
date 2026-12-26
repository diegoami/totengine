//! `totctl boot`: what the file holds on each map, and by name what the
//! engine leaves out (#864). Empty for a classic file with one map, whose
//! report stays as it was.

use std::fmt::Write as _;

use tot_kit::{SaveFile, TotppSection};

pub fn report(path: &str, bytes: &[u8], sav: &SaveFile) -> String {
    let mut out = String::new();
    if sav.maps.len() > 1 {
        let maps = sav.records_by_map();
        for (m, map) in maps.iter().enumerate() {
            let _ = write!(
                out,
                "map {m} in file : {} live units, {} cities",
                map.units, map.cities
            );
            if map.cities > 0 {
                let _ = write!(
                    out,
                    " ({} on a city tile, {} on their owner's tile)",
                    map.cities_on_city_tiles, map.cities_on_own_tiles
                );
            }
            out.push('\n');
        }
        let (units, cities) = maps[1..]
            .iter()
            .fold((0, 0), |(u, c), map| (u + map.units, c + map.cities));
        let _ = writeln!(
            out,
            "not supported : playing more than one map; map 0 is played, {units} units and {cities} cities on the other maps are left out"
        );
    }
    if sav.version == 0x33 {
        match sav.totpp_sections(bytes) {
            Some(sections) => {
                for s in &sections {
                    let _ = writeln!(out, "not supported : {}", unused(s));
                }
            }
            None => out.push_str("not supported : the ToTPP data after the cities (not framed)\n"),
        }
        if std::path::Path::new(path)
            .with_file_name("events.lua")
            .exists()
        {
            out.push_str("not supported : Lua events (events.lua beside the file is not run)\n");
        }
    }
    out
}

fn unused(s: &TotppSection) -> String {
    let what = match s.name.as_str() {
        "UNIT" => "extended unit types",
        "LAND" => "place names",
        "LUAE" => "the saved state of the Lua events",
        _ => "unknown",
    };
    format!("ToTPP section {}, {} bytes ({what})", s.name, s.len)
}
