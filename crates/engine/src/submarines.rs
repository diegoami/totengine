//! Submarines nobody sees: a foreign unit is shown where its tile is in sight and the unit itself has been noticed (byte
//! `+0x0b`, `0x466ad6..0x466b2e`), and the look-about `0x41f704` does not notice every submarine (type flag 8):
//!
//! * a neighbour sees one that is alone on its tile only with type flag `0x4000`, and any with company (`0x41fe3b..0x41fe9b`);
//! * from two tiles off a stack is not seen whose first unit is one (`0x420352`); nor does a city tell of it (`0x41fb52`).
//!
//! One that has been noticed stays so until it moves. A person's unit that steps onto an unseen one stops without a fight,
//! its orders gone and its movement kept, and has found it (`0x54d4df..0x54d5e3`); a computer's fights at once.
//!
//! With [`crate::player::FAR_SIGHT`]; without it every submarine in sight is shown. In a city they are shown as before.
use crate::player::FAR_SIGHT;
use crate::WorldState;
use tot_kit::Rules;

const SUBMARINE: u32 = 8;
const FINDS_SUBMARINES: u32 = 0x4000;

impl WorldState {
    /// Whether `unit`, on a tile in the civ's sight, is a submarine it does not see.
    pub(crate) fn hides(&self, rules: &Rules, civ: u8, unit: usize) -> bool {
        let flags = |u: usize| {
            rules
                .unit_flags(usize::from(self.units[u].type_id))
                .unwrap_or(0)
        };
        let me = &self.units[unit];
        let (at, bit) = ((me.x, me.y), 1u8 << (civ & 7));
        if self.corrections & FAR_SIGHT == 0 || me.owner == civ {
            return false;
        }
        if !rules.types_with_flag(SUBMARINE.trailing_zeros())(me.type_id) {
            return false;
        }
        let found = |f: &(u32, (u16, u16), u8)| (f.0, f.1) == (me.id, at) && f.2 & bit != 0;
        if self.found_submarines.iter().any(found) || self.original_city_at(at.0, at.1).is_some() {
            return false;
        }
        let stack = self.tile_stack(at.0, at.1);
        if flags(stack[0]) & SUBMARINE == 0 {
            return false;
        }
        let near = |u: &crate::Unit| u.id != 0 && u.owner == civ && self.adjacent((u.x, u.y), at);
        let alone = stack.len() == 1;
        !(0..self.units.len())
            .any(|u| near(&self.units[u]) && (!alone || flags(u) & FINDS_SUBMARINES != 0))
    }

    /// The civ keeps in mind the submarines it sees now, and those that have moved are forgotten. `seen` has the squares that
    /// the civ sees.
    pub(crate) fn note_submarines(&mut self, rules: &Rules, civ: u8, seen: &[bool]) {
        if self.corrections & FAR_SIGHT == 0 {
            return;
        }
        let units = &self.units;
        let there =
            |f: &(u32, (u16, u16), u8)| units.iter().any(|u| (u.id, (u.x, u.y)) == (f.0, f.1));
        let mut found = std::mem::take(&mut self.found_submarines);
        found.retain(there);
        self.found_submarines = found;
        let submarine = rules.types_with_flag(SUBMARINE.trailing_zeros());
        for unit in 0..self.units.len() {
            let u = &self.units[unit];
            if u.id != 0
                && u.owner != civ
                && submarine(u.type_id)
                && match self.map.stored_index(u.x, u.y) {
                    Some(tile) => seen[tile],
                    None => self.sees_now(rules, civ, u.x, u.y),
                }
                && !self.hides(rules, civ, unit)
            {
                self.find_submarine(unit, civ);
            }
        }
    }

    fn find_submarine(&mut self, unit: usize, civ: u8) {
        let u = &self.units[unit];
        let (id, at, bit) = (u.id, (u.x, u.y), 1u8 << (civ & 7));
        match self
            .found_submarines
            .iter_mut()
            .find(|f| (f.0, f.1) == (id, at))
        {
            Some(found) => found.2 |= bit,
            None => self.found_submarines.push((id, at, bit)),
        }
    }

    /// The submarine that a person's unit would run into on `to` without having seen it.
    pub(crate) fn unseen_ahead(&self, rules: &Rules, civ: u8, to: (u16, u16)) -> Option<usize> {
        if !self.is_human(civ) || self.corrections & FAR_SIGHT == 0 {
            return None;
        }
        match self.tile_stack(to.0, to.1)[..] {
            [one] if self.hides(rules, civ, one) => Some(one),
            _ => None,
        }
    }

    /// A person's unit runs into a submarine it had not seen: it stops there, and the submarine is found.
    pub(crate) fn runs_into(&mut self, rules: &Rules, unit: usize, to: (u16, u16)) -> bool {
        let civ = self.units[unit].owner;
        let Some(found) = self.unseen_ahead(rules, civ, to) else {
            return false;
        };
        self.units[unit].orders = crate::unit_orders::NONE;
        self.find_submarine(found, civ);
        true
    }
}
