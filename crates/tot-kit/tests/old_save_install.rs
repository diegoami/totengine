//! Every file of an older edition in `docs/evidence/old-saves-vectors.txt`, converted again: the bytes are those that
//! civ2.bak's own loader read to the end and that said the same as the old file (`tools/old_save_check.py`).
//! Self-skips without `CIVMGE_HOME`.
use std::path::Path;
use tot_kit::old_save::{modern_rules, modern_save, old_number};

fn fnv(bytes: &[u8]) -> u64 {
    bytes.iter().fold(0xcbf2_9ce4_8422_2325, |h, &b| {
        (h ^ u64::from(b)).wrapping_mul(0x100_0000_01b3)
    })
}

#[test]
fn native_old_saves_vectors() {
    let vectors = include_str!("../../../docs/evidence/old-saves-vectors.txt");
    let lines: Vec<Vec<&str>> = vectors
        .lines()
        .filter(|l| !l.starts_with('#'))
        .map(|l| l.split('|').collect())
        .collect();
    assert_eq!(lines.len(), 48);
    let refused = |f: &&Vec<&str>| f[6] != "read to the end" || f[10] != "0";
    assert_eq!(lines.iter().filter(refused).count(), 0);
    let Ok(home) = std::env::var("CIVMGE_HOME") else {
        eprintln!("skipping: CIVMGE_HOME unset");
        return;
    };
    for f in lines {
        let old = std::fs::read(Path::new(&home).join(f[0])).unwrap();
        let hex = |t: &str| u64::from_str_radix(t, 16).unwrap();
        assert_eq!(fnv(&old), hex(f[3]), "{}: another file", f[0]);
        let new = modern_save(&old).unwrap();
        assert_eq!(
            (new.len().to_string(), fnv(&new)),
            (f[4].to_string(), hex(f[5])),
            "{}",
            f[0]
        );
        // It says what it was, and converting it once more changes nothing.
        let number = u16::from_str_radix(&f[1][2..], 16).unwrap();
        assert_eq!(
            (old_number(&old), old_number(&new)),
            (Some(number), Some(number))
        );
        assert_eq!(modern_save(&new).unwrap(), new);
        let save = tot_kit::parse_sav(&old).unwrap();
        assert_eq!(save, tot_kit::parse_sav(&new).unwrap());
        let (w, h) = save.map_header.logical_dims();
        let got = [
            format!("{w}x{h}"),
            save.units.len().to_string(),
            save.cities.len().to_string(),
        ];
        assert_eq!(got[..], f[7..10], "{}", f[0]);
    }
}

/// The Rules beside the old scenarios, completed: every one has all sections and the 68 buildings of today, with the
/// wonders under their own names.
#[test]
fn the_installed_old_rules_are_completed() {
    let (Ok(old), Ok(new)) = (std::env::var("CIVMGE_HOME"), std::env::var("CIVTOT_HOME")) else {
        eprintln!("skipping: CIVMGE_HOME or CIVTOT_HOME unset");
        return;
    };
    let read = |p: &Path| tot_kit::parse_rules(&tot_kit::latin1(&std::fs::read(p).unwrap()));
    let standard = read(&Path::new(&new).join("Original/Rules.txt"));
    let mut folders = vec![Path::new(&old).to_path_buf()];
    let mut seen = 0;
    while let Some(folder) = folders.pop() {
        for entry in std::fs::read_dir(folder).unwrap().flatten() {
            let path = entry.path();
            if path.is_dir() {
                folders.push(path);
            } else if entry.file_name().eq_ignore_ascii_case("rules.txt") {
                let old = read(&path);
                let rules = modern_rules(&old, &standard);
                let names = |r: &tot_kit::Rules, s: &str| -> Vec<String> {
                    r.section(s)
                        .unwrap()
                        .rows
                        .iter()
                        .map(|r| r[0].clone())
                        .collect()
                };
                let (before, after) = (names(&old, "IMPROVE"), names(&rules, "IMPROVE"));
                assert_eq!((before.len(), after.len()), (67, 68), "{path:?}");
                assert_eq!((&before[..35], &before[35..]), (&after[..35], &after[36..]));
                assert_eq!(after[35], names(&standard, "IMPROVE")[35]);
                assert_eq!(names(&rules, "UNITS"), names(&old, "UNITS"));
                for name in &standard.order {
                    assert!(rules.section(name).is_some(), "{path:?}: {name}");
                }
                assert_eq!(names(&rules, "CIVILIZE").len(), 100);
                assert_eq!(names(&rules, "COSMIC").len(), 32);
                assert_eq!(modern_rules(&rules, &standard), rules);
                seen += 1;
            }
        }
    }
    assert!(seen >= 37, "{seen}");
}
