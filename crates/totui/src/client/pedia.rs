//! Civilopedia reference lookup (#201/#202), shared by both adapters.
//!
//! Names and figures come from the Rules in force ([`facts`](super::facts)), the text from the selected
//! profile's own `Describe.txt` (scenario folders ship their own), decoded by `tot_kit::Pedia`; nothing
//! is rewritten or invented, and no text is stored in the repository. The open demo has no such file and
//! shows the figures alone. Reading never touches game state.
//!
//! The original's pages have the thing's picture, links to the others, and a tiled stone behind them (`0x4ce789`, *static*).
//! Ours lie in the window of the reports, before a dark picture of the same file as theirs, which is our choice.
use super::facts::{same_name, Bit, Fact, ADVANCE, GROUND, IMPROVEMENT, UNIT, WONDER};
use super::ledger::{self, say, LEFT, WIDE as WINDOW_WIDE};
use super::style;
use super::*;

pub(super) const SECTIONS: [(&str, &str); 7] = [
    ("ADVANCE", "Advances"),
    ("IMPROVEMENT", "Improvements"),
    ("WONDER", "Wonders"),
    ("UNIT", "Units"),
    ("GOVERNMENT", "Governments"),
    ("TERRAIN_AND_RESOURCE", "Terrain"),
    ("CONCEPT", "Concepts"),
];
/// The same in the menu: `Menu.txt`, `@PEDIA`.
pub(super) const MENU: [&str; 7] = [
    "Civilization &Advances",
    "City &Improvements",
    "&Wonders of the World",
    "Military &Units",
    "&Governments",
    "&Terrain Types",
    "Game &Concepts",
];
/// The list: so many columns of so many rows.
const COLUMNS: usize = 3;
const ROWS: usize = 14;
const LIST_ROWS: usize = COLUMNS * ROWS;
const LIST_Y: f64 = 192.;
const ROW_H: f64 = 30.;
/// So wide may a picture be in the list.
const PICTURE_ROOM: f64 = 52.;
const COLUMN_W: f64 = (WINDOW_WIDE - 16.) / COLUMNS as f64;
/// A page: the picture at the left, the words beside it.
const PAGE_Y: f64 = 192.;
const PAGE_END: f64 = 622.;
const PICTURE: (f64, f64) = (148., 148.);
const LINE_H: f64 = 20.;
/// A line with pictures of things is higher.
const HIGH_H: f64 = 26.;
const TAB_Y: f64 = 154.;
const TAB_W: f64 = WINDOW_WIDE / 7.;
const HINT_Y: f64 = 632.;
const SOURCE_Y: f64 = 650.;
const SIZE: u32 = style::TYPE_BODY;

/// Something on a line of a page, `x` from its left end.
struct Placed {
    x: f64,
    w: f64,
    text: String,
    /// The comma or full stop right behind the name of a thing.
    tail: String,
    /// A thing with a page of its own, and its picture.
    link: Option<(usize, usize)>,
    picture: Option<(String, f64, f64)>,
}

/// One line of a page.
type Line = Vec<Placed>;

fn height(line: &Line) -> f64 {
    match line.iter().any(|p| p.picture.is_some()) {
        true => HIGH_H,
        false => LINE_H,
    }
}

#[derive(Clone)]
pub(super) struct PediaOrigin {
    /// None is the map.
    pub(super) modal: Option<Modal>,
    choice: Option<i32>,
    page: usize,
    focus_button: usize,
}

/// Greedy word wrap at `width` characters; long words are kept whole.
pub(super) fn wrap(text: &str, width: usize) -> Vec<String> {
    let mut lines = Vec::new();
    let mut line = String::new();
    for word in text.split_whitespace() {
        if !line.is_empty() && line.chars().count() + 1 + word.chars().count() > width {
            lines.push(std::mem::take(&mut line));
        }
        if !line.is_empty() {
            line.push(' ');
        }
        line.push_str(word);
    }
    if !line.is_empty() {
        lines.push(line);
    }
    lines
}

/// A line of a category's list: the Rules' number of the thing where they have it, and its description's.
struct Row {
    id: Option<usize>,
    entry: Option<usize>,
    title: String,
}

fn section_name(index: usize) -> &'static str {
    SECTIONS[index].0
}

impl Client {
    fn pedia(&self) -> Option<&tot_kit::Pedia> {
        self.loaded.as_ref()?.resources.pedia.as_ref()
    }

    /// The things of a category by the Rules' names; governments and concepts by those of the text.
    fn pedia_rows(&self, section: usize) -> Vec<Row> {
        let texts = self.pedia().and_then(|p| p.section(section_name(section)));
        let Some(things) = self.rules_entries(section_name(section)) else {
            let titles = texts.into_iter().flat_map(|s| s.titles()).enumerate();
            let row = |(n, title): (usize, &str)| Row {
                id: None,
                entry: Some(n),
                title: title.into(),
            };
            return titles.map(row).collect();
        };
        let l = self.loaded.as_ref();
        // The ordinary game's words are not said of what a scenario renamed.
        let own = l.is_some_and(|l| {
            // The root's and `Original`'s are the ordinary game's.
            let source = l.resources.describe_source().unwrap_or_default();
            l.scenario_snapshot.is_none()
                || source.contains('/') && !source.starts_with("Original/")
        });
        let first = usize::from(section_name(section) == "WONDER") * 40;
        let row = |(id, title): (usize, String)| {
            let entry = texts.and_then(|s| {
                let n = s.description_number(id - first)?;
                (own || same_name(&s.entries[n].title, &title)).then_some(n)
            });
            Row {
                id: Some(id),
                entry,
                title,
            }
        };
        things.into_iter().map(row).collect()
    }

    /// The same in the order chosen: by the alphabet, numbers by their size, or as the Rules have them.
    fn pedia_ordered(&self, section: usize) -> Vec<Row> {
        let mut rows = self.pedia_rows(section);
        if !self.pedia_by_rules {
            rows.sort_by_cached_key(|r| alphabet(&r.title));
        }
        rows
    }

    /// Indices into `SECTIONS` that exist and have entries in this profile.
    fn pedia_present(&self) -> Vec<usize> {
        if self.loaded.is_none() {
            return Vec::new();
        }
        (0..SECTIONS.len())
            .filter(|&i| self.pedia_entries(i) > 0)
            .collect()
    }

    /// Enter reads/goes back unless a category tab was focused with Tab.
    fn focus_pedia_accept(&mut self) {
        self.focus_button = self.buttons().len().saturating_sub(2);
    }

    /// Whether a part has anything in it, or why not.
    pub(super) fn pedia_has(&self, section: usize) -> Result<(), &'static str> {
        match self.pedia_present().contains(&section) {
            true => Ok(()),
            false if self.loaded.is_none() => Err("Start a game first."),
            false => Err("These pages are the installation's."),
        }
    }

    pub(super) fn open_pedia(&mut self, section: usize) -> Result<(), String> {
        self.pedia_has(section)?;
        self.read_pedia_words();
        self.open(Modal::Pedia {
            section,
            selected: 0,
            reading: false,
            scroll: 0,
            back: None,
        });
        self.focus_pedia_accept();
        self.status =
            "Civilopedia: Left/Right choose a category, Up/Down select, Enter reads, O orders, Esc closes."
                .into();
        Ok(())
    }

    /// Open straight into the description of rules entry `id`; Esc returns to `back`.
    fn open_pedia_for(
        &mut self,
        section: &str,
        id: usize,
        back: PediaOrigin,
    ) -> Result<(), String> {
        let index = SECTIONS
            .iter()
            .position(|(n, _)| *n == section)
            .ok_or("Unknown Civilopedia category")?;
        let entry = (self.pedia_ordered(index).iter())
            .position(|r| r.id == Some(id))
            .ok_or("The Civilopedia has nothing on this")?;
        self.read_pedia_words();
        self.open(Modal::Pedia {
            section: index,
            selected: entry,
            reading: true,
            scroll: 0,
            back: Some(Box::new(back)),
        });
        self.focus_pedia_accept();
        Ok(())
    }

    /// Research prompt help: describe the highlighted advance; Esc returns to the choice.
    pub(super) fn pedia_for_research_choice(&mut self) -> Result<(), String> {
        let advance = self.choice.ok_or("Select a research topic first")?;
        if self.modal.is_none() {
            return Err("Open the research chooser first".into());
        }
        self.pedia_for_advance(advance as usize)
    }

    /// The page of an advance; closing it goes back to what is open now.
    pub(super) fn pedia_for_advance(&mut self, advance: usize) -> Result<(), String> {
        self.pedia_from_here("ADVANCE", advance)
    }

    /// The page of a thing of any category, by its number in the Rules.
    pub(super) fn pedia_from_here(&mut self, section: &str, id: usize) -> Result<(), String> {
        let back = PediaOrigin {
            modal: self.modal.clone(),
            choice: self.choice,
            page: self.page,
            focus_button: self.focus_button,
        };
        self.open_pedia_for(section, id, back)
    }

    fn pedia_entries(&self, section: usize) -> usize {
        self.pedia_rows(section).len()
    }

    /// The picture of a thing, and its size on its sheet.
    fn pedia_picture(&self, section: usize, id: usize) -> Option<(String, f64, f64)> {
        let (sprite, w, h) = match section_name(section) {
            UNIT => (format!("unit-{id}"), 64., 64.),
            IMPROVEMENT | WONDER => (format!("improvement-{id}"), 36., 20.),
            GROUND => (format!("terrain-{id}-0"), 64., 32.),
            ADVANCE => {
                let rules = self.loaded.as_ref()?.session.rules_in_force();
                let tech = rules.tech_defs();
                let tech = tech.get(id)?;
                let sprite = format!("advance-{}-{}", tech.category?, tech.epoch?);
                (sprite, 36., 20.)
            }
            _ => return None,
        };
        if !self.has_picture(&sprite) {
            return None;
        }
        // The woods and hills of a ground stand on it, as on the map.
        let above = format!("overlay-{id}-0");
        let above = (section_name(section) == GROUND && self.fits_a_tile(&above)).then_some(above);
        let sprite = above.map_or(sprite.clone(), |above| format!("{sprite}+{above}"));
        Some((sprite, w, h))
    }

    fn fits_a_tile(&self, name: &str) -> bool {
        let sprite = self.atlas().and_then(|a| a.sprites.get(name));
        sprite.is_some_and(|s| (s.w, s.h) == (64, 32))
    }

    /// The part of its cell that a picture fills: its corner and its size.
    fn drawn_part(&self, name: &str) -> Option<(f64, f64, f64, f64)> {
        let s = self.atlas()?.sprites.get(name)?;
        let seen = |i: &usize| s.rgba.get(i * 4 + 3).is_some_and(|&a| a > 0);
        let (wide, all) = (s.w as usize, (s.w * s.h) as usize);
        let mut bounds: Option<(usize, usize, usize, usize)> = None;
        for i in (0..all).filter(seen) {
            let (x, y) = (i % wide, i / wide);
            let b = bounds.get_or_insert((x, y, x, y));
            *b = (b.0.min(x), b.1.min(y), b.2.max(x), b.3.max(y));
        }
        let (x, y, right, low) = bounds?;
        let long = |from: usize, to: usize| (to + 1 - from) as f64;
        Some((x as f64, y as f64, long(x, right), long(y, low)))
    }

    /// How wide the words of a page may be.
    fn page_room(&self, section: usize, row: &Row) -> f64 {
        match row.id.and_then(|id| self.pedia_picture(section, id)) {
            Some(_) => WINDOW_WIDE - PICTURE.0 - 44.,
            None => WINDOW_WIDE - 24.,
        }
    }

    /// The things of each category that have a page.
    fn pages_there_are(&self) -> [std::collections::BTreeSet<usize>; 7] {
        std::array::from_fn(|section| {
            let rows = self.pedia_rows(section).into_iter();
            rows.filter_map(|r| r.id).collect()
        })
    }

    /// The page of an entry, broken into lines.
    fn pedia_lines(&self, section: usize, row: usize) -> Vec<Line> {
        let rows = self.pedia_ordered(section);
        let Some(row) = rows.get(row) else {
            return Vec::new();
        };
        let room = self.page_room(section, row);
        let there = self.pages_there_are();
        let facts = (row.id).map(|id| self.page_facts(section_name(section), id));
        let mut lines: Vec<Line> = Vec::new();
        for fact in facts.unwrap_or_default() {
            lines.extend(self.lay(&fact, room, &there));
        }
        let texts = self.pedia().and_then(|p| p.section(section_name(section)));
        let text = row.entry.and_then(|n| texts?.entries.get(n));
        for paragraph in text.iter().flat_map(|e| &e.paragraphs) {
            if !lines.is_empty() {
                lines.push(Line::new());
            }
            let words = vec![Bit::Words(paragraph.clone())];
            lines.extend(self.lay(&words, room, &there));
        }
        lines
    }

    /// Breaks a line into those that fit. The name of a thing stays whole with its picture.
    fn lay(
        &self,
        fact: &Fact,
        room: f64,
        there: &[std::collections::BTreeSet<usize>; 7],
    ) -> Vec<Line> {
        let wide = |s: &str| ledger::width(s, SIZE);
        let space = wide(" ");
        // Each with whether a space stands before it.
        let mut pieces: Vec<(bool, Placed)> = Vec::new();
        for bit in fact {
            let plain = |text: &str| Placed {
                x: 0.,
                w: wide(text),
                text: text.into(),
                tail: String::new(),
                link: None,
                picture: None,
            };
            match bit {
                Bit::Thing(section, id, name) => {
                    let index = SECTIONS.iter().position(|s| s.0 == *section);
                    let index = index.filter(|&i| there[i].contains(id));
                    let mut one = plain(name);
                    one.link = index.map(|i| (i, *id));
                    if let Some((sprite, w, h)) = index.and_then(|i| self.pedia_picture(i, *id)) {
                        // As high as the line.
                        let small = (22. / h).min(1.);
                        one.picture = Some((sprite, (w * small).round(), (h * small).round()));
                        one.w += (w * small).round() + 4.;
                    }
                    pieces.push((false, one));
                }
                Bit::Words(words) => {
                    let mut first = true;
                    for word in words.split(' ') {
                        if !word.is_empty() {
                            pieces.push((!first, plain(word)));
                        } else if !first {
                            // The words end in a space: what follows stands apart.
                            pieces.push((true, plain("")));
                        }
                        first = false;
                    }
                }
            }
        }
        let mut lines = vec![Line::new()];
        let (mut x, mut apart) = (0., false);
        for (before, mut piece) in pieces {
            apart |= before;
            if piece.text.is_empty() {
                continue;
            }
            let line = lines.last_mut().expect("one there is");
            let bare = piece.link.is_none() && piece.picture.is_none();
            if let Some(name) = line
                .last_mut()
                .filter(|l| bare && !apart && l.link.is_some())
            {
                name.tail.push_str(&piece.text);
                x += piece.w;
                continue;
            }
            let gap = if apart && !line.is_empty() { space } else { 0. };
            // Only at a space, or before a thing, may a line end.
            if x + gap + piece.w > room && !line.is_empty() && (apart || piece.link.is_some()) {
                lines.push(Line::new());
                x = 0.;
            } else {
                x += gap;
            }
            let line = lines.last_mut().expect("one there is");
            // Words beside each other are one text.
            if let Some(last) = line
                .last_mut()
                .filter(|l| l.link.is_none() && l.picture.is_none())
            {
                if piece.link.is_none() && piece.picture.is_none() {
                    if gap > 0. && x > 0. {
                        last.text.push(' ');
                    }
                    last.text.push_str(&piece.text);
                    last.w = wide(&last.text);
                    x = last.x + last.w;
                    apart = false;
                    continue;
                }
            }
            piece.x = x;
            x += piece.w;
            line.push(piece);
            apart = false;
        }
        lines.retain(|l| !l.is_empty());
        lines
    }

    /// Of a page's lines from `scroll` on, those that fit, each with its top.
    fn lines_shown(lines: &[Line], scroll: usize) -> Vec<(f64, &Line)> {
        let mut y = PAGE_Y + 30.;
        let mut out = Vec::new();
        for line in lines.iter().skip(scroll) {
            let h = height(line);
            if y + h > PAGE_END {
                break;
            }
            out.push((y, line));
            y += h;
        }
        out
    }

    /// The last line with which a page may begin.
    fn last_scroll(lines: &[Line]) -> usize {
        let fits = |&from: &usize| Self::lines_shown(lines, from).len() == lines.len() - from;
        (0..lines.len()).find(fits).unwrap_or(0)
    }

    /// The page of a thing that another page names. Enter or Esc comes back to that one.
    pub(super) fn pedia_link(&mut self, section: usize, id: usize) -> Result<(), String> {
        let name = SECTIONS
            .get(section)
            .ok_or("Unknown Civilopedia category")?
            .0;
        self.pedia_from_here(name, id)
    }

    /// By the alphabet, or as in the Rules; the entry in hand stays.
    pub(super) fn pedia_order(&mut self) {
        let Some(Modal::Pedia {
            section, selected, ..
        }) = self.modal.clone()
        else {
            return;
        };
        let which = |rows: &[Row], n: usize| rows.get(n).map(|r| (r.id, r.entry, r.title.clone()));
        let was = which(&self.pedia_ordered(section), selected);
        self.pedia_by_rules = !self.pedia_by_rules;
        let rows = self.pedia_ordered(section);
        let now = (0..rows.len()).find(|&n| which(&rows, n) == was);
        if let Some(Modal::Pedia { selected, .. }) = &mut self.modal {
            *selected = now.unwrap_or(0);
        }
        self.focus_pedia_accept();
        self.status = match self.pedia_by_rules {
            true => "Civilopedia: as the Rules have them.",
            false => "Civilopedia: in alphabetical order.",
        }
        .into();
    }

    pub(super) fn pedia_section(&mut self, section: usize) {
        if let Some(Modal::Pedia { back, .. }) = &self.modal {
            let back = back.clone();
            if self.pedia_entries(section) > 0 {
                self.modal = Some(Modal::Pedia {
                    section,
                    selected: 0,
                    reading: false,
                    scroll: 0,
                    back,
                });
                self.focus_pedia_accept();
            }
        }
    }

    /// A click on an entry of the list opens its page.
    pub(super) fn pedia_click(&mut self, x: f64, y: f64) {
        let Some(Modal::Pedia {
            section,
            selected,
            reading: false,
            ..
        }) = self.modal.clone()
        else {
            return;
        };
        let (dx, dy) = ((x - LEFT - 8.) / COLUMN_W, (y - LIST_Y) / ROW_H);
        if !(0. ..COLUMNS as f64).contains(&dx) || !(0. ..ROWS as f64).contains(&dy) {
            return;
        }
        let index = selected / LIST_ROWS * LIST_ROWS + dx as usize * ROWS + dy as usize;
        if index < self.pedia_entries(section) {
            if let Some(Modal::Pedia {
                selected, reading, ..
            }) = &mut self.modal
            {
                (*selected, *reading) = (index, true);
            }
            self.focus_pedia_accept();
        }
    }

    pub(super) fn pedia_key(&mut self, key: &str) -> Option<Result<(), String>> {
        let Some(Modal::Pedia {
            section,
            selected,
            reading,
            scroll,
            ..
        }) = self.modal.clone()
        else {
            return None;
        };
        let present = self.pedia_present();
        let total = self.pedia_entries(section);
        let (last, page) = if reading {
            let lines = self.pedia_lines(section, selected);
            let shown = Self::lines_shown(&lines, scroll).len();
            (Self::last_scroll(&lines), shown.saturating_sub(1).max(1))
        } else {
            (0, LIST_ROWS)
        };
        let step = |n: usize, delta: isize, max: usize| {
            (n as isize + delta).clamp(0, max.saturating_sub(1) as isize) as usize
        };
        match key {
            "ArrowUp" | "ArrowDown" | "PageUp" | "PageDown" => {
                let delta: isize = match key {
                    "ArrowUp" => -1,
                    "ArrowDown" => 1,
                    "PageUp" => -(page as isize),
                    _ => page as isize,
                };
                if let Some(Modal::Pedia {
                    selected, scroll, ..
                }) = &mut self.modal
                {
                    if reading {
                        *scroll = step(*scroll, delta, last + 1);
                    } else {
                        *selected = step(*selected, delta, total);
                    }
                }
                self.focus_pedia_accept();
            }
            "ArrowLeft" | "ArrowRight" if !reading => {
                let at = present.iter().position(|&i| i == section).unwrap_or(0);
                let next = if key == "ArrowRight" {
                    (at + 1) % present.len().max(1)
                } else {
                    (at + present.len().max(1) - 1) % present.len().max(1)
                };
                if let Some(&target) = present.get(next) {
                    self.pedia_section(target);
                }
            }
            // The page before and the next, in the order of the list.
            "ArrowLeft" | "ArrowRight" => {
                let delta = if key == "ArrowRight" { 1 } else { -1 };
                if let Some(Modal::Pedia {
                    selected, scroll, ..
                }) = &mut self.modal
                {
                    (*selected, *scroll) = (step(*selected, delta, total), 0);
                }
                self.focus_pedia_accept();
            }
            "o" if !reading => self.pedia_order(),
            _ => return None,
        }
        Some(Ok(()))
    }

    /// Enter / Accept: read the selected entry, or go back to the list.
    pub(super) fn pedia_accept(&mut self) -> Result<(), String> {
        if matches!(
            self.modal,
            Some(Modal::Pedia {
                reading: true,
                back: Some(_),
                ..
            })
        ) {
            self.pedia_cancel();
            return Ok(());
        }
        if let Some(Modal::Pedia {
            reading, scroll, ..
        }) = &mut self.modal
        {
            *reading = !*reading;
            *scroll = 0;
        }
        self.focus_pedia_accept();
        Ok(())
    }

    /// Esc: leave reading, then return to the originating dialog or close.
    pub(super) fn pedia_cancel(&mut self) -> bool {
        let Some(Modal::Pedia { reading, back, .. }) = self.modal.clone() else {
            return false;
        };
        if let Some(origin) = back {
            let Some(modal) = origin.modal else {
                self.modal = None;
                return true;
            };
            self.open(modal);
            self.choice = origin.choice;
            self.page = origin.page;
            self.focus_button = origin.focus_button;
            return true;
        }
        if reading {
            if let Some(Modal::Pedia {
                reading, scroll, ..
            }) = &mut self.modal
            {
                *reading = false;
                *scroll = 0;
            }
            self.focus_pedia_accept();
            return true;
        }
        false
    }

    /// The things that the page names, the categories, and the order of the list.
    pub(super) fn pedia_buttons(&self) -> Vec<Button> {
        let Some(Modal::Pedia {
            section,
            selected,
            reading,
            scroll,
            ..
        }) = &self.modal
        else {
            return Vec::new();
        };
        let mut b = Vec::new();
        if *reading {
            let lines = self.pedia_lines(*section, *selected);
            let left = self.words_left(*section, *selected);
            for (y, line) in Self::lines_shown(&lines, *scroll) {
                for (p, (to, id)) in line.iter().filter_map(|p| Some((p, p.link?))) {
                    b.push(Button {
                        x: left + p.x - 2.,
                        y,
                        w: p.w + 4.,
                        h: height(line) - 1.,
                        label: p.text.clone(),
                        action: Action::PediaLink(to, id),
                    });
                }
            }
        }
        for (slot, i) in self.pedia_present().into_iter().enumerate() {
            b.push(Button {
                x: LEFT + slot as f64 * TAB_W,
                y: TAB_Y,
                w: TAB_W - 4.,
                h: 26.,
                label: SECTIONS[i].1.into(),
                action: Action::PediaSection(i),
            });
        }
        if !*reading {
            b.push(Button {
                x: LEFT + WINDOW_WIDE - 240.,
                y: 118.,
                w: 240.,
                h: 28.,
                label: match self.pedia_by_rules {
                    true => "In alphabetical order [O]".into(),
                    false => "As the Rules have them [O]".into(),
                },
                action: Action::PediaOrder,
            });
        }
        b
    }

    fn words_left(&self, section: usize, selected: usize) -> f64 {
        let rows = self.pedia_ordered(section);
        let picture = rows.get(selected).and_then(|r| r.id);
        match picture.and_then(|id| self.pedia_picture(section, id)) {
            Some(_) => LEFT + PICTURE.0 + 32.,
            None => LEFT + 12.,
        }
    }

    pub(super) fn pedia_draws(&self, draws: &mut Vec<Draw>) {
        let Some(Modal::Pedia {
            section,
            selected,
            reading,
            scroll,
            ..
        }) = &self.modal
        else {
            return;
        };
        let number = crate::resources::backdrops::CIVILOPEDIA;
        let behind = |a: &atlas::Atlas| a.backdrops.contains_key(&number);
        if self.atlas().is_some_and(behind) {
            let (w, h) = ledger::PICTURE_SIZE;
            draws.push(Draw::Sprite {
                x: LEFT,
                y: ledger::PICTURE_Y,
                w,
                h,
                sprite: format!("{}{number}", atlas::BACKDROP),
            });
        }
        let rows = self.pedia_ordered(*section);
        // The open category is marked with an underline under its tab.
        if let Some(slot) = self.pedia_present().iter().position(|i| i == section) {
            let x = LEFT + slot as f64 * TAB_W;
            draws.push(rect(x, TAB_Y + 26., TAB_W - 4., 2., style::gold()));
        }
        let hint = match *reading {
            true => self.pedia_page_draws(draws, (*section, *selected, *scroll), &rows),
            false => self.pedia_list_draws(draws, *section, *selected, &rows),
        };
        let small = style::TYPE_SMALL;
        say(
            draws,
            (LEFT + 10., HINT_Y),
            &hint,
            small,
            style::text_dim(),
            WINDOW_WIDE - 20.,
        );
        let described = rows.get(*selected).is_some_and(|r| r.entry.is_some());
        let source = self.loaded.as_ref();
        let source = source.and_then(|l| l.resources.describe_source());
        if let Some(source) = source.filter(|_| described || !*reading) {
            let words = format!("Text from {source}");
            say(
                draws,
                (LEFT + 10., SOURCE_Y),
                &words,
                small,
                style::text_dim(),
                WINDOW_WIDE - 20.,
            );
        }
    }

    /// Three columns of names with their pictures.
    fn pedia_list_draws(
        &self,
        draws: &mut Vec<Draw>,
        section: usize,
        selected: usize,
        rows: &[Row],
    ) -> String {
        let page = selected / LIST_ROWS;
        for (i, row) in rows
            .iter()
            .enumerate()
            .skip(page * LIST_ROWS)
            .take(LIST_ROWS)
        {
            let at = i - page * LIST_ROWS;
            let (x, y) = (
                LEFT + 8. + (at / ROWS) as f64 * COLUMN_W,
                LIST_Y + (at % ROWS) as f64 * ROW_H,
            );
            if i == selected {
                draws.push(rect(x, y, COLUMN_W - 6., ROW_H - 2., style::select()));
                ledger::outline(draws, (x, y, COLUMN_W - 6., ROW_H - 2.), style::gold());
            }
            let mut dx = 8.;
            if let Some((sprite, w, h)) = row.id.and_then(|id| self.pedia_picture(section, id)) {
                // What is drawn fills the row; the empty rest of its cell may reach beyond.
                let drawn = self.drawn_part(&sprite).unwrap_or((0., 0., w, h));
                let high = ROW_H - 2.;
                let small = (high / drawn.3).min(PICTURE_ROOM / drawn.2).min(1.);
                let middle =
                    |at: f64, long: f64, room: f64| (room - long * small) / 2. - at * small;
                draws.push(Draw::Sprite {
                    x: x + 6. + middle(drawn.0, drawn.2, PICTURE_ROOM),
                    y: y + middle(drawn.1, drawn.3, high),
                    w: w * small,
                    h: h * small,
                    sprite,
                });
                dx = 64.;
            }
            let room = COLUMN_W - dx - 10.;
            let color = if i == selected {
                style::text_bright()
            } else {
                style::text()
            };
            say(draws, (x + dx, y + 6.), &row.title, SIZE, color, room);
        }
        format!(
            "{} entries · page {}/{} · Left/Right category · Enter reads",
            rows.len(),
            page + 1,
            rows.len().div_ceil(LIST_ROWS).max(1)
        )
    }

    /// The picture large at the left, the name, and the lines with their links.
    fn pedia_page_draws(
        &self,
        draws: &mut Vec<Draw>,
        (section, selected, scroll): (usize, usize, usize),
        rows: &[Row],
    ) -> String {
        let Some(row) = rows.get(selected) else {
            return String::new();
        };
        let left = self.words_left(section, selected);
        let picture = row.id.and_then(|id| self.pedia_picture(section, id));
        if let Some((sprite, w, h)) = picture {
            let place = (LEFT + 14., PAGE_Y + 4., PICTURE.0, PICTURE.1);
            draws.push(rect(
                place.0,
                place.1,
                place.2,
                place.3,
                style::shade_picture(),
            ));
            ledger::outline(draws, place, style::gold_dim());
            let large = ((PICTURE.0 - 12.) / w).min((PICTURE.1 - 12.) / h);
            // Whole pixels stay whole.
            let large = if large >= 1. { large.floor() } else { large };
            draws.push(Draw::Sprite {
                x: place.0 + ((PICTURE.0 - w * large) / 2.).round(),
                y: place.1 + ((PICTURE.1 - h * large) / 2.).round(),
                w: w * large,
                h: h * large,
                sprite,
            });
        }
        let room = LEFT + WINDOW_WIDE - left - 12.;
        say(
            draws,
            (left, PAGE_Y),
            &row.title,
            style::TYPE_TITLE,
            style::text_bright(),
            room,
        );
        let lines = self.pedia_lines(section, selected);
        let shown = Self::lines_shown(&lines, scroll);
        for (y, line) in &shown {
            let high = height(line);
            for p in *line {
                let mut x = left + p.x;
                if let Some((sprite, w, h)) = &p.picture {
                    draws.push(Draw::Sprite {
                        x,
                        y: (y + (high - h) / 2.).round(),
                        w: *w,
                        h: *h,
                        sprite: sprite.clone(),
                    });
                    x += w + 4.;
                }
                let color = if p.link.is_some() {
                    style::link_bright()
                } else {
                    style::text()
                };
                let top = (y + (high - f64::from(SIZE)) / 2. - 1.).round();
                if !p.tail.is_empty() {
                    // The clients measure it: what follows a name stands right behind it.
                    draws.push(Draw::Words {
                        x,
                        y: top,
                        w: f64::from(SIZE) * 40.,
                        size: SIZE,
                        // A black edge is none for dark letters.
                        edge: !style::now().light,
                        parts: vec![Part::new(&p.text, color), Part::new(&p.tail, style::text())],
                    });
                } else {
                    say(draws, (x, top), &p.text, SIZE, color, f64::INFINITY);
                }
                if p.link.is_some() {
                    let w = style::letters_width(&p.text, SIZE);
                    draws.push(rect(x, top + f64::from(SIZE) + 1., w, 1., color));
                }
            }
        }
        format!(
            "Lines {}-{} of {} · Up/Down scroll · Left/Right the page before and the next · Tab goes to the links",
            (scroll + 1).min(lines.len()),
            scroll + shown.len(),
            lines.len()
        )
    }
}

/// The order of an index: without an article, and "Topic 2" before "Topic 12".
fn alphabet(title: &str) -> Vec<(String, u64)> {
    let title = title.to_lowercase();
    let title = title.strip_prefix("the ").unwrap_or(&title);
    let mut out = vec![(String::new(), 0u64)];
    for c in title.chars() {
        let last = out.last_mut().expect("one there is");
        match c.to_digit(10) {
            Some(d) => last.1 = last.1.saturating_mul(10).saturating_add(d.into()),
            None if last.1 > 0 => out.push((c.into(), 0)),
            None => last.0.push(c),
        }
    }
    out
}
