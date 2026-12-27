//! Industrial Sabotage (#566): the Diplomat family's fourth mission, ported from the handler
//! `0x4a67b2` of the mission routine `0x4a53ab`, ending in the Spy escape `0x4a46c6`
//! ([`crate::steal`]).
//!
//! Native-verified (`tools/sabotage_check.py`, `docs/evidence/sabotage-vectors.txt`, evidence
//! §Industrial Sabotage, 2,000 contexts of the whole routine from its first instruction). The
//! handler:
//!
//! 1. **Question** (`0x4a4c7f`): a human civ under a treaty bit `0xe` is asked INCIDENT; anything
//!    but yes ends the mission before any draw.
//! 2. **Target**: `start = rand() % 40`, then `idx = (i + start) % 40` for `i` in 0..40, taking
//!    the first improvement the city has (`0x43002e`), skipping 0, 1 and 17; ids from 36 up
//!    are never present. None leaves the target 0: the city's production.
//! 3. **A human Spy with a target above 0** is asked `0x41f290`: negative ends the mission,
//!    1 opens the improvement list ([`WorldState::sabotage_list`]), 0 goes on at random.
//! 4. **Production instead**: with a shield box above 0, `n = 2`, +1 for a Spy, +1 for a
//!    veteran, and `rand() % n == 0` turns the target into the production (one draw, even
//!    when the target was already 0).
//! 5. **The effect**: target 0 empties the shield box (`+0x1e`); otherwise the improvement is
//!    removed (`0x4300af`). There is no defender roll here, unlike Steal Technology.
//!    Only when the thief's or the victim's civ is a human's (`0x4a6cc8`): between computer civs
//!    nothing is damaged (a native quirk) and the escape alone follows.
//! 6. **The escape** `0x4a46c6(unit, 0, victim)`: one move, a non-Spy is used up, a Spy may
//!    reach its nearest own city and becomes a veteran ([`WorldState::spy_escape`]).
//!
//! The improvement list `0x4a69b4` (`tools/sabotage_list_check.py`, evidence §Sabotage improvement
//! list) is [`WorldState::sabotage_from_list`]. Not ported: the messages and the owner's notices.
//! A human's order carries one `sure` flag for the INCIDENT question (and the list's danger box);
//! the clients answer 0 (random) to the Spy's question unless the list applies.

use tot_kit::Rules;

use crate::diplomat::{Answers, Detail, Outcome, INDUSTRIAL_SABOTAGE, SPY_TYPE};
use crate::steal::INCIDENT_BITS;
use crate::WorldState;

/// The number of improvement ids the target search walks (`0x28`).
const TARGETS: usize = 40;
/// Ids the search never takes: the Palace, and 1 and 17 (`0x4a68ca`..`0x4a68e3`).
const SKIPPED: [usize; 3] = [0, 1, 17];
/// [`Detail::Sabotaged::target`] when the damage was not done (no human civ involved).
pub const NO_DAMAGE: usize = 0xff;

/// The random target (`0x4a6868`..`0x4a6915`): the first improvement `has` reports, from a
/// start in `0..40`; 0 when the city has none.
pub fn pick_target(start: u32, has: impl Fn(usize) -> bool) -> usize {
    (0..TARGETS)
        .map(|i| (i + start as usize) % TARGETS)
        .find(|idx| !SKIPPED.contains(idx) && has(*idx))
        .unwrap_or(0)
}

/// The count `n` of the production roll (`0x4a6c59`..`0x4a6c8a`).
pub fn production_modulus(spy: bool, veteran: bool) -> u32 {
    2 + u32::from(spy) + u32::from(veteran)
}

impl WorldState {
    /// Whether Industrial Sabotage asks the human Spy the improvement question: the city has an
    /// improvement the random search can take (any of ids 2..35 but 17).
    pub fn sabotage_list_applies(&self, civ: u8, unit: usize, city: usize) -> bool {
        let c = &self.cities[city];
        self.is_human(civ)
            && self.units[unit].type_id == SPY_TYPE
            && (2..36).any(|id| id != 17 && c.has_building(id))
    }

    /// The rows the human Spy's improvement list `0x4a69b4` offers at `city`: the improvements it
    /// has among ids 2..35 in order, then the production (0).
    pub fn sabotage_list(&self, city: usize) -> Vec<usize> {
        let c = &self.cities[city];
        (2..36)
            .filter(|&id| c.has_building(id))
            .chain(std::iter::once(0))
            .collect()
    }

    /// The pick of the improvement list and what follows it (`0x4a6acb`..`0x4a6c25`): the id
    /// 0x11 only shows a notice; improvement 1 or a pick of 8 asks a yes/no box (`answers.hard`);
    /// the escape pre-check runs once, again for improvement 1 and again for a pick of 8; the pick
    /// is the target and no production roll follows.
    fn sabotage_from_list(
        &mut self,
        rules: &Rules,
        unit: usize,
        city: usize,
        answers: Answers,
        rand: &mut dyn FnMut() -> u32,
    ) -> Result<Outcome, &'static str> {
        let owner = (self.cities[city].owner & 0x0f) as u8;
        let done = |detail: Detail, used_up: bool, incident: Option<u8>| Outcome {
            mission: INDUSTRIAL_SABOTAGE,
            used_up,
            owner_told: false,
            detail,
            incident,
        };
        let list = self.sabotage_list(city);
        let pick = usize::try_from(answers.pick).map_err(|_| "pick an improvement")?;
        if !list.contains(&pick) {
            return Err("that improvement is not offered");
        }
        if pick == 0x11 {
            return Ok(done(Detail::Declined, false, None));
        }
        let barracks = self.cities[city].has_building(1);
        if (barracks || pick == 8) && !answers.hard {
            return Ok(done(Detail::Declined, false, None));
        }
        let checks = 1 + usize::from(barracks) + usize::from(pick == 8);
        for _ in 0..checks {
            if self.spy_escape(rules, unit, -1, owner, rand).lost {
                return Ok(done(Detail::Caught, true, None));
            }
        }
        Ok(self.sabotage_effect(rules, unit, city, pick, 1, rand))
    }

    /// The effect and the escape (`0x4a6cc8`..): see the module comment, items 5 and 6. The escape's
    /// `mode` is `[ebp-0x88]`: 1 after the improvement list, else 0.
    fn sabotage_effect(
        &mut self,
        rules: &Rules,
        unit: usize,
        city: usize,
        mut target: usize,
        mode: i32,
        rand: &mut dyn FnMut() -> u32,
    ) -> Outcome {
        let civ = self.units[unit].owner;
        let owner = (self.cities[city].owner & 0x0f) as u8;
        let human = self.is_human(civ);
        let done = |detail: Detail, used_up: bool, incident: Option<u8>| Outcome {
            mission: INDUSTRIAL_SABOTAGE,
            used_up,
            owner_told: false,
            detail,
            incident,
        };
        // 0x4a6cc8: the damage is only done when the thief's or the victim's civ is a
        // human's; a computer civ's sabotage of a computer civ's city does nothing but the
        // escape (a native quirk).
        if human || self.is_human(owner) {
            let c = &mut self.cities[city];
            if target == 0 {
                c.shield_box = 0;
            } else {
                c.buildings[target >> 3] &= !(1 << (target & 7));
            }
        } else {
            target = NO_DAMAGE;
        }
        let escape = self.spy_escape(rules, unit, mode, owner, rand);
        done(
            Detail::Sabotaged {
                target: target as u8,
                escaped: !escape.lost,
            },
            escape.lost,
            escape.incident,
        )
    }

    /// The handler `0x4a67b2`, with the CRT `rand()` supplied: see the module comment.
    pub(crate) fn industrial_sabotage(
        &mut self,
        rules: &Rules,
        unit: usize,
        city: usize,
        answers: Answers,
        rand: &mut dyn FnMut() -> u32,
    ) -> Result<Outcome, &'static str> {
        let civ = self.units[unit].owner;
        let owner = (self.cities[city].owner & 0x0f) as u8;
        let human = self.is_human(civ);
        let treaty = self.diplomacy[usize::from(civ & 7)][usize::from(owner & 7)];
        let spy = self.units[unit].type_id == SPY_TYPE;
        let done = |detail: Detail, used_up: bool, incident: Option<u8>| Outcome {
            mission: INDUSTRIAL_SABOTAGE,
            used_up,
            owner_told: false,
            detail,
            incident,
        };
        if human && treaty & INCIDENT_BITS != 0 && !answers.incident {
            return Ok(done(Detail::Declined, false, None));
        }
        let start = rand() % TARGETS as u32;
        let c = &self.cities[city];
        let mut target = pick_target(start, |idx| idx < 36 && c.has_building(idx));
        if human && spy && target > 0 {
            if answers.specific < 0 {
                return Ok(done(Detail::Declined, false, None));
            }
            if answers.specific == 1 {
                return self.sabotage_from_list(rules, unit, city, answers, rand);
            }
        }
        if self.cities[city].shield_box != 0
            && rand().is_multiple_of(production_modulus(spy, self.units[unit].veteran))
        {
            target = 0;
        }
        Ok(self.sabotage_effect(rules, unit, city, target, 0, rand))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::steal::tests::{hex, list, num, rules_of, world_of};

    #[test]
    fn target_search_and_production_roll() {
        let all = |_: usize| true;
        // Ids 0, 1 and 17 are skipped, whatever the start.
        assert_eq!(pick_target(0, all), 2);
        assert_eq!(pick_target(17, all), 18);
        assert_eq!(pick_target(39, all), 39);
        assert_eq!(pick_target(1, |i| i == 1 || i == 0), 0);
        assert_eq!(pick_target(5, |i| i == 3), 3, "the search wraps");
        assert_eq!(pick_target(5, |_| false), 0);
        assert_eq!(production_modulus(false, false), 2);
        assert_eq!(production_modulus(true, true), 4);
    }

    /// The search's last step: with the only improvement just before the start, it is found on
    /// the fortieth look (the recorded contexts never hold that case; the mutation list's
    /// `walk-39`).
    #[test]
    fn native_industrial_sabotage_vectors_walk_wraps() {
        assert_eq!(pick_target(5, |i| i == 4), 4);
        assert_eq!(pick_target(0, |i| i == 39), 39);
        assert_eq!(pick_target(2, |i| i == 1 || i == 0), 0);
    }

    /// The probe's 2,000 contexts of the whole mission routine
    /// (`tools/sabotage_check.py`): the question, the target search, the human Spy's choice,
    /// the production roll, the effect and the escape, with the recorded `rand()` draws.
    #[test]
    fn native_industrial_sabotage_vectors() {
        let text = include_str!("../../../docs/evidence/sabotage-vectors.txt");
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
        let (mut ran, mut stopped_cases, mut improvements, mut production) = (0, 0, 0, 0);
        let (mut declined, mut escaped, mut lost) = (0, 0, 0);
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
                        spy: num(f[4]) == i64::from(SPY_TYPE),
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
            if dispatched.last() != Some(&i64::from(INDUSTRIAL_SABOTAGE)) {
                continue;
            }
            let mut w = world_of(&f, line);
            // The sabotage inputs: the improvements and the shield box.
            let bytes = f[37];
            let before: [u8; 5] =
                std::array::from_fn(|i| u8::from_str_radix(&bytes[2 * i..2 * i + 2], 16).unwrap());
            w.cities[0].buildings = before;
            w.cities[0].shield_box = num(f[38]) as u16;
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
            let after: [u8; 5] = {
                let h = o[12];
                std::array::from_fn(|i| u8::from_str_radix(&h[2 * i..2 * i + 2], 16).unwrap())
            };
            if o[2] != "-" {
                // Stopped: the human Spy's list, or a mission not ported.
                let err = result.expect_err(line);
                assert_eq!(
                    err.contains("improvement"),
                    o[2] == "4876724",
                    "{line}: {err}"
                );
                assert_eq!(used, num(o[3]), "draws {line}");
                stopped_cases += 1;
                continue;
            }
            let out = result.expect(line);
            assert_eq!(used, num(o[3]), "draws {line}");
            assert_eq!(w.units[0].id == 0, calls.contains("delete:0"), "{line}");
            assert_eq!(out.used_up, calls.contains("delete:0"), "{line}");
            assert_eq!(w.cities[0].buildings, after, "{line}");
            assert_eq!(i64::from(w.cities[0].shield_box), num(o[13]), "{line}");
            assert_eq!(w.cities[0].flags, hex(o[10]), "{line}");
            let incident = calls
                .split('+')
                .find(|c| c.starts_with("incident:"))
                .map(|c| num(c.rsplit(':').next().unwrap()) as u8);
            assert_eq!(out.incident, incident, "{line}");
            match out.detail {
                Detail::Sabotaged { target, escaped: e } => {
                    if usize::from(target) == NO_DAMAGE {
                        assert_eq!(
                            (w.cities[0].buildings, w.cities[0].shield_box),
                            (before, num(f[38]) as u16),
                            "{line}"
                        );
                    } else if target == 0 {
                        assert_eq!(w.cities[0].shield_box, 0, "{line}");
                        production += 1;
                    } else {
                        let (byte, bit) = (usize::from(target) / 8, 1 << (target % 8));
                        assert!(before[byte] & bit != 0 && after[byte] & bit == 0, "{line}");
                        improvements += 1;
                    }
                    if e {
                        escaped += 1;
                    } else {
                        lost += 1;
                    }
                }
                Detail::Declined => declined += 1,
                other => assert_eq!(other, Detail::None, "{line}"),
            }
            if let Some(unit) = w.units.first().filter(|u| u.id != 0) {
                if calls.contains("exhaust:0") {
                    assert_eq!(unit.moves_left, 0, "{line}");
                }
                assert_eq!(
                    (i64::from(unit.x), i64::from(unit.y)),
                    (num(o[7]), num(o[8])),
                    "{line}"
                );
                assert_eq!(unit.veteran, hex(o[9]) & 0x2000 != 0, "{line}");
            }
        }
        assert!(
            ran > 900 && stopped_cases > 30 && improvements > 250 && production > 100,
            "{ran} {stopped_cases} {improvements} {production}"
        );
        assert!(
            declined > 30 && escaped > 100 && lost > 100,
            "{declined} {escaped} {lost}"
        );
    }

    /// The probe's 2,000 contexts of the human Spy's improvement list
    /// (`tools/sabotage_list_check.py`): the rows offered, the notice for the id 0x11, the yes/no
    /// box, the escape pre-checks and the effect with the picked target.
    #[test]
    fn native_sabotage_list_vectors() {
        let text = include_str!("../../../docs/evidence/sabotage-list-vectors.txt");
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
        let (mut listed, mut improvements, mut production, mut caught, mut declined) =
            (0, 0, 0, 0, 0);
        let mut refused = 0;
        for line in text.lines().filter(|l| !l.starts_with('#')) {
            let (input, output) = line.split_once(" -> ").unwrap();
            let f: Vec<&str> = input.split(' ').collect();
            let o: Vec<&str> = output.split(' ').collect();
            if o[14] != "1" {
                continue;
            }
            let (civ, owner) = (num(f[0]) as u8, num(f[1]) as u8);
            let offered: Vec<usize> = o[15].split('+').map(|t| t.parse().unwrap()).collect();
            let exempt: Vec<i64> = f[18].split('+').map(num).collect();
            let rules = rules_of(&worlds[&(num(f[19]) as usize)], &exempt);
            let mut w = world_of(&f, line);
            let before: [u8; 5] =
                std::array::from_fn(|i| u8::from_str_radix(&f[37][2 * i..2 * i + 2], 16).unwrap());
            w.cities[0].buildings = before;
            w.cities[0].shield_box = num(f[38]) as u16;
            assert_eq!(w.sabotage_list(0), offered, "{line}");
            let pick = offered[num(f[39]) as usize % offered.len()] as i32;
            let draws: Vec<u32> = f[31].split('+').map(|d| d.parse().unwrap()).collect();
            let mut feed = draws.iter().copied().cycle();
            let mut used = 0;
            let mut rand = || {
                used += 1;
                feed.next().unwrap()
            };
            let answers = Answers {
                run_incident: false,
                incident: f[33] == "1",
                hard: f[40] == "1",
                specific: 1,
                incite: 1,
                nuke: true,
                pick,
            };
            w.treaty_set(civ, owner, 1);
            // An improvement the list does not offer is refused.
            if let Some(bad) = (0..40).find(|t| !offered.contains(t)) {
                let mut other = w.clone();
                let mut again = draws.iter().copied().cycle();
                let bad_answers = Answers {
                    pick: bad as i32,
                    ..answers
                };
                if let Err(why) =
                    other.run_mission(&rules, 0, 0, INDUSTRIAL_SABOTAGE, bad_answers, &mut || {
                        again.next().unwrap()
                    })
                {
                    assert_eq!(why, "that improvement is not offered", "{line}");
                    refused += 1;
                }
            }
            let out = w
                .run_mission(&rules, 0, 0, INDUSTRIAL_SABOTAGE, answers, &mut rand)
                .expect(line);
            assert_eq!(used, num(o[3]), "draws {line}");
            let calls = o[11];
            let after: [u8; 5] =
                std::array::from_fn(|i| u8::from_str_radix(&o[12][2 * i..2 * i + 2], 16).unwrap());
            assert_eq!(w.cities[0].buildings, after, "{line}");
            assert_eq!(i64::from(w.cities[0].shield_box), num(o[13]), "{line}");
            assert_eq!(out.used_up, calls.contains("delete:0"), "{line}");
            let incident = calls
                .split('+')
                .find(|c| c.starts_with("incident:"))
                .map(|c| num(c.rsplit(':').next().unwrap()) as u8);
            assert_eq!(out.incident, incident, "{line}");
            match out.detail {
                Detail::Sabotaged { target, .. } if usize::from(target) != NO_DAMAGE => {
                    assert_eq!(i32::from(target), pick, "{line}");
                    if target == 0 {
                        production += 1;
                    } else {
                        improvements += 1;
                    }
                }
                Detail::Sabotaged { .. } => {}
                Detail::Caught => caught += 1,
                Detail::Declined => declined += 1,
                other => panic!("{other:?}: {line}"),
            }
            if let Some(unit) = w.units.first().filter(|u| u.id != 0) {
                assert_eq!(
                    (i64::from(unit.x), i64::from(unit.y)),
                    (num(o[7]), num(o[8])),
                    "{line}"
                );
                assert_eq!(unit.veteran, hex(o[9]) & 0x2000 != 0, "{line}");
            }
            listed += 1;
        }
        assert!(refused > 100, "{refused}");
        assert!(
            listed > 1000 && improvements > 200 && production > 20 && caught > 100 && declined > 50,
            "{listed} {improvements} {production} {caught} {declined}"
        );
    }
}
