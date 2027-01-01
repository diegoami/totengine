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
    /// Another order of the cards; by date once more, the other way round.
    Sort(Sort),
    /// Look into the folder that is named.
    Folder,
    /// The next card that is chosen is to be watched.
    WatchCards,
    /// One of the scenario's own starts, on its page.
    Start(String),
}

/// The order of the cards.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(super) enum Sort {
    /// What was played last first, and those with an AI partner in a group before the others.
    #[default]
    Played,
    /// By the time in which it plays; `back`: the latest first.
    Date {
        back: bool,
    },
    Name,
    /// By what the computer wins: our partners first, then by how often the original's AI wins, unsolved last.
    Wins,
}

impl Sort {
    /// As it is kept; the usual one is not.
    pub(super) fn name(self) -> Option<&'static str> {
        match self {
            Sort::Played => None,
            Sort::Date { back: false } => Some("date"),
            Sort::Date { back: true } => Some("date-back"),
            Sort::Name => Some("name"),
            Sort::Wins => Some("wins"),
        }
    }

    pub(super) fn named(name: &str) -> Option<Self> {
        let all = [
            Sort::Date { back: false },
            Sort::Date { back: true },
            Sort::Name,
            Sort::Wins,
        ];
        all.into_iter().find(|s| s.name() == Some(name))
    }
}

/// A line of cards, and the heading of the group that begins with it.
struct Row {
    heading: Option<&'static str>,
    cards: Vec<usize>,
}

/// The large picture's height: 45 of a hundred.
const HERO: f64 = 346.;
pub(super) const EDGE: f64 = 28.;
const ACROSS: usize = 5;
const GAP: f64 = 14.;
/// The line over the cards: the heading of what is seen first, and the order.
const HEAD_Y: f64 = 357.;
const CARDS_Y: f64 = 392.;
/// Where the cards end; the status line stands below.
const CARDS_END: f64 = 736.;
const CARD_H: f64 = 152.;
const CARD_STEP: f64 = 160.;
/// So much further down a row stands that has a heading over it.
const HEADING: f64 = 30.;
const PICTURE_H: f64 = 100.;
/// Around the words that choose the order.
const SORT_PAD: f64 = 6.;
const MOST_LETTERS: usize = 40;
/// Letters over the large picture.
const NAME_SIZES: [u32; 4] = [48, 40, 32, 24];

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

/// The program that is offered with a card.
pub(super) fn partner_of(s: &Scenario) -> Option<&'static crate::programs::Program> {
    (s.starts.iter()).find_map(|start| crate::programs::partner(start.which()))
}

/// What the original's AI did in a card's scenario, where that has been counted.
fn counted(s: &Scenario) -> Option<crate::standard::Found> {
    (s.starts.iter()).find_map(|start| crate::standard::judged(start.which(), s.decides, s.meant))
}

/// A program for one of its sides that has reached more points than the standard AI, without a victory.
fn better_of(s: &Scenario) -> Option<crate::programs::Points> {
    let all = s
        .starts
        .iter()
        .flat_map(|t| crate::programs::about(t.which()));
    let points = all.filter_map(|p| Some(p.better()?.1));
    points.max_by(|a, b| (a.mean / f64::from(a.needed)).total_cmp(&(b.mean / f64::from(b.needed))))
}

/// By what the cards are sorted: whether a partner is there, and the share of games won and drawn, and of the points needed.
fn what_wins(s: &Scenario) -> (bool, Option<(u32, u32, u32)>) {
    let measured = partner_of(s).and_then(|p| p.won());
    match measured {
        Some(m) => (true, Some((m.won * 1000 / m.of.max(1), 0, 0))),
        None => {
            let better = better_of(s).map(|p| (p.mean * 1000. / f64::from(p.needed)) as u32);
            let share = counted(s).map(|f| f.share());
            (false, share.max(better.map(|points| (0, 0, points))))
        }
    }
}

/// The gold line of a card: what its partner has won, and on which level. On a narrow card the heading above says whose it is.
pub(super) fn partner_line(m: &crate::programs::Measured, room: f64) -> String {
    let level = crate::programs::level(m.difficulty);
    let record = format!("{} of {} on {level}", m.won, m.of);
    let whole = format!("♦ Partner won {record}");
    match fit(&whole, style::TYPE_SMALL, room) == whole {
        true => whole,
        false => format!("♦ Won {record}"),
    }
}

/// The quiet line on a card without a partner: a result. Without the room the name of its side is left out, then whose result
/// it is; nothing is cut.
fn standard_line(s: &Scenario, room: f64) -> Option<String> {
    let named = |civ| {
        let at = s.civs.iter().position(|&c| c == civ)?;
        s.sides.get(at).map(|n| n.trim().to_string())
    };
    let fits = |l: &&String| fit(l, style::TYPE_FINE, room) == **l;
    if let Some(p) = better_of(s) {
        let points = format!("{:.0} of {} points", p.mean, p.needed);
        let lines = [
            format!("Partner: {points} · standard AI {:.0}", p.standard),
            format!("Partner: {points}"),
        ];
        return lines.iter().find(fits).or(lines.last()).cloned();
    }
    let Some(found) = counted(s) else {
        let fault = s
            .starts
            .iter()
            .find_map(|t| crate::standard::fault(t.which()));
        return fault.map(|_| "The standard AI cannot play it".into());
    };
    let lines = found.card(s.decides, named);
    lines.iter().find(fits).or(lines.last()).cloned()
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
        self.card_row = 0;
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

    /// The groups of the scenarios that the search leaves, in their order.
    fn groups(&self, all: &Catalogue) -> Vec<(&'static str, Vec<usize>)> {
        let mut out: Vec<usize> = (0..all.scenarios.len())
            .filter(|&n| all.scenarios[n].answers(&self.search))
            .collect();
        let of = |n: &usize| &all.scenarios[*n];
        let mut groups = match self.card_sort {
            Sort::Played => {
                self.sort_cards(all, &mut out);
                let with = |n: &usize| partner_of(of(n)).is_some();
                let (with, without): (Vec<_>, Vec<_>) = out.into_iter().partition(with);
                let rest = if with.is_empty() {
                    "Scenarios"
                } else {
                    "Other scenarios"
                };
                vec![("Play with an AI partner", with), (rest, without)]
            }
            Sort::Date { back } => {
                let (mut dated, none): (Vec<_>, Vec<_>) =
                    out.into_iter().partition(|n| of(n).when.is_some());
                // Of the same date by name, whichever way.
                match back {
                    true => dated.sort_by_key(|n| std::cmp::Reverse(of(n).when)),
                    false => dated.sort_by_key(|n| of(n).when),
                }
                vec![("Scenarios", dated), ("No date", none)]
            }
            Sort::Name => vec![("Scenarios", out)],
            Sort::Wins => {
                // Who has not been counted stands behind those that nobody wins.
                out.sort_by_cached_key(|n| std::cmp::Reverse(what_wins(of(n))));
                vec![("Scenarios", out)]
            }
        };
        groups.retain(|g| !g.1.is_empty());
        if let Some(first) = groups.first_mut().filter(|_| self.watch_next) {
            first.0 = "Choose a scenario to watch";
        }
        groups
    }

    fn rows(&self, all: &Catalogue) -> Vec<Row> {
        let groups = self.groups(all).into_iter();
        let row = |(n, cards): (usize, &[usize]), heading| Row {
            heading: (n == 0).then_some(heading),
            cards: cards.to_vec(),
        };
        groups
            .flat_map(|(heading, cards)| {
                let rows = cards.chunks(ACROSS).enumerate();
                rows.map(|r| row(r, heading)).collect::<Vec<_>>()
            })
            .collect()
    }

    /// The rows that are seen when `first` is at the top, with their places.
    fn seen_from(rows: &[Row], first: usize) -> Vec<(usize, f64)> {
        let mut out = Vec::new();
        let mut y = CARDS_Y;
        for (n, row) in rows.iter().enumerate().skip(first) {
            if n > first && row.heading.is_some() {
                y += HEADING;
            }
            if y + CARD_H > CARDS_END {
                break;
            }
            out.push((n, y));
            y += CARD_STEP;
        }
        out
    }

    /// The first row with which the last one is still seen.
    fn last_top(rows: &[Row]) -> usize {
        let whole = |&first: &usize| {
            let seen = Self::seen_from(rows, first);
            seen.last().is_none_or(|s| s.0 + 1 == rows.len())
        };
        (0..rows.len()).find(whole).unwrap_or(0)
    }

    fn top(&self, rows: &[Row]) -> usize {
        self.card_row.min(Self::last_top(rows))
    }

    /// The bar beside the cards, where there are more than can be seen.
    pub(super) fn card_bar(&self) -> Option<bars::Bar> {
        let rows = self.rows(&self.catalogue());
        let last = Self::last_top(&rows);
        let place = (self.stage_w - 20., CARDS_Y, bars::BAR, CARDS_END - CARDS_Y);
        bars::Bar::of_rows(place, self.top(&rows), rows.len() - last, rows.len())
    }

    /// The thumb of that bar begins here now.
    pub(super) fn cards_to(&mut self, to: f64) {
        let rows = self.rows(&self.catalogue());
        let seen = rows.len() - Self::last_top(&rows);
        if let Some(bar) = self.card_bar() {
            self.scroll_cards(bar.row_at(to, seen, rows.len()));
        }
    }

    /// Another row at the top. The frame stays on its card as long as that is seen, and on any other button.
    pub(super) fn scroll_cards(&mut self, first: usize) {
        let rows = self.rows(&self.catalogue());
        let held = self.buttons().get(self.focus_button).cloned();
        self.card_row = first.min(Self::last_top(&rows));
        let Some(held) = held else { return };
        let same = |b: &Button| match (&b.action, &held.action) {
            (Action::Gallery(a), Action::Gallery(was)) => {
                a == was && (b.y >= CARDS_Y) == (held.y >= CARDS_Y)
            }
            _ => false,
        };
        match self.buttons().iter().position(same) {
            Some(at) => self.focus_button = at,
            None => self.focus_first_card(),
        }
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
        // Before the first game: one that can be played with a partner, if there is such.
        let partner = |s: &Scenario| partner_of(s).is_some();
        let first = all.scenarios.iter().position(partner).unwrap_or(0);
        match all.scenarios.get(first) {
            Some(s) => Hero {
                kicker: "Scenario",
                title: s.title.clone(),
                lines: s.lines().into_iter().take(1).collect(),
                buttons: vec![("Play", Go::Card(first))],
                picture: Some(first),
            },
            None if all.installed => world(vec!["No two are alike.".into()]),
            None => world(vec![
                "The open demo needs nothing else. With Test of Time come its".into(),
                "scenarios, its rules and its pictures.".into(),
            ]),
        }
    }

    /// Left and width of the cards in this column.
    fn card_place(&self, col: usize) -> (f64, f64) {
        let gaps = GAP * (ACROSS - 1) as f64;
        let w = ((self.stage_w - 2. * EDGE - gaps) / ACROSS as f64).floor();
        (EDGE + col as f64 * (w + GAP), w)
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
        let rows = self.rows(&all);
        for (row, y) in Self::seen_from(&rows, self.top(&rows)) {
            for (col, &n) in rows[row].cards.iter().enumerate() {
                let (x, w) = self.card_place(col);
                add(x, y, w, CARD_H, &all.scenarios[n].title, Go::Card(n));
            }
        }
        if all.scenarios.len() > 1 {
            let date = match self.card_sort {
                Sort::Date { back: false } => "by date, oldest first",
                Sort::Date { back: true } => "by date, newest first",
                _ => "by date",
            };
            // From the right: what is chosen has the longer words.
            let mut x = self.stage_w - EDGE;
            for (label, sort) in [
                ("what the AI wins", Sort::Wins),
                ("by name", Sort::Name),
                (date, Sort::Date { back: false }),
                ("last played", Sort::Played),
            ] {
                let w = style::letters_width(label, style::TYPE_SMALL) * style::WIDEST;
                let w = w.ceil() + 2. * SORT_PAD;
                x -= w;
                add(x, HEAD_Y, w, 24., label, Go::Sort(sort));
                x -= 4.;
            }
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
        add(724., 58., 200., 34., "Colours…".into(), Action::Colours);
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
                let all = self.catalogue();
                let path = all.scenarios.get(n).map(|s| self.first_start(s));
                self.open_card(&path.ok_or("That scenario is no longer there")?)?;
            }
            Go::Sort(sort) => {
                self.card_sort = match (self.card_sort, sort) {
                    (Sort::Date { back }, Sort::Date { .. }) => Sort::Date { back: !back },
                    _ => sort,
                };
                self.card_row = 0;
                let same = |b: &Button| match (&b.action, sort) {
                    (Action::Gallery(Go::Sort(Sort::Date { .. })), Sort::Date { .. }) => true,
                    (Action::Gallery(Go::Sort(s)), sort) => *s == sort,
                    _ => false,
                };
                self.focus_button = self.buttons().iter().position(same).unwrap_or(0);
                self.remember_setup(None);
            }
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

    /// The file that a card opens: its own; of several versions the one played last, or one with a partner.
    fn first_start(&self, s: &Scenario) -> String {
        if s.versions == 0 {
            return s.path().into();
        }
        let played = self.last.iter().flat_map(|l| &l.played);
        let mut played = played.filter_map(|p| s.starts.iter().find(|t| same(&t.path, p)));
        let partner = |t: &&pictures::Start| crate::programs::partner(t.which()).is_some();
        let first = played.next().or_else(|| s.starts.iter().find(partner));
        first.map_or_else(|| s.path().into(), |t| t.path.clone())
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

    /// By as many rows as are seen.
    fn turn_cards(&mut self, down: bool) {
        let rows = self.rows(&self.catalogue());
        let top = self.top(&rows);
        let to = match down {
            true => top + Self::seen_from(&rows, top).len(),
            // The one above that is seen with the one at the top now, if it has the room.
            false => (0..top)
                .find(|&n| {
                    Self::seen_from(&rows, n)
                        .last()
                        .is_some_and(|s| s.0 + 1 >= top)
                })
                .unwrap_or(0),
        };
        self.card_row = to.min(Self::last_top(&rows));
        if self.card_row != top {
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
            "PageDown" => self.turn_cards(true),
            "PageUp" => self.turn_cards(false),
            "Enter" if typed && !self.home.trim().is_empty() && self.focus_button == 0 => {
                return Some(self.action(Action::Gallery(Go::Folder)));
            }
            "Escape" => {
                self.watch_next = false;
                self.search.clear();
                self.card_row = 0;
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
        self.card_row = 0;
        self.focus_first_card();
    }

    /// Moves the focus to the next button in the direction of an arrow; at the edge of the cards to the
    /// next row of theirs, and from the end of one row to the beginning of the next.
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
        if card && self.in_gallery() {
            self.card_arrow(
                (dx, dy),
                next.filter(|&n| dy < 0. && buttons[n].y < CARDS_Y),
            );
        } else if let Some(n) = next {
            self.focus_button = n;
        }
        true
    }

    /// From a card to the next one, which may have to be drawn up first; `above` is the button over the first row.
    fn card_arrow(&mut self, (dx, dy): (f64, f64), above: Option<usize>) {
        let all = self.catalogue();
        let rows = self.rows(&all);
        let held = self.buttons().get(self.focus_button).cloned();
        let Some(Action::Gallery(Go::Card(held))) = held.map(|b| b.action) else {
            return;
        };
        let at = |(n, r): (usize, &Row)| Some((n, r.cards.iter().position(|&c| c == held)?));
        let Some((row, col)) = rows.iter().enumerate().find_map(at) else {
            return;
        };
        let to = if dx > 0. {
            let next = rows.get(row + 1).map(|_| (row + 1, 0));
            (rows[row].cards.len() > col + 1)
                .then_some((row, col + 1))
                .or(next)
        } else if dx < 0. {
            let before = row.checked_sub(1).map(|r| (r, rows[r].cards.len() - 1));
            col.checked_sub(1).map(|c| (row, c)).or(before)
        } else if dy > 0. {
            let below = rows
                .get(row + 1)
                .map(|r| (row + 1, col.min(r.cards.len() - 1)));
            below
        } else {
            row.checked_sub(1)
                .map(|r| (r, col.min(rows[r].cards.len() - 1)))
        };
        let Some((row, col)) = to else {
            self.focus_button = above.unwrap_or(self.focus_button);
            return;
        };
        let top = self.top(&rows);
        let seen = |first: usize| Self::seen_from(&rows, first).iter().any(|s| s.0 == row);
        self.card_row = match row < top {
            true => row,
            false => (top..=row).find(|&first| seen(first)).unwrap_or(row),
        };
        let wanted = rows[row].cards[col];
        let card = |b: &Button| {
            b.y >= CARDS_Y && matches!(b.action, Action::Gallery(Go::Card(n)) if n == wanted)
        };
        self.focus_button = self.buttons().iter().position(card).unwrap_or(0);
    }

    /// The picture behind a page or a box: the scenario's whose page is open, else a scene of the installation.
    pub(super) fn backdrop(&self, draws: &mut Vec<Draw>) {
        let w = self.stage_w;
        draws.push(rect(0., 0., w, 768., style::night()));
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
        if whose.starts_with('m') {
            let none = || atlas::Sprite {
                w: 1,
                h: 1,
                rgba: vec![0; 4],
            };
            let picture = self.modpack_picture(whose, w, h);
            return Some(picture.unwrap_or_else(none));
        }
        let whole = match whose.strip_prefix('s') {
            Some(n) => {
                let n: u32 = n.parse().ok()?;
                let scene = Scene::ALL.into_iter().find(|&s| s as u32 == n)?;
                Some(pictures::scene(home, scene))
            }
            None => {
                let mark = u64::from_str_radix(whose, 16).ok()?;
                let all = self.catalogue();
                intro::title_image(home, &all.pictured(mark)?.picture_of)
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
            "hero" => pictures::banner(&whole, room, style::rgb(style::night())),
            "head" => pictures::beside_words(&whole, room, style::rgb(style::night())),
            // A kind of game on its low card: the middle of its scene.
            "card" if whose.starts_with('s') => pictures::filling(&whole, room, 0.35),
            // Of a painting the upper part matters, of a scene the ground.
            _ if whose.starts_with('s') => pictures::filling(&whole, room, 0.9),
            _ => pictures::filling(&whole, room, 1. / 3.),
        };
        let out = match what {
            "back" => pictures::dim(&out, style::rgb(style::night()), self.behind_a_box()),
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
            draws.push(rect(x - 3., y - 3., w + 6., b.h + 6., style::gold()));
        }
        draws.push(rect(x, y, w, b.h, style::card()));
        // A card without a picture has the first letters of its name; so has one whose picture cannot be read.
        let mark = crate::resources::fingerprint(s.title.as_bytes());
        let (ground, letters) =
            style::fixed::QUIET[(mark % style::fixed::QUIET.len() as u64) as usize];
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
        let won = partner_of(s).and_then(|p| p.won());
        let badge = match &won {
            Some(m) => Some((
                partner_line(m, w - 16.),
                style::primary(),
                style::on_primary(),
            )),
            None => standard_line(s, w - 16.).map(|line| (line, style::badge(), style::text_dim())),
        };
        if let Some((words, ground, color)) = badge {
            let sizes = [style::TYPE_BODY, style::TYPE_SMALL, style::TYPE_FINE];
            let sizes = if won.is_some() {
                &sizes[..]
            } else {
                &sizes[1..]
            };
            let size = front::size_for(&words, sizes, w - 16.);
            let (top, high) = (y + PICTURE_H - 24., 24.);
            draws.push(rect(x, top, w, high, ground));
            let down = ((high - f64::from(size) * 1.1) / 2.).round();
            let words = fit(&words, size, w - 16.);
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
            style::text_bright(),
        ));
        let line = self.card_words(s, small, w - 16.);
        draws.push(text(
            x + 8.,
            y + PICTURE_H + 30.,
            &line,
            small,
            style::text_dim(),
        ));
    }

    /// The line under a card's name: when it plays, or which of two with one name it is.
    fn card_words(&self, s: &Scenario, size: u32, room: f64) -> String {
        let mut lines = s.lines();
        if let Some(folder) = &s.folder {
            let from = s.dates.as_ref().map(|d| &d.0);
            let when = from.filter(|_| matches!(self.card_sort, Sort::Date { .. }));
            let head = when.map_or_else(|| "in ".into(), |d| format!("{d} · "));
            // Where two differ stands at the end.
            let mut tail: Vec<char> = folder.chars().collect();
            let mut line = format!("{head}{folder}");
            while fit(&line, size, room) != line && tail.len() > 4 {
                tail.remove(0);
                line = format!("{head}…{}", tail.iter().collect::<String>());
            }
            lines = vec![line];
        }
        let fits = |l: &&String| fit(l, size, room) == **l;
        let line = lines.iter().find(fits).or(lines.last());
        fit(line.map_or("", |l| l), size, room)
    }

    pub(super) fn own_button(b: &Button, focused: bool, main: bool, draws: &mut Vec<Draw>) {
        let (fill, color, size) = match (main, focused) {
            (true, true) => (
                style::primary_focus(),
                style::on_primary(),
                style::TYPE_TITLE,
            ),
            (true, false) => (style::primary(), style::on_primary(), style::TYPE_TITLE),
            (false, true) => (style::select(), style::text_bright(), style::TYPE_BODY),
            (false, false) => (style::card(), style::text(), style::TYPE_BODY),
        };
        if focused {
            draws.push(rect(b.x - 2., b.y - 2., b.w + 4., b.h + 4., style::white()));
        } else if !main {
            let line = style::gold_dim();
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
        draws.push(rect(0., 0., w, 768., style::night()));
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
        let color = style::faint();
        draws.push(text(EDGE, 38., "ToTEngine", style::TYPE_BODY, color));
        let room = w * 0.72;
        draws.push(text(
            EDGE,
            96.,
            hero.kicker,
            style::TYPE_BODY,
            style::gold(),
        ));
        // Smaller rather than over the middle of the picture.
        let fits = |&s: &u32| style::letters_width(&hero.title, s) * style::WIDEST <= w * 0.46;
        let size = NAME_SIZES.into_iter().find(fits).unwrap_or(NAME_SIZES[3]);
        draws.push(text(
            EDGE,
            118. + f64::from(NAME_SIZES[0] - size) / 2.,
            &fit(&hero.title, size, room),
            size,
            style::white(),
        ));
        for (n, line) in hero.lines.iter().enumerate() {
            let y = 184. + n as f64 * 24.;
            let line = fit(line, style::TYPE_BODY, room);
            draws.push(text(EDGE, y, &line, style::TYPE_BODY, style::text()));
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
                style::text_bright(),
            ));
            let line = "Type the folder in which it is installed and press Enter; your scenarios will stand here.";
            draws.push(text(EDGE, 426., line, style::TYPE_BODY, style::text()));
            let line =
                "For example C:\\Games\\Civ2ToT, or /home/me/CIVTOT. ToTEngine only reads it.";
            draws.push(text(EDGE, 514., line, style::TYPE_SMALL, style::text_dim()));
        }
        for (n, b) in self.gallery_buttons().iter().enumerate() {
            let focused = n == self.focus_button;
            match &b.action {
                Action::Gallery(Go::Card(card)) if b.y >= CARDS_Y => {
                    self.card_draws(&all.scenarios[*card], b, focused, draws);
                }
                Action::Gallery(Go::Sort(sort)) => {
                    let chosen = match (sort, self.card_sort) {
                        (Sort::Date { .. }, Sort::Date { .. }) => true,
                        (a, b) => *a == b,
                    };
                    let color = match chosen || focused {
                        true => style::text_bright(),
                        false => style::text_dim(),
                    };
                    let size = style::TYPE_SMALL;
                    let x = b.x + SORT_PAD;
                    draws.push(text(x, b.y + 5., &b.label, size, color));
                    if chosen || focused {
                        let wide = style::letters_width(&b.label, size).round();
                        let line = if focused {
                            style::white()
                        } else {
                            style::gold()
                        };
                        draws.push(rect(x, b.y + 21., wide, 1., line));
                    }
                }
                _ => Self::own_button(b, focused, n == 0, draws),
            }
        }
    }

    fn cards_head(&self, all: &Catalogue, draws: &mut Vec<Draw>) {
        let title = style::TYPE_TITLE;
        if all.scenarios.is_empty() {
            let bright = style::text_bright();
            draws.push(text(EDGE, HEAD_Y, "Scenarios", title, bright));
            let line = "This installation has no scenarios yet. A scenario is a folder with a .scn file in it.";
            draws.push(text(EDGE, 400., line, style::TYPE_BODY, style::text()));
            return;
        }
        // Beside the name of the game, for the line over the cards names their group.
        let x = EDGE + style::letters_width("ToTEngine", style::TYPE_BODY) * style::WIDEST + 30.;
        let search = match self.search.as_str() {
            "" => "Type to search".to_string(),
            typed => format!("Search: {typed}_"),
        };
        let color = match self.search.is_empty() {
            true => style::faint(),
            false => style::gold(),
        };
        let end = self.stage_w - EDGE - 4. * 120. - 12.;
        let search = fit(&search, style::TYPE_BODY, end - x);
        draws.push(text(x, 38., &search, style::TYPE_BODY, color));
        let sorts = self.gallery_buttons();
        let sorts = sorts
            .iter()
            .filter(|b| matches!(b.action, Action::Gallery(Go::Sort(_))));
        if let Some(left) = sorts.map(|b| b.x).reduce(f64::min) {
            let size = style::TYPE_SMALL;
            let wide = style::letters_width("Sort:", size) * style::WIDEST + 8.;
            draws.push(text(
                left - wide,
                HEAD_Y + 5.,
                "Sort:",
                size,
                style::faint(),
            ));
        }
        let rows = self.rows(all);
        if rows.is_empty() {
            let bright = style::text_bright();
            draws.push(text(EDGE, HEAD_Y, "Scenarios", title, bright));
            let line = "No scenario has that in its name or among its sides. Esc shows all again.";
            draws.push(text(EDGE, 400., line, style::TYPE_BODY, style::text()));
            return;
        }
        let top = self.top(&rows);
        for (n, y) in Self::seen_from(&rows, top) {
            // At the top the heading stands also when its group has begun further up.
            let heading = match n == top {
                true => rows[..=n].iter().rev().find_map(|r| r.heading),
                false => rows[n].heading,
            };
            if let Some(words) = heading {
                let color = match words == "Play with an AI partner" {
                    true => style::gold(),
                    false => style::text_bright(),
                };
                let y = if n == top { HEAD_Y } else { y - HEADING + 1. };
                draws.push(text(EDGE, y, words, title, color));
            }
        }
        if let Some(bar) = self.card_bar() {
            bar.draw(1, draws);
        }
    }

    /// The ground of the pages for watching and options, without their buttons.
    pub(super) fn page_draws(&self, draws: &mut Vec<Draw>) {
        self.backdrop(draws);
        let start = draws.len();
        let head = |y: f64, words: &str, draws: &mut Vec<Draw>| {
            draws.push(text(100., y, words, style::TYPE_BODY, style::text_bright()));
        };
        let small = |x: f64, y: f64, words: &str, draws: &mut Vec<Draw>| {
            draws.push(text(x, y, words, style::TYPE_SMALL, style::text()));
        };
        let title = |x: f64, y: f64, words: &str, draws: &mut Vec<Draw>| {
            let size = style::TYPE_DISPLAY;
            draws.push(text(x, y, words, size, style::text_bright()));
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
                    draws.push(rect(x, y, w, 34., style::field()));
                    let words = fit(value, style::TYPE_BODY, w - 20.);
                    let (size, color) = (style::TYPE_BODY, style::text_field());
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
                let (size, color) = (style::TYPE_FINE, style::text_dim());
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
            let edge = |x, y, w, h| rect(x, y, w, h, style::text_bright());
            Tip {
                x: b.x,
                y: b.y,
                hw: b.w / 2.,
                hh: b.h / 2.,
                diamond: false,
                brief: false,
                route: None,
                draws: vec![
                    rect(b.x, b.y, b.w, b.h, style::gleam_key()),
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
