//! The original's Automate Settler command and the order-clearing helper
//! (#560), from the unpatched `civ2.bak` routines executed headlessly by
//! `tools/automate_check.py` (`docs/evidence/automate*`, evidence README
//! §Automate Settler).
//!
//! *Automation is bit `0x8000` of the unit record's word `+6`* ([`AUTOMATED`],
//! [`crate::Unit::automated`]). The command `0x549c81` (the key handler `0x40f1c4`
//! and the menu `0x4bd377` call it) sets it for the active unit when the unit
//! type's role byte (`0x5f4712`) is 5, Settlers, and does nothing for any other
//! role; [`WorldState::automate_unit`] is that. The helper `0x56d0eb(slot)` writes
//! orders `0xff` and clears the bit, for a slot of 0 or more
//! ([`WorldState::stop_automation`]).
//!
//! What the bit *does* is the person's unit loop `0x473127`: it tests it
//! (`test ah,0x80`) and runs the unit AI dispatcher `0x51b2bf` for the unit
//! ([`crate::native_ai`], `automated`). [`WorldState::automate_order`] is the
//! command of a game: the unit works at once with the movement it has, and from
//! then on at each start of its owner's turn, until it is stopped: by any order
//! to it (the original's Activate Unit `0x549139` clears the bit, static), by
//! the box "Continue moving unit?", or by the step finder giving up.

use crate::WorldState;
use tot_kit::Rules;

/// Bit `0x8000` of the unit record's word `+6`.
pub const AUTOMATED: u16 = 0x8000;
/// The role byte of the Settlers types (`0x5f4712`).
pub const SETTLERS_ROLE: u8 = 5;

impl WorldState {
    /// `0x549c81`: automate the unit when it is a Settlers-role unit. Answers
    /// whether the mark was set (it was already set counts as set).
    pub fn automate_unit(&mut self, rules: &Rules, unit: usize) -> bool {
        let Some(u) = self.units.get_mut(unit).filter(|u| u.id != 0) else {
            return false;
        };
        if rules.unit_role(usize::from(u.type_id)) != Some(SETTLERS_ROLE) {
            return false;
        }
        u.automated = true;
        true
    }

    /// Why a person's unit cannot be automated.
    pub(crate) fn automate_problem(
        &self,
        rules: &Rules,
        civ: u8,
        unit: usize,
    ) -> Result<(), &'static str> {
        if !self.is_human(civ) {
            return Err("only a person automates units");
        }
        let u = self.units.get(unit).filter(|u| u.id != 0 && u.owner == civ);
        let u = u.ok_or("not your unit")?;
        if rules.unit_role(usize::from(u.type_id)) != Some(SETTLERS_ROLE) {
            return Err("only Settlers and Engineers can be automated");
        }
        if !self.counts_as_original(rules) {
            return Err("automation needs Rules with a road multiplier of 3");
        }
        Ok(())
    }

    /// The person's order Automate Settler ([`crate::player::Order::Automate`]). An automated unit
    /// that has not worked in this game yet, as in a loaded save, starts with it too.
    pub(crate) fn automate_order(
        &mut self,
        rules: &Rules,
        civ: u8,
        unit: usize,
    ) -> Result<(), &'static str> {
        self.automate_problem(rules, civ, unit)?;
        self.let_automation_work(civ);
        self.begin_automation(rules, civ, true);
        self.automate_unit(rules, unit);
        self.let_unit_work(rules, civ, unit, false, None);
        Ok(())
    }

    /// `0x56d0eb`: clear the unit's orders and its automation.
    pub fn stop_automation(&mut self, unit: usize) {
        if let Some(u) = self.units.get_mut(unit) {
            u.orders = crate::unit_orders::NONE;
            u.automated = false;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `tools/automate_check.py`: 1,500 native contexts of the command and the helper.
    #[test]
    fn native_automate_vectors() {
        let base = crate::boot(&crate::tests_support::synthetic_save(), 1);
        let (mut sets, mut clears) = (0, 0);
        for line in include_str!("../../../docs/evidence/automate-vectors.txt")
            .lines()
            .filter(|l| !l.starts_with('#') && !l.is_empty())
        {
            let f: Vec<&str> = line.split_whitespace().collect();
            let num = |s: &str| -> i64 {
                s.strip_prefix("0x").map_or_else(
                    || s.parse().unwrap(),
                    |h| i64::from_str_radix(h, 16).unwrap(),
                )
            };
            let role = num(f[0]) as u8;
            let (flags, orders) = (num(f[1]) as u16, num(f[2]) as u8);
            let (cmd, target) = (f[4].split_once(',').unwrap(), num(f[5]));
            let (after_flags, after_orders) = (num(cmd.0) as u16, num(cmd.1) as u8);
            let clear = f[7].split_once(',').unwrap();
            let rules = tot_kit::parse_rules(&format!(
                "@COSMIC\n3\n\n@UNITS\nU,nil,0,1,0,1,1,1,1,1,0,{role},nil,000000000000000\n"
            ));
            let mut w = base.clone();
            let mut unit = w.units[0].clone();
            (unit.id, unit.type_id, unit.orders) = (9, 0, orders);
            unit.automated = flags & AUTOMATED != 0;
            w.units = vec![unit].into();
            let set = w.automate_unit(&rules, 0);
            // Only the automation bit and the orders are modelled of the flag word.
            assert_eq!(w.units[0].automated, after_flags & AUTOMATED != 0, "{line}");
            assert_eq!(
                i64::from(w.units[0].orders),
                i64::from(after_orders),
                "{line}"
            );
            assert_eq!(set, role == SETTLERS_ROLE, "{line}");
            sets += usize::from(set && flags & AUTOMATED == 0);
            // The probe's slot is this test's unit 0; a negative slot touches nothing.
            w.stop_automation(if target >= 0 { 0 } else { usize::MAX });
            let (c_flags, c_orders) = (num(clear.0) as u16, num(clear.1) as u8);
            assert_eq!(w.units[0].automated, c_flags & AUTOMATED != 0, "{line}");
            assert_eq!(w.units[0].orders, c_orders, "{line}");
            clears += usize::from(
                target >= 0 && c_flags & AUTOMATED == 0 && after_flags & AUTOMATED != 0,
            );
        }
        assert!(sets > 150 && clears > 400, "{sets} {clears}");
    }
}
