//! Characters: settings of ours for single civs of a scenario, played by the policy `character-1`.
//!
//! **Engine policy, all of it. This is not the original's AI.** A civ with a character is run by the same
//! ported AI as one of `original-units-1` ([`crate::native_ai`]), with a few settings on top. A setting
//! that is absent changes nothing, so a character without any plays the game of `original-units-1`,
//! order for order. `original-units-1` itself never has a character: only seats of `character-1` get
//! one ([`crate::lineup::LineUp`]), and everything here asks for it first.
//!
//! **One setting changes who plays:** with a `road` the seat has ToTEngine's own army, that of `builtin-2`, which follows
//! the plan of the scenario's author, and nothing of the ported AI.
//!
//! For scenarios, watched ([`crate::human::HumanSession::watch_scenario`]) or played by a person
//! ([`crate::human::HumanSession::scenario_begun`]). The save of a played one names the characters and a mark of their
//! settings, and is refused where they are others by now. West Rome's and the British character run on the original's
//! ported AI, Carthage's on ToTEngine's own army: it knows no treaties and sends nobody.
//!
//! A sheet is a small text of numbers: the scenario by a fingerprint of its cities, the civs by theirs.
//!
//! ```text
//! character-1
//! # A remark.
//! scenario 0123456789abcdef
//! 5 temper 1 1 0
//! ```
//!
//! | Setting | |
//! | --- | --- |
//! | `temper A E C` | attack, expand and civilize (-1 to 1), in place of the leader's in `@LEADERS` |
//! | `purse G` | the plan's: the ported AI's purchases leave G gold alone |
//! | `envoys N` | the plan's: with N above 0 the civ's Diplomats are the plan's, N of them if it can, and buy cities ([`crate::skills::envoys`]); the ported unit loop leaves them out |
//! | `pays P` | the plan's: a city costs at most P gold for each point it counts |
//! | `strikes C` | the plan's: with C above 0 its aircraft are the plan's, attack at a chance of C in a hundred or better, and fly home ([`crate::skills::strike`]) |
//! | `road C...` | cities by their slot in the order in which they are to fall, up to eight; the seat is then played by the army and the towns of `builtin-2`, which goes over the sea and touches none before its turn (`crate::ai::second::road`) |
//! | `sells B...` | the plan's: improvements by their numbers that go where they do not earn their keep ([`crate::skills::purse`]) |
//!
//! With one of the last six the civ has a **plan** ([`Plan`]): a layer of ours gives its own orders before the
//! ported AI's ([`layer`]).

use crate::WorldState;
use tot_kit::{Rules, SaveFile};

pub(crate) mod layer;

/// The policy's name, and the first line of a sheet.
pub const POLICY: &str = "character-1";

/// Our own sheets, each judged on games it was not made with (`https://github.com/diegoami/totengine-lab/blob/archive-2026-12/docs-lab/characters-plan.md`). The clients offer a
/// character where one has a civ. No name or text of an installation belongs in one.
const SHEETS: [&str; 3] = [
    include_str!("character/west-rome.txt"),
    include_str!("character/falklands-british.txt"),
    include_str!("character/hannibal.txt"),
];

/// The role of Diplomats and Spies in the Rules.
pub(crate) const ENVOY: u8 = 6;

/// City flags of an objective and of a major objective.
const OBJECTIVES: u32 = 0x1400_0000;

/// The three traits of a leader, each -1 to 1.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Temper {
    pub attack: i8,
    pub expand: i8,
    pub civilize: i8,
}

/// The settings of one civ; what is `None` is as in `original-units-1`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Character {
    pub temper: Option<Temper>,
    pub plan: Option<Plan>,
}

/// What a plan's layer goes by. All zero, it changes nothing.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Plan {
    /// Gold the ported AI's purchases leave alone.
    pub reserve: i32,
    /// How many Diplomats the plan wants; with none they stay the ported AI's.
    pub envoys: u8,
    /// The most gold for one point of an objective.
    pub pays: i32,
    /// The least chance, in hundredths, at which the plan's aircraft attack; with 0 they stay the ported AI's.
    pub strikes: u8,
    /// Cities by slot, one more than each, in the order in which they are to fall; 0 ends the list. With a road the seat is
    /// not the ported AI's but `builtin-2`'s.
    pub road: [u8; 8],
    /// The kinds of buildings that are sold where they do not earn their keep, a bit each.
    pub sells: u64,
}

/// A character for each civ slot.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Cast([Character; 8]);

impl Cast {
    pub fn of(&self, civ: usize) -> &Character {
        &self.0[civ & 7]
    }

    /// Whether the civ has any setting.
    pub fn has(&self, civ: u8) -> bool {
        *self.of(usize::from(civ)) != Character::default()
    }

    /// Only these seats, a bit each, keep theirs.
    pub(crate) fn only(mut self, seats: u8) -> Self {
        for civ in (0..8u8).filter(|c| seats >> c & 1 == 0) {
            self.forget(civ);
        }
        self
    }

    /// The civs that ToTEngine's own army plays, a bit each.
    pub(crate) fn our_armies(&self) -> u8 {
        let ours = (1..8).filter(|&civ| self.0[civ].has_our_army());
        ours.fold(0, |bits, civ| bits | 1 << civ)
    }

    /// The civ the settings were written for is gone from its slot.
    pub(crate) fn forget(&mut self, civ: u8) {
        self.0[usize::from(civ & 7)] = Character::default();
    }

    /// For the checksum; `None` for a game without characters, whose fingerprint stays as it was. A plan of zeros
    /// changes nothing and leaves no mark.
    pub(crate) fn digest(&self) -> Option<String> {
        let mut cast = *self;
        for character in &mut cast.0 {
            character.plan = character.plan.filter(|p| *p != Plan::default());
        }
        (cast != Self::default()).then(|| format!("{:?}", cast.0))
    }
}

/// A sheet: a scenario and the characters for it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Sheet {
    pub scenario: u64,
    pub cast: Cast,
}

impl Sheet {
    pub fn parse(text: &str) -> Result<Self, String> {
        let mut lines = (text.lines().enumerate())
            .map(|(n, l)| (n + 1, l.split('#').next().unwrap_or_default().trim()))
            .filter(|(_, l)| !l.is_empty());
        if lines.next().map(|l| l.1) != Some(POLICY) {
            return Err(format!("a sheet begins with {POLICY}"));
        }
        let key = lines.next().and_then(|l| l.1.strip_prefix("scenario "));
        let scenario = key
            .filter(|k| k.len() == 16)
            .and_then(|k| u64::from_str_radix(k, 16).ok())
            .ok_or("the second line is scenario and 16 hex digits")?;
        let mut cast = Cast::default();
        for (n, line) in lines {
            cast.set(line).map_err(|e| format!("line {n}: {e}"))?;
        }
        Ok(Self { scenario, cast })
    }

    /// Our own sheet for a scenario, if there is one.
    pub fn shipped(scenario: u64) -> Option<Self> {
        Self::among(&SHEETS, scenario)
    }

    fn among(texts: &[&str], scenario: u64) -> Option<Self> {
        let sheets = texts.iter().map(|text| Self::parse(text));
        sheets.flatten().find(|s| s.scenario == scenario)
    }
}

impl Cast {
    fn set(&mut self, line: &str) -> Result<(), String> {
        let words: Vec<&str> = line.split_whitespace().collect();
        let civ = words[0].parse().ok().filter(|c| (1..8).contains(c));
        let civ: usize = civ.ok_or("a civ, 1 to 7, comes first")?;
        let character = &mut self.0[civ];
        match words[1..] {
            ["temper", a, e, c] => {
                let trait_of = |t: &str| t.parse().ok().filter(|t| (-1..=1).contains(t));
                let (Some(attack), Some(expand), Some(civilize)) =
                    (trait_of(a), trait_of(e), trait_of(c))
                else {
                    return Err("temper has three traits, each -1, 0 or 1".into());
                };
                let temper = Temper {
                    attack,
                    expand,
                    civilize,
                };
                if character.temper.replace(temper).is_some() {
                    return Err("a second temper for this civ".into());
                }
            }
            ["purse", gold] => {
                let gold = gold.parse().ok().filter(|g| (0..=30000).contains(g));
                let plan = character.plan.get_or_insert_default();
                plan.reserve = gold.ok_or("purse has a sum of gold, 0 to 30000")?;
            }
            ["envoys", n] => {
                let n = n.parse().ok().filter(|n| *n <= 100);
                let plan = character.plan.get_or_insert_default();
                plan.envoys = n.ok_or("envoys has a number, 0 to 100")?;
            }
            ["pays", gold] => {
                let gold = gold.parse().ok().filter(|g| (0..=30000).contains(g));
                let plan = character.plan.get_or_insert_default();
                plan.pays = gold.ok_or("pays has a sum of gold, 0 to 30000")?;
            }
            ["strikes", least] => {
                let least = least.parse().ok().filter(|n| *n <= 100);
                let plan = character.plan.get_or_insert_default();
                plan.strikes = least.ok_or("strikes has a chance in hundredths, 0 to 100")?;
            }
            ["road", ref slots @ ..] if (1..=8).contains(&slots.len()) => {
                let plan = character.plan.get_or_insert_default();
                plan.road = [0; 8];
                for (place, slot) in plan.road.iter_mut().zip(slots) {
                    let slot = slot.parse::<u8>().ok().filter(|s| *s < 255);
                    *place = 1 + slot.ok_or("road has cities by their slot, 0 to 254")?;
                }
            }
            ["sells", ref kinds @ ..] if !kinds.is_empty() => {
                // The Palace, Capitalization and the wonders are not for sale.
                let bit = |k: &&str| {
                    k.parse()
                        .ok()
                        .filter(|k| (2..35).contains(k))
                        .map(|k: u8| 1 << k)
                };
                let kinds = kinds.iter().map(bit).collect::<Option<Vec<u64>>>();
                let plan = character.plan.get_or_insert_default();
                let kinds = kinds.ok_or("sells has numbers of improvements, 2 to 34")?;
                plan.sells = kinds.iter().fold(0, |all, k| all | k);
            }
            _ => return Err(format!("{line}: no such setting")),
        }
        Ok(())
    }
}

/// What tells a scenario from others: the size of its map, and where its cities lie, whose they are and
/// which are objectives. The versions of one scenario for several civs agree in it; a game saved later
/// does not.
pub fn scenario_key(sav: &SaveFile) -> u64 {
    let mut bytes = Vec::new();
    for w in [sav.map_header.stored_w(), sav.map_header.stored_h()] {
        bytes.extend((w as u32).to_le_bytes());
    }
    for city in &sav.cities {
        let flags = u32::from_le_bytes([city.raw[6], city.raw[7], city.raw[8], city.raw[9]]);
        for w in [city.x(), city.y(), city.owner()] {
            bytes.extend(w.to_le_bytes());
        }
        bytes.extend((flags & OBJECTIVES).to_le_bytes());
    }
    crate::player::fnv64(&bytes)
}

impl Character {
    /// Whether ToTEngine's own army has the seat, and not the ported AI with a plan before it.
    pub fn has_our_army(&self) -> bool {
        self.plan.is_some_and(|p| !p.cities().is_empty())
    }
}

impl Plan {
    /// The cities of the road, by slot.
    pub(crate) fn cities(&self) -> Vec<usize> {
        let road = self.road.iter().take_while(|k| **k > 0);
        road.map(|k| usize::from(*k) - 1).collect()
    }
}

impl WorldState {
    /// The traits of a civ with a temper of its own.
    pub(crate) fn temper(&self, civ: usize) -> Option<Temper> {
        self.cast.of(civ).temper
    }

    /// The gold the civ's purchases may use: all of it but what its plan reserves.
    pub(crate) fn purse(&self, civ: usize) -> i32 {
        let gold = self.treasury[civ];
        let reserve = self.cast.of(civ).plan.map_or(0, |p| p.reserve);
        gold.saturating_sub(reserve).max(gold.min(0))
    }

    /// Whether the unit is one that the civ's plan orders itself, and not the ported unit loop.
    pub(crate) fn is_the_plans(&self, rules: &Rules, slot: usize) -> bool {
        let u = &self.units[slot];
        let plan = self.cast.of(usize::from(u.owner)).plan;
        let envoy = || {
            rules.unit_role(usize::from(u.type_id)) == Some(ENVOY)
                && Self::native_kind(rules, u.type_id)
        };
        plan.is_some_and(|p| {
            p.envoys > 0 && envoy()
                || p.strikes > 0 && crate::skills::strike::flies(rules, u.type_id)
        })
    }
}

#[cfg(test)]
mod tests;
