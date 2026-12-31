//! Warnings in time (an addition of ours, `docs/tracks/fragments/later-civs.md`): at the beginning of a turn the list of events
//! says what the next will bring the person's cities, if nothing changes ([`engine::warnings`]). A click leads to the city.

use super::*;
use engine::production::Built;
use engine::warnings::Warning;

/// So many of one kind have an entry each; the others are named in one.
const EACH: usize = 4;

/// The kinds in the order they are told, the worst first.
fn kind(w: &Warning) -> usize {
    match w {
        Warning::Starves => 0,
        Warning::StoresRunOut => 1,
        Warning::Disorder => 2,
        Warning::NeedsToGrow(_) => 3,
        Warning::NothingFollows(_) => 4,
    }
}

impl Client {
    /// Once at the beginning of a turn, after its news.
    pub(super) fn warn_in_time(&mut self) {
        let Some(v) = self.whole_view().filter(|_| !self.watching()) else {
            return;
        };
        let turn = Some(v.observation.turn);
        if v.phase != Phase::Human || v.decision.is_some() || self.warned == turn {
            return;
        }
        self.warned = turn;
        if !self.options.warnings {
            return;
        }
        let session = self.loaded.as_ref().map(|l| &l.session);
        let mut all = session.map(|s| s.city_warnings()).unwrap_or_default();
        all.sort_by_key(|w| (kind(&w.1), w.0));
        let city = |k: usize| v.observation.cities.iter().find(|c| c.index == k);
        for same in all.chunk_by(|a, b| kind(&a.1) == kind(&b.1)) {
            // One more has an entry of its own too, rather than one for itself alone.
            let each = if same.len() == EACH + 1 {
                EACH + 1
            } else {
                EACH
            };
            let (first, rest) = same.split_at(each.min(same.len()));
            for (k, warning) in first {
                let Some(c) = city(*k) else { continue };
                let words = self.warning_words(&c.name, warning);
                self.tell_warning(&v, &words, (c.x, c.y));
            }
            let names: Vec<_> = rest.iter().filter_map(|w| city(w.0)).collect();
            if let (Some(one), Some(first)) = (rest.first(), names.first()) {
                let list: Vec<_> = names.iter().map(|c| c.name.as_str()).collect();
                let what = match one.1 {
                    Warning::Starves => "will starve next turn too",
                    Warning::StoresRunOut => "run out of food this turn too",
                    Warning::Disorder => "will fall into disorder too",
                    Warning::NeedsToGrow(_) => "cannot grow either",
                    Warning::NothingFollows(_) => "have nothing to build after this turn either",
                };
                let words = format!("{} {what}.", list.join(", "));
                self.tell_warning(&v, &words, (first.x, first.y));
            }
        }
        let excess = self.notice_log.len().saturating_sub(MESSAGE_LOG_CAP);
        self.notice_log.drain(..excess);
    }

    fn tell_warning(&mut self, v: &HumanView, words: &str, at: (u16, u16)) {
        self.notice_log.push((v.observation.turn, words.into()));
        self.list_event_at(v, words, at);
    }

    fn warning_words(&self, city: &str, warning: &Warning) -> String {
        match warning {
            Warning::Starves => {
                format!(
                    "{city} has no food left: next turn it starves, and more food comes too late."
                )
            }
            Warning::StoresRunOut => {
                format!("{city} runs out of food this turn. Without more now it will starve.")
            }
            Warning::Disorder => format!("{city} will fall into disorder next turn."),
            Warning::NeedsToGrow(id) => {
                let needed = self.item_name(-(*id as i8));
                format!("{city} could grow next turn, but not without {needed}.")
            }
            Warning::NothingFollows(built) => {
                let item = match *built {
                    Built::Improvement(id) => -(id as i8),
                    Built::Wonder(slot) => -40 - slot as i8,
                    Built::Unit(_) => {
                        return format!("{city} has nothing to build after this turn.")
                    }
                };
                let item = self.item_name(item);
                format!("{city} finishes {item} this turn and has nothing to build after it.")
            }
        }
    }
}
