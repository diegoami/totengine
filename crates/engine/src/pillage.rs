//! Pillage (#561): the human command (`Shift+P`, Orders > Pillage,
//! `0x548c61`) and the worker it ends in (`0x4a35da`, which the original AI
//! calls directly).
//!
//! The command refuses silently a unit without attack strength or one that is
//! not a land unit, and with a message a city tile and a tile with nothing to
//! destroy. The tile's improvement byte then gives a menu of what can go
//! (farmland, irrigation, mine, airbase, transporter, fortress, railroad,
//! road: [`menu`]); from two entries up the player picks one, with fewer the
//! worker chooses ([`auto_mask`]: partisans take only the road or railroad
//! when there is one, then mine before irrigation, a fortress with its airbase
//! bit, a transporter, the railroad, else the road).
//!
//! A civ pillaging next to another civ's city asks the incident check
//! `0x53aede` (mask `0xe`); the command also calls the treaty-break
//! consequences `0x44af04` for a civ not at war with the city's owner. When
//! the work is done the pillager's and the owner's remembered tile bytes are
//! refreshed (`0x57027a`), the two civs are at war (`0x4545d2` with `0x2000`)
//! and the unit's whole movement is spent (`0x56cddc`).
//!
//! Evidence: `tools/pillage_check.py` (2,400 native contexts, replayed by the
//! tests below), `docs/evidence/README.md` §Pillage. Not ported: the
//! consequences `0x44af04` and the AI note `0x4796d0` (reported by
//! [`Pillaged`], so a caller can see them), the other-map end of a
//! transporter (`0x572cbd`) and the AI's own use of the worker.

use crate::airdrop::Treaty;
use crate::incident::Gate;
use crate::WorldState;
use tot_kit::Rules;

/// The menu ids, which are tile masks, in the order the original lists them.
pub const FARMLAND: u8 = 0x0C;
pub const IRRIGATION: u8 = 0x04;
pub const MINE: u8 = 0x08;
pub const AIRBASE: u8 = 0x42;
pub const TRANSPORTER: u8 = 0x82;
pub const FORTRESS: u8 = 0x40;
pub const RAILROAD: u8 = 0x20;
pub const ROAD: u8 = 0x10;
/// The Partisans' unit type id, which the worker's choice special-cases.
pub const PARTISANS: u8 = 9;
/// The war bit of a diplomacy word.
const WAR: u32 = 0x2000;
const ROAD_BIT: u8 = 0x10;
const RAIL_BIT: u8 = 0x20;

/// What the command's menu offers for a tile's improvement byte
/// (`0x548e5b..0x548fdb`), in order.
pub fn menu(impr: u8) -> Vec<u8> {
    let mut entries = Vec::new();
    match impr & 0x0C {
        0x0C => entries.push(FARMLAND),
        0x04 => entries.push(IRRIGATION),
        0x08 => entries.push(MINE),
        _ => {}
    }
    if impr & 0x42 == 0x42 {
        entries.push(AIRBASE);
    }
    if impr & 0x82 == 0x82 {
        entries.push(TRANSPORTER);
    }
    if impr & 0x42 == 0x40 {
        entries.push(FORTRESS);
    }
    if impr & RAIL_BIT != 0 {
        entries.push(RAILROAD);
    } else if impr & ROAD_BIT != 0 {
        entries.push(ROAD);
    }
    entries
}

/// What the worker destroys when no menu choice was made (`0x4a3700..0x4a3868`):
/// the mask it clears from the tile.
pub fn auto_mask(type_id: u8, impr: u8) -> u8 {
    if type_id == PARTISANS && impr & ROAD_BIT != 0 {
        return if impr & RAIL_BIT != 0 {
            RAIL_BIT
        } else {
            ROAD_BIT
        };
    }
    if impr & 0x0C != 0 {
        return if impr & 8 != 0 { MINE } else { IRRIGATION };
    }
    if impr & 0x40 != 0 {
        return AIRBASE;
    }
    if impr & 0x82 == 0x82 {
        return TRANSPORTER;
    }
    if impr & RAIL_BIT != 0 {
        RAILROAD
    } else {
        ROAD
    }
}

/// What the original AI's pillage block does with a unit.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AiPillage {
    /// The unit stays (exit `0x50b6ad`): the lone unit of a city.
    Stay,
    /// The unit pillages with the worker's own pick (exit `0x50b6a8`).
    Pillage,
    /// The routine goes on (`0x50b4d5`).
    Pass,
}

/// The best neighbour score from which the block no longer pillages or stays.
pub const AI_SCORE_LIMIT: i32 = 99;
/// The move unit `[0x5f5eb8]`: the block pillages with this much movement or
/// less left (thirds).
pub const ONE_MOVE: u32 = 3;
/// The locals of the unit AI `0x50ee31` that its second pillage block
/// (`0x515af3`..`0x515cfa`) reads. The block is a function of these and the
/// world; how the unit AI came by them (thousands of instructions earlier, the
/// nearest city among them) is not ported.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AiPillageFrame {
    /// `ebp-0x168`: the unit's slot.
    pub unit: usize,
    /// `ebp-0x180`: the AI's civ.
    pub civ: u8,
    /// `ebp-0x84`: the city slot the unit AI found nearest, negative for none.
    pub city: i32,
    /// `ebp-0xd0`, `ebp-0xe4`: the tile the block looks at (the unit's own, in
    /// the unit AI).
    pub tile: (i32, i32),
    /// `ebp-0xfc`: the landmass index the civ's city count is read at.
    pub landmass: usize,
    /// `ebp-0x104`: the unit's type id (`0x607c60`); type 9, Partisans, pillages whatever the
    /// improvement.
    pub unit_type: i32,
    /// `ebp-0x128`: set when the unit AI has other business with the unit.
    pub busy: bool,
    /// `ebp-0x178`: the distance the unit AI measured.
    pub distance: i32,
}

/// What a finished pillage leaves for the callers of the routines the engine
/// does not port.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Pillaged {
    /// The mask the worker cleared.
    pub cleared: u8,
    /// The command called the treaty-break consequences `0x44af04(civ, owner,
    /// -1)` for this owner (not ported).
    pub treaty_break: Option<u8>,
    /// The worker called the note writer for the pillager's civilization (`0x4796d0`).
    pub ai_note: bool,
}

impl WorldState {
    /// The original AI's pillage block (`0x509a51` block `0x50b3ca..0x50b4d5`,
    /// [`AiPillage`]) for `unit` whose best neighbour scored `score`: a lone unit
    /// on a city tile with a low score stays; any other unit with at most one
    /// move left, a low score and a human civ's city nearest to it destroys
    /// irrigation, a mine or a fortress it stands on (a road for Partisans) with
    /// the worker's own pick ([`Self::pillage_work`], which does nothing on a
    /// city tile).
    pub fn ai_pillage_block(&self, rules: &Rules, unit: usize, score: i32) -> AiPillage {
        let Some(u) = self.units.get(unit).filter(|u| u.id != 0) else {
            return AiPillage::Pass;
        };
        let Some(i) = self.map.stored_index(u.x, u.y) else {
            return AiPillage::Pass;
        };
        let impr = self.map.improvements[i];
        if impr & 0xC2 == 2
            && self.pillage_tile_owner(i).is_some()
            && score < AI_SCORE_LIMIT
            // `0x56b64b(unit, 2)` counts the units of the tile's stack.
            && self.tile_stack(u.x, u.y).len() <= 1
        {
            return AiPillage::Stay;
        }
        // Everything else, a city tile included, takes the checks of open ground.
        // `0x568f99(unit) > [0x5f5eb8]`: more than one move left.
        if score >= AI_SCORE_LIMIT || u.moves_left > self.movement_parts(rules) {
            return AiPillage::Pass;
        }
        let human_city = self
            .pillage_city(u.x, u.y)
            .is_some_and(|(_, owner)| self.is_human(owner));
        let destroys = impr & 0x4C != 0 || (u.type_id == PARTISANS && impr & 0x10 != 0);
        if human_city && destroys {
            AiPillage::Pillage
        } else {
            AiPillage::Pass
        }
    }

    /// The original AI's second pillage block (`0x50ee31` block
    /// `0x515af3..0x515cfa`) for the unit AI's locals ([`AiPillageFrame`]):
    /// [`AiPillage::Pillage`] when the worker `0x4a35da(unit, 0)` runs and the unit AI
    /// ends for the unit (`0x51b1bb`), else [`AiPillage::Pass`] (`0x515d07`).
    ///
    /// A land unit with an attack and at most one move of allowance
    /// (`0x568da2` not above the move unit) whose nearest city belongs to a
    /// human civ the AI civ is at war with (treaty word bit `0x2000`) pillages
    /// when the tile it looks at has an owner other than the AI civ (the owner
    /// of a tile whose flags are `& 0x82 == 0x82`, `0x5704fa`), or has irrigation, a mine
    /// or a fortress (`& 0x4c`) with the distance under 4, or any of `& 0x5c`
    /// when the civ has no city on the landmass and the distance is under 8,
    /// or the unit's type is 9 (Partisans); unless the unit AI is busy with it.
    ///
    /// Engine policy: a freed or missing city slot reads as owner 0 (the
    /// original reads whatever the record holds).
    pub fn ai_pillage_block_2(&self, rules: &Rules, f: &AiPillageFrame) -> AiPillage {
        let Some(u) = self.units.get(f.unit).filter(|u| u.id != 0) else {
            return AiPillage::Pass;
        };
        // `0x568da2(unit) > [0x5f5eb8]`.
        if self.movement_allowance(rules, usize::from(u.type_id), u.owner, u.damage)
            > self.movement_parts(rules)
        {
            return AiPillage::Pass;
        }
        let Ok(slot) = usize::try_from(f.city) else {
            return AiPillage::Pass;
        };
        let owner = self
            .cities
            .get(slot)
            .filter(|c| c.city_id != 0)
            .map_or(0, |c| (c.owner & 0x0F) as u8);
        // `shl` by the owner byte against the human mask byte: a civ number of 8
        // or more is never a human's.
        if owner > 7 || self.human_mask & (1 << owner) == 0 {
            return AiPillage::Pass;
        }
        if self.diplomacy[usize::from(f.civ & 7)][usize::from(owner & 7)] & WAR == 0 {
            return AiPillage::Pass;
        }
        let t = usize::from(u.type_id);
        if rules.unit_domain(t) != Some(0) || rules.unit_attack(t).unwrap_or(0) as u8 == 0 {
            return AiPillage::Pass;
        }
        let (Ok(x), Ok(y)) = (u16::try_from(f.tile.0), u16::try_from(f.tile.1)) else {
            return AiPillage::Pass;
        };
        let Some(i) = self.map.stored_index(x, y) else {
            return AiPillage::Pass;
        };
        let impr = self.map.improvements[i];
        // `0x5704fa`: the tile's owner (`0x570169`, -1 for the nibble 15) when the
        // flags are `& 0x82 == 0x82`, else -1.
        let tile_owner = (impr & 0x82 == 0x82)
            .then(|| self.pillage_tile_owner(i))
            .flatten();
        let mut pillage = tile_owner.is_some_and(|o| o != f.civ);
        if impr & 0x4C != 0 && f.distance < 4 {
            pillage = true;
        } else if impr & 0x5C != 0 {
            let cities = self.ai_state.city_landmasses[usize::from(f.civ & 7)]
                .get(f.landmass)
                .copied()
                .unwrap_or(0);
            if (cities == 0 && f.distance < 8) || f.unit_type == 9 {
                pillage = true;
            }
        }
        if pillage && !f.busy {
            AiPillage::Pillage
        } else {
            AiPillage::Pass
        }
    }

    /// The nearest city's slot and owner, as the command and the worker read
    /// them (`0x42fffc`).
    fn pillage_city(&self, x: u16, y: u16) -> Option<(usize, u8)> {
        let (slot, _) = self.nearest_city(x, y)?;
        Some((slot, (self.cities[slot].owner & 0x0F) as u8))
    }

    /// The tile's owner nibble, 15 meaning none (`0x570169`).
    fn pillage_tile_owner(&self, i: usize) -> Option<u8> {
        let owner = self.map.owner[i] & 0x0F;
        (owner != 0x0F).then_some(owner)
    }

    /// The command's checks down to the menu (`0x548c61` to `0x548e5b`):
    /// what can be destroyed under `unit`, the entries to pick from when
    /// there are two or more.
    pub fn pillage_menu(&self, rules: &Rules, unit: usize) -> Result<Vec<u8>, &'static str> {
        let u = self
            .units
            .get(unit)
            .filter(|u| u.id != 0)
            .ok_or("no such unit")?;
        let t = usize::from(u.type_id);
        if rules.unit_attack(t).unwrap_or(0) as u8 == 0 {
            return Err("this unit cannot pillage");
        }
        if rules.unit_domain(t) != Some(0) {
            return Err("only land units can pillage");
        }
        let i = self
            .map
            .stored_index(u.x, u.y)
            .ok_or("the unit is off the map")?;
        let impr = self.map.improvements[i];
        // `0x57042e`: city bits with an owner.
        if impr & 0xC2 == 2 && self.pillage_tile_owner(i).is_some() {
            return Err("a city cannot be pillaged");
        }
        // `0x5704fa`: a transporter with an owner.
        let transporter = impr & 0x82 == 0x82 && self.pillage_tile_owner(i).is_some();
        if !transporter && impr & 0x5C == 0 {
            return Err("nothing here can be pillaged");
        }
        Ok(menu(impr))
    }

    /// What the incident check asks before `unit` pillages: its civ is a
    /// human's and the nearest city is another civ's (`0x4a3633..0x4a3694`,
    /// and the command's call before it).
    pub fn pillage_incident(&self, rules: &Rules, unit: usize) -> Option<Gate> {
        let u = self.units.get(unit).filter(|u| u.id != 0)?;
        let (_, owner) = self.pillage_city(u.x, u.y)?;
        (owner != u.owner && self.is_human(u.owner))
            .then(|| self.incident_gate(rules, u.owner, owner))
    }

    /// The command: `choice` is the menu entry the player picked (any of
    /// [`Self::pillage_menu`] when it has two or more entries, else 0 or the
    /// only entry), `sure` the player's yes to the incident question.
    pub fn pillage(
        &mut self,
        rules: &Rules,
        unit: usize,
        choice: u8,
        sure: bool,
    ) -> Result<Pillaged, &'static str> {
        self.pillage_inner(rules, unit, choice, Treaty::Answer(sure), true)
    }

    /// The command as the native probe sees it: the treaty-break consequences
    /// are only reported ([`Pillaged::treaty_break`]), not applied.
    #[cfg(test)]
    pub(crate) fn pillage_command(
        &mut self,
        rules: &Rules,
        unit: usize,
        choice: u8,
        treaty: Treaty,
    ) -> Result<Pillaged, &'static str> {
        self.pillage_inner(rules, unit, choice, treaty, false)
    }

    /// With `consequences`, the break `0x44af04(civ, owner, -1)` runs before the work
    /// (the work then declares the war, as in the original's order).
    fn pillage_inner(
        &mut self,
        rules: &Rules,
        unit: usize,
        choice: u8,
        treaty: Treaty,
        consequences: bool,
    ) -> Result<Pillaged, &'static str> {
        let entries = self.pillage_menu(rules, unit)?;
        let choice = if entries.len() < 2 {
            0
        } else if entries.contains(&choice) {
            choice
        } else {
            return Err("pick one of the listed improvements");
        };
        let (civ, at) = (
            self.units[unit].owner,
            (self.units[unit].x, self.units[unit].y),
        );
        let mut treaty_break = None;
        // The command asks for a city in slot 1 or above only (`0x549046`).
        if let Some((slot, owner)) = self.pillage_city(at.0, at.1) {
            if slot > 0 && owner != civ {
                self.pillage_incident_check(rules, civ, owner, treaty)?;
                if self.diplomacy[usize::from(civ & 7)][usize::from(owner & 7)] & WAR == 0 {
                    treaty_break = Some(owner);
                }
            }
        }
        if let (true, Some(owner)) = (consequences, treaty_break) {
            self.treaty_break_with_cascade(rules, civ, owner, -1);
        }
        let mut out = self.pillage_work(rules, unit, choice, treaty)?;
        out.treaty_break = treaty_break;
        Ok(out)
    }

    /// What a computer's unit does: the worker alone, which picks for itself, without the menu a person is asked and
    /// without the command's tests.
    pub(crate) fn pillage_by_itself(
        &mut self,
        rules: &Rules,
        unit: usize,
    ) -> Result<Pillaged, &'static str> {
        self.pillage_work(rules, unit, 0, Treaty::Answer(true))
    }

    /// The barbarians of older games go by the command, whose menu refuses them where a tile holds several
    /// improvements ([`crate::air::PILLAGERS`]).
    pub(crate) fn pillage_by_barbarian(
        &mut self,
        rules: &Rules,
        unit: usize,
    ) -> Result<Pillaged, &'static str> {
        if self.corrected(crate::air::PILLAGERS) {
            self.pillage_by_itself(rules, unit)
        } else {
            self.pillage(rules, unit, 0, true)
        }
    }

    /// The worker `0x4a35da(unit, choice)`; `choice` 0 lets it pick.
    pub(crate) fn pillage_work(
        &mut self,
        rules: &Rules,
        unit: usize,
        choice: u8,
        treaty: Treaty,
    ) -> Result<Pillaged, &'static str> {
        let (civ, type_id, at) = {
            let u = self
                .units
                .get(unit)
                .filter(|u| u.id != 0)
                .ok_or("no such unit")?;
            (u.owner, u.type_id, (u.x, u.y))
        };
        let city = self.pillage_city(at.0, at.1);
        if let Some((_, owner)) = city {
            if owner != civ && self.is_human(civ) {
                self.pillage_incident_check(rules, civ, owner, treaty)?;
            }
        }
        let i = self
            .map
            .stored_index(at.0, at.1)
            .ok_or("the unit is off the map")?;
        let mask = if choice > 0 {
            choice
        } else {
            auto_mask(type_id, self.map.improvements[i])
        };
        if mask == TRANSPORTER {
            // `0x4a3816`: gone at both ends.
            self.take_transporter_away(at);
        }
        let impr = self.map.improvements[i] & !mask;
        self.map.improvements[i] = impr;
        self.map.road[i] = impr & ROAD_BIT != 0;
        self.map.rail[i] = impr & RAIL_BIT != 0;
        let mut out = Pillaged {
            cleared: mask,
            treaty_break: None,
            ai_note: false,
        };
        if let Some((_, owner)) = city {
            // `0x57027a`: the pillager and the city's owner remember the tile
            // as it is now (civ 0 has no memory).
            for who in [civ, owner] {
                if who != 0 {
                    if let Some(cell) = self
                        .map
                        .known_improvements
                        .get_mut(usize::from(who) - 1)
                        .and_then(|known| known.get_mut(i))
                    {
                        *cell = impr;
                    }
                }
            }
            if civ < 8 && owner < 8 {
                self.treaty_set(civ, owner, WAR);
            }
            out.ai_note = owner != civ;
        }
        if out.ai_note {
            self.with_native_ai_notes(civ, |world, notes| {
                world.note_pillage(rules, notes, civ, at);
            });
        }
        // `0x56cddc`: the whole movement is spent.
        self.units[unit].moves_left = 0;
        Ok(out)
    }

    pub(crate) fn note_pillage(
        &mut self,
        rules: &Rules,
        notes: &mut [crate::ai_ferry::AiSlot; 48],
        civ: u8,
        (x, y): (u16, u16),
    ) {
        // `0x4a3962` passes the mover's owner, position, kind 0 and value 4.
        self.ai_note(
            rules,
            notes,
            i32::from(civ),
            (i32::from(x), i32::from(y)),
            0,
            4,
            0,
            i32::from(civ),
            &[],
        );
    }

    /// The incident check `0x53aede(civ, owner, 0xe)` for a pillage.
    fn pillage_incident_check(
        &self,
        rules: &Rules,
        civ: u8,
        owner: u8,
        treaty: Treaty,
    ) -> Result<(), &'static str> {
        let refused = match treaty {
            #[cfg(test)]
            Treaty::Verdict(refused) => refused,
            Treaty::Answer(sure) => {
                let check = self.incident_check(rules, civ, owner, sure);
                if check.refused {
                    return Err(match check.dialogs.last().copied() {
                        Some("ANNOYALLIED") => "an ally's land cannot be pillaged",
                        Some("OVERRULE") => "the senate overrules the pillage",
                        _ => "a treaty forbids pillaging there",
                    });
                }
                false
            }
        };
        if refused {
            return Err("a treaty forbids pillaging there");
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A probe unit type: (id, domain, moves, attack), as in
    /// `tools/air_units_check.py` and `tools/pillage_check.py`.
    const TYPES: [(u8, u8, u32, u32); 10] = [
        (9, 0, 1, 2),
        (20, 0, 1, 1),
        (21, 0, 1, 4),
        (22, 0, 2, 2),
        (23, 0, 1, 6),
        (24, 0, 1, 0),
        (30, 2, 4, 4),
        (40, 1, 10, 4),
        // One-move ships and flyers of tools/ai_pillage2_check.py.
        (46, 2, 1, 3),
        (47, 1, 1, 3),
    ];

    fn rules() -> Rules {
        let mut text = String::from("@COSMIC\n3 ; Road movement multiplier\n2 ; Trireme\n");
        for row in 2..20 {
            text += &format!("0 ; row {row}\n");
        }
        text += "\n@UNITS\n";
        for id in 0..50u8 {
            let t = TYPES
                .iter()
                .find(|t| t.0 == id)
                .copied()
                .unwrap_or((id, 0, 1, 0));
            text += &format!(
                "Unit{id},nil,{},{},0,{}a,1d,1h,1f,1,1,1,nil,000000000000000\n",
                t.1, t.2, t.3
            );
        }
        text += "\n@TERRAIN\n";
        for _ in 0..11 {
            text += "T,1,1,0,0,0,no,0,0,0,no,0,0,0,no,no\n";
        }
        tot_kit::parse_rules(&text)
    }

    fn list(field: &str) -> Vec<&str> {
        if field == "-" {
            Vec::new()
        } else {
            field.split('+').collect()
        }
    }

    fn number(text: &str) -> i64 {
        text.strip_prefix("0x").map_or_else(
            || text.parse().unwrap(),
            |h| i64::from_str_radix(h, 16).unwrap(),
        )
    }

    fn numbers(field: &str) -> Vec<i64> {
        field.split(',').map(number).collect()
    }

    fn index(x: u16, y: u16) -> usize {
        usize::from(y) * 10 + usize::from(x) / 2
    }

    /// `tools/ai_pillage_check.py`: the AI's block `0x50b3ca` on 1,500 contexts
    /// (unit types, tiles, nearest cities of any civ, human masks, best scores,
    /// movement spent): the exit it takes, and after a pillage the worker's
    /// native end state.
    #[test]
    fn native_ai_pillage_vectors() {
        let base = crate::boot(&crate::tests_support::synthetic_save(), 1);
        let rules = rules();
        let mut seen = std::collections::BTreeMap::<String, usize>::new();
        for line in include_str!("../../../docs/evidence/ai-pillage-vectors.txt")
            .lines()
            .filter(|l| !l.starts_with('#') && !l.is_empty())
        {
            let f: Vec<&str> = line.split_whitespace().collect();
            let (mut w, slot, here) = probe_world(&base, &f);
            let score: i32 = f[f.len() - 4].parse().unwrap();
            let exit = f[f.len() - 3];
            // Companions of the unit's own civ on its tile (`0x56b64b` counts the stack).
            let companions: usize = f[f.len() - 1].parse().unwrap();
            for k in 0..companions {
                let free = (0..w.units.len()).find(|&i| w.units[i].id == 0).unwrap();
                let mut mate = w.units[slot].clone();
                mate.id = 500 + k as u32;
                mate.stack_pos = k as u16 + 1;
                w.units[free] = mate;
            }
            let decision = w.ai_pillage_block(&rules, slot, score);
            let want = match exit {
                "stay" => AiPillage::Stay,
                "pillaged" => AiPillage::Pillage,
                "pass" => AiPillage::Pass,
                other => panic!("{other}"),
            };
            assert_eq!(decision, want, "{line}");
            if decision == AiPillage::Pillage {
                let verdict = numbers(f[9])[0] != 0;
                let done = w.pillage_work(&rules, slot, 0, Treaty::Verdict(verdict));
                assert!(done.is_ok(), "{done:?}: {line}");
                check_end_state(&w, &rules, &f, slot, here, line);
            }
            *seen.entry(exit.to_string()).or_default() += 1;
        }
        assert!(
            seen["stay"] > 20 && seen["pillaged"] > 40 && seen["pass"] > 800,
            "{seen:?}"
        );
    }

    /// `tools/ai_pillage2_check.py`: the unit AI's second block `0x515af3`
    /// on 2,000 contexts, entered from a frame with the nine locals it reads;
    /// the worker then runs on the unit as in the first block's test.
    #[test]
    fn native_ai_pillage_block_2_vectors() {
        let base = crate::boot(&crate::tests_support::synthetic_save(), 1);
        let rules = rules();
        let mut seen = std::collections::BTreeMap::<String, usize>::new();
        for line in include_str!("../../../docs/evidence/ai-pillage2-vectors.txt")
            .lines()
            .filter(|l| !l.starts_with('#') && !l.is_empty())
        {
            let f: Vec<&str> = line.split_whitespace().collect();
            assert_eq!(f.len(), 22, "{line}");
            let (mut w, slot, here) = probe_world(&base, &f);
            let l = numbers(f[19]);
            // The unit's damage and the block's own tile.
            let spent: u32 = f[5].parse().unwrap();
            w.units[slot].damage = l[8] as u8;
            let u = &w.units[slot];
            w.units[slot].moves_left = w
                .movement_allowance(&rules, usize::from(u.type_id), u.owner, u.damage)
                .saturating_sub(spent);
            let (tx, ty) = (l[2] as u16, l[3] as u16);
            let there = w.map.stored_index(tx, ty).unwrap();
            if there != here {
                w.map.improvements[there] = l[13] as u8;
                w.map.road[there] = l[13] as u8 & ROAD_BIT != 0;
                w.map.rail[there] = l[13] as u8 & RAIL_BIT != 0;
                w.map.owner[there] = l[14] as u8;
            }
            for civ in 0..4 {
                w.ai_state.city_landmasses[civ][l[4] as usize] = l[9 + civ] as u8;
            }
            let frame = AiPillageFrame {
                unit: slot,
                civ: l[0] as u8,
                city: l[1] as i32,
                tile: (i32::from(tx), i32::from(ty)),
                landmass: l[4] as usize,
                unit_type: l[5] as i32,
                busy: l[6] != 0,
                distance: l[7] as i32,
            };
            let exit = f[20];
            let decision = w.ai_pillage_block_2(&rules, &frame);
            let want = match exit {
                "pillaged" => AiPillage::Pillage,
                "pass" => AiPillage::Pass,
                other => panic!("{other}"),
            };
            assert_eq!(decision, want, "{line}");
            if decision == AiPillage::Pillage {
                // The block takes its exit whatever the worker does: with the
                // incident box answered "refuse" the worker does nothing.
                let verdict = numbers(f[9])[0] != 0;
                let done = w.pillage_work(&rules, slot, 0, Treaty::Verdict(verdict));
                if done.is_err() {
                    assert!(verdict && f[14].contains("INCIDENT"), "{done:?}: {line}");
                    *seen.entry("refused".into()).or_default() += 1;
                }
                check_end_state(&w, &rules, &f, slot, here, line);
            }
            *seen.entry(exit.to_string()).or_default() += 1;
        }
        assert!(seen["pillaged"] > 200 && seen["pass"] > 2000, "{seen:?}");
        assert!(seen.get("refused").copied().unwrap_or(0) > 0, "{seen:?}");
    }

    /// `BuiltInAi` pillages as the original AI's block does, as far as its
    /// observation shows it: an AI unit with one move left on irrigation, a
    /// human civ's city the nearest, orders Pillage once; with no human civ, an
    /// enemy unit beside it or a city under it, it does not. Needs the
    /// installed Rules.
    #[test]
    fn built_in_ai_pillages_near_a_human_civs_city() {
        use crate::player::{Order, Player};
        let Some((rules, mut w)) = crate::air::tests::original_air("Musketeers") else {
            return;
        };
        // Civ 1 (the human) holds the city at (4, 10); civ 2's Musketeers
        // stand on irrigated land at (8, 10), one move left.
        let mut unit = w.units[0].clone();
        (unit.owner, unit.id, unit.x, unit.y, unit.moves_left) = (2, 77, 8, 10, 3);
        w.units.push(unit);
        let mine = w.units.len() - 1;
        let i = w.map.stored_index(8, 10).unwrap();
        w.map.improvements[i] = 0x04;
        w.map.owner[i] = 2;
        w.start_turn(&rules);
        w.units[mine].moves_left = 3;
        let act = |w: &WorldState| {
            let mut ai = crate::ai::BuiltInAi::new(&rules, 7, 2).unwrap();
            let mut world = w.clone();
            let mut last = None;
            for _ in 0..6 {
                let order = ai.act(&world.observe(&rules, 2, last.take()));
                if !matches!(order, Order::SetResearch { .. }) {
                    return order;
                }
                last = Some(world.apply_order(&rules, None, 2, order));
            }
            panic!("research never settled");
        };
        assert_eq!(
            act(&w),
            Order::Pillage {
                unit: mine,
                choice: 0,
                sure: false
            }
        );
        // The order is accepted: the irrigation goes and the movement is spent.
        let mut done = w.clone();
        let result = done.apply_order(&rules, None, 2, act(&w));
        assert!(
            matches!(result, crate::player::OrderResult::Pillaged),
            "{result:?}"
        );
        assert_eq!(done.map.improvements[i] & 0x04, 0);
        assert_eq!(done.units[mine].moves_left, 0);
        let mut none = w.clone();
        none.human_mask = 0;
        assert!(!matches!(act(&none), Order::Pillage { .. }), "no human civ");
        let mut busy = w.clone();
        let mut foe = busy.units[0].clone();
        (foe.id, foe.x, foe.y) = (900, 9, 11);
        busy.units.push(foe);
        assert!(
            !matches!(act(&busy), Order::Pillage { .. }),
            "an enemy beside the unit"
        );
        let mut inside = w.clone();
        let mut city = inside.cities[0].clone();
        (city.x, city.y, city.city_id, city.owner) = (8, 10, 901, 2);
        inside.cities.push(city);
        inside.map.improvements[i] |= 0x02;
        assert!(
            !matches!(act(&inside), Order::Pillage { .. }),
            "a city tile cannot be pillaged"
        );
    }

    /// The native end state of a pillage context: the unit, the tile, the
    /// remembered bytes and the treaty words.
    fn check_end_state(
        w: &WorldState,
        rules: &Rules,
        f: &[&str],
        slot: usize,
        here: usize,
        line: &str,
    ) {
        let unit_after = numbers(f[15]);
        let u = &w.units[slot];
        assert_eq!(i64::from(u.id != 0), unit_after[0], "alive: {line}");
        let left = w
            .movement_allowance(rules, usize::from(u.type_id), u.owner, u.damage)
            .saturating_sub(unit_after[4] as u32);
        assert_eq!(
            (i64::from(u.x), i64::from(u.y), i64::from(u.orders)),
            (unit_after[1], unit_after[2], unit_after[3]),
            "{line}"
        );
        assert_eq!(u.moves_left, left, "movement: {line}");
        assert_eq!(
            i64::from(w.map.improvements[here]),
            number(f[16]),
            "tile: {line}"
        );
        assert_eq!(w.map.road[here], w.map.improvements[here] & ROAD_BIT != 0);
        assert_eq!(w.map.rail[here], w.map.improvements[here] & RAIL_BIT != 0);
        let before = list(f[12]);
        for (civ, want) in list(f[17]).iter().enumerate() {
            let want = number(want);
            if civ == 0 {
                // Civ 0 has no memory: the original leaves it alone.
                assert_eq!(want, number(before[0]), "civ 0 memory: {line}");
                continue;
            }
            assert_eq!(
                i64::from(w.map.known_improvements[civ - 1][here]),
                want,
                "civ {civ} memory: {line}"
            );
        }
        for pair in f[18].split(',') {
            let (key, word) = pair.split_once(':').unwrap();
            let (a, b) = key.split_once('>').unwrap();
            assert_eq!(
                i64::from(w.diplomacy[a.parse::<usize>().unwrap()][b.parse::<usize>().unwrap()]),
                number(word),
                "word {key}: {line}"
            );
        }
    }

    /// The engine world of one native context.
    fn probe_world(base: &WorldState, f: &[&str]) -> (WorldState, usize, usize) {
        let (x, y) = {
            let p = numbers(f[1]);
            (p[0] as u16, p[1] as u16)
        };
        let (slot, typ, owner) = (
            f[2].parse::<usize>().unwrap(),
            f[3].parse::<u8>().unwrap(),
            f[4].parse::<u8>().unwrap(),
        );
        let n = 200;
        let mut improvements = vec![0u8; n];
        let mut tile_owner = vec![15u8; n];
        let cities: Vec<Vec<i64>> = list(f[11]).iter().map(|c| numbers(c)).collect();
        for c in &cities {
            let i = index(c[0] as u16, c[1] as u16);
            improvements[i] |= 2;
            tile_owner[i] = c[2] as u8;
        }
        let here = index(x, y);
        improvements[here] = number(f[6]) as u8;
        let nibble = number(f[7]);
        if nibble >= 0 {
            tile_owner[here] = nibble as u8;
        }
        let params = numbers(f[9]);
        let memory: Vec<u8> = list(f[12]).iter().map(|v| number(v) as u8).collect();
        let mut known: [Vec<u8>; 7] = std::array::from_fn(|_| vec![0; n]);
        for (civ, seed) in memory.iter().enumerate().skip(1) {
            known[civ - 1][here] = *seed;
        }
        let mut w = base.clone();
        w.map = crate::MapState {
            stored_w: 10,
            stored_h: 20,
            terrain: vec![2; n],
            landmass: vec![1; n],
            landmass_values: vec![100; 2 * n],
            landmass_sizes: Vec::new(),
            fertile_land: Vec::new(),
            site_bits: vec![0; n],
            fertility: vec![0; n],
            special: vec![false; n],
            river: vec![false; n],
            road: improvements.iter().map(|b| b & ROAD_BIT != 0).collect(),
            rail: improvements.iter().map(|b| b & RAIL_BIT != 0).collect(),
            improvements,
            visible: vec![0; n],
            known_improvements: known,
            owner: tile_owner,
            resource_seed: 0,
            huts_enabled: false,
            other_seeds: Vec::new(),
        };
        (w.human_mask, w.game_flags) = (number(f[8]) as u8, 0x10);
        w.techs = [[0; 32]; 8];
        w.diplomacy = [[0; 8]; 8];
        for t in list(f[10]) {
            let (pair, word) = t.split_once(':').unwrap();
            let (a, b) = pair.split_once('>').unwrap();
            w.diplomacy[a.parse::<usize>().unwrap()][b.parse::<usize>().unwrap()] =
                number(word) as u32;
        }
        let template = w.cities[0].clone();
        w.cities.clear();
        w.wonders.iter_mut().for_each(|c| *c = -1);
        // The probe puts city i in slot i + 1, or in slot i for the slot-0 cases.
        if params[3] == 0 {
            let mut dead = template.clone();
            dead.city_id = 0;
            w.cities.push(dead);
        }
        for (i, c) in cities.iter().enumerate() {
            let mut city = template.clone();
            (city.x, city.y, city.owner, city.map_id, city.city_id) =
                (c[0] as u16, c[1] as u16, c[2] as u16, 0, 901 + i as u32);
            w.cities.push(city);
        }
        let mut unit = w.units[0].clone();
        unit.id = 0;
        w.units = vec![unit; 16].into();
        let allowance = w
            .movement_allowance(&rules(), usize::from(typ), owner, 0)
            .saturating_sub(f[5].parse().unwrap());
        let u = &mut w.units[slot];
        (u.type_id, u.owner, u.id) = (typ, owner, 100 + slot as u32);
        (u.x, u.y, u.orders) = (x, y, 0xFF);
        (u.goto, u.damage, u.work, u.carrier, u.home) = (None, 0, 0, None, crate::NO_HOME);
        (u.veteran, u.moved, u.paradropped) = (false, false, false);
        u.moves_left = allowance;
        (w, slot, here)
    }

    #[test]
    fn menu_and_auto_choice_follow_the_original_order() {
        assert_eq!(menu(0x0C | 0x42 | 0x20), [FARMLAND, AIRBASE, RAILROAD]);
        assert_eq!(menu(0x04 | 0x10), [IRRIGATION, ROAD]);
        assert_eq!(menu(0x08 | 0x40), [MINE, FORTRESS]);
        assert_eq!(menu(0x82 | 0x10), [TRANSPORTER, ROAD]);
        assert!(menu(0x01).is_empty());
        assert_eq!(auto_mask(20, 0x0C), MINE);
        assert_eq!(auto_mask(20, 0x04), IRRIGATION);
        assert_eq!(auto_mask(20, 0x42), AIRBASE);
        assert_eq!(auto_mask(20, 0x40), AIRBASE);
        assert_eq!(auto_mask(20, 0x82), TRANSPORTER);
        assert_eq!(auto_mask(20, 0x30), RAILROAD);
        assert_eq!(auto_mask(20, 0x10), ROAD);
        // Partisans take only the road or railroad when there is one.
        assert_eq!(auto_mask(9, 0x0C | 0x10), ROAD);
        assert_eq!(auto_mask(9, 0x0C | 0x30), RAILROAD);
        assert_eq!(auto_mask(9, 0x0C), MINE);
    }

    /// A computer's unit calls the worker, never the menu: where the native worker spoils one of several improvements,
    /// so does it. The barbarians of older games go by the command, which refuses them there.
    #[test]
    fn a_computers_unit_picks_for_itself() {
        let base = crate::boot(&crate::tests_support::synthetic_save(), 1);
        let rules = rules();
        let (mut several, mut one) = (0, 0);
        for line in include_str!("../../../docs/evidence/pillage-vectors.txt")
            .lines()
            .filter(|l| l.starts_with("cmd "))
        {
            let f: Vec<&str> = line.split_whitespace().collect();
            let (mut old, slot, _) = probe_world(&base, &f);
            old.corrections = 0;
            let Ok(entries) = old.pillage_menu(&rules, slot) else {
                continue;
            };
            let u = &old.units[slot];
            let i = old.map.stored_index(u.x, u.y).unwrap();
            let (kind, before) = (u.type_id, old.map.improvements[i]);
            if old.is_human(u.owner) {
                continue;
            }
            let mut new = old.clone();
            new.corrections = crate::air::PILLAGERS;
            let mut own = old.clone();
            own.pillage_by_itself(&rules, slot).unwrap();
            let done = new.pillage_by_barbarian(&rules, slot).unwrap();
            assert_eq!(own.map.improvements, new.map.improvements, "{line}");
            assert_eq!(done.cleared, auto_mask(kind, before), "{line}");
            assert_eq!(new.map.improvements[i], before & !done.cleared, "{line}");
            let refused = old.pillage_by_barbarian(&rules, slot).is_err();
            assert!(refused || entries.len() < 2, "{line}");
            *(if entries.len() < 2 {
                &mut one
            } else {
                &mut several
            }) += 1;
        }
        assert!(several > 20 && one > 20, "{several} {one}");
    }

    /// The player's command applies the treaty-break consequences `0x44af04`
    /// before the work (which then declares the war): the same world as
    /// calling [`WorldState::treaty_break`] and then the probe's command.
    #[test]
    fn the_players_pillage_applies_the_treaty_break_first() {
        let base = crate::boot(&crate::tests_support::synthetic_save(), 1);
        let rules = rules();
        let (mut breaks, mut differs) = (0, 0);
        for line in include_str!("../../../docs/evidence/pillage-vectors.txt")
            .lines()
            .filter(|l| l.starts_with("cmd "))
        {
            let f: Vec<&str> = line.split_whitespace().collect();
            let (w0, slot, _) = probe_world(&base, &f);
            let params = numbers(f[9]);
            let (verdict, choice) = (params[0] != 0, params[2] as u8);
            let mut plain = w0.clone();
            let Ok(done) = plain.pillage_command(&rules, slot, choice, Treaty::Verdict(verdict))
            else {
                continue;
            };
            let Some(owner) = done.treaty_break else {
                continue;
            };
            breaks += 1;
            let civ = w0.units[slot].owner;
            let mut reference = w0.clone();
            reference.treaty_break_with_cascade(&rules, civ, owner, -1);
            reference
                .pillage_command(&rules, slot, choice, Treaty::Verdict(verdict))
                .unwrap();
            let mut played = w0.clone();
            played
                .pillage_inner(&rules, slot, choice, Treaty::Verdict(verdict), true)
                .unwrap();
            let mut public = w0.clone();
            if public.pillage(&rules, slot, choice, verdict).is_ok() {
                assert_eq!(public.diplomacy, reference.diplomacy, "{line}");
            }
            assert_eq!(played.diplomacy, reference.diplomacy, "{line}");
            assert_eq!(
                played.ai_state.reputation, reference.ai_state.reputation,
                "{line}"
            );
            assert_eq!(
                played.ai_state.attitudes, reference.ai_state.attitudes,
                "{line}"
            );
            differs += usize::from(
                played.diplomacy != plain.diplomacy
                    || played.ai_state.reputation != plain.ai_state.reputation
                    || played.ai_state.attitudes != plain.ai_state.attitudes,
            );
        }
        assert!(breaks > 20 && differs > 5, "{breaks} {differs}");
    }

    /// Civ 0 (the barbarians) has no remembered tiles: the refresh skips it.
    #[test]
    fn a_civ_zero_pillager_remembers_nothing() {
        let base = crate::boot(&crate::tests_support::synthetic_save(), 1);
        let rules = rules();
        let mut done = 0;
        for line in include_str!("../../../docs/evidence/pillage-vectors.txt")
            .lines()
            .filter(|l| l.starts_with("work "))
        {
            let mut f: Vec<&str> = line.split_whitespace().collect();
            f[4] = "0";
            let (mut w, slot, here) = probe_world(&base, &f);
            let before: Vec<u8> = w.map.known_improvements.iter().map(|k| k[here]).collect();
            if let Ok(out) = w.pillage_work(&rules, slot, 0, Treaty::Verdict(false)) {
                done += 1;
                assert_eq!(out.treaty_break, None);
                let after = w.map.known_improvements.iter().map(|k| k[here]);
                // Only the city owner's memory may change.
                assert!(after.zip(&before).filter(|(a, b)| a != *b).count() <= 1);
            }
        }
        assert!(done > 100);
    }

    #[test]
    fn native_pillage_vectors() {
        let base = crate::boot(&crate::tests_support::synthetic_save(), 1);
        let rules = rules();
        let mut seen = std::collections::BTreeMap::<String, usize>::new();
        for line in include_str!("../../../docs/evidence/pillage-vectors.txt")
            .lines()
            .filter(|l| !l.starts_with('#') && !l.is_empty())
        {
            let f: Vec<&str> = line.split_whitespace().collect();
            let (mut w, slot, here) = probe_world(&base, &f);
            let params = numbers(f[9]);
            let (verdict, choice) = (params[0] != 0, params[2] as u8);
            let pops = list(f[14]);
            let has = |key: &str| pops.iter().any(|p| p.starts_with(key));
            let refused = pops.iter().any(|p| p.ends_with("=1"));
            let result = if f[0] == "cmd" {
                match w.pillage_menu(&rules, slot) {
                    Err(why) => {
                        let want: &[&str] = match why {
                            "a city cannot be pillaged" => &["MSG:city"],
                            "nothing here can be pillaged" => &["MSG:nothing"],
                            _ => &[],
                        };
                        assert_eq!(pops, want, "{why}: {line}");
                        *seen.entry(format!("cmd refused: {why}")).or_default() += 1;
                        Err(why)
                    }
                    Ok(entries) => {
                        let added: Vec<String> =
                            entries.iter().map(|e| format!("ADD:{e}")).collect();
                        assert_eq!(
                            pops.iter()
                                .filter(|p| p.starts_with("ADD:"))
                                .copied()
                                .collect::<Vec<_>>(),
                            added,
                            "{line}"
                        );
                        let pick = pops
                            .iter()
                            .find_map(|p| p.strip_prefix("PICK:"))
                            .map(|v| v.parse::<i64>().unwrap());
                        assert_eq!(pick.is_some(), entries.len() >= 2, "{line}");
                        if pick == Some(-1) {
                            // A cancel changes nothing.
                            *seen.entry("cmd cancelled".into()).or_default() += 1;
                            Err("cancelled")
                        } else {
                            let chosen = pick.map_or(0, |p| p as u8);
                            Ok(w.pillage_command(&rules, slot, chosen, Treaty::Verdict(verdict)))
                        }
                    }
                }
            } else {
                Ok(w.pillage_work(&rules, slot, choice, Treaty::Verdict(verdict)))
            };
            check_end_state(&w, &rules, &f, slot, here, line);
            // The incident verdict and the calls to routines not ported.
            match result {
                Ok(Err(why)) => {
                    assert!(refused, "{why}: {line}");
                    assert!(!has("NOTE") && !has("BREAK"), "{line}");
                    *seen
                        .entry("refused by the incident check".into())
                        .or_default() += 1;
                }
                Ok(Ok(done)) => {
                    assert!(!refused, "{line}");
                    assert_eq!(done.treaty_break.is_some(), has("BREAK"), "{line}");
                    assert_eq!(done.ai_note, has("NOTE"), "{line}");
                    *seen.entry(format!("{} done", f[0])).or_default() += 1;
                    *seen
                        .entry(format!("cleared {:#04x}", done.cleared))
                        .or_default() += 1;
                    if done.treaty_break.is_some() {
                        *seen.entry("treaty break".into()).or_default() += 1;
                    }
                    if params[3] != 0 {
                        *seen.entry("slot-0 city".into()).or_default() += 1;
                    }
                }
                Err(_) => {}
            }
        }
        eprintln!("{seen:#?}");
        for key in [
            "cmd refused: a city cannot be pillaged",
            "cmd refused: nothing here can be pillaged",
            "cmd refused: this unit cannot pillage",
            "cmd refused: only land units can pillage",
            "cmd cancelled",
            "refused by the incident check",
            "cmd done",
            "work done",
            "treaty break",
            "slot-0 city",
        ] {
            assert!(seen.get(key).copied().unwrap_or(0) > 0, "no case for {key}");
        }
    }
}
