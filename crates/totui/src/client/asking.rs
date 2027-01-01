//! The boxes of one question or one message: only as large as their words, at a corner of the map that leaves the place
//! in question in sight, with the answers at once below (owner, 2026-12-27). Lists, reports and forms keep their window.
//!
//! What a required question's box had for saving and loading stands in the Game menu, which opens over it.

use super::watch::coloured;
use super::*;

const WIDE: f64 = 540.;
const LINE: f64 = 21.;
const TITLE_H: f64 = 38.;
const BUTTON_H: f64 = 36.;
const CHOICE_H: f64 = 32.;
const EDGE: f64 = 16.;
/// The size of a picture over the words, in the shape of the installation's (290 x 176).
const PICTURE: (f64, f64) = (508., 308.);
/// So far around a unit or a city the box keeps away.
const CLEAR: f64 = 70.;

/// A box's title and its words, broken into lines.
struct Asking {
    title: String,
    lines: Vec<Vec<Part>>,
    /// So many answers to choose from stand below each other under the words.
    choices: usize,
    /// Buttons stand below them.
    foot: bool,
    /// A picture stands over the words.
    picture: Option<String>,
    /// Narrower before an attack, near the two units, and with what it is likely to come to.
    wide: f64,
    attack: Option<((u16, u16), (u16, u16))>,
    forecast: Option<engine::forecast::Forecast>,
    /// The answers are too long to stand beside each other.
    below: bool,
}

impl Asking {
    fn height(&self) -> f64 {
        let words = LINE * self.lines.len() as f64 + CHOICE_H * self.choices as f64;
        let picture = self.picture.as_ref().map_or(0., |_| PICTURE.1 + 10.);
        let rows = if self.below { 2. } else { 1. };
        let foot = if self.foot { 14. + BUTTON_H * rows } else { 0. };
        TITLE_H + picture + words + self.odds_height() + foot + EDGE
    }
}

impl Asking {
    fn odds_height(&self) -> f64 {
        self.forecast.as_ref().map_or(0., odds::height)
    }
}

/// So wide is the box before an attack.
const NARROW: f64 = 340.;

impl Client {
    /// The box is one of these.
    pub(super) fn asks(&self) -> bool {
        matches!(
            self.modal,
            Some(
                Modal::Retire(_)
                    | Modal::OtherEdition { .. }
                    | Modal::Switch { .. }
                    | Modal::LongMove { .. }
                    | Modal::Ransom { .. }
                    | Modal::Emissary { .. }
                    | Modal::Envoy { .. }
                    | Modal::Confirm { .. }
                    | Modal::Notice { .. }
                    | Modal::Great(_)
                    | Modal::Reading(_)
                    | Modal::Purchase { .. }
                    | Modal::Sale { .. }
                    | Modal::Revolution
                    | Modal::Crossing { .. }
                    | Modal::Transporter { .. }
                    | Modal::Ship(_)
                    | Modal::Audience(_)
                    | Modal::NewGame
                    | Modal::Quit
            )
        ) && !self.hidden_terrain()
    }

    /// Said to a click or a key that does nothing while something waits for an answer. Esc puts the choice of an advance aside,
    /// but it is an answer to these questions, or none.
    pub(super) fn waits_first(&self) -> &'static str {
        match self.menu_over_question() {
            true => "Resolve the required choice first",
            false => "Resolve the required choice first; Esc returns to inspection, Advisors > Research reopens it.",
        }
    }

    /// A question that must be answered stands in such a box: then the Game menu saves and loads.
    pub(super) fn menu_over_question(&self) -> bool {
        self.loaded.is_some()
            && !self.closed
            && matches!(
                self.modal,
                Some(
                    Modal::LongMove { .. }
                        | Modal::Ransom { .. }
                        | Modal::Emissary { .. }
                        | Modal::Audience(_)
                )
            )
            || matches!(&self.modal, Some(Modal::Ship(asked)) if asked.decision().is_some())
    }

    fn asking(&self) -> Option<Asking> {
        if !self.asks() {
            return None;
        }
        let question;
        let (title, words): (&str, Vec<String>) = match self.modal.as_ref()? {
            // Its lines are broken for a narrower box.
            Modal::Ransom { question: q, .. } => {
                let words = q.text.join(" ");
                let words: Vec<_> = words.split_whitespace().collect();
                (&q.title, vec![words.join(" ")])
            }
            Modal::Retire(q)
            | Modal::OtherEdition { question: q, .. }
            | Modal::Switch { question: q, .. }
            | Modal::LongMove { question: q, .. }
            | Modal::Envoy { question: q, .. }
            | Modal::Emissary { question: q, .. } => (&q.title, q.text.clone()),
            Modal::Confirm { label, command, .. } => {
                let captures =
                    matches!(command, Command::Occupy { .. } | Command::OccupySure { .. });
                let effects = CAPTURE_EFFECTS.iter().filter(|_| captures);
                let effects = effects.map(ToString::to_string);
                // A short question is the title itself.
                let tired = self.fatigue();
                let treaty = self.incident();
                let named = treaty.or(tired.as_ref()).filter(|q| !q.title.is_empty());
                let ours = treaty.is_none() && matches!(command, Command::MoveSure { .. });
                let label = match named {
                    Some(q) if !ours => q.title.clone(),
                    _ => label.clone(),
                };
                let treaty = treaty.into_iter().flat_map(|q| q.text.clone());
                let tired = tired.into_iter().flat_map(|q| q.text);
                question = label;
                (&question, effects.chain(treaty).chain(tired).collect())
            }
            Modal::Notice { title, lines } => (title, lines.clone()),
            Modal::Great(news) => (&news.title, news.lines.clone()),
            Modal::Reading(r) => {
                let page = r.page()?;
                (&page.title, page.lines.clone())
            }
            Modal::Purchase { quote, .. } => ("Confirm purchase", self.purchase_lines(quote)),
            Modal::Sale { preview, .. } => ("Confirm improvement sale", self.sale_lines(preview)),
            Modal::Revolution => ("Revolution", self.revolution_lines()),
            Modal::Crossing { unit, .. } => {
                let who = self.unit_label(unit.slot).unwrap_or_default();
                (
                    "Destination Map",
                    vec![format!("To which world shall the {who} go?")],
                )
            }
            Modal::Ship(asked) => (&asked.title, asked.lines.clone()),
            Modal::Audience(asked) => (&asked.title, asked.lines.clone()),
            Modal::Transporter { unit, .. } => {
                let who = self.unit_label(unit.slot).unwrap_or_default();
                (
                    "Transporter Destination",
                    vec![format!(
                        "To which world shall the {who} build a transporter?"
                    )],
                )
            }
            Modal::NewGame => (
                "Start a new game?",
                vec!["Unsaved progress will be lost.".into()],
            ),
            Modal::Quit => (
                "Close client?",
                vec!["Save first if you want to resume.".into()],
            ),
            _ => return None,
        };
        let names = self.known_names();
        let attack = self.attack_asked();
        let wide = if attack.is_some() { NARROW } else { WIDE };
        let room = wide - 2. * EDGE;
        let mut lines = Vec::new();
        let mut title = title.to_string();
        if style::letters_width(&title, style::TYPE_TITLE) * 1.06 > room {
            let whole = coloured(&std::mem::take(&mut title), &names);
            lines.extend(style::wrap_parts(&whole, style::TYPE_BODY, room));
        }
        for line in words {
            lines.extend(style::wrap_parts(
                &coloured(&line, &names),
                style::TYPE_BODY,
                room,
            ));
        }
        let choices = match &self.modal {
            Some(Modal::Crossing { ways, .. }) => ways.iter().filter(|w| w.1).count(),
            Some(Modal::Transporter { entries, .. }) => entries.len(),
            Some(Modal::Ship(asked)) => asked.entries.len(),
            Some(Modal::Audience(asked)) => asked.rows(self.page),
            _ => 0,
        };
        // As wide as half the box, less the edges: a button's words are not drawn narrower.
        let half = (room - 10.) / 2. - 16.;
        let answers = self.attack_answers();
        let long = |l: &String| style::letters_width(l, style::TYPE_BODY) * 1.12 > half;
        Some(Asking {
            title,
            lines,
            choices,
            wide,
            attack,
            forecast: attack.and_then(|(_, to)| self.forecast(to)),
            below: answers.is_some_and(|a| long(&a.0) || long(&a.1)),
            foot: !matches!(&self.modal, Some(Modal::Audience(asked)) if asked.pages() == 1),
            picture: match &self.modal {
                Some(Modal::Great(news)) => self.great_picture(news),
                _ => None,
            },
        })
    }

    /// The original's answers before an attack that breaks a treaty or that a tired unit makes: yes and no.
    fn attack_answers(&self) -> Option<(String, String)> {
        let tired = self.fatigue();
        let q = self.incident().or(tired.as_ref())?;
        Some((format!("{} [Enter]", q.yes), format!("{} [Esc]", q.no)))
    }

    /// The places the player must see to answer: the unit that waits, a city that is threatened.
    fn asked_about(&self, v: &HumanView) -> Vec<(f64, f64)> {
        let unit = self.active.and_then(|a| {
            let u = v.observation.units.iter().find(|u| u.index == a.slot)?;
            Some((u.x, u.y))
        });
        let city = match v.decision {
            Some(Decision::Ransom { city, .. }) => {
                let c = v.observation.cities.iter().find(|c| c.index == city.slot);
                c.map(|c| (c.x, c.y))
            }
            Some(Decision::Emissary { about, .. }) => {
                let at = self.city_in_question(&about);
                at.map(|at| engine::several_maps::split(at).1)
            }
            _ => None,
        };
        let there = |(x, y): (u16, u16)| {
            let px = self.pan.0 + f64::from(x) * 32. * self.zoom;
            let py = self.pan.1 + f64::from(y) * 16. * self.zoom;
            let mut copies = self.copies(&v.observation, px).into_iter();
            copies.find(|&px| self.in_sight(px, py)).map(|px| (px, py))
        };
        // The threatened city first: the unit that is active has nothing to do with it.
        city.or(unit).and_then(there).into_iter().collect()
    }

    /// Left, top, width and height on the stage.
    fn asking_rect(&self, asking: &Asking) -> (f64, f64, f64, f64) {
        let high = asking.height();
        if let Some((from, to)) = asking.attack.filter(|_| !self.city_open) {
            let (x, y) = self.beside(from, to, (asking.wide, high));
            return (x.floor(), y.floor(), asking.wide, high);
        }
        let middle = (
            ((self.stage_w - WIDE) / 2.).floor(),
            ((768. - high) / 2.).floor(),
            WIDE,
            high,
        );
        let Some(v) = self.view().filter(|_| !self.city_open) else {
            return middle;
        };
        let (mx, my, mw, mh) = self.map_rect();
        let (left, right) = (mx + 10., mx + mw - WIDE - 10.);
        let (low, top) = ((my + mh - high - 10.).max(chrome::MENU_H + 8.), my + 10.);
        let places = self.asked_about(&v);
        let free = |&(x, y): &(f64, f64)| {
            places.iter().all(|&(px, py)| {
                px < x - CLEAR || px > x + WIDE + CLEAR || py < y - CLEAR || py > y + high + CLEAR
            })
        };
        if matches!(self.modal, Some(Modal::Reading(_))) {
            // Beside the list, and its buttons at one place on every page.
            return (right, low, WIDE, high);
        }
        let corners = [(left, low), (right, low), (left, top), (right, top)];
        let (x, y) = corners.into_iter().find(free).unwrap_or((left, low));
        (x, y, WIDE, high)
    }

    /// The open question's box.
    pub(super) fn asked_rect(&self) -> Option<(f64, f64, f64, f64)> {
        self.asking().map(|a| self.asking_rect(&a))
    }

    #[cfg(test)]
    pub(super) fn asking_rect_for_tests(&self) -> Option<(f64, f64, f64, f64)> {
        self.asking().map(|a| self.asking_rect(&a))
    }

    /// The box without its buttons. Like every dialog it is drawn for the 1024-wide stage and then moved.
    pub(super) fn asking_draw(&self, draws: &mut Vec<Draw>) -> bool {
        let Some(asking) = self.asking() else {
            return false;
        };
        let (x, y, w, h) = self.asking_rect(&asking);
        let x = x - self.dx();
        style::modal(draws, x, y, w, h, self.loaded.is_some());
        draws.push(text(
            x + EDGE,
            y + 11.,
            &asking.title,
            style::TYPE_TITLE,
            style::text_bright(),
        ));
        let mut top = y + TITLE_H;
        if let Some(sprite) = asking.picture {
            let (w, h) = PICTURE;
            draws.push(Draw::Sprite {
                x: x + EDGE,
                y: top,
                w,
                h,
                sprite,
            });
            top += h + 10.;
        }
        // Each narrower where a face is wider than it was measured.
        let under = top + LINE * asking.lines.len() as f64;
        for (i, line) in asking.lines.into_iter().enumerate() {
            let y = top + LINE * i as f64;
            if let ([one], None) = (line.as_slice(), asking.attack) {
                let words = text(x + EDGE, y, &one.text, style::TYPE_BODY, &one.color);
                draws.push(words);
                continue;
            }
            draws.push(Draw::Words {
                x: x + EDGE,
                y,
                w: w - 2. * EDGE,
                size: style::TYPE_BODY,
                edge: false,
                parts: line,
            });
        }
        if let Some(f) = &asking.forecast {
            draws.push(rect(
                x + EDGE,
                under + 1.,
                w - 2. * EDGE,
                1.,
                style::gold_dim(),
            ));
            self.forecast_draw(draws, f, (x + 4., under, w - 8.));
        }
        true
    }

    /// The answers below the words, beside each other; and the Game menu where the question must be answered.
    pub(super) fn asking_buttons(&self, all: Vec<Button>) -> Vec<Button> {
        let Some(asking) = self.asking() else {
            return all;
        };
        let (x, y, w, h) = self.asking_rect(&asking);
        let told = match &self.modal {
            Some(Modal::Notice { .. }) => true,
            Some(Modal::Great(_)) => true,
            Some(Modal::Ship(asked)) => asked.entries.is_empty(),
            Some(Modal::Reading(r)) => r.last(),
            _ => false,
        };
        let (chosen, all): (Vec<Button>, _) =
            (all.into_iter()).partition(|b| matches!(b.action, Action::Choose(_) | Action::Say(_)));
        let mut answers: Vec<Button> = (all.into_iter())
            .filter(|b| match b.action {
                Action::Accept | Action::AttackEnvoy | Action::Page(_) | Action::GreatPlace => true,
                // One is enough where nothing is asked; Esc closes it too.
                Action::Cancel => !told,
                _ => false,
            })
            .collect();
        if let Some((yes, no)) = self.attack_answers() {
            for b in &mut answers {
                b.label = match b.action {
                    Action::Accept => yes.clone(),
                    _ => no.clone(),
                };
            }
        }
        let n = answers.len().max(1) as f64;
        let wide = (w - 2. * EDGE - 10. * (n - 1.)) / n;
        let great = matches!(self.modal, Some(Modal::Great(_)));
        let wide = if great { wide.min(140.) } else { wide };
        for (i, b) in answers.iter_mut().enumerate() {
            b.x = x - self.dx() + EDGE + i as f64 * (wide + 10.);
            (b.y, b.w, b.h) = (y + h - EDGE - BUTTON_H + 4., wide, BUTTON_H);
        }
        if asking.below {
            let all = answers.len();
            for (i, b) in answers.iter_mut().enumerate() {
                (b.x, b.w) = (x - self.dx() + EDGE, w - 2. * EDGE);
                (b.y, b.h) = (b.y - (all - 1 - i) as f64 * BUTTON_H, BUTTON_H - 4.);
            }
        }
        if great {
            // Small, and last: on the picture, or beside the title where there is none.
            let (wide, high) = (162., 22.);
            let at = match asking.picture {
                Some(_) => y + TITLE_H + PICTURE.1 - high - 4.,
                None => y + 10.,
            };
            answers.push(Button {
                x: x - self.dx() + w - EDGE - wide - 4.,
                y: at,
                w: wide,
                h: high,
                label: "Do not show these again".into(),
                action: Action::GreatNever,
            });
        }
        let under = y + TITLE_H + LINE * asking.lines.len() as f64 + 4.;
        let choices = chosen.into_iter().take(asking.choices).enumerate();
        // First, as in a list: Tab begins with them.
        answers.splice(
            0..0,
            choices.map(|(i, b)| Button {
                x: x - self.dx() + EDGE,
                y: under + CHOICE_H * i as f64,
                w: w - 2. * EDGE,
                h: CHOICE_H - 4.,
                ..b
            }),
        );
        if self.menu_over_question() {
            let dx = self.dx();
            let menu = self.menu_buttons().into_iter();
            answers.extend(
                menu.filter(|b| matches!(b.action, Action::Menu(0) | Action::MenuItem(0, _)))
                    .map(|b| Button { x: b.x - dx, ..b }),
            );
        }
        answers
    }
}
