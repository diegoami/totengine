//! "Select City Report Options" (`Game.txt` `@MESSAGEOPTIONS`): which messages of the cities a person wants, by the
//! original's bits (`0x607642`), each tested where its message is told. Two of the eleven are missing: "Show invalid build
//! instructions" and "Zoom-to-City", for we have no such message, and a click in the list always goes to the city.

use super::*;
use engine::city_told::CityTold;
use engine::human::Notice;
use engine::production::Built;

const GROWTH: u8 = 0;
const IMPROVEMENTS: u8 = 1;
const PEACEFUL_UNITS: u8 = 2;
const DISORDER: u8 = 4;
const ORDER: u8 = 5;
const KINGS_DAY: u8 = 6;
const FOOD: u8 = 7;
const POLLUTION: u8 = 8;
pub(super) const PENALTY: u8 = 9;

const OURS: [(u8, &str); 9] = [
    (GROWTH, "Warn when a city cannot grow without a building"),
    (IMPROVEMENTS, "Show improvements built"),
    (PEACEFUL_UNITS, "Show units built that cannot attack"),
    (DISORDER, "Tell of cities in disorder"),
    (ORDER, "Tell when order is restored"),
    (KINGS_DAY, "Tell of celebrations"),
    (FOOD, "Warn when food runs low"),
    (POLLUTION, "Warn of new pollution"),
    (PENALTY, "Ask before a change of production costs shields"),
];

impl Client {
    pub(super) fn report_is_off(&self, bit: u8) -> bool {
        self.options.silent >> bit & 1 != 0
    }

    /// The options by their bit, in the original's words where the installation has them.
    pub(super) fn report_options(&self) -> Vec<(u8, String)> {
        let native = self.game_box("MESSAGEOPTIONS").map(|b| b.options);
        let native = native.unwrap_or_default();
        let named = |&(bit, ours): &(u8, &str)| {
            let words = native.get(usize::from(bit)).filter(|w| !w.is_empty());
            (bit, words.cloned().unwrap_or_else(|| ours.into()))
        };
        OURS.iter().map(named).collect()
    }

    pub(super) fn toggle_report(&mut self, bit: u8) {
        self.options.silent ^= 1 << bit;
        let state = if self.report_is_off(bit) { "off" } else { "on" };
        self.status = match self.options.save(&self.saves) {
            Ok(()) => format!("City report: {state}."),
            Err(why) => format!("City report: {state} for this session (not saved: {why})."),
        };
    }

    /// The view without the messages that the person has switched off.
    pub(super) fn wanted_reports(&self, mut v: HumanView) -> HumanView {
        if self.options.silent == 0 {
            return v;
        }
        let rules = self.loaded.as_ref().map(|l| l.session.rules_in_force());
        let peaceful = |unit: usize| {
            let unit = v.observation.units.iter().find(|u| u.index == unit);
            let kind = unit.map(|u| usize::from(u.type_id));
            kind.is_some_and(|k| rules.and_then(|r| r.unit_attack(k)) == Some(0))
        };
        let bit = |n: &Notice| match n {
            Notice::Production(_, Built::Improvement(_)) => Some(IMPROVEMENTS),
            Notice::Production(_, Built::Unit(unit)) if peaceful(*unit) => Some(PEACEFUL_UNITS),
            Notice::Pollution(_) => Some(POLLUTION),
            Notice::City(_, told) => match told {
                CityTold::NeedsToGrow(_) => Some(GROWTH),
                CityTold::Disorder => Some(DISORDER),
                CityTold::Restored => Some(ORDER),
                CityTold::KingsDay | CityTold::KingsDayOver => Some(KINGS_DAY),
                CityTold::FoodLow => Some(FOOD),
                _ => None,
            },
            _ => None,
        };
        let notices = std::mem::take(&mut v.notices).into_iter();
        let wanted = notices.filter(|n| bit(n).is_none_or(|bit| !self.report_is_off(bit)));
        let wanted = wanted.collect();
        v.notices = wanted;
        v
    }
}
