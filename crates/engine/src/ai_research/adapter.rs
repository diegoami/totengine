//! Classic parsed Rules and world-state adapters for the mechanics boundary.
use super::{choose, value, AdvanceValue, Candidate, Context, ValueCity, ValueContext, ValueRules};
use crate::combat::CrtRand;
use crate::rng::GameRng;
use crate::WorldState;
use tot_kit::Rules;

const PHILOSOPHY: usize = 60;
/// Civ word `+0`: a free advance waits for the next science.
const FREE_ADVANCE: u16 = 0x20;

impl ValueRules {
    /// Parse classic scoring tables, rejecting unresolved references and
    /// unsupported numeric fields instead of silently substituting priorities.
    /// Unused advance/unit slots are disabled. Original text annotations after
    /// the fixed unit/wonder tables do not become extra definitions.
    pub fn from_rules(rules: &Rules) -> Result<Self, String> {
        let advances = rules.advances().max(tot_kit::ADVANCE_IDS.len());
        let techs = rules.section("CIVILIZE").ok_or("missing CIVILIZE")?;
        if techs.rows.is_empty() {
            return Err("research scoring requires advances".into());
        }
        let full = techs.rows.len() >= tot_kit::ADVANCE_IDS.len();
        let reference = |raw: Option<&str>| -> Result<i16, String> {
            match raw.map(str::trim) {
                Some(raw) if raw.eq_ignore_ascii_case("nil") => Ok(-1),
                Some(raw) if raw.eq_ignore_ascii_case("no") => Ok(-2),
                // The native resolver 0x490440 matches the executable's
                // fixed slot identifiers exactly, not the row comments
                // (Roman Civil Wars writes `; Mat;50`, AE 1200 BC
                // `; AFl Advanced Flight`): tot_kit::Rules::advance_slot.
                // A name that none has is -3 and counts as known (`0x49c820`).
                Some(abbrev) if full => Ok(rules.advance_slot(abbrev).map_or(-3, |id| id as i16)),
                Some(abbrev) => rules
                    .advance_slot(abbrev)
                    .map(|id| id as i16)
                    .ok_or_else(|| format!("unresolved research scoring reference: {abbrev}")),
                None => Err("missing research scoring reference".into()),
            }
        };
        let mut result = Self {
            advances: vec![
                AdvanceValue {
                    base: 0,
                    modifier: 0,
                    prerequisites: [-2; 2],
                };
                advances
            ],
            unit_prerequisites: [-2; 80],
            improvement_prerequisites: [-2; 68],
            wonder_expiry: [-1; 28],
            growth_limits: [0; 2],
        };
        // A file may have more rows than advances (Lost Colony).
        for (id, row) in techs.rows.iter().take(advances).enumerate() {
            let number = |field: usize| {
                row.get(field)
                    .and_then(|n| n.trim().parse::<i8>().ok())
                    .ok_or_else(|| format!("invalid signed scoring field {field} for advance {id}"))
            };
            result.advances[id] = AdvanceValue {
                base: number(1)?,
                modifier: number(2)?,
                prerequisites: [
                    reference(row.get(3).map(String::as_str))?,
                    reference(row.get(4).map(String::as_str))?,
                ],
            };
        }
        let units = rules.section("UNITS").ok_or("missing UNITS")?;
        // The original's unit loader reads exactly 80 rows (civ2.bak loop
        // bound at 0x413559); Roman Civil Wars' 81st row is never read.
        for (id, row) in units.rows.iter().enumerate().take(80) {
            if rules.unit_domain(id).is_none() || rules.unit_role(id).is_none() {
                // A text-only footer is retained by the permissive Rules reader.
                if row.len() != 1 || id + 1 != units.rows.len() {
                    return Err(format!("invalid research scoring unit {id}"));
                }
                continue;
            }
            result.unit_prerequisites[id] = reference(rules.unit_prereq_raw(id))?;
        }
        let improvements = rules.section("IMPROVE").ok_or("missing IMPROVE")?;
        if improvements.rows.len() != 68 {
            return Err("research scoring requires the classic 68 improvement rows".into());
        }
        for (id, prerequisite) in result.improvement_prerequisites.iter_mut().enumerate() {
            *prerequisite = reference(rules.improvement_prereq_raw(id))?;
        }
        let expiry = rules.section("ENDWONDER").ok_or("missing ENDWONDER")?;
        if expiry.rows.len() < 28 {
            return Err("research scoring requires 28 wonder expiry rows".into());
        }
        for (id, row) in expiry.rows.iter().take(28).enumerate() {
            result.wonder_expiry[id] = reference(row.first().map(String::as_str))?;
        }
        for (i, row) in [9, 10].into_iter().enumerate() {
            result.growth_limits[i] = rules
                .cosmic_row(row)
                .and_then(|n| u8::try_from(n).ok())
                .ok_or_else(|| format!("invalid research growth limit COSMIC {row}"))?;
        }
        Ok(result)
    }
}

impl ValueContext {
    /// Build a privileged mechanics context, with current knowledge masks and
    /// a freshly counted naval roster. Other AI caches retain the world state.
    /// This does not extend the player observation or mutate world RNG/state.
    /// Leader traits come from Rules; saved custom human-leader overrides are
    /// outside this adapter's contract.
    pub fn from_world(world: &WorldState, rules: &Rules, civ: u8) -> Result<Self, String> {
        if !(1..8).contains(&civ) {
            return Err("invalid research scoring civilization".into());
        }
        let c = usize::from(civ);
        let leader_id = world.ai_state.leader_ids[c];
        let leader = usize::try_from(leader_id)
            .ok()
            .filter(|&id| id < 21)
            .ok_or("research scoring requires a classic leader index 0..20")?;
        let leader_modifier = rules
            .section("LEADERS")
            .and_then(|s| s.rows.get(leader))
            .and_then(|row| row.get(9))
            .and_then(|n| n.trim().parse::<i8>().ok())
            .ok_or("missing or invalid LEADERS civilized modifier")?;
        let leader_modifier = world.temper(c).map_or(leader_modifier, |t| t.civilize);
        let scenario_flags = world
            .ai_state
            .scenario_flags
            .ok_or("research scoring requires located scenario flags")?;
        let mut sea_units = 0i16;
        for unit in &world.units {
            if unit.id != 0
                && unit.owner == civ
                && rules.unit_domain(unit.type_id as usize) == Some(2)
            {
                sea_units = sea_units.wrapping_add(1);
            }
        }
        Ok(Self {
            civ,
            human_mask: world.human_mask,
            game_flags: world.research_settings.flags,
            scenario_flags,
            leader_id,
            leader_modifier,
            acquired: world.research.map(|s| s.acquired),
            reputations: world.ai_state.reputation,
            treaties: world.diplomacy[c],
            city_landmasses: world.ai_state.city_landmasses,
            tech_owner_masks: std::array::from_fn(|tech| {
                world.techs.iter().enumerate().fold(0, |mask, (c, bits)| {
                    mask | (u8::from(bits[tech / 8] & (1 << (tech % 8)) != 0) << c)
                })
            }),
            sea_units,
            cities: world
                .cities
                .iter()
                .map(|city| ValueCity {
                    owner: city.owner as u8,
                    size: city.size as u8 as i8,
                    live: city.city_id != 0,
                })
                .collect(),
            wonder_cities: world.wonders,
        })
    }
}

impl WorldState {
    /// `0x4a1ebf` for a civ run by the original's AI, whose stored science has just grown: a discovery at
    /// `cost`, and at once the free one that waits for it. The next advance is taken up with the first science
    /// after that, never in the same call.
    pub(crate) fn receive_native_science(
        &mut self,
        rules: &Rules,
        civ: u8,
        cost: i32,
    ) -> Option<usize> {
        let c = usize::from(civ);
        if self.research[c].target < 0 {
            if self.research[c].progress != 0 {
                self.choose_native_research(rules, civ);
            }
            return None;
        }
        let mut found = None;
        if cost <= i32::from(self.research[c].progress) {
            found = self.discover_native_research(rules, civ);
        }
        if self.ai_state.civ_flags[c] & FREE_ADVANCE != 0 {
            self.ai_state.civ_flags[c] &= !FREE_ADVANCE;
            found = self.discover_native_research(rules, civ).or(found);
        }
        found
    }

    /// `0x4a145e(civ, 0)`: the advance in hand is learnt, or one taken up now.
    fn discover_native_research(&mut self, rules: &Rules, civ: u8) -> Option<usize> {
        let c = usize::from(civ);
        if self.research[c].target < 0 {
            self.choose_native_research(rules, civ);
        }
        let advance = usize::try_from(self.research[c].target).ok()?;
        (self.research[c].progress, self.research[c].target) = (0, -1);
        self.grant_advance_with_rules(rules, civ, advance)
            .then_some(advance)
    }

    /// `0x49e97b`: the first civ with Philosophy has a free advance coming (#863). A civ run by the
    /// original's AI takes it with its science, as there; the others choose in their next order phase,
    /// like Darwin's Voyage, or have the advance in hand with their next science
    /// ([`WorldState::add_research`]).
    pub(crate) fn note_first_discovery(&mut self, civ: u8, advance: usize) {
        let c = usize::from(civ);
        if advance != PHILOSOPHY {
            return;
        }
        if self.runs_native_production(civ) {
            self.ai_state.civ_flags[c] |= FREE_ADVANCE;
        } else {
            self.free_research[c] = self.free_research[c].saturating_add(1);
        }
    }

    /// `0x4a1436`: the civ takes up an advance (`0x49f98b`), or none. The count of ships is the strategy
    /// pass's (`0x5f6912`), as the original reads it.
    ///
    /// Engine policy: the draws come from the AI block's own stream, through a CRT generator seeded from it.
    pub(crate) fn choose_native_research(&mut self, rules: &Rules, civ: u8) {
        let c = usize::from(civ);
        let ai = self.native_ai.as_mut().expect("a civ run natively");
        let mut rng = CrtRand::new(ai.rng.next_u32());
        let ships = ai.tables[c].ships as i16;
        let chosen = self.native_research_choice(rules, civ, ships, &mut rng);
        let tally = &mut self.native_ai.as_mut().unwrap().tally;
        match chosen {
            Some(advance) => {
                tally.research_choices += 1;
                self.research[c].target = advance as i16;
            }
            None => tally.research_without_choice += 1,
        }
    }

    /// `0x49f98b(civ)` for a computer civ of this world.
    fn native_research_choice(
        &self,
        rules: &Rules,
        civ: u8,
        ships: i16,
        rng: &mut CrtRand,
    ) -> Option<usize> {
        let candidates = self.research_candidates(rules, civ, Some(ships)).ok()?;
        let context = Context {
            human: false,
            difficulty: self.difficulty,
            acquired: self.research[usize::from(civ)].acquired,
        };
        choose(&candidates, context, rng)
    }

    /// Original-selector candidate values and gates from privileged mechanics
    /// inputs. This does not grant these inputs to a player observation.
    /// Unlike the broader player research gate, the original selector requires
    /// a zero leader-group flag (0x4a2098), excluding flag 1 as well as flag 2.
    pub fn native_research_candidates(
        &self,
        rules: &Rules,
        civ: u8,
    ) -> Result<Vec<Candidate>, String> {
        self.research_candidates(rules, civ, None)
    }

    fn research_candidates(
        &self,
        rules: &Rules,
        civ: u8,
        ships: Option<i16>,
    ) -> Result<Vec<Candidate>, String> {
        let tables = ValueRules::from_rules(rules)?;
        let mut context = ValueContext::from_world(self, rules, civ)?;
        context.sea_units = ships.unwrap_or(context.sea_units);
        if let Some(groups) = rules.section("CIVILIZE2") {
            for row in groups.rows.iter().take(tables.advances.len()) {
                let group = row
                    .first()
                    .and_then(|n| n.trim().parse::<i32>().ok())
                    .ok_or("invalid research scoring technology group")?;
                if !(-1..8).contains(&group) {
                    return Err("unsupported research scoring technology group".into());
                }
            }
        }
        let count = tables.advances.len().min(self.advances(rules).max(100));
        let candidate = |id: usize| {
            let tech = tables.advances[id];
            Candidate {
                eligible: !context.knows(id as i16, civ as usize)
                    && tech
                        .prerequisites
                        .iter()
                        .all(|&p| context.knows(p, civ as usize))
                    && self.tech_group_flag(rules, civ, id) == 0,
                value: value(&tables, &context, id).expect("validated scoring context"),
            }
        };
        Ok((0..count).map(candidate).collect())
    }
}
