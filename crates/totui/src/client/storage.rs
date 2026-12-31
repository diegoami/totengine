//! Explicit engine-checkpoint slots. Loading never replaces a session on error.
use std::fs;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};

use sha2::{Digest, Sha256};

const MAX_SAVE_BYTES: usize = 16 * 1024 * 1024;
const SNAPSHOT_DIGEST_BYTES: usize = 32;

pub fn nonce() -> Result<String, String> {
    let mut bytes = [0u8; 24];
    getrandom::fill(&mut bytes).map_err(|e| format!("OS randomness unavailable: {e}"))?;
    Ok(bytes.iter().map(|b| format!("{b:02x}")).collect())
}
pub fn default_folder() -> PathBuf {
    if let Some(p) = std::env::var_os("TOTENGINE_SAVES") {
        return p.into();
    }
    #[cfg(windows)]
    let root = std::env::var_os("LOCALAPPDATA").map(PathBuf::from);
    #[cfg(not(windows))]
    let root = std::env::var_os("XDG_DATA_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|p| PathBuf::from(p).join(".local/share")));
    root.unwrap_or_else(std::env::temp_dir)
        .join("totengine/saves")
}
fn slot(root: &Path, name: &str) -> Result<PathBuf, String> {
    if name.is_empty()
        || name.len() > 64
        || !name
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
    {
        return Err("Use 1–64 letters, numbers, - or _ for the checkpoint name".into());
    }
    Ok(root.join(format!("{name}.cth")))
}
/// What the names of the automatic saves end in: this turn's, and the one of the turn before. A person cannot give a
/// name with a dot, so none of theirs is ever written over.
const AUTOSAVES: [&str; 2] = [".auto", ".auto2"];

/// The file of a save that is there, one of the person's or an automatic one.
fn kept(root: &Path, name: &str) -> Result<PathBuf, String> {
    let own = AUTOSAVES.iter().find_map(|end| name.strip_suffix(end));
    slot(root, own.unwrap_or(name))?;
    Ok(root.join(format!("{name}.cth")))
}

/// Writes this turn's automatic save; the last one is the second then. `game` names the game: its letters and numbers
/// alone are used.
pub fn autosave(
    root: &Path,
    game: &str,
    text: &str,
    snapshot: Option<&[u8]>,
) -> Result<(), String> {
    let plain = |c: &char| c.is_ascii_alphanumeric() || matches!(c, '-' | '_');
    let game: String = game.chars().filter(plain).take(50).collect();
    let game = if game.is_empty() { "game" } else { &game };
    let [now, before] = AUTOSAVES.map(|end| root.join(format!("{game}{end}.cth")));
    if text.len() > MAX_SAVE_BYTES {
        return Err("Checkpoint exceeds 16 MiB".into());
    }
    fs::create_dir_all(root).map_err(|e| e.to_string())?;
    if let Some(snapshot) = snapshot {
        publish_snapshot(root, text, snapshot)?;
    }
    let mut temp = tempfile::NamedTempFile::new_in(root).map_err(|e| e.to_string())?;
    temp.write_all(text.as_bytes()).map_err(|e| e.to_string())?;
    if now.symlink_metadata().is_ok() {
        let gone = load(root, &format!("{game}{}", AUTOSAVES[1])).ok();
        fs::rename(&now, before).map_err(|e| e.to_string())?;
        if let Some(gone) = gone {
            forget_snapshot(root, &gone);
        }
    }
    let kept = temp.persist(now).map(|_| ());
    kept.map_err(|e| e.to_string())
}

/// The scenario's private copy of a save that is no more, unless another save is of the same moment.
fn forget_snapshot(root: &Path, text: &str) {
    let same = |name: &String| {
        let file = root.join(format!("{name}.cth"));
        fs::metadata(file).is_ok_and(|m| m.len() == text.len() as u64)
            && load(root, name).is_ok_and(|other| other == text)
    };
    if !list(root).iter().any(same) {
        if let Ok(path) = snapshot_path(&root.join(".scenario-inputs"), text) {
            let _ = fs::remove_file(path);
        }
    }
}

pub fn list(root: &Path) -> Vec<String> {
    let mut names = fs::read_dir(root)
        .into_iter()
        .flatten()
        .filter_map(Result::ok)
        .filter_map(|e| {
            let p = e.path();
            if e.file_type().ok()?.is_file() && p.extension()?.to_str()? == "cth" {
                p.file_stem()?.to_str().map(str::to_owned)
            } else {
                None
            }
        })
        .collect::<Vec<_>>();
    names.sort();
    names
}
pub fn load(root: &Path, name: &str) -> Result<String, String> {
    let p = kept(root, name)?;
    if fs::symlink_metadata(&p)
        .map_err(|e| e.to_string())?
        .file_type()
        .is_symlink()
    {
        return Err("Checkpoint slots cannot be symlinks".into());
    }
    let mut bytes = Vec::new();
    fs::File::open(p)
        .map_err(|e| e.to_string())?
        .take(MAX_SAVE_BYTES as u64 + 1)
        .read_to_end(&mut bytes)
        .map_err(|e| e.to_string())?;
    if bytes.len() > MAX_SAVE_BYTES {
        return Err("Checkpoint exceeds 16 MiB".into());
    }
    String::from_utf8(bytes).map_err(|_| {
        "Not a supported UTF-8 engine checkpoint; original SAV import is not available".into()
    })
}
pub fn save(root: &Path, name: &str, text: &str) -> Result<(), String> {
    let target = slot(root, name)?;
    if text.len() > MAX_SAVE_BYTES {
        return Err("Checkpoint exceeds 16 MiB".into());
    }
    fs::create_dir_all(root).map_err(|e| e.to_string())?;
    let mut temp = tempfile::NamedTempFile::new_in(root).map_err(|e| e.to_string())?;
    temp.write_all(text.as_bytes())
        .and_then(|_| temp.as_file().sync_all())
        .map_err(|e| e.to_string())?;
    temp.persist_noclobber(&target)
        .map(|_| ())
        .map_err(|e| format!("Could not create checkpoint; choose a new name: {e}"))
}

/// Publish the private input before its checkpoint. The checkpoint text is
/// still portable and contains only the original relative path and identity.
pub fn save_scenario(root: &Path, name: &str, text: &str, snapshot: &[u8]) -> Result<(), String> {
    let target = slot(root, name)?;
    if target.symlink_metadata().is_ok() {
        return Err("Checkpoint already exists; choose a new name".into());
    }
    if text.len() > MAX_SAVE_BYTES || snapshot.len() > MAX_SAVE_BYTES {
        return Err("Checkpoint or scenario snapshot exceeds 16 MiB".into());
    }
    publish_snapshot(root, text, snapshot)?;
    save(root, name, text)
}

fn publish_snapshot(root: &Path, text: &str, snapshot: &[u8]) -> Result<(), String> {
    fs::create_dir_all(root).map_err(|e| e.to_string())?;
    let directory = root.join(".scenario-inputs");
    let builder = fs::DirBuilder::new();
    #[cfg(unix)]
    let builder = {
        use std::os::unix::fs::DirBuilderExt;
        let mut builder = builder;
        builder.mode(0o700);
        builder
    };
    if let Err(error) = builder.create(&directory) {
        if error.kind() != std::io::ErrorKind::AlreadyExists {
            return Err(format!(
                "Cannot create private scenario input folder: {error}"
            ));
        }
    }
    match scenario_snapshot(root, text)? {
        Some(existing) if existing != snapshot => {
            return Err("Private scenario snapshot differs from the captured input".into());
        }
        Some(_) => {}
        None => {
            let path = snapshot_path(&directory, text)?;
            let mut temp =
                tempfile::NamedTempFile::new_in(&directory).map_err(|e| e.to_string())?;
            temp.write_all(&Sha256::digest(snapshot))
                .and_then(|_| temp.write_all(snapshot))
                .and_then(|_| temp.as_file().sync_all())
                .map_err(|e| format!("Could not write private scenario snapshot: {e}"))?;
            if let Err(error) = temp.persist_noclobber(path) {
                if error.error.kind() != std::io::ErrorKind::AlreadyExists
                    || scenario_snapshot(root, text)?.as_deref() != Some(snapshot)
                {
                    return Err(format!(
                        "Could not preserve private scenario snapshot: {error}"
                    ));
                }
            }
        }
    }
    Ok(())
}

fn snapshot_path(directory: &Path, text: &str) -> Result<PathBuf, String> {
    match directory.symlink_metadata() {
        Ok(meta) if !meta.is_dir() => {
            return Err("Private scenario input folder must be a directory".into());
        }
        Ok(_) => {}
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
        Err(e) => return Err(format!("Cannot read private scenario input folder: {e}")),
    }
    Ok(directory.join(format!("{:x}.snapshot", Sha256::digest(text))))
}

/// Absence keeps older checkpoints on their original installation reference.
/// An existing private copy must pass its digest and the normal replay checks.
pub(super) fn scenario_snapshot(root: &Path, text: &str) -> Result<Option<Vec<u8>>, String> {
    let path = snapshot_path(&root.join(".scenario-inputs"), text)?;
    match path.symlink_metadata() {
        Ok(meta) if !meta.is_file() => return Err("Private scenario input must be a file".into()),
        Ok(_) => {}
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(format!("Cannot read private scenario snapshot: {e}")),
    }
    let mut file =
        fs::File::open(path).map_err(|e| format!("Cannot open private scenario snapshot: {e}"))?;
    let mut digest = [0; SNAPSHOT_DIGEST_BYTES];
    let mut bytes = Vec::new();
    file.read_exact(&mut digest)
        .and_then(|_| file.take(MAX_SAVE_BYTES as u64 + 1).read_to_end(&mut bytes))
        .map_err(|e| format!("Cannot read private scenario snapshot: {e}"))?;
    if bytes.len() > MAX_SAVE_BYTES || Sha256::digest(&bytes)[..] != digest {
        return Err("Private scenario snapshot is damaged".into());
    }
    Ok(Some(bytes))
}

/// Host-side setup memory (#266 shortlist): the last successfully started
/// setup, so the ToT directory and the world choices do not have to be
/// re-entered on every launch. One file beside the saves folder serves both
/// clients; the seed is deliberately not remembered (it regenerates per
/// launch by design). Delete the file to reset.
#[derive(Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SetupMemory {
    pub format: String,
    pub home: String,
    pub civs: u8,
    pub human: u8,
    pub difficulty: u8,
    /// Map-size index: 0 standard, 1 medium, 2 small.
    pub size: usize,
    /// The last choices of the new-game boxes (#567); absent in older files.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub new_game: Option<NewGameMemory>,
}

/// Rows of the new-game boxes, as chosen last (size 0 small to 2 large; the world settings 0, 1,
/// 2, with 1 the usual one).
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NewGameMemory {
    pub size: u8,
    pub mass: u8,
    pub form: u8,
    pub climate: u8,
    pub temperature: u8,
    pub age: u8,
    pub barbarians: u8,
    pub female: bool,
    pub tribe: u8,
    pub name: Option<String>,
    pub style: Option<u8>,
}

impl NewGameMemory {
    fn valid(&self) -> bool {
        [
            self.size,
            self.mass,
            self.form,
            self.climate,
            self.temperature,
            self.age,
        ]
        .iter()
        .all(|&v| v <= 2)
            && self.barbarians <= 3
            && self.tribe < 21
            && self.style.is_none_or(|s| s < 4)
            && self.name.as_ref().is_none_or(|n| n.chars().count() <= 23)
    }
}

pub fn setup_memory_path(root: &Path) -> Option<PathBuf> {
    root.parent().map(|p| p.join("setup.json"))
}

/// Bounded read and strict parse; every failure means "no memory", never a
/// blocked startup.
pub fn load_setup_memory(root: &Path) -> Option<SetupMemory> {
    let path = setup_memory_path(root)?;
    let mut bytes = Vec::new();
    fs::File::open(path)
        .ok()?
        .take(4096 + 1)
        .read_to_end(&mut bytes)
        .ok()?;
    if bytes.len() > 4096 {
        return None;
    }
    let m: SetupMemory = serde_json::from_slice(&bytes).ok()?;
    (m.format == "totengine-setup 1"
        && (2..=7).contains(&m.civs)
        && (1..=7).contains(&m.human)
        && m.difficulty <= 5
        && m.size <= 2
        && m.home.len() <= 4096
        && m.new_game.as_ref().is_none_or(NewGameMemory::valid))
    .then_some(m)
}

/// Best-effort; a failed write leaves the game untouched.
pub fn save_setup_memory(root: &Path, memory: &SetupMemory) -> Result<(), String> {
    let path = setup_memory_path(root).ok_or("no setup memory path")?;
    let parent = path.parent().ok_or("no parent")?;
    fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    let mut temp = tempfile::NamedTempFile::new_in(parent).map_err(|e| e.to_string())?;
    let text = serde_json::to_string(memory).map_err(|e| e.to_string())?;
    temp.write_all(text.as_bytes())
        .and_then(|_| temp.as_file().sync_all())
        .map_err(|e| e.to_string())?;
    temp.persist(&path).map(|_| ()).map_err(|e| e.to_string())
}

/// Opt-in client enhancements (#284 item 6, the B layer of #266): QoL that
/// differs from the original, every option off by default. One file beside
/// the saves folder serves both clients; delete it to reset. Presentation and
/// confirmation preferences only: nothing here reaches the engine or a
/// checkpoint.
#[derive(Debug, Clone, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Enhancements {
    pub format: String,
    /// Show a turn's new notices in an overlay on the map.
    pub notice_overlay: bool,
    /// Ask before every move, not only attacks and captures.
    pub confirm_moves: bool,
    /// Describe the tile, city and units under a resting pointer on the map.
    /// Absent in files written before it existed, so it defaults off.
    #[serde(default)]
    pub map_tooltips: bool,
    /// While a unit is selected, show the route and turns to the tile under
    /// a resting pointer. Defaults off for older files.
    #[serde(default, rename = "path_preview", skip_serializing)]
    _path_preview: bool,
    /// The same, on from the start since 2026-12-31 (owner): the person has switched it off.
    #[serde(default)]
    pub hide_path: bool,
    /// In the science advisor, estimate the turns to the goal and allow
    /// sorting the available advances (#315). Defaults off for older files.
    #[serde(default)]
    pub goal_estimates: bool,
    /// Order buttons for the active unit under the map (#312).
    #[serde(default)]
    pub order_strip: bool,
    /// The message log in a floating panel over the map (#313).
    #[serde(default)]
    pub message_dock: bool,
    /// The person has switched the list of events off (owner, 2026-12-27: it stands beside the map); then what it
    /// tells opens boxes, as in the original.
    #[serde(default)]
    pub hide_events: bool,
    /// The height of the top bar and the width of the side bar, on the stage; 0 the usual ones.
    #[serde(default)]
    pub band: u16,
    #[serde(default)]
    pub side: u16,
}

pub const ENHANCEMENTS_FORMAT: &str = "totengine-enhancements 1";

pub fn enhancements_path(root: &Path) -> Option<PathBuf> {
    root.parent().map(|p| p.join("enhancements.json"))
}

/// Bounded read and strict parse; any failure means "all off".
pub fn load_enhancements(root: &Path) -> Enhancements {
    let read = || -> Option<Enhancements> {
        let mut bytes = Vec::new();
        fs::File::open(enhancements_path(root)?)
            .ok()?
            .take(4096 + 1)
            .read_to_end(&mut bytes)
            .ok()?;
        if bytes.len() > 4096 {
            return None;
        }
        let e: Enhancements = serde_json::from_slice(&bytes).ok()?;
        (e.format == ENHANCEMENTS_FORMAT).then_some(e)
    };
    read().unwrap_or_else(|| Enhancements {
        format: ENHANCEMENTS_FORMAT.into(),
        ..Enhancements::default()
    })
}

/// Atomic write; a failure leaves the previous file in place.
pub fn save_enhancements(root: &Path, e: &Enhancements) -> Result<(), String> {
    let path = enhancements_path(root).ok_or("no enhancements path")?;
    let parent = path.parent().ok_or("no parent")?;
    fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    let mut temp = tempfile::NamedTempFile::new_in(parent).map_err(|e| e.to_string())?;
    let text = serde_json::to_string(e).map_err(|e| e.to_string())?;
    temp.write_all(text.as_bytes())
        .and_then(|_| temp.as_file().sync_all())
        .map_err(|e| e.to_string())?;
    temp.persist(&path).map(|_| ()).map_err(|e| e.to_string())
}
