//! Steal Technology (#566): the Diplomat family's third mission, ported from the
//! handler `0x4a5f29` of the mission routine `0x4a53ab`, with the Spy escape `0x4a46c6` and
//! the pre-check `0x4a4bda` it calls.
//!
//! Native-verified (`tools/steal_tech_check.py`, `docs/evidence/steal-tech-vectors.txt`,
//! evidence §Steal Technology, 2,000 contexts of the whole routine from its first
//! instruction). The handler:
//!
//! 1. **Question** (`0x4a4c7f`): a human civ under a treaty bit `0xe` with the victim is
//!    asked the INCIDENT question; anything but yes ends the mission.
//! 2. **Technology search**: a CRT `rand() % 100` start, then the rows `(start + i) % 100`
//!    for `i` in 0..100. A row counts when it exists (not both prerequisites `no`), the
//!    victim knows it and the thief does not (`0x49c820`), and `0x4a2111` allows it, which
//!    asks the thief's leader flag for the group of row **`i`**, the loop counter (a native
//!    quirk: not the row `(start + i) % 100`), and refuses flag 2. The last such row seen is
//!    the candidate; the first one the space-race rule accepts ends the search. While the
//!    space race is on (`0x55376f`) a candidate is accepted only for a computer thief on
//!    the two lowest difficulties, or when it is one of the three advances the spaceship
//!    parts need or advance `0x20` (Fusion Power); a rejected candidate stays the answer
//!    when nothing better follows (a native quirk).
//! 3. **Nothing to steal**: a computer thief goes back to the dispatch, to Establish Embassy
//!    under a treaty bit `0xe`, else to Industrial Sabotage; a human spends one move and is
//!    told NOSTEAL.
//! 4. **A city stolen from before** (flag `0x08`): a human is asked STEALHARD; then the
//!    escape roll runs as a pre-check (mode -1), and a thief that fails it is lost (NAILED).
//!    A city not stolen from: a human Spy is asked STEALSPECIFIC (cancel ends the mission;
//!    yes runs the same pre-check and then opens the technology list `0x53b26b`).
//! 5. **Defenders**: every unit of role 6 on the city tile, the whole stack from its head
//!    (`0x5691ed` finds a unit, `0x56909a` walks to the head), stops the attempt with
//!    probability 20% (a Spy 40%, a veteran Spy 60%) by one `rand() % 100`; the thief keeps its life, loses its movement, and
//!    the city is not marked (CURSES).
//! 6. **The theft**: `0x49dedf(thief, advance, victim, 0, 0)`, the city flag `0x08`, then the
//!    escape `0x4a46c6(unit, mode, victim)` with mode 0, or 1 after the pre-check.
//!
//! The escape (`0x4a46c6`): a mode of 0 or more spends one move first. Anything but a Spy is
//! used up. A Spy survives with chance (n - 1) / n and a nearest own city, where n is 3
//! (mode -1) or 2, doubled for a veteran, halved when the mode is above 0; below 2 it
//! becomes 2 on an even draw and stays below otherwise. A surviving Spy is placed in the
//! nearest own city with no movement left, and a mode of 0 or more makes it a veteran. A
//! lost unit is deleted and, when the mode is 0 or more and the victim is a real civ,
//! `0x4a411a(civ, victim)` follows: **the diplomatic incident, not ported** (reported as
//! [`Outcome::incident`]).
//!
//! The human Spy's list `0x53b26b` is ported ([`WorldState::steal_list`], `Answers::pick`;
//! `tools/steal_list_check.py`) and so is its pick for every thief ([`WorldState::steal_pick`],
//! `tools/steal_pick_check.py`), the one a conquest uses ([`crate::conquest_tech`]).
//! Not ported: the incident `0x4a411a` outside [`crate::incident`],
//! the messages and the network notices. Engine policy: the order carries one `sure` flag
//! for the INCIDENT and STEALHARD questions, and a human's order is refused until it is set
//! when [`WorldState::steal_questions`] says one would be asked (the original asks STEALHARD
//! only after a technology was found; the draw that finds it comes after the order).

use tot_kit::Rules;

/// What `0x53b26b` reads besides the world.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct PickContext {
    /// The civ whose machine runs the game `0x67a6e0`.
    pub active: u8,
    /// A battle is on (`0x6031b8`).
    pub battle: bool,
    /// Network game mode `0x607652`.
    pub net_mode: u8,
    /// A human's pick: an index into the rows (modulo their number).
    pub pick: usize,
}

/// What [`WorldState::steal_pick`] decided.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pick {
    /// The advance granted (-1: a menu nobody answered).
    pub advance: i32,
    pub steps: Vec<String>,
}

use crate::diplomat::{
    Answers, Detail, Outcome, CITY_STOLEN, ESTABLISH_EMBASSY, INDUSTRIAL_SABOTAGE, ROLE_DIPLOMAT,
    SPY_TYPE, STEAL_TECHNOLOGY,
};
use crate::WorldState;

/// Advance slot of Space Flight, whose civ mask `0x60771e` the space-race test reads.
pub const SPACE_FLIGHT: usize = 76;
/// Advance slot 0x20 (Fusion Power), always stealable in the space race.
pub const FUSION_POWER: usize = 0x20;
/// The wonder table entry `0x607768` (`0x607736 + 2 * 25`), tested against -1.
const APOLLO_ENTRY: usize = 25;
/// The `@IMPROVE` rows SS Structural, SS Component and SS Module, whose prerequisite
/// advances `0x5f67a6`/`0x5f67ae`/`0x5f67b6` the space-race rule exempts.
const SPACE_PARTS: [usize; 3] = [36, 37, 38];
/// Treaty bits that make a human thief answer the INCIDENT question (`0x4a4c7f`).
pub const INCIDENT_BITS: u32 = 0xe;

/// The technology search (`0x4a5f4e`..`0x4a60d5`): the answer is the candidate, a row
/// the victim has and the thief lacks, taken at the first one `accepted` takes, else the
/// last candidate seen. `stealable(row)` is the row's existence and the two knowledge
/// tests; `allowed(i)` is `0x4a2111` for the loop counter `i`. With ToTPP's further advances only the steps are more
/// than 100, not the rows: none beyond them is found (`TOTPP.dll` 0.18.4 leaves `0x4a5f5a` and `0x4a5f96` alone).
pub fn pick_advance(
    steps: usize,
    start: u32,
    stealable: impl Fn(usize) -> bool,
    allowed: impl Fn(usize) -> bool,
    accepted: impl Fn(usize) -> bool,
) -> Option<usize> {
    let mut candidate = None;
    for i in 0..steps {
        let row = (start as usize + i) % 100;
        if !stealable(row) || !allowed(i) {
            continue;
        }
        candidate = Some(row);
        if accepted(row) {
            break;
        }
    }
    candidate
}

/// The space-race restriction on a candidate (`0x4a604c`..`0x4a60d0`).
pub fn accepts_in_race(
    race: bool,
    difficulty: u8,
    human: bool,
    advance: usize,
    parts: &[Option<usize>; 3],
) -> bool {
    if !race || (difficulty < 2 && !human) {
        return true;
    }
    parts.contains(&Some(advance)) || advance == FUSION_POWER
}

/// The chance in percent that a defender of role 6 foils the attempt (`0x4a6449`..).
pub fn defender_chance(spy: bool, veteran: bool) -> u32 {
    match (spy, veteran) {
        (false, _) => 20,
        (true, false) => 40,
        (true, true) => 60,
    }
}

/// The escape roll of `0x4a46c6` for a Spy: whether it survives, drawing as the original
/// does (a parity draw when the modulus is below 2, then `rand() % n` when it is above 1).
pub fn escape_survives(
    mode: i32,
    veteran: bool,
    has_city: bool,
    rand: &mut dyn FnMut() -> u32,
) -> bool {
    let mut n: u32 = if mode < 0 { 3 } else { 2 };
    if veteran {
        n *= 2;
    }
    if mode > 0 {
        n /= 2;
    }
    if n < 2 && rand().is_multiple_of(2) {
        n += 1;
    }
    let draw = if n > 1 { rand() % n } else { 0 };
    draw != 0 && has_city
}

/// What the escape did to the unit.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Escape {
    pub(crate) lost: bool,
    /// `0x4a411a(civ, victim)` follows a lost unit of a real victim after a mission.
    pub(crate) incident: Option<u8>,
}

impl WorldState {
    /// `0x49c820(civ, advance)`: the barbarians know nothing, nobody knows the reserved
    /// advance 89 or anything beyond the last.
    pub(crate) fn knows_advance_native(&self, civ: u8, advance: usize) -> bool {
        civ > 0
            && advance < tot_kit::MOST_ADVANCES
            && advance != 89
            && self.knows_advance(civ, advance as u8)
    }

    /// `0x55376f`: the space race is on.
    pub(crate) fn space_race(&self) -> bool {
        self.game_flags & 0x80 == 0
            && (self.wonders[APOLLO_ENTRY] != -1
                || (0..8u8).any(|c| self.is_human(c) && self.knows_advance(c, SPACE_FLIGHT as u8)))
    }

    /// Whether `@CIVILIZE` row `row` is a real advance (not both prerequisites `no`).
    fn advance_exists(rules: &Rules, row: usize) -> bool {
        rules
            .section("CIVILIZE")
            .and_then(|s| s.rows.get(row))
            .is_some_and(|r| {
                let no = |k: usize| r.get(k).is_some_and(|f| f.trim() == "no");
                !(no(3) && no(4))
            })
    }

    /// The nearest city of `civ` to `(x, y)` (`0x42fffc(x, y, civ, -1, -1)`): ties go to the
    /// higher slot.
    pub(crate) fn nearest_own_city(&self, civ: u8, x: u16, y: u16) -> Option<usize> {
        self.cities
            .iter()
            .enumerate()
            .filter(|(_, c)| c.city_id != 0 && c.map_id == 0 && c.owner as u8 == civ)
            .filter(|(_, c)| crate::several_maps::same_map(c.y, y))
            .map(|(i, c)| {
                let d = crate::placement::diamond_distance(
                    2 * self.map.stored_w as i32,
                    self.game_flags & 0x8000 != 0,
                    i32::from(c.x),
                    i32::from(c.y),
                    i32::from(x),
                    i32::from(y),
                );
                (d, std::cmp::Reverse(i), i)
            })
            .min()
            .map(|(_, _, i)| i)
    }

    /// The escape routine `0x4a46c6(unit, mode, victim)`.
    pub(crate) fn spy_escape(
        &mut self,
        rules: &Rules,
        unit: usize,
        mode: i32,
        victim: u8,
        rand: &mut dyn FnMut() -> u32,
    ) -> Escape {
        let (civ, spy, veteran, at) = {
            let u = &self.units[unit];
            (u.owner, u.type_id == SPY_TYPE, u.veteran, (u.x, u.y))
        };
        if mode >= 0 {
            let parts = self.movement_parts(rules);
            let u = &mut self.units[unit];
            u.moves_left = u.moves_left.saturating_sub(parts);
        }
        if spy {
            let city = self.nearest_own_city(civ, at.0, at.1);
            if escape_survives(mode, veteran, city.is_some(), rand) {
                let c = &self.cities[city.expect("a surviving Spy has a city")];
                let to = (c.x, c.y);
                self.place_at_head(&[unit], to);
                let u = &mut self.units[unit];
                u.moves_left = 0;
                if mode >= 0 {
                    u.veteran = true;
                }
                return Escape {
                    lost: false,
                    incident: None,
                };
            }
        }
        self.remove_land_unit(unit);
        Escape {
            lost: true,
            incident: (victim > 0 && mode >= 0).then_some(victim),
        }
    }

    /// Whether the human thief's order must carry the answers to the questions the
    /// mission asks: the INCIDENT question under a treaty, and STEALHARD at a city stolen
    /// from before.
    pub fn steal_questions(&self, civ: u8, city: usize) -> (bool, bool) {
        if !self.is_human(civ) {
            return (false, false);
        }
        let owner = (self.cities[city].owner & 0x0f) as u8;
        let treaty = self.diplomacy[usize::from(civ & 7)][usize::from(owner & 7)];
        (
            treaty & INCIDENT_BITS != 0,
            self.cities[city].flags & CITY_STOLEN != 0,
        )
    }

    /// The rows the human Spy's technology list `0x53b26b(civ, owner)` offers, in order: an
    /// advance that exists, the victim knows and the thief does not, outside the scenario's five
    /// (`0x1f 0x36 0xf 0x47 0x15` when `0x607640 & 0x80` and `0x5f5e50 & 0x10`), whose group
    /// (`0x4a2111`) is allowed for both civs. A computer thief takes the best value instead
    /// ([`Self::steal_pick`]).
    pub fn steal_list(&self, rules: &Rules, civ: u8, owner: u8) -> Vec<usize> {
        let restricted = self.research_settings.flags & 0x80 != 0
            && self.ai_state.scenario_flags.unwrap_or(0) & 0x10 != 0;
        (0..self.advances(rules))
            .filter(|&t| {
                !self.knows_advance_native(civ, t)
                    && self.knows_advance_native(owner, t)
                    && !(restricted && [0x1f, 0x36, 0xf, 0x47, 0x15].contains(&t))
                    && Self::advance_exists(rules, t)
                    && self.tech_group_flag(rules, civ, t) != 2
                    && self.tech_group_flag(rules, owner, t) != 2
            })
            .collect()
    }

    /// The pick of `0x53b26b(thief, victim)` for any thief (verified by `tools/steal_pick_check.py`):
    /// the rows are those of [`Self::steal_list`]; a computer thief takes the one of the highest
    /// `value` (a later row wins a tie, a value below -999 never counts) and a human at the screen
    /// (`ctx.active` is the thief, no battle) picks `ctx.pick` of the rows; a human elsewhere gets
    /// a menu with no rows, which grants "advance -1". No row that counts ends without a grant.
    /// The steps are the callees the world does not hold: `notice:advance` (the human victim at the
    /// screen is told, `0x4a2510`), `net:0x63`, `grant:thief:advance:victim:0:0` and `4357ec:thief:-1`
    /// (a computer thief's own notice).
    pub fn steal_pick(
        &self,
        rules: &Rules,
        thief: u8,
        victim: u8,
        value: &dyn Fn(usize) -> i32,
        ctx: &PickContext,
    ) -> Option<Pick> {
        if thief == 0 || victim == 0 {
            return None;
        }
        let rows = self.steal_list(rules, thief, victim);
        let mut best: Option<(i32, usize)> = None;
        for &t in &rows {
            let v = value(t);
            if v >= best.map_or(-999, |b| b.0) {
                best = Some((v, t));
            }
        }
        let best = best?.1 as i32;
        let human = self.is_human(thief);
        let menu = ctx.active == thief && !ctx.battle;
        let advance = if human {
            if menu && !rows.is_empty() {
                rows[ctx.pick % rows.len()] as i32
            } else {
                -1
            }
        } else {
            best
        };
        let mut steps = Vec::new();
        if self.is_human(victim) && !ctx.battle {
            if ctx.active == victim {
                steps.push(format!("notice:{advance}"));
            } else if ctx.net_mode >= 3 {
                steps.push("net:0x63".to_string());
            }
        }
        steps.push(format!("grant:{thief}:{advance}:{victim}:0:0"));
        if !human {
            steps.push(format!("4357ec:{thief}:-1"));
        }
        Some(Pick { advance, steps })
    }

    /// Whether the mission offers the Spy's technology list: a human Spy at a city not robbed
    /// before (the STEALSPECIFIC question).
    pub fn steal_list_applies(&self, civ: u8, unit: usize, city: usize) -> bool {
        self.is_human(civ)
            && self.units[unit].type_id == SPY_TYPE
            && self.cities[city].flags & CITY_STOLEN == 0
    }

    /// The handler `0x4a5f29`, with the CRT `rand()` supplied: see the module comment.
    pub(crate) fn steal_technology(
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
        let done = |detail: Detail, used_up: bool, incident: Option<u8>| Outcome {
            mission: STEAL_TECHNOLOGY,
            used_up,
            owner_told: false,
            detail,
            incident,
        };
        // 0x4a4c7f: the INCIDENT question.
        if human && treaty & INCIDENT_BITS != 0 && !answers.incident {
            return Ok(done(Detail::Declined, false, None));
        }
        let start = rand() % 100;
        let race = self.space_race();
        let parts: [Option<usize>; 3] = SPACE_PARTS.map(|row| {
            rules
                .improvement_prereq_raw(row)
                .and_then(|name| rules.advance_slot(name))
        });
        let difficulty = self.difficulty;
        let pick = pick_advance(
            self.advances(rules).max(100),
            start,
            |row| {
                Self::advance_exists(rules, row)
                    && !self.knows_advance_native(civ, row)
                    && self.knows_advance_native(owner, row)
            },
            |i| self.tech_group_flag(rules, civ, i) != 2,
            |row| accepts_in_race(race, difficulty, human, row, &parts),
        );
        let Some(advance) = pick else {
            if !human {
                let mission = if treaty & INCIDENT_BITS != 0 {
                    ESTABLISH_EMBASSY
                } else {
                    INDUSTRIAL_SABOTAGE
                };
                return self.run_mission(rules, unit, city, mission, answers, rand);
            }
            let one = self.movement_parts(rules);
            let u = &mut self.units[unit];
            u.moves_left = u.moves_left.saturating_sub(one);
            return Ok(done(Detail::NothingToSteal, false, None));
        };
        let mut mode = 0;
        if self.cities[city].flags & CITY_STOLEN != 0 {
            if human && !answers.hard {
                return Ok(done(Detail::Declined, false, None));
            }
            // The pre-check `0x4a4bda`: the escape roll of mode -1.
            if self.spy_escape(rules, unit, -1, owner, rand).lost {
                return Ok(done(Detail::Caught, true, None));
            }
            mode = 1;
        } else if human && self.units[unit].type_id == SPY_TYPE {
            if answers.specific < 0 {
                return Ok(done(Detail::Declined, false, None));
            }
            if answers.specific == 1 {
                // 0x4a6336: the pre-check comes first, then the technology list 0x53b26b.
                if self.spy_escape(rules, unit, -1, owner, rand).lost {
                    return Ok(done(Detail::Caught, true, None));
                }
                // 0x4a6385: the list `0x53b26b` (it grants by itself), then the escape with
                // mode 1 and the city flag, with no defender check.
                let list = self.steal_list(rules, civ, owner);
                let advance = if list.is_empty() {
                    None
                } else {
                    let pick = usize::try_from(answers.pick).map_err(|_| "pick a technology")?;
                    if !list.contains(&pick) {
                        return Err("that technology is not offered");
                    }
                    Some(pick)
                };
                if let Some(advance) = advance {
                    self.grant_advance_with_rules(rules, civ, advance);
                }
                let escape = self.spy_escape(rules, unit, 1, owner, rand);
                self.cities[city].flags |= CITY_STOLEN;
                return Ok(done(
                    match advance {
                        Some(a) => Detail::Stolen {
                            advance: a as u8,
                            escaped: !escape.lost,
                        },
                        None => Detail::ListEmpty {
                            escaped: !escape.lost,
                        },
                    },
                    escape.lost,
                    escape.incident,
                ));
            }
        }
        let (x, y) = (self.cities[city].x, self.cities[city].y);
        // The whole stack on the city tile, head first (`0x5691ed` finds a unit there and
        // `0x56909a` walks to the head along the links).
        let visited = self.tile_stack(x, y);
        for defender in visited {
            let d = &self.units[defender];
            if rules.unit_role(usize::from(d.type_id)) != Some(ROLE_DIPLOMAT) {
                continue;
            }
            let chance = defender_chance(d.type_id == SPY_TYPE, d.veteran);
            let defending = d.type_id;
            if rand() % 100 < chance {
                self.units[unit].moves_left = 0;
                return Ok(done(
                    Detail::Foiled {
                        defender: defending,
                    },
                    false,
                    None,
                ));
            }
        }
        self.grant_advance_with_rules(rules, civ, advance);
        self.cities[city].flags |= CITY_STOLEN;
        let escape = self.spy_escape(rules, unit, mode, owner, rand);
        Ok(done(
            Detail::Stolen {
                advance: advance as u8,
                escaped: !escape.lost,
            },
            escape.lost,
            escape.incident,
        ))
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    #[test]
    fn rules_of_the_search_and_the_rolls() {
        // The first row the rule accepts ends the search; with none, the last candidate
        // stands (the native quirk).
        let all = |_: usize| true;
        assert_eq!(pick_advance(100, 97, all, all, all), Some(97));
        assert_eq!(
            pick_advance(100, 97, |r| r >= 5, all, |r| r == 10),
            Some(10)
        );
        assert_eq!(pick_advance(100, 97, |r| r >= 5, all, |r| r == 3), Some(96));
        assert_eq!(pick_advance(100, 97, |r| r == 40, all, |_| false), Some(40));
        assert_eq!(pick_advance(100, 0, |_| false, all, all), None);
        // More steps go over the same rows again, and ask for the groups beyond.
        assert_eq!(
            pick_advance(160, 97, |r| r == 40, |i| i == 143, all),
            Some(40)
        );
        assert_eq!(pick_advance(143, 97, |r| r == 40, |i| i == 143, all), None);
        assert_eq!(pick_advance(160, 0, |r| r >= 100, all, all), None);
        // The group test takes the loop counter, not the row.
        assert_eq!(pick_advance(100, 50, all, |i| i >= 3, all), Some(53));
        // The race restriction.
        let parts = [Some(76), None, Some(60)];
        assert!(accepts_in_race(false, 5, true, 1, &parts));
        assert!(accepts_in_race(true, 1, false, 1, &parts));
        assert!(!accepts_in_race(true, 2, false, 1, &parts));
        assert!(!accepts_in_race(true, 1, true, 1, &parts));
        assert!(accepts_in_race(true, 5, true, 76, &parts));
        assert!(accepts_in_race(true, 5, true, FUSION_POWER, &parts));
        // The defenders and the escape.
        assert_eq!(
            [(false, true), (true, false), (true, true)].map(|(s, v)| defender_chance(s, v)),
            [20, 40, 60]
        );
        let mut calls = 0;
        assert!(escape_survives(0, false, true, &mut || {
            calls += 1;
            1
        }));
        assert_eq!(calls, 1, "n = 2 draws once");
        // Mode 1 halves n to 1, which draws a parity: an even draw makes it 2.
        let mut seq = [4u32, 1].into_iter();
        assert!(escape_survives(1, false, true, &mut || seq.next().unwrap()));
        assert!(!escape_survives(1, false, true, &mut || 3));
        assert!(!escape_survives(-1, true, false, &mut || 5));
    }

    pub(crate) fn num(s: &str) -> i64 {
        s.parse().unwrap()
    }

    pub(crate) fn hex(s: &str) -> u32 {
        u32::from_str_radix(s, 16).unwrap()
    }

    pub(crate) type World = (Vec<bool>, Vec<i64>, Vec<String>);

    /// The Rules text of one probe world: 100 advances (a row whose prerequisites are both
    /// `no` does not exist), the group of each row, the leaders' flag strings, the three
    /// spaceship rows with the case's prerequisite advances, and unit types 5, 46 and 47 of
    /// role 6.
    pub(crate) fn rules_of(world: &World, exempt: &[i64]) -> Rules {
        let mut text = String::from("@COSMIC\n3\n\n@CIVILIZE\n");
        for row in 0..100 {
            let (p1, p2) = if world.0[row] {
                ("nil", "nil")
            } else {
                ("no", "no")
            };
            text.push_str(&format!(
                "Adv{row}, 1, 0, {p1}, {p2}, 0, 0 ; {}\n",
                tot_kit::ADVANCE_IDS[row]
            ));
        }
        text.push_str("\n@CIVILIZE2\n");
        for row in 0..100 {
            text.push_str(&format!("{}, 0, 0\n", world.1[row]));
        }
        text.push_str("\n@LEADERS2\n");
        for flags in &world.2 {
            text.push_str(&format!("{flags}, 0\n"));
        }
        text.push_str("\n@IMPROVE\n");
        for row in 0..39 {
            let prereq = match row {
                36..=38 => match exempt[row - 36] {
                    -2 => "no".to_string(),
                    e if (0..100).contains(&e) => tot_kit::ADVANCE_IDS[e as usize].to_string(),
                    _ => "nil".to_string(),
                },
                _ => "nil".to_string(),
            };
            text.push_str(&format!("Imp{row}, 1, 1, {prereq}, 0, 0, 0, 0\n"));
        }
        text.push_str("\n@UNITS\n");
        for t in 0..48 {
            let role = if matches!(t, 5 | 46 | 47) { 6 } else { 1 };
            text.push_str(&format!(
                "Unit {t},nil,0,1,0,1,1,1,1,1,0,{role},nil,000000000000000\n"
            ));
        }
        tot_kit::parse_rules(&text)
    }

    pub(crate) fn list<T>(s: &str, f: impl Fn(&str) -> T) -> Vec<T> {
        if s == "-" {
            Vec::new()
        } else {
            s.split('+').map(f).collect()
        }
    }

    /// The world of one probe line (the inputs `f`): the map, the units (thief in slot 0,
    /// then the defenders), the cities (the target in slot 0, then the thief's own), the
    /// treaties, techs and leaders.
    pub(crate) fn world_of(f: &[&str], line: &str) -> WorldState {
        let (civ, owner) = (num(f[0]) as u8, num(f[1]) as u8);
        let human = num(f[2]) as u8;
        let treaty = hex(f[7]);
        let flags = hex(f[23]);
        let mut w = crate::boot(&crate::tests_support::synthetic_save(), 1);
        let width = num(f[30]) as usize;
        let (sw, sh) = (width / 2, 60);
        let n = sw * sh;
        w.map = crate::MapState {
            stored_w: sw,
            stored_h: sh,
            terrain: vec![2; n],
            landmass: vec![1; n],
            landmass_values: vec![100; 2 * n],
            landmass_sizes: Vec::new(),
            fertile_land: Vec::new(),
            site_bits: vec![0; n],
            fertility: vec![0; n],
            special: vec![false; n],
            river: vec![false; n],
            road: vec![false; n],
            rail: vec![false; n],
            improvements: vec![0; n],
            visible: vec![0; n],
            known_improvements: std::array::from_fn(|_| vec![0; n]),
            owner: vec![15; n],
            resource_seed: 0,
            huts_enabled: false,
            other_seeds: Vec::new(),
        };
        let defenders = list(f[26], |d| {
            let (t, v) = d.split_once(':').unwrap();
            (num(t) as u8, v == "1")
        });
        let chain = list(f[27], |c| num(c) as usize);
        assert_eq!(chain.len(), defenders.len(), "{line}");
        let template = w.units[0].clone();
        w.units.resize(1 + defenders.len(), template);
        for u in &mut w.units {
            u.id = 0;
            u.carrier = None;
        }
        let thief = &mut w.units[0];
        (thief.id, thief.owner, thief.type_id) = (101, civ, num(f[4]) as u8);
        (thief.x, thief.y, thief.stack_pos) = (10, 10, 0);
        (thief.moves_left, thief.veteran) = (300, f[5] == "1");
        for (k, &(t, vet)) in defenders.iter().enumerate() {
            let d = &mut w.units[1 + k];
            (d.id, d.owner, d.type_id, d.veteran) = (200 + k as u32, owner, t, vet);
            (d.x, d.y) = (12, 10);
            d.stack_pos = chain.iter().position(|&c| c == k).unwrap() as u16;
        }
        for c in &mut w.cities {
            c.city_id = 0;
        }
        let c = &mut w.cities[0];
        (c.city_id, c.owner, c.x, c.y, c.flags) = (900, u16::from(owner), 12, 10, flags);
        c.size = num(f[24]) as u16;
        let own = list(f[28], |p| {
            let (x, y) = p.split_once(':').unwrap();
            (num(x) as u16, num(y) as u16)
        });
        for (k, &(x, y)) in own.iter().enumerate() {
            let c = &mut w.cities[1 + k];
            (c.city_id, c.owner, c.x, c.y, c.map_id) = (1000 + k as u32, u16::from(civ), x, y, 0);
        }
        w.human_mask = human;
        w.game_flags = (hex(f[15]) as u16) | if f[29] == "1" { 0x8000 } else { 0 };
        w.difficulty = num(f[11]) as u8;
        w.wonders = [-1; 28];
        w.wonders[APOLLO_ENTRY] = num(f[16]) as i16;
        w.diplomacy = [[0; 8]; 8];
        w.diplomacy[usize::from(civ)][usize::from(owner)] = treaty;
        w.diplomacy[usize::from(owner)][usize::from(civ)] = hex(f[8]);
        w.ai_state.leader_ids[usize::from(civ)] = num(f[20]) as _;
        let mask = num(f[17]) as u8;
        w.techs = [[0; 32]; 8];
        for c in 0..8u8 {
            if mask & (1 << c) != 0 {
                w.techs[usize::from(c)][SPACE_FLIGHT / 8] |= 1 << (SPACE_FLIGHT % 8);
            }
        }
        let bytes = |s: &str| -> tot_kit::KnownAdvances {
            let byte = |i: usize| u8::from_str_radix(&s[2 * i..2 * i + 2], 16).unwrap();
            crate::tests_support::known(&(0..13).map(byte).collect::<Vec<_>>())
        };
        w.techs[usize::from(civ)] = bytes(f[21]);
        if owner != 0 {
            w.techs[usize::from(owner)] = bytes(f[22]);
        }
        w
    }

    /// The probe's 2,000 contexts of the whole mission routine (`tools/steal_tech_check.py`,
    /// 24 random worlds): the question, the technology search with its quirks, the
    /// redirects, the defenders, the theft, the escape and the unit's fate, from the
    /// dispatch on, with the recorded `rand()` draws.
    #[test]
    fn native_steal_technology_vectors() {
        let text = include_str!("../../../docs/evidence/steal-tech-vectors.txt");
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
        let (mut ran, mut stopped_cases, mut stolen, mut foiled, mut escaped) = (0, 0, 0, 0, 0);
        let (mut nothing, mut redirected, mut declined, mut caught) = (0, 0, 0, 0);
        for line in text.lines().filter(|l| !l.starts_with('#')) {
            let (input, output) = line.split_once(" -> ").unwrap();
            let f: Vec<&str> = input.split(' ').collect();
            let o: Vec<&str> = output.split(' ').collect();
            let (civ, owner) = (num(f[0]) as u8, num(f[1]) as u8);
            let human = num(f[2]) as u8;
            let spent_before = num(f[6]);
            let treaty = hex(f[7]);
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
                        stolen: flags & CITY_STOLEN != 0,
                    },
                    &mut rand,
                )
            };
            assert_eq!(i64::from(first), dispatched[0], "{line}");
            if first != STEAL_TECHNOLOGY {
                continue;
            }
            let mut w = world_of(&f, line);
            let answers = Answers {
                run_incident: false,
                incident: f[33] == "1",
                hard: f[34] == "1",
                specific: num(f[35]) as i32,
                incite: 1,
                nuke: true,
                pick: -1,
            };
            let before = w.techs[usize::from(civ)];
            w.treaty_set(civ, owner, 1);
            let result = w.run_mission(&rules, 0, 0, first, answers, &mut rand);
            ran += 1;
            let calls = o[11];
            if o[2] != "-" && dispatched.last() != Some(&i64::from(STEAL_TECHNOLOGY)) {
                // A computer thief with nothing to steal went on to a later mission, which
                // this probe stops at and its own replay covers (`sabotage`, `poison`).
                continue;
            }
            if o[2] != "-" {
                // The probe stops where the Spy's list opens (`native_steal_list_vectors` runs
                // it on): the engine asks for the pick, or finds the list empty.
                match result {
                    Err(err) => {
                        assert_eq!(err, "pick a technology", "{line}");
                        assert_eq!(used, num(o[3]), "draws {line}");
                    }
                    Ok(out) => assert!(matches!(out.detail, Detail::ListEmpty { .. }), "{line}"),
                }
                stopped_cases += 1;
                continue;
            }
            let out = result.expect(line);
            assert_eq!(used, num(o[3]), "draws {line}");
            assert_eq!(
                i64::from(out.mission),
                *dispatched.last().unwrap(),
                "{line}"
            );
            assert_eq!(w.units[0].id == 0, calls.contains("delete:0"), "{line}");
            assert_eq!(out.used_up, calls.contains("delete:0"), "{line}");
            assert_eq!(
                w.diplomacy[usize::from(civ)][usize::from(owner)],
                hex(o[4]),
                "{line}"
            );
            assert_eq!(
                w.diplomacy[usize::from(owner)][usize::from(civ)],
                hex(o[5]),
                "{line}"
            );
            assert_eq!(w.cities[0].flags, hex(o[10]), "{line}");
            let grant = calls.split('+').find(|c| c.starts_with("grant:"));
            let after = w.techs[usize::from(civ)];
            match (grant, out.detail) {
                (Some(g), Detail::Stolen { advance, .. }) => {
                    let g: Vec<&str> = g.split(':').collect();
                    assert_eq!(
                        (num(g[1]), num(g[2]), num(g[3])),
                        (i64::from(civ), i64::from(advance), i64::from(owner)),
                        "{line}"
                    );
                    let (byte, bit) = (usize::from(advance) / 8, 1 << (advance % 8));
                    assert!(after[byte] & bit != 0 && before[byte] & bit == 0, "{line}");
                    stolen += 1;
                }
                (None, Detail::Stolen { .. }) => panic!("a theft with no grant: {line}"),
                (Some(_), _) => panic!("a grant with no theft: {line}"),
                (None, _) => {}
            }
            let incident = calls
                .split('+')
                .find(|c| c.starts_with("incident:"))
                .map(|c| num(c.rsplit(':').next().unwrap()) as u8);
            assert_eq!(out.incident, incident, "{line}");
            if let Some(unit) = w.units.first().filter(|u| u.id != 0) {
                let spent = num(o[6]) - spent_before;
                if calls.contains("exhaust:0") {
                    assert_eq!(unit.moves_left, 0, "{line}");
                } else {
                    assert_eq!(300 - i64::from(unit.moves_left), spent, "{line}");
                }
                assert_eq!(
                    (i64::from(unit.x), i64::from(unit.y)),
                    (num(o[7]), num(o[8])),
                    "{line}"
                );
                assert_eq!(unit.veteran, hex(o[9]) & 0x2000 != 0, "{line}");
            }
            match out.detail {
                Detail::Foiled { .. } => foiled += 1,
                Detail::Stolen { escaped: true, .. } => escaped += 1,
                Detail::NothingToSteal => nothing += 1,
                Detail::Declined => declined += 1,
                Detail::Caught => caught += 1,
                _ => {}
            }
            if dispatched.len() > 1 {
                redirected += 1;
            }
        }
        assert!(
            ran > 1200 && stopped_cases > 30 && stolen > 600 && foiled > 150 && escaped > 100,
            "{ran} {stopped_cases} {stolen} {foiled} {escaped}"
        );
        assert!(
            nothing > 10 && redirected > 10 && declined > 10 && caught > 10,
            "{nothing} {redirected} {declined} {caught}"
        );
    }

    /// The probe's 2,000 contexts of the Spy's technology list (`tools/steal_list_check.py`): the
    /// rows offered, the pick, the grant, the escape with mode 1 and the city flag.
    #[test]
    fn native_steal_list_vectors() {
        let text = include_str!("../../../docs/evidence/steal-list-vectors.txt");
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
        let (mut listed, mut empty, mut granted, mut lost, mut refused) = (0, 0, 0, 0, 0);
        for line in text.lines().filter(|l| !l.starts_with('#')) {
            let (input, output) = line.split_once(" -> ").unwrap();
            let f: Vec<&str> = input.split(' ').collect();
            let o: Vec<&str> = output.split(' ').collect();
            // A human whose turn is not on this machine gets a menu with no rows and the original
            // grants "advance -1": not modelled (the engine's human is always at the screen).
            if o[12] != "1" || f[3] != f[0] {
                continue;
            }
            let (civ, owner) = (num(f[0]) as u8, num(f[1]) as u8);
            let offered: Vec<usize> = if o[13] == "-" {
                Vec::new()
            } else {
                o[13].split('+').map(|t| t.parse().unwrap()).collect()
            };
            let exempt: Vec<i64> = f[18].split('+').map(num).collect();
            let rules = rules_of(&worlds[&(num(f[19]) as usize)], &exempt);
            let mut w = world_of(&f, line);
            let (settings, scenario) = (hex(f[38]) as u16, hex(f[39]) as u16);
            w.research_settings.flags = (w.research_settings.flags & !0x80) | (settings & 0x80);
            w.ai_state.scenario_flags = Some(scenario);
            assert_eq!(w.steal_list(&rules, civ, owner), offered, "{line}");
            let pick = if offered.is_empty() {
                -1
            } else {
                offered[num(f[37]) as usize % offered.len()] as i32
            };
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
                hard: f[34] == "1",
                specific: 1,
                incite: 1,
                nuke: true,
                pick,
            };
            let before = w.techs[usize::from(civ)];
            w.treaty_set(civ, owner, 1);
            // A technology the list does not offer is refused (once the pre-check is passed).
            if let Some(bad) = (0..100)
                .find(|t| !offered.contains(t))
                .filter(|_| pick >= 0)
            {
                let mut other = w.clone();
                let mut again = draws.iter().copied().cycle();
                let answers = Answers {
                    pick: bad as i32,
                    ..answers
                };
                match other.run_mission(&rules, 0, 0, STEAL_TECHNOLOGY, answers, &mut || {
                    again.next().unwrap()
                }) {
                    Err(why) => {
                        assert_eq!(why, "that technology is not offered", "{line}");
                        refused += 1;
                    }
                    Ok(out) => assert_eq!(out.detail, Detail::Caught, "{line}"),
                }
            }
            let out = w
                .run_mission(&rules, 0, 0, STEAL_TECHNOLOGY, answers, &mut rand)
                .expect(line);
            assert_eq!(used, num(o[3]), "draws {line}");
            let calls = o[11];
            assert_eq!(w.cities[0].flags, hex(o[10]), "{line}");
            assert!(w.cities[0].flags & CITY_STOLEN != 0, "{line}");
            assert_eq!(
                w.diplomacy[usize::from(civ)][usize::from(owner)],
                hex(o[4]),
                "{line}"
            );
            assert_eq!(
                w.diplomacy[usize::from(owner)][usize::from(civ)],
                hex(o[5]),
                "{line}"
            );
            let grant = calls.split('+').find(|c| c.starts_with("grant:"));
            let after = w.techs[usize::from(civ)];
            match (grant, out.detail) {
                (Some(g), Detail::Stolen { advance, .. }) => {
                    let g: Vec<&str> = g.split(':').collect();
                    assert_eq!(
                        (num(g[1]), num(g[2]), num(g[3])),
                        (i64::from(civ), i64::from(advance), i64::from(owner)),
                        "{line}"
                    );
                    assert_eq!(i32::from(advance), pick, "{line}");
                    let (byte, bit) = (usize::from(advance) / 8, 1 << (advance % 8));
                    assert!(after[byte] & bit != 0 && before[byte] & bit == 0, "{line}");
                    granted += 1;
                }
                (None, Detail::ListEmpty { .. }) => {
                    assert_eq!(after, before, "{line}");
                    empty += 1;
                }
                other => panic!("{other:?}: {line}"),
            }
            let incident = calls
                .split('+')
                .find(|c| c.starts_with("incident:"))
                .map(|c| num(c.rsplit(':').next().unwrap()) as u8);
            assert_eq!(out.incident, incident, "{line}");
            assert_eq!(out.used_up, calls.contains("delete:0"), "{line}");
            lost += usize::from(out.used_up);
            if let Some(unit) = w.units.first().filter(|u| u.id != 0) {
                assert_eq!(
                    (i64::from(unit.x), i64::from(unit.y)),
                    (num(o[7]), num(o[8])),
                    "{line}"
                );
                assert_eq!(unit.veteran, hex(o[9]) & 0x2000 != 0, "{line}");
                assert_eq!(unit.moves_left, 0, "{line}");
            }
            listed += 1;
        }
        assert!(refused > 100, "{refused}");
        assert!(
            listed > 400 && granted > 350 && empty > 3 && lost > 10,
            "{listed} {granted} {empty} {lost}"
        );
    }

    /// The pick of `0x53b26b` for every thief: 2,000 native contexts.
    #[test]
    fn native_steal_pick_vectors() {
        let text = include_str!("../../../docs/evidence/steal-pick-vectors.txt");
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
        let (mut computer, mut human, mut none, mut tie) = (0, 0, 0, 0);
        for line in text.lines().filter(|l| !l.starts_with('#')) {
            let (input, output) = line.split_once(" -> ").unwrap();
            let f: Vec<&str> = input.split(' ').collect();
            let (civ, owner) = (num(f[0]) as u8, num(f[1]) as u8);
            let exempt: Vec<i64> = f[18].split('+').map(num).collect();
            let rules = rules_of(&worlds[&(num(f[19]) as usize)], &exempt);
            let mut w = world_of(&f, line);
            let (settings, scenario) = (hex(f[38]) as u16, hex(f[39]) as u16);
            w.research_settings.flags = (w.research_settings.flags & !0x80) | (settings & 0x80);
            w.ai_state.scenario_flags = Some(scenario);
            let values: Vec<i32> = f[41].split('+').map(|v| num(v) as i32).collect();
            let ctx = PickContext {
                active: num(f[3]) as u8,
                battle: f[40] == "1",
                net_mode: num(f[12]) as u8,
                pick: num(f[37]) as usize,
            };
            let got = w.steal_pick(&rules, civ, owner, &|t| values[t], &ctx);
            let (_, calls) = output.split_once(' ').unwrap();
            let native: Vec<String> = calls
                .split('+')
                .map(|c| {
                    let mut p = c.splitn(2, ':');
                    match (p.next().unwrap(), p.next()) {
                        ("4a2510", Some(rest)) => {
                            format!("notice:{}", rest.split(':').nth(1).unwrap())
                        }
                        ("4357ec", Some(rest)) => {
                            let a: Vec<&str> = rest.split(':').take(2).collect();
                            format!("4357ec:{}", a.join(":"))
                        }
                        _ => c.to_string(),
                    }
                })
                .filter(|c| c != "-")
                .collect();
            let steps = got.as_ref().map_or(Vec::new(), |p| p.steps.clone());
            assert_eq!(steps, native, "{line}");
            match &got {
                None => none += 1,
                Some(_) if w.is_human(civ) => human += 1,
                Some(_) => computer += 1,
            }
            if let Some(Pick { advance, .. }) = &got {
                if !w.is_human(civ) {
                    let rows = w.steal_list(&rules, civ, owner);
                    let top = rows.iter().map(|&t| values[t]).filter(|&v| v >= -999).max();
                    tie += rows
                        .iter()
                        .filter(|&&t| Some(values[t]) == top && t as i32 != *advance)
                        .count();
                }
            }
        }
        assert!(
            computer > 500 && human > 300 && none > 20 && tie > 100,
            "{computer} {human} {none} {tie}"
        );
    }
}
