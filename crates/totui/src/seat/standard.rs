//! The original's AI beside a player of a seat: the action `standard` asks it for its next order, which nobody has given yet, and from
//! then on the game's questions have its answer with them (`docs/play/protocol.md`).
use super::words;
use engine::human::{HumanSession, Standard};
use serde_json::{json, Value};

/// Nobody has asked it yet, or it thinks along.
#[derive(Debug, Clone, Default)]
pub struct Adviser {
    it: Option<Standard>,
    /// It is to know no more than the seat does, whatever the program asks for.
    seat_only: bool,
    /// That is so for the one that thinks along now.
    seen: bool,
}

impl Adviser {
    /// One that sees only what the seat sees.
    pub fn of_the_seat() -> Self {
        Self {
            seat_only: true,
            ..Self::default()
        }
    }

    /// It knows no more than the seat does.
    pub fn sees_as_the_seat(&self) -> bool {
        self.seat_only || self.seen
    }

    /// Another position: it begins anew.
    pub fn forget(&mut self) {
        self.it = None;
    }

    /// Answers `{"action": "standard"}`, with `"no": true` after an order of its that is not wanted, and the first time
    /// `"sees": "seat"` to keep it from what the seat does not see and `"governs": true` to let it change the government.
    pub fn hear(&mut self, s: &HumanSession, said: &Value) -> Value {
        let seen = self.seat_only || said["sees"] == "seat";
        if self.it.is_none() {
            self.seen = seen;
        }
        let begun = match &mut self.it {
            Some(it) => Ok(it),
            none => {
                let governs = said["governs"] == true;
                (s.standard(seen)).map(|it| none.insert(it.governing(governs)))
            }
        };
        let it = match begun {
            Ok(it) => it,
            Err(why) => {
                return json!({"type": "result", "action": "standard", "ok": false, "error": why})
            }
        };
        if said["no"] == true {
            it.leave();
        }
        let mut out = json!({"type": "result", "action": "standard", "ok": true, "order": null});
        if let Some(advice) = it.next(s) {
            out["part"] = advice.part.name().into();
            out["order"] = words::of(&[Some(advice.command)], 0).unwrap_or(Value::Null);
        }
        out
    }

    /// Its answer to what the game asks now, if it has been asked for anything and has one.
    pub fn answer(&mut self, s: &HumanSession) -> Option<Value> {
        let command = self.it.as_mut()?.answer(s)?;
        words::of(&[Some(command)], 0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::seat::{order, reply, Asked};
    use engine::campaign::AiPolicy;

    fn game() -> HumanSession {
        let rules = tot_kit::parse_rules(concat!(
            include_str!("../../../engine/tests/fixtures/campaign-rules.txt"),
            "\n",
            include_str!("../../../engine/tests/fixtures/builtin-settings.txt")
        ));
        let config = engine::newgame::NewGameConfig {
            civilizations: 2,
            ..Default::default()
        };
        HumanSession::generated_with_policy(config, rules, 1, AiPolicy::OriginalUnits1).unwrap()
    }

    /// Nobody hears from it before it is asked; then its orders and answers are taken as they stand, and nothing of the talk is in
    /// the game's record.
    #[test]
    fn it_speaks_the_words_of_the_seat() {
        let mut s = game();
        let mut ai = Adviser::default();
        assert_eq!(ai.answer(&s), None);
        let said = ai.hear(&s, &json!({"action": "standard"}));
        assert_eq!(
            (&said["ok"], &said["order"]),
            (&json!(true), &Value::Null),
            "{said}"
        );
        let Some(asked @ Asked::Decision(_)) = crate::seat::asked(&s) else {
            panic!("the first advance is asked for");
        };
        let answer = ai.answer(&s).expect("it knows what to learn");
        reply(&mut s, &asked, &answer).unwrap();
        let (inputs, mut given) = (s.inputs(), 0);
        loop {
            let said = ai.hear(&s, &json!({"action": "standard"}));
            if said["order"].is_null() {
                break;
            }
            assert!(["cities", "realm", "units", "talks"].contains(&said["part"].as_str().unwrap()));
            order(&mut s, &said["order"]).unwrap();
            given += 1;
            if let Some(asked) = crate::seat::asked(&s) {
                reply(&mut s, &asked, &json!({})).unwrap();
            }
        }
        assert!(given > 1 && s.inputs() > inputs);
        let none = ai.hear(&s, &json!({"action": "standard", "no": true}));
        assert_eq!(none["order"], Value::Null);
        ai.forget();
        assert_eq!(ai.answer(&s), None);
        // It governs for whoever asks for that in the first question.
        for (asks, governs) in [
            (json!({"action": "standard"}), false),
            (json!({"action": "standard", "governs": true}), true),
        ] {
            let mut ai = Adviser::default();
            assert_eq!(ai.hear(&s, &asks)["ok"], true);
            assert_eq!(ai.it.map(|it| it.governs()), Some(governs));
        }
        // Who keeps it to the seat's sight does so whatever the program asks for; else the program may.
        for (mut ai, asks, kept) in [
            (Adviser::of_the_seat(), json!({"action": "standard"}), true),
            (
                Adviser::default(),
                json!({"action": "standard", "sees": "seat"}),
                true,
            ),
            (Adviser::default(), json!({"action": "standard"}), false),
        ] {
            assert_eq!(ai.hear(&s, &asks)["ok"], true);
            assert_eq!((ai.seen, ai.sees_as_the_seat()), (kept, kept));
        }
    }
}
