//! The panel at the right of the map: the one place that says what happens (owner, 2027-01-01). From above: the switch
//! "AI plays for me" where a program knows this side, what happens now, the keys of a recorder with the pace, one list of
//! moves and messages, and a few links. The map shows the same without a word.
//!
//! There is one [`Pace`] for everything that moves by itself in a person's own game, the orders of a program and the moves
//! of the others that are seen. What is told is a [`Deed`]; after each the game waits ([`Client::may_go_on`]), for a time or
//! for a key. Nothing here reaches the game: a pace is only how long an adapter's tick does nothing.
use super::shapes::Shape;
use super::together::{Ask, Do};
use super::watch::{color, letters};
use super::*;
use engine::fights::Fight;
use engine::forecast::Forecast;
use serde::{Deserialize, Serialize};
use std::collections::VecDeque;
use std::time::{Duration, Instant};

type Area = (f64, f64, f64, f64);

const SWITCH: f64 = 48.;
const KEYS: f64 = 52.;
const LINKS: f64 = 34.;
/// What happens now has so much of the rest, and never less or more than this.
const NOW: (f64, f64) = (58., 230.);
/// Above its lines, and how many there is room for at least, so that nothing jumps while it plays.
const ABOVE: f64 = 47.;
/// The answers to what is asked stand right below that, so that they keep their place whatever the words below come to.
const ANSWERS: f64 = 32.;
const LINES: usize = 3;
/// Where there is no column the panel lies over the map, without a list.
const FLOATING: f64 = 290.;
const PAD: f64 = 10.;
const LINE: f64 = 17.;
/// Below the last line.
const BELOW: f64 = 5.;
const PICTURE: f64 = 46.;
/// So long a new question takes no click.
const UNREAD: Duration = Duration::from_millis(300);
/// Of what happened so much can be looked through again.
const KEPT: usize = 300;

/// How long each move stands: the steps of the slider, from the slowest to "at once".
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(from = "u8", into = "u8")]
pub(super) struct Pace(u8);

const PACES: [(&str, u64); 6] = [
    ("Very slow", 3000),
    ("Slow", 1800),
    ("Normal", 1000),
    ("Fast", 400),
    ("Very fast", 120),
    ("At once", 0),
];

impl From<u8> for Pace {
    fn from(n: u8) -> Self {
        Self(n.min(PACES.len() as u8 - 1))
    }
}

impl From<Pace> for u8 {
    fn from(p: Pace) -> u8 {
        p.0
    }
}

impl Default for Pace {
    /// One can read each move.
    fn default() -> Self {
        Self(1)
    }
}

impl Pace {
    pub(super) const AT_ONCE: Self = Self(PACES.len() as u8 - 1);

    pub(super) fn name(self) -> &'static str {
        PACES[usize::from(self.0)].0
    }

    fn time(self) -> Duration {
        Duration::from_millis(PACES[usize::from(self.0)].1)
    }

    fn stepped(self, by: i32) -> Self {
        Self((i32::from(self.0) + by).clamp(0, PACES.len() as i32 - 1) as u8)
    }

    pub(super) fn is_fast(self) -> bool {
        self.0 >= 3
    }

    /// Of a slider so long, where the pointer is.
    fn at(part: f64) -> Self {
        Self((part.clamp(0., 1.) * (PACES.len() - 1) as f64).round() as u8)
    }

    fn part(self) -> f64 {
        f64::from(self.0) / (PACES.len() - 1) as f64
    }
}

/// How long it is worth looking at.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Worth {
    /// An order to a unit that goes or fights, and what of the others concerns us.
    Full,
    /// A city's order, a question that the program answers.
    Less,
    /// What the others do far from us.
    Little,
    /// Units that rest: told together.
    Nothing,
}

impl Worth {
    fn of(self, pace: Pace) -> Duration {
        match self {
            Self::Full => pace.time(),
            Self::Less => pace.time() / 4,
            Self::Little => pace.time() / 8,
            Self::Nothing => Duration::ZERO,
        }
    }
}

/// One thing that has happened, or is about to: in the same form for everybody.
#[derive(Debug, Clone)]
pub(super) struct Deed {
    pub civ: u8,
    /// The unit's kind, for its picture.
    pub kind: Option<u8>,
    /// "Horse Archer moves", and below it "Tolosa → Burdigala".
    pub what: String,
    pub way: String,
    pub lines: Vec<(String, &'static str)>,
    pub odds: Option<Forecast>,
    /// What came of a fight; known only after it.
    pub came: Vec<String>,
    pub from: Option<(u16, u16)>,
    pub to: Option<(u16, u16)>,
    pub turn: i16,
    pub worth: Worth,
    /// Its unit, by slot: its steps in one go are one deed.
    pub unit: Option<usize>,
    /// Orders of one kind in a row stand together.
    pub heap: Option<Heap>,
    /// Its entry in the list.
    pub told: u64,
}

/// Orders to cities that are told as one.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Heap {
    /// Sales; else what is built and bought, or who works where.
    pub sale: bool,
    /// Citizens are sent to other squares, or from them.
    pub work: bool,
    pub cities: std::collections::BTreeSet<usize>,
    pub gold: i64,
    pub bought: bool,
    /// Each of them in words.
    pub each: Vec<String>,
}

impl Heap {
    /// "Sells in 31 cities, +4,240 gold".
    fn words(&self) -> String {
        let n = self.cities.len();
        let places = if n == 1 { "city" } else { "cities" };
        let verb = match (self.sale, self.bought) {
            _ if self.work => "Other work for citizens",
            (true, _) => "Sells",
            (_, true) => "Builds and buys",
            _ => "New production",
        };
        let sign = if self.gold < 0 { '−' } else { '+' };
        let gold = match self.gold {
            0 => String::new(),
            n => format!(", {sign}{} gold", grouped(n.unsigned_abs())),
        };
        format!("{verb} in {n} {places}{gold}")
    }
}

#[derive(Debug, Clone, Copy)]
struct Wait {
    time: Duration,
    /// From the first tick after it was shown.
    since: Option<Instant>,
}

#[derive(Debug)]
pub(super) struct Teller {
    deeds: VecDeque<Deed>,
    /// So many of them back the person looks.
    back: usize,
    pub paused: bool,
    /// One more move, although it stands.
    step: bool,
    wait: Option<Wait>,
    /// A test has no time.
    pub hurry: bool,
    /// [`Client::now_height`] and what it was for.
    high: std::cell::Cell<Option<(HighFor, f64)>>,
}

/// Revision, width, deeds and box.
type HighFor = (u64, i64, usize, u64);

// In a test it is not the derived one.
#[allow(clippy::derivable_impls)]
impl Default for Teller {
    fn default() -> Self {
        Self {
            deeds: VecDeque::new(),
            back: 0,
            paused: false,
            step: false,
            wait: None,
            hurry: cfg!(test),
            high: Default::default(),
        }
    }
}

/// The keys of the recorder and the links below.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Key {
    Back,
    PlayPause,
    Next,
    Slower,
    Faster,
    /// This pace, on the slider of the panel or of the box.
    Pace(Pace),
}

/// What can be dragged along a track.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Track {
    Pace,
    BoxPace,
    Told,
    Messages,
}

/// Where a track lies, and whether it goes across.
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct Slide {
    pub track: Track,
    pub place: Area,
    /// At both ends so much of the place only makes it easier to catch.
    pub spare: f64,
}

impl Slide {
    /// Which part of the track is there, from its left or upper end.
    pub fn part(&self, x: f64, y: f64) -> f64 {
        let (left, top, w, h) = self.place;
        let along = |at: f64, long: f64| (at - self.spare) / (long - 2. * self.spare);
        let part = match w > h {
            true => along(x - left, w),
            false => along(y - top, h),
        };
        part.clamp(0., 1.)
    }
}

/// The parts of the panel.
#[derive(Debug, Clone, Copy)]
pub(super) struct Parts {
    pub whole: Area,
    pub switch: Option<Area>,
    pub now: Area,
    pub keys: Area,
    pub list: Option<Area>,
    pub links: Area,
}

/// What the part "now" says.
struct View {
    civ: Option<u8>,
    kind: Option<u8>,
    /// A line above all: "3 moves back", "It asks".
    state: String,
    what: String,
    way: String,
    lines: Vec<(String, &'static str)>,
    /// What stands below them where there is room for all of it.
    spare: Vec<(String, &'static str)>,
}

/// So long a box that tells something is there to be read at this pace.
pub(super) fn reading(pace: Pace) -> Duration {
    (pace.time() * 5 / 2).min(Duration::from_secs(8))
}

impl Teller {
    /// Nothing stands still, and nobody looks back.
    pub(super) fn go_on(&mut self) {
        (self.back, self.paused, self.step) = (0, false, false);
    }
}

#[cfg(test)]
impl Teller {
    /// Ends the wait, and says how long it would have been.
    pub(super) fn pass_for_tests(&mut self) -> Duration {
        let wait = self.wait.take().map_or(Duration::ZERO, |w| w.time);
        self.wait = Some(Wait {
            time: Duration::ZERO,
            since: None,
        });
        wait
    }

    /// The time of what is shown now has passed.
    pub(super) fn hurry_up(&mut self) {
        if let Some(wait) = &mut self.wait {
            wait.time = Duration::ZERO;
        }
    }
}

impl Client {
    // ---- the pace -------------------------------------------------------------------------------------------------

    /// The one pace of a person's own game. Without a program the original's option "Show enemy moves" says whether
    /// anything is shown at all.
    pub(super) fn pace(&self) -> Pace {
        if self.together.is_none() && !self.options.show_enemies {
            return Pace::AT_ONCE;
        }
        self.stops.pace
    }

    pub(super) fn slides_fast(&self) -> bool {
        self.options.fast_slide || self.something_plays() && self.pace().is_fast()
    }

    /// Nothing is shown step by step.
    pub(super) fn at_once(&self) -> bool {
        self.pace() == Pace::AT_ONCE || self.teller.hurry
    }

    fn set_pace(&mut self, pace: Pace) {
        self.stops.pace = pace;
        if self.together.is_none() {
            // The same as the row of the Game Options.
            self.options.show_enemies = pace != Pace::AT_ONCE;
            let _ = self.options.save(&self.saves);
        }
        self.keep_stops();
        self.status = format!("Pace: {}.", pace.name());
    }

    /// Something moves by itself, or would if it did not stand still for the person.
    pub(super) fn something_plays(&self) -> bool {
        let others = self.glance().is_some_and(|v| v.phase == Phase::Opponents);
        !self.watching() && (others || self.program_plays_on() || self.plan_goes_on())
    }

    fn others_move(&self) -> bool {
        self.glance().is_some_and(|v| v.phase == Phase::Opponents)
    }

    /// Something would move, and stands still for the person.
    pub(super) fn stands_still(&self) -> bool {
        let others = self.glance().is_some_and(|v| v.phase == Phase::Opponents);
        self.something_plays() && (self.teller.paused || others && !self.advancing)
    }

    /// Whether the next move may come. While all stands still it comes for the key alone.
    pub(super) fn may_go_on(&mut self) -> bool {
        let t = &mut self.teller;
        if t.paused {
            return t.step;
        }
        if let Some(wait) = &mut t.wait {
            let since = *wait.since.get_or_insert_with(Instant::now);
            if !t.hurry && since.elapsed() < wait.time {
                return false;
            }
        }
        t.wait = None;
        true
    }

    /// Milliseconds until the next tick is of use.
    pub(super) fn teller_wait(&self) -> u32 {
        let t = &self.teller;
        if t.paused && !t.step {
            return 100;
        }
        let left = t.wait.map_or(Duration::ZERO, |w| {
            let gone = w.since.map_or(Duration::ZERO, |s| s.elapsed());
            w.time.saturating_sub(gone)
        });
        left.as_millis().min(100) as u32
    }

    /// Shows a deed from now on, and has the game wait for it.
    pub(super) fn tell(&mut self, mut deed: Deed) {
        deed.told = self.list_the_deed(&deed);
        // "No pause after enemy moves", a row of the Game Options.
        let others = self.glance().is_some_and(|v| v.observation.civ != deed.civ);
        let none = self.options.no_pause && self.together.is_none() && others;
        let time = match none {
            true => Duration::ZERO,
            false => deed.worth.of(self.pace()),
        };
        let t = &mut self.teller;
        if t.back > 0 {
            t.back += 1;
        }
        t.deeds.push_back(deed);
        if t.deeds.len() > KEPT {
            t.deeds.pop_front();
        }
        t.back = t.back.min(t.deeds.len() - 1);
        t.step = false;
        t.wait = Some(Wait { time, since: None });
    }

    /// The last deed is a heap of orders that this one belongs to.
    pub(super) fn heaps(&self, deed: &Deed) -> bool {
        let sale = |d: &Deed| d.heap.as_ref().map(|h| (h.sale, h.work));
        let last = self.teller.deeds.back().filter(|d| d.turn == deed.turn);
        deed.heap.is_some() && last.is_some_and(|d| sale(d) == sale(deed))
    }

    /// The last deed is a heap, and more of its kind may come.
    pub(super) fn heap_is_open(&self) -> bool {
        self.teller.deeds.back().is_some_and(|d| d.heap.is_some())
    }

    /// Puts an order on the heap that stands there. The time of the heap goes on.
    pub(super) fn heap(&mut self, deed: Deed) {
        let (Some(last), Some(more)) = (self.teller.deeds.back_mut(), deed.heap) else {
            return;
        };
        let Some(heap) = &mut last.heap else { return };
        heap.cities.extend(more.cities);
        heap.gold += more.gold;
        heap.bought |= more.bought;
        heap.each.extend(more.each);
        last.what = heap.words();
        last.way = format!("{}{}", deed.what, deed.way);
        if !deed.way.is_empty() {
            last.way = format!("{} {}", deed.what, deed.way);
        }
        last.lines = deed.lines;
        let (told, last) = (last.told, last.clone());
        self.amend_the_deed(told, &last);
    }

    /// Another step of the unit that has just moved: the same deed goes further. Whether it was one.
    pub(super) fn goes_further(&mut self, deed: &Deed) -> bool {
        let pace = self.pace();
        let Some(last) = self.teller.deeds.back_mut() else {
            return false;
        };
        let plain = |d: &Deed| d.odds.is_none() && d.came.is_empty() && d.from.is_some();
        let same = last.unit.is_some() && last.unit == deed.unit && last.civ == deed.civ;
        let same = same && last.turn == deed.turn && last.to == deed.from;
        if !same || !plain(last) || !plain(deed) {
            return false;
        }
        let begins = last.way.split(" → ").next().unwrap_or_default().to_string();
        let ends = deed.way.rsplit(" → ").next().unwrap_or_default();
        last.way = format!("{begins} → {ends}");
        (last.to, last.lines) = (deed.to, deed.lines.clone());
        let (told, last) = (last.told, last.clone());
        // It is on its way already: a step is only to be seen.
        let time = deed.worth.of(pace) / 4;
        let t = &mut self.teller;
        (t.step, t.wait) = (false, Some(Wait { time, since: None }));
        self.amend_the_deed(told, &last);
        true
    }

    /// Units that only rest are told together, in one line that counts them.
    pub(super) fn rests(&mut self, deed: Deed) {
        let words = |n: usize| match n {
            1 => "1 unit rests or keeps its post".to_string(),
            n => format!("{n} units rest or keep their posts"),
        };
        let turn = deed.turn;
        if let Some(last) = self.teller.deeds.back_mut() {
            if last.worth == Worth::Nothing && last.turn == turn {
                let n = last.what.split(' ').next().and_then(|n| n.parse().ok());
                last.what = words(n.unwrap_or(0) + 1);
                return;
            }
        }
        self.tell(Deed {
            kind: None,
            what: words(1),
            way: String::new(),
            lines: Vec::new(),
            odds: None,
            from: None,
            to: None,
            ..deed
        });
    }

    /// What came of the fights of this moment: told with the deed that announced it, or as one of its own.
    pub(super) fn tell_fights(&mut self, fights: &[Fight]) {
        let Some(v) = self.whole_view() else { return };
        for f in fights {
            let came = self.battle_words(&v, f);
            let me = v.observation.civ;
            let announced = self.teller.deeds.back_mut().filter(|d| {
                d.came.is_empty() && d.civ == f.attacker.owner && d.to == Some(f.at) && d.civ == me
            });
            let ours = |s: &engine::fights::Side| s.owner == me;
            let worth = match ours(&f.attacker) || f.defender.as_ref().is_some_and(ours) {
                true => Worth::Full,
                false => Worth::Little,
            };
            if let Some(d) = announced {
                d.came = came;
                let (time, t) = (worth.of(self.pace()), &mut self.teller);
                (t.step, t.wait) = (false, Some(Wait { time, since: None }));
                continue;
            }
            let name = self.item_name(f.attacker.kind as i8);
            let foe = f.defender.as_ref().map(|d| {
                let of = match d.owner == me {
                    true => "our".to_string(),
                    false => self.civ_words(d.owner).1,
                };
                format!("{of} {} ", self.item_name(d.kind as i8))
            });
            let place = self.place_in_short(&v, f.at);
            let place = match place.split_once(' ') {
                Some(("near" | "beside", _)) => place,
                _ => format!("in {place}"),
            };
            self.tell(Deed {
                civ: f.attacker.owner,
                kind: Some(f.attacker.kind),
                what: format!("{name} {}", verb(&name, "attack")),
                way: format!("{}{place}", foe.unwrap_or_default().trim_start()),
                lines: Vec::new(),
                odds: None,
                came,
                from: (!f.hidden).then_some(f.attacker.at),
                to: Some(f.at),
                turn: v.observation.turn,
                worth,
                unit: None,
                heap: None,
                told: 0,
            });
        }
    }

    /// A unit of another civ that has gone somewhere in our sight; for how long it is to be seen.
    pub(super) fn tell_step(&mut self, slot: usize, from: Option<(u16, u16)>, to: (u16, u16)) {
        let Some(v) = self.whole_view() else { return };
        let o = &v.observation;
        let Some(u) = o.units.iter().find(|u| u.index == slot) else {
            return;
        };
        let war = Self::at_war_with(&v, u.owner);
        let near = self.city_near(&v, to);
        let name = self.item_name(u.type_id as i8);
        let place = self.place_in_short(&v, to);
        let way = match from {
            Some(from) => format!("{} → {place}", self.place_in_short(&v, from)),
            None => place,
        };
        let verb = match from {
            Some(_) => verb(&name, "move"),
            None => verb(&name, "come") + " into sight",
        };
        let mut lines = Vec::new();
        if let Some(city) = near.as_ref().filter(|_| war) {
            lines.push((format!("An enemy near {city}."), style::warn()));
        }
        let deed = Deed {
            civ: u.owner,
            kind: Some(u.type_id),
            what: format!("{name} {verb}"),
            way,
            lines,
            odds: None,
            came: Vec::new(),
            from,
            to: Some(to),
            turn: o.turn,
            worth: if war && near.is_some() {
                Worth::Full
            } else {
                Worth::Little
            },
            unit: Some(slot),
            heap: None,
            told: 0,
        };
        if !self.goes_further(&deed) {
            self.tell(deed);
        }
    }

    pub(super) fn last_deed(&self) -> Option<&Deed> {
        self.teller.deeds.back()
    }

    /// The deed on the screen: the last one, or that which the person looks back to.
    fn shown_deed(&self) -> Option<&Deed> {
        let t = &self.teller;
        t.deeds.get(t.deeds.len().checked_sub(t.back + 1)?)
    }

    pub(super) fn looks_back(&self) -> bool {
        self.teller.back > 0
    }

    /// The square that the deed on the screen is about, framed on the map.
    pub(super) fn deed_draw(&self, draws: &mut Vec<Draw>) {
        let plays = self.something_plays() && !self.at_once();
        if !self.looks_back() && !plays || self.staging().is_some() {
            return;
        }
        let Some(d) = self.shown_deed() else { return };
        if self.looks_back() || d.civ == self.glance().map_or(0, |v| v.observation.civ) {
            self.way_draw(draws, d.from, d.to.filter(|to| Some(*to) != d.from), 0.8);
        } else {
            self.way_draw(draws, d.to.or(d.from), None, 0.8);
        }
    }

    pub(super) fn panel_does(&mut self, key: Key) {
        match key {
            Key::PlayPause => {
                let t = &mut self.teller;
                t.back = 0;
                let plays = self.something_plays();
                if !plays {
                    if let Err(why) = self.together_does(Do::Autoplay) {
                        self.status = why;
                    }
                    return;
                }
                let still = self.stands_still();
                let t = &mut self.teller;
                (t.paused, t.step) = (!still, false);
                self.status = match t.paused {
                    true => "It stands still. Space shows the next move.",
                    false => "It goes on.",
                }
                .into();
                if !self.teller.paused {
                    self.advancing = self.glance().is_some_and(|v| v.phase == Phase::Opponents);
                }
            }
            Key::Next => {
                let t = &mut self.teller;
                if t.back > 0 {
                    t.back -= 1;
                    return self.show_the_deed();
                }
                if self.something_plays() {
                    let t = &mut self.teller;
                    (t.paused, t.step) = (true, true);
                    self.advancing = self.glance().is_some_and(|v| v.phase == Phase::Opponents);
                }
            }
            Key::Back => {
                let plays = self.something_plays();
                let t = &mut self.teller;
                if t.back + 1 < t.deeds.len() {
                    t.back += 1;
                    if plays {
                        (t.paused, t.step) = (true, false);
                    }
                    self.show_the_deed();
                }
            }
            Key::Slower => self.set_pace(self.pace().stepped(-1)),
            Key::Faster => self.set_pace(self.pace().stepped(1)),
            Key::Pace(pace) => self.set_pace(pace),
        }
    }

    fn show_the_deed(&mut self) {
        let at = self.shown_deed().and_then(|d| d.to.or(d.from));
        if let Some(at) = at {
            self.bring_into_sight(at);
        }
    }

    /// The keys of the recorder, while something plays or stands still: none that a unit needs then.
    pub(super) fn recorder_key(&mut self, key: &str) -> bool {
        if !self.map_surface() || !(self.something_plays() || self.looks_back()) {
            return false;
        }
        let paused = self.stands_still() || self.looks_back();
        let what = match key {
            " " if paused => Key::Next,
            " " => Key::PlayPause,
            "Enter" if paused => Key::PlayPause,
            "Backspace" => Key::Back,
            _ => match key.parse::<u8>() {
                Ok(n @ 1..=6) => Key::Pace(Pace(n - 1)),
                _ => return false,
            },
        };
        self.panel_does(what);
        true
    }

    /// Keys that [`Self::recorder_key`] takes do not stop a program.
    pub(super) fn is_recorder_key(key: &str) -> bool {
        matches!(
            key,
            " " | "Enter" | "Backspace" | "1" | "2" | "3" | "4" | "5" | "6"
        )
    }

    // ---- where its parts are --------------------------------------------------------------------------------------

    /// The panel's parts; `None` where a watched game, a city or the map alone has the room.
    pub(super) fn panel_parts(&self) -> Option<Parts> {
        if self.loaded.is_none() || self.watching() || self.city_open || self.filming() {
            return None;
        }
        let here = self.program_here();
        let program = self.together.is_some() || here.is_some();
        // Without the column the panel lies over the map: for a program that knows the scenario, or that has been called.
        let knows = here.is_some_and(|p| !p.is_standard());
        let (whole, listed) = match self.column_rest() {
            Some(rest) => (rest, true),
            None if knows && !self.alone() || self.together.is_some() => {
                let (mx, my, mw, _) = self.map_rect();
                let h = SWITCH + 150. + KEYS + LINKS;
                ((mx + mw - FLOATING - 8., my + 8., FLOATING, h), false)
            }
            None => return None,
        };
        let (x, y, w, h) = whole;
        let switch = program.then_some((x, y, w, SWITCH));
        let top = y + if program { SWITCH } else { 0. };
        // The recorder right below the switch: what one presses while it plays does not move with the words.
        let keys = (x, top, w, KEYS);
        let top = top + KEYS;
        let rest = y + h - LINKS - top;
        let now = match listed {
            // As high as its words, but no more than half of the panel; the list has the rest, and three lines of its own in any
            // case.
            true => {
                let most = (rest - 84.).min(h / 2.).clamp(NOW.0, NOW.1);
                self.now_height(w, most).min(rest.max(0.))
            }
            false => rest,
        };
        let links = (x, y + h - LINKS, w, LINKS);
        let list = (x, top + now, w, rest - now);
        Some(Parts {
            whole,
            switch,
            now: (x, top, w, now),
            keys,
            list: (listed && list.3 > 30.).then_some(list),
            links,
        })
    }

    pub(super) fn on_the_panel(&self, x: f64, y: f64) -> bool {
        self.panel_parts().is_some_and(|p| {
            let (px, py, w, h) = p.whole;
            (px..px + w).contains(&x) && (py..py + h).contains(&y)
        })
    }

    /// The slider's line in the row of the recorder.
    fn pace_track(&self) -> Option<Area> {
        let (x, y, w, _) = self.panel_parts()?.keys;
        let from = x + 142.;
        Some((from, y + 12., (x + w - 16. - from).max(40.), 16.))
    }

    /// What can be dragged now.
    pub(super) fn sliders(&self) -> Vec<Slide> {
        let mut out = Vec::new();
        let mut add = |track, place: Option<Area>| {
            let spare = match track {
                Track::Pace | Track::BoxPace => 9.,
                _ => 0.,
            };
            out.extend(place.map(|(x, y, w, h)| Slide {
                track,
                place: (x - spare, y - spare / 3., w + 2. * spare, h + spare),
                spare,
            }));
        };
        if self.map_surface() {
            add(Track::Pace, self.pace_track());
            add(Track::Told, self.told_bar().map(|b| b.0));
        }
        add(Track::BoxPace, self.box_pace_track());
        add(Track::Messages, self.messages_bar().map(|b| b.0));
        out
    }

    /// The pointer on a track, at this place of it from 0 to 1.
    pub(super) fn slide_to(&mut self, track: Track, part: f64) {
        let part = part.clamp(0., 1.);
        match track {
            Track::Pace | Track::BoxPace => {
                let pace = Pace::at(part);
                if pace != self.stops.pace || self.pace() != pace {
                    self.set_pace(pace);
                }
            }
            Track::Told => self.chronicle.scroll_to(1. - part),
            Track::Messages => {
                let most = self.notice_log.len().saturating_sub(MESSAGE_ROWS);
                self.page = (part * most as f64).round() as usize;
            }
        }
    }

    /// The bar of the list: its track, and the part of it that is in sight.
    fn told_bar(&self) -> Option<(Area, f64, f64)> {
        let (x, y, w, h) = self.panel_parts()?.list?;
        let (shown, back, all) = self.list_share()?;
        if shown >= all {
            return None;
        }
        let track = (x + w - 13., y + 4., 9., h - 8.);
        let long = (track.3 * shown as f64 / all as f64).max(24.);
        let most = (all - shown).max(1) as f64;
        let part = 1. - (back as f64 / most).min(1.);
        Some((track, track.1 + (track.3 - long) * part, long))
    }

    /// The bar of the box with all messages.
    pub(super) fn messages_bar(&self) -> Option<(Area, f64, f64)> {
        let all = self.notice_log.len();
        if !matches!(self.modal, Some(Modal::Messages)) || all <= MESSAGE_ROWS {
            return None;
        }
        let track = (self.dx() + 806., 162., 11., 360.);
        let long = (track.3 * MESSAGE_ROWS as f64 / all as f64).max(24.);
        let part = self.page as f64 / (all - MESSAGE_ROWS) as f64;
        Some((track, track.1 + (track.3 - long) * part.min(1.), long))
    }

    // ---- its keys -------------------------------------------------------------------------------------------------

    pub(super) fn teller_buttons(&self) -> Vec<Button> {
        match self.map_surface() {
            true => self.panel_keys(),
            false => Vec::new(),
        }
    }

    /// A question of the game stands open, and a program could answer it: the keys of the panel that give it the word do so, and
    /// so do J and Shift+J. Nothing else gets through such a box.
    pub(super) fn hands_the_question_over(&mut self, input: &Input) -> Option<Result<(), String>> {
        let asked =
            (self.loaded.as_ref()).is_some_and(|l| crate::seat::asked(&l.session).is_some());
        let own = matches!(self.modal, Some(Modal::Together(_)) | None);
        let here = self.together.is_some() || self.program_here().is_some();
        if !asked || own || !here || !self.focused || self.menu.is_some() || self.watching() {
            return None;
        }
        let what = match input {
            Input::Click { x, y } => {
                let hit = self.panel_keys().into_iter().find(|b| b.contains(*x, *y))?;
                match hit.action {
                    Action::Together(what @ (Do::GoOn | Do::Switch | Do::Autoplay)) => what,
                    _ => return None,
                }
            }
            Input::Key { key } if key == "j" => Do::Switch,
            Input::Key { key } if key == "Shift+j" => Do::Autoplay,
            _ => return None,
        };
        self.modal = None;
        Some(self.together_does(what))
    }

    /// An answer that was clicked before anybody can have read the question: it was meant for the one before.
    pub(super) fn clicked_too_soon(&self, action: &Action) -> bool {
        let answers = matches!(action, Action::Together(Do::Yes | Do::YesToAll | Do::No));
        answers && self.asked_for().is_some_and(|since| since < UNREAD)
    }

    /// Where they are, also behind an open box.
    pub(super) fn panel_keys(&self) -> Vec<Button> {
        let Some(p) = self.panel_parts() else {
            return Vec::new();
        };
        let mut out = Vec::new();
        let mut add = |(x, y, w, h): Area, label: &str, action| {
            out.push(Button {
                x,
                y,
                w,
                h,
                label: label.into(),
                action,
            });
        };
        if let Some((x, y, w, _)) = p.switch {
            // How far stands below the switch's words, so that it has the whole width.
            let words = self.how_far_words();
            let wide = (ledger::width(words, style::TYPE_SMALL) + 8.).min(w - 92.);
            add(
                (x + 4., y + 3., w - 44., 23.),
                "AI plays for me",
                Action::Together(Do::Autoplay),
            );
            let configure = || Action::Together(Do::Configure);
            add((x + 52., y + 26., wide, 18.), words, configure());
            add(
                (x + w - 32., y + 9., 26., 26.),
                "Configure autoplay",
                configure(),
            );
        }
        // The answers to what is asked stand below its two first lines.
        let (x, y, w, _) = p.now;
        let mut at = x + PAD;
        for (label, what) in self.asks_keys() {
            let wide = ledger::width(&label, style::TYPE_SMALL) + 20.;
            if at + wide > x + w - 4. {
                break;
            }
            add(
                (at, y + ABOVE + 1., wide, 25.),
                &label,
                Action::Together(what),
            );
            at += wide + 6.;
        }
        let (x, y, ..) = p.keys;
        let key = |k| Action::Recorder(k);
        add(
            (x + 12., y + 9., 32., 34.),
            "The move before",
            key(Key::Back),
        );
        add(
            (x + 50., y + 6., 40., 40.),
            "Play or pause",
            key(Key::PlayPause),
        );
        add((x + 96., y + 9., 32., 34.), "The next move", key(Key::Next));
        let (x, y, _, h) = p.links;
        let mut at = x + 6.;
        let links = self.links();
        let wide = |l: &(String, Action)| ledger::width(&l.0, style::TYPE_SMALL) + 10.;
        // In a narrow column without the one that stands behind "More" as well.
        let all: f64 = links.iter().map(wide).sum();
        for l in links {
            if all > w - 8. && matches!(l.1, Action::Together(Do::Remark)) {
                continue;
            }
            let wide = wide(&l);
            add((at, y + 4., wide, h - 8.), &l.0, l.1);
            at += wide;
        }
        out
    }

    fn links(&self) -> Vec<(String, Action)> {
        let program = self.together.is_some() || self.program_here().is_some();
        let mut out = Vec::new();
        if program {
            out.push(("Plan of the day".into(), Action::Together(Do::Plan)));
        }
        if self.keeper.is_some() {
            out.push(("Remark".into(), Action::Together(Do::Remark)));
        }
        if program {
            out.push(("More".into(), Action::Together(Do::More)));
        } else {
            out.push((self.messages_words(), Action::Messages));
        }
        out
    }

    pub(super) fn messages_words(&self) -> String {
        format!("All messages ({})", self.notice_log.len())
    }

    /// The panel draws its own keys.
    pub(super) fn draws_itself(&self, b: &Button) -> bool {
        matches!(
            b.action,
            Action::Recorder(_) | Action::Together(_) | Action::Messages
        ) && self.map_surface()
            && self.on_the_panel(b.x + 1., b.y + 1.)
    }

    /// What its keys do, where the pointer rests.
    pub(super) fn recorder_tips(&self) -> Vec<Tip> {
        if self.menu.is_some() {
            return Vec::new();
        }
        let plays = self.something_plays() && !self.stands_still();
        let sees = self.what_it_sees().unwrap_or_default();
        let switch = format!("The program plays this side, or you do [Shift+J]. {sees}");
        let words = |b: &Button| -> Option<&str> {
            Some(match b.action {
                Action::Recorder(Key::Back) => "The move before [Backspace]: only to look at",
                Action::Recorder(Key::PlayPause) if plays => "Pause [Space]",
                Action::Recorder(Key::PlayPause) => "Play [Enter]",
                Action::Recorder(Key::Next) => "The next move, then it stands still [Space]",
                Action::Together(Do::Autoplay) => switch.trim_end_matches([' ', '.']),
                Action::Together(Do::Configure) => "Configure autoplay",
                Action::Together(Do::Plan) => "What the program would do today [Shift+L]",
                Action::Together(Do::Remark) => "Write a remark into the record [Y]",
                _ => return None,
            })
        };
        let keys = self.teller_buttons();
        let Some(left) = self.panel_parts().map(|p| p.whole.0) else {
            return Vec::new();
        };
        // Beside the panel, and for a moment only: it is to cover nothing that it explains.
        let tip = |(x, y, w, h): Area, line: &str| {
            let wide = ledger::width(line, style::TYPE_SMALL).ceil() + 14.;
            let at = ((left - wide - 6.).max(4.), y + h / 2. - 11.);
            let small = style::TYPE_SMALL;
            Tip {
                x,
                y,
                hw: w / 2.,
                hh: h / 2.,
                diamond: false,
                brief: true,
                draws: vec![
                    rect(at.0 - 1., at.1 - 1., wide + 2., 24., style::seam()),
                    rect(at.0, at.1, wide, 22., style::board()),
                    text(at.0 + 7., at.1 + 4., line, small, style::text_bright()),
                ],
                route: None,
            }
        };
        let mut out: Vec<Tip> = (keys.iter())
            .filter_map(|b| Some(tip((b.x, b.y, b.w, b.h), words(b)?)))
            .collect();
        if let Some(track) = self.pace_track().filter(|_| self.map_surface()) {
            let line = format!(
                "{}: how long each move stands [1 to 6 as it plays]",
                self.pace().name()
            );
            out.push(tip(track, &line));
        }
        out
    }

    // ---- how it looks ---------------------------------------------------------------------------------------------

    /// How high its words are. Asked often, and the same until something happens.
    fn now_height(&self, w: f64, most: f64) -> f64 {
        let t = &self.teller;
        let key = (
            self.revision,
            w as i64 * 10_000 + most as i64,
            t.deeds.len() + t.back * 1000,
            self.modal_id,
        );
        if let Some((of, high)) = t.high.get().filter(|h| h.0 == key) {
            let _ = of;
            return high;
        }
        let view = self.now_view();
        let above = self.above_the_lines();
        let lines = now_lines(&view, w - PAD * 2. - 4., room_for(most - above));
        let high = above + lines.len().max(LINES) as f64 * LINE + BELOW;
        let high = high.min(most);
        t.high.set(Some((key, high)));
        high
    }

    /// Of what happens now, down to its lines.
    fn above_the_lines(&self) -> f64 {
        match self.asks_keys().is_empty() {
            true => ABOVE,
            false => ABOVE + ANSWERS,
        }
    }

    fn now_view(&self) -> View {
        let me = self.glance().map(|v| v.observation.civ);
        let plain = |state: &str, what: &str, line: &str| View {
            civ: me,
            kind: None,
            state: state.into(),
            what: what.into(),
            way: String::new(),
            lines: vec![(line.to_string(), style::text())],
            spare: Vec::new(),
        };
        let of = |d: &Deed, state: String| {
            let mut lines = Vec::new();
            // The pictures of a fight go on: nobody knows yet.
            let open = self.staging().is_some();
            let last = !self.looks_back();
            // The chance and what makes it; afterwards what came of it, and that from which it came only if there is room.
            let mut odds = (d.odds.as_ref())
                .map_or_else(Vec::new, |odds| self.odds_lines(odds))
                .into_iter();
            lines.extend(odds.next());
            let came = !(open && last) && !d.came.is_empty();
            let mut spare = Vec::new();
            if came {
                lines.extend(d.came.iter().map(|l| (l.clone(), style::text_bright())));
                spare.extend(odds);
            } else {
                lines.extend(odds);
            }
            // They are kept in the dark scheme's colours.
            let kept = d.lines.iter();
            lines.extend(kept.map(|(l, ink)| (l.clone(), style::ink_of_dark(ink))));
            View {
                civ: Some(d.civ),
                kind: d.kind,
                state,
                what: d.what.clone(),
                way: d.way.clone(),
                lines,
                spare,
            }
        };
        if let (true, Some(d)) = (self.looks_back(), self.shown_deed()) {
            let n = self.teller.back;
            let many = if n == 1 { "move" } else { "moves" };
            return of(d, format!("{n} {many} back"));
        }
        if let Some(ask) = self.asks_now() {
            return match ask {
                Ask::Order(mut d, why) => {
                    if let Some(why) = why {
                        d.lines.insert(0, (why, style::warn()));
                    }
                    of(&d, "Shall I?".into())
                }
                Ask::Words(what, line) => plain("", &what, &line),
            };
        }
        let state = match (self.stands_still(), self.something_plays()) {
            (true, _) => "stands still".to_string(),
            (_, true) if !self.others_move() => self.plan_so_far().unwrap_or_default(),
            (_, true) => String::new(),
            _ => "the last move".into(),
        };
        if self.others_move() && self.at_once() {
            return plain(
                "",
                "The others move …",
                "At this pace only the list tells it.",
            );
        }
        match self.last_deed() {
            Some(d) => of(d, state),
            None => plain("", "Your turn", "What you and the others do is told here."),
        }
    }

    /// The chance and what makes it, as the panel beside an enemy has it.
    fn odds_lines(&self, f: &Forecast) -> Vec<(String, &'static str)> {
        let (words, color) = odds::in_a_line(f);
        let mut out = vec![(words, color)];
        if let Forecast::Known(o) = f {
            let side = |who: &engine::forecast::Contender, made: &[engine::forecast::Modifier]| {
                let made: Vec<String> = made.iter().map(odds::signed).collect();
                let made = if made.is_empty() {
                    String::new()
                } else {
                    format!(" ({})", made.join(", "))
                };
                format!("{:.1}{made}", f64::from(who.strength) / 8.)
            };
            out.push((
                format!("We have {}", side(&o.attacker, &o.modifiers.attack)),
                style::text(),
            ));
            out.push((
                format!("They have {}", side(&o.defender, &o.modifiers.defense)),
                style::text(),
            ));
        }
        out
    }

    pub(super) fn teller_draw(&self, draws: &mut Vec<Draw>) {
        let Some(p) = self.panel_parts() else { return };
        let (x, y, w, h) = p.whole;
        style::ground(draws, (x, y, w, h), style::board());
        for seam in [Some(p.now), Some(p.keys), p.list, Some(p.links)]
            .into_iter()
            .flatten()
        {
            draws.push(rect(x, seam.1, w, 1., style::seam()));
        }
        let small = style::TYPE_SMALL;
        let line = |draws: &mut Vec<Draw>, x: f64, y: f64, w: f64, size, part: Part| {
            let parts = vec![part];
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
        if let Some((x, y, w, _)) = p.switch {
            let on = self.program_plays_on();
            let (shape, ground) = if on {
                (Shape::On, style::primary())
            } else {
                (Shape::Off, style::switch_off())
            };
            self.shape(draws, shape, (x + 10., y + 8., 36., 19.), ground);
            let ink = if on {
                style::text_bright()
            } else {
                style::text()
            };
            line(
                draws,
                x + 56.,
                y + 7.,
                w - 60.,
                15,
                Part::new("AI plays for me", ink).bold(),
            );
            self.shape(
                draws,
                Shape::Gear,
                (x + w - 27., y + 14., 16., 16.),
                style::soft(),
            );
        }
        // What happens now.
        let (nx, ny, nw, nh) = p.now;
        let view = self.now_view();
        if let Some(civ) = view.civ {
            draws.push(rect(nx, ny + 1., 4., nh - 1., color(civ)));
        }
        let left = nx + PAD + 4.;
        let beside = if view.kind.is_some() {
            PICTURE + 8.
        } else {
            0.
        };
        if let Some(kind) = view.kind {
            draws.push(Draw::Sprite {
                x: left,
                y: ny + 8.,
                w: PICTURE,
                h: PICTURE * 0.75,
                sprite: format!("unit-{kind}"),
            });
        }
        let room = nw - PAD * 2. - 4.;
        let mut at = ny + 6.;
        let civ = view.civ.map_or_else(String::new, |c| self.civ_words(c).0);
        let ink = view.civ.map_or(style::soft(), letters);
        let state = ledger::width(&view.state, small);
        line(
            draws,
            left + beside,
            at,
            room - beside - state - 6.,
            small,
            Part::new(civ, ink).bold(),
        );
        if !view.state.is_empty() {
            line(
                draws,
                nx + nw - PAD - state,
                at,
                state + 2.,
                small,
                Part::new(view.state.clone(), style::soft()),
            );
        }
        at += LINE;
        let what = ledger::cut(&view.what, style::TYPE_BODY, room - beside);
        line(
            draws,
            left + beside,
            at,
            room - beside,
            style::TYPE_BODY,
            Part::new(what, style::text_bright()).bold(),
        );
        at += 21.;
        let above = self.above_the_lines();
        at = at.max(ny + above - 1.);
        for (words, ink) in now_lines(&view, room, room_for(nh - above)) {
            line(draws, left, at, room, small, Part::new(words, ink));
            at += LINE;
        }
        // The recorder.
        let (kx, ky, ..) = p.keys;
        let plays = self.something_plays() && !self.stands_still() && !self.looks_back();
        let ahead = self.looks_back() || self.something_plays();
        let back = self.teller.back + 1 < self.teller.deeds.len();
        let ink = |there: bool| if there { style::spoken() } else { style::off() };
        self.shape(
            draws,
            Shape::Back,
            (kx + 19., ky + 17., 18., 18.),
            ink(back),
        );
        let key = if plays { Shape::Pause } else { Shape::Play };
        let can = self.something_plays() || self.looks_back() || p.switch.is_some();
        let gold = if can { style::primary() } else { style::off() };
        self.shape(draws, key, (kx + 52., ky + 8., 36., 36.), gold);
        self.shape(
            draws,
            Shape::Next,
            (kx + 103., ky + 17., 18., 18.),
            ink(ahead),
        );
        if let Some(track) = self.pace_track() {
            self.pace_draw(draws, track, small);
        }
        // The links.
        for b in &self.panel_keys() {
            let text_at = |draws: &mut Vec<Draw>, ink: &str| {
                let wide = ledger::width(&b.label, small);
                let x = b.x + (b.w - wide) / 2.;
                draws.push(text(x, b.y + b.h / 2. - 8., &b.label, small, ink));
            };
            match &b.action {
                Action::Recorder(_) | Action::Together(Do::Autoplay) => {}
                Action::Together(Do::Configure) => {
                    if b.w > 27. {
                        let words = ledger::cut(&b.label, small, b.w);
                        draws.push(text(b.x + 4., b.y + 1., &words, small, style::soft()));
                    }
                }
                _ if b.y >= p.links.1 => text_at(draws, style::cream()),
                _ => {
                    let first = matches!(b.action, Action::Together(Do::Yes | Do::Ticked));
                    draws.push(rect(
                        b.x,
                        b.y,
                        b.w,
                        b.h,
                        if first {
                            style::primary()
                        } else {
                            style::board_key()
                        },
                    ));
                    text_at(
                        draws,
                        if first {
                            style::on_primary()
                        } else {
                            style::text()
                        },
                    );
                }
            }
        }
        if let Some((track, from, long)) = self.told_bar() {
            bar_draw(draws, track, from, long);
        }
    }

    /// The slider: slow at the left, at once at the right.
    pub(super) fn pace_draw(&self, draws: &mut Vec<Draw>, (x, y, w, h): Area, size: u32) {
        let pace = match self.modal {
            Some(_) => self.stops.pace,
            None => self.pace(),
        };
        let middle = y + h / 2.;
        let at = x + w * pace.part();
        draws.push(rect(x, middle - 1.5, w, 3., style::track()));
        draws.push(rect(x, middle - 1.5, at - x, 3., style::primary()));
        for i in 0..PACES.len() {
            let x = x + w * i as f64 / (PACES.len() - 1) as f64;
            draws.push(rect(x - 0.5, middle + 5., 1., 3., style::board_rim()));
        }
        self.shape(
            draws,
            Shape::Knob,
            (at - 7., middle - 7., 14., 14.),
            style::knob(),
        );
        let name = pace.name();
        let wide = ledger::width(name, size);
        let from = (at - wide / 2.).clamp(x - 6., x + w - wide + 6.);
        draws.push(text(from, y + h + 2., name, size, style::soft()));
    }

    /// The wheel over the recorder: the pace.
    pub(super) fn recorder_wheel(&mut self, x: f64, y: f64, delta: i32) -> bool {
        let keys = self.panel_parts().filter(|_| self.map_surface());
        let over = keys.is_some_and(|p| {
            let (kx, ky, w, h) = p.keys;
            (kx..kx + w).contains(&x) && (ky..ky + h).contains(&y)
        });
        if over {
            self.panel_does(if delta > 0 { Key::Slower } else { Key::Faster });
        }
        over
    }

    /// For the last line below a map that stands alone.
    pub(super) fn deed_in_a_line(&self) -> Option<String> {
        let d = self
            .shown_deed()
            .filter(|_| self.something_plays() || self.looks_back())?;
        let civ = self.civ_words(d.civ).0;
        let came = d.came.first().filter(|_| self.staging().is_none());
        Some(match came {
            Some(came) => came.clone(),
            None => format!("{civ}: {}, {}", d.what, d.way),
        })
    }
}

/// "4,240".
fn grouped(n: u64) -> String {
    let digits = n.to_string();
    let mut out = String::new();
    for (i, d) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(d);
    }
    out
}

/// "attacks", or "attack" where the name is that of many: Horsemen, Archers.
pub(super) fn verb(name: &str, does: &str) -> String {
    let many = name.ends_with("men") || name.ends_with('s') && !name.ends_with("ss");
    match many || name.ends_with("ii") {
        true => does.into(),
        false => format!("{does}s"),
    }
}

/// The lines below the title, each as long as there is room.
/// At most so many, and each whole: what is left out is said by three points.
fn now_lines(view: &View, room: f64, most: usize) -> Vec<(String, &'static str)> {
    let way = (!view.way.is_empty()).then(|| (view.way.clone(), style::text()));
    let wrapped = |said: &mut dyn Iterator<Item = (String, &'static str)>| {
        let mut out = Vec::new();
        for (words, ink) in said {
            let parts = [Part::new(words, ink)];
            for parts in style::wrap_parts(&parts, style::TYPE_SMALL, room * 0.97) {
                let words: String = parts.into_iter().map(|p| p.text).collect();
                out.push((words.trim_end().to_string(), ink));
            }
        }
        out
    };
    let mut out = wrapped(&mut way.into_iter().chain(view.lines.iter().cloned()));
    let spare = wrapped(&mut view.spare.iter().cloned());
    if out.len() + spare.len() <= most {
        out.extend(spare);
    }
    if out.len() > most {
        out.truncate(most);
        if let Some((last, _)) = out.last_mut() {
            *last = ledger::cut(&format!("{last} …"), style::TYPE_SMALL, room);
        }
    }
    out
}

/// So many whole lines.
fn room_for(high: f64) -> usize {
    ((high - BELOW + 0.5) / LINE).max(1.) as usize
}

/// A scroll bar: the track, and the part of it that is in sight.
pub(super) fn bar_draw(draws: &mut Vec<Draw>, (x, y, w, h): Area, from: f64, long: f64) {
    draws.push(rect(x, y, w, h, style::board_bar()));
    draws.push(rect(x + 1., from, w - 2., long, style::board_lit()));
    draws.push(rect(x + 2., from + 1., w - 4., long - 2., style::thumb()));
}

#[cfg(test)]
impl Client {
    /// How long the game waits now, and what the panel says last.
    pub(super) fn told_for_tests(&self) -> (Duration, String) {
        let wait = self.teller.wait.map_or(Duration::ZERO, |w| w.time);
        let came = self.last_deed().map(|d| d.came.join(" "));
        (wait, came.unwrap_or_default())
    }
}
