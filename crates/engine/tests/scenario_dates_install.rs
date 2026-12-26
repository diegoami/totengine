//! Scenario dates against the installed files (#330): the original's turn-
//! to-date conversion and formatter, with each folder's `Labels.txt`.
//! Self-skips without `CIVTOT_HOME`.
use engine::calendar::date_text;
use std::path::{Path, PathBuf};

fn labels(dir: &Path, home: &Path) -> Option<tot_kit::Labels> {
    [dir.join("Labels.txt"), home.join("Labels.txt")]
        .iter()
        .find_map(|p| std::fs::read(p).ok())
        .and_then(|b| tot_kit::Labels::parse(&tot_kit::latin1(&b)))
}

/// The date the engine shows for `rel` at boot and after `turns` turns.
fn dates(home: &Path, rel: &str, turns: usize) -> Vec<String> {
    let path = home.join(rel);
    let sav = tot_kit::parse_sav_file(&path).unwrap();
    let mut world = engine::boot(&sav, 0);
    let l = labels(path.parent().unwrap(), home);
    let mut out = Vec::new();
    for i in 0..=turns {
        if i > 0 {
            world.advance_turn();
        }
        let (n, style) = world.date().expect("located calendar");
        out.push(date_text(n, style, l.as_ref()));
    }
    out
}

#[test]
fn installed_scenarios_read_their_own_calendars() {
    let Some(home) = std::env::var_os("CIVTOT_HOME").map(PathBuf::from) else {
        return;
    };
    // FallRome: five months a turn from Dec 429 (raw 5159, the date the
    // original showed for the turn-0 save EDITEST2).
    assert_eq!(
        dates(&home, "FallRome/ROMFALL.scn", 2),
        ["Dec 429", "May 430", "Oct 430"]
    );
    // The original ignores an edited year field (EDITEST: year -3000).
    assert_eq!(
        dates(&home, "Scenario/FallRome/EDITEST.SAV", 0),
        ["Dec 429"]
    );
    // Month calendars print the year without an era, as the original does.
    assert_eq!(
        dates(&home, "Scenario/Hannibal/Hannibal.scn", 1),
        ["Oct 219", "Nov 219"]
    );
    assert_eq!(
        dates(&home, "Scenario/Roman Civil Wars/RomCivWars.SCN", 1),
        ["Dec 55", "Feb 54"]
    );
    // Constantine's Labels.txt is read, but its month labels are standard.
    assert_eq!(
        dates(&home, "Scenario/ToT_Constantine/Const.scn", 0),
        ["Aug 306"]
    );
    // AE 1200 BC marks its .scn 0x40, not 0x80: the loader promotes it, so
    // the scenario calendar applies, matching the original's own autosave.
    assert_eq!(
        dates(&home, "Scenario/ToT_AE-1200BC/ae-1200b.scn", 1),
        ["1200 B.C.", "1195 B.C."]
    );
    assert_eq!(
        dates(&home, "Scenario/ToT_AE-1200BC/Ag_Auto.SAV", 0),
        ["1200 B.C."]
    );
    // Standard games: the difficulty table.
    assert_eq!(dates(&home, "Original/Ph_Auto.SAV", 0), ["1800 B.C."]);
}

#[test]
fn renamed_eras_come_from_the_folder_labels() {
    let Some(home) = std::env::var_os("CIVTOT_HOME").map(PathBuf::from) else {
        return;
    };
    let l = labels(&home.join("Scenario/ToT_Constantine"), &home).unwrap();
    assert_eq!(l.get(1), Some("Anno Domini"));
    let fantasy = labels(&home.join("Fantasy"), &home).unwrap();
    assert_eq!(
        date_text(-3000, engine::calendar::DateStyle::Years, Some(&fantasy)),
        "3000 First Age"
    );
}

/// What the original makes of each installed file (`tools/scenario_deadline_check.py`): the limit,
/// the briefing's end, and that the header word @672 holds none of it (#875).
#[test]
fn installed_scenarios_end_where_the_original_ends_them() {
    let Some(home) = std::env::var_os("CIVTOT_HOME").map(PathBuf::from) else {
        return;
    };
    let table = include_str!("../../../docs/evidence/scenario-deadline-files.txt");
    let (mut limited, mut read) = (0, 0);
    for line in table.lines().filter(|l| !l.starts_with('#')) {
        let f: Vec<&str> = line.splitn(4, ' ').collect();
        let name = f[3];
        let Ok(bytes) = std::fs::read(home.join(name)) else {
            continue;
        };
        let world = engine::boot(&tot_kit::parse_sav(&bytes).unwrap(), 0);
        let limit = world.scenario_limit();
        assert_eq!(limit.unwrap_or(0).to_string(), f[0], "{name}");
        assert_eq!(world.briefing_end().unwrap().0.to_string(), f[1], "{name}");
        assert_eq!(world.calendar.unwrap().launch_turn, -1, "{name}");
        limited += usize::from(limit.is_some());
        read += 1;
    }
    assert!(read == 0 || limited > 0);
    let end = |rel: &str| {
        let world = engine::boot(&tot_kit::parse_sav_file(&home.join(rel)).unwrap(), 0);
        let (n, style) = world.briefing_end().unwrap();
        (world.scenario_limit(), date_text(n, style, None))
    };
    // The lab saw "Dec 429 through Mar 476" in the running original.
    assert_eq!(
        end("FallRome/ROMFALL.scn"),
        (Some(111), "Mar 476".to_string())
    );
    assert_eq!(end("Original/Ph_Auto2.SAV").0, None);
}
