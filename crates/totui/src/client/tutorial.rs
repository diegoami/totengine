//! "Tutorial help" (`@GAMEOPTIONS`, `0x60763b`, bit 1): the lessons of `Tutorial.txt`, each when the original gives it (the
//! places in its code stand beside the lessons), and once in a game. Without the installation they are in short words of ours.
//!
//! What has been told is known to the running client alone; the original keeps it in the game (`0x607644`). Not given:
//! the advice on squares for Settlers (`BUILDCITY`, `MINING`, `IRRIGATE`, `ROAD`), on expansion, damage and schisms.
//! The original switches the option on for a new game at Chieftain and off for the others; here it is the person's.

use super::reading::Reading;
use super::*;
use engine::city_told::CityTold;
use engine::human::Notice;
use std::collections::BTreeSet;

/// A lesson: its box in `Tutorial.txt`, and our words for its title and text.
type Lesson = (&'static str, &'static str, &'static str);

const LESSONS: [Lesson; 21] = [
    ("FIRSTMOVE", "Your first city", "Find a good place for your capital, by a river, on grassland or at the coast. The key B founds it."),
    ("FIRSTPRODUCT", "What a city builds", "A city builds one thing at a time: Settlers, soldiers or a building. You can change it in the city window at any time."),
    ("FIRSTCIV", "Advances", "The trade of your cities brings new knowledge. Choose what your wise men look for."),
    ("FIRSTUNIT1", "Your first soldiers", "Move them with the arrow keys. The menu Orders has what else they can do."),
    ("FIRSTUNIT2", "Units", "Fortify some units in each city. Fast ones explore, strong ones attack, and Settlers improve the land."),
    ("SHIPS", "Ships", "A ship explores and carries units. Let them sleep in the port and they go with it; the key U wakes them."),
    ("AIRUNIT", "Air units", "They must be back in a city or on an airbase before their fuel is gone."),
    ("CARAVAN", "Caravans", "Bring it to a city far away for a trade route, or let it help to build a wonder."),
    ("ONECITY", "New cities", "%STRING0 is large enough for a second city: build Settlers there."),
    ("CITYSTUFF", "A city's land", "A click on a square of the city's land moves a citizen there or away. One who works no square is an entertainer."),
    ("AQUEDUCT", "Aqueducts", "%STRING0 cannot grow over size %NUMBER0 without an Aqueduct."),
    ("REPUBLIC", "Republic", "You know another form of government. A Revolution, in the menu Kingdom, changes to it."),
    ("DEMOCRATS", "Republic and Democracy", "There is more trade now, but people are sooner unhappy. More luxuries help, and fewer soldiers abroad."),
    ("RAILROADS", "Railroads", "Settlers can lay railroads on your roads now."),
    ("FARMLAND", "Farmland", "Settlers can improve irrigated land once more; a Supermarket brings its food in."),
    ("TRADE", "Trade", "Caravans can be built now: they open trade routes and help with wonders."),
    ("SEAFARING", "Seafaring", "Explorers and Harbors can be built now."),
    ("WRITING", "Writing", "Diplomats and Libraries can be built now."),
    ("DISORDER", "Civil disorder", "More people are unhappy than happy, and the city does nothing. More luxuries, soldiers in the city, a Temple or entertainers help."),
    ("HELP1", "General principles", "Keep a good defender or two in every city. Grow, but no further than you can defend."),
    ("HELP2", "General principles", "Make peace with the strong. Explore by sea, trade with cities far away, and learn what the others do."),
];

const REPUBLIC: usize = 71;
/// Advances with a lesson of their own (`0x49dc14..0x49dcc8`).
const LEARNT: [(usize, &str); 5] = [
    (67, "RAILROADS"),
    (70, "FARMLAND"),
    (84, "TRADE"),
    (75, "SEAFARING"),
    (88, "WRITING"),
];

/// What the person has, as far as a first one of it is a lesson.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
struct Has {
    cities: usize,
    soldiers: usize,
    ships: usize,
    planes: usize,
    caravans: usize,
    government: u8,
}

/// What has been told in the running game, and what the person had when it was opened.
#[derive(Debug, Default)]
pub(super) struct Tutor {
    told: BTreeSet<(&'static str, i16)>,
    began: Option<Has>,
}

impl Client {
    fn has(&self, v: &HumanView) -> Option<Has> {
        let rules = self.loaded.as_ref()?.session.rules_in_force();
        let o = &v.observation;
        let own = o.units.iter().filter(|u| u.owner == o.civ);
        let count = |fits: &dyn Fn(usize) -> bool| {
            let own = own.clone().map(|u| usize::from(u.type_id));
            own.filter(|&k| fits(k)).count()
        };
        let domain = |k: usize, d: u8| rules.unit_domain(k) == Some(d);
        let role = |k: usize| rules.unit_role(k).unwrap_or(0);
        Some(Has {
            cities: v.cities.len(),
            // Roles up to 4 fight (`0x56a800`).
            soldiers: count(&|k| domain(k, 0) && role(k) <= 4),
            planes: count(&|k| domain(k, 1)),
            ships: count(&|k| domain(k, 2)),
            caravans: count(&|k| role(k) == 7),
            government: o.government,
        })
    }

    /// The lesson that is due, with the city it names and a number.
    fn lesson_due(&self, v: &HumanView) -> Option<(&'static str, i16, String, i32)> {
        let (o, now) = (&v.observation, self.has(v)?);
        let began = self.tutor.began.unwrap_or(now);
        let turn = o.turn;
        let first = |was: usize, is: usize, n: usize| was < n && is >= n;
        let named = |slot: usize| self.own_city_name(v, slot);
        let mut due: Vec<(&'static str, i16, String, i32)> = Vec::new();
        let mut add = |when: bool, key: &'static str| {
            if when {
                due.push((key, 0, String::new(), 0));
            }
        };
        if matches!(self.modal, Some(Modal::Research)) {
            // Before the first advance is chosen (`0x4a203c`), which is in the first turn here.
            add(turn <= 1, "FIRSTCIV");
        } else if self.city_open {
            let city = o
                .cities
                .iter()
                .find(|c| self.city.is_some_and(|e| e.slot == c.index));
            add(city.is_some_and(|c| c.size >= 4), "CITYSTUFF");
        } else {
            // `0x473bbe` and the places where units and cities are made (`0x547b8f`, `0x56a6e9`).
            add(turn <= 1 && now.cities == 0, "FIRSTMOVE");
            add(first(began.cities, now.cities, 1), "FIRSTPRODUCT");
            add(first(began.soldiers, now.soldiers, 1), "FIRSTUNIT1");
            add(began.soldiers == 0 && now.soldiers >= 2, "FIRSTUNIT2");
            add(first(began.ships, now.ships, 1), "SHIPS");
            add(first(began.planes, now.planes, 1), "AIRUNIT");
            add(first(began.caravans, now.caravans, 1), "CARAVAN");
            add(began.government < 5 && now.government >= 5, "DEMOCRATS");
            for n in &v.notices {
                match n {
                    Notice::Discovery(REPUBLIC) => add(now.government <= 2, "REPUBLIC"),
                    Notice::Discovery(id) => {
                        let lesson = LEARNT.iter().find(|l| l.0 == *id);
                        lesson.into_iter().for_each(|l| add(true, l.1));
                    }
                    Notice::City(_, CityTold::Disorder) => add(true, "DISORDER"),
                    _ => {}
                }
            }
            for n in &v.notices {
                if let Notice::City(slot, CityTold::NeedsToGrow(9)) = n {
                    let size = o.cities.iter().find(|c| c.index == *slot);
                    let size = size.map_or(8, |c| i32::from(c.size));
                    due.push(("AQUEDUCT", 0, named(*slot), size));
                }
            }
            if let (35, [city]) = (turn, v.cities.as_slice()) {
                let size = o.cities.iter().find(|c| c.index == city.slot);
                if size.is_some_and(|c| c.size >= 3) {
                    due.push(("ONECITY", 0, named(city.slot), 0));
                }
            }
            match turn {
                20 | 60 => due.push(("HELP1", turn, String::new(), 0)),
                40 | 80 => due.push(("HELP2", turn, String::new(), 0)),
                _ => {}
            }
        }
        due.into_iter()
            .find(|l| !self.tutor.told.contains(&(l.0, l.1)))
    }

    #[cfg(test)]
    pub(super) fn lesson_due_for_tests(&self, v: &HumanView) -> Option<&'static str> {
        self.lesson_due(v).map(|l| l.0)
    }

    /// Gives the lesson that is due, where nothing else asks for the person.
    pub(super) fn teach(&mut self) {
        let free = matches!(self.modal, None | Some(Modal::Research)) && self.menu.is_none();
        if !free || self.watching() {
            return;
        }
        let Some(v) = self.whole_view() else { return };
        if v.phase != Phase::Human {
            return;
        }
        if self.tutor.began.is_none() {
            self.tutor.began = self.has(&v);
        }
        if !self.options.tutorial {
            return;
        }
        // Another question comes first.
        let research = matches!(self.modal, Some(Modal::Research));
        if v.decision.is_some() && !research {
            return;
        }
        let Some((key, turn, city, number)) = self.lesson_due(&v) else {
            return;
        };
        self.tutor.told.insert((key, turn));
        let government = self.government_word(v.observation.government);
        let named = if key == "DEMOCRATS" { government } else { city };
        let fill = |text: String| {
            let text = text.replace("%STRING0", &named);
            text.replace("%NUMBER0", &number.to_string())
                .replace("%%", "%")
        };
        let more: &[&str] = match key {
            // Behind the button "Details" (`0x4eaf02`).
            "DISORDER" => &["DISORDER2", "DISORDER3"],
            _ => &[],
        };
        let boxes = std::iter::once(&key).chain(more).filter_map(|key| {
            self.in_text_file("Tutorial.txt", |text| ending::game_box(text, key))
                .filter(|b| !b.text.is_empty())
        });
        let mut title = None;
        let mut lines = Vec::new();
        for b in boxes {
            // A page of its own for each; the words behind a blank line are read as choices.
            title = title.or(b.title);
            let text: Vec<String> = b.text.into_iter().chain(b.options).collect();
            let mut page = event_lines(&fill(text.join("\n")));
            let over = page.len().next_multiple_of(EVENT_BOX_LINES);
            if !more.is_empty() {
                page.resize(over, String::new());
            }
            lines.extend(page);
        }
        if lines.is_empty() {
            let ours = LESSONS.iter().find(|l| l.0 == key);
            let (_, head, words) = ours.copied().unwrap_or((key, "Tutorial", ""));
            title = Some(head.into());
            lines = event_box_lines(&fill(words.into()));
        }
        while lines.last().is_some_and(|l| l.trim().is_empty()) {
            lines.pop();
        }
        let title = title.unwrap_or_else(|| "Civ Tutorial".into());
        let mut reading = Reading::of_lines(&title, &lines);
        reading.before_a_choice = research;
        self.open(Modal::Reading(reading));
    }
}
