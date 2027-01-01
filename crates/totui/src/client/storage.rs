//! Explicit engine-checkpoint slots. Loading never replaces a session on error.
//! What the lists say of a saved game stands in a small file of its own ([`About`]); the saved game is as it was.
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
        return Err("Use 1–64 letters, numbers, - or _ for the name of the game".into());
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
/// alone are used. The name of the save comes back.
pub fn autosave(
    root: &Path,
    game: &str,
    text: &str,
    snapshot: Option<&[u8]>,
) -> Result<String, String> {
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
        let [last, older] = AUTOSAVES.map(|end| about_path(root, &format!("{game}{end}")));
        let _ = fs::rename(last, older);
    }
    temp.persist(now).map_err(|e| e.to_string())?;
    Ok(format!("{game}{}", AUTOSAVES[0]))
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

/// What a list says of a saved game without opening it.
#[derive(Debug, Clone, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct About {
    /// The scenario's file, within the installation; none for a world of one's own.
    pub scenario: Option<String>,
    pub title: String,
    /// The side the person plays.
    pub side: String,
    pub date: String,
    /// Objectives held, and how many there are, where the scenario goes by them.
    pub held: Option<(i32, i32)>,
    /// Who plays the others, by the policy's name; empty in files from before.
    #[serde(default)]
    pub opponents: String,
    /// Bytes of the saved game that this belongs to.
    pub bytes: u64,
}

const MOST_ABOUT: u64 = 16 * 1024;

fn read_json<T: serde::de::DeserializeOwned>(path: &Path, most: u64) -> Option<T> {
    let mut bytes = Vec::new();
    let file = fs::File::open(path).ok()?;
    file.take(most + 1).read_to_end(&mut bytes).ok()?;
    (bytes.len() as u64 <= most).then(|| serde_json::from_slice(&bytes).ok())?
}

fn write_json<T: serde::Serialize>(path: &Path, value: &T) -> Result<(), String> {
    let parent = path.parent().ok_or("no parent")?;
    fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    let mut temp = tempfile::NamedTempFile::new_in(parent).map_err(|e| e.to_string())?;
    let text = serde_json::to_string(value).map_err(|e| e.to_string())?;
    temp.write_all(text.as_bytes()).map_err(|e| e.to_string())?;
    temp.persist(path).map(|_| ()).map_err(|e| e.to_string())
}

fn about_path(root: &Path, name: &str) -> PathBuf {
    root.join(".about").join(format!("{name}.json"))
}

/// Best-effort: without it the list knows less of the game, and the game is there all the same.
pub fn save_about(root: &Path, name: &str, about: &About) -> Result<(), String> {
    kept(root, name)?;
    write_json(&about_path(root, name), about)
}

/// A saved game as the lists show it.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Saved {
    pub name: String,
    pub about: Option<About>,
    pub scenario: Option<String>,
    /// The version of ToTEngine that saved it.
    pub version: String,
    /// Seconds since 1970.
    pub when: u64,
}

impl Saved {
    /// A saved game goes on only in the version that wrote it.
    pub fn is_ours(&self) -> bool {
        self.version == env!("CARGO_PKG_VERSION")
    }
}

/// One saved game, from its first lines and what is noted of it.
pub fn saved(root: &Path, name: &str) -> Option<Saved> {
    let path = kept(root, name).ok()?;
    let there = path.symlink_metadata().ok().filter(fs::Metadata::is_file)?;
    let mut head = Vec::new();
    let file = fs::File::open(&path).ok()?;
    file.take(4096).read_to_end(&mut head).ok()?;
    let head = String::from_utf8_lossy(&head);
    let version = head.lines().nth(1).and_then(|l| l.strip_prefix("engine "));
    let since = there.modified().ok()?.duration_since(std::time::UNIX_EPOCH);
    let about = read_json(&about_path(root, name), MOST_ABOUT);
    Some(Saved {
        name: name.into(),
        about: about.filter(|a: &About| a.bytes == there.len()),
        scenario: engine::human::HumanSession::checkpoint_scenario(&head).map(|o| o.path),
        version: version.unwrap_or_default().chars().take(24).collect(),
        when: since.map_or(0, |d| d.as_secs()),
    })
}

/// All of them, the newest first.
pub fn all_saved(root: &Path) -> Vec<Saved> {
    let mut all: Vec<Saved> = list(root).iter().filter_map(|n| saved(root, n)).collect();
    all.sort_by(|a, b| b.when.cmp(&a.when).then_with(|| a.name.cmp(&b.name)));
    all
}

/// What was played last, for the start screen: one file beside the saves folder, as [`SetupMemory`].
#[derive(Debug, Clone, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct LastGame {
    pub format: String,
    /// The saved game with which it goes on; none before the first.
    pub save: Option<String>,
    pub about: About,
    /// The scenarios by when they were played, the last one first.
    pub played: Vec<String>,
}

pub const LAST_GAME_FORMAT: &str = "totengine-last-game 1";
/// So many scenarios are remembered.
const MOST_PLAYED: usize = 60;

fn last_game_path(root: &Path) -> Option<PathBuf> {
    root.parent().map(|p| p.join("last-game.json"))
}

pub fn last_game(root: &Path) -> Option<LastGame> {
    let last: LastGame = read_json(&last_game_path(root)?, 64 * 1024)?;
    (last.format == LAST_GAME_FORMAT && last.played.len() <= MOST_PLAYED).then_some(last)
}

/// The game `about` was played, or saved as `save`.
pub fn remember_game(root: &Path, about: About, save: Option<String>) -> Result<LastGame, String> {
    let mut played = last_game(root).map(|l| l.played).unwrap_or_default();
    if let Some(path) = &about.scenario {
        played.retain(|p| p != path);
        played.insert(0, path.clone());
        played.truncate(MOST_PLAYED);
    }
    let last = LastGame {
        format: LAST_GAME_FORMAT.into(),
        save,
        about,
        played,
    };
    write_json(&last_game_path(root).ok_or("no place for it")?, &last)?;
    Ok(last)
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
        .map_err(|e| format!("The game could not be saved; choose another name: {e}"))
}

/// Publish the private input before its checkpoint. The checkpoint text is
/// still portable and contains only the original relative path and identity.
pub fn save_scenario(root: &Path, name: &str, text: &str, snapshot: &[u8]) -> Result<(), String> {
    let target = slot(root, name)?;
    if target.symlink_metadata().is_ok() {
        return Err("There is a saved game of this name already; choose another name".into());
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
    /// The opponents chosen last for a scenario, by their policy's name; absent until somebody chooses.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub scenario_opponents: Option<String>,
    /// Who played whom in the scenarios played last, by the file's name: the last one first.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub scenario_seats: Vec<(String, String)>,
    /// Whose pictures somebody has chosen for a scenario, by the file's name: the name of a modpack.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub scenario_pictures: Vec<(String, String)>,
    /// How the start screen sorts the scenarios, if not by their age ([`super::gallery::Sort`]).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub scenario_sort: Option<String>,
    /// The last choices of the new-game boxes (#567); absent in older files.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub new_game: Option<NewGameMemory>,
}

/// So many scenarios are kept with who played whom.
pub const MOST_SEATS: usize = 50;

/// The line-ups of a file that anybody may have written: those that can be read.
pub fn seats_of(kept: &[(String, String)]) -> Vec<(String, engine::lineup::LineUp)> {
    let read = |(path, line): &(String, String)| {
        let line = engine::lineup::LineUp::parse(line).ok()?;
        Some((path.clone(), line))
    };
    kept.iter().filter_map(read).take(MOST_SEATS).collect()
}

/// The opponents that a person can choose, by the policy's name.
pub fn opponents(id: &str) -> Option<engine::campaign::AiPolicy> {
    use engine::campaign::AiPolicy;
    [AiPolicy::BuiltIn1, AiPolicy::OriginalUnits1]
        .into_iter()
        .find(|p| p.id() == id)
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
    /// Which of the four games, by its word in a setup line; nothing for the Original game.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kind: Option<String>,
    /// The name of a modpack.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pack: Option<String>,
    /// The policy of the opponents, if somebody chose others than the usual ones.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub opponents: Option<String>,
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
    /// The width of the plan of the day; 0 the usual one.
    #[serde(default)]
    pub list: u16,
    /// The small map of the world: its height, 0 the usual one; folded; its scale; and which of its marks are not as usual.
    #[serde(default)]
    pub overview_high: u16,
    #[serde(default)]
    pub overview_folded: bool,
    #[serde(default)]
    pub overview_scale: u8,
    #[serde(default)]
    pub overview_marks: u16,
    /// The colour scheme, by its name; none is the dark one.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub colours: String,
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
