//! ToTPP's attacks per turn (*static*, `0x100023fc`): the section `@ATTACKS` of the rules has a number for each unit type, ten
//! to a line. A type past its end has none, and without the section there is no limit. A section without numbers is not
//! taken for one.
//!
//! An attack is counted before the original looks whether the unit has enough of its move left (`0x10002738`), and a civ's
//! units have theirs anew when its turn begins (`0x100027de`). A scenario's scripts can read and write both.

use tot_kit::Rules;

use super::SCENARIO_ATTACKS;
use crate::WorldState;

/// Whether the rules have the section with numbers.
pub(crate) fn has_table(rules: &Rules) -> bool {
    let first = rules
        .section("ATTACKS")
        .and_then(|s| s.rows.first()?.first());
    first.is_some_and(|cell| cell.trim().parse::<i64>().is_ok())
}

impl WorldState {
    /// How often a type may attack in a turn, if there is a limit.
    pub fn attack_limit(&self, rules: &Rules, kind: usize) -> Option<u8> {
        if self.corrections & SCENARIO_ATTACKS == 0 || !has_table(rules) {
            return None;
        }
        let row = rules.section("ATTACKS")?.rows.get(kind / 10);
        let number = row.and_then(|r| r.get(kind % 10)?.trim().parse::<i64>().ok());
        Some(number.unwrap_or(0) as u8)
    }

    /// How often a unit has attacked in this turn.
    pub fn attacks_made(&self, unit: usize) -> u8 {
        let made = self.scripts.attacks.get(&unit);
        let id = self.units.get(unit).map(|u| u.id);
        made.filter(|m| Some(m.0) == id).map_or(0, |m| m.1)
    }

    pub fn set_attacks_made(&mut self, unit: usize, made: u8) {
        if let Some(u) = self.units.get(unit).filter(|u| u.id != 0) {
            self.scripts.attacks.insert(unit, (u.id, made));
        }
    }

    pub(crate) fn may_attack_again(&self, rules: &Rules, unit: usize) -> bool {
        let limit = self.attack_limit(rules, self.units[unit].type_id.into());
        limit.is_none_or(|limit| self.attacks_made(unit) < limit)
    }

    pub(crate) fn count_attack(&mut self, unit: usize) {
        if self.corrections & SCENARIO_ATTACKS != 0 {
            self.set_attacks_made(unit, self.attacks_made(unit).saturating_add(1));
        }
    }

    /// `civ`'s turn begins.
    pub(crate) fn attacks_anew(&mut self, civ: u8) {
        let units = &self.units;
        let others = |unit: &usize| units.get(*unit).is_some_and(|u| u.owner != civ);
        self.scripts.attacks.retain(|unit, _| others(unit));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::capture::no_schism_tests::{rules, world};
    use crate::player::{Order, OrderResult};

    /// Enemies of civ 2 at (4, 4), beside the army of civ 1 at (6, 4).
    fn field(w: &mut WorldState) {
        let mut enemy = w.units[0].clone();
        (enemy.id, enemy.owner, enemy.x, enemy.type_id, enemy.damage) = (2, 2, 4, 0, 9);
        w.units.push(enemy);
        w.game_flags |= 0x10;
    }

    /// ToTPP's attacks per turn: as many as the table says, none past its end, no limit without it or in older games, and
    /// all anew when the civ's turn begins.
    #[test]
    fn a_unit_has_its_attacks_of_a_turn() {
        let with = |table: Option<&str>| {
            let mut rules = rules();
            if let Some(table) = table {
                let table = tot_kit::parse_rules(&format!("@ATTACKS\n{table}\n"));
                let table = table.section("ATTACKS").unwrap().clone();
                rules.sections.insert("ATTACKS".into(), table);
            }
            rules
        };
        let spent = OrderResult::Rejected("this unit has made all its attacks of this turn");
        // Civ 1 attacks to the left and to the right: how often it may.
        let attacks = |rules: &Rules, bits: u64, kind: u8| {
            let mut w = world(0, false);
            field(&mut w);
            let mut right = w.units[1].clone();
            (right.id, right.x) = (9, 8);
            w.units.push(right);
            w.corrections |= bits;
            (w.units[0].type_id, w.units[0].moves_left) = (kind, 9);
            let mut made = Vec::new();
            for to in [(4, 4), (8, 4)] {
                let order = Order::Move { unit: 0, to };
                let result = w.apply_order(rules, None, 1, order);
                if result != spent {
                    assert!(
                        matches!(result, OrderResult::Attacked { won: true }),
                        "{result:?}"
                    );
                    made.push(to.0);
                }
                w.units[0].moves_left = 9;
            }
            (made.len(), w)
        };
        let kind = world(0, false).units[0].type_id;
        let line = |n: u8| vec![n.to_string(); 10].join(",");
        let lines = |n: u8| [line(n), line(n), line(n), line(n)].join("\n");
        for (table, bits, want) in [
            (Some(lines(0)), SCENARIO_ATTACKS, 0),
            (Some(lines(1)), SCENARIO_ATTACKS, 1),
            (Some(lines(2)), SCENARIO_ATTACKS, 2),
            (Some(lines(1)), 0, 2),
            (None, SCENARIO_ATTACKS, 2),
        ] {
            assert_eq!(
                attacks(&with(table.as_deref()), bits, kind).0,
                want,
                "{table:?}"
            );
        }
        let short = with(Some("3,4 ; and no more"));
        let (_, mut w) = attacks(&with(Some(&lines(1))), SCENARIO_ATTACKS, kind);
        let limits = [0, 1, 2, 40].map(|kind| w.attack_limit(&short, kind));
        assert_eq!(limits, [Some(3), Some(4), Some(0), Some(0)]);
        // A section of that name with sounds is none of this.
        for (table, numbers) in [("Swordfgt.wav, 2", false), (" 2, 1", true)] {
            assert_eq!(has_table(&with(Some(table))), numbers);
        }
        assert_eq!(w.attacks_made(0), 1);
        w.attacks_anew(2);
        assert_eq!(w.attacks_made(0), 1, "another civ's turn");
        w.attacks_anew(1);
        assert_eq!(w.attacks_made(0), 0);
        // Another unit in the same place has made none.
        w.set_attacks_made(0, 5);
        assert_eq!(w.clone().attacks_made(0), 5);
        w.units[0].id = 77;
        assert_eq!(w.attacks_made(0), 0);
    }
}
