//! The list of events in a person's own game: what their civ saw and heard of while the others moved, then the news of
//! their own cities, under one heading for each of their turns. It is the list of a watched game ([`super::list`]), and
//! where it is on the screen nothing opens a box that asks nothing, but great news ([`super::super::great`]).
//!
//! Fights come from [`engine::human::Seen`], for every policy; what the original tells comes from its
//! [`Dispatch`](engine::human::Dispatch) in the words of [`crate::tidings`].

use engine::human::{Dispatch, Notice, Seen, Work};

use super::list::{coloured, of, plain, Item, Sign, Texts};
use super::show::{
    card_lines, dated, list_the_others, Beat, Event, EventKind, Fight, Listed, Town,
};
use super::*;

/// So many entries of the others' moves a turn, those that weigh most.
const MOST: usize = 30;
/// More of one kind than this are named in one entry.
const NAMED: usize = 3;

/// Its place among the others' doings: what was seen before a dispatch stands before it.
fn step_of(after: u64, i: usize) -> usize {
    usize::try_from(after).unwrap_or(0) * 10_000 + i.min(9_998)
}

impl Client {
    /// The list stands in this person's game: then what only tells needs no box.
    pub(in crate::client) fn own_list(&self) -> bool {
        self.loaded.is_some() && !self.watching() && !self.enhancements.hide_events
    }

    /// The cities as far as is known: of the stage in a watched game, else those in the view.
    pub(super) fn known_towns(&self) -> Vec<Town> {
        if let Some(w) = self.watch.as_ref().filter(|_| self.watching()) {
            return w.show.towns.clone();
        }
        let cities = self.whole_view().map(|v| v.observation.cities);
        let town = |c: engine::player::CityView| Town {
            name: c.name,
            owner: c.owner,
            at: (c.x, c.y),
            size: c.size,
        };
        cities.unwrap_or_default().into_iter().map(town).collect()
    }

    /// Civs and cities by name, for the colours of an author's words.
    pub(in crate::client) fn known_names(&self) -> Vec<(String, u8)> {
        let mut names = Vec::new();
        for civ in 0..8 {
            let (plural, adjective) = self.civ_words(civ);
            names.extend([(plural, civ), (adjective, civ)]);
        }
        // A scrap in a scenario's table of names is none.
        names.retain(|n| n.0.chars().count() > 2);
        names.extend(self.known_towns().into_iter().map(|t| (t.name, t.owner)));
        names
    }

    /// The first city that words name.
    pub(super) fn named_place(&self, words: &str) -> Option<(u16, u16)> {
        let towns = self.known_towns().into_iter();
        let found = towns.filter(|t| !t.name.is_empty());
        found
            .filter_map(|t| Some((words.find(&t.name)?, t.at)))
            .min()
            .map(|f| f.1)
    }

    fn put(&mut self, v: &HumanView, item: Item) {
        let turn = dated(self.date_label(&v.observation), v.observation.turn);
        // Their own doings, not the words of a scenario that come meanwhile.
        let theirs = item.civ.is_some_and(|civ| civ != v.observation.civ);
        let turn = match v.phase {
            Phase::Opponents if theirs => "The others move".to_string(),
            _ => turn,
        };
        self.chronicle.push(&turn, item);
    }

    /// A move that the panel shows, ours or theirs. What came of a fight has an entry of its own.
    pub(in crate::client) fn list_the_deed(&mut self, d: &teller::Deed) -> u64 {
        let Some(v) = self.whole_view().filter(|_| self.own_list()) else {
            return 0;
        };
        if d.worth == teller::Worth::Nothing || !d.came.is_empty() {
            return 0;
        }
        self.put(&v, Self::item_of(d));
        self.chronicle.told()
    }

    /// The deed has gone further: its entry says so.
    pub(in crate::client) fn amend_the_deed(&mut self, told: u64, d: &teller::Deed) {
        if told > 0 {
            self.chronicle.amend(told, Self::item_of(d));
        }
    }

    fn item_of(d: &teller::Deed) -> Item {
        let heap = d.heap.as_ref().filter(|h| h.each.len() > 1);
        let mut parts = vec![of(d.civ, d.what.clone())];
        // A city's name goes on with what it does; a unit's move has its way after a colon.
        let colon = if d.heap.is_some() { " " } else { ": " };
        match heap {
            Some(_) => parts.push(Part::new("  each …", style::gold())),
            None if !d.way.is_empty() => {
                parts.push(Part::new(format!("{colon}{}", d.way), style::text_dim()));
            }
            None => {
                let first = d.lines.first().map(|l| format!("{colon}{}", l.0));
                parts.extend(first.map(|l| Part::new(l, style::text_dim())));
            }
        }
        let sign = if d.odds.is_some() {
            Sign::Fight
        } else {
            Sign::March
        };
        Item {
            each: heap.map_or_else(Vec::new, |h| h.each.clone()),
            ..Item::new(sign, Some(d.civ), d.to.or(d.from), parts)
        }
    }

    /// Words of the game's as an entry; all of them open by a click where the list has not the room.
    fn told_item(&self, sign: Sign, civ: Option<u8>, words: &str) -> Item {
        let lines = card_lines(words).join(" ");
        Item {
            whole: Some(words.into()),
            ..Item::new(
                sign,
                civ,
                self.named_place(&lines),
                coloured(&lines, &self.known_names()),
            )
        }
    }

    pub(in crate::client) fn list_event(&mut self, v: &HumanView, words: &str) {
        if card_lines(words).is_empty() {
            return;
        }
        let item = self.told_item(Sign::Event, None, words);
        self.put(v, item);
    }

    pub(in crate::client) fn list_event_at(&mut self, v: &HumanView, words: &str, at: (u16, u16)) {
        if self.own_list() {
            let item = self.told_item(Sign::Event, Some(v.observation.civ), words);
            self.put(
                v,
                Item {
                    at: Some(at),
                    ..item
                },
            );
        }
    }

    /// Takes up what was seen and heard of the others since the last look, when they have done with moving or wait for
    /// an answer.
    pub(in crate::client) fn list_the_others_moves(&mut self, v: &HumanView) {
        // Where their moves are shown they are told one by one, in their order.
        let live = self.pace() != teller::Pace::AT_ONCE;
        let others = v.phase == Phase::Opponents && v.decision.is_none();
        if !self.own_list() || others && !live {
            return;
        }
        let new =
            |serial: u64, seen: u64| usize::try_from(serial.saturating_sub(seen)).unwrap_or(0);
        let sights =
            &v.sights[v.sights.len() - new(v.sight_serial, self.sight_seen).min(v.sights.len())..];
        let fresh = new(v.dispatch_serial, self.dispatch_listed).min(v.dispatches.len());
        let dispatches = &v.dispatches[v.dispatches.len() - fresh..];
        let first = v.dispatch_serial - fresh as u64;
        (self.sight_seen, self.dispatch_listed) = (v.sight_serial, v.dispatch_serial);
        if sights.is_empty() && dispatches.is_empty() {
            self.put_losses(v);
            return;
        }
        let me = v.observation.civ;
        let events = self.events_seen(sights);
        let mut entries = self.entries_of(&events, Follow::Civ(me));
        let told_city = |item: &Item| {
            dispatches.iter().any(|d| match d {
                Dispatch::CityLost { at, .. } => item.at == Some(*at),
                Dispatch::CityTaken { city, .. } => item.parts.iter().any(|p| p.text == *city),
                _ => false,
            })
        };
        let city = |sign| matches!(sign, Sign::Taken | Sign::Destroyed);
        (entries.items).retain(|l| !city(l.item.sign) || !told_city(&l.item));
        for (i, d) in dispatches.iter().enumerate() {
            let fought = |at| events.iter().any(|e| e.at == at && e.fight().is_some());
            if matches!(d, Dispatch::Attacked { at, .. } if fought(*at)) {
                continue;
            }
            entries.items.push(Listed {
                step: step_of(first + i as u64, 9_999),
                item: self.heard(v, d),
                worth: 95,
                shown: false,
            });
        }
        let mut beats = Vec::new();
        list_the_others(entries, MOST, &mut beats);
        for beat in beats {
            if let Beat::List(item) = beat {
                if item.whole.is_none() {
                    // What the original tells is in the log already.
                    let words = item.parts.iter().map(|p| p.text.as_str()).collect();
                    self.notice_log.push((v.observation.turn, words));
                }
                self.put(v, item);
            }
        }
        self.count_losses(v, &events);
        self.put_losses(v);
    }

    fn events_seen(&self, sights: &[Seen]) -> Vec<Event> {
        let event = |(i, seen): (usize, &Seen)| {
            let (at, weight, kind) = match &seen.sight {
                Sight::Battle {
                    attacker,
                    defender,
                    from,
                    at,
                    won,
                    fell,
                } => {
                    let fight = Fight {
                        attacker: *attacker,
                        defender: *defender,
                        from: *from,
                        at: *at,
                        won: *won,
                        fell: *fell,
                    };
                    (*at, 4, EventKind::Battle(fight, Vec::new()))
                }
                Sight::City { name, at, from, to } => {
                    let weight = if to.is_some() { 12 } else { 9 };
                    (*at, weight, EventKind::City(*from, *to, name.clone()))
                }
                Sight::Pact { by, with, now } => {
                    let towns = self.known_towns();
                    let at = towns
                        .iter()
                        .find(|t| t.owner == *with || t.owner == *by)?
                        .at;
                    (at, 3, EventKind::Pact(*by, *with, *now))
                }
                _ => return None,
            };
            Some(Event {
                step: step_of(seen.after, i),
                at,
                weight,
                kind,
            })
        };
        sights.iter().enumerate().filter_map(event).collect()
    }

    fn count_losses(&mut self, v: &HumanView, events: &[Event]) {
        let me = v.observation.civ;
        for e in events {
            match (&e.kind, e.fight()) {
                (EventKind::City(from, to, _), _) if *from == Some(me) && *to != Some(me) => {
                    self.lost.0 += 1;
                }
                (_, Some(f)) if f.defender.0 == me && f.won => self.lost.1 += f.fell,
                _ => {}
            }
        }
    }

    /// One line for all that was lost, when the person's turn comes: a question in between is not the end.
    fn put_losses(&mut self, v: &HumanView) {
        if v.phase == Phase::Opponents || v.decision.is_some() {
            return;
        }
        let me = v.observation.civ;
        let (cities, units) = std::mem::take(&mut self.lost);
        if cities + units < 2 {
            return;
        }
        let count = |n: usize, one: &str, many: &str| match n {
            0 => None,
            1 => Some(format!("1 {one}")),
            n => Some(format!("{n} {many}")),
        };
        let lost = [
            count(cities, "city lost", "cities lost"),
            count(units, "unit fell", "units fell"),
        ];
        let lost: Vec<String> = lost.into_iter().flatten().collect();
        let parts = vec![
            of(me, self.civ_words(me).0),
            plain(format!(": {}", lost.join(", "))),
        ];
        self.put(v, Item::new(Sign::Sum, Some(me), None, parts));
    }

    /// What the original tells, in its words.
    fn heard(&self, v: &HumanView, d: &Dispatch) -> Item {
        use engine::human::PactNews as Told;
        let (sign, civ, at) = match d {
            Dispatch::Spoke { civ, .. } => (Sign::Event, *civ, None),
            Dispatch::Attacked { civ, at, .. } => (Sign::Fight, *civ, Some(*at)),
            Dispatch::Gone { at, .. } => (Sign::Event, v.observation.civ, Some(*at)),
            Dispatch::CityLost { civ, at, razed, .. } => {
                let sign = if *razed { Sign::Destroyed } else { Sign::Taken };
                (sign, *civ, Some(*at))
            }
            Dispatch::Revolt { civ, .. } | Dispatch::CityTaken { civ, .. } => {
                (Sign::Taken, *civ, None)
            }
            Dispatch::SneakAttack { civ, .. } => (Sign::War, *civ, None),
            Dispatch::Pact { civ, pact, .. } => {
                let war = matches!(pact, Told::War | Told::PeaceBroken);
                (if war { Sign::War } else { Sign::Treaty }, *civ, None)
            }
            Dispatch::Wonder { civ, work, .. } => {
                let done = matches!(work, Work::Built);
                (if done { Sign::Built } else { Sign::Event }, *civ, None)
            }
            Dispatch::CivDestroyed { civ, .. } => (Sign::Destroyed, *civ, None),
            Dispatch::Bribed { civ, at, .. }
            | Dispatch::EnvoyExpelled { civ, at, .. }
            | Dispatch::Pillaged { civ, at, .. } => (Sign::Event, *civ, Some(*at)),
            Dispatch::Mission { civ, .. }
            | Dispatch::Embassy { civ, .. }
            | Dispatch::Investigated { civ, .. }
            | Dispatch::NukeStopped { civ, .. }
            | Dispatch::WonderLost { civ, .. }
            | Dispatch::AdvanceTaken { civ, .. }
            | Dispatch::CapitalMoved { civ, .. }
            | Dispatch::CivilWar { civ, .. } => (Sign::Event, *civ, None),
            Dispatch::Partisans { .. } | Dispatch::TradeEnded { .. } => {
                (Sign::Event, v.observation.civ, None)
            }
        };
        let item = self.told_item(sign, Some(civ), &self.dispatch_text(v, d).1);
        Item {
            at: at.or(item.at),
            ..item
        }
    }

    /// The turn's news of the person's own cities, `lines` in the order of the notices; growth is one entry.
    pub(in crate::client) fn list_news(&mut self, v: &HumanView, lines: &[String]) {
        if !self.own_list() {
            return;
        }
        let me = v.observation.civ;
        let city = |id: usize| v.observation.cities.iter().find(|c| c.index == id);
        let mut grown: Vec<usize> = Vec::new();
        for (n, line) in v.notices.iter().zip(lines) {
            let (sign, id) = match n {
                Notice::Grew(id) => {
                    grown.push(*id);
                    continue;
                }
                Notice::Production(id, _) => (Sign::Built, Some(*id)),
                Notice::CityDestroyed(_) => (Sign::Destroyed, None),
                // The city has said it in words of its own.
                Notice::Starved(_) | Notice::UnitDisbanded(_) => continue,
                Notice::Pollution(id) | Notice::Meltdown(id) | Notice::City(id, _) => {
                    (Sign::Event, Some(*id))
                }
                _ => (Sign::Event, None),
            };
            let item = self.told_item(sign, Some(me), line);
            let at = id.and_then(city).map(|c| (c.x, c.y));
            self.put(
                v,
                Item {
                    at: at.or(item.at),
                    ..item
                },
            );
        }
        let names: Vec<_> = grown.iter().filter_map(|&id| city(id)).collect();
        let Some(first) = names.first() else { return };
        let mut parts = Vec::new();
        for (i, c) in names.iter().take(NAMED).enumerate() {
            let last = i + 1 == names.len();
            if i > 0 {
                parts.push(plain(if last { " and " } else { ", " }));
            }
            parts.push(of(me, c.name.as_str()));
        }
        parts.push(plain(match names.len().saturating_sub(NAMED) {
            0 => " grew".into(),
            more => format!(" and {more} more grew"),
        }));
        let at = Some((first.x, first.y));
        self.put(v, Item::new(Sign::Built, Some(me), at, parts));
    }

    #[cfg(test)]
    pub(in crate::client) fn named_place_for_tests(&self, words: &str) -> Option<(u16, u16)> {
        self.named_place(words)
    }

    #[cfg(test)]
    pub(in crate::client) fn open_entry_for_tests(&mut self, at: (u16, u16)) {
        self.open_entry(Some(at), None);
    }

    /// Whether a place, which has its map in it, is in the picture.
    pub(super) fn place_in_sight(&self, at: (u16, u16)) -> bool {
        let (map, (x, y)) = engine::several_maps::split(at);
        let Some(v) = self.view().filter(|_| map == self.map_shown) else {
            return false;
        };
        let px = self.pan.0 + f64::from(x) * 32. * self.zoom;
        let py = self.pan.1 + f64::from(y) * 16. * self.zoom;
        let mut copies = self.copies(&v.observation, px).into_iter();
        copies.any(|px| self.in_view(px, py))
    }

    /// A click on an entry of the person's own list: its place, and all of its words where the list cut them.
    pub(super) fn open_entry(&mut self, at: Option<(u16, u16)>, whole: Option<Texts>) {
        // Entries have the places of all maps.
        let at = at.map(engine::several_maps::split);
        if let Some((map, (x, y))) = at {
            if !self.place_in_sight(engine::several_maps::place_on(map, (x, y))) {
                self.show_map(map);
                self.center_on(x, y);
            }
        }
        if let Some((when, texts, first)) = whole {
            self.read(&when, &texts, first);
        }
    }
}
