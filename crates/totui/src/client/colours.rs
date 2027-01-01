//! The colour schemes in the client: which one is on, the box in which a person chooses one, and the pictures that have
//! something of it. The colours themselves are in [`super::schemes`].
use super::atlas::Sprite;
use super::schemes::{Scheme, SCHEMES};
use super::*;
use std::borrow::Cow;

/// The cards of the box: three in a row.
const CARD: (f64, f64) = (194., 148.);
const GAP: (f64, f64) = (9., 12.);
const FIRST: (f64, f64) = (212., 186.);
/// So much of a dark picture behind a window gives way to a light ground.
pub(super) const LIGHTENED: f64 = 0.92;
/// The small picture in a card.
const SAMPLE: (f64, f64) = (182., 108.);

impl Client {
    /// The number of the scheme that the person has chosen.
    pub(super) fn scheme_chosen(&self) -> usize {
        let name = &self.enhancements.colours;
        let of = SCHEMES.iter().position(|s| s.name == name);
        of.unwrap_or(0)
    }

    /// The one in which the client draws now: a film is a picture of the game and has always the dark one.
    pub(super) fn scheme_on(&self) -> usize {
        match self.filming() {
            true => 0,
            false => self.scheme_chosen(),
        }
    }

    /// How much of the picture behind a page gives way to the ground: on a light one more, for its dark letters.
    pub(super) fn behind_a_box(&self) -> f64 {
        let scheme = style::now();
        match scheme.light || scheme.name == "High contrast" {
            true => 0.84,
            false => 0.5,
        }
    }

    pub(super) fn paint_by_scheme(&self) {
        style::choose(self.scheme_on());
    }

    pub(super) fn choose_scheme(&mut self, n: usize) {
        let Some(scheme) = SCHEMES.get(n) else { return };
        self.enhancements.colours = match n {
            0 => String::new(),
            _ => scheme.name.into(),
        };
        self.focus_button = n;
        self.status = match storage::save_enhancements(&self.saves, &self.enhancements) {
            Ok(()) => format!("The colours are now: {}.", scheme.name),
            Err(why) => format!("The colours are now: {} (not saved: {why}).", scheme.name),
        };
    }

    /// Nothing while the dark one is on, with which the page begins.
    pub(super) fn page_colours(
        &self,
    ) -> Option<std::collections::BTreeMap<&'static str, &'static str>> {
        let scheme = self.scheme_on();
        (scheme > 0).then(|| of_the_page(&SCHEMES[scheme]).into())
    }

    /// Before a wide stage's centring, as all boxes.
    pub(super) fn scheme_buttons(&self) -> Vec<Button> {
        let card = |(n, scheme): (usize, &Scheme)| Button {
            x: FIRST.0 + (n % 3) as f64 * (CARD.0 + GAP.0),
            y: FIRST.1 + (n / 3) as f64 * (CARD.1 + GAP.1),
            w: CARD.0,
            h: CARD.1,
            label: scheme.name.into(),
            action: Action::Scheme(n),
        };
        SCHEMES.iter().enumerate().map(card).collect()
    }

    /// The cards with a small picture of each scheme, the chosen one and that which has the focus told apart.
    pub(super) fn schemes_draw(&self, draws: &mut Vec<Draw>) {
        let line = "They change at once and stay for the next time, for both clients.";
        draws.push(text(212., 154., line, style::TYPE_SMALL, style::text()));
        let chosen = self.scheme_chosen();
        for (n, b) in self.scheme_buttons().into_iter().enumerate() {
            let (on, focus) = (n == chosen, n == self.focus_button);
            let (edge, line) = match (focus, on) {
                (true, _) => (2., style::white()),
                (_, true) => (2., style::gold()),
                _ => (1., style::gold_dim()),
            };
            draws.push(rect(b.x, b.y, b.w, b.h, line));
            let (w, h) = (b.w - 2. * edge, b.h - 2. * edge);
            let ground = if on { style::select() } else { style::card() };
            draws.push(rect(b.x + edge, b.y + edge, w, h, ground));
            sample(draws, &SCHEMES[n], (b.x + 6., b.y + 6.));
            // Not by its colour alone.
            let words = match on {
                true => format!("{} · chosen", b.label),
                false => b.label,
            };
            let y = b.y + b.h - 27.;
            let color = style::text_bright();
            draws.push(text(b.x + 10., y, &words, style::TYPE_BODY, color));
        }
    }

    /// A picture that has something of the scheme: what it fades into, or the colour of the unseen.
    pub(super) fn in_the_scheme<'a>(
        &self,
        name: &str,
        picture: Cow<'a, Sprite>,
    ) -> Cow<'a, Sprite> {
        let scheme = style::now();
        if self.scheme_on() == 0 {
            return picture;
        }
        // The dots at the edge of what has been seen are black in the sheets.
        if name.starts_with("dark-") {
            return Cow::Owned(toward(&picture, style::rgb(scheme.unseen), 1.));
        }
        // The pictures behind the windows are dark, for light letters.
        if name.starts_with(atlas::BACKDROP) {
            let much = match scheme.name {
                "High contrast" => 1.,
                _ if scheme.light => LIGHTENED,
                _ => return picture,
            };
            return Cow::Owned(toward(&picture, style::rgb(scheme.card), much));
        }
        picture
    }
}

/// What of the scheme the browser's page has around the picture, as it names them in its styles.
pub(super) fn of_the_page(s: &Scheme) -> [(&'static str, &'static str); 8] {
    [
        ("--web", s.web),
        ("--web-text", s.web_text),
        ("--web-quiet", s.web_quiet),
        ("--web-line", s.web_line),
        ("--web-error", s.web_error),
        ("--web-error-text", s.web_error_text),
        ("--field", s.field),
        ("--text-field", s.text_field),
    ]
}

/// The picture, so much of the way to one colour.
fn toward(picture: &Sprite, color: [u8; 3], part: f64) -> Sprite {
    let mut rgba = picture.rgba.clone();
    for p in rgba.as_chunks_mut::<4>().0 {
        for (c, to) in p[..3].iter_mut().zip(color) {
            *c = (f64::from(*c) * (1. - part) + f64::from(to) * part).round() as u8;
        }
    }
    Sprite { rgba, ..*picture }
}

/// A game in small: the menus, the top bar with its lines, the map and the panel beside it with a key.
fn sample(draws: &mut Vec<Draw>, s: &Scheme, (x, y): (f64, f64)) {
    let (w, h) = SAMPLE;
    let mut put = |dx: f64, dy: f64, w: f64, h: f64, color: &str| {
        draws.push(rect(x + dx, y + dy, w, h, color));
    };
    put(0., 0., w, h, s.rim);
    put(1., 1., w - 2., 9., s.menu_bar);
    for dx in [5., 27., 49.] {
        put(dx, 4., 16., 2., s.menu_text);
    }
    // The top bar: a heading, and words.
    put(1., 11., w - 2., 26., s.raised);
    for (dx, wide) in [(4., 46.), (53., 66.)] {
        put(dx, 13., wide, 22., s.gold_dim);
        put(dx + 1., 14., wide - 2., 20., s.plate);
        put(dx + 4., 17., wide * 0.5, 3., s.gold);
        put(dx + 4., 23., wide * 0.75, 2., s.text);
        put(dx + 4., 28., wide * 0.6, 2., s.text_dim);
    }
    // Land, sea and what nobody has seen.
    put(1., 38., 120., h - 39., s.unseen);
    for (dx, dy, wide, high, color) in [
        (14., 48., 84., 46., style::fixed::SAMPLE[0]),
        (24., 54., 46., 30., style::fixed::SAMPLE[1]),
        (62., 64., 24., 24., style::fixed::SAMPLE[1]),
    ] {
        put(dx, dy, wide, high, color);
    }
    for (dx, dy, civ) in [(34., 62., 1), (52., 74., 2), (72., 72., 6)] {
        put(dx - 1., dy - 1., 8., 6., style::fixed::BLACK);
        put(dx, dy, 6., 4., watch::color(civ));
    }
    // The panel.
    put(122., 38., w - 123., h - 39., s.board);
    put(127., 43., 34., 3., s.text_bright);
    for (n, wide) in [46., 38., 44.].into_iter().enumerate() {
        put(127., 52. + 7. * n as f64, wide, 2., s.text);
    }
    put(127., 76., 22., 10., s.primary);
    put(131., 80., 14., 2., s.on_primary);
    put(153., 76., 22., 10., s.board_key);
    put(157., 80., 14., 2., s.text);
    put(127., 94., 48., 2., s.gold);
}
