//! The start screen: the game that was played last with its picture, and the scenarios of the installation as cards.
//! What the first form asked for has its place behind Options. The pictures are made when a client asks for one that is
//! on the screen (`resources/gallery.rs`), so a long list costs nothing until it is turned to.

use super::saves::{ago, fit, now};
use super::*;
use crate::resources::gallery::{self as pictures, Catalogue, Scenario, Scene};
use crate::resources::intro;
use std::rc::Rc;

/// What stands there while no game is open and no box.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(super) enum Stage {
    #[default]
    Gallery,
    Watch,
    Options,
}

/// What its buttons do.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum Go {
    Continue,
    /// The last scenario, or a new world, from its beginning.
    Anew,
    NewGame,
    Load,
    To(Stage),
    /// A scenario by its place in the catalogue.
    Card(usize),
    Cards(i32),
    /// Look into the folder that is named.
    Folder,
    /// The next card that is chosen is to be watched.
    WatchCards,
    /// One of the scenario's own starts, on its page.
    Start(String),
}

/// The large picture's height: 45 of a hundred.
const HERO: f64 = 346.;
pub(super) const EDGE: f64 = 28.;
const ACROSS: usize = 5;
const DOWN: usize = 2;
const ON_A_PAGE: usize = ACROSS * DOWN;
const GAP: f64 = 14.;
const CARDS_Y: f64 = 392.;
const CARD_H: f64 = 164.;
const CARD_STEP: f64 = 172.;
const PICTURE_H: f64 = 112.;
const MOST_LETTERS: usize = 40;
/// Letters over the large picture.
const NAME_SIZES: [u32; 4] = [48, 40, 32, 24];
/// What the picture fades into, [`style::NIGHT`].
const DARK: [u8; 3] = [0x12, 0x15, 0x10];
/// Quiet colours for scenarios without a picture: the ground, and the letters on it.
const QUIET: [(&str, &str); 6] = [
    ("#33402f", "#55694d"),
    ("#2f3d47", "#4f6674"),
    ("#46382c", "#735c48"),
    ("#41303a", "#6d5061"),
    ("#3e3c2a", "#686546"),
    ("#2e4140", "#4d6c6a"),
];

/// What the upper part of the screen says.
struct Hero {
    kicker: &'static str,
    title: String,
    lines: Vec<String>,
    buttons: Vec<(&'static str, Go)>,
    /// A scenario by its place in the catalogue; else the planet.
    picture: Option<usize>,
}

fn same(a: &str, b: &str) -> bool {
    a.eq_ignore_ascii_case(b)
}

/// The names of these pictures: what for, whose, and for which room.
pub(super) fn picture_name(what: &str, whose: &str, w: f64, h: f64) -> String {
    format!("{}{what}-{whose}-{w:.0}x{h:.0}", brief::TITLE)
}

impl Client {
    /// Whether the start screen itself is to be seen, with one of its pages.
    pub(super) fn at_start(&self) -> bool {
        self.loaded.is_none() && self.modal.is_none() && !self.closed
    }

    pub(super) fn in_gallery(&self) -> bool {
        self.at_start() && self.stage == Stage::Gallery
    }

    /// The installation's scenarios, looked for once.
    pub(super) fn catalogue(&self) -> Rc<Catalogue> {
        let mut kept = self.catalogue.borrow_mut();
        let look = || Rc::new(pictures::catalogue(Path::new(self.home.trim())));
        kept.get_or_insert_with(look).clone()
    }

    /// Looks anew at the installation and at what was played last.
    pub(super) fn look_again(&mut self) {
        self.catalogue.replace(None);
        self.last = storage::last_game(&self.saves);
        self.card_page = 0;
    }

    /// The name of the scenario of this file.
    pub(super) fn scenario_title(&self, path: &str) -> String {
        let all = self.catalogue();
        if let Some(n) = all.of(path) {
            return all.scenarios[n].title.clone();
        }
        let own = self
            .loaded
            .as_ref()
            .and_then(|l| l.scenario_snapshot.as_ref());
        let own = own.and_then(|bytes| tot_kit::parse_sav(bytes).ok()?.scenario_name);
        let file = path.rsplit('/').next().unwrap_or(path);
        own.unwrap_or_else(|| file.rsplit_once('.').map_or(file, |f| f.0).into())
    }

    /// From a game back to the start screen.
    pub(super) fn open_start_screen(&mut self) -> Result<(), String> {
        let seed = random_seed()?;
        self.report_return = None;
        self.leave_the_record();
        self.loaded = None;
        // A game can be left while the others move.
        self.advancing = false;
        self.seed = seed;
        self.city_open = false;
        self.modal = None;
        self.active = None;
        self.city = None;
        self.inspect = None;
        self.assets = "none".into();
        self.editing.clear();
        self.stage = Stage::Gallery;
        self.search.clear();
        self.watch_next = false;
        self.gallery_at = 0;
        self.focus_button = 0;
        self.look_again();
        self.status = HINT.into();
        Ok(())
    }

    /// The scenarios that the search leaves, those with an AI partner first; in both groups those played last first, then
    /// by name.
    fn cards(&self, all: &Catalogue) -> Vec<usize> {
        let mut out: Vec<usize> = (0..all.scenarios.len())
            .filter(|&n| all.scenarios[n].answers(&self.search))
            .collect();
        self.sort_cards(all, &mut out);
        out.sort_by_key(|&n| crate::programs::partner(all.scenarios[n].path()).is_none());
        out
    }

    /// So many cards of the group with an AI partner stand on the page that is open.
    fn partner_cards(&self, all: &Catalogue, cards: &[usize]) -> usize {
        let shown = cards.iter().skip(self.card_page * ON_A_PAGE);
        let with = |n: &&usize| crate::programs::partner(all.scenarios[**n].path()).is_some();
        shown.take(ON_A_PAGE).take_while(with).count()
    }

    fn sort_cards(&self, all: &Catalogue, cards: &mut [usize]) {
        let played = self.last.as_ref().map_or(&[][..], |l| &l.played);
        cards.sort_by_key(|n| {
            let starts = &all.scenarios[*n].starts;
            let at = |p: &String| starts.iter().any(|s| same(&s.path, p));
            (played.iter().position(at).unwrap_or(usize::MAX), *n)
        });
    }

    /// The scenarios' own files in the order of the cards, for the list during a game.
    pub(super) fn card_paths(&self) -> Vec<String> {
        let all = self.catalogue();
        let mut cards: Vec<usize> = (0..all.scenarios.len()).collect();
        self.sort_cards(&all, &mut cards);
        let path = |n: usize| all.scenarios[n].path().to_string();
        cards.into_iter().map(path).collect()
    }

    /// A scenario's name and dates in one line of that list; of an unknown file its path.
    pub(super) fn card_line(&self, path: &str) -> String {
        let all = self.catalogue();
        let Some(s) = all.of(path).map(|n| &all.scenarios[n]) else {
            return path.into();
        };
        let words = [s.title.clone(), s.lines().swap_remove(0)];
        fit(&words.join(" · "), style::TYPE_BODY, 580.)
    }

    fn hero(&self, all: &Catalogue) -> Hero {
        let world = |lines: Vec<String>| Hero {
            kicker: "Welcome",
            title: "A new world".into(),
            lines,
            buttons: match all.installed {
                true => vec![("Play", Go::NewGame)],
                false => vec![(OPEN_DEMO, Go::Anew)],
            },
            picture: None,
        };
        if let Some(last) = &self.last {
            let about = &last.about;
            let picture = about.scenario.as_ref().and_then(|p| all.of(p));
            let save = self.last_save(last);
            // A saved game of the installation has no card and goes on all the same.
            let there = |p: &String| Path::new(self.home.trim()).join(p).is_file();
            let ready = matches!(save, Ok(Some(_))) && about.scenario.as_ref().is_none_or(there);
            let anew = picture.is_some() || about.scenario.is_none();
            if ready || anew {
                let mut lines = vec![[&about.side, &about.date]
                    .into_iter()
                    .filter(|w| !w.is_empty())
                    .cloned()
                    .collect::<Vec<_>>()
                    .join(" · ")];
                lines.extend(about.held.map(|(own, all)| match all {
                    1 => format!("{own} of 1 objective held"),
                    _ => format!("{own} of {all} objectives held"),
                }));
                lines.push(match &save {
                    Ok(Some(save)) => format!("Saved {}", ago(save.when, now())),
                    Ok(None) => "It was not saved, so it can only be begun anew.".into(),
                    Err(why) => why.clone(),
                });
                let mut buttons = Vec::new();
                if ready {
                    buttons.push(("Continue", Go::Continue));
                }
                if anew {
                    buttons.push(("Begin anew", Go::Anew));
                }
                return Hero {
                    kicker: "Last game",
                    title: about.title.clone(),
                    lines,
                    buttons,
                    picture,
                };
            }
        }
        match all.scenarios.first() {
            Some(first) => Hero {
                kicker: "Scenario",
                title: first.title.clone(),
                lines: first.lines().into_iter().take(1).collect(),
                buttons: vec![("Play", Go::Card(0))],
                picture: Some(0),
            },
            None if all.installed => world(vec!["No two are alike.".into()]),
            None => world(vec![
                "The open demo needs nothing else. With Test of Time come its".into(),
                "scenarios, its rules and its pictures.".into(),
            ]),
        }
    }

    fn card_place(&self, at: usize) -> (f64, f64, f64) {
        let gaps = GAP * (ACROSS - 1) as f64;
        let w = ((self.stage_w - 2. * EDGE - gaps) / ACROSS as f64).floor();
        let (col, row) = (at % ACROSS, at / ACROSS);
        let x = EDGE + col as f64 * (w + GAP);
        (x, CARDS_Y + row as f64 * CARD_STEP, w)
    }

    fn hero_buttons_y(&self) -> f64 {
        268.
    }

    /// Where the folder is typed, while there is no installation.
    pub(super) fn folder_entry(&self) -> Option<Entry> {
        let asked = self.in_gallery() && !self.catalogue().installed;
        asked.then(|| Entry {
            id: "home".into(),
            value: self.home.clone(),
            x: EDGE,
            y: 462.,
            w: 640.,
            h: 42.,
            all: false,
        })
    }

    pub(super) fn gallery_buttons(&self) -> Vec<Button> {
        let mut out = Vec::new();
        let mut add = |x: f64, y: f64, w: f64, h: f64, label: &str, go: Go| {
            out.push(Button {
                x,
                y,
                w,
                h,
                label: label.into(),
                action: Action::Gallery(go),
            });
        };
        let all = self.catalogue();
        let hero = self.hero(&all);
        let mut x = EDGE;
        for (n, (label, go)) in hero.buttons.into_iter().enumerate() {
            let w = if n == 0 { 200. } else { 160. };
            add(x, self.hero_buttons_y(), w, 46., label, go);
            x += w + 12.;
        }
        let pages = [
            ("New Game", Go::NewGame),
            ("Load", Go::Load),
            ("Watch", Go::To(Stage::Watch)),
            ("Options", Go::To(Stage::Options)),
        ];
        let mut x = self.stage_w - EDGE - 4. * 112. - 3. * 8.;
        for (label, go) in pages {
            add(x, 32., 112., 34., label, go);
            x += 120.;
        }
        if !all.installed {
            add(EDGE + 652., 462., 200., 42., "Open this folder", Go::Folder);
            return out;
        }
        let cards = self.cards(&all);
        let pages = cards.len().div_ceil(ON_A_PAGE);
        for (at, &n) in cards
            .iter()
            .skip(self.card_page * ON_A_PAGE)
            .take(ON_A_PAGE)
            .enumerate()
        {
            let (x, y, w) = self.card_place(at);
            add(x, y, w, CARD_H, &all.scenarios[n].title, Go::Card(n));
        }
        if pages > 1 {
            let x = self.stage_w - EDGE - 208.;
            add(x, 355., 100., 28., "Previous", Go::Cards(-1));
            add(x + 108., 355., 100., 28., "Next page", Go::Cards(1));
        }
        out
    }

    /// The buttons of the two other pages, for the stage of 1024.
    pub(super) fn page_buttons(&self) -> Vec<Button> {
        let mut out = Vec::new();
        let mut add = |x: f64, y: f64, w: f64, h: f64, label: String, action: Action| {
            out.push(Button {
                x,
                y,
                w,
                h,
                label,
                action,
            });
        };
        let (left, right, half) = (100., 520., 404.);
        let watch = match self.world_lineup().alike() {
            Some(_) => "Watch: the computer plays every civ",
            None => "Watch: each civ with its own bot",
        };
        let who = "Who plays whom when watched…";
        let seats = Action::Seats(seats::Choice::Open);
        let back = Action::Gallery(Go::To(Stage::Gallery));
        if self.stage == Stage::Watch {
            let go = Action::Gallery(Go::WatchCards);
            add(
                212.,
                250.,
                600.,
                44.,
                "Choose a scenario to watch".into(),
                go,
            );
            add(212., 350., 600., 40., watch.into(), Action::WatchGame);
            add(212., 398., 600., 36., who.into(), seats);
            add(572., 560., 240., 40., "Back [Esc]".into(), back);
            return out;
        }
        add(
            left,
            112.,
            260.,
            28.,
            "Installation directory".into(),
            Action::Home,
        );
        let four = |n: f64| 100. + n * 208.;
        let level = levels::DIFFICULTIES[usize::from(self.difficulty.min(5))];
        let size = [(80, 50), (40, 30), (32, 24)][self.size];
        let civs = format!("Civilizations: {}", self.civs);
        add(four(0.), 232., 200., 34., civs, Action::Civs);
        let human = format!("You play number {}", self.human);
        add(four(1.), 232., 200., 34., human, Action::Human);
        let level = level.split(" (").next().unwrap_or(level);
        let level = format!("Difficulty: {level}");
        add(four(2.), 232., 200., 34., level, Action::Difficulty);
        let size = format!("Map size: {} × {}", size.0, size.1);
        add(four(3.), 232., 200., 34., size, Action::Size);
        let opponents = setup::opponents_label(self.opponents);
        add(left, 274., half, 34., opponents, Action::Opponents);
        add(
            right,
            274.,
            160.,
            34.,
            "Generated seed".into(),
            Action::Seed,
        );
        let start = match self.home.trim() {
            "" => OPEN_DEMO,
            _ => "Start game (Original rules)",
        };
        let quick = "Quick Start — random map".into();
        add(left, 316., half, 42., quick, Action::QuickStart);
        add(right, 316., half, 42., start.into(), Action::Start);
        let boxes = "New game…".into();
        add(left, 366., half, 36., boxes, Action::NewGameBoxes);
        add(left, 474., half, 36., watch.into(), Action::WatchGame);
        add(right, 474., half, 36., who.into(), seats);
        let open = "Open scenario (experimental)".into();
        add(left, 518., half, 36., open, Action::Scenarios);
        let inspect = "Inspect ToT save / scenario".into();
        add(
            right,
            518.,
            half,
            36.,
            inspect,
            Action::InspectOriginalSaves,
        );
        add(
            left,
            598.,
            half,
            36.,
            "Enhancements…".into(),
            Action::Settings,
        );
        add(
            right,
            598.,
            half,
            36.,
            "Sound and music…".into(),
            Action::Options,
        );
        add(724., 660., 200., 40., "Back [Esc]".into(), back);
        out
    }

    pub(super) fn go(&mut self, go: Go) -> Result<(), String> {
        match go {
            Go::Continue => self.continue_last()?,
            Go::Anew => {
                let last = self.last.as_ref().and_then(|l| l.about.scenario.clone());
                let all = self.catalogue();
                match last.and_then(|p| Some((all.of(&p)?, p))) {
                    Some((_, path)) => {
                        self.open_card(&path)?;
                        // Against the same opponents as the game that is repeated.
                        let same = (self.last.as_ref())
                            .and_then(|l| engine::lineup::LineUp::parse(&l.about.opponents).ok());
                        if let (Some(Modal::ScenarioStart(choice)), Some(same)) =
                            (&mut self.modal, same)
                        {
                            choice.take_seats(same);
                        }
                    }
                    None if !all.installed => self.act(Action::Start)?,
                    None => self.act(Action::NewGameBoxes)?,
                }
            }
            Go::NewGame => self.act(Action::NewGameBoxes)?,
            Go::Load => self.act(Action::Load)?,
            Go::To(stage) => {
                if self.stage == Stage::Options {
                    self.look_again();
                }
                self.stage = stage;
                self.editing.clear();
                self.watch_next = false;
                (self.focus_button, self.status) = match stage {
                    Stage::Gallery => (self.gallery_at, HINT.into()),
                    _ => (0, "Arrows or Tab, and Enter. Esc goes back.".into()),
                };
            }
            Go::Card(n) => {
                let path = self
                    .catalogue()
                    .scenarios
                    .get(n)
                    .map(|s| s.path().to_string());
                self.open_card(&path.ok_or("That scenario is no longer there")?)?;
            }
            Go::Cards(by) => self.turn_cards(by),
            Go::Folder => {
                let before = self.home.clone();
                self.home = before.trim().trim_matches('"').trim().to_string();
                self.look_again();
                if !self.catalogue().installed {
                    let why = match self.home.as_str() {
                        "" => "Type the folder first, as C:\\Games\\Civ2ToT.".into(),
                        _ => format!(
                            "Test of Time is not in {}: there is no Rules.txt.",
                            self.home
                        ),
                    };
                    self.home = before;
                    return Err(why);
                }
                self.remember_setup(None);
                self.focus_button = 0;
                self.status = HINT.into();
            }
            Go::WatchCards => {
                self.stage = Stage::Gallery;
                self.watch_next = true;
                self.focus_first_card();
            }
            Go::Start(path) => {
                self.pick_scenario(&path)?;
            }
        }
        Ok(())
    }

    fn open_card(&mut self, path: &str) -> Result<(), String> {
        self.gallery_at = self.focus_button;
        let watch = self.watch_next;
        self.pick_scenario(path)?;
        self.from_gallery = true;
        if watch {
            let watch = |b: &Button| matches!(b.action, Action::WatchScenario);
            let at = self.buttons().iter().position(watch);
            self.focus_button = at.unwrap_or(self.focus_button);
        }
        Ok(())
    }

    fn focus_first_card(&mut self) {
        let card = |b: &Button| matches!(b.action, Action::Gallery(Go::Card(_))) && b.y >= CARDS_Y;
        self.focus_button = self.buttons().iter().position(card).unwrap_or(0);
    }

    pub(super) fn turn_cards(&mut self, by: i32) {
        let all = self.catalogue();
        let last = self.cards(&all).len().saturating_sub(1) / ON_A_PAGE;
        let to = self.card_page.saturating_add_signed(by as isize).min(last);
        if to != self.card_page {
            self.card_page = to;
            self.focus_first_card();
        }
    }

    /// A key on the start screen; `None` leaves it to what all screens have in common.
    pub(super) fn start_key(&mut self, key: &str) -> Option<Result<(), String>> {
        if !self.at_start() {
            return None;
        }
        let typed = self.entry_meta().is_some();
        if self.stage != Stage::Gallery {
            return match key {
                "Escape" => Some(self.go(Go::To(Stage::Gallery))),
                "Enter" if typed => {
                    // Enter in a field ends the typing, unless Tab has gone on to a button.
                    let buttons = self.buttons();
                    let action = buttons.get(self.focus_button).map(|b| &b.action);
                    if !matches!(action, Some(Action::Home | Action::Seed)) {
                        return None;
                    }
                    self.editing.clear();
                    Some(Ok(()))
                }
                _ if self.arrow(key) => Some(Ok(())),
                _ => None,
            };
        }
        match key {
            "Ctrl+n" => return Some(self.action(Action::Gallery(Go::NewGame))),
            "Ctrl+l" => return Some(self.action(Action::Gallery(Go::Load))),
            "Ctrl+o" => return Some(self.action(Action::Gallery(Go::To(Stage::Options)))),
            "PageDown" => self.turn_cards(1),
            "PageUp" => self.turn_cards(-1),
            "Enter" if typed && !self.home.trim().is_empty() && self.focus_button == 0 => {
                return Some(self.action(Action::Gallery(Go::Folder)));
            }
            "Escape" => {
                self.watch_next = false;
                self.search.clear();
                self.card_page = 0;
                self.focus_button = 0;
                self.status = HINT.into();
            }
            "Backspace" => {
                self.search.pop();
                self.searched();
            }
            "Enter" | "Tab" | "ShiftTab" | "Alt+Enter" => return None,
            _ if self.arrow(key) => {}
            _ => {
                let letter = key.strip_prefix("Digit").or(key.strip_prefix("Shift+"));
                let letter = letter.unwrap_or(key);
                let mut chars = letter.chars();
                let one = chars.next().filter(|_| chars.next().is_none());
                let begun = !self.search.is_empty();
                let one = one.filter(|c| begun || *c != ' ');
                if let Some(c) = one.filter(|_| self.catalogue().installed) {
                    if self.search.chars().count() < MOST_LETTERS {
                        self.search.push(c);
                        self.searched();
                    }
                }
            }
        }
        Some(Ok(()))
    }

    fn searched(&mut self) {
        self.card_page = 0;
        self.focus_first_card();
    }

    /// Moves the focus to the next button in the direction of an arrow; at the edge of the cards to their next page.
    pub(super) fn arrow(&mut self, key: &str) -> bool {
        let (dx, dy) = match key {
            "ArrowLeft" => (-1., 0.),
            "ArrowRight" => (1., 0.),
            "ArrowUp" => (0., -1.),
            "ArrowDown" => (0., 1.),
            _ => return false,
        };
        let buttons = self.buttons();
        let Some(from) = buttons.get(self.focus_button) else {
            self.focus_button = 0;
            return true;
        };
        // How far a button is ahead, and how far aside: what stands in the same row or column comes first.
        let gap = |a: f64, aw: f64, b: f64, bw: f64| (b - (a + aw)).max(a - (b + bw)).max(0.);
        let away = |b: &Button| {
            let ahead = (b.x + b.w / 2. - from.x - from.w / 2.) * dx
                + (b.y + b.h / 2. - from.y - from.h / 2.) * dy;
            let aside = match dx == 0. {
                true => gap(from.x, from.w, b.x, b.w) + (b.x - from.x).abs() / 50.,
                false => gap(from.y, from.h, b.y, b.h) * 40.,
            };
            (ahead > 4.).then_some(ahead + aside * 3.)
        };
        let next = (0..buttons.len()).filter_map(|n| Some((away(&buttons[n])?, n)));
        let next = next.min_by(|a, b| a.0.total_cmp(&b.0)).map(|n| n.1);
        let card = matches!(from.action, Action::Gallery(Go::Card(_))) && from.y >= CARDS_Y;
        match next {
            // From the end of one row the arrow does not leave the cards.
            Some(n) if !(card && dx != 0. && (buttons[n].y - from.y).abs() > 1.) => {
                self.focus_button = n;
            }
            _ if card => self.turn_cards(if dx + dy > 0. { 1 } else { -1 }),
            _ => {}
        }
        true
    }

    /// The picture behind a page or a box: the scenario's whose page is open, else a scene of the installation.
    pub(super) fn backdrop(&self, draws: &mut Vec<Draw>) {
        let w = self.stage_w;
        draws.push(rect(0., 0., w, 768., style::NIGHT));
        let of_scenario = match &self.modal {
            Some(Modal::ScenarioStart(choice)) => {
                let all = self.catalogue();
                all.of(&choice.path).and_then(|n| all.scenarios[n].picture)
            }
            _ => None,
        };
        let whose = match of_scenario {
            Some(mark) => format!("{mark:x}"),
            None => {
                let scene = self.wizard.as_ref().map_or(Scene::Planet, |b| b.scene());
                format!("s{}", scene as u32)
            }
        };
        draws.push(Draw::Sprite {
            x: 0.,
            y: 0.,
            w,
            h: 768.,
            sprite: picture_name("back", &whose, w, 768.),
        });
    }

    /// A scene of the installation at its place in a box.
    pub(super) fn scene_draw(&self, scene: Scene, at: (f64, f64), room: (f64, f64)) -> Draw {
        let whose = format!("s{}", scene as u32);
        Draw::Sprite {
            x: at.0,
            y: at.1,
            w: room.0,
            h: room.1,
            sprite: picture_name("box", &whose, room.0, room.1),
        }
    }

    /// A picture of the start screen by its name; one that cannot be read has nothing in it, and what lies below shows.
    pub(super) fn start_picture(&self, name: &str) -> Option<atlas::Sprite> {
        let mut parts = name.strip_prefix(brief::TITLE)?.split('-');
        let (what, whose, size) = (parts.next()?, parts.next()?, parts.next()?);
        let (w, h) = size.split_once('x')?;
        let (w, h): (u32, u32) = (w.parse().ok()?, h.parse().ok()?);
        if !["card", "hero", "back", "box", "head"].contains(&what) || w.max(h) > 4096 {
            return None;
        }
        let home = Path::new(self.home.trim());
        let whole = match whose.strip_prefix('s') {
            Some(n) => {
                let n: u32 = n.parse().ok()?;
                let scene = Scene::ALL.into_iter().find(|&s| s as u32 == n)?;
                Some(pictures::scene(home, scene))
            }
            None => {
                let mark = u64::from_str_radix(whose, 16).ok()?;
                let all = self.catalogue();
                intro::title_image(home, all.pictured(mark)?.path())
            }
        };
        let Some(whole) = whole else {
            return Some(atlas::Sprite {
                w: 1,
                h: 1,
                rgba: vec![0; 4],
            });
        };
        // A little finer than the stage, for windows that enlarge it.
        let room = (w * 3 / 2, h * 3 / 2);
        let out = match what {
            "hero" => pictures::banner(&whole, room, DARK),
            "head" => pictures::beside_words(&whole, room, DARK),
            // A kind of game on its low card: the middle of its scene.
            "card" if whose.starts_with('s') => pictures::filling(&whole, room, 0.35),
            // Of a painting the upper part matters, of a scene the ground.
            _ if whose.starts_with('s') => pictures::filling(&whole, room, 0.9),
            _ => pictures::filling(&whole, room, 1. / 3.),
        };
        let out = match what {
            "back" => pictures::dim(&out, DARK),
            _ => out,
        };
        Some(atlas::Sprite {
            w: out.width(),
            h: out.height(),
            rgba: out.into_raw(),
        })
    }

    fn card_draws(&self, s: &Scenario, b: &Button, focused: bool, draws: &mut Vec<Draw>) {
        let (x, y, w) = (b.x, b.y, b.w);
        if focused {
            draws.push(rect(x - 3., y - 3., w + 6., b.h + 6., style::GOLD));
        }
        draws.push(rect(x, y, w, b.h, style::CARD));
        // A card without a picture has the first letters of its name; so has one whose picture cannot be read.
        let mark = crate::resources::fingerprint(s.title.as_bytes());
        let (ground, letters) = QUIET[(mark % QUIET.len() as u64) as usize];
        draws.push(rect(x, y, w, PICTURE_H, ground));
        let words = s.title.split_whitespace();
        let words = words.filter(|w| !["of", "the", "The", "and"].contains(w));
        let first: String = words.filter_map(|w| w.chars().next()).take(3).collect();
        let size = 52;
        let wide = style::letters_width(&first, size) * style::WIDEST;
        draws.push(text(
            x + ((w - wide) / 2.).max(6.),
            y + (PICTURE_H - f64::from(size)) / 2.,
            &first,
            size,
            letters,
        ));
        if let Some(mark) = s.picture {
            draws.push(Draw::Sprite {
                x,
                y,
                w,
                h: PICTURE_H,
                sprite: picture_name("card", &format!("{mark:x}"), w, PICTURE_H),
            });
        }
        if let Some(m) = crate::programs::partner(s.path()).and_then(|p| p.measured.first()) {
            let words = format!("♦ AI partner · won {} of {}", m.won, m.of);
            let sizes = [style::TYPE_BODY, style::TYPE_SMALL, style::TYPE_FINE];
            let size = front::size_for(&words, &sizes, w - 16.);
            let (top, high) = (y + PICTURE_H - 24., 24.);
            draws.push(rect(x, top, w, high, style::PRIMARY));
            let down = ((high - f64::from(size) * 1.1) / 2.).round();
            let color = style::ON_PRIMARY;
            draws.push(text(x + 8., top + down, &words, size, color));
        }
        let (mut body, small) = (style::TYPE_BODY, style::TYPE_SMALL);
        if fit(&s.title, body, w - 16.) != s.title {
            body = small;
        }
        let name = fit(&s.title, body, w - 16.);
        draws.push(text(
            x + 8.,
            y + PICTURE_H + 7.,
            &name,
            body,
            style::TEXT_BRIGHT,
        ));
        let lines = s.lines();
        let fits = |l: &&String| fit(l, small, w - 16.) == **l;
        let line = lines.iter().find(fits).or(lines.last());
        let line = fit(line.map_or("", |l| l), small, w - 16.);
        draws.push(text(
            x + 8.,
            y + PICTURE_H + 30.,
            &line,
            small,
            style::TEXT_DIM,
        ));
    }

    pub(super) fn own_button(b: &Button, focused: bool, main: bool, draws: &mut Vec<Draw>) {
        let (fill, color, size) = match (main, focused) {
            (true, true) => (style::PRIMARY_FOCUS, style::ON_PRIMARY, style::TYPE_TITLE),
            (true, false) => (style::PRIMARY, style::ON_PRIMARY, style::TYPE_TITLE),
            (false, true) => (style::SELECT, style::TEXT_BRIGHT, style::TYPE_BODY),
            (false, false) => (style::CARD, style::TEXT, style::TYPE_BODY),
        };
        if focused {
            draws.push(rect(b.x - 2., b.y - 2., b.w + 4., b.h + 4., style::WHITE));
        } else if !main {
            let line = style::GOLD_DIM;
            draws.push(rect(b.x - 1., b.y - 1., b.w + 2., b.h + 2., line));
        }
        draws.push(rect(b.x, b.y, b.w, b.h, fill));
        let wide = style::letters_width(&b.label, size) * 1.04;
        draws.push(text(
            b.x + ((b.w - wide) / 2.).max(4.),
            b.y + ((b.h - f64::from(size) * 1.1) / 2.).round(),
            &b.label,
            size,
            color,
        ));
    }

    /// The whole gallery, its buttons too.
    pub(super) fn gallery_draws(&self, draws: &mut Vec<Draw>) {
        let all = self.catalogue();
        let hero = self.hero(&all);
        let w = self.stage_w;
        draws.push(rect(0., 0., w, 768., style::NIGHT));
        let mark = hero.picture.map(|n| all.scenarios[n].picture);
        let whose = match mark {
            Some(Some(mark)) => format!("{mark:x}"),
            _ => format!("s{}", Scene::Planet as u32),
        };
        draws.push(Draw::Sprite {
            x: 0.,
            y: 0.,
            w,
            h: HERO,
            sprite: picture_name("hero", &whose, w, HERO),
        });
        let color = style::BAND_EDGE;
        draws.push(text(EDGE, 38., "ToTEngine", style::TYPE_BODY, color));
        let room = w * 0.72;
        draws.push(text(EDGE, 96., hero.kicker, style::TYPE_BODY, style::GOLD));
        // Smaller rather than over the middle of the picture.
        let fits = |&s: &u32| style::letters_width(&hero.title, s) * style::WIDEST <= w * 0.46;
        let size = NAME_SIZES.into_iter().find(fits).unwrap_or(NAME_SIZES[3]);
        draws.push(text(
            EDGE,
            118. + f64::from(NAME_SIZES[0] - size) / 2.,
            &fit(&hero.title, size, room),
            size,
            style::WHITE,
        ));
        for (n, line) in hero.lines.iter().enumerate() {
            let y = 184. + n as f64 * 24.;
            let line = fit(line, style::TYPE_BODY, room);
            draws.push(text(EDGE, y, &line, style::TYPE_BODY, style::TEXT));
        }
        if all.installed {
            self.cards_head(&all, draws);
        } else {
            let line = "Where is Test of Time?";
            draws.push(text(
                EDGE,
                386.,
                line,
                style::TYPE_DISPLAY,
                style::TEXT_BRIGHT,
            ));
            let line = "Type the folder in which it is installed and press Enter; your scenarios will stand here.";
            draws.push(text(EDGE, 426., line, style::TYPE_BODY, style::TEXT));
            let line =
                "For example C:\\Games\\Civ2ToT, or /home/me/CIVTOT. ToTEngine only reads it.";
            draws.push(text(EDGE, 514., line, style::TYPE_SMALL, style::TEXT_DIM));
        }
        for (n, b) in self.gallery_buttons().iter().enumerate() {
            let focused = n == self.focus_button;
            match &b.action {
                Action::Gallery(Go::Card(card)) if b.y >= CARDS_Y => {
                    self.card_draws(&all.scenarios[*card], b, focused, draws);
                }
                _ => Self::own_button(b, focused, n == 0, draws),
            }
        }
    }

    fn cards_head(&self, all: &Catalogue, draws: &mut Vec<Draw>) {
        let cards = self.cards(all);
        let (title, size) = ("Scenarios", style::TYPE_TITLE);
        let bright = style::TEXT_BRIGHT;
        let partners = self.partner_cards(all, &cards);
        if self.watch_next {
            draws.push(text(EDGE, 357., "Choose a scenario to watch", size, bright));
        } else if partners == 0 {
            draws.push(text(EDGE, 357., title, size, bright));
        } else {
            let words = "Play with an AI partner";
            let room = self.card_place(1).0 - EDGE - GAP;
            let size = match partners {
                1 => front::size_for(words, &[size, style::TYPE_BODY, style::TYPE_SMALL], room),
                _ => size,
            };
            draws.push(text(EDGE, 357., words, size, style::GOLD));
            // The next group begins in the same row, if it has the room over its first card.
            let on_page = cards.len() - self.card_page * ON_A_PAGE;
            if partners < on_page && partners < ACROSS {
                let x = self.card_place(partners).0;
                let end = match cards.len() > ON_A_PAGE {
                    true => self.stage_w - EDGE - 330.,
                    false => self.stage_w - EDGE,
                };
                let fits = |(words, size): &(&str, u32)| {
                    style::letters_width(words, *size) * style::WIDEST <= end - x
                };
                let small = style::TYPE_BODY;
                let named = [("Other scenarios", style::TYPE_TITLE), ("Others", small)];
                if let Some((words, size)) = named.into_iter().find(fits) {
                    draws.push(text(x, 357., words, size, bright));
                }
            }
        }
        if all.scenarios.is_empty() {
            let line = "This installation has no scenarios yet. A scenario is a folder with a .scn file in it.";
            draws.push(text(EDGE, 400., line, style::TYPE_BODY, style::TEXT));
            return;
        }
        // Beside the name of the game, for the line over the cards names their groups.
        let x = EDGE + style::letters_width("ToTEngine", style::TYPE_BODY) * style::WIDEST + 30.;
        let search = match self.search.as_str() {
            "" => "Type to search".to_string(),
            typed => format!("Search: {typed}_"),
        };
        let color = match self.search.is_empty() {
            true => style::BAND_EDGE,
            false => style::GOLD,
        };
        let end = self.stage_w - EDGE - 4. * 120. - 12.;
        let search = fit(&search, style::TYPE_BODY, end - x);
        draws.push(text(x, 38., &search, style::TYPE_BODY, color));
        if cards.is_empty() {
            let line = "No scenario has that in its name or among its sides. Esc shows all again.";
            draws.push(text(EDGE, 400., line, style::TYPE_BODY, style::TEXT));
            return;
        }
        if cards.len() > ON_A_PAGE {
            let first = self.card_page * ON_A_PAGE + 1;
            let last = (first + ON_A_PAGE - 1).min(cards.len());
            let words = format!("{first} to {last} of {}", cards.len());
            let wide = style::letters_width(&words, style::TYPE_SMALL) * style::WIDEST;
            let x = self.stage_w - EDGE - 220. - wide;
            draws.push(text(x, 362., &words, style::TYPE_SMALL, style::TEXT_DIM));
        }
    }

    /// The ground of the pages for watching and options, without their buttons.
    pub(super) fn page_draws(&self, draws: &mut Vec<Draw>) {
        self.backdrop(draws);
        let start = draws.len();
        let head = |y: f64, words: &str, draws: &mut Vec<Draw>| {
            draws.push(text(100., y, words, style::TYPE_BODY, style::TEXT_BRIGHT));
        };
        let small = |x: f64, y: f64, words: &str, draws: &mut Vec<Draw>| {
            draws.push(text(x, y, words, style::TYPE_SMALL, style::TEXT));
        };
        let title = |x: f64, y: f64, words: &str, draws: &mut Vec<Draw>| {
            let size = style::TYPE_DISPLAY;
            draws.push(text(x, y, words, size, style::TEXT_BRIGHT));
        };
        if self.stage == Stage::Watch {
            style::modal(draws, 180., 105., 664., 550., false);
            title(212., 124., "Watch", draws);
            let line = "The computer plays every side, and you look on.";
            small(212., 166., line, draws);
            small(212., 228., "A scenario of your installation:", draws);
            small(212., 328., "A new world:", draws);
        } else {
            style::modal(draws, 60., 44., 904., 676., false);
            title(100., 62., "Options", draws);
            let line = "Leave it empty for the open demo.";
            small(376., 119., line, draws);
            head(206., "Settings of a quick game", draws);
            for (what, value, x, y, w) in [
                ("home", &self.home, 100., 146., 824.),
                ("seed", &self.seed, 690., 274., 234.),
            ] {
                if self.editing != what {
                    draws.push(rect(x, y, w, 34., style::FIELD));
                    let words = fit(value, style::TYPE_BODY, w - 20.);
                    let (size, color) = (style::TYPE_BODY, style::TEXT_FIELD);
                    draws.push(text(x + 7., y + 8., &words, size, color));
                }
            }
            let line = "Quick Start and Start game: barbarians at Villages Only, no tribes. New game… asks, as the original does.";
            small(100., 410., line, draws);
            head(448., "Watching, and files", draws);
            head(572., "How it plays", draws);
            for (y, line) in [
                (
                    660.,
                    "Isotrident / Freeciv artwork: GPL-2.0-or-later. Credits and",
                ),
                (678., "editable source in the artwork pack."),
            ] {
                let (size, color) = (style::TYPE_FINE, style::TEXT_DIM);
                draws.push(text(100., y, line, size, color));
            }
        }
        shift(&mut draws[start..], self.dx());
    }

    /// What a pointer over a button of the start screen brightens.
    pub(super) fn lit(&self) -> Vec<Tip> {
        if !self.at_start() && !self.whole_page() {
            return Vec::new();
        }
        let one = |b: Button| {
            let edge = |x, y, w, h| rect(x, y, w, h, style::TEXT_BRIGHT);
            Tip {
                x: b.x,
                y: b.y,
                hw: b.w / 2.,
                hh: b.h / 2.,
                diamond: false,
                route: None,
                draws: vec![
                    rect(b.x, b.y, b.w, b.h, "#ffffff26"),
                    edge(b.x, b.y, b.w, 2.),
                    edge(b.x, b.y + b.h - 2., b.w, 2.),
                    edge(b.x, b.y, 2., b.h),
                    edge(b.x + b.w - 2., b.y, 2., b.h),
                ],
            }
        };
        self.buttons().into_iter().map(one).collect()
    }
}

const OPEN_DEMO: &str = "Start open demo";
/// What the line at the foot says while nothing else has happened.
pub(super) const HINT: &str = "Arrows and Enter choose. Letters search. Esc goes back.";
