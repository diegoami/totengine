//! NEGOTIATION: which civs a scenario forbids to talk (`0x4d3450`, #870), from the unpatched
//! `civ2.bak` (`tools/negotiation_check.py`: event texts read by the original's own parser).
//!
//! The trigger is a prohibition. A clause that matches the pair forbids the talk **with or without
//! actions**, and goes on doing so when its JUSTONCE is spent; the first match ends the search and
//! hands its actions on. The direction counts: `talker=A listener=B` leaves B free to address A.
//!
//! The original asks before the list of civs a person may talk to, after a choice from it (the box
//! `PEACENOBETRAY`), before the window of a talk opens and before two civs that meet do anything at
//! all, their first contact included. It does **not** ask when a computer civ speaks up in its own turn
//! (`0x529fbd`, `0x52b2a4`) nor when an ally calls for help (`0x44b355`).
//!
//! Here a person's peace talks ask it ([`crate::human`]). Computer civs talk only in the policy
//! `original-units-1`, which plays no scenarios, so nothing else has events to ask. The actions of a
//! clause do not run; no installed scenario gives one any.

use tot_kit::{Command, EventFile};

/// What the clauses look at, of the civs 0..7.
#[derive(Debug, Clone)]
pub struct Parties {
    /// The plural names, the barbarians' first.
    pub names: [String; 8],
    /// Bit `n`: a person plays civ `n`.
    pub humans: u8,
    /// Leader numbers in `@LEADERS`, which the masks count by.
    pub leaders: [i16; 8],
}

impl Parties {
    /// One side of a clause: `talker` or `listener`.
    fn side(&self, trigger: &Command, side: &str, civ: u8) -> bool {
        let word = |key: String| trigger.param(&key).and_then(|v| v.word()).map(str::trim);
        if let Some(mask) = word(format!("{side}mask")) {
            let digits = mask.strip_prefix("0b").unwrap_or(mask);
            let leader = self.leaders[usize::from(civ)] as u32 & 31;
            return u32::from_str_radix(digits, 2).is_ok_and(|mask| mask >> leader & 1 != 0);
        }
        let (Some(name), Some(kind)) = (word(side.into()), word(format!("{side}type"))) else {
            return false;
        };
        let anybody = name.eq_ignore_ascii_case("ANYBODY");
        let own = self.names[usize::from(civ)].trim();
        if !anybody && (own.is_empty() || !own.eq_ignore_ascii_case(name)) {
            return false;
        }
        // The original asks whether the clause's civ is a person, and ANYBODY is none.
        let human = !anybody && self.humans >> civ & 1 != 0;
        kind.eq_ignore_ascii_case("HumanOrComputer")
            || kind.eq_ignore_ascii_case(if human { "Human" } else { "Computer" })
    }

    /// `0x4d3450(talker, listener)`: the event that forbids `talker` to address `listener`.
    pub fn forbidden(&self, file: &EventFile, talker: u8, listener: u8) -> Option<usize> {
        file.events.iter().position(|e| {
            std::iter::once(&e.trigger).chain(&e.and).any(|t| {
                t.keyword.eq_ignore_ascii_case("NEGOTIATION")
                    && self.side(t, "talker", talker)
                    && self.side(t, "listener", listener)
            })
        })
    }
}

impl crate::WorldState {
    /// Whether the scenario forbids `talker` to address `listener`.
    pub fn talk_forbidden(&self, file: &EventFile, talker: u8, listener: u8) -> bool {
        let parties = Parties {
            names: std::array::from_fn(|civ| self.civ_name(civ as u8)),
            humans: self.human_mask,
            leaders: self.ai_state.leader_ids,
        };
        parties.forbidden(file, talker, listener).is_some()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const NAMES: [&str; 8] = [
        "Barbarians",
        "Reds",
        "Blues",
        "Greens",
        "Old Golds",
        "Whites",
        "Blacks",
        "Greys",
    ];

    /// The text a vector holds, a JSON string of plain letters and line ends.
    fn text(json: &str) -> String {
        json.trim_matches('"').replace("\\n", "\n")
    }

    /// Every question of `tools/negotiation_check.py`: the answer, and which event acts, told by
    /// the powers of two they pay.
    #[test]
    fn native_negotiation_vectors() {
        let (mut asked, mut forbidden, mut spent_clauses, mut paid) = (0, 0, 0, 0);
        for line in include_str!("../../../docs/evidence/negotiation-vectors.txt")
            .lines()
            .filter(|l| !l.starts_with('#'))
        {
            let f: Vec<&str> = line.split('\t').collect();
            let file = tot_kit::parse_events(&text(f[0])).unwrap();
            assert_eq!(file.events.len().to_string(), f[3], "{line}");
            let mut leaders = f[1].split(',').map(|n| n.parse().unwrap());
            let parties = Parties {
                names: NAMES.map(String::from),
                humans: f[2].parse().unwrap(),
                leaders: std::array::from_fn(|_| leaders.next().unwrap()),
            };
            let (mut gold, mut elsewhere) = ([1000i32; 8], false);
            let mut spent = std::collections::HashSet::new();
            for question in f[4].split(' ') {
                let q: Vec<&str> = question.split(':').collect();
                let (talker, listener) = q[0].split_once(',').unwrap();
                let clause =
                    parties.forbidden(&file, talker.parse().unwrap(), listener.parse().unwrap());
                assert_eq!(clause.is_some(), q[1] == "0", "{question} in {line}");
                asked += 1;
                let mut acts = "-";
                if let Some(event) = clause {
                    forbidden += 1;
                    let actions = &file.events[event].actions;
                    let once = actions.iter().any(|a| a.keyword == "JUSTONCE");
                    let fresh = !once || spent.insert(event);
                    acts = if fresh { "run" } else { "refused" };
                    spent_clauses += usize::from(!fresh);
                    // The clause's own parties are what the record holds, a mask for one with masks;
                    // no actions run here, so only money to a named civ is followed.
                    let money = actions.iter().find(|a| a.keyword == "CHANGEMONEY");
                    if let Some(money) = money.filter(|_| fresh) {
                        let receiver = money.param("receiver").unwrap().word().unwrap();
                        let amount = money.param("amount").unwrap().number().unwrap();
                        match NAMES.iter().position(|n| *n == receiver) {
                            Some(c) => gold[c] += amount,
                            None => elsewhere = true,
                        }
                    }
                }
                assert_eq!(acts, q[2], "{question} in {line}");
                let native: Vec<i32> = q[3].split(',').map(|n| n.parse().unwrap()).collect();
                if !elsewhere {
                    assert_eq!(gold[1..], native[..], "{question} in {line}");
                    paid += usize::from(gold != [1000; 8]);
                }
            }
        }
        assert!(asked > 3000 && forbidden > 800, "{asked} {forbidden}");
        assert!(spent_clauses > 30, "{spent_clauses}");
        assert!(paid > 100, "{paid}");
    }
}
