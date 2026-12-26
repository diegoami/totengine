//! The protagonist and the objective thresholds of the installed files (#888), against what the
//! original's loader reads from them (`tools/scenario_objectives_check.py`). Self-skips without
//! `CIVTOT_HOME`.
use std::path::PathBuf;

#[test]
fn installed_files_keep_their_objectives() {
    let Some(home) = std::env::var_os("CIVTOT_HOME").map(PathBuf::from) else {
        return;
    };
    let words = |name: &str| {
        let bytes = std::fs::read(home.join(name)).ok()?;
        let world = engine::boot(&tot_kit::parse_sav(&bytes).unwrap(), 0);
        Some(world.scenario_objectives.map(|o| {
            [
                world.ai_state.scenario_flags.unwrap() as i16,
                o.protagonist_word,
                o.decisive_victory,
                o.marginal_victory,
                o.marginal_defeat,
                o.decisive_defeat,
            ]
        }))
    };
    let (mut read, mut scenarios) = (0, 0);
    for line in include_str!("../../../docs/evidence/scenario-objectives-files.txt")
        .lines()
        .filter(|l| !l.starts_with('#'))
    {
        let (native, name) = line.split_once(' ').unwrap();
        let Some(ours) = words(name) else {
            continue;
        };
        let text = ours.map_or("-".to_string(), |w| w.map(|v| v.to_string()).join(","));
        assert_eq!(text, native, "{name}");
        read += 1;
        scenarios += usize::from(ours.is_some());
    }
    assert!(read == 0 || scenarios > 0);
    // The scenario and a save of it being played hold the same words.
    let fall = Some([1011, 1, 42, 37, 31, 26]);
    for name in ["FallRome/ROMFALL.scn", "Scenario/FallRome/429dec.sav"] {
        if let Some(ours) = words(name) {
            assert_eq!(ours, fall, "{name}");
        }
    }
    // Midgard's words are zeros that were read; an ordinary game has none to read.
    if let Some(ours) = words("Midgard/Midgard.SCN") {
        assert_eq!(ours, Some([0; 6]));
    }
    if let Some(ours) = words("Original/Ph_Auto.SAV") {
        assert_eq!(ours, None);
    }
}
