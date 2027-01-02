//! A new game: everything that is chosen for it, and the original's boxes (#567) that ask for one thing each. They open
//! from the page of a new game ([`super::anew`]), which shows all choices at once and begins the game; a box that is left
//! with Esc changes nothing. The choices are remembered for the next time.
//!
//! The wording is read from the player's installation (`Game.txt`, `Labels.txt`) when the
//! sequence opens; without it, as with the open demo, the client's own words are shown. The
//! world settings are ours, as the generator is, and the boxes say so.

use std::path::Path;

use engine::tribes::{
    self, Name, Opponent, Options, Player, Tribe, Tribes, NAME_CHARS, RIVALS, TITLES,
};
use engine::worldgen::{Shape, WorldConfig};

use super::anew::{short, Cell};
use super::ending::{game_box, GameBox};
use super::packs::{Shelf, ShelfAct};
use super::style;
use super::*;
use crate::resources::gallery::Scene;
use crate::resources::packs::Found;

/// The original's map sizes (`@SIZEOFMAP`), as this engine's logical width and height.
const SIZES: [(u16, u16); 3] = [(80, 50), (100, 80), (150, 120)];
/// What one's own size may be (`0x4178f8..0x417988`): squares each way, and all of them.
const OWN_SIDE: std::ops::RangeInclusive<u16> = 20..=250;
const OWN_AREA: std::ops::RangeInclusive<u32> = 1000..=10_000;
const OWN_RULE: &str =
    "Two numbers from 20 to 250, as 60x90: 1,000 squares at least and 10,000 at most.";

/// The lines of the original's "Select Custom Features" (`@ADVANCED`) that are turned on and off, by their place among its
/// six: the fourth, "Accelerated Startup", is the year of the page. They are asked anew for each game.
const FEATURES: [(usize, &str); 5] = [
    (0, "Simplified Combat"),
    (1, "Flat World"),
    (2, "Select Computer Opponents"),
    (4, "Bloodlust (No spaceships allowed)"),
    (5, "Don't Restart Eliminated Players"),
];
/// What the page says of them where they are on.
const FEATURES_SHORT: [&str; 5] = [
    "Simplified Combat",
    "Flat World",
    "Opponents chosen",
    "No spaceships",
    "No new tribes",
];

const SIMPLE: usize = 0;
const FLAT: usize = 1;
/// "Select Computer Opponents" among [`FEATURES`]: asked beside their number, the others in a box of their own.
const OPPONENTS: usize = 2;
const BLOODLUST: usize = 3;
const NO_RESTART: usize = 4;
/// The turns that a game can begin on (`@ACCELERATED`).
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
    kind: None,
    pack: None,
    opponents: None,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Step {
    /// No box: the page with all choices.
    Page,
    /// No box either: the page of the modpacks.
    Modpacks,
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
    /// The custom features but for the two that the opponents and the year have.
    Rules,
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

/// One of the settings of the page: what a click on it asks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Setting {
    Size,
    Land,
    Climate,
    /// Land and climate together: the original's "Customize World".
    World,
    Difficulty,
    Opponents,
    Barbarians,
    People,
    Rules,
    Start,
}

impl Setting {
    fn steps(self) -> &'static [Step] {
        match self {
            Setting::Size => &[Step::Size],
            Setting::Land => &[Step::LandMass, Step::LandForm, Step::Age],
            Setting::Climate => &[Step::Climate, Step::Temperature],
            Setting::World => &[
                Step::LandMass,
                Step::LandForm,
                Step::Climate,
                Step::Temperature,
                Step::Age,
            ],
            Setting::Difficulty => &[Step::Difficulty],
            Setting::Opponents => &[Step::Competition],
            Setting::Barbarians => &[Step::Barbarians],
            Setting::People => &[Step::Gender, Step::Tribe, Step::LeaderName, Step::CityStyle],
            Setting::Rules => &[Step::Rules],
            Setting::Start => &[Step::StartYear],
        }
    }
}

/// Everything the boxes choose.
#[derive(Clone)]
pub(super) struct Chosen {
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
    /// Who plays the others.
    pub(super) policy: AiPolicy,
    pub(super) barbarians: u8,
    /// Which of [`FEATURES`] are on.
    pub(super) features: [bool; 5],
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
    /// The slots to choose opponents for, with the tribes of each.
    opponents: Vec<Opponent>,
    /// The chosen leaders; `None` is "Random".
    rivals: [Option<u8>; RIVALS],
}

/// The page of a new game and the box that is open over it.
pub(super) struct Wizard {
    /// The page, and the boxes of the setting that was clicked.
    steps: Vec<Step>,
    at: usize,
    pub(super) resources: Resources,
    atlas: Atlas,
    words: Option<String>,
    tribes: Vec<Tribe>,
    /// The kinds that this installation has, and the one that is chosen.
    pub(super) kinds: Vec<Kind>,
    pub(super) kind: Kind,
    /// The modpacks that there are, and the one that is chosen with the word that a saved game keeps for it.
    pub(super) found: Found,
    pub(super) pack: Option<(usize, engine::tribes::Pack)>,
    pub(super) shelf: Shelf,
    /// Why the game did not begin.
    pub(super) said: Option<String>,
    pub(super) chosen: Chosen,
    /// The choices before a setting was clicked, and the button that has the focus again afterwards.
    before: Option<(Box<Chosen>, usize)>,
}

/// The level and the number of civilizations of somebody who has chosen neither yet.
const USUAL_DIFFICULTY: u8 = 2;
const USUAL_CIVS: u8 = 5;
/// Who plays the others in a new game, as in a scenario: the original's AI (the owner, 2027-01-01).
pub(super) const USUAL_OPPONENTS: AiPolicy = AiPolicy::OriginalUnits1;

/// The opponents that somebody wants, or ToTEngine's own where the original's AI cannot play by these rules.
pub(super) fn able(wants: AiPolicy, rules: &tot_kit::Rules) -> AiPolicy {
    match wants == AiPolicy::OriginalUnits1 && !engine::native_ai::supported(rules) {
        true => AiPolicy::BuiltIn1,
        false => wants,
    }
}

impl Chosen {
    /// The choices that are remembered; the custom features are asked anew for each game.
    fn of(m: storage::NewGameMemory, tribes: &[Tribe]) -> Self {
        let tribe = usize::from(m.tribe).min(tribes.len().saturating_sub(1));
        let own_style = tribes.get(tribe).map(|t| t.style);
        Self {
            size: usize::from(m.size),
            own_size: None,
            mass: m.mass.into(),
            form: m.form.into(),
            climate: m.climate.into(),
            temperature: m.temperature.into(),
            age: m.age.into(),
            difficulty: USUAL_DIFFICULTY,
            civs: USUAL_CIVS,
            policy: USUAL_OPPONENTS,
            barbarians: m.barbarians,
            features: [false; 5],
            female: m.female,
            tribe,
            name: m.name,
            people: None,
            adjective: None,
            titles: Default::default(),
            style: m.style.or(own_style).unwrap_or(0),
            start: 0,
            opponents: Vec::new(),
            rivals: [None; RIVALS],
        }
    }
}

impl Wizard {
    /// The tribe is called as the Rules have it.
    fn forget_own_names(&mut self) {
        (
            self.chosen.people,
            self.chosen.adjective,
            self.chosen.titles,
        ) = Default::default();
        self.steps
            .retain(|s| !matches!(s, Step::People | Step::Adjective | Step::Titles));
    }

    /// What the field of the box holds when nothing else was typed.
    fn plain_name(&self) -> String {
        let tribe = self.tribes.get(self.chosen.tribe);
        match self.step() {
            Step::People => tribe.map(|t| t.plural.clone()).unwrap_or_default(),
            Step::Adjective => tribe.map(|t| t.adjective.clone()).unwrap_or_default(),
            Step::Title(g) => self.plain_title(g),
            _ => self.default_name(),
        }
    }

    fn plain_title(&self, government: u8) -> String {
        let row = self
            .tribes
            .get(self.chosen.tribe)
            .map(|t| usize::from(t.leader));
        let both = super::leader::titles(&self.resources.rules, row, government);
        both.map_or_else(
            String::new,
            |[man, woman]| {
                if self.chosen.female {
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
            Step::People => &mut self.chosen.people,
            Step::Adjective => &mut self.chosen.adjective,
            Step::Title(g) => &mut self.chosen.titles[usize::from(g) % TITLES],
            _ => &mut self.chosen.name,
        }
    }

    /// Takes the typed name; empty, or the tribe's own, is "not chosen".
    fn keep_name(&mut self, typed: &str) {
        let typed = typed.trim();
        let own = !typed.is_empty() && typed != self.plain_name();
        *self.own_name() = own.then(|| typed.to_string());
    }
    /// Over the page, without anything of a setting.
    pub(super) fn show_the_modpacks(&mut self) {
        self.steps = vec![Step::Page, Step::Modpacks];
        self.at = 1;
    }

    pub(super) fn leave_the_modpacks(&mut self) {
        self.steps.truncate(1);
        self.at = 0;
        self.shelf = Shelf::default();
    }

    pub(super) fn step(&self) -> Step {
        self.steps[self.at]
    }

    /// What stands behind the box; the choice is ours.
    pub(super) fn scene(&self) -> Scene {
        match self.step() {
            Step::Page
            | Step::Modpacks
            | Step::Size
            | Step::OwnSize
            | Step::LandMass
            | Step::LandForm => Scene::Planet,
            Step::Climate => Scene::Rocks,
            Step::Temperature => Scene::Fire,
            Step::Age => Scene::Night,
            Step::Difficulty | Step::Competition | Step::Rules => Scene::Joust,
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
        self.tribes
            .get(self.chosen.tribe)
            .map_or_else(String::new, |t| {
                if self.chosen.female {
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

    #[cfg(test)]
    pub(super) fn people_for_tests(&mut self, tribe: usize) {
        self.chosen.tribe = tribe;
        self.chosen.style = self.tribes[tribe].style;
    }

    /// One of the settings is another than the page has first.
    #[cfg(test)]
    pub(super) fn otherwise_for_tests(&mut self, which: usize) {
        let c = &mut self.chosen;
        match which {
            0 => c.size = 2,
            1 => c.form = 0,
            2 => c.climate = 0,
            3 => c.difficulty = 3,
            4 => c.civs = 6,
            5 => c.policy = AiPolicy::BuiltIn1,
            6 => c.barbarians = 1,
            7 => c.features[BLOODLUST] = true,
            _ => c.start = 1,
        }
    }

    /// What the page shows of every setting.
    pub(super) fn cells(&self) -> Vec<Cell> {
        let c = &self.chosen;
        let mut out = Vec::new();
        let mut add = |what, value: String, other, setting| {
            out.push(Cell {
                what,
                value,
                other,
                setting,
            });
        };
        // A row of a box, as the box calls it.
        let row = |step: Step, n: usize| {
            let rows = self.page_of(step).1;
            short(rows.get(n).map_or("", |r| r.as_str()))
        };
        let (width, height) = self.size();
        let size = match c.own_size {
            Some(_) => "Custom".into(),
            None => row(Step::Size, c.size),
        };
        let size = format!("{size} {}x{height}", width / 2);
        let usual = c.own_size.is_none() && c.size == usize::from(PRESELECTED.size);
        add("World size", size, !usual, Setting::Size);
        let age = ["young", "", "old"][c.age.min(2)];
        let mut land = vec![
            row(Step::LandMass, c.mass),
            row(Step::LandForm, c.form).to_lowercase(),
        ];
        if !age.is_empty() {
            land.push(age.into());
        }
        let usual = (c.mass, c.form, c.age) == (1, 1, 1);
        add("Land", land.join(", "), !usual, Setting::Land);
        let climate = [
            row(Step::Climate, c.climate),
            row(Step::Temperature, c.temperature).to_lowercase(),
        ];
        let usual = (c.climate, c.temperature) == (1, 1);
        add("Climate", climate.join(", "), !usual, Setting::Climate);
        add(
            "Difficulty",
            row(Step::Difficulty, c.difficulty.into()),
            c.difficulty != USUAL_DIFFICULTY,
            Setting::Difficulty,
        );
        let who = watch::bot_name(self.opponents());
        let usual = c.civs == USUAL_CIVS && self.opponents() == USUAL_OPPONENTS;
        let chosen = c.features[OPPONENTS];
        add(
            "Opponents",
            format!("{}, {who}", c.civs - 1),
            !usual || chosen,
            Setting::Opponents,
        );
        add(
            "Barbarians",
            row(Step::Barbarians, c.barbarians.into()),
            c.barbarians != PRESELECTED.barbarians,
            Setting::Barbarians,
        );
        if let Some(tribe) = self.tribes.get(c.tribe) {
            let leader = c.name.clone().unwrap_or_else(|| self.default_name());
            let people = c.people.as_ref().unwrap_or(&tribe.plural);
            add(
                "You are",
                format!("{leader} of the {people}"),
                c.tribe != 0 || c.name.is_some() || c.people.is_some(),
                Setting::People,
            );
        }
        let on: Vec<&str> = [SIMPLE, FLAT, BLOODLUST, NO_RESTART]
            .into_iter()
            .filter(|&f| c.features[f])
            .map(|f| FEATURES_SHORT[f])
            .collect();
        let rules = match on.as_slice() {
            [] => "Standard".into(),
            [one] => (*one).into(),
            more => format!("{} changes", more.len()),
        };
        add("Rules", rules, !on.is_empty(), Setting::Rules);
        if self.kind.family() == 0 && !self.pack.is_some_and(|p| p.1.rules()) {
            add(
                "Begins in",
                row(Step::StartYear, c.start.into()),
                c.start != 0,
                Setting::Start,
            );
        }
        out
    }

    /// A custom feature in the original's words, with whether it is on.
    fn feature_label(&self, which: usize) -> String {
        let (line, ours) = FEATURES[which];
        let native = self.box_of("ADVANCED").filter(|b| b.options.len() == 6);
        let words = native.map_or_else(|| ours.into(), |b| b.options[line].clone());
        format!(
            "{words}: {}",
            if self.chosen.features[which] {
                "on"
            } else {
                "off"
            }
        )
    }

    /// Title and rows of the current step; empty rows for the name box.
    fn page(&self) -> (String, Vec<String>) {
        self.page_of(self.step())
    }

    fn page_of(&self, step: Step) -> (String, Vec<String>) {
        match step {
            Step::Page | Step::Modpacks => (String::new(), Vec::new()),
            Step::Rules => {
                let title = self.box_of("ADVANCED").and_then(|b| b.title);
                let title = title.unwrap_or_else(|| "Select Custom Features".into());
                (title, Vec::new())
            }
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
                let rows = (0..TITLES as u8).filter(|_| step == Step::Titles);
                let row = |g| {
                    let own = self.chosen.titles[usize::from(g)].clone();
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
            Step::Size => self
                .chosen
                .own_size
                .map_or(self.chosen.size, |_| usize::MAX),
            Step::LandMass => self.chosen.mass,
            Step::LandForm => self.chosen.form,
            Step::Climate => self.chosen.climate,
            Step::Temperature => self.chosen.temperature,
            Step::Age => self.chosen.age,
            Step::Difficulty => usize::from(self.chosen.difficulty),
            Step::Competition => usize::from(7 - self.chosen.civs),
            Step::Barbarians => usize::from(self.chosen.barbarians),
            Step::StartYear => usize::from(self.chosen.start),
            Step::Gender => usize::from(self.chosen.female),
            Step::Tribe => self.chosen.tribe,
            // Nothing is chosen among the titles: a row opens its box.
            Step::Titles => usize::MAX,
            Step::CityStyle => usize::from(self.chosen.style),
            Step::Opponent(n) => {
                let chosen = self.chosen.rivals[usize::from(n) % RIVALS];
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
                self.chosen.size = row;
                self.chosen.own_size = None;
                self.steps.retain(|&s| s != Step::OwnSize);
            }
            Step::LandMass => self.chosen.mass = row,
            Step::LandForm => self.chosen.form = row,
            Step::Climate => self.chosen.climate = row,
            Step::Temperature => self.chosen.temperature = row,
            Step::Age => self.chosen.age = row,
            Step::Difficulty => self.chosen.difficulty = row as u8,
            Step::Competition => self.chosen.civs = 7 - row as u8,
            Step::Barbarians => self.chosen.barbarians = row as u8,
            Step::StartYear => self.chosen.start = row as u8,
            Step::Gender => self.chosen.female = row == 1,
            Step::Tribe => {
                if row != self.chosen.tribe {
                    self.chosen.tribe = row;
                    // Both boxes that follow are prefilled from the tribe.
                    self.chosen.name = None;
                    self.forget_own_names();
                    self.chosen.style = self.tribes[row].style;
                }
            }
            Step::CityStyle => self.chosen.style = row as u8,
            Step::Opponent(n) => {
                let tribe = row.checked_sub(1).and_then(|r| self.rivals_for(n).get(r));
                self.chosen.rivals[usize::from(n) % RIVALS] = tribe.map(|t| t.leader);
            }
            _ => {}
        }
    }

    /// The year of a turn, B.C., in a world of this size.
    fn year_of(&self, turn: i16) -> i32 {
        let (width, height) = self.size();
        let flags = engine::newgame::size_flags(usize::from(width) / 2 * usize::from(height));
        -engine::calendar::year(turn, self.chosen.difficulty, flags, Default::default())
    }

    /// The world's width and height as the engine counts them.
    fn size(&self) -> (u16, u16) {
        match self.chosen.own_size {
            Some((x, y)) => (2 * x, y),
            None => SIZES[self.chosen.size.min(2)],
        }
    }

    /// The tribes that can be opponent `n`.
    fn rivals_for(&self, n: u8) -> &[Tribe] {
        self.chosen
            .opponents
            .get(usize::from(n))
            .map_or(&[], |o| &o.1)
    }

    /// The opponents are asked for after their number.
    fn asks_for_opponents(&self) -> bool {
        self.step() == Step::Competition && self.chosen.features[OPPONENTS]
    }

    /// A box for each opponent of this game.
    fn ask_for(&mut self, opponents: Vec<Opponent>) {
        self.take_opponents(opponents);
        self.steps.truncate(self.at + 1);
        let slots = 0..self.chosen.opponents.len() as u8;
        self.steps.extend(slots.map(Step::Opponent));
    }

    /// The opponents that this game has now. A choice made before holds where the slot is the same still.
    fn take_opponents(&mut self, opponents: Vec<Opponent>) {
        let chosen = self.chosen.rivals;
        let was = std::mem::replace(&mut self.chosen.opponents, opponents);
        self.chosen.rivals = [None; RIVALS];
        for (rival, (slot, _)) in self.chosen.rivals.iter_mut().zip(&self.chosen.opponents) {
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
            Step::LandMass => self.chosen.mass = three,
            Step::LandForm => self.chosen.form = if three == 0 { self.chosen.mass } else { 1 },
            Step::Climate => self.chosen.climate = three,
            Step::Temperature => self.chosen.temperature = three,
            Step::Age => self.chosen.age = three,
            Step::Competition => self.chosen.civs = (draw % 5) as u8 + 3,
            Step::Barbarians => {
                self.chosen.barbarians = match self.chosen.difficulty {
                    0 | 1 => self.chosen.difficulty + (draw % 2) as u8,
                    2..=4 => 1 + (draw % 3) as u8,
                    _ => 2 + (draw % 2) as u8,
                }
            }
            _ => {}
        }
    }

    /// Who plays the others: those chosen, if they can play by these rules.
    pub(super) fn opponents(&self) -> AiPolicy {
        able(self.chosen.policy, &self.resources.rules)
    }

    /// The lines under the box, for what is not in it.
    fn notes(&self) -> &'static [&'static str] {
        match self.step() {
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
            Step::Competition if self.opponents() != self.chosen.policy => &[
                "The original's AI cannot play by this modpack's rules: their roads are not three times as",
                "fast as open country. ToTEngine's own AI takes its place.",
            ],
            Step::Competition if self.kind == Kind::Extended => &[
                "Your opponents stay on the world they began on: in our test games no computer player",
                "had sent a spaceship before the calendar ended. A later version may not continue a game",
                "saved against the original's AI.",
            ],
            Step::Competition if self.kind == Kind::Fantasy => &[
                "Your opponents settle and cross all four worlds. ToTEngine's own AI leaves the sea floor",
                "to the Merfolk mostly. A later version may not continue a game saved against the",
                "original's AI.",
            ],
            Step::Competition if self.kind == Kind::ScienceFiction => &[
                "ToTEngine's own AI builds no ways between the worlds and stays on Funestis. The",
                "original's AI goes to all four; a later version may not continue a game saved",
                "against it.",
            ],
            Step::Competition => &[
                "The original's AI plays by the original's own rules: it makes treaties and wars, sends",
                "emissaries and may see the whole map. ToTEngine's own AI is the easier one. A later version",
                "may not continue a game saved against the original's.",
            ],
            Step::StartYear => &[
                "In the later two years every civilization has a city already, with advances, units",
                "and worked ground.",
            ],
            _ => &[],
        }
    }

    fn options(&self) -> Result<Options, String> {
        let shape = Shape {
            form: self.chosen.form as i8 - 1,
            climate: self.chosen.climate as i8 - 1,
            temperature: self.chosen.temperature as i8 - 1,
            age: self.chosen.age as i8 - 1,
            flat: self.chosen.features[FLAT],
        };
        let tribes = match self.tribes.get(self.chosen.tribe) {
            None => Tribes::None,
            Some(t) => {
                let own = |name: &Option<String>| name.as_deref().map(Name::new).transpose();
                let mut titles = [None; TITLES];
                for (title, own_title) in titles.iter_mut().zip(&self.chosen.titles) {
                    *title = own(own_title)?;
                }
                Tribes::Player(Player {
                    leader: t.leader,
                    female: self.chosen.female,
                    style: (self.chosen.style != t.style).then_some(self.chosen.style),
                    name: own(&self
                        .chosen
                        .name
                        .clone()
                        .filter(|n| *n != self.default_name()))?,
                    people: own(&self.chosen.people)?,
                    adjective: own(&self.chosen.adjective)?,
                    titles,
                    rivals: if self.chosen.features[OPPONENTS] {
                        self.chosen.rivals
                    } else {
                        [None; RIVALS]
                    },
                })
            }
        };
        Ok(Options {
            kind: self.kind,
            pack: self.pack.map(|p| p.1),
            barbarians: self.chosen.barbarians,
            tribes,
            shape,
            simple_combat: self.chosen.features[SIMPLE],
            bloodlust: self.chosen.features[BLOODLUST],
            no_restart: self.chosen.features[NO_RESTART],
            start: self.chosen.start,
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
    /// The custom features that are turned on and off in this box.
    fn toggles(&self) -> &'static [usize] {
        match self.step() {
            Step::Rules if self.kind == Kind::Extended => &[SIMPLE, FLAT, NO_RESTART],
            Step::Rules => &[SIMPLE, FLAT, BLOODLUST, NO_RESTART],
            Step::Competition if !self.tribes.is_empty() => &[OPPONENTS],
            _ => &[],
        }
    }

    pub(super) fn places(&self) -> Places {
        let step = self.step();
        let rows = match step {
            Step::Tribe => self.tribes.len().min(11),
            step if step.is_typed() => 3,
            _ => self.page().1.len(),
        };
        let extra = match step {
            Step::Competition => 44. + 36. * self.toggles().len() as f64,
            Step::Rules => 36. * self.toggles().len() as f64 + 8.,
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

    /// Opens the page of a new game with the last choices, or with the original's own.
    pub(super) fn open_wizard(&mut self) -> Result<(), String> {
        if self.loaded.is_some() {
            return Err("Start a new game from the Game menu first".into());
        }
        let kinds = crate::resources::kinds(Path::new(self.home.trim()));
        let memory = storage::load_setup_memory(&self.saves).and_then(|m| m.new_game);
        let last = memory.as_ref().and_then(|m| m.kind.clone());
        let last = kinds.iter().find(|k| last.as_deref() == Some(k.word()));
        let kind = last.copied().unwrap_or_default();
        let found = crate::resources::packs::find(Path::new(self.home.trim()), &self.saves);
        let pack = memory.as_ref().and_then(|m| m.pack.clone());
        let pack = pack.and_then(|name| found.packs.iter().position(|p| p.name == name));
        // One that cannot be read any more is left out, and its card says why.
        let pack = pack.and_then(|n| Some((n, self.load_modpack(&found.packs[n], kind).ok()?)));
        let (pack, resources, atlas) = match pack {
            Some((n, (resources, atlas, word))) => (Some((n, word)), resources, atlas),
            None => {
                let (resources, atlas) = self.load_kind(kind)?;
                (None, resources, atlas)
            }
        };
        let words = self.setup_words(&resources);
        let tribes = tribes::tribes(&resources.rules);
        // What was chosen on the start screen for the next game goes before what is kept.
        let kept = memory.as_ref().and_then(|m| m.opponents.as_deref());
        let kept = kept.and_then(|p| AiPolicy::parse(p).ok());
        let kept = kept.filter(|_| self.opponents == USUAL_OPPONENTS);
        let mut chosen = Chosen::of(memory.unwrap_or(PRESELECTED), &tribes);
        (chosen.difficulty, chosen.civs, chosen.policy) =
            (self.difficulty, self.civs, kept.unwrap_or(self.opponents));
        self.wizard = Some(Box::new(Wizard {
            steps: vec![Step::Page],
            at: 0,
            resources,
            atlas,
            words,
            tribes,
            kinds,
            kind,
            found,
            pack,
            shelf: Default::default(),
            said: None,
            chosen,
            before: None,
        }));
        self.editing.clear();
        self.open(Modal::Wizard);
        self.enter_step();
        Ok(())
    }

    /// Another kind of game: its own files and peoples. What is chosen for the world stays.
    fn choose_kind(&mut self, kind: Kind) -> Result<(), String> {
        let w = self.wizard.as_deref().ok_or("no new game")?;
        if w.step() != Step::Page || w.kind == kind || !w.kinds.contains(&kind) {
            return Ok(());
        }
        // The modpack stays if it can be played with this kind too.
        let pack = (w.pack.map(|p| p.0)).filter(|&n| w.found.packs[n].kinds().contains(&kind));
        self.choose_files(kind, pack)
    }

    /// The files of this kind of game and of a modpack, in place of those before.
    pub(super) fn choose_files(&mut self, kind: Kind, pack: Option<usize>) -> Result<(), String> {
        let w = self.wizard.as_deref().ok_or("no new game")?;
        let (resources, atlas, word) = match pack.and_then(|n| w.found.packs.get(n)) {
            Some(pack) => {
                let (resources, atlas, word) = self.load_modpack(pack, kind)?;
                (resources, atlas, Some(word))
            }
            None => {
                let (resources, atlas) = self.load_kind(kind)?;
                (resources, atlas, None)
            }
        };
        let words = self.setup_words(&resources);
        let tribes = tribes::tribes(&resources.rules);
        let w = self.wizard.as_deref_mut().ok_or("no new game")?;
        (w.resources, w.atlas, w.words, w.kind) = (resources, atlas, words, kind);
        w.pack = pack.zip(word);
        w.tribes = tribes;
        let c = &mut w.chosen;
        (c.tribe, c.name, c.start) = (0, None, 0);
        (c.people, c.adjective, c.titles) = Default::default();
        (c.opponents, c.rivals) = Default::default();
        c.features[OPPONENTS] = false;
        // The original leaves it out there (`0x4160c2`): the ship is the way to the second world.
        c.features[BLOODLUST] &= kind != Kind::Extended;
        c.style = w.tribes.first().map_or(0, |t| t.style);
        self.modal_id += 1;
        Ok(())
    }

    /// Opens the boxes of a setting over the page.
    fn open_setting(&mut self, setting: Setting) {
        let focus = self.focus_button;
        let Some(w) = self.wizard.as_deref_mut() else {
            return;
        };
        if w.step() != Step::Page || setting == Setting::People && w.tribes.is_empty() {
            return;
        }
        w.before = Some((Box::new(w.chosen.clone()), focus));
        w.steps.truncate(1);
        w.steps.extend(setting.steps());
        w.at = 1;
        self.enter_step();
    }

    /// Back on the page, with what was chosen or, left with Esc, as it was before.
    fn close_setting(&mut self, keep: bool) -> Result<(), String> {
        let w = self.wizard.as_deref_mut().ok_or("no new game")?;
        let before = w.before.take();
        let focus = before.as_ref().map_or(0, |b| b.1);
        if let Some((chosen, _)) = before.filter(|_| !keep) {
            w.chosen = *chosen;
        }
        w.steps.truncate(1);
        w.at = 0;
        // Another tribe or another number of civilizations has other opponents.
        if w.chosen.features[OPPONENTS] {
            let config = self.wizard_config()?;
            let w = self.wizard.as_deref_mut().ok_or("no new game")?;
            let opponents = config.opponents(&w.resources.rules)?;
            w.take_opponents(opponents);
        }
        self.enter_step();
        self.focus_button = focus;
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
                let (x, y) = (w.chosen.own_size).unwrap_or_else(|| {
                    let (width, height) = SIZES[w.chosen.size.min(2)];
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
        w.said = None;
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
            Action::Kind(kind) => self.choose_kind(kind),
            Action::Modpacks(act) => self.modpacks(act),
            Action::Setting(setting) => {
                self.open_setting(setting);
                Ok(())
            }
            Action::UsualSettings => {
                let usual = Chosen::of(PRESELECTED, &w.tribes);
                let (difficulty, civs) = (USUAL_DIFFICULTY, USUAL_CIVS);
                w.chosen = Chosen {
                    difficulty,
                    civs,
                    ..usual
                };
                self.status = "Every setting is as usual again.".into();
                Ok(())
            }
            Action::Opponents => {
                w.chosen.policy = other_opponents(w.chosen.policy);
                Ok(())
            }
            Action::Feature(which) => {
                if let Some(on) = w.chosen.features.get_mut(which) {
                    *on = !*on;
                }
                if !w.chosen.features[OPPONENTS] {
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
            Action::Cancel if w.step() == Step::Modpacks => self.modpacks(ShelfAct::Back),
            Action::Cancel => {
                if matches!(w.step(), Step::Title(_)) {
                    // Back to the titles, this one as it was.
                    w.steps.remove(w.at);
                } else if w.step().is_name() {
                    w.keep_name(&self.entry);
                }
                let own = w.chosen.people.iter().chain(&w.chosen.adjective);
                let own = own.chain(w.chosen.titles.iter().flatten()).count();
                if w.step() == Step::People && own == 0 {
                    // Left without a name: the tribe holds.
                    w.forget_own_names();
                }
                if w.step() == Step::OwnSize && w.chosen.own_size.is_none() {
                    // Left without a size: the rows hold.
                    w.steps.remove(w.at);
                }
                if w.at == 0 {
                    self.wizard = None;
                    self.modal = None;
                    self.focus_button = 0;
                } else if w.at == 1 {
                    return self.close_setting(false);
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
                    w.chosen.own_size = Some(own_size(&self.entry).ok_or(OWN_RULE)?);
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
                } else if w.at > 0 {
                    self.close_setting(true)
                } else {
                    let begun = self.start_wizard_game();
                    if let (Err(why), Some(w)) = (&begun, self.wizard.as_deref_mut()) {
                        w.said = Some(why.clone());
                    }
                    begun
                }
            }
            _ => Ok(()),
        }
    }

    pub(super) fn wizard_key(&mut self, key: &str) -> Result<(), String> {
        if self.new_page_open() && self.arrow(key) {
            return Ok(());
        }
        if self.shelf_open() && matches!(key, "PageUp" | "PageDown") {
            let by = if key == "PageUp" { -1 } else { 1 };
            return self.modpacks(ShelfAct::Turn(by));
        }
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
                    Some(
                        a @ (Action::Cancel
                        | Action::WizardRandom
                        | Action::Opponents
                        | Action::OwnSize
                        | Action::OwnTitles
                        | Action::Kind(_)
                        | Action::Modpacks(_)
                        | Action::Setting(_)
                        | Action::UsualSettings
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
        if matches!(step, Step::Page | Step::Modpacks) {
            let mut buttons = match step {
                Step::Page => self.new_page(w).buttons,
                _ => self.shelf(w).buttons,
            };
            for b in &mut buttons {
                b.x -= self.dx();
            }
            return buttons;
        }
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
        add(212., 240., "OK [Enter]", Action::Accept);
        if w.random() {
            add(462., 100., "Random", Action::WizardRandom);
        }
        if step == Step::Size {
            let label = match w.chosen.own_size {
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
        add(572., 240., "Back [Esc]", Action::Cancel);
        if step == Step::Competition {
            out.push(Button {
                x: 212.,
                y: places.extra,
                w: 600.,
                h: 32.,
                label: opponents_label(w.opponents()),
                action: Action::Opponents,
            });
        }
        // Under the line about who plays the others.
        let below = if step == Step::Competition { 36. } else { 0. };
        let toggles = w.toggles().iter().enumerate();
        out.extend(toggles.map(|(row, &which)| Button {
            x: 212.,
            y: places.extra + below + row as f64 * 36.,
            w: 600.,
            h: 32.,
            label: w.feature_label(which),
            action: Action::Feature(which),
        }));
        out
    }

    pub(super) fn wizard_draws(&self, draws: &mut Vec<Draw>) {
        let Some(w) = self.wizard.as_deref() else {
            return;
        };
        if matches!(w.step(), Step::Page | Step::Modpacks) {
            let mut page = match w.step() {
                Step::Page => self.new_page(w).draws,
                _ => self.shelf(w).draws,
            };
            shift(&mut page, -self.dx());
            draws.extend(page);
            return;
        }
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

    /// The partner for standard games, and what of the settings is otherwise than in its tests.
    pub(super) fn new_partner(
        &self,
    ) -> Option<(&'static crate::programs::Program, Vec<&'static str>)> {
        let config = self.wizard_config().ok()?;
        let w = self.wizard.as_deref()?;
        let civ = (config.tribe_slot(&w.resources.rules))
            .unwrap_or_else(|| self.human.min(w.chosen.civs));
        crate::programs::for_a_new_game(&config, w.opponents().id(), civ)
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
                land_percent: LAND[w.chosen.mass.min(2)],
            },
            gameplay_seed: seed,
            civilizations: w.chosen.civs,
            difficulty: w.chosen.difficulty,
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
            .unwrap_or_else(|| self.human.min(w.chosen.civs));
        // A failed start (no room for every civilization, say) keeps the boxes open.
        let rules = w.resources.rules.clone();
        let events = w.resources.kind_events();
        let policy = w.opponents();
        let mut session =
            HumanSession::generated_with_events(config, rules, events, human, policy)?;
        if w.kind == Kind::Original && !w.pack.is_some_and(|p| p.1.rules()) {
            session.ask_city_names()?;
            session.ask_corrections()?;
        } else {
            crate::seat::before_the_first_turn(&mut session, 0)?;
        }
        let memory = storage::NewGameMemory {
            size: w.chosen.size as u8,
            mass: w.chosen.mass as u8,
            form: w.chosen.form as u8,
            climate: w.chosen.climate as u8,
            temperature: w.chosen.temperature as u8,
            age: w.chosen.age as u8,
            barbarians: w.chosen.barbarians,
            female: w.chosen.female,
            tribe: w.chosen.tribe as u8,
            name: w.chosen.name.clone(),
            style: (!w.tribes.is_empty()).then_some(w.chosen.style),
            kind: (w.kind != Kind::Original).then(|| w.kind.word().into()),
            pack: w.pack.map(|p| p.1.name.as_str().into()),
            opponents: (w.chosen.policy != USUAL_OPPONENTS).then(|| w.chosen.policy.id().into()),
        };
        let (civs, difficulty) = (w.chosen.civs, w.chosen.difficulty);
        let w = self.wizard.take().ok_or("no new game")?;
        // The tribe decides this game's slot; the setup screen keeps its own "Human" choice,
        // within the civilizations of a plain start.
        (self.civs, self.difficulty) = (civs, difficulty);
        self.human = self.human.min(civs);
        self.modal = None;
        self.entry.clear();
        self.begin(session, w.resources, w.atlas)?;
        self.begin_the_record(Default::default());
        self.tell_of_the_worlds();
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
