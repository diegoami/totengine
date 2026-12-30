//! Scenarios whose author exchanges the files during the game: a message tells the player to save, to run a program that
//! puts the next files in place, and to load. A new game that has the correction [`FILES_CHANGE`] does it by itself, at
//! the point where such a player would.
//!
//! What the original does (`tools/file_change_check.py`): the author's program takes the events out of the saved game, the
//! load finds none and reads the folder's `Events.txt` (`0x463f93`), and asks its SCENARIOLOADED events (`0x463fa7`). What
//! the old events remembered is lost with them: which have happened once, the flags, the delays that run. Where only the
//! Rules are exchanged the events stay in the saved game and go on. A saved game keeps the movement that a unit has spent,
//! not what it has left.
use crate::events::EventEngine;
use crate::player::Game;
use std::collections::HashSet;
use std::sync::Arc;
use tot_kit::{EventFile, Rules, Section};

/// The correction by which a game goes on to its author's next files when their time has come.
pub(crate) const FILES_CHANGE: u64 = 8388608;

/// Where one part of a scenario ends.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct End {
    /// The event that carries the author's message, by its place in the file.
    pub after: usize,
    /// The part it leads to.
    pub to: usize,
    /// If not empty, only when one of these events has happened; they are of those that happen once.
    pub if_any: Vec<usize>,
}

impl End {
    pub fn new(after: usize, to: usize) -> Self {
        let if_any = Vec::new();
        End { after, to, if_any }
    }
}

/// One part of a scenario: what its author puts in place for it, and nothing (`None`) where that stays.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Part {
    pub events: Option<EventFile>,
    pub rules: Option<Arc<Rules>>,
    /// The first that fits holds.
    pub ends: Vec<End>,
    /// The words by which a script tells the player to go on to this part, from whichever other; empty if none does.
    pub told: String,
    /// The turns on which its author has the player put it in place, where no event of the file says so.
    pub turns: Vec<i16>,
    /// What the part is, for the player: "Winter".
    pub name: String,
}

/// The parts of a scenario and how far a game is.
#[derive(Debug, Clone)]
pub(crate) struct Parts {
    parts: Arc<[Part]>,
    /// Whom the scenario is about: the changes come when that civ would be playing.
    player: u8,
    at: usize,
    /// The part whose time has come, and the event that has said so.
    due: Option<(usize, usize)>,
    /// The parts that such events have led to and the events, from the first on.
    way: Vec<(usize, usize)>,
}

/// Stands for an event in [`Way::events`] where a script's words have led on, with the part's number added: no file has so
/// many events.
const BY_WORD: usize = 1 << 24;

/// The same where a turn has led on, with its number added.
const BY_TURN: usize = 1 << 25;

impl Parts {
    /// `events` is how many events the file has that the game begins with.
    fn new(parts: Arc<[Part]>, player: u8, events: usize) -> Option<Self> {
        let good = |p: &Part| {
            let events = p.events.as_ref().map_or(events, |e| e.events.len());
            let known = |e: &End| e.if_any.iter().chain([&e.after]).all(|&n| n < events);
            p.ends.iter().all(|e| known(e) && e.to < parts.len())
        };
        (parts.len() > 1 && parts.iter().all(good)).then(|| Parts {
            player,
            at: 0,
            due: None,
            way: Vec::new(),
            parts: parts.clone(),
        })
    }

    /// Event `event` of the file in force has done what it does; `once` are those that happen once and have.
    pub fn happened(&mut self, event: usize, once: &HashSet<usize>) {
        let fits = |e: &&End| {
            e.after == event && (e.if_any.is_empty() || e.if_any.iter().any(|n| once.contains(n)))
        };
        if let Some(end) = self.parts[self.at].ends.iter().find(fits) {
            self.due = Some((end.to, event));
        }
    }

    /// The turn `turn` of the player has come; what an event has said goes before.
    fn turn_begins(&mut self, turn: i16) {
        let begins = self.parts.iter().position(|p| p.turns.contains(&turn));
        if let Some(part) = begins.filter(|&part| part != self.at && self.due.is_none()) {
            self.due = Some((part, BY_TURN + turn.unsigned_abs() as usize));
        }
    }

    /// A script of the scenario has told the player `text`.
    pub fn told(&mut self, text: &str) {
        let asks = |p: &Part| !p.told.is_empty() && text.contains(&p.told);
        if let Some(part) = self.parts.iter().position(asks) {
            self.due = Some((part, BY_WORD + part));
        }
    }
}

/// How far a game is in a scenario whose author exchanges the files, for who shows it.
#[derive(Debug, Clone, PartialEq)]
pub struct Way {
    /// The part in force.
    pub part: usize,
    /// The events with the author's messages that have led on, from the first; two can lead to the same part. A script's
    /// words have a number above those of all events.
    pub events: Vec<usize>,
    /// The Rules of the part, as its file has them.
    pub rules: Option<Arc<Rules>>,
}

impl EventEngine {
    /// With all the parts of a scenario whose author exchanges the files; the game begins with the first in place. `player`
    /// is the civ the scenario is about, for a game that nobody plays.
    pub fn with_parts(mut self, parts: Arc<[Part]>, player: u8) -> Self {
        self.parts = Parts::new(parts, player, self.events_in_a_new_game());
        self
    }

    pub(crate) fn has_parts(&self) -> bool {
        self.parts.is_some()
    }

    /// The Rules of all parts.
    pub(crate) fn rules_of_parts(&self) -> impl Iterator<Item = &Arc<Rules>> {
        let parts = self.parts.iter().flat_map(|p| p.parts.iter());
        parts.filter_map(|p| p.rules.as_ref())
    }

    /// The trigger of the event that ends the part in force, if there is only one such event.
    fn what_ends_this_part(&self) -> Option<tot_kit::Command> {
        let parts = self.parts.as_ref()?;
        match parts.parts[parts.at].ends.as_slice() {
            [end] => Some(self.event(end.after)?.trigger.clone()),
            _ => None,
        }
    }

    /// Goes on to the part whose time has come, with the events it has of its own: nothing of these has happened yet. The
    /// numbers of the part before and of this one.
    fn next_part(&mut self) -> Option<(usize, usize)> {
        let mut parts = self.parts.take()?;
        let due = parts.due.take();
        parts.way.extend(due);
        let next = due.map(|(to, _)| to).filter(|&next| next != parts.at);
        let change = next.map(|next| (std::mem::replace(&mut parts.at, next), next));
        if let Some(events) = next.and_then(|next| parts.parts[next].events.clone()) {
            self.begin_file(events);
        }
        self.parts = Some(parts);
        change
    }
}

/// Writes into `rules` what is otherwise in `new` than in `old`, cell by cell: what a script has written elsewhere stays. A
/// table whose rows are otherwise is taken whole. The file's own lines stay, by which a saved game knows its Rules.
fn exchange(rules: &mut Rules, old: &Rules, new: &Rules) {
    let same_shape = |a: &Section, b: &Section| {
        a.rows.len() == b.rows.len() && a.rows.iter().zip(&b.rows).all(|(a, b)| a.len() == b.len())
    };
    for (name, new) in new.sections.iter() {
        let old = old.section(name);
        if old.is_some_and(|old| old.rows == new.rows && old.comments == new.comments) {
            continue;
        }
        let Some(table) = rules.sections.get_mut(name) else {
            rules.sections.insert(name.clone(), new.clone());
            continue;
        };
        let old = old.filter(|old| same_shape(old, new) && same_shape(table, new));
        let Some(old) = old else {
            (table.rows, table.comments) = (new.rows.clone(), new.comments.clone());
            continue;
        };
        for (row, (old, new)) in table.rows.iter_mut().zip(old.rows.iter().zip(&new.rows)) {
            for (cell, (old, new)) in row.iter_mut().zip(old.iter().zip(new)) {
                if old != new {
                    cell.clone_from(new);
                }
            }
        }
        table.comments.clone_from(&new.comments);
    }
}

impl Game {
    /// How far the game has come in its author's files; `None` where they do not change.
    pub(crate) fn way(&self) -> Option<Way> {
        let parts = self.events.as_ref()?.parts.as_ref()?;
        Some(Way {
            part: parts.at,
            events: parts.way.iter().map(|w| w.1).collect(),
            rules: parts.parts[parts.at].rules.clone(),
        })
    }

    /// Goes on to the author's next files, if that is due and `civ` is the one who would do it: the person, or in a game
    /// nobody plays the civ the scenario is about. When that civ is dead, whoever comes next.
    pub(crate) fn change_files(&mut self, civ: u8) {
        if self.world.corrections & FILES_CHANGE == 0 || self.world.game_over.is_some() {
            return;
        }
        let Some(events) = self.events.as_mut() else {
            return;
        };
        let Some(parts) = events.parts.as_mut() else {
            return;
        };
        let people = (1..8).find(|&c| self.world.is_human(c));
        let player = people.unwrap_or(parts.player);
        if civ != player && self.world.civ_alive(player) {
            return;
        }
        parts.turn_begins(self.world.turn);
        let Some((before, now)) = events.next_part() else {
            return;
        };
        let parts = events.parts.as_ref().map(|p| p.parts.clone());
        let parts = parts.unwrap_or_default();
        let part = &parts[now];
        let what = match part.events {
            Some(_) => format!("Part {} of {} of the scenario begins", now + 1, parts.len()),
            None => "The rules of the scenario change".into(),
        };
        let name = match part.name.as_str() {
            "" => String::new(),
            name => format!(": {name}"),
        };
        events.log.push(crate::events::EventText {
            text: format!("{what}{name}. Its files have been changed for you."),
            audience: crate::events::Audience::Everyone,
        });
        if let (Some(old), Some(new)) = (&parts[before].rules, &part.rules) {
            self.change_rules(old, new);
        }
        let Some(events) = self.events.as_mut() else {
            return;
        };
        let nobody = crate::events::Ctx::default();
        self.world
            .fire_event(&self.rules, events, "SCENARIOLOADED", &nobody);
        self.tell_of_a_city_taken_too_early();
        self.look_up_bars();
        self.settle_city_news();
        self.check_endings();
    }

    /// Rules from a file with the changes that this game made to its own when it began: the grounds of the other maps stand
    /// behind those of the first, and remarks among the units are gone.
    fn as_this_game_has(&self, rules: &Rules) -> Rules {
        let mut rules = rules.clone();
        let has = |bit: u64| self.world.corrections & bit != 0;
        if self.world.map.maps() > 1 {
            crate::several_maps::add_ground(&mut rules);
            if has(crate::several_maps::SIXTEEN_GROUNDS) {
                crate::several_maps::add_sixteen_grounds(&mut rules);
            }
        }
        if has(crate::air::UNIT_TABLE) {
            rules.end_unit_table();
        }
        if has(crate::odd_rules::ODD_RULES) {
            crate::odd_rules::keep_bounds(&mut rules);
        }
        rules.all_grounds = has(crate::terrain_work::ALL_GROUNDS);
        if has(crate::filed::AS_FILED) {
            self.go_as_filed(&mut rules);
        }
        rules
    }

    /// When the city whose capture ends this part has fallen already, the part cannot end so; the player is told. The
    /// author of Hannibal says: "You have to go this certain path, or you can't win."
    fn tell_of_a_city_taken_too_early(&mut self) {
        let Some(events) = self.events.as_mut() else {
            return;
        };
        let Some(trigger) = events.what_ends_this_part() else {
            return;
        };
        let word = |name: &str| trigger.param(name).and_then(|v| v.word()).map(str::trim);
        let ("CITYTAKEN", Some(city), Some(who)) =
            (trigger.keyword.as_str(), word("city"), word("attacker"))
        else {
            return;
        };
        let mut cities = self.world.cities.iter();
        let taken = cities.any(|c| {
            let owner = self.world.civ_name(c.owner as u8 & 15);
            c.map_id == 0
                && c.size > 0
                && c.name.trim().eq_ignore_ascii_case(city)
                && owner.eq_ignore_ascii_case(who)
        });
        if taken {
            let text = format!(
                "This part ends when the {who} capture {city}, which is theirs already. Its author wants it taken in this part."
            );
            let audience = crate::events::Audience::Everyone;
            events.log.push(crate::events::EventText { text, audience });
        }
    }

    /// The author's next Rules: what a unit has spent of its movement stays spent, what it has left is reckoned anew.
    pub(crate) fn change_rules(&mut self, old: &Rules, new: &Rules) {
        let spent = |game: &Self| -> Vec<u32> {
            let world = &game.world;
            let left = |u: &crate::Unit| {
                let kind = usize::from(u.type_id);
                let whole = world.movement_allowance(&game.rules, kind, u.owner, u.damage);
                whole.saturating_sub(u.moves_left)
            };
            world.units.iter().map(left).collect()
        };
        let spent = spent(self);
        let (old, new) = (self.as_this_game_has(old), self.as_this_game_has(new));
        exchange(&mut self.rules, &old, &new);
        for (slot, spent) in spent.into_iter().enumerate() {
            let u = &self.world.units[slot];
            let kind = usize::from(u.type_id);
            let whole = (self.world).movement_allowance(&self.rules, kind, u.owner, u.damage);
            self.world.units[slot].moves_left = whole.saturating_sub(spent);
        }
        if let Some(host) = self.world.scripts.host() {
            host.set_rules(&self.rules);
        }
        self.rules_news = 0xff;
    }
}

#[cfg(test)]
mod tests;
