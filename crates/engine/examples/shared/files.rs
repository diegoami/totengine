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
    /// An Events.txt is there and says something nobody here can read. Not every example asks.
    #[allow(dead_code)]
    pub events_unreadable: bool,
    /// The folder above, if the files are its.
    pub lent_by: Option<PathBuf>,
}

/// A sheet of characters from a file, if one is named.
#[allow(dead_code)]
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
        let parsed = events.as_deref().map(tot_kit::parse_events);
        Ok(Self {
            saved: tot_kit::parse_sav(&bytes).map_err(|e| e.to_string())?,
            bytes,
            rules: tot_kit::parse_rules(&rules),
            events_unreadable: matches!(parsed, Some(Err(_))),
            events: parsed.and_then(Result::ok),
            lent_by: above.map(Path::to_path_buf),
        })
    }

    /// Not every example that has these files asks for them.
    #[allow(dead_code)]
    pub fn events(&self) -> Option<&EventFile> {
        self.events.as_ref()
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
