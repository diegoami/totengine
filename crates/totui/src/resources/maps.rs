//! What a game on several maps ([`engine::several_maps`]) draws and calls its maps.
//!
//! The original keeps two folders, the scenario's and that of its family: `Original`, `SciFi` or `Fantasy`, by the byte
//! 982 of the file (static, `0x460eab`, `0x4191ab`; the byte is `0x607782`). A picture that is not beside the scenario
//! is the family's. Map `m` has the sheets `Terrain` 2m + 1 and 2m + 2 (static, `0x43abc1`) and the table `@TERRAIN` m.
//!
//! Builds before 2026-12-28 took `Original`'s pictures for all families. Their saves keep that identity
//! ([`Resources::load_scenario_inputs`]) and get the family's pictures all the same.

use super::*;
use engine::kinds::Kind;

/// The folder of a game's family, by the byte of the file.
fn family_folder(root: &Path, family: u8) -> Result<Option<PathBuf>, String> {
    let name = match family {
        1 => "SciFi",
        2 => "Fantasy",
        _ => "Original",
    };
    child(root, name)?.map(|p| contained(root, p)).transpose()
}

/// The first of these files that the folder has.
fn find(
    root: &Path,
    folder: Option<&PathBuf>,
    names: &[String],
) -> Result<Option<PathBuf>, String> {
    for name in names {
        let found = folder.map(|f| child(f, name)).transpose()?.flatten();
        if let Some(found) = found {
            return contained(root, found).map(Some);
        }
    }
    Ok(None)
}

fn picture(root: &Path, folder: Option<&PathBuf>, stem: &str) -> Result<Option<PathBuf>, String> {
    find(
        root,
        folder,
        &[format!("{stem}.bmp"), format!("{stem}.gif")],
    )
}

/// The family of a scenario or save, 0 for the ordinary game.
pub(super) fn family_of(bytes: &[u8]) -> u8 {
    let family = bytes.get(982).filter(|_| bytes.starts_with(b"CIVILIZE"));
    family.copied().unwrap_or(0)
}

/// The kinds of new game that an installation has: the original's own menu leaves out those without Rules too (`0x419735`).
/// The ordinary game is always there, for the open demo as well.
pub fn kinds(home: &Path) -> Vec<Kind> {
    let has = |kind: &Kind| -> Option<()> {
        let root = home.canonicalize().ok()?;
        let folder = contained(&root, folder_in(&root, kind.folder()).ok()??).ok()?;
        let rules = contained(&root, child(&folder, "Rules.txt").ok()??).ok()?;
        let rules = tot_kit::parse_rules(&tot_kit::latin1(&read(&rules).ok()?));
        kind.check(&rules).ok()
    };
    let others = Kind::ALL.into_iter().skip(1);
    let there = !home.as_os_str().is_empty();
    std::iter::once(Kind::Original)
        .chain(others.filter(|k| there && has(k).is_some()))
        .collect()
}

impl Resources {
    /// The files of a new game of this kind: those of its folder, the pictures that it lacks from `Original`'s, the events,
    /// and what each of its maps looks like. Only `Events.txt` is run, as by the original: a patched installation may have
    /// Lua files there.
    pub fn load_kind(home: &Path, kind: Kind) -> Result<Self, String> {
        if kind == Kind::Original {
            return Self::load(home, kind.folder());
        }
        let mut all = Self::load_with_art_fallback(home, kind.folder(), Some("Original"), None)?;
        kind.check(&all.rules)?;
        let root = (home.canonicalize()).map_err(|e| format!("installation directory: {e}"))?;
        let folder =
            folder_in(&root, kind.folder())?.ok_or("the folder of this kind is missing")?;
        let folder = contained(&root, folder)?;
        if let Some(path) = child(&folder, "Events.txt")? {
            let path = contained(&root, path)?;
            let data = read(&path)?;
            let relative = path.strip_prefix(&root).unwrap_or(&path);
            all.sources.insert(
                "events".into(),
                Source {
                    relative: relative.to_string_lossy().replace('\\', "/"),
                    bytes: data.len(),
                    fingerprint: fingerprint(&data),
                    content: Some(edition::of_text(&data)),
                },
            );
            all.kind_events = sets::events_of(&data, false);
        }
        let within = folder.strip_prefix(&root).unwrap_or(&folder);
        let path = format!("{}/new", within.to_string_lossy());
        let maps = engine::further_maps::recipes(&all.rules).len() + 1;
        all.on_all_maps(home, &path, kind.family(), maps)?;
        Ok(all)
    }

    /// The events of a new game of this kind.
    pub fn kind_events(&self) -> Option<engine::events::EventEngine> {
        let file = self.kind_events.first.clone()?;
        let events = engine::events::EventEngine::new(file)
            .with_apart(self.kind_events.apart.clone())
            .with_original(self.kind_events.original.clone());
        Some(events)
    }

    /// Makes ready for all maps, if the scenario's scripts need them.
    pub fn for_scripts(&mut self, home: &Path, files: &mut ScenarioFiles) -> Result<(), String> {
        if files.scripts_need_all_maps() {
            self.on_all_maps_of(home, files)?;
        }
        Ok(())
    }

    fn take(&mut self, root: &Path, key: &str, path: &Path) -> Result<(), String> {
        let bytes = read(path).map_err(|e| format!("{key}: {e}"))?;
        let sheet = decode(&bytes).map_err(|e| format!("{key}: {e}"))?;
        let relative = path.strip_prefix(root).unwrap_or(path);
        let source = Source {
            relative: relative.to_string_lossy().replace('\\', "/"),
            bytes: bytes.len(),
            fingerprint: fingerprint(&bytes),
            content: None,
        };
        self.missing.retain(|m| m != key);
        self.sources.insert(key.into(), source);
        self.sheets.insert(key.into(), sheet);
        Ok(())
    }

    /// The pictures of the game's family instead of the ordinary game's, where the scenario has none of its own; whether
    /// there were any. They join the resource identity.
    pub(crate) fn take_family(&mut self, home: &Path, family: u8) -> Result<bool, String> {
        if family == 0 {
            return Ok(false);
        }
        let root = (home.canonicalize()).map_err(|e| format!("installation directory: {e}"))?;
        let folder = family_folder(&root, family)?;
        if let Some(folder) = &folder {
            (self.sounds).add(crate::sounds::Place::Family, &root, folder);
        }
        let mut taken = false;
        for key in ART_NAMES {
            // Beside the scenario, or in the folder above that lends to it, they stay.
            let kept = self.sources.get(key).is_some_and(|s| {
                let folder = s.relative.rsplit_once('/').map_or("", |(folder, _)| folder);
                !folder.is_empty() && !folder.eq_ignore_ascii_case("Original")
            });
            if let Some(path) = picture(&root, folder.as_ref(), key)?.filter(|_| !kept) {
                self.take(&root, key, &path)?;
                taken = true;
            }
        }
        Ok(taken)
    }

    /// [`Self::take_family`] of a loaded scenario.
    pub(crate) fn take_family_of(
        &mut self,
        home: &Path,
        files: &ScenarioFiles,
    ) -> Result<bool, String> {
        self.take_family(home, family_of(&files.bytes))
    }

    /// [`Resources::on_all_maps`] of a loaded scenario.
    pub(crate) fn on_all_maps_of(
        &mut self,
        home: &Path,
        files: &mut ScenarioFiles,
    ) -> Result<(), String> {
        let sav = tot_kit::parse_sav(&files.bytes).map_err(|e| e.to_string())?;
        files.all_maps = true;
        self.on_all_maps(home, &files.path, sav.game_mode, sav.maps.len())
    }

    /// What a game on all `maps` of the scenario `path` needs besides: its family's sheets ([`Self::take_family`]),
    /// each map's terrain pictures and the maps' names. The sheets join the resource identity.
    pub fn on_all_maps(
        &mut self,
        home: &Path,
        path: &str,
        family: u8,
        maps: usize,
    ) -> Result<(), String> {
        self.take_family(home, family)?;
        let root = (home.canonicalize()).map_err(|e| format!("installation directory: {e}"))?;
        let family = family_folder(&root, family)?;
        let folder = path.rsplit_once('/').map_or("", |(folder, _)| folder);
        let own = contained(&root, root.join(folder))?;
        for sheet in 3..=2 * maps {
            let key = format!("terrain{sheet}");
            let path = match picture(&root, Some(&own), &key)? {
                Some(path) => Some(path),
                None => picture(&root, family.as_ref(), &key)?,
            };
            if let Some(path) = path {
                self.take(&root, &key, &path)?;
            }
        }
        // `@TRANSPORTOPTIONS` lists the maps in their order; `Rules.txt` of the fantasy game has the same names in a note.
        let mut names = Vec::new();
        for folder in [Some(&own), family.as_ref()] {
            let Some(path) = find(&root, folder, &["Game.txt".into()])? else {
                continue;
            };
            let text = tot_kit::latin1(&read(&path)?);
            let mut lines = text.lines().map(str::trim);
            if lines.any(|l| l.eq_ignore_ascii_case("@TRANSPORTOPTIONS")) {
                names = (lines.take_while(|l| !l.is_empty() && !l.starts_with('@')))
                    .map(String::from)
                    .collect();
                break;
            }
        }
        // The ordinary game's file has only "World", "map 1" and so on.
        let named = |n: &String| *n != "World" && !n.starts_with("map ");
        self.map_names = (0..maps)
            .map(|m| (names.get(m).cloned().filter(named)).unwrap_or(format!("Map {}", m + 1)))
            .collect();
        Ok(())
    }

    /// These resources as map `map` has them: its terrain pictures and its table of terrains stand where the first
    /// map's do. A map without its own has the first one's (ours; no installed scenario lacks them).
    pub(crate) fn for_map(&self, map: usize) -> Resources {
        let mut sheets = self.sheets.clone();
        for nth in 1..=2 {
            if let Some(own) = self.sheets.get(&format!("terrain{}", 2 * map + nth)) {
                sheets.insert(format!("terrain{nth}"), own.clone());
            }
        }
        let mut rules = self.rules.clone();
        let own = rules.section(&format!("TERRAIN{map}")).cloned();
        if let (Some(own), Some(first)) = (own, rules.sections.get_mut("TERRAIN")) {
            *first = own;
        }
        Resources {
            rules,
            sources: self.sources.clone(),
            sheets,
            missing: self.missing.clone(),
            profile: self.profile.clone(),
            text_sources: BTreeMap::new(),
            isotrident: None,
            pedia: None,
            labels: None,
            map_names: Vec::new(),
            kind_events: Default::default(),
            kept_identity: None,
            told_pictures: self.told_pictures.clone(),
            backdrops: self.backdrops.clone(),
            sounds: Default::default(),
            music: Default::default(),
            music_scripts: None,
            scripts: self.scripts,
            parts: self.parts,
            scripts_mark: self.scripts_mark,
            known_by: self.known_by,
        }
    }
}
