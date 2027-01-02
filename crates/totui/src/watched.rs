//! A scenario with nobody in any seat, as both clients open it: the same files, seat and events, so that the examples
//! `arena` and `watch_scenario` play the very game that a client shows for the same file, bots and seed.

use crate::resources::{Resources, ScenarioFiles};
use engine::character::Sheet;
use engine::human::{HumanSession, ScenarioInput};
use engine::lineup::LineUp;
use engine::scenario::{Preflight, ScenarioCiv};
use std::path::{Path, PathBuf};
use tot_kit::SaveFile;

/// Which of a scenario's civs is chosen before anybody chooses: the one the file marks as a person's, else the first.
pub(crate) fn first_seat(civs: &[ScenarioCiv]) -> usize {
    civs.iter().position(|c| c.human_in_file).unwrap_or(0)
}

/// Whether the scenario's objectives make anybody win or lose at its end. A file can lack them, or count them and leave
/// every threshold at 0, or set thresholds and mark no city; then only the score is left.
pub fn can_be_won(sav: &SaveFile) -> bool {
    // As the count itself asks for them (`engine::victory::objective_score`).
    let asked = sav.ai_state.scenario_flags.unwrap_or(0) & 2 != 0;
    let set = |o: tot_kit::ScenarioObjectives| {
        let least = [o.decisive_victory, o.marginal_victory];
        let most = [o.marginal_defeat, o.decisive_defeat];
        least.iter().chain(&most).any(|&t| t != 0)
    };
    // An objective is a city so marked, an ordinary or a major one, or by an option each wonder.
    let marked =
        |raw: &[u8]| u32::from_le_bytes([raw[6], raw[7], raw[8], raw[9]]) & 0x1400_0000 != 0;
    let any = sav.ai_state.scenario_flags.unwrap_or(0) & 4 != 0
        || sav.cities.iter().any(|c| marked(&c.raw));
    asked && any && sav.objectives.is_some_and(set)
}

fn preflight(resources: &Resources, files: &ScenarioFiles) -> Result<Preflight, String> {
    let (events, lua) = (files.events_of_a_new_game(), files.lua);
    let unread = files.events.unreadable;
    let all_maps = files.all_maps;
    let mut preflight = engine::scenario::preflight_on(
        &files.bytes,
        &resources.rules,
        events,
        unread,
        lua,
        all_maps,
    )?;
    preflight.gaps.splice(0..0, files.not_done_yet.clone());
    Ok(preflight)
}

/// The game nobody plays, seen from `viewer`'s side.
pub(crate) fn session(
    resources: &Resources,
    files: &ScenarioFiles,
    viewer: u8,
    lineup: LineUp,
    sheet: Option<Sheet>,
    seed: u64,
) -> Result<HumanSession, String> {
    let input = ScenarioInput {
        path: &files.path,
        snapshot: &files.bytes,
        rules: resources.rules.clone(),
        events: files.event_engine(),
    };
    let but = files.unwanted();
    let start = (but, files.start());
    HumanSession::watch_scenario_begun(input, viewer, lineup, sheet, seed, start)
}

/// A scenario of an installation, ready to be watched many times.
pub struct Watched {
    root: PathBuf,
    resources: Resources,
    files: ScenarioFiles,
    /// The file as decoded, after the conversion of an older one.
    pub saved: SaveFile,
    /// The seat a client chooses when it opens the file; an older scenario's events can go by it.
    pub viewer: u8,
}

impl Watched {
    /// `path` is the file's, inside the installation `home`.
    pub fn load(home: &Path, path: &Path) -> Result<Self, String> {
        let real = |p: &Path| {
            p.canonicalize()
                .map_err(|e| format!("{}: {e}", p.display()))
        };
        let (root, file) = (real(home)?, real(path)?);
        let inside = file.strip_prefix(&root).map_err(|_| {
            let (file, root) = (file.display(), root.display());
            format!("{file} is not in the installation {root} (CIVTOT_HOME)")
        })?;
        let relative = inside.to_string_lossy().replace('\\', "/");
        let (mut resources, mut files) = Resources::load_scenario(&root, &relative)?;
        let saved = tot_kit::parse_sav(&files.bytes).map_err(|e| e.to_string())?;
        resources.use_events_of(&mut files, saved.player_civ);
        resources.for_scripts(&root, &mut files)?;
        let preflight = match preflight(&resources, &files) {
            // Nobody begins on the first map: there is no game without the others.
            Err(_) if !files.all_maps && engine::scenario::has_all_maps(&saved) => {
                resources.on_all_maps_of(&root, &mut files)?;
                preflight(&resources, &files)?
            }
            known => known?,
        };
        let seat = preflight.civs.get(first_seat(&preflight.civs));
        let viewer = seat.ok_or("no civilization has units or cities")?.civ;
        resources.use_events_of(&mut files, viewer);
        Ok(Self {
            root,
            resources,
            files,
            saved,
            viewer,
        })
    }

    pub fn resources(&self) -> &Resources {
        &self.resources
    }

    /// Games from here on follow the rules the scenario asks ToTPP for, as they do unless told, or not.
    pub fn follow_totpp(&mut self, follow: bool) {
        self.files.totpp_rules = follow;
    }

    /// Games from here on are played at these levels, where one is named, in place of the file's.
    pub fn at_levels(&mut self, difficulty: Option<u8>, barbarians: Option<u8>) {
        (self.files.difficulty, self.files.barbarians) = (difficulty, barbarians);
    }

    /// Games from here on are played on all maps of the file, as the clients play it unless told.
    pub fn play_all_maps(&mut self) -> Result<(), String> {
        let maps = engine::scenario::has_all_maps(&self.saved);
        if maps && !self.files.all_maps {
            self.resources.on_all_maps_of(&self.root, &mut self.files)?;
        }
        Ok(())
    }

    /// The scenario file, converted if it was an older one.
    pub fn bytes(&self) -> &[u8] {
        &self.files.bytes
    }

    pub fn events(&self) -> Option<&tot_kit::EventFile> {
        self.files.events_of_a_new_game()
    }

    /// A watched game takes in all maps of the file.
    pub fn on_all_maps(&self) -> bool {
        self.files.all_maps
    }

    pub fn preflight(&self) -> Result<Preflight, String> {
        preflight(&self.resources, &self.files)
    }

    /// The folder above, if the Rules, events and pictures are its.
    pub fn lent_by(&self) -> Option<&str> {
        self.files.lent_by.as_deref()
    }

    pub fn session(
        &self,
        lineup: LineUp,
        sheet: Option<Sheet>,
        seed: u64,
    ) -> Result<HumanSession, String> {
        if self.files.lot_said().is_none() {
            let (resources, files) = (&self.resources, &self.files);
            return session(resources, files, self.viewer, lineup, sheet, seed);
        }
        // Each game draws its own events; many games may be under way at once.
        let mut own = Self::load(&self.root, &self.root.join(&self.files.path))?;
        own.files.totpp_rules = self.files.totpp_rules;
        (own.files.difficulty, own.files.barbarians) =
            (self.files.difficulty, self.files.barbarians);
        if self.files.all_maps {
            own.play_all_maps()?;
        }
        own.resources.draw_events(&mut own.files, seed, None);
        session(&own.resources, &own.files, own.viewer, lineup, sheet, seed)
    }
}

/// The scenario a tool's first word names, in the installation of `CIVTOT_HOME`, and the sheet of characters its last
/// one may name.
pub fn from_words(path: &str, sheet: Option<&String>) -> Result<(Watched, Option<Sheet>), String> {
    let home = std::env::var("CIVTOT_HOME").map_err(|_| "set CIVTOT_HOME to the installation")?;
    let sheet = match sheet {
        None => None,
        Some(path) => {
            let text = std::fs::read_to_string(path).map_err(|e| format!("{path}: {e}"))?;
            Some(Sheet::parse(&text).map_err(|e| format!("{path}: {e}"))?)
        }
    };
    Ok((Watched::load(Path::new(&home), Path::new(path))?, sheet))
}
