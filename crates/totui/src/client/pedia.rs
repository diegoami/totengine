//! Civilopedia reference lookup (#201/#202), shared by both adapters.
//!
//! Names and figures come from the Rules in force ([`facts`](super::facts)), the text from the selected
//! profile's own `Describe.txt` (scenario folders ship their own), decoded by `tot_kit::Pedia`; nothing
//! is rewritten or invented, and no text is stored in the repository. The open demo has no such file and
//! shows the figures alone. Reading never touches game state.
use super::facts::same_name;
use super::style;
use super::*;

const SECTIONS: [(&str, &str); 7] = [
    ("ADVANCE", "Advances"),
    ("IMPROVEMENT", "Improve"),
    ("WONDER", "Wonders"),
    ("UNIT", "Units"),
    ("GOVERNMENT", "Govts"),
    ("TERRAIN_AND_RESOURCE", "Terrain"),
    ("CONCEPT", "Concepts"),
];
const LIST_ROWS: usize = 12;
const READ_LINES: usize = 17;
const WRAP: usize = 86;
const TEXT_X: f64 = 212.;
const LIST_Y: f64 = 190.;
const ROW_H: f64 = 27.;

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

    fn pedia_unavailable() -> String {
        "The Civilopedia is not available: start a game first".into()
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

    pub(super) fn open_pedia(&mut self) -> Result<(), String> {
        let present = self.pedia_present();
        let first = *present.first().ok_or_else(Self::pedia_unavailable)?;
        self.read_pedia_words();
        self.open(Modal::Pedia {
            section: first,
            selected: 0,
            reading: false,
            scroll: 0,
            back: None,
        });
        self.focus_pedia_accept();
        self.status =
            "Civilopedia: Left/Right choose a category, Up/Down select, Enter reads, Esc closes."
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
        let entry = (self.pedia_rows(index).iter())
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

    fn pedia_lines(&self, section: usize, row: usize) -> Vec<String> {
        let rows = self.pedia_rows(section);
        let Some(row) = rows.get(row) else {
            return Vec::new();
        };
        let facts = row.id.map(|id| self.facts(section_name(section), id));
        let mut lines: Vec<String> = Vec::new();
        for fact in facts.unwrap_or_default() {
            lines.extend(wrap(&fact, WRAP));
        }
        let texts = self.pedia().and_then(|p| p.section(section_name(section)));
        let text = row.entry.and_then(|n| texts?.entries.get(n));
        for paragraph in text.iter().flat_map(|e| &e.paragraphs) {
            if !lines.is_empty() {
                lines.push(String::new());
            }
            lines.extend(wrap(paragraph, WRAP));
        }
        lines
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

    pub(super) fn pedia_click(&mut self, x: f64, y: f64) {
        if !(TEXT_X..TEXT_X + 600.).contains(&x) || y < LIST_Y {
            return;
        }
        let Some(Modal::Pedia {
            section,
            selected,
            reading: false,
            ..
        }) = &self.modal
        else {
            return;
        };
        let index = *selected / LIST_ROWS * LIST_ROWS + ((y - LIST_Y) / ROW_H) as usize;
        if (y - LIST_Y) / ROW_H < LIST_ROWS as f64 && index < self.pedia_entries(*section) {
            if let Some(Modal::Pedia { selected, .. }) = &mut self.modal {
                *selected = index;
            }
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
        let lines = if reading {
            self.pedia_lines(section, selected).len()
        } else {
            0
        };
        let step = |n: usize, delta: isize, max: usize| {
            (n as isize + delta).clamp(0, max.saturating_sub(1) as isize) as usize
        };
        match key {
            "ArrowUp" | "ArrowDown" | "PageUp" | "PageDown" => {
                let delta: isize = match key {
                    "ArrowUp" => -1,
                    "ArrowDown" => 1,
                    "PageUp" => -(if reading { READ_LINES } else { LIST_ROWS } as isize),
                    _ => (if reading { READ_LINES } else { LIST_ROWS }) as isize,
                };
                if let Some(Modal::Pedia {
                    selected, scroll, ..
                }) = &mut self.modal
                {
                    if reading {
                        *scroll = step(*scroll, delta, lines.saturating_sub(READ_LINES - 1).max(1));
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
            _ => return None,
        }
        let _ = scroll;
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
            return true;
        }
        false
    }

    pub(super) fn pedia_buttons(&self) -> Vec<Button> {
        let Some(Modal::Pedia { .. }) = &self.modal else {
            return Vec::new();
        };
        let mut b = Vec::new();
        for (slot, i) in self.pedia_present().into_iter().enumerate() {
            b.push(Button {
                x: TEXT_X + slot as f64 * 86.,
                y: 150.,
                w: 84.,
                h: 28.,
                label: SECTIONS[i].1.into(),
                action: Action::PediaSection(i),
            });
        }
        b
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
        let rows = self.pedia_rows(*section);
        // The open category is marked with an underline under its tab.
        if let Some(slot) = self.pedia_present().iter().position(|i| i == section) {
            draws.push(rect(TEXT_X + slot as f64 * 86., 179., 84., 3., style::GOLD));
        }
        if *reading {
            let Some(entry) = rows.get(*selected) else {
                return;
            };
            draws.push(text(
                TEXT_X,
                188.,
                &entry.title,
                style::TYPE_TITLE,
                style::TEXT_BRIGHT,
            ));
            let lines = self.pedia_lines(*section, *selected);
            for (i, line) in lines.iter().skip(*scroll).take(READ_LINES).enumerate() {
                draws.push(text(
                    TEXT_X,
                    218. + i as f64 * 19.,
                    line,
                    style::TYPE_SMALL,
                    style::TEXT,
                ));
            }
            draws.push(text(
                TEXT_X,
                548.,
                &format!(
                    "Lines {}-{} of {} · Up/Down scroll · Enter or Esc goes back",
                    (*scroll + 1).min(lines.len()),
                    (*scroll + READ_LINES).min(lines.len()),
                    lines.len()
                ),
                style::TYPE_SMALL,
                style::TEXT_DIM,
            ));
        } else {
            let page = selected / LIST_ROWS;
            for (i, title) in rows
                .iter()
                .map(|r| r.title.as_str())
                .enumerate()
                .skip(page * LIST_ROWS)
                .take(LIST_ROWS)
            {
                let y = LIST_Y + (i - page * LIST_ROWS) as f64 * ROW_H;
                if i == *selected {
                    draws.push(rect(TEXT_X - 4., y - 2., 608., ROW_H - 1., style::SELECT));
                }
                draws.push(text(
                    TEXT_X + 4.,
                    y + 3.,
                    title,
                    style::TYPE_BODY,
                    style::TEXT,
                ));
            }
            draws.push(text(
                TEXT_X,
                548.,
                &format!(
                    "{} entries · page {}/{} · Left/Right category · Enter reads",
                    rows.len(),
                    page + 1,
                    rows.len().div_ceil(LIST_ROWS).max(1)
                ),
                style::TYPE_SMALL,
                style::TEXT_DIM,
            ));
        }
        let described = rows.get(*selected).is_some_and(|r| r.entry.is_some());
        let source = self.loaded.as_ref();
        let source = source.and_then(|l| l.resources.describe_source());
        if let Some(source) = source.filter(|_| described || !*reading) {
            draws.push(text(
                TEXT_X,
                566.,
                &format!("Text from {source}"),
                style::TYPE_SMALL,
                style::TEXT_DIM,
            ));
        }
    }
}
