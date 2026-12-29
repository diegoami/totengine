//! What a thing costs and can do, by the Rules in force: in the list of what a city can build, as the original has it
//! (`0x4ec21a`), and the question before shields are lost by a change (`Game.txt` `@PRODCHANGE`, `0x4ecb46`).

use super::city_reports::PENALTY;
use super::ending::Question;
use super::*;
use tot_kit::Rules;

/// "Double defence against horse": the original marks it with a star.
const PIKES: u32 = 1 << 10;

/// A unit's attack, defence and moves, hit points and firepower.
pub(super) fn unit_figures(rules: &Rules, id: usize) -> String {
    let n = |v: Option<u32>| v.unwrap_or(0);
    let star = if n(rules.unit_flags(id)) & PIKES != 0 {
        "*"
    } else {
        ""
    };
    format!(
        "ADM {}/{}{star}/{} · HP {}/{}",
        n(rules.unit_attack(id)),
        n(rules.unit_defense(id)),
        n(rules.unit_move(id)),
        n(rules.unit_hits(id)),
        n(rules.unit_firepower(id))
    )
}

pub(super) fn turns(n: u32) -> String {
    format!("{n} turn{}", if n == 1 { "" } else { "s" })
}

impl Client {
    /// What stands at the end of a row of the list: in how many turns, and the figures of a unit.
    pub(super) fn production_figures(&self, view: Option<&HumanView>, item: i32) -> Option<String> {
        let (Some(Modal::Production { city }), Some(l)) = (&self.modal, &self.loaded) else {
            return None;
        };
        let item = i8::try_from(item).ok()?;
        let own = view?
            .city_production
            .iter()
            .find(|p| p.index == city.slot)?;
        let left = l.session.production_turns(*city, item, own.net_shields);
        let unit = engine::scripts::unit_in_item(item);
        let unit = unit.map(|unit| unit_figures(l.session.rules_in_force(), unit));
        let words: Vec<String> = left.map(turns).into_iter().chain(unit).collect();
        Some(words.join(" · ")).filter(|w| !w.is_empty())
    }

    /// Orders the change, or asks first where it costs shields.
    pub(super) fn change_production(&mut self, city: Entity, item: i8) -> Result<(), String> {
        let l = self.loaded.as_ref().ok_or("No running game")?;
        let quote = l.session.preview_production(city, item)?;
        if quote.current_shields <= quote.retained || self.report_is_off(PENALTY) {
            return self.set_production(city, quote);
        }
        let native = self.game_box("PRODCHANGE");
        let native = native.filter(|b| b.options.len() == 2 && !b.text.is_empty());
        let fill = |s: &str| {
            let old = self.item_name(quote.current_item);
            s.replace("%STRING0", &old)
                .replace("%STRING1", &self.item_name(item))
                .replace("%NUMBER0", &quote.penalty.to_string())
                .replace("%%", "%")
        };
        let lost = quote.current_shields - quote.retained;
        let mut question = match native {
            Some(b) => Question {
                title: b.title.unwrap_or_else(|| "Change of production".into()),
                text: vec![fill(&b.text.join(" "))],
                no: fill(&b.options[0]),
                yes: fill(&b.options[1]),
            },
            None => Question {
                title: "Change of production".into(),
                text: vec![fill(
                    "A change to something of another kind costs %NUMBER0% of the shields.",
                )],
                no: fill("Continue %STRING0"),
                yes: fill("Change to %STRING1"),
            },
        };
        let of = quote.current_shields;
        question
            .text
            .push(format!("{lost} of {of} shields would be lost."));
        let (page, choice) = (self.page, self.choice);
        self.open(Modal::Switch {
            city,
            question,
            quote,
        });
        // The list is there again when the answer is no. The change has the focus, as in the original.
        (self.page, self.choice) = (page, choice);
        self.focus_button = 1;
        Ok(())
    }

    pub(super) fn set_production(
        &mut self,
        city: Entity,
        quote: engine::city_production::ProductionChangeQuote,
    ) -> Result<(), String> {
        self.order(Command::QuotedProduction { city, quote })?;
        // The map's quick picker has no continuing city workspace.
        // Its captured budget ends with this accepted decision.
        if !self.city_open {
            let status = self.status.clone();
            self.close_city_production()?;
            self.status = status;
        }
        Ok(())
    }

    /// "Continue producing": back to the list, with nothing changed.
    pub(super) fn keep_production(&mut self) {
        let Some(Modal::Switch { city, .. }) = self.modal else {
            return;
        };
        let (page, choice) = (self.page, self.choice);
        self.open(Modal::Production { city });
        (self.page, self.choice) = (page, choice);
        let row = self
            .current_choices()
            .iter()
            .position(|c| Some(c.0) == choice);
        self.focus_button = row.map_or(0, |row| row % 12);
        self.status = "Nothing changed.".into();
    }
}
