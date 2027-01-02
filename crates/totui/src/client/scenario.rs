//! Experimental scenario entry in both clients (decision 0008, 2026-11-18).
//!
//! **Open scenario (experimental)** lists the installation's scenario and
//! classic save files, shows a preflight with every gap the engine knows
//! about, and only then starts. The preflight is the point: nothing here is
//! presented as faithful scenario play (`docs/scenario-entry-contract.md`
//! remains the faithful target).
use super::*;
use crate::resources::dates;
use crate::resources::original::{retain_selectable_saves, OriginalCapture};
use engine::city_look::CityStyles;
use engine::scenario::Preflight;

/// Scenario list rows per page.
pub(super) const SCENARIO_ROWS: usize = 11;
const ROW_Y: f64 = 172.;
const ROW_STEP: f64 = 34.;

/// What the preflight needs to start the game it describes.
#[derive(Clone)]
pub(super) struct ScenarioChoice {
    pub path: String,
    known_by: Option<u64>,
    identity: String,
    lua: bool,
    pub preflight: Preflight,
    /// The Events file that the author made for each of `preflight.civs`, if there are such, at each level.
    pub events: Vec<Vec<Option<String>>>,
    /// The levels the author made files for, and the one chosen.
    pub levels: Vec<&'static str>,
    pub level: usize,
    /// What a person may take otherwise than the author ([`levels`]).
    pub difficulty: levels::Level,
    pub barbarians: levels::Level,
    /// The person has chosen the difficulty. Before that it is the one on which the partner of this side was measured, or the
    /// author's.
    pub level_by_hand: bool,
    pub leader: leader::Leader,
    /// How many files a new game may begin from and how many files of events it may have, by lot; and which the person has
    /// chosen instead.
    pub starts: usize,
    pub start: Option<usize>,
    pub lots: usize,
    pub lot: Option<usize>,
    /// The game is played on all maps of the file ([`engine::several_maps`]). A scenario
    /// whose scripts reach over them is.
    pub all_maps: bool,
    /// How many maps a game of this file can be played on; 1 where only the first is offered.
    pub maps: usize,
    /// Index into `preflight.civs`.
    pub civ: usize,
    /// The side of the command line where none is named: the file's or its author's, whoever knows another.
    pub usual: usize,
    pub policy: AiPolicy,
    /// The seats of `preflight.civs` against which the original's AI can play this file.
    pub original: Vec<bool>,
    /// Why not, for each seat of a scenario against which it cannot.
    pub refused: Vec<Option<String>>,
    /// Whom the person wants to play against where there is a choice; `policy` follows it ([`ScenarioChoice::settle`]).
    pub wants: AiPolicy,
    /// ToTEngine's own AI, as it can read these Rules.
    pub own_ai: AiPolicy,
    /// `policy` is the person's own choice: it holds for watching too ([`ScenarioChoice::bot`]).
    pub picked: bool,
    /// For watching, a bot for each seat instead of one for all; its page is open.
    pub seats: Option<engine::lineup::LineUp>,
    pub seats_open: bool,
    /// The person's own place has a bot too: the scenario is watched.
    pub given: bool,
    /// The line-up is to be there the next time; not one of the command line.
    pub keeps_seats: bool,
    /// The civs our sheet for the scenario has a character for ([`engine::character`]), a bit each.
    pub characters: u8,
    /// Those of them that ToTEngine's own army plays, with a plan ([`engine::character::Character::has_our_army`]).
    pub our_armies: u8,
    /// Somebody can win by the scenario's objectives.
    pub winnable: bool,
    /// The rows the scenario asks ToTPP for that a game can follow ([`engine::totpp`]), and whether this one is to.
    pub totpp: Vec<&'static str>,
    pub totpp_rules: bool,
    /// Its start files, where its card has several; one of them is `path`.
    pub files: Vec<crate::resources::gallery::Start>,
    /// The starting date in the scenario's own labels (#330).
    pub date: Option<String>,
    /// The modpacks that have pictures, those for this scenario first; and which of them is chosen, 0 for none.
    pub paints: Vec<crate::resources::packs::Modpack>,
    pub painted: usize,
    /// The scenario's name, and what its author tells before it begins.
    pub title: String,
    pub intro: Vec<crate::resources::intro::Paragraph>,
    /// The files its author wrote for the player, and once they are opened their lines.
    pub(super) manual: Vec<crate::resources::readme::ReadMe>,
    pub(super) manual_read: std::cell::OnceCell<Vec<brief::Screen>>,
    pub picture: Option<std::rc::Rc<brief::Picture>>,
    /// The civs its author made it to be played as, where the author says so.
    pub meant: Vec<String>,
    /// The side whose objectives decide for all, where the file names one.
    pub decides: Option<u8>,
    /// The page of the box that is open.
    pub page: brief::Page,
    /// The person plays together with the program that knows this side, where there is one ([`together`]).
    pub companion: bool,
    /// The program plays alone, and the person looks on.
    pub looks_on: bool,
}

/// The next of `of` files after the one chosen by hand; after the last the lot again.
pub(super) fn next_file(chosen: Option<usize>, of: usize) -> Option<usize> {
    Some(chosen.map_or(0, |n| n + 1)).filter(|&n| n < of)
}

impl ScenarioChoice {
    /// The program that knows the side chosen now.
    pub(super) fn program(&self) -> Option<&'static crate::programs::Program> {
        let civ = self.preflight.civs.get(self.civ)?.civ;
        crate::programs::beside(self.which(), civ)
    }

    /// As the tables of the programs and of the standard AI's games know it.
    pub(super) fn which(&self) -> crate::programs::Which<'_> {
        crate::programs::Which::of(&self.path, self.known_by)
    }

    /// What is chosen here and is not the scenario's own, as a record of the game has it.
    fn settings(&self) -> crate::seat::Settings {
        let (woman, leader) = self.leader.chosen();
        crate::seat::Settings {
            all_maps: self.all_maps,
            without_totpp: !self.totpp_rules,
            level: self.level,
            woman,
            leader,
            lot: (self.lots > 0).then_some(self.lot),
        }
    }

    /// Who plays every civ when the scenario is watched and nobody has chosen otherwise: the original's AI where it can,
    /// for a saved game of the original's too, against which a person begins with ToTEngine's own.
    pub(super) fn bot(&self) -> AiPolicy {
        if self.offers_original() && !self.picked {
            AiPolicy::OriginalUnits1
        } else {
            self.policy
        }
    }

    /// The opponents as wanted, or ToTEngine's own where the original's AI cannot play.
    pub(super) fn settle(&mut self) {
        self.policy = match self.wants {
            AiPolicy::OriginalUnits1 if self.offers_original() => AiPolicy::OriginalUnits1,
            _ => self.own_ai,
        };
        if !self.level_by_hand && self.difficulty.filed.is_some() {
            let measured = self
                .program()
                .filter(|p| p.is_partner() || p.better().is_some());
            let measured = measured.and_then(|p| p.measured.first());
            self.difficulty.choose(measured.map(|m| m.difficulty));
        }
    }

    /// The difficulty is the partner's, and another than the author's.
    pub(super) fn at_the_partners_level(&self) -> bool {
        !self.level_by_hand && self.difficulty.chosen.is_some()
    }

    /// A click on the difficulty: from the partner's to the author's, and then through all of them.
    pub(super) fn next_difficulty(&mut self) {
        match self.at_the_partners_level() {
            true => self.difficulty.choose(None),
            false => self.difficulty.next(),
        }
        self.level_by_hand = true;
    }

    /// Whether the original's AI can play against the seat chosen now.
    pub(super) fn offers_original(&self) -> bool {
        self.original.get(self.civ) == Some(&true)
    }
}

fn restore_loaded(
    resources: Resources,
    files: crate::resources::ScenarioFiles,
    identity: String,
    text: &str,
) -> Result<Loaded, String> {
    let session = HumanSession::restore_with(
        resources.rules.clone(),
        &identity,
        text,
        Some((&files.bytes, files.event_engine())),
    )?;
    let atlas = Atlas::load(&resources)?;
    let others = maps::others(&resources)?;
    let city_styles = CityStyles::of(&resources.rules, &files.bytes);
    let civ_titles = leader::stored_titles(&files.bytes);
    Ok(Loaded {
        city_styles,
        civ_titles,
        resources,
        atlas,
        others,
        identity,
        session,
        scenario_snapshot: Some(files.bytes),
        files_shown: None,
        first_files: None,
    })
}

impl Client {
    fn scenario_home(&self) -> Result<&Path, String> {
        if self.home.trim().is_empty() {
            return Err(
                "Enter the installation directory first; scenarios come from your ToT install"
                    .into(),
            );
        }
        Ok(Path::new(&self.home))
    }

    /// Opens the scenario list.
    pub(super) fn open_scenarios(&mut self) -> Result<(), String> {
        self.open_scenario_list(Modal::Scenarios)
    }

    pub(super) fn open_original_saves(&mut self) -> Result<(), String> {
        self.open_scenario_list(Modal::OriginalSaves)
    }

    fn open_scenario_list(&mut self, modal: Modal) -> Result<(), String> {
        let home = self.scenario_home()?.to_path_buf();
        self.scenarios = crate::resources::list_scenarios(&home);
        let inspecting = matches!(modal, Modal::OriginalSaves);
        if inspecting {
            // The inspector's own name rule and lookup: offer nothing they refuse.
            retain_selectable_saves(&home, &mut self.scenarios);
        }
        // During a game it has the scenarios of the start screen; the single files are listed from its options.
        if !inspecting && self.loaded.is_some() {
            let named = self.card_paths();
            if !named.is_empty() {
                self.scenarios = named;
            }
        }
        if self.scenarios.is_empty() {
            return Err(if inspecting {
                "No saved game (.sav, plain ASCII name) found directly in the installation's Original folder"
            } else {
                "No scenario (.scn) or saved game (.sav) found in the installation's folders"
            }
            .into());
        }
        self.open(modal);
        Ok(())
    }

    pub(super) fn inspect_original_save(&mut self, path: &str) -> Result<(), String> {
        let home = self.scenario_home()?;
        let report =
            OriginalCapture::capture(home, path).and_then(|capture| capture.inspect_save());
        let lines = match report {
            Ok(report) => {
                let phase = &report["saved_phase"];
                let view = &report["saved_view"];
                let pending = &report["saved_pending_choice_check"];
                let event = &report["saved_event_initialization"];
                vec![
                    "Matched the reference Original dependencies.".into(),
                    format!(
                        "Turn {} · saved human civilization {}",
                        phase["turn"], phase["human_civ"]
                    ),
                    format!(
                        "Saved human view · {} explored tiles, {} units, {} cities",
                        view["explored_tiles"], view["units"], view["cities"]
                    ),
                    if pending["verified"] == true {
                        "The retained native resume reaches input with no pending choice.".into()
                    } else {
                        format!(
                            "Pending choices are unverified ({}).",
                            pending["reason"]
                                .as_str()
                                .unwrap_or("no matching native evidence")
                        )
                    },
                    if event["verified"] == true {
                        "The stock victory records can initialize a clean event state.".into()
                    } else {
                        format!(
                            "Event initialization is unverified ({}).",
                            event["reason"]
                                .as_str()
                                .unwrap_or("no matching native evidence")
                        )
                    },
                    "Faithful entry still requires verified saved-round continuation.".into(),
                ]
            }
            Err(reason) => vec![
                reason,
                "Select a classic single-player SAV and its stock inputs in Original.".into(),
            ],
        };
        self.open_original_inspection(Modal::OriginalSaveReport {
            path: path.into(),
            lines,
        });
        Ok(())
    }

    /// Issue a fresh modal ID while retaining the file list page for Back.
    pub(super) fn open_original_inspection(&mut self, modal: Modal) {
        let page = self.page;
        self.open(modal);
        self.page = page;
    }

    /// Reads the chosen file and opens its preflight; nothing starts yet.
    pub(super) fn pick_scenario(&mut self, path: &str) -> Result<(), String> {
        self.pick_scenario_on(path, None)
    }

    /// The same for a game on all maps of the file, or on the first alone; by itself on all, if it can be.
    pub(super) fn pick_scenario_on(
        &mut self,
        path: &str,
        all_maps: Option<bool>,
    ) -> Result<(), String> {
        let home = self.scenario_home()?.to_path_buf();
        let (mut resources, mut files) = crate::resources::Resources::load_scenario(&home, path)?;
        let sav = tot_kit::parse_sav(&files.bytes).map_err(|e| e.to_string())?;
        resources.use_events_of(&mut files, sav.player_civ);
        // Scripts that reach over the maps leave no choice.
        let scripts = files.scripts_need_all_maps();
        let maps = match engine::scenario::has_all_maps(&sav) && !scripts {
            true => sav.maps.len(),
            false => 1,
        };
        let all_maps = scripts || all_maps.unwrap_or(maps > 1);
        let mut preflight = engine::scenario::preflight_on(
            &files.bytes,
            &resources.rules,
            files.events_of_a_new_game(),
            files.events.unreadable,
            files.lua,
            all_maps,
        )?;
        let converted = tot_kit::old_save::old_number(&files.bytes).is_some();
        if converted {
            if let Some(borrowed) = resources.borrowed(&files.path) {
                preflight.gaps.insert(1, borrowed);
            }
        }
        if let Some(line) = files.sets_said() {
            preflight.gaps.insert(usize::from(converted), line.into());
        }
        if let Some(line) = files.path_said() {
            preflight.gaps.insert(usize::from(converted), line.into());
        }
        let home = self.scenario_home()?;
        let (starts, lots) = (
            crate::resources::starts(home, &files.path).len(),
            files.lot(),
        );
        if starts > 1 {
            let line =
                format!("A new game begins from one of {starts} files by lot, as in the original");
            preflight.gaps.insert(usize::from(converted), line);
        }
        if let Some(line) = files.lot_said() {
            preflight.gaps.insert(usize::from(converted), line);
        }
        if let Some(folder) = &files.lent_by {
            preflight.gaps.insert(
                usize::from(converted),
                format!(
                    "Rules, events and pictures come from {folder}, the folder above. That is ToTEngine's own: \
                     the original looks only beside the file and in Original"
                ),
            );
        }
        // The built-in opponent needs the Rules' research tables. Renamed
        // advances resolve by the original's fixed slot identifiers (#329);
        // Rules it still cannot read fall back to AI v1, and say so.
        let policy = match engine::ai::BuiltInAi::new(&resources.rules, 0, 1) {
            Ok(_) => AiPolicy::BuiltIn1,
            Err(e) => {
                preflight.gaps.insert(
                    1,
                    format!("Opponents use AI v1: the built-in AI cannot read these Rules ({e})"),
                );
                AiPolicy::AiV1
            }
        };
        // The rules in the folder above are not this version's own: they name the civ of another.
        let names: Vec<&str> = preflight.civs.iter().map(|c| c.name.as_str()).collect();
        let meant = match engine::totpp::meant_for_people(&resources.rules)
            .filter(|_| files.lent_by.is_none())
        {
            Some(civs) => (0..names.len())
                .filter(|&n| civs >> preflight.civs[n].civ & 1 != 0)
                .collect(),
            None => crate::resources::meant::meant(&files.path, &names),
        };
        let civ = crate::watched::first_seat(&preflight.civs);
        let civ = match meant.first() {
            Some(&best) if !meant.contains(&civ) => best,
            _ => civ,
        };
        // The page opens with the side whose AI partner wins most; a version made for one civ opens with that one.
        let which = crate::programs::Which::of(&files.path, resources.known_by);
        let partners = preflight.civs.iter().enumerate().filter_map(|(n, c)| {
            let knows = crate::programs::beside(which, c.civ).filter(|p| p.is_partner());
            Some((n, knows?))
        });
        let partners = crate::programs::best_first(partners.collect(), |p| p.1);
        let partner = (partners.first().map(|p| p.0)).filter(|_| files.lent_by.is_none());
        let meant: Vec<String> = meant.iter().map(|&n| names[n].trim().into()).collect();
        // The original's AI, where it can play the file: a scenario's own, or a save whose round goes on.
        let blocker = |human| {
            let own = files.set_of(human);
            let events = own.map_or(files.events_of_a_new_game(), |e| e.events());
            let rules = own.and_then(|e| e.rules()).unwrap_or(&resources.rules);
            engine::native_ai::seat_blocker(&sav, rules, events, human, all_maps)
        };
        let seats: Vec<u8> = preflight.civs.iter().map(|c| c.civ).collect();
        let built_in = policy == AiPolicy::BuiltIn1;
        let original = seats.iter().map(|&c| built_in && blocker(c).is_none());
        let original: Vec<bool> = original.collect();
        let sheet = engine::character::Sheet::shipped(engine::character::scenario_key(&sav));
        let bits = |has: &dyn Fn(&engine::character::Cast, u8) -> bool| {
            sheet.map_or(0, |s| {
                let with = seats.iter().filter(|&&c| has(&s.cast, c));
                with.fold(0, |bits, c| bits | 1 << c)
            })
        };
        let characters = bits(&|cast, c| cast.has(c));
        let our_armies = bits(&|cast, c| cast.of(c.into()).has_our_army());
        let scenario =
            engine::scenario::is_scenario_file(&sav) || engine::scenario::is_scenario_save(&sav);
        let refused = seats.iter().map(|&c| blocker(c).filter(|_| scenario));
        let refused: Vec<Option<String>> = refused.collect();
        if !meant.is_empty() {
            // After what is said of the files themselves.
            let turn = |g: &String| g.starts_with("Starts a fresh engine turn");
            let place = preflight.gaps.iter().position(turn).unwrap_or(0);
            preflight.gaps.insert(
                place,
                format!(
                    "Its author made it to be played as: {}. You may play any",
                    meant.join(", ")
                ),
            );
        }
        preflight.gaps.splice(0..0, files.not_done_yet.clone());
        let labels = resources.labels.as_ref();
        let date =
            (preflight.date).map(|from| dates::span(from, preflight.ends.unwrap_or(from), labels));
        let asked = engine::scenario::is_scenario_file(&sav);
        let boxes = levels::boxes_beside(home, &files.path);
        let [hard, wild] = levels::names_in(&boxes);
        let filed = |level| asked.then_some(level);
        let own = files.lent_by.is_none();
        let meant_at = engine::totpp::meant_difficulties(&resources.rules).filter(|_| own);
        let difficulty =
            levels::Level::of("Difficulty", hard, filed(sav.difficulty)).meant_for(meant_at);
        let barbarians = levels::Level::of("Barbarians", wild, filed(sav.barbarian_level));
        let leader = match asked {
            true => leader::Leader::of(&sav, &resources.rules, &preflight.civs, &boxes),
            false => leader::Leader::default(),
        };
        let about = brief::introduction(home, &files.path, &sav, resources.labels.as_ref());
        // A file without a name of its own is called as on its card.
        let title = match (&sav.scenario_name, asked) {
            (None, true) => self.scenario_title(&files.path),
            _ => about.title,
        };
        let home = self.scenario_home()?;
        let all = self.catalogue();
        let card = all.of(&files.path).map(|n| &all.scenarios[n]);
        let files_of_it = card.map(|s| s.starts.clone()).filter(|s| s.len() > 1);
        // The other starts of a scenario lie in a folder below its picture.
        let picture = brief::Picture::of(home, &files.path)
            .or_else(|| brief::Picture::of(home, &card?.picture_of));
        let paints = crate::resources::packs::find(Path::new(self.home.trim()), &self.saves);
        let paints = paints.packs.into_iter().filter(|p| p.has_pictures());
        let paints = paints.collect();
        self.open(Modal::ScenarioStart(Box::new(ScenarioChoice {
            files: files_of_it.unwrap_or_default(),
            date,
            title,
            intro: about.text,
            manual: crate::resources::readme::beside(home, &files.path),
            manual_read: std::cell::OnceCell::new(),
            picture,
            meant,
            decides: (sav.objectives)
                .and_then(|o| o.protagonist())
                .and_then(|c| u8::try_from(c).ok()),
            page: brief::Page::Front,
            companion: false,
            looks_on: false,
            events: (0..files.levels.len().max(1))
                .map(|level| {
                    files.level = level;
                    let name = |&c| files.set_of(c).map(|e| e.name.clone());
                    seats.iter().map(name).collect()
                })
                .collect(),
            levels: files.levels,
            difficulty,
            barbarians,
            level_by_hand: false,
            leader,
            starts,
            start: None,
            lots,
            lot: None,
            level: 0,
            path: files.path,
            known_by: resources.known_by,
            identity: resources.scenario_identity(),
            lua: files.lua,
            preflight,
            all_maps,
            maps,
            civ: partner.unwrap_or(civ),
            usual: civ,
            policy,
            original,
            refused,
            // A scenario begins against the original's AI, or whom the person has chosen last; a saved game of the
            // original's as before.
            wants: match asked {
                true => self.scenario_opponents.unwrap_or(AiPolicy::OriginalUnits1),
                false => AiPolicy::BuiltIn1,
            },
            own_ai: policy,
            picked: false,
            seats: None,
            seats_open: false,
            given: false,
            keeps_seats: true,
            paints,
            painted: 0,
            totpp: engine::totpp::asked(&resources.rules),
            totpp_rules: true,
            characters,
            our_armies,
            winnable: !scenario || crate::watched::can_be_won(&sav),
        })));
        if let Some(Modal::ScenarioStart(choice)) = &mut self.modal {
            choice.settle();
            choice.paints.sort_by_key(|p| !p.is_for(&choice.title));
            let kept = self.scenario_pictures.iter().find(|s| s.0 == choice.path);
            let at = kept.and_then(|k| choice.paints.iter().position(|p| p.name == k.1));
            choice.painted = at.map_or(0, |at| at + 1);
            // As this scenario was played or watched last.
            let earlier = self.scenario_seats.iter().find(|s| s.0 == choice.path);
            if let Some((_, seats)) = earlier.filter(|_| asked) {
                choice.take_seats(*seats);
            }
        }
        self.focus_the_answer();
        Ok(())
    }

    /// The files of the preflight, read again and unchanged.
    pub(super) fn checked_scenario(
        &self,
        choice: &ScenarioChoice,
    ) -> Result<(Resources, crate::resources::ScenarioFiles, String), String> {
        let home = self.scenario_home()?;
        let (mut resources, mut files) =
            crate::resources::Resources::load_scenario(home, &choice.path)?;
        let sav = tot_kit::parse_sav(&files.bytes).map_err(|e| e.to_string())?;
        resources.use_events_of(&mut files, sav.player_civ);
        let identity = resources.scenario_identity();
        if identity != choice.identity || files.lua != choice.lua {
            return Err("Scenario or resources changed. Go back and select the file again.".into());
        }
        files.level = choice.level;
        if let Some(civ) = choice.preflight.civs.get(choice.civ) {
            resources.use_events_of(&mut files, civ.civ);
        }
        if choice.all_maps {
            resources.on_all_maps_of(home, &mut files)?;
        }
        files.totpp_rules = choice.totpp_rules;
        files.difficulty = choice.difficulty.chosen;
        files.barbarians = choice.barbarians.chosen;
        let identity = resources.scenario_identity();
        Ok((resources, files, identity))
    }

    /// Starts the game the preflight showed.
    pub(super) fn start_scenario(&mut self, choice: &ScenarioChoice) -> Result<(), String> {
        self.start_scenario_with(choice, None)
    }

    /// The same with this seed, or a random one.
    pub(super) fn start_scenario_with(
        &mut self,
        choice: &ScenarioChoice,
        seed: Option<u64>,
    ) -> Result<(), String> {
        let seed: u64 = match seed {
            Some(seed) => seed,
            None => random_seed()?.parse().map_err(|_| "seed")?,
        };
        let (resources, mut files, drawn) = self.drawn_scenario(choice, seed)?;
        (files.woman, files.leader) = choice.leader.chosen();
        let identity = resources.scenario_identity();
        let atlas = Atlas::load(&resources)?;
        let civ = choice
            .preflight
            .civs
            .get(choice.civ)
            .ok_or("Choose a civilization")?;
        let against = choice.against();
        let session = crate::seat::begin(&resources, &files, civ.civ, against, seed, &identity)?;
        self.enter_scenario(resources, atlas, session, identity, files.bytes)?;
        self.tell_of_the_lot(drawn);
        self.remember_game(None);
        if choice.picked {
            // Chosen by hand: so the next scenario begins.
            self.scenario_opponents = Some(choice.wants);
        }
        let other = self.keep_seats(choice);
        if choice.picked || other {
            self.remember_setup(None);
        }
        self.opening = true;
        self.begin_the_record(choice.settings());
        self.status = format!(
            "{}: you play the {}{}. Its author's words are in the menu Game, {}.",
            choice.title,
            civ.name.trim(),
            match choice.one_for_all() {
                Some(AiPolicy::OriginalUnits1) => ", against the original's AI".to_string(),
                Some(AiPolicy::BuiltIn1 | AiPolicy::AiV1) => String::new(),
                _ => format!(", against {}", seats::who(&against)),
            } + &choice.chosen_levels(),
            match choice.manual.is_empty() {
                true => "About this scenario",
                false => "About this scenario and Read Me",
            }
        );
        if choice.companion {
            // Without it the game is there all the same.
            if let Err(why) = self.program_on() {
                self.open(Modal::Notice {
                    title: "Playing together",
                    lines: event_lines(&format!("{why} You play alone; J tries it again.")),
                });
            } else if choice.looks_on {
                self.look_on_as_it_plays();
            }
        }
        Ok(())
    }

    /// Notes who plays whom in this scenario, for the next time; whether that is new. Where all are alike there is nothing
    /// to note.
    pub(super) fn keep_seats(&mut self, choice: &ScenarioChoice) -> bool {
        if !choice.keeps_seats {
            return false;
        }
        let before = self.scenario_seats.clone();
        self.scenario_seats.retain(|s| s.0 != choice.path);
        if let Some(seats) = choice.seats {
            self.scenario_seats.insert(0, (choice.path.clone(), seats));
            self.scenario_seats.truncate(storage::MOST_SEATS);
        }
        self.scenario_seats != before
    }

    /// Which files a new game has, where they were drawn by lot; the original keeps such a line of the events in its
    /// `Report.txt`.
    pub(super) fn tell_of_the_lot(&mut self, drawn: Vec<String>) {
        if let Some(l) = &self.loaded {
            let turn = l.session.view().observation.turn;
            self.notice_log
                .extend(drawn.into_iter().map(|line| (turn, line)));
        }
    }

    /// The files of the preflight for a new game with this seed: the start and the events drawn by lot where the original
    /// draws them, and a line of each.
    pub(super) fn drawn_scenario(
        &self,
        choice: &ScenarioChoice,
        seed: u64,
    ) -> Result<(Resources, crate::resources::ScenarioFiles, Vec<String>), String> {
        let (mut resources, mut files, _) = self.checked_scenario(choice)?;
        let mut drawn = Vec::new();
        let by = |hand: Option<usize>| match hand {
            Some(_) => "chosen",
            None => "drawn by lot",
        };
        if choice.starts > 1 {
            let home = self.scenario_home()?;
            let path = crate::resources::draw_start(home, &choice.path, seed, choice.start);
            let civ = choice.preflight.civs.get(choice.civ).map(|c| c.civ);
            if path != choice.path {
                let (mut own, mut start) = Resources::load_scenario(home, &path)?;
                start.level = choice.level;
                let civ = civ.ok_or("Choose a civilization")?;
                let sav = tot_kit::parse_sav(&start.bytes).map_err(|e| e.to_string())?;
                // Whom the person has chosen is in the other files too, by all we know.
                if !engine::boot(&sav, 0).civ_alive(civ) {
                    return Err(format!("{path} is without the civilization chosen"));
                }
                own.use_events_of(&mut start, civ);
                if choice.all_maps {
                    own.on_all_maps_of(home, &mut start)?;
                }
                start.totpp_rules = choice.totpp_rules;
                start.difficulty = choice.difficulty.chosen;
                start.barbarians = choice.barbarians.chosen;
                (resources, files) = (own, start);
            }
            let name = path.rsplit('/').next().unwrap_or(&path);
            let by = by(choice.start);
            drawn.push(format!("The start of this game was {by}: {name}"));
        }
        if let Some(name) = resources.draw_events(&mut files, seed, choice.lot) {
            let by = by(choice.lot);
            drawn.push(format!("The events of this game were {by}: {name}"));
        }
        Ok((resources, files, drawn))
    }

    /// Puts a started scenario in the place of the game before.
    pub(super) fn enter_scenario(
        &mut self,
        resources: Resources,
        atlas: Atlas,
        session: HumanSession,
        identity: String,
        snapshot: Vec<u8>,
    ) -> Result<(), String> {
        let assets = storage::nonce()?;
        let path = session.scenario_origin().map(|o| o.path.clone());
        self.leave_the_record();
        self.report_return = None;
        self.reset_notices();
        let city_styles = CityStyles::of(&resources.rules, &snapshot);
        let civ_titles = leader::stored_titles(&snapshot);
        let others = maps::others(&resources)?;
        self.map_shown = 0;
        let mut loaded = Loaded {
            city_styles,
            civ_titles,
            others,
            resources,
            atlas,
            session,
            identity,
            scenario_snapshot: Some(snapshot),
            files_shown: None,
            first_files: None,
        };
        self.paint_the_scenario(path.as_deref(), &mut loaded);
        self.loaded = Some(loaded);
        self.assets = assets;
        self.advancing = self.view().is_some_and(|v| v.phase == Phase::Opponents);
        self.city_panel = CityPanel::Info;
        self.first_city_pages();
        self.editing.clear();
        self.active = None;
        self.city = None;
        self.refresh();
        self.schedule_unit(None, true);
        self.center();
        Ok(())
    }

    /// Number `n` of the list of pictures is chosen for this scenario, and kept for the next time and for its saved games.
    pub(super) fn choose_pictures(&mut self, n: usize) {
        let Some(Modal::ScenarioStart(choice)) = &mut self.modal else {
            return;
        };
        choice.painted = n.min(choice.paints.len());
        let path = choice.path.clone();
        let pack = choice
            .painted
            .checked_sub(1)
            .map(|n| choice.paints[n].name.clone());
        self.scenario_pictures.retain(|s| s.0 != path);
        if let Some(pack) = pack {
            self.scenario_pictures.insert(0, (path, pack));
            self.scenario_pictures.truncate(storage::MOST_SEATS);
        }
        self.remember_setup(None);
    }

    /// The pictures that somebody has chosen for this scenario take the place of its author's. What is saved and played does not
    /// know of them: if they are not there or do not fit, the author's are shown, and the messages say so.
    fn paint_the_scenario(&mut self, path: Option<&str>, loaded: &mut Loaded) {
        let kept = self
            .scenario_pictures
            .iter()
            .find(|s| Some(s.0.as_str()) == path);
        let Some(name) = kept.map(|s| s.1.clone()) else {
            return;
        };
        let found = crate::resources::packs::find(Path::new(self.home.trim()), &self.saves);
        let authors = loaded.resources.sheets.clone();
        let mut paint = || {
            let pack = found.packs.iter().find(|p| p.name == name);
            loaded.resources.paint(pack.ok_or("they are not here.")?)?;
            let atlas = Atlas::load(&loaded.resources)?;
            Ok::<_, String>((atlas, maps::others(&loaded.resources)?))
        };
        match paint() {
            Ok((atlas, others)) => (loaded.atlas, loaded.others) = (atlas, others),
            Err(why) => {
                loaded.resources.sheets = authors;
                let turn = loaded.session.view().observation.turn;
                let words =
                    format!("The pictures of {name} are not shown: {why} The author's are.");
                self.notice_log.push((turn, words));
            }
        }
    }

    /// Restore the replacement before committing assets or selection. The
    /// optional focus comes from a checked viewport or a replayed order.
    pub(super) fn restore_scenario(
        &mut self,
        origin: &engine::human::ScenarioOrigin,
        text: &str,
    ) -> Result<Option<Entity>, String> {
        let home = self.scenario_home()?.to_path_buf();
        let mut snapshot = storage::scenario_snapshot(&self.saves, text)?;
        let reference_recipe = text.starts_with("totengine-human 3\n")
            && text.lines().nth(5).is_some_and(|line| {
                use engine::human::ScenarioInitializer;
                let mut fields = line.split_whitespace();
                matches!(
                    (fields.next(), fields.next(), fields.next(), fields.next()),
                    (
                        Some("initializer"),
                        Some("7"),
                        Some("profile"),
                        Some(ScenarioInitializer::SAVED_OPPONENT_COMBAT_PROFILE)
                    ) | (
                        Some("initializer"),
                        Some("8"),
                        Some("profile"),
                        Some(ScenarioInitializer::SAVED_HUMAN_PRODUCTION_PROFILE)
                    ) | (
                        Some("initializer"),
                        Some("9"),
                        Some("profile"),
                        Some(ScenarioInitializer::SAVED_OPPONENT_CONTACT_PROFILE)
                    ) | (
                        Some("initializer"),
                        Some("10"),
                        Some("profile"),
                        Some(ScenarioInitializer::SAVED_OPPONENT_CITY_COMBAT_PROFILE)
                    ) | (
                        Some("initializer"),
                        Some("11"),
                        Some("profile"),
                        Some(ScenarioInitializer::SAVED_OPPONENT_HUT_PROFILE)
                    ) | (
                        Some("initializer"),
                        Some("12"),
                        Some("profile"),
                        Some(ScenarioInitializer::SAVED_OPPONENT_ARMED_STACK_PROFILE)
                    ) | (
                        Some("initializer"),
                        Some("13"),
                        Some("profile"),
                        Some(ScenarioInitializer::SAVED_OPPONENT_ARMED_STACK_V2_PROFILE)
                    ) | (
                        Some("initializer"),
                        Some("14"),
                        Some("profile"),
                        Some(ScenarioInitializer::SAVED_OPPONENT_ZONE_PROFILE)
                    ) | (
                        Some("initializer"),
                        Some("15"),
                        Some("profile"),
                        Some(ScenarioInitializer::SAVED_OPPONENT_FOUNDING_PROFILE)
                    ) | (
                        Some("initializer"),
                        Some("16"),
                        Some("profile"),
                        Some(ScenarioInitializer::SAVED_OPPONENT_WESTWARD_PROFILE)
                    ) | (
                        Some("initializer"),
                        Some("17"),
                        Some("profile"),
                        Some(ScenarioInitializer::SAVED_NAVAL_ARRIVAL_PROFILE)
                    ) | (
                        Some("initializer"),
                        Some("18"),
                        Some("profile"),
                        Some(ScenarioInitializer::SAVED_REMOTE_NAVAL_STACK_PROFILE)
                    ) | (
                        Some("initializer"),
                        Some("19"),
                        Some("profile"),
                        Some(ScenarioInitializer::SAVED_NAVAL_ALLOCATION_PROFILE)
                    ) | (
                        Some("initializer"),
                        Some("20"),
                        Some("profile"),
                        Some(ScenarioInitializer::SAVED_NAVAL_ALLOCATION_V2_PROFILE)
                    ) | (
                        Some("initializer"),
                        Some("21"),
                        Some("profile"),
                        Some(ScenarioInitializer::SAVED_NAVAL_ALLOCATION_V3_PROFILE)
                    ) | (
                        Some("initializer"),
                        Some("22"),
                        Some("profile"),
                        Some(ScenarioInitializer::SAVED_NAVAL_ALLOCATION_V4_PROFILE)
                    ) | (
                        Some("initializer"),
                        Some("23"),
                        Some("profile"),
                        Some(ScenarioInitializer::SAVED_NAVAL_ALLOCATION_V5_PROFILE)
                    ) | (
                        Some("initializer"),
                        Some("24"),
                        Some("profile"),
                        Some(ScenarioInitializer::SAVED_NAVAL_ALLOCATION_V6_PROFILE)
                    ) | (
                        Some("initializer"),
                        Some("25"),
                        Some("profile"),
                        Some(ScenarioInitializer::SAVED_NAVAL_ALLOCATION_V7_PROFILE)
                    ) | (
                        Some("initializer"),
                        Some("26"),
                        Some("profile"),
                        Some(ScenarioInitializer::SAVED_NAVAL_ALLOCATION_V8_PROFILE)
                    ) | (
                        Some("initializer"),
                        Some("27"),
                        Some("profile"),
                        Some(ScenarioInitializer::SAVED_NAVAL_ALLOCATION_V9_PROFILE)
                    ) | (
                        Some("initializer"),
                        Some("28"),
                        Some("profile"),
                        Some(ScenarioInitializer::SAVED_NAVAL_ALLOCATION_V10_PROFILE)
                    ) | (
                        Some("initializer"),
                        Some("29"),
                        Some("profile"),
                        Some(ScenarioInitializer::SAVED_NAVAL_ALLOCATION_V11_PROFILE)
                    ) | (
                        Some("initializer"),
                        Some("30"),
                        Some("profile"),
                        Some(ScenarioInitializer::SAVED_NAVAL_ALLOCATION_V12_PROFILE)
                    ) | (
                        Some("initializer"),
                        Some("31"),
                        Some("profile"),
                        Some(ScenarioInitializer::SAVED_NAVAL_ALLOCATION_V13_PROFILE)
                    ) | (
                        Some("initializer"),
                        Some("32"),
                        Some("profile"),
                        Some(ScenarioInitializer::SAVED_NAVAL_ALLOCATION_V14_PROFILE)
                    ) | (
                        Some("initializer"),
                        Some("33"),
                        Some("profile"),
                        Some(ScenarioInitializer::SAVED_NAVAL_ALLOCATION_V15_PROFILE)
                    ) | (
                        Some("initializer"),
                        Some("34"),
                        Some("profile"),
                        Some(ScenarioInitializer::SAVED_NAVAL_ALLOCATION_V16_PROFILE)
                    ) | (
                        Some("initializer"),
                        Some("35"),
                        Some("profile"),
                        Some(ScenarioInitializer::SAVED_NAVAL_ALLOCATION_V17_PROFILE)
                    ) | (
                        Some("initializer"),
                        Some("36"),
                        Some("profile"),
                        Some(ScenarioInitializer::SAVED_NAVAL_ALLOCATION_V18_PROFILE)
                    ) | (
                        Some("initializer"),
                        Some("37"),
                        Some("profile"),
                        Some(ScenarioInitializer::SAVED_NAVAL_ALLOCATION_V19_PROFILE)
                    ) | (
                        Some("initializer"),
                        Some("38"),
                        Some("profile"),
                        Some(ScenarioInitializer::SAVED_NAVAL_ALLOCATION_V20_PROFILE)
                    ) | (
                        Some("initializer"),
                        Some("39"),
                        Some("profile"),
                        Some(ScenarioInitializer::SAVED_NAVAL_ALLOCATION_V21_PROFILE)
                    )
                )
            });
        let legacy_snapshot = if reference_recipe {
            snapshot.clone()
        } else {
            snapshot.take()
        };
        // `family`: the save is bound to the pictures of its game's family. An older one is bound to the ordinary
        // game's, and shows those of the family all the same.
        let restore_as = |snapshot, lent, family: bool, set: Option<usize>| {
            let (mut resources, mut files) =
                Resources::load_scenario_inputs(&home, &origin.path, snapshot, lent).map_err(
                    |e| format!("This checkpoint needs the scenario {}: {e}", origin.path),
                )?;
            if !engine::scripts::asked_for(text) {
                resources.leave_scripts(&mut files);
            }
            if !engine::scripts::files_change_in(text) {
                resources.leave_parts(&mut files);
            }
            let lent = files.lent_by.is_some();
            resources.use_set(&mut files, set);
            let mut pictures = family && resources.take_family_of(&home, &files)?;
            if origin.all_maps {
                resources.on_all_maps_of(&home, &mut files)?;
            }
            let identity = |r: &Resources| match text.starts_with("totengine-human 3\n") {
                true => r.scenario_identity(),
                false => r.identity(),
            };
            // The set of its author's files that the game was begun with.
            let own = match set {
                None => resources.set_bound_to(&mut files, identity, text),
                Some(_) => None,
            };
            let identity = identity(&resources);
            if !family {
                pictures = resources.take_family_of(&home, &files)?;
            }
            let loaded = restore_loaded(resources, files, identity, text);
            Ok::<_, String>((loaded, lent, pictures, own))
        };
        let restore = |snapshot: Option<Vec<u8>>, lent, family| {
            let (mut loaded, lent, pictures, own) =
                restore_as(snapshot.clone(), lent, family, None)?;
            if own.is_some() && loaded.is_err() {
                loaded = restore_as(snapshot.clone(), lent, family, own)?.0;
            }
            Ok((loaded, lent, pictures))
        };
        let legacy = match restore(legacy_snapshot.clone(), true, true) {
            Ok((Err(e), lent, pictures)) => {
                // Saved before the family's pictures were taken, or before the folder above lent anything.
                let older = [(true, pictures), (false, lent)];
                let mut older = older.iter().filter(|o| o.1).map(|o| {
                    let loaded = restore(legacy_snapshot.clone(), o.0, false);
                    loaded.and_then(|l| l.0)
                });
                older.find(Result::is_ok).unwrap_or(Err(e))
            }
            Ok((loaded, ..)) => loaded,
            Err(e) => Err(e),
        };
        let (mut loaded, focus) = match legacy {
            Ok(loaded) => {
                let focus = loaded.session.saved_order_focus();
                (loaded, focus)
            }
            Err(_) if reference_recipe => {
                let capture = OriginalCapture::capture_checkpoint(&home, &origin.path, snapshot)?;
                let viewport = capture.checkpoint_viewport()?;
                let (resources, files, identity) = capture.into_checkpoint_inputs();
                let loaded = restore_loaded(resources, files, identity, text)?;
                let focus = if loaded.session.view().revision == 0 {
                    viewport.and_then(|anchor| loaded.session.saved_initial_focus(anchor))
                } else {
                    loaded.session.saved_order_focus()
                };
                (loaded, focus)
            }
            Err(error) => return Err(error),
        };
        let assets = storage::nonce()?;
        self.reset_notices();
        self.hearing.a_save_is_loaded();
        self.map_shown = 0;
        self.paint_the_scenario(Some(&origin.path), &mut loaded);
        self.loaded = Some(loaded);
        self.assets = assets;
        Ok(focus)
    }

    pub(super) fn scenario_buttons(&self, modal: &Modal) -> Vec<Button> {
        let mut b = Vec::new();
        let mut add = |x: f64, y: f64, w: f64, h: f64, label: String, action: Action| {
            b.push(Button {
                x,
                y,
                w,
                h,
                label,
                action,
            });
        };
        match modal {
            Modal::Scenarios | Modal::OriginalSaves => {
                let pages = self.scenarios.len().div_ceil(SCENARIO_ROWS);
                for (row, path) in self
                    .scenarios
                    .iter()
                    .skip(self.page * SCENARIO_ROWS)
                    .take(SCENARIO_ROWS)
                    .enumerate()
                {
                    add(
                        212.,
                        ROW_Y + row as f64 * ROW_STEP,
                        600.,
                        30.,
                        match modal {
                            Modal::Scenarios if self.loaded.is_some() => self.card_line(path),
                            _ => path.clone(),
                        },
                        Action::ScenarioPick(path.clone()),
                    );
                }
                if pages > 1 {
                    add(212., 552., 120., 28., "Previous".into(), Action::Page(-1));
                    add(352., 552., 120., 28., "Next page".into(), Action::Page(1));
                }
            }
            Modal::ScenarioStart(choice) if choice.seats_open => {
                b.extend(seats::buttons(&seats::Page::of_scenario(choice)));
            }
            Modal::ScenarioStart(choice) => b.extend(self.start_box_buttons(choice)),
            Modal::WorldSeats => b.extend(seats::buttons(&self.world_page())),
            _ => {}
        }
        b
    }

    pub(super) fn scenario_draws(&self, modal: &Modal, draws: &mut Vec<Draw>) {
        match modal {
            Modal::Scenarios | Modal::OriginalSaves => {
                let pages = self.scenarios.len().div_ceil(SCENARIO_ROWS).max(1);
                let mode = if matches!(modal, Modal::OriginalSaves) {
                    "read-only compatibility checks"
                } else {
                    "experimental: gaps are listed before starting"
                };
                let what = match (modal, self.loaded.is_some()) {
                    (Modal::OriginalSaves, _) => "saves in Original",
                    (_, true) => "scenarios",
                    (_, false) => "files in the installation",
                };
                draws.push(text(
                    212.,
                    150.,
                    &format!(
                        "{} {} · page {} of {pages} · {mode}",
                        self.scenarios.len(),
                        what,
                        self.page + 1
                    ),
                    style::TYPE_SMALL,
                    style::text_dim(),
                ));
            }
            Modal::OriginalSaveReport { path, lines } => {
                draws.push(text(
                    212.,
                    150.,
                    path,
                    style::TYPE_BODY,
                    style::text_bright(),
                ));
                let mut y = 198.;
                for paragraph in lines {
                    for line in pedia::wrap(paragraph, 70) {
                        draws.push(text(212., y, &line, style::TYPE_SMALL, style::text()));
                        y += 21.;
                    }
                    y += 12.;
                }
            }
            Modal::WorldSeats => seats::draws(&self.world_page(), draws),
            Modal::ScenarioStart(choice) if choice.seats_open => {
                seats::draws(&seats::Page::of_scenario(choice), draws)
            }
            Modal::ScenarioStart(choice) => self.start_box_draws(choice, draws),
            _ => {}
        }
    }
}
