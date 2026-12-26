//! What a computer civ of `original-units-1` says and does to the person (row 9): the emissary's questions,
//! one box each, and the news of the other civs' moves.
//!
//! The words are those of the player's `Game.txt`, by the key the engine names; without it, as with the
//! open demo, they are ours. The original's boxes also name the ruler's title and the emissary's mood, and
//! the attacks are animated there; here they are left out, and an attack is a line of text.

use engine::human::{Deed, Dispatch};

use super::ending::Question;
use super::*;

pub(super) const DISPATCH_TITLE: &str = "News of the other civilizations";

/// Our words for a box, its question's no and yes.
fn ours(key: &str) -> (&'static str, &'static str, &'static str) {
    match key {
        "EMISSARY" => (
            "An emissary of the %STRING3 wishes to speak with you. Will you receive the emissary?",
            "No, send the emissary away.",
            "Yes, I will grant an audience.",
        ),
        "TRIBUTE0" | "TRIBUTE1" | "TRIBUTE3" | "TRIBUTE8" => (
            "We will leave you alone for %NUMBER0 gold.",
            "Not one coin.",
            "Pay %NUMBER0 gold.",
        ),
        "GRANTCEASE" => (
            "Since you have paid, we may grant you a cease-fire.",
            "Never. The war goes on.",
            "We accept.",
        ),
        "WALLCEASE" | "PROPOSECEASE" => (
            "We offer you a cease-fire.",
            "Never. The war goes on.",
            "We accept.",
        ),
        "PROPOSEPEACE" => (
            "We offer you a lasting peace. Will you sign the treaty?",
            "No, not on these terms.",
            "Yes, we welcome peace.",
        ),
        "GIVECASH" => (
            "We will add %NUMBER0 gold for a cease-fire.",
            "Reject the offer",
            "Sign the cease-fire",
        ),
        "CASHFORPEACE" => (
            "We will add %NUMBER0 gold for peace.",
            "Reject the offer",
            "Sign the peace treaty",
        ),
        "PROVOKE0" | "PROVOKE1" | "PROVOKE2" => ("We have had enough of you. This is war!", "", ""),
        "REJECT0" => ("You refuse us? This is war!", "", ""),
        "RID0" => ("We shall rid the world of you. This is war!", "", ""),
        "ACCURSEDWALL" => ("Only your Great Wall keeps us from war.", "", ""),
        "ACCURSEDUN" => ("Only your United Nations keep us from war.", "", ""),
        "CONTINUEWAR" => ("Then the war goes on.", "", ""),
        "NOPEACE" => ("So be it. Our armies stay on their guard.", "", ""),
        "TREATY" => ("The peace treaty is signed.", "", ""),
        "CEASEFIRE" => ("The cease-fire is signed.", "", ""),
        "WORTHLESS" => ("We sign, though we know what your word is worth.", "", ""),
        "WALLOVERPEACE" => ("Their Great Wall wears us down: peace is signed.", "", ""),
        "WALLOVERCEASE" => (
            "Their Great Wall wears us down: a cease-fire is signed.",
            "",
            "",
        ),
        "UNOVERPEACE" => (
            "The world stands behind their United Nations: peace is signed.",
            "",
            "",
        ),
        "UNOVERCEASE" => (
            "The world stands behind their United Nations: a cease-fire is signed.",
            "",
            "",
        ),
        "OVERRULEPEACE" | "SENATEPEACE" => {
            ("The Senate signs a peace treaty over your head.", "", "")
        }
        "OVERRULECEASE" | "SENATECEASE" => {
            ("The Senate signs a cease-fire over your head.", "", "")
        }
        "CONTINUEHAWKS" | "CONTINUEUN" => ("The Senate supports the war.", "", ""),
        "CEASEEXPIRE" => ("Our cease-fire with the %STRING1 has expired.", "", ""),
        "AMBASSADORS" => ("%STRING1 agree to an exchange of ambassadors.", "", ""),
        "WELCOME" | "WELCOMEPEACE" => ("We greet you and your people.", "", ""),
        "ATTITUDE" | "ATTITUDEPEACE" => ("We grow tired of you. Be warned.", "", ""),
        "NOTORIOUSBIG" | "NOTORIOUSSMALL" => (
            "We know how you keep your treaties, and shall remember it.",
            "",
            "",
        ),
        "YOURNUKES1" | "YOURNUKES2" => ("Your nuclear weapons alarm us.", "", ""),
        _ => ("", "", ""),
    }
}

/// Boxes whose text in `Game.txt` names something the engine does not report: ours are shown.
pub(super) const OUR_WORDS: [&str; 4] =
    ["WELCOME", "WELCOMEPEACE", "NOTORIOUSBIG", "NOTORIOUSSMALL"];

/// Boxes in which one of the person's own ministers speaks.
const MINISTERS: [&str; 12] = [
    "WALLOVERPEACE",
    "WALLOVERCEASE",
    "UNOVERPEACE",
    "UNOVERCEASE",
    "OVERRULEPEACE",
    "OVERRULECEASE",
    "SENATEPEACE",
    "SENATECEASE",
    "CONTINUEHAWKS",
    "CONTINUEUN",
    "CEASEEXPIRE",
    "AMBASSADORS",
];

pub(super) struct Words {
    pub(super) title: String,
    /// The emissary's own words, not a minister's.
    spoken: bool,
    pub(super) text: Vec<String>,
    pub(super) no: String,
    pub(super) yes: String,
    yes_first: bool,
}

/// The lines of a box as running text.
fn one_line(lines: &[String]) -> String {
    let words = lines.iter().flat_map(|l| l.split_whitespace());
    words.collect::<Vec<_>>().join(" ")
}

impl Client {
    pub(super) fn words(&self, civ: u8, key: &'static str, gold: i32) -> Words {
        let session = self.loaded.as_ref().map(|l| &l.session);
        let names = session.map(|s| s.names_of(civ)).unwrap_or_default();
        let own = session.map(|s| s.adjective()).unwrap_or_default();
        let gold = gold.to_string();
        let (him, he) = if names.female {
            ("her", "she")
        } else {
            ("him", "he")
        };
        // What the original hands to each box (read in its code).
        let strings: [&str; 5] = match key {
            "EMISSARY" => ["", "", &names.leader, &names.plural, him],
            "TRIBUTE3" => ["", &names.leader, "ruler", &names.adjective, he],
            "PROPOSECEASE" | "CEASEFIRE" | "TREATY" | "SENATEPEACE" | "SENATECEASE" => {
                ["", &names.adjective, &own, "", ""]
            }
            _ => ["", &names.plural, "", "", ""],
        };
        let unnamed = names.leader == names.plural;
        let fill = |text: &str| {
            let mut text = text.to_string();
            for (i, s) in strings.iter().enumerate().skip(1) {
                // A ruler's title is not known here; its place closes up.
                let mark = format!("%STRING{i}");
                if s.is_empty() {
                    text = text.replace(&format!("{mark} "), "");
                }
                text = text.replace(&mark, s);
            }
            // A game without tribes has "Civilization 2", not "the Civilization 2".
            if unnamed {
                text = text.replace(&format!("the {}", names.plural), &names.plural);
            }
            text.replace("%NUMBER0", &gold)
        };
        let spoken = !MINISTERS.contains(&key);
        let title = if spoken {
            format!("{} Emissary", names.adjective)
        } else {
            "Foreign Minister".into()
        };
        let native = self
            .game_box(key)
            .filter(|b| !b.text.is_empty() && !OUR_WORDS.contains(&key))
            .filter(|_| !unnamed || key != "EMISSARY");
        let (text, no, yes) = ours(key);
        let yes_first = !matches!(key, "GIVECASH" | "CASHFORPEACE") && !key.starts_with("TRIBUTE");
        match native {
            Some(b) => {
                let answers = (b.options.len() == 2).then(|| {
                    let (first, second) = (fill(&b.options[0]), fill(&b.options[1]));
                    if yes_first {
                        (second, first)
                    } else {
                        (first, second)
                    }
                });
                let (no, yes) = answers.unwrap_or_else(|| (fill(no), fill(yes)));
                Words {
                    title: if spoken {
                        title
                    } else {
                        b.title.unwrap_or_default()
                    },
                    spoken,
                    text: b.text.iter().map(|l| fill(l)).collect(),
                    no,
                    yes,
                    yes_first,
                }
            }
            None => Words {
                title,
                spoken,
                text: vec![fill(text)],
                no: fill(no),
                yes: fill(yes),
                yes_first,
            },
        }
    }

    /// The emissary's question. What he or a minister said just before stands above it.
    pub(super) fn open_emissary(&mut self, decision: u64, civ: u8, key: &'static str, gold: i32) {
        if let Some(v) = self.view() {
            self.hear_dispatches(&v);
        }
        let words = self.words(civ, key, gold);
        let mut text: Vec<String> = Vec::new();
        // Of the news that waits only this civ's own words belong here.
        let mut rest = Vec::new();
        for (who, lines) in std::mem::take(&mut self.dispatches) {
            if who == Some(civ) {
                text.extend(event_box_lines(&lines));
            } else {
                rest.push((who, lines));
            }
        }
        self.dispatches = rest;
        text.extend(event_box_lines(&one_line(&words.text)));
        self.city_open = false;
        self.moving = false;
        self.menu = None;
        self.open(Modal::Emissary {
            decision,
            question: Question {
                title: words.title,
                text,
                no: words.no,
                yes: words.yes,
            },
            yes_first: words.yes_first,
        });
        self.status = "An emissary waits for your answer.".into();
    }

    /// The answer; the round or the person's turn goes on.
    pub(super) fn answer_emissary(&mut self, decision: u64, yes: bool) -> Result<(), String> {
        self.modal = None;
        let answered = self.order(Command::AnswerEmissary { decision, yes });
        if answered.is_err() || self.modal.is_some() {
            if self.modal.is_none() {
                self.required();
            }
            return answered;
        }
        match self.view() {
            Some(v) if v.phase == Phase::Opponents => {
                self.advancing = true;
                self.status = "Opponents playing".into();
            }
            Some(v) if v.decision.is_some() => self.required(),
            _ => {}
        }
        answered
    }

    /// Takes up what the engine has told since the last look: a line in the log each, and the news waits for
    /// its box.
    pub(super) fn hear_dispatches(&mut self, v: &HumanView) {
        if v.dispatch_serial <= self.dispatch_seen {
            return;
        }
        let new = (v.dispatch_serial - self.dispatch_seen) as usize;
        self.dispatch_seen = v.dispatch_serial;
        let news = &v.dispatches[v.dispatches.len().saturating_sub(new)..];
        for n in news {
            let (who, text) = self.dispatch_text(v, n);
            self.notice_log
                .push((v.observation.turn, text.replace('\n', " ")));
            self.dispatches.push((who, text));
        }
        let excess = self.notice_log.len().saturating_sub(MESSAGE_LOG_CAP);
        self.notice_log.drain(..excess);
    }

    /// Opens the news that waits, a box at a time, when nothing else is open and it is the person's turn.
    pub(super) fn open_dispatches(&mut self, v: &HumanView) {
        if self.dispatches.is_empty()
            || self.modal.is_some()
            || self.city_open
            || !matches!(v.phase, Phase::Human | Phase::GameOver)
        {
            return;
        }
        let mut lines: Vec<String> = Vec::new();
        while let Some((_, text)) = self.dispatches.first() {
            let more = event_box_lines(text);
            if !lines.is_empty() && lines.len() + more.len() > EVENT_BOX_LINES {
                break;
            }
            lines.extend(more);
            self.dispatches.remove(0);
        }
        self.open(Modal::Notice {
            title: DISPATCH_TITLE,
            lines,
        });
    }

    /// The place, by the person's nearest city within three squares, else by its numbers.
    fn place(&self, v: &HumanView, at: (u16, u16)) -> String {
        let far = |x: u16, y: u16| (x.abs_diff(at.0) + y.abs_diff(at.1)) / 2;
        let own = v.observation.cities.iter();
        own.filter(|c| c.owner == v.observation.civ)
            .map(|c| (far(c.x, c.y), c))
            .filter(|(d, _)| *d <= 3)
            .min_by_key(|(d, c)| (*d, c.index))
            .map_or_else(
                || format!("at ({}, {})", at.0, at.1),
                |(d, c)| format!("{} {}", if d == 0 { "in" } else { "near" }, c.name),
            )
    }

    /// Who said it, for an emissary's own words, and the text.
    fn dispatch_text(&self, v: &HumanView, n: &Dispatch) -> (Option<u8>, String) {
        let names = |civ: u8| {
            let session = self.loaded.as_ref().map(|l| &l.session);
            session.map(|s| s.names_of(civ)).unwrap_or_default()
        };
        match n {
            Dispatch::Spoke { civ, key, gold } => {
                let words = self.words(*civ, key, *gold);
                let text = one_line(&words.text);
                let text = if words.spoken {
                    format!("{}: {text}", words.title)
                } else {
                    text
                };
                (Some(*civ), text)
            }
            Dispatch::Attacked {
                civ,
                kind,
                at,
                lost,
                won,
            } => {
                let who = names(*civ);
                let place = self.place(v, *at);
                let attacker = kind.map_or_else(
                    || who.plural.clone(),
                    |k| format!("{} {}", who.adjective, self.item_name(k as i8)),
                );
                let units: Vec<String> = lost.iter().map(|&k| self.item_name(k as i8)).collect();
                let text = match (won, units.is_empty()) {
                    (true, false) => {
                        format!(
                            "{attacker} attacked {place}. We lost: {}.",
                            units.join(", ")
                        )
                    }
                    (true, true) => format!("{attacker} attacked {place}."),
                    (false, _) => format!("{attacker} attacked {place} and lost."),
                };
                (None, text)
            }
            Dispatch::CityLost {
                civ,
                name,
                gold,
                razed,
                ..
            } => {
                let who = names(*civ).plural;
                let text = if *razed {
                    format!("{who} destroy {name}.")
                } else {
                    let native = self.game_box("CITYCAPTURE").map(|b| b.text.join(" "));
                    native
                        .filter(|t| !t.is_empty())
                        .unwrap_or_else(|| {
                            "%STRING1 %STRING3 %STRING0. %NUMBER0 gold pieces plundered.".into()
                        })
                        .replace("%STRING0", name)
                        .replace("%STRING1", &who)
                        .replace("%STRING3", "capture")
                        .replace("%NUMBER0", &gold.to_string())
                };
                (None, text)
            }
            Dispatch::Mission { civ, city, deed } => {
                let spy = format!("{} Diplomats", names(*civ).adjective);
                let text = match deed {
                    Deed::Foiled => format!("{spy} were caught at the gates of {city}."),
                    Deed::Stole { advance } => {
                        let what = self.tech_name(usize::from(*advance));
                        format!("{spy} stole {what} in {city}.")
                    }
                    Deed::Sabotaged { improvement: None } => {
                        format!("{spy} sabotaged the production of {city}.")
                    }
                    Deed::Sabotaged {
                        improvement: Some(i),
                    } => format!("{spy} destroyed {} in {city}.", self.item_name(-(*i as i8))),
                    Deed::Poisoned => format!("{spy} poisoned the water of {city}."),
                    Deed::Bombed => format!("{spy} set off a nuclear device in {city}!"),
                };
                (None, text)
            }
            Dispatch::Bribed { civ, kind, at } => {
                let native = self.game_box("DESERTED").map(|b| b.text.join(" "));
                let text = native
                    .filter(|t| !t.is_empty())
                    .unwrap_or_else(|| "%STRING0 %STRING1 bribed by %STRING2!".into());
                let own = names(v.observation.civ).adjective;
                let text = text
                    .replace("%STRING0", &own)
                    .replace("%STRING1", &self.item_name(*kind as i8))
                    .replace("%STRING2", &names(*civ).plural);
                (None, format!("{text} ({})", self.place(v, *at)))
            }
            Dispatch::SneakAttack {
                civ,
                broke_cease_fire,
            } => {
                let who = names(*civ);
                let (key, ours, name) = if *broke_cease_fire {
                    (
                        "BREAKCEASE",
                        "The %STRING0 have broken the cease-fire!",
                        who.plural,
                    )
                } else {
                    ("SNEAK", "Sneak attack by %STRING0 forces!", who.adjective)
                };
                let native = self.game_box(key).map(|b| b.text.join(" "));
                let text = native
                    .filter(|t| !t.is_empty())
                    .unwrap_or_else(|| ours.into());
                (None, text.replace("%STRING0", &name))
            }
        }
    }
}
