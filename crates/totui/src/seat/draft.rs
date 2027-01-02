//! A program's day on a copy of the game ([`engine::human::Draft`]), for the plan of the day that a person looks through.
//!
//! The program says its orders as ever and is answered as ever, as long as what comes of them is certain. Where nobody can
//! know it beforehand the order stands in the plan and the program hears that the unit is left alone, as after a No. Prices
//! are not told at all: only an envoy at the gate hears one.
use super::voice::Voice;
use engine::human::{Attempt, Draft, HumanSession, Unknown};
use serde_json::{json, Value};

const UNKNOWN: &str = "nobody knows beforehand";

/// An order of the draft.
#[derive(Debug, Clone, PartialEq)]
pub struct Drafted {
    pub order: Value,
    /// The program's reason, or nothing.
    pub why: String,
    /// The draft of this unit or city ends here, and why. The rest is as the program finds it.
    pub open: Option<Unknown>,
}

pub struct Day {
    draft: Draft,
    voice: Voice,
    pub orders: Vec<Drafted>,
}

/// What the program is told.
#[derive(Debug, PartialEq)]
pub enum Answer {
    Say(Value),
    /// It would end the turn: the day is drafted.
    Over,
}

impl Day {
    /// `None` where no day can be drafted now ([`HumanSession::draft`]).
    pub fn begin(s: &HumanSession, voice: &Voice) -> Option<Self> {
        let draft = s.draft()?;
        let mut voice = voice.copy();
        voice.heard(draft.session());
        Some(Self {
            draft,
            voice,
            orders: Vec::new(),
        })
    }

    /// The board as the draft has it by now.
    pub fn session(&self) -> &HumanSession {
        self.draft.session()
    }

    /// The copy itself, to be looked at in the place of the game.
    pub fn session_mut(&mut self) -> &mut HumanSession {
        self.draft.session_mut()
    }

    /// The board that the draft begins with.
    pub fn morning(&mut self) -> Value {
        self.voice.state(self.draft.session(), "turn")
    }

    pub fn hear(&mut self, said: &Value, why: String) -> Answer {
        let action = said["action"].as_str().unwrap_or("");
        let no = |error: &str, refused: bool| {
            let mut out = json!({"type": "result", "action": action, "ok": false, "error": error});
            if refused {
                out["refused"] = json!(true);
            }
            Answer::Say(out)
        };
        let mut open = None;
        match action {
            "end_turn" => return Answer::Over,
            "state" => {
                let state = self.voice.state(self.draft.session(), "state");
                return Answer::Say(state);
            }
            "would_rates" => {
                return match self.voice.rates(self.draft.session(), said) {
                    Ok(rates) => Answer::Say(rates),
                    Err(why) => no(&why, false),
                }
            }
            "save" | "load" | "board" | "" => return no("not here", false),
            "price" => open = Some(Unknown::Theirs),
            _ => {}
        }
        if open.is_none() {
            match self.draft.attempt(|s| super::order(s, said)) {
                Attempt::Refused(error) => return no(&error, false),
                Attempt::Unknown(unknown) => open = Some(unknown),
                Attempt::Done(done) => {
                    let s = self.draft.session();
                    let news = self.voice.news(s);
                    let answer = self.voice.result(s, said, done.as_ref(), news);
                    self.keep(said, why, None);
                    return Answer::Say(answer);
                }
            }
        }
        self.keep(said, why, open);
        no(UNKNOWN, action != "price")
    }

    fn keep(&mut self, order: &Value, why: String, open: Option<Unknown>) {
        self.orders.push(Drafted {
            order: order.clone(),
            why,
            open,
        });
    }
}
