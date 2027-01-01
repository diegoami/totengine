//! The list of the day between the map and the column at its right: groups with their numbers, rows with a tick, and all the
//! arrows on the map.
use super::plan::{Group, Line, Mark, Row, View};
use super::*;

const PAD: f64 = 10.;
const GAP: f64 = 6.;
const HEADED: f64 = 52.;
const GROUP: f64 = 26.;
const LINE: f64 = 16.;
const FOOT: f64 = 26.;
const BOX: f64 = 15.;
/// Left of the words is the tick.
const INDENT: f64 = 24.;
/// At the right side is the bar.
const SCROLL: f64 = 11.;
/// The list can be made as narrow as this, and its strip is so wide.
const LEAST: f64 = 290.;
const STRIP: f64 = 34.;
/// The two keys at the right of its title.
const KEY: (f64, f64) = (26., 22.);
/// A heading with a second line, for what rests in it.
const TWO: f64 = 43.;

impl Client {
    /// What the list takes from the map.
    pub(in crate::client) fn plan_width(&self) -> f64 {
        match self.plan_view() {
            Some(View::Full) => {
                let own = f64::from(self.enhancements.list);
                let wide = match own > 0. {
                    true => own,
                    false => (self.stage_w * 0.36).clamp(330., 500.),
                };
                wide.clamp(LEAST, self.plan_most()).floor() + GAP
            }
            Some(View::Strip) => STRIP + GAP,
            _ => 0.,
        }
    }

    /// How a list that waits stands beside the map.
    fn plan_view(&self) -> Option<View> {
        let there = self.plan_waits() && !self.watching() && !self.filming() && !self.alone();
        self.plan().filter(|_| there).map(|p| p.view)
    }

    /// The room that the other bars leave to it in any case.
    pub(in crate::client) fn plan_least(&self) -> f64 {
        match self.plan_view() {
            Some(View::Full) => LEAST + GAP,
            Some(View::Strip) => STRIP + GAP,
            _ => 0.,
        }
    }

    /// Where the list ends at the right.
    fn plan_right(&self) -> f64 {
        self.side()
            .map_or(self.stage_w - chrome::MAP.0, |s| s.0 - 8.)
    }

    /// The map keeps its least width beside it.
    fn plan_most(&self) -> f64 {
        let most = self.plan_right() - chrome::MAP.0 - bars::BAR - GAP - bars::MAP_LEAST;
        most.max(LEAST)
    }

    /// The width with the left edge there.
    pub(in crate::client) fn plan_wide_from(&self, x: f64) -> u16 {
        (self.plan_right() - x).clamp(LEAST, self.plan_most()) as u16
    }

    /// The place to take hold of its left edge.
    pub(in crate::client) fn list_edge(&self) -> Option<(f64, f64, f64, f64)> {
        let (x, y, _, h) = self.plan_rect().filter(|_| self.map_surface())?;
        self.plan_open().then_some((x - GAP, y, GAP + 3., h))
    }

    /// The keys of its title bar, or of the strip.
    pub(in crate::client) fn plan_buttons(&self) -> Vec<Button> {
        let Some((x, y, w, _)) = self.plan_rect() else {
            return Vec::new();
        };
        let key = |x: f64, label: &str, what| Button {
            x,
            y: y + 5.,
            w: KEY.0,
            h: KEY.1,
            label: label.into(),
            action: Action::Together(what),
        };
        if !self.plan_open() {
            return vec![key(x + 4., "«", Do::Plan)];
        }
        vec![
            key(x + w - 2. * KEY.0 - 10., "»", Do::Strip),
            key(x + w - KEY.0 - 6., "×", Do::Close),
        ]
    }

    fn plan_rect(&self) -> Option<(f64, f64, f64, f64)> {
        let wide = self.plan_width();
        if wide == 0. || self.city_open {
            return None;
        }
        let (x, y, w, h) = self.map_rect();
        let left = x + w + bars::BAR + GAP;
        Some((left, y, wide - GAP, h + bars::BAR))
    }

    /// What a row says, line by line; a sentence that is too long goes on in a second one.
    fn words_of_row(&self, row: &Row, w: f64) -> Vec<Part> {
        let dim = row.mark == Mark::No;
        let ink = |color| if dim { style::done() } else { color };
        let you = if row.mark == Mark::You { "You: " } else { "" };
        let head = Part::new(format!("{you}{}", row.title), ink(style::text())).bold();
        let mut out = vec![head];
        let mut say = |words: &str, color| {
            let whole = [Part::new(words, color)];
            for parts in style::wrap_parts(&whole, style::TYPE_SMALL, w * 0.97)
                .into_iter()
                .take(2)
            {
                let words: String = parts.into_iter().map(|p| p.text).collect();
                out.push(Part::new(words.trim_end(), color));
            }
        };
        if !row.detail.is_empty() {
            say(&row.detail, ink(style::text()));
        }
        if let Some(f) = &row.chance {
            let (words, color) = odds::in_a_line(f);
            say(&words, ink(color));
        }
        if !row.why.is_empty() {
            say(&row.why, ink(style::text_dim()));
        }
        out
    }

    /// "Londinium: 4 stay", and what they do there.
    fn place_row(&self, plan: &Plan, n: usize) -> Row {
        let at = plan.rows[n].from.unwrap_or_default();
        let place = (self.whole_view()).map_or_else(String::new, |v| self.place_words(&v, at));
        let mut kinds: Vec<(&str, usize)> = Vec::new();
        for row in plan.at(at) {
            match kinds.iter_mut().find(|k| k.0 == row.detail) {
                Some(k) => k.1 += 1,
                None => kinds.push((&row.detail, 1)),
            }
        }
        let sign = if plan.opened.contains(&at) {
            "−"
        } else {
            "+"
        };
        let all: usize = kinds.iter().map(|k| k.1).sum();
        let kinds: Vec<String> = kinds
            .iter()
            .map(|(what, n)| format!("{n} {what}"))
            .collect();
        Row {
            title: format!("{sign} {place}: {all} stay"),
            detail: kinds.join(", "),
            why: String::new(),
            ..plan.rows[n].clone()
        }
    }

    fn plan_row(&self, plan: &Plan, line: Line) -> Option<Row> {
        match line {
            Line::Head(_) => None,
            Line::Row(n) => {
                let mut row = plan.rows[n].clone();
                // In a search each stands by itself.
                if plan.search.is_empty() && plan.shares_its_reason(n).is_some() {
                    row.why.clear();
                }
                if plan.sacrifice == Some(n) {
                    let space = if row.why.is_empty() { "" } else { " " };
                    let words = "A sacrifice: with such attacks the partner won more test games.";
                    row.why += &format!("{space}{words}");
                }
                Some(row)
            }
            Line::Why(n) => {
                let rows = plan.with_the_reason(n);
                let marks = || plan.rows[rows.clone()].iter().map(|r| r.mark);
                let mark = if marks().any(|m| m == Mark::Yes) {
                    Mark::Yes
                } else {
                    Mark::No
                };
                Some(Row {
                    title: format!("{} with one reason", rows.len()),
                    detail: plan.rows[n].why.clone(),
                    why: String::new(),
                    chance: None,
                    mark,
                    ..plan.rows[n].clone()
                })
            }
            Line::Place(n) => Some(self.place_row(plan, n)),
        }
    }

    fn plan_height(&self, plan: &Plan, line: Line, room: f64) -> f64 {
        if let Line::Head(group) = line {
            let two = group.rests() && plan.arms(group).1 > 1;
            return if two { TWO } else { GROUP };
        }
        self.plan_row(plan, line).map_or(GROUP, |row| {
            LINE * self.words_of_row(&row, room).len() as f64 + 8.
        })
    }

    /// The room for a row's words.
    fn plan_room(&self) -> f64 {
        let w = self.plan_rect().map_or(0., |r| r.2);
        w - 2. * PAD - INDENT - SCROLL
    }

    /// The title, what there is, and who orders what has no reason.
    fn plan_head(&self) -> f64 {
        let led = self.plan().is_some_and(|p| p.standard);
        HEADED + if led { LINE } else { 0. }
    }

    /// The lines in sight, each with its top and height.
    fn plan_lines(&self) -> Vec<(Line, f64, f64)> {
        let (Some((_, y, _, h)), Some(plan)) = (self.plan_rect(), self.plan()) else {
            return Vec::new();
        };
        if plan.view != View::Full {
            return Vec::new();
        }
        let room = self.plan_room();
        let (mut at, end) = (y + self.plan_head(), y + h - FOOT);
        let mut out = Vec::new();
        for line in plan.lines().into_iter().skip(plan.first) {
            let high = self.plan_height(plan, line, room);
            if at + high > end {
                break;
            }
            out.push((line, at, high));
            at += high;
        }
        out
    }

    /// The first line can be this at most: the last one stands at the foot then.
    fn plan_end(&self) -> usize {
        let (Some((_, _, _, h)), Some(plan)) = (self.plan_rect(), self.plan()) else {
            return 0;
        };
        let (room, lines) = (self.plan_room(), plan.lines());
        let mut left = h - self.plan_head() - FOOT;
        for (n, &line) in lines.iter().enumerate().rev() {
            left -= self.plan_height(plan, line, room);
            if left < 0. {
                return n + 1;
            }
        }
        0
    }

    pub(super) fn plan_scroll(&mut self, by: isize) {
        let end = self.plan_end();
        if let Some(plan) = self.together.as_mut().and_then(|t| t.plan.as_mut()) {
            plan.first = plan.first.saturating_add_signed(by).min(end);
        }
    }

    /// The keys that go through the list.
    pub(super) fn plan_key(&mut self, key: &str) -> bool {
        let page = isize::try_from(self.plan_lines().len()).unwrap_or(1);
        let by = match key {
            "PageDown" => (page - 1).max(1),
            "PageUp" => -(page - 1).max(1),
            "Home" => isize::MIN + 1,
            "End" => isize::MAX,
            _ => return false,
        };
        self.plan_scroll(by);
        true
    }

    /// The bar at the right side: its track, and the part of it that is in sight.
    fn plan_bar(&self) -> Option<((f64, f64, f64), f64, f64)> {
        let (x, y, w, h) = self.plan_rect()?;
        let end = self.plan_end();
        if end == 0 || !self.plan_open() {
            return None;
        }
        let (top, track) = (y + self.plan_head(), h - self.plan_head() - FOOT);
        let first = self.plan()?.first as f64;
        let long = (track * track / (track + end as f64 * 40.)).max(24.);
        let from = top + (track - long) * (first / end as f64).min(1.);
        Some(((x + w - SCROLL - 4., top, track), from, long))
    }

    fn on_the_plan(&self, x: f64, y: f64) -> bool {
        self.map_surface()
            && (self.plan_rect()).is_some_and(|(px, py, w, h)| {
                (px..px + w).contains(&x) && (py..py + h).contains(&y)
            })
    }

    pub(in crate::client) fn plan_wheel(&mut self, x: f64, y: f64, delta: i32) -> bool {
        let over = self.on_the_plan(x, y);
        if over && self.plan_open() {
            self.plan_scroll(delta as isize * 3);
        }
        over
    }

    /// A click on the list; whether it was one.
    pub(in crate::client) fn plan_click(&mut self, x: f64, y: f64) -> bool {
        if !self.on_the_plan(x, y) {
            return false;
        }
        if !self.plan_open() {
            // The strip: anywhere on it.
            self.show_the_plan(View::Full);
            return true;
        }
        if let Some(((bar, top, track), _, long)) = self.plan_bar().filter(|b| x >= b.0 .0) {
            debug_assert!(x >= bar);
            let part = ((y - top - long / 2.) / (track - long).max(1.)).clamp(0., 1.);
            let first = (part * self.plan_end() as f64).round() as usize;
            if let Some(plan) = self.together.as_mut().and_then(|t| t.plan.as_mut()) {
                plan.first = first;
            }
            return true;
        }
        let lines = self.plan_lines();
        let hit = lines
            .iter()
            .find(|(_, top, h)| (*top..top + h).contains(&y));
        let left = self.plan_rect().map_or(0., |r| r.0);
        let tick = x < left + PAD + INDENT;
        let Some(&(line, ..)) = hit else { return true };
        match line {
            Line::Row(n) if !tick => {
                self.choose_row(n);
                return true;
            }
            Line::Place(n) => {
                let at = self.plan().and_then(|p| p.rows[n].from);
                if let Some(at) = at {
                    self.bring_into_sight(at);
                }
            }
            _ => {}
        }
        let Some(plan) = self.together.as_mut().and_then(|t| t.plan.as_mut()) else {
            return true;
        };
        match line {
            Line::Row(n) => plan.tick(n),
            Line::Why(n) => plan.tick_those(n),
            Line::Place(n) => {
                let at = plan.rows[n].from.unwrap_or_default();
                if !plan.opened.remove(&at) {
                    plan.opened.insert(at);
                }
            }
            Line::Head(group) if tick => plan.tick_all(group),
            Line::Head(group) => {
                if !plan.folded.remove(&group) {
                    plan.folded.insert(group);
                }
            }
        }
        // A shorter list may end above.
        self.plan_scroll(0);
        true
    }

    pub(in crate::client) fn plan_draw(&self, draws: &mut Vec<Draw>) {
        let (Some((x, y, w, h)), Some(plan)) = (self.plan_rect(), self.plan()) else {
            return;
        };
        style::panel_frame(draws, x, y, w, h, true);
        let room = w - 2. * PAD;
        let line = |draws: &mut Vec<Draw>, x: f64, y: f64, w: f64, size, parts: Vec<Part>| {
            let edge = false;
            draws.push(Draw::Words {
                x,
                y,
                w,
                size,
                edge,
                parts,
            });
        };
        let bright = |s: &str| Part::new(s, style::text_bright()).bold();
        if plan.view != View::Full {
            for (n, letter) in "PLAN OF THE DAY".chars().enumerate() {
                let letter = vec![bright(&letter.to_string())];
                let y = y + 40. + n as f64 * 17.;
                line(draws, x + w / 2. - 5., y, w / 2., style::TYPE_SMALL, letter);
            }
            return;
        }
        // The title bar, whose keys are buttons.
        draws.push(rect(x + 3., y + 3., w - 6., 26., style::shade()));
        let title = vec![bright("The plan of the day")];
        line(
            draws,
            x + PAD,
            y + 6.,
            room - 2. * KEY.0 - 8.,
            style::TYPE_TITLE,
            title,
        );
        let count = |g| plan.of(g).count();
        let counts = format!(
            "Nothing is done yet: {} attack, {} move, {}, {} stay.",
            count(Group::Attacks),
            count(Group::Moves),
            match count(Group::Cities) {
                1 => "1 city".to_string(),
                n => format!("{n} cities"),
            },
            plan.stay()
        );
        let small = style::TYPE_SMALL;
        let counts = ledger::cut(&counts, small, room);
        line(
            draws,
            x + PAD,
            y + 31.,
            room,
            small,
            vec![Part::new(counts, style::text())],
        );
        if plan.standard {
            let words = "Without a reason: the standard AI orders it.";
            let words = ledger::cut(words, small, room);
            let words = vec![Part::new(words, style::text_dim())];
            line(draws, x + PAD, y + 31. + LINE, room, small, words);
        }
        if plan.lines().is_empty() {
            let words = vec![Part::new(
                "Nothing in the plan has these letters.",
                style::text(),
            )];
            line(
                draws,
                x + PAD,
                y + self.plan_head() + 6.,
                room,
                small,
                words,
            );
        }
        for (at, top, high) in self.plan_lines() {
            match at {
                Line::Head(group) => {
                    draws.push(rect(x + 3., top, w - 6., high - 2., style::shade_more()));
                    let rows: Vec<&Row> = plan.of(group).map(|r| r.1).collect();
                    let on = rows.iter().filter(|r| r.mark == Mark::Yes).count();
                    let mark = match on {
                        0 => Mark::No,
                        _ => Mark::Yes,
                    };
                    let stays = group.rests();
                    if !stays {
                        tick_draw(draws, x + PAD, top + 5., mark, on < rows.len());
                    }
                    let sign = if plan.folded.contains(&group) {
                        "+"
                    } else {
                        "−"
                    };
                    let (arms, kinds) = plan.arms(group);
                    let number = match stays {
                        true if kinds == 1 => arms.clone(),
                        true => rows.len().to_string(),
                        false => format!("{on} of {}", rows.len()),
                    };
                    let words = format!("{sign} {}: {number}", group.name());
                    let parts = vec![bright(&words)];
                    line(
                        draws,
                        x + PAD + INDENT,
                        top + 4.,
                        room - INDENT - SCROLL,
                        15,
                        parts,
                    );
                    if high > GROUP {
                        let words = ledger::cut(&arms, small, self.plan_room());
                        let words = vec![Part::new(words, style::text_dim())];
                        let x = x + PAD + INDENT + 12.;
                        line(draws, x, top + 23., room - INDENT - SCROLL, small, words);
                    }
                }
                Line::Row(n) | Line::Place(n) | Line::Why(n) => {
                    let Some(row) = self.plan_row(plan, at) else {
                        continue;
                    };
                    if plan.chosen == Some(n) && at == Line::Row(n) {
                        draws.push(rect(x + 3., top, w - 6., high, style::gleam()));
                    }
                    if matches!(at, Line::Why(_)) {
                        draws.push(rect(x + 3., top, w - 6., high - 2., style::shade_less()));
                    }
                    if !row.group.rests() {
                        let some = matches!(at, Line::Why(_))
                            && (plan.rows[plan.with_the_reason(n)].iter())
                                .any(|r| r.mark != Mark::Yes);
                        tick_draw(draws, x + PAD, top + 3., row.mark, some);
                    }
                    let words = self.words_of_row(&row, self.plan_room());
                    for (n, part) in words.into_iter().enumerate() {
                        let words = ledger::cut(&part.text, small, self.plan_room());
                        let at = (x + PAD + INDENT, top + 2. + n as f64 * LINE);
                        let part = Part {
                            text: words,
                            ..part
                        };
                        line(draws, at.0, at.1, self.plan_room(), small, vec![part]);
                    }
                }
            }
        }
        if let Some(((bx, by, track), from, long)) = self.plan_bar() {
            draws.push(rect(bx, by, SCROLL, track, style::inset()));
            draws.push(rect(
                bx + 1.,
                by + 1.,
                SCROLL - 2.,
                track - 2.,
                style::status(),
            ));
            draws.push(rect(bx + 2., from, SCROLL - 4., long, style::bar_thumb()));
            draws.push(rect(bx + 2., from, SCROLL - 4., 1., style::band_light()));
        }
        let (now, then) = plan.gold;
        let sum = match (plan.typing, plan.search.as_str()) {
            (true, words) => format!("Search: {words}_   Enter keeps it, Esc ends it."),
            (false, "") => format!("Gold: {now} now, {then} after the cities. Shift+F searches."),
            (false, words) => format!("Only with \"{words}\". Esc shows the whole list."),
        };
        let foot = vec![Part::new(ledger::cut(&sum, small, room), style::text_dim())];
        line(draws, x + PAD, y + h - FOOT + 6., room, small, foot);
    }

    /// Beside the list, or its strip.
    pub(super) fn plan_arrows_shown(&self) -> bool {
        self.plan_view().is_some_and(|v| v != View::Away)
    }

    /// All that goes somewhere and is ticked, and thick what is looked at.
    pub(super) fn plan_arrows(&self, draws: &mut Vec<Draw>) {
        let Some(plan) = self.plan() else { return };
        let goes = |r: &&Row| r.mark == Mark::Yes && r.to.is_some() && r.to != r.from;
        for row in plan.rows.iter().filter(goes) {
            self.way_draw(draws, row.from, row.to, 0.5);
        }
        if let Some(row) = plan.chosen.and_then(|n| plan.rows.get(n)) {
            self.way_draw(
                draws,
                row.from,
                row.to.filter(|to| Some(*to) != row.from),
                1.,
            );
        }
    }
}

/// A box with a tick, or without; `some`: not all of what is below it.
fn tick_draw(draws: &mut Vec<Draw>, x: f64, y: f64, mark: Mark, some: bool) {
    draws.push(rect(x, y, BOX, BOX, style::box_line()));
    draws.push(rect(x + 1., y + 1., BOX - 2., BOX - 2., style::tick_box()));
    let ink = match mark {
        Mark::No => return,
        Mark::You => style::chosen_you(),
        Mark::Yes if some => style::chosen_some(),
        Mark::Yes => style::chosen(),
    };
    if some {
        draws.push(rect(x + 4., y + BOX / 2. - 1., BOX - 8., 3., ink));
        return;
    }
    for (a, b) in [((3., 7.), (6., 11.)), ((6., 11.), (12., 4.))] {
        draws.push(Draw::Line {
            x: x + a.0,
            y: y + a.1,
            x2: x + b.0,
            y2: y + b.1,
            color: ink.into(),
            width: 2.,
        });
    }
}

#[cfg(test)]
impl Client {
    /// The left upper corner of a row in sight.
    pub(super) fn plan_place(&self, n: usize) -> Option<(f64, f64)> {
        let (x, ..) = self.plan_rect()?;
        let lines = self.plan_lines();
        let line = lines.iter().find(|l| l.0 == Line::Row(n))?;
        Some((x + PAD, line.1))
    }

    pub(super) fn plan_in_sight(&self) -> Vec<Line> {
        self.plan_lines().into_iter().map(|l| l.0).collect()
    }

    pub(super) fn plan_middle(&self) -> (f64, f64) {
        let (x, y, w, h) = self.plan_rect().expect("the list");
        (x + w / 2., y + h / 2.)
    }
}
