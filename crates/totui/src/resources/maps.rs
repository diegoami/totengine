//! What a game on several maps ([`engine::several_maps`]) draws and calls its maps.
//!
//! The original keeps two folders, the scenario's and that of its family: `Original`, `SciFi` or `Fantasy`, by the byte
//! 982 of the file (static, `0x460eab`, `0x4191ab`; the byte is `0x607782`). A picture that is not beside the scenario
//! is the family's. Map `m` has the sheets `Terrain` 2m + 1 and 2m + 2 (static, `0x43abc1`) and the table `@TERRAIN` m.
//!
//! A game on the first map alone still takes `Original`'s pictures for all families; that is ours, and older.

use super::*;

impl Resources {
    /// Makes ready for all maps, if the scenario's scripts need them.
    pub fn for_scripts(&mut self, home: &Path, files: &mut ScenarioFiles) -> Result<(), String> {
        if files.scripts_need_all_maps() {
            self.on_all_maps_of(home, files)?;
        }
        Ok(())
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

    /// What a game on all `maps` of the scenario `path` needs besides: the family's sheets where it has none of its own,
    /// each map's terrain pictures and the maps' names. The sheets join the resource identity.
    pub fn on_all_maps(
        &mut self,
        home: &Path,
        path: &str,
        family: u8,
        maps: usize,
    ) -> Result<(), String> {
        let root = (home.canonicalize()).map_err(|e| format!("installation directory: {e}"))?;
        let family = match family {
            1 => "SciFi",
            2 => "Fantasy",
            _ => "Original",
        };
        let family = child(&root, family)?
            .map(|p| contained(&root, p))
            .transpose()?;
        let folder = path.rsplit_once('/').map_or("", |(folder, _)| folder);
        let own = contained(&root, root.join(folder))?;
        let find = |folder: Option<&PathBuf>, names: &[String]| -> Result<_, String> {
            for name in names {
                let found = folder.map(|f| child(f, name)).transpose()?.flatten();
                if let Some(found) = found {
                    return contained(&root, found).map(Some);
                }
            }
            Ok(None)
        };
        let files = |stem: &str| [format!("{stem}.bmp"), format!("{stem}.gif")];
        // Beside the scenario, or in the folder above that lends to it, they stay.
        let ordinary = |s: &Source| {
            let folder = s.relative.rsplit_once('/').map_or("", |(folder, _)| folder);
            folder.is_empty() || folder.eq_ignore_ascii_case("Original")
        };
        let kept: Vec<&str> = (ART_NAMES.into_iter())
            .filter(|key| self.sources.get(*key).is_some_and(|s| !ordinary(s)))
            .collect();
        let mut take = |key: String, path: PathBuf| -> Result<(), String> {
            let bytes = read(&path).map_err(|e| format!("{key}: {e}"))?;
            let sheet = decode(&bytes).map_err(|e| format!("{key}: {e}"))?;
            let relative = path.strip_prefix(&root).unwrap_or(&path);
            let source = Source {
                relative: relative.to_string_lossy().replace('\\', "/"),
                bytes: bytes.len(),
                fingerprint: fingerprint(&bytes),
            };
            self.missing.retain(|m| *m != key);
            self.sources.insert(key.clone(), source);
            self.sheets.insert(key, sheet);
            Ok(())
        };
        for key in ART_NAMES.into_iter().filter(|key| !kept.contains(key)) {
            if let Some(path) = find(family.as_ref(), &files(key))? {
                take(key.into(), path)?;
            }
        }
        for sheet in 3..=2 * maps {
            let key = format!("terrain{sheet}");
            let path = match find(Some(&own), &files(&key))? {
                Some(path) => Some(path),
                None => find(family.as_ref(), &files(&key))?,
            };
            if let Some(path) = path {
                take(key, path)?;
            }
        }
        // `@TRANSPORTOPTIONS` lists the maps in their order; `Rules.txt` of the fantasy game has the same names in a note.
        let mut names = Vec::new();
        for folder in [Some(&own), family.as_ref()] {
            let Some(path) = find(folder, &["Game.txt".into()])? else {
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
            scripts: self.scripts,
        }
    }
}
