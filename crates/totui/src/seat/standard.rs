//! The original's AI beside a player of a seat: the action `standard` asks it for its next order, which nobody has given yet, and from
//! then on the game's questions have its answer with them (`docs/play/protocol.md`).
use super::words;
use engine::human::{HumanSession, Standard};
use serde_json::{json, Value};

/// Nobody has asked it yet, or it thinks along.
#[derive(Debug, Default)]
pub struct Adviser(Option<Standard>);

impl Adviser {
    /// Another position: it begins anew.
    pub fn forget(&mut self) {
        self.0 = None;
    }

    /// Answers `{"action": "standard"}`, with `"no": true` after an order of its that is not wanted, and the first time
    /// `"sees": "seat"` to keep it from what the seat does not see.
    pub fn hear(&mut self, s: &HumanSession, said: &Value) -> Value {
        let begun = match &mut self.0 {
            Some(it) => Ok(it),
            none => (s.standard(said["sees"] == "seat")).map(|it| none.insert(it)),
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
        let command = self.0.as_mut()?.answer(s)?;
        words::of(&[Some(command)], 0)
    }
}
