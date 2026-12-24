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
use crate::{combat::CrtRand, WorldState};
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
    /// Occupy an adjacent undefended surface city with a land combat unit or
    /// a helicopter (an air unit of range 0: branch `0x54e6e8` sends it down
    /// the land path, #564). Validation precedes movement and all RNG/state
    /// changes. The explicit order preserves the meaning of pre-v0.10 `move`
    /// logs.
    pub fn occupy_city(
        &mut self,
        rules: &Rules,
        unit: usize,
        city: usize,
    ) -> Result<Occupation, &'static str> {
        let entry = self.occupation_entry(rules, unit, city)?;
        Ok(self.capture_city(rules, entry, 0))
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
        if !(1..8).contains(&owner) || old_owner >= 8 || old_owner == owner {
            return Err("not a foreign city");
        }
        let t = u.type_id as usize;
        let ground = match rules.unit_domain(t) {
            Some(0) => true,
            Some(crate::air::DOMAIN_AIR) => rules.unit_range(t) == Some(0),
            _ => false,
        };
        if !ground
            || rules.unit_attack(u.type_id as usize).unwrap_or(0) == 0
            || rules.unit_role(u.type_id as usize).is_none_or(|r| r > 1)
        {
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
        // or a zone of control spent the whole allowance.
        let ended = out.zoc_ended || out.landing == Some(crate::air::Landing::Refuelled);
        let spent = if ended {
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
        self.capture_city(rules, entry, 0)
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
        let found = (0..rules.unit_names().len().min(0x51))
            .rev()
            .find(|&t| rules.unit_role(t) == Some(1) && self.can_build_unit(rules, captor, t));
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
    fn raise_partisans(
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
        let mut values = [0i8; 16];
        for (t, value) in values.iter_mut().enumerate() {
            *value = rules.terrain_defense(t).unwrap_or(0) as i8;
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
            let mut map = SiteMap::from_world(self);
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
            self.spawn_unit(rules, 9, victim, x as u16, y as u16);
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
        self.capture_city(rules, entry, mode)
    }

    fn capture_city(&mut self, rules: &Rules, entry: OccupationEntry, mode: i32) -> Occupation {
        let OccupationEntry {
            city,
            owner,
            old_owner,
            size,
            recapture,
            known_to,
        } = entry;
        // The loot is worked out (`0x53cc52`) before the capital moves and the dispatcher takes it
        // from what the old owner holds afterwards.
        let raw = loot(
            size,
            self.treasury[old_owner as usize],
            self.ai_state.population[old_owner as usize],
        );
        // The capture routine's first part (`0x53c765` up to `0x53d2ee`, [`crate::capital`]):
        // MAKEAGGRESSION of the conqueror against the old owner (its treaty-break consequences
        // `0x44af04` are not modelled), the treaty bits and the old owner's new Palace.
        let ctx = self.capture_context(old_owner);
        self.capital_phase(rules, city, owner, mode, &ctx);
        let plunder = raw.clamp(0, self.treasury[old_owner as usize].max(0));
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
            remaining_population(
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
            )
        };
        let razed = population == 0;
        let old_building = self.cities[city].building;
        if razed {
            self.destroy_surface_city(rules, city);
        } else {
            self.displace_city_units(rules, city, Some(old_owner));
            let c = &mut self.cities[city];
            c.owner = u16::from(owner);
            c.original_owner = old_owner;
            c.size = population;
            c.building = 0; // the new owner's policy chooses through SetProduction
            c.flags |= crate::founding::CITY_REFRESH;
            self.upgrade_obsolete_units(rules, owner);
        }
        // The technology the conqueror takes with the city (`0x53e702`, [`crate::conquest_tech`])
        // comes before the production part (`0x53e8b5`), so a build the new advance unlocks is kept.
        self.conquest_technology(rules, owner, old_owner);
        if !razed {
            self.captured_production(rules, city, owner, old_owner, old_building);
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
