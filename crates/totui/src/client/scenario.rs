//! Experimental scenario entry in both clients (decision 0008, 2026-11-18).
//!
//! **Open scenario (experimental)** lists the installation's scenario and
//! classic save files, shows a preflight with every gap the engine knows
//! about, and only then starts. The preflight is the point: nothing here is
//! presented as faithful scenario play (`docs/scenario-entry-contract.md`
//! remains the faithful target).
use super::*;
use crate::resources::original::{retain_selectable_saves, OriginalCapture};
use engine::city_look::CityStyles;
use engine::scenario::Preflight;

use super::setup::opponents_label;

/// Scenario list rows per page.
pub(super) const SCENARIO_ROWS: usize = 11;
const ROW_Y: f64 = 172.;
const ROW_STEP: f64 = 34.;
/// Gap lines shown in the preflight.
const GAP_ROWS: usize = 10;

/// What the preflight needs to start the game it describes.
#[derive(Clone)]
pub(super) struct ScenarioChoice {
    pub path: String,
    identity: String,
    lua: bool,
    pub preflight: Preflight,
    /// The Events file that the author made for each of `preflight.civs`, if there are such, at each level.
    pub events: Vec<Vec<Option<String>>>,
    /// The levels the author made files for, and the one chosen.
    pub levels: Vec<&'static str>,
    pub level: usize,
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
    pub policy: AiPolicy,
    /// The seats of `preflight.civs` against which the original's AI (experimental) can play this file; a click
    /// chooses it.
    pub original: Vec<bool>,
    /// `policy` is the person's own choice: it holds for watching too ([`ScenarioChoice::bot`]).
    pub picked: bool,
    /// For watching, a bot for each seat instead of one for all; its page is open.
    pub seats: Option<engine::lineup::LineUp>,
    pub seats_open: bool,
    /// The civs our sheet for the scenario has a character for ([`engine::character`]), a bit each.
    pub characters: u8,
    /// Somebody can win by the scenario's objectives.
    pub winnable: bool,
    /// The rows the scenario asks ToTPP for that a game can follow ([`engine::totpp`]), and whether this one is to.
    pub totpp: Vec<&'static str>,
    pub totpp_rules: bool,
    /// The starting date in the scenario's own labels (#330).
    pub date: Option<String>,
}

/// The next of `of` files after the one chosen by hand; after the last the lot again.
pub(super) fn next_file(chosen: Option<usize>, of: usize) -> Option<usize> {
    Some(chosen.map_or(0, |n| n + 1)).filter(|&n| n < of)
}

impl ScenarioChoice {
    /// Who plays every civ when the scenario is watched: the person's choice, else the original's
    /// AI where it can. A person who plays gets it only by choosing it.
    pub(super) fn bot(&self) -> AiPolicy {
        if self.offers_original() && !self.picked {
            AiPolicy::OriginalUnits1
        } else {
            self.policy
        }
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
    Ok(Loaded {
        city_styles,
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
        let civ = crate::watched::first_seat(&preflight.civs);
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
        let characters = sheet.map_or(0, |s| {
            let has = seats.iter().filter(|&&c| s.cast.has(c));
            has.fold(0, |bits, c| bits | 1 << c)
        });
        let scenario =
            engine::scenario::is_scenario_file(&sav) || engine::scenario::is_scenario_save(&sav);
        if let Some(why) = seats
            .get(civ)
            .and_then(|&c| blocker(c))
            .filter(|_| scenario)
        {
            preflight.gaps.insert(
                1.min(preflight.gaps.len()),
                format!("The original's AI (experimental) is not offered here: {why}"),
            );
        }
        // The rules in the folder above are not this version's own: they name the civ of another.
        let meant = engine::totpp::meant_for_people(&resources.rules)
            .filter(|_| files.lent_by.is_none())
            .map(|civs| {
                let names = (preflight.civs.iter()).filter(|c| civs >> c.civ & 1 != 0);
                names.map(|c| c.name.clone()).collect::<Vec<_>>()
            });
        if let Some(names) = meant.filter(|names| !names.is_empty()) {
            preflight.gaps.insert(
                0,
                format!(
                    "Its author made it to be played as: {}. You may play any",
                    names.join(", ")
                ),
            );
        }
        preflight.gaps.splice(0..0, files.not_done_yet.clone());
        let text = |(n, style)| engine::calendar::date_text(n, style, resources.labels.as_ref());
        let date = preflight.date.map(|start| match preflight.ends {
            Some(end) => format!("{} to {}", text(start), text(end)),
            None => text(start),
        });
        self.open(Modal::ScenarioStart(Box::new(ScenarioChoice {
            date,
            events: (0..files.levels.len().max(1))
                .map(|level| {
                    files.level = level;
                    let name = |&c| files.set_of(c).map(|e| e.name.clone());
                    seats.iter().map(name).collect()
                })
                .collect(),
            levels: files.levels,
            starts,
            start: None,
            lots,
            lot: None,
            level: 0,
            path: files.path,
            identity: resources.scenario_identity(),
            lua: files.lua,
            preflight,
            all_maps,
            maps,
            civ,
            policy,
            original,
            picked: false,
            seats: None,
            seats_open: false,
            totpp: engine::totpp::asked(&resources.rules),
            totpp_rules: true,
            characters,
            winnable: !scenario || crate::watched::can_be_won(&sav),
        })));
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
        let identity = resources.scenario_identity();
        Ok((resources, files, identity))
    }

    /// Starts the game the preflight showed.
    pub(super) fn start_scenario(&mut self, choice: &ScenarioChoice) -> Result<(), String> {
        let seed: u64 = random_seed()?.parse().map_err(|_| "seed")?;
        let (resources, files, drawn) = self.drawn_scenario(choice, seed)?;
        let identity = resources.scenario_identity();
        let atlas = Atlas::load(&resources)?;
        let civ = choice
            .preflight
            .civs
            .get(choice.civ)
            .ok_or("Choose a civilization")?;
        let policy = choice.policy;
        let session = crate::seat::begin(&resources, &files, civ.civ, policy, seed, &identity)?;
        self.enter_scenario(resources, atlas, session, identity, files.bytes)?;
        self.tell_of_the_lot(drawn);
        self.opening = true;
        self.status = format!(
            "Experimental scenario: {} as the {}{}. Not faithful scenario play; see the gaps shown before starting.",
            choice.path,
            civ.name,
            if choice.policy == AiPolicy::OriginalUnits1 {
                ", against the original's AI (experimental)"
            } else {
                ""
            }
        );
        Ok(())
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
        self.report_return = None;
        self.reset_notices();
        let city_styles = CityStyles::of(&resources.rules, &snapshot);
        let others = maps::others(&resources)?;
        self.map_shown = 0;
        self.loaded = Some(Loaded {
            city_styles,
            others,
            resources,
            atlas,
            session,
            identity,
            scenario_snapshot: Some(snapshot),
            files_shown: None,
            first_files: None,
        });
        self.assets = assets;
        self.advancing = self.view().is_some_and(|v| v.phase == Phase::Opponents);
        self.city_panel = CityPanel::Info;
        self.city_panel_page = 0;
        self.editing.clear();
        self.active = None;
        self.city = None;
        self.refresh();
        self.schedule_unit(None, true);
        self.center();
        Ok(())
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
        let (loaded, focus) = match legacy {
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
                        path.clone(),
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
            Modal::ScenarioStart(choice) => {
                if choice.maps > 1 {
                    let label = if choice.all_maps {
                        format!("Maps: all {}", choice.maps)
                    } else {
                        format!("Maps: only the first of {}", choice.maps)
                    };
                    let beside = choice.offers_original();
                    // At its left are the words that nobody can win, and "Play as:".
                    let (x, w) = if beside { (386., 148.) } else { (440., 366.) };
                    add(x, 200., w, 30., label, Action::AllMaps);
                }
                if choice.offers_original() {
                    let rows = choice.preflight.civs.len().div_ceil(4) as f64;
                    let (y, label) = (238. + rows * 36., "Who plays whom…");
                    let open = Action::Seats(seats::Choice::Open);
                    add(632., y, 180., 26., label.into(), open);
                    let label = opponents_label(choice.policy);
                    let narrow = choice.maps > 1 || !choice.totpp.is_empty();
                    let (x, w) = if narrow { (540., 266.) } else { (440., 366.) };
                    add(x, 200., w, 30., label, Action::Opponents);
                }
                if let Some(level) = choice.levels.get(choice.level) {
                    let rows = choice.preflight.civs.len().div_ceil(4) as f64;
                    let label = format!("Level: {level} ▸");
                    add(
                        632.,
                        268. + rows * 36.,
                        180.,
                        26.,
                        label,
                        Action::AuthorLevel,
                    );
                }
                // No scenario with levels has these.
                let lots = [
                    ("Start", choice.starts, choice.start, Action::NextStart),
                    ("Events", choice.lots, choice.lot, Action::NextEvents),
                ];
                let offered = lots.into_iter().filter(|l| l.1 > 1).enumerate();
                for (k, (what, of, chosen, action)) in offered {
                    let rows = choice.preflight.civs.len().div_ceil(4) as f64;
                    let label = match chosen {
                        Some(n) => format!("{what}: {} of {of} ▸", n + 1),
                        None => format!("{what}: by lot ▸"),
                    };
                    let y = 268. + rows * 36. + 30. * k as f64;
                    add(632., y, 180., 26., label, action);
                }
                if !choice.totpp.is_empty() {
                    let mode = if choice.totpp_rules { "on" } else { "off" };
                    let (x, y, w, h) = match choice.maps {
                        1 => (386., 200., 148., 30.),
                        _ => (668., 150., 144., 24.),
                    };
                    add(
                        x,
                        y,
                        w,
                        h,
                        format!("ToTPP rules: {mode}"),
                        Action::TotppRules,
                    );
                }
                for (i, c) in choice.preflight.civs.iter().enumerate() {
                    let (col, row) = (i % 4, i / 4);
                    add(
                        212. + col as f64 * 152.,
                        236. + row as f64 * 36.,
                        146.,
                        30.,
                        format!("{} {}", if i == choice.civ { "●" } else { "○" }, c.name),
                        Action::ScenarioCiv(i),
                    );
                }
                add(
                    500.,
                    116.,
                    312.,
                    30.,
                    match choice.lineup().alike() {
                        Some(bot) => format!("Watch: {} plays every civ", watch::bot_name(bot)),
                        None => "Watch: each civ with its own bot".into(),
                    },
                    Action::WatchScenario,
                );
            }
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
                draws.push(text(
                    212.,
                    150.,
                    &format!(
                        "{} {} · page {} of {pages} · {mode}",
                        self.scenarios.len(),
                        if matches!(modal, Modal::OriginalSaves) {
                            "saves in Original"
                        } else {
                            "files in the installation"
                        },
                        self.page + 1
                    ),
                    style::TYPE_SMALL,
                    style::TEXT_DIM,
                ));
            }
            Modal::OriginalSaveReport { path, lines } => {
                draws.push(text(212., 150., path, style::TYPE_BODY, style::TEXT_BRIGHT));
                let mut y = 198.;
                for paragraph in lines {
                    for line in pedia::wrap(paragraph, 70) {
                        draws.push(text(212., y, &line, style::TYPE_SMALL, style::TEXT));
                        y += 21.;
                    }
                    y += 12.;
                }
            }
            Modal::WorldSeats => seats::draws(&self.world_page(), draws),
            Modal::ScenarioStart(choice) if choice.seats_open => {
                seats::draws(&seats::Page::of_scenario(choice), draws)
            }
            Modal::ScenarioStart(choice) => {
                let p = &choice.preflight;
                draws.push(text(
                    212.,
                    150.,
                    &choice.path,
                    style::TYPE_BODY,
                    style::TEXT_BRIGHT,
                ));
                draws.push(text(
                    212.,
                    176.,
                    &format!(
                        "{}Turn {} · map {} × {} · {} civilizations · opponents: {}",
                        choice
                            .date
                            .as_ref()
                            .map_or_else(String::new, |d| format!("{d} · ")),
                        p.turn,
                        p.width * 2,
                        p.height,
                        p.civs.len(),
                        choice.policy.id()
                    ),
                    style::TYPE_SMALL,
                    style::TEXT,
                ));
                if !choice.winnable {
                    let words = "No objectives: nobody can win.";
                    draws.push(text(212., 194., words, style::TYPE_SMALL, style::WARN));
                }
                draws.push(text(
                    212.,
                    214.,
                    "Play as:",
                    style::TYPE_BODY,
                    style::TEXT_BRIGHT,
                ));
                let rows = p.civs.len().div_ceil(4) as f64;
                let civ = &p.civs[choice.civ.min(p.civs.len() - 1)];
                let y = 236. + rows * 36. + 6.;
                draws.push(text(
                    212.,
                    y,
                    &format!(
                        "{}: {} units, {} cities{}{}",
                        civ.name,
                        civ.units,
                        civ.cities,
                        if civ.human_in_file {
                            " · human in the file"
                        } else {
                            ""
                        },
                        match choice
                            .events
                            .get(choice.level)
                            .and_then(|e| e.get(choice.civ))
                        {
                            Some(Some(name)) => format!(" · {name}"),
                            _ => String::new(),
                        }
                    ),
                    style::TYPE_SMALL,
                    style::TEXT,
                ));
                let y = if self.loaded.is_some() {
                    draws.push(text(
                        212.,
                        y + 20.,
                        "Starting replaces the running game; save it first to keep it.",
                        style::TYPE_SMALL,
                        style::WARN,
                    ));
                    y + 16.
                } else {
                    y
                };
                draws.push(text(
                    212.,
                    y + 28.,
                    "Not supported yet (experimental entry):",
                    style::TYPE_BODY,
                    style::WARN,
                ));
                let mut lines: Vec<String> = Vec::new();
                if !choice.totpp.is_empty() && !choice.totpp_rules {
                    let left = choice.totpp.join(", ");
                    let line = format!(
                        "• Left out by your choice, though the scenario asks ToTPP for it: {left}"
                    );
                    lines.extend(wrap(&line, 80));
                }
                for gap in &p.gaps {
                    let original = choice.policy == AiPolicy::OriginalUnits1;
                    let gap = if original && gap == engine::scenario::ENGINE_OPPONENTS {
                        "The original's AI plays from the plans in the file; it seeks no alliances and \
                         trades no advances with you yet"
                    } else {
                        gap.as_str()
                    };
                    lines.extend(wrap(&format!("• {gap}"), 80));
                }
                let shown = lines.len().min(GAP_ROWS);
                for (i, line) in lines.iter().take(shown).enumerate() {
                    draws.push(text(
                        214.,
                        y + 52. + i as f64 * 19.,
                        line,
                        style::TYPE_SMALL,
                        style::TEXT,
                    ));
                }
                if lines.len() > shown {
                    draws.push(text(
                        214.,
                        y + 52. + shown as f64 * 19.,
                        &format!("+{} more lines", lines.len() - shown),
                        style::TYPE_SMALL,
                        style::TEXT_DIM,
                    ));
                }
            }
            _ => {}
        }
    }
}

/// Word-wraps `line` at `width` characters; continuation lines are indented.
fn wrap(line: &str, width: usize) -> Vec<String> {
    let mut out = Vec::new();
    let mut current = String::new();
    for word in line.split(' ') {
        if !current.is_empty() && current.chars().count() + 1 + word.chars().count() > width {
            out.push(std::mem::take(&mut current));
            current.push_str("   ");
        }
        if !current.is_empty() && !current.ends_with("   ") {
            current.push(' ');
        }
        current.push_str(word);
    }
    out.push(current);
    out
}
