//! The page of a new game, over the whole window: what kind of game it is, the kinds to choose from, every setting with its
//! value, and the one button that begins it. A click on a setting opens the original's box for it ([`super::setup`]). It is
//! made as the first page of a scenario is ([`super::front`]), and every button is drawn where it is placed.

use super::front::{
    capital, frame, size_for, wide, Look, Sheet, GAP, GROUND, HEAD, LINE, PICTURED, SMALL, TITLES,
};
use super::gallery::{picture_name, EDGE};
use super::saves::fit;
use super::setup::{Setting, Step, Wizard};
use super::*;
use crate::resources::gallery::Scene;

/// What the page tells of a kind of game.
struct About {
    title: &'static str,
    /// Short, for the line under the title.
    facts: &'static str,
    told: &'static [&'static str],
    scene: Scene,
}

const ORIGINAL: About = About {
    title: "Original Game",
    facts: "One world · 2 to 7 civilizations",
    told: &[
        "Lead a people from its first settlers to the modern age, on a world that is made anew for every game.",
        "You win when no other civilization is left, or when your spaceship is the first to reach Alpha Centauri.",
    ],
    scene: Scene::Planet,
};

const CELL_H: f64 = 72.;
const BEGIN_H: f64 = 48.;

/// One of the settings: small words over its value.
pub(super) struct Cell {
    pub(super) what: &'static str,
    pub(super) value: String,
    /// It is not as usual.
    pub(super) other: bool,
    pub(super) setting: Setting,
}

impl Client {
    /// Whether the page of a new game is open, and none of its boxes.
    pub(super) fn new_page_open(&self) -> bool {
        matches!(self.modal, Some(Modal::Wizard))
            && self.wizard.as_ref().is_some_and(|w| w.step() == Step::Page)
    }

    /// Whether a page over the whole window is open, which draws its own buttons.
    pub(super) fn whole_page(&self) -> bool {
        self.front_open() || self.new_page_open()
    }

    /// The page, on the stage as wide as it is.
    pub(super) fn new_page(&self, w: &Wizard) -> Sheet {
        let about = &ORIGINAL;
        let wide_stage = self.stage_w;
        let mut s = Sheet {
            draws: vec![rect(0., 0., wide_stage, 768., GROUND)],
            buttons: Vec::new(),
            focus: self.focus_button,
        };
        self.new_head(about, &mut s);
        // Without cards the two rows that are left stand in the middle of what is free, a little high.
        let y = HEAD + 84.;
        // The first button is the one that Enter takes.
        let begin = (EDGE, y + 24. + CELL_H + 44., 260., BEGIN_H);
        s.key(begin, "Begin [Enter]", Action::Accept, Look::Gold);
        new_settings(w.cells(), &mut s, wide_stage, y);
        let mut x = begin.0 + begin.2 + 34.;
        let middle = begin.1 + (BEGIN_H - 24.) / 2.;
        let links = [
            ("Customize the world", Action::Setting(Setting::World)),
            ("All as usual", Action::UsualSettings),
            ("Back [Esc]", Action::Cancel),
        ];
        for (n, (label, action)) in links.into_iter().enumerate() {
            if n > 0 {
                s.words(x - 17., middle + 2., "·", style::TYPE_BODY, style::TEXT_DIM);
            }
            x = s.link(x, middle, label, style::TYPE_BODY, action) + 26.;
        }
        s
    }

    /// The band at the top: the kind that is chosen, with its picture.
    fn new_head(&self, about: &About, s: &mut Sheet) {
        let w = self.stage_w;
        s.draws.push(rect(0., 0., w, HEAD, style::NIGHT));
        let pictured = (w * PICTURED).floor();
        s.draws.push(Draw::Sprite {
            x: w - pictured,
            y: 0.,
            w: pictured,
            h: HEAD,
            sprite: picture_name("head", &format!("s{}", about.scene as u32), pictured, HEAD),
        });
        s.draws.push(rect(0., HEAD, w, 1., style::GOLD_DIM));
        let room = (w * (1. - PICTURED)).floor() - EDGE - 8.;
        s.words(EDGE, 22., "New game", style::TYPE_BODY, style::TEXT_DIM);
        let size = size_for(about.title, &TITLES, room);
        s.words(EDGE, 46., about.title, size, style::GOLD);
        s.words(
            EDGE,
            100.,
            about.facts,
            style::TYPE_BODY,
            style::TEXT_BRIGHT,
        );
        let lines = about.told.iter();
        let lines: Vec<String> = lines
            .flat_map(|t| brief::plain_wrap(t, style::TYPE_BODY, room))
            .collect();
        s.lines((EDGE, 130.), &lines, style::TYPE_BODY, style::TEXT);
    }
}

fn new_settings(cells: Vec<Cell>, s: &mut Sheet, w: f64, y: f64) {
    let head = "Settings";
    s.words(EDGE, y - 4., head, style::TYPE_BODY, style::TEXT_BRIGHT);
    let between = GAP / 2.;
    let step = ((w - 2. * EDGE + between) / cells.len().max(1) as f64).floor();
    let room = step - between - 16.;
    for (n, cell) in cells.into_iter().enumerate() {
        let place = (EDGE + n as f64 * step, y + 24., step - between, CELL_H);
        let label = format!("{}: {}", cell.what, cell.value);
        let focused = s.button(place, &label, Action::Setting(cell.setting));
        frame(&mut s.draws, place, focused, false);
        let x = place.0 + 8.;
        let small = style::TYPE_SMALL;
        s.words(x, place.1 + 6., cell.what, small, style::TEXT_DIM);
        let color = match cell.other {
            true => style::GOLD,
            false => style::TEXT_BRIGHT,
        };
        // One line as large as it can be, else two small ones.
        let (size, lines) = match wide(&cell.value, style::TYPE_BODY) <= room {
            true => (style::TYPE_BODY, vec![cell.value]),
            false => (
                small,
                brief::plain_wrap(&cell.value, small, room / style::WIDEST),
            ),
        };
        let step = if size > small { LINE } else { SMALL };
        for (n, line) in lines.into_iter().take(2).enumerate() {
            let line = fit(&line, size, room);
            s.words(x, place.1 + 28. + n as f64 * step, &line, size, color);
        }
    }
}

/// As the page has a value: without what the original says in brackets, and as a sentence begins.
pub(super) fn short(words: &str) -> String {
    capital(words.split(" (").next().unwrap_or(words).trim())
}
