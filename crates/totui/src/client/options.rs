//! "Game Options" (`@GAMEOPTIONS`, `0x4bb535`): the original's rows in its own order and words, each a bit of the word
//! `0x60763a`. They are the person's, not the game's: kept beside the saves for both clients, and nothing of them reaches the
//! engine or a checkpoint. What each does here where the client is another than the original's is told below its row.

use super::*;

const FORMAT: &str = "totengine-game-options 1";
const ROW: f64 = 21.5;
const TOP: f64 = 158.;
/// Under the rows: the two pages that belong to them, then what the framed row does.
const PAGES: f64 = 508.;
const TOLD: f64 = 546.;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum GameOption {
    Sound,
    Music,
    WaitAtEnd,
    Autosave,
    ShowEnemies,
    NoPause,
    FastSlide,
    Battles,
    BattleOdds,
    AskAttacks,
    Tutorial,
    MouseMove,
    EnterClosesCity,
    /// Of the Graphic Options (`@BUILDGRAPHICOPTIONS`, `0x4bb7f6`).
    PediaForAdvances,
    /// Ours: the boxes with a picture for great news ([`great`]).
    GreatNews,
    /// Ours: what the next turn will bring the cities ([`warnings`]).
    Warnings,
}

/// Each with its row in the original's box, our words for it and what it does.
const ROWS: [(GameOption, usize, &str, &str); 16] = [
    (
        GameOption::Sound,
        0,
        "Sound Effects",
        "The sounds of your installation and of the scenario (Shift+S).",
    ),
    (
        GameOption::Music,
        1,
        "Music",
        "MP3 files of the scenario's folder Music, or of the installation's (Shift+M).",
    ),
    (
        GameOption::WaitAtEnd,
        2,
        "Always wait at end of turn.",
        "Off: the turn ends by itself after the last unit has moved. If none could move, it waits.",
    ),
    (
        GameOption::Autosave,
        3,
        "Autosave each turn.",
        "This turn and the one before, in two files of their own: \"….auto\" in the list of saves.",
    ),
    (
        GameOption::ShowEnemies,
        4,
        "Show enemy moves.",
        "The map goes to each foreign unit that moves in your sight while the others play.",
    ),
    (
        GameOption::NoPause,
        5,
        "No pause after enemy moves.",
        "The next move follows at once; for moves that are shown.",
    ),
    (
        GameOption::FastSlide,
        6,
        "Fast piece slide.",
        "A unit that is shown is quicker on its way to the next square.",
    ),
    (
        GameOption::Battles,
        OURS,
        "Show battles blow by blow.",
        "Off: only what came of a battle is said at its square. A key or click skips one.",
    ),
    (
        GameOption::BattleOdds,
        OURS,
        "Show the odds before an attack.",
        "Beside an enemy near your unit, when the pointer rests there: the chance to win, and why.",
    ),
    (
        GameOption::AskAttacks,
        OURS,
        "Ask before every attack.",
        "Also before an undefended city is taken. Off: only where the original asks.",
    ),
    (
        GameOption::Tutorial,
        8,
        "Tutorial help.",
        "Lessons for a beginner, each once in a game when it is of use.",
    ),
    (
        GameOption::MouseMove,
        9,
        "Move units w/ mouse (cursor arrows).",
        "A click beside the selected unit, or a drag, moves it. Keys always move.",
    ),
    (
        GameOption::EnterClosesCity,
        10,
        "ENTER key closes City Screen.",
        "Enter on a newly opened city window closes it. Esc always closes it.",
    ),
    (
        GameOption::PediaForAdvances,
        GRAPHIC + 1,
        "Civilopedia for Advances",
        "A Graphic Option of the original's: each new advance opens its page.",
    ),
    (
        GameOption::GreatNews,
        OURS,
        "Pictures for great news",
        "A box for a city lost or taken, a wonder, a civil war, a people destroyed. Off: the list tells it.",
    ),
    (
        GameOption::Warnings,
        OURS,
        "Warn of what the next turn brings the cities.",
        "In the list, as a turn begins: hunger, disorder, a limit to growth, nothing left to build.",
    ),
];

/// Rows from here on are those of the Graphic Options. Three have no meaning here: the clients have still pictures of units
/// and terrain, and talk in small boxes over the map instead of a diplomacy screen.
const GRAPHIC: usize = 100;
/// The original has no such option.
const OURS: usize = 1000;

#[derive(serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct GameOptions {
    format: String,
    pub(super) mouse_move: bool,
    pub(super) enter_closes_city: bool,
    /// Files written before there was sound have neither.
    #[serde(default = "on")]
    pub(super) sound: bool,
    /// 0 to 10.
    #[serde(default = "usual_volume")]
    pub(super) volume: u8,
    #[serde(default = "on")]
    pub(super) music: bool,
    #[serde(default = "usual_music_volume")]
    pub(super) music_volume: u8,
    #[serde(default = "on")]
    pub(super) autosave: bool,
    /// The City Report Options that are off, bit by bit in the original's order (`0x607642`).
    #[serde(default)]
    pub(super) silent: u16,
    #[serde(default = "on")]
    pub(super) wait_at_end: bool,
    #[serde(default = "on")]
    pub(super) great_news: bool,
    /// Such a box closes by itself.
    #[serde(default = "on")]
    pub(super) great_moment: bool,
    #[serde(default = "on")]
    pub(super) warnings: bool,
    #[serde(default)]
    pub(super) show_enemies: bool,
    #[serde(default)]
    pub(super) no_pause: bool,
    #[serde(default)]
    pub(super) fast_slide: bool,
    #[serde(default = "on")]
    pub(super) battles: bool,
    #[serde(default = "on")]
    pub(super) battle_odds: bool,
    #[serde(default)]
    pub(super) ask_attacks: bool,
    #[serde(default)]
    pub(super) tutorial: bool,
    #[serde(default)]
    pub(super) pedia_for_advances: bool,
}

/// Below the sounds, which it is behind.
fn usual_music_volume() -> u8 {
    4
}

fn on() -> bool {
    true
}

fn usual_volume() -> u8 {
    7
}

/// What becomes of the boxes with a picture for great news.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum GreatNews {
    Wait,
    Moment,
    Not,
}

impl GameOptions {
    pub(super) fn great(&self) -> GreatNews {
        match (self.great_news, self.great_moment) {
            (false, _) => GreatNews::Not,
            (true, true) => GreatNews::Moment,
            (true, false) => GreatNews::Wait,
        }
    }

    pub(super) fn set_great(&mut self, how: GreatNews) {
        (self.great_news, self.great_moment) = (how != GreatNews::Not, how == GreatNews::Moment);
    }

    fn path(saves: &Path) -> Option<PathBuf> {
        saves.parent().map(|p| p.join("game-options.json"))
    }

    /// Any failure to read means the defaults, by which the client does as it did before there was a choice.
    pub(super) fn load(saves: &Path) -> Self {
        Self::path(saves)
            .filter(|p| std::fs::metadata(p).is_ok_and(|m| m.len() <= 4096))
            .and_then(|p| std::fs::read(p).ok())
            .and_then(|bytes| serde_json::from_slice::<Self>(&bytes).ok())
            .filter(|o| o.format == FORMAT)
            .unwrap_or_else(|| Self {
                format: FORMAT.into(),
                mouse_move: true,
                enter_closes_city: true,
                sound: true,
                volume: usual_volume(),
                music: true,
                music_volume: usual_music_volume(),
                autosave: true,
                silent: 0,
                wait_at_end: true,
                show_enemies: false,
                no_pause: false,
                fast_slide: false,
                battles: true,
                battle_odds: true,
                ask_attacks: false,
                tutorial: false,
                pedia_for_advances: false,
                great_news: true,
                great_moment: true,
                warnings: true,
            })
    }

    /// Write then rename; a failure leaves the previous file in place.
    pub(super) fn save(&self, saves: &Path) -> Result<(), String> {
        let path = Self::path(saves).ok_or("no options path")?;
        let text = serde_json::to_string(self).map_err(|e| e.to_string())?;
        let temp = path.with_extension("json.new");
        std::fs::create_dir_all(path.parent().ok_or("no parent")?)
            .and_then(|_| std::fs::write(&temp, text))
            .and_then(|_| std::fs::rename(&temp, &path))
            .map_err(|e| e.to_string())
    }

    fn flag(&mut self, option: GameOption) -> &mut bool {
        match option {
            GameOption::Sound => &mut self.sound,
            GameOption::Music => &mut self.music,
            GameOption::WaitAtEnd => &mut self.wait_at_end,
            GameOption::Autosave => &mut self.autosave,
            GameOption::ShowEnemies => &mut self.show_enemies,
            GameOption::NoPause => &mut self.no_pause,
            GameOption::FastSlide => &mut self.fast_slide,
            GameOption::Battles => &mut self.battles,
            GameOption::BattleOdds => &mut self.battle_odds,
            GameOption::AskAttacks => &mut self.ask_attacks,
            GameOption::Tutorial => &mut self.tutorial,
            GameOption::MouseMove => &mut self.mouse_move,
            GameOption::EnterClosesCity => &mut self.enter_closes_city,
            GameOption::PediaForAdvances => &mut self.pedia_for_advances,
            GameOption::GreatNews => &mut self.great_news,
            GameOption::Warnings => &mut self.warnings,
        }
    }
}

impl Client {
    fn is_on(&self, option: GameOption) -> bool {
        let o = &self.options;
        match option {
            GameOption::Sound => o.sound,
            GameOption::Music => o.music,
            GameOption::WaitAtEnd => o.wait_at_end,
            GameOption::Autosave => o.autosave,
            GameOption::ShowEnemies => o.show_enemies,
            GameOption::NoPause => o.no_pause,
            GameOption::FastSlide => o.fast_slide,
            GameOption::Battles => o.battles,
            GameOption::BattleOdds => o.battle_odds,
            GameOption::AskAttacks => o.ask_attacks,
            GameOption::Tutorial => o.tutorial,
            GameOption::MouseMove => o.mouse_move,
            GameOption::EnterClosesCity => o.enter_closes_city,
            GameOption::PediaForAdvances => o.pedia_for_advances,
            GameOption::GreatNews => o.great_news,
            GameOption::Warnings => o.warnings,
        }
    }

    /// The rows by name, in the installation's words where it has them.
    fn option_names(&self) -> Vec<(GameOption, String)> {
        let native = self.game_box("GAMEOPTIONS").map(|b| b.options);
        let native = native.filter(|rows| rows.len() == 11).unwrap_or_default();
        // A box of plain lines.
        let graphic = self.game_box("BUILDGRAPHICOPTIONS").map(|b| b.text);
        let graphic = graphic.unwrap_or_default();
        let named = |&(option, row, ours, _): &(GameOption, usize, &str, &str)| {
            let words = match row.checked_sub(GRAPHIC) {
                Some(row) => graphic.get(row).cloned(),
                None => native.get(row).cloned(),
            };
            let words = words.unwrap_or_else(|| ours.into());
            (option, words.trim_end_matches('.').to_string())
        };
        ROWS.iter().map(named).collect()
    }

    pub(super) fn option_buttons(&self) -> Vec<Button> {
        let button = |x, y, w, label: String, action| Button {
            x,
            y,
            w,
            h: ROW - 2.,
            label,
            action,
        };
        let mut b = Vec::new();
        let mut volumes = Vec::new();
        for (i, (option, name)) in self.option_names().into_iter().enumerate() {
            let y = TOP + i as f64 * ROW;
            let mark = if self.is_on(option) { "x" } else { " " };
            let volume: Option<fn(i8) -> Action> = match option {
                GameOption::Sound => Some(Action::Volume),
                GameOption::Music => Some(Action::MusicVolume),
                _ => None,
            };
            let wide = if volume.is_some() { 260. } else { 600. };
            let toggle = Action::ToggleOption(option);
            b.push(button(212., y, wide, format!("[{mark}] {name}"), toggle));
            if let Some(volume) = volume {
                volumes.push(button(482., y, 80., "Quieter".into(), volume(-1)));
                volumes.push(button(568., y, 80., "Louder".into(), volume(1)));
            }
        }
        volumes.push(button(732., TOP, 80., "Test".into(), Action::TestSound));
        b.extend(volumes);
        let reports = "City report options…".into();
        b.push(button(212., PAGES, 294., reports, Action::CityReports));
        b.push(button(
            518.,
            PAGES,
            294.,
            "Colours…".into(),
            Action::Colours,
        ));
        b
    }

    pub(super) fn option_draws(&self, draws: &mut Vec<Draw>) {
        for (row, volume) in [self.options.volume, self.options.music_volume]
            .into_iter()
            .enumerate()
        {
            let y = TOP + row as f64 * ROW + 6.;
            let words = format!("{} of 10", volume.min(10));
            draws.push(text(658., y, &words, style::TYPE_SMALL, style::text()));
        }
        let buttons = self.buttons();
        let framed = buttons.get(self.focus_button).map(|b| &b.action);
        let told = ROWS.iter().find_map(|&(option, _, _, told)| {
            let this = matches!(framed, Some(Action::ToggleOption(o)) if *o == option);
            this.then_some(told)
        });
        let told = told.unwrap_or("Saved beside your saves for both clients.");
        draws.push(text(212., TOLD, told, style::TYPE_SMALL, style::text_dim()));
    }

    pub(super) fn toggle_option(&mut self, option: GameOption) {
        // Its row has the frame then, and what it does is told below.
        let this = |b: &Button| matches!(b.action, Action::ToggleOption(o) if o == option);
        if let Some(at) = self.buttons().iter().position(this) {
            self.focus_button = at;
        }
        match option {
            GameOption::Sound => return self.switch_sound(),
            GameOption::Music => return self.switch_music(),
            _ => {}
        }
        let flag = self.options.flag(option);
        *flag = !*flag;
        let state = if *flag { "on" } else { "off" };
        let names = self.option_names().into_iter();
        let name = names.filter(|n| n.0 == option).map(|n| n.1).next();
        let name = name.unwrap_or_default();
        self.status = match self.options.save(&self.saves) {
            Ok(()) => format!("{name}: {state}."),
            Err(why) => format!("{name}: {state} for this session (not saved: {why})."),
        };
    }

    /// "Civilopedia for Advances" (`0x49e181`, `0x4a180b`): the page of each advance the person has gained, by whatever way.
    /// It comes over the choice of the next one, and closing it goes back there.
    pub(super) fn show_new_advances(&mut self) {
        let Some(v) = self.whole_view().filter(|_| !self.watching()) else {
            return;
        };
        let now = v.observation.techs;
        let before = self.known_before.replace(now).unwrap_or(now);
        if !self.options.pedia_for_advances {
            self.pages_due.clear();
            return;
        }
        let bit = |techs: &tot_kit::KnownAdvances, n: usize| techs[n / 8] >> (n % 8) & 1 != 0;
        let new = (0..8 * now.len()).filter(|&n| bit(&now, n) && !bit(&before, n));
        self.pages_due.extend(new);
        let free = matches!(self.modal, None | Some(Modal::Research)) && !self.city_open;
        while free && v.phase == Phase::Human && self.menu.is_none() {
            let Some(advance) = self.pages_due.pop_front() else {
                return;
            };
            // Without a Civilopedia there is no page, and nothing to say of it.
            if self.pedia_for_advance(advance).is_ok() {
                return;
            }
        }
    }

    /// Without "Always wait at end of turn" the turn ends by itself, as the original's loop over the person's units does
    /// (`0x4738bf..0x4738e6`): when one of them has had an order in this turn and none waits for one any more.
    pub(super) fn end_the_turn_by_itself(&mut self) {
        let Some(turn) = self.ordered_on.filter(|_| !self.options.wait_at_end) else {
            return;
        };
        let busy = self.modal.is_some() || self.city_open || self.menu.is_some() || self.moving;
        let picking = self.goto_pick.is_some() || self.paradrop_pick.is_some();
        // Beside a program the person says when a turn is over.
        let beside = self.together.is_some();
        if busy || picking || beside || self.watching() || self.long_move().is_some() {
            return;
        }
        let Some(v) = self.whole_view() else { return };
        let waits =
            v.phase != Phase::Human || v.decision.is_some() || !self.ready_units(&v).is_empty();
        if waits || v.observation.turn != turn {
            return;
        }
        self.ordered_on = None;
        if let Err(why) = self.order(Command::EndTurn) {
            self.status = why;
        }
    }
}
