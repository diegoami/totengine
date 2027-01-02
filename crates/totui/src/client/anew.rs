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
use crate::programs::Program;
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
        let told_to = self.new_head(chosen, w.pack.map(|p| &w.found.packs[p.0]), &mut s);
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
        let narrow = wide_stage < 1300.;
        // The first button is the one that Enter takes.
        let begin = (
            EDGE,
            y + 24. + CELL_H + if several { 22. } else { 44. },
            if narrow { 200. } else { 260. },
            BEGIN_H,
        );
        s.key(begin, "Begin [Enter]", Action::Accept, Look::Gold);
        // The quiet second way, as on a scenario's page.
        // With the settings of its tests a partner has that place, in gold.
        let partner = self.new_partner();
        let judged = partner.as_ref().filter(|p| p.1.is_empty());
        let won = judged.and_then(|p| p.0.won());
        let (with, look) = match (won, narrow) {
            (Some(m), false) => (
                format!("Begin with the AI partner · won {}", m.figure()),
                Look::Gold,
            ),
            (Some(m), true) => (format!("Partner won {}", m.figure()), Look::Gold),
            (None, true) => ("Begin with the standard AI".into(), Look::Quiet),
            (None, false) => ("Begin with the standard AI beside you".into(), Look::Quiet),
        };
        // The letters on gold are larger.
        let letters = if look == Look::Gold {
            style::TYPE_TITLE
        } else {
            style::TYPE_BODY
        };
        let wide_key = (front::wide(&with, letters) + 30.).ceil();
        let second = (begin.0 + begin.2 + 14., begin.1, wide_key, BEGIN_H);
        s.key(second, &with, Action::BeginBeside, look);
        if let Some((p, other)) = &partner {
            self.partner_line(p, other, told_to, &mut s);
        }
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

    /// What the partner for standard games has shown, and where: a word at the head of the page.
    fn partner_line(&self, p: &Program, other: &[&str], from: f64, s: &mut Sheet) {
        let (Some(world), Some(m)) = (&p.world, p.won()) else {
            return;
        };
        let (words, color) = match other {
            [] => (
                format!(
                    "An AI partner knows this game: it won {} of {} {}.",
                    m.won,
                    m.of,
                    if m.practice {
                        "practice games; it is not judged yet"
                    } else {
                        "test games"
                    }
                ),
                style::gold(),
            ),
            ["your people"] => (
                format!(
                    "An AI partner knows this game, but it was tested only {}.",
                    self.peoples_of(p)
                ),
                style::text_dim(),
            ),
            _ => (
                format!(
                    "An AI partner was tested on {}{}. Here another is: {}.",
                    world.said(&m),
                    match other.contains(&"your people") {
                        true => format!(", {}", self.peoples_of(p)),
                        false => String::new(),
                    },
                    other.join(", ")
                ),
                style::text_dim(),
            ),
        };
        let (small, room) = (
            style::TYPE_SMALL,
            (self.stage_w * (1. - PICTURED)).floor() - EDGE - 8.,
        );
        let lines = brief::plain_wrap(&words, small, room / style::WIDEST);
        let y = HEAD - 30. - lines.len() as f64 * SMALL;
        let link = "About the partner and its plan";
        let after = s.link(EDGE, HEAD - 28., link, small, Action::AboutNewPartner) + 14.;
        if y >= from {
            s.lines((EDGE, y), &lines, small, color);
        } else if !other.is_empty() {
            // Without room above it, beside it; the conditions are behind the link too.
            let short = format!("It was tested with another: {}.", other.join(", "));
            s.words(
                after,
                HEAD - 28.,
                &fit(&short, small, room - after + EDGE),
                small,
                color,
            );
        }
    }

    /// "as the Romans, Russians or Celts": those who take the place among the civilizations that it was tested in.
    fn peoples_of(&self, p: &Program) -> String {
        let rules = self.wizard.as_deref().map(|w| &w.resources.rules);
        let all = rules.map_or_else(Vec::new, engine::tribes::tribes);
        let all: Vec<String> = (all.into_iter().filter(|t| t.slot == p.civ))
            .map(|t| t.plural)
            .collect();
        match all.split_last() {
            _ if p.civ == 0 => "as any people".into(),
            None => "in the first place".into(),
            Some((one, [])) => format!("as the {one}"),
            Some((last, others)) => format!("as the {} or {last}", others.join(", ")),
        }
    }

    /// The record and the plan of the partner for standard games.
    pub(super) fn read_about_the_new_partner(&mut self) {
        let Some((p, _)) = self.new_partner() else {
            return;
        };
        let wrapped = |words: &str| brief::plain_wrap(words, style::TYPE_BODY, 500.);
        let mut lines = Vec::new();
        let world = p.world.as_ref().zip(p.measured.first());
        let world =
            world.map(|(w, m)| format!("It was tested on {}, {}.", w.said(m), self.peoples_of(p)));
        let all = world.into_iter().chain(p.record(crate::seat::own_commit()));
        for part in all
            .chain(p.older_records())
            .chain(Some(p.note.clone()).filter(|n| !n.is_empty()))
        {
            lines.extend(wrapped(&part));
            lines.push(String::new());
        }
        let plan: Vec<String> = p.plan_text().lines().flat_map(wrapped).collect();
        let name = capital(&p.name);
        let files = [
            (name.clone(), lines),
            (format!("The plan of {}", p.name), plan),
        ];
        self.open(Modal::Reading(reading::Reading::of_files(&files)));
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
    /// With where its words end.
    fn new_head(&self, about: &About, pack: Option<&Modpack>, s: &mut Sheet) -> f64 {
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
        130. + lines.len() as f64 * LINE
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
