//! Byte `+0x0b` of a unit: the civs that have noticed it, kept as the original keeps it.
//!
//! It is a memory, not a question of who looks now. A step clears it for the units that move (`0x56adfe`, called at
//! `0x54fd72`) and marks, on land, the owner of the city or units there (`0x56aebe` at `0x54fd8c`); then the look-about `0x41f704`
//! ([`crate::refresh`]) marks the mover for those beside it and those it sees for the mover's civ. A unit that stands still
//! stays noticed when the others have left. One that is put elsewhere without a step is cleared too, an envoy sent home or a
//! paratrooper, but not one that is airlifted; a new one begins at 0 (`0x56a4f9`). A unit that changes sides, by a bribe, a
//! revolt or a civil war, keeps the byte, and a bribed one is noticed by those it left (`0x4a855f`).
//!
//! Kept only in a game where this policy plays a civ. Where it lends its unit AI to a person's automated Settlers alone, the
//! byte is answered as before, by who sees the tile now, so that older saved games go on as they did.
use super::{NativeAi, UnitMemory};
use crate::WorldState;

impl WorldState {
    pub(super) fn keeps_noticed(&self) -> bool {
        self.native_ai
            .as_ref()
            .is_some_and(|ai| self.keeps_noticed_in(ai))
    }

    /// A person's civ is lent to the policy for its automated units ([`super::automated`]); it alone does not count.
    pub(super) fn keeps_noticed_in(&self, ai: &NativeAi) -> bool {
        ai.civs & !self.human_mask != 0
    }

    /// The civs that have noticed the unit.
    pub(crate) fn noticed_by(&self, rules: &tot_kit::Rules, unit: usize) -> u8 {
        let kept = self
            .native_ai
            .as_ref()
            .filter(|ai| self.keeps_noticed_in(ai));
        self.noticed_in(rules, kept.map(|ai| &ai.units[..]), unit)
    }

    /// The same where the state is out of the world, as during a run of the unit AI: `kept` is its memory of the units, or
    /// none where the byte is not kept.
    pub(super) fn noticed_in(
        &self,
        rules: &tot_kit::Rules,
        kept: Option<&[UnitMemory]>,
        unit: usize,
    ) -> u8 {
        let id = self.units[unit].id;
        match kept {
            Some(units) => units
                .get(unit)
                .filter(|m| m.id == id)
                .map_or(0, |m| m.noticed),
            None => self.watchers(rules, unit),
        }
    }

    /// The civs that see the unit's tile now.
    pub(crate) fn watchers(&self, rules: &tot_kit::Rules, unit: usize) -> u8 {
        let u = &self.units[unit];
        (1..8u8)
            .filter(|&civ| civ != u.owner && self.sees_now(rules, civ, u.x, u.y))
            .fold(0, |mask, civ| mask | 1 << civ)
    }

    pub(crate) fn set_noticed(&mut self, unit: usize, civs: u8) {
        if self.keeps_noticed() && self.units[unit].id != 0 && civs != self.memory_of(unit).noticed
        {
            self.memory_mut(unit).noticed = civs;
        }
    }

    /// More civs notice the unit, where the game keeps who has.
    pub(crate) fn add_noticed(&mut self, unit: usize, civs: u8) {
        if self.keeps_noticed() {
            let noticed = self.memory_of(unit).noticed;
            self.set_noticed(unit, noticed | civs);
        }
    }

    /// `0x56ae5b`: one civ notices the unit, unless it is its own.
    pub(crate) fn notice(&mut self, unit: usize, civ: u8) {
        if civ < 8 && self.units[unit].owner != civ {
            self.add_noticed(unit, 1 << civ);
        }
    }

    /// Whom a unit that comes to a tile finds there (local `-0x40` of the step `0x54c69b`): the city's owner, else that of
    /// the units; nobody at sea, and nobody on bare ground, whoever holds it (`0x570599`).
    pub(crate) fn ground_owner(&self, x: u16, y: u16) -> Option<u8> {
        if !self.keeps_noticed() {
            return None;
        }
        let i = self.map.stored_index(x, y)?;
        if self.map.terrain[i] == crate::movement::OCEAN_TERRAIN {
            return None;
        }
        self.holder_at(i)
    }

    /// `0x570599`: the owner of the city on a tile, else of the units there.
    pub(crate) fn holder_at(&self, tile: usize) -> Option<u8> {
        let unit = || self.units_on(tile).next().map(|u| self.units[u].owner);
        self.city_owner_at(tile).or_else(unit)
    }

    /// The live units on a tile.
    fn units_on(&self, tile: usize) -> impl Iterator<Item = usize> + '_ {
        let there =
            move |u: &crate::Unit| u.id != 0 && self.map.stored_index(u.x, u.y) == Some(tile);
        (0..self.units.len()).filter(move |&k| there(&self.units[k]))
    }

    /// `0x41f510`: the civ is shown what is on a tile. A city there shows itself, not its units.
    pub(crate) fn shown(&mut self, tile: usize, civ: u8) {
        if self.keeps_noticed() && self.city_owner_at(tile).is_none() {
            for unit in self.units_on(tile).collect::<Vec<_>>() {
                self.notice(unit, civ);
            }
        }
    }

    /// The units have stepped onto ground of `owner`.
    pub(crate) fn stepped_unnoticed(&mut self, units: &[usize], owner: Option<u8>) {
        for &unit in units {
            self.set_noticed(unit, 0);
            if let Some(owner) = owner {
                self.notice(unit, owner);
            }
        }
    }
}
