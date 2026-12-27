//! Characters: settings of ours for single civs of a scenario, played by the policy `character-1`.
//!
//! **Engine policy, all of it. This is not the original's AI.** A civ with a character is run by the same
//! ported AI as one of `original-units-1` ([`crate::native_ai`]), with a few settings on top. A setting
//! that is absent changes nothing, so a character without any plays the game of `original-units-1`,
//! order for order. `original-units-1` itself never has a character: only seats of `character-1` get
//! one ([`crate::lineup::LineUp`]), and everything here asks for it first.
//!
//! For games nobody plays ([`crate::human::HumanSession::watch_scenario`]). Saves name one policy for
//! all opponents and have no word for settings, so a person's game refuses the policy.
//!
//! A sheet is a small text of numbers: the scenario by a fingerprint of its cities, the civs by theirs.
//!
//! ```text
//! character-1
//! # A remark.
//! scenario 0123456789abcdef
//! 5 temper 1 1 0
//! 7 target 3 8
//! ```
//!
//! | Setting | |
//! | --- | --- |
//! | `temper A E C` | attack, expand and civilize (-1 to 1), in place of the leader's in `@LEADERS` |
//! | `target K V` | armies are drawn to the K nearest objective cities of its enemies, with a worth of V, 1 to 99 (`native_ai::target`) |

use crate::WorldState;
use tot_kit::SaveFile;

/// The policy's name, and the first line of a sheet.
pub const POLICY: &str = "character-1";

/// Our own sheets. No name or text of an installation is in them.
const SHEETS: [&str; 1] = [include_str!("character/fall-of-rome.txt")];

/// City flags of an objective and of a major objective.
const OBJECTIVES: u32 = 0x1400_0000;

/// The three traits of a leader, each -1 to 1.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Temper {
    pub attack: i8,
    pub expand: i8,
    pub civilize: i8,
}

/// Enemy objective cities that armies are drawn to: how many, and how strongly.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Targets {
    pub count: u8,
    pub worth: i8,
}

/// The settings of one civ; what is `None` is as in `original-units-1`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Character {
    pub temper: Option<Temper>,
    pub target: Option<Targets>,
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

    /// The civ the settings were written for is gone from its slot.
    pub(crate) fn forget(&mut self, civ: u8) {
        self.0[usize::from(civ & 7)] = Character::default();
    }

    /// For the checksum; `None` for a game without characters, whose fingerprint stays as it was.
    pub(crate) fn digest(&self) -> Option<String> {
        (*self != Self::default()).then(|| format!("{:?}", self.0))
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
        let sheets = SHEETS.iter().map(|text| Self::parse(text));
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
            ["target", k, v] => {
                let count = k.parse().ok().filter(|k| (1..=16).contains(k));
                let worth = v.parse().ok().filter(|v| (1..=99).contains(v));
                let (Some(count), Some(worth)) = (count, worth) else {
                    return Err(
                        "target has a number of cities, 1 to 16, and a worth, 1 to 99".into(),
                    );
                };
                if character.target.replace(Targets { count, worth }).is_some() {
                    return Err("a second target for this civ".into());
                }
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

impl WorldState {
    /// The traits of a civ with a temper of its own.
    pub(crate) fn temper(&self, civ: usize) -> Option<Temper> {
        self.cast.of(civ).temper
    }
}

#[cfg(test)]
mod tests;
