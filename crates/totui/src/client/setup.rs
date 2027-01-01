//! The original's new-game boxes, one after another (#567): size, the custom-world boxes,
//! difficulty, competition, barbarians, gender, tribe, leader name and city style, with Back.
//! The order is the original's (`docs/tracks/fragments/L.md`); the game is started from the
//! choices at the end, and they are remembered for the next time.
//!
//! The wording is read from the player's installation (`Game.txt`, `Labels.txt`) when the
//! sequence opens; without it, as with the open demo, the client's own words are shown. The
//! world settings are ours, as the generator is, and the boxes say so.

use std::path::Path;

use engine::tribes::{
    self, Name, Opponent, Options, Player, Tribe, Tribes, NAME_CHARS, RIVALS, TITLES,
};
use engine::worldgen::{Shape, WorldConfig};

use super::ending::{game_box, GameBox};
use super::style;
use super::*;
use crate::resources::gallery::Scene;

/// The original's map sizes (`@SIZEOFMAP`), as this engine's logical width and height.
const SIZES: [(u16, u16); 3] = [(80, 50), (100, 80), (150, 120)];
/// What one's own size may be (`0x4178f8..0x417988`): squares each way, and all of them.
const OWN_SIDE: std::ops::RangeInclusive<u16> = 20..=250;
const OWN_AREA: std::ops::RangeInclusive<u32> = 1000..=10_000;
const OWN_RULE: &str =
    "Two numbers from 20 to 250, as 60x90: 1,000 squares at least and 10,000 at most.";

/// The lines of the original's "Select Custom Features" (`@ADVANCED`) that are here, by their place among its six. They are
/// asked anew for each game.
const FEATURES: [(usize, &str); 6] = [
    (0, "Simplified Combat"),
    (1, "Flat World"),
    (2, "Select Computer Opponents"),
    (3, "Accelerated Startup"),
    (4, "Bloodlust (No spaceships allowed)"),
    (5, "Don't Restart Eliminated Players"),
];

/// "Select Computer Opponents" among [`FEATURES`].
const OPPONENTS: usize = 2;
/// "Accelerated Startup", which asks for the year in a box of its own (`@ACCELERATED`).
const ACCELERATED: usize = 3;
/// The turns that a game can begin on.
const STARTS: [i16; 3] = [1, 21, 41];

/// The columns and rows of one's own size: two numbers with anything but digits between them.
fn own_size(typed: &str) -> Option<(u16, u16)> {
    let mut numbers = (typed.split(|c: char| !c.is_ascii_digit())).filter(|n| !n.is_empty());
    let (x, y) = (numbers.next()?.parse().ok()?, numbers.next()?.parse().ok()?);
    let fits = [x, y].iter().all(|n| OWN_SIDE.contains(n))
        && OWN_AREA.contains(&(u32::from(x) * u32::from(y)));
    (numbers.next().is_none() && fits).then_some((x, y))
}

/// The land percentages of the land-mass box; the middle one is today's default.
const LAND: [u8; 3] = [30, 47, 65];

/// The rows preselected the first time: the original's own dialog defaults (owner decision,
/// 2026-12-23), so accepting every box is not Quick Start's game. Barbarians are the one that
/// differs from it in play (row 2, Restless Tribes); `barbarians: 0` would make it neutral.
const PRESELECTED: storage::NewGameMemory = storage::NewGameMemory {
    size: 1,
    mass: 1,
    form: 1,
    climate: 1,
    temperature: 1,
    age: 1,
    barbarians: 2,
    female: false,
    tribe: 0,
    name: None,
    style: None,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Step {
    Size,
    OwnSize,
    LandMass,
    LandForm,
    Climate,
    Temperature,
    Age,
    Difficulty,
    Competition,
    Barbarians,
    /// With "Accelerated Startup" alone.
    StartYear,
    Gender,
    Tribe,
    /// What the people are called and what is theirs, behind "Custom" at the tribes.
    People,
    Adjective,
    /// The titles, a row for each government, and one of them.
    Titles,
    Title(u8),
    LeaderName,
    CityStyle,
    /// One opponent after the other, by their slots (`0x417347`).
    Opponent(u8),
}

impl Step {
    /// Whether the box has a field instead of rows.
    pub(super) fn is_typed(self) -> bool {
        matches!(self, Step::OwnSize) || self.is_name()
    }

    fn is_name(self) -> bool {
        matches!(
            self,
            Step::People | Step::Adjective | Step::Title(_) | Step::LeaderName
        )
    }
}

/// Everything the boxes choose.
pub(super) struct Wizard {
    steps: Vec<Step>,
    at: usize,
    resources: Resources,
    atlas: Atlas,
    words: Option<String>,
    tribes: Vec<Tribe>,
    pub(super) size: usize,
    /// Columns and rows of one's own, in place of `size`.
    pub(super) own_size: Option<(u16, u16)>,
    pub(super) mass: usize,
    pub(super) form: usize,
    pub(super) climate: usize,
    pub(super) temperature: usize,
    pub(super) age: usize,
    pub(super) difficulty: u8,
    pub(super) civs: u8,
    pub(super) barbarians: u8,
    /// Which of [`FEATURES`] are on.
    pub(super) features: [bool; 6],
    pub(super) female: bool,
    pub(super) tribe: usize,
    /// `None`: the tribe's own name for the gender.
    pub(super) name: Option<String>,
    /// `None`: the tribe's own.
    people: Option<String>,
    adjective: Option<String>,
    titles: [Option<String>; TITLES],
    pub(super) style: u8,
    /// The row of [`STARTS`].
    start: u8,
    /// The slots to choose opponents for, with the tribes of each, once the player's own tribe is settled.
    opponents: Vec<Opponent>,
    /// The chosen leaders; `None` is "Random".
    rivals: [Option<u8>; RIVALS],
}

impl Wizard {
    /// The tribe is called as the Rules have it.
    fn forget_own_names(&mut self) {
        (self.people, self.adjective, self.titles) = Default::default();
        self.steps
            .retain(|s| !matches!(s, Step::People | Step::Adjective | Step::Titles));
    }

    /// What the field of the box holds when nothing else was typed.
    fn plain_name(&self) -> String {
        let tribe = self.tribes.get(self.tribe);
        match self.step() {
            Step::People => tribe.map(|t| t.plural.clone()).unwrap_or_default(),
            Step::Adjective => tribe.map(|t| t.adjective.clone()).unwrap_or_default(),
            Step::Title(g) => self.plain_title(g),
            _ => self.default_name(),
        }
    }

    fn plain_title(&self, government: u8) -> String {
        let row = self.tribes.get(self.tribe).map(|t| usize::from(t.leader));
        let both = super::leader::titles(&self.resources.rules, row, government);
        both.map_or_else(
            String::new,
            |[man, woman]| {
                if self.female {
                    woman
                } else {
                    man
                }
            },
        )
    }

    /// The name that the box asks for.
    fn own_name(&mut self) -> &mut Option<String> {
        match self.step() {
            Step::People => &mut self.people,
            Step::Adjective => &mut self.adjective,
            Step::Title(g) => &mut self.titles[usize::from(g) % TITLES],
            _ => &mut self.name,
        }
    }

    /// Takes the typed name; empty, or the tribe's own, is "not chosen".
    fn keep_name(&mut self, typed: &str) {
        let typed = typed.trim();
        let own = !typed.is_empty() && typed != self.plain_name();
        *self.own_name() = own.then(|| typed.to_string());
    }
    pub(super) fn step(&self) -> Step {
        self.steps[self.at]
    }

    /// What stands behind the box; the choice is ours.
    pub(super) fn scene(&self) -> Scene {
        match self.step() {
            Step::Size | Step::OwnSize | Step::LandMass | Step::LandForm => Scene::Planet,
            Step::Climate => Scene::Rocks,
            Step::Temperature => Scene::Fire,
            Step::Age => Scene::Night,
            Step::Difficulty | Step::Competition => Scene::Joust,
            Step::Barbarians => Scene::Riders,
            Step::StartYear => Scene::Night,
            Step::Gender
            | Step::Tribe
            | Step::People
            | Step::Adjective
            | Step::Titles
            | Step::Title(_)
            | Step::LeaderName => Scene::Book,
            Step::CityStyle => Scene::Palace,
            Step::Opponent(_) => Scene::Joust,
        }
    }

    fn default_name(&self) -> String {
        self.tribes.get(self.tribe).map_or_else(String::new, |t| {
            if self.female {
                t.female_name.clone()
            } else {
                t.male_name.clone()
            }
        })
    }

    fn box_of(&self, key: &str) -> Option<GameBox> {
        game_box(self.words.as_deref()?, key)
    }

    /// The box's title and its `count` choices, from the install when it has them.
    fn wording(&self, key: &str, title: &str, ours: &[&str]) -> (String, Vec<String>) {
        let found = self.box_of(key);
        let title = found
            .as_ref()
            .and_then(|b| b.title.clone())
            .unwrap_or_else(|| title.into());
        let choices = found
            .map(|b| {
                if b.options.is_empty() {
                    b.text
                } else {
                    b.options
                }
            })
            .filter(|c| c.len() == ours.len())
            .unwrap_or_else(|| ours.iter().map(|&s| s.into()).collect());
        (title, choices)
    }

    /// A custom feature in the original's words, with whether it is on.
    fn feature_label(&self, which: usize) -> String {
        let (line, ours) = FEATURES[which];
        let native = self.box_of("ADVANCED").filter(|b| b.options.len() == 6);
        let words = native.map_or_else(|| ours.into(), |b| b.options[line].clone());
        format!(
            "{words}: {}",
            if self.features[which] { "on" } else { "off" }
        )
    }

    /// Title and rows of the current step; empty rows for the name box.
    fn page(&self) -> (String, Vec<String>) {
        match self.step() {
            Step::Size => self.wording(
                "SIZEOFMAP",
                "Select Size of World",
                &["Small (40x50)", "Normal (50x80)", "Large (75x120)"],
            ),
            Step::OwnSize => (
                self.box_of("CUSTOMSIZE")
                    .and_then(|b| b.title)
                    .unwrap_or_else(|| "Select Custom World Size".into()),
                Vec::new(),
            ),
            Step::LandMass => self.wording(
                "CUSTOMLAND",
                "Customize: Land Mass",
                &["Small", "Normal", "Large"],
            ),
            Step::LandForm => self.wording(
                "CUSTOMFORM",
                "Customize: Land Form",
                &["Archipelago", "Varied", "Continents"],
            ),
            Step::Climate => self.wording(
                "CUSTOMCLIMATE",
                "Customize: Climate",
                &["Arid", "Normal", "Wet"],
            ),
            Step::Temperature => self.wording(
                "CUSTOMTEMP",
                "Customize: Temperature",
                &["Cool", "Temperate", "Warm"],
            ),
            Step::Age => self.wording(
                "CUSTOMAGE",
                "Customize: Age",
                &["3 billion years", "4 billion years", "5 billion years"],
            ),
            Step::Difficulty => self.wording(
                "DIFFICULTY",
                "Select Difficulty Level",
                &levels::DIFFICULTIES,
            ),
            Step::Competition => {
                let (title, mut rows) = self.wording(
                    "ENEMIES",
                    "Select Level Of Competition",
                    &[
                        "7 Civilizations",
                        "6 Civilizations",
                        "5 Civilizations",
                        "4 Civilizations",
                        "3 Civilizations",
                    ],
                );
                // ToTEngine also allows a game of two.
                rows.push("2 Civilizations".into());
                (title, rows)
            }
            Step::Barbarians => self.wording(
                "BARBARITY",
                "Select Level Of Barbarian Activity",
                &levels::BARBARIANS,
            ),
            Step::StartYear => {
                let (title, rows) = self.wording(
                    "ACCELERATED",
                    "Select Starting Year",
                    &[
                        "%NUMBER0 B.C. (Normal Start)",
                        "%NUMBER1 B.C.",
                        "%NUMBER2 B.C. (Accelerated Start)",
                    ],
                );
                let years = STARTS.map(|turn| self.year_of(turn));
                let fill = |(k, row): (usize, String)| {
                    row.replace(&format!("%NUMBER{k}"), &years[k].to_string())
                };
                (title, rows.into_iter().enumerate().map(fill).collect())
            }
            Step::Gender => self.wording("GENDER", "Select Gender", &["Male", "Female"]),
            Step::Tribe => (
                self.box_of("TRIBE")
                    .and_then(|b| b.title)
                    .unwrap_or_else(|| "Select Your Tribe".into()),
                self.tribes.iter().map(|t| t.plural.clone()).collect(),
            ),
            Step::People | Step::Adjective => (
                self.box_of("CUSTOMTRIBE")
                    .and_then(|b| b.title)
                    .unwrap_or_else(|| "Customize Your Tribe".into()),
                Vec::new(),
            ),
            Step::Titles | Step::Title(_) => {
                let title = self.box_of("CUSTOMTRIBE2").and_then(|b| b.title);
                let title = title.unwrap_or_else(|| "Set Your Official Titles".into());
                let rows = (0..TITLES as u8).filter(|_| self.step() == Step::Titles);
                let row = |g| {
                    let own = self.titles[usize::from(g)].clone();
                    let own = own.unwrap_or_else(|| self.plain_title(g));
                    format!("{}: {own}", self.government(g))
                };
                (title, rows.map(row).collect())
            }
            Step::LeaderName => (
                self.box_of("NAME")
                    .and_then(|b| b.title)
                    .unwrap_or_else(|| "Please Enter Your Name".into()),
                Vec::new(),
            ),
            Step::Opponent(n) => {
                let found = self.box_of("OPPONENT");
                let title = found.as_ref().and_then(|b| b.title.clone());
                let title = title.unwrap_or_else(|| "Select Opponent #%NUMBER0".into());
                let random = found.and_then(|b| b.options.into_iter().next());
                let random = random.unwrap_or_else(|| "Random".into());
                let tribes = self.rivals_for(n).iter();
                let tribes = tribes.map(|t| format!("{} ({})", t.plural, t.male_name));
                (
                    title.replace("%NUMBER0", &(n + 1).to_string()),
                    std::iter::once(random).chain(tribes).collect(),
                )
            }
            Step::CityStyle => {
                let ours = [
                    "Bronze Age Monolith",
                    "Classical Forum",
                    "Far East Pavilion",
                    "Medieval Castle",
                ];
                let rows = ours
                    .iter()
                    .enumerate()
                    .map(|(i, &ours)| {
                        self.resources
                            .labels
                            .as_ref()
                            .and_then(|l| l.get(246 + i))
                            .unwrap_or(ours)
                            .to_string()
                    })
                    .collect();
                (
                    self.box_of("CUSTOMCITY")
                        .and_then(|b| b.title)
                        .unwrap_or_else(|| "Select Your City Style".into()),
                    rows,
                )
            }
        }
    }

    pub(super) fn title(&self) -> String {
        self.page().0
    }

    fn government(&self, number: u8) -> String {
        let names = self.resources.rules.section("GOVERNMENTS");
        let name = names.and_then(|s| s.rows.get(usize::from(number))?.first());
        name.map_or_else(
            || super::routes::GOVERNMENTS[usize::from(number) % TITLES].into(),
            |n| n.trim().to_string(),
        )
    }

    /// The words before the field of a box that asks for text.
    fn field_label(&self) -> String {
        let line = |n: usize, ours: &str| {
            let found = self.box_of("CUSTOMTRIBE").filter(|b| b.options.len() == 3);
            found.map_or_else(|| ours.into(), |b| b.options[n].clone())
        };
        match self.step() {
            Step::OwnSize => "Columns x rows:".into(),
            Step::People => line(1, "Tribe:"),
            Step::Adjective => line(2, "Adjective:"),
            Step::Title(g) => format!("{}:", self.government(g)),
            _ => "Name:".into(),
        }
    }

    /// The row of the current step's choice.
    fn selected(&self) -> usize {
        match self.step() {
            // No row is marked beside a size of one's own.
            Step::Size => self.own_size.map_or(self.size, |_| usize::MAX),
            Step::LandMass => self.mass,
            Step::LandForm => self.form,
            Step::Climate => self.climate,
            Step::Temperature => self.temperature,
            Step::Age => self.age,
            Step::Difficulty => usize::from(self.difficulty),
            Step::Competition => usize::from(7 - self.civs),
            Step::Barbarians => usize::from(self.barbarians),
            Step::StartYear => usize::from(self.start),
            Step::Gender => usize::from(self.female),
            Step::Tribe => self.tribe,
            // Nothing is chosen among the titles: a row opens its box.
            Step::Titles => usize::MAX,
            Step::CityStyle => usize::from(self.style),
            Step::Opponent(n) => {
                let chosen = self.rivals[usize::from(n) % RIVALS];
                let at = self.rivals_for(n).iter();
                at.map(|t| Some(t.leader))
                    .position(|l| l == chosen)
                    .map_or(0, |at| at + 1)
            }
            _ => 0,
        }
    }

    fn select(&mut self, row: usize) {
        if row >= self.page().1.len() {
            return;
        }
        match self.step() {
            Step::Size => {
                self.size = row;
                self.own_size = None;
                self.steps.retain(|&s| s != Step::OwnSize);
            }
            Step::LandMass => self.mass = row,
            Step::LandForm => self.form = row,
            Step::Climate => self.climate = row,
            Step::Temperature => self.temperature = row,
            Step::Age => self.age = row,
            Step::Difficulty => self.difficulty = row as u8,
            Step::Competition => self.civs = 7 - row as u8,
            Step::Barbarians => self.barbarians = row as u8,
            Step::StartYear => self.start = row as u8,
            Step::Gender => self.female = row == 1,
            Step::Tribe => {
                if row != self.tribe {
                    self.tribe = row;
                    // Both boxes that follow are prefilled from the tribe.
                    self.name = None;
                    self.forget_own_names();
                    self.style = self.tribes[row].style;
                }
            }
            Step::CityStyle => self.style = row as u8,
            Step::Opponent(n) => {
                let tribe = row.checked_sub(1).and_then(|r| self.rivals_for(n).get(r));
                self.rivals[usize::from(n) % RIVALS] = tribe.map(|t| t.leader);
            }
            _ => {}
        }
    }

    /// The year of a turn, B.C., in a world of this size.
    fn year_of(&self, turn: i16) -> i32 {
        let (width, height) = self.size();
        let flags = engine::newgame::size_flags(usize::from(width) / 2 * usize::from(height));
        -engine::calendar::year(turn, self.difficulty, flags, Default::default())
    }

    /// The world's width and height as the engine counts them.
    fn size(&self) -> (u16, u16) {
        match self.own_size {
            Some((x, y)) => (2 * x, y),
            None => SIZES[self.size.min(2)],
        }
    }

    /// The tribes that can be opponent `n`.
    fn rivals_for(&self, n: u8) -> &[Tribe] {
        self.opponents.get(usize::from(n)).map_or(&[], |o| &o.1)
    }

    /// Whether the features that need tribes can be chosen.
    fn offers(&self, feature: usize) -> bool {
        feature != OPPONENTS || !self.tribes.is_empty()
    }

    /// The opponents are asked for after the last of the other boxes.
    fn asks_for_opponents(&self) -> bool {
        self.step() == Step::CityStyle && self.features[OPPONENTS]
    }

    /// A box for each opponent of this game. A choice made before holds where the slot is the same still.
    fn ask_for(&mut self, opponents: Vec<Opponent>) {
        self.steps.truncate(self.at + 1);
        let slots = 0..opponents.len() as u8;
        self.steps.extend(slots.map(Step::Opponent));
        let chosen = self.rivals;
        let was = std::mem::replace(&mut self.opponents, opponents);
        self.rivals = [None; RIVALS];
        for (rival, (slot, _)) in self.rivals.iter_mut().zip(&self.opponents) {
            let before = was.iter().position(|o| o.0 == *slot);
            *rival = before.and_then(|n| chosen[n]);
        }
    }

    /// Whether the box has the original's "Random" button.
    fn random(&self) -> bool {
        matches!(
            self.step(),
            Step::LandMass
                | Step::LandForm
                | Step::Climate
                | Step::Temperature
                | Step::Age
                | Step::Competition
                | Step::Barbarians
        )
    }

    /// The "Random" button, with the original's ranges; `draw` is a random number.
    ///
    /// Land form is not uniform (`0x417bf9..0x417c2f`): it is Varied, except that one draw in
    /// three copies the land-mass row (Small gives Archipelago, Large gives Continents).
    pub(super) fn pick_random(&mut self, draw: u32) {
        let three = (draw % 3) as usize;
        match self.step() {
            Step::LandMass => self.mass = three,
            Step::LandForm => self.form = if three == 0 { self.mass } else { 1 },
            Step::Climate => self.climate = three,
            Step::Temperature => self.temperature = three,
            Step::Age => self.age = three,
            Step::Competition => self.civs = (draw % 5) as u8 + 3,
            Step::Barbarians => {
                self.barbarians = match self.difficulty {
                    0 | 1 => self.difficulty + (draw % 2) as u8,
                    2..=4 => 1 + (draw % 3) as u8,
                    _ => 2 + (draw % 2) as u8,
                }
            }
            _ => {}
        }
    }

    /// The lines under the box, for what is not in it.
    fn notes(&self) -> &'static [&'static str] {
        match self.step() {
            Step::Size => &[
                "Not supported: the Extended, Fantasy and Science Fiction games, custom",
                "rules and ready-made maps.",
            ],
            Step::OwnSize => &[OWN_RULE],
            Step::LandMass | Step::LandForm | Step::Climate | Step::Temperature | Step::Age => &[
                "ToTEngine's world generator is its own, not the original's: what each",
                "setting does here is our design. The middle one is the usual world.",
            ],
            Step::People | Step::Adjective => &[
                "Up to 23 characters; leave it empty for the tribe's own. Its cities keep the names",
                "of the tribe.",
            ],
            Step::Titles => &["Choose a government to change its title."],
            Step::Title(_) => &["Up to 23 characters; leave it empty for the usual title."],
            Step::LeaderName => &["Up to 23 characters; leave it empty for the tribe's own."],
            Step::Competition => &[
                "The original's AI plays by the original's own rules: it makes treaties and wars, sends",
                "emissaries and may see the whole map. For a new world it is never chosen for you, and",
                "a later version may not continue a game saved against it.",
            ],
            _ if self.tribes.is_empty() && self.step() == Step::Barbarians => {
                &["These rules have no full leader table: no tribe to choose."]
            }
            _ => &[],
        }
    }

    fn options(&self) -> Result<Options, String> {
        let shape = Shape {
            form: self.form as i8 - 1,
            climate: self.climate as i8 - 1,
            temperature: self.temperature as i8 - 1,
            age: self.age as i8 - 1,
            flat: self.features[1],
        };
        let tribes = match self.tribes.get(self.tribe) {
            None => Tribes::None,
            Some(t) => {
                let own = |name: &Option<String>| name.as_deref().map(Name::new).transpose();
                let mut titles = [None; TITLES];
                for (title, own_title) in titles.iter_mut().zip(&self.titles) {
                    *title = own(own_title)?;
                }
                Tribes::Player(Player {
                    leader: t.leader,
                    female: self.female,
                    style: (self.style != t.style).then_some(self.style),
                    name: own(&self.name.clone().filter(|n| *n != self.default_name()))?,
                    people: own(&self.people)?,
                    adjective: own(&self.adjective)?,
                    titles,
                    rivals: if self.features[OPPONENTS] {
                        self.rivals
                    } else {
                        [None; RIVALS]
                    },
                })
            }
        };
        Ok(Options {
            barbarians: self.barbarians,
            tribes,
            shape,
            simple_combat: self.features[0],
            bloodlust: self.features[4],
            no_restart: self.features[5],
            start: if self.features[ACCELERATED] {
                self.start
            } else {
                0
            },
        })
    }
}

/// Where the parts of a box stand: it is as large as its words, with a picture above them, and its buttons are at the same
/// place in every box.
#[derive(Clone, Copy)]
pub(super) struct Places {
    pub(super) top: f64,
    picture: f64,
    pub(super) title: f64,
    pub(super) rows: f64,
    extra: f64,
    notes: f64,
    pub(super) bottom: f64,
}

impl Places {
    /// Top and height of the box.
    pub(super) fn down(&self) -> (f64, f64) {
        (self.top, self.bottom - self.top)
    }
}

const FOOT: f64 = 626.;
/// The picture's height where there is room, and the highest place of a box.
const PICTURE: f64 = 210.;
const HIGHEST: f64 = 40.;

impl Wizard {
    /// The step stands before the world's shape was asked for.
    fn offers_shape(&self) -> bool {
        self.step() == Step::Size && !self.steps.contains(&Step::LandMass)
    }

    pub(super) fn places(&self) -> Places {
        let step = self.step();
        let rows = match step {
            Step::Tribe => self.tribes.len().min(11),
            step if step.is_typed() => 3,
            _ => self.page().1.len(),
        };
        let extra = match step {
            Step::Barbarians => {
                let offered = (0..FEATURES.len()).filter(|&f| self.offers(f)).count();
                36. * offered as f64 + 8.
            }
            Step::Competition => 44.,
            _ if self.offers_shape() => 44.,
            _ => 0.,
        };
        let notes = match self.notes().len() {
            0 => 0.,
            n => n as f64 * 20. + 12.,
        };
        let notes = FOOT - 14. - notes;
        let extra = notes - extra;
        let rows = extra - rows as f64 * 29. - 8.;
        let title = rows - 36.;
        let picture = (title - 14. - HIGHEST).min(PICTURE);
        Places {
            top: title - 14. - picture,
            picture,
            title,
            rows,
            extra,
            notes,
            bottom: FOOT + 60.,
        }
    }
}

/// Two columns of tribes, and one of everything else.
fn row_rect(step: Step, row: usize, top: f64) -> (f64, f64, f64, f64) {
    if step == Step::Tribe {
        (
            212. + (row / 11) as f64 * 302.,
            top + (row % 11) as f64 * 29.,
            298.,
            27.,
        )
    } else {
        (212., top + row as f64 * 29., 600., 27.)
    }
}

/// Who will play the other civs: on the setup screen, in the box that asks for their number and in a
/// scenario's preflight.
pub(super) fn opponents_label(policy: AiPolicy) -> String {
    match policy {
        AiPolicy::OriginalUnits1 => "Opponents: the original's AI".into(),
        AiPolicy::BuiltIn1 | AiPolicy::AiV1 => "Opponents: built-in".into(),
        bot => format!("Opponents: {}", watch::bot_name(bot)),
    }
}

/// The other choice.
pub(super) fn other_opponents(policy: AiPolicy) -> AiPolicy {
    match policy {
        AiPolicy::OriginalUnits1 => AiPolicy::BuiltIn1,
        _ => AiPolicy::OriginalUnits1,
    }
}

impl Client {
    /// The player's `Game.txt`, for the boxes before a game is loaded.
    fn setup_words(&self, resources: &Resources) -> Option<String> {
        let home = self.home.trim();
        if home.is_empty() {
            return None;
        }
        [resources.profile.as_str(), "Original"]
            .iter()
            .find_map(|folder| {
                std::fs::read(Path::new(home).join(folder).join("Game.txt"))
                    .ok()
                    .map(|bytes| tot_kit::latin1(&bytes))
            })
    }

    /// The sprite of a city of `owner`: the original's choice by style, era, size, palace and walls; the plain one for
    /// `large` where the civs have no style, or the sheet no such picture.
    pub(super) fn city_sprite(&self, owner: u8, size: u16, at: (u16, u16), large: bool) -> String {
        let styled = self.loaded.as_ref().and_then(|l| {
            let look = l
                .session
                .city_look(&l.city_styles, owner, size, self.there(at))?;
            let kind = if look.walled { "city-walled" } else { "city" };
            let name = format!("{kind}-{}-{}", look.row, look.column);
            self.atlas()?.sprites.contains_key(&name).then_some(name)
        });
        styled.unwrap_or_else(|| format!("city-{}", u8::from(large)))
    }

    /// "Leader of the People" for the title, in a game with tribes.
    pub(super) fn tribe_name(&self) -> Option<String> {
        let (leader, plural) = self.loaded.as_ref()?.session.tribe()?;
        Some(format!("{leader} of the {plural}"))
    }

    /// Open the sequence; `custom_world` adds the original's "Customize World" boxes.
    pub(super) fn open_wizard(&mut self, custom_world: bool) -> Result<(), String> {
        if self.loaded.is_some() {
            return Err("Start a new game from the Game menu first".into());
        }
        let (resources, atlas) = self.load_resources()?;
        let words = self.setup_words(&resources);
        let tribes = tribes::tribes(&resources.rules);
        let memory = storage::load_setup_memory(&self.saves).and_then(|m| m.new_game);
        // The last choices, else the preselected rows.
        let m = memory.unwrap_or(PRESELECTED);
        let tribe = usize::from(m.tribe).min(tribes.len().saturating_sub(1));
        let style = m
            .style
            .or_else(|| tribes.get(tribe).map(|t| t.style))
            .unwrap_or(0);
        let mut steps = vec![Step::Size];
        if custom_world {
            steps.extend([
                Step::LandMass,
                Step::LandForm,
                Step::Climate,
                Step::Temperature,
                Step::Age,
            ]);
        }
        steps.extend([Step::Difficulty, Step::Competition, Step::Barbarians]);
        if !tribes.is_empty() {
            steps.extend([Step::Gender, Step::Tribe, Step::LeaderName, Step::CityStyle]);
        }
        // Without the custom-world boxes the world is the usual one.
        let shaped = |v: u8| if custom_world { usize::from(v) } else { 1 };
        self.wizard = Some(Box::new(Wizard {
            steps,
            at: 0,
            resources,
            atlas,
            words,
            tribes,
            size: usize::from(m.size),
            own_size: None,
            mass: shaped(m.mass),
            form: shaped(m.form),
            climate: shaped(m.climate),
            temperature: shaped(m.temperature),
            age: shaped(m.age),
            difficulty: self.difficulty,
            civs: self.civs,
            barbarians: m.barbarians,
            features: [false; 6],
            female: m.female,
            tribe,
            name: m.name,
            people: None,
            adjective: None,
            titles: Default::default(),
            style,
            start: 0,
            opponents: Vec::new(),
            rivals: [None; RIVALS],
        }));
        self.editing.clear();
        self.open(Modal::Wizard);
        self.enter_step();
        Ok(())
    }

    /// Prepare the field and focus of the step just shown.
    fn enter_step(&mut self) {
        self.modal_id += 1;
        let Some(w) = self.wizard.as_deref_mut() else {
            return;
        };
        self.entry = match w.step() {
            step if step.is_name() => {
                let plain = w.plain_name();
                w.own_name().clone().unwrap_or(plain)
            }
            Step::OwnSize => {
                let (x, y) = (w.own_size).unwrap_or_else(|| {
                    let (width, height) = SIZES[w.size.min(2)];
                    (width / 2, height)
                });
                format!("{x}x{y}")
            }
            _ => String::new(),
        };
        // Focus starts on OK, after the rows.
        self.focus_button = w.page().1.len();
    }

    pub(super) fn wizard_action(&mut self, a: Action) -> Result<(), String> {
        let Some(w) = self.wizard.as_deref_mut() else {
            self.modal = None;
            return Ok(());
        };
        match a {
            Action::Pick(row) if w.step() == Step::Titles => {
                if row < TITLES {
                    w.at += 1;
                    w.steps.insert(w.at, Step::Title(row as u8));
                    self.enter_step();
                }
                Ok(())
            }
            Action::Pick(row) => {
                w.select(row);
                // The rows do not move; focus stays where the click or Tab put it.
                Ok(())
            }
            Action::Opponents => {
                self.opponents = other_opponents(self.opponents);
                Ok(())
            }
            Action::Feature(which) => {
                if let Some(on) = w.features.get_mut(which) {
                    *on = !*on;
                }
                if which == ACCELERATED {
                    w.steps.retain(|&s| s != Step::StartYear);
                    if w.features[ACCELERATED] {
                        w.steps.insert(w.at + 1, Step::StartYear);
                    }
                }
                if !w.features[OPPONENTS] {
                    w.steps.retain(|s| !matches!(s, Step::Opponent(_)));
                }
                Ok(())
            }
            Action::OwnSize => {
                if w.step() == Step::Size {
                    if !w.steps.contains(&Step::OwnSize) {
                        w.steps.insert(w.at + 1, Step::OwnSize);
                    }
                    w.at += 1;
                    self.enter_step();
                } else if w.step() == Step::Tribe {
                    if !w.steps.contains(&Step::People) {
                        let own = [Step::People, Step::Adjective];
                        w.steps.splice(w.at + 1..w.at + 1, own);
                    }
                    w.at += 1;
                    self.enter_step();
                }
                Ok(())
            }
            Action::OwnTitles => {
                if w.step() == Step::Adjective {
                    own_name_fits(&self.entry)?;
                    w.keep_name(&self.entry);
                    if !w.steps.contains(&Step::Titles) {
                        w.steps.insert(w.at + 1, Step::Titles);
                    }
                    w.at += 1;
                    self.enter_step();
                }
                Ok(())
            }
            Action::WizardRandom => {
                let mut bytes = [0; 4];
                getrandom::fill(&mut bytes).map_err(|e| format!("Randomness unavailable: {e}"))?;
                w.pick_random(u32::from_le_bytes(bytes));
                Ok(())
            }
            Action::Cancel => {
                if matches!(w.step(), Step::Title(_)) {
                    // Back to the titles, this one as it was.
                    w.steps.remove(w.at);
                } else if w.step().is_name() {
                    w.keep_name(&self.entry);
                }
                let own = w.people.iter().chain(&w.adjective);
                let own = own.chain(w.titles.iter().flatten()).count();
                if w.step() == Step::People && own == 0 {
                    // Left without a name: the tribe holds.
                    w.forget_own_names();
                }
                if w.step() == Step::OwnSize && w.own_size.is_none() {
                    // Left without a size: the rows hold.
                    w.steps.remove(w.at);
                }
                if w.at == 0 {
                    self.wizard = None;
                    self.modal = None;
                    self.focus_button = 0;
                } else {
                    w.at -= 1;
                    self.enter_step();
                }
                Ok(())
            }
            Action::Accept => {
                if w.step().is_name() {
                    own_name_fits(&self.entry)?;
                    w.keep_name(&self.entry);
                }
                if matches!(w.step(), Step::Title(_)) {
                    w.steps.remove(w.at);
                    w.at -= 1;
                    self.enter_step();
                    return Ok(());
                }
                if w.step() == Step::OwnSize {
                    w.own_size = Some(own_size(&self.entry).ok_or(OWN_RULE)?);
                }
                if w.asks_for_opponents() {
                    let config = self.wizard_config()?;
                    let w = self.wizard.as_deref_mut().ok_or("no new game")?;
                    let opponents = config.opponents(&w.resources.rules)?;
                    w.ask_for(opponents);
                }
                let w = self.wizard.as_deref_mut().ok_or("no new game")?;
                if w.at + 1 < w.steps.len() {
                    w.at += 1;
                    self.enter_step();
                    Ok(())
                } else {
                    self.start_wizard_game()
                }
            }
            _ => Ok(()),
        }
    }

    pub(super) fn wizard_key(&mut self, key: &str) -> Result<(), String> {
        match key {
            "Enter" => {
                let action = self
                    .buttons()
                    .get(self.focus_button)
                    .map(|b| b.action.clone());
                match action {
                    Some(Action::Pick(row))
                        if self
                            .wizard
                            .as_ref()
                            .is_some_and(|w| w.step() == Step::Titles) =>
                    {
                        self.wizard_action(Action::Pick(row))
                    }
                    Some(Action::Pick(row)) => {
                        self.wizard_action(Action::Pick(row))?;
                        self.wizard_action(Action::Accept)
                    }
                    Some(a @ Action::NewGameBoxes(_)) => self.action(a),
                    Some(
                        a @ (Action::Cancel
                        | Action::WizardRandom
                        | Action::Opponents
                        | Action::OwnSize
                        | Action::OwnTitles
                        | Action::Feature(_)),
                    ) => self.wizard_action(a),
                    _ => self.wizard_action(Action::Accept),
                }
            }
            "Escape" => self.wizard_action(Action::Cancel),
            "ArrowUp" | "ArrowDown" | "ArrowLeft" | "ArrowRight" => {
                let Some(w) = self.wizard.as_deref_mut() else {
                    return Ok(());
                };
                let count = w.page().1.len();
                if count == 0 {
                    return Ok(());
                }
                // From a size of one's own the arrows go back to the rows.
                let at = w.selected().min(count - 1) as isize;
                let step: isize = match key {
                    "ArrowUp" => -1,
                    "ArrowDown" => 1,
                    "ArrowLeft" if w.step() == Step::Tribe => -11,
                    "ArrowRight" if w.step() == Step::Tribe => 11,
                    _ => 0,
                };
                let to = (at + step).clamp(0, count as isize - 1);
                w.select(to as usize);
                Ok(())
            }
            _ => Ok(()),
        }
    }

    pub(super) fn wizard_buttons(&self) -> Vec<Button> {
        let Some(w) = self.wizard.as_deref() else {
            return Vec::new();
        };
        let step = w.step();
        let places = w.places();
        let selected = w.selected();
        let mut out: Vec<Button> = w
            .page()
            .1
            .iter()
            .enumerate()
            .map(|(row, label)| {
                let (x, y, width, h) = row_rect(step, row, places.rows);
                let mark = match step {
                    Step::Titles => "▸",
                    _ if row == selected => "●",
                    _ => "○",
                };
                Button {
                    x,
                    y,
                    w: width,
                    h,
                    label: format!("{mark} {label}"),
                    action: Action::Pick(row),
                }
            })
            .collect();
        let mut add = |x: f64, width: f64, label: &str, action| {
            out.push(Button {
                x,
                y: FOOT,
                w: width,
                h: 40.,
                label: label.into(),
                action,
            })
        };
        let last = w.at + 1 == w.steps.len() && !w.asks_for_opponents();
        add(
            212.,
            240.,
            if last {
                "Start game [Enter]"
            } else {
                "OK [Enter]"
            },
            Action::Accept,
        );
        if w.random() {
            add(462., 100., "Random", Action::WizardRandom);
        }
        if step == Step::Size {
            let label = match w.own_size {
                Some((x, y)) => format!("Custom {x}x{y}"),
                None => "Custom".into(),
            };
            add(462., 100., &label, Action::OwnSize);
        }
        if step == Step::Tribe {
            add(462., 100., "Custom", Action::OwnSize);
        }
        if step == Step::Adjective {
            add(462., 100., "Titles", Action::OwnTitles);
        }
        // The original has it beside "Start a New Game"; here it leads to the same first box.
        let shape = w.offers_shape();
        add(
            572.,
            240.,
            if w.at == 0 {
                "Close [Esc]"
            } else {
                "Back [Esc]"
            },
            Action::Cancel,
        );
        if shape {
            out.push(Button {
                x: 212.,
                y: places.extra,
                w: 300.,
                h: 32.,
                label: "Customize World…".into(),
                action: Action::NewGameBoxes(true),
            });
        }
        if step == Step::Competition {
            out.push(Button {
                x: 212.,
                y: places.extra,
                w: 600.,
                h: 32.,
                label: opponents_label(self.opponents),
                action: Action::Opponents,
            });
        }
        if step == Step::Barbarians {
            let offered = (0..FEATURES.len()).filter(|&f| w.offers(f));
            out.extend(offered.enumerate().map(|(row, which)| Button {
                x: 212.,
                y: places.extra + row as f64 * 36.,
                w: 600.,
                h: 32.,
                label: w.feature_label(which),
                action: Action::Feature(which),
            }));
        }
        out
    }

    pub(super) fn wizard_draws(&self, draws: &mut Vec<Draw>) {
        let Some(w) = self.wizard.as_deref() else {
            return;
        };
        let places = w.places();
        draws.push(self.scene_draw(w.scene(), (182., places.top + 2.), (660., places.picture)));
        for (i, line) in w.notes().iter().enumerate() {
            draws.push(text(
                212.,
                places.notes + i as f64 * 20.,
                line,
                style::TYPE_SMALL,
                style::text(),
            ));
        }
        if w.step().is_typed() {
            let what = w.field_label();
            draws.push(text(
                212.,
                places.rows,
                &what,
                style::TYPE_BODY,
                style::text(),
            ));
        }
    }

    /// The game that the boxes describe.
    fn wizard_config(&self) -> Result<NewGameConfig, String> {
        let seed = self
            .seed
            .parse::<u32>()
            .map_err(|_| "Seed must be a whole number from 0 to 4294967295")?;
        let w = self.wizard.as_deref().ok_or("no new game")?;
        let (width, height) = w.size();
        Ok(NewGameConfig {
            world: WorldConfig {
                width,
                height,
                seed,
                land_percent: LAND[w.mass.min(2)],
            },
            gameplay_seed: seed,
            civilizations: w.civs,
            difficulty: w.difficulty,
            options: w.options()?,
        })
    }

    fn start_wizard_game(&mut self) -> Result<(), String> {
        let config = self.wizard_config()?;
        let Some(w) = self.wizard.as_deref() else {
            return Ok(());
        };
        let human = config
            .tribe_slot(&w.resources.rules)
            .unwrap_or_else(|| self.human.min(w.civs));
        // A failed start (no room for every civilization, say) keeps the boxes open.
        let rules = w.resources.rules.clone();
        let mut session =
            HumanSession::generated_with_policy(config, rules, human, self.opponents)?;
        session.ask_city_names()?;
        session.ask_corrections()?;
        let mut memory = storage::NewGameMemory {
            size: w.size as u8,
            mass: w.mass as u8,
            form: w.form as u8,
            climate: w.climate as u8,
            temperature: w.temperature as u8,
            age: w.age as u8,
            barbarians: w.barbarians,
            female: w.female,
            tribe: w.tribe as u8,
            name: w.name.clone(),
            style: (!w.tribes.is_empty()).then_some(w.style),
        };
        // "New game…" does not ask about the world, so the remembered custom rows stay (#785).
        if !w.steps.contains(&Step::LandMass) {
            if let Some(last) = storage::load_setup_memory(&self.saves).and_then(|m| m.new_game) {
                memory.mass = last.mass;
                memory.form = last.form;
                memory.climate = last.climate;
                memory.temperature = last.temperature;
                memory.age = last.age;
            }
        }
        let (civs, difficulty) = (w.civs, w.difficulty);
        let w = self.wizard.take().ok_or("no new game")?;
        // The tribe decides this game's slot; the setup screen keeps its own "Human" choice,
        // within the civilizations of a plain start.
        (self.civs, self.difficulty) = (civs, difficulty);
        self.human = self.human.min(civs);
        self.modal = None;
        self.entry.clear();
        self.begin(session, w.resources, w.atlas)?;
        self.remember_setup(Some(memory));
        self.remember_game(None);
        Ok(())
    }
}

/// Empty is none at all, and any other must be one that the game takes.
fn own_name_fits(typed: &str) -> Result<(), String> {
    let typed = typed.trim();
    if typed.is_empty() || Name::new(typed).is_ok() {
        return Ok(());
    }
    Err(format!(
        "A name has at most {NAME_CHARS} characters, without control characters."
    ))
}
