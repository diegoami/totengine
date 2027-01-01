//! What the unit AI's kernels read of the world, under the original's names, and who answers for its
//! callees: the tile bits shown for a decision, the type and terrain bytes, the [`Answers`].

use crate::ai_ferry::compose::{Callees, ComposeInputs};
use crate::ai_ferry::settler::TerrainBytes;
use crate::ai_ferry::strike::{Defender, StrikeCallees, StrikeType};
use crate::ai_ferry::AiSlot;
use crate::combat::ATTR_VETERAN;
use crate::events::EventEngine;
use crate::movement::{NEIGHBOURS, OCEAN_TERRAIN};
use crate::rng::{GameRng, OrigRng};
use crate::WorldState;
use std::cell::Cell;
use std::collections::BTreeMap;
use tot_kit::Rules;

/// The tile's unit bit (byte `+1`).
const UNITS_HERE: u8 = 1;

/// The rules' bytes the kernels take as tables; the same for every unit of a visit.
pub(super) struct Bytes {
    pub types: BTreeMap<u8, StrikeType>,
    pub holds: BTreeMap<u8, i32>,
    /// `0x5d11f0`, `0x5d11f1` and `0x5d11f2` of the terrains.
    pub terrain: [[i8; 16]; 3],
    pub work: Vec<TerrainBytes>,
    pub fertile_land: [i16; 256],
    pub expansion: [i8; 21],
    /// The active map's landing row `0x66f8c6`: the terrain table's last column (loader `0x41440b`),
    /// -2 for a terrain the rules close to units and -1 for the others, the ocean among them. Version 1.1
    /// reads that column of the first eleven rows only (`0x4142fa`); a scenario's twelfth terrain is closed
    /// here when its rules say so, as in the route search (engine policy).
    pub landing: [i8; 16],
    /// The seed `0x6705a8` of the map's resources.
    pub seed: u16,
}

/// The terrain bytes that a question about irrigating or mining a tile reads (`0x56cf7a`): the last two are the
/// governments from which a computer does it, not the turns the work takes. The rows are those of the map on which
/// `ground` begins ([`crate::several_maps::ground_of`]).
pub(super) fn work_bytes(rules: &Rules, ground: usize) -> Vec<TerrainBytes> {
    let Some(terrain) = rules.section("TERRAIN") else {
        return Vec::new();
    };
    crate::terrain_work::terrain_rows_from(rules, ground)
        .into_iter()
        .zip(terrain.rows.iter().skip(ground))
        .enumerate()
        .map(|(i, (work, row))| {
            let minimum = |field| {
                row.get::<usize>(field)
                    .and_then(|value| value.trim().parse::<i8>().ok())
                    .unwrap_or(0)
            };
            [
                rules
                    .terrain_yield(ground + i, crate::yields::TRADE)
                    .unwrap_or(0) as i8,
                work.results[0],
                work.results[1],
                work.turns[0] as i8,
                minimum(9),
                minimum(13),
            ]
        })
        .collect()
}

impl Bytes {
    /// With the terrain table the original has in place while a unit of the map is ordered (`0x56e2c3`).
    pub fn on(rules: &Rules, ground: usize) -> Self {
        let byte = |v: Option<u32>| i32::from(v.unwrap_or(0) as u8 as i8);
        let mut out = Bytes {
            types: BTreeMap::new(),
            holds: BTreeMap::new(),
            terrain: [[0; 16]; 3],
            work: Vec::new(),
            fertile_land: [0; 256],
            expansion: [0; 21],
            landing: [0; 16],
            seed: 0,
        };
        for t in 0..rules.unit_names().len().min(256) {
            out.types.insert(
                t as u8,
                StrikeType {
                    attack: byte(rules.unit_attack(t)),
                    defense: byte(rules.unit_defense(t)),
                    // The strike block divides by it; a type that costs nothing counts as 1.
                    cost: byte(rules.unit_cost(t)).max(1),
                    flags: rules.unit_flags(t).unwrap_or(0) as u8,
                    fuel: byte(rules.unit_range(t)),
                    domain: i32::from(rules.unit_domain(t).unwrap_or(0) as i8),
                },
            );
            out.holds.insert(t as u8, byte(rules.unit_hold(t)));
        }
        for t in 0..16 {
            out.terrain[0][t] = rules.terrain_move_cost(ground + t).unwrap_or(0) as i8;
            out.terrain[1][t] = rules.terrain_defense(ground + t).unwrap_or(0) as i8;
            out.terrain[2][t] = rules.terrain_yield(ground + t, 0).unwrap_or(0) as i8;
        }
        out.work = work_bytes(rules, ground);
        for (t, byte) in out.landing.iter_mut().enumerate() {
            // The original leaves the rows past the ocean's at 0.
            *byte = match crate::terrain_work::impassable(rules, ground + t) {
                true => -2,
                false if t <= usize::from(OCEAN_TERRAIN) => -1,
                false => 0,
            };
        }
        out
    }

    #[cfg(test)]
    pub fn of(rules: &Rules) -> Self {
        Self::on(rules, 0)
    }

    /// The original's generated land and leader tables projected over the live world.
    pub fn for_visit(rules: &Rules, world: &WorldState, unit: usize) -> Self {
        let ground = crate::several_maps::ground_of(world.units[unit].y);
        let mut bytes = Self::on(rules, ground);
        bytes.seed = (world.map).seed(crate::several_maps::map_of(world.units[unit].y));
        if rules.unit_role(usize::from(world.units[unit].type_id)) == Some(5) {
            bytes.fertile_land = crate::restart::fertile_landmass_tiles(world);
            bytes.expansion = crate::restart::leader_rows(rules).map(|row| row.trait_expand);
            // The row the unit will ask for is its leader's.
            let civ = usize::from(world.units[unit].owner);
            let row = usize::try_from(world.ai_state.leader_ids[civ & 7]).ok();
            if let (Some(t), Some(row)) = (
                world.temper(civ),
                row.and_then(|r| bytes.expansion.get_mut(r)),
            ) {
                *row = t.expand;
            }
        }
        bytes
    }
}

impl WorldState {
    /// Run `ask` with every tile's unit bit telling the truth, then put the stored bits back.
    ///
    /// The kernels, the route search and the go-home routine read that bit (`0x57054f`), and ordinary
    /// moves do not keep it. Correcting it for good would change every fingerprint, and changing the
    /// readers would change people's Go To; so the live units answer for the length of one question.
    /// Of what acts on the world only the strategy pass runs inside: a bit it changed stays changed.
    pub(super) fn asking_live_units<T>(&mut self, ask: impl FnOnce(&mut Self) -> T) -> T {
        let kept = std::mem::take(&mut self.map.improvements);
        let mut shown: Vec<u8> = kept.iter().map(|bits| bits & !UNITS_HERE).collect();
        for u in self.units.iter().filter(|u| u.id != 0) {
            if let Some(tile) = self.map.stored_index(u.x, u.y) {
                shown[tile] |= UNITS_HERE;
            }
        }
        self.map.improvements = shown.clone();
        let answer = ask(self);
        // Nearly every question leaves the squares alone.
        if self.map.improvements == shown {
            self.map.improvements = kept;
            return answer;
        }
        let stored = kept.into_iter().zip(shown);
        for (bits, (kept, shown)) in self.map.improvements.iter_mut().zip(stored) {
            if (*bits ^ shown) & UNITS_HERE == 0 {
                *bits = *bits & !UNITS_HERE | kept & UNITS_HERE;
            }
        }
        answer
    }

    /// The whole movement allowance `0x568da2` and the spent movement `+0x0a`, in thirds.
    pub(super) fn movement_spent(&self, rules: &Rules, unit: usize) -> (u8, u8) {
        let u = &self.units[unit];
        let whole = self.movement_allowance(rules, usize::from(u.type_id), u.owner, u.damage);
        let byte = |v: u32| v.min(255) as u8;
        (byte(whole), byte(whole.saturating_sub(u.moves_left)))
    }

    /// The tables of the composed blocks for `unit` of `me` on `landmass`.
    pub(super) fn compose_inputs(
        &self,
        rules: &Rules,
        bytes: &Bytes,
        unit: usize,
        landmass: usize,
        pair: [i8; 8],
    ) -> ComposeInputs {
        let u = &self.units[unit];
        let (me, t) = (usize::from(u.owner) & 7, usize::from(u.type_id));
        ComposeInputs {
            terrain_bytes: bytes.terrain,
            landing: bytes.landing,
            work: bytes.work.clone(),
            types: bytes.types.clone(),
            holds: bytes.holds.clone(),
            reputation: self.ai_state.reputation,
            pair,
            // `0x60765b` is the mask of the humans, `0x607658` the difficulty and `0x5f68bd` the
            // government; the kernels name them after what their replays knew.
            present: self.human_mask,
            b658: self.difficulty,
            counts: std::array::from_fn(|c| self.ai_state.city_landmasses[c][landmass]),
            civ_byte: self.governments,
            limit: bytes.fertile_land[landmass],
            mark: self.ai_state.landmass_flags[me][landmass],
            game_word: self.research_settings.flags,
            option_word: self.ai_state.scenario_flags.unwrap_or(0),
            rules_word: self.game_flags,
            // No network game, and the word its games use.
            b652: 0,
            w31bc: 0,
            // Read for ships only.
            water: 0,
            move_unit: self.movement_parts(rules) as i32,
            moves: u.moves_left as i32,
            allowance: self.movement_spent(rules, unit).0,
            domain: rules.unit_domain(t).unwrap_or(0) as i8,
            role_byte: rules.unit_role(t).unwrap_or(0) as i8,
        }
    }
}

/// The engine's answers to the kernels: draws from the block's generator, everything else from the
/// world.
pub(super) struct Answers<'a> {
    pub rng: &'a mut OrigRng,
    pub ai_notes: &'a [AiSlot],
    /// A local read before any write; the run's result is then thrown away.
    pub missing: Cell<Option<u32>>,
    /// Plan notes the odds routine wrote for a defender's civ ([`crate::combat::AttackOdds`]).
    pub submarine_notes: Vec<(u8, (i32, i32))>,
    /// Units asked for (`0x4a7eb3`), and those bribed: the owner it had, its type and slot.
    pub asked: u64,
    pub bribed: Vec<(u8, usize, usize)>,
    pub events: Option<&'a mut EventEngine>,
}

impl StrikeCallees for Answers<'_> {
    fn rand(&mut self, low: i32, high: i32) -> i32 {
        let value = self.rng.next_between(low, high);
        #[cfg(test)]
        super::tests::land_whole::record_draw(low, high, value);
        value
    }

    fn defender(&mut self, world: &WorldState, rules: &Rules, head: i32, unit: usize) -> Defender {
        let none = Defender {
            slot: -1,
            hp_a: 0,
            hp_b: 0,
            flags: 0,
            orders: 0,
        };
        let Some(h) = usize::try_from(head).ok().and_then(|h| world.units.get(h)) else {
            return none;
        };
        let Some(mut slot) = world.defender_against(rules, unit, (h.x, h.y)) else {
            return none;
        };
        // For land units alone at sea the routine answers the unit it was asked about (`0x53fa43`), here
        // the one the block stands at and in a battle the head.
        let lone = rules.unit_domain(usize::from(world.units[slot].type_id)) == Some(0)
            && world.map.terrain_at(h.x, h.y) == Some(OCEAN_TERRAIN);
        if lone {
            slot = head as usize;
        }
        let d = &world.units[slot];
        let whole = rules.unit_hits(usize::from(d.type_id)).unwrap_or(1) as i32 * 10;
        Defender {
            slot: slot as i32,
            hp_a: whole,
            hp_b: (whole - i32::from(d.damage)).max(0),
            // The block reads the veteran bit alone.
            flags: if d.veteran { ATTR_VETERAN } else { 0 },
            orders: d.orders,
        }
    }

    fn odds(&mut self, world: &WorldState, rules: &Rules, unit: usize, direction: i32) -> i32 {
        let u = &world.units[unit];
        let (dx, dy) = NEIGHBOURS[direction as usize & 7];
        let Some(to) = world.offset_tile(u.x, u.y, dx, dy) else {
            return 0;
        };
        // The defender was chosen just before, so there is one.
        let Some(odds) = world.attack_odds(rules, unit, to) else {
            return 0;
        };
        if let Some(d) = odds.defender.filter(|_| odds.submarine_note) {
            let at = (i32::from(to.0), i32::from(to.1));
            self.submarine_notes.push((world.units[d].owner, at));
        }
        #[cfg(test)]
        super::tests::visits_live::path(|| {
            format!("odds{direction}:{}:{:?}", odds.value, odds.defender)
        });
        odds.value
    }

    fn note(&mut self, civ: i32, (x, y): (i32, i32), map: i32) -> i32 {
        WorldState::ai_slot_value(civ, x, y, map, 0, self.ai_notes)
    }
}

impl Callees for Answers<'_> {
    fn missing(&self, off: u32) -> i32 {
        if self.missing.get().is_none() {
            self.missing.set(Some(off));
        }
        0
    }

    fn bribe(&mut self, world: &mut WorldState, rules: &Rules, target: usize, civ: u8) {
        self.asked += 1;
        let u = &world.units[target];
        let (owner, kind, at) = (u.owner, usize::from(u.type_id), (u.x, u.y));
        if u.id != 0
            && owner != civ
            && world.computer_bribes(rules, self.events.as_deref_mut(), civ, at)
        {
            self.bribed.push((owner, kind, target));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A character's Settlers read its own bent for expansion in their leader's row, and no other row changes.
    #[test]
    fn settlers_ask_for_the_temper_of_their_civ() {
        let c = crate::native_ai::tests::campaign(1, 1);
        let (rules, mut w) = (&c.game.rules, c.game.world.clone());
        let settler = |u: &crate::Unit| u.id != 0 && rules.unit_role(u.type_id.into()) == Some(5);
        let unit = w.units.iter().position(settler).unwrap();
        let civ = usize::from(w.units[unit].owner);
        let row = w.ai_state.leader_ids[civ] as usize;
        let leaders = Bytes::for_visit(rules, &w, unit).expansion;
        let bent = if leaders[row] == 1 { -1 } else { 1 };
        let sheet = |civ| {
            let text = format!("character-1\nscenario 0000000000000000\n{civ} temper 0 {bent} 0");
            crate::character::Sheet::parse(&text).unwrap().cast
        };
        w.cast = sheet(civ);
        let mut wanted = leaders;
        wanted[row] = bent;
        assert_eq!(Bytes::for_visit(rules, &w, unit).expansion, wanted);
        w.cast = sheet(civ % 7 + 1);
        assert_eq!(Bytes::for_visit(rules, &w, unit).expansion, leaders);
    }

    /// A computer irrigates plains from the first government on, though the work takes five turns.
    #[test]
    fn work_bytes_for_a_hungry_city_end_with_the_governments() {
        let rules = tot_kit::parse_rules(
            "@TERRAIN\nDesert, 1,2, 1,1,0, yes, 1, 5, 5, yes, 1, 5, 3, Pln,no,\n\
             Plains, 1,2, 1,1,0, yes, 1, 5, 1, For, 0,15, 0, Grs,no,\n",
        );
        let work = work_bytes(&rules, 0);
        assert_eq!((work[0][4], work[0][5]), (5, 3));
        assert_eq!((work[1][1], work[1][3], work[1][4]), (-2, 5, 1));
        assert_eq!((work[1][2], work[1][5]), (3, 0));
        assert!(work_bytes(&tot_kit::parse_rules("@COSMIC\n3\n"), 0).is_empty());
    }
}
