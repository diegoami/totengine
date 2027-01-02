//! The box in which an author's words are read: those of a scenario's opening, once and before the first choice, and
//! later the ones an entry of the list has no room for. It is one of the small boxes ([`super::asking`]).

use super::*;

/// One screen of the box.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Page {
    pub(super) title: String,
    pub(super) lines: Vec<String>,
}

#[derive(Debug, Clone)]
pub(super) struct Reading {
    pages: Vec<Page>,
    at: usize,
    /// It stands before a choice that must be made, which comes when it closes.
    pub(super) before_a_choice: bool,
    /// It was opened from the Foreign Minister, who is there again when it closes.
    pub(super) from_minister: bool,
}

impl Reading {
    /// `texts` of the turn `when`, open at the text `first`. What is too long for the box has several pages.
    fn new(when: &str, texts: &[String], first: usize) -> Self {
        let when = when.split(" · ").next().unwrap_or(when);
        let (mut pages, mut at) = (Vec::new(), 0);
        for (n, text) in texts.iter().enumerate() {
            if n == first {
                at = pages.len();
            }
            let lines = event_lines(text);
            let parts: Vec<_> = lines.chunks(EVENT_BOX_LINES).collect();
            for (i, part) in parts.iter().enumerate() {
                let mut title = when.to_string();
                if texts.len() > 1 {
                    title += &format!(" · message {} of {}", n + 1, texts.len());
                }
                if parts.len() > 1 {
                    title += &format!(", page {} of {}", i + 1, parts.len());
                }
                pages.push(Page {
                    title,
                    lines: part.to_vec(),
                });
            }
        }
        Self {
            pages,
            at,
            before_a_choice: false,
            from_minister: false,
        }
    }

    /// Lines that fit the box already.
    pub(super) fn of_lines(title: &str, lines: &[String]) -> Self {
        let parts: Vec<_> = lines.chunks(EVENT_BOX_LINES).collect();
        let page = |(i, part): (usize, &&[String])| Page {
            title: match parts.len() {
                1 => title.into(),
                n => format!("{title}, page {} of {n}", i + 1),
            },
            lines: part.to_vec(),
        };
        Self {
            pages: parts.iter().enumerate().map(page).collect(),
            at: 0,
            before_a_choice: false,
            from_minister: false,
        }
    }

    /// Files, one after the other.
    pub(super) fn of_files(files: &[(String, Vec<String>)]) -> Self {
        let pages = |(name, lines): &(String, Vec<String>)| Self::of_lines(name, lines).pages;
        Self {
            pages: files.iter().flat_map(pages).collect(),
            at: 0,
            before_a_choice: false,
            from_minister: false,
        }
    }

    pub(super) fn page(&self) -> Option<&Page> {
        self.pages.get(self.at)
    }

    pub(super) fn first(&self) -> bool {
        self.at == 0
    }

    pub(super) fn last(&self) -> bool {
        self.at + 1 >= self.pages.len()
    }

    pub(super) fn turn(&mut self, by: i32) {
        let last = self.pages.len().saturating_sub(1);
        self.at = self.at.saturating_add_signed(by as isize).min(last);
    }
}

impl Client {
    pub(super) fn read(&mut self, when: &str, texts: &[String], first: usize) {
        self.open(Modal::Reading(Reading::new(when, texts, first)));
    }

    /// The opening of a scenario that has just begun, if the list cuts one of its texts.
    pub(super) fn read_the_opening(&mut self, v: &HumanView) {
        if v.phase != Phase::Human || !std::mem::take(&mut self.opening) {
            return;
        }
        let Some((when, texts)) = self.cut_opening() else {
            return;
        };
        let mut reading = Reading::new(&when, &texts, 0);
        reading.before_a_choice = v.decision.is_some();
        self.open(Modal::Reading(reading));
    }

    /// The next page, or the end after the last.
    pub(super) fn read_on(&mut self) {
        match &mut self.modal {
            Some(Modal::Reading(r)) if !r.last() => {
                r.turn(1);
                self.focus_button = 0;
            }
            _ => self.stop_reading(),
        }
    }

    pub(super) fn stop_reading(&mut self) {
        let Some(Modal::Reading(reading)) = self.modal.take() else {
            return;
        };
        // It was read over the page of a new game.
        if self.wizard.is_some() {
            self.modal = Some(Modal::Wizard);
        }
        if reading.before_a_choice {
            self.required();
        }
        if reading.from_minister {
            self.open_minister();
        }
    }
}
