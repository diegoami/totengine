//! Which cities count in a scenario that objectives decide, told where the original tells it: in the title of the city's
//! window (`0x4ea961`) and in Find City (`0x40bc28`, `0x40d382`), as "OBJECTIVE", with "x3" behind it where a city counts for
//! more (static). A sign beside the name on the map, the lines in F1 and whose the city is, are ours. The engine says it of
//! known cities alone, each as last seen ([`HumanView::objectives`]).
use super::*;
use engine::victory::ObjectiveCountRule;

/// The sign on the map; every desktop font has it (WGL4).
pub(super) const SIGN: &str = "♦";

/// The rule an installation counts by, with the directory it was read from.
pub(super) type Counted = std::cell::RefCell<Option<(String, ObjectiveCountRule)>>;

impl Client {
    /// Read once for a directory: the map asks at every picture.
    pub(super) fn counting_rule(&self) -> ObjectiveCountRule {
        let mut known = self.counted.borrow_mut();
        match &*known {
            Some((home, rule)) if *home == self.home => *rule,
            _ => {
                let rule = result::installed_rule(&self.home);
                *known = Some((self.home.clone(), rule));
                rule
            }
        }
    }

    /// What the city counts for, by slot; 0 for one that does not count.
    pub(super) fn objective_points(&self, v: &HumanView, slot: usize) -> i32 {
        let one = v.objectives.iter().find(|o| o.city == slot);
        one.map_or(0, |o| o.points(self.counting_rule()))
    }

    /// "Objective", or "Objective x3".
    pub(super) fn objective_words(&self, v: &HumanView, slot: usize) -> Option<String> {
        let points = self.objective_points(v, slot);
        let word = || ledger::capitals(&self.label(0x1b0, "Objective"));
        match points {
            ..=0 => None,
            1 => Some(word()),
            n => Some(format!("{} x{n}", word())),
        }
    }

    /// Beside the name on the map: the sign, with a figure where it counts for more than one.
    pub(super) fn objective_sign(&self, v: &HumanView, slot: usize) -> Option<String> {
        match self.objective_points(v, slot) {
            ..=0 => None,
            1 => Some(SIGN.into()),
            n => Some(format!("{SIGN}{n}")),
        }
    }

    /// Whose a city or a unit is, as one reads it.
    pub(super) fn people(&self, v: &HumanView, civ: u8) -> String {
        if civ == v.observation.civ {
            return "yours".into();
        }
        let named = self.loaded.as_ref().map(|l| l.session.names_of(civ).plural);
        named.unwrap_or_else(|| "others".into())
    }

    /// A known city's row in Find City: "Ravenna", or "Carthago · Objective x3 · Vandals".
    pub(super) fn city_row(&self, v: &HumanView, city: &engine::player::CityView) -> String {
        match self.objective_words(v, city.index) {
            Some(words) => {
                let whose = self.people(v, city.owner);
                format!("{} · {words} · {whose}", city.name)
            }
            None => city.name.clone(),
        }
    }
}
