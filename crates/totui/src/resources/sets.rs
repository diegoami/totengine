//! What a scenario's author does with files around the game and ToTEngine does not do yet, for the start box: Rules and
//! events exchanged during the game, sets of them for a side or a level, and events files that the original draws by lot.
//! Names and numbers only; a scenario is known by files that stand in its folder.
use super::{child, read};
use std::path::{Path, PathBuf};

/// What the author's menu exchanges during the game, in how many parts, and a file by which the folder is known.
struct Parts {
    known_by: &'static str,
    what: &'static str,
    parts: u8,
}

const fn parts(known_by: &'static str, what: &'static str, parts: u8) -> Parts {
    Parts {
        known_by,
        what,
        parts,
    }
}

const RULES: &str = "rules";
const EVENTS: &str = "events";
const BOTH: &str = "rules and events";

const DURING_THE_GAME: [Parts; 12] = [
    parts("Part2/events2_base.txt", EVENTS, 5),
    parts("DICTATOR7.BAT", BOTH, 11),
    parts("AHD1861.bat", RULES, 9),
    parts("Germanicus.bat", RULES, 5),
    parts("BoF1944.bat", RULES, 4),
    parts("Korea.bat", RULES, 7),
    parts("FORTRESS.BAT", RULES, 9),
    parts("Burma.bat", RULES, 2),
    parts("Napoleon_ONE.bat", RULES, 4),
    parts("Nam65.bat", RULES, 4),
    parts("k.bat", BOTH, 14),
    // Hannibal's `Part1`, whose folder above lends the rest, has a start file of its own.
    parts("events2_base.txt", EVENTS, 5),
];

/// The events file that such a start should have, the start file it is about (any, if empty), and what to say while
/// `Events.txt` is another.
const FOR_A_SIDE: [(&str, &str, &str); 10] = [
    (
        "SOUND/EventsRomans1.txt",
        "",
        "Its author made the events for each civilization and level, to be chosen before the game. None are used yet: this game has no events",
    ),
    (
        "Events/Events_BR.txt",
        "TotalWar_BR.scn",
        "The British have rules and events of their own. They are not used yet: this game has the Americans'",
    ),
    (
        "Events_BR.txt",
        "TotalWar_BR.scn",
        "The British have rules and events of their own. They are not used yet: this game has the Americans'",
    ),
    (
        "Events_US.txt",
        "TotalWar_US.scn",
        "The Americans have rules and events of their own. They are not used yet: this game has the British ones",
    ),
    (
        "Events2/Events_2.txt",
        "BOIJ45_T2.scn",
        "This start has events of its own. They are not used yet: this game has those of the first",
    ),
    (
        "Events2/Events_3.txt",
        "BOIJ45_T3.scn",
        "This start has events of its own. They are not used yet: this game has those of the first",
    ),
    (
        "Events/Events_Soviet.txt",
        "",
        "Its author made rules and events for each side, to be chosen before the game. They are not used yet: this game has the Germans' for everybody",
    ),
    (
        "Events/Events_Khaarov.txt",
        "",
        "Its author made events for each side, to be chosen before the game. They are not used yet: this game has the general ones",
    ),
    (
        "SOUND/EventsComplete.txt",
        "COMPLETE.SCN",
        "This start has events of its own. They are not used yet: this game has those of the other, Heartland",
    ),
    (
        "e14.txt",
        "kbrink.scn",
        "This start belongs to the last of the 14 parts, but has the rules and events of the first",
    ),
];

/// The file at a path of names below `dir`, in any case.
fn at(dir: &Path, path: &str) -> Option<PathBuf> {
    let mut at = Some(dir.to_path_buf());
    for name in path.split('/') {
        at = at.and_then(|dir| child(&dir, name).ok().flatten());
    }
    at.filter(|p| p.is_file())
}

/// Whether the file is there and `Events.txt` is another, or missing.
fn not_in_place(dir: &Path, path: &str) -> bool {
    let bytes = |path| at(dir, path).and_then(|p| read(&p).ok());
    bytes(path).is_some_and(|own| bytes("Events.txt") != Some(own))
}

/// How many files the original draws a new game's events from (`EVENTS*.TXT`, `0x567d2b`).
fn drawn_from(dir: &Path) -> usize {
    let entries = std::fs::read_dir(dir).into_iter().flatten().flatten();
    entries
        .filter(|e| {
            let name = e.file_name().to_string_lossy().to_ascii_lowercase();
            name.starts_with("events") && name.ends_with(".txt")
        })
        .count()
}

/// The lines for the start file `start` in `dir`, whose Rules and events come from `lender` if there is one.
/// `drawn` is whether the original's lot is what stands between its several files.
pub(super) fn not_done_yet(
    dir: &Path,
    lender: Option<&PathBuf>,
    start: &str,
    drawn: bool,
) -> Vec<String> {
    let dir = lender.map_or(dir, PathBuf::as_path);
    let mut lines: Vec<String> = DURING_THE_GAME
        .iter()
        .find(|p| at(dir, p.known_by).is_some())
        .map(|p| {
            format!(
                "The author changes its {} during the game, in {} parts. Only the first is played yet",
                p.what, p.parts
            )
        })
        .into_iter()
        .collect();
    lines.extend(
        FOR_A_SIDE
            .iter()
            .filter(|(own, only, _)| {
                (only.is_empty() || only.eq_ignore_ascii_case(start)) && not_in_place(dir, own)
            })
            .map(|(_, _, line)| line.to_string()),
    );
    let files = drawn_from(dir);
    if drawn && files > 1 && at(dir, "Events.txt").is_some() {
        lines.push(format!(
            "The original draws the events of each new game by lot from {files} files. Here they are always those of Events.txt yet"
        ));
    }
    lines
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Folder(PathBuf);

    impl Folder {
        fn new(name: &str, files: &[&str]) -> Self {
            let id = std::process::id();
            let dir = std::env::temp_dir().join(format!("totengine-sets-{id}-{name}"));
            let _ = std::fs::remove_dir_all(&dir);
            for file in files {
                let path = dir.join(file);
                std::fs::create_dir_all(path.parent().unwrap()).unwrap();
                std::fs::write(path, file).unwrap();
            }
            Folder(dir)
        }
    }

    impl Drop for Folder {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn the_start_box_says_which_files_are_not_used_yet() {
        let said = |f: &Folder, start: &str| not_done_yet(&f.0, None, start, true);
        let plain = Folder::new("plain", &["Events.txt", "a.scn"]);
        assert!(said(&plain, "a.scn").is_empty());

        let parts = Folder::new("parts", &["EVENTS.TXT", "part2/Events2_Base.TXT"]);
        let first = "The author changes its events during the game, in 5 parts. Only the first is played yet";
        assert_eq!(said(&parts, "a.scn"), [first]);
        // A start in a folder below, to which this one lends.
        let below = parts.0.join("part2");
        let lent = not_done_yet(&below, Some(&parts.0), "a.scn", true);
        assert_eq!(lent, [first]);

        let sides = Folder::new("sides", &["Events.txt", "Events/Events_BR.txt"]);
        assert!(said(&sides, "TotalWar.scn").is_empty());
        assert_eq!(said(&sides, "totalwar_br.scn").len(), 1);
        // Somebody has copied it up.
        std::fs::write(sides.0.join("Events.txt"), "Events/Events_BR.txt").unwrap();
        assert!(said(&sides, "totalwar_br.scn").is_empty());

        let lot = Folder::new("lot", &["events.txt", "Events2.txt", "EVENTS3.TXT"]);
        let line = "The original draws the events of each new game by lot from 3 files. Here they are always those of Events.txt yet";
        assert_eq!(said(&lot, "a.scn"), [line]);
        assert!(not_done_yet(&lot.0, None, "a.scn", false).is_empty());
    }

    #[test]
    fn installed_hannibal_says_that_only_its_first_part_is_played() {
        let Some(home) = std::env::var_os("CIVTOT_HOME").map(PathBuf::from) else {
            return;
        };
        for (path, says) in [
            ("Scenario/Hannibal/Hannibal.scn", true),
            ("Scenario/Hannibal/Part1/Hannibal.scn", true),
            ("FallRome/ROMFALL.scn", false),
        ] {
            if !home.join(path).is_file() {
                continue;
            }
            let (_, files) = super::super::Resources::load_scenario(&home, path).unwrap();
            let parts = files.not_done_yet.iter().any(|l| l.contains("in 5 parts"));
            assert_eq!(parts, says, "{path}");
        }
    }
}
