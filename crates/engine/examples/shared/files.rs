//! What an installed scenario needs besides its own file: its `Rules.txt` and `Events.txt`, from its
//! folder, or from the folder above when it has no Rules of its own, as the clients do (ours: the
//! original looks beside the file and then in `Original`).
use engine::character::Sheet;
use engine::events::EventEngine;
use engine::human::ScenarioInput;
use std::path::{Path, PathBuf};
use tot_kit::{EventFile, Rules, SaveFile};

pub struct Files {
    pub bytes: Vec<u8>,
    pub saved: SaveFile,
    pub rules: Rules,
    events: Option<EventFile>,
    /// The folder above, if the files are its.
    pub lent_by: Option<PathBuf>,
}

/// A sheet of characters from a file, if one is named.
pub fn characters(path: Option<&String>) -> Result<Option<Sheet>, String> {
    let Some(path) = path else { return Ok(None) };
    let text = std::fs::read_to_string(path).map_err(|e| format!("{path}: {e}"))?;
    Sheet::parse(&text)
        .map(Some)
        .map_err(|e| format!("{path}: {e}"))
}

fn text(folder: &Path, wanted: &str) -> Option<String> {
    let entry = std::fs::read_dir(folder)
        .ok()?
        .flatten()
        .find(|e| e.file_name().to_string_lossy().eq_ignore_ascii_case(wanted))?;
    Some(tot_kit::latin1(&std::fs::read(entry.path()).ok()?))
}

impl Files {
    pub fn load(path: &str) -> Result<Self, String> {
        let file = Path::new(path);
        let bytes = std::fs::read(file).map_err(|e| format!("{path}: {e}"))?;
        let own = file.parent().ok_or("no folder")?;
        let above = own.parent().filter(|_| text(own, "Rules.txt").is_none());
        let rules = text(above.unwrap_or(own), "Rules.txt")
            .ok_or_else(|| format!("{path}: no Rules.txt beside it or in the folder above"))?;
        let events = text(own, "Events.txt").or_else(|| above.and_then(|a| text(a, "Events.txt")));
        Ok(Self {
            saved: tot_kit::parse_sav(&bytes).map_err(|e| e.to_string())?,
            bytes,
            rules: tot_kit::parse_rules(&rules),
            events: events.and_then(|t| tot_kit::parse_events(&t).ok()),
            lent_by: above.map(Path::to_path_buf),
        })
    }

    pub fn input(&self) -> ScenarioInput<'_> {
        ScenarioInput {
            path: "scenario",
            snapshot: &self.bytes,
            rules: self.rules.clone(),
            events: self.events.clone().map(EventEngine::new),
        }
    }
}
