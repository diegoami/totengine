//! Air units (#564): fuel, crashes, refuelling, attacks and carriers, from
//! the unpatched `civ2.bak` unit move `0x54c69b` and battle `0x541425`
//! (`tools/air_units_check.py`, `docs/evidence/air-units*`).
//!
//! An air unit's turns aloft live in unit byte `+0x0f`, the byte settlers
//! use for terrain work ([`crate::Unit::work`]); the type's range is the
//! `@UNITS` range column (type byte `+0x0b`).
//!
//! * A step costs one movement point on any terrain and ignores zones of
//!   control.
//! * After every step, attack or Skip Turn the original asks whether the
//!   unit's tile refuels it (`0x550186`): a city, an owned airbase (any civ),
//!   a Carrier in its stack, or, for a missile, a Submarine. If so the
//!   counter is reset, the unit's movement ends (`0x56cddc`) and it goes
//!   to the bottom of its stack (`0x569cd5`), unless a
//!   range-1 unit with movement left has just attacked. Otherwise a unit
//!   with a range that has no movement left adds a turn aloft, and crashes
//!   (`FUEL`) when the count reaches its range (`0x5503aa`).
//! * A range-0 air unit (a helicopter) never counts turns aloft.
//! * An attack by a unit without the attack-air flag on a tile with no city
//!   or airbase that holds an air unit of range above 1 and no Carrier is
//!   refused (`FIGHTER`, `0x54d6f1` with the stack counts of `0x56b64b`).
//! * A surviving attacker of range other than 1 spends all its movement;
//!   a missile is spent by its attack (`0x54502c`, `0x5451d4`).
//! * A Carrier sails with every air unit on its tile, a Submarine with the
//!   missiles there.
//! * Fixed-wing air units do not enter foreign cities (`OCCUPY`, branch
//!   `0x54e6e8`).

use crate::WorldState;
use tot_kit::Rules;

pub const DOMAIN_AIR: u8 = 1;
/// `@UNITS` flag bit 4: can attack air units (Fighters).
pub const FLAG_ATTACK_AIR: u32 = 1 << 4;
/// `@UNITS` flag bit 3: submarine (carries missiles).
pub const FLAG_SUBMARINE: u32 = 1 << 3;
/// `@UNITS` flag bit 7: carries air units (Carrier).
pub const FLAG_CARRIER: u32 = 1 << 7;
/// Tile improvement bits of an airbase (`0x5704a5`).
pub const AIRBASE: u8 = 0x42;

/// What became of an air unit after a step, attack or Skip Turn.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Landing {
    /// It refuelled; its movement is over.
    Refuelled,
    /// It stays aloft.
    Aloft,
    /// It ran out of fuel and is gone.
    Crashed,
}

/// [`WorldState::corrected`]: a unit whose type is destroyed after attacking is gone after a victory too, on
/// land and at sea as in the air.
pub(crate) const SPENT_ATTACKERS: u64 = 1;

/// [`WorldState::corrected`]: the unit table ends where the original ends it ([`Rules::end_unit_table`]). Older games
/// have a unit more, a remark of the file, which their cities may be building.
pub(crate) const UNIT_TABLE: u64 = 8;

/// [`WorldState::corrected`]: a computer's unit spoils a tile that holds several improvements
/// ([`WorldState::pillage_by_barbarian`]); older barbarians leave such a tile alone.
pub(crate) const PILLAGERS: u64 = 16;

/// [`WorldState::corrected`]: the event action MOVEUNIT sends units ([`crate::events::Effect::MoveUnit`]); in older games
/// it does nothing. Asked for where the events have it.
pub(crate) const SENT_UNITS: u64 = 64;

/// The event action DESTROYACIVILIZATION wipes a civ out ([`WorldState::wipe_out`]); in older games it does nothing. Asked
/// for where the events have it, and read as the bit itself, not by [`WorldState::corrected`].
pub(crate) const CIVS_DESTROYED: u64 = 512;

/// The corrections that make a difference under these rules.
pub(crate) fn useful_corrections(rules: &Rules) -> u64 {
    let types = rules.section("UNITS").map_or(0, |s| s.rows.len());
    let spent = |t| rules.unit_flags(t).unwrap_or(0) & crate::combat::FLAG_ONE_SHOT != 0;
    let concerned = (0..types).any(|t| spent(t) && rules.unit_domain(t) != Some(DOMAIN_AIR));
    let hides = |t| rules.unit_flags(t).unwrap_or(0) & FLAG_SUBMARINE != 0;
    let submarines = (0..types).any(|t| hides(t) && rules.unit_attack(t).unwrap_or(0) > 0);
    let by_road = crate::movement::road_steps(rules) != 3;
    let remarks = rules.unit_types() < rules.unit_names().len();
    crate::founding::LATE_FIRST_CITY
        | crate::happiness::MOOD_AS_ORIGINAL
        | PILLAGERS
        | crate::production::UNIT_ENDS_SHIELDS
        | crate::native_ai::EVERY_LAND_ROLE
        | crate::losses::SHIP_TAKES_ALL
        | crate::treasury::UNTAXED_BARBARIANS
        | (if remarks { UNIT_TABLE } else { 0 })
        | (if concerned { SPENT_ATTACKERS } else { 0 })
        | (if submarines {
            crate::native_ai::SHIPS_AS_ORIGINAL
        } else {
            0
        })
        | (if by_road {
            crate::movement::ROAD_STEPS
        } else {
            0
        })
}

impl WorldState {
    fn type_flags(&self, rules: &Rules, unit: usize) -> u32 {
        rules
            .unit_flags(usize::from(self.units[unit].type_id))
            .unwrap_or(0)
    }

    fn air_range(&self, rules: &Rules, unit: usize) -> u32 {
        rules
            .unit_range(usize::from(self.units[unit].type_id))
            .unwrap_or(0)
    }

    /// The figure the original's panel writes after `Moves:` for a unit whose
    /// type has a range of 1 or more (`0x533329`, `tools/unit_fuel_panel_check.py`):
    /// `((range - turns aloft) * allowance - spent) / 3`, in whole moves,
    /// truncated toward zero (it goes negative for a unit past its range).
    /// `None` for a unit without a range: land units, most ships and
    /// helicopters.
    pub fn unit_fuel(&self, rules: &Rules, unit: usize) -> Option<i32> {
        let u = self.units.get(unit).filter(|u| u.id != 0)?;
        let range = i64::from(self.air_range(rules, unit));
        if range < 1 {
            return None;
        }
        let allowance =
            i64::from(self.movement_allowance(rules, usize::from(u.type_id), u.owner, u.damage));
        let spent = allowance - i64::from(u.moves_left);
        let parts = i64::from(self.movement_parts(rules));
        Some((((range - i64::from(u.work)) * allowance - spent) / parts) as i32)
    }

    pub fn is_air(&self, rules: &Rules, unit: usize) -> bool {
        rules.unit_domain(usize::from(self.units[unit].type_id)) == Some(DOMAIN_AIR)
    }

    /// The tile at `(x, y)` is an owned airbase: `0x5704a5` returns the
    /// tile owner of an airbase, -1 when it has none (nibble 15).
    pub fn airbase_at(&self, x: u16, y: u16) -> bool {
        self.map.stored_index(x, y).is_some_and(|i| {
            self.map.improvements[i] & AIRBASE == AIRBASE && self.map.owner[i] & 0x0F != 0x0F
        })
    }

    /// Whether `unit`, an air unit, refuels on its own tile (`0x550186`): a
    /// city, an airbase, a Carrier in its stack or, for a missile, a
    /// Submarine.
    pub fn air_refuels(&self, rules: &Rules, unit: usize) -> bool {
        let (x, y) = (self.units[unit].x, self.units[unit].y);
        if self.city_at(x, y).is_some() || self.airbase_at(x, y) {
            return true;
        }
        let missile = self.type_flags(rules, unit) & crate::combat::FLAG_ONE_SHOT != 0;
        self.tile_stack(x, y).into_iter().any(|i| {
            let flags = self.type_flags(rules, i);
            flags & FLAG_CARRIER != 0 || (missile && flags & FLAG_SUBMARINE != 0)
        })
    }

    /// The fuel check after an air unit's step, attack (`attacked`) or Skip
    /// Turn, on its tile (`0x550186`..`0x55053d`). Not an air unit: `None`.
    pub(crate) fn air_landing(
        &mut self,
        rules: &Rules,
        unit: usize,
        attacked: bool,
    ) -> Option<Landing> {
        if self.units[unit].id == 0 || !self.is_air(rules, unit) {
            return None;
        }
        let range = self.air_range(rules, unit);
        let left = self.units[unit].moves_left;
        if self.air_refuels(rules, unit) && !(range == 1 && left > 0 && attacked) {
            // `0x56cddc` ends its movement; `0x569cd5(unit, 1)` puts it at
            // the bottom of its stack.
            self.units[unit].work = 0;
            self.units[unit].moves_left = 0;
            let (x, y) = (self.units[unit].x, self.units[unit].y);
            let order: Vec<usize> = self
                .tile_stack(x, y)
                .into_iter()
                .filter(|&i| i != unit)
                .chain(std::iter::once(unit))
                .collect();
            self.number_stack(&order);
            return Some(Landing::Refuelled);
        }
        if range == 0 || left > 0 {
            return Some(Landing::Aloft);
        }
        let aloft = self.units[unit].work.wrapping_add(1);
        self.units[unit].work = aloft;
        if i64::from(aloft as i8) >= i64::from(range) {
            self.remove_land_unit(unit);
            return Some(Landing::Crashed);
        }
        Some(Landing::Aloft)
    }

    /// Skip Turn (`0x547530`: the move routine in place): the unit's
    /// movement ends, and an air unit takes the fuel check where it is.
    pub fn skip_turn(&mut self, rules: &Rules, unit: usize) -> Option<Landing> {
        self.units[unit].moves_left = 0;
        if self.is_air(rules, unit) {
            // The move in place re-places the unit, claiming an unowned tile
            // before the fuel check (every native skip does; a tile another
            // civ owns is not modelled here, and only its being owned
            // matters to the airbase test).
            let (x, y, owner) = (
                self.units[unit].x,
                self.units[unit].y,
                self.units[unit].owner,
            );
            if let Some(i) = self.map.stored_index(x, y) {
                if self.map.owner[i] & 0x0F == 0x0F {
                    self.map.owner[i] = owner & 0x0F;
                }
            }
        }
        self.air_landing(rules, unit, false)
    }

    /// Whether `attacker`'s attack on `(x, y)` is refused because only
    /// Fighters attack bombers in the open (`FIGHTER`, `0x54d6f1`).
    pub fn air_attack_refused(&self, rules: &Rules, attacker: usize, x: u16, y: u16) -> bool {
        if self.type_flags(rules, attacker) & FLAG_ATTACK_AIR != 0
            || self.city_at(x, y).is_some()
            || self.airbase_at(x, y)
        {
            return false;
        }
        let stack = self.tile_stack(x, y);
        let bomber = stack
            .iter()
            .any(|&i| self.is_air(rules, i) && i64::from(self.air_range(rules, i)) > 1);
        let carrier = stack
            .iter()
            .any(|&i| self.type_flags(rules, i) & FLAG_CARRIER != 0);
        bomber && !carrier
    }

    /// Whether `attacker`'s attack on units at `(x, y)` is refused because its type has the submarine's flag and they are not
    /// at sea (`0x54d4b5`; a port is land). The original asks no more of the type, so that a scenario's land units and
    /// aircraft with the flag are turned back too, and says nothing (`tools/submarine_step_check.py`).
    pub(crate) fn submarine_refused(&self, rules: &Rules, attacker: usize, x: u16, y: u16) -> bool {
        self.corrections & crate::native_ai::SHIPS_AS_ORIGINAL != 0
            && self.type_flags(rules, attacker) & FLAG_SUBMARINE != 0
            && self.map.terrain_at(x, y) != Some(crate::movement::OCEAN_TERRAIN)
    }

    /// Whether this game plays by a correction the engine got after others had begun: those that asked for it
    /// ([`crate::human::Command::Corrections`]), and all against `original-units-1`.
    pub(crate) fn corrected(&self, correction: u64) -> bool {
        self.corrections & correction != 0
            || (self.native_ai.as_ref()).is_some_and(|ai| ai.civs != 0)
    }

    /// After an attack `attacker` survived (`0x54502c`): an air unit of
    /// range other than 1 spends its movement, and a unit whose type is
    /// destroyed after attacking is spent, on land and sea too (`0x5450ee`, `0x5451f3`:
    /// the Assassin of the Fall of Rome). Returns whether the attacker is gone.
    ///
    /// Older games keep all but the missiles ([`WorldState::corrected`]).
    pub(crate) fn after_attack(&mut self, rules: &Rules, attacker: usize) -> bool {
        let air = self.is_air(rules, attacker);
        if self.units[attacker].id == 0 || !(air || self.corrected(SPENT_ATTACKERS)) {
            return false;
        }
        if air && self.air_range(rules, attacker) != 1 {
            self.units[attacker].moves_left = 0;
        }
        if self.type_flags(rules, attacker) & crate::combat::FLAG_ONE_SHOT != 0 {
            self.remove_land_unit(attacker);
            return true;
        }
        false
    }

    /// A ship or a fixed-wing air unit (range above 0) does not capture a
    /// foreign city: the branch `0x54e6e8` of the move routine sends it to
    /// `OCCUPY` ([`WorldState::occupy_refused`]) or, with an attack of 99
    /// or more, to a nuclear strike ([`WorldState::missile_strike`]). Land
    /// units and helicopters (range 0) capture it.
    pub fn non_capturing(&self, rules: &Rules, unit: usize, x: u16, y: u16) -> bool {
        let owner = self.units[unit].owner;
        let domain = rules.unit_domain(usize::from(self.units[unit].type_id));
        (domain == Some(2) || (domain == Some(DOMAIN_AIR) && self.air_range(rules, unit) > 0))
            && self
                .city_at(x, y)
                .is_some_and(|c| (self.cities[c].owner & 0x0F) as u8 != owner)
    }

    /// The type's signed attack byte reaches 99 (`0x543829`, `0x54e743`).
    pub(crate) fn nuclear_attack(&self, rules: &Rules, unit: usize) -> bool {
        rules
            .unit_attack(usize::from(self.units[unit].type_id))
            .is_some_and(|a| (a as i8) >= 99)
    }

    /// `OCCUPY`: a non-capturing unit below the nuclear attack refuses the
    /// foreign city.
    pub fn occupy_refused(&self, rules: &Rules, unit: usize, x: u16, y: u16) -> bool {
        self.non_capturing(rules, unit, x, y) && !self.nuclear_attack(rules, unit)
    }

    /// A missile (attack of 99 or more, a ship or an air unit of range above
    /// 0) steps into a foreign city: it strikes instead of capturing.
    pub fn missile_strike_applies(&self, rules: &Rules, unit: usize, x: u16, y: u16) -> bool {
        self.non_capturing(rules, unit, x, y) && self.nuclear_attack(rules, unit)
    }

    /// The missile's strike (`0x54383c` in battle, `0x54e7b9` for an
    /// undefended city): the blast `0x540a13(civ, x, y, 1)`
    /// ([`WorldState::detonate`]). An SDI city that turns it back ends the missile
    /// (`0x56a8c2(unit, 1)` in battle, `0x56c376(unit, 1)` at a city); a
    /// blast takes the missile with it as its tile is next to the target.
    /// The original also clears the byte `0x5f68f8[civ][victim]` of the
    /// civ's record (+0x58 of the save's civ block), a field the engine does
    /// not keep.
    pub fn missile_strike(
        &mut self,
        rules: &Rules,
        unit: usize,
        x: u16,
        y: u16,
    ) -> crate::nuclear::Blast {
        let (civ, id) = (self.units[unit].owner, self.units[unit].id);
        // ToTPP asks once no SDI city has turned it back; a refusal gives the same 0, so the missile is spent all the same
        // (*static*, `0x1001239c`, `0x100123bc`).
        let refused = self.nuclear_interceptor(civ, x, y).is_none()
            && !self.scripts_allow(crate::scripts::Hook::UseNuclearWeapon { unit, at: (x, y) });
        let striker = self.striker(rules, unit);
        let blast = if refused {
            crate::nuclear::Blast {
                refused,
                ..Default::default()
            }
        } else {
            self.detonate(rules, civ, x, y, true)
        };
        if (blast.intercepted_by.is_some() || refused) && self.units[unit].id == id {
            self.remove_land_unit(unit);
        }
        if let Some(striker) = striker {
            self.note_strike(striker, (x, y), &blast);
        }
        blast
    }

    /// The air units a ship takes along: all of them on a Carrier's tile,
    /// the missiles on a Submarine's.
    pub(crate) fn air_cargo(&self, rules: &Rules, ship: usize) -> Vec<usize> {
        let flags = self.type_flags(rules, ship);
        let (x, y) = (self.units[ship].x, self.units[ship].y);
        let owner = self.units[ship].owner;
        self.tile_stack(x, y)
            .into_iter()
            .filter(|&i| i != ship && self.units[i].owner == owner && self.is_air(rules, i))
            .filter(|&i| {
                flags & FLAG_CARRIER != 0
                    || (flags & FLAG_SUBMARINE != 0
                        && self.type_flags(rules, i) & crate::combat::FLAG_ONE_SHOT != 0)
            })
            .collect()
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::combat::CrtRand;
    use crate::movement::OCEAN_TERRAIN;

    /// Every correction has a bit of its own. A saved game holds their sum, so no bit may change or serve twice; 256 is
    /// kept for games on several maps.
    #[test]
    fn no_two_corrections_share_a_bit() {
        let bits = [
            SPENT_ATTACKERS,
            crate::movement::ROAD_STEPS,
            crate::founding::LATE_FIRST_CITY,
            UNIT_TABLE,
            PILLAGERS,
            crate::events::EVENTS_APART,
            SENT_UNITS,
            crate::native_ai::parley::whole::TALKS,
            crate::native_ai::parley::troops::TROOPS,
            crate::several_maps::ALL_MAPS,
            CIVS_DESTROYED,
            crate::events::EVENT_RULES,
            crate::totpp::SCENARIO_RULES,
            crate::totpp::SCENARIO_MOVEMENT,
            crate::totpp::SCENARIO_PRODUCTION,
            crate::totpp::SCENARIO_LIMITS,
            crate::research::FILED_GROUPS,
            crate::production::UNIT_ENDS_SHIELDS,
            crate::native_ai::EVERY_LAND_ROLE,
            crate::losses::SHIP_TAKES_ALL,
            crate::totpp::UNASKED,
            crate::treasury::UNTAXED_BARBARIANS,
            crate::native_ai::LAND_CARRIERS,
            crate::file_sets::FILES_CHANGE,
            crate::several_maps::SIXTEEN_GROUNDS,
            crate::totpp::SCENARIO_ATTACKS,
            crate::events::EVENTS_AS_ORIGINAL,
            crate::native_ai::SHIPS_AS_ORIGINAL,
            crate::filed::AS_FILED,
            crate::first_round::PLAYER_BEGINS,
            crate::happiness::MOOD_AS_ORIGINAL,
            crate::terrain_work::ALL_GROUNDS,
            crate::scripts::SCRIPTS,
            crate::spaceship::SPACESHIP,
            crate::spaceship::COMPUTERS_SHIPS,
            crate::research::MORE_ADVANCES,
            crate::odd_rules::ODD_RULES,
            crate::newgame::AS_ORIGINAL,
            crate::movement::FLAT_EDGES,
            crate::player::FAR_SIGHT,
            crate::barbarian_unit::PROWLERS,
            crate::scripts::CITIES_FIRST,
            crate::open_water::SHIPS_ON_THE_SHORE,
            crate::player::STANDARD_EVENTS,
            crate::goto::TAKES_TOWNS,
        ];
        assert_eq!(
            bits,
            [
                1,
                2,
                4,
                8,
                16,
                32,
                64,
                128,
                2199023255552,
                256,
                512,
                1024,
                2048,
                8192,
                16384,
                32768,
                65536,
                131072,
                262144,
                1048576,
                524288,
                2097152,
                4194304,
                8388608,
                33554432,
                67108864,
                134217728,
                16777216,
                268435456,
                536870912,
                1073741824,
                2147483648,
                4096,
                1 << 32,
                1 << 33,
                1 << 34,
                1 << 35,
                1 << 36,
                1 << 37,
                1 << 38,
                1 << 39,
                1 << 40,
                1 << 42,
                1 << 43,
                1 << 44
            ]
        );
        // None is given twice, and none is left out between the first and the last.
        assert!(bits.iter().all(|b| b.is_power_of_two()));
        let all = bits.iter().fold(0, |all, b| all | b);
        assert_eq!(all, (1 << 45) - 1);
        assert_eq!(bits.len(), 45);
        // The number has 64 bits, but a recording is JSON, whose numbers some programs read exactly up to 2^53 only.
        assert!(bits.iter().all(|b| *b < 1 << 53));
    }

    const DX: [i32; 8] = [1, 2, 1, 0, -1, -2, -1, 0];
    const DY: [i32; 8] = [-1, 0, 1, 2, 1, 0, -1, -2];
    /// A probe unit type: (id, domain, moves, range, attack, defense, hit
    /// points, firepower, hold, flags), as in `tools/air_units_check.py`.
    type ProbeType = (u8, u8, u32, u32, u32, u32, u32, u32, u32, u32);
    const TYPES: [ProbeType; 21] = [
        (20, 0, 1, 0, 1, 1, 1, 1, 0, 0),
        (21, 0, 1, 0, 4, 2, 1, 1, 0, 0),
        (22, 0, 2, 0, 2, 3, 2, 1, 0, 0),
        (23, 0, 1, 0, 6, 4, 2, 1, 0, 0x100),
        // Destroyed after attacking, or the same without it (`tools/spent_attacker_check.py`).
        (24, 0, 1, 0, 15, 1, 1, 3, 0, 0x1000),
        (25, 0, 2, 0, 9, 2, 2, 1, 0, 0x1000),
        (26, 0, 1, 0, 15, 1, 1, 3, 0, 0),
        (33, 2, 5, 0, 12, 2, 2, 2, 0, 0x1001),
        (34, 2, 5, 0, 12, 2, 2, 2, 0, 1),
        (30, 2, 4, 0, 4, 2, 2, 1, 3, 0),
        (31, 2, 5, 0, 1, 9, 4, 2, 0, 0x81),
        (32, 2, 3, 0, 10, 2, 3, 2, 0, 0x09),
        (40, 1, 10, 1, 4, 3, 2, 2, 0, 0x11),
        (41, 1, 8, 2, 12, 1, 2, 2, 0, 0x01),
        (42, 1, 6, 0, 10, 3, 2, 2, 0, 0x4001),
        (43, 1, 14, 1, 8, 4, 2, 2, 0, 0x11),
        (44, 1, 12, 1, 18, 0, 1, 3, 0, 0x1000),
        (45, 1, 8, 4, 8, 8, 2, 2, 0, 0),
        // The missile strike's probe types (`tools/missile_strike_check.py`).
        (46, 1, 12, 1, 99, 0, 1, 3, 0, 0x1000),
        (47, 2, 5, 0, 120, 1, 1, 1, 0, 1),
        (48, 2, 5, 0, 98, 1, 1, 1, 0, 1),
    ];
    const MOVE_COST: [u32; 11] = [1, 1, 1, 2, 2, 3, 1, 2, 2, 2, 1];
    const DEFENSE: [u32; 11] = [2, 2, 2, 3, 4, 6, 2, 2, 3, 3, 2];

    pub(crate) fn rules() -> Rules {
        rules_with_roles(|_| 1)
    }

    pub(crate) fn rules_with_roles(role: impl Fn(u8) -> u8) -> Rules {
        let mut text = String::from(
            "@COSMIC\n3 ; Road movement multiplier\n2 ; 1 in x chance Trireme lost\n\n@UNITS\n",
        );
        for id in 0..50u8 {
            let t = TYPES
                .iter()
                .find(|t| t.0 == id)
                .copied()
                .unwrap_or((id, 0, 1, 0, 1, 1, 1, 1, 0, 0));
            let flags: String = (0..15)
                .rev()
                .map(|b| if t.9 & (1 << b) != 0 { '1' } else { '0' })
                .collect();
            text += &format!(
                "Unit{id},nil,{},{},{},{}a,{}d,{}h,{}f,1,{},{},nil,{flags}\n",
                t.1,
                t.2,
                t.3,
                t.4,
                t.5,
                t.6,
                t.7,
                t.8,
                role(id)
            );
        }
        text += "\n@TERRAIN\n";
        for (t, (cost, defense)) in MOVE_COST.iter().zip(DEFENSE).enumerate() {
            text += &format!("T{t},{cost},{defense},0,0,0,no,0,0,0,no,0,0,0,no,no\n");
        }
        tot_kit::parse_rules(&text)
    }

    pub(crate) fn list(field: &str) -> Vec<usize> {
        if field == "-" {
            return Vec::new();
        }
        field.split('+').map(|v| v.parse().unwrap()).collect()
    }

    pub(crate) fn records(field: &str) -> Vec<Vec<i64>> {
        field
            .split('+')
            .map(|r| r.split(',').map(|v| v.parse().unwrap()).collect())
            .collect()
    }

    /// A probe context of `tools/air_units_check.py`, whose line format
    /// `tools/helicopter_capture_check.py` shares.
    pub(crate) struct Probe {
        pub(crate) w: crate::WorldState,
        pub(crate) mover: usize,
        pub(crate) direction: i32,
        pub(crate) origin: (u16, u16),
        pub(crate) dest: (u16, u16),
    }

    pub(crate) fn probe_world(base: &crate::WorldState, rules: &Rules, f: &[&str]) -> Probe {
        let mut w = base.clone();
        let n = 200;
        let units = records(f[8]);
        let (mx, my) = (units[0][3] as i32, units[0][4] as i32);
        let mut terrain = vec![OCEAN_TERRAIN; n];
        let window = (my - 4..=my + 4)
            .flat_map(|y| (mx - 4..=mx + 4).map(move |x| (x, y)))
            .filter(|(x, y)| (x + y) % 2 == 0);
        for ((x, y), c) in window.zip(f[2].chars()) {
            terrain[(y * 10 + x / 2) as usize] = if c == 'o' { 10 } else { c as u8 - b'0' };
        }
        let direction: i32 = f[5].parse().unwrap();
        let (dx, dy) = if direction < 0 {
            (mx as u16, my as u16)
        } else {
            let d = direction as usize;
            ((mx + DX[d]) as u16, (my + DY[d]) as u16)
        };
        // origin_improvement,origin_city,dest_improvement,dest_city_owner,dest_owner
        let tiles: Vec<i32> = f[3].split(',').map(|v| v.parse().unwrap()).collect();
        let index = |x: u16, y: u16| (y as usize) * 10 + x as usize / 2;
        let (origin, dest) = (index(mx as u16, my as u16), index(dx, dy));
        let mut improvements = vec![0u8; n];
        let mut owner = vec![15u8; n];
        improvements[origin] |= tiles[0] as u8;
        improvements[dest] |= tiles[2] as u8;
        // The probe's placement (`0x569856`) claims each unit's tile; then
        // the destination's owner is written.
        for &s in &list(f[9])
            .into_iter()
            .chain(list(f[10]))
            .collect::<Vec<_>>()
        {
            let r = units.iter().find(|r| r[0] as usize == s).unwrap();
            owner[index(r[3] as u16, r[4] as u16)] = r[2] as u8;
        }
        owner[dest] = tiles[4] as u8;
        let mut cities = Vec::new();
        if tiles[1] == 1 {
            cities.push(((mx as u16, my as u16), 1u16));
        }
        if tiles[3] >= 0 && !(direction < 0 && tiles[1] == 1) {
            cities.push(((dx, dy), tiles[3] as u16));
        }
        for &((x, y), _) in &cities {
            improvements[index(x, y)] |= 0x02;
        }
        w.map = crate::MapState {
            stored_w: 10,
            stored_h: 20,
            terrain,
            landmass: vec![1; n],
            landmass_values: vec![100; 2 * n],
            landmass_sizes: Vec::new(),
            fertile_land: Vec::new(),
            site_bits: vec![0; n],
            fertility: vec![0; n],
            special: vec![false; n],
            river: vec![false; n],
            road: vec![false; n],
            rail: vec![false; n],
            improvements,
            visible: vec![0; n],
            known_improvements: std::array::from_fn(|_| vec![0; n]),
            owner,
            resource_seed: 0,
            huts_enabled: false,
            other_seeds: Vec::new(),
        };
        let setting: Vec<u8> = f[7].split(',').map(|v| v.parse().unwrap()).collect();
        (w.difficulty, w.human_mask, w.game_flags) = (setting[0], setting[1], 0x10);
        w.techs = [[0; 32]; 8];
        let template = w.cities[0].clone();
        w.cities.clear();
        w.wonders.iter_mut().for_each(|c| *c = -1);
        for (i, &((x, y), civ)) in cities.iter().enumerate() {
            let mut city = template.clone();
            (city.x, city.y, city.owner, city.map_id, city.city_id) =
                (x, y, civ, 0, 901 + i as u32);
            city.size = 3;
            w.cities.push(city);
        }
        let mut unit = w.units[0].clone();
        unit.id = 0;
        w.units = vec![unit; 16].into();
        let mover = f[4].parse::<usize>().unwrap();
        w.combat_rng = CrtRand::new(f[6].parse().unwrap());
        for r in &units {
            let u = &mut w.units[r[0] as usize];
            (u.type_id, u.owner, u.id) = (r[1] as u8, r[2] as u8, 100 + r[0] as u32);
            (u.x, u.y, u.orders) = (r[3] as u16, r[4] as u16, r[5] as u8);
            (u.goto, u.damage, u.work) = (None, r[7] as u8, r[8] as u8);
            (u.veteran, u.carrier, u.home) = (r[9] == 1, None, crate::NO_HOME);
            u.moved = false;
        }
        for r in &units {
            let i = r[0] as usize;
            let (t, o, d) = (
                usize::from(w.units[i].type_id),
                w.units[i].owner,
                w.units[i].damage,
            );
            w.units[i].moves_left = w
                .movement_allowance(rules, t, o, d)
                .saturating_sub(r[6] as u32);
        }
        for stack in [list(f[9]), list(f[10])] {
            for (pos, &s) in stack.iter().enumerate() {
                w.units[s].stack_pos = pos as u16;
            }
        }
        Probe {
            w,
            mover,
            direction,
            origin: (mx as u16, my as u16),
            dest: (dx, dy),
        }
    }

    /// The probe's end state: each unit's life, tile, orders, movement,
    /// damage, turns aloft and "tried to move" flag, and both tile stacks.
    fn check_after(
        w: &crate::WorldState,
        rules: &Rules,
        f: &[&str],
        (ox, oy): (u16, u16),
        (dx, dy): (u16, u16),
        line: &str,
    ) {
        for r in records(f[15]) {
            let (s, u) = (r[0] as usize, &w.units[r[0] as usize]);
            assert_eq!(i64::from(u.id != 0), r[1], "{s} alive: {line}");
            if r[1] == 0 {
                continue;
            }
            // Movement left (the original's spent byte may overshoot the
            // allowance; the engine's counter stops at zero).
            let left = w
                .movement_allowance(rules, usize::from(u.type_id), u.owner, u.damage)
                .saturating_sub(r[5] as u32);
            assert_eq!(
                (i64::from(u.x), i64::from(u.y), i64::from(u.orders)),
                (r[2], r[3], r[4]),
                "{s} at/orders: {line}"
            );
            assert_eq!(u.moves_left, left, "{s} movement: {line}");
            assert_eq!(i64::from(u.damage), r[6], "{s} damage: {line}");
            assert_eq!(i64::from(u.work as i8), r[7], "{s} turns aloft: {line}");
            // Flag 0x40 (`upkeep`): set by every step or attack the
            // move routine sees, not by Skip Turn.
            assert_eq!(i64::from(u.moved), r[8], "{s} moved: {line}");
        }
        // A unit the probe's replaced removal routine only zeroed (the missile
        // strike's `KILL`) is still listed in the original's stack; the
        // engine unlinks it.
        let alive = |field: &str| -> Vec<usize> {
            let after = records(f[15]);
            list(field)
                .into_iter()
                .filter(|&s| {
                    after
                        .iter()
                        .find(|r| r[0] as usize == s)
                        .is_none_or(|r| r[1] == 1)
                })
                .collect()
        };
        assert_eq!(w.tile_stack(ox, oy), alive(f[16]), "origin stack: {line}");
        assert_eq!(w.tile_stack(dx, dy), alive(f[17]), "dest stack: {line}");
    }

    /// Every native vector of `0x54c69b` with air units (#564), replayed
    /// through `step_unit` (a step or an attack) or
    /// [`WorldState::skip_turn`] (direction -1): who lives, where, with
    /// what orders, movement, damage and turns aloft; both tile stacks; the
    /// CRT draws and end state; the UNITKILLED reports in order; and the
    /// `FUEL`, `FIGHTER` and `OCCUPY` messages; and the "tried to move"
    /// flag ([`crate::Unit::moved`]). The destination tile's
    /// owner is recorded but not compared: the engine claims every tile a
    /// unit enters, for every domain, which the original does not always do.
    #[test]
    fn native_air_unit_vectors() {
        let base = crate::boot(&crate::tests_support::synthetic_save(), 1);
        let rules = rules();
        let mut checked = std::collections::BTreeMap::<String, usize>::new();
        for line in include_str!("../../../docs/evidence/air-units-vectors.txt")
            .lines()
            .filter(|l| !l.starts_with('#') && !l.is_empty())
        {
            let f: Vec<&str> = line.split_whitespace().collect();
            let kind = f[0];
            let Probe {
                mut w,
                mover,
                direction,
                origin: (mx, my),
                dest: (dx, dy),
            } = probe_world(&base, &rules, &f);
            let (mx, my) = (i32::from(mx), i32::from(my));
            let popups: Vec<&str> = f[12].split('+').collect();
            let enemy = w
                .units
                .iter()
                .any(|u| u.id != 0 && (u.x, u.y) == (dx, dy) && u.owner != w.units[mover].owner);
            let land_onto_ocean = rules.unit_domain(usize::from(w.units[mover].type_id)) == Some(0)
                && w.map.terrain_at(dx, dy) == Some(OCEAN_TERRAIN);
            let refused = direction >= 0
                && enemy
                && !land_onto_ocean
                && w.air_attack_refused(&rules, mover, dx, dy);
            assert_eq!(refused, popups.contains(&"FIGHTER"), "FIGHTER: {line}");
            let defended = w
                .units
                .iter()
                .any(|u| u.id != 0 && (u.x, u.y) == (dx, dy) && u.owner != w.units[mover].owner);
            let occupy = direction >= 0 && !defended && w.occupy_refused(&rules, mover, dx, dy);
            assert_eq!(occupy, popups.contains(&"OCCUPY"), "OCCUPY: {line}");
            let (landing, battle) = if direction < 0 {
                (w.skip_turn(&rules, mover), None)
            } else {
                let out = w.step_unit(&rules, mover, dx, dy);
                (out.landing, out.battle)
            };
            assert_eq!(
                landing == Some(Landing::Crashed),
                popups.contains(&"FUEL"),
                "FUEL: {line}"
            );
            let reported: Vec<String> = battle.as_ref().map_or(Vec::new(), |b| {
                b.kill_events
                    .iter()
                    .map(|u| format!("UNITKILLED:{}:{}:{}", u.type_id, b.winner_owner(), u.owner))
                    .collect()
            });
            let native: Vec<&str> = popups
                .iter()
                .copied()
                .filter(|p| p.starts_with("UNITKILLED"))
                .collect();
            assert_eq!(reported, native, "UNITKILLED: {line}");
            assert_eq!(w.combat_rng.draws().to_string(), f[13], "draws: {line}");
            assert_eq!(w.combat_rng.state().to_string(), f[14], "CRT state: {line}");
            check_after(&w, &rules, &f, (mx as u16, my as u16), (dx, dy), line);
            *checked.entry(kind.to_string()).or_default() += 1;
        }
        assert_eq!(checked.values().sum::<usize>(), 1000, "{checked:?}");
    }

    /// Every native vector of `tools/spent_attacker_check.py` (#117): who is left after an attack, of a person, a
    /// computer civ or the barbarians. A game without the correction differs only by the winners that stay.
    #[test]
    fn native_spent_attacker_vectors() {
        let base = crate::boot(&crate::tests_support::synthetic_save(), 1);
        let rules = rules();
        let always = crate::founding::LATE_FIRST_CITY
            | crate::happiness::MOOD_AS_ORIGINAL
            | PILLAGERS
            | crate::production::UNIT_ENDS_SHIELDS
            | crate::native_ai::EVERY_LAND_ROLE
            | crate::losses::SHIP_TAKES_ALL
            | crate::treasury::UNTAXED_BARBARIANS
            // Type 32 has the submarine's flag.
            | crate::native_ai::SHIPS_AS_ORIGINAL;
        assert_eq!(useful_corrections(&rules), SPENT_ATTACKERS | always);
        // With missiles alone there is nothing to correct: those were spent all along.
        let mut missiles = rules.clone();
        for t in [24, 25, 33] {
            missiles.sections.get_mut("UNITS").unwrap().rows[t][13] = "000000000000000".into();
        }
        assert_eq!(useful_corrections(&missiles), always);
        let (mut checked, mut stay) = (0, 0);
        for line in include_str!("../../../docs/evidence/spent-attacker-vectors.txt")
            .lines()
            .filter(|l| !l.starts_with('#') && !l.is_empty())
        {
            let f: Vec<&str> = line.split_whitespace().collect();
            let mut p = probe_world(&base, &rules, &f);
            let mut old = p.w.clone();
            old.step_unit(&rules, p.mover, p.dest.0, p.dest.1);
            p.w.corrections = SPENT_ATTACKERS;
            p.w.step_unit(&rules, p.mover, p.dest.0, p.dest.1);
            assert_eq!(
                p.w.combat_rng.state().to_string(),
                f[14],
                "CRT state: {line}"
            );
            check_after(&p.w, &rules, &f, p.origin, p.dest, line);
            let alive =
                |w: &crate::WorldState| w.units.iter().map(|u| u.id != 0).collect::<Vec<_>>();
            let differ: Vec<usize> = (0..old.units.len())
                .filter(|&u| alive(&old)[u] != alive(&p.w)[u])
                .collect();
            assert!(differ.is_empty() || differ == [p.mover], "{line}");
            stay += differ.len();
            checked += 1;
        }
        assert_eq!((checked, stay), (900, 416));
    }

    /// Every native vector of `tools/submarine_step_check.py`: whoever has the submarine's flag is turned back from units
    /// on land, by land, sea or air, and fights at sea. A game without the correction fights everywhere.
    #[test]
    fn native_submarine_step_vectors() {
        let base = crate::boot(&crate::tests_support::synthetic_save(), 1);
        let mut rules = rules();
        let rows = &mut rules.sections.get_mut("UNITS").unwrap().rows;
        for (id, like, flags) in [
            (27, 21, "000000000001000"),
            (46, 42, "100000000001001"),
            (47, 44, "001000000001000"),
        ] {
            rows[id] = rows[like].clone();
            rows[id][13] = flags.into();
        }
        let (mut fought, mut refused) = (0, 0);
        for line in include_str!("../../../docs/evidence/submarine-step-vectors.txt")
            .lines()
            .filter(|l| !l.starts_with('#') && !l.is_empty())
        {
            let f: Vec<&str> = line.split_whitespace().collect();
            let mut p = probe_world(&base, &rules, &f);
            // The other rule about one's own attack, of a missile that is spent, is no matter here.
            p.w.corrections = SPENT_ATTACKERS;
            let mut old = p.w.clone();
            p.w.corrections |= crate::native_ai::SHIPS_AS_ORIGINAL;
            let out = p.w.step_unit(&rules, p.mover, p.dest.0, p.dest.1);
            let state = p.w.combat_rng.state().to_string();
            assert_eq!(state, f[14], "CRT state: {line}");
            check_after(&p.w, &rules, &f, p.origin, p.dest, line);
            let fights = out.battle.is_some();
            assert_eq!(fights, f[13] != "0", "{line}");
            assert_ne!(
                fights,
                p.w.submarine_refused(&rules, p.mover, p.dest.0, p.dest.1)
            );
            let before = old.step_unit(&rules, p.mover, p.dest.0, p.dest.1);
            assert!(before.battle.is_some(), "{line}");
            fought += usize::from(fights);
            refused += usize::from(!fights);
        }
        assert_eq!((fought, refused), (625, 575));
    }

    /// Every native vector of `tools/helicopter_capture_check.py` (#564): a
    /// civ 1 unit steps into an undefended city of civ 2. Land units and
    /// helicopters (range 0) enter through
    /// [`WorldState::occupation_entry`] (with the partial-move roll): the
    /// original reaches its capture routine (replaced by the probe) with
    /// the unit in the city and its damage cleared, and the engine agrees
    /// on who enters, the CRT draws and every unit's end state. Other air
    /// units and ships are refused (`OCCUPY`); the engine refuses them as
    /// occupation units and, through the move routine, as the original
    /// does.
    #[test]
    fn native_helicopter_capture_vectors() {
        let base = crate::boot(&crate::tests_support::synthetic_save(), 1);
        let rules = rules();
        let mut seen = std::collections::BTreeMap::<(String, bool), usize>::new();
        for line in include_str!("../../../docs/evidence/helicopter-capture-vectors.txt")
            .lines()
            .filter(|l| !l.starts_with('#') && !l.is_empty())
        {
            let f: Vec<&str> = line.split_whitespace().collect();
            let Probe {
                mut w,
                mover,
                origin,
                dest,
                ..
            } = probe_world(&base, &rules, &f);
            let city = w.city_at(dest.0, dest.1).expect("the probe's city");
            let popups: Vec<&str> = f[12].split('+').collect();
            let capture = popups.iter().find_map(|p| p.strip_prefix("CAPTURE:"));
            let entry = w.occupation_entry(&rules, mover, city);
            match capture {
                Some(call) => {
                    // city slot (the probe's first city is slot 1), civ, mode,
                    // then x,y,orders,spent,damage,counter,moved at the call.
                    let call: Vec<&str> = call.splitn(4, ':').collect();
                    assert_eq!(&call[..3], ["1", "1", "0"], "{line}");
                    let at: Vec<i64> = call[3].split(',').map(|v| v.parse().unwrap()).collect();
                    assert_eq!(
                        (at[0], at[1], at[4]),
                        (i64::from(dest.0), i64::from(dest.1), 0)
                    );
                    assert!(entry.is_ok(), "{entry:?}: {line}");
                }
                None if popups.contains(&"OCCUPY") => {
                    assert_eq!(entry.err(), Some("not an occupation unit"), "{line}");
                    let out = w.step_unit(&rules, mover, dest.0, dest.1);
                    assert!(!out.moved, "{line}");
                }
                None => {
                    assert_eq!(f[12], "-", "{line}");
                    assert_eq!(entry.err(), Some("occupation move refused"), "{line}");
                }
            }
            assert_eq!(w.combat_rng.draws().to_string(), f[13], "draws: {line}");
            assert_eq!(w.combat_rng.state().to_string(), f[14], "CRT state: {line}");
            check_after(&w, &rules, &f, origin, dest, line);
            *seen
                .entry((f[0].to_string(), capture.is_some()))
                .or_default() += 1;
        }
        let count = |k: &str, c: bool| seen.get(&(k.to_string(), c)).copied().unwrap_or(0);
        assert_eq!(
            [
                count("helicopter", true),
                count("land", true),
                count("land", false),
                count("aircraft", false),
                count("ship", false),
            ],
            [200, 82, 18, 100, 100],
            "{seen:?}"
        );
    }

    /// Every native vector of `tools/missile_strike_check.py` (#564, 600
    /// contexts): a civ 1 unit steps into an undefended city of civ 2. A
    /// ship or an air unit of range above 0 with an attack of 99 or more
    /// (types 46 and 47) strikes (`BLAST:1:x:y:1`, the blast `0x540a13` the
    /// probe answered 0, an SDI interception, or 1 and 2, a detonation); one
    /// below 99 gets `OCCUPY`. The probe's blast does nothing, so after a
    /// detonation only the strike is compared (the engine's blast takes the
    /// missile with it); after an interception the missile is gone
    /// (`KILL:slot:1`) and every unit and stack agrees. A step asked
    /// without the execute bit (move flags 1) is a question the engine does
    /// not have. The original clears the byte `0x5f68f8[civ][victim]` on a
    /// detonation, a field the engine does not keep; the vectors show it.
    #[test]
    fn native_missile_strike_vectors() {
        let base = crate::boot(&crate::tests_support::synthetic_save(), 1);
        let rules = rules();
        let mut seen = std::collections::BTreeMap::<&str, usize>::new();
        for line in include_str!("../../../docs/evidence/missile-strike-vectors.txt")
            .lines()
            .filter(|l| !l.starts_with('#') && !l.is_empty())
        {
            let f: Vec<&str> = line.split_whitespace().collect();
            let (answer, flags, initial) = (f[19], f[20], f[21]);
            let counters: Vec<&str> = f[22].split(',').collect();
            let Probe {
                mut w,
                mover,
                origin,
                dest,
                ..
            } = probe_world(&base, &rules, &f);
            let popups: Vec<&str> = f[12].split('+').collect();
            let strikes = w.missile_strike_applies(&rules, mover, dest.0, dest.1);
            if strikes && flags.parse::<u8>().unwrap() & 2 == 0 {
                // No execute bit: the original answers 1 and does nothing.
                assert_eq!((f[11], f[12]), ("1", "-"), "{line}");
                *seen.entry("asked").or_default() += 1;
                continue;
            }
            let blast = popups.iter().find_map(|p| p.strip_prefix("BLAST:"));
            assert_eq!(strikes, blast.is_some(), "strike: {line}");
            assert_eq!(
                // The message needs the move flag's bit 1 (and the human's).
                w.occupy_refused(&rules, mover, dest.0, dest.1)
                    && flags.parse::<u8>().unwrap() & 1 != 0,
                popups.contains(&"OCCUPY"),
                "OCCUPY: {line}"
            );
            if !strikes {
                let out = w.step_unit(&rules, mover, dest.0, dest.1);
                assert!(!out.moved && out.strike.is_none(), "{line}");
                assert_eq!(counters[2], initial, "{line}");
                check_after(&w, &rules, &f, origin, dest, line);
                *seen.entry("occupy").or_default() += 1;
                continue;
            }
            assert_eq!(
                blast,
                Some(format!("1:{}:{}:1", dest.0, dest.1).as_str()),
                "{line}"
            );
            if answer == "0" {
                let city = w.city_at(dest.0, dest.1).unwrap();
                w.cities[city].buildings[crate::nuclear::SDI_DEFENSE / 8] |=
                    1 << (crate::nuclear::SDI_DEFENSE % 8);
            }
            if w.units[mover].moves_left == 0 {
                // The engine's order layer never moves a unit with nothing
                // left; the original's routine does not look.
                *seen.entry("spent").or_default() += 1;
                continue;
            }
            let out = w.step_unit(&rules, mover, dest.0, dest.1);
            let strike = out
                .strike
                .clone()
                .unwrap_or_else(|| panic!("a strike: {line}"));
            assert!(!out.moved && out.battle.is_none(), "{line}");
            assert_eq!(strike.intercepted_by.is_some(), answer == "0", "{line}");
            assert!(w.units[mover].id == 0, "the missile is gone: {line}");
            if answer == "0" {
                assert_eq!(w.combat_rng.draws().to_string(), f[13], "draws: {line}");
                assert!(
                    popups.contains(&format!("KILL:{mover}:1").as_str()),
                    "{line}"
                );
                assert_eq!(counters[2], initial, "{line}");
                check_after(&w, &rules, &f, origin, dest, line);
                *seen.entry("intercepted").or_default() += 1;
            } else {
                assert!(popups.iter().all(|p| !p.starts_with("KILL")), "{line}");
                assert_eq!(counters[2], "0", "{line}");
                assert!(!strike.killed.is_empty(), "{line}");
                *seen.entry("detonated").or_default() += 1;
            }
        }
        assert_eq!(seen.values().sum::<usize>(), 600, "{seen:?}");
        let count = |k: &str| seen.get(k).copied().unwrap_or(0);
        assert_eq!(
            [
                count("asked"),
                count("detonated"),
                count("intercepted"),
                count("occupy"),
                count("spent")
            ],
            [68, 203, 63, 256, 10],
            "{seen:?}"
        );
    }

    /// The panel's fuel figure against the original's redraw `0x533329`
    /// (`tools/unit_fuel_panel_check.py`, 1,000 contexts): its text ends in
    /// ` (N)` exactly for the types with a range, and N is
    /// [`WorldState::unit_fuel`]. The Moves figure before it is checked
    /// too: whole moves and the fraction of thirds.
    #[test]
    fn native_unit_fuel_panel_vectors() {
        let mut w = crate::boot(&crate::tests_support::synthetic_save(), 1);
        let rules = rules();
        let template = w.units.iter().find(|u| u.id != 0).unwrap().clone();
        w.units.clear();
        let (mut with, mut without, mut negative) = (0, 0, 0);
        for line in include_str!("../../../docs/evidence/unit-fuel-panel-vectors.txt")
            .lines()
            .filter(|l| !l.starts_with('#') && !l.is_empty())
        {
            let f: Vec<&str> = line.split_whitespace().collect();
            let n = |i: usize| -> i64 { f[i].parse().unwrap() };
            let mut u = template.clone();
            u.type_id = n(0) as u8;
            u.owner = n(1) as u8;
            u.damage = n(3) as u8;
            u.work = n(4) as u8;
            let allowance = w.movement_allowance(&rules, usize::from(u.type_id), u.owner, u.damage);
            u.moves_left = allowance.saturating_sub(n(2) as u32);
            w.units = vec![u].into();
            // "L12:" then the whole moves, perhaps " fraction/3", perhaps " (fuel)".
            let text = f[7..].join(" ");
            let text = text.strip_prefix("L12:").expect(line);
            let (moves, fuel) = match text.split_once(" (") {
                Some((m, f)) => (m, Some(f.strip_suffix(')').expect(line))),
                None => (text, None),
            };
            let whole = i64::from(w.units[0].moves_left / 3);
            let third = i64::from(w.units[0].moves_left % 3);
            let expected = if third == 0 {
                whole.to_string()
            } else {
                format!("{whole} {third}/3")
            };
            // Land and sea units' allowance depends on damage the native
            // way only when the engine's flags agree; the air types' does not.
            if n(6) >= 1 {
                assert_eq!(moves, expected, "{line}");
            }
            match (fuel, w.unit_fuel(&rules, 0)) {
                (Some(native), Some(ours)) => {
                    assert_eq!(ours.to_string(), native, "{line}");
                    with += 1;
                    negative += usize::from(ours < 0);
                }
                (None, None) => without += 1,
                other => panic!("{other:?}: {line}"),
            }
            assert_eq!(fuel.is_some(), n(6) >= 1, "{line}");
        }
        assert_eq!((with, without, negative), (388, 612, 105));
    }

    pub(crate) fn type_id(rules: &Rules, name: &str) -> u8 {
        rules
            .unit_names()
            .iter()
            .position(|n| n.trim() == name)
            .unwrap() as u8
    }

    /// The Original rules and a 40x20 world, land west of x = 12 and ocean
    /// east of it, with a city of civ 1 (human) at (4, 10) holding one unit
    /// of `first`. `None` without `CIVTOT_HOME`.
    pub(crate) fn original_air(first: &str) -> Option<(Rules, crate::WorldState)> {
        let home = std::env::var_os("CIVTOT_HOME")?;
        let rules = tot_kit::parse_rules(&tot_kit::latin1(
            &std::fs::read(std::path::Path::new(&home).join("Original/Rules.txt")).unwrap(),
        ));
        let mut w = crate::boot(&crate::tests_support::synthetic_save(), 1);
        let n = 400;
        let x_of = |i: usize| (2 * (i % 20) + (i / 20) % 2) as u16;
        w.map = crate::MapState {
            stored_w: 20,
            stored_h: 20,
            terrain: (0..n).map(|i| if x_of(i) < 12 { 2 } else { 10 }).collect(),
            landmass: vec![1; n],
            landmass_values: vec![100; 2 * n],
            landmass_sizes: Vec::new(),
            fertile_land: Vec::new(),
            site_bits: vec![0; n],
            fertility: vec![0; n],
            special: vec![false; n],
            river: vec![false; n],
            road: vec![false; n],
            rail: vec![false; n],
            improvements: vec![0; n],
            visible: vec![0xff; n],
            known_improvements: std::array::from_fn(|_| vec![0; n]),
            owner: vec![15; n],
            resource_seed: 0,
            huts_enabled: false,
            other_seeds: Vec::new(),
        };
        let mut city = w.cities[0].clone();
        (city.x, city.y, city.owner, city.map_id, city.city_id) = (4, 10, 1, 0, 900);
        w.cities = vec![city];
        w.wonders = [-1; 28];
        w.techs = [[0; 32]; 8];
        let mut unit = w.units[0].clone();
        (unit.type_id, unit.owner, unit.x, unit.y) = (type_id(&rules, first), 1, 4, 10);
        (unit.orders, unit.carrier, unit.goto, unit.stack_pos) =
            (crate::unit_orders::NONE, None, None, 0);
        (unit.work, unit.damage, unit.home) = (0, 0, crate::NO_HOME);
        w.units = vec![unit].into();
        w.human_mask = 1 << 1;
        w.start_turn(&rules);
        Some((rules, w))
    }

    fn fly(
        w: &mut crate::WorldState,
        rules: &Rules,
        log: &mut Vec<crate::player::Order>,
        unit: usize,
        path: impl IntoIterator<Item = (u16, u16)>,
    ) -> Vec<crate::player::OrderResult> {
        path.into_iter()
            .map(|to| {
                let order = crate::player::Order::Move { unit, to };
                log.push(order);
                w.apply_order(rules, None, 1, order)
            })
            .collect()
    }

    /// #564 acceptance at engine level, Original rules: a Fighter (range 1)
    /// that spends its ten moves flying away from its city crashes on the
    /// last one; the order result says so and the log replays.
    #[test]
    fn fighter_out_of_range_crashes_and_replays() {
        use crate::player::{Order, OrderResult};
        let Some((rules, mut w)) = original_air("Fighter") else {
            return;
        };
        let initial = w.clone();
        let mut log = Vec::new();
        let results = fly(
            &mut w,
            &rules,
            &mut log,
            0,
            (1..=10).map(|k| (4 + 2 * k, 10)),
        );
        assert_eq!(results[..9], vec![OrderResult::Moved; 9]);
        assert_eq!(
            results[9],
            OrderResult::OutOfFuel {
                after_attack: false
            }
        );
        assert_eq!(results[9].to_string(), "out-of-fuel");
        assert_eq!(w.units[0].id, 0, "the Fighter is gone");
        let mut replay = initial;
        for order in &log {
            let parsed = Order::parse(&order.to_string()).unwrap();
            replay.apply_order(&rules, None, 1, parsed);
        }
        assert_eq!(replay.checksum(), w.checksum());
        assert_eq!(replay.units[0].id, 0);
    }

    /// A Bomber (range 2) out for a whole turn counts one turn aloft; the
    /// next turn, flying home refuels it and Skip Turn in the field crashes
    /// it (Original rules).
    #[test]
    fn bomber_returns_home_or_runs_out_on_its_second_turn() {
        use crate::player::OrderResult;
        let Some((rules, mut w)) = original_air("Bomber") else {
            return;
        };
        let mut log = Vec::new();
        let out = fly(
            &mut w,
            &rules,
            &mut log,
            0,
            (1..=8).map(|k| (4 + 2 * k, 10)),
        );
        assert_eq!(out, vec![OrderResult::Moved; 8]);
        assert_eq!((w.units[0].work, w.units[0].moves_left), (1, 0));
        w.start_turn(&rules);
        let mut stranded = w.clone();
        assert_eq!(
            stranded.apply_order(&rules, None, 1, crate::player::Order::SkipUnit { unit: 0 }),
            OrderResult::OutOfFuel {
                after_attack: false
            }
        );
        assert_eq!(stranded.units[0].id, 0);
        let back = fly(
            &mut w,
            &rules,
            &mut log,
            0,
            (1..=8).rev().map(|k| (4 + 2 * (k - 1), 10)),
        );
        assert_eq!(back, vec![OrderResult::Moved; 8]);
        assert_eq!(
            (w.units[0].x, w.units[0].work),
            (4, 0),
            "home and refuelled"
        );
    }

    /// A Fighter that lands on a Carrier refuels there, sails with it and
    /// may skip its turn aboard (Original rules).
    #[test]
    fn fighter_on_a_carrier_refuels_and_sails_with_it() {
        use crate::player::{Order, OrderResult};
        let Some((rules, mut w)) = original_air("Fighter") else {
            return;
        };
        let mut carrier = w.units[0].clone();
        (carrier.type_id, carrier.x, carrier.y, carrier.id) =
            (type_id(&rules, "Carrier"), 24, 10, w.units[0].id + 1);
        w.units.push(carrier);
        w.start_turn(&rules);
        let mut log = Vec::new();
        let out = fly(
            &mut w,
            &rules,
            &mut log,
            0,
            (1..=10).map(|k| (4 + 2 * k, 10)),
        );
        assert_eq!(out, vec![OrderResult::Moved; 10]);
        assert_eq!(
            (w.units[0].work, w.units[0].moves_left),
            (0, 0),
            "refuelled"
        );
        assert_eq!(
            w.tile_stack(24, 10),
            [1, 0],
            "the Fighter goes to the bottom"
        );
        assert_eq!(
            w.apply_order(
                &rules,
                None,
                1,
                Order::Move {
                    unit: 1,
                    to: (26, 10)
                }
            ),
            OrderResult::Moved
        );
        assert_eq!((w.units[0].x, w.units[0].y), (26, 10), "carried along");
        w.start_turn(&rules);
        assert_eq!(
            w.apply_order(&rules, None, 1, Order::SkipUnit { unit: 0 }),
            OrderResult::Skipped
        );
        assert_eq!((w.units[0].id != 0, w.units[0].work), (true, 0));
    }

    /// #564 at engine level, Original rules: a Helicopter takes an
    /// undefended city of civ 2 with `occupy`, as a land unit does (a plain
    /// move is refused and a Fighter may not), refuels there, and the order
    /// log replays; damaged Musketeers that take another city come out with
    /// their damage cleared (`0x54fe75`).
    #[test]
    fn a_helicopter_takes_an_undefended_city_and_the_log_replays() {
        use crate::player::{Order, OrderResult};
        let Some((rules, mut w)) = original_air("Helicopter") else {
            return;
        };
        for (k, x) in [6u16, 2].into_iter().enumerate() {
            let mut city = w.cities[0].clone();
            (city.x, city.owner, city.city_id, city.size) = (x, 2, 901 + k as u32, 3);
            city.original_owner = 2;
            w.cities.push(city);
        }
        let mut musketeers = w.units[0].clone();
        (musketeers.type_id, musketeers.id, musketeers.damage) =
            (type_id(&rules, "Musketeers"), w.units[0].id + 1, 15);
        let mut fighter = w.units[0].clone();
        (fighter.type_id, fighter.id) = (type_id(&rules, "Fighter"), w.units[0].id + 2);
        w.units.extend([musketeers, fighter]);
        w.start_turn(&rules);
        let initial = w.clone();
        let orders = [
            Order::Move {
                unit: 2,
                to: (6, 10),
            },
            Order::Move {
                unit: 0,
                to: (6, 10),
            },
            Order::OccupyCity { unit: 0, city: 1 },
            Order::OccupyCity { unit: 1, city: 2 },
        ];
        let results: Vec<_> = orders
            .iter()
            .map(|&order| w.apply_order(&rules, None, 1, order))
            .collect();
        assert_eq!(
            results,
            vec![
                OrderResult::Rejected("only ground units may occupy an enemy city"),
                OrderResult::Rejected("undefended enemy city: occupy it instead"),
                OrderResult::Occupied {
                    city: 1,
                    razed: false
                },
                OrderResult::Occupied {
                    city: 2,
                    razed: false
                },
            ]
        );
        assert_eq!((w.cities[1].owner, w.cities[2].owner), (1, 1));
        let heli = &w.units[0];
        assert_eq!(
            (heli.x, heli.y, heli.moves_left),
            (6, 10, 0),
            "in the city, refuelled"
        );
        assert_eq!((w.units[1].x, w.units[1].damage), (2, 0), "damage cleared");
        let mut replay = initial;
        for order in &orders {
            let parsed = Order::parse(&order.to_string()).unwrap();
            replay.apply_order(&rules, None, 1, parsed);
        }
        assert_eq!(replay.checksum(), w.checksum());
    }

    /// #564 at engine level, Original rules, through `run_turn`: a
    /// Helicopter that moved loses a tenth of its hit points at its civ's
    /// next turn start, while Musketeers (20 hit points, 15 damage) that
    /// stayed put heal: (1 + 1 near their city + 1 for its Barracks) times
    /// 2 two tiles away, completely (and awake) in the city.
    #[test]
    fn helicopters_wear_down_and_units_heal_at_turn_start() {
        use crate::player::OrderResult;
        let Some((rules, mut w)) = original_air("Helicopter") else {
            return;
        };
        let musketeers = type_id(&rules, "Musketeers");
        w.cities[0].buildings[crate::upkeep::BARRACKS >> 3] |= 1 << (crate::upkeep::BARRACKS & 7);
        for (k, (x, orders)) in [(8, crate::unit_orders::NONE), (4, 3)]
            .into_iter()
            .enumerate()
        {
            let mut u = w.units[0].clone();
            (u.type_id, u.x, u.id, u.damage, u.orders) =
                (musketeers, x, w.units[0].id + 1 + k as u32, 15, orders);
            w.units.push(u);
        }
        w.start_turn(&rules);
        let mut log = Vec::new();
        assert_eq!(
            fly(&mut w, &rules, &mut log, 0, [(6, 10)]),
            vec![OrderResult::Moved]
        );
        assert!(w.units[0].moved && !w.units[1].moved);
        w.run_turn(&rules, None);
        let state = |u: &crate::Unit| (u.moved, u.damage, u.orders);
        assert_eq!(state(&w.units[0]), (false, 2, crate::unit_orders::NONE));
        assert_eq!(state(&w.units[1]), (false, 9, crate::unit_orders::NONE));
        assert_eq!(state(&w.units[2]), (false, 0, crate::unit_orders::NONE));
    }
}
