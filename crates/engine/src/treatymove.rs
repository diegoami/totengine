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
//! A step of a land unit onto a city of an ally (the mover's word of the
//! city's owner has the alliance bit 8) is no move at all but a rest
//! (`0x54d1ca..0x54d2bd`, [`WorldState::allied_rest`]): the unit heals its type's
//! hit points (twice with Barracks), spends its movement, loses its orders and
//! the "tried to move" flag, and the human is told (`ALLIEDREPAIR`). The
//! probe's vectors reached it with land units only: helicopters and ships
//! beside an ally's city took the incident check or `OCCUPY` instead.
//!
//! The treaty-break consequences `0x44af04` of that MAKEAGGRESSION run for a human party
//! ([`WorldState::make_aggression_with`]), with the war cascade `0x44ab7d` ([`crate::cascade`]).
//!
//! Not ported: the AI's stop under a treaty, the alliance cascade `0x454cc7` and the notices the
//! battle sends the other humans.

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
        if !self.is_human(civ)
            || self.caravan_route_on_step(rules, unit, to).is_some()
            || self.diplomat_target(rules, unit, to).is_some()
            || self.would_rest(rules, unit, to)
        {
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
                    || self.non_capturing(rules, unit, to.0, to.1)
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

    /// Whether a step of `unit` onto `to` is a rest in an ally's city
    /// (`0x54d1ca`, [`Self::allied_rest`]).
    pub fn would_rest(&self, rules: &Rules, unit: usize, to: (u16, u16)) -> bool {
        let Some(u) = self.units.get(unit).filter(|u| u.id != 0) else {
            return false;
        };
        let (civ, t) = (u.owner, usize::from(u.type_id));
        rules.unit_domain(t) == Some(0)
            && self.city_at(to.0, to.1).is_some()
            && self
                .tile_owner(to.0, to.1)
                .filter(|&o| o != civ)
                .is_some_and(|o| self.diplomacy[usize::from(civ & 7)][usize::from(o & 7)] & 8 != 0)
    }

    /// The rest in an ally's city (`0x54d1ca`): `Some(healed)` when a land unit's
    /// step onto `to` is one, with its effects applied; `None` otherwise.
    pub(crate) fn allied_rest(&mut self, rules: &Rules, unit: usize, to: (u16, u16)) -> Option<u8> {
        if !self.would_rest(rules, unit, to) {
            return None;
        }
        let city = self.city_at(to.0, to.1)?;
        let t = usize::from(self.units[unit].type_id);
        // `0x568d14` is the hit points byte (h x 10), `/ 10` the rating; a city
        // with Barracks doubles it (`0x43002e(city, 2)`).
        let mut heal = i32::from((rules.unit_hits(t).unwrap_or(1) * 10) as u8 as i8) / 10;
        if self.cities[city].has_building(crate::upkeep::BARRACKS) {
            heal <<= 1;
        }
        let u = &mut self.units[unit];
        let heal = heal.max(0).min(i32::from(u.damage));
        u.damage -= heal as u8;
        u.moves_left = 0;
        u.moved = false;
        (u.orders, u.goto) = (crate::unit_orders::NONE, None);
        Some(heal as u8)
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
            self.make_aggression_with(Some(rules), civ, step.other);
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::air::tests::{probe_world, records, rules};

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
            for t in f[f.len() - 3].split('+').filter(|t| *t != "-") {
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
            if popups.contains(&"ALLIEDREPAIR") {
                // The rest in an ally's city: heal, movement, orders.
                let (buildings, tried) = f[f.len() - 1].split_once(',').unwrap();
                let buildings = buildings.as_bytes();
                w.units[mover].moved = tried == "1";
                if let Some(c) = w.city_at(dest.0, dest.1) {
                    let b = &mut w.cities[c].buildings;
                    if buildings[0] == b'1' {
                        b[crate::upkeep::BARRACKS >> 3] |= 1 << (crate::upkeep::BARRACKS & 7);
                    }
                    if buildings[1] == b'1' {
                        let n = crate::upkeep::PORT_FACILITY;
                        b[n >> 3] |= 1 << (n & 7);
                    }
                }
                // The native step runs whatever movement the unit has left; the
                // order's own "no moves left" check is not part of it.
                assert!(w.allied_rest(&rules, mover, dest).is_some(), "{line}");
                let after = records(f[15]);
                let r = after.iter().find(|r| r[0] as usize == mover).unwrap();
                let u = &w.units[mover];
                let allowance =
                    w.movement_allowance(&rules, usize::from(u.type_id), u.owner, u.damage);
                assert_eq!(
                    (i64::from(u.x), i64::from(u.y), i64::from(u.orders)),
                    (r[2], r[3], r[4]),
                    "rest position/orders: {line}"
                );
                assert_eq!(i64::from(u.damage), r[6], "rest healing: {line}");
                assert_eq!(u.moves_left, 0, "{line}");
                assert!(r[5] as u32 >= allowance.min(3), "{line}");
                assert_eq!(i64::from(u.moved), r[8], "moved flag: {line}");
                *seen.entry("rest".into()).or_default() += 1;
                continue;
            }
            if popups
                .iter()
                .any(|p| ["FIGHTER"].contains(p) || p.starts_with("FUEL"))
            {
                continue;
            }
            let call = popups.iter().find_map(|p| p.strip_prefix("INCIDENT:"));
            let step = w.step_incident(&rules, mover, dest);
            let flags_verdict: Vec<&str> = f[f.len() - 4].split(',').collect();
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
                && seen["occupy refused"] > 20
                && seen["rest"] > 100,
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

    /// A civ-1 land unit beside a city of civ 2 or 3 with an alliance (the
    /// first native rest).
    fn rest_world() -> (crate::WorldState, Rules, usize, (u16, u16)) {
        let base = crate::boot(&crate::tests_support::synthetic_save(), 1);
        let rules = rules();
        let line = include_str!("../../../docs/evidence/treaty-move-vectors.txt")
            .lines()
            .find(|l| l.starts_with("step land-city") && l.contains("ALLIEDREPAIR"))
            .unwrap();
        let f: Vec<&str> = line.split_whitespace().collect();
        let probe = probe_world(&base, &rules, &f);
        let (mut w, mover, dest) = (probe.w, probe.mover, probe.dest);
        w.ai_state.alive_mask = 0xFF;
        w.diplomacy = [[0; 8]; 8];
        let owner = w.cities[w.city_at(dest.0, dest.1).unwrap()].owner & 0x0F;
        w.diplomacy[1][usize::from(owner)] = 8;
        (w, rules, mover, dest)
    }

    #[test]
    fn a_step_onto_an_allys_city_is_a_rest_through_the_order() {
        use crate::player::{Order, OrderResult};
        let (mut w, rules, mover, to) = rest_world();
        w.units[mover].damage = 3;
        w.units[mover].moves_left = 3;
        w.units[mover].moved = true;
        let from = (w.units[mover].x, w.units[mover].y);
        let out = w.apply_order(&rules, None, 1, Order::Move { unit: mover, to });
        assert!(matches!(out, OrderResult::Rested(_)), "{out:?}");
        let u = &w.units[mover];
        assert_eq!(
            (u.moves_left, u.moved, u.orders),
            (0, false, crate::unit_orders::NONE)
        );
        assert_eq!((u.x, u.y), from, "the unit stays where it was");
    }

    #[test]
    fn only_land_units_rest_in_an_allys_city() {
        let (w, rules, mover, dest) = rest_world();
        assert!(
            w.clone().allied_rest(&rules, mover, dest).is_some(),
            "a land unit rests"
        );
        // A ship (type 30 of the probe's rules) and a fixed-wing aircraft do not.
        for t in [30, 40] {
            let mut w = w.clone();
            w.units[mover].type_id = t;
            assert_eq!(w.allied_rest(&rules, mover, dest), None, "type {t}");
        }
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

    /// The attack's MAKEAGGRESSION runs the treaty-break consequences
    /// between its two treaty clears, as the original's `0x53acd2` does.
    #[test]
    fn a_human_attack_under_peace_runs_the_treaty_break_consequences() {
        use crate::player::{Order, OrderResult};
        let (mut w, rules, mover, to) = stack_world(0x5);
        w.diplomacy[2][1] = 0x5;
        w.human_mask |= 1 << 1;
        w.difficulty = 2;
        w.ai_state.attitudes[0][1] = 50;
        let mut reference = w.clone();
        let base_reputation = w.ai_state.reputation;
        let go = w.apply_order(&rules, None, 1, Order::MoveSure { unit: mover, to });
        assert!(matches!(go, OrderResult::Attacked { .. }), "{go:?}");
        reference.treaty_set(1, 2, 0x200);
        reference.treaty_clear(1, 2, 0x60);
        reference.treaty_break_with_cascade(&rules, 1, 2, -1);
        reference.make_aggression(1, 2);
        assert_ne!(
            w.ai_state.reputation, base_reputation,
            "the break changes the reputation"
        );
        assert_eq!(w.ai_state.reputation, reference.ai_state.reputation);
        assert_eq!(w.ai_state.attitudes, reference.ai_state.attitudes);
        assert_eq!(w.diplomacy[1][2] & 0x2000, 0x2000, "war");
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
