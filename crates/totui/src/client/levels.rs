//! The two settings of a scenario that a person may take otherwise than its author: the difficulty, which the original asks
//! when a scenario is opened (`0x4186d4`), and the barbarians' level, which it asks for a new world alone and we here too.
//! The start box offers them with the author's chosen beforehand, and the game says at which it is played.

use super::*;

/// The levels where the installation has no words for them.
pub(super) const DIFFICULTIES: [&str; 6] = [
    "Chieftain (easiest)",
    "Warlord",
    "Prince",
    "King",
    "Emperor",
    "Deity (toughest)",
];
pub(super) const BARBARIANS: [&str; 4] = [
    "Villages Only",
    "Roving Bands",
    "Restless Tribes",
    "Raging Hordes",
];

/// One of the two before a scenario begins.
#[derive(Clone, Default)]
pub(super) struct Level {
    what: &'static str,
    /// Its levels by name, in the installation's words.
    pub(super) names: Vec<String>,
    /// The file's, for a scenario; a save goes on at its own and is not asked.
    pub(super) filed: Option<u8>,
    /// What the person has chosen instead.
    pub(super) chosen: Option<u8>,
    /// The levels the author means it for, a bit each, where the rules name some.
    meant: Option<u8>,
}

impl Level {
    pub(super) fn of(what: &'static str, names: Vec<String>, filed: Option<u8>) -> Self {
        let last = names.len().saturating_sub(1) as u8;
        Self {
            what,
            names,
            filed: filed.map(|level| level.min(last)),
            chosen: None,
            meant: None,
        }
    }

    pub(super) fn meant_for(self, meant: Option<u8>) -> Self {
        Self { meant, ..self }
    }

    /// The next level; after the last the first again.
    pub(super) fn next(&mut self) {
        if let Some(filed) = self.filed {
            let next = (self.chosen.unwrap_or(filed) + 1) % self.names.len().max(1) as u8;
            self.chosen = Some(next).filter(|&n| n != filed);
        }
    }

    /// Another level than the file's; `None` is that one.
    pub(super) fn choose(&mut self, level: Option<u8>) {
        self.chosen = level.filter(|_| level != self.filed);
    }

    fn name(&self, level: u8) -> &str {
        self.names.get(usize::from(level)).map_or("?", |n| n)
    }

    /// The level the game will have.
    pub(super) fn now(&self) -> Option<&str> {
        self.chosen.or(self.filed).map(|level| self.name(level))
    }

    /// The same by its number.
    pub(super) fn level(&self) -> Option<u8> {
        self.chosen.or(self.filed)
    }

    /// What such a level is called.
    pub(super) fn named(&self, level: u8) -> &str {
        self.name(level)
    }

    /// The author's, where the person has chosen another.
    pub(super) fn his(&self) -> Option<String> {
        let (filed, chosen) = (self.filed?, self.chosen?);
        let what = self.what.to_lowercase();
        let too = match self.meant.is_some_and(|m| m >> chosen & 1 != 0) {
            true => ", and it is meant for this too",
            false => "",
        };
        Some(format!("{what} {}{too}", self.name(filed)))
    }

    /// For the status line, where it is not the author's.
    pub(super) fn chosen_said(&self) -> String {
        let chosen = self.chosen.map(|level| self.name(level));
        chosen.map_or_else(String::new, |name| {
            format!(", {} {name}", self.what.to_lowercase())
        })
    }

    /// Which levels the author means, where the rules name some.
    pub(super) fn meant_said(&self) -> Option<String> {
        let meant = self.meant?;
        let levels = (0..self.names.len() as u8).filter(|n| meant >> n & 1 != 0);
        let names: Vec<&str> = levels.map(|n| self.name(n)).collect();
        Some(format!(
            "Its author means it for the difficulty {}; you may take any",
            names.join(", ")
        ))
    }
}

/// The names in a box of `Game.txt`: the first folder's that has them all, else ours. What stands behind a name in brackets,
/// the easiest and the toughest, is left out.
fn names(boxes: impl Fn(&str) -> Option<ending::GameBox>, key: &str, ours: &[&str]) -> Vec<String> {
    let found = boxes(key).map(|b| match b.options.is_empty() {
        true => b.text,
        false => b.options,
    });
    let found = found.filter(|names| names.len() == ours.len());
    let names = found.unwrap_or_else(|| ours.iter().map(|&n| n.into()).collect());
    let bare = |n: String| match n.split_once(" (") {
        Some((name, _)) if !name.is_empty() => name.to_string(),
        _ => n,
    };
    names.into_iter().map(bare).collect()
}

/// The boxes of `Game.txt` for the scenario `path`: its own folder's, else the installation's.
pub(super) fn boxes_beside(home: &Path, path: &str) -> impl Fn(&str) -> Option<ending::GameBox> {
    let own = path.rsplit_once('/').map(|(folder, _)| folder);
    let folders = own.into_iter().chain(["Original", ""]);
    let folders: Vec<_> = folders.map(|folder| home.join(folder)).collect();
    move |key: &str| {
        folders.iter().find_map(|folder| {
            let file = crate::resources::file_in(folder, "Game.txt")?;
            let bytes = std::fs::read(file).ok()?;
            ending::game_box(&tot_kit::latin1(&bytes), key)
        })
    }
}

/// Both by name, in the words of these boxes.
pub(super) fn names_in(boxes: impl Fn(&str) -> Option<ending::GameBox>) -> [Vec<String>; 2] {
    [
        names(&boxes, "DIFFICULTY", &DIFFICULTIES),
        names(&boxes, "BARBARITY", &BARBARIANS),
    ]
}

impl Client {
    /// At which difficulty and with which barbarians the running game is played, and in a scenario whether its author made
    /// it so.
    pub(super) fn played_at(&self) -> Option<String> {
        let loaded = self.loaded.as_ref()?;
        let session = &loaded.session;
        let words = names_in(|key| self.game_box(key));
        let name = |n: usize, level: u8| {
            let last = words[n].len() - 1;
            words[n][usize::from(level).min(last)].as_str()
        };
        let now = [session.difficulty(), session.barbarian_level()];
        let file = loaded.scenario_snapshot.as_ref();
        let file = file.and_then(|bytes| tot_kit::parse_sav(bytes).ok());
        let file = file.filter(engine::scenario::is_scenario_file);
        let filed = file.map(|f| [f.difficulty, f.barbarian_level]);
        let beside = match filed {
            None => ".".into(),
            Some(filed) if filed == now => ", as its author made it.".into(),
            Some([d, b]) => format!(" (its author's: {}, {}).", name(0, d), name(1, b)),
        };
        let [d, b] = now;
        Some(format!(
            "Difficulty {}, barbarians {}{beside}",
            name(0, d),
            name(1, b)
        ))
    }
}
