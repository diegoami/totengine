//! The diplomatic-incident check `0x53aede` and the senate `0x5250c8`
//! (#564, eighth slice), from the unpatched `civ2.bak`.
//!
//! The original asks `0x53aede(a, b, mask)` before an act of war of civ `a`
//! against civ `b` that a human player starts: the Paradrop executor
//! `0x4a9014` onto a foreign city holding a treaty, the move routine's step
//! onto an undefended foreign city (`0x54e8e6`), Pillage (`0x549094`,
//! `0x4a368c`), all with mask `0xE`, and the battle `0x541425` (`0x541e86`)
//! with mask `0xD` ([`crate::treatymove`]). It answers
//! "refuse" or "go on" and shows dialogs on the way. It writes no state: the
//! treaty is broken afterwards, by the capture routine (`0x53c765`, whose
//! mode below 2 calls MAKEAGGRESSION `0x53ac50`, [`crate::effects`]) or the
//! battle.
//!
//! * `a` at war with `b` (byte 1 of its word of `b`, `& 0x20`), no bit of the
//!   mask in that word, or `b` not alive (the alive mask `0x60765a`): nothing
//!   is asked and the act goes on.
//! * An alliance (`& 8`): `ANNOYALLIED` is shown and the act is refused,
//!   whatever the player would answer.
//! * Otherwise `ANNOYPEACE` (`& 4`), `ANNOYVASSAL` (a cease-fire, `& 2`, with
//!   the vassal bit `0x40000`), `ANNOYCEASE` (`& 2`) or `ANNOY` (a bit of the
//!   mask that is none of these) asks whether to go on: any answer but yes
//!   refuses.
//! * After a yes, the senate `0x5250c8`: it overrules when `a`'s government is
//!   Republic (5) or more, the scenario flags do not switch it off
//!   (`0x607640 & 0x80` with `0x5f5e50 & 1`) and `a`'s roll (civ byte 30) is
//!   not below a threshold: 25 if `b`'s word of `a` has bit `0x1000`, 50 (not
//!   added) if `a` owns the active United Nations, plus 15 per point of
//!   `b`'s reputation, clamped to 0..75. A Democracy (6) then always
//!   overrules, a Republic when its flags word has bit 4. An overrule shows
//!   `OVERRULE` and refuses.
//! * Otherwise a government of Republic or more is told why it may go on:
//!   `ALLOWUN` when `b` owns the active United Nations, `ALLOWAGGRESSOR` when
//!   `b`'s word of `a` has bit `0x1000` or `b`'s reputation is not 0, else
//!   `ALLOWHAWKS`. A lesser government is told nothing. The act goes on.
//!
//! Executed natively on 3,000 contexts (`tools/incident_check.py`, evidence
//! §Incident check); [`check`] replays them. The roll is the one value the
//! engine does not hold: the original draws it for each civ but 0 at the
//! start of every civ's turn (`0x5294ca`, `rand() % 100`, civ byte 30),
//! from the CRT generator the engine's combat uses. Drawing it here would
//! move every later combat roll, so [`WorldState::senate_roll`] is an engine
//! policy: a hash of the turn, the civ and the game's seed word, uniform in
//! 0..100, the same for the whole turn.
//!
//! The call sites of a human's step and attack are [`crate::treatymove`]'s.
//! Not ported: Go To's (the worker's `0x4a368c` is Pillage's), and the
//! treaty-breaking consequences `0x44af04` of MAKEAGGRESSION.

use crate::WorldState;
use tot_kit::Rules;

/// The mask of every caller of `0x53aede` but the battle: cease-fire, peace,
/// alliance.
pub const TREATY_MASK: u32 = 0xE;
const WAR: u32 = 0x2000;
const ALLIANCE: u32 = 8;
const PEACE: u32 = 4;
const CEASE_FIRE: u32 = 2;
const VASSAL: u32 = 0x40000;
const HOSTILE: u32 = 0x1000;
const UNITED_NATIONS: usize = 24;
const REPUBLIC: u8 = 5;
const DEMOCRACY: u8 = 6;

/// What the check reads, for acting civ `a` against civ `b`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Parties {
    /// `a`'s diplomacy word of `b`.
    pub word_ab: u32,
    /// `b`'s diplomacy word of `a`.
    pub word_ba: u32,
    /// `b` is alive.
    pub b_alive: bool,
    pub government: u8,
    /// `b`'s reputation byte.
    pub reputation: u8,
    /// `a`'s civ flags word.
    pub flags: u16,
    /// `a`'s senate roll, 0..100 ([`WorldState::senate_roll`]).
    pub roll: u8,
    /// The scenario flags switch the senate off.
    pub senate_off: bool,
    /// The owner of the active United Nations, if any.
    pub united_nations: Option<u8>,
    pub a: u8,
    pub b: u8,
}

/// What the check asks before the player answers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Gate {
    /// Nothing is asked: the act goes on.
    Free,
    /// The act is refused after this dialog, without a question.
    Refused(&'static str),
    /// This dialog asks whether to go on.
    Ask(&'static str),
}

/// The verdict and the dialogs the original shows, in order.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Incident {
    pub refused: bool,
    pub dialogs: Vec<&'static str>,
}

/// The first part of `0x53aede`: war, treaty, alliance and the question.
pub fn gate(p: &Parties, mask: u32) -> Gate {
    if p.word_ab & WAR != 0 || p.word_ab & mask == 0 || !p.b_alive {
        return Gate::Free;
    }
    if p.word_ab & ALLIANCE != 0 {
        return Gate::Refused("ANNOYALLIED");
    }
    Gate::Ask(if p.word_ab & PEACE != 0 {
        "ANNOYPEACE"
    } else if p.word_ab & CEASE_FIRE != 0 {
        if p.word_ab & VASSAL != 0 {
            "ANNOYVASSAL"
        } else {
            "ANNOYCEASE"
        }
    } else {
        "ANNOY"
    })
}

/// The senate `0x5250c8`: whether `a`'s government overrules the act.
pub fn senate_overrules(p: &Parties) -> bool {
    if p.government < REPUBLIC || p.senate_off {
        return false;
    }
    let mut threshold = 0i32;
    if p.word_ba & HOSTILE != 0 {
        threshold += 25;
    }
    if p.united_nations == Some(p.a) {
        threshold = 50;
    }
    threshold = (threshold + 15 * i32::from(p.reputation)).clamp(0, 75);
    if i32::from(p.roll) < threshold {
        return false;
    }
    p.government >= DEMOCRACY || p.flags & 4 != 0
}

/// The whole check for the player's `answer` to the question (ignored when
/// there is none).
pub fn check(p: &Parties, mask: u32, answer: bool) -> Incident {
    match gate(p, mask) {
        Gate::Free => Incident {
            refused: false,
            dialogs: Vec::new(),
        },
        Gate::Refused(key) => Incident {
            refused: true,
            dialogs: vec![key],
        },
        Gate::Ask(key) if !answer => Incident {
            refused: true,
            dialogs: vec![key],
        },
        Gate::Ask(key) => {
            let mut dialogs = vec![key];
            if senate_overrules(p) {
                dialogs.push("OVERRULE");
                return Incident {
                    refused: true,
                    dialogs,
                };
            }
            if p.government >= REPUBLIC {
                dialogs.push(if p.united_nations == Some(p.b) {
                    "ALLOWUN"
                } else if p.word_ba & HOSTILE != 0 || p.reputation != 0 {
                    "ALLOWAGGRESSOR"
                } else {
                    "ALLOWHAWKS"
                });
            }
            Incident {
                refused: false,
                dialogs,
            }
        }
    }
}

impl WorldState {
    /// Engine policy: `civ`'s senate roll this turn ([module](self)).
    pub fn senate_roll(&self, civ: u8) -> u8 {
        let mut h = (self.turn as u32)
            .wrapping_mul(0x9E37_79B1)
            .wrapping_add(u32::from(civ).wrapping_mul(0x85EB_CA6B))
            .wrapping_add(u32::from(self.seed_word).wrapping_mul(0xC2B2_AE35));
        h ^= h >> 15;
        h = h.wrapping_mul(0x2C1B_3C6D);
        h ^= h >> 12;
        h = h.wrapping_mul(0x297A_2D39);
        h ^= h >> 15;
        (h % 100) as u8
    }

    /// What the check reads for `a` acting against `b`.
    pub fn incident_parties(&self, rules: &Rules, a: u8, b: u8) -> Parties {
        let (ai, bi) = (usize::from(a & 7), usize::from(b & 7));
        let scenario = self.research_settings.flags & 0x80 != 0
            && self.ai_state.scenario_flags.unwrap_or(0) & 1 != 0;
        Parties {
            word_ab: self.diplomacy[ai][bi],
            word_ba: self.diplomacy[bi][ai],
            b_alive: self.ai_state.alive_mask & (1 << bi) != 0,
            government: self.governments[ai],
            reputation: self.ai_state.reputation[bi],
            flags: self.ai_state.civ_flags[ai],
            roll: self.senate_roll(a),
            senate_off: scenario,
            united_nations: self
                .active_wonder_city(rules, UNITED_NATIONS)
                .map(|i| (self.cities[i].owner & 15) as u8),
            a: ai as u8,
            b: bi as u8,
        }
    }

    /// The check `0x53aede(a, b, TREATY_MASK)` for the player's `answer`.
    pub fn incident_check(&self, rules: &Rules, a: u8, b: u8, answer: bool) -> Incident {
        self.incident_check_mask(rules, a, b, TREATY_MASK, answer)
    }

    /// The check `0x53aede(a, b, mask)` for the player's `answer`.
    pub fn incident_check_mask(
        &self,
        rules: &Rules,
        a: u8,
        b: u8,
        mask: u32,
        answer: bool,
    ) -> Incident {
        check(&self.incident_parties(rules, a, b), mask, answer)
    }

    /// What the check would ask `a` before an act against `b`.
    pub fn incident_gate(&self, rules: &Rules, a: u8, b: u8) -> Gate {
        self.incident_gate_mask(rules, a, b, TREATY_MASK)
    }

    /// What `0x53aede(a, b, mask)` would ask `a` before an act against `b`.
    pub fn incident_gate_mask(&self, rules: &Rules, a: u8, b: u8, mask: u32) -> Gate {
        gate(&self.incident_parties(rules, a, b), mask)
    }
}

/// What the loss incident `0x4a411a(civ, victim)` did, as far as it is ported.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Loss {
    /// The victim is at war with the thief (word bit `0x2000`): nothing happens.
    AtWar,
    /// No treaty of word bits `0x0e`: the victim's attitude towards the thief rose by 20.
    Annoyed,
    /// A treaty holds: the routine goes on to the questions, the treaty-break cascade
    /// `0x44af04` and the senate, **not ported**; nothing was changed.
    Beyond,
}

impl WorldState {
    /// The opening of `0x4a411a(civ, victim)`, the incident the Diplomat missions raise when
    /// a thief is lost (verified by `tools/loss_incident_check.py`).
    pub fn loss_incident(&mut self, civ: u8, victim: u8) -> Loss {
        let word = self.diplomacy[usize::from(victim & 7)][usize::from(civ & 7)];
        if word & WAR != 0 {
            return Loss::AtWar;
        }
        if word & TREATY_MASK == 0 {
            // 0x447160(victim, civ, 20): clamp(old + 20, 0, 100).
            let a = &mut self.ai_state.attitudes[usize::from(victim & 7)][usize::from(civ & 7)];
            *a = a.saturating_add(20).min(100);
            return Loss::Annoyed;
        }
        Loss::Beyond
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const VECTORS: &str = include_str!("../../../docs/evidence/incident-vectors.txt");

    fn number(text: &str) -> u32 {
        text.strip_prefix("0x").map_or_else(
            || text.parse().unwrap(),
            |h| u32::from_str_radix(h, 16).unwrap(),
        )
    }

    /// One vector line: the parties, the mask, the answer and the native
    /// result.
    fn parse(line: &str) -> (Parties, u32, bool, bool, String) {
        let (input, output) = line.split_once(" -> ").unwrap();
        let f: Vec<&str> = input.split(' ').collect();
        let ids: Vec<&str> = f[0].split(',').collect();
        let (a, b, mask) = (number(ids[0]) as u8, number(ids[1]) as u8, number(ids[2]));
        let wonder = f[10].split(':').next().unwrap();
        let third = number(f[11]) as u8;
        let united_nations = match (wonder, f[10].contains(":obsolete")) {
            (_, true) | ("none", _) => None,
            ("a", _) => Some(a),
            ("b", _) => Some(b),
            _ => Some(third),
        };
        let alive = number(f[3]);
        let settings = number(f[8]);
        let scenario = number(f[9]);
        let parties = Parties {
            word_ab: number(f[1]),
            word_ba: number(f[2]),
            b_alive: alive & (1 << b) != 0,
            government: number(f[4]) as u8,
            reputation: number(f[5]) as u8,
            roll: number(f[6]) as u8,
            flags: number(f[7]) as u16,
            senate_off: settings & 0x80 != 0 && scenario & 1 != 0,
            united_nations,
            a,
            b,
        };
        let answer = f[12] == "1";
        let (result, dialogs) = output.split_once(' ').unwrap();
        (parties, mask, answer, result == "1", dialogs.to_string())
    }

    fn shown(incident: &Incident, answer: bool) -> String {
        if incident.dialogs.is_empty() {
            return "-".into();
        }
        incident
            .dialogs
            .iter()
            .map(|d| {
                if d.starts_with("ANNOY") {
                    format!("{d}={}", u8::from(answer))
                } else {
                    (*d).to_string()
                }
            })
            .collect::<Vec<_>>()
            .join("+")
    }

    #[test]
    fn native_incident_vectors() {
        let mut cases = 0;
        let mut seen = std::collections::BTreeSet::new();
        for line in VECTORS.lines().filter(|l| !l.starts_with('#')) {
            let (parties, mask, answer, refused, dialogs) = parse(line);
            let got = check(&parties, mask, answer);
            assert_eq!(got.refused, refused, "{line}");
            assert_eq!(shown(&got, answer), dialogs, "{line}");
            seen.extend(got.dialogs.iter().copied());
            cases += 1;
        }
        assert!(cases >= 3000, "{cases}");
        for key in [
            "ANNOY",
            "ANNOYALLIED",
            "ANNOYPEACE",
            "ANNOYVASSAL",
            "ANNOYCEASE",
            "OVERRULE",
            "ALLOWUN",
            "ALLOWAGGRESSOR",
            "ALLOWHAWKS",
        ] {
            assert!(seen.contains(key), "{key} never shown");
        }
    }

    /// Each rule of the check moves a vector: a mutation changes some result.
    #[test]
    fn the_vectors_pin_every_rule() {
        type Mutation = fn(&mut Parties, &mut u32, &mut bool);
        let mutations: [(&str, Mutation); 8] = [
            ("war", |p, _, _| p.word_ab |= WAR),
            ("dead", |p, _, _| p.b_alive = !p.b_alive),
            ("scenario", |p, _, _| p.senate_off = !p.senate_off),
            ("roll", |p, _, _| p.roll = p.roll.saturating_add(1)),
            ("reputation", |p, _, _| {
                p.reputation = p.reputation.saturating_add(1)
            }),
            ("government", |p, _, _| {
                p.government = p.government.saturating_sub(1)
            }),
            ("flags", |p, _, _| p.flags ^= 4),
            ("answer", |_, _, a| *a = !*a),
        ];
        for (name, mutate) in mutations {
            let changed = VECTORS
                .lines()
                .filter(|l| !l.starts_with('#'))
                .filter(|line| {
                    let (mut p, mut mask, mut answer, _, _) = parse(line);
                    let before = check(&p, mask, answer);
                    mutate(&mut p, &mut mask, &mut answer);
                    check(&p, mask, answer) != before
                })
                .count();
            assert!(changed > 0, "{name} changes no vector");
        }
    }

    #[test]
    fn the_senate_roll_is_stable_within_a_turn_and_spread() {
        let mut w = crate::boot(&crate::tests_support::synthetic_save(), 1);
        let rolls: Vec<u8> = (0..400)
            .map(|t| {
                w.turn = t;
                w.senate_roll(2)
            })
            .collect();
        assert!(rolls.iter().all(|&r| r < 100));
        w.turn = 7;
        assert_eq!(w.senate_roll(2), w.senate_roll(2));
        let low = rolls.iter().filter(|&&r| r < 50).count();
        assert!((140..260).contains(&low), "{low}");
    }

    #[test]
    fn native_loss_incident_vectors() {
        const LOSS: &str = include_str!("../../../docs/evidence/loss-incident-vectors.txt");
        let (mut at_war, mut annoyed, mut beyond) = (0, 0, 0);
        for line in LOSS.lines().filter(|l| !l.starts_with('#')) {
            let (input, output) = line.split_once(" -> ").unwrap();
            let f: Vec<&str> = input.split(' ').collect();
            let hex = |t: &str| u32::from_str_radix(t, 16).unwrap();
            let (civ, victim): (u8, u8) = (f[0].parse().unwrap(), f[1].parse().unwrap());
            let mut w = crate::boot(&crate::tests_support::synthetic_save(), 1);
            w.diplomacy[usize::from(victim)][usize::from(civ)] = hex(f[2]);
            w.diplomacy[usize::from(civ)][usize::from(victim)] = hex(f[3]);
            w.ai_state.attitudes[usize::from(victim)][usize::from(civ)] = f[4].parse().unwrap();
            let o: Vec<&str> = output.split(' ').collect();
            let verdict = w.loss_incident(civ, victim);
            let unchanged = w.diplomacy[usize::from(victim)][usize::from(civ)] == hex(f[2])
                && w.diplomacy[usize::from(civ)][usize::from(victim)] == hex(f[3]);
            assert!(unchanged, "{line}");
            let attitude = w.ai_state.attitudes[usize::from(victim)][usize::from(civ)];
            match verdict {
                Loss::AtWar | Loss::Annoyed => {
                    // The native routine ended in its opening: no callee was reached.
                    assert_eq!(o[3], "-", "{line}");
                    assert_eq!(attitude, o[2].parse::<u8>().unwrap(), "{line}");
                    if verdict == Loss::AtWar {
                        at_war += 1;
                    } else {
                        annoyed += 1;
                    }
                }
                Loss::Beyond => {
                    // Not claimed; only check the engine left the attitude alone.
                    assert_eq!(attitude, f[4].parse::<u8>().unwrap(), "{line}");
                    beyond += 1;
                }
            }
        }
        assert!(
            at_war > 100 && annoyed > 100 && beyond > 100,
            "{at_war} {annoyed} {beyond}"
        );
    }
}
