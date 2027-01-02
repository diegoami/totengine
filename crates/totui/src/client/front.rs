//! The first page before a scenario begins, over the whole window: what it is called and what its author tells, the ways
//! to play it, the sides, the settings, and the links to the pages of [`brief`]. The whole layout is [`Client::front`];
//! every button is drawn where it is placed, so what is seen and what can be clicked are never two lists.

use super::brief::{self, Page};
use super::gallery::{picture_name, EDGE};
use super::saves::fit;
use super::scenario::ScenarioChoice;
use super::*;
use crate::programs::{Measured, Program};

/// How a scenario is begun.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Way {
    /// Beside the program that knows the side.
    Together,
    Alone,
    /// That program plays the side, and the person looks on.
    Watch,
    /// Beside the standard AI, where no program is a partner.
    Standard,
}

/// The head with a picture is a third of the window; without one it is as high as its words.
pub(super) const HEAD: f64 = 256.;
const LOWEST_HEAD: f64 = 148.;
/// So much of the width the picture has, at the right.
pub(super) const PICTURED: f64 = 0.45;
pub(super) const TITLES: [u32; 4] = [40, 32, 24, 20];
/// Lines of the author's own words.
const TOLD: usize = 2;
pub(super) const LINE: f64 = 21.;
pub(super) const SMALL: f64 = 18.;
/// Where nothing of the page stands any more: the status line has the rest.
pub(super) const END: f64 = 738.;
pub(super) const GAP: f64 = 14.;
const CARD_H: f64 = 172.;
const SIDES_H: f64 = 78.;
const SETTINGS_H: f64 = 74.;
const LINKS_H: f64 = 24.;
/// Inside a card.
const PAD: f64 = 18.;
const KEY_H: f64 = 40.;
const FIGURE: u32 = 40;
const FIGURE_W: f64 = 176.;

/// What stands on the page.
pub(super) struct Sheet {
    pub(super) draws: Vec<Draw>,
    pub(super) buttons: Vec<Button>,
    pub(super) focus: usize,
}

#[derive(Clone, Copy, PartialEq)]
pub(super) enum Look {
    /// The way that Enter takes.
    Gold,
    Quiet,
    Link(u32),
}

pub(super) fn wide(words: &str, size: u32) -> f64 {
    style::letters_width(words, size) * style::WIDEST
}

/// Words in lines that fit in the widest of the clients' faces.
fn lines_for(words: &str, size: u32, room: f64) -> Vec<String> {
    brief::plain_wrap(words, size, room * 1.06 / style::WIDEST)
}

/// The first of these sizes at which the words fit, or the last.
pub(super) fn size_for(words: &str, sizes: &[u32], room: f64) -> u32 {
    let fits = |&&s: &&u32| wide(words, s) <= room;
    let found = sizes.iter().find(fits).or(sizes.last());
    found.copied().unwrap_or(style::TYPE_BODY)
}

impl Sheet {
    pub(super) fn words(&mut self, x: f64, y: f64, words: &str, size: u32, color: &str) {
        self.draws.push(text(x, y, words, size, color));
    }

    /// Words in lines; where they end.
    pub(super) fn lines(
        &mut self,
        (x, y): (f64, f64),
        lines: &[String],
        size: u32,
        color: &str,
    ) -> f64 {
        let step = if size > style::TYPE_SMALL {
            LINE
        } else {
            SMALL
        };
        for (n, line) in lines.iter().enumerate() {
            self.words(x, y + n as f64 * step, line, size, color);
        }
        y + lines.len() as f64 * step
    }

    pub(super) fn button(
        &mut self,
        place: (f64, f64, f64, f64),
        label: &str,
        action: Action,
    ) -> bool {
        let (x, y, w, h) = place;
        self.buttons.push(Button {
            x,
            y,
            w,
            h,
            label: label.into(),
            action,
        });
        self.buttons.len() - 1 == self.focus
    }

    pub(super) fn key(
        &mut self,
        place: (f64, f64, f64, f64),
        label: &str,
        action: Action,
        look: Look,
    ) {
        let focused = self.button(place, label, action);
        let (x, y, _, h) = place;
        if let Look::Link(size) = look {
            let color = if focused {
                style::white()
            } else {
                style::text_bright()
            };
            self.words(x, y + 2., label, size, color);
            let long = style::letters_width(label, size);
            let line = if focused { 2. } else { 1. };
            let under = if focused {
                style::gold()
            } else {
                style::gold_dim()
            };
            self.draws.push(rect(x, y + h - 3., long, line, under));
        } else if let Some(b) = self.buttons.last() {
            Client::own_button(b, focused, look == Look::Gold, &mut self.draws);
        }
    }

    pub(super) fn link(&mut self, x: f64, y: f64, label: &str, size: u32, action: Action) -> f64 {
        let w = wide(label, size).ceil();
        self.key(
            (x, y, w, f64::from(size) + 8.),
            label,
            action,
            Look::Link(size),
        );
        x + w
    }

    pub(super) fn card(&mut self, (x, y, w, h): (f64, f64, f64, f64), gold: bool) {
        let (edge, line, ground) = match gold {
            true => (2., style::gold(), style::card_gold()),
            false => (1., style::gold_dim(), style::card()),
        };
        self.draws.push(rect(x, y, w, h, line));
        self.draws.push(rect(
            x + edge,
            y + edge,
            w - 2. * edge,
            h - 2. * edge,
            ground,
        ));
    }

    /// The words of a card between its title and its button, as large as there is room.
    pub(super) fn card_words(&mut self, (x, y): (f64, f64), words: &str, room: (f64, f64)) {
        let size = [style::TYPE_BODY, style::TYPE_SMALL]
            .into_iter()
            .find(|&s| {
                let step = if s > style::TYPE_SMALL { LINE } else { SMALL };
                lines_for(words, s, room.0).len() as f64 * step <= room.1
            });
        let size = size.unwrap_or(style::TYPE_SMALL);
        let lines = lines_for(words, size, room.0);
        self.lines((x, y), &lines, size, style::text());
    }
}

/// Small words over large ones: one of the settings.
struct Cell {
    what: &'static str,
    value: String,
    /// It is not as the author made it.
    other: bool,
    action: Action,
}

/// What the standard AI beside a person knows in a scenario.
const SEES: &str = "the whole board, as the computer's sides do";

impl ScenarioChoice {
    /// The program that plays the side chosen with a person and has won: what the page offers first.
    pub(super) fn partner(&self) -> Option<&'static Program> {
        self.program().filter(|p| p.is_partner())
    }

    /// The places in the list of sides that have such a program, the best first.
    pub(super) fn partners(&self) -> impl Iterator<Item = (usize, &'static Program)> + '_ {
        let civs = self.preflight.civs.iter().enumerate();
        let all = civs.filter_map(|(n, c)| {
            let knows = crate::programs::beside(self.which(), c.civ);
            Some((n, knows.filter(|p| p.is_partner())?))
        });
        crate::programs::best_first(all.collect(), |p| p.1).into_iter()
    }

    /// The places of the sides that a program plays better than the standard AI, without being a partner.
    pub(super) fn betters(&self) -> impl Iterator<Item = usize> + '_ {
        let civs = self.preflight.civs.iter().enumerate();
        civs.filter_map(|(n, c)| {
            let p = crate::programs::beside(self.which(), c.civ)?;
            let merit = !p.is_standard() && !p.won().is_some_and(|m| m.as_often_idle());
            (merit && p.better().is_some()).then_some(n)
        })
    }

    /// What Enter does on the first page.
    pub(super) fn first_way(&self) -> Way {
        match self.partner() {
            Some(_) => Way::Together,
            None => Way::Alone,
        }
    }

    /// The figure's own line: on which level it was won, and what is otherwise in the game that begins here.
    fn figure_said(&self, m: &Measured) -> String {
        let of = |level: &levels::Level, n: u8| level.named(n).to_string();
        let on = of(&self.difficulty, m.difficulty);
        let mut other = Vec::new();
        if let Some(now) = self.difficulty.level().filter(|&n| n != m.difficulty) {
            other.push(format!("on {}", of(&self.difficulty, now)));
        }
        if let Some(now) = self.barbarians.level().filter(|&n| n != m.barbarians) {
            other.push(format!("with {}", of(&self.barbarians, now)));
        }
        let theirs = engine::lineup::LineUp::parse(&m.against).ok();
        if self.one_for_all().is_none() || self.one_for_all() != theirs.and_then(|l| l.alike()) {
            other.push("against these opponents".into());
        }
        if self.options_chosen() {
            other.push("with these options".into());
        }
        match other.as_slice() {
            [] => format!("test games won on {on}"),
            [one] => format!("won on {on}; not measured {one}"),
            _ => format!("won on {on}; not measured with these settings"),
        }
    }

    /// Something of the other options is not as the page opens with it.
    fn options_chosen(&self) -> bool {
        let files = self.level != 0 || self.start.is_some() || self.lot.is_some();
        files || self.maps > 1 && !self.all_maps || !self.totpp.is_empty() && !self.totpp_rules
    }

    fn cells(&self, room: f64) -> Vec<Cell> {
        let mut out = Vec::new();
        for (what, level, action) in [
            ("Difficulty", &self.difficulty, Action::NextDifficulty),
            ("Barbarians", &self.barbarians, Action::NextBarbarians),
        ] {
            out.extend(level.now().map(|now| Cell {
                what,
                value: now.into(),
                other: level.chosen.is_some(),
                action,
            }));
        }
        if let Some(value) = self.leader.said(self.civ, room) {
            out.push(Cell {
                what: "You are",
                value,
                other: self.leader.chosen() != (None, None),
                action: Action::OpenLeader,
            });
        }
        let (value, action) = match (self.offers_original(), self.one_for_all()) {
            (true, Some(bot)) => (watch::bot_name(bot), Action::Opponents),
            (true, None) => ("each its own AI", Action::Opponents),
            (false, _) => (
                watch::bot_name(self.policy),
                Action::StartPage(Page::Options),
            ),
        };
        out.push(Cell {
            what: "Opponents",
            value: capital(value),
            other: self.offers_original() && self.one_for_all() != Some(AiPolicy::OriginalUnits1),
            action,
        });
        if let Some(at) = self.files.iter().position(|s| s.path == self.path) {
            out.push(Cell {
                what: match self.files[at].version {
                    Some(_) => "Version",
                    None => "Start",
                },
                value: self.start_words(at),
                other: at > 0 && self.files[at].version.is_none(),
                action: Action::StartPage(Page::Starts(0)),
            });
        }
        if !self.paints.is_empty() {
            let chosen = (self.painted.checked_sub(1)).and_then(|n| self.paints.get(n));
            out.push(Cell {
                what: "Pictures",
                value: chosen.map_or("The author's".into(), |p| p.title.clone()),
                other: chosen.is_some(),
                action: Action::StartPage(Page::Pictures(0)),
            });
        }
        if self.has_options() {
            out.push(Cell {
                what: "More options",
                value: capital(&self.options_said(room)),
                other: self.options_chosen(),
                action: Action::StartPage(Page::Options),
            });
        }
        out
    }

    fn settings_head(&self) -> String {
        let his: Vec<String> = [&self.difficulty, &self.barbarians]
            .into_iter()
            .filter_map(levels::Level::his)
            .collect();
        match (his.is_empty(), self.options_chosen()) {
            (true, false) => "Settings, as the author made them".into(),
            (true, true) => "Settings".into(),
            _ if self.at_the_partners_level() => format!(
                "Settings · {} as in the partner's test games; the author's: {}",
                self.difficulty.now().unwrap_or_default(),
                his.join(", ")
            ),
            (false, _) => format!("Settings · the author's: {}", his.join(", ")),
        }
    }

    /// The first lines of what the author tells, and whether that is not all of it. A heading that only repeats the title
    /// is not told twice.
    fn told(&self, room: f64) -> (Vec<String>, bool) {
        let plain = |w: &str| {
            let letters = w.chars().filter(|c| c.is_alphanumeric());
            letters.flat_map(char::to_lowercase).collect::<String>()
        };
        let known = |w: &str| {
            let (title, w) = (plain(&self.title), plain(w));
            let date = self.date.as_deref().map(plain).unwrap_or_default();
            w.is_empty() || title.contains(&w) || date == w
        };
        let new = || self.intro.iter().filter(|p| !known(&p.text));
        // What stands in the middle are headings; some authors have nothing else.
        let text: Vec<&str> = match new().any(|p| !p.centred) {
            true => new().filter(|p| !p.centred).map(|p| &*p.text).collect(),
            false => new().map(|p| &*p.text).collect(),
        };
        let lines = text
            .iter()
            .flat_map(|t| lines_for(t, style::TYPE_BODY, room));
        let mut lines: Vec<String> = lines.filter(|l| !l.is_empty()).collect();
        let more = lines.len() > TOLD || text.len() < new().count();
        if lines.len() > TOLD {
            lines.truncate(TOLD);
            if let Some(last) = lines.last_mut() {
                // Whole words, and the sign that it goes on.
                while wide(&format!("{last} …"), style::TYPE_BODY) > room {
                    match last.rsplit_once(' ') {
                        Some((before, _)) => *last = before.into(),
                        None => break,
                    }
                }
                last.push_str(" …");
            }
        }
        (lines, more)
    }

    /// Whose objectives decide, where it is not the side chosen.
    fn who_decides(&self) -> Option<String> {
        let civs = &self.preflight.civs;
        let own = civs.get(self.civ)?.civ;
        let deciding = self.decides.filter(|&d| d != own && self.winnable)?;
        let name = civs.iter().find(|c| c.civ == deciding)?.name.trim();
        Some(format!(
            "The objectives of the {name} decide for all: their defeat is your victory."
        ))
    }

    /// Something can sit beside the person though no partner can: a program that has not won, or the standard AI.
    fn helped(&self) -> bool {
        self.offers_original() || self.program().is_some_and(|p| p.better().is_some())
    }

    /// How the standard AI fares with the side chosen.
    fn standard_said(&self) -> String {
        let civ = self.preflight.civs.get(self.civ).map(|c| c.civ);
        let level = self.difficulty.level();
        let found =
            civ.and_then(|civ| crate::standard::side_of(self.which(), civ, self.decides, level));
        let fault = || crate::standard::fault(self.which()).map(String::from);
        let said = found.map(|f| f.beside()).or_else(fault);
        said.unwrap_or_else(|| "Nobody has counted how it fares with this side".into())
    }

    /// What a program without a victory is said to have done, where the page offers none.
    fn unproven(&self) -> Option<String> {
        if self.partners().next().is_some() || self.knowers().iter().any(|p| p.better().is_some()) {
            return None;
        }
        let p = *self.knowers().first()?;
        let record = match p.measured.first() {
            Some(m) => format!("has won {} of {} test games", m.won, m.of),
            None => "has no measured victory".into(),
        };
        Some(format!("A program for the {} {record}.", p.side))
    }
}

impl Client {
    /// Whether the first page of a scenario is open.
    pub(super) fn front_open(&self) -> bool {
        matches!(&self.modal, Some(Modal::ScenarioStart(c)) if !c.seats_open && c.page == Page::Front)
    }

    /// Begins the scenario of the open page in this way.
    pub(super) fn begin_this_way(&mut self, way: Way) -> Result<(), String> {
        let Some(Modal::ScenarioStart(choice)) = &self.modal else {
            return Err("No scenario is chosen".into());
        };
        let mut choice = choice.clone();
        choice.companion = way != Way::Alone;
        choice.looks_on = way == Way::Watch;
        if matches!(way, Way::Together | Way::Watch) && choice.program().is_none() {
            return Err("No program knows this side".into());
        }
        self.start_scenario(&choice)
    }

    /// The whole first page on a stage `w` wide.
    pub(super) fn front(&self, choice: &ScenarioChoice, w: f64) -> Sheet {
        let mut ground = Vec::new();
        style::ground(&mut ground, (0., 0., w, 768.), style::page());
        let mut s = Sheet {
            draws: ground,
            buttons: Vec::new(),
            focus: self.focus_button,
        };
        // The keys come first in the order of Tab: the ways to play, and then what stands around them. So the head is
        // measured here and drawn with its links at the end.
        let head = self.front_head(choice, w, &mut s.draws);
        let parts = CARD_H + SIDES_H + SETTINGS_H + LINKS_H;
        let spare = (END - head.end - parts).max(0.);
        // Without a picture there is more room: between the parts first, then in the cards.
        let gap = (spare / 5.).clamp(8., 30.);
        let card_h = CARD_H + (spare - 5. * gap).clamp(0., 36.);
        let mut y = head.end + gap;
        Self::front_ways(choice, &mut s, w, y, card_h);
        y += card_h + gap;
        Self::front_sides(choice, &mut s, w, y);
        y += SIDES_H + gap;
        Self::front_settings(choice, &mut s, w, y);
        y += SETTINGS_H + gap;
        Self::front_links(choice, &mut s, w, y);
        let size = style::TYPE_SMALL;
        if let Some((x, y)) = head.more {
            s.link(x, y, "Read more", size, Action::StartPage(Page::Words(0)));
        }
        if choice.picture.is_some() {
            let label = "Larger picture";
            let long = wide(label, size).ceil();
            let x = w - EDGE - long;
            let y = head.end - 28.;
            s.draws
                .push(rect(x - 6., y - 2., long + 12., 24., style::label_glass()));
            s.link(x, y, label, size, Action::StartPage(Page::Picture));
        }
        s
    }

    fn front_ways(choice: &ScenarioChoice, s: &mut Sheet, stage: f64, y: f64, h: f64) {
        let inner = stage - 2. * EDGE;
        let key = |x: f64, w: f64| (x + PAD, y + h - KEY_H - 14., w - 2. * PAD, KEY_H);
        // Between the title and the key.
        let (top, room) = (y + 46., h - KEY_H - 14. - 46. - 4.);
        let title = |s: &mut Sheet, x: f64, w: f64, words: &str, color: &str| {
            let sizes = [style::TYPE_DISPLAY, style::TYPE_TITLE, style::TYPE_BODY];
            let size = size_for(words, &sizes, w - 2. * PAD);
            s.words(x + PAD, y + 12., words, size, color);
        };
        let partner = choice.partner();
        let other = choice.partners().next();
        let (mut x, mut narrow) = (EDGE, 0.);
        if partner.is_some() || other.is_some() {
            // With a card for the standard AI, which has more to say, all three have the same width.
            let part = match partner.is_none() && choice.helped() {
                true => 3.,
                false => 2.,
            };
            let w = ((inner - 2. * GAP) / part).floor();
            narrow = ((inner - 2. * GAP - w) / 2.).floor();
            s.card((x, y, w, h), partner.is_some());
            let name = "Play with an AI partner";
            if let Some(p) = partner {
                title(s, x, w - FIGURE_W, name, style::gold());
                let words = format!(
                    "It plays the {} with you: each turn it lists its moves, and you confirm, refuse or move yourself.",
                    p.side
                );
                let words = match p.won().is_some_and(|m| m.as_often_idle()) {
                    true => format!("{words} The side wins as often without an order."),
                    false => words,
                };
                let text = w - 2. * PAD - FIGURE_W - 10.;
                s.card_words((x + PAD, top), &words, (text, room));
                if let Some(m) = p.won() {
                    let middle = x + w - PAD - FIGURE_W / 2.;
                    let figure = format!("{} of {}", m.won, m.of);
                    let size = size_for(&figure, &[FIGURE, 32], FIGURE_W);
                    let at = |words: &str, size| middle - style::letters_width(words, size) / 2.;
                    s.words(at(&figure, size), y + 10., &figure, size, style::gold());
                    let small = style::TYPE_SMALL;
                    let said = lines_for(&choice.figure_said(&m), small, FIGURE_W);
                    for (n, line) in said.iter().enumerate() {
                        let y = y + 58. + n as f64 * SMALL;
                        s.words(at(line, small), y, line, small, style::text());
                    }
                }
                let label = "Play together [Enter]";
                s.key(key(x, w), label, Action::Accept, Look::Gold);
            } else if let Some((n, p)) = other {
                title(s, x, w, name, style::text_dim());
                let civ = choice.preflight.civs.get(choice.civ);
                let words = format!(
                    "No partner for the {} yet. One knows the {}.",
                    civ.map_or("side chosen", |c| c.name.trim()),
                    p.side
                );
                s.card_words((x + PAD, top), &words, (w - 2. * PAD, room));
                let label = format!("Choose the {}", p.side);
                s.key(key(x, w), &label, Action::ScenarioCiv(n), Look::Quiet);
            }
            x += w + GAP;
        }
        // Alone it is the wide one.
        let gold = partner.is_none();
        let w = match narrow > 0. {
            true => narrow,
            false if choice.helped() => ((inner - 2. * GAP) * 0.4).floor(),
            false => ((inner - GAP) * 0.62).floor(),
        };
        s.card((x, y, w, h), gold);
        let color = if gold {
            style::gold()
        } else {
            style::text_bright()
        };
        title(s, x, w, "Play alone", color);
        let others = match choice.one_for_all() {
            Some(bot) => format!("{} plays the others.", watch::bot_name(bot)),
            None => "each of the others has its own AI.".into(),
        };
        let words = format!("You give every order yourself; {others}");
        s.card_words((x + PAD, top), &words, (w - 2. * PAD, room));
        let (label, action, look) = match gold {
            true => ("Play alone [Enter]", Action::Accept, Look::Gold),
            false => ("Play alone", Action::Begin(Way::Alone), Look::Quiet),
        };
        s.key(key(x, w), label, action, look);
        x += w + GAP;

        // Where no program is a partner the standard AI can sit there, and claims nothing but what was counted.
        // One that has reached more than that AI without winning stands between it and a partner.
        let better = choice.program().and_then(|p| Some((p, p.better()?)));
        let helps = partner.is_none() && choice.helped();
        if helps {
            let w = match other.is_some() {
                true => stage - EDGE - x,
                false => ((stage - EDGE - x - GAP) / 2.).floor(),
            };
            s.card((x, y, w, h), false);
            if let Some((p, better)) = better {
                // The standard AI itself may have such a row.
                let (name, label) = match p.is_standard() {
                    true => ("The standard AI beside you", "Play with the standard AI"),
                    false => ("A partner knows this side", "Play together"),
                };
                title(s, x, w, name, style::text_bright());
                let words = better.said();
                s.card_words((x + PAD, top), &words, (w - 2. * PAD, room));
                let action = Action::Begin(Way::Together);
                s.key(key(x, w), label, action, Look::Quiet);
            } else {
                let whole = "Play with the standard AI beside you";
                let name = match wide(whole, style::TYPE_BODY) <= w - 2. * PAD {
                    true => whole,
                    false => "The standard AI beside you",
                };
                title(s, x, w, name, style::text_bright());
                let words = format!("It proposes, you decide. {}.", choice.standard_said());
                let more = format!("{words} It sees {SEES}.");
                let lines = lines_for(&more, style::TYPE_SMALL, w - 2. * PAD).len() as f64;
                let words = if lines * SMALL <= room { more } else { words };
                s.card_words((x + PAD, top), &words, (w - 2. * PAD, room));
                let action = Action::Begin(Way::Standard);
                s.key(key(x, w), "Play with the standard AI", action, Look::Quiet);
            }
            x += w + GAP;
            if other.is_some() {
                // To look on stands among the links then.
                return;
            }
        }

        let w = stage - EDGE - x;
        s.card((x, y, w, h), false);
        let (name, words, action) = match partner {
            Some(p) => (
                "Watch the partner",
                format!(
                    "It plays the {} itself. Take over whenever you like.",
                    p.side
                ),
                Action::Begin(Way::Watch),
            ),
            None => {
                let mut words = every_side(choice) + ", and you look on.";
                if let Some(more) = choice.unproven() {
                    words = format!("{words} {more}");
                }
                ("Watch", words, Action::WatchScenario)
            }
        };
        title(s, x, w, name, style::text_bright());
        s.card_words((x + PAD, top), &words, (w - 2. * PAD, room));
        s.key(key(x, w), "Watch", action, Look::Quiet);
    }

    fn front_sides(choice: &ScenarioChoice, s: &mut Sheet, w: f64, y: f64) {
        let known: Vec<usize> = choice.partners().map(|p| p.0).collect();
        let better: Vec<usize> = choice.betters().collect();
        let head = match (known.is_empty(), better.is_empty()) {
            (true, true) => "Your side",
            (false, true) => "Your side (♦ an AI partner knows it)",
            (true, false) => "Your side (◇ an AI better than the standard one knows it)",
            (false, false) => "Your side (♦ an AI partner knows it, ◇ a better AI)",
        };
        s.words(EDGE, y, head, style::TYPE_BODY, style::text_bright());
        if let Some(said) = choice.who_decides() {
            let x = EDGE + wide(head, style::TYPE_BODY) + 16.;
            let size = style::TYPE_SMALL;
            s.words(
                x,
                y + 2.,
                &fit(&said, size, w - EDGE - x),
                size,
                style::text_dim(),
            );
        }
        let civs = &choice.preflight.civs;
        let many = civs.len().max(1) as f64;
        let step = ((w - 2. * EDGE + 8.) / many).min(230.).floor();
        let label = |(n, c): (usize, &engine::scenario::ScenarioCiv)| {
            let knows = match (known.contains(&n), better.contains(&n)) {
                (true, _) => " ♦",
                (_, true) => " ◇",
                _ => "",
            };
            format!("{}{knows}", c.name.trim())
        };
        let labels: Vec<String> = civs.iter().enumerate().map(label).collect();
        let room = step - 8. - 16.;
        let all = |&size: &u32| labels.iter().all(|l| wide(l, size) <= room);
        let sizes = [style::TYPE_BODY, style::TYPE_SMALL, style::TYPE_FINE];
        let size = sizes.into_iter().find(all).unwrap_or(style::TYPE_FINE);
        for (n, label) in labels.iter().enumerate() {
            let place = (EDGE + n as f64 * step, y + 24., step - 8., 30.);
            let focused = s.button(place, label, Action::ScenarioCiv(n));
            let chosen = n == choice.civ;
            frame(&mut s.draws, place, focused, chosen);
            let color = if chosen {
                style::text_bright()
            } else {
                style::text()
            };
            let words = fit(label, size, room + 6.);
            let down = ((30. - f64::from(size) * 1.1) / 2.).round();
            s.words(place.0 + 8., place.1 + down, &words, size, color);
        }
        // Its figure stands on the standard AI's card, which may have no room for what it sees.
        let quiet = choice.program().is_none_or(|p| p.better().is_none());
        let counted = match choice.partner().is_none() && choice.offers_original() && quiet {
            true => format!("The standard AI beside you sees {SEES}"),
            false => String::new(),
        };
        let said = [choice.side_said(), counted]
            .into_iter()
            .filter(|w| !w.is_empty())
            .collect::<Vec<_>>()
            .join(" · ");
        let line = fit(&said, style::TYPE_SMALL, w - 2. * EDGE);
        s.words(EDGE, y + 60., &line, style::TYPE_SMALL, style::text_dim());
    }

    fn front_settings(choice: &ScenarioChoice, s: &mut Sheet, w: f64, y: f64) {
        let head = fit(&choice.settings_head(), style::TYPE_BODY, w - 2. * EDGE);
        s.words(EDGE, y, &head, style::TYPE_BODY, style::text_bright());
        // As many as there are mostly, so that the places stay from one scenario to the next; one more with modpacks.
        let most = if choice.paints.is_empty() { 6. } else { 7. };
        let step = ((w - 2. * EDGE + 8.) / most).floor();
        let room = step - 8. - 20.;
        for (n, cell) in choice.cells(room).into_iter().enumerate() {
            let place = (EDGE + n as f64 * step, y + 24., step - 8., 48.);
            let label = format!("{}: {}", cell.what, cell.value);
            let focused = s.button(place, &label, cell.action);
            frame(&mut s.draws, place, focused, false);
            let (x, small) = (place.0 + 10., style::TYPE_SMALL);
            s.words(x, place.1 + 5., cell.what, small, style::text_dim());
            let size = size_for(&cell.value, &[style::TYPE_BODY, small], room);
            let color = if cell.other {
                style::gold()
            } else {
                style::text_bright()
            };
            // The name of a start file is the first thing to go.
            let start = cell.what == "Start";
            let bare = cell.value.split(" (").next().filter(|_| start);
            let bare = bare.unwrap_or(&cell.value);
            let value = match wide(&cell.value, size) <= room {
                true => cell.value.clone(),
                false => fit(bare, size, room),
            };
            s.words(x, place.1 + 24., &value, size, color);
        }
    }

    fn front_links(choice: &ScenarioChoice, s: &mut Sheet, w: f64, y: f64) {
        let page = Action::StartPage;
        let mut links: Vec<(String, Action)> = Vec::new();
        if !choice.knowers().is_empty() {
            let words = match choice.partners().next() {
                Some(_) => "About the partner and its plan",
                None => "About the program that knows it",
            };
            links.push((words.into(), page(Page::Knowers(0))));
        }
        if !choice.manual.is_empty() {
            links.push(("The author's ReadMe".into(), page(Page::Manual(0))));
        }
        let words = format!("What is different here ({})", choice.different().len());
        links.push((words, page(Page::Different(0))));
        if crate::standard::of(choice.which()).is_some() {
            links.push(("The standard AI's games".into(), page(Page::Standard)));
        }
        // With a partner the card shows that one, or there is no room for a card.
        if choice.partner().is_some() || choice.partners().next().is_some() && choice.helped() {
            let words = match choice.lineup().alike() {
                Some(bot) => format!("Watch {} play every side", watch::bot_name(bot)),
                None => "Watch each side with its own AI".into(),
            };
            links.push((words, Action::WatchScenario));
        }
        links.push(("Back [Esc]".into(), Action::Cancel));
        let between = 18.;
        let gaps = between * (links.len() - 1) as f64;
        let long = |size| links.iter().map(|l| wide(&l.0, size).ceil()).sum::<f64>() + gaps;
        let size = match long(style::TYPE_BODY) <= w - 2. * EDGE - 8. {
            true => style::TYPE_BODY,
            false => style::TYPE_SMALL,
        };
        let mut x = EDGE;
        for (label, action) in links {
            x = s.link(x, y, &label, size, action) + between;
        }
    }

    /// The band at the top, and where its parts end.
    fn front_head(&self, choice: &ScenarioChoice, w: f64, draws: &mut Vec<Draw>) -> Head {
        let all = self.catalogue();
        let mark = all.of(&choice.path).and_then(|n| all.scenarios[n].picture);
        let mark = mark.filter(|_| choice.picture.is_some());
        let pictured = mark.is_some();
        let room = match pictured {
            true => (w * (1. - PICTURED)).floor() - EDGE - 8.,
            false => w - 2. * EDGE,
        };
        let size = size_for(&choice.title, &TITLES, room);
        let mut words = vec![text(
            EDGE,
            16. + f64::from(TITLES[0] - size) / 2.,
            &fit(&choice.title, size, room),
            size,
            style::gold(),
        )];
        let mut about: Vec<String> = choice.date.iter().cloned().collect();
        let civs = choice.preflight.civs.len();
        about.push(brief::counted(civs, "civilization", "civilizations"));
        if choice.maps > 1 && choice.all_maps {
            about.push(format!("{} maps", choice.maps));
        }
        let about = about.join(" · ");
        let body = style::TYPE_BODY;
        let size = size_for(&about, &[body, style::TYPE_SMALL], room);
        words.push(text(EDGE, 68., &about, size, style::text_bright()));
        let (told, more) = choice.told(room);
        let mut y = 98.;
        for line in &told {
            words.push(text(EDGE, y, line, body, style::text()));
            y += LINE;
        }
        if told.is_empty() {
            let line = "Its author wrote no introduction.";
            words.push(text(EDGE, y, line, style::TYPE_SMALL, style::text_dim()));
            y += SMALL;
        }
        let more = more.then(|| {
            let at = (EDGE, y);
            y += 24.;
            at
        });
        // What must be known beforehand.
        y += 4.;
        let most = ((HEAD - 6. - y) / SMALL) as usize;
        for note in choice.front_notes(self.loaded.is_some(), room * 1.06 / style::WIDEST, most) {
            words.push(text(EDGE, y, &note, style::TYPE_SMALL, style::warn()));
            y += SMALL;
        }
        let end = match pictured {
            true => HEAD,
            false => (y + 10.).max(LOWEST_HEAD),
        };
        draws.push(rect(0., 0., w, end, style::night()));
        if let Some(mark) = mark {
            let wide = (w * PICTURED).floor();
            draws.push(Draw::Sprite {
                x: w - wide,
                y: 0.,
                w: wide,
                h: end,
                sprite: picture_name("head", &format!("{mark:x}"), wide, end),
            });
        }
        draws.push(rect(0., end, w, 1., style::gold_dim()));
        draws.extend(words);
        Head { end, more }
    }
}

struct Head {
    end: f64,
    /// Where the link to the rest of the author's words stands.
    more: Option<(f64, f64)>,
}

/// As a sentence begins.
pub(super) fn capital(words: &str) -> String {
    let mut letters = words.chars();
    let first = letters.next().into_iter().flat_map(char::to_uppercase);
    first.chain(letters).collect()
}

fn every_side(choice: &ScenarioChoice) -> String {
    match choice.lineup().alike() {
        Some(bot) => {
            let name = match bot {
                AiPolicy::OriginalUnits1 => "The standard AI (the original's)".into(),
                bot => capital(watch::bot_name(bot)),
            };
            format!("{name} plays every side")
        }
        None => "Each side has its own AI".into(),
    }
}

/// The ground of a side or a setting.
pub(super) fn frame(
    draws: &mut Vec<Draw>,
    place: (f64, f64, f64, f64),
    focused: bool,
    chosen: bool,
) {
    let (x, y, w, h) = place;
    let (edge, line) = match (focused, chosen) {
        (true, _) => (2., style::white()),
        (_, true) => (2., style::gold()),
        _ => (1., style::gold_dim()),
    };
    draws.push(rect(x, y, w, h, line));
    let ground = if chosen {
        style::select()
    } else {
        style::card()
    };
    draws.push(rect(
        x + edge,
        y + edge,
        w - 2. * edge,
        h - 2. * edge,
        ground,
    ));
}
