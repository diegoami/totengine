//! The files around a game that a scenario's author means to be used, and has a program copy into place: events and Rules
//! for a side, a level or one of several starts ([`AuthorSet`]); and, for the start box, what ToTEngine does not do yet:
//! Rules and events exchanged during the game, and events files that the original draws by lot. Names and numbers only; a
//! scenario is known by files that stand in its folder.
use super::{child, contained, fingerprint, read, Resources, ScenarioFiles, Source};
use engine::file_sets::{End, Part};
use std::path::{Path, PathBuf};
use std::sync::Arc;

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

const DURING_THE_GAME: [Parts; 11] = [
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
];

/// A start whose set is the last of all, so that nothing is left to change.
const LAST_PART: &str = "kbrink.scn";

/// What the author's program puts in the place of `Events.txt` and `Rules.txt` before the game: for the start file
/// `start`, the civ (0 for everybody) and the level (none, if empty). No Rules, if that is empty.
struct Copied {
    start: &'static str,
    civ: u8,
    level: &'static str,
    events: &'static str,
    rules: &'static str,
}

const fn copied(
    start: &'static str,
    civ: u8,
    level: &'static str,
    events: &'static str,
    rules: &'static str,
) -> Copied {
    Copied {
        start,
        civ,
        level,
        events,
        rules,
    }
}

const BEFORE_THE_GAME: [Copied; 44] = [
    // It is delivered with the ordinary game's Rules in place.
    copied("Dictator7.scn", 0, "", "Events/Events1.txt", "rules1.txt"),
    copied(
        "Hannibal.scn",
        0,
        "Base",
        "Part1/events1_base.txt",
        "Part1/Rules_Base.txt",
    ),
    copied(
        "Hannibal.scn",
        0,
        "Advanced",
        "Part1/events1_advanced.txt",
        "Part1/Rules_Advanced.txt",
    ),
    copied(
        "TotalWar_BR.scn",
        0,
        "",
        "Events/Events_BR.txt",
        "Events/Rules_BR.txt",
    ),
    copied(
        "TotalWar_US.scn",
        0,
        "",
        "Events/Events_US.txt",
        "Events/Rules_US.txt",
    ),
    // The same files in the wiki's other archives.
    copied("TotalWar_BR.scn", 0, "", "Events_BR.txt", "Rules_BR.txt"),
    copied("TotalWar_US.scn", 0, "", "Events_US.txt", "Rules_US.txt"),
    copied("BOIJ45_T2.scn", 0, "", "Events2/Events_2.txt", ""),
    copied("BOIJ45_T3.scn", 0, "", "Events2/Events_3.txt", ""),
    copied("COMPLETE.SCN", 0, "", "SOUND/EventsComplete.txt", ""),
    copied(LAST_PART, 0, "", "e14.txt", "r14.txt"),
    copied(
        "EW.scn",
        1,
        "",
        "Events/Events_Italian.txt",
        "Rules_Italian.txt",
    ),
    copied(
        "EW.scn",
        2,
        "",
        "Events/Events_Japanese.txt",
        "Rules_Japanese.txt",
    ),
    copied(
        "EW.scn",
        3,
        "",
        "Events/Events_German.txt",
        "Rules_German.txt",
    ),
    copied(
        "EW.scn",
        5,
        "",
        "Events/Events_Chinese.txt",
        "Rules_Chinese.txt",
    ),
    copied(
        "EW.scn",
        6,
        "",
        "Events/Events_Allied.txt",
        "Rules_Allied.txt",
    ),
    copied(
        "EW.scn",
        7,
        "",
        "Events/Events_Soviet.txt",
        "Rules_Soviet.txt",
    ),
    copied("BF5.SCN", 1, "", "Events/Events_Khaarov.txt", ""),
    copied("BF5.SCN", 2, "", "Events/Events_Vorak.txt", ""),
    copied("BF5.SCN", 3, "", "Events/Events_Kaneg.txt", ""),
    copied("BF5.SCN", 4, "", "Events/Events_Skeer.txt", ""),
    copied("BF5.SCN", 5, "", "Events/Events_Stavark.txt", ""),
    copied("BF5.SCN", 6, "", "Events/Events_Zatarn.txt", ""),
    copied(
        "ANCIENT STEEL.SCN",
        1,
        "King",
        "SOUND/EventsMauritanians1.txt",
        "",
    ),
    copied(
        "ANCIENT STEEL.SCN",
        1,
        "Imperator",
        "SOUND/EventsMauritanians2.txt",
        "",
    ),
    copied(
        "ANCIENT STEEL.SCN",
        1,
        "Despot",
        "SOUND/EventsMauritanians3.txt",
        "",
    ),
    copied(
        "ANCIENT STEEL.SCN",
        2,
        "King",
        "SOUND/EventsIberians1.txt",
        "",
    ),
    copied(
        "ANCIENT STEEL.SCN",
        2,
        "Imperator",
        "SOUND/EventsIberians2.txt",
        "",
    ),
    copied(
        "ANCIENT STEEL.SCN",
        2,
        "Despot",
        "SOUND/EventsIberians3.txt",
        "",
    ),
    copied(
        "ANCIENT STEEL.SCN",
        3,
        "King",
        "SOUND/EventsNumidians1.txt",
        "",
    ),
    copied(
        "ANCIENT STEEL.SCN",
        3,
        "Imperator",
        "SOUND/EventsNumidians2.txt",
        "",
    ),
    copied(
        "ANCIENT STEEL.SCN",
        3,
        "Despot",
        "SOUND/EventsNumidians3.txt",
        "",
    ),
    copied("ANCIENT STEEL.SCN", 4, "King", "SOUND/EventsCelts1.txt", ""),
    copied(
        "ANCIENT STEEL.SCN",
        4,
        "Imperator",
        "SOUND/EventsCelts2.txt",
        "",
    ),
    copied(
        "ANCIENT STEEL.SCN",
        4,
        "Despot",
        "SOUND/EventsCelts3.txt",
        "",
    ),
    copied(
        "ANCIENT STEEL.SCN",
        5,
        "King",
        "SOUND/EventsGreeks1.txt",
        "",
    ),
    copied(
        "ANCIENT STEEL.SCN",
        5,
        "Imperator",
        "SOUND/EventsGreeks2.txt",
        "",
    ),
    copied(
        "ANCIENT STEEL.SCN",
        5,
        "Despot",
        "SOUND/EventsGreeks3.txt",
        "",
    ),
    copied(
        "ANCIENT STEEL.SCN",
        6,
        "King",
        "SOUND/EventsCarthaginians1.txt",
        "",
    ),
    copied(
        "ANCIENT STEEL.SCN",
        6,
        "Imperator",
        "SOUND/EventsCarthaginians2.txt",
        "",
    ),
    copied(
        "ANCIENT STEEL.SCN",
        6,
        "Despot",
        "SOUND/EventsCarthaginians3.txt",
        "",
    ),
    copied(
        "ANCIENT STEEL.SCN",
        7,
        "King",
        "SOUND/EventsRomans1.txt",
        "",
    ),
    copied(
        "ANCIENT STEEL.SCN",
        7,
        "Imperator",
        "SOUND/EventsRomans2.txt",
        "",
    ),
    copied(
        "ANCIENT STEEL.SCN",
        7,
        "Despot",
        "SOUND/EventsRomans3.txt",
        "",
    ),
];

/// The events of one part of a scenario: the file, its mark, and the number of the event that ends the part.
type PartFile = (&'static str, u64, Option<usize>);

/// The parts of a scenario at one level, in their order; the first tells the levels apart. The marks keep another version of the scenario from being changed
/// at the wrong place: it is played as far as its first part goes, and the start box says so.
struct Exchanged {
    start: &'static str,
    files: &'static [PartFile],
}

/// Hannibal goes on when Placentia, Hadria, Croton and Lilybaeum have fallen to Carthage.
const EXCHANGED: [Exchanged; 2] = [
    Exchanged {
        // Base.
        start: "Hannibal.scn",
        files: &[
            ("Part1/events1_base.txt", 0x82e0_c0b2_f77f_1b2d, Some(70)),
            ("Part2/events2_base.txt", 0x7ca6_59a1_fc43_ae4c, Some(73)),
            ("Part3/events3_base.txt", 0xd7d2_6fb6_2f3e_d9ad, Some(64)),
            ("Part4/events4_base.txt", 0x394c_bf92_8e82_122c, Some(53)),
            ("Part5/events5_base.txt", 0x6220_685d_6d02_1fac, None),
        ],
    },
    Exchanged {
        // Advanced.
        start: "Hannibal.scn",
        files: &[
            (
                "Part1/events1_advanced.txt",
                0x3aba_e1ed_e64d_750a,
                Some(71),
            ),
            (
                "Part2/events2_advanced.txt",
                0xc4ba_0494_720a_e68a,
                Some(74),
            ),
            (
                "Part3/events3_advanced.txt",
                0x8131_e964_4ac8_deb3,
                Some(65),
            ),
            (
                "Part4/events4_advanced.txt",
                0x57e1_2668_6ce1_7dc4,
                Some(51),
            ),
            ("Part5/events5_advanced.txt", 0x8a85_4cdd_33f8_c75a, None),
        ],
    },
];

/// All parts of a scenario at one level, read.
pub(super) struct AllParts {
    /// The mark of the first file, and one of them all.
    first: u64,
    mark: u64,
    parts: Arc<[Part]>,
}

/// The parts of the start file `start`, where every file is there and is the one we know.
pub(super) fn all_parts(dir: &Path, start: &str) -> Vec<AllParts> {
    let read_all = |all: &Exchanged| {
        let mut marks = Vec::new();
        let mut parts = Vec::new();
        for (k, &(path, mark, last)) in all.files.iter().enumerate() {
            let data = read(&at(dir, path)?).ok()?;
            if fingerprint(&data) != mark {
                return None;
            }
            let events = tot_kit::parse_events_as_original(&tot_kit::latin1(&data)).ok()?;
            parts.push(Part {
                events: Some(events),
                ends: last
                    .map(|event| End::new(event, k + 1))
                    .into_iter()
                    .collect(),
                ..Default::default()
            });
            marks.extend(mark.to_le_bytes());
        }
        Some(AllParts {
            first: all.files[0].1,
            mark: fingerprint(&marks),
            parts: parts.into(),
        })
    };
    let own = EXCHANGED
        .iter()
        .filter(|e| e.start.eq_ignore_ascii_case(start));
    own.filter_map(read_all).collect()
}

/// A file of the author's, read.
pub(super) struct Read<T> {
    pub source: Source,
    pub it: T,
}

/// An events file in the readings that games of ours have had.
#[derive(Clone, Default, PartialEq)]
pub struct Events {
    /// As the oldest saved games hold it.
    pub first: Option<tot_kit::EventFile>,
    /// With two events apart that a misspelt `@ENDIF` runs together, if that is otherwise.
    pub apart: Option<tot_kit::EventFile>,
    /// As the original reads it and every new game, if that is otherwise than both.
    pub original: Option<tot_kit::EventFile>,
    pub unreadable: bool,
}

impl Events {
    pub fn of_a_new_game(&self) -> Option<&tot_kit::EventFile> {
        let read = self.original.as_ref().or(self.apart.as_ref());
        read.or(self.first.as_ref())
    }
}

/// The events of a file, and those of an older edition's scenario, which were always read with events apart.
pub(super) fn events_of(data: &[u8], old: bool) -> Events {
    let text = tot_kit::latin1(data);
    let apart = tot_kit::parse_events_apart(&text).ok();
    let (first, apart) = if old {
        (apart, None)
    } else {
        let first = tot_kit::parse_events(&text).ok();
        let apart = apart.filter(|a| first.as_ref().is_some_and(|e| e != a));
        (first, apart)
    };
    let without = apart.as_ref().or(first.as_ref());
    let original = tot_kit::parse_events_as_original(&text).ok();
    let original = original.filter(|o| without.is_some_and(|e| e != o));
    Events {
        unreadable: first.is_none(),
        first,
        apart,
        original,
    }
}

/// The files the author made for a game as one civ (or everybody, `None`), at one level.
pub struct AuthorSet {
    pub civ: Option<u8>,
    pub level: &'static str,
    /// The events file's name.
    pub name: String,
    pub(super) events: Read<Events>,
    pub(super) rules: Option<Read<tot_kit::Rules>>,
}

impl AuthorSet {
    pub fn events(&self) -> Option<&tot_kit::EventFile> {
        self.events.it.of_a_new_game()
    }

    pub fn rules(&self) -> Option<&tot_kit::Rules> {
        self.rules.as_ref().map(|r| &r.it)
    }
}

/// What a set has taken the place of.
pub(super) struct Before {
    events: Events,
    events_source: Option<Source>,
    rules: tot_kit::Rules,
    rules_source: Option<Source>,
}

/// The file at a path of names below `dir`, in any case.
fn at(dir: &Path, path: &str) -> Option<PathBuf> {
    let mut at = Some(dir.to_path_buf());
    for name in path.split('/') {
        at = at.and_then(|dir| child(&dir, name).ok().flatten());
    }
    at.filter(|p| p.is_file())
}

/// The author's sets for the start file `start` whose files are all there, and the levels they are for. A set that stands
/// in its place already is none.
pub(super) fn before_the_game(
    root: &Path,
    dir: &Path,
    start: &str,
) -> Result<(Vec<AuthorSet>, Vec<&'static str>), String> {
    let within = |p: &Path| {
        let p = p.strip_prefix(root).unwrap_or(p);
        p.to_string_lossy().replace('\\', "/")
    };
    let load = |p: PathBuf| -> Result<(Vec<u8>, Source), String> {
        let data = read(&contained(root, p.clone())?)?;
        let source = Source {
            relative: within(&p),
            bytes: data.len(),
            fingerprint: fingerprint(&data),
        };
        Ok((data, source))
    };
    let there = |name: &str| at(dir, name).and_then(|p| read(&p).ok());
    let mut in_place = None;
    let (mut sets, mut levels) = (Vec::new(), Vec::new());
    for row in &BEFORE_THE_GAME {
        if !row.start.eq_ignore_ascii_case(start) {
            continue;
        }
        let Some(events) = at(dir, row.events) else {
            continue;
        };
        let rules = at(dir, row.rules).filter(|_| !row.rules.is_empty());
        if rules.is_none() && !row.rules.is_empty() {
            continue;
        }
        if !row.level.is_empty() && !levels.contains(&row.level) {
            levels.push(row.level);
        }
        let name = within(&events);
        let name = name.rsplit('/').next().unwrap_or(&name).to_string();
        let events = load(events)?;
        let rules = rules.map(load).transpose()?;
        let (events_there, rules_there) =
            in_place.get_or_insert_with(|| (there("Events.txt"), there("Rules.txt")));
        if events_there.as_ref() == Some(&events.0)
            && (rules.as_ref()).is_none_or(|r| rules_there.as_ref() == Some(&r.0))
        {
            continue;
        }
        sets.push(AuthorSet {
            civ: (row.civ != 0).then_some(row.civ),
            level: row.level,
            name,
            events: Read {
                it: events_of(&events.0, false),
                source: events.1,
            },
            rules: rules.map(|(data, source)| Read {
                it: tot_kit::parse_rules(&tot_kit::latin1(&data)),
                source,
            }),
        });
    }
    Ok((sets, levels))
}

impl ScenarioFiles {
    /// The parts of the game that begins with the events taken, and whom the scenario is about.
    pub(super) fn parts_in_force(&self) -> Option<(Arc<[Part]>, u8)> {
        let all = self.all_parts.get(self.parts?)?;
        Some((all.parts.clone(), self.about))
    }

    /// The author's set for a game as `civ` at the level chosen, if there is one.
    pub fn set_of(&self, civ: u8) -> Option<&AuthorSet> {
        let level = self.levels.get(self.level).copied().unwrap_or("");
        let mut sets = self.sets.iter();
        sets.find(|s| s.civ.is_none_or(|c| c == civ) && (s.level.is_empty() || s.level == level))
    }

    /// What the start box says of them.
    pub fn sets_said(&self) -> Option<&'static str> {
        let for_civs = self.sets.iter().any(|s| s.civ.is_some());
        match (for_civs, self.levels.is_empty()) {
            (true, true) => Some("Its author made an Events file for each civilization and a program to copy one. ToTEngine takes the one of the civilization chosen above, whether you play or watch"),
            (true, false) => Some("Its author made an Events file for each civilization and level and a program to copy one. ToTEngine takes the one of the civilization and the level chosen above, whether you play or watch"),
            _ => None,
        }
    }
}

impl Resources {
    /// Takes the events and Rules that the author made for a game as `civ`, or what stands in the folder if there are none;
    /// they join the resource identity.
    pub fn use_events_of(&mut self, files: &mut ScenarioFiles, civ: u8) {
        let index = files
            .set_of(civ)
            .and_then(|set| files.sets.iter().position(|s| std::ptr::eq(s, set)));
        self.use_set(files, index);
    }

    fn put(&mut self, key: &str, source: Option<Source>) {
        match source {
            Some(source) => self.sources.insert(key.into(), source),
            None => self.sources.remove(key),
        };
    }

    /// Takes one of `files.sets`, or what was there before any.
    pub(crate) fn use_set(&mut self, files: &mut ScenarioFiles, index: Option<usize>) {
        let set = index.and_then(|i| files.sets.get(i));
        if set.is_none() && files.before.is_none() {
            return;
        }
        let before = files.before.get_or_insert_with(|| Before {
            events: files.events.clone(),
            events_source: self.sources.get("events").cloned(),
            rules: self.rules.clone(),
            rules_source: self.sources.get("rules").cloned(),
        });
        files.events = set.map_or(&before.events, |s| &s.events.it).clone();
        let source = set.map_or(before.events_source.clone(), |s| {
            Some(s.events.source.clone())
        });
        let own = set.and_then(|s| s.rules.as_ref());
        self.rules = own.map_or(&before.rules, |r| &r.it).clone();
        let rules_source = own.map_or(before.rules_source.clone(), |r| Some(r.source.clone()));
        self.put("events", source);
        self.put("rules", rules_source);
        self.look_for_parts(files);
    }

    /// The parts that begin with the events taken now join the resource identity.
    pub(super) fn look_for_parts(&mut self, files: &mut ScenarioFiles) {
        let events = self.sources.get("events").map(|s| s.fingerprint);
        let found = files.all_parts.iter().position(|p| Some(p.first) == events);
        files.parts = found;
        self.parts = found.map(|i| {
            let all = &files.all_parts[i];
            (all.parts.len(), all.mark)
        });
    }

    /// For a saved game that began before the files were exchanged: it goes on with the first.
    pub(crate) fn leave_parts(&mut self, files: &mut ScenarioFiles) {
        files.all_parts.clear();
        self.look_for_parts(files);
    }

    /// Which set the saved game `text` was begun with, if one of them and not what stands in the folder.
    pub(crate) fn set_bound_to(
        &mut self,
        files: &mut ScenarioFiles,
        identity: impl Fn(&Self) -> String,
        text: &str,
    ) -> Option<usize> {
        let found = (0..files.sets.len()).find(|&i| {
            self.use_set(files, Some(i));
            engine::human::HumanSession::checkpoint_is_bound_to(text, &identity(self))
        });
        self.use_set(files, None);
        found
    }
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
/// `drawn` is whether the original's lot is what stands between its several files, `parts_follow` whether the game goes on to
/// the next part by itself.
pub(super) fn not_done_yet(
    dir: &Path,
    lender: Option<&PathBuf>,
    start: &str,
    drawn: bool,
    parts_follow: bool,
) -> Vec<String> {
    let dir = lender.map_or(dir, PathBuf::as_path);
    let mut lines: Vec<String> = DURING_THE_GAME
        .iter()
        .filter(|_| !parts_follow && !start.eq_ignore_ascii_case(LAST_PART))
        .find(|p| at(dir, p.known_by).is_some())
        .map(|p| {
            format!(
                "The author changes its {} during the game, in {} parts. Only the first is played yet",
                p.what, p.parts
            )
        })
        .into_iter()
        .collect();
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
        let said = |f: &Folder, start: &str| not_done_yet(&f.0, None, start, true, false);
        let plain = Folder::new("plain", &["Events.txt", "a.scn"]);
        assert!(said(&plain, "a.scn").is_empty());

        let parts = Folder::new("parts", &["EVENTS.TXT", "part2/Events2_Base.TXT"]);
        let first = "The author changes its events during the game, in 5 parts. Only the first is played yet";
        assert_eq!(said(&parts, "a.scn"), [first]);
        // A start in a folder below, to which this one lends.
        let below = parts.0.join("part2");
        let lent = not_done_yet(&below, Some(&parts.0), "a.scn", true, false);
        assert_eq!(lent, [first]);
        // The start of the last part has nothing more to come.
        let last = Folder::new("last", &["Events.txt", "k.bat"]);
        assert_eq!(said(&last, "kjitsu.SCN").len(), 1);
        assert!(said(&last, "kbrink.scn").is_empty());

        let lot = Folder::new("lot", &["events.txt", "Events2.txt", "EVENTS3.TXT"]);
        let line = "The original draws the events of each new game by lot from 3 files. Here they are always those of Events.txt yet";
        assert_eq!(said(&lot, "a.scn"), [line]);
        assert!(not_done_yet(&lot.0, None, "a.scn", false, false).is_empty());
    }

    #[test]
    fn a_set_is_taken_where_its_files_are_and_not_in_place() {
        let sets = |f: &Folder, start: &str| {
            let root = f.0.canonicalize().unwrap();
            let (sets, levels) = before_the_game(&root, &root, start).unwrap();
            let sets: Vec<_> = (sets.iter())
                .map(|s| (s.civ, s.level, s.name.clone(), s.rules.is_some()))
                .collect();
            (sets, levels)
        };
        let british = ["Events.txt", "Rules.txt", "events/events_br.txt"];
        let f = Folder::new("half", &british);
        // Its Rules are missing.
        assert!(sets(&f, "TotalWar_BR.scn").0.is_empty());
        std::fs::write(f.0.join("events/Rules_BR.txt"), "").unwrap();
        let (own, levels) = sets(&f, "totalwar_br.SCN");
        assert_eq!(own, [(None, "", "events_br.txt".to_string(), true)]);
        assert!(levels.is_empty() && sets(&f, "TotalWar.scn").0.is_empty());
        // Only the events are in place, then both.
        std::fs::write(f.0.join("Events.txt"), "events/events_br.txt").unwrap();
        assert_eq!(sets(&f, "TotalWar_BR.scn").0.len(), 1);
        std::fs::write(f.0.join("Rules.txt"), "").unwrap();
        assert!(sets(&f, "TotalWar_BR.scn").0.is_empty());

        let steel = ["Sound/EventsRomans1.txt", "Sound/EventsRomans3.txt"];
        let (own, levels) = sets(&Folder::new("steel", &steel), "Ancient Steel.scn");
        assert_eq!(levels, ["King", "Despot"]);
        assert_eq!(
            own[1],
            (Some(7), "Despot", "EventsRomans3.txt".into(), false)
        );
    }

    #[test]
    fn installed_hannibal_has_all_its_parts() {
        let Some(home) = std::env::var_os("CIVTOT_HOME").map(PathBuf::from) else {
            return;
        };
        for (path, parts) in [
            ("Scenario/Hannibal/Hannibal.scn", 5),
            ("Scenario/Hannibal/Part1/Hannibal.scn", 5),
            ("FallRome/ROMFALL.scn", 0),
        ] {
            if !home.join(path).is_file() {
                continue;
            }
            let (mut resources, mut files) = Resources::load_scenario(&home, path).unwrap();
            let count = |f: &ScenarioFiles| f.parts_in_force().map_or(0, |(p, _)| p.len());
            assert!(files.not_done_yet.is_empty(), "{path}");
            for level in 0..files.levels.len().max(1) {
                files.level = level;
                resources.use_events_of(&mut files, 6);
                assert_eq!(count(&files), parts, "{path} {level}");
                let line = resources.scenario_identity().contains("\nparts 5 ");
                assert_eq!(line, parts > 0, "{path} {level}");
                // Each part but the last ends with the fall of a city.
                let all = files.parts_in_force().map(|p| p.0);
                for part in all.iter().flat_map(|p| p.iter()) {
                    let events = part.events.as_ref().unwrap();
                    for end in &part.ends {
                        assert_eq!(events.events[end.after].trigger.keyword, "CITYTAKEN");
                    }
                }
            }
            resources.leave_parts(&mut files);
            assert_eq!(count(&files), 0);
            assert!(!resources.scenario_identity().contains("\nparts "));
        }
    }
}
