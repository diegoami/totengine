//! The rules a scenario asks ToTPP for.
//!
//! ToTPP, the Test of Time Patch Project by TheNamelessOne, is a library that the installed `civ2.exe` loads. A scenario
//! made for it asks for other rules by rows of the section `@COSMIC2` of its Rules file. What each row does was read in the
//! library (0.18.4) and is described in `docs/totpp.md`; the code here is our own. Natively checked by
//! `tools/totpp_battle_check.py`, where the library itself writes its patches into the original program.
//!
//! * **`NoStackKills`** other than 0: of the units on a square without a city, a fortress or an airbase only the beaten
//!   defender dies. A beaten ship with room for cargo takes the units that are loaded on it, and nobody else.
//! * **`CityPopulationLossAttack`**, a city whose defender was beaten, and **`CityPopulationLossCapture`**, a city that
//!   was taken: 1, it loses no citizen; 2, it loses one but never its last; any other value, as in the original. What
//!   spares a city in the original still does, and the dice are thrown all the same.
//! * **The defence rows**, what defends a unit in halves ([`DefenseMultipliers`]), and `TerrainDefenseForAir` and
//!   `TerrainDefenseForSea`: 0, the ground does not help an aeroplane or a ship that is attacked.
//!
//! * **The movement rows** ([`ways`]), how many squares along a railroad, a road, a river, and for a unit to which all
//!   squares are road, make a move.
//!
//! * **The rows about production and trade** (`totpp/production.rs`).
//!
//! * **The section `@ATTACKS`** ([`attacks`]).
//!
//! A new game asks for these rules by a correction for each part, unless the player does not want them. Older games do
//! without.

use tot_kit::Rules;

use crate::combat::DefenseMultipliers;
use crate::WorldState;

/// The correction ([`WorldState::corrections`]) by which a game follows the rows about battles, where its rules have them.
pub const SCENARIO_RULES: u64 = 2048;
/// The same for the movement rows.
pub const SCENARIO_MOVEMENT: u64 = 8192;
/// The same for the rows about production and trade ([`production`]).
pub const SCENARIO_PRODUCTION: u64 = 16384;
/// The same for the rows of [`LIMITS`].
pub const SCENARIO_LIMITS: u64 = 32768;
/// The same for the section `@ATTACKS` ([`attacks`]).
pub const SCENARIO_ATTACKS: u64 = 67_108_864;
/// What the library mends without being asked ([`unasked`]), wherever the rules ask it for something.
pub const UNASKED: u64 = 524288;
/// All of them: what a player leaves out who wants the rules of the unpatched original.
pub const ALL_PARTS: u64 = SCENARIO_RULES
    | SCENARIO_MOVEMENT
    | SCENARIO_PRODUCTION
    | SCENARIO_LIMITS
    | SCENARIO_ATTACKS
    | UNASKED;

/// A row, and whether its value asks for something else than the original does.
type Row = (&'static str, fn(i64) -> bool);

/// The rows a game follows.
const FOLLOWED: [Row; 13] = [
    ("NoStackKills", |v| v != 0),
    ("CityPopulationLossAttack", |v| matches!(v, 1 | 2)),
    ("CityPopulationLossCapture", |v| matches!(v, 1 | 2)),
    ("FortifyDefense", |v| v != 3),
    ("FortressDefense", |v| v != 4),
    ("CityWallsDefense", |v| v != 6),
    ("CoastalFortressDefense", |v| v != 4),
    ("AegisVSAirDefense", |v| v != 6),
    ("AegisVSMissileDefense", |v| v != 10),
    ("SAMDefense", |v| v != 4),
    ("SDIDefense", |v| v != 4),
    ("TerrainDefenseForAir", |v| v == 0),
    ("TerrainDefenseForSea", |v| v == 0),
];

fn asked_of(rows: &[Row], rules: &Rules) -> Vec<&'static str> {
    rows.iter()
        .filter(|(name, differs)| rules.cosmic2(name).is_some_and(differs))
        .map(|(name, _)| *name)
        .collect()
}

/// The rows of these rules that a game can follow and that change it, in our order.
pub fn asked(rules: &Rules) -> Vec<&'static str> {
    let mut rows = asked_of(&FOLLOWED, rules);
    rows.extend(ways::asked(rules));
    rows.extend(asked_of(&production::FOLLOWED, rules));
    rows.extend(asked_of(&LIMITS, rules));
    rows.extend(attacks::has_table(rules).then_some("ATTACKS"));
    rows
}

/// The corrections that make a difference under these rules.
pub(crate) fn useful_corrections(rules: &Rules) -> u64 {
    let when = |asked: bool, bit: u64| if asked { bit } else { 0 };
    when(!asked_of(&FOLLOWED, rules).is_empty(), SCENARIO_RULES)
        | when(!ways::asked(rules).is_empty(), SCENARIO_MOVEMENT)
        | when(
            !asked_of(&production::FOLLOWED, rules).is_empty(),
            SCENARIO_PRODUCTION,
        )
        | when(!asked_of(&LIMITS, rules).is_empty(), SCENARIO_LIMITS)
        | when(attacks::has_table(rules), SCENARIO_ATTACKS)
        | when(!asked(rules).is_empty(), UNASKED)
}

/// The limits, and what closed ground is to aeroplanes.
///
/// * **`AICapitalizationLimit`**: a computer's civ with so many units builds no more and turns to Capitalization
///   (`0x483f0b`, `0x484a1c`); 512 in the original.
/// * **`BarbOffensiveUnitLimit`**: how many of the barbarians' units on a landmass stop their cities there, 16 in the
///   original and never for -1 (`0x4c634e`, [`crate::barbarian_limit`]).
/// * **`ImpassableAir`** other than 0: ground that the rules close is closed to aeroplanes too, unless a type stands
///   anywhere (`0x54cc0f`).
const LIMITS: [Row; 3] = [
    ("AICapitalizationLimit", |v| v != 512),
    ("BarbOffensiveUnitLimit", |v| v != 16),
    ("ImpassableAir", |v| v != 0),
];

/// The other rows that change play, judged by the defaults the library's author gives. Rows about pictures and sizes of
/// tables are not among them.
const NOT_FOLLOWED: [Row; 1] = [("NavigableRiversIntercardinal", |v| v == 0)];

/// The rows of these rules that ask for something no game follows yet.
pub fn not_followed(rules: &Rules) -> Vec<&'static str> {
    asked_of(&NOT_FOLLOWED, rules)
}

/// The civs a person is to play, by the scenario's author (`PlayableTribes`, a bit each), if the rules name some and not
/// all. ToTPP offers no others; ToTEngine tells it and offers all.
pub fn meant_for_people(rules: &Rules) -> Option<u8> {
    let civs = rules.cosmic2("PlayableTribes")? as u8 & 0xfe;
    (civs != 0 && civs != 0xfe).then_some(civs)
}

/// The levels of difficulty its author means it for (`PlayableDifficulties`, a bit each), by the same rule.
pub fn meant_difficulties(rules: &Rules) -> Option<u8> {
    let levels = rules.cosmic2("PlayableDifficulties")? as u8 & 0x3f;
    (levels != 0 && levels != 0x3f).then_some(levels)
}

/// What a city of `size` keeps when it would lose a citizen, by the value of its row.
fn keeps(row: Option<i64>, size: u16) -> u16 {
    match row {
        Some(1) => size,
        Some(2) if size <= 1 => size,
        _ => size.saturating_sub(1),
    }
}

impl WorldState {
    fn row(&self, rules: &Rules, name: &str) -> Option<i64> {
        self.row_of(SCENARIO_RULES, rules, name)
    }

    /// The first value of a row, in a game that follows this part of the rows.
    fn row_of(&self, part: u64, rules: &Rules, name: &str) -> Option<i64> {
        (self.corrections & part != 0)
            .then(|| rules.cosmic2(name))
            .flatten()
    }

    /// Whether a beaten defender dies without the others on its square.
    pub(crate) fn dies_alone(&self, rules: &Rules) -> bool {
        self.row(rules, "NoStackKills").is_some_and(|v| v != 0)
    }

    /// The units loaded on `ship`, wherever the ship is.
    pub(crate) fn loaded_on(&self, rules: &Rules, ship: usize) -> Vec<usize> {
        let u = &self.units[ship];
        let kind = usize::from(u.type_id);
        if rules.unit_domain(kind) != Some(2) || rules.unit_hold(kind).unwrap_or(0) == 0 {
            return Vec::new();
        }
        self.tile_stack(u.x, u.y)
            .into_iter()
            .filter(|&i| {
                let cargo = &self.units[i];
                cargo.carrier == Some(ship as u16)
                    && rules.unit_domain(usize::from(cargo.type_id)) != Some(2)
            })
            .collect()
    }

    /// What defends a unit in this game.
    pub(crate) fn defense_multipliers(&self, rules: &Rules) -> DefenseMultipliers {
        let normal = DefenseMultipliers::default();
        if self.corrections & SCENARIO_RULES == 0 {
            return normal;
        }
        let halves = |name, normal| rules.cosmic2(name).map_or(normal, |v| v as i32);
        let helps = |name| rules.cosmic2(name) != Some(0);
        DefenseMultipliers {
            fortified: halves("FortifyDefense", normal.fortified),
            fortress: halves("FortressDefense", normal.fortress),
            walls: halves("CityWallsDefense", normal.walls),
            coastal: halves("CoastalFortressDefense", normal.coastal),
            aegis_air: halves("AegisVSAirDefense", normal.aegis_air),
            aegis_missile: halves("AegisVSMissileDefense", normal.aegis_missile),
            sam: halves("SAMDefense", normal.sam),
            sdi: halves("SDIDefense", normal.sdi),
            air_uses_terrain: helps("TerrainDefenseForAir"),
            sea_uses_terrain: helps("TerrainDefenseForSea"),
        }
    }

    /// With so many units a computer's civ builds no more.
    pub(crate) fn unit_limit(&self, rules: &Rules) -> i32 {
        self.row_of(SCENARIO_LIMITS, rules, "AICapitalizationLimit")
            .unwrap_or(512) as i32
    }

    /// With more units than this on a landmass the barbarians' cities there stop; `None` for never.
    pub(crate) fn barbarian_limit(&self, rules: &Rules) -> Option<u32> {
        let row = self.row_of(SCENARIO_LIMITS, rules, "BarbOffensiveUnitLimit");
        u32::try_from(row.unwrap_or(16)).ok()
    }

    /// Whether ground that the rules close is closed to aeroplanes too.
    pub(crate) fn closes_the_air(&self, rules: &Rules) -> bool {
        self.row_of(SCENARIO_LIMITS, rules, "ImpassableAir")
            .is_some_and(|v| v != 0)
    }

    /// The size of a city of `size` whose defender was beaten and that nothing protects.
    pub(crate) fn size_after_attack(&self, rules: &Rules, size: u16) -> u16 {
        keeps(self.row(rules, "CityPopulationLossAttack"), size)
    }

    /// The size of a city of `size` that was taken and would be `left` in the original.
    pub(crate) fn size_left_by_capture(&self, rules: &Rules, size: u16, left: u16) -> u16 {
        if left < size {
            keeps(self.row(rules, "CityPopulationLossCapture"), size)
        } else {
            left
        }
    }
}

pub(crate) mod attacks;
mod production;
#[cfg(test)]
pub(crate) mod tests;
mod unasked;
pub(crate) use production::{Item, BOUGHT, LOCKED};
pub mod ways;
