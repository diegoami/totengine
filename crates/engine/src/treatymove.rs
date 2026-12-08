//! Treaties in a human's step and attack (#564, eighteenth step), from the
//! unpatched `civ2.bak` move routine `0x54c69b` and battle `0x541425`.
//!
//! The move routine asks the diplomatic-incident check ([`crate::incident`])
//! in one place, `0x54e8e6`: a step of a unit of a human civ onto an
//! undefended city of another civ it holds a treaty with (its word of the
//! owner has a bit of the mask), when the mover's type may take cities
//! (a land unit or a helicopter; ships and other aircraft are refused
//! `OCCUPY` before), with mask `0xE`. A refusal ends the step; a pass goes on
//! to the capture, whose routine begins with MAKEAGGRESSION
//! ([`crate::capture`]). A non-human unit under a treaty with the city's owner
//! just stops there (orders cleared); the engine's AI never holds treaties
//! and is not changed.
//!
//! The battle asks it too, for every fight a human civ starts (`0x541e86`,
//! mask `0xD`: peace, alliance and the contact bit, not the cease-fire),
//! and refuses an alliance whatever the answer; then it sets the treaty word's
//! `0x200` (`0x4545d2`, [`crate::effects`]) and, for every fight, calls
//! MAKEAGGRESSION `0x53ac50` (`0x5424cc`): the treaties between the two civs
//! end and, with contact, they are at war. The engine applies that last part
//! to a human's attacks only; an AI's keep ignoring treaties (engine policy,
//! so no campaign changes).
//!
//! `tools/treaty_move_check.py` executes the move routine natively on 1,500
//! contexts (evidence §Treaties in a step) with the incident check replaced by
//! a recording stub and the battle run up to MAKEAGGRESSION; [`step_incident`]
//! replays when the check is asked and with which civs and mask, and that a
//! pass is followed by the fight (AGGRESSION) and a refusal is not.
//!
//! [`step_incident`]: WorldState::step_incident
//!
//! Not ported: the human's rest in an allied city (`ALLIEDREPAIR`, `0x54d1ca`),
//! the AI's stop under a treaty, the treaty-break consequences `0x44af04` and
//! the notices the battle sends the other humans.

use crate::incident::{Gate, TREATY_MASK};
use crate::WorldState;
use tot_kit::Rules;

/// The mask the battle's incident check passes (`0x541e7c`): peace, alliance
/// and the contact bit.
pub const ATTACK_MASK: u32 = 0xD;

/// What the incident check is asked before a human's step.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StepIncident {
    /// The civ the step acts against.
    pub other: u8,
    /// The mask the check is called with.
    pub mask: u32,
    /// What it would ask, [`Gate::Free`] when nothing.
    pub gate: Gate,
}

impl WorldState {
    /// The check a human's step of `unit` onto `to` asks: an attack on another
    /// civ's units ([`ATTACK_MASK`]) or the capture of its undefended city
    /// ([`TREATY_MASK`]). `None` for a unit of a non-human civ, a step that
    /// is neither, or a capture the unit's type may not make.
    pub fn step_incident(
        &self,
        rules: &Rules,
        unit: usize,
        to: (u16, u16),
    ) -> Option<StepIncident> {
        let u = self.units.get(unit).filter(|u| u.id != 0)?;
        let civ = u.owner;
        if !self.is_human(civ) {
            return None;
        }
        let defender = self
            .units
            .iter()
            .find(|o| o.id != 0 && (o.x, o.y) == to && o.owner != civ)
            .map(|o| o.owner);
        let (other, mask) = match defender {
            Some(other) => (other, ATTACK_MASK),
            None => {
                let city = self.city_at(to.0, to.1)?;
                let owner = (self.cities[city].owner & 0x0F) as u8;
                // The move routine asks only when the mover's word of the city's
                // owner holds a bit of the mask (`0x54e891`).
                if owner == civ
                    || self.diplomacy[usize::from(civ & 7)][usize::from(owner & 7)] & TREATY_MASK
                        == 0
                    || self.occupy_refused(rules, unit, to.0, to.1)
                {
                    return None;
                }
                (owner, TREATY_MASK)
            }
        };
        Some(StepIncident {
            other,
            mask,
            gate: self.incident_gate_mask(rules, civ, other, mask),
        })
    }

    /// The treaty part of a human's step onto `to`: the incident check's
    /// question (`sure` answers it), the senate, and for an attack the end of
    /// the treaties (MAKEAGGRESSION). `Err` says why the step is refused;
    /// nothing changes then.
    pub(crate) fn step_treaty(
        &mut self,
        rules: &Rules,
        unit: usize,
        to: (u16, u16),
        sure: bool,
    ) -> Result<(), &'static str> {
        let Some(step) = self.step_incident(rules, unit, to) else {
            return Ok(());
        };
        let civ = self.units[unit].owner;
        match step.gate {
            Gate::Free => {}
            Gate::Ask(_) if !sure => return Err("a treaty forbids it: confirm first"),
            Gate::Refused(_) | Gate::Ask(_) => {
                let check = self.incident_check_mask(rules, civ, step.other, step.mask, sure);
                if check.refused {
                    return Err(match check.dialogs.last().copied() {
                        Some("ANNOYALLIED") => "an ally cannot be attacked or taken",
                        Some("OVERRULE") => "the senate overrules the act",
                        _ => "a treaty forbids it",
                    });
                }
            }
        }
        if step.mask == ATTACK_MASK {
            self.treaty_set(civ, step.other, 0x200);
            self.make_aggression(civ, step.other);
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::air::tests::{probe_world, rules};

    /// `tools/treaty_move_check.py`: a unit of civ 1 steps from a tile onto a
    /// neighbour holding a city of civ 2 or 3 (empty or defended), a stack of
    /// civ 2 or 3 in the open, nothing, or a city of its own civ, with
    /// treaty words both ways, as the human player or not. The native move
    /// asks the incident check (recorded: `INCIDENT:a:b:mask=verdict`, the
    /// stub answering the context's verdict) when the mover is a human's and
    /// the step is an attack (mask 0xd) or a capture a land unit or
    /// helicopter makes (0xe); a refusal (verdict 1, or an alliance's for an
    /// attack) ends the move and a pass reaches the fight's MAKEAGGRESSION
    /// (`AGGRESSION:a:b`, where the probe stops) or the capture
    /// (`CAPTURE:`). Ships are left out of the replay: a ship's refusals
    /// (no attack on a landlocked city, `OCCUPY`) are other rules'.
    #[test]
    fn native_treaty_move_vectors() {
        let base = crate::boot(&crate::tests_support::synthetic_save(), 1);
        let rules = rules();
        let mut seen = std::collections::BTreeMap::<String, usize>::new();
        for line in include_str!("../../../docs/evidence/treaty-move-vectors.txt")
            .lines()
            .filter(|l| !l.starts_with('#') && !l.is_empty())
        {
            let f: Vec<&str> = line.split_whitespace().collect();
            if f[1].starts_with("ship") {
                continue;
            }
            let probe = probe_world(&base, &rules, &f);
            let (mut w, mover, dest) = (probe.w, probe.mover, probe.dest);
            w.ai_state.alive_mask = 0xFF;
            w.diplomacy = [[0; 8]; 8];
            for t in f[f.len() - 2].split('+').filter(|t| *t != "-") {
                let (pair, word) = t.split_once(':').unwrap();
                let (a, b) = pair.split_once('>').unwrap();
                w.diplomacy[a.parse::<usize>().unwrap()][b.parse::<usize>().unwrap()] =
                    u32::from_str_radix(word.trim_start_matches("0x"), 16).unwrap();
            }
            let popups: Vec<&str> = f[12].split('+').collect();
            // The rest in an allied city, the Fighter and fuel messages and
            // the refusals other rules own.
            if popups.contains(&"OCCUPY") {
                // A step the type may not make asks nothing.
                assert_eq!(w.step_incident(&rules, mover, dest), None, "{line}");
                *seen.entry("occupy refused".into()).or_default() += 1;
                continue;
            }
            if popups
                .iter()
                .any(|p| ["ALLIEDREPAIR", "FIGHTER"].contains(p) || p.starts_with("FUEL"))
            {
                continue;
            }
            let call = popups.iter().find_map(|p| p.strip_prefix("INCIDENT:"));
            let step = w.step_incident(&rules, mover, dest);
            let flags_verdict: Vec<&str> = f[f.len() - 3].split(',').collect();
            let verdict = flags_verdict[1] == "1";
            match (call, step) {
                (Some(call), Some(step)) => {
                    let (who, rest) = call.split_once('=').unwrap();
                    assert_eq!(
                        who,
                        format!("1:{}:{:#x}", step.other, step.mask),
                        "the check's arguments: {line}"
                    );
                    assert_eq!(rest, if verdict { "1" } else { "0" }, "{line}");
                    // The alliance refusal, whatever the answer: the attack's.
                    let word = w.diplomacy[1][usize::from(step.other)];
                    let alliance_attack = step.mask == ATTACK_MASK && word & 8 != 0;
                    let go = !verdict && !alliance_attack;
                    let fight = popups.iter().any(|p| p.starts_with("AGGRESSION:"));
                    let capture = popups.iter().any(|p| p.starts_with("CAPTURE:"));
                    // A refusal never reaches the fight or the capture; a pass reaches
                    // the fight, and the capture unless the unit's partial move
                    // fails its roll (`occupation_entry`).
                    if !go {
                        assert!(!(fight || capture), "refusal: {line}");
                    } else if step.mask == ATTACK_MASK {
                        assert!(fight, "pass: {line}");
                    }
                    if fight {
                        let aggression = popups
                            .iter()
                            .find_map(|p| p.strip_prefix("AGGRESSION:"))
                            .unwrap();
                        assert_eq!(aggression, format!("1:{}", step.other), "{line}");
                    }
                    *seen.entry(format!("asked {:#x}", step.mask)).or_default() += 1;
                }
                (None, None) => {
                    *seen.entry("not asked".into()).or_default() += 1;
                }
                (call, step) => panic!("{call:?} vs {step:?}: {line}"),
            }
        }
        assert!(
            seen["asked 0xd"] > 100
                && seen["asked 0xe"] > 50
                && seen["not asked"] > 100
                && seen["occupy refused"] > 20,
            "{seen:?}"
        );
    }

    /// A civ-1 human land unit beside a stack of civ 2 (the first
    /// land-stack vector), at war or not.
    fn stack_world(word: u32) -> (crate::WorldState, Rules, usize, (u16, u16)) {
        let base = crate::boot(&crate::tests_support::synthetic_save(), 1);
        let rules = rules();
        let line = include_str!("../../../docs/evidence/treaty-move-vectors.txt")
            .lines()
            .find(|l| l.starts_with("step land-stack") && l.contains(" 1>2:"))
            .unwrap();
        let f: Vec<&str> = line.split_whitespace().collect();
        let probe = probe_world(&base, &rules, &f);
        let (mut w, mover, dest) = (probe.w, probe.mover, probe.dest);
        w.ai_state.alive_mask = 0xFF;
        w.human_mask |= 2;
        w.diplomacy = [[0; 8]; 8];
        w.diplomacy[1][2] = word;
        w.diplomacy[2][1] = word;
        (w, rules, mover, dest)
    }

    #[test]
    fn a_human_attack_under_peace_asks_and_then_ends_the_treaty() {
        use crate::player::{Order, OrderResult};
        // Peace and contact: the question first, then war.
        let (mut w, rules, mover, to) = stack_world(0x5);
        let step = w.step_incident(&rules, mover, to).unwrap();
        assert_eq!(
            (step.other, step.mask, step.gate),
            (2, ATTACK_MASK, Gate::Ask("ANNOYPEACE"))
        );
        let ask = w.apply_order(&rules, None, 1, Order::Move { unit: mover, to });
        assert_eq!(
            ask,
            OrderResult::Rejected("a treaty forbids it: confirm first")
        );
        assert_eq!(w.diplomacy[1][2], 0x5, "nothing changed");
        let go = w.apply_order(&rules, None, 1, Order::MoveSure { unit: mover, to });
        assert!(matches!(go, OrderResult::Attacked { .. }), "{go:?}");
        assert_eq!(w.diplomacy[1][2] & 0x2000, 0x2000, "war");
        assert_eq!(w.diplomacy[1][2] & 0xE, 0, "no treaty");
        assert_eq!(w.diplomacy[1][2] & 0x200, 0x200, "the battle's 0x200 mark");
    }

    #[test]
    fn an_ally_is_not_attacked_whatever_the_answer() {
        use crate::player::{Order, OrderResult};
        let (mut w, rules, mover, to) = stack_world(0xD);
        let out = w.apply_order(&rules, None, 1, Order::MoveSure { unit: mover, to });
        assert_eq!(
            out,
            OrderResult::Rejected("an ally cannot be attacked or taken")
        );
        assert_eq!(w.diplomacy[1][2], 0xD, "nothing changed");
    }

    #[test]
    fn war_and_no_treaty_ask_nothing_and_an_ai_unit_is_not_asked() {
        use crate::player::{Order, OrderResult};
        let (mut w, rules, mover, to) = stack_world(0x2001);
        assert_eq!(w.step_incident(&rules, mover, to).unwrap().gate, Gate::Free);
        let out = w.apply_order(&rules, None, 1, Order::Move { unit: mover, to });
        assert!(matches!(out, OrderResult::Attacked { .. }), "{out:?}");
        // An AI civ's unit: no check, and no end of treaties.
        let (mut w, rules, mover, to) = stack_world(0x5);
        w.human_mask &= !2;
        assert_eq!(w.step_incident(&rules, mover, to), None);
        let out = w.apply_order(&rules, None, 1, Order::Move { unit: mover, to });
        assert!(matches!(out, OrderResult::Attacked { .. }), "{out:?}");
        assert_eq!(
            w.diplomacy[1][2], 0x5,
            "an AI's attack keeps ignoring treaties"
        );
    }
}
