//! The page of a new game, over the whole window: what kind of game it is, the kinds to choose from, every setting with its
//! value, and the one button that begins it. A click on a setting opens the original's box for it ([`super::setup`]). It is
//! made as the first page of a scenario is ([`super::front`]), and every button is drawn where it is placed.

use super::front::{
    capital, frame, size_for, wide, Look, Sheet, GAP, HEAD, LINE, PICTURED, SMALL, TITLES,
};
use super::gallery::{picture_name, EDGE};
use super::saves::fit;
use super::setup::{Setting, Step, Wizard};
use super::*;
use crate::resources::gallery::Scene;
use crate::resources::packs::Modpack;

/// What the page tells of a kind of game.
struct About {
    title: &'static str,
    /// Short, for the line under the title and for the card.
    facts: &'static str,
    told: &'static [&'static str],
    /// What is different, on the card.
    card: &'static str,
    scene: Scene,
}

const ORIGINAL: About = About {
    title: "Original Game",
    facts: "One world · 2 to 7 civilizations",
    told: &[
        "Lead a people from its first settlers to the modern age, on a world that is made anew for every game.",
        "You win when no other civilization is left, or when your spaceship is the first to reach Alpha Centauri.",
    ],
    card: "The Earth of history: Romans, Egyptians, Mongols and eighteen peoples more.",
    scene: Scene::Planet,
};

const EXTENDED: About = About {
    title: "Extended Original Game",
    facts: "Two worlds · 2 to 7 civilizations",
    told: &[
        "The game does not end at Alpha Centauri. A spaceship that arrives lands your colonists on Centaurus, where another people may live, and opens new advances.",
        "You win by the last of them, Transcendence, or when no other civilization is left.",
    ],
    card: "The Earth, and Centaurus far away, home of three strange peoples. Ships and transporters join the two.",
    scene: Scene::Crags,
};

const SCIENCE_FICTION: About = About {
    title: "Science Fiction Game",
    facts: "Four worlds · 2 to 7 civilizations",
    told: &[
        "Human castaways and alien peoples share the planet Funestis, and build their way up to its orbit and to two worlds more.",
        "You win with the first ship home, with the EarthGate, or when no other civilization is left.",
    ],
    card: "Funestis, its orbit, the planet Naumachia and the gas giant Nona. Nine of the 21 peoples are aliens.",
    scene: Scene::Arena,
};

const FANTASY: About = About {
    title: "Fantasy Game",
    facts: "Four worlds · 2 to 7 civilizations",
    told: &[
        "Seven peoples, each with units of its own, and four worlds that lie one above the other: under the sea, under the earth, on it and in the clouds.",
        "You win with a siege engine that breaks the fortress of Loki, or when no other civilization is left.",
    ],
    card: "Four worlds, one above the other. Humans, Infidels, Elves, Goblins, Merfolk, Stygians and Buteos.",
    scene: Scene::Joust,
};

fn about(kind: Kind) -> &'static About {
    match kind {
        Kind::Original => &ORIGINAL,
        Kind::Extended => &EXTENDED,
        Kind::ScienceFiction => &SCIENCE_FICTION,
        Kind::Fantasy => &FANTASY,
    }
}

const CARDS: f64 = 276.;
const CARD_H: f64 = 272.;
const CARD_PICTURE: f64 = 122.;
/// As high where there are modpacks below them.
const LOW_H: f64 = 172.;
const LOW_PICTURE: f64 = 50.;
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
        self.front_open() || self.new_page_open() || self.shelf_open()
    }

    /// The page, on the stage as wide as it is.
    pub(super) fn new_page(&self, w: &Wizard) -> Sheet {
        let chosen = about(w.kind);
        let wide_stage = self.stage_w;
        let mut s = Sheet {
            draws: vec![rect(0., 0., wide_stage, 768., style::page())],
            buttons: Vec::new(),
            focus: self.focus_button,
        };
        self.new_head(chosen, w.pack.map(|p| &w.found.packs[p.0]), &mut s);
        // A kind that is the only one is no choice: then the two rows stand in the middle of what is free, a little high.
        let several = w.kinds.len() > 1;
        let packed = !w.found.packs.is_empty() || !w.found.archives.is_empty();
        let row = 26. + packs::ROW_H;
        let y = match (several, packed) {
            (true, false) => CARDS + CARD_H + 24.,
            (true, true) => CARDS + LOW_H + 12. + row + 14.,
            (false, false) => HEAD + 84.,
            (false, true) => HEAD + 40. + row + 30.,
        };
        let narrow = wide_stage < 1200.;
        // The first button is the one that Enter takes.
        let begin = (
            EDGE,
            y + 24. + CELL_H + if several { 22. } else { 44. },
            if narrow { 200. } else { 260. },
            BEGIN_H,
        );
        s.key(begin, "Begin [Enter]", Action::Accept, Look::Gold);
        // The quiet second way, as on a scenario's page.
        let with = match narrow {
            true => "Begin with the standard AI",
            false => "Begin with the standard AI beside you",
        };
        let wide_key = (front::wide(with, style::TYPE_BODY) + 36.).ceil();
        let second = (begin.0 + begin.2 + 14., begin.1, wide_key, BEGIN_H);
        s.key(second, with, Action::BeginBeside, Look::Quiet);
        if several {
            self.new_cards(w, packed, &mut s);
        }
        if packed {
            self.modpack_row(w, y - row - if several { 14. } else { 30. }, &mut s);
        }
        new_settings(w.cells(), &mut s, wide_stage, y);
        let mut x = second.0 + second.2 + 24.;
        let middle = begin.1 + (BEGIN_H - 24.) / 2.;
        let mut links = vec![
            ("Customize the world", Action::Setting(Setting::World)),
            ("All as usual", Action::UsualSettings),
        ];
        // The row of them has the way there too. The open demo has no files that one could be completed from.
        if !packed && !self.home.trim().is_empty() {
            let open = Action::Modpacks(packs::ShelfAct::Open);
            links.push(("Add a modpack", open));
        }
        links.push(("Back [Esc]", Action::Cancel));
        if let Some(why) = &w.said {
            let why = fit(why, style::TYPE_BODY, wide_stage - 2. * EDGE);
            s.words(EDGE, 742., &why, style::TYPE_BODY, style::gold());
        }
        for (label, action) in links {
            x = s.link(x, middle, label, style::TYPE_BODY, action) + 26.;
        }
        s
    }

    /// A card for each kind that is there.
    fn new_cards(&self, w: &Wizard, low: bool, s: &mut Sheet) {
        let (high, picture) = match low {
            true => (LOW_H, LOW_PICTURE),
            false => (CARD_H, CARD_PICTURE),
        };
        let step = ((self.stage_w - 2. * EDGE + GAP) / w.kinds.len() as f64).floor();
        for (n, &kind) in w.kinds.iter().enumerate() {
            let about = about(kind);
            let (x, y, w, h) = (EDGE + n as f64 * step, CARDS, step - GAP, high);
            let place = (x, y, w, h);
            let chosen = kind == self.wizard.as_ref().map_or(Kind::Original, |w| w.kind);
            let focused = s.button(place, about.title, Action::Kind(kind));
            frame(&mut s.draws, place, focused, chosen);
            let edge = if focused || chosen { 2. } else { 1. };
            let wide = w - 2. * edge;
            s.draws.push(Draw::Sprite {
                x: x + edge,
                y: y + edge,
                w: wide,
                h: picture,
                sprite: picture_name("card", &format!("s{}", about.scene as u32), wide, picture),
            });
            let size = size_for(
                about.title,
                &[style::TYPE_TITLE, style::TYPE_BODY, style::TYPE_SMALL],
                w - 24.,
            );
            let color = if chosen {
                style::gold()
            } else {
                style::text_bright()
            };
            let below = y + picture;
            s.words(x + 12., below + 10., about.title, size, color);
            s.card_words(
                (x + 12., below + 40.),
                about.card,
                // So narrow that no face of the clients leaves the card.
                ((w - 24.) / 1.06, high - picture - 40. - 26.),
            );
            let facts = fit(about.facts, style::TYPE_SMALL, w - 24.);
            let low = y + h - 24.;
            s.words(x + 12., low, &facts, style::TYPE_SMALL, style::text_dim());
        }
    }

    /// The band at the top: the kind that is chosen, with its picture.
    fn new_head(&self, about: &About, pack: Option<&Modpack>, s: &mut Sheet) {
        let w = self.stage_w;
        s.draws.push(rect(0., 0., w, HEAD, style::night()));
        let pictured = (w * PICTURED).floor();
        s.draws.push(Draw::Sprite {
            x: w - pictured,
            y: 0.,
            w: pictured,
            h: HEAD,
            sprite: picture_name("head", &format!("s{}", about.scene as u32), pictured, HEAD),
        });
        s.draws.push(rect(0., HEAD, w, 1., style::gold_dim()));
        let room = (w * (1. - PICTURED)).floor() - EDGE - 8.;
        s.words(EDGE, 22., "New game", style::TYPE_BODY, style::text_dim());
        let title = pack.map_or(about.title, |p| &p.title);
        let size = size_for(title, &TITLES, room);
        s.words(EDGE, 46., title, size, style::gold());
        let facts = match pack {
            Some(_) => format!("{} · {}", about.title, about.facts),
            None => about.facts.into(),
        };
        let facts = fit(&facts, style::TYPE_BODY, room);
        s.words(EDGE, 100., &facts, style::TYPE_BODY, style::text_bright());
        let told = pack.map(packs::told);
        let told: Vec<&str> = match &told {
            Some(told) => told.iter().map(String::as_str).collect(),
            None => about.told.to_vec(),
        };
        let lines: Vec<String> = told
            .iter()
            .flat_map(|t| brief::plain_wrap(t, style::TYPE_BODY, room))
            .collect();
        s.lines((EDGE, 130.), &lines, style::TYPE_BODY, style::text());
    }
}

fn new_settings(cells: Vec<Cell>, s: &mut Sheet, w: f64, y: f64) {
    let head = "Settings";
    s.words(EDGE, y - 4., head, style::TYPE_BODY, style::text_bright());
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
        s.words(x, place.1 + 6., cell.what, small, style::text_dim());
        let color = match cell.other {
            true => style::gold(),
            false => style::text_bright(),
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
