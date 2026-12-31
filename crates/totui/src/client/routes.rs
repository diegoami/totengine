//! Science, rates and government routes (#196), shared by both adapters.
//!
//! Design: docs/ui/science-government-milestone.md. This file holds presentation
//! state only (draft shares, locks, which dialog is open). Every committed change
//! goes through an engine `Command`; required decisions (`Government`, rate
//! review, research) cannot be dismissed into the map.
use super::style;
use super::*;
use engine::rates::{max_rate, redistribute, Slider};

pub(super) const GOVERNMENTS: [&str; 7] = [
    "Anarchy",
    "Despotism",
    "Monarchy",
    "Communism",
    "Fundamentalism",
    "Republic",
    "Democracy",
];
const ROWS: [&str; 3] = ["Tax", "Luxury", "Science"];
/// Vertical step between Settings rows (seven rows fit above the footer note).
const SETTINGS_STEP: f64 = 52.;
/// The same of the nine City Report Options.
const REPORT_STEP: f64 = 44.;
/// Under the three Game Options.
const VOLUME_Y: f64 = 162. + 3. * SETTINGS_STEP;
const MUSIC_VOLUME_Y: f64 = 162. + 5. * SETTINGS_STEP;

/// A Game Option's row: the volume of the sounds stands between the third and the fourth, the music's under that.
fn option_y(row: usize) -> f64 {
    162. + (row + usize::from(row > 2) + usize::from(row > 3)) as f64 * SETTINGS_STEP
}

const OPTIONS_FORMAT: &str = "totengine-game-options 1";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum GameOption {
    MouseMove,
    EnterClosesCity,
    Sound,
    Music,
    Autosave,
}

/// The original's Game Options that have an effect here. Both start on, which
/// is how the client behaved without them. Client preferences: nothing here
/// reaches the engine or a checkpoint.
#[derive(serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct GameOptions {
    format: String,
    pub(super) mouse_move: bool,
    pub(super) enter_closes_city: bool,
    /// Files written before there was sound have neither.
    #[serde(default = "sound_is_on")]
    pub(super) sound: bool,
    /// 0 to 10.
    #[serde(default = "usual_volume")]
    pub(super) volume: u8,
    #[serde(default = "sound_is_on")]
    pub(super) music: bool,
    #[serde(default = "usual_music_volume")]
    pub(super) music_volume: u8,
    #[serde(default = "sound_is_on")]
    pub(super) autosave: bool,
    /// The City Report Options that are off, bit by bit in the original's order (`0x607642`).
    #[serde(default)]
    pub(super) silent: u16,
}

/// Below the sounds, which it is behind.
fn usual_music_volume() -> u8 {
    4
}

fn sound_is_on() -> bool {
    true
}

fn usual_volume() -> u8 {
    7
}

impl GameOptions {
    fn path(saves: &std::path::Path) -> Option<std::path::PathBuf> {
        saves.parent().map(|p| p.join("game-options.json"))
    }

    /// Any failure to read means the defaults.
    pub(super) fn load(saves: &std::path::Path) -> Self {
        Self::path(saves)
            .filter(|p| std::fs::metadata(p).is_ok_and(|m| m.len() <= 4096))
            .and_then(|p| std::fs::read(p).ok())
            .and_then(|bytes| serde_json::from_slice::<Self>(&bytes).ok())
            .filter(|o| o.format == OPTIONS_FORMAT)
            .unwrap_or_else(|| Self {
                format: OPTIONS_FORMAT.into(),
                mouse_move: true,
                enter_closes_city: true,
                sound: sound_is_on(),
                volume: usual_volume(),
                music: sound_is_on(),
                music_volume: usual_music_volume(),
                autosave: true,
                silent: 0,
            })
    }

    /// Write then rename; a failure leaves the previous file in place.
    pub(super) fn save(&self, saves: &std::path::Path) -> Result<(), String> {
        let path = Self::path(saves).ok_or("no options path")?;
        let text = serde_json::to_string(self).map_err(|e| e.to_string())?;
        let temp = path.with_extension("json.new");
        std::fs::create_dir_all(path.parent().ok_or("no parent")?)
            .and_then(|_| std::fs::write(&temp, text))
            .and_then(|_| std::fs::rename(&temp, &path))
            .map_err(|e| e.to_string())
    }
}

pub(super) fn government_name(id: u8) -> String {
    GOVERNMENTS
        .get(id as usize)
        .map_or_else(|| format!("Government {id}"), |n| (*n).into())
}

fn slider(row: usize) -> Slider {
    [Slider::Tax, Slider::Luxury, Slider::Science][row]
}

impl Client {
    pub(super) fn reply_to_talks(
        &mut self,
        decision: u64,
        reply: TalksReply,
    ) -> Result<(), String> {
        self.order(Command::ReplyToTalks { decision, reply })?;
        if reply == TalksReply::Leave && self.view().is_some_and(|v| v.decision.is_none()) {
            self.open_minister();
        }
        Ok(())
    }

    fn route_view(&self) -> Result<HumanView, String> {
        let v = self.view().ok_or("Start a game first")?;
        if v.phase != Phase::Human {
            return Err("Wait for your turn".into());
        }
        Ok(v)
    }

    /// Shift+T, or the required review after a government change.
    pub(super) fn open_rates(&mut self) -> Result<(), String> {
        let v = self.route_view()?;
        match &v.decision {
            Some(Decision::Rates { id, view, opening }) => {
                let modal = self.rates_modal(Some(*id), view.government, view.cap, *opening)?;
                self.open(modal);
            }
            Some(_) => return Err("Resolve the required choice first".into()),
            None => {
                let r = v.rates.ok_or("No rates for this civilization")?;
                let modal =
                    self.rates_modal(None, r.government, r.cap, [r.tax, r.luxury, r.science])?;
                self.open(modal);
                self.status =
                    "Rates: Left/Right change the selected share, L locks it, Enter applies."
                        .into();
            }
        }
        Ok(())
    }

    fn rates_modal(
        &self,
        review: Option<u64>,
        government: u8,
        cap: u8,
        opened: [u8; 3],
    ) -> Result<Modal, String> {
        let quote = self
            .loaded
            .as_ref()
            .and_then(|l| l.session.preview_rates(opened[2], opened[0]).ok());
        Ok(Modal::Rates {
            review,
            government,
            cap,
            draft: opened,
            opened,
            row: 0,
            quote,
        })
    }

    pub(super) fn rate_step(&mut self, row: usize, delta: i32) -> Result<(), String> {
        let Some(Modal::Rates {
            cap, draft, opened, ..
        }) = &self.modal
        else {
            return Err("No rates dialog".into());
        };
        let (cap, draft, opened) = (*cap, *draft, *opened);
        let value = (i32::from(draft[row]) + delta).clamp(0, i32::from(cap)) as u8;
        if value == draft[row] {
            return Err(format!(
                "{} is already at its {} limit",
                ROWS[row],
                if delta > 0 {
                    format!("{}%", u32::from(cap) * 10)
                } else {
                    "0%".into()
                }
            ));
        }
        let out = redistribute(cap, draft, opened, self.rate_locks, slider(row), value);
        if out == draft {
            return Err(
                "That share cannot move: the other shares are locked or at their limit".into(),
            );
        }
        let quote = self
            .loaded
            .as_ref()
            .and_then(|l| l.session.preview_rates(out[2], out[0]).ok());
        if let Some(Modal::Rates {
            draft,
            row: selected,
            quote: q,
            ..
        }) = &mut self.modal
        {
            *draft = out;
            *selected = row;
            *q = quote;
        }
        self.focus_button = row * 3;
        Ok(())
    }

    pub(super) fn rate_lock(&mut self, row: usize) {
        self.rate_locks[row] = !self.rate_locks[row];
        if let Some(Modal::Rates { row: selected, .. }) = &mut self.modal {
            *selected = row;
        }
    }

    /// Shift+R: the confirmation question; nothing changes until Yes.
    pub(super) fn open_revolution(&mut self) -> Result<(), String> {
        let v = self.route_view()?;
        if v.decision.is_some() {
            return Err("Resolve the required choice first".into());
        }
        if !v.revolution_available {
            return Err(match v.anarchy_choice_turn {
                Some(turn) => {
                    format!("Already in Anarchy; the government chooser opens on turn {turn}")
                }
                None => "A revolution is not available now".into(),
            });
        }
        self.open(Modal::Revolution);
        Ok(())
    }

    /// F6: a small read-only advisor with the goal chooser.
    pub(super) fn open_science(&mut self) -> Result<(), String> {
        self.route_view()?;
        self.open(Modal::Science);
        self.status = "PageUp and PageDown turn the list of advances; Esc closes.".into();
        Ok(())
    }

    pub(super) fn open_goal_list(&mut self) -> Result<(), String> {
        let v = self.route_view()?;
        self.open(Modal::Goal);
        self.choice = v.goal.map(|g| g as i32);
        if let Some(g) = v.goal {
            self.page = v.goal_choices.iter().position(|&a| a == g).unwrap_or(0) / 12;
        }
        Ok(())
    }

    pub(super) fn set_goal(&mut self, advance: Option<usize>) -> Result<(), String> {
        self.order(Command::Goal { advance })?;
        self.status = match advance {
            Some(a) => format!("Research goal: {}", self.tech_name(a)),
            None => "Research goal cleared".into(),
        };
        // `order` reopens a pending research prompt, whose suggestion now follows
        // the goal; otherwise return to the advisor.
        if !matches!(self.modal, Some(Modal::Research)) {
            self.open(Modal::Science);
        }
        Ok(())
    }

    /// Keys that only exist inside the new dialogs. `None` leaves the key to the
    /// generic modal handling.
    pub(super) fn route_key(&mut self, key: &str) -> Option<Result<(), String>> {
        let Some(Modal::Rates { row, .. }) = &self.modal else {
            return None;
        };
        let row = *row;
        match key {
            "ArrowUp" | "ArrowDown" => {
                let next = if key == "ArrowDown" {
                    (row + 1).min(2)
                } else {
                    row.saturating_sub(1)
                };
                if let Some(Modal::Rates { row, .. }) = &mut self.modal {
                    *row = next;
                }
                self.focus_button = next * 3;
                Some(Ok(()))
            }
            "ArrowLeft" => Some(self.rate_step(row, -1)),
            "ArrowRight" => Some(self.rate_step(row, 1)),
            "l" => {
                self.rate_lock(row);
                Some(Ok(()))
            }
            _ => None,
        }
    }

    /// Accept for the new dialogs. `Ok(None)` means "not mine"; `Ok(Some(true))`
    /// that the generic close and required-choice reopening should follow;
    /// `Ok(Some(false))` that this function already chose the next dialog.
    pub(super) fn route_accept(&mut self, modal: &Modal) -> Result<Option<bool>, String> {
        match modal {
            Modal::Rates {
                review,
                draft,
                opened,
                ..
            } => {
                let (science, tax) = (draft[2], draft[0]);
                match review {
                    Some(decision) => {
                        let Some(Decision::Rates { id, .. }) = self.view().and_then(|v| v.decision)
                        else {
                            return Err("Rate review changed".into());
                        };
                        if id != *decision {
                            return Err("Rate review changed".into());
                        }
                        self.order(Command::ReviewRates {
                            decision: id,
                            science,
                            tax,
                        })?;
                    }
                    None if draft == opened => {
                        self.status = "Rates unchanged".into();
                    }
                    None => self.order(Command::Rates { science, tax })?,
                }
                Ok(Some(true))
            }
            Modal::Retire(_) | Modal::Ending(_) => self.ending_accept(modal),
            Modal::LongMove { unit, .. } => {
                self.answer_long_move(*unit, true)?;
                Ok(Some(false))
            }
            Modal::Ransom { decision, .. } => {
                self.answer_ransom(*decision, true)?;
                Ok(Some(false))
            }
            Modal::Emissary { decision, .. } => {
                self.answer_emissary(*decision, true)?;
                Ok(Some(false))
            }
            Modal::Script(_) => {
                self.answer_script()?;
                Ok(Some(false))
            }
            Modal::Learn { items, .. } => {
                let chosen = self.choice.and_then(|c| u8::try_from(c).ok());
                let chosen = chosen.filter(|c| items.contains(c));
                self.learn(chosen.ok_or("Select an advance")?)?;
                Ok(Some(false))
            }
            Modal::Revolution => {
                self.order(Command::Revolution)?;
                self.status = "The old government has fallen. Anarchy has begun.".into();
                Ok(Some(true))
            }
            Modal::Government { decision } => {
                let Some(Decision::Government { id, .. }) = self.view().and_then(|v| v.decision)
                else {
                    return Err("Government decision changed".into());
                };
                if id != *decision {
                    return Err("Government decision changed".into());
                }
                let government = self.choice.ok_or("Select a government explicitly")?;
                self.order(Command::Government {
                    decision: id,
                    government: u8::try_from(government).map_err(|_| "Invalid government")?,
                })?;
                Ok(Some(true))
            }
            Modal::Science
            | Modal::Notice { .. }
            | Modal::Help
            | Modal::Contacts
            | Modal::ShipView(_)
            | Modal::PickMusic
            | Modal::Messages
            | Modal::Settings
            | Modal::CityReports
            | Modal::Options => Ok(Some(true)),
            Modal::Pedia { .. } => {
                self.pedia_accept()?;
                Ok(Some(false))
            }
            Modal::Report { family, .. } if !ledger::has_cities(*family) => Ok(Some(true)),
            Modal::Report { .. } => {
                self.report_open_city()?;
                Ok(Some(false))
            }
            Modal::Scenarios | Modal::OriginalSaves => Err("Choose a file from the list".into()),
            Modal::Talks => Err("Choose a conversation action".into()),
            Modal::OriginalSaveReport { .. } => {
                self.open_original_inspection(Modal::OriginalSaves);
                Ok(Some(false))
            }
            Modal::ScenarioStart(choice) => {
                if choice.seats_open {
                    self.start_watching(choice)?;
                } else if choice.page == brief::Page::Leader {
                    self.keep_leader()?;
                    return Ok(Some(false));
                } else if choice.page != brief::Page::Front {
                    let next = choice.next_page();
                    self.start_box_page(next);
                    return Ok(Some(false));
                } else {
                    self.start_scenario(choice)?;
                }
                Ok(Some(true))
            }
            Modal::WorldSeats => {
                self.watch_generated()?;
                Ok(Some(true))
            }
            Modal::Goal => {
                let goal = self.choice.ok_or("Select a goal explicitly")? as usize;
                self.set_goal(Some(goal))?;
                Ok(Some(false))
            }
            _ => Ok(None),
        }
    }

    /// Cancel/Escape for the new dialogs; `true` when handled here.
    pub(super) fn route_cancel(&mut self) -> bool {
        if matches!(self.modal, Some(Modal::Pedia { .. })) {
            return self.pedia_cancel();
        }
        let watching = self.watching();
        match &mut self.modal {
            Some(Modal::Rates {
                review: Some(_),
                draft,
                opened,
                ..
            }) => {
                *draft = *opened;
                let (science, tax) = (opened[2], opened[0]);
                let fresh = self
                    .loaded
                    .as_ref()
                    .and_then(|l| l.session.preview_rates(science, tax).ok());
                if let Some(Modal::Rates { quote, .. }) = &mut self.modal {
                    *quote = fresh;
                }
                self.status =
                    "Rates are required after a government change; Enter applies the shown split."
                        .into();
                true
            }
            Some(Modal::Government { .. }) => {
                self.status = "A government must be chosen; Anarchy continues until you do.".into();
                true
            }
            Some(Modal::Script(asked)) if asked.only_tells() => {
                self.modal = None;
                true
            }
            Some(Modal::Script(_)) => {
                self.status = "The scenario waits for your answer.".into();
                true
            }
            Some(Modal::Learn { .. }) => {
                self.status = "Choose an advance; the exchange is agreed.".into();
                true
            }
            Some(Modal::Rates { review: None, .. }) => {
                self.modal = None;
                self.status = "Rate changes discarded.".into();
                true
            }
            Some(Modal::Switch { .. }) => {
                self.keep_production();
                true
            }
            Some(Modal::Retire(_)) => {
                self.modal = None;
                self.status = "You do not retire.".into();
                true
            }
            Some(Modal::Ending(_)) if watching => {
                self.answer_result(false);
                true
            }
            Some(Modal::Ending(_)) => {
                self.modal = None;
                self.status = if self.view().is_some_and(|v| v.game_over.is_none()) {
                    result::PLAY_GOES_ON.into()
                } else {
                    self.game_over_line().into()
                };
                true
            }
            Some(Modal::Revolution) => {
                self.modal = None;
                self.status = "Revolution cancelled; your government is unchanged.".into();
                true
            }
            Some(Modal::Goal) => {
                self.open(Modal::Science);
                true
            }
            Some(
                Modal::Notice { .. }
                | Modal::Help
                | Modal::Contacts
                | Modal::ShipView(_)
                | Modal::PickMusic
                | Modal::Messages
                | Modal::Settings
                | Modal::CityReports
                | Modal::Options,
            ) => {
                self.modal = None;
                true
            }
            Some(Modal::Scenarios | Modal::OriginalSaves) => {
                self.modal = None;
                true
            }
            Some(Modal::ScenarioStart(choice)) if choice.seats_open => {
                self.choose_seat(seats::Choice::Back);
                self.focus_the_answer();
                true
            }
            Some(Modal::WorldSeats) => {
                self.choose_seat(seats::Choice::Back);
                true
            }
            Some(Modal::ScenarioStart(choice)) if choice.page != brief::Page::Front => {
                self.start_box_page(brief::Page::Front);
                true
            }
            Some(Modal::ScenarioStart(_)) => {
                if self.open_scenarios().is_err() {
                    self.modal = None;
                }
                true
            }
            Some(Modal::OriginalSaveReport { .. }) => {
                self.open_original_inspection(Modal::OriginalSaves);
                true
            }
            _ => false,
        }
    }

    pub(super) fn route_choices(&self, v: &HumanView) -> Option<Vec<(i32, String)>> {
        match &self.modal {
            Some(Modal::Script(asked)) => Some(asked.choices()),
            Some(Modal::Government { .. }) => {
                let Some(Decision::Government { eligible, .. }) = &v.decision else {
                    return Some(Vec::new());
                };
                Some(
                    eligible
                        .iter()
                        .map(|&g| {
                            (
                                i32::from(g),
                                format!(
                                    "{} — each share up to {}%",
                                    self.government_word(g),
                                    u32::from(max_rate(g)) * 10
                                ),
                            )
                        })
                        .collect(),
                )
            }
            Some(Modal::Goal) => Some(
                v.goal_choices
                    .iter()
                    .map(|&a| {
                        let mark = if v.goal == Some(a) {
                            " (current goal)"
                        } else {
                            ""
                        };
                        (a as i32, format!("{}{mark}", self.tech_name(a)))
                    })
                    .collect(),
            ),
            _ => None,
        }
    }

    pub(super) fn route_buttons(&self, modal: &Modal) -> Vec<Button> {
        let mut b = Vec::new();
        let mut add = |x, y, w, h, label: String, action| {
            b.push(Button {
                x,
                y,
                w,
                h,
                label,
                action,
            })
        };
        match modal {
            Modal::Rates { .. } => {
                for (row, &locked) in self.rate_locks.iter().enumerate() {
                    let y = 178. + row as f64 * 64.;
                    add(676., y, 40., 30., "−".into(), Action::RateStep(row, -1));
                    add(722., y, 40., 30., "+".into(), Action::RateStep(row, 1));
                    add(
                        768.,
                        y,
                        68.,
                        30.,
                        if locked { "Locked" } else { "Lock" }.into(),
                        Action::RateLock(row),
                    );
                }
            }
            Modal::PickMusic => {
                for (i, (track, name)) in self.tracks().into_iter().enumerate() {
                    let (x, y) = (212. + (i % 2) as f64 * 304., 172. + (i / 2) as f64 * 42.);
                    add(x, y, 296., 34., name.into(), Action::PickMusic(Some(track)));
                }
            }
            Modal::Contacts => {
                for (x, y, label, action) in self.minister_buttons() {
                    add(x, y, 110., 30., label, action);
                }
            }
            Modal::Talks => {
                if let Some(Decision::Talks { id, stage, .. }) =
                    self.view().and_then(|v| v.decision)
                {
                    let actions: &[(&str, TalksReply)] = match stage {
                        TalksStage::Topics => &[
                            ("Leave talks", TalksReply::Leave),
                            ("Review peace proposal", TalksReply::PreviewPeace),
                        ],
                        TalksStage::Proposal => &[
                            ("Back to topics", TalksReply::Back),
                            ("Send peace proposal", TalksReply::OfferPeace),
                        ],
                        TalksStage::Accepted | TalksStage::Refused => {
                            &[("Return to contacts", TalksReply::Leave)]
                        }
                    };
                    for (i, &(label, reply)) in actions.iter().enumerate() {
                        add(
                            212. + 260. * i as f64,
                            595.,
                            240.,
                            40.,
                            label.into(),
                            Action::ReplyToTalks(id, reply),
                        );
                    }
                }
            }
            Modal::Settings => {
                for (i, (e, label, on)) in self.settings_rows().into_iter().enumerate() {
                    add(
                        212.,
                        162. + i as f64 * SETTINGS_STEP,
                        600.,
                        30.,
                        format!("[{}] {label}", if on { "x" } else { " " }),
                        Action::Toggle(e),
                    );
                }
            }
            Modal::CityReports => {
                for (i, (bit, label)) in self.report_options().into_iter().enumerate() {
                    let mark = if self.report_is_off(bit) { " " } else { "x" };
                    let y = 162. + i as f64 * REPORT_STEP;
                    let switch = Action::ToggleReport(bit);
                    add(212., y, 600., 30., format!("[{mark}] {label}"), switch);
                }
            }
            Modal::Options => {
                for (i, (option, label, on)) in self.option_rows().into_iter().enumerate() {
                    add(
                        212.,
                        option_y(i),
                        600.,
                        30.,
                        format!("[{}] {label}", if on { "x" } else { " " }),
                        Action::ToggleOption(option),
                    );
                }
                for (x, label, by) in [(212., "Quieter", -1), (342., "Louder", 1)] {
                    add(x, VOLUME_Y, 120., 30., label.into(), Action::Volume(by));
                    let music = Action::MusicVolume(by);
                    add(x, MUSIC_VOLUME_Y, 120., 30., label.into(), music);
                }
                let test = "Test sound".into();
                add(692., VOLUME_Y, 120., 30., test, Action::TestSound);
                let label = "City report options…".into();
                add(212., option_y(5), 600., 30., label, Action::CityReports);
            }
            Modal::Messages => {
                if self.notice_log.len() > super::MESSAGE_ROWS {
                    add(212., 529., 120., 28., "Newer".into(), Action::Page(-1));
                    add(342., 529., 120., 28., "Older".into(), Action::Page(1));
                }
            }
            Modal::Science => {
                for sb in self.science_buttons() {
                    add(sb.x, sb.y, sb.w, sb.h, sb.label, sb.action);
                }
            }
            _ => (),
        }
        b
    }

    /// Enhancement toggles in display order: (toggle, label, current state).
    fn settings_rows(&self) -> Vec<(super::Enhancement, &'static str, bool)> {
        use super::Enhancement;
        vec![
            (
                Enhancement::NoticeOverlay,
                "New-messages overlay on the map",
                self.enhancements.notice_overlay,
            ),
            (
                Enhancement::ConfirmMoves,
                "Confirm every move",
                self.enhancements.confirm_moves,
            ),
            (
                Enhancement::MapTooltips,
                "Map tooltips",
                self.enhancements.map_tooltips,
            ),
            (
                Enhancement::PathPreview,
                "Path preview with turn counts",
                self.enhancements.path_preview,
            ),
            (
                Enhancement::GoalEstimates,
                "Goal estimates in the science advisor",
                self.enhancements.goal_estimates,
            ),
            (
                Enhancement::OrderStrip,
                "Order buttons under the map",
                self.enhancements.order_strip,
            ),
            (
                Enhancement::MessageDock,
                "Message log panel",
                self.enhancements.message_dock,
            ),
        ]
    }

    /// Game Options rows in the original's order (`@GAMEOPTIONS`).
    fn option_rows(&self) -> [(GameOption, &'static str, bool); 5] {
        [
            (
                GameOption::MouseMove,
                "Move units with the mouse",
                self.options.mouse_move,
            ),
            (
                GameOption::EnterClosesCity,
                "Enter closes the city window",
                self.options.enter_closes_city,
            ),
            (
                GameOption::Sound,
                "Sound effects (Shift+S)",
                self.options.sound,
            ),
            (GameOption::Music, "Music (Shift+M)", self.options.music),
            (
                GameOption::Autosave,
                "Autosave each turn",
                self.options.autosave,
            ),
        ]
    }

    fn option_draws(&self, draws: &mut Vec<Draw>) {
        for (i, line) in [
            "A click beside the selected unit, or a drag, moves it. Keys always move.",
            "Enter on a newly opened city window closes it. Esc always closes it.",
            "The sounds of your installation and of the scenario.",
            "MP3 files of the scenario's folder Music, or of the installation's.",
            "This turn and the one before, in two files of their own: \"….auto\" in the list of saves.",
        ]
        .iter()
        .enumerate()
        {
            draws.push(text(
                222.,
                option_y(i) + 34.,
                line,
                style::TYPE_SMALL,
                style::TEXT_DIM,
            ));
        }
        for (y, volume) in [
            (VOLUME_Y, self.options.volume),
            (MUSIC_VOLUME_Y, self.options.music_volume),
        ] {
            draws.push(text(
                470.,
                y + 7.,
                &format!("Volume {} of 10", volume.min(10)),
                style::TYPE_BODY,
                style::TEXT,
            ));
        }
        draws.push(text(
            212.,
            MUSIC_VOLUME_Y + 2.8 * SETTINGS_STEP,
            "Saved beside your saves for both clients.",
            style::TYPE_SMALL,
            style::TEXT,
        ));
    }

    pub(super) fn toggle_option(&mut self, option: GameOption) {
        let (flag, name) = match option {
            GameOption::Sound => return self.switch_sound(),
            GameOption::Music => return self.switch_music(),
            GameOption::Autosave => (&mut self.options.autosave, "Autosave each turn"),
            GameOption::MouseMove => (&mut self.options.mouse_move, "Mouse movement"),
            GameOption::EnterClosesCity => (
                &mut self.options.enter_closes_city,
                "Enter closes the city window",
            ),
        };
        *flag = !*flag;
        let state = if *flag { "on" } else { "off" };
        self.status = match self.options.save(&self.saves) {
            Ok(()) => format!("{name}: {state}."),
            Err(why) => format!("{name}: {state} for this session (not saved: {why})."),
        };
    }

    fn settings_draws(&self, draws: &mut Vec<Draw>) {
        let explain = [
            "Lists a turn's new notices over the map, with Open messages and Dismiss.",
            "Asks before every unit move; attacks and captures always ask.",
            "Resting the pointer on a known tile describes its terrain, city and units.",
            "With a unit selected, a resting pointer shows the known route and its turns.",
            "F6 shows the path to your goal with a turn estimate, and sorts advances.",
            "Buttons for the selected unit's orders, with their keys; the map gets shorter.",
            "The latest messages stay visible beside the map, with a link to the full log.",
        ];
        for (i, line) in explain.iter().enumerate() {
            draws.push(text(
                222.,
                196. + i as f64 * SETTINGS_STEP,
                line,
                style::TYPE_SMALL,
                style::TEXT_DIM,
            ));
        }
        for (i, line) in [
            "These change the client, never the game: checkpoints, recordings and",
            "rules are unaffected. Saved beside your saves for both clients.",
        ]
        .iter()
        .enumerate()
        {
            draws.push(text(
                212.,
                540. + i as f64 * 18.,
                line,
                style::TYPE_SMALL,
                style::TEXT,
            ));
        }
    }

    /// The message log (#284): newest first, one page of rows.
    fn message_draws(&self, draws: &mut Vec<Draw>) {
        let rows = super::MESSAGE_ROWS;
        if self.notice_log.is_empty() {
            draws.push(text(
                212.,
                170.,
                "No messages yet. Each turn's notices are kept here.",
                style::TYPE_BODY,
                style::TEXT,
            ));
            return;
        }
        let pages = self.notice_log.len().div_ceil(rows);
        draws.push(text(
            700.,
            132.,
            &format!("page {}/{}", self.page + 1, pages),
            style::TYPE_SMALL,
            style::TEXT,
        ));
        for (i, (turn, line)) in self
            .notice_log
            .iter()
            .rev()
            .skip(self.page * rows)
            .take(rows)
            .enumerate()
        {
            let y = 166. + i as f64 * 22.;
            draws.push(text(
                212.,
                y,
                &format!("Turn {turn}"),
                style::TYPE_SMALL,
                style::GOLD,
            ));
            draws.push(text(300., y, line, style::TYPE_SMALL, style::TEXT));
        }
        draws.push(text(
            212.,
            570.,
            "Kept for this session only; checkpoints do not store messages.",
            style::TYPE_SMALL,
            style::TEXT_DIM,
        ));
    }

    pub(super) fn revolution_lines(&self) -> Vec<String> {
        let turn = self.view().and_then(|v| v.revolution_choice_turn);
        let when = turn.map_or_else(
            || "when Anarchy ends".to_string(),
            |t| format!("on turn {t}"),
        );
        vec![
            "Overthrow your government?".into(),
            "Anarchy begins at once: each rate is limited to 60%.".into(),
            format!("You will choose a new government {when}."),
            "Until then play continues under Anarchy.".into(),
        ]
    }

    pub(super) fn route_draws(&self, modal: &Modal, draws: &mut Vec<Draw>) {
        // Settings also opens from the setup screen, before any game exists.
        if matches!(modal, Modal::Settings) {
            self.settings_draws(draws);
            return;
        }
        if matches!(modal, Modal::Options) {
            self.option_draws(draws);
            return;
        }
        if matches!(
            modal,
            Modal::Scenarios
                | Modal::ScenarioStart(_)
                | Modal::WorldSeats
                | Modal::OriginalSaves
                | Modal::OriginalSaveReport { .. }
        ) {
            self.scenario_draws(modal, draws);
            return;
        }
        let Some(v) = self.view() else { return };
        let line = |draws: &mut Vec<Draw>, y: f64, s: &str, size: u32, color: &str| {
            draws.push(text(212., y, s, size, color));
        };
        match modal {
            Modal::Retire(_)
            | Modal::Switch { .. }
            | Modal::LongMove { .. }
            | Modal::Ransom { .. }
            | Modal::Emissary { .. }
            | Modal::Ending(_) => self.ending_draws(modal, draws),
            Modal::Script(asked) => self.script_draws(asked, draws),
            Modal::Contacts => self.minister_draws(&v, draws),
            Modal::ShipView(view) => self.ship_view_draws(view, draws),
            Modal::Talks => {
                if let Some(Decision::Talks { other, stage, .. }) = v.decision {
                    let name = v
                        .contacts
                        .iter()
                        .find(|c| c.civilization == other)
                        .map(|c| c.name.as_str())
                        .unwrap_or("Contact");
                    line(draws, 177., name, style::TYPE_BODY, style::TEXT_BRIGHT);
                    let message = match stage {
                        TalksStage::Topics => "Unconditional peace is available for discussion.",
                        TalksStage::Proposal => {
                            "Send a proposal to end the war without payments or exchanges."
                        }
                        TalksStage::Accepted => {
                            "The proposal was accepted. Both sides now have a peace treaty."
                        }
                        TalksStage::Refused => "The proposal was refused. The war continues.",
                    };
                    line(draws, 220., message, style::TYPE_SMALL, style::TEXT);
                    line(
                        draws,
                        255.,
                        &format!("Opponent response policy {}", engine::human::PEACE_POLICY),
                        style::TYPE_SMALL,
                        style::TEXT_DIM,
                    );
                }
            }
            Modal::Rates {
                review,
                government,
                cap,
                draft,
                row,
                quote,
                ..
            } => {
                line(
                    draws,
                    151.,
                    &format!(
                        "{} · each share at most {}% · the three total 100%",
                        self.government_word(*government),
                        u32::from(*cap) * 10
                    ),
                    style::TYPE_SMALL,
                    style::TEXT,
                );
                for (i, name) in ROWS.iter().enumerate() {
                    let y = 178. + i as f64 * 64.;
                    if i == *row {
                        draws.push(rect(206., y - 6., 636., 42., style::SELECT));
                    }
                    line(draws, y + 6., name, style::TYPE_BODY, style::TEXT_BRIGHT);
                    for cell in 0..10u8 {
                        let color = if cell < draft[i] {
                            style::GOLD
                        } else if cell < *cap {
                            "#2c3326"
                        } else {
                            "#171b14"
                        };
                        draws.push(rect(330. + f64::from(cell) * 28., y + 2., 25., 22., color));
                    }
                    draws.push(text(
                        620.,
                        y + 6.,
                        &format!("{}%", u32::from(draft[i]) * 10),
                        style::TYPE_BODY,
                        style::TEXT_FIELD,
                    ));
                }
                if let Some(q) = quote {
                    line(
                        draws,
                        384.,
                        &format!(
                            "Treasury {} · taxes +{} · upkeep −{} · net {:+} per turn",
                            q.treasury,
                            q.taxes,
                            q.maintenance,
                            q.net_income()
                        ),
                        style::TYPE_BODY,
                        style::TEXT,
                    );
                    line(
                        draws,
                        414.,
                        &format!(
                            "Science {} per turn · luxury {}",
                            q.science_output, q.luxuries
                        ),
                        style::TYPE_BODY,
                        style::TEXT,
                    );
                    if q.disorder_cities > 0 {
                        line(
                            draws,
                            444.,
                            &format!("{} city(ies) would be in disorder", q.disorder_cities),
                            style::TYPE_BODY,
                            style::WARN,
                        );
                    }
                }
                let (hint, color) = if review.is_some() {
                    (
                        "Required after the government change · Enter applies · Esc resets the split",
                        style::WARN,
                    )
                } else {
                    (
                        "Up/Down row · Left/Right change · L lock · Enter applies · Esc discards",
                        style::TEXT,
                    )
                };
                line(draws, 500., hint, style::TYPE_SMALL, color);
                if self.rate_locks.iter().any(|l| *l) {
                    line(
                        draws,
                        524.,
                        "Locked shares keep their value while the others move.",
                        style::TYPE_SMALL,
                        style::TEXT,
                    );
                }
            }
            Modal::Help => help_draws(draws),
            Modal::Messages => self.message_draws(draws),
            Modal::Settings | Modal::Options | Modal::CityReports => {}
            Modal::Government { .. } => {
                line(
                    draws,
                    151.,
                    "Choose your new government · required · Esc keeps this open",
                    style::TYPE_SMALL,
                    style::WARN,
                );
            }
            Modal::Learn { .. } => {
                line(
                    draws,
                    151.,
                    "Arrow keys select · Enter takes the advance · one must be taken",
                    style::TYPE_SMALL,
                    style::WARN,
                );
            }
            Modal::Science => self.science_draws(draws, &v),
            Modal::Goal => {
                line(
                    draws,
                    151.,
                    "Arrow keys select · Enter sets the goal · Esc returns to the advisor",
                    style::TYPE_SMALL,
                    style::TEXT,
                );
            }
            _ => (),
        }
    }
}

/// The keyboard help overlay (#284): two columns of key / meaning pairs.
/// Original Civilization II keys come first; our additions are marked.
pub(super) const HELP: [&[(&str, &str)]; 2] = [
    &[
        ("Map", ""),
        ("v", "Moving / Viewing"),
        ("1-9, arrows", "Move unit (Moving)"),
        ("Arrows", "Scroll map (Viewing)"),
        ("b", "Found a city"),
        ("w", "Wait: unit comes back"),
        ("Space", "Skip this unit"),
        ("f", "Fortify"),
        ("s", "Sleep until woken"),
        ("g", "Go To: pick a city"),
        ("h", "Home city: the city here"),
        ("r i m o", "Road, irrigate, mine, transform"),
        ("e / p", "Airbase / clean pollution"),
        ("Shift+D", "Disband (asks first)"),
        ("a", "Activate unit at cursor"),
        ("c", "Center on unit"),
        ("z / x", "Zoom in / out"),
        ("Shift+Z", "Standard zoom"),
        ("Ctrl+Z", "Max zoom in"),
        ("Shift+X / Ctrl+X", "Medium / max zoom out"),
        ("Ctrl+G", "Show / hide the map grid"),
        ("t", "Show hidden terrain"),
        ("Shift+C", "Find City"),
        ("Ctrl+N", "End turn"),
        ("Ctrl+S / L", "Save / load checkpoint"),
        ("", ""),
        ("Orders", ""),
        ("Shift+P", "Pillage (menu from 2 things)"),
    ],
    &[
        ("Advisors", ""),
        ("F1", "City Status"),
        ("F2", "Defense Minister"),
        ("F3", "Foreign Minister"),
        ("F4", "Attitude Advisor"),
        ("F5", "Trade Advisor"),
        ("F6", "Science Advisor"),
        ("F7", "Wonders"),
        ("F8", "Top 5 Cities"),
        ("F9", "Civilization Score"),
        ("F11", "Demographics"),
        ("Shift+T", "Tax / lux / science rates"),
        ("Shift+R", "Revolution"),
        ("Ctrl+R", "Retire (asks first)"),
        ("Shift+S / M", "Sound / music on or off"),
        ("", ""),
        ("Dialogs", ""),
        ("Arrows", "Select"),
        ("Enter / Esc", "Accept / cancel"),
        ("Tab", "Move button focus"),
        ("F10", "Menu bar (arrows, Enter)"),
        ("?", "This help (our addition)"),
        ("", ""),
        ("Mouse", ""),
        ("Shift+drag", "Go To the released tile"),
        ("", ""),
        ("City window", ""),
        ("PgUp / PgDn", "Previous / next city"),
        ("Arrows", "Pick a tile"),
        ("Space", "Toggle its worker"),
        ("Esc", "Back to the map"),
    ],
];

/// The first row's y, the last row's largest y (the dialog's two Close buttons start at y 595 and are drawn over the rows) and the widest row pitch of the help overlay.
const HELP_TOP: f64 = 158.;
const HELP_BOTTOM: f64 = 578.;
const HELP_PITCH: f64 = 22.;

/// The row pitch that keeps the longest column above the Close buttons (v0.27.0 review, #742 and #743).
fn help_pitch() -> f64 {
    let rows = HELP.iter().map(|c| c.len()).max().unwrap_or(1).max(2);
    HELP_PITCH.min((HELP_BOTTOM - HELP_TOP) / (rows - 1) as f64)
}

fn help_draws(draws: &mut Vec<Draw>) {
    let pitch = help_pitch();
    for (col, rows) in HELP.iter().enumerate() {
        let x = 212. + col as f64 * 305.;
        for (i, (key, meaning)) in rows.iter().enumerate() {
            let y = HELP_TOP + i as f64 * pitch;
            if meaning.is_empty() {
                draws.push(text(x, y, key, style::TYPE_SMALL, style::TEXT_BRIGHT));
            } else {
                draws.push(text(x, y, key, style::TYPE_SMALL, style::GOLD));
                draws.push(text(x + 92., y, meaning, style::TYPE_SMALL, style::TEXT));
            }
        }
    }
}
