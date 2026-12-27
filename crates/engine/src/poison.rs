//! Poison Water Supply (#566): the Diplomat family's fifth mission, ported from the handler
//! `0x4a7053` of the mission routine `0x4a53ab`, ending in the Spy escape `0x4a46c6`
//! ([`crate::steal`]).
//!
//! Native-verified (`tools/poison_check.py`, `docs/evidence/poison-vectors.txt`, evidence
//! §Poison Water Supply, 2,000 contexts of the whole routine from its first instruction). The
//! handler:
//!
//! 1. **Question** (`0x4a4c7f`): a human civ under a treaty bit `0xe` is asked INCIDENT; anything
//!    but yes ends the mission before any draw.
//! 2. **The effect**: the city's size byte (`+0x0b`, read signed) is decremented when above 1;
//!    otherwise (a city of size 1, reachable only through the computer's choice, since the menu
//!    offers the mission above size 1) its food box (`+0x1c`) is emptied. There is no defender
//!    roll and no human gate.
//! 3. **The thief's view**: `0x42fa90(city, thief)` marks the city known to the thief civ (its
//!    bit of `+0x0e`) and copies the new size to that civ's remembered size.
//! 4. **The escape** `0x4a46c6(unit, mode, victim)` with `mode = abs(rand()) & 1`: one draw
//!    before the escape's own; mode 1 differs from 0 in the survival roll
//!    ([`crate::steal::escape_survives`]).
//!
//! Not ported: the incident `0x4a411a` after a lost thief (reported in [`Outcome::incident`]),
//! the messages and the owner's notices (`0x4f0910`, `0x45a4b0`). A human's order carries one
//! `sure` flag for the INCIDENT question.

use tot_kit::Rules;

use crate::diplomat::{Answers, Detail, Outcome, POISON_WATER};
use crate::steal::INCIDENT_BITS;
use crate::WorldState;

impl WorldState {
    /// The handler `0x4a7053`, with the CRT `rand()` supplied: see the module comment.
    pub(crate) fn poison_water(
        &mut self,
        rules: &Rules,
        unit: usize,
        city: usize,
        answers: Answers,
        rand: &mut dyn FnMut() -> u32,
    ) -> Result<Outcome, &'static str> {
        let civ = self.units[unit].owner;
        let owner = (self.cities[city].owner & 0x0f) as u8;
        let treaty = self.diplomacy[usize::from(civ & 7)][usize::from(owner & 7)];
        let done = |detail: Detail, used_up: bool, incident: Option<u8>| Outcome {
            mission: POISON_WATER,
            used_up,
            owner_told: false,
            detail,
            incident,
        };
        if self.is_human(civ) && treaty & INCIDENT_BITS != 0 && !answers.incident {
            return Ok(done(Detail::Declined, false, None));
        }
        let c = &mut self.cities[city];
        // `cmp eax, 1; jle` on the sign-extended size byte.
        if (c.size as u8 as i8) > 1 {
            c.size = u16::from((c.size as u8).wrapping_sub(1));
        } else {
            c.food_box = 0;
        }
        // 0x42fa90(city, thief).
        c.known_to |= 1u8.wrapping_shl(u32::from(civ));
        c.known_sizes[usize::from(civ & 7)] = c.size as u8;
        let mode = (rand() & 1) as i32;
        let escape = self.spy_escape(rules, unit, mode, owner, rand);
        Ok(done(
            Detail::Poisoned {
                escaped: !escape.lost,
            },
            escape.lost,
            escape.incident,
        ))
    }
}

#[cfg(test)]
mod tests {
    use crate::steal::tests::{hex, list, num, rules_of, world_of};

    use super::*;

    /// The probe's 2,000 contexts of the whole mission routine (`tools/poison_check.py`): the
    /// question, the size or food box, the thief's view of the city, the mode draw and the
    /// escape, with the recorded `rand()` draws.
    #[test]
    fn native_poison_water_vectors() {
        let text = include_str!("../../../docs/evidence/poison-vectors.txt");
        let mut worlds = std::collections::HashMap::new();
        for line in text.lines().filter(|l| l.starts_with("# world ")) {
            let f: Vec<&str> = line.split(' ').collect();
            worlds.insert(
                num(f[2]) as usize,
                (
                    f[3].chars().map(|c| c == '1').collect::<Vec<_>>(),
                    f[4].split(',').map(num).collect::<Vec<_>>(),
                    f[5].split(',').map(str::to_string).collect::<Vec<_>>(),
                ),
            );
        }
        let (mut ran, mut shrunk, mut cleared, mut declined) = (0, 0, 0, 0);
        let (mut escaped, mut lost) = (0, 0);
        for line in text.lines().filter(|l| !l.starts_with('#')) {
            let (input, output) = line.split_once(" -> ").unwrap();
            let f: Vec<&str> = input.split(' ').collect();
            let o: Vec<&str> = output.split(' ').collect();
            let (civ, owner) = (num(f[0]) as u8, num(f[1]) as u8);
            let human = num(f[2]) as u8;
            let exempt: Vec<i64> = f[18].split('+').map(num).collect();
            let rules = rules_of(&worlds[&(num(f[19]) as usize)], &exempt);
            let draws: Vec<u32> = f[31].split('+').map(|d| d.parse().unwrap()).collect();
            let items = list(o[0], num);
            let dispatched = list(o[1], num);
            let mut feed = draws.iter().copied().cycle();
            let mut used = 0;
            let mut rand = || {
                used += 1;
                feed.next().unwrap()
            };
            let treaty = hex(f[7]);
            let at_screen = human & (1 << civ) != 0 && num(f[3]) == i64::from(civ);
            let flags = hex(f[23]);
            let first = if at_screen {
                if !items.contains(&num(f[32])) {
                    assert!(dispatched.is_empty(), "{line}");
                    continue;
                }
                num(f[32]) as u8
            } else {
                crate::diplomat::computer_choice(
                    &crate::diplomat::ChoiceInputs {
                        spy: num(f[4]) == i64::from(crate::diplomat::SPY_TYPE),
                        treaty: treaty | 1,
                        difficulty: num(f[11]) as u8,
                        owner_word: num(f[13]) as i16,
                        owner_government: num(f[14]) as u8,
                        stolen: flags & crate::diplomat::CITY_STOLEN != 0,
                    },
                    &mut rand,
                )
            };
            assert_eq!(i64::from(first), dispatched[0], "{line}");
            if dispatched.last() != Some(&i64::from(POISON_WATER)) {
                continue;
            }
            let mut w = world_of(&f, line);
            // The poison inputs: size byte, food box, knowledge mask and remembered sizes.
            let known = f[39];
            let byte = |i: usize| u8::from_str_radix(&known[2 * i..2 * i + 2], 16).unwrap();
            w.cities[0].size = num(f[37]) as u16;
            w.cities[0].food_box = num(f[38]) as u16;
            w.cities[0].known_to = byte(0);
            w.cities[0].known_sizes = std::array::from_fn(|i| byte(i + 1));
            let (size, food) = (w.cities[0].size, w.cities[0].food_box);
            let answers = Answers {
                run_incident: false,
                incident: f[33] == "1",
                hard: f[34] == "1",
                specific: num(f[35]) as i32,
                incite: 1,
                nuke: true,
                pick: -1,
            };
            w.treaty_set(civ, owner, 1);
            let result = w.run_mission(&rules, 0, 0, first, answers, &mut rand);
            ran += 1;
            let calls = o[11];
            let after = o[14];
            let out = result.expect(line);
            assert_eq!(used, num(o[3]), "draws {line}");
            assert_eq!(w.units[0].id == 0, calls.contains("delete:0"), "{line}");
            assert_eq!(out.used_up, calls.contains("delete:0"), "{line}");
            assert_eq!(i64::from(w.cities[0].size), num(o[12]), "{line}");
            assert_eq!(i64::from(w.cities[0].food_box), num(o[13]), "{line}");
            let after_byte = |i: usize| u8::from_str_radix(&after[2 * i..2 * i + 2], 16).unwrap();
            assert_eq!(w.cities[0].known_to, after_byte(0), "{line}");
            for i in 0..8 {
                assert_eq!(w.cities[0].known_sizes[i], after_byte(i + 1), "{line}");
            }
            assert_eq!(w.cities[0].flags, hex(o[10]), "{line}");
            let incident = calls
                .split('+')
                .find(|c| c.starts_with("incident:"))
                .map(|c| num(c.rsplit(':').next().unwrap()) as u8);
            assert_eq!(out.incident, incident, "{line}");
            match out.detail {
                Detail::Poisoned { escaped: e } => {
                    if w.cities[0].size != size {
                        shrunk += 1;
                    } else if w.cities[0].food_box != food {
                        cleared += 1;
                    }
                    if e {
                        escaped += 1;
                    } else {
                        lost += 1;
                    }
                }
                Detail::Declined => declined += 1,
                other => panic!("{other:?} {line}"),
            }
            if let Some(unit) = w.units.first().filter(|u| u.id != 0) {
                assert_eq!(
                    (i64::from(unit.x), i64::from(unit.y)),
                    (num(o[7]), num(o[8])),
                    "{line}"
                );
                assert_eq!(unit.veteran, hex(o[9]) & 0x2000 != 0, "{line}");
            }
        }
        assert!(
            ran > 450 && shrunk > 250 && cleared > 20 && declined > 20,
            "{ran} {shrunk} {cleared} {declined}"
        );
        assert!(escaped > 100 && lost > 100, "{escaped} {lost}");
    }
}
