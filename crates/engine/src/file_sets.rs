//! Scenarios whose author exchanges the files during the game: a message tells the player to save, to run a program that
//! puts the next files in place, and to load. A new game that has the correction [`FILES_CHANGE`] does it by itself, at
//! the point where such a player would.
//!
//! What the original does (`tools/file_change_check.py`): the author's program takes the events out of the saved game, the
//! load finds none and reads the folder's `Events.txt` (`0x463f93`), and asks its SCENARIOLOADED events (`0x463fa7`). What
//! the old events remembered is lost with them: which have happened once, the flags, the delays that run.
use crate::events::EventEngine;
use crate::player::Game;
use std::sync::Arc;
use tot_kit::EventFile;

/// The correction by which a game goes on to its author's next files when their time has come.
pub(crate) const FILES_CHANGE: u32 = 8388608;

/// The events of one part of a scenario.
#[derive(Debug, Clone, PartialEq)]
pub struct Part {
    pub events: EventFile,
    /// The number of the event that carries the author's message, by its place in the file, and the part it leads to.
    pub ends_after: Option<(usize, usize)>,
}

/// The parts of a scenario and how far a game is.
#[derive(Debug, Clone)]
pub(crate) struct Parts {
    parts: Arc<[Part]>,
    /// Whom the scenario is about: the changes come when that civ would be playing.
    player: u8,
    at: usize,
    due: Option<usize>,
}

impl Parts {
    pub fn new(parts: Arc<[Part]>, player: u8) -> Option<Self> {
        let good = |p: &Part| {
            p.ends_after
                .is_none_or(|(event, to)| event < p.events.events.len() && to < parts.len())
        };
        (parts.len() > 1 && parts.iter().all(good)).then(|| Parts {
            player,
            at: 0,
            due: None,
            parts: parts.clone(),
        })
    }

    /// Event `event` of the file in force has done what it does.
    pub fn happened(&mut self, event: usize) {
        if let Some((last, next)) = self.parts[self.at].ends_after {
            if last == event {
                self.due = Some(next);
            }
        }
    }
}

impl EventEngine {
    /// With all the files of a scenario whose author exchanges them; the first part is the file this has already. `player`
    /// is the civ the scenario is about, for a game that nobody plays.
    pub fn with_parts(mut self, parts: Arc<[Part]>, player: u8) -> Self {
        self.parts = Parts::new(parts, player);
        self
    }

    pub(crate) fn has_parts(&self) -> bool {
        self.parts.is_some()
    }

    /// Goes on to the part whose time has come: its events, of which nothing has happened yet.
    fn next_part(&mut self) -> Option<(usize, usize)> {
        let mut parts = self.parts.take()?;
        let next = parts.due.take();
        if let Some(next) = next {
            parts.at = next;
            self.begin_file(parts.parts[next].events.clone());
        }
        let count = parts.parts.len();
        self.parts = Some(parts);
        next.map(|next| (next, count))
    }
}

impl Game {
    /// Goes on to the author's next files, if that is due and `civ` is the one who would do it: the person, or in a game
    /// nobody plays the civ the scenario is about. When that civ is dead, whoever comes next.
    pub(crate) fn change_files(&mut self, civ: u8) {
        if self.world.corrections & FILES_CHANGE == 0 || self.world.game_over.is_some() {
            return;
        }
        let Some(events) = self.events.as_mut() else {
            return;
        };
        let Some(parts) = events.parts.as_ref().filter(|p| p.due.is_some()) else {
            return;
        };
        let people = (1..8).find(|&c| self.world.is_human(c));
        let player = people.unwrap_or(parts.player);
        if civ != player && self.world.civ_alive(player) {
            return;
        }
        let Some((part, parts)) = events.next_part() else {
            return;
        };
        events.log.push(crate::events::EventText {
            text: format!(
                "Part {} of {parts} of the scenario begins. Its files have been changed for you.",
                part + 1
            ),
            audience: crate::events::Audience::Everyone,
        });
        let nobody = crate::events::Ctx::default();
        self.world
            .fire_event(&self.rules, events, "SCENARIOLOADED", &nobody);
        self.look_up_bars();
        self.settle_city_news();
        self.check_endings();
    }
}

#[cfg(test)]
mod tests;
