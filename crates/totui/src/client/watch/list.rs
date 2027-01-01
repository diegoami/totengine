//! The list of events at the right of a watched game: what happened, one entry an event, under a heading for each turn.
//! Every name stands in its owner's colour. The newest entry is the lowest, so that the list reads downwards like any
//! account and a new line always comes at the same place; the wheel goes back to the beginning.
//!
//! [`show`](super::show) chooses what is worth an entry and hands it over with the scene that shows it.

use super::draw::{color, letters};
use super::*;

/// Width of the column with the list, on a wide stage and on a narrow one.
pub(super) const WIDE: f64 = 348.;
pub(super) const NARROW: f64 = 268.;
/// In a person's own game the map keeps more.
pub(super) const OWN: f64 = 300.;
const SIZE: u32 = 15;
const LINE: f64 = 18.;
const GAP: f64 = 6.;
const HEADING: f64 = 24.;
/// Left of the words is the sign.
const INDENT: f64 = 30.;
/// No entry has more lines.
const MOST_LINES: usize = 3;
/// A long game has some thousands; the oldest go first.
const KEPT: usize = 5000;
/// So many single orders stand on one page of the box that a click opens.
const EACH: usize = 12;
const NOTCH: usize = 3;

/// What kind of thing it is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Sign {
    Fight,
    Taken,
    Destroyed,
    March,
    Event,
    War,
    Treaty,
    /// Something is built, or a city has grown.
    Built,
    /// How the one followed stands at the end of a round.
    Sum,
}

#[derive(Debug, Clone, PartialEq)]
pub(super) struct Item {
    pub(super) sign: Sign,
    /// Whose colour the sign bears: a fight's winner, a city's new owner.
    pub(super) civ: Option<u8>,
    pub(super) at: Option<(u16, u16)>,
    pub(super) parts: Vec<Part>,
    /// What it says once a fight is decided.
    pub(super) then: Option<(u8, Vec<Part>)>,
    /// All the words, for a click, where the list has room for the first of them only.
    pub(super) whole: Option<String>,
    /// A click opens these in any case: the single orders of an entry that stands for many.
    pub(super) each: Vec<String>,
}

impl Item {
    pub(super) fn new(
        sign: Sign,
        civ: Option<u8>,
        at: Option<(u16, u16)>,
        parts: Vec<Part>,
    ) -> Self {
        Self {
            sign,
            civ,
            at,
            parts,
            then: None,
            whole: None,
            each: Vec::new(),
        }
    }

    /// Words of the scenario's author, not of the game about one civ.
    fn author_s(&self) -> bool {
        self.sign == Sign::Event && self.civ.is_none() && self.whole.is_some()
    }

    pub(super) fn decide(&mut self) {
        if let Some((civ, parts)) = self.then.take() {
            (self.civ, self.parts) = (Some(civ), parts);
        }
    }
}

#[derive(Debug)]
struct Entry {
    turn: String,
    item: Item,
}

/// What is told in words.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Told {
    List,
    /// One line for the scene on the screen, and a card for the round.
    Captions,
    Nothing,
}

#[derive(Debug, Default)]
pub(in crate::client) struct Chronicle {
    entries: std::collections::VecDeque<Entry>,
    /// So many of the newest are below the picture.
    back: usize,
    /// The entry whose place the camera went to, counted from the newest, and the place.
    looked: Option<(usize, (u16, u16))>,
    /// So many entries there have been, those that are forgotten too.
    told: u64,
}

/// What [`Chronicle::without_the_newest`] took away.
pub(in crate::client) struct HeldBack {
    entries: std::collections::VecDeque<Entry>,
    back: usize,
    looked: Option<(usize, (u16, u16))>,
}

impl Chronicle {
    pub(in crate::client) fn told(&self) -> u64 {
        self.told
    }

    /// Takes away what came after the first `told` entries, until [`Self::put_back`].
    pub(in crate::client) fn without_the_newest(&mut self, told: u64) -> HeldBack {
        let new = usize::try_from(self.told.saturating_sub(told)).unwrap_or(usize::MAX);
        let new = new.min(self.entries.len());
        let held = HeldBack {
            entries: self.entries.split_off(self.entries.len() - new),
            back: self.back,
            looked: self.looked,
        };
        self.back = self.back.saturating_sub(new);
        self.looked = (self.looked).and_then(|(n, at)| Some((n.checked_sub(new)?, at)));
        held
    }

    pub(in crate::client) fn put_back(&mut self, mut held: HeldBack) {
        self.entries.append(&mut held.entries);
        (self.back, self.looked) = (held.back, held.looked);
    }

    pub(super) fn push(&mut self, turn: &str, item: Item) {
        self.told += 1;
        self.entries.push_back(Entry {
            turn: turn.into(),
            item,
        });
        // Whoever reads what is past keeps his place.
        if self.back > 0 {
            self.back += 1;
        }
        if let Some(looked) = &mut self.looked {
            looked.0 += 1;
        }
        if self.entries.len() > KEPT {
            self.entries.pop_front();
        }
        self.scroll(0);
    }

    /// Another wording for the entry that was the `told`th, if it is still among the newest.
    pub(super) fn amend(&mut self, told: u64, item: Item) {
        let back = usize::try_from(self.told.saturating_sub(told)).unwrap_or(usize::MAX);
        let at = self.entries.len().checked_sub(back.saturating_add(1));
        if let Some(entry) = at.and_then(|at| self.entries.get_mut(at)) {
            entry.item = item;
        }
    }

    /// The fight announced last is decided.
    pub(super) fn decide(&mut self) {
        let open = self.entries.iter_mut().rev().take(20);
        if let Some(e) = open.into_iter().find(|e| e.item.then.is_some()) {
            e.item.decide();
        }
    }

    /// All the words of an entry, counted from the newest; an author's with the others of that turn.
    fn texts_with(&self, n: usize) -> Option<Texts> {
        let at = self.entries.len().checked_sub(n + 1)?;
        let entry = self.entries.get(at)?;
        if !entry.item.each.is_empty() {
            let pages = entry.item.each.chunks(EACH).map(|l| l.join("\n"));
            return Some((entry.turn.clone(), pages.collect(), 0));
        }
        let whole = entry.item.whole.clone()?;
        if !entry.item.author_s() {
            return Some((entry.turn.clone(), vec![whole], 0));
        }
        let told = self.entries.iter().enumerate();
        let told = told.filter(|(_, e)| e.turn == entry.turn && e.item.author_s());
        let first = told.clone().take_while(|(i, _)| *i < at).count();
        let texts = told.filter_map(|(_, e)| e.item.whole.clone()).collect();
        Some((entry.turn.clone(), texts, first))
    }

    /// Back in the game by so many entries, or forward.
    pub(super) fn scroll(&mut self, by: isize) {
        let most = self.entries.len().saturating_sub(1);
        self.back = self.back.saturating_add_signed(by).min(most);
    }

    /// To this part of it, from 0, the newest, to 1, the oldest.
    pub(in crate::client) fn scroll_to(&mut self, part: f64) {
        let most = self.entries.len().max(1) - 1;
        self.back = (part.clamp(0., 1.) * most as f64).round() as usize;
    }

    pub(in crate::client) fn forget_the_place(&mut self) {
        self.looked = None;
    }

    pub(in crate::client) fn looked_at(&self) -> Option<(u16, u16)> {
        self.looked.map(|l| l.1)
    }

    #[cfg(test)]
    pub(super) fn all(&self) -> impl Iterator<Item = (&str, &Item)> {
        self.entries.iter().map(|e| (e.turn.as_str(), &e.item))
    }

    #[cfg(test)]
    pub(in crate::client) fn words_for_tests(&self) -> Vec<String> {
        let words = |i: &Item| i.parts.iter().map(|p| p.text.as_str()).collect();
        self.entries.iter().map(|e| words(&e.item)).collect()
    }

    #[cfg(test)]
    pub(in crate::client) fn places_for_tests(&self) -> Vec<Option<(u16, u16)>> {
        self.entries.iter().map(|e| e.item.at).collect()
    }

    #[cfg(test)]
    pub(super) fn back(&self) -> usize {
        self.back
    }
}

/// Words of a civ's things, in its colour.
pub(super) fn of(civ: u8, text: impl Into<String>) -> Part {
    Part::new(text, letters(civ))
}

/// The words between.
pub(super) fn plain(text: impl Into<String>) -> Part {
    Part::new(text, style::text())
}

/// An author's words, with the names of civs and cities in their colours. `names` are the names and their owners.
pub(in crate::client) fn coloured(words: &str, names: &[(String, u8)]) -> Vec<Part> {
    let mut out: Vec<Part> = Vec::new();
    let mut between = String::new();
    let (mut at, mut before) = (0, None);
    while let Some(rest) = words.get(at..).filter(|r| !r.is_empty()) {
        let starts = !before.is_some_and(char::is_alphanumeric);
        let named = (names.iter().filter(|_| starts))
            .filter(|(name, _)| !name.is_empty() && rest.starts_with(name.as_str()))
            .filter(|(name, _)| !rest[name.len()..].starts_with(char::is_alphanumeric))
            .max_by_key(|(name, _)| name.len());
        let step = match named {
            Some((name, civ)) => {
                if !between.is_empty() {
                    out.push(plain(std::mem::take(&mut between)));
                }
                out.push(of(*civ, name.as_str()));
                name.len()
            }
            None => {
                let c = rest.chars().next().unwrap_or(' ');
                between.push(c);
                c.len_utf8()
            }
        };
        before = rest[..step].chars().next_back();
        at += step;
    }
    if !between.is_empty() {
        out.push(plain(between));
    }
    out
}

/// A turn's heading, its texts in their order, and which of them is meant.
pub(in crate::client) type Texts = (String, Vec<String>, usize);

/// An entry's words as lines, and whether some are left out. `more` says so where a click opens all of them.
fn entry_lines(parts: &[Part], room: f64, most: usize, more: bool) -> (Vec<Vec<Part>>, bool) {
    let here = |p: &Part| Part {
        color: style::of_dark(&p.color),
        ..p.clone()
    };
    let parts: Vec<_> = parts.iter().map(here).collect();
    let mut lines = style::wrap_parts(&parts, SIZE, room);
    if lines.len() <= most {
        return (lines, false);
    }
    lines.truncate(most);
    let Some(last) = lines.last_mut() else {
        return (lines, true);
    };
    if !more {
        if let Some(part) = last.last_mut() {
            part.text.push('…');
        }
        return (lines, true);
    }
    let end = [plain("… "), Part::new("more", style::gold())];
    let width = |parts: &[Part]| -> f64 {
        let widths = parts.iter().map(|p| style::letters_width(&p.text, SIZE));
        widths.sum::<f64>() * 1.06
    };
    // Whole words go until the end has room.
    while width(last) + width(&end) > room {
        let Some(part) = last.last_mut() else { break };
        let kept = part.text.trim_end().rfind(' ').map_or(0, |i| i + 1);
        part.text.truncate(kept);
        if kept == 0 {
            last.pop();
        }
    }
    last.extend(end);
    (lines, true)
}

/// One thing in the column, from its top.
struct Row<'a> {
    y: f64,
    h: f64,
    /// Counted from the newest; `None` for a turn's heading.
    entry: Option<(usize, &'a Entry)>,
    lines: Vec<Vec<Part>>,
    cut: bool,
    turn: &'a str,
}

impl Client {
    pub(in crate::client) fn list_shown(&self) -> bool {
        if self.city_open || self.alone() {
            return false;
        }
        match self.watch.as_ref().filter(|_| self.watching()) {
            Some(w) => w.told == Told::List,
            None => self.own_list(),
        }
    }

    /// Where the list is: in the column beside the map, or over a film's right edge.
    pub(in crate::client) fn list_rect(&self) -> Option<(f64, f64, f64, f64)> {
        if !self.list_shown() {
            return None;
        }
        if self.filming() {
            let civs = self.watch.as_ref().is_some_and(|w| w.list);
            let top = if civs { 42. } else { 8. };
            return Some((self.stage_w - WIDE - 8., top, WIDE, 768. - 8. - top));
        }
        let (x, w) = self.side()?;
        if !self.watching() {
            // The bar that goes through it is at its right.
            let (x, y, w, h) = self.panel_parts()?.list?;
            return Some((x, y + 4., w - 14., h - 6.));
        }
        let (_, my, _, mh) = self.map_rect();
        let top = self.beside_the_map_top();
        // The way to all messages is below it on a wide stage.
        let foot = if self.side_x().is_some() { 38. } else { 6. };
        Some((x, top, w, my + mh - foot - top))
    }

    #[cfg(test)]
    pub(in crate::client) fn list_rect_for_tests(&self) -> Option<(f64, f64, f64, f64)> {
        self.list_rect()
    }

    /// What is seen of the list, from the lowest up.
    fn list_rows(&self) -> Vec<Row<'_>> {
        let Some((_, top, wide, high)) = self.list_rect() else {
            return Vec::new();
        };
        let list = &self.chronicle;
        let mut rows = Vec::new();
        // Under it stands how much is newer.
        let counts = list.back > 0 && self.watching();
        let mut y = top + high - if counts { LINE + 4. } else { 2. };
        let shown = list.entries.iter().rev().enumerate().skip(list.back);
        for (n, entry) in shown {
            let more = entry.item.whole.is_some() && !self.watching();
            let wide = wide - self.list_indent() - 8.;
            let (mut lines, mut cut) = entry_lines(&entry.item.parts, wide, MOST_LINES, more);
            let mut h = LINE * lines.len() as f64 + GAP;
            let earlier = list.entries.len().checked_sub(n + 2);
            let first = earlier.is_none_or(|i| list.entries[i].turn != entry.turn);
            // A turn's first entry is not without its heading.
            let mut head = if first { HEADING } else { 0. };
            // The newest is there in any case: first its heading goes, then its last lines, and a click opens it.
            if rows.is_empty() && y - h - head < top {
                if y - head - LINE - GAP < top {
                    head = 0.;
                }
                let room = ((y - head - GAP - top) / LINE).max(1.) as usize;
                let own = !self.watching();
                (lines, cut) = entry_lines(&entry.item.parts, wide, room.min(MOST_LINES), own);
                h = LINE * lines.len() as f64 + GAP;
            } else if y - h - head < top {
                // Where the room ends inside a turn, its heading stands at the top all the same.
                if let Some(Row { turn, .. }) = rows.last().filter(|r: &&Row| r.entry.is_some()) {
                    let turn = *turn;
                    while y - HEADING < top && rows.len() > 1 {
                        let Some(row) = rows.pop() else { break };
                        y = row.y + row.h;
                    }
                    let still = |r: &Row| r.entry.is_some() && r.turn == turn;
                    if y - HEADING >= top && rows.last().is_some_and(still) {
                        rows.push(Row {
                            y: y - HEADING,
                            h: HEADING,
                            entry: None,
                            lines: Vec::new(),
                            cut: false,
                            turn,
                        });
                    }
                }
                return rows;
            }
            cut |= !entry.item.each.is_empty();
            y -= h;
            rows.push(Row {
                y,
                h,
                entry: Some((n, entry)),
                lines,
                cut,
                turn: &entry.turn,
            });
            if head > 0. {
                y -= HEADING;
                rows.push(Row {
                    y,
                    h: HEADING,
                    entry: None,
                    lines: Vec::new(),
                    cut: false,
                    turn: &entry.turn,
                });
            }
        }
        rows
    }

    pub(in crate::client) fn list_draw(&self, draws: &mut Vec<Draw>) {
        let Some((x, top, wide, high)) = self.list_rect() else {
            return;
        };
        let rows = self.list_rows();
        let list = &self.chronicle;
        if self.filming() {
            if let Some(from) = rows.last().map(|r| r.y) {
                let ground = style::fixed::LIST_GLASS;
                draws.push(rect(x, from - 2., wide, top + high - from + 2., ground));
            }
        } else if rows.is_empty() {
            let words = "Nothing has happened yet.";
            draws.push(text(x + 10., top + 6., words, SIZE, style::text_dim()));
        }
        for row in &rows {
            let Some((n, entry)) = row.entry else {
                let (y, line) = (row.y + 3., row.y + HEADING / 2.);
                let long = style::letters_width(row.turn, SIZE) * 1.06;
                draws.push(text(x + 8., y, row.turn, SIZE, style::gold()));
                let from = x + 16. + long;
                draws.push(rect(
                    from,
                    line,
                    x + wide - 8. - from,
                    1.,
                    style::gold_dim(),
                ));
                continue;
            };
            if list.looked.is_some_and(|l| l.0 == n) {
                let h = row.h - GAP + 4.;
                draws.push(rect(x + 3., row.y - 1., wide - 6., h, style::quiet_key()));
            }
            if self.watching() {
                sign_draw(draws, x + 7., row.y, &entry.item);
            } else {
                // Whose it is, and no more.
                let ground = entry.item.civ.map_or(style::fixed::SIGN_LINE, color);
                draws.push(rect(x + 8., row.y + 1., 3., row.h - GAP, ground));
            }
            let indent = self.list_indent();
            for (i, line) in row.lines.iter().enumerate() {
                draws.push(Draw::Words {
                    x: x + indent,
                    y: row.y + LINE * i as f64,
                    w: wide - indent - 4.,
                    size: SIZE,
                    edge: self.watching() && !style::now().light,
                    parts: line.clone(),
                });
            }
        }
        if list.back > 0 && self.watching() {
            let words = format!("▼ {} newer", list.back);
            let y = top + high - LINE - 2.;
            draws.push(rect(x + 3., y, wide - 6., LINE, style::quiet_key()));
            draws.push(text(x + INDENT, y + 1., &words, SIZE, style::text_bright()));
        }
    }

    /// The texts of a scenario's opening, if one of them is cut.
    pub(in crate::client) fn cut_opening(&self) -> Option<(String, Vec<String>)> {
        let room = self.list_rect()?.2 - self.list_indent() - 8.;
        let texts = || (self.chronicle.entries.iter()).filter(|e| e.item.author_s());
        let cut = |e: &Entry| entry_lines(&e.item.parts, room, MOST_LINES, true).1;
        let first = texts().find(|e| cut(e))?;
        let whole = texts().filter_map(|e| e.item.whole.clone());
        Some((first.turn.clone(), whole.collect()))
    }

    fn list_indent(&self) -> f64 {
        if self.watching() {
            INDENT
        } else {
            18.
        }
    }

    /// How many entries are in sight, how many are newer, and how many there are.
    pub(in crate::client) fn list_share(&self) -> Option<(usize, usize, usize)> {
        self.list_rect()?;
        let shown = self
            .list_rows()
            .iter()
            .filter(|r| r.entry.is_some())
            .count();
        Some((
            shown.max(1),
            self.chronicle.back,
            self.chronicle.entries.len(),
        ))
    }

    fn on_list(&self, x: f64, y: f64) -> bool {
        self.list_rect()
            .is_some_and(|(lx, ly, w, h)| (lx..lx + w).contains(&x) && (ly..ly + h).contains(&y))
    }

    /// A click on an entry takes the camera to its place, and the game waits. True where the list took the click.
    pub(in crate::client) fn list_click(&mut self, x: f64, y: f64) -> bool {
        if self.modal.is_some() || !self.on_list(x, y) {
            return false;
        }
        let hit = self.list_rows().into_iter().find_map(|r| {
            let (n, entry) = r.entry.filter(|_| (r.y..r.y + r.h).contains(&y))?;
            // One that has lost its lines for want of room has no other text than its own.
            let own = || {
                let words = entry.item.parts.iter().map(|p| p.text.as_str()).collect();
                (!self.watching()).then(|| (entry.turn.clone(), vec![words], 0))
            };
            let whole = r.cut.then(|| self.chronicle.texts_with(n).or_else(own));
            let whole = whole.flatten();
            Some((n, entry.item.at, whole))
        });
        let Some((n, at, whole)) = hit else {
            // The line that counts what is newer.
            let counts = self.chronicle.back > 0 && self.watching();
            if counts && self.list_rect().is_some_and(|r| y >= r.1 + r.3 - LINE) {
                self.scroll_list(isize::MIN);
                return true;
            }
            // A film's ground has no list where nothing stands.
            return !self.filming();
        };
        if let Some(at) = at {
            self.chronicle.looked = Some((n, at));
        }
        let Some(w) = self.watch.as_mut() else {
            self.open_entry(at, whole);
            return true;
        };
        w.paused = true;
        self.status = "Paused. Space plays on.".into();
        if let Some(at) = at {
            self.show_place(at);
        }
        true
    }

    /// The wheel over the list; true where it was over it.
    pub(in crate::client) fn list_wheel(&mut self, x: f64, y: f64, delta: i32) -> bool {
        let over = self.modal.is_none() && self.on_list(x, y);
        if over {
            self.scroll_list(if delta < 0 { 1 } else { -1 } * NOTCH as isize);
        }
        over
    }

    pub(in crate::client) fn scroll_list(&mut self, by: isize) {
        self.chronicle.scroll(by);
    }
}

/// A small sign for the kind of thing, on the colour of the civ it is about.
fn sign_draw(draws: &mut Vec<Draw>, x: f64, y: f64, item: &Item) {
    let ground = item.civ.map_or(style::fixed::SIGN[0], color);
    let ink = item.civ.map_or(style::fixed::SIGN[1], super::draw::ink);
    draws.push(rect(x - 1., y - 1., 19., 19., style::fixed::SIGN[2]));
    draws.push(rect(x, y, 17., 17., ground));
    // In squares, not lines: a line has gaps where the desktop client enlarges it.
    let mut line = |x1: f64, y1: f64, x2: f64, y2: f64| {
        let n = (x2 - x1).abs().max((y2 - y1).abs()).max(1.);
        if x1 == x2 || y1 == y2 {
            let (w, h) = ((x2 - x1).abs() + 2., (y2 - y1).abs() + 2.);
            draws.push(rect(x + x1.min(x2) - 1., y + y1.min(y2) - 1., w, h, ink));
            return;
        }
        for i in 0..=n as i32 {
            let t = f64::from(i) / n;
            let (dx, dy) = ((x2 - x1) * t, (y2 - y1) * t);
            draws.push(rect(x + x1 + dx - 1., y + y1 + dy - 1., 2., 2., ink));
        }
    };
    match item.sign {
        // Crossed swords.
        Sign::Fight => {
            line(3., 3., 14., 14.);
            line(14., 3., 3., 14.);
            line(2., 10., 6., 14.);
            line(15., 10., 11., 14.);
        }
        // A flag on its pole.
        Sign::Taken => {
            line(5., 2., 5., 15.);
            for i in 0..3 {
                line(5., 4. + 2. * f64::from(i), 13., 4. + 2. * f64::from(i));
            }
        }
        // A cross over a house.
        Sign::Destroyed => {
            line(3., 14., 14., 14.);
            line(4., 3., 13., 12.);
            line(13., 3., 4., 12.);
        }
        // An arrow.
        Sign::March => {
            line(2., 8., 14., 8.);
            line(14., 8., 9., 3.);
            line(14., 8., 9., 13.);
        }
        // A leaf with writing.
        Sign::Event => {
            for i in 0..3 {
                let to = if i == 2 { 10. } else { 14. };
                line(4., 4. + 4.5 * f64::from(i), to, 4. + 4.5 * f64::from(i));
            }
        }
        // An exclamation mark.
        Sign::War => {
            line(8., 3., 9., 3.);
            line(8., 3., 8., 10.);
            line(9., 3., 9., 10.);
            line(8., 14., 9., 14.);
        }
        // Two rings joined, as squares.
        Sign::Treaty => {
            for (l, t) in [(2., 3.), (7., 6.)] {
                line(l, t, l + 7., t);
                line(l + 7., t, l + 7., t + 7.);
                line(l + 7., t + 7., l, t + 7.);
                line(l, t + 7., l, t);
            }
        }
        // A house.
        Sign::Built => {
            line(3., 14., 14., 14.);
            line(4., 8., 4., 14.);
            line(13., 8., 13., 14.);
            line(3., 8., 8., 3.);
            line(9., 3., 14., 8.);
        }
        Sign::Sum => {
            line(4., 5., 13., 5.);
            line(4., 10., 13., 10.);
        }
    }
}
