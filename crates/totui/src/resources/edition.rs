//! Which edition of a scenario a game is played with: a short mark for each part of its files that decides the game. A recorded
//! game keeps it, so that whoever plays the record again with other files is told so, and which part is other.
//!
//! | Part | What it is made of |
//! | --- | --- |
//! | `scenario` | the scenario's file, byte for byte, as it lies on the disk |
//! | `rules` | the `Rules.txt` the game reads: the scenario's own, its author's for this start, or the installation's; with an older edition's the one it is completed from |
//! | `events` | the events file of this start, and the files its author puts in place during the game |
//! | `scripts` | all Lua files, and the texts they name, where the game runs scripts |
//! | `names` | the `City.txt` that new cities are named from: a board counts their names |
//!
//! Pictures, sounds and words that change no rule are in none of them. In a text it makes no difference whether its lines end as
//! on Windows or on Unix, nor what blanks follow its last line: both read the same. A remark in `Rules.txt` does make one, for the
//! engine finds some rows by theirs.
//!
//! The marks are FNV-1a, 64 bits: for an honest mistake, not against somebody who wants to deceive.

use super::{fingerprint, Resources};
use serde_json::{Map, Value};

/// The parts by their names in a record, and what a player calls them.
const PARTS: [(&str, &str); 5] = [
    ("scenario", "scenario file"),
    ("rules", "rules"),
    ("events", "events"),
    ("scripts", "scripts"),
    ("names", "city names"),
];

/// The mark of a part.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Mark {
    /// The scenario has no such part.
    None,
    Is(u64),
    /// It has one, but nobody here knows which: the file of a saved game that was converted from an older edition.
    Unknown,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Edition([Mark; PARTS.len()]);

/// The mark of a text: the same for the same lines, however they end.
pub(super) fn of_text(bytes: &[u8]) -> u64 {
    let end = bytes.iter().rposition(|b| !b.is_ascii_whitespace());
    let bytes = &bytes[..end.map_or(0, |i| i + 1)];
    let mut lines = Vec::with_capacity(bytes.len());
    for (i, &b) in bytes.iter().enumerate() {
        if b != b'\r' || bytes.get(i + 1) != Some(&b'\n') {
            lines.push(b);
        }
    }
    fingerprint(&lines)
}

/// Where a scenario's file has its difficulty and its barbarians' level.
const LEVELS: std::ops::Range<usize> = 684..686;

/// The mark by which a scenario is known in any folder (`docs/play/players.json`, `standard.json`): that of its whole file but
/// for the two levels, so that a copy with others written into its head is the same scenario. A file of an older edition
/// counts as it is converted, for of that one a saved game has nothing else.
pub fn known_by(bytes: &[u8]) -> Option<u64> {
    let mut file = tot_kit::old_save::modern_save(bytes).ok()?.into_owned();
    file.get_mut(LEVELS)?.fill(0);
    Some(fingerprint(&file))
}

/// Several marks as one.
pub(super) fn of_all(marks: impl IntoIterator<Item = u64>) -> u64 {
    let bytes: Vec<u8> = marks.into_iter().flat_map(u64::to_le_bytes).collect();
    fingerprint(&bytes)
}

/// The mark of a scenario's scripts: the Lua files, and the other texts that one of them names.
pub(super) fn of_scripts(files: &engine::scripts::ScriptFiles) -> u64 {
    let lua = |name: &str| name.to_lowercase().ends_with(".lua");
    let all: Vec<String> = files
        .iter()
        .filter(|(name, _)| lua(name))
        .map(|(_, bytes)| tot_kit::latin1(bytes).to_lowercase())
        .collect();
    let named = |name: &str| {
        let file = name.rsplit('/').next().unwrap_or(name).to_lowercase();
        all.iter().any(|text| text.contains(&file))
    };
    let counted = files.iter().filter(|(name, _)| lua(name) || named(name));
    of_all(counted.flat_map(|(name, bytes)| {
        let name = fingerprint(engine::scripts::plain(name).as_bytes());
        [name, of_text(bytes)]
    }))
}

impl Resources {
    /// The edition of the scenario these were read for, as a game that begins now has it.
    pub fn edition(&self) -> Edition {
        let source = |key: &str| self.sources.get(key);
        let known = |mark: Option<u64>| mark.map_or(Mark::None, Mark::Is);
        let text = |key: &str| source(key).and_then(|s| s.content);
        // The first alone is the file's own mark, so that a file can be told by it.
        let several = |first: Option<u64>, second: Option<u64>| match (first, second) {
            (Some(a), Some(b)) => Some(of_all([a, b])),
            (one, other) => one.or(other),
        };
        Edition([
            match source("scenario") {
                Some(s) => s.content.map_or(Mark::Unknown, Mark::Is),
                None => Mark::None,
            },
            known(several(text("rules"), text("rules-completed-from"))),
            known(several(text("events"), self.parts.map(|p| p.1))),
            known(self.scripts_mark.filter(|_| self.scripts.is_some())),
            known(
                self.rules
                    .city_lists
                    .as_ref()
                    .map(|t| of_text(t.as_bytes())),
            ),
        ])
    }
}

impl Edition {
    /// The mark of the scenario's file, where it is known.
    pub fn scenario(&self) -> Option<u64> {
        match self.0[0] {
            Mark::Is(mark) => Some(mark),
            _ => None,
        }
    }

    /// As a record keeps it: 16 hex digits for each part there is, and `null` for one that nobody knows.
    pub fn words(&self) -> Value {
        let mut out = Map::new();
        for ((key, _), mark) in PARTS.iter().zip(self.0) {
            match mark {
                Mark::None => continue,
                Mark::Is(mark) => out.insert((*key).into(), format!("{mark:016x}").into()),
                Mark::Unknown => out.insert((*key).into(), Value::Null),
            };
        }
        out.into()
    }

    /// Of a record; nothing where it names none, as older ones do.
    pub fn parse(v: &Value) -> Result<Option<Self>, String> {
        let wrong = || "its edition is none".to_string();
        let named = match v {
            Value::Null => return Ok(None),
            v => v.as_object().ok_or_else(wrong)?,
        };
        let mut marks = [Mark::None; PARTS.len()];
        for ((key, _), mark) in PARTS.iter().zip(&mut marks) {
            *mark = match named.get(*key) {
                None => Mark::None,
                Some(Value::Null) => Mark::Unknown,
                Some(m) => {
                    let m = m.as_str().filter(|m| m.len() == 16);
                    let m = m.and_then(|m| u64::from_str_radix(m, 16).ok());
                    Mark::Is(m.ok_or_else(wrong)?)
                }
            };
        }
        Ok(Some(Self(marks)))
    }

    /// Which parts of this edition are other than `here`, in a player's words: "its rules and events differ".
    fn differs(&self, here: &Self) -> Option<String> {
        let other = |(a, b): (Mark, Mark)| a != b && a != Mark::Unknown && b != Mark::Unknown;
        let marks = self.0.into_iter().zip(here.0);
        let parts = PARTS.iter().zip(marks).filter(|(_, m)| other(*m));
        let parts: Vec<&str> = parts.map(|((_, name), _)| *name).collect();
        let (last, first) = parts.split_last()?;
        let named = match first {
            [] => (*last).to_string(),
            first => format!("{} and {last}", first.join(", ")),
        };
        let differ = match parts[..] {
            ["scenario file"] => "differs",
            _ => "differ",
        };
        Some(format!("its {named} {differ}"))
    }

    /// For a game that was recorded with this edition and is played again with the files `here`, if those are others.
    pub fn against(&self, here: &Self) -> Option<Other> {
        let differs = self.differs(here)?;
        let recorded = "recorded with another edition of this scenario";
        Some(Other {
            said: format!("This game was {recorded}: {differs}. It may go another way."),
            cause: format!("It was {recorded}: {differs}. That is the likely cause."),
        })
    }
}

/// What a player is told when a record is played again with another edition.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Other {
    /// Before it begins.
    pub said: String,
    /// When it then does not play to its end, or ends on another board.
    pub cause: String,
}

/// Said when a record that names no edition does not play to its end.
pub const UNNAMED: &str = "The record does not name the edition of the scenario it was made with; another edition here may be the cause.";

#[cfg(test)]
#[path = "edition/tests.rs"]
mod tests;
