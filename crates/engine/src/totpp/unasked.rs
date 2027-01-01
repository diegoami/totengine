//! What ToTPP mends without being asked, in a game that follows a scenario's ToTPP rows ([`super::UNASKED`]).
//!
//! An author who asked it for something played with these too. Native: `tools/totpp_unasked_check.py`, but for the ones
//! ToTEngine has in every game (docs/totpp.md, section 5).
//!
//! * **`TakeTechnology`** (`0x4a23fe`): an advance taken away is no longer counted, so research does not grow dearer
//!   each time an event gives it back.
//! * **`PikemenFlag`** (`0x54171e`): the flag goes by the attacker's movement in the rules, not by what its damage leaves.
//! * **`ModifyReputation`** (`0x4da8d9`): `modifier=` takes a negative number. `betray=` does not.
//! * **`GlobalWarming`** (`0x46f769`): the sea around a square is counted once over its eight neighbours.
//! * **`CityWorkingTiles`** (`0x4c1645`, `0x4c16ba`): two cities on either side of the date line know each other's squares.
//! * **`ShipDisband`** (`0x56c5b7`): with a ship its own cargo goes down, as many as it holds, and nobody else.

use super::UNASKED;
use crate::WorldState;

impl WorldState {
    /// Whether this game has what the library mends unasked.
    pub(crate) fn mended(&self) -> bool {
        self.corrections & UNASKED != 0
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::totpp::tests::add;

    fn part(name: &str) -> impl Iterator<Item = &'static str> + '_ {
        let text = include_str!("../../../../docs/evidence/totpp-unasked-vectors.txt");
        text.lines()
            .filter_map(move |l| l.strip_prefix(name)?.strip_prefix(' '))
    }

    fn numbers(text: &str) -> Vec<i64> {
        text.split(',').map(|v| v.parse().unwrap()).collect()
    }

    /// Battles against the Pikemen flag and terrain passes: with the library's mend, and where that makes a difference
    /// not without it.
    #[test]
    fn native_mended_battles_and_warming() {
        let (mut battles, mut passes) = ([0, 0], [0, 0]);
        for line in part("pikemen") {
            let (differs, case) = line.split_once(' ').unwrap();
            crate::combat::tests::replay_modifiers(case, None, UNASKED, "10").unwrap();
            battles[usize::from(differs == "1")] += 1;
        }
        for line in part("warm") {
            let (differs, case) = line.split_once(' ').unwrap();
            crate::pollution::tests::terrain_pass(case, UNASKED);
            passes[usize::from(differs == "1")] += 1;
        }
        assert_eq!((battles, passes), ([340, 20], [154, 86]));
    }

    /// Whose squares a city may not work, near the date line, without and with the mend.
    #[test]
    fn native_squares_across_the_date_line() {
        let base = crate::boot(&crate::tests_support::synthetic_save(), 1);
        let rules = tot_kit::parse_rules("@COSMIC\n3\n@UNITS\n");
        let mut differ = 0;
        for line in part("tiles") {
            let f: Vec<&str> = line.split(' ').collect();
            let mut w = crate::yields::tests::plains(&base, (10, 20));
            w.game_flags = if f[0] == "1" { 0x8000 } else { 0 };
            w.cities.push(w.cities[0].clone());
            for (slot, at) in [f[1], f[2]].into_iter().enumerate() {
                let (at, c) = (numbers(at), &mut w.cities[slot]);
                (c.x, c.y, c.map_id) = (at[0] as u16, at[1] as u16, 0);
                (c.owner, c.city_id) = (1 + slot as u16, 1 + slot as u32);
            }
            w.cities[1].worked = f[3].parse().unwrap();
            for (corrections, native) in [(0, f[4]), (UNASKED, f[5])] {
                w.corrections = corrections;
                let taken = w.worker_availability(&rules, 0).map(|b| b & 16 != 0);
                let native: Vec<bool> = native.chars().map(|c| c == '1').collect();
                assert_eq!(taken[..], native[..], "{line}");
            }
            differ += usize::from(f[4] != f[5]);
        }
        assert_eq!(differ, 115);
    }

    /// The count of a civ that loses an advance.
    #[test]
    fn native_advances_taken_away() {
        let base = crate::boot(&crate::tests_support::synthetic_save(), 1);
        let rules = crate::native_ai::tests::rules();
        let mut taken = 0;
        for line in part("take") {
            let f: Vec<&str> = line.split(' ').collect();
            let (civ, advance): (usize, usize) = (f[0].parse().unwrap(), f[1].parse().unwrap());
            let count = |field: &str| numbers(field)[0] as u8;
            for (corrections, native) in [(0, f[4]), (UNASKED, f[5])] {
                let mut w = base.clone();
                w.corrections = corrections;
                w.techs[civ] = [0; 32];
                w.techs[civ][advance / 8] = u8::from(f[2] == "1") << (advance % 8);
                w.research[civ].acquired = count(f[3]);
                let mut lost = Vec::new();
                w.take_advance(&[], civ as u8, advance, false, &mut lost);
                assert_eq!(lost.len(), usize::from(f[2] == "1"), "{line}");
                assert_eq!(w.research[civ].acquired, count(native), "{line}");
            }
            taken += usize::from(f[2] == "1");
        }
        assert!(taken > 80 && rules.unit_types() > 0, "{taken}");
    }

    /// What MODIFYREPUTATION adds, from the text of the event on.
    #[test]
    fn native_reputations_modified() {
        let rules = crate::native_ai::tests::rules();
        for line in part("reputation") {
            let f: Vec<&str> = line.split(' ').collect();
            let whom = if f[0].starts_with("modifier") {
                "whom=Two\n"
            } else {
                ""
            };
            let text = format!(
                "@IF\nTURN\nturn=5\n@THEN\nMODIFYREPUTATION\nwho=One\n{whom}{}\n@ENDIF\n",
                f[0]
            );
            for (corrections, native) in [(0, f[1]), (UNASKED, f[2])] {
                let mut w = crate::boot(&crate::tests_support::synthetic_save(), 1);
                w.corrections = corrections;
                w.turn = 4;
                w.ai_state.alive_mask = 0xff;
                for (id, name) in [(1, "One"), (2, "Two")] {
                    w.civs.iter_mut().find(|c| c.id == id).unwrap().plural = name.into();
                }
                (w.ai_state.attitudes[1][2], w.ai_state.reputation[1]) = (0, 0);
                let mut events =
                    crate::events::EventEngine::new(tot_kit::parse_events(&text).unwrap());
                w.run_turn(&rules, Some(&mut events));
                let got = if whom.is_empty() {
                    w.ai_state.reputation[1]
                } else {
                    w.ai_state.attitudes[1][2]
                };
                // Our reader of events takes a plus sign, in every game; no scenario we know writes one.
                let native = if f[0] == "modifier=+5" { "5" } else { native };
                assert_eq!(got.to_string(), native.replace('-', "0"), "{line}");
            }
        }
    }

    /// Who goes down with a ship: its cargo.
    #[test]
    fn native_cargo_of_a_disbanded_ship() {
        let base = crate::boot(&crate::tests_support::synthetic_save(), 1);
        let (rules, mut spared) = (crate::losses::tests::rules(2), 0);
        for line in part("ship") {
            let (before, after) = line.split_once(" -> ").unwrap();
            let f: Vec<&str> = before.split(' ').collect();
            let mut w = base.clone();
            w.cities.clear();
            w.human_mask = 1 << 1;
            w.map = crate::losses::tests::ground(vec![10; 200], vec![1; 200], vec![1; 200]);
            let mut unit = w.units[0].clone();
            (unit.id, unit.owner, unit.x, unit.y) = (0, 1, 4, 4);
            w.units = vec![unit; 16].into();
            for (pos, r) in f[1..].iter().enumerate() {
                let r = numbers(r);
                let u = &mut w.units[r[0] as usize];
                (u.id, u.type_id, u.orders) = (100 + r[0] as u32, r[1] as u8, r[2] as u8);
                (u.stack_pos, u.carrier) = (pos as u16, u16::try_from(r[3]).ok());
            }
            w.corrections = crate::losses::SHIP_TAKES_ALL | UNASKED;
            let slot = f[0].parse().unwrap();
            w.disband_unit(&rules, 1, slot).unwrap();
            let left: Vec<String> = (0..16)
                .filter(|&i| w.units[i].id != 0)
                .map(|i| i.to_string())
                .collect();
            let left = if left.is_empty() {
                "-".into()
            } else {
                left.join(",")
            };
            assert_eq!(left, after, "{line}");
            spared += usize::from(after != "-");
        }
        assert!(spared > 40, "{spared}");
    }

    /// They come with the scenario's own rows, and not without.
    #[test]
    fn asked_for_with_the_rows() {
        for (row, asked) in [
            ("NoStackKills, 1", true),
            ("NoStackKills, 0", false),
            ("", false),
        ] {
            let mut rules = crate::native_ai::tests::rules();
            add(&mut rules, row);
            let useful = crate::totpp::useful_corrections(&rules);
            assert_eq!(useful & UNASKED != 0, asked, "{row}");
        }
    }
}
