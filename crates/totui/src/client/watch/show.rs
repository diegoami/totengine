//! The telling of a watched round. It is played in one go; then its scenes come one after another,
//! on a stage of their own that catches up with the game: the camera goes to a place, the units
//! that matter march, an attack is announced and decided, a city changes hands. What nobody would
//! want to see (garrisons, workers, marches at home) is left out, and a card closes the round.

use std::collections::VecDeque;

use super::list::{coloured, of, plain, Item, Sign, Told};
use super::*;
use crate::client::sound::Cue;

/// How far around a scene's middle things belong to it, in map units (a tile is two wide).
const AROUND: (i32, i32) = (10, 9);
/// An army on the march: so many attackers within three tiles of a city.
const ARMY: usize = 4;

#[derive(Debug, Clone, PartialEq)]
pub(super) struct Piece {
    pub(super) slot: usize,
    pub(super) kind: u8,
    pub(super) owner: u8,
    pub(super) at: (u16, u16),
    /// Its place in the tile's stack, the head first.
    pub(super) place: u16,
}

#[derive(Debug, Clone, PartialEq)]
pub(super) struct Town {
    pub(super) name: String,
    pub(super) owner: u8,
    pub(super) at: (u16, u16),
    pub(super) size: u16,
}

#[derive(Debug, Clone, PartialEq)]
pub(super) struct Fight {
    pub(super) attacker: (u8, u8),
    pub(super) defender: (u8, u8),
    pub(super) from: (u16, u16),
    pub(super) at: (u16, u16),
    pub(super) won: bool,
    pub(super) fell: usize,
}

/// A slot and its way.
pub(super) type March = (usize, (u16, u16), (u16, u16));

#[derive(Debug, Clone, PartialEq)]
pub(super) enum Beat {
    /// The camera glides to a tile, unless it is well in the picture, or for `true` anywhere clear
    /// of the edges and the captions.
    Pan((u16, u16), bool),
    March(Vec<March>),
    /// The attack is announced, and then decided; the slots leave the stage.
    Attack(Fight),
    Outcome(Fight, Vec<usize>),
    /// A city taken, founded or destroyed (`None`: no owner any more).
    City((u16, u16), Option<u8>, String),
    Say(u8, String),
    Card(String, Vec<String>),
    /// An entry for the list of events, without a moment of its own.
    List(Item),
    /// The fight in the list is decided.
    Decide,
    /// The scenario's own, at the place where it came.
    Sound(String),
}

/// A caption and the civ whose colour it bears.
pub(super) type Caption = (u8, String);

/// What the head line and the legend say; it stays while a round is told.
#[derive(Debug, Clone, Default)]
pub(super) struct Head {
    pub(super) when: String,
    /// Civ, name, cities, objectives.
    pub(super) table: Vec<(u8, String, usize, Option<i32>)>,
}

#[derive(Debug, Default)]
pub(super) struct Show {
    pub(super) pieces: Vec<Piece>,
    pub(super) towns: Vec<Town>,
    pub(super) head: Head,
    /// The objectives of each civ when the watching began.
    opening: Vec<(u8, i32)>,
    pub(super) beats: VecDeque<Beat>,
    /// The beat on the screen, when it began, how long it lasts and where the camera came from.
    now: Option<(Beat, Duration, Duration)>,
    pan: ((f64, f64), (f64, f64)),
    pub(super) caption: Option<Caption>,
    pub(super) card: Option<(String, Vec<String>)>,
    /// The steps of the round being played.
    steps: Vec<WatchStep>,
    rounds: u32,
}

impl Show {
    /// The steps of the round that is being played.
    pub(super) fn played_steps(&self) -> &[WatchStep] {
        &self.steps
    }

    /// Leaves off telling. The steps of a round that is not over stay, with the stage it began on.
    pub(super) fn hush(&mut self) {
        self.beats.clear();
        (self.now, self.caption, self.card) = (None, None, None);
    }

    /// A caption at the end of what is told.
    pub(super) fn say(&mut self, civ: u8, words: String) {
        self.beats.push_back(Beat::Say(civ, words));
    }

    pub(super) fn idle(&self) -> bool {
        self.now.is_none() && self.beats.is_empty()
    }

    #[cfg(test)]
    pub(super) fn told_for_tests(&self) -> u32 {
        self.rounds
    }

    /// When the picture next changes; at once while something moves.
    pub(super) fn until(&self) -> Duration {
        match &self.now {
            Some((Beat::Pan(..) | Beat::March(_) | Beat::Attack(_), begun, _)) => *begun,
            Some((_, begun, lasts)) => *begun + *lasts,
            None => Duration::ZERO,
        }
    }

    /// The beat and how much of it has passed, 0 to 1.
    pub(super) fn beat(&self, clock: Duration) -> Option<(&Beat, f64)> {
        let (beat, begun, lasts) = self.now.as_ref()?;
        let passed = clock.saturating_sub(*begun).as_secs_f64() / lasts.as_secs_f64().max(1e-6);
        Some((beat, passed.min(1.)))
    }

    pub(super) fn town(&self, at: (u16, u16)) -> Option<&Town> {
        self.towns.iter().find(|t| t.at == at)
    }

    fn town_near(&self, at: (u16, u16), reach: i32) -> Option<&Town> {
        let near = self.towns.iter().map(|t| (distance(t.at, at), t));
        near.filter(|(d, _)| *d <= reach)
            .min_by_key(|(d, _)| *d)
            .map(|(_, t)| t)
    }

    /// The beat's lasting effect on the stage.
    fn apply(&mut self, beat: &Beat) {
        match beat {
            Beat::March(ways) => {
                for (slot, _, to) in ways {
                    if let Some(p) = self.pieces.iter_mut().find(|p| p.slot == *slot) {
                        p.at = *to;
                    }
                }
            }
            Beat::Outcome(_, gone) => self.pieces.retain(|p| !gone.contains(&p.slot)),
            Beat::City(at, owner, _) => {
                let town = self.towns.iter().position(|t| t.at == *at);
                match (town, owner) {
                    (Some(i), Some(owner)) => self.towns[i].owner = *owner,
                    (Some(i), None) => drop(self.towns.remove(i)),
                    _ => {}
                }
            }
            _ => {}
        }
    }
}

/// Tiles between two places, near enough to say who is close.
fn distance(a: (u16, u16), b: (u16, u16)) -> i32 {
    let (dx, dy) = (
        (i32::from(a.0) - i32::from(b.0)).abs(),
        (i32::from(a.1) - i32::from(b.1)).abs(),
    );
    (dx + dy) / 2
}

fn around(middle: (u16, u16), at: (u16, u16)) -> bool {
    (i32::from(middle.0) - i32::from(at.0)).abs() <= AROUND.0
        && (i32::from(middle.1) - i32::from(at.1)).abs() <= AROUND.1
}

/// Slow at both ends.
pub(super) fn ease(t: f64) -> f64 {
    t * t * (3. - 2. * t)
}

/// A unit's name with a verb that fits it: "Knights win", "Legion wins".
fn does(name: &str, verb: &str) -> String {
    let many = name.ends_with('s') || name.ends_with("men");
    format!("{name} {verb}{}", if many { "" } else { "s" })
}

/// The verb alone.
fn verb(name: &str, verb: &str) -> String {
    does(name, verb).split_off(name.len() + 1)
}

/// A side in a sentence. Peoples and some states have an article ("the Goths", "the French", "the British Empire"),
/// others none ("Austria", "South Vietnam"), and what is named as one takes its verb in the singular.
pub(super) struct Side {
    pub(super) named: String,
    article: bool,
    many: bool,
}

impl Side {
    pub(super) fn new(name: &str) -> Self {
        let named = without_article(name).to_string();
        let last = named.rsplit(' ').next().unwrap_or("").to_lowercase();
        let ends = |with: &[&str]| with.iter().any(|w| last.ends_with(w));
        let state = [
            "alliance",
            "axis",
            "brotherhood",
            "coalition",
            "commonwealth",
            "confederacy",
            "dynasty",
            "empire",
            "entente",
            "federation",
            "horde",
            "kingdom",
            "league",
            "order",
            "reich",
            "republic",
            "syndicate",
            "tribe",
            "union",
        ];
        let state = state.contains(&last.as_str());
        let many = !state && ends(&["s", "men", "ese", "ish", "sh", "ch"]);
        Self {
            article: many || state,
            named,
            many,
        }
    }

    /// Inside a sentence.
    pub(super) fn the(&self) -> String {
        format!("{}{}", if self.article { "the " } else { "" }, self.named)
    }

    /// "take" of the Goths, "takes" of Austria; "go" becomes "goes".
    fn verb(&self, verb: &str) -> String {
        if self.many {
            return verb.into();
        }
        let (first, rest) = verb
            .split_once(' ')
            .map_or((verb, String::new()), |(f, r)| (f, format!(" {r}")));
        let s = if first.ends_with('o') { "es" } else { "s" };
        format!("{first}{s}{rest}")
    }

    /// Words before the name, with its article.
    fn between(&self, words: &str) -> String {
        format!("{words}{}", if self.article { "the " } else { "" })
    }

    /// "Goths take", "Austria takes".
    fn does(&self, verb: &str) -> String {
        let s = if self.many { "" } else { "s" };
        format!("{} {verb}{s}", self.named)
    }
}

/// A date with its turn. Some scenarios' calendar counts nothing but turns ("Turn 2").
pub(super) fn dated(date: Option<String>, turn: i16) -> String {
    let turn = format!("Turn {turn}");
    match date {
        Some(date) if date != turn => format!("{date} · {turn}"),
        _ => turn,
    }
}

/// An event's words as the lines of a card: its own, and one that is too long runs on in the next if that goes on with
/// the sentence. What is left out ends in an ellipsis; the message log has it all.
pub(super) fn card_lines(words: &str) -> Vec<String> {
    const WIDE: usize = 72;
    const MOST: usize = 10;
    let (mut lines, mut over): (Vec<String>, String) = (Vec::new(), String::new());
    for line in words.lines().map(|l| unmarked(l.trim()).trim()) {
        if !over.is_empty() && !line.starts_with(char::is_lowercase) {
            lines.push(std::mem::take(&mut over));
        }
        let line = format!("{over} {line}");
        let mut own = pedia::wrap(line.trim(), WIDE);
        own.retain(|l| !l.is_empty());
        over = if own.len() > 1 {
            own.pop().unwrap_or_default()
        } else {
            String::new()
        };
        lines.extend(own);
    }
    lines.extend(Some(over).filter(|l| !l.is_empty()));
    if lines.len() > MOST {
        lines.truncate(MOST);
        lines[MOST - 1].push_str(" …");
    }
    lines
}

/// "The Tribe" of a scenario's name table, before a unit: "Tribe Gallic Warriors".
pub(super) fn without_article(adjective: &str) -> &str {
    let (first, rest) = adjective.split_once(' ').unwrap_or(("", adjective));
    if first.eq_ignore_ascii_case("the") {
        rest.trim_start()
    } else {
        adjective
    }
}

/// A unit with whose it is, "Vandal Horsemen". A type that names the civ itself says it once: "Sea
/// Peoples", "Hun Archer", and "West Roman Warship" for the West Romans' Roman Warship.
pub(super) fn owned(adjective: &str, unit: &str) -> String {
    if adjective.is_empty() {
        return unit.into();
    }
    if unit.to_lowercase().starts_with(&adjective.to_lowercase()) {
        return unit.into();
    }
    let last = adjective.rsplit(' ').next().unwrap_or(adjective);
    match unit.split_once(' ') {
        Some((first, rest)) if first.eq_ignore_ascii_case(last) => format!("{adjective} {rest}"),
        _ => format!("{adjective} {unit}"),
    }
}

/// What an entry weighs against the others: cities before wars and treaties, before the fights of the one followed
/// (`own`), before his armies, before what others fight about.
pub(super) fn worth(kind: &EventKind, weight: i32, own: bool) -> i32 {
    let own = 50 * i32::from(own);
    match kind {
        EventKind::City(..) => 100 + weight + own,
        EventKind::Pact(..) => 90 + own,
        EventKind::Battle(..) => 10 + weight + own,
        EventKind::Army(..) => 5 + own,
    }
}

/// Who won `n` attacks on one place, `won` of them, in which `fell` defenders fell: whoever lost less, or the attacker
/// when he takes the city.
pub(super) fn attacker_wins(n: usize, won: usize, fell: usize, taken: bool) -> bool {
    taken || fell > n - won
}

/// Puts the entries that no scene shows between those that one does, in the order of the round, `most` in all: those
/// that weigh most.
pub(super) fn list_the_others(mut entries: Entries, most: usize, beats: &mut Vec<Beat>) {
    let mut order = std::mem::take(&mut entries.order).into_iter();
    let mut rest: Vec<Listed> = entries.items.into_iter().filter(|l| !l.shown).collect();
    rest.sort_by_key(|l| std::cmp::Reverse(l.worth));
    rest.truncate(most.saturating_sub(order.len()));
    rest.sort_by_key(|l| l.step);
    let mut rest = rest.into_iter().peekable();
    let mut until = |step: usize, beats: &mut Vec<Beat>| {
        while let Some(mut listed) = rest.next_if(|l| l.step <= step) {
            listed.item.decide();
            beats.push(Beat::List(listed.item));
        }
    };
    for beat in std::mem::take(beats) {
        if matches!(beat, Beat::List(_)) {
            until(order.next().unwrap_or(0), beats);
        }
        beats.push(beat);
    }
    until(usize::MAX, beats);
}

/// Something worth telling, at one step of the round.
#[derive(Debug, Clone)]
pub(super) struct Event {
    pub(super) step: usize,
    pub(super) at: (u16, u16),
    pub(super) weight: i32,
    pub(super) kind: EventKind,
}

impl Event {
    pub(super) fn fight(&self) -> Option<&Fight> {
        match &self.kind {
            EventKind::Battle(f, _) => Some(f),
            _ => None,
        }
    }
}

#[derive(Debug, Clone)]
pub(super) enum EventKind {
    Battle(Fight, Vec<usize>),
    City(Option<u8>, Option<u8>, String),
    /// So many units of a civ close in on a city.
    Army(u8, usize, String),
    /// Two civs, the first one's doing, stand otherwise to each other.
    Pact(u8, u8, Standing),
}

/// An entry for the list of events, at one step of the round.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Listed {
    pub(super) step: usize,
    pub(super) item: Item,
    /// What it weighs against the others when there are too many.
    pub(super) worth: i32,
    /// A scene shows it.
    pub(super) shown: bool,
}

/// The entries that a round brings.
#[derive(Default)]
pub(super) struct Entries {
    pub(super) items: Vec<Listed>,
    /// The entry of each battle, by its step: those of one place and pair of civs have one together.
    pub(super) battles: BTreeMap<usize, usize>,
    /// The steps of those that scenes show, in the order they are told.
    pub(super) order: Vec<usize>,
}

impl Entries {
    /// The entry of an event that a scene is about to show, the first time.
    pub(super) fn show(&mut self, e: &Event) -> Option<Beat> {
        let i = match e.kind {
            EventKind::Battle(..) => *self.battles.get(&e.step)?,
            _ => (self.items.iter()).position(|l| {
                l.step == e.step && l.item.sign != Sign::Fight && l.item.at == Some(e.at)
            })?,
        };
        let listed = self.items.get_mut(i).filter(|l| !l.shown)?;
        listed.shown = true;
        self.order.push(listed.step);
        Some(Beat::List(listed.item.clone()))
    }

    /// Whether no later one of these battles belongs to the same entry.
    pub(super) fn last_of(&self, step: usize, told: &[usize]) -> bool {
        let entry = self.battles.get(&step);
        !(told.iter()).any(|t| *t > step && self.battles.get(t) == entry)
    }
}

/// The places a round is told at, so many at most, in the order of what happened there. The weightiest is chosen first;
/// what lies around it belongs to its scene. In a recorded game what the played side does comes before all else.
fn places(mut rest: Vec<&Event>, most: usize, played: Option<u8>) -> Vec<Vec<&Event>> {
    let mut scenes: Vec<Vec<&Event>> = Vec::new();
    while scenes.len() < most {
        let worth = |m: &&Event| {
            let part = rest.iter().filter(|e| around(m.at, e.at));
            let weight = m.weight * 3 + part.map(|e| e.weight).sum::<i32>().min(30);
            (played.is_some_and(|civ| m.kind.is_by(civ)), weight)
        };
        let Some(middle) = rest.iter().max_by_key(|e| worth(e)).map(|e| e.at) else {
            break;
        };
        let (here, other) = rest.into_iter().partition(|e| around(middle, e.at));
        rest = other;
        scenes.push(here);
    }
    scenes.sort_by_key(|s| s.first().map_or(0, |e| e.step));
    scenes
}

impl EventKind {
    /// Whether it is the civ's own doing.
    fn is_by(&self, civ: u8) -> bool {
        match self {
            Self::Battle(fight, _) => fight.attacker.0 == civ,
            Self::City(_, to, _) => *to == Some(civ),
            Self::Army(owner, ..) => *owner == civ,
            Self::Pact(by, ..) => *by == civ,
        }
    }
}

impl Speed {
    /// Entries of a round in the list of events, those of its scenes among them.
    pub(super) fn entries(self) -> usize {
        match self {
            Self::Slow => 16,
            Self::Normal => 12,
            Self::Fast => 8,
            Self::Fastest => 5,
        }
    }

    /// Scenes told of a round, and battles told in full in each.
    fn scenes(self) -> (usize, usize) {
        match self {
            Self::Slow => (8, 4),
            Self::Normal => (4, 2),
            Self::Fast => (1, 1),
            Self::Fastest => (0, 0),
        }
    }

    /// The rounds from one card to the next.
    fn card_every(self) -> u32 {
        match self {
            Self::Slow | Self::Normal => 1,
            Self::Fast => 5,
            Self::Fastest => 10,
        }
    }

    fn lasts(self, seconds: f64) -> Duration {
        let factor = match self {
            Self::Slow => 1.7,
            Self::Normal => 1.,
            Self::Fast => 0.6,
            Self::Fastest => 0.4,
        };
        Duration::from_secs_f64(seconds * factor)
    }
}

impl Client {
    /// Sets the stage as the game stands, and forgets what was still to be told.
    pub(super) fn open_show(&mut self) {
        // Under the turn it belongs to, before the head line goes on.
        self.list_the_rest();
        self.set_stage();
        self.set_head();
        let Some(w) = self.watch.as_mut() else { return };
        let show = &mut w.show;
        show.beats.clear();
        show.steps.clear();
        (show.now, show.caption, show.card) = (None, None, None);
        if show.opening.is_empty() {
            let table = show.head.table.iter();
            show.opening = table.filter_map(|r| Some((r.0, r.3?))).collect();
        }
    }

    /// The stage has the units and cities of all maps, their places with the map in it.
    fn set_stage(&mut self) {
        let Some(v) = self.whole_view() else { return };
        let places: BTreeMap<usize, u16> = v.unit_stack.iter().copied().collect();
        let pieces = v.observation.units.iter().map(|u| Piece {
            slot: u.index,
            kind: u.type_id,
            owner: u.owner,
            at: (u.x, u.y),
            place: places.get(&u.index).copied().unwrap_or(u16::MAX),
        });
        let towns = v.observation.cities.iter().map(|c| Town {
            name: c.name.clone(),
            owner: c.owner,
            at: (c.x, c.y),
            size: c.size,
        });
        let (pieces, towns) = (pieces.collect(), towns.collect());
        if let Some(w) = self.watch.as_mut() {
            (w.show.pieces, w.show.towns) = (pieces, towns);
        }
    }

    fn set_head(&mut self) {
        let (Some(v), Some(l)) = (self.view(), &self.loaded) else {
            return;
        };
        let turn = v.observation.turn;
        let when = dated(self.date_label(&v.observation), turn);
        let table = (l.session)
            .watched_table(result::installed_rule(&self.home))
            .into_iter()
            .map(|(civ, cities, own)| (civ, l.session.watched_name(civ), cities, own))
            .collect();
        if let Some(w) = self.watch.as_mut() {
            w.show.head = Head { when, table };
        }
    }

    pub(super) fn show_tick(&mut self) {
        let Some(w) = self.watch.as_mut() else { return };
        let clock = w.clock;
        // Entries for the list alone are something told as well: at the fastest speed there is nothing else.
        let told = !w.show.idle();
        if let Some((beat, t)) = w.show.beat(clock) {
            if matches!(beat, Beat::Pan(..)) {
                let ((x, y), (to_x, to_y)) = w.show.pan;
                let t = ease(t);
                self.pan = (x + (to_x - x) * t, y + (to_y - y) * t);
                self.snap_pan();
            }
            if t < 1. {
                return;
            }
        }
        // With the last beat over, the result of a deadline has its moment before the game goes on.
        if !self.next_beat() && !told {
            self.play_on();
        }
    }

    /// Ends the beat on the screen and begins the next; false when all is told.
    fn next_beat(&mut self) -> bool {
        let Some(w) = self.watch.as_mut() else {
            return false;
        };
        if let Some((beat, ..)) = w.show.now.take() {
            w.show.apply(&beat);
        }
        let beat = loop {
            match w.show.beats.pop_front() {
                None => return false,
                Some(Beat::List(item)) => self.chronicle.push(&w.show.head.when, item),
                Some(Beat::Decide) => self.chronicle.decide(),
                Some(Beat::Sound(name)) => self.hearing.cue(Cue::Own(name)),
                Some(beat) => break beat,
            }
        };
        let (speed, clock) = (w.speed, w.clock);
        self.hear_beat(&beat);
        let seconds = match &beat {
            Beat::Pan(at, loose) => {
                let Some(seconds) = self.aim(*at, *loose) else {
                    // It is in sight already.
                    return self.next_beat();
                };
                seconds
            }
            Beat::March(_) => 0.7,
            Beat::Attack(_) => 1.7,
            Beat::Outcome(..) => 1.5,
            Beat::City(..) => 2.4,
            Beat::Say(..) => 1.9,
            Beat::Card(_, lines) => 3. + 0.5 * lines.len() as f64,
            Beat::List(_) | Beat::Decide | Beat::Sound(_) => 0.,
        };
        let caption = self.caption_of(&beat);
        let Some(w) = self.watch.as_mut() else {
            return false;
        };
        let show = &mut w.show;
        match &beat {
            Beat::Card(title, lines) => {
                show.card = Some((title.clone(), lines.clone()));
                show.caption = None;
            }
            // The city is shown in its new owner's colour as soon as it is told.
            Beat::City(..) => {
                show.apply(&beat);
                (show.card, show.caption) = (None, caption);
            }
            _ => (show.card, show.caption) = (None, caption),
        }
        show.now = Some((beat, clock, speed.lasts(seconds)));
        true
    }

    /// What is still to be told of a round goes into the list at once.
    pub(super) fn list_the_rest(&mut self) {
        let Some(w) = self.watch.as_mut() else { return };
        for beat in std::mem::take(&mut w.show.beats) {
            match beat {
                Beat::List(item) => self.chronicle.push(&w.show.head.when, item),
                Beat::Decide => self.chronicle.decide(),
                _ => {}
            }
        }
    }

    /// The camera goes to a place at once, if it is not well in sight already.
    pub(super) fn show_place(&mut self, at: (u16, u16)) {
        if self.aim(at, false).is_some() {
            if let Some(w) = &self.watch {
                self.pan = w.show.pan.1;
            }
        }
    }

    /// One thing to see, at once: the way there and the marches are cut short.
    pub(super) fn show_step(&mut self) {
        for _ in 0..200 {
            if !self.next_beat() {
                self.play_on();
                continue;
            }
            let Some(w) = self.watch.as_mut() else { return };
            match &w.show.now {
                Some((Beat::Pan(..), ..)) => {
                    self.pan = w.show.pan.1;
                    self.snap_pan();
                }
                Some((Beat::March(_), ..)) => {}
                _ => return,
            }
        }
    }

    /// Puts the camera on a tile, at once.
    pub(super) fn look_at(&mut self, at: (u16, u16)) {
        let (x, y) = self.show_map_of(at);
        self.center_on(x, y);
        // The action lies in the upper part: the captions have the lower one.
        let (_, my, _, mh) = self.map_rect();
        self.pan.1 += my + mh * 0.44 - self.anchor().1;
        self.keep_on_map();
        self.snap_pan();
    }

    #[cfg(test)]
    pub(super) fn glides_for_tests(&self) -> bool {
        let now = self.watch.as_ref().and_then(|w| w.show.now.as_ref());
        matches!(now, Some((Beat::Pan(..), ..)))
    }

    /// The camera was put here: a glide on its way ends, and the next scene may take it elsewhere.
    pub(in crate::client) fn stay_here(&mut self) {
        let pan = self.pan;
        if let Some(w) = self.watch.as_mut() {
            w.show.pan = (pan, pan);
        }
    }

    /// Aims the camera at a tile; the seconds it takes, or nothing when it is well in sight.
    fn aim(&mut self, at: (u16, u16), loose: bool) -> Option<f64> {
        // While the map is dragged, the hand has it.
        if self.held() || self.comfortably_in_view(at, loose) {
            return None;
        }
        let from = self.pan;
        let shown = self.map_shown;
        self.look_at(at);
        if self.map_shown != shown {
            // To another map there is no way to glide.
            return None;
        }
        let to = std::mem::replace(&mut self.pan, from);
        if to == from {
            return None;
        }
        let far = (to.0 - from.0).hypot(to.1 - from.1);
        if let Some(w) = self.watch.as_mut() {
            w.show.pan = (from, to);
        }
        Some((far / 900.).clamp(0.8, 2.))
    }

    #[cfg(test)]
    pub(in crate::client) fn look_at_for_tests(&mut self, at: (u16, u16)) {
        self.look_at(at);
    }

    /// Moves the picture back so that no land's end shows, where the map is large enough.
    pub(super) fn keep_on_map(&mut self) {
        let Some(v) = self.view() else { return };
        let (mx, my, mw, mh) = self.map_rect();
        let z = self.zoom;
        // The outermost half tiles are cut off with it: their corners are black.
        let (top, bottom) = (0., (f64::from(v.observation.h) - 1.) * 16. * z);
        if bottom > mh {
            let (low, high) = (my + mh - bottom, my + self.head_height() - top);
            self.pan.1 = self.pan.1.clamp(low.min(high), high);
        }
        let right = (f64::from(v.observation.w2) - 1.) * 32. * z;
        if !v.observation.wraps && right > mw {
            self.pan.0 = self.pan.0.clamp(mx + mw - right, mx);
        }
    }

    /// Plays the game on, a slice at a time, until a round is over and can be told.
    fn play_on(&mut self) {
        if (self.watch.as_ref()).is_some_and(|w| w.played.as_ref().is_some_and(|p| p.ended())) {
            return self.tell_replay_end();
        }
        if let Some(w) = self.watch.as_mut() {
            w.travel.heed = false;
        }
        let begun = Instant::now();
        let fastest = self
            .watch
            .as_ref()
            .is_some_and(|w| w.speed == Speed::Fastest);
        if self.watch.as_ref().is_some_and(|w| w.show.steps.is_empty()) {
            self.set_stage();
            self.set_head();
        }
        if !self.play_round(begun) {
            return;
        }
        self.refresh();
        self.active = None;
        self.tell_round();
        if fastest {
            self.set_stage();
        }
    }

    /// Plays until a round is over, or `begun` lies too long back: then false, and the round goes on at the next call.
    pub(super) fn play_round(&mut self, begun: Instant) -> bool {
        let since = Instant::now();
        loop {
            let (Some(l), Some(w)) = (self.loaded.as_mut(), self.watch.as_mut()) else {
                return false;
            };
            let step = match w.played.as_mut() {
                Some(played) => played.step(&mut l.session),
                None => l.session.watch_step(),
            };
            // A recorded game can end anywhere in a round.
            let over = step.as_ref().is_none_or(|s| s.civ.is_none())
                || w.played.as_ref().is_some_and(|p| p.ended());
            w.show.steps.extend(step);
            // The session drops a round's texts at its close, and a fast computer plays all of a round in one go.
            if l.session.event_serial() > self.event_seen {
                if let Some(v) = self.view() {
                    self.sync_event_boxes(&v);
                }
            }
            self.hear_scenario();
            let Some(w) = self.watch.as_mut() else {
                return false;
            };
            let late = begun.elapsed() >= WORK;
            if over || late {
                w.travel.worked(since.elapsed(), over);
                return over;
            }
        }
    }

    /// Keeps what became of the cities in the round just played, and lists what weighs most as the fastest speed does; no
    /// scene shows it.
    pub(super) fn log_round(&mut self) {
        let Some(w) = self.watch.as_mut() else { return };
        w.show.rounds += 1;
        let steps = std::mem::take(&mut w.show.steps);
        let follow = w.follow;
        let entries = self.entries_of(&self.events_of(&steps), follow);
        let mut beats = Vec::new();
        list_the_others(entries, Speed::Fastest.entries(), &mut beats);
        if let Some(w) = self.watch.as_mut() {
            w.show.beats.extend(beats);
        }
        let turn = self.view().map_or(0, |v| v.observation.turn);
        for sight in steps.iter().flat_map(|s| &s.sights) {
            if let Sight::City { name, from, to, .. } = sight {
                self.notice_log
                    .push((turn - 1, self.city_line(*from, *to, name)));
            }
        }
        self.notice_turn = Some(turn);
    }

    /// Turns the round just played into scenes, messages and a card.
    pub(super) fn tell_round(&mut self) {
        let Some(w) = self.watch.as_mut() else { return };
        let steps = std::mem::take(&mut w.show.steps);
        w.show.rounds += 1;
        (w.show.caption, w.show.card) = (None, None);
        let (mut speed, follow, rounds) = (w.speed, w.follow, w.show.rounds);
        let listed = w.told == Told::List;
        if w.travel.heed && speed == Speed::Fastest {
            speed = Speed::Normal;
        }
        let events = self.events_of(&steps);
        let turn = self.view().map_or(0, |v| v.observation.turn);
        let (mut won, mut lost) = (Vec::new(), Vec::new());
        for e in &events {
            let EventKind::City(from, to, name) = &e.kind else {
                continue;
            };
            let line = self.city_line(*from, *to, name);
            self.notice_log.push((turn - 1, line));
            let named = |civ: &Option<u8>| civ.map(|c| Side::new(&self.civ_words(c).0).the());
            match follow {
                Follow::Civ(c) if *to == Some(c) => won.push(match named(from) {
                    Some(from) => format!("{name} from {from}"),
                    None => format!("{name}, founded"),
                }),
                Follow::Civ(c) if *from == Some(c) => lost.push(match named(to) {
                    Some(to) => format!("{name} to {to}"),
                    None => format!("{name}, destroyed"),
                }),
                _ => {}
            }
        }
        // The figures shown are one civ's; the notices of its cities would read as everybody's.
        self.notice_turn = Some(turn);
        let mut entries = self.entries_of(&events, follow);
        let mut beats = self.scenes(&steps, &events, speed, follow, &mut entries);
        list_the_others(entries, speed.entries(), &mut beats);
        if rounds.is_multiple_of(speed.card_every()) {
            let card = self.card(follow, &won, &lost, &events);
            match (card, follow) {
                // The list has the cities already: only how the one followed stands is new.
                (Some(Beat::Card(_, lines)), _) if listed => {
                    let civ = match follow {
                        Follow::Civ(civ) => Some(civ),
                        _ => None,
                    };
                    let words = lines.last().cloned().unwrap_or_default();
                    let mut parts = vec![plain(words)];
                    if let Some(civ) = civ {
                        parts.insert(0, plain(": "));
                        parts.insert(0, of(civ, self.civ_words(civ).0));
                    }
                    beats.push(Beat::List(Item {
                        each: Vec::new(),
                        sign: Sign::Sum,
                        civ,
                        at: None,
                        parts,
                        then: None,
                        whole: None,
                    }));
                }
                (card, _) => beats.extend(card),
            }
        }
        if speed == Speed::Fastest {
            self.hear_events(&events);
            // One of the followed side's, if there is any.
            let taken = || events.iter().filter(|e| e.weight == 12);
            let own = taken().rfind(|e| self.concerns(e, follow));
            // Nothing glides at this speed: the camera is there.
            if let Some(at) = own.map(|e| e.at) {
                if !self.held() && !self.comfortably_in_view(at, true) {
                    self.look_at(at);
                }
            }
            let last = own.or(taken().next_back());
            if let Some(EventKind::City(from, to, name)) = last.map(|e| &e.kind) {
                let caption = (to.unwrap_or(0), self.city_line(*from, *to, name));
                if let Some(w) = self.watch.as_mut() {
                    w.show.caption = Some(caption);
                }
            }
        }
        if let Some(w) = self.watch.as_mut() {
            w.show.beats.extend(beats);
        }
    }

    /// A scenario event's words, as a card after the round it came with; it is in the log at once.
    pub(in crate::client) fn tell_event(&mut self, words: &str) {
        let lines = card_lines(words);
        if !lines.is_empty() {
            let words = lines.join(" ");
            // The place is that of the first city it names.
            let at = self.named_place(&words);
            let item = Item::new(Sign::Event, None, at, coloured(&words, &self.known_names()));
            if let Some(w) = self.watch.as_mut() {
                w.show.beats.push_back(Beat::List(item));
            }
        }
        if let Some(w) = self.watch.as_mut() {
            let told = w.speed != Speed::Fastest || w.travel.heed;
            if told && w.travel.goal.is_none() && !lines.is_empty() {
                w.show.beats.push_back(Beat::Card(String::new(), lines));
            }
        }
    }

    /// A sound of the scenario's, before the words that come with it.
    pub(in crate::client) fn tell_sound(&mut self, name: String) {
        if let Some(w) = self.watch.as_mut() {
            w.show.beats.push_back(Beat::Sound(name));
        }
    }

    pub(in crate::client) fn at_the_fastest(&self) -> bool {
        (self.watch.as_ref()).is_some_and(|w| w.speed == Speed::Fastest)
    }

    /// The noise of what is shown now, if it is in the picture.
    fn hear_beat(&mut self, beat: &Beat) {
        let (at, cue) = match beat {
            Beat::March(ways) => match ways.first() {
                Some(way) => (way.2, Cue::Step(false)),
                None => return,
            },
            Beat::Attack(f) => (f.at, self.noise_of(f, false)),
            Beat::Outcome(f, _) => (f.at, self.noise_of(f, true)),
            Beat::City(at, Some(_), _) => (*at, Cue::CityFalls),
            _ => return,
        };
        if self.place_in_sight(at) {
            self.hearing.cue(cue);
        }
    }

    /// A fight as it is announced, or its end.
    fn noise_of(&self, f: &Fight, end: bool) -> Cue {
        let in_city = (self.watch.as_ref()).is_some_and(|w| w.show.town(f.at).is_some());
        Cue::Fight(crate::client::sound::Fight {
            attacker: f.attacker.1,
            defender: Some(f.defender.1),
            won: end.then_some(f.won),
            in_city,
            end,
        })
    }

    /// The fastest speed shows no scene: what lies in the picture is heard, as much of it as there is room for.
    fn hear_events(&mut self, events: &[Event]) {
        for e in events {
            let cue = match &e.kind {
                EventKind::Battle(f, _) => self.noise_of(f, false),
                EventKind::City(Some(_), Some(_), _) => Cue::CityFalls,
                _ => continue,
            };
            if self.place_in_sight(e.at) {
                self.hearing.cue(cue);
            }
        }
    }

    /// Plural and adjective, as it stands before a unit.
    pub(in crate::client) fn civ_words(&self, civ: u8) -> (String, String) {
        let names = self.loaded.as_ref().map(|l| l.session.names_of(civ));
        let names = names.map(|n| (n.plural, n.adjective)).unwrap_or_default();
        let adjective = result::adjective_of(&names.0, &names.1);
        (names.0, without_article(&adjective).into())
    }

    fn city_line(&self, from: Option<u8>, to: Option<u8>, name: &str) -> String {
        let side = |civ: u8| Side::new(&self.civ_words(civ).0);
        match (from, to) {
            (Some(from), Some(to)) => {
                format!("{} {name} from {}", side(to).does("take"), side(from).the())
            }
            (None, Some(to)) => format!("{} {name}", side(to).does("found")),
            (Some(from), None) => format!("{name} of {} is destroyed", side(from).the()),
            (None, None) => String::new(),
        }
    }

    fn events_of(&self, steps: &[WatchStep]) -> Vec<Event> {
        let Some(show) = self.watch.as_ref().map(|w| &w.show) else {
            return Vec::new();
        };
        let mut out = Vec::new();
        // By civ and city: the last step of its armed units nearby, and which.
        let mut near: BTreeMap<_, (usize, Vec<usize>)> = BTreeMap::new();
        let rules = self.loaded.as_ref().map(|l| &l.resources.rules);
        for (step, s) in steps.iter().enumerate() {
            let gone: Vec<usize> = (s.sights.iter())
                .filter_map(|s| match s {
                    Sight::Gone { unit, .. } => Some(*unit),
                    _ => None,
                })
                .collect();
            for sight in &s.sights {
                match sight {
                    Sight::Battle {
                        attacker,
                        defender,
                        from,
                        at,
                        won,
                        fell,
                    } => out.push(Event {
                        step,
                        at: *at,
                        weight: 4 + i32::from(show.town(*at).is_some()),
                        kind: EventKind::Battle(
                            Fight {
                                attacker: *attacker,
                                defender: *defender,
                                from: *from,
                                at: *at,
                                won: *won,
                                fell: *fell,
                            },
                            gone.clone(),
                        ),
                    }),
                    Sight::City { name, at, from, to } => out.push(Event {
                        step,
                        at: *at,
                        weight: match (from, to) {
                            (Some(_), Some(_)) => 12,
                            (Some(_), None) => 9,
                            _ => 1,
                        },
                        kind: EventKind::City(*from, *to, name.clone()),
                    }),
                    Sight::Moved {
                        unit,
                        kind,
                        owner,
                        to,
                        ..
                    } => {
                        let armed = rules
                            .and_then(|r| r.unit_attack(usize::from(*kind)))
                            .unwrap_or(0)
                            > 1;
                        let foreign = show.towns.iter().filter(|t| t.owner != *owner);
                        let close = foreign.filter(|t| armed && distance(t.at, *to) <= 3);
                        for t in close {
                            let army = near.entry((*owner, t.at)).or_default();
                            army.0 = step;
                            if !army.1.contains(unit) {
                                army.1.push(*unit);
                            }
                        }
                    }
                    Sight::Gone { .. } => {}
                    Sight::Pact { by, with, now } => {
                        let of = |civ: u8| show.towns.iter().find(|t| t.owner == civ);
                        let Some(town) = of(*with).or(of(*by)) else {
                            continue;
                        };
                        out.push(Event {
                            step,
                            at: town.at,
                            weight: 3,
                            kind: EventKind::Pact(*by, *with, *now),
                        });
                    }
                }
            }
        }
        for ((civ, at), (step, units)) in near {
            if units.len() >= ARMY {
                let name = show.town(at).map(|t| t.name.clone()).unwrap_or_default();
                out.push(Event {
                    step,
                    at,
                    weight: 2,
                    kind: EventKind::Army(civ, units.len(), name),
                });
            }
        }
        out.sort_by_key(|e| e.step);
        out
    }

    /// Whether the follower cares: his own things, or for "here" what is on the screen.
    fn concerns(&self, e: &Event, follow: Follow) -> bool {
        let Follow::Civ(civ) = follow else {
            return follow == Follow::Everybody || self.comfortably_in_view(e.at, true);
        };
        match &e.kind {
            EventKind::Battle(f, _) => f.attacker.0 == civ || f.defender.0 == civ,
            EventKind::City(from, to, _) => *from == Some(civ) || *to == Some(civ),
            EventKind::Pact(by, with, _) => *by == civ || *with == civ,
            EventKind::Army(owner, ..) => {
                let show = self.watch.as_ref().map(|w| &w.show);
                *owner == civ
                    || show
                        .and_then(|s| s.town(e.at))
                        .is_some_and(|t| t.owner == civ)
            }
        }
    }

    fn scenes(
        &self,
        steps: &[WatchStep],
        events: &[Event],
        speed: Speed,
        follow: Follow,
        entries: &mut Entries,
    ) -> Vec<Beat> {
        let (most, battles) = speed.scenes();
        let told = (events.iter())
            .filter(|e| e.weight > 1 && !matches!(e.kind, EventKind::Pact(..)))
            .filter(|e| self.concerns(e, follow));
        let scenes = places(told.collect(), most, self.played_side());
        let mut beats = Vec::new();
        let mut gone_before: Vec<usize> = Vec::new();
        for scene in scenes {
            self.scene(
                steps,
                &scene,
                battles,
                &mut gone_before,
                &mut beats,
                entries,
            );
        }
        beats
    }

    fn scene(
        &self,
        steps: &[WatchStep],
        scene: &[&Event],
        battles: usize,
        gone_before: &mut Vec<usize>,
        beats: &mut Vec<Beat>,
        entries: &mut Entries,
    ) {
        let Some(top) = scene.iter().max_by_key(|e| e.weight) else {
            return;
        };
        // The battles told in full: first those for a city that falls, then the played side's own, then the weightiest.
        let played = self.played_side();
        let own = |e: &Event| played.is_some_and(|civ| e.kind.is_by(civ));
        let falls = |at: (u16, u16)| {
            let mut cities = scene.iter().filter(|e| e.at == at);
            cities.any(|e| matches!(e.kind, EventKind::City(..)))
        };
        let mut fights: Vec<&&Event> = (scene.iter())
            .filter(|e| matches!(e.kind, EventKind::Battle(..)))
            .collect();
        fights.sort_by_key(|e| (!falls(e.at), !own(e), -e.weight, std::cmp::Reverse(e.step)));
        let count = fights.len();
        let told: Vec<usize> = fights.iter().take(battles).map(|e| e.step).collect();
        let army = scene.len() == 1 || count == 0;
        // The list says it at each place.
        let listed = self.list_shown();
        let more = (count > told.len() && !listed)
            .then(|| self.sum_up(scene))
            .flatten();
        beats.push(Beat::Pan(top.at, false));
        let mut from = 0;
        for e in scene {
            let full = match e.kind {
                EventKind::Battle(..) => told.contains(&e.step),
                EventKind::City(..) => true,
                EventKind::Army(..) => army,
                EventKind::Pact(..) => false,
            };
            if !full {
                continue;
            }
            let (ways, mut gone) = self.marches(steps, from, e.step, top.at);
            gone_before.append(&mut gone);
            if !ways.is_empty() {
                beats.push(Beat::March(ways));
            }
            from = e.step;
            beats.push(Beat::Pan(e.at, true));
            beats.extend(entries.show(e));
            match &e.kind {
                EventKind::Battle(fight, fallen) => {
                    beats.push(Beat::Attack(fight.clone()));
                    let mut off = fallen.clone();
                    off.append(gone_before);
                    if entries.last_of(e.step, &told) {
                        beats.push(Beat::Decide);
                    }
                    beats.push(Beat::Outcome(fight.clone(), off));
                }
                EventKind::City(old, new, name) => {
                    beats.push(Beat::City(e.at, *new, self.city_line(*old, *new, name)));
                    // Whoever marched in stands there now.
                    from = e.step + 1;
                }
                EventKind::Army(civ, units, name) => {
                    let (_, adjective) = self.civ_words(*civ);
                    let line = format!("{units} {adjective} units close in on {name}");
                    beats.push(Beat::Say(*civ, line));
                }
                EventKind::Pact(..) => {}
            }
        }
        beats.extend(more);
    }

    /// A unit with whose it is, in its civ's colour.
    fn unit_part(&self, (civ, kind): (u8, u8)) -> Part {
        of(
            civ,
            owned(&self.civ_words(civ).1, &self.item_name(kind as i8)),
        )
    }

    /// " at Lutetia", " near Lutetia", or nothing where no city is.
    fn place_parts(&self, at: (u16, u16)) -> Vec<Part> {
        let towns = self.known_towns();
        let near = towns.iter().map(|t| (distance(t.at, at), t));
        let near = near.filter(|n| n.0 <= 5).min_by_key(|n| n.0);
        let (word, town) = match near {
            Some((_, t)) if t.at == at => (" at ", t),
            Some((_, t)) => (" near ", t),
            None => return Vec::new(),
        };
        vec![plain(word), of(town.owner, town.name.as_str())]
    }

    /// The entries that a round's events make. Attacks of one civ on another at one place are one entry.
    pub(super) fn entries_of(&self, events: &[Event], follow: Follow) -> Entries {
        let mut out = Entries::default();
        let mut fights: BTreeMap<_, (i32, Vec<(usize, &Fight)>)> = BTreeMap::new();
        for e in events {
            let side = |civ: u8| Side::new(&self.civ_words(civ).0);
            let worth = worth(&e.kind, e.weight, self.concerns(e, follow));
            let entry = |sign, civ: Option<u8>, parts| Item {
                each: Vec::new(),
                sign,
                civ,
                at: Some(e.at),
                parts,
                then: None,
                whole: None,
            };
            let item = match &e.kind {
                EventKind::Battle(f, _) => {
                    let key = (f.attacker.0, f.defender.0, f.at);
                    let all = fights.entry(key).or_default();
                    all.0 = all.0.max(worth);
                    all.1.push((e.step, f));
                    continue;
                }
                EventKind::City(Some(from), Some(to), name) => {
                    let (by, of_whom) = (side(*to), side(*from));
                    let parts = vec![
                        of(*to, by.named.as_str()).bold(),
                        plain(format!(" {} ", by.verb("take"))),
                        of(*to, name.as_str()),
                        plain(of_whom.between(" from ")),
                        of(*from, of_whom.named),
                    ];
                    entry(Sign::Taken, Some(*to), parts)
                }
                EventKind::City(Some(from), None, name) => {
                    let whose = side(*from);
                    let parts = vec![
                        of(*from, name.as_str()),
                        plain(whose.between(" of ")),
                        of(*from, whose.named),
                        plain(" is destroyed"),
                    ];
                    entry(Sign::Destroyed, Some(*from), parts)
                }
                EventKind::City(..) => continue,
                EventKind::Army(civ, units, name) => {
                    let show = self.watch.as_ref().map(|w| &w.show);
                    let owner = show.and_then(|s| s.town(e.at)).map_or(0, |t| t.owner);
                    let parts = vec![
                        of(*civ, format!("{units} {} units", self.civ_words(*civ).1)),
                        plain(" close in on "),
                        of(owner, name.as_str()),
                    ];
                    entry(Sign::March, Some(*civ), parts)
                }
                EventKind::Pact(by, with, now) => {
                    let (one, other) = (side(*by), side(*with));
                    let (first, second) = (of(*by, one.named.as_str()), of(*with, &*other.named));
                    let join = |verb: &str, words: &str| {
                        let words = other.between(words);
                        vec![
                            first.clone(),
                            plain(format!(" {}{words}", one.verb(verb))),
                            second.clone(),
                        ]
                    };
                    match now {
                        Standing::War => entry(Sign::War, Some(*by), join("go", " to war with ")),
                        Standing::CeaseFire => entry(
                            Sign::Treaty,
                            Some(*by),
                            join("agree", " on a cease-fire with "),
                        ),
                        Standing::Peace => {
                            entry(Sign::Treaty, Some(*by), join("make", " peace with "))
                        }
                        Standing::Alliance => {
                            entry(Sign::Treaty, Some(*by), join("form", " an alliance with "))
                        }
                    }
                }
            };
            out.items.push(Listed {
                step: e.step,
                item,
                worth,
                shown: false,
            });
        }
        for ((by, on, at), (worth, all)) in fights {
            let Some((step, first)) = all.first() else {
                continue;
            };
            let place = self.place_parts(at);
            let (attacker, defender) = (
                self.unit_part(first.attacker),
                self.unit_part(first.defender),
            );
            let mut parts = vec![attacker.clone()];
            parts.push(plain(format!(" {} ", verb(&attacker.text, "attack"))));
            parts.push(defender.clone());
            parts.extend(place.iter().cloned());
            let won = all.iter().filter(|f| f.1.won).count();
            let (winner, words) = if let [(_, f)] = all.as_slice() {
                let (up, down, word) = if f.won {
                    (attacker, defender, "beat")
                } else {
                    (defender, attacker, "repel")
                };
                let mut words = vec![up.clone().bold()];
                words.push(plain(format!(" {} ", verb(&up.text, word))));
                words.push(down);
                words.extend(place);
                if f.fell > 1 {
                    words.push(plain(format!("; {} units fall", f.fell)));
                }
                (if f.won { by } else { on }, words)
            } else {
                // Whoever lost less won it, and who takes the city in the end.
                let (one, other) = (
                    Side::new(&self.civ_words(by).0),
                    Side::new(&self.civ_words(on).0),
                );
                let n = all.len();
                let fell: usize = all.iter().map(|f| f.1.fell).sum();
                let taken = |e: &Event| {
                    let to = match e.kind {
                        EventKind::City(_, to, _) => to,
                        _ => None,
                    };
                    e.at == at && to == Some(by)
                };
                let attack = attacker_wins(n, won, fell, events.iter().any(taken));
                let (up, civ, down, foe) = if attack {
                    (&one, by, &other, on)
                } else {
                    (&other, on, &one, by)
                };
                let word = if attack { "beat" } else { "hold off" };
                let mut words = vec![of(civ, up.named.as_str()).bold()];
                words.push(plain(format!(" {}{}", up.verb(word), down.between(" "))));
                words.push(of(foe, down.named.as_str()));
                words.extend(place);
                words.push(plain(
                    if attack && won * 2 <= n || !attack && won * 2 >= n {
                        // One was enough, or did not help.
                        format!(" after {n} attacks")
                    } else if attack {
                        format!(": {won} of {n} attacks won")
                    } else {
                        format!(": {} of {n} attacks fail", n - won)
                    },
                ));
                (civ, words)
            };
            for (step, _) in &all {
                out.battles.insert(*step, out.items.len());
            }
            let item = Item {
                each: Vec::new(),
                sign: Sign::Fight,
                civ: None,
                at: Some(at),
                parts,
                then: Some((winner, words)),
                whole: None,
            };
            out.items.push(Listed {
                step: *step,
                item,
                worth: worth + all.len().min(20) as i32,
                shown: false,
            });
        }
        out
    }

    /// The fighting of a scene in one line, for the pair of civs that fought most: what was taken,
    /// how many attacks, and who lost how much.
    fn sum_up(&self, scene: &[&Event]) -> Option<Beat> {
        let fights = || {
            scene.iter().filter_map(|e| match &e.kind {
                EventKind::Battle(f, _) => Some(f),
                _ => None,
            })
        };
        let mut pairs: BTreeMap<(u8, u8), usize> = BTreeMap::new();
        for f in fights() {
            *pairs.entry((f.attacker.0, f.defender.0)).or_default() += 1;
        }
        let ((by, on), attacks) = pairs.into_iter().max_by_key(|(_, n)| *n)?;
        if attacks < 2 {
            return None;
        }
        let theirs = || fights().filter(|f| (f.attacker.0, f.defender.0) == (by, on));
        let fell: usize = theirs().filter(|f| f.won).map(|f| f.fell).sum();
        let failed = theirs().filter(|f| !f.won).count();
        let taken: Vec<&str> = (scene.iter())
            .filter_map(|e| match &e.kind {
                EventKind::City(_, Some(to), name) if *to == by => Some(name.as_str()),
                _ => None,
            })
            .collect();
        let (by_side, other) = (Side::new(&self.civ_words(by).0), self.civ_words(on).0);
        let side = &by_side.named;
        let plural = |n: usize, word: &str| {
            let s = if n == 1 { "" } else { "s" };
            format!("{n} {word}{s}")
        };
        let head = if taken.is_empty() {
            format!("{} by {}", plural(attacks, "attack"), by_side.the())
        } else {
            let towns = taken.join(" and ");
            format!("{side} took {towns} · {}", plural(attacks, "attack"))
        };
        let line = format!(
            "{head} · {other} lost {}, {side} {failed}",
            plural(fell, "unit")
        );
        Some(Beat::Say(by, line))
    }

    /// The marches around a place between two steps, one way for each unit, and who fell meanwhile.
    fn marches(
        &self,
        steps: &[WatchStep],
        from: usize,
        to: usize,
        middle: (u16, u16),
    ) -> (Vec<March>, Vec<usize>) {
        let (mut ways, mut gone): (Vec<March>, Vec<usize>) = (Vec::new(), Vec::new());
        for sight in steps[from..to.max(from)].iter().flat_map(|s| &s.sights) {
            match sight {
                Sight::Moved { unit, from, to, .. }
                    if around(middle, *from) || around(middle, *to) =>
                {
                    match ways.iter_mut().find(|w| w.0 == *unit) {
                        Some(way) => way.2 = *to,
                        None => ways.push((*unit, *from, *to)),
                    }
                }
                Sight::Gone { unit, .. } => gone.push(*unit),
                _ => {}
            }
        }
        ways.retain(|w| w.1 != w.2);
        (ways, gone)
    }

    fn card(
        &self,
        follow: Follow,
        won: &[String],
        lost: &[String],
        events: &[Event],
    ) -> Option<Beat> {
        let (v, l) = (self.view()?, self.loaded.as_ref()?);
        let title = dated(self.date_label(&v.observation), v.observation.turn);
        let mut lines = Vec::new();
        let list = |names: &[String]| {
            let more = names.len().saturating_sub(3);
            let shown = names[..names.len().min(3)].join(", ");
            if more > 0 {
                format!("{shown} and {more} more")
            } else {
                shown
            }
        };
        let rule = result::installed_rule(&self.home);
        let table = l.session.watched_table(rule);
        match follow {
            Follow::Civ(civ) => {
                let (name, _) = self.civ_words(civ);
                for (words, cities) in [("lose", lost), ("gain", won)] {
                    if !cities.is_empty() {
                        lines.push(format!("{} {}", Side::new(&name).does(words), list(cities)));
                    }
                }
                if lines.is_empty() {
                    lines.push(format!("{name}: no city lost or won"));
                }
                let row = table.iter().find(|r| r.0 == civ);
                if let Some((_, cities, own)) = row {
                    let opening = self.watch.as_ref()?.show.opening.iter();
                    let first = opening.clone().find(|o| o.0 == civ).map(|o| o.1);
                    lines.push(match (own, first) {
                        (Some(own), Some(first)) => {
                            format!("{cities} cities · {own} objectives, {first} at the start")
                        }
                        _ => format!("{cities} cities"),
                    });
                }
            }
            _ => {
                let taken = events.iter().filter(|e| e.weight == 12).count();
                let fights = events
                    .iter()
                    .filter(|e| matches!(e.kind, EventKind::Battle(..)))
                    .count();
                lines.push(format!("{fights} battles, {taken} cities changed hands"));
            }
        }
        Some(Beat::Card(title, lines))
    }

    fn caption_of(&self, beat: &Beat) -> Option<Caption> {
        let show = &self.watch.as_ref()?.show;
        let unit =
            |(civ, kind): (u8, u8)| owned(&self.civ_words(civ).1, &self.item_name(kind as i8));
        match beat {
            Beat::Attack(f) => {
                let place = match (show.town(f.at), show.town_near(f.at, 5)) {
                    (Some(t), _) => format!(" at {}", t.name),
                    (None, Some(t)) => format!(" near {}", t.name),
                    _ => String::new(),
                };
                let line = format!(
                    "{} {}{place}",
                    does(&unit(f.attacker), "attack"),
                    unit(f.defender)
                );
                Some((f.attacker.0, line))
            }
            Beat::Outcome(f, _) if f.won => {
                let line = match f.fell {
                    0 | 1 => does(&unit(f.attacker), "win"),
                    n => format!("{}; {n} units fall", does(&unit(f.attacker), "win")),
                };
                Some((f.attacker.0, line))
            }
            Beat::Outcome(f, _) => {
                let line = format!("{}; the attack fails", does(&unit(f.defender), "hold"));
                Some((f.defender.0, line))
            }
            Beat::City(_, owner, line) => Some((owner.unwrap_or(0), line.clone())),
            Beat::Say(civ, line) => Some((*civ, line.clone())),
            Beat::Pan(..)
            | Beat::March(_)
            | Beat::Card(..)
            | Beat::List(_)
            | Beat::Decide
            | Beat::Sound(_) => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_the_played_side_does_is_told_first() {
        let fight = |step, by, against, at, weight| {
            let fight = Fight {
                attacker: (by, 1),
                defender: (against, 1),
                from: at,
                at,
                won: true,
                fell: 1,
            };
            let kind = EventKind::Battle(fight, Vec::new());
            Event {
                step,
                at,
                weight,
                kind,
            }
        };
        let city = |step, from, to, at| Event {
            step,
            at,
            weight: 12,
            kind: EventKind::City(Some(from), Some(to), "Rome".into()),
        };
        // Far from one another: a city the played side loses, an attack of its own, and one on it.
        let lost = city(3, 6, 5, (10, 10));
        let own = fight(1, 6, 5, (60, 10), 4);
        let on_it = fight(2, 5, 6, (10, 60), 5);
        let all = || vec![&lost, &own, &on_it];
        let steps = |most, played| -> Vec<usize> {
            let told = places(all(), most, played);
            told.iter().map(|s| s[0].step).collect()
        };
        assert_eq!(steps(1, None), [3], "the weightiest");
        assert_eq!(steps(1, Some(6)), [1], "its own deed");
        assert_eq!(
            steps(2, Some(6)),
            [1, 3],
            "then the weightiest, told as it went"
        );
        assert_eq!(steps(9, Some(6)), [1, 2, 3]);
        let army = EventKind::Army(6, 4, "Rome".into());
        let gone = EventKind::City(Some(6), None, "Rome".into());
        assert!(army.is_by(6) && !gone.is_by(6) && city(1, 5, 6, (1, 1)).kind.is_by(6));
    }
}
