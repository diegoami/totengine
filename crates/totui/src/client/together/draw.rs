//! The proposal on the screen: a card over the messages at the map's right, an arrow on the map, and the two boxes for a
//! remark and for what stops a program that plays on.
use super::super::watch::Speed;
use super::*;

const PAD: f64 = 10.;
const LINE: f64 = 17.;
const KEY_H: f64 = 28.;
const KEY_GAP: f64 = 5.;
/// Room for the head, the lines, the chance and up to four rows of keys, whatever is proposed: nothing jumps about.
const HIGH: f64 = 322.;
/// Where nobody sits here yet, or the card has only keys.
const LOW: f64 = 92.;
/// The key that lets the program play, and the one that stops it.
const LARGE: f64 = 38.;
const MOST_LINES: usize = 6;
/// The card over the map, where there is no column beside it.
const FLOATING: f64 = 286.;
const ARROW: &str = "#ffd84a";
const ARROW_EDGE: &str = "#241a05";

/// The box of the matters: left, top, width, height before a wide stage's centring.
const STOPS: (f64, f64, f64, f64) = (252., 78., 520., 612.);
/// The box in which the person says how far the program is to play.
const PLAY: (f64, f64, f64, f64) = (272., 190., 480., 330.);

impl Client {
    /// The card stands on the map screen: a program sits here, or could.
    fn card_shown(&self) -> bool {
        self.map_surface()
            && !self.watching()
            && (self.together.is_some() || self.program_here().is_some() && !self.alone())
    }

    /// How much of the column beside the map it takes.
    pub(in crate::client) fn card_height(&self) -> f64 {
        // It keeps its place while a box stands open over the map.
        let there = self.loaded.is_some() && !self.watching() && !self.city_open && !self.filming();
        match &self.together {
            Some(_) if there => HIGH,
            None if there && self.program_here().is_some() && !self.alone() => LOW,
            _ => 0.,
        }
    }

    pub(super) fn card_rect(&self) -> (f64, f64, f64, f64) {
        let high = self.card_height();
        match self.column_rest() {
            Some((x, top, w, _)) => (x, top, w, high),
            None => {
                let (mx, my, mw, _) = self.map_rect();
                (mx + mw - FLOATING - 8., my + 8., FLOATING, high)
            }
        }
    }

    /// The place is the card's: a click there is none on the map.
    pub(in crate::client) fn on_the_card(&self, x: f64, y: f64) -> bool {
        let (cx, cy, w, h) = self.card_rect();
        self.card_shown() && (cx..cx + w).contains(&x) && (cy..cy + h).contains(&y)
    }

    fn card_keys(&self) -> Vec<Vec<(String, &'static str, Do)>> {
        let key = |label: &str, key: &'static str, what| (label.to_string(), key, what);
        let play = || vec![key("Let the AI play", "Shift+J", Do::LetPlay)];
        let talk = || {
            vec![
                key("Remark", "Y", Do::Remark),
                key("What stops it", "", Do::Stops),
            ]
        };
        if self.plan_waits() && !self.plan_in_full() {
            return vec![
                play(),
                vec![key("Plan of the day", "Shift+L", Do::Plan)],
                vec![
                    key("One by one", "", Do::OneByOne),
                    key("I play", "J", Do::ByHand),
                ],
                talk(),
            ];
        }
        if self.plan_open() {
            let mut rows = vec![play()];
            rows.extend(match self.city_looked_at() {
                Some((_, false)) => vec![vec![key("Leave this city to me", "", Do::LeaveCity)]],
                Some((_, true)) => vec![vec![key("Give this city back", "", Do::LeaveCity)]],
                None => Vec::new(),
            });
            rows.extend([
                vec![key("Do what is ticked", "Enter", Do::Ticked)],
                vec![
                    key("One by one", "", Do::OneByOne),
                    key("I play", "J", Do::ByHand),
                ],
                talk(),
            ]);
            return rows;
        }
        let Some(t) = &self.together else {
            let name = self.program_here().map_or("", |p| p.name.as_str());
            return vec![play(), vec![(format!("Play with {name}"), "J", Do::Switch)]];
        };
        if t.mode == Mode::PlaysOn {
            let paces = Speed::ALL.iter().zip(["1", "2", "3", "4"]);
            let paces = paces.map(|((speed, name), digit)| key(name, digit, Do::Pace(*speed)));
            return vec![
                paces.collect(),
                vec![key("Stop, I play", "Esc", Do::IPlay)],
                talk(),
            ];
        }
        let no = if self.maps() > 1 { "Shift+N" } else { "N" };
        let mut rows = vec![play()];
        match (&t.waiting, t.mode) {
            (Some(p), _) if p.ends_the_turn() => rows.push(vec![
                key("End turn", "Ctrl+N", Do::Yes),
                key("Not yet", no, Do::No),
            ]),
            (Some(_), _) => rows.push(vec![key("Do it", "Enter", Do::Yes), key("No", no, Do::No)]),
            (None, Mode::ByHand) => {
                rows.push(vec![
                    key("Go on", "J", Do::GoOn),
                    key("Play alone", "", Do::Off),
                ]);
            }
            (None, _) => {}
        }
        let mut last = match t.mode {
            Mode::ByHand => Vec::new(),
            _ => vec![key("I play", "Esc", Do::ByHand)],
        };
        if let Some(sort) = t.waiting.as_ref().and_then(Proposal::sort) {
            let label = format!("Yes to all {} today", sort.name());
            rows.push(vec![(label, "Shift+Y", Do::YesToAll)]);
        } else if t.waiting.is_none() && self.plan_goes_on() {
            rows.push(vec![key("The rest at once", "Enter", Do::AtOnce)]);
        } else if t.drafting.is_none()
            && t.waiting.as_ref().is_none_or(|p| p.asked.is_none())
            && self.view().is_some_and(|v| v.phase == Phase::Human)
        {
            last.push(key("Plan of the day", "Shift+L", Do::Plan));
        }
        rows.push(last);
        rows.push(talk());
        rows.retain(|row| !row.is_empty());
        rows
    }

    /// The keys of the card, and those of the list's title bar.
    pub(in crate::client) fn card_buttons(&self) -> Vec<Button> {
        if !self.card_shown() {
            return Vec::new();
        }
        let mut out = self.card_keys_now();
        out.extend(self.plan_buttons());
        out
    }

    /// Over a box that only tells something the key that stops the program stays, where the box leaves it free.
    pub(in crate::client) fn stop_over_a_box(&self) -> Option<Button> {
        if !self.program_plays_on() || !self.box_that_tells() {
            return None;
        }
        let stops = |b: &Button| matches!(b.action, Action::Together(Do::IPlay));
        let key = self.card_keys_now().into_iter().find(stops)?;
        let free = self.box_rect().is_some_and(|(x, _, w, _)| x + w <= key.x);
        free.then_some(key)
    }

    /// Draws the key that lets the program play, or stops it: larger and brighter than the others. Whether it is one.
    pub(in crate::client) fn large_key_draw(
        &self,
        draws: &mut Vec<Draw>,
        b: &Button,
        focused: bool,
    ) -> bool {
        let chosen = match &b.action {
            Action::Together(Do::LetPlay | Do::IPlay) => true,
            Action::Together(Do::Play(span)) => *span == self.stops.span,
            Action::Together(Do::Pace(speed)) if *speed == self.stops.speed => {
                let (x, y, w, h) = (b.x, b.y, b.w, b.h);
                style::button(draws, x, y, w, h, style::PRIMARY, focused);
                let size = style::button_label_size(&b.label, b.w);
                let y = y + (h - f64::from(size) * 1.25) / 2.;
                draws.push(text(x + 7., y, &b.label, size, style::ON_PRIMARY));
                return true;
            }
            _ => return false,
        };
        let (fill, ink) = match (chosen, focused) {
            (true, true) => (style::PRIMARY_FOCUS, style::ON_PRIMARY),
            (true, false) => (style::PRIMARY, style::ON_PRIMARY),
            (false, true) => (style::SELECT, style::TEXT_FIELD),
            (false, false) => (style::BUTTON, style::TEXT_FIELD),
        };
        style::button(draws, b.x, b.y, b.w, b.h, fill, focused);
        let fits = style::letters_width(&b.label, style::TYPE_TITLE) * 1.05 <= b.w - 16.;
        let size = if fits {
            style::TYPE_TITLE
        } else {
            style::TYPE_BODY
        };
        let y = b.y + (b.h - f64::from(size) * 1.25) / 2.;
        draws.push(text(b.x + 9., y, &b.label, size, ink));
        true
    }

    /// Where its keys are, also while a box stands open over the map.
    pub(super) fn card_keys_now(&self) -> Vec<Button> {
        if self.card_height() == 0. {
            return Vec::new();
        }
        let (x, y, w, h) = self.card_rect();
        let rows = self.card_keys();
        let mut out = Vec::new();
        let large = |row: &[(String, &str, Do)]| {
            let large = (row.iter()).any(|k| matches!(k.2, Do::LetPlay | Do::IPlay));
            if large {
                LARGE
            } else {
                KEY_H
            }
        };
        let all: f64 = rows.iter().map(|row| large(row) + KEY_GAP).sum();
        let mut top = y + h - PAD - all + KEY_GAP;
        for row in rows {
            let high = large(&row);
            let wide =
                (w - 2. * PAD - KEY_GAP * (row.len().max(1) - 1) as f64) / row.len().max(1) as f64;
            for (n, (words, key, what)) in row.into_iter().enumerate() {
                let with = format!("{words} [{key}]");
                let fits = |label: &str| {
                    let size = style::button_label_size(label, wide);
                    style::letters_width(label, size) * 1.05 <= wide - 12.
                };
                let label = if !key.is_empty() && fits(&with) {
                    with
                } else {
                    words
                };
                out.push(Button {
                    x: x + PAD + n as f64 * (wide + KEY_GAP),
                    y: top,
                    w: wide,
                    h: high,
                    label,
                    action: Action::Together(what),
                });
            }
            top += high + KEY_GAP;
        }
        out
    }

    pub(in crate::client) fn program_draw(&self, draws: &mut Vec<Draw>) {
        // It stands there behind an open box too; only its keys are away then.
        if self.card_height() == 0. || self.menu.is_some() && self.side().is_none() {
            return;
        }
        let (x, y, w, h) = self.card_rect();
        style::panel_frame(draws, x, y, w, h, true);
        let Some(t) = &self.together else { return };
        let room = w - 2. * PAD;
        let left = x + PAD;
        let mut line = |y: f64, words: &str, size: u32, color: &str, bold: bool| {
            let part = Part {
                bold,
                ..Part::new(words, color)
            };
            draws.push(Draw::Words {
                x: left,
                y,
                w: room,
                size,
                edge: false,
                parts: vec![part],
            });
        };
        let small = style::TYPE_SMALL;
        line(
            y + 7.,
            &capital(&t.program.name),
            small,
            style::TEXT_DIM,
            false,
        );
        let mut at = y + 26.;
        let waiting = t.waiting.as_ref();
        let others = self.view().is_some_and(|v| v.phase == Phase::Opponents);
        let doing = t.plan.as_ref().map_or_else(String::new, |p| {
            let (done, all) = p.done();
            format!("It does the plan: {done} of {all}")
        });
        let plays = format!("It plays: {}", self.turn_words());
        let waits = self.plan_waits();
        let head = match (waiting, t.mode) {
            (None, Mode::PlaysOn) if !others => plays.as_str(),
            (None, _) if others => "The others move …",
            (None, _) if t.drafting.is_some() => "It makes its plan …",
            (None, _) if self.plan_open() => "The plan of the day",
            (None, _) if waits => "You look at the map",
            (Some(p), _) => p.words.what.as_str(),
            (None, Mode::Asks) if t.plan.as_ref().is_some_and(|p| !p.halted) => doing.as_str(),
            (None, Mode::ByHand) => "You play",
            (None, Mode::PlaysOn) => "It plays on …",
            (None, Mode::Asks) => "It thinks …",
        };
        line(at, head, style::TYPE_TITLE, style::TEXT_BRIGHT, true);
        at += 26.;
        let mut lines: Vec<(String, &str)> = Vec::new();
        if let Some(why) = &t.stopped {
            lines.push((why.clone(), style::WARN));
        }
        match waiting {
            Some(p) => {
                lines.extend(p.words.lines.iter().map(|l| (l.clone(), style::TEXT)));
                if !p.words.why.is_empty() {
                    lines.push((p.words.why.clone(), style::TEXT_DIM));
                }
            }
            None if t.drafting.is_some() => {
                let so_far = t.drafting.as_ref().map_or(0, |d| d.so_far());
                lines.push((format!("{so_far} orders so far. Nothing is done yet."), style::TEXT));
            }
            None if waits && !self.plan_open() => lines.push((
                "Nothing of the plan is done, and the program waits. What you order yourself goes before it."
                    .into(),
                style::TEXT,
            )),
            None if self.plan_open() => lines.push((
                "Nothing is done yet. A click shows a row on the map, another takes the unit in hand."
                    .into(),
                style::TEXT,
            )),
            None if t.mode == Mode::ByHand => lines.push((
                "Give your orders as usual. The program waits; it looks at the board again when you give the word back."
                    .into(),
                style::TEXT,
            )),
            None if t.mode == Mode::PlaysOn => {
                lines.push((t.span.going().into(), style::TEXT));
                if others {
                    lines.push((capital(&self.turn_words()), style::TEXT));
                } else {
                    lines.extend(t.doing.iter().map(|l| (l.clone(), style::TEXT_DIM)));
                }
            }
            None => {}
        }
        let mut free = MOST_LINES;
        let chance = waiting.and_then(|p| p.words.chance.as_ref());
        if chance.is_some() {
            free -= 1;
        }
        if waiting.is_some() {
            // Five lines over four rows of keys: why it asks, who in two, whom, and the chance.
            free -= 1;
        }
        for (words, color) in lines {
            let whole = [Part::new(words, color)];
            for parts in style::wrap_parts(&whole, small, room * 0.97) {
                if free == 0 {
                    break;
                }
                free -= 1;
                let words: String = parts.into_iter().map(|p| p.text).collect();
                line(at, words.trim_end(), small, color, false);
                at += LINE;
            }
        }
        if let Some(f) = chance {
            let (words, color) = odds::in_a_line(f);
            line(at + 1., &words, small, color, true);
        }
    }

    /// The way of the unit in question, over the map's units and under its frame.
    pub(in crate::client) fn arrow_draw(&self, draws: &mut Vec<Draw>) {
        if self.staging().is_some() {
            return;
        }
        if self.plan_open() {
            return self.plan_arrows(draws);
        }
        let p = self.together.as_ref().and_then(|t| t.waiting.as_ref());
        if let Some(p) = p {
            self.way_draw(draws, p.words.from, p.words.to, 1.);
        }
    }

    /// An arrow, or a frame around a square where nothing goes; `thick` 1 is the ordinary one.
    pub(super) fn way_draw(
        &self,
        draws: &mut Vec<Draw>,
        from: Option<(u16, u16)>,
        to: Option<(u16, u16)>,
        thick: f64,
    ) {
        let z = self.zoom;
        let map = |at: (u16, u16)| engine::several_maps::split(at).0;
        let Some(to) = to.filter(|&at| map(at) == self.map_shown) else {
            // A city or a unit that stays: a frame around its square.
            if let Some(at) = from.filter(|&at| map(at) == self.map_shown) {
                let (x, y) = self.middle(at);
                for (color, more) in [(ARROW_EDGE, 2.), (ARROW, 0.)] {
                    draws.push(Draw::Cursor {
                        x,
                        y,
                        w: 64. * z + more,
                        h: 32. * z + more,
                        color: color.into(),
                        blink: false,
                    });
                }
            }
            return;
        };
        let Some(from) = from else { return };
        let b = self.middle(to);
        let down = f64::from(engine::several_maps::split(from).1 .1)
            - f64::from(engine::several_maps::split(to).1 .1);
        let a = (b.0 + self.across(from, to) * 32. * z, b.1 + down * 16. * z);
        let (dx, dy) = (b.0 - a.0, b.1 - a.1);
        let long = dx.hypot(dy);
        if long < 1. {
            return;
        }
        let (ux, uy) = (dx / long, dy / long);
        let point =
            |along: f64, aside: f64| (a.0 + ux * along - uy * aside, a.1 + uy * along + ux * aside);
        // From the unit's edge into the middle of the square it is to go to.
        let (begin, tip) = ((14. * z).min(long / 4.), long - 2. * z);
        let head = (16. * z).max(10.).min(long / 2.);
        let mut stroke = |from: (f64, f64), to: (f64, f64)| {
            for (color, width) in [(ARROW_EDGE, 7.), (ARROW, 4.)] {
                draws.push(Draw::Line {
                    x: from.0,
                    y: from.1,
                    x2: to.0,
                    y2: to.1,
                    color: color.into(),
                    width: (width * z).max(width * 0.75) * thick,
                });
            }
        };
        stroke(point(begin, 0.), point(tip, 0.));
        stroke(point(tip, 0.), point(tip - head, head * 0.6));
        stroke(point(tip, 0.), point(tip - head, -head * 0.6));
    }

    // The boxes.

    fn stops_rows(&self) -> Vec<(String, Do)> {
        let mark = |on: bool| if on { "●" } else { "○" };
        let mut rows: Vec<(String, Do)> = Matter::ALL
            .iter()
            .map(|&m| {
                let label = format!("{} {}", mark(self.stops.stops(m)), m.name());
                (label, Do::Stop(m))
            })
            .collect();
        let whole = mark(self.stops.whole_way);
        rows.push((
            format!("{whole} A yes to a unit's step is one to its whole way today"),
            Do::WholeWay,
        ));
        let list = mark(self.stops.list_first);
        rows.push((
            format!("{list} Each turn begins with the plan of the day"),
            Do::ListFirst,
        ));
        let never = mark(self.stops.never_sell);
        rows.push((
            format!("{never} The program never sells a building"),
            Do::NeverSell,
        ));
        rows
    }

    /// The buttons of an open box of this part.
    pub(in crate::client) fn sheet_buttons(&self) -> Option<Vec<Button>> {
        let Some(Modal::Together(sheet)) = &self.modal else {
            return None;
        };
        let button = |x, y, w, h, label: &str, action| Button {
            x,
            y,
            w,
            h,
            label: label.into(),
            action,
        };
        let (x, y, w, h) = STOPS;
        Some(match sheet {
            Sheet::Remark => vec![
                button(212., 292., 200., 36., "Keep it [Enter]", Action::Accept),
                button(422., 292., 140., 36., "Cancel [Esc]", Action::Cancel),
            ],
            Sheet::Play => {
                let (x, y, w, h) = PLAY;
                let mut out: Vec<Button> = Span::ALL
                    .into_iter()
                    .enumerate()
                    .map(|(i, span)| {
                        let label = format!("{}   [{}]", span.name(), i + 1);
                        let y = y + 52. + i as f64 * 72.;
                        let action = Action::Together(Do::Play(span));
                        button(x + 20., y, w - 40., 40., &label, action)
                    })
                    .collect();
                let back = (x + 20., y + h - 48.);
                out.push(button(
                    back.0,
                    back.1,
                    140.,
                    34.,
                    "Back [Esc]",
                    Action::Cancel,
                ));
                out
            }
            Sheet::Stops => {
                let rows = self.stops_rows();
                let last = rows.len() - 3;
                let mut out: Vec<Button> = rows
                    .into_iter()
                    .enumerate()
                    .map(|(i, (label, what))| {
                        let apart = if i >= last { 12. } else { 0. };
                        let y = y + 74. + i as f64 * 27. + apart;
                        button(x + 20., y, w - 40., 25., &label, Action::Together(what))
                    })
                    .collect();
                out.push(button(
                    x + 20.,
                    y + h - 48.,
                    200.,
                    34.,
                    "Done [Esc]",
                    Action::Cancel,
                ));
                out
            }
        })
    }

    pub(in crate::client) fn sheet_draw(&self, draws: &mut Vec<Draw>) -> bool {
        let Some(Modal::Together(sheet)) = &self.modal else {
            return false;
        };
        let (bright, small) = (style::TEXT_BRIGHT, style::TYPE_SMALL);
        match sheet {
            Sheet::Remark => {
                style::modal(draws, 180., 150., 664., 196., true);
                draws.push(text(212., 166., "A remark", style::TYPE_TITLE, bright));
                let about = self.remark_is_about();
                let about = ledger::cut(&about, small, 600.);
                draws.push(text(212., 200., &about, small, style::TEXT));
            }
            Sheet::Play => {
                let (x, y, w, h) = PLAY;
                style::modal(draws, x, y, w, h, true);
                let title = "Let the AI play";
                draws.push(text(x + 20., y + 14., title, style::TYPE_TITLE, bright));
                for (i, span) in Span::ALL.into_iter().enumerate() {
                    let y = y + 52. + i as f64 * 72. + 44.;
                    draws.push(text(x + 30., y, span.about(), small, style::TEXT));
                }
                let words = "Any key, or a click on the map, stops it.";
                draws.push(text(x + 180., y + h - 40., words, small, style::TEXT_DIM));
            }
            Sheet::Stops => {
                let (x, y, w, h) = STOPS;
                style::modal(draws, x, y, w, h, true);
                let title = "What is important";
                draws.push(text(x + 20., y + 14., title, style::TYPE_TITLE, bright));
                let words =
                    "Of \"Let the AI play\": \"Until something important\" ends at what is ticked.";
                draws.push(text(x + 20., y + 46., words, small, style::TEXT));
                // Measured: docs/play/rome/judged.md.
                for (n, words) in [
                    "A No alone weakens the program: the unit then stands idle.",
                    "Better give it an order of your own.",
                ]
                .iter()
                .enumerate()
                {
                    let y = y + h - 48. + n as f64 * LINE;
                    draws.push(text(x + 232., y, words, style::TYPE_FINE, style::TEXT_DIM));
                }
            }
        }
        true
    }

    /// The unit and the place that the person means: those of the proposal that stands there, else the unit in hand, else the
    /// square that is looked at.
    pub(super) fn remark_goes_to(&self) -> (Option<usize>, Option<(u16, u16)>) {
        let waiting = self.together.as_ref().and_then(|t| t.waiting.as_ref());
        if let Some(p) = waiting {
            return (p.words.unit.map(|u| u.slot), p.words.from);
        }
        if let Some(chosen) = self.plan_row_chosen().filter(|_| self.plan_open()) {
            return chosen;
        }
        match self.active.filter(|_| self.moving) {
            Some(unit) => (Some(unit.slot), self.stands_at(unit.slot)),
            None => (None, self.inspect.map(|at| self.there(at))),
        }
    }

    /// Turn, unit and place that go into the record with a remark.
    fn remark_is_about(&self) -> String {
        let Some(v) = self.whole_view() else {
            return String::new();
        };
        let mut parts = vec![format!("Turn {}", v.observation.turn)];
        let (unit, place) = self.remark_goes_to();
        let unit = unit.and_then(|slot| v.observation.units.iter().find(|u| u.index == slot));
        if let Some(u) = unit {
            parts.push(self.item_name(u.type_id as i8));
        }
        if let Some(at) = place {
            parts.push(self.place_words(&v, at));
        }
        if let Some(p) = self.together.as_ref().and_then(|t| t.waiting.as_ref()) {
            parts.push(format!("the proposal \"{}\"", p.words.what));
        }
        format!("It is kept with: {}.", parts.join(" · "))
    }
}
