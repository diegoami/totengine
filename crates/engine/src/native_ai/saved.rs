//! A scenario's save as the start of `original-units-1`: what the original's loader puts back of the computer
//! civs' plans, and why some scenarios are refused (decision 0010, slice E11).
//!
//! The save holds each civ's whole record as it stood in memory at `0x5f68a0 + 3348 * civ`, and each unit's 40
//! bytes. So nothing has to be made up: the strategy pass's tables, the notes and plan notes, the counters
//! and turn stamps between two civs, the liked governments, the Senate's die, the patience with a person, and
//! of a unit its mission, last step, refusals and marks are the save's own (static: the record's layout is the
//! one the probes of these routines use).
//!
//! Not in the save, and begun as in a new game: the AI's generator (its own stream here), the search maps, and
//! the policy's own count of units.

use super::{NativeAi, UnitMemory};
use crate::ai_ferry::AiSlot;
use crate::WorldState;
use tot_kit::sav::{CIV_PROPS_STRIDE, OFF_CIV_PROPS};
use tot_kit::{Rules, SaveFile};

/// Offsets in a civ's record.
const DIE: usize = 0x1e;
const WONDERS: usize = 0x1f;
const PATIENCE: usize = 0x27;
const PAIR: usize = 0x50;
const MILITARY_UNITS: usize = 0x6e;
const SHIPS: usize = 0x72;
const ATTACK_DEFENCE: usize = 0x76;
const ATTACK: usize = 0x78;
const TYPES: usize = 0xe0;
const BUILDING: usize = 0x180;
const MILITARY: usize = 0x1d0;
const STRENGTH: usize = 0x3d0;
const SIZES: usize = 0x6d0;
const CARAVANS: usize = 0x7d0;
const POLICY: usize = 0x9d0;
const LIKED: usize = 0xad2;
const STAMPS: usize = 0xae0;
const NOTES: usize = 0xb12;
const PLANS: usize = 0xc92;

/// The bits of word `+6` the block keeps ([`UnitMemory::flags`]).
const MARKS: u16 = 0x38b;

/// Why this policy cannot play a scenario, on all maps of it or on the first alone, or `None`. On all maps it can
/// unless its units would travel between them; how the original's do is not in play yet.
pub fn scenario_blocker(sav: &SaveFile, rules: &Rules, all_maps: bool) -> Option<String> {
    if !crate::scenario::is_scenario_file(sav) && !crate::scenario::is_scenario_save(sav) {
        return Some("it is a saved game without a scenario, which nobody has checked".into());
    }
    let maps = sav.maps.len();
    // Cities alone, as Napoleon I keeps them for its script, take no part in the war.
    if maps < 2 || crate::scenario::lives_elsewhere(sav).0 == 0 {
        return None;
    }
    let why = match (all_maps, crate::ai::worlds::joined(rules, maps)) {
        (true, false) => return None,
        (true, true) => "it leaves its units on their own map here",
        (false, _) => "this game would be on the first alone",
    };
    Some(format!(
        "it has {maps} maps the original's AI goes about on, and {why}"
    ))
}

/// [`scenario_blocker`], and for a save of a scenario why its round cannot go on with `human` in the seat: with
/// a fresh turn the civs before the person would play theirs twice.
pub fn seat_blocker(
    sav: &SaveFile,
    rules: &Rules,
    events: Option<&tot_kit::EventFile>,
    human: u8,
    all_maps: bool,
) -> Option<String> {
    let fresh = crate::human::ScenarioStartMode::FreshTurn;
    scenario_blocker(sav, rules, all_maps).or_else(|| {
        let restarts = crate::scenario::is_scenario_save(sav)
            && crate::scenario::start_mode(sav, rules, events, human) == fresh;
        restarts.then(|| RESTARTS.into())
    })
}

pub(crate) const RESTARTS: &str = "its saved turn cannot go on from this seat";

struct Record<'a>(&'a [u8]);

impl Record<'_> {
    fn word(&self, at: usize) -> u16 {
        u16::from_le_bytes([self.0[at], self.0[at + 1]])
    }

    fn bytes<const N: usize>(&self, at: usize) -> [u8; N] {
        self.0[at..at + N].try_into().unwrap()
    }

    fn words<const N: usize>(&self, at: usize) -> [u16; N] {
        std::array::from_fn(|i| self.word(at + 2 * i))
    }

    fn notes<const N: usize>(&self, at: usize) -> [AiSlot; N] {
        std::array::from_fn(|i| {
            let at = at + 8 * i;
            AiSlot {
                x: self.word(at) as i16,
                y: self.word(at + 2) as i16,
                map: self.word(at + 4) as i16,
                kind: self.0[at + 6] as i8,
                value: self.0[at + 7] as i8,
            }
        })
    }
}

impl WorldState {
    /// A note of the file in a game on all maps: its place says its map by itself.
    fn placed(&self, note: AiSlot) -> AiSlot {
        let map = usize::try_from(note.map).unwrap_or(0);
        match u16::try_from(note.y) {
            Ok(y) if (1..self.map.maps()).contains(&map) => AiSlot {
                y: crate::several_maps::row_on(map, y) as i16,
                map: 0,
                ..note
            },
            _ => note,
        }
    }

    /// Begin the policy's block with what `save`, the bytes of the booted scenario, holds.
    pub(crate) fn take_over_plans(&mut self, save: &[u8], sav: &SaveFile) {
        let mut ai = NativeAi::new(self.rng_seed as u32);
        for civ in 0..8u8 {
            let c = usize::from(civ);
            let at = OFF_CIV_PROPS + CIV_PROPS_STRIDE * c;
            let Some(record) = save.get(at..at + CIV_PROPS_STRIDE) else {
                continue;
            };
            let r = Record(record);
            let t = &mut ai.tables[c];
            t.policy = r.bytes(POLICY);
            t.caravans = r.bytes(CARAVANS);
            t.sizes = r.bytes(SIZES);
            t.military = r.words(MILITARY);
            t.strength = r.words(STRENGTH);
            t.wonders = r.bytes(WONDERS);
            // The record has the original's 80; the next pass counts them all.
            t.types[..80].copy_from_slice(&r.bytes::<80>(TYPES));
            t.building[..80].copy_from_slice(&r.bytes::<80>(BUILDING));
            t.military_units = r.word(MILITARY_UNITS);
            t.ships = r.word(SHIPS);
            t.attack = r.word(ATTACK);
            t.attack_defence = r.word(ATTACK_DEFENCE);
            t.notes = r.notes(NOTES).map(|n| self.placed(n));
            let plans = &mut ai.plans[c];
            plans.notes = r.notes(PLANS).map(|n| self.placed(n));
            plans.pair = r.bytes::<8>(PAIR).map(|b| b as i8);
            plans.stamps = r.words::<8>(STAMPS).map(|w| w as i16);
            ai.passes[c].liked = r.words::<7>(LIKED).map(|w| w as i16);
            ai.senate[c] = record[DIE];
            ai.patience[c] = record[PATIENCE] as i8;
            // It is this turn's civ, so its next pass finds its own tables.
            ai.tribes[c] = (self.tribe_mark(civ), self.turn);
            if civ != 0 && !self.is_human(civ) && self.civ_alive(civ) {
                ai.civs |= 1 << civ;
            }
        }
        for (slot, unit) in self.units.iter().enumerate().filter(|(_, u)| u.id != 0) {
            let Some(raw) = sav.units.get(slot).map(|u| &u.raw) else {
                continue;
            };
            *ai.memory(slot, unit.id) = UnitMemory {
                id: unit.id,
                flags: u16::from_le_bytes([raw[6], raw[7]]) & MARKS,
                step: raw[0x0d],
                mission: raw[0x0e],
                wait: raw[0x10],
                noticed: raw[0x0b],
            };
        }
        self.native_ai = Some(Box::new(ai));
        self.first_attitudes();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A note of the file lies on its map in a game on all maps, and stays as it is in one on the first.
    #[test]
    fn a_note_keeps_its_map() {
        let note = |map: i16, y: i16| AiSlot {
            x: 7,
            y,
            map,
            kind: 0x15,
            value: 3,
        };
        let mut w = crate::boot(&crate::tests_support::synthetic_save(), 0);
        assert_eq!(w.placed(note(2, 9)), note(2, 9));
        w.map.terrain = w.map.terrain.repeat(3);
        assert_eq!(w.map.maps(), 3);
        assert_eq!(w.placed(note(2, 9)), note(0, 2 * 1024 + 9));
        for same in [note(0, 9), note(3, 9), note(-1, 9), note(1, -1)] {
            assert_eq!(w.placed(same), same);
        }
    }
}
