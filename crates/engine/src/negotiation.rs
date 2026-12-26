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
//! The action **Negotiator** (`tools/negotiator_check.py`) sets or clears a civ's leader in all
//! clauses at once ([`Rulings`]).
//!
//! Here a person's peace talks ask it ([`crate::human`]). Computer civs talk only in the policy
//! `original-units-1`, which plays no scenarios, so nothing else has events to ask. The actions of a
//! clause do not run; no installed scenario gives one any.

use tot_kit::{Command, EventFile};

/// The word of a clause for a name that means any civ, and for one that nobody bears.
const ANYBODY: i32 = -2;
const NOBODY: i32 = -7;
const SIDES: [&str; 2] = ["talker", "listener"];

/// What the clauses look at, of the civs 0..7.
#[derive(Debug, Clone, Default)]
pub struct Parties {
    /// The plural names, the barbarians' first.
    pub names: [String; 8],
    /// Bit `n`: a person plays civ `n`.
    pub humans: u8,
    /// Leader numbers in `@LEADERS`, which the masks count by.
    pub leaders: [i16; 8],
}

/// What the action Negotiator has done to one side of the clauses. One act changes that side of
/// **every** clause of the file, so two masks hold it all.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
struct Change {
    set: u32,
    cleared: u32,
}

/// The clauses' words as the game has changed them.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Rulings {
    changes: [Change; 2],
    /// The words of a save the game goes on from, by event.
    saved: Vec<Option<[i32; 2]>>,
}

impl Rulings {
    /// Negotiator (`0x5759da`): the bit of the civ's leader is set, which forbids, or cleared, in the
    /// talkers' or the listeners' word. A clause with names holds civ numbers there and is
    /// changed all the same.
    pub(crate) fn negotiator(&mut self, leader: i16, listener: bool, forbid: bool) {
        let bit = 1 << (leader as u32 & 31);
        let change = &mut self.changes[usize::from(listener)];
        // What is set wins over what is cleared ([`Rulings::words`]).
        if forbid {
            change.set |= bit;
        } else {
            change.set &= !bit;
            change.cleared |= bit;
        }
    }

    pub(crate) fn take_over(&mut self, records: &[tot_kit::saved_events::SavedEvent]) {
        let clause = tot_kit::saved_events::trigger_bit("NEGOTIATION");
        self.saved = records
            .iter()
            .map(|r| (Some(r.trigger) == clause).then_some(r.parties))
            .collect();
    }

    /// The two words of the clause `trigger` of an event.
    fn words(&self, parties: &Parties, event: usize, trigger: &Command) -> [i32; 2] {
        let written = self.saved.get(event).copied().flatten();
        std::array::from_fn(|side| {
            let word = written.map_or_else(|| parties.word(trigger, SIDES[side]), |w| w[side]);
            let change = self.changes[side];
            word & !change.cleared as i32 | change.set as i32
        })
    }

    /// `0x4d3450(talker, listener)`: the event that forbids `talker` to address `listener`.
    pub fn forbidden(
        &self,
        parties: &Parties,
        file: &EventFile,
        talker: u8,
        listener: u8,
    ) -> Option<usize> {
        file.events.iter().enumerate().position(|(i, e)| {
            std::iter::once(&e.trigger).chain(&e.and).any(|t| {
                t.keyword.eq_ignore_ascii_case("NEGOTIATION") && {
                    let words = self.words(parties, i, t);
                    parties.meets(t, "talker", words[0], talker)
                        && parties.meets(t, "listener", words[1], listener)
                }
            })
        })
    }
}

impl Parties {
    /// One side of a clause as the original's record holds it: the mask, or the civ's number.
    fn word(&self, trigger: &Command, side: &str) -> i32 {
        if let Some(mask) = parameter(trigger, &format!("{side}mask")) {
            let digits = mask.strip_prefix("0b").unwrap_or(mask);
            return u32::from_str_radix(digits, 2).unwrap_or(0) as i32;
        }
        let name = parameter(trigger, side).unwrap_or_default();
        if name.eq_ignore_ascii_case("ANYBODY") {
            return ANYBODY;
        }
        let bears = |own: &String| !own.is_empty() && own.trim().eq_ignore_ascii_case(name);
        self.names
            .iter()
            .position(bears)
            .map_or(NOBODY, |c| c as i32)
    }

    /// Whether `civ` is meant by that side of a clause.
    fn meets(&self, trigger: &Command, side: &str, word: i32, civ: u8) -> bool {
        if parameter(trigger, &format!("{side}mask")).is_some() {
            let leader = self.leaders[usize::from(civ)] as u32 & 31;
            return word >> leader & 1 != 0;
        }
        let Some(kind) = parameter(trigger, &format!("{side}type")) else {
            return false;
        };
        // The original asks whether the clause's civ is a person, and ANYBODY is none.
        let human = u32::from(self.humans) >> (word as u32 & 31) & 1 != 0;
        (word == i32::from(civ) || word == ANYBODY)
            && (kind.eq_ignore_ascii_case("HumanOrComputer")
                || kind.eq_ignore_ascii_case(if human { "Human" } else { "Computer" }))
    }
}

fn parameter<'a>(trigger: &'a Command, key: &str) -> Option<&'a str> {
    trigger.param(key)?.word().map(str::trim)
}

impl crate::WorldState {
    /// Whether the scenario forbids `talker` to address `listener`, as its events stand now.
    pub fn talk_forbidden(
        &self,
        events: &crate::events::EventEngine,
        talker: u8,
        listener: u8,
    ) -> bool {
        let parties = Parties {
            names: self.event_civ_names(),
            humans: self.human_mask,
            leaders: self.ai_state.leader_ids,
        };
        let clause = events
            .rulings
            .forbidden(&parties, &events.file, talker, listener);
        clause.is_some()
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
                let clause = Rulings::default().forbidden(
                    &parties,
                    &file,
                    talker.parse().unwrap(),
                    listener.parse().unwrap(),
                );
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

    /// Every step of `tools/negotiator_check.py`: events act with Negotiator, the clauses' words
    /// after each, and the answers in between.
    #[test]
    fn native_negotiator_vectors() {
        let (mut asked, mut forbidden, mut acts, mut refused) = (0, 0, 0, 0);
        for line in include_str!("../../../docs/evidence/negotiator-vectors.txt")
            .lines()
            .filter(|l| !l.starts_with('#'))
        {
            let f: Vec<&str> = line.split('\t').collect();
            let numbers =
                |text: &str| -> Vec<i32> { text.split(',').map(|n| n.parse().unwrap()).collect() };
            let file = tot_kit::parse_events(&text(f[0])).unwrap();
            let leaders = numbers(f[1]);
            let parties = Parties {
                names: NAMES.map(String::from),
                humans: f[2].parse().unwrap(),
                leaders: std::array::from_fn(|c| leaders[c] as i16),
            };
            let mut events = crate::events::EventEngine::new(file);
            (events.civ_names, events.leaders) = (parties.names.clone(), parties.leaders);
            for step in f[3].split(' ') {
                let s: Vec<&str> = step.split(':').collect();
                let n = numbers(s[1]);
                if s[0] == "act" {
                    let name = |civ: i32| Some(NAMES[civ as usize].to_string());
                    let fired = events.fired_count();
                    let effects = events.fire(
                        "CITYTAKEN",
                        &crate::events::Ctx {
                            city: Some(format!("City {}", n[0])),
                            attacker: name(n[1]),
                            defender: name(n[2]),
                            ..Default::default()
                        },
                    );
                    assert!(effects.is_empty());
                    if s[2] == "refused" {
                        assert_eq!(events.fired_count(), fired);
                        refused += 1;
                    }
                    acts += 1;
                } else {
                    let clause =
                        events
                            .rulings
                            .forbidden(&parties, &events.file, n[0] as u8, n[1] as u8);
                    assert_eq!(clause.is_some(), s[2] == "0", "{step} in {line}");
                    asked += 1;
                    forbidden += usize::from(clause.is_some());
                }
                let words: Vec<String> = events
                    .file
                    .events
                    .iter()
                    .enumerate()
                    .filter(|(_, e)| e.trigger.keyword == "NEGOTIATION")
                    .map(|(i, e)| {
                        let w = events.rulings.words(&parties, i, &e.trigger);
                        format!("{},{}", w[0], w[1])
                    })
                    .collect();
                assert_eq!(words.join("+"), s[3], "{step} in {line}");
            }
        }
        assert!(asked > 3000 && forbidden > 800, "{asked} {forbidden}");
        assert!(acts > 1500 && refused > 100, "{acts} {refused}");
    }

    /// A save's own words replace the file's, and what comes after works on them.
    #[test]
    fn a_save_brings_its_clauses_as_they_stand() {
        let file = tot_kit::parse_events(
            "@IF\nNEGOTIATION\ntalkermask=0b1000000000\nlistenermask=0b10\n@THEN\n@ENDIF\n",
        )
        .unwrap();
        let parties = Parties {
            leaders: [0, 9, 1, 2, 3, 4, 5, 6],
            ..Default::default()
        };
        let mut rulings = Rulings::default();
        assert_eq!(rulings.forbidden(&parties, &file, 1, 2), Some(0));
        rulings.take_over(&[tot_kit::saved_events::SavedEvent {
            trigger: 0x10,
            action: 0,
            modifier: 0x20000,
            parties: [0, 2],
        }]);
        assert_eq!(rulings.forbidden(&parties, &file, 1, 2), None);
        rulings.negotiator(9, false, true);
        assert_eq!(rulings.forbidden(&parties, &file, 1, 2), Some(0));
        rulings.negotiator(1, true, false);
        assert_eq!(rulings.forbidden(&parties, &file, 1, 2), None);
    }
}
