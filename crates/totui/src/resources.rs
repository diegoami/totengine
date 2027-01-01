//! Shared owned-install resolution and BMP/GIF decoding for both clients.
//!
//! Selection is our explicit policy, not a claim about native scenario lookup:
//! profile BMP, profile GIF, root BMP, root GIF; Rules from profile then root.
use std::collections::{BTreeMap, VecDeque};
use std::fs::{self, File};
use std::io::{Cursor, Read};
use std::path::{Path, PathBuf};

use image::{ImageFormat, ImageReader, Limits, RgbaImage};

pub mod backdrops;
pub mod dates;
pub mod edition;
pub mod gallery;
pub mod intro;
mod maps;
pub mod packs;
pub use maps::kinds;
pub mod meant;
mod old_sheets;
pub mod original;
pub mod readme;
mod sets;
pub mod ship_picture;
pub(crate) use sets::{draw_start, pictures_on, starts};
pub use sets::{AuthorSet, Events};

pub const ART_NAMES: [&str; 8] = [
    "terrain1", "terrain2", "units", "cities", "city", "icons", "people", "dialog",
];
const MAX_FILE: u64 = 16 * 1024 * 1024;

pub(crate) fn fingerprint(bytes: &[u8]) -> u64 {
    bytes.iter().fold(0xcbf2_9ce4_8422_2325, |h, &b| {
        (h ^ u64::from(b)).wrapping_mul(0x100_0000_01b3)
    })
}

fn child(directory: &Path, name: &str) -> Result<Option<PathBuf>, String> {
    let mut found = None;
    for entry in
        fs::read_dir(directory).map_err(|e| format!("cannot read resource directory: {e}"))?
    {
        let entry = entry.map_err(|e| e.to_string())?;
        if entry
            .file_name()
            .to_string_lossy()
            .eq_ignore_ascii_case(name)
        {
            if found.is_some() {
                return Err(format!("ambiguous case-insensitive resource: {name}"));
            }
            found = Some(entry.path());
        }
    }
    Ok(found)
}

/// The profile of a scenario: these words and its file.
pub(crate) const SCENARIO_PROFILE: &str = "Scenario (experimental): ";

/// The file of this name in the folder, in whatever letters: installations have `Game.txt` beside `game.txt` and `PEDIA.TXT`.
pub(crate) fn file_in(directory: &Path, name: &str) -> Option<PathBuf> {
    let exact = directory.join(name);
    if exact.is_file() {
        return Some(exact);
    }
    child(directory, name).ok()?.filter(|path| path.is_file())
}

/// The folder `name` in `directory`, in any case of its letters. Of several the one spelt just so is meant: a scenario
/// `Napoleon` may lie beside `NAPOLEON`.
fn folder_in(directory: &Path, name: &str) -> Result<Option<PathBuf>, String> {
    let entries = fs::read_dir(directory).map_err(|e| format!("cannot read folder: {e}"))?;
    let mut entries = entries.flatten();
    match entries.find(|e| e.file_name() == name && e.path().is_dir()) {
        Some(entry) => Ok(Some(entry.path())),
        None => child(directory, name),
    }
}

fn contained(root: &Path, path: PathBuf) -> Result<PathBuf, String> {
    let resolved = path
        .canonicalize()
        .map_err(|e| format!("cannot resolve resource: {e}"))?;
    if !resolved.starts_with(root) {
        return Err("resource symlink escapes the installation".into());
    }
    Ok(resolved)
}

pub(crate) fn client_rules_path(root: &Path) -> Result<Option<PathBuf>, String> {
    if let Some(profile) = child(root, "Original")? {
        let profile = contained(root, profile)?;
        if let Some(rules) = child(&profile, "Rules.txt")? {
            return contained(root, rules).map(Some);
        }
    }
    child(root, "Rules.txt")?
        .map(|p| contained(root, p))
        .transpose()
}

fn read(path: &Path) -> Result<Vec<u8>, String> {
    if !path.is_file() {
        return Err("resource is not a regular file".into());
    }
    let mut bytes = Vec::new();
    File::open(path)
        .map_err(|e| e.to_string())?
        .take(MAX_FILE + 1)
        .read_to_end(&mut bytes)
        .map_err(|e| e.to_string())?;
    if bytes.len() as u64 > MAX_FILE {
        return Err("resource exceeds 16 MiB".into());
    }
    Ok(bytes)
}

/// Source identities are relative to the install, with content fingerprints.
/// No absolute install path is included in the identity given to checkpoints.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Source {
    pub relative: String,
    pub bytes: usize,
    pub fingerprint: u64,
    /// What a file that decides the game says, for the mark of its [`edition`]: of a text the same however its lines end.
    /// None for a picture or a text that changes no rule, and where the file itself is not there any more.
    pub content: Option<u64>,
}

pub struct Resources {
    pub rules: tot_kit::Rules,
    pub sources: BTreeMap<String, Source>,
    pub sheets: BTreeMap<String, RgbaImage>,
    pub missing: Vec<String>,
    pub profile: String,
    /// Captured alongside parsed optional text. Kept out of legacy identity;
    /// format-3 scenario initializers bind these exact bytes too.
    text_sources: BTreeMap<String, Source>,
    pub isotrident: Option<BTreeMap<String, FreecivSprite>>,
    /// The selected profile's Civilopedia (`Describe.txt`, else the root's). It is
    /// reference text for the client only: not part of legacy `identity()`;
    /// schema-1 scenario initializers bind the captured bytes separately.
    /// `None` when absent or structurally invalid.
    pub pedia: Option<tot_kit::Pedia>,
    /// The selected profile's `Labels.txt` (else the root's): era and month
    /// names for dates (#330). Client presentation only, like `pedia`, and
    /// bound by the format-3 scenario dependency identity.
    pub labels: Option<tot_kit::Labels>,
    /// How many Lua files a scenario has, and their mark; part of the identity of a game that runs them.
    scripts: Option<(usize, u64)>,
    /// The same of the parts of a scenario whose author exchanges its events during the game.
    parts: Option<(usize, u64)>,
    /// What the scripts say, for the mark of the edition.
    scripts_mark: Option<u64>,
    /// What the scenario is, whatever its folder is called ([`edition::known_by`]).
    pub known_by: Option<u64>,
    /// What the maps are called, in a game on several ([`Resources::on_all_maps`]).
    pub map_names: Vec<String>,
    /// The pictures of the scenario's folder that its scripts name, by their path as [`engine::scripts::plain`] has it. They
    /// are for the screen alone and no part of the identity.
    pub told_pictures: BTreeMap<String, RgbaImage>,
    /// The pictures behind the reports, for the screen alone too.
    pub backdrops: backdrops::Backdrops,
    /// For the ear alone, and no part of the identity either.
    pub sounds: crate::sounds::SoundFiles,
    pub music: crate::sounds::SoundFiles,
    /// The scenario's scripts, if they choose the music.
    pub music_scripts: Option<std::sync::Arc<engine::scripts::ScriptFiles>>,
    /// The `Events.txt` of a new game's kind ([`Resources::load_kind`]).
    kind_events: sets::Events,
    /// The identity of a game with a modpack ([`packs`]): not that of its pictures.
    kept_identity: Option<String>,
}

/// The scenario-specific inputs of an experimental scenario load.
pub struct ScenarioFiles {
    /// The game is played on all maps of the file ([`engine::several_maps`]).
    pub all_maps: bool,
    /// Install-relative path with `/` separators.
    pub path: String,
    pub bytes: Vec<u8>,
    pub events: sets::Events,
    /// Lua scripts sit beside the scenario.
    pub lua: bool,
    /// The folder above, when it lends its Rules, events and pictures ([`lending_folder`]).
    pub lent_by: Option<String>,
    /// What the author made for each civ, level or start, for a program to copy into place ([`sets`]).
    pub sets: Vec<AuthorSet>,
    /// The levels among them, and which one is chosen.
    pub levels: Vec<&'static str>,
    pub level: usize,
    /// What the folder has, while one of them is taken.
    before: Option<sets::Before>,
    /// The parts of a scenario whose author exchanges its events during the game, at each level; the ones a new game has.
    all_parts: Vec<sets::AllParts>,
    parts: Option<usize>,
    /// The player the file names.
    about: u8,
    /// Which files its author means to be used and are not yet, a line each ([`sets`]).
    pub not_done_yet: Vec<String>,
    /// The Lua files of the folder, if an `events.lua` begins them.
    pub scripts: Option<engine::scripts::ScriptFiles>,
    /// Whether a new game follows the rules the scenario asks ToTPP for ([`engine::totpp`]).
    pub totpp_rules: bool,
    /// The level a person chose for a new game, 0 Chieftain to 5 Deity; without one the file's holds.
    pub difficulty: Option<u8>,
    /// The barbarians' level likewise, 0 villages only to 3 raging hordes.
    pub barbarians: Option<u8>,
    /// The person's leader: a woman or a man, and the name, where they are not the file's.
    pub woman: Option<bool>,
    pub leader: Option<engine::tribes::Name>,
    /// The only corrections of the engine that the game may ask for, where a recording names them.
    pub only: Option<u64>,
}

impl ScenarioFiles {
    /// Whether a new game is to be played on all maps of the file: where scripts run, which reach over all of them. The
    /// original's AI knows the first map alone, so with it in a seat the game keeps to that.
    pub fn scripts_need_all_maps(&self) -> bool {
        let maps = || tot_kit::parse_sav(&self.bytes).map_or(0, |save| save.maps.len());
        self.scripts.is_some() && maps() > 1
    }

    /// The engine's corrections that a new game is to leave out.
    pub fn unwanted(&self) -> u64 {
        let left_out = match self.totpp_rules {
            true => 0,
            false => engine::totpp::ALL_PARTS,
        };
        left_out | self.only.map_or(0, |only| !only)
    }

    /// What is chosen of it before it begins.
    pub fn start(&self) -> engine::human::ScenarioStart {
        engine::human::ScenarioStart {
            all_maps: self.all_maps,
            difficulty: self.difficulty,
            barbarians: self.barbarians,
            woman: self.woman,
            leader: self.leader,
        }
    }

    /// The events for a game.
    pub fn event_engine(&self) -> Option<engine::events::EventEngine> {
        let scripts = self.scripts.clone().map(lua_host::source);
        // Scripts alone are events too; where a game does without them, an empty file is as good as none.
        let file = match (&self.events.first, &scripts) {
            (None, None) => return None,
            (file, _) => file.clone().unwrap_or_default(),
        };
        let events = engine::events::EventEngine::new(file)
            .with_apart(self.events.apart.clone())
            .with_original(self.events.original.clone())
            .with_scripts(scripts);
        Some(match self.parts_in_force() {
            Some((parts, about)) => events.with_parts(parts, about),
            None => events,
        })
    }

    /// The events as a new game reads them, which is the original's way.
    pub fn events_of_a_new_game(&self) -> Option<&tot_kit::EventFile> {
        self.events.of_a_new_game()
    }
}

/// The most a scenario's scripts and texts may weigh together, how many there may be, and how deep their folders may lie.
const SCRIPT_BYTES: usize = 32 * 1024 * 1024;
const SCRIPT_FILES: usize = 1000;
const SCRIPT_DEPTH: usize = 3;

/// All Lua files of a scenario's folder and the folders in it, and the texts, which a script may read. Links are left out:
/// what they lead to is not the scenario's. So are texts above the size of any file here.
fn scripts(
    root: &Path,
    dir: &Path,
    within: &str,
    deep: usize,
    all: &mut engine::scripts::ScriptFiles,
) -> Result<(), String> {
    let mut entries: Vec<_> = (fs::read_dir(dir).map_err(|e| e.to_string())?)
        .flatten()
        .collect();
    entries.sort_by_key(|e| e.file_name());
    for entry in entries {
        let name = entry.file_name().to_string_lossy().into_owned();
        let kind = entry.file_type().map_err(|e| e.to_string())?;
        let small = name.to_ascii_lowercase();
        let wanted = [".lua", ".txt", ".csv"]
            .iter()
            .any(|end| small.ends_with(end));
        if kind.is_dir() && deep < SCRIPT_DEPTH {
            scripts(
                root,
                &entry.path(),
                &format!("{within}{name}/"),
                deep + 1,
                all,
            )?;
        } else if kind.is_file() && wanted {
            // A text that no script could want (Sobieski has a log of 30 MB) does not keep the scenario shut.
            let large = entry.metadata().map_err(|e| e.to_string())?.len() > MAX_FILE;
            if large && !small.ends_with(".lua") {
                continue;
            }
            all.insert(
                &format!("{within}{name}"),
                read(&contained(root, entry.path())?)?,
            );
        }
        let weight = all.iter().map(|(_, bytes)| bytes.len()).sum::<usize>();
        if weight > SCRIPT_BYTES || all.iter().count() > SCRIPT_FILES {
            return Err("the scenario's scripts and texts are too many".into());
        }
    }
    Ok(())
}

/// How many pictures beside the words of scripts there may be, how large a side, and how many pixels all of them.
const PICTURES: usize = 200;
const PICTURE_SIDE: u32 = 1600;
const PICTURE_PIXELS: usize = 8 * 1024 * 1024;

/// The BMP and GIF files of a scenario's folder whose name stands in one of its Lua files, if those load pictures at all.
/// Whatever is a link, too large, too many or not to be read is left out: the box then comes without it.
fn told_pictures(
    root: &Path,
    dir: &Path,
    within: &str,
    deep: usize,
    lua: &str,
    all: &mut BTreeMap<String, RgbaImage>,
) {
    let mut entries: Vec<_> = fs::read_dir(dir).into_iter().flatten().flatten().collect();
    entries.sort_by_key(|e| e.file_name());
    for entry in entries {
        let name = entry.file_name().to_string_lossy().into_owned();
        let small = name.to_lowercase();
        let Ok(kind) = entry.file_type() else {
            continue;
        };
        if kind.is_dir() && deep < SCRIPT_DEPTH {
            let within = format!("{within}{name}/");
            told_pictures(root, &entry.path(), &within, deep + 1, lua, all);
            continue;
        }
        let named = (small.ends_with(".bmp") || small.ends_with(".gif")) && lua.contains(&small);
        if !kind.is_file() || !named || all.len() == PICTURES {
            continue;
        }
        let bytes = contained(root, entry.path()).and_then(|path| read(&path));
        let Ok(picture) = bytes.and_then(|bytes| decode(&bytes)) else {
            continue;
        };
        let (w, h) = picture.dimensions();
        let weight = |p: &RgbaImage| p.width() as usize * p.height() as usize;
        if w.max(h) <= PICTURE_SIDE
            && all.values().map(weight).sum::<usize>() + weight(&picture) <= PICTURE_PIXELS
        {
            all.insert(engine::scripts::plain(&format!("{within}{name}")), picture);
        }
    }
}

/// The files `Events-X.txt` of a folder, if each X begins the name of one civ and of no other: "Ancient Empires 3500 BC" has
/// `Events-H.txt` for the Hittites and so on.
fn own_events(
    root: &Path,
    dir: &Path,
    folder: &str,
    save: &[u8],
) -> Result<Vec<AuthorSet>, String> {
    let mut found = Vec::new();
    let saved = tot_kit::parse_sav(save).map_err(|e| e.to_string())?;
    let world = engine::boot(&saved, 0);
    let mut entries: Vec<_> = fs::read_dir(dir)
        .map_err(|e| e.to_string())?
        .flatten()
        .collect();
    entries.sort_by_key(|e| e.file_name());
    for entry in entries {
        let name = entry.file_name().to_string_lossy().into_owned();
        let lower = name.to_ascii_lowercase();
        let Some(mark) = lower
            .strip_prefix("events")
            .and_then(|n| n.strip_suffix(".txt"))
            .map(|n| n.trim_matches(['-', '_', ' ']))
            .filter(|n| !n.is_empty())
        else {
            continue;
        };
        let named = |civ: &u8| world.civ_name(*civ).to_lowercase().starts_with(mark);
        let mut civs = (1..8).filter(|&c| world.civ_alive(c)).filter(named);
        let (Some(civ), None) = (civs.next(), civs.next()) else {
            return Ok(Vec::new());
        };
        if found.iter().any(|f: &AuthorSet| f.civ == Some(civ)) {
            return Ok(Vec::new());
        }
        let data = read(&contained(root, entry.path())?)?;
        found.push(AuthorSet {
            civ: Some(civ),
            level: "",
            events: sets::Read {
                source: Source {
                    relative: format!("{folder}/{name}"),
                    bytes: data.len(),
                    fingerprint: fingerprint(&data),
                    content: Some(edition::of_text(&data)),
                },
                it: sets::events_of(&data, true),
            },
            rules: None,
            name,
            by_lot: false,
        });
    }
    Ok(found)
}

/// The folder above a scenario file's own, when that has no `Rules.txt` and the one above has: the
/// Fall of Rome keeps a file for each civ in `SCN`, for its author's batch file to copy up.
///
/// This is ours. The original (static, `0x4611de..0x46120a`, `0x418b3c`, `0x463918`) looks beside the
/// file and then in `Original`, so it would play such a file by the ordinary Rules and without events.
fn lending_folder(root: &Path, folder: &Path) -> Result<Option<PathBuf>, String> {
    let above = folder
        .parent()
        .filter(|p| *p != root && p.starts_with(root));
    Ok(match above {
        Some(above)
            if child(folder, "Rules.txt")?.is_none() && child(above, "Rules.txt")?.is_some() =>
        {
            Some(above.to_path_buf())
        }
        _ => None,
    })
}

/// Scenario and classic save files of an installation, install-relative with
/// `/` separators, sorted, at most three folders deep and 400 entries. Files in
/// the root itself (a scenario needs its own folder), hidden entries and
/// symlinks that escape the install are skipped.
pub fn list_scenarios(home: &Path) -> Vec<String> {
    list_files(home, &[".scn", ".sav"], 400)
}

/// The further files that a scenario can begin from ([`sets::starts`]), by the same rules: a recorded game names the one
/// it began from.
pub fn list_starts(home: &Path) -> Vec<String> {
    list_files(home, &[".alt"], 2000)
}

/// The scenario file that a recorded game began from, where its folder is called otherwise here: the one of the same name
/// with the recorded edition's own mark, else any with that mark.
pub fn recorded_start(home: &Path, wanted: &str, edition: &edition::Edition) -> Option<String> {
    let mark = edition.scenario()?;
    let name = |path: &str| {
        let file = path.rsplit(['/', '\\']).next().unwrap_or(path);
        file.to_ascii_lowercase()
    };
    let mut files = list_files(home, &[".scn", ".sav", ".alt"], 2000);
    files.sort_by_key(|p| name(p) != name(wanted));
    let same = |p: &String| read(&home.join(p)).is_ok_and(|b| fingerprint(&b) == mark);
    files.into_iter().find(same)
}

/// The files with one of these endings, `most` of them, by the same rules.
fn list_files(home: &Path, endings: &[&str], most: usize) -> Vec<String> {
    let Ok(root) = home.canonicalize() else {
        return Vec::new();
    };
    let mut found = Vec::new();
    let mut queue = VecDeque::from([(root.clone(), 0usize)]);
    while let Some((dir, depth)) = queue.pop_front() {
        let Ok(entries) = fs::read_dir(&dir) else {
            continue;
        };
        let mut entries: Vec<_> = entries.flatten().collect();
        entries.sort_by_key(|e| e.file_name());
        for e in entries {
            let name = e.file_name().to_string_lossy().into_owned();
            if name.starts_with('.') {
                continue;
            }
            let Ok(path) = e.path().canonicalize() else {
                continue;
            };
            if !path.starts_with(&root) {
                continue;
            }
            if path.is_dir() {
                if depth < 3 {
                    queue.push_back((path, depth + 1));
                }
                continue;
            }
            let lower = name.to_ascii_lowercase();
            if endings.iter().any(|e| lower.ends_with(e)) && depth > 0 {
                if let Ok(rel) = e.path().strip_prefix(&root) {
                    found.push(rel.to_string_lossy().replace('\\', "/"));
                }
            }
            if found.len() >= most {
                found.sort_by_key(|p| p.to_ascii_lowercase());
                return found;
            }
        }
    }
    found.sort_by_key(|p| p.to_ascii_lowercase());
    found
}

#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FreecivSprite {
    pub sheet: String,
    pub rect: [u32; 4],
}

#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct FreecivManifest {
    version: u32,
    upstream: String,
    license: String,
    source: String,
    sprites: BTreeMap<String, FreecivSprite>,
}

impl Resources {
    pub fn load(home: &Path, profile: &str) -> Result<Self, String> {
        let mut all = Self::load_with_art_fallback(home, profile, None, None)?;
        // No part of the identity: games saved before these events were run must go on.
        if let Some(path) = all.profile_file(home, "Events.txt")? {
            all.kind_events = sets::events_of(&read(&path)?, false);
        }
        Ok(all)
    }

    /// A file of the profile's own folder.
    fn profile_file(&self, home: &Path, name: &str) -> Result<Option<PathBuf>, String> {
        let root = (home.canonicalize()).map_err(|e| format!("installation directory: {e}"))?;
        let mut folder = root.clone();
        for part in self.profile.split('/') {
            let Some(inner) = folder_in(&folder, part)? else {
                return Ok(None);
            };
            folder = contained(&root, inner)?;
        }
        child(&folder, name)?
            .map(|p| contained(&root, p))
            .transpose()
    }

    /// [`Resources::load`] with one more art folder searched between the
    /// profile and the root (a scenario's missing interface sheets come from
    /// `Original`, as for generated games). Rules and Civilopedia keep the
    /// profile-then-root order. `lender` ([`lending_folder`]) comes right after the profile for all.
    fn load_with_art_fallback(
        home: &Path,
        profile: &str,
        art_fallback: Option<&str>,
        lender: Option<&PathBuf>,
    ) -> Result<Self, String> {
        let root = home
            .canonicalize()
            .map_err(|e| format!("installation directory: {e}"))?;
        let profile = profile.replace('\\', "/");
        if profile.split('/').any(|p| {
            p.is_empty() || p == "." || p == ".." || p.contains(':') || p.contains(char::is_control)
        }) {
            return Err("profile must be a relative directory without . or .. components".into());
        }
        let mut folder = root.clone();
        for part in profile.split('/') {
            folder = contained(
                &root,
                folder_in(&folder, part)?
                    .ok_or_else(|| format!("profile directory missing: {profile}"))?,
            )?;
            if !folder.is_dir() {
                return Err("profile is not a directory".into());
            }
        }
        let fallback = match art_fallback {
            Some(name) => child(&root, name)?
                .map(|p| contained(&root, p))
                .transpose()?
                .filter(|p| p.is_dir() && *p != folder),
            None => None,
        };
        let select_in = |dirs: &[&PathBuf],
                         stem: &str,
                         extensions: &[&str]|
         -> Result<Option<PathBuf>, String> {
            for directory in dirs {
                for ext in extensions {
                    if let Some(path) = child(directory, &format!("{stem}{ext}"))? {
                        return contained(&root, path).map(Some);
                    }
                }
            }
            Ok(None)
        };
        let mut sounds = crate::sounds::SoundFiles::default();
        let mut music = crate::sounds::SoundFiles::music();
        {
            use crate::sounds::Place;
            let places = [
                (Place::Own, Some(&folder)),
                (Place::Lent, lender),
                (Place::Original, fallback.as_ref()),
                (Place::Installation, Some(&root)),
            ];
            for (place, folder) in places {
                if let Some(folder) = folder {
                    sounds.add(place, &root, folder);
                    if place != Place::Original {
                        music.add(place, &root, folder);
                    }
                }
            }
        }
        let art_dirs: Vec<&PathBuf> = [Some(&folder), lender, fallback.as_ref(), Some(&root)]
            .into_iter()
            .flatten()
            .collect();
        let select_art = |stem: &str, extensions: &[&str]| select_in(&art_dirs, stem, extensions);
        let text_dirs: Vec<&PathBuf> = [Some(&folder), lender, Some(&root)]
            .into_iter()
            .flatten()
            .collect();
        let select = |stem: &str, extensions: &[&str]| select_in(&text_dirs, stem, extensions);
        let mut sources = BTreeMap::new();
        let mut load = |key: &str, path: &Path| -> Result<Vec<u8>, String> {
            let bytes = read(path).map_err(|e| format!("{key}: {e}"))?;
            sources.insert(
                key.to_owned(),
                Source {
                    relative: path
                        .strip_prefix(&root)
                        .unwrap()
                        .to_string_lossy()
                        .replace('\\', "/"),
                    bytes: bytes.len(),
                    fingerprint: fingerprint(&bytes),
                    content: (key == "rules").then(|| edition::of_text(&bytes)),
                },
            );
            Ok(bytes)
        };
        let rules_path = select("rules", &[".txt"])?
            .ok_or("Rules.txt missing in profile and installation root")?;
        let rules_bytes = load("rules", &rules_path)?;
        // Original Rules text is byte-oriented; keep the existing decoder's
        // Latin-1-compatible policy rather than silently replacing characters.
        let mut rules = tot_kit::parse_rules(&tot_kit::latin1(&rules_bytes));
        let mut sheets = BTreeMap::new();
        let mut missing = Vec::new();
        for key in ART_NAMES {
            if let Some(path) = select_art(key, &[".bmp", ".gif"])? {
                let data = load(key, &path)?;
                let sheet = decode(&data).map_err(|e| format!("{key}: {e}"))?;
                sheets.insert(key.to_owned(), sheet);
            } else {
                missing.push(key.to_owned());
            }
        }
        for key in ["terrain1", "units", "cities"] {
            if !sheets.contains_key(key) {
                return Err(format!("required artwork missing: {key}"));
            }
        }
        let mut text_sources = BTreeMap::new();
        let mut load_text = |key: &str, path: PathBuf| {
            let bytes = read(&path).ok()?;
            text_sources.insert(
                key.to_string(),
                Source {
                    relative: path
                        .strip_prefix(&root)
                        .unwrap()
                        .to_string_lossy()
                        .replace('\\', "/"),
                    bytes: bytes.len(),
                    fingerprint: fingerprint(&bytes),
                    content: None,
                },
            );
            Some(bytes)
        };
        let pedia = select("describe", &[".txt"])?
            .and_then(|path| load_text("describe", path))
            .and_then(|bytes| tot_kit::Pedia::parse(&tot_kit::latin1(&bytes)).ok());
        let labels = select("labels", &[".txt"])?
            .and_then(|path| load_text("labels", path))
            .and_then(|bytes| tot_kit::Labels::parse(&tot_kit::latin1(&bytes)));
        // The lists for the names of new cities: this folder's, else those of the original game. Not part of an identity,
        // which older saves hold: a game that uses them keeps their mark (`Command::CityNames`).
        let original = child(&root, "Original")?
            .map(|p| contained(&root, p))
            .transpose()?;
        let city_dirs: Vec<&PathBuf> = [Some(&folder), lender, original.as_ref(), Some(&root)]
            .into_iter()
            .flatten()
            .filter(|p| p.is_dir())
            .collect();
        rules.city_lists = select_in(&city_dirs, "city", &[".txt"])?
            .and_then(|path| read(&path).ok())
            .map(|bytes| tot_kit::latin1(&bytes).into());
        let backdrops = select_art("tiles", &[".dll"])
            .ok()
            .flatten()
            .and_then(|path| read(&path).ok())
            .map(|bytes| backdrops::of(&bytes))
            .unwrap_or_default();
        Ok(Self {
            rules,
            sources,
            sheets,
            missing,
            profile,
            text_sources,
            scripts: None,
            parts: None,
            scripts_mark: None,
            known_by: None,
            isotrident: None,
            pedia,
            labels,
            map_names: Vec::new(),
            told_pictures: BTreeMap::new(),
            backdrops,
            sounds,
            music,
            music_scripts: None,
            kind_events: Default::default(),
            kept_identity: None,
        })
    }

    /// A separately installed redistributable art pack, with explicitly supplied
    /// gameplay rules. Freeciv rules and game code are never loaded here.
    pub fn load_isotrident(pack: &Path, rules_path: Option<&Path>) -> Result<Self, String> {
        let root = pack
            .canonicalize()
            .map_err(|e| format!("Isotrident pack: {e}"))?;
        let bytes = match rules_path {
            Some(path) => read(path)?,
            None => include_bytes!("../data/open-demo-rules.txt").to_vec(),
        };
        let rules = tot_kit::parse_rules(&tot_kit::latin1(&bytes));
        let mut sources = BTreeMap::from([(
            "rules".into(),
            Source {
                relative: "rules.txt".into(),
                bytes: bytes.len(),
                fingerprint: fingerprint(&bytes),
                content: None,
            },
        )]);
        let data = read(&contained(&root, root.join("atlas.json"))?)?;
        let manifest: FreecivManifest =
            serde_json::from_slice(&data).map_err(|e| format!("Isotrident manifest: {e}"))?;
        if manifest.version != 1
            || manifest.upstream != "Freeciv 3.2.7"
            || manifest.license != "GPL-2.0-or-later"
            || manifest.source.is_empty()
            || manifest.sprites.len() > 4096
        {
            return Err("unsupported Isotrident pack".into());
        }
        sources.insert(
            "atlas".into(),
            Source {
                relative: "atlas.json".into(),
                bytes: data.len(),
                fingerprint: fingerprint(&data),
                content: None,
            },
        );
        let mut sheets = BTreeMap::new();
        for sprite in manifest.sprites.values() {
            let path = Path::new(&sprite.sheet);
            if path.extension().and_then(|s| s.to_str()) != Some("png")
                || !path
                    .components()
                    .all(|c| matches!(c, std::path::Component::Normal(_)))
            {
                return Err("invalid Isotrident sheet path".into());
            }
            if !sheets.contains_key(&sprite.sheet) {
                if sheets.len() >= 16 {
                    return Err("too many Isotrident sheets".into());
                }
                let data = read(&contained(&root, root.join(path))?)?;
                sources.insert(
                    sprite.sheet.clone(),
                    Source {
                        relative: sprite.sheet.clone(),
                        bytes: data.len(),
                        fingerprint: fingerprint(&data),
                        content: None,
                    },
                );
                sheets.insert(
                    sprite.sheet.clone(),
                    decode_format(&data, ImageFormat::Png)?,
                );
            }
            let [x, y, w, h] = sprite.rect;
            let sheet = &sheets[&sprite.sheet];
            if w == 0
                || h == 0
                || w > 256
                || h > 256
                || x.checked_add(w).is_none_or(|n| n > sheet.width())
                || y.checked_add(h).is_none_or(|n| n > sheet.height())
            {
                return Err("Isotrident crop outside sheet".into());
            }
        }
        Ok(Self {
            rules,
            sources,
            sheets,
            missing: vec![],
            text_sources: BTreeMap::new(),
            scripts: None,
            parts: None,
            scripts_mark: None,
            known_by: None,
            profile: if rules_path.is_some() {
                "ToT rules + Isotrident"
            } else {
                "Open demo + Isotrident"
            }
            .into(),
            isotrident: Some(manifest.sprites),
            pedia: None,
            labels: None,
            map_names: Vec::new(),
            told_pictures: BTreeMap::new(),
            backdrops: Default::default(),
            sounds: Default::default(),
            music: Default::default(),
            music_scripts: None,
            kind_events: Default::default(),
            kept_identity: None,
        })
    }

    /// Experimental scenario entry (decision 0008, 2026-11-18): the scenario's
    /// folder is the profile (its Rules and art first, then the install root),
    /// plus the scenario bytes and the Events.txt beside it. Both join the
    /// resource identity, so a changed file never restores a checkpoint.
    pub fn load_scenario(home: &Path, relative: &str) -> Result<(Self, ScenarioFiles), String> {
        let (mut resources, files) = Self::load_scenario_inputs(home, relative, None, true)?;
        resources.take_family_of(home, &files)?;
        Ok((resources, files))
    }

    /// The Rules beside an older edition's scenario, with what today's have besides from Test of Time's own
    /// ([`tot_kit::old_save::modern_rules`]). Those join the resource identity.
    /// Answers with Test of Time's own.
    fn complete_old_rules(&mut self, root: &Path) -> Result<Option<tot_kit::Rules>, String> {
        let whole = |r: &tot_kit::Rules| r.section("IMPROVE").is_some_and(|s| s.rows.len() >= 68);
        let mut from = None;
        if let Some(path) = client_rules_path(root)? {
            let bytes = read(&path)?;
            let standard = tot_kit::parse_rules(&tot_kit::latin1(&bytes));
            self.rules = tot_kit::old_save::modern_rules(&self.rules, &standard);
            let relative = path.strip_prefix(root).unwrap_or(&path);
            self.sources.insert(
                "rules-completed-from".into(),
                Source {
                    relative: relative.to_string_lossy().replace('\\', "/"),
                    bytes: bytes.len(),
                    fingerprint: fingerprint(&bytes),
                    content: Some(edition::of_text(&bytes)),
                },
            );
            from = Some(standard);
        }
        if whole(&self.rules) {
            Ok(from)
        } else {
            Err("A scenario of an older edition needs the Rules of Test of Time: put its folder into that installation".into())
        }
    }

    /// Restore with the adapter's private copy of the selected file. The
    /// scenario folder still supplies the same checked dependencies. Without `lent` nothing comes
    /// from the folder above, as before that was done: older checkpoints are bound to those inputs. The pictures of the
    /// game's family are not taken here ([`Self::take_family`]), for the same reason.
    pub(crate) fn load_scenario_inputs(
        home: &Path,
        relative: &str,
        snapshot: Option<Vec<u8>>,
        lent: bool,
    ) -> Result<(Self, ScenarioFiles), String> {
        let relative = relative.replace('\\', "/");
        let (folder, file) = relative
            .rsplit_once('/')
            .ok_or("scenarios live in a folder of the installation")?;
        let root = home
            .canonicalize()
            .map_err(|e| format!("installation directory: {e}"))?;
        let lender = match contained(&root, root.join(folder)) {
            Ok(dir) if lent => lending_folder(&root, &dir)?,
            _ => None,
        };
        let mut resources =
            Self::load_with_art_fallback(home, folder, Some("Original"), lender.as_ref())?;
        let dir = contained(&root, root.join(folder))?;
        let within = |path: &Path| {
            let path = path.strip_prefix(&root).unwrap_or(path);
            path.to_string_lossy().replace('\\', "/")
        };
        let saved = snapshot.is_some();
        let bytes = match snapshot {
            Some(bytes) => bytes,
            None => {
                let path = contained(
                    &root,
                    child(&dir, file)?
                        .ok_or_else(|| format!("scenario file missing: {relative}"))?,
                )?;
                read(&path)?
            }
        };
        // A saved game has the converted file alone, which tells nothing of the one it was made from.
        let content = (!saved || tot_kit::old_save::old_number(&bytes).is_none())
            .then(|| fingerprint(&bytes));
        // An older edition's file is converted here, once: what a saved game keeps is the result, which says what it was.
        let bytes = tot_kit::old_save::modern_save(&bytes)
            .map_err(|e| format!("This file cannot be converted: {e}"))?
            .into_owned();
        resources.known_by = edition::known_by(&bytes);
        let old = tot_kit::old_save::old_number(&bytes).is_some();
        let mut standard = None;
        if old {
            standard = resources.complete_old_rules(&root)?;
            resources.modern_sheets(&root, &relative)?;
        }
        resources.sources.insert(
            "scenario".into(),
            Source {
                relative: relative.clone(),
                bytes: bytes.len(),
                fingerprint: fingerprint(&bytes),
                content,
            },
        );
        let mut events = sets::Events::default();
        let mut events_at = (child(&dir, "Events.txt")?, folder.to_string());
        if let (None, Some(lender)) = (&events_at.0, &lender) {
            events_at = (child(lender, "Events.txt")?, within(lender));
        }
        if let (Some(p), folder) = events_at {
            let data = read(&contained(&root, p)?)?;
            resources.sources.insert(
                "events".into(),
                Source {
                    relative: format!("{folder}/Events.txt"),
                    bytes: data.len(),
                    fingerprint: fingerprint(&data),
                    content: Some(edition::of_text(&data)),
                },
            );
            events = sets::events_of(&data, old);
        }
        let at_home = lender.as_ref().unwrap_or(&dir);
        let file = &*sets::start_name(file);
        let all_parts = sets::all_parts(at_home, file, standard.as_ref());
        let (mut sets, levels, stands) = if old {
            (own_events(&root, &dir, folder, &bytes)?, Vec::new(), false)
        } else {
            sets::before_the_game(&root, at_home, file)?
        };
        // A file that the author's program copies is chosen, not drawn.
        let one_only = old && sets.is_empty();
        if sets.is_empty() && !old && !stands {
            sets = sets::by_lot(&root, at_home)?;
        }
        let follow = !all_parts.is_empty();
        let not_done_yet = sets::not_done_yet(&dir, lender.as_ref(), file, one_only, follow);
        let about = tot_kit::parse_sav(&bytes).map_or(0, |sav| sav.player_civ);
        let mut lua = false;
        let mut found = engine::scripts::ScriptFiles::default();
        if let Some(lender) = &lender {
            scripts(&root, lender, "", SCRIPT_DEPTH, &mut found)?;
        }
        scripts(&root, &dir, "", 0, &mut found)?;
        let found = Some(found).filter(|f| f.has_entry());
        resources.scripts = found.as_ref().map(|f| (f.iter().count(), f.mark()));
        resources.scripts_mark = found.as_ref().map(edition::of_scripts);
        if let Some(files) = &found {
            let lua = files
                .iter()
                .filter(|(name, _)| name.to_lowercase().ends_with(".lua"));
            let lua: String = lua
                .map(|(_, bytes)| tot_kit::latin1(bytes).to_lowercase() + "\n")
                .collect();
            if lua.contains("onselectmusic") {
                resources.music_scripts = Some(files.clone().into());
            }
            if lua.contains("loadimage") || lua.contains("loadterrain") {
                told_pictures(&root, &dir, "", 0, &lua, &mut resources.told_pictures);
            }
        }
        for dir in std::iter::once(&dir).chain(&lender) {
            lua |= child(dir, "lua")?.is_some_and(|p| p.is_dir());
            lua |= fs::read_dir(dir).into_iter().flatten().flatten().any(|e| {
                let name = e.file_name().to_string_lossy().to_ascii_lowercase();
                name.ends_with(".lua")
            });
        }
        resources.profile = format!("{SCENARIO_PROFILE}{relative}");
        let mut files = ScenarioFiles {
            all_maps: false,
            path: relative,
            bytes,
            events,
            lua,
            lent_by: lender.as_deref().map(within),
            sets,
            levels,
            level: 0,
            before: None,
            all_parts,
            parts: None,
            about,
            not_done_yet,
            scripts: found,
            totpp_rules: true,
            difficulty: None,
            barbarians: None,
            woman: None,
            leader: None,
            only: None,
        };
        resources.look_for_parts(&mut files);
        Ok((resources, files))
    }

    /// Stable versioned Rules/art identity for human checkpoints. This is an
    /// accidental-change detector, not a cryptographic authenticity signature.
    pub fn identity(&self) -> String {
        if let Some(kept) = &self.kept_identity {
            return kept.clone();
        }
        let mut text = format!(
            "totengine-resources 1\nprofile {}\n",
            self.profile.to_ascii_lowercase()
        );
        for (key, source) in &self.sources {
            text.push_str(&format!(
                "{key} {} {} {:016x}\n",
                source.relative.to_ascii_lowercase(),
                source.bytes,
                source.fingerprint
            ));
        }
        text
    }

    /// Dependency identity for format-3 experimental scenario checkpoints.
    /// Uses only the owned bytes captured at load; it never rereads the install.
    pub fn scenario_identity(&self) -> String {
        let mut text = format!("totengine-scenario-dependencies 1\n{}", self.identity());
        for key in ["describe", "labels"] {
            match self.text_sources.get(key) {
                Some(source) => text.push_str(&format!(
                    "text-{key} {} {} {:016x}\n",
                    source.relative.to_ascii_lowercase(),
                    source.bytes,
                    source.fingerprint,
                )),
                None => text.push_str(&format!("text-{key} absent\n")),
            }
        }
        if let Some((files, mark)) = self.scripts {
            text.push_str(&format!("scripts {files} {mark:016x}\n"));
        }
        if let Some((parts, mark)) = self.parts {
            text.push_str(&format!("parts {parts} {mark:016x}\n"));
        }
        text
    }

    /// For a saved game that began before scripts were run: it goes on without them.
    pub(crate) fn leave_scripts(&mut self, files: &mut ScenarioFiles) {
        (self.scripts, self.music_scripts) = (None, None);
        files.scripts = None;
    }

    /// Whether the file `key` was read from lies in the folder of `scenario`.
    fn beside(&self, key: &str, scenario: &str) -> bool {
        let folder = scenario.rsplit_once('/').map_or("", |(folder, _)| folder);
        self.sources.get(key).is_some_and(|s| {
            let at = s.relative.get(..folder.len());
            at.is_some_and(|at| at.eq_ignore_ascii_case(folder))
        })
    }

    /// The sheets beside an older edition's scenario, with their cells where Test of Time has them.
    fn modern_sheets(&mut self, root: &Path, scenario: &str) -> Result<(), String> {
        let original = child(root, "Original")?
            .map(|p| contained(root, p))
            .transpose()?;
        for key in ART_NAMES {
            if !self.beside(key, scenario) {
                continue;
            }
            let mut today = None;
            if matches!(key, "icons" | "city" | "dialog") {
                for (folder, end) in original
                    .iter()
                    .map(PathBuf::as_path)
                    .chain([root])
                    .flat_map(|f| [(f, ".bmp"), (f, ".gif")])
                {
                    if let Some(path) = child(folder, &format!("{key}{end}"))? {
                        today = Some(decode(&read(&contained(root, path)?)?)?);
                        break;
                    }
                }
            }
            if let Some(sheet) = self.sheets.get_mut(key) {
                *sheet = old_sheets::modern(key, sheet, today.as_ref());
            }
        }
        Ok(())
    }

    /// What an older edition's scenario does not bring itself, so that Test of Time's own stands in for it.
    pub(crate) fn borrowed(&self, scenario: &str) -> Option<String> {
        let names = [
            ("rules", "its Rules"),
            ("units", "unit pictures"),
            ("cities", "city pictures"),
            ("terrain1", "terrain pictures"),
            ("terrain2", "coast, road and river pictures"),
        ];
        let absent = names
            .into_iter()
            .filter(|(key, _)| !self.beside(key, scenario));
        let absent: Vec<&str> = absent.map(|(_, name)| name).collect();
        let events = if self.sources.contains_key("events") {
            ""
        } else {
            " It has no Events.txt."
        };
        match absent.is_empty() {
            true => events.trim().strip_suffix('.').map(str::to_owned),
            false => Some(format!(
                "Not beside this scenario, so Test of Time's own stand in: {}.{events}",
                absent.join(", ")
            )),
        }
        .map(|line| line.trim_end_matches('.').to_owned())
    }

    pub(crate) fn describe_source(&self) -> Option<&str> {
        self.text_sources
            .get("describe")
            .map(|source| source.relative.as_str())
    }

    pub fn crop(&self, sheet: &str, rect: Rect, mask: Mask) -> Result<RgbaImage, String> {
        crop(
            self.sheets
                .get(sheet)
                .ok_or_else(|| format!("artwork unavailable: {sheet}"))?,
            rect,
            mask,
        )
    }
}

/// BMP or first GIF frame, bounded before pixel allocation. Other formats are
/// rejected even if renamed to match the resource allowlist.
pub fn decode(bytes: &[u8]) -> Result<RgbaImage, String> {
    if bytes.len() as u64 > MAX_FILE {
        return Err("image exceeds 16 MiB".into());
    }
    let format = image::guess_format(bytes).map_err(|e| e.to_string())?;
    if !matches!(format, ImageFormat::Bmp | ImageFormat::Gif) {
        return Err("only BMP/GIF sheets are supported".into());
    }
    decode_format(bytes, format)
}

fn decode_format(bytes: &[u8], format: ImageFormat) -> Result<RgbaImage, String> {
    let mut reader = ImageReader::with_format(Cursor::new(bytes), format);
    let mut limits = Limits::default();
    limits.max_image_width = Some(4096);
    limits.max_image_height = Some(4096);
    limits.max_alloc = Some(128 * 1024 * 1024);
    reader.limits(limits);
    reader
        .decode()
        .map(|img| img.into_rgba8())
        .map_err(|e| format!("unsupported or damaged artwork: {e}"))
}

#[derive(Debug, Clone, Copy)]
pub struct Rect {
    pub x: u32,
    pub y: u32,
    pub w: u32,
    pub h: u32,
}

/// What a cropped picture leaves out.
#[derive(Debug, Clone, Copy, Default)]
pub struct Mask {
    /// Only the isometric diamond inside the rectangle is kept.
    pub diamond: bool,
    /// The original's rule for a picture it draws with a transparent colour (#878): the colour of the
    /// rectangle's top left pixel, and magenta, wherever they stand, compared in 15-bit colour.
    /// `rect` must therefore start where the original's cut does.
    pub keyed: bool,
    /// The unit loader's purple is left out too.
    pub unit: bool,
}

/// One picture of a sheet. An unkeyed picture only loses pure magenta.
/// Owner recoloring and a complete native atlas are separate implementation.
pub fn crop(sheet: &RgbaImage, r: Rect, mask: Mask) -> Result<RgbaImage, String> {
    if r.w == 0
        || r.h == 0
        || r.x.checked_add(r.w).is_none_or(|v| v > sheet.width())
        || r.y.checked_add(r.h).is_none_or(|v| v > sheet.height())
    {
        return Err("sprite rectangle lies outside its sheet".into());
    }
    let mut image = image::imageops::crop_imm(sheet, r.x, r.y, r.w, r.h).to_image();
    let hidden = mask.keyed.then(|| {
        let colours: Vec<u16> = image
            .pixels()
            .map(|p| engine::palette::rgb555(p[0], p[1], p[2]))
            .collect();
        // 7 is what the original's loaders pass: the key is the first pixel.
        engine::palette::hidden_pixels(&colours, 7, mask.unit)
    });
    for (i, (x, y, pixel)) in image.enumerate_pixels_mut().enumerate() {
        let outside = mask.diamond
            && ((2.0 * f64::from(x) + 1.0 - f64::from(r.w)) / f64::from(r.w)).abs()
                + ((2.0 * f64::from(y) + 1.0 - f64::from(r.h)) / f64::from(r.h)).abs()
                > 1.0;
        let left_out = match &hidden {
            Some(hidden) => hidden[i],
            None => pixel.0[..3] == [255, 0, 255],
        };
        if outside || left_out {
            pixel[3] = 0;
        }
    }
    Ok(image)
}

#[cfg(test)]
mod tests;
