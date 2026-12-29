//! An audience that the person asks for (F3, "Send Emissary"): the lines one can say, the presents, and the civ's
//! answers above them. The engine holds the talk and hands over what applies ([`Decision::Audience`]); its boxes are the
//! installation's `DIPLOMACYMENU`, `GIFTMENU`, `TECHGIFT`, `MONEYGIFT` and `MILITARYSOURCE`, else in our words. What the
//! civ asks in between is an emissary's question ([`super::emissary`]).

use super::reading::Reading;
use super::*;
use engine::human::AudienceChoice;

/// So many lines at once; more are on further pages.
pub(super) const ROWS: usize = 10;

/// The lines of the menu by their number in the original's box.
const MENU: [&str; 9] = [
    "That is all.",
    "We propose an alliance.",
    "We propose peace.",
    "We ask you, our allies, for a present.",
    "We demand tribute.",
    "Withdraw your troops from our land.",
    "We cancel our alliance.",
    "We have a proposal...",
    "We offer you a present...",
];
const PROPOSALS: [&str; 3] = [
    "Nothing.",
    "Let us exchange knowledge.",
    "Declare war on our enemy...",
];
const GIFTS: [&str; 4] = ["Nothing.", "Knowledge", "Gold", "A military unit"];

#[derive(Clone)]
pub(super) struct AudienceBox {
    decision: u64,
    pub(super) title: String,
    pub(super) lines: Vec<String>,
    /// What is said by each, in the order of the engine's choices.
    pub(super) entries: Vec<String>,
}

fn unquoted(line: &str) -> String {
    line.trim().trim_matches('"').to_string()
}

impl Client {
    /// Sends the emissary: what the civ says to it comes first, or it is not received at all.
    pub(super) fn send_emissary(&mut self, civ: u8) -> Result<(), String> {
        self.modal = None;
        self.order(Command::Audience { civ })?;
        self.audience_with = Some(civ);
        self.go_on_with_the_talk();
        Ok(())
    }

    pub(super) fn open_audience(
        &mut self,
        decision: u64,
        civ: u8,
        (key, gold): (&'static str, i32),
        choices: &[AudienceChoice],
    ) {
        self.audience_with = Some(civ);
        let mut lines = self.heard_from(civ);
        let native = self.game_box(key).unwrap_or_default();
        let adjective = self.civ_words(civ).1;
        let title = match key {
            "MILITARYSOURCE" => native.title.clone(),
            "MILITARYUNIT" => Some("Which unit shall we give?".into()),
            _ => None,
        };
        let title = title.unwrap_or_else(|| match key {
            "MILITARYSOURCE" => "From which city shall the unit come?".into(),
            _ => format!("{adjective} Emissary"),
        });
        // The menu's box has its lines where others have their text.
        let (text, rows) = match key {
            "DIPLOMACYMENU" => (Vec::new(), native.text),
            _ => (native.text, native.options),
        };
        let advances: Vec<String> = (choices.iter())
            .filter_map(|c| match c {
                AudienceChoice::Advance(t) => Some(self.tech_name(usize::from(*t))),
                _ => None,
            })
            .collect();
        let named = |line: &str| {
            let name = |n: usize| advances.get(n).map_or("", String::as_str);
            line.replace("%STRING1", name(0))
                .replace("%STRING2", name(1))
        };
        let asked = named(&text.join(" "));
        let asked = match (asked.trim().is_empty(), key) {
            (false, _) => asked,
            (true, "GIFTMENU") => "What shall we offer?".into(),
            (true, "FAVORMENU") => "What do we propose?".into(),
            (true, "MUSTATTACK") => "Whom shall they attack?".into(),
            (true, "TECHGIFT" | "TECHGIFT2") => named("Will you teach us %STRING1?"),
            (true, "MONEYGIFT") => "How much do you have in mind?".into(),
            _ => String::new(),
        };
        if !asked.is_empty() {
            lines.extend(event_box_lines(&asked));
        }
        if matches!(
            key,
            "DIPLOMACYMENU" | "GIFTMENU" | "MONEYGIFT" | "MUSTATTACK"
        ) {
            lines.push(format!("Our treasury has {gold} gold."));
        }
        let mut taught = 0;
        let entries = choices.iter().map(|choice| {
            let row = |n: usize| rows.get(n).map(|r| unquoted(&named(r)));
            match *choice {
                AudienceChoice::Leave => row(0).unwrap_or_else(|| match key {
                    "DIPLOMACYMENU" => MENU[0].into(),
                    _ => "Never mind.".into(),
                }),
                AudienceChoice::Line(n) => {
                    let n = usize::from(n);
                    let ours: &[&str] = match key {
                        "GIFTMENU" => &GIFTS,
                        "FAVORMENU" => &PROPOSALS,
                        _ => &MENU,
                    };
                    row(n).unwrap_or_else(|| ours.get(n).copied().unwrap_or("…").into())
                }
                AudienceChoice::Advance(_) => {
                    taught += 1;
                    let ours = || format!("Teach them {}.", advances[taught - 1]);
                    row(taught).unwrap_or_else(ours)
                }
                AudienceChoice::Gold(sum) => match gold - sum {
                    0 => format!("{sum} gold, all that we have"),
                    // Sums are in fifties.
                    1..50 => format!("{sum} gold, nearly all that we have"),
                    _ => format!("{sum} gold"),
                },
                AudienceChoice::Civ(civ) => self.a_civ_to_fight(civ),
                AudienceChoice::City(city) => self.city_and_its_units(city),
                AudienceChoice::Unit(unit) => self.unit_to_give(unit),
            }
        });
        let entries = entries.collect();
        (self.city_open, self.moving, self.menu) = (false, false, None);
        self.open(Modal::Audience(AudienceBox {
            decision,
            title,
            lines,
            entries,
        }));
        self.status = "The emissary waits for what you say. Esc: never mind.".into();
    }

    /// What was said, without the speaker's name, which stands above the box.
    fn heard_from(&mut self, civ: u8) -> Vec<String> {
        let speaker = format!("{} Emissary: ", self.civ_words(civ).1);
        let said = self.words_of(civ).into_iter();
        said.flat_map(|line| event_box_lines(line.strip_prefix(&speaker).unwrap_or(&line)))
            .collect()
    }

    /// How the person stands to it belongs to the choice: a war paid for can cost a treaty of one's own.
    fn a_civ_to_fight(&self, civ: u8) -> String {
        let v = self.view();
        let mut contacts = v.iter().flat_map(|v| &v.contacts);
        let known = contacts.find(|c| c.civilization == civ);
        let how = known.map_or("not met", |c| super::minister::treaty(c));
        format!("{} ({})", self.civ_words(civ).0, how.to_lowercase())
    }

    fn city_and_its_units(&self, city: Entity) -> String {
        let Some(v) = self.view() else {
            return String::new();
        };
        let name = self.own_city_name(&v, city.slot);
        let at = v.observation.cities.iter().find(|c| c.index == city.slot);
        let here = |u: &&engine::player::UnitView| {
            u.owner == v.observation.civ && at.is_some_and(|c| (c.x, c.y) == (u.x, u.y))
        };
        match v.observation.units.iter().filter(here).count() {
            0 => format!("{name} (no units)"),
            1 => format!("{name} (one unit)"),
            n => format!("{name} ({n} units)"),
        }
    }

    fn unit_to_give(&self, unit: Entity) -> String {
        let v = self.view();
        let units = v.iter().flat_map(|v| &v.observation.units);
        let mut units = units.filter(|u| u.index == unit.slot);
        units.next().map_or_else(
            || format!("Unit {}", unit.slot),
            |u| {
                let name = self.item_name(u.type_id as i8);
                match u.veteran {
                    true => format!("{name} (veteran)"),
                    false => name,
                }
            },
        )
    }

    /// The person says the line `choice` of the engine's list.
    pub(super) fn say(&mut self, choice: usize) -> Result<(), String> {
        let Some(Modal::Audience(asked)) = &self.modal else {
            return Err("No emissary waits".into());
        };
        let decision = asked.decision;
        self.modal = None;
        let said = self.order(Command::AnswerAudience { decision, choice });
        self.go_on_with_the_talk();
        said
    }

    /// The line with the focus; Enter says it.
    pub(super) fn say_the_focused(&mut self) -> Result<(), String> {
        let buttons = self.buttons();
        match buttons.get(self.focus_button).map(|b| &b.action) {
            Some(Action::Say(choice)) => self.say(*choice),
            Some(Action::Page(by)) => {
                let by = *by;
                self.action(Action::Page(by))
            }
            _ => self.say(0),
        }
    }

    /// The next question of the talk, or what was said last, and then the Foreign Minister.
    pub(super) fn go_on_with_the_talk(&mut self) {
        let Some(v) = self.view() else { return };
        if v.decision.is_some() {
            if self.modal.is_none() {
                self.required();
            }
            return;
        }
        let Some(civ) = self.audience_with.take() else {
            return;
        };
        let lines = self.heard_from(civ);
        if self.modal.is_some() || v.phase != Phase::Human {
            return;
        }
        if lines.is_empty() {
            self.open_minister();
            return;
        }
        let title = format!("{} Emissary", self.civ_words(civ).1);
        let mut reading = Reading::of_lines(&title, &lines);
        reading.from_minister = true;
        self.open(Modal::Reading(reading));
        self.status = "The audience is over.".into();
    }

    pub(super) fn audience_buttons(&self, asked: &AudienceBox) -> Vec<Button> {
        // The box itself says where they stand ([`super::asking`]).
        let button = |label: String, action| Button {
            x: 0.,
            y: 0.,
            w: 0.,
            h: 0.,
            label,
            action,
        };
        let first = self.page * ROWS;
        let rows = asked.entries.iter().enumerate().skip(first).take(ROWS);
        let mut buttons: Vec<Button> = rows
            .map(|(i, words)| button(words.clone(), Action::Say(i)))
            .collect();
        if asked.entries.len() > ROWS {
            buttons.push(button("Previous".into(), Action::Page(-1)));
            buttons.push(button("Next".into(), Action::Page(1)));
        }
        buttons
    }
}

impl AudienceBox {
    /// How many lines stand on the page.
    pub(super) fn rows(&self, page: usize) -> usize {
        self.entries.len().saturating_sub(page * ROWS).min(ROWS)
    }

    pub(super) fn pages(&self) -> usize {
        self.entries.len().div_ceil(ROWS).max(1)
    }
}
