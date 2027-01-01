//! Surface military occupation. Loot, building attrition and non-barbarian
//! population loss are native kernels; see capture-kernels.json. The enclosing
//! engine transition also runs the first part of the capture dispatcher
//! ([`crate::capital`]: MAKEAGGRESSION with its treaty-break consequences, the
//! civil war a computer victim can suffer, the new Palace), the technology the
//! conqueror takes ([`crate::conquest_tech`]) and, for a city that survives,
//! its production and the victim's partisans. A destroyed tribe is restarted by
//! the campaign round ([`crate::restart`]), not here. It is not a port of the
//! complete 0x53c765 capture dispatcher: the announcements
//! ([`crate::capture_notices`], checked but not wired), the per-type unit counts
//! and the captor word are not modelled.
use crate::{combat::CrtRand, events::EventEngine, WorldState};
use tot_kit::Rules;

/// Native 0x53adc6, with positive signed-byte size and a nonnegative cache.
pub fn loot(size: u16, treasury: i32, population: i16) -> i32 {
    let size = i32::from(size.clamp(1, 127));
    let population = i32::from(population.max(0)) + 1;
    let result = if 32000 / size > treasury {
        size.wrapping_mul(treasury) / population
    } else {
        (treasury / population).wrapping_mul(size)
    };
    if result < 0 {
        32000
    } else {
        result
    }
}

/// Native attrition phase, after mandatory removal of improvements 1/4/7/11.
/// A single CRT draw chooses one alternating bit mask for all five bytes.
pub fn building_attrition(buildings: &mut [u8; 5], mode: u8, recapture: bool, rng: &mut CrtRand) {
    if mode == 0 && !recapture {
        let mask = 0xaa >> (rng.rand() % 2);
        for byte in buildings {
            *byte &= mask as u8;
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct PopulationInput {
    pub size: u16,
    pub recapture: bool,
    pub old_owner: u8,
    pub new_owner: u8,
    pub humans: u8,
    pub known_to: u8,
    pub new_rank: u8,
    pub reference_rank: u8,
}

/// Native military population phase for a non-barbarian conqueror. A size-one
/// AI city may survive according to human knowledge and the saved power ranks.
pub fn remaining_population(c: PopulationInput, rng: &mut CrtRand) -> u16 {
    if c.recapture && c.size <= 1 {
        return c.size;
    }
    let lose = if c.size > 1
        || c.humans & ((1 << c.old_owner) | (1 << c.new_owner)) != 0
        || c.humans & c.known_to != 0
        || c.new_rank == 7
    {
        true
    } else {
        c.reference_rank < c.new_rank && !rng.rand().is_multiple_of(2)
    };
    c.size.saturating_sub(u16::from(lose))
}

/// The step into the city failed the partial-move roll: the unit stayed outside
/// with no movement left.
pub(crate) const ENTRY_EXHAUSTED: &str = "occupation move refused";

/// A unit that has entered a foreign city, before the capture.
#[derive(Debug, Clone, Copy)]
pub(crate) struct OccupationEntry {
    city: usize,
    owner: u8,
    old_owner: u8,
    size: u16,
    recapture: bool,
    known_to: u8,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Occupation {
    pub city: usize,
    pub old_owner: u8,
    pub new_owner: u8,
    pub razed: bool,
    pub plunder: i32,
}

impl WorldState {
    /// Occupy an adjacent undefended surface city with a land unit or
    /// a helicopter (an air unit of range 0: branch `0x54e6e8` sends it down
    /// the land path, #564). Validation precedes movement and all RNG/state
    /// changes. The explicit order preserves the meaning of pre-v0.10 `move`
    /// logs.
    /// `events` is the scenario's engine: a NOSCHISM event can prevent the civil war of a computer
    /// civ that loses its capital ([`crate::capital`]). The caller fires CITYTAKEN.
    pub fn occupy_city(
        &mut self,
        rules: &Rules,
        events: Option<&mut EventEngine>,
        unit: usize,
        city: usize,
    ) -> Result<Occupation, &'static str> {
        let entry = self.occupation_entry(rules, unit, city)?;
        let result = self.capture_city(rules, events, entry, 0);
        self.refresh_native_unit_notes(rules, unit, entry.owner);
        Ok(result)
    }

    /// The occupation's move into the city, up to the original's call of the
    /// capture routine `0x53c765`: validation, the move, and the unit's
    /// damage cleared (`0x54fe75`). A land unit short of movement takes the
    /// original's partial-move roll; a failed one is `Err`
    /// ([`ENTRY_EXHAUSTED`]) after the draw, with the unit's movement spent.
    pub(crate) fn occupation_entry(
        &mut self,
        rules: &Rules,
        unit: usize,
        city: usize,
    ) -> Result<OccupationEntry, &'static str> {
        let u = self
            .units
            .get(unit)
            .filter(|u| u.id != 0)
            .ok_or("no such unit")?;
        let c = self
            .cities
            .get(city)
            .filter(|c| c.city_id != 0 && c.map_id == 0)
            .ok_or("no such surface city")?;
        let owner = u.owner;
        let old_owner = (c.owner & 15) as u8;
        if owner >= 8 || old_owner >= 8 || old_owner == owner {
            return Err("not a foreign city");
        }
        let t = u.type_id as usize;
        let ground = match rules.unit_domain(t) {
            Some(0) => true,
            Some(crate::air::DOMAIN_AIR) => rules.unit_range(t) == Some(0),
            _ => false,
        };
        // Any ground unit walks into an empty city, Settlers too: the original asks for an attack strength
        // only where the tile holds units (`0x54d656`).
        if !ground {
            return Err("not an occupation unit");
        }
        if u.moves_left == 0 || !self.adjacent((u.x, u.y), (c.x, c.y)) {
            return Err("city not reachable");
        }
        if self
            .units
            .iter()
            .any(|u| u.id != 0 && u.owner != owner && (u.x, u.y) == (c.x, c.y))
        {
            return Err("city defended");
        }
        let (x, y, size, recapture, known_to) =
            (c.x, c.y, c.size, c.original_owner == owner, c.known_to);
        // Preflight terrain before mutating; the step charges the ordinary
        // cost and cannot fight because the target was checked. A city lies
        // in no zone of control.
        if self.map.terrain_at(x, y).is_none_or(|t| t == 10) {
            return Err("city terrain refused");
        }
        let (t, damage) = (usize::from(u.type_id), u.damage);
        let damaged = self.movement_allowance(rules, t, owner, damage);
        let spent_before = damaged.saturating_sub(u.moves_left);
        let out = self.step_unit(rules, unit, x, y);
        if out.exhausted {
            return Err(ENTRY_EXHAUSTED);
        }
        if !out.moved {
            return Err("occupation step refused");
        }
        // The unit enters with its damage cleared, just before the capture
        // routine (`0x54fe75`). The original keeps movement spent (which may
        // overshoot the allowance), so movement the damage had cut comes
        // back; damage does not cut an air unit's movement. A refuelling
        // spent the whole allowance.
        let spent = if out.landing == Some(crate::air::Landing::Refuelled) {
            damaged
        } else {
            spent_before + out.cost_thirds
        };
        let left = self
            .movement_allowance(rules, t, owner, 0)
            .saturating_sub(spent);
        let u = &mut self.units[unit];
        (u.damage, u.moves_left) = (0, left);
        Ok(OccupationEntry {
            city,
            owner,
            old_owner,
            size,
            recapture,
            known_to,
        })
    }

    /// A paratrooper that has landed in an empty foreign city takes it: the
    /// capture routine `0x53c765`, mode 0, as for a unit that stepped in
    /// (`airdrop`, #564). The drop has placed the unit and cleared its
    /// damage.
    pub(crate) fn paradrop_capture(
        &mut self,
        rules: &Rules,
        events: Option<&mut EventEngine>,
        unit: usize,
        city: usize,
    ) -> Occupation {
        let owner = self.units[unit].owner;
        let c = &self.cities[city];
        let entry = OccupationEntry {
            city,
            owner,
            old_owner: (c.owner & 15) as u8,
            size: c.size,
            recapture: c.original_owner == owner,
            known_to: c.known_to,
        };
        let result = self.capture_city(rules, events, entry, 0);
        // `0x4a9a08` refreshes a dropper after a city changes hands.
        self.refresh_native_unit_notes(rules, unit, owner);
        result
    }

    /// The captured city's production (`0x53c765` from `0x53e8b5`, [`crate::capture_production`]).
    /// A human captor marks the city with flag `0x1` when either government is 5 or higher at a
    /// non-zero difficulty, keeps the production when it can build it, else takes the first
    /// buildable defender (role 1, the table's byte `+0x12` with the option byte 0) scanning down
    /// from type 0x50 when its value `defence * 8 / cost` is above 0, else 0 (the unit-type flag
    /// `+5 & 4`'s extra point is not modelled). Any other captor's city builds type 0, as before;
    /// its rebuild `0x434d81` is the AI's own choice through `SetProduction`. Engine policy: the
    /// eight tiles the original shows are inside the city radius already seen, the captor's per-type
    /// unit count `0x5f6a20` and the city window are not modelled, and a barbarian captor never
    /// reaches here (the occupation takes civs 1..7).
    fn captured_production(
        &mut self,
        rules: &Rules,
        city: usize,
        captor: u8,
        victim: u8,
        old_building: i8,
    ) {
        if !self.is_human(captor) {
            return;
        }
        let (k, v) = (usize::from(captor), usize::from(victim));
        if (self.governments[k] >= 5 || self.governments[v] >= 5) && self.difficulty != 0 {
            self.cities[city].flags |= 1;
        }
        if self.can_set_production(rules, captor, city, old_building) {
            self.cities[city].building = old_building;
            return;
        }
        self.cities[city].building = 0;
        let at = self.cities[city].y;
        let found = (0..rules.unit_names().len().min(0x51)).rev().find(|&t| {
            rules.unit_role(t) == Some(1) && self.can_build_unit_at(rules, captor, at, t)
        });
        if let Some(t) = found {
            let defence = rules.unit_defense(t).unwrap_or(0) as i32;
            let cost = rules.unit_cost(t).unwrap_or(1).max(1) as i32;
            if (defence << 3) / cost > 0 {
                self.cities[city].building = t as i8;
            }
        }
    }

    /// The victim's partisans (`0x53c765` from `0x53ed5f`, [`crate::capture_partisans`]): the count
    /// and the best free tile of the 20 around the city are the verified kernel's, each new unit
    /// is placed before the next tile is chosen (the original's creation `0x56a1c0` marks the
    /// tile, so a tile takes one partisan). Engine policy where the world lacks the inputs: the
    /// civ-elimination test `0x48bb52` is "the victim holds no other city" (it refuses then), the
    /// captor's reputation byte `0x5f68c6` and the option byte `0x607690` are 0 (so the extra
    /// veteran roll `p` is never drawn) and the screen's civ is none; the unit byte `+0x11`, the
    /// notices, the AI note and the wonder-14 hook are not modelled.
    pub(crate) fn raise_partisans(
        &mut self,
        rules: &Rules,
        city: usize,
        captor: u8,
        victim: u8,
        recapture: bool,
        mode: i32,
    ) {
        use crate::capture_partisans::{partisan_count, partisan_tile, FinalInputs};
        use crate::site::SiteMap;
        if victim == 0 || usize::from(victim) >= 8 || usize::from(captor) >= 8 {
            return;
        }
        let (c, v) = (usize::from(captor), usize::from(victim));
        let advance_bits = |w: &WorldState, civ: usize| {
            [0xf, 0x11, 0x22, 0x23].map(|id| w.knows_advance(civ as u8, id))
        };
        let mut advances = [[false; 4]; 8];
        for (civ, row) in advances.iter_mut().enumerate() {
            *row = advance_bits(self, civ);
        }
        let ground = crate::several_maps::ground_of(self.cities[city].y);
        let mut values = [0i8; 16];
        for (t, value) in values.iter_mut().enumerate() {
            *value = rules.terrain_defense(ground + t).unwrap_or(0) as i8;
        }
        let mut offsets = [(0i8, 0i8); 20];
        for (k, o) in offsets.iter_mut().enumerate() {
            *o = (
                crate::yields::RADIUS_DX[k] as i8,
                crate::yields::RADIUS_DY[k] as i8,
            );
        }
        let holds_other_city = self
            .cities
            .iter()
            .enumerate()
            .any(|(i, c)| i != city && c.city_id != 0 && (c.owner & 0x0f) as u8 == victim);
        let inputs = FinalInputs {
            city: city as i32,
            captor: c,
            victim: v,
            mode,
            recapture,
            x: i32::from(self.cities[city].x),
            y: i32::from(self.cities[city].y),
            size: self.cities[city].size as u8,
            government: self.governments,
            ranks: self.ai_state.power_ranks,
            humans: self.human_mask,
            net: 0,
            battle: false,
            current: -1,
            turn: self.turn as u8,
            treaty: self.treaty_word(victim, captor),
            reputation: 0,
            option: 0,
            refused: !holds_other_city,
            advances,
            wonder_14: -1,
            offsets,
            values,
            slots: Vec::new(),
            unit_words: Vec::new(),
        };
        let Some(count) = partisan_count(&inputs) else {
            return;
        };
        for _ in 0..count {
            let mut map = SiteMap::from_world(self).held();
            for tile in &mut map.active_tiles {
                tile[1] &= !1;
            }
            for u in self.units.iter().filter(|u| u.id != 0) {
                if let Some(t) = self.map.stored_index(u.x, u.y) {
                    map.active_tiles[t][1] |= 1;
                }
            }
            let Some((x, y)) = partisan_tile(&inputs, &map) else {
                continue;
            };
            // The conqueror notices them (`0x53f3c9`).
            if let Some(unit) = self.spawn_unit(rules, 9, victim, x as u16, y as u16) {
                self.notice(unit, captor);
            }
        }
    }

    /// The capture after [`Self::occupation_entry`]: loot, buildings,
    /// population and the change of owner (the native kernels above).
    /// Incite a Revolt's transfer into the dispatcher (`0x4a4e19` calls `0x53c765` with its choice
    /// as the mode, 1 or 2): the same city effects as a capture, but the size point is only lost
    /// above size 1 and no improvement is halved (`capture_effects`). The loot, the Palace
    /// search and the rest are the dispatcher's too.
    pub fn capture_for_incite(
        &mut self,
        rules: &Rules,
        city: usize,
        new_owner: u8,
        mode: i32,
    ) -> Occupation {
        let c = &self.cities[city];
        let entry = OccupationEntry {
            city,
            owner: new_owner,
            old_owner: (c.owner & 15) as u8,
            size: c.size,
            recapture: c.original_owner == new_owner,
            known_to: c.known_to,
        };
        // No events: a thief next to the victim's Palace is refused (`0x4a4d03`, at most one tile),
        // so an incited city never holds it and the civil war is never asked for.
        self.capture_city(rules, None, entry, mode)
    }

    fn capture_city(
        &mut self,
        rules: &Rules,
        events: Option<&mut EventEngine>,
        entry: OccupationEntry,
        mode: i32,
    ) -> Occupation {
        let OccupationEntry {
            city,
            owner,
            old_owner,
            size,
            recapture,
            known_to,
        } = entry;
        // The capture routine's first part (`0x53c765` up to `0x53d2ee`, [`crate::capital`]):
        // MAKEAGGRESSION of the conqueror against the old owner, the treaty bits, the civil war, the
        // loot (`0x53cc52`) and the old owner's new Palace.
        let ctx = self.capture_context(old_owner);
        let first = self.capital_phase_with_events(rules, events, city, owner, mode, &ctx);
        if first.gone {
            // The scenario's own NOSCHISM event destroyed the city. The original goes on with the
            // freed record; engine policy: there is nothing left to capture.
            self.refresh_city_statistics();
            return Occupation {
                city,
                old_owner,
                new_owner: owner,
                razed: true,
                plunder: 0,
            };
        }
        // `0x53d878`: the loot is taken from what the old owner holds after paying for a Palace.
        let plunder = first
            .loot
            .clamp(0, self.treasury[old_owner as usize].max(0));
        self.treasury[old_owner as usize] = self.treasury[old_owner as usize].wrapping_sub(plunder);
        self.treasury[owner as usize] = self.treasury[owner as usize].wrapping_add(plunder);
        let c = &mut self.cities[city];
        c.shield_box = 0;
        c.flags &= !0x3b;
        if !recapture {
            for improvement in [1, 4, 7, 11] {
                c.buildings[improvement / 8] &= !(1 << (improvement % 8));
            }
        }
        building_attrition(
            &mut c.buildings,
            mode as u8,
            recapture,
            &mut self.combat_rng,
        );
        let reference = usize::from(self.ai_state.power_reference).min(7);
        let population = if mode != 0 {
            // `capture_effects`: outside mode 0 a point is lost only above size 1 (no draw).
            size.saturating_sub(u16::from(size > 1))
        } else {
            let left = remaining_population(
                PopulationInput {
                    size,
                    recapture,
                    old_owner,
                    new_owner: owner,
                    humans: self.human_mask,
                    known_to,
                    new_rank: self.ai_state.power_ranks[owner as usize],
                    reference_rank: self.ai_state.power_ranks[reference],
                },
                &mut self.combat_rng,
            );
            self.size_left_by_capture(rules, size, left)
        };
        let razed = population == 0;
        let old_building = self.cities[city].building;
        if razed {
            self.destroy_surface_city(rules, city);
        } else {
            // `0x53dc8f`: only a surviving capture clears the captor's plans.
            let at = (self.cities[city].x, self.cities[city].y);
            self.note_city_capture(owner, at);
            self.claim_captured_tiles(at, owner);
            self.displace_city_units(rules, city, Some(old_owner));
            let c = &mut self.cities[city];
            c.owner = u16::from(owner);
            c.original_owner = old_owner;
            c.size = population;
            c.building = 0;
            c.flags |= crate::founding::CITY_REFRESH;
            self.upgrade_obsolete_units(rules, owner);
            // `0x53ddb1`, where the original asks CITYTAKEN too.
            let from = old_owner;
            self.tell_scripts(crate::scripts::Hook::CityTaken { city, from });
        }
        // The technology the conqueror takes with the city (`0x53e702`, [`crate::conquest_tech`])
        // comes before the production part (`0x53e8b5`), so a build the new advance unlocks is kept.
        self.conquest_technology(rules, owner, old_owner);
        if !razed {
            self.captured_production(rules, city, owner, old_owner, old_building);
            self.choose_captured_production(rules, city, old_owner, old_building);
            self.raise_partisans(rules, city, owner, old_owner, recapture, mode);
        }
        self.refresh_city_statistics();
        Occupation {
            city,
            old_owner,
            new_owner: owner,
            razed,
            plunder,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn original_capture_kernels() {
        let mut counts = [0; 3];
        for line in include_str!("../../../docs/evidence/capture-kernel-vectors.txt")
            .lines()
            .filter(|l| !l.starts_with('#'))
        {
            let (kind, rest) = line.split_once(' ').unwrap();
            let v: Vec<i64> = rest
                .split_whitespace()
                .map(|s| s.parse().unwrap())
                .collect();
            match kind {
                "loot" => {
                    assert_eq!(
                        loot(v[0] as u16, v[1] as i32, v[2] as i16),
                        v[3] as i32,
                        "{line}"
                    );
                    counts[0] += 1;
                }
                "buildings" => {
                    let mut buildings = std::array::from_fn(|i| v[3 + i] as u8);
                    let mut rng = CrtRand::new(v[2] as u32);
                    building_attrition(&mut buildings, v[0] as u8, v[1] != 0, &mut rng);
                    assert_eq!(buildings, std::array::from_fn(|i| v[8 + i] as u8), "{line}");
                    assert_eq!(rng.state(), v[13] as u32, "{line}");
                    counts[1] += 1;
                }
                "population" => {
                    let mut rng = CrtRand::new(v[5] as u32);
                    let c = PopulationInput {
                        size: v[0] as u16,
                        recapture: v[1] != 0,
                        humans: v[2] as u8,
                        known_to: v[3] as u8,
                        new_rank: v[4] as u8,
                        old_owner: 5,
                        new_owner: 6,
                        reference_rank: 3,
                    };
                    assert_eq!(remaining_population(c, &mut rng), v[6] as u16, "{line}");
                    assert_eq!(rng.state(), v[7] as u32, "{line}");
                    counts[2] += 1;
                }
                _ => panic!("unknown vector {line}"),
            }
        }
        assert_eq!(counts, [75, 192, 576]);
    }
}

/// Who may walk into an empty city.
#[cfg(test)]
mod entry_tests {
    use super::no_schism_tests::world;

    /// `0x54d656` asks for an attack strength only where units stand; the staged visits of kind 8
    /// (`native_staged_visits`) have the original's Settlers, defenders, envoys and caravans before a city.
    #[test]
    fn any_ground_unit_takes_an_empty_city() {
        // Settlers, a Diplomat and a caravan, none of them with an attack.
        let row = "Unit 3, nil, 0, 1., 0, 1a, 2d, 1h, 1f, 2, 0, 0, no, 000000000000000";
        let text = include_str!("../tests/fixtures/campaign-rules.txt");
        assert!(text.contains(row));
        for role in [5, 6, 7, 1] {
            let unarmed =
                format!("Unit 3, nil, 0, 1., 0, 0a, 1d, 1h, 1f, 2, 0, {role}, no, 000000000000010");
            let rules = tot_kit::parse_rules(&text.replace(row, &unarmed));
            assert_eq!(rules.unit_attack(3), Some(0));
            let mut w = world(0, false);
            w.units[0].type_id = 3;
            assert!(w.occupy_city(&rules, None, 0, 0).is_ok(), "{role}");
            assert_eq!(w.cities[0].owner, 1);
        }
    }
}

/// NOSCHISM at the engine's own captures (#799): every way in, and what the events see and leave.
#[cfg(test)]
pub(crate) mod no_schism_tests {
    use crate::events::EventEngine;
    use crate::founding::PALACE;
    use crate::player::{Order, OrderResult};
    use crate::WorldState;
    use tot_kit::Rules;

    const CAPITAL: (u16, u16) = (8, 4);
    /// As the shipped scenarios write it.
    const SHIPPED: &str = "@IF\nNOSCHISM\ndefender=anybody\n@THEN\n@ENDIF\n";
    const TAKEN: &str =
        "@IF\nCITYTAKEN\ncity=ANYCITY\n@THEN\nTEXT\nA city fell.\nENDTEXT\n@ENDIF\n";

    pub(crate) fn rules() -> Rules {
        tot_kit::parse_rules(concat!(
            include_str!("../tests/fixtures/campaign-rules.txt"),
            "\n",
            include_str!("../tests/fixtures/builtin-settings.txt")
        ))
    }

    pub(super) fn events(text: &str) -> EventEngine {
        EventEngine::new(tot_kit::parse_events(text).unwrap())
    }

    /// Civ 2, a computer's and ranked above civ 1, holds its capital (slot `slot`) and five more
    /// cities; a unit of civ 1 stands beside the empty capital.
    pub(crate) fn place(w: &mut WorldState, template: &crate::City, slot: usize, human: bool) {
        w.map.terrain.fill(1);
        w.map.landmass.fill(1);
        w.map.improvements.fill(0);
        w.map.visible.fill(255);
        w.cities = (0..6)
            .map(|i| {
                let mut c = template.clone();
                (c.map_id, c.city_id, c.owner, c.original_owner) = (0, i as u32 + 1, 2, 2);
                (c.x, c.y) = (8 + 6 * ((i + 6 - slot) % 6) as u16, CAPITAL.1);
                (c.size, c.buildings, c.flags, c.building) = (9, [0; 5], 0, 1);
                if i == slot {
                    c.buildings[0] = 1 << PALACE;
                }
                c
            })
            .collect();
        for i in 0..6 {
            let at = w.map.stored_index(8 + 6 * i, CAPITAL.1).unwrap();
            w.map.improvements[at] = 2;
            w.map.owner[at] = 2;
        }
        let mut army = w.units[0].clone();
        (army.id, army.type_id, army.owner, army.home) = (1, 1, 1, crate::NO_HOME);
        (army.x, army.y, army.moves_left, army.goto) = (6, 4, 3, None);
        (army.orders, army.carrier) = (crate::unit_orders::NONE, None);
        w.units = vec![army].into();
        w.human_mask = u8::from(human) << 1;
        w.difficulty = 3;
        w.diplomacy[1][2] = 0x2001;
        w.diplomacy[2][1] = 0x2001;
        w.treasury = [0, 100, 5000, 0, 0, 0, 0, 0];
        w.refresh_city_statistics();
        w.ai_state.power_ranks = [0, 1, 7, 3, 4, 5, 6, 0];
        w.ai_state.power_reference = 1;
    }

    pub(crate) fn world(slot: usize, human: bool) -> WorldState {
        let mut w = crate::newgame::generate(Default::default(), &rules()).unwrap();
        let template = crate::boot(&crate::tests_support::synthetic_save(), 1).cities[0].clone();
        place(&mut w, &template, slot, human);
        w
    }

    pub(crate) fn occupy(
        w: &mut WorldState,
        events: Option<&mut EventEngine>,
        city: usize,
    ) -> OrderResult {
        w.apply_order(&rules(), events, 1, Order::OccupyCity { unit: 0, city })
    }

    /// The civs that hold a city.
    pub(crate) fn holders(w: &WorldState) -> u8 {
        w.cities
            .iter()
            .filter(|c| c.city_id != 0)
            .fold(0, |m, c| m | 1 << (c.owner & 7))
    }

    #[test]
    fn a_capital_taken_splits_its_civ_unless_the_scenario_forbids_it() {
        for human in [true, false] {
            let base = world(0, human);
            let mut plain = base.clone();
            assert!(matches!(
                occupy(&mut plain, None, 0),
                OrderResult::Occupied { razed: false, .. }
            ));
            assert_eq!(holders(&plain).count_ones(), 3, "a civil war");
            let mut kept = base.clone();
            let mut engine = events(&format!("{TAKEN}{SHIPPED}"));
            occupy(&mut kept, Some(&mut engine), 0);
            assert_eq!(holders(&kept), 0b110, "no civil war");
            assert_eq!(kept.ai_state.alive_mask, base.ai_state.alive_mask);
            assert_eq!(engine.log.len(), 1, "CITYTAKEN fires as before");
            // `0x53d2e6`: the central city starts a Palace, and none is bought.
            let building: Vec<usize> = (0..6).filter(|&i| kept.cities[i].building == -1).collect();
            assert_eq!(building, [kept.central_city(2).unwrap()]);
            assert!(kept.cities.iter().all(|c| !c.has_building(PALACE)));
        }
    }

    /// #866, by ordinary orders: an attack fires `unit=ANYUNIT`, a capture `city=ANYCITY`, and the
    /// words of other places do not.
    #[test]
    fn orders_reach_the_events_of_any_unit_and_any_city() {
        let told = |trigger: &str| {
            events(&format!(
                "@IF\n{trigger}\nattacker=ANYBODY\ndefender=ANYBODY\n@THEN\nTEXT\nSeen.\nENDTEXT\n@ENDIF\n"
            ))
        };
        for (word, seen) in [
            ("ANYUNIT", 1),
            ("anyUnit ", 1),
            ("ANYBODY", 0),
            ("ANYONE", 0),
        ] {
            let mut w = world(0, false);
            let mut enemy = w.units[0].clone();
            (enemy.id, enemy.owner, enemy.x) = (2, 2, 4);
            w.units.push(enemy);
            let mut engine = told(&format!("UNITKILLED\nunit={word}"));
            let order = Order::Move {
                unit: 0,
                to: (4, 4),
            };
            let out = w.apply_order(&rules(), Some(&mut engine), 1, order);
            assert_eq!(w.units.iter().filter(|u| u.id != 0).count(), 1, "{out:?}");
            assert_eq!(engine.log.len(), seen, "unit={word}");
        }
        for (word, seen) in [
            ("ANYCITY", 1),
            ("AnyCity", 1),
            ("ANYBODY", 0),
            ("ANYUNIT", 0),
        ] {
            let mut engine = told(&format!("CITYTAKEN\ncity={word}"));
            occupy(&mut world(0, false), Some(&mut engine), 0);
            assert_eq!(engine.log.len(), seen, "city={word}");
        }
    }

    /// Scenarios without a NOSCHISM event for the victim, and games without events, end alike.
    #[test]
    fn events_of_other_kinds_change_nothing() {
        let base = world(0, true);
        let mut plain = base.clone();
        occupy(&mut plain, None, 0);
        for text in [
            "",
            TAKEN,
            "@IF\nNOSCHISM\ndefender=Nobody Here\n@THEN\nCHANGEMONEY\nreceiver=Barbarians\namount=9\n@ENDIF\n",
        ] {
            let mut w = base.clone();
            let mut engine = events(text);
            occupy(&mut w, Some(&mut engine), 0);
            assert_eq!(w.checksum(), plain.checksum(), "{text}");
            assert_eq!(engine.fired_count(), 0);
        }
        // A city that is no capital asks nobody.
        let mut w = base.clone();
        w.cities[0].buildings = [0; 5];
        let mut engine = events(&SHIPPED.replace("@THEN\n", "@THEN\nJUSTONCE\n"));
        occupy(&mut w, Some(&mut engine), 0);
        assert_eq!(engine.fired_count(), 0);
    }

    /// The actions run before the loot is worked out, and before CITYTAKEN; JUSTONCE is spent and
    /// still protects, DELAY waits, and `TriggerDefender` is the named victim.
    #[test]
    fn the_events_actions_run_before_the_loot_and_citytaken() {
        let base = world(0, true);
        let name = base.civ_name(2);
        let act = |who: &str, actions: &str| {
            format!("@IF\nNOSCHISM\ndefender={who}\n@THEN\n{actions}@ENDIF\n")
        };
        let text = |t: &str| format!("TEXT\n{t}\nENDTEXT\n");
        let pay = |who: &str| format!("CHANGEMONEY\nreceiver={who}\namount=-4000\n");
        let run = |body: &str| {
            let (mut w, mut engine) = (base.clone(), events(body));
            occupy(&mut w, Some(&mut engine), 0);
            (w, engine)
        };
        let looted = |gold: i32| super::loot(9, gold, base.ai_state.population[2]);
        let (w, _) = run(SHIPPED);
        assert_eq!(w.treasury[1..3], [100 + looted(5000), 5000 - looted(5000)]);
        let body = act(
            &name,
            &format!("JUSTONCE\n{}{}", pay("TriggerDefender"), text("Held.")),
        );
        let (mut w, mut engine) = run(&format!("{TAKEN}{body}"));
        assert_ne!(looted(1000), looted(5000));
        assert_eq!(w.treasury[1..3], [100 + looted(1000), 1000 - looted(1000)]);
        let log: Vec<&str> = engine.log.iter().map(|t| t.text.trim()).collect();
        assert_eq!(log, ["Held.", "A city fell."]);
        // Spent, it goes on preventing the war and does nothing else.
        let gold = w.treasury;
        assert_eq!(engine.fired_count(), 1);
        assert!(w.schism_prevented(&rules(), &mut engine, 2));
        assert_eq!((w.treasury, engine.log.len()), (gold, 2));
        // With ANYBODY the trigger has no defender; a DELAY keeps the actions for later.
        let (w, _) = run(&act("ANYBODY", &pay("TriggerDefender")));
        assert_eq!(w.treasury[2], 5000 - looted(5000));
        let (w, engine) = run(&act("ANYBODY", &format!("{}DELAY\ndelay=2\n", pay(&name))));
        assert_eq!(w.treasury[2], 5000 - looted(5000));
        assert_eq!(engine.pending.len(), 1);
        assert_eq!(holders(&w), 0b110);
    }

    /// An `@AND` half acts alone and leaves the other half's event unarmed.
    #[test]
    fn a_noschism_half_does_not_arm_its_event() {
        let mut w = world(0, true);
        let mut engine = events(
            "@IF\nNOSCHISM\ndefender=ANYBODY\n@AND\nCITYTAKEN\ncity=ANYCITY\n@THEN\nTEXT\nOnce.\nENDTEXT\n@ENDIF\n",
        );
        occupy(&mut w, Some(&mut engine), 0);
        assert_eq!(
            engine.log.len(),
            1,
            "CITYTAKEN finds its other half unmarked"
        );
        assert_eq!(holders(&w), 0b110);
    }

    /// Engine policy: the scenario's own action may destroy the captured city, also in the last
    /// slot, which then no longer exists.
    #[test]
    fn an_action_that_destroys_the_city_ends_the_capture() {
        for slot in [0, 5] {
            let mut w = world(slot, true);
            let mut engine = events(&format!(
                "{TAKEN}@IF\nNOSCHISM\ndefender=ANYBODY\n@THEN\nCHANGETERRAIN\nterraintype=2\nmaprect\n8,4,8,4,8,4,8,4\n@ENDIF\n"
            ));
            assert_eq!(
                occupy(&mut w, Some(&mut engine), slot),
                OrderResult::Occupied {
                    city: slot,
                    razed: true
                }
            );
            assert_eq!(w.city_at(CAPITAL.0, CAPITAL.1), None);
            assert_eq!(holders(&w), 0b100);
            assert_eq!(w.treasury[1..3], [100, 5000]);
            assert!(engine.log.is_empty(), "a razed city fires no CITYTAKEN");
        }
    }

    /// The original's unit AI (`original-units-1`) captures through the same order.
    #[test]
    fn the_original_unit_ai_captures_under_the_same_gate() {
        use crate::campaign::{AiPolicy, Campaign};
        let policy = AiPolicy::OriginalUnits1;
        let mut c = Campaign::with_policy(Default::default(), rules(), policy).unwrap();
        c.advance(1).unwrap();
        let template = crate::boot(&crate::tests_support::synthetic_save(), 1).cities[0].clone();
        let mut base = c.game.world.clone();
        assert!(base.native_ai.is_some());
        place(&mut base, &template, 0, false);
        let (mut split, mut kept) = (0, 0);
        for seed in 0..20 {
            for forbidden in [false, true] {
                let mut w = base.clone();
                w.combat_rng = crate::combat::CrtRand::new(seed * 7919);
                (w.units[0].orders, w.units[0].goto) = (crate::goto::GOTO, Some(CAPITAL));
                let mut engine = events(if forbidden { SHIPPED } else { TAKEN });
                for _ in 0..4 {
                    w.apply_order(&rules(), Some(&mut engine), 1, Order::UnitAi);
                }
                if w.cities[0].owner != 1 {
                    continue;
                }
                assert_eq!(holders(&w) == 0b110, forbidden, "seed {seed}");
                *(if forbidden { &mut kept } else { &mut split }) += 1;
            }
        }
        assert!(split > 0 && kept > 0, "{split} {kept}");
    }

    /// The installed scenarios that forbid a schism, each with its own event file.
    #[test]
    fn the_installed_scenarios_forbid_every_schism() {
        let Some(home) = std::env::var_os("CIVTOT_HOME").map(std::path::PathBuf::from) else {
            return;
        };
        let base = world(0, true);
        for file in [
            "FallRome/Events.txt",
            "Midgard/Events.txt",
            "Fantasy/events.txt",
            "Scenario/ToT_AE-1200BC/Events.txt",
            "Scenario/ToT_Constantine/Events.txt",
            "Scenario/Hannibal/Part2/events2_base.txt",
        ] {
            let Ok(bytes) = std::fs::read(home.join(file)) else {
                continue;
            };
            let mut w = base.clone();
            let mut engine = events(&tot_kit::latin1(&bytes));
            occupy(&mut w, Some(&mut engine), 0);
            assert_eq!(holders(&w), 0b110, "{file}");
        }
    }

    /// Inciting never reaches the gate: beside the Palace the mission is refused (`0x4a4d03`).
    #[test]
    fn a_capital_cannot_be_incited() {
        let mut w = world(0, true);
        w.treasury[1] = 1_000_000;
        w.units[0].type_id = crate::diplomat::SPY_TYPE;
        assert_eq!(w.incite_quote(0, 0), Err(crate::incite::Refusal::TooClose));
    }
}

/// What a capture does after a civil war (backlog row 12): the loot, the search for a new Palace,
/// and the Palace the central city starts when no civ is free.
#[cfg(test)]
mod after_the_war_tests {
    use super::no_schism_tests::{holders, occupy, rules, world};
    use super::{loot, OccupationEntry};
    use crate::founding::PALACE;
    use crate::player::OrderResult;
    use crate::WorldState;

    fn ints(text: &str) -> Vec<i32> {
        text.split(',')
            .filter(|v| *v != "-")
            .map(|v| v.parse().unwrap())
            .collect()
    }

    fn groups(text: &str) -> Vec<Vec<i32>> {
        text.split('+').filter(|g| *g != "-").map(ints).collect()
    }

    /// The generated world cut to the probe's 40 by 30 map: grassland, no unit and no city.
    fn ground() -> WorldState {
        let mut w = world(0, false);
        let m = &mut w.map;
        (m.stored_w, m.stored_h) = (20, 30);
        for bytes in [
            &mut m.terrain,
            &mut m.landmass,
            &mut m.site_bits,
            &mut m.fertility,
            &mut m.improvements,
            &mut m.visible,
            &mut m.owner,
        ] {
            *bytes = vec![0; 600];
        }
        for known in &mut m.known_improvements {
            *known = vec![0; 600];
        }
        for bits in [&mut m.special, &mut m.river, &mut m.road, &mut m.rail] {
            *bits = vec![false; 600];
        }
        m.terrain.fill(2);
        m.landmass.fill(1);
        m.owner.fill(15);
        (w.game_flags, w.diplomacy) = (0, [[0; 8]; 8]);
        w
    }

    /// `tools/civil_war_capture_check.py`: 2,600 native captures, the civil war run inside the
    /// routine. First its part up to `0x53d2ee` alone, then the whole capture for the loot's payment.
    #[test]
    fn native_civil_war_capture_vectors() {
        let (rules, base) = (rules(), ground());
        let (city, unit) = (base.cities[0].clone(), base.units[0].clone());
        let (mut wars, mut bought, mut marked, mut quiet) = (0, 0, 0, 0);
        for line in include_str!("../../../docs/evidence/civil-war-capture-vectors.txt")
            .lines()
            .filter(|l| !l.starts_with('#'))
        {
            let (given, native) = line.split_once('\t').unwrap();
            let f: Vec<&str> = given.split(' ').collect();
            let o: Vec<&str> = native.split(' ').collect();
            let (captor, victim): (u8, u8) = (f[0].parse().unwrap(), f[1].parse().unwrap());
            let target: usize = f[9].parse().unwrap();
            let mut w = base.clone();
            w.human_mask = f[2].parse::<u8>().unwrap() << captor;
            w.difficulty = f[3].parse().unwrap();
            w.ai_state.power_reference = f[4].parse().unwrap();
            w.cities = groups(f[8])
                .iter()
                .enumerate()
                .map(|(i, v)| {
                    let mut c = city.clone();
                    (c.x, c.y, c.map_id, c.city_id) = (v[0] as u16, v[1] as u16, 0, i as u32 + 1);
                    (c.owner, c.original_owner) = (v[2] as u16, v[2] as u8);
                    (c.size, c.building) = (v[3] as u16, 0);
                    c.buildings = [(v[4] as u8) << PALACE, 0, 0, 0, 0];
                    c
                })
                .collect();
            for v in groups(f[8]) {
                let at = w.map.stored_index(v[0] as u16, v[1] as u16).unwrap();
                (w.map.improvements[at], w.map.owner[at]) = (2, v[2] as u8);
                w.map.landmass[at] = v[5] as u8;
            }
            w.units = groups(f[10])
                .iter()
                .enumerate()
                .map(|(i, v)| {
                    let mut u = unit.clone();
                    (u.x, u.y, u.id, u.type_id) = (v[0] as u16, v[1] as u16, i as u32 + 1, 2);
                    (u.owner, u.home, u.stack_pos) =
                        (v[2] as u8, crate::home_of_byte(v[3] as u8), 0);
                    u
                })
                .collect();
            w.city_counts = std::array::from_fn(|c| {
                w.cities
                    .iter()
                    .filter(|k| usize::from(k.owner) == c)
                    .count() as i16
            });
            w.ai_state.alive_mask = (1..8)
                .filter(|&c| w.civ_alive(c))
                .fold(0, |m, c| m | 1 << c);
            w.ai_state.power_ranks = std::array::from_fn(|c| ints(f[5])[c] as u8);
            w.ai_state.population = std::array::from_fn(|c| ints(f[6])[c] as i16);
            w.treasury = std::array::from_fn(|c| ints(f[7])[c]);
            let mut part = w.clone();
            let ctx = part.capture_context(victim);
            let out = part.capital_phase(&rules, target, captor, 0, &ctx);
            let steps: Vec<&str> = o[0].split(',').collect();
            let asked = steps.contains(&format!("war:{victim}").as_str());
            assert_eq!(
                out.steps.contains(&format!("civil_war:{victim}")),
                asked,
                "{line}"
            );
            let native_new = steps.iter().any(|s| s.starts_with("new:"));
            let born = part.ai_state.alive_mask & !w.ai_state.alive_mask;
            assert_eq!(born != 0, native_new, "{line}");
            assert_eq!(out.loot, o[1].parse::<i32>().unwrap(), "{line}");
            assert_eq!(part.treasury.to_vec(), ints(o[2]), "{line}");
            let palaces: Vec<i32> = part
                .cities
                .iter()
                .map(|c| i32::from(c.has_building(PALACE)))
                .collect();
            assert_eq!(palaces, ints(o[3]), "{line}");
            let marks: Vec<i32> = (0..part.cities.len() as i32)
                .filter(|&i| part.cities[i as usize].building == -1)
                .collect();
            assert_eq!(marks, ints(o[4]), "{line}");
            let owners: Vec<i32> = part.cities.iter().map(|c| i32::from(c.owner)).collect();
            assert_eq!(owners, ints(o[5]), "{line}");
            let people = part.ai_state.population.map(i32::from).to_vec();
            assert_eq!(people, ints(o[6]), "{line}");
            let search: Vec<&str> = out
                .steps
                .iter()
                .filter_map(|s| s.strip_suffix(":99"))
                .collect();
            let native_search: Vec<&str> = steps
                .iter()
                .filter(|s| s.starts_with("palace:"))
                .copied()
                .collect();
            assert_eq!(search, native_search, "{line}");
            let entry = OccupationEntry {
                city: target,
                owner: captor,
                old_owner: victim,
                size: w.cities[target].size,
                recapture: false,
                known_to: 0,
            };
            let taken = w.capture_city(&rules, None, entry, 0);
            assert_eq!(w.treasury.to_vec(), ints(o[7]), "{line}");
            assert_eq!(
                taken.plunder,
                part.treasury[usize::from(victim)] - ints(o[7])[usize::from(victim)],
                "{line}"
            );
            wars += usize::from(native_new);
            bought += usize::from(native_new && !search.is_empty());
            marked += usize::from(asked && !native_new && marks.len() == 1);
            quiet += usize::from(!asked);
        }
        assert_eq!((wars, bought, marked, quiet), (1121, 291, 1036, 443));
    }

    /// By an ordinary step: the captor's loot is a share of the half the war leaves.
    #[test]
    fn the_loot_of_a_split_civ_is_worked_out_after_the_war() {
        for human in [true, false] {
            let mut w = world(0, human);
            w.difficulty = 0;
            let before = w.clone();
            let mut split = w.clone();
            assert!(split.run_civil_war(2));
            assert_eq!(split.treasury[2], 2500);
            let expected = loot(9, 2500, split.ai_state.population[2]);
            assert_ne!(expected, loot(9, 5000, before.ai_state.population[2]));
            assert!(matches!(
                occupy(&mut w, None, 0),
                OrderResult::Occupied { razed: false, .. }
            ));
            assert_eq!(holders(&w).count_ones(), 3, "a civil war");
            assert_eq!(w.treasury[1..3], [100 + expected, 2500 - expected]);
        }
    }

    /// By an ordinary step: with every civ alive the capital's loss splits nobody, no Palace is
    /// bought, and the central city of those left starts one instead of its Warriors.
    #[test]
    fn without_a_free_civ_the_central_city_starts_a_palace() {
        for human in [true, false] {
            let mut w = world(0, human);
            for civ in 3..8u8 {
                let mut u = w.units[0].clone();
                (u.id, u.owner, u.x, u.y) = (u32::from(civ), civ, 2 * u16::from(civ), 10);
                w.units.push(u);
            }
            let whole = loot(9, 5000, w.ai_state.population[2]);
            occupy(&mut w, None, 0);
            assert_eq!(holders(&w), 0b110, "no civil war");
            let building: Vec<usize> = (0..6).filter(|&i| w.cities[i].building == -1).collect();
            assert_eq!(building, [w.central_city(2).unwrap()]);
            assert!(w.cities.iter().all(|c| !c.has_building(PALACE)));
            assert_eq!(w.treasury[1..3], [100 + whole, 5000 - whole]);
        }
    }
}
