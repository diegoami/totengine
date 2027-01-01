//! Combat resolution (T1-6), decoded from the original and replayed
//! bit-exactly against six oracle battles (evidence §T1-6 combat).
//!
//! **Combat does not use the `rand_int` generator in [`crate::rng`].** Its
//! rolls come from the statically linked MSVC CRT `rand()` at VA
//! `0x5b11d0` (`srand` at `0x5b11b0`), state at VA `0x5e2590`:
//!
//! ```text
//! state = state·214013 + 2531011 (mod 2³²);  return (state >> 16) & 0x7fff
//! ```
//!
//! The round loop lives in the combat function at VA `0x541425`
//! (`combat(attacker, dir, real)`; `real = 0` is the AI's odds probe,
//! which returns `min(A·8 / (D+1), 0x400)` and rolls nothing):
//!
//! ```text
//! while attacker alive && defender alive:          // hp·10 − damage > 0
//!     a = A > 1 ? rand() % A : 0                   // VA 0x543b3d
//!     d = D > 1 ? rand() % D : 0                   // VA 0x543b6a
//!     attacker_wins = a > d                        // strict
//!     if reroll && attacker_wins:                  // VA 0x543bdc
//!         if (A>1 ? rand()%A : 0) < (D>1 ? rand()%D : 0): attacker_wins = false
//!     if attacker_wins: defender.damage += attacker_fp
//!     else:             attacker.damage += defender_fp
//! promotion: r = rand() % (A+D); winner promoted if r <= loser's strength
//!            (or its civ has wonder 7)          // VA 0x544554
//! ```
//!
//! Decoded here: the **round loop**, the **promotion roll** and both
//! **strengths** with every modifier of the routine. Six oracle battles are
//! bit-exact, with live-frame A/D read in battles 3–6, including a fortified
//! defender (D 54 → 81) and a predicted promotion (battle 6). The land
//! defence ([`defense_strength`], with the ToTPP hooks that replace the
//! terrain and fortify/fortress/walls constants) matches 1,536 original
//! executions, walls, fortresses and air interception in cities among them.
//!
//! [`WorldState::attack`](crate::WorldState::attack) and
//! [`WorldState::attack_odds`](crate::WorldState::attack_odds) take their
//! strengths from one place, as the original does (`0x541425..0x541d82`):
//! a paradropped attacker, a fighter against a helicopter, pikemen, AEGIS,
//! Coastal Fortress, SAM Missile Battery, SDI Defense, Partisans against a
//! type without attack, the firepower overrides, barbarians and the Great
//! Wall. `tools/battle_modifiers_check.py` runs 3,680 real battles, each
//! modifier alone and together; the replay compares strengths, firepowers,
//! rounds, draws, damage, promotion and loser (#815).
//!
//! The doubled surprise attack on a person
//! ([`WorldState::surprise_attack`](crate::WorldState::surprise_attack) says
//! when) and the fall of a government that breaks its word are those of
//! `original-units-1` alone. Not applied: the blast of an
//! attack of 99 or more on a defended tile, and battles with game flag `0x10`
//! clear, which the original stops after one round.

use crate::forecast::{Log, Why};

/// The MSVC CRT `rand()` the original uses for combat (VA 0x5b11d0).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CrtRand {
    state: u32,
    draws: u64,
}

impl CrtRand {
    /// `srand(seed)` (VA 0x5b11b0) — stores the seed verbatim.
    pub fn new(seed: u32) -> Self {
        CrtRand {
            state: seed,
            draws: 0,
        }
    }
    /// One `rand()`: 15-bit result, `0..=0x7fff`.
    pub fn rand(&mut self) -> u32 {
        self.state = self.state.wrapping_mul(214013).wrapping_add(2531011);
        self.draws += 1;
        (self.state >> 16) & 0x7fff
    }
    pub fn state(&self) -> u32 {
        self.state
    }
    pub fn draws(&self) -> u64 {
        self.draws
    }
    /// `rand() % n` as the combat loop takes it: skipped (0, no draw) when
    /// `n <= 1`.
    pub(crate) fn roll(&mut self, n: i32) -> i32 {
        if n - 1 > 0 {
            (self.rand() as i32) % n
        } else {
            0
        }
    }
}

/// Unit attribute bit (record word at +6) that marks a veteran.
pub const ATTR_VETERAN: u16 = 0x2000;

/// The original's attack strength (VA 0x53f604): `attack·8`, ×1.5 for a
/// veteran (attr `0x2000`), ×1.5 again when attr bit `0x10` is set (its
/// meaning is still open). Integer halving as in the original
/// (`x += x >> 1`).
///
/// The combat function then applies context modifiers that are **not**
/// in here: partial-move scaling (`A·moves_left / move_unit`), and when the
/// defender is a barbarian, ×2 if the attacker's civ has wonder 6 (the
/// case in all three oracle battles: A = 48 → 96).
pub fn attack_strength(attack: u8, attr: u16) -> i32 {
    let mut a = attack as i32 * 8;
    if attr & ATTR_VETERAN != 0 {
        a += a >> 1;
    }
    if attr & 0x10 != 0 {
        a += a >> 1;
    }
    a
}

/// Context the combat function (VA 0x541425) applies to the attack
/// strength before the rounds start. Owners: 0 = barbarians.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AttackContext {
    /// Movement left and the game's one-move unit (byte @0x5f5eb8: 15 in
    /// FallRome). The attack is scaled by `min(left, unit) / unit` (only
    /// in a real attack — the AI odds probe skips it).
    pub moves_left: i32,
    pub move_unit: i32,
    pub attacker_barbarian: bool,
    pub defender_barbarian: bool,
    /// Attacker's / defender's civ has wonder 6 (Great Wall; FallRome:
    /// Hadrianus' Wall) — `0x444a61(civ, 6)`.
    pub attacker_great_wall: bool,
    pub defender_great_wall: bool,
    /// Barbarian-attacker branch only: defender civ is human, game
    /// difficulty (@0x607658), defender civ's city count, and whether the
    /// defended tile is a city with a Palace (improvement 1).
    pub defender_human: bool,
    pub difficulty: i32,
    /// The attacker's civ is human (`0x60765b`): with a civilized attacker
    /// the original halves the attack on a human defender at difficulty 0–1
    /// and doubles a human's attack at difficulty 0 (`0x5424da`, #563).
    pub attacker_human: bool,
    pub defender_city_count: i32,
    pub defender_city_has_palace: bool,
    /// The defended tile holds a city (`0x65b470 >= 0`).
    pub defender_in_city: bool,
    /// The attack is a surprise ([`crate::WorldState::surprise_attack`]).
    pub surprise: bool,
}

/// Final attack strength and whether the defender-favouring re-roll is on.
/// Mirrors VA 0x541590..0x541d82 for land combat, then the difficulty
/// adjustment at 0x5424da (the diplomacy branches between, 0x542155 and
/// 0x542203, are not modelled). Integer rounding is the
/// original's (`/2`, `/4` truncate toward zero on non-negative values).
pub fn attack_in_context(base: i32, ctx: &AttackContext) -> (i32, bool) {
    context_told(base, ctx, &mut Log(None))
}

/// [`attack_in_context`], and what each part of it did.
fn context_told(base: i32, ctx: &AttackContext, log: &mut Log) -> (i32, bool) {
    let mut a = base;
    let mut reroll = false;
    if ctx.move_unit > 0 {
        let left = ctx.moves_left.min(ctx.move_unit);
        a = a * left / ctx.move_unit;
    }
    if ctx.attacker_barbarian {
        a = if ctx.defender_human {
            (ctx.difficulty + 1) * a / 4
        } else {
            a / 2
        };
        if ctx.defender_in_city {
            if ctx.defender_city_count <= 1 {
                a = 0;
            }
            if ctx.defender_city_has_palace {
                a >>= 1;
                reroll = true;
            }
            if ctx.defender_city_count < 8 {
                reroll = true;
            }
        }
        if ctx.defender_great_wall {
            a /= 2;
        }
        log.attack(Why::Barbarians, base, a);
    }
    let was = a;
    if ctx.defender_barbarian && ctx.attacker_great_wall {
        a <<= 1;
    }
    log.attack(Why::GreatWall, was, a);
    let was = a;
    if ctx.surprise {
        a <<= 1;
    }
    log.attack(Why::Surprise, was, a);
    let was = a;
    if !ctx.attacker_barbarian {
        if ctx.difficulty <= 1 && ctx.defender_human {
            a >>= 1;
        }
        if ctx.difficulty == 0 && ctx.attacker_human {
            a <<= 1;
        }
    }
    log.attack(Why::Difficulty, was, a);
    (a, reroll)
}

/// What the odds mode answers for a tile without units (`0x54161c`).
pub const ODDS_EMPTY: i32 = 0x3e7;
/// The largest odds (`0x541e0a`).
const ODDS_LIMIT: i32 = 0x400;
/// The improvements that double a defence: Coastal Fortress, SAM Missile Battery, SDI Defense (the Rules'
/// `@IMPROVE` rows 28, 27 and 17).
const COASTAL: usize = 0x1c;
const SAM: usize = 0x1b;
const SDI: usize = 0x11;

/// What a battle is fought with ([`crate::WorldState::attack`], [`crate::WorldState::attack_odds`]).
pub(crate) struct Strengths {
    pub(crate) attack: i32,
    pub(crate) defense: i32,
    /// Firepower of the attacker and of the defender.
    pub(crate) fire: (i32, i32),
    /// The attacker must win a second roll too (`[ebp-0xc8]`).
    pub(crate) second_roll: bool,
}

/// The answer of the battle routine's odds mode ([`crate::WorldState::attack_odds`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AttackOdds {
    /// `0x541425(unit, direction, 0)`: 0 to `0x400`, or [`ODDS_EMPTY`].
    pub value: i32,
    /// The defender `0x53fa30` chose; none on an empty tile.
    pub defender: Option<usize>,
    /// The routine wrote the plan note of kind `0x12` for the defender's civ, which is not a
    /// person's (`0x541b0a`, `0x541b34`): a Submarine-flagged attacker does so even here.
    pub submarine_note: bool,
}

/// The Submarine flag (Rules unit flags bit 3, type record `+4 & 0x8`).
pub const FLAG_SUBMARINE: u32 = 1 << 3;

/// Firepower overrides of the battle routine (`0x541a44`..`0x541be4`, #563):
/// a ship attacking a land unit fights at firepower 1 on both sides; a
/// Submarine-flagged defender defends at 1; a ship defending on land (in
/// port) against a non-ship defends at 1 while the attacker's is doubled.
pub fn battle_firepower(
    (attack, defense): (i32, i32),
    (attacker_domain, defender_domain): (u8, u8),
    defender_flags: u32,
    defender_on_land: bool,
) -> (i32, i32) {
    let (mut fa, mut fd) = (attack, defense);
    if attacker_domain == DOMAIN_SEA && defender_domain == DOMAIN_LAND {
        (fa, fd) = (1, 1);
    }
    if defender_flags & FLAG_SUBMARINE != 0 {
        fd = 1;
    }
    if defender_domain == DOMAIN_SEA && defender_on_land && attacker_domain != DOMAIN_SEA {
        fd = 1;
        fa <<= 1;
    }
    (fa, fd)
}

/// Unit domain (Rules @UNITS column 3; unit type +9).
pub const DOMAIN_LAND: u8 = 0;
pub const DOMAIN_AIR: u8 = 1;
pub const DOMAIN_SEA: u8 = 2;

/// What defends a unit, in halves (2 = ×1). The original has these numbers in its code; ToTPP reads them from a
/// scenario's `@COSMIC2` ([`crate::totpp`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DefenseMultipliers {
    pub fortified: i32,
    pub fortress: i32,
    pub walls: i32,
    /// A Coastal Fortress against ships.
    pub coastal: i32,
    /// An AEGIS ship against aeroplanes, and against missiles.
    pub aegis_air: i32,
    pub aegis_missile: i32,
    /// A SAM Missile Battery against aeroplanes, and an SDI Defense against missiles.
    pub sam: i32,
    pub sdi: i32,
    /// Whether the ground helps aeroplanes and ships that are attacked; otherwise a flat ×1.
    pub air_uses_terrain: bool,
    pub sea_uses_terrain: bool,
}

impl Default for DefenseMultipliers {
    fn default() -> Self {
        DefenseMultipliers {
            fortified: 3,
            fortress: 4,
            walls: 6,
            coastal: 4,
            aegis_air: 6,
            aegis_missile: 10,
            sam: 4,
            sdi: 4,
            air_uses_terrain: true,
            sea_uses_terrain: true,
        }
    }
}

/// Everything the defence-strength function reads.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DefenseInput {
    /// Rules defence factor and domain of the defender's type.
    pub defense: u8,
    pub flags: u32,
    pub domain: u8,
    pub veteran: bool,
    /// Rules @TERRAIN defence column of the tile (in halves: Grassland 2,
    /// Forest 3, Hills 4, Mountains 6) and the tile's river bit (+1).
    pub terrain_defense: u8,
    pub river: bool,
    /// Defender's orders are "fortified" (unit +0x11 == 2).
    pub fortified: bool,
    /// Tile has a fortress (and no airbase): terrain flags `& 0x42 == 0x40`.
    pub fortress: bool,
    /// Defender stands in a city that has City Walls (improvement 8), or
    /// its civ has wonder 6 (Great Wall acts as walls everywhere).
    pub in_city: bool,
    pub city_walls_or_great_wall: bool,
    /// The attacker, if any: its domain and full Rules flags (walls and
    /// air-interception conditions).
    pub attacker: Option<(u8, u32)>,
}

/// The original's defence strength (VA 0x53f67a + the ToTPP hooks it
/// calls), for land, sea and air defenders outside the air-in-city
/// special case.
///
/// ```text
/// D = def·4 · (terrain_def + river)        // ToTPP 0x76c14f86/0x76c14f23
/// mult = 2 (halves)
/// fortified && land                   → mult = M.fortified
/// fortress tile, attacker not air and not negating walls → mult = M.fortress
/// city && (walls || great wall) && land && attacker land, not negating
///                                     → mult = M.walls
/// defender not land                   → mult = 2
/// D = D·mult >> 1 (if mult != 2);  veteran: D += D >> 1
/// ```
pub fn defense_strength(d: &DefenseInput, m: &DefenseMultipliers) -> i32 {
    defense_told(d, m, &mut Log(None))
}

/// [`defense_strength`], and what each part of it did.
fn defense_told(d: &DefenseInput, m: &DefenseMultipliers, log: &mut Log) -> i32 {
    let terrain = match d.domain {
        DOMAIN_LAND => true,
        DOMAIN_AIR => m.air_uses_terrain,
        DOMAIN_SEA => m.sea_uses_terrain,
        _ => false,
    };
    let factor = if terrain {
        d.terrain_defense as i32 + d.river as i32
    } else {
        2
    };
    let mut def = d.defense as i32 * factor * 4;
    if terrain {
        let (plain, ground) = (d.defense as i32 * 8, d.terrain_defense as i32);
        log.defense(Why::Terrain, plain, d.defense as i32 * ground * 4);
        log.defense(Why::River, d.defense as i32 * ground * 4, def);
    }
    let mut mult = 2;
    let mut why = Why::Fortified;
    if d.fortified && d.domain == DOMAIN_LAND {
        mult = m.fortified;
    }
    let attacker_ok = |need_land: bool| match d.attacker {
        None => true,
        Some((dom, flags)) => {
            flags & FLAG_NEGATES_WALLS == 0
                && if need_land {
                    dom == DOMAIN_LAND
                } else {
                    dom != DOMAIN_AIR
                }
        }
    };
    if d.fortress && attacker_ok(false) {
        (mult, why) = (m.fortress, Why::Fortress);
    }
    let intercept = d.in_city
        && d.domain == DOMAIN_AIR
        && d.flags & FLAG_CAN_ATTACK_AIR != 0
        && d.attacker
            .is_some_and(|(domain, flags)| domain == DOMAIN_AIR && flags & FLAG_ONE_SHOT == 0);
    if intercept {
        why = Why::Interception;
        mult *= if d
            .attacker
            .is_some_and(|(_, flags)| flags & FLAG_CAN_ATTACK_AIR != 0)
        {
            2
        } else {
            4
        };
    } else {
        if d.in_city && d.city_walls_or_great_wall && d.domain == DOMAIN_LAND && attacker_ok(true) {
            (mult, why) = (m.walls, Why::Walls);
        }
        if d.domain != DOMAIN_LAND {
            mult = 2;
        }
    }
    if mult != 2 {
        let was = def;
        def = (def * mult) >> 1;
        log.defense(why, was, def);
    }
    if d.veteran {
        let was = def;
        def += def >> 1;
        log.defense(Why::Veteran, was, def);
    }
    def
}

/// One side of a battle, as the round loop sees it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Fighter {
    /// Final strength (after every modifier).
    pub strength: i32,
    /// Hit points ×10, i.e. the Rules `h` column times 10 (record +0x0e of
    /// the unit type).
    pub hp: i32,
    /// Firepower: damage dealt per won round.
    pub firepower: i32,
    /// Damage already taken (unit record +0x0c).
    pub damage: i32,
    /// The unit's civ has wonder 7 (Sun Tzu; FallRome: Warrior Culture):
    /// a won battle always passes the promotion roll.
    pub wonder7: bool,
}

impl Fighter {
    fn alive(&self) -> bool {
        self.hp - self.damage > 0
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Outcome {
    pub attacker_damage: i32,
    pub defender_damage: i32,
    pub attacker_won: bool,
    pub rounds: u32,
    /// The winner passed the post-battle promotion roll. Apply it as the
    /// original's `0x53ff5e` does: set attr `0x2000` unless the unit is
    /// already a veteran or its type is one-shot (flags bit 12, missiles).
    pub winner_promoted: bool,
}

/// Fight to the death exactly as the original's round loop does, including
/// the trailing draw. `reroll` is the defender-favouring second roll the
/// original enables in a few barbarian/difficulty cases.
pub fn resolve(rng: &mut CrtRand, att: Fighter, def: Fighter, reroll: bool) -> Outcome {
    fight_rounds(rng, att, def, reroll, false, None)
}

/// The rounds of a battle: to the death, or `one` alone, which the winner of the battle wins (Simplified Combat, game flag
/// `0x10` clear: `0x543e0f`, `0x543fef`).
pub(crate) fn fight_rounds(
    rng: &mut CrtRand,
    mut att: Fighter,
    mut def: Fighter,
    reroll: bool,
    one: bool,
    mut blows: Option<&mut Vec<crate::fights::Blow>>,
) -> Outcome {
    let mut decided = false;
    let mut rounds = 0;
    // `0x5439a2`: when neither side can hurt the other, the defender wins without a round.
    let armed = att.firepower != 0 || def.firepower != 0;
    while armed && att.alive() && def.alive() {
        let a = rng.roll(att.strength);
        let d = rng.roll(def.strength);
        let mut attacker_wins = a > d;
        if reroll && attacker_wins {
            let a2 = rng.roll(att.strength);
            let d2 = rng.roll(def.strength);
            if a2 < d2 {
                attacker_wins = false;
            }
        }
        if attacker_wins {
            def.damage += att.firepower;
        } else {
            att.damage += def.firepower;
        }
        rounds += 1;
        if let Some(blows) = &mut blows {
            blows.push(crate::fights::Blow {
                attacker_hits: attacker_wins,
                damage: if attacker_wins {
                    att.firepower
                } else {
                    def.firepower
                },
            });
        }
        if one {
            decided = attacker_wins;
            break;
        }
    }
    // Promotion roll (VA 0x544554 / 0x5445dc): one draw, always taken when
    // A + D > 1. The winner is promoted if the roll lands at or below the
    // LOSER's strength, so an underdog win promotes more often.
    let attacker_won = decided || !one && def.damage >= def.hp;
    let r = rng.roll(att.strength + def.strength);
    let (loser_strength, wonder) = if attacker_won {
        (def.strength, att.wonder7)
    } else {
        (att.strength, def.wonder7)
    };
    Outcome {
        attacker_damage: att.damage,
        defender_damage: def.damage,
        attacker_won,
        rounds,
        winner_promoted: r <= loser_strength || wonder,
    }
}

/// Unit-type flag bits (Rules @UNITS field 13, read right to left).
pub const FLAG_CAN_ATTACK_AIR: u32 = 1 << 4;
pub const FLAG_NEGATES_WALLS: u32 = 1 << 6;
pub const FLAG_PIKEMEN: u32 = 1 << 10;
pub const FLAG_ONE_SHOT: u32 = 1 << 12;
pub const FLAG_AEGIS: u32 = 1 << 13;

/// Inputs to the original pikemen and barbarian Archer/Legion branches.
#[derive(Debug, Clone, Copy)]
pub struct LandDefenseContext {
    pub attacker_domain: u8,
    /// The attacker's movement allowance now, in thirds (`0x568da2`).
    pub attacker_allowance: u32,
    /// The parts a move is counted in.
    pub part: u32,
    pub attacker_max_hp: i32,
    pub defender_flags: u32,
    pub barbarian_type: Option<u8>,
    pub humans_know_iron_working: bool,
}

/// Pikemen (`0x5416fa`): half more against a land unit of two moves and ten hit points.
pub fn pikemen_bonus(defense: i32, c: &LandDefenseContext) -> i32 {
    if c.defender_flags & FLAG_PIKEMEN != 0
        && c.attacker_domain == DOMAIN_LAND
        && c.attacker_allowance == 2 * c.part
        && c.attacker_max_hp == 10
    {
        defense + (defense >> 1)
    } else {
        defense
    }
}

/// The barbarians' Archers, and their Legion until a person knows Iron Working (`0x541cf4`), defend at half.
pub fn barbarian_archers(defense: i32, c: &LandDefenseContext) -> i32 {
    if c.barbarian_type
        .is_some_and(|t| t == 4 || (t == 5 && !c.humans_know_iron_working))
    {
        (defense / 2).max(1)
    } else {
        defense
    }
}

/// Game-flags bit: damage persists between battles (save @652).
pub const GAME_FLAG_PERSISTENT_DAMAGE: u16 = 0x10;

/// What one attack did, for the turn report and the event engine
/// (UNITKILLED).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Battle {
    pub attacker: crate::Unit,
    pub defender: crate::Unit,
    pub attack: i32,
    pub defense: i32,
    pub outcome: Outcome,
    /// The unit that died (a copy of its last state).
    pub killed: crate::Unit,
    /// Units that died with it, in the order removed: a beaten defender's
    /// stack ([`WorldState::stack_dies`]) or a sunk ship's cargo
    /// ([`crate::losses`]).
    pub also_killed: Vec<crate::Unit>,
    /// The units whose death raises UNITKILLED, in the original's order
    /// (`0x53fd49` -> `0x4d32f7`): a stack-killed tile head first, or the
    /// loser after its cargo (last selected first).
    pub kill_events: Vec<crate::Unit>,
}

impl Battle {
    /// The UNITKILLED trigger context for this battle, per the game's own
    /// Macro.txt: "Attacker is the civilization that killed the unit,
    /// defender is the one who owned the unit" — so when the attacker
    /// dies, `attacker` is the *defending* civ. `unit` is the killed
    /// unit's Rules name, if it means that type; `mover` the attacking unit's civ, whose turn it
    /// is (`Defender Only`).
    pub fn unitkilled_ctx(&self, w: &crate::WorldState, rules: &Rules) -> crate::events::Ctx {
        self.unitkilled_ctx_for(w, rules, &self.killed)
    }

    /// UNITKILLED contexts for every death that raises one
    /// ([`Battle::kill_events`]), in order.
    pub fn unitkilled_ctxs(&self, w: &crate::WorldState, rules: &Rules) -> Vec<crate::events::Ctx> {
        self.kill_events
            .iter()
            .map(|u| self.unitkilled_ctx_for(w, rules, u))
            .collect()
    }

    /// The civ that won the battle.
    pub fn winner_owner(&self) -> u8 {
        if self.outcome.attacker_won {
            self.attacker.owner
        } else {
            self.defender.owner
        }
    }

    fn unitkilled_ctx_for(
        &self,
        w: &crate::WorldState,
        rules: &Rules,
        killed: &crate::Unit,
    ) -> crate::events::Ctx {
        crate::events::Ctx {
            unit: crate::events::unit_word(&rules.unit_names(), killed.type_id as usize),
            attacker: Some(w.civ_name(self.winner_owner())),
            defender: Some(w.civ_name(killed.owner)),
            mover: Some(w.civ_name(self.attacker.owner)),
            map: crate::several_maps::map_of(self.defender.y) as i32,
            ..Default::default()
        }
    }
}

impl crate::WorldState {
    /// Raw ownership only. Combat uses `has_active_wonder` with Rules so
    /// globally obsolete or destroyed wonders do not grant bonuses.
    pub fn civ_has_wonder(&self, civ: u8, w: usize) -> bool {
        let Some(&city) = self.wonders.get(w) else {
            return false;
        };
        city >= 0
            && self
                .cities
                .get(city as usize)
                .is_some_and(|c| c.city_id != 0 && (c.owner & 0x0f) as u8 == civ)
    }

    pub(crate) fn city_at(&self, x: u16, y: u16) -> Option<usize> {
        self.cities
            .iter()
            .position(|c| c.city_id != 0 && c.map_id == 0 && (c.x, c.y) == (x, y))
    }

    fn defense_of(&self, rules: &Rules, d: &crate::Unit, att: Option<&crate::Unit>) -> i32 {
        self.defense_of_told(rules, d, att, &mut Log(None))
    }

    fn defense_of_told(
        &self,
        rules: &Rules,
        d: &crate::Unit,
        att: Option<&crate::Unit>,
        log: &mut Log,
    ) -> i32 {
        let t = d.type_id as usize;
        let tile = self.map.stored_index(d.x, d.y);
        let terrain = tile.map_or(0, |i| self.map.ground(i));
        let river = self
            .map
            .stored_index(d.x, d.y)
            .is_some_and(|i| self.map.river[i]);
        let in_city = self.city_at(d.x, d.y).is_some();
        let input = DefenseInput {
            defense: rules.unit_defense(t).unwrap_or(0) as u8,
            flags: rules.unit_flags(t).unwrap_or(0),
            domain: rules.unit_domain(t).unwrap_or(0),
            veteran: d.veteran,
            terrain_defense: rules.terrain_defense(terrain).unwrap_or(2) as u8,
            river,
            fortified: d.orders == 2,
            fortress: self
                .map
                .stored_index(d.x, d.y)
                .is_some_and(|i| self.map.improvements[i] & 0x42 == 0x40),
            in_city,
            city_walls_or_great_wall: self.has_active_wonder(rules, d.owner, 6)
                || self
                    .city_at(d.x, d.y)
                    .is_some_and(|i| self.cities[i].has_building(8)),
            attacker: att.map(|a| {
                let at = a.type_id as usize;
                (
                    rules.unit_domain(at).unwrap_or(0),
                    rules.unit_flags(at).unwrap_or(0),
                )
            }),
        };
        defense_told(&input, &self.defense_multipliers(rules), log)
    }

    /// `0x568d14`. The original divides by it, and would stop at a unit without hit points, as a scenario's
    /// placeholder may be ("DO NOT USE" of Napoleon I, which its script forbids to build): here it has one point.
    pub(crate) fn hp_max(rules: &Rules, u: &crate::Unit) -> i32 {
        (rules.unit_hits(u.type_id as usize).unwrap_or(1) as i32 * 10).max(1)
    }

    /// The original's defender choice (VA 0x53fa30): every unit on the
    /// tile is rated in tile-list order ([`crate::Unit::stack_pos`]); the
    /// LAST unit with `rating >= best` defends. Land units on an ocean tile
    /// are skipped, and the head of the stack defends when nobody else is there.
    pub(crate) fn select_defender(
        &self,
        rules: &Rules,
        att: &crate::Unit,
        x: u16,
        y: u16,
    ) -> Option<usize> {
        let mut tile: Vec<usize> = (0..self.units.len())
            .filter(|&i| {
                let u = &self.units[i];
                u.id != 0 && (u.x, u.y) == (x, y) && u.owner != att.owner
            })
            .collect();
        // Stable: index order within a position.
        tile.sort_by_key(|&i| self.units[i].stack_pos);
        self.best_of(
            rules,
            att,
            tile.into_iter().map(|i| (i, &self.units[i])),
            (x, y),
        )
    }

    /// Whom of `there`, in the order of the square, the routine chooses.
    pub(crate) fn best_of<'u>(
        &self,
        rules: &Rules,
        att: &crate::Unit,
        mut there: impl Iterator<Item = (usize, &'u crate::Unit)>,
        (x, y): (u16, u16),
    ) -> Option<usize> {
        let ocean = self.map.terrain_at(x, y) == Some(crate::movement::OCEAN_TERRAIN);
        let att_domain = rules.unit_domain(att.type_id as usize).unwrap_or(0);
        let att_flags = rules.unit_flags(att.type_id as usize).unwrap_or(0);
        let in_city = self.city_at(x, y).is_some();
        let mut best = 0;
        // Land units alone at sea are all skipped; the routine then answers the head it was asked about
        // (`0x53fa43`).
        let first = there.next()?;
        let mut pick = Some(first.0);
        for (i, u) in std::iter::once(first).chain(there) {
            let t = u.type_id as usize;
            let domain = rules.unit_domain(t).unwrap_or(0);
            if ocean && domain == DOMAIN_LAND {
                continue;
            }
            let flags = rules.unit_flags(t).unwrap_or(0);
            let mut r = self.defense_of(rules, u, Some(att));
            if self.game_flags & GAME_FLAG_PERSISTENT_DAMAGE != 0 {
                let max = Self::hp_max(rules, u);
                r = r * (max - u.damage as i32) / max;
            }
            if flags & FLAG_PIKEMEN != 0 {
                r += 1;
            }
            if flags & FLAG_AEGIS != 0 && att_domain == DOMAIN_AIR {
                r *= if att_flags & FLAG_ONE_SHOT != 0 { 5 } else { 3 };
            }
            if flags & FLAG_CAN_ATTACK_AIR != 0
                && att_domain == DOMAIN_AIR
                && att_flags & FLAG_CAN_ATTACK_AIR != 0
            {
                r <<= 1;
            }
            if domain == DOMAIN_SEA && in_city {
                r = if att_domain == DOMAIN_AIR
                    && !self
                        .city_at(x, y)
                        .is_some_and(|i| self.cities[i].has_building(27))
                {
                    r << 1
                } else {
                    r / 2
                };
            }
            if r >= best {
                best = r;
                pick = Some(i);
            }
        }
        pick
    }

    /// `0x53fa30(head, attacker)`: who defends the tile against `attacker`, if anyone there can.
    pub(crate) fn defender_against(
        &self,
        rules: &Rules,
        attacker: usize,
        (x, y): (u16, u16),
    ) -> Option<usize> {
        let pick = self.select_defender(rules, self.units.get(attacker)?, x, y)?;
        Some(self.scripts_defender(pick, attacker, (x, y)))
    }

    /// The battle routine's odds mode, `0x541425(attacker, direction, 0)`, which the original's
    /// unit AI asks before it attacks: no draw, no movement scaling, no change to the world
    /// (`tools/ai_odds_check.py`, 2,000 native contexts). `None` when the attacker is no
    /// unit.
    ///
    /// [`Self::attack`] fights with the same strengths but for the movement left and the difficulty.
    pub fn attack_odds(
        &self,
        rules: &Rules,
        attacker: usize,
        (x, y): (u16, u16),
    ) -> Option<AttackOdds> {
        let att = self.units.get(attacker).filter(|u| u.id != 0)?;
        if !self.units.iter().any(|u| u.id != 0 && (u.x, u.y) == (x, y)) {
            return Some(AttackOdds {
                value: ODDS_EMPTY,
                defender: None,
                submarine_note: false,
            });
        }
        let def_idx = self.defender_against(rules, attacker, (x, y))?;
        let def = &self.units[def_idx];
        let Strengths {
            attack: mut a,
            defense: mut d,
            fire,
            ..
        } = self.strengths(rules, att, def, (x, y), None);
        let flags = rules.unit_flags(usize::from(att.type_id)).unwrap_or(0);
        if self.game_flags & GAME_FLAG_PERSISTENT_DAMAGE != 0 {
            let left = |u: &crate::Unit| (Self::hp_max(rules, u) - i32::from(u.damage)).max(0);
            a *= left(att) + 8 * fire.0;
            d *= left(def) + 8 * fire.1;
        }
        while a >= 4000 {
            a >>= 1;
            d >>= 1;
        }
        Some(AttackOdds {
            value: (8 * a / (d + 1)).min(ODDS_LIMIT),
            defender: Some(def_idx),
            submarine_note: flags & FLAG_SUBMARINE != 0 && !self.is_human(def.owner),
        })
    }

    /// What the battle routine fights with (`0x541425..0x541d82`), the same code for the odds and for
    /// a battle: both strengths with every modifier, and the firepowers. `real` is `None` for the odds,
    /// which leave out the movement left, the surprise and the difficulty; a battle says whether it is a
    /// surprise ([`Self::surprise_attack`]).
    ///
    /// The improvements need a city slot above 0 (`0x541836`, `0x5418d3`): in the city of record 0 they do
    /// nothing. The barbarians' city rules ask for one of 0 or more.
    fn strengths(
        &self,
        rules: &Rules,
        att: &crate::Unit,
        def: &crate::Unit,
        at: (u16, u16),
        real: Option<bool>,
    ) -> Strengths {
        self.strengths_told(rules, (att, def), at, real, &mut Log(None))
    }

    /// What an attack begins with: the plain strength, a veteran's, and what is left of it for a unit that is `tired`.
    fn attack_of_told(&self, rules: &Rules, att: &crate::Unit, tired: bool, log: &mut Log) -> i32 {
        let plain = rules.unit_attack(usize::from(att.type_id)).unwrap_or(0) as u8;
        let attr = if att.veteran { ATTR_VETERAN } else { 0 } | u16::from(att.paradropped) << 4;
        let mut a = attack_strength(plain, attr);
        let trained = attack_strength(plain, attr & ATTR_VETERAN);
        log.attack(Why::Veteran, attack_strength(plain, 0), trained);
        log.attack(Why::Paradropped, trained, a);
        if tired {
            // `0x54159a`: less than one whole move left scales the attack; the odds do not ask.
            let one = self.movement_parts(rules) as i32;
            let was = a;
            a = a * (att.moves_left as i32).min(one) / one;
            log.attack(Why::Tired, was, a);
        }
        a
    }

    /// The attack and the defence of a unit where it stands, against nobody in particular that comes by land; `tired`: as
    /// far as its moves go.
    pub(crate) fn strength_here(
        &self,
        rules: &Rules,
        u: &crate::Unit,
        tired: bool,
        told: &mut crate::forecast::Modifiers,
    ) -> (i32, i32) {
        let mut log = Log(Some(told));
        let attack = self.attack_of_told(rules, u, tired, &mut log);
        (attack, self.defense_of_told(rules, u, None, &mut log))
    }

    /// [`Self::strengths`], and every modifier that took part.
    pub(crate) fn strengths_told(
        &self,
        rules: &Rules,
        (att, def): (&crate::Unit, &crate::Unit),
        (x, y): (u16, u16),
        real: Option<bool>,
        log: &mut Log,
    ) -> Strengths {
        let (at, dt) = (usize::from(att.type_id), usize::from(def.type_id));
        let byte = |v: Option<u32>| i32::from(v.unwrap_or(0) as u8 as i8);
        let domain = |t: usize| rules.unit_domain(t).unwrap_or(0);
        let flags = |t: usize| rules.unit_flags(t).unwrap_or(0);
        let (one_shot, by_air) = (flags(at) & FLAG_ONE_SHOT != 0, domain(at) == DOMAIN_AIR);
        let city = self.city_at(x, y);
        let improved =
            |n: usize| city.is_some_and(|slot| slot > 0 && self.cities[slot].has_building(n));

        let mut a = self.attack_of_told(rules, att, real.is_some(), log);
        let mut d = self.defense_of_told(rules, def, Some(att), log);
        let mut fire = (
            byte(rules.unit_firepower(at)),
            byte(rules.unit_firepower(dt)),
        );

        // `0x54167c`: a fighter against a helicopter.
        let hunted = rules.unit_role(at) == Some(3)
            && domain(dt) == DOMAIN_AIR
            && byte(rules.unit_range(dt)) == 0;
        if hunted {
            let was = d;
            d -= d >> 1;
            log.defense(Why::Helicopter, was, d);
            fire.1 = 1;
        }
        let land = LandDefenseContext {
            attacker_domain: domain(at),
            attacker_allowance: self.movement_allowance(
                rules,
                at,
                att.owner,
                if self.mended() { 0 } else { att.damage },
            ),
            part: self.movement_parts(rules),
            attacker_max_hp: Self::hp_max(rules, att),
            defender_flags: flags(dt),
            barbarian_type: (def.owner == 0).then_some(def.type_id),
            humans_know_iron_working: (1..8u8).any(|c| {
                self.is_human(c) && self.techs[usize::from(c)][39 / 8] & (1 << (39 % 8)) != 0
            }),
        };
        let was = d;
        d = pikemen_bonus(d, &land);
        log.defense(Why::Pikemen, was, d);
        let m = self.defense_multipliers(rules);
        let mut raise = |d: &mut i32, halves: i32, why: Why| {
            let was = *d;
            *d = (*d * halves) >> 1;
            log.defense(why, was, *d);
        };
        if flags(dt) & FLAG_AEGIS != 0 && by_air {
            raise(
                &mut d,
                if one_shot {
                    m.aegis_missile
                } else {
                    m.aegis_air
                },
                Why::Aegis,
            );
        }
        if domain(at) == DOMAIN_SEA && domain(dt) != DOMAIN_SEA && improved(COASTAL) {
            raise(&mut d, m.coastal, Why::CoastalFortress);
        }
        if by_air && (flags(dt) & FLAG_CAN_ATTACK_AIR == 0 || one_shot) {
            if improved(SDI) && one_shot && byte(rules.unit_attack(at)) < 0x63 {
                raise(&mut d, m.sdi, Why::Sdi);
            }
            if improved(SAM) {
                raise(&mut d, m.sam, Why::Sam);
            }
        }
        if att.type_id == crate::pillage::PARTISANS && byte(rules.unit_attack(dt)) == 0 {
            let was = a;
            a <<= 3;
            log.attack(Why::Partisans, was, a);
        }
        fire = battle_firepower(
            fire,
            (domain(at), domain(dt)),
            flags(dt),
            self.map.terrain_at(x, y) != Some(crate::movement::OCEAN_TERRAIN),
        );
        let context = AttackContext {
            // Scaled above, before the Partisans' factor.
            moves_left: 1,
            move_unit: 1,
            attacker_barbarian: att.owner == 0,
            defender_barbarian: def.owner == 0,
            attacker_great_wall: self.has_active_wonder(rules, att.owner, 6),
            defender_great_wall: self.has_active_wonder(rules, def.owner, 6),
            defender_human: self.is_human(def.owner),
            surprise: real == Some(true),
            // The difficulty adjustment (`0x5424da`) belongs to a real battle.
            attacker_human: real.is_some() && self.is_human(att.owner),
            difficulty: if att.owner == 0 || real.is_some() {
                i32::from(self.difficulty)
            } else {
                2
            },
            defender_city_count: self
                .cities
                .iter()
                .filter(|c| c.city_id != 0 && (c.owner & 0x0f) as u8 == def.owner)
                .count() as i32,
            defender_city_has_palace: city.is_some_and(|c| self.cities[c].has_building(1)),
            defender_in_city: city.is_some(),
        };
        let (a, second_roll) = context_told(a, &context, log);
        let was = d;
        d = barbarian_archers(d, &land);
        log.defense(Why::Barbarians, was, d);
        Strengths {
            attack: a,
            defense: d,
            fire,
            second_roll,
        }
    }

    /// Whether an attack of `attacker` on `defender` is a surprise, which doubles it in a real battle
    /// (`0x541f00..0x54220a`): the defender is a person whose treaty word of the attacker holds a
    /// cease-fire or a peace, or has met the attacker (or the attacker's word holds `0x40`) without
    /// being at war with it.
    ///
    /// [`Self::attack`] does not ask it: the original ends the treaties and declares the war in the same battle
    /// (MAKEAGGRESSION, `0x5424cc`), so only the first attack is doubled, while the engine's other computer
    /// players keep ignoring treaties ([`crate::treatymove`]) and every attack of theirs would be. The attacks of
    /// `original-units-1` do ask it, before the treaties end (`break_faith` in `native_ai::step`).
    pub fn surprise_attack(&self, attacker: u8, defender: u8) -> bool {
        let (a, d) = (usize::from(attacker & 7), usize::from(defender & 7));
        let (of_defender, of_attacker) = (self.diplomacy[a][d], self.diplomacy[d][a]);
        self.is_human(defender)
            && (of_attacker & 6 != 0
                || (of_attacker & 1 != 0 || of_defender & 0x40 != 0) && of_attacker & 0x2000 == 0)
    }

    /// `0x544739..0x5448c9`: a city whose defender just fell may lose a citizen.
    fn city_after_defender_loss(
        &mut self,
        rules: &Rules,
        attacker: &crate::Unit,
        defender: &crate::Unit,
    ) {
        let Some(index) = self.city_at(defender.x, defender.y) else {
            return;
        };
        let great_wall = self.has_active_wonder(rules, defender.owner, 6);
        let protected_at_lowest_difficulty = self.difficulty == 0 && self.is_human(defender.owner);
        let from_ocean =
            self.map.terrain_at(attacker.x, attacker.y) == Some(crate::movement::OCEAN_TERRAIN);
        let after = self.size_after_attack(rules, self.cities[index].size);
        let city = &mut self.cities[index];
        city.flags |= 0x20;
        if from_ocean || city.has_building(8) || great_wall || protected_at_lowest_difficulty {
            return;
        }
        city.size = after;
        if city.size == 0 {
            self.destroy_surface_city(rules, index);
        } else {
            // `0x42fa90`: the attacker learns the new size of the surviving city.
            let civ = attacker.owner & 7;
            city.known_to |= 1 << civ;
            city.known_sizes[usize::from(civ)] = city.size as u8;
        }
    }

    /// `attacker_idx` attacks the enemy-held neighbouring tile (x, y).
    /// Returns `None` when the tile is not adjacent, holds nothing to
    /// attack, or the unit cannot attack (no
    /// movement, attack factor 0 — the latter is an engine rule, not
    /// decoded). The loser leaves a reusable dead slot; all other indices stay
    /// stable. A beaten defender outside a city, fortress or owned airbase
    /// takes its stack with it, as unpatched `civ2.bak` does (#563,
    /// [`crate::losses`]); the live FallRome battle observed under ToTPP
    /// kept a stack-mate alive. The attacker stays on its tile and spends
    /// one movement point (oracle: moves spent 0 → 15).
    pub fn attack(&mut self, rules: &Rules, attacker_idx: usize, x: u16, y: u16) -> Option<Battle> {
        // The native driver ends the treaties before it gives the order, and says what they were.
        let surprise = self
            .native_ai
            .as_mut()
            .is_some_and(|ai| std::mem::take(&mut ai.surprise));
        self.note_attacker(rules, attacker_idx);
        let battle = self.fight(rules, attacker_idx, x, y, surprise);
        if let Some(battle) = &battle {
            self.note_battle(rules, attacker_idx, battle);
        }
        battle
    }

    /// [`Self::attack`], and whether it is a [surprise](Self::surprise_attack).
    fn fight(
        &mut self,
        rules: &Rules,
        attacker_idx: usize,
        x: u16,
        y: u16,
        surprise: bool,
    ) -> Option<Battle> {
        let att = self.units.get(attacker_idx)?.clone();
        if att.id == 0 || att.moves_left == 0 || !self.adjacent((att.x, att.y), (x, y)) {
            return None;
        }
        let at = att.type_id as usize;
        let attack = rules.unit_attack(at).unwrap_or(0);
        if attack == 0 {
            return None;
        }
        let def_idx = self.select_defender(rules, &att, x, y)?;
        let def_idx = self.scripts_defender_in_battle(def_idx, attacker_idx, (x, y));
        let defender = self.units[def_idx].owner;
        if rules.unit_flags(at).unwrap_or(0) & FLAG_SUBMARINE != 0 && !self.is_human(defender) {
            // `0x541b0a` and `0x541b34`, shared with the odds-only path.
            self.note_submarine_contact(defender, (i32::from(x), i32::from(y)));
        }
        let (mut att, mut def) = (
            self.units[attacker_idx].clone(),
            self.units[def_idx].clone(),
        );
        let Strengths {
            attack: a,
            defense: d,
            fire,
            second_roll,
        } = self.strengths(rules, &att, &def, (x, y), Some(surprise));
        // The rounds ask for the hit points left (`0x568d3e`), which forgets the damage; without a round nobody asks.
        if self.game_flags & GAME_FLAG_PERSISTENT_DAMAGE == 0 && fire != (0, 0) {
            (att.damage, def.damage) = (0, 0);
            self.units[attacker_idx].damage = 0;
            self.units[def_idx].damage = 0;
        }
        let fighter = |u: &crate::Unit, strength: i32, firepower: i32| Fighter {
            strength,
            hp: Self::hp_max(rules, u),
            firepower,
            damage: u.damage as i32,
            wonder7: self.has_active_wonder(rules, u.owner, 7),
        };
        let (fa, fd) = (fighter(&att, a, fire.0), fighter(&def, d, fire.1));
        let scripted = if self.has_scripts() {
            let dice = crate::scripts::Dice {
                attacker: a,
                attacker_power: fire.0,
                defender: d,
                defender_power: fire.1,
            };
            let ids = (att.id, def.id);
            let pair = (attacker_idx, def_idx);
            let fought = self.fight_by_script(rules, pair, dice, second_roll, surprise);
            if (self.units[attacker_idx].id, self.units[def_idx].id) != ids {
                // The script has taken one of the two off the map: there is nothing left to settle.
                return None;
            }
            fought
        } else {
            None
        };
        let both_dead = scripted
            .as_ref()
            .is_some_and(|f| f.attacker_dead && f.defender_dead);
        let nobody_dead = scripted
            .as_ref()
            .is_some_and(|f| !f.attacker_dead && !f.defender_dead);
        let mut o = match scripted {
            Some(fought) => fought.outcome,
            None => {
                let one = self.game_flags & GAME_FLAG_PERSISTENT_DAMAGE == 0;
                let blows = self.fight_notes.as_mut().map(|n| &mut n.blows);
                fight_rounds(&mut self.combat_rng, fa, fd, second_roll, one, blows)
            }
        };
        // Then the defender goes first, and the attacker after it (`0x544648`, `0x544985`).
        o.attacker_won |= both_dead;
        let one_shot = |u: &crate::Unit| {
            rules.unit_flags(u.type_id as usize).unwrap_or(0) & FLAG_ONE_SHOT != 0
        };
        let att_spent = self
            .movement_allowance(rules, at, att.owner, att.damage)
            .saturating_sub(att.moves_left)
            .saturating_add(self.movement_parts(rules));
        let def_spent = self
            .movement_allowance(rules, def.type_id as usize, def.owner, def.damage)
            .saturating_sub(def.moves_left);
        let att_damage = o.attacker_damage.clamp(0, 255) as u8;
        let def_damage = o.defender_damage.clamp(0, 255) as u8;
        let att_left = self
            .movement_allowance(rules, at, att.owner, att_damage)
            .saturating_sub(att_spent);
        let def_left = self
            .movement_allowance(rules, def.type_id as usize, def.owner, def_damage)
            .saturating_sub(def_spent);
        self.units[attacker_idx].damage = att_damage;
        self.units[attacker_idx].moves_left = att_left;
        self.units[def_idx].damage = def_damage;
        self.units[def_idx].moves_left = def_left;
        if nobody_dead {
            // The script has ended it: both stand where they stood.
            return Some(Battle {
                killed: def.clone(),
                attacker: att,
                defender: def,
                attack: a,
                defense: d,
                outcome: o,
                also_killed: Vec::new(),
                kill_events: Vec::new(),
            });
        }
        let (winner, loser) = if o.attacker_won {
            (attacker_idx, def_idx)
        } else {
            (def_idx, attacker_idx)
        };
        if o.winner_promoted && !one_shot(&self.units[winner]) {
            self.units[winner].veteran = true;
        }
        let killed = self.units[loser].clone();
        // `0x544698`: a beaten defender outside a city, fortress or owned
        // airbase takes its whole stack (`0x53fef0`), head first; otherwise
        // the loser dies alone (`0x53fd49`), a ship at sea with its cargo.
        let on_open_ground = loser == def_idx && self.stack_dies(x, y);
        let alone = on_open_ground && self.dies_alone(rules);
        let stack_kill = on_open_ground && !alone;
        let others: Vec<usize> = if alone {
            self.loaded_on(rules, loser)
        } else if stack_kill {
            self.tile_stack(x, y)
                .into_iter()
                .filter(|&i| i != loser)
                .collect()
        } else {
            self.dies_with(rules, loser)
        };
        let kill_events: Vec<crate::Unit> = if stack_kill {
            self.tile_stack(x, y)
                .into_iter()
                .map(|i| self.units[i].clone())
                .collect()
        } else {
            // A sunk ship's cargo goes first: last selected first, or by ToTPP's rule in the order of the square.
            let mut first: Vec<_> = others.iter().map(|&i| self.units[i].clone()).collect();
            if !alone {
                first.reverse();
            }
            first.push(killed.clone());
            first
        };
        // `0x53fd49` counts everyone it takes off the map: the loser, its stack, a sunk ship's cargo.
        kill_events.iter().for_each(|u| self.count_casualty(u));
        let mut others = others;
        if self.has_scripts() {
            // As the original calls its events (`0x53fea0`): before each is taken off the map, in the order of
            // `kill_events`.
            let order: Vec<usize> = match stack_kill {
                true => self.tile_stack(x, y),
                false => others.iter().rev().copied().chain([loser]).collect(),
            };
            let mut order: Vec<(usize, u32)> =
                order.into_iter().map(|i| (i, self.units[i].id)).collect();
            for &(fallen, id) in &order {
                if self.units[fallen].id == id {
                    self.tell_scripts(crate::scripts::Hook::UnitKilled {
                        loser: fallen,
                        winner,
                    });
                }
            }
            // A script may have taken one away itself, and put another in its slot.
            order.retain(|&(i, id)| self.units[i].id == id);
            let order: Vec<usize> = order.into_iter().map(|(i, _)| i).collect();
            others.retain(|i| order.contains(i));
            if order.contains(&loser) {
                self.remove_land_unit(loser);
            }
        } else {
            self.remove_land_unit(loser);
        }
        let also_killed = self.kill_units(&others);
        let ship = rules.unit_domain(killed.type_id as usize) == Some(DOMAIN_SEA);
        if ship || self.corrections & crate::native_ai::LAND_CARRIERS != 0 {
            self.release_cargo(loser, (killed.x, killed.y));
        }
        // The original does so where it looks for the ship's cargo, which it does at sea (`0x56b9a4`), not in port.
        let at_sea =
            self.map.terrain_at(killed.x, killed.y) == Some(crate::movement::OCEAN_TERRAIN);
        if ship && !alone && (at_sea || self.corrections & crate::native_ai::SHIPS_AS_ORIGINAL == 0)
        {
            self.ships_first(rules, (killed.x, killed.y));
        }
        let removed_coordinate = if loser == attacker_idx {
            -200_i16
        } else {
            -100_i16
        } as u16;
        self.units[loser].x = removed_coordinate;
        self.units[loser].y = removed_coordinate;
        if o.attacker_won {
            self.city_after_defender_loss(rules, &att, &def);
        }
        if both_dead && self.units[attacker_idx].id == att.id {
            self.count_casualty(&att);
            self.tell_scripts(crate::scripts::Hook::UnitKilled {
                loser: attacker_idx,
                winner: def_idx,
            });
            if self.units[attacker_idx].id == att.id {
                self.remove_land_unit(attacker_idx);
                (self.units[attacker_idx].x, self.units[attacker_idx].y) =
                    (-200_i16 as u16, -200_i16 as u16);
            }
        }
        Some(Battle {
            attacker: att,
            defender: def,
            attack: a,
            defense: d,
            outcome: o,
            killed,
            also_killed,
            kill_events,
        })
    }
}

use tot_kit::Rules;

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    /// The world of one line of `tools/ai_odds_check.py` or `tools/battle_modifiers_check.py`: its Rules,
    /// the world with unit 0 at (10, 10), the units' fields and the attacked tile.
    /// `[direction, terrain, river, fortress, options, difficulty, humans, iron, wall, cities, units]`.
    fn probe_battle(
        base: &crate::WorldState,
        f: [&str; 11],
    ) -> (Rules, crate::WorldState, Vec<Vec<i32>>, (u16, u16)) {
        let ints = |s: &str| -> Vec<i32> { s.split(',').map(|n| n.parse().unwrap()).collect() };
        let hex = |s: &str| u32::from_str_radix(s, 16).unwrap();
        let units: Vec<Vec<i32>> = f[10].split('+').map(ints).collect();
        // `type owner domain moves range attack defense hits fire role flags veteran dropped
        // damage spent orders place`.
        let mut rows = vec!["Idle,nil,0,1.,0,0a,1d,1h,1f,1,0,1,nil,0".to_string(); 24];
        for u in &units {
            rows[u[0] as usize] = format!(
                "Kind,nil,{},{}.,{},{}a,{}d,{}h,{}f,4,0,{},nil,{:015b}",
                u[2], u[3], u[4], u[5], u[6], u[7], u[8], u[9], u[10]
            );
        }
        let terrain: String = [2, 2, 2, 3, 4, 6, 2, 2, 3, 3, 2]
            .iter()
            .map(|d| format!("Ground,1,{d},1,1,0\n"))
            .collect();
        let rules =
            tot_kit::parse_rules(&format!("@UNITS\n{}\n@TERRAIN\n{terrain}", rows.join("\n")));
        let mut w = base.clone();
        w.map.stored_w = 10;
        w.map.stored_h = 20;
        let n = 200;
        w.map.terrain = vec![2; n];
        w.map.river = vec![false; n];
        (w.map.special, w.map.road) = (vec![false; n], vec![false; n]);
        w.map.rail = vec![false; n];
        w.map.improvements = vec![0; n];
        w.map.owner = vec![0xf; n];
        w.map.fertility = vec![0; n];
        w.map.site_bits = vec![0; n];
        w.game_flags = hex(f[4]) as u16;
        w.difficulty = f[5].parse().unwrap();
        w.human_mask = hex(f[6]) as u8;
        w.techs = [[0; 32]; 8];
        for civ in 0..8 {
            if hex(f[7]) >> civ & 1 != 0 {
                w.techs[civ][39 / 8] |= 1 << (39 % 8);
            }
        }
        w.wonders = [-1; 28];
        w.wonders[6] = f[8].parse().unwrap();
        let template = base.cities[0].clone();
        w.cities = vec![template.clone(); 16];
        w.cities.iter_mut().for_each(|c| c.city_id = 0);
        for c in f[9].split('+').filter(|c| *c != "-") {
            let (head, built) = c.rsplit_once(',').unwrap();
            let v = ints(head);
            let city = &mut w.cities[v[0] as usize];
            (city.x, city.y, city.owner) = (v[1] as u16, v[2] as u16, v[3] as u16);
            (city.map_id, city.city_id, city.buildings) = (0, 1, [0; 5]);
            city.size = 3;
            for b in built.split('/').filter(|b| *b != "-") {
                let b: usize = b.parse().unwrap();
                city.buildings[b / 8] |= 1 << (b % 8);
            }
        }
        let (dx, dy) = crate::movement::NEIGHBOURS[f[0].parse::<usize>().unwrap()];
        let to = ((10 + dx) as u16, (10 + dy) as u16);
        let tile = w.map.stored_index(to.0, to.1).unwrap();
        w.map.terrain[tile] = f[1].parse().unwrap();
        w.map.river[tile] = f[2] == "1";
        w.map.improvements[tile] = if f[3] == "1" { 0x40 } else { 0 };
        let proto = base.units[0].clone();
        w.units = units
            .iter()
            .enumerate()
            .map(|(i, u)| {
                let mut unit = proto.clone();
                unit.id = i as u32 + 1;
                (unit.type_id, unit.owner) = (u[0] as u8, u[1] as u8);
                (unit.x, unit.y) = if i == 0 { (10, 10) } else { to };
                (unit.veteran, unit.paradropped) = (u[11] != 0, u[12] != 0);
                (unit.damage, unit.orders) = (u[13] as u8, u[15] as u8);
                unit.stack_pos = u[16] as u16;
                unit
            })
            .collect();
        (rules, w, units, to)
    }

    #[test]
    fn native_battle_city_loss() {
        let text = include_str!("../../../docs/evidence/battle-city-loss-vectors.txt");
        for line in text.lines().filter(|line| !line.starts_with('#')) {
            replay_city_loss(line, None);
        }
    }

    /// One battle of `tools/battle_city_loss_check.py`, with ToTPP's `CityPopulationLossAttack` if a value is given
    /// (`tools/totpp_battle_check.py`).
    pub(crate) fn replay_city_loss(line: &str, row: Option<i64>) {
        let base = crate::boot(&crate::tests_support::synthetic_save(), 1);
        let expiry = tot_kit::parse_rules("@CIVILIZE\nAdvance,0,0,nil,nil,0,0 ; CoL\n@ENDWONDER\nnil\nnil\nnil\nnil\nnil\nnil\nCoL\n");
        let (inputs, expected) = line.split_once(" -> ").unwrap();
        let [direction, ocean, difficulty, humans, wall, expired, size, seed, cities, units] =
            inputs
                .split_whitespace()
                .collect::<Vec<_>>()
                .try_into()
                .unwrap();
        let (mut rules, mut world, _, target) = probe_battle(
            &base,
            [
                direction, "2", "0", "0", "10", difficulty, humans, "0", wall, cities, units,
            ],
        );
        if expired == "1" {
            rules.sections.extend(
                expiry
                    .sections
                    .iter()
                    .map(|(name, section)| (name.clone(), section.clone())),
            );
            world.techs[3][0] = 1;
        }
        if let Some(row) = row {
            crate::totpp::tests::add(&mut rules, &format!("CityPopulationLossAttack, {row}"));
            world.corrections |= crate::totpp::SCENARIO_RULES;
        }
        world.combat_rng = CrtRand::new(seed.parse().unwrap());
        for i in 0..world.units.len() {
            let u = &world.units[i];
            world.units[i].moves_left =
                world.movement_allowance(&rules, usize::from(u.type_id), u.owner, u.damage);
        }
        let origin = world.map.stored_index(10, 10).unwrap();
        if ocean == "1" {
            world.map.terrain[origin] = crate::movement::OCEAN_TERRAIN;
        }
        let tile = world.map.stored_index(target.0, target.1).unwrap();
        world.map.improvements[tile] = 1;
        world.city_counts = [0; 8];
        for city in world.cities.iter().filter(|city| city.city_id != 0) {
            world.city_counts[usize::from(city.owner)] += 1;
        }
        if size != "0" {
            let city = &mut world.cities[1];
            city.size = size.parse().unwrap();
            city.flags = 0;
            city.known_to = 1 << 2;
            city.known_sizes[1] = 7;
            world.map.improvements[tile] |= 2;
        }
        let battle = world.attack(&rules, 0, target.0, target.1).unwrap();
        let city = world.cities.get(1).filter(|city| city.city_id != 0);
        let got = format!(
            "{} {} {} {} {} {} {} {} {} {}",
            u8::from(battle.outcome.attacker_won),
            u8::from(city.is_some()),
            city.map_or(0, |city| city.size),
            city.map_or(0, |city| city.flags),
            city.map_or(0, |city| city.known_to),
            city.map_or(0, |city| city.known_sizes[1]),
            world.city_counts[2],
            world.map.improvements[tile] & 3,
            world.combat_rng.state(),
            world.combat_rng.draws(),
        );
        assert_eq!(got, expected, "{inputs}");
    }

    /// The replay of `docs/evidence/battle-modifiers-vectors.txt` (`tools/battle_modifiers_check.py`): real
    /// battles, from both strengths through every draw to the loser.
    #[test]
    fn native_battle_modifier_vectors() {
        let mut wrong = std::collections::BTreeMap::<String, (usize, String)>::new();
        let (mut contexts, mut surprises) = (0, 0);
        let text = include_str!("../../../docs/evidence/battle-modifiers-vectors.txt");
        for line in text.lines().filter(|l| !l.starts_with('#')) {
            match replay_modifiers(line, None, 0, "10") {
                Ok(surprise) => surprises += usize::from(surprise),
                Err(got) => {
                    let entry = wrong
                        .entry(line.split(' ').next().unwrap().into())
                        .or_default();
                    entry.0 += 1;
                    entry.1 = got;
                }
            }
            contexts += 1;
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
        assert_eq!((contexts, surprises), (3680, 160));
    }

    /// Under Simplified Combat one round decides, and nobody goes in wounded (`tools/simple_combat_check.py`).
    #[test]
    fn native_battles_of_simplified_combat() {
        let text = include_str!("../../../docs/evidence/simple-combat-vectors.txt");
        let mut battles = 0;
        for line in text.lines().filter(|l| !l.starts_with('#')) {
            if let Err(got) = replay_modifiers(line, None, 0, "0") {
                panic!("{got}");
            }
            battles += 1;
        }
        assert_eq!(battles, 550);
    }

    /// One battle of `tools/battle_modifiers_check.py`, with rows of ToTPP's if any are given
    /// (`tools/totpp_battle_check.py`): whether it was a surprise, or what came out otherwise.
    pub(crate) fn replay_modifiers(
        line: &str,
        rows: Option<&str>,
        more: u64,
        options: &str,
    ) -> Result<bool, String> {
        let base = crate::boot(&crate::tests_support::synthetic_save(), 1);
        let hex = |s: &str| u32::from_str_radix(s, 16).unwrap();
        let (case, outcome) = line.split_once(" -> ").unwrap();
        let f: Vec<&str> = case.split_whitespace().collect();
        let place = [
            f[1], f[2], f[3], f[4], options, f[5], f[6], f[7], f[8], f[12], f[13],
        ];
        let (mut rules, mut w, units, to) = probe_battle(&base, place);
        if let Some(rows) = rows {
            crate::totpp::tests::add(&mut rules, rows);
            w.corrections |= crate::totpp::SCENARIO_RULES;
        }
        w.corrections |= more;
        let (a, d) = (units[0][1] as u8, units[1][1] as u8);
        w.diplomacy = [[0; 8]; 8];
        let words = f[9].split_once(',').unwrap();
        w.diplomacy[usize::from(a)][usize::from(d)] = hex(words.0);
        w.diplomacy[usize::from(d)][usize::from(a)] = hex(words.1);
        for i in 0..units.len() {
            let u = w.units[i].clone();
            w.units[i].moves_left =
                w.movement_allowance(&rules, usize::from(u.type_id), u.owner, u.damage)
                    - units[i][14] as u32;
        }
        w.combat_rng = CrtRand::new(f[11].parse().unwrap());
        let surprise = w.surprise_attack(a, d);
        let government: u8 = f[10].parse().unwrap();
        w.governments[usize::from(a)] = government;
        w.ai_state.reputation = [0; 8];
        // The fall itself (`0x528781`) begins with one draw more.
        if surprise && w.breach_costs_government(&rules, a, d) {
            w.combat_rng.rand();
        }
        let defender = w.select_defender(&rules, &w.units[0], to.0, to.1).unwrap();
        let s = w.strengths(&rules, &w.units[0], &w.units[defender], to, Some(surprise));
        let stack = w.stack_dies(to.0, to.1);
        let b = w.fight(&rules, 0, to.0, to.1, surprise).unwrap();
        let loser = if b.outcome.attacker_won { defender } else { 0 };
        let unit = |i: usize| {
            let u = if i == loser { &b.killed } else { &w.units[i] };
            format!("{},{}", u.damage, u8::from(u.veteran))
        };
        let want: Vec<&str> = outcome.split_whitespace().collect();
        let got = [
            b.attack.to_string(),
            b.defense.to_string(),
            s.fire.0.to_string(),
            s.fire.1.to_string(),
            u8::from(s.second_roll).to_string(),
            want[5].to_string(), // the improvement the original's message names
            defender.to_string(),
            loser.to_string(),
            if loser == 0 || stack {
                "stack"
            } else {
                "alone"
            }
            .to_string(),
            b.outcome.rounds.to_string(),
            want[10].to_string(), // rounds won and turned: the damage below says the same
            want[11].to_string(),
            w.combat_rng.draws().to_string(),
            w.combat_rng.state().to_string(),
            unit(0),
            unit(defender),
        ];
        if got[..] != want[..] {
            return Err(format!("{line}\n   got {}", got.join(" ")));
        }
        Ok(surprise)
    }

    /// The replay of `docs/evidence/ai-odds-vectors.txt` (`tools/ai_odds_check.py`): the odds, the
    /// defender and the submarine's note of every native context, and nothing changed by asking.
    #[test]
    fn native_attack_odds_vectors() {
        let base = crate::boot(&crate::tests_support::synthetic_save(), 1);
        let (mut contexts, mut notes) = (0, 0);
        for line in include_str!("../../../docs/evidence/ai-odds-vectors.txt")
            .lines()
            .filter(|l| !l.starts_with('#'))
        {
            let (case, outcome) = line.split_once(" -> ").unwrap();
            let f: Vec<&str> = case.split_whitespace().collect();
            let (rules, w, units, to) = probe_battle(&base, f[1..12].try_into().unwrap());
            let before = w.checksum();
            let got = w.attack_odds(&rules, 0, to).unwrap();
            let want: Vec<&str> = outcome.split_whitespace().collect();
            assert_eq!(got.value.to_string(), want[0], "odds: {line}");
            let defender = got.defender.map_or(-1, |d| d as i32);
            assert_eq!(defender.to_string(), want[1], "defender: {line}");
            let owner = units.get(1).map_or(0, |u| u[1]);
            let note = if got.submarine_note {
                format!(
                    "4792e5:{owner}:18:{}:{}:3+479afc:{owner}:{}:{}:0:18:2",
                    to.0, to.1, to.0, to.1
                )
            } else {
                "-".into()
            };
            assert_eq!(note, want[2], "notes: {line}");
            assert_eq!(w.checksum(), before, "asking changes nothing: {line}");
            contexts += 1;
            notes += usize::from(got.submarine_note);
        }
        assert_eq!((contexts, notes), (2000, 166));
    }

    /// The CRT recurrence as the binary builds it (lea/shl chain at
    /// 0x5b11d6..0x5b11f0) — restated independently of `wrapping_mul`.
    #[test]
    fn crt_multiplier_matches_the_lea_chain() {
        let x: u32 = 0x3a69_6ba7;
        let e = x.wrapping_mul(5).wrapping_mul(5).wrapping_add(x); // 26x
        let e = x.wrapping_add(e.wrapping_mul(8)); // 209x
        let e = (e << 8).wrapping_sub(x); // 53503x
        let e = x.wrapping_add(e.wrapping_mul(4)).wrapping_add(0x269ec3);
        let mut r = CrtRand::new(x);
        r.rand();
        assert_eq!(r.state(), e);
    }

    #[test]
    fn attack_strength_matches_decode() {
        // WRE Legion 4a, veteran: 32 + 16.
        assert_eq!(attack_strength(4, ATTR_VETERAN), 48);
        assert_eq!(attack_strength(2, 0), 16);
    }

    #[test]
    fn original_land_defense_modifiers() {
        for line in include_str!("../../../docs/evidence/combat-land-vectors.txt")
            .lines()
            .filter(|l| !l.starts_with('#'))
        {
            let v: Vec<i32> = line
                .split_whitespace()
                .map(|x| x.parse().unwrap())
                .collect();
            let context = LandDefenseContext {
                attacker_domain: v[1] as u8,
                attacker_allowance: 3 * v[2] as u32,
                part: 3,
                attacker_max_hp: v[3],
                defender_flags: v[4] as u32,
                barbarian_type: (v[5] != 0).then_some(v[6] as u8),
                humans_know_iron_working: v[7] != 0,
            };
            assert_eq!(
                barbarian_archers(pikemen_bonus(v[0], &context), &context),
                v[8],
                "{line}"
            );
            if v[0] == 24 && v[1] == 0 && v[2] == 2 && v[3] == 10 && v[4] == 1024 {
                let mut text = String::from(
                    "@UNITS\nAttacker,nil,0,2.,0,2a,1d,1h,1f,1,0,0,nil,000000000000000\n",
                );
                for _ in 1..6 {
                    text.push_str("Defender,nil,0,1.,0,1a,3d,1h,1f,1,0,1,nil,000010000000000\n");
                }
                text.push_str("@TERRAIN\nDesert,1,2,0,1,0\nPlains,1,2,1,1,0\n");
                let rules = tot_kit::parse_rules(&text);
                let mut w = crate::boot(&crate::tests_support::synthetic_save(), 1);
                w.cities.clear();
                w.wonders = [-1; 28];
                w.techs = [[0; 32]; 8];
                w.human_mask = 2;
                if v[7] != 0 {
                    w.techs[1][39 / 8] |= 1 << (39 % 8);
                }
                let unit = w.units[0].clone();
                w.units = vec![unit.clone(), unit].into();
                for (i, u) in w.units.iter_mut().enumerate() {
                    u.id = i as u32 + 1;
                    u.x = 2 * i as u16;
                    u.y = 0;
                    u.type_id = if i == 0 { 0 } else { v[6] as u8 };
                    u.owner = if i == 0 {
                        1
                    } else if v[5] != 0 {
                        0
                    } else {
                        2
                    };
                    u.orders = 255;
                    u.veteran = false;
                    u.damage = 0;
                    u.moves_left = 6;
                    let tile = w.map.stored_index(u.x, u.y).unwrap();
                    w.map.terrain[tile] = 1;
                    w.map.river[tile] = false;
                }
                assert_eq!(
                    w.attack(&rules, 0, 2, 0).unwrap().defense,
                    v[8],
                    "world modifier {line}"
                );
            }
        }
    }

    #[test]
    fn original_full_defense_and_world_adapter_vectors() {
        for line in include_str!("../../../docs/evidence/combat-defense-vectors.txt")
            .lines()
            .filter(|l| !l.starts_with('#'))
        {
            let v: Vec<i32> = line
                .split_whitespace()
                .map(|x| x.parse().unwrap())
                .collect();
            let input = DefenseInput {
                defense: v[1] as u8,
                flags: v[11] as u32,
                domain: v[0] as u8,
                veteran: v[2] != 0,
                terrain_defense: v[3] as u8,
                river: v[4] != 0,
                fortified: v[5] != 0,
                fortress: v[6] != 0,
                in_city: v[7] != 0,
                city_walls_or_great_wall: v[8] != 0,
                attacker: (v[9] >= 0).then_some((v[9] as u8, v[10] as u32)),
            };
            assert_eq!(
                defense_strength(&input, &DefenseMultipliers::default()),
                v[12],
                "{line}"
            );
            let rules = tot_kit::parse_rules(&format!(
                "@UNITS\nAttacker,nil,{},1.,0,2a,1d,1h,1f,1,0,0,nil,{:015b}\nDefender,nil,{},1.,0,1a,{}d,1h,1f,1,0,1,nil,{:015b}\n@TERRAIN\nDesert,1,2,0,1,0\nPlains,1,{},1,1,0\n",
                v[9].max(0),v[10],v[0],v[1],v[11],v[3]));
            let mut w = crate::boot(&crate::tests_support::synthetic_save(), 1);
            w.wonders = [-1; 28];
            let mut city = w.cities[0].clone();
            w.cities.clear();
            if v[7] != 0 {
                city.x = 2;
                city.y = 0;
                city.city_id = 1;
                city.map_id = 0;
                city.owner = 2;
                city.buildings = [0; 5];
                if v[8] != 0 {
                    city.buildings[1] = 1;
                }
                w.cities.push(city);
            }
            let template = w.units[0].clone();
            w.units = vec![template.clone(), template].into();
            for (k, u) in w.units.iter_mut().enumerate() {
                u.id = k as u32 + 1;
                u.type_id = k as u8;
                u.owner = k as u8 + 1;
                u.x = 2 * k as u16;
                u.y = 0;
                u.veteran = k == 1 && v[2] != 0;
                u.orders = if k == 1 && v[5] != 0 { 2 } else { 255 };
            }
            let tile = w.map.stored_index(2, 0).unwrap();
            w.map.terrain[tile] = 1;
            w.map.river[tile] = v[4] != 0;
            w.map.improvements[tile] = if v[7] != 0 {
                2
            } else if v[6] != 0 {
                64
            } else {
                0
            };
            assert_eq!(
                w.defense_of(&rules, &w.units[1], (v[9] >= 0).then_some(&w.units[0])),
                v[12],
                "world adapter {line}"
            );
        }
    }

    /// Land units that lost their ship at sea: the head of the stack defends (`0x53fa43`; the staged visits of
    /// kind 9, `native_staged_visits`, have the original's battles). A ship among them defends instead.
    #[test]
    fn land_units_alone_at_sea_are_defended_by_the_head() {
        let rules = tot_kit::parse_rules(concat!(
            "@UNITS\nFoot,nil,0,1.,0,1a,1d,1h,1f,1,0,0,nil,000000000000000\n",
            "Ship,nil,2,1.,0,1a,1d,1h,1f,1,0,2,nil,000000000000000\n",
            "@TERRAIN\nDesert,1,2,0,1,0\n"
        ));
        let mut w = crate::boot(&crate::tests_support::synthetic_save(), 1);
        w.cities.clear();
        let template = w.units[0].clone();
        w.units = vec![template; 4].into();
        for (k, u) in w.units.iter_mut().enumerate() {
            (u.id, u.type_id, u.owner, u.x, u.y) = (k as u32 + 1, 0, 2, 2, 0);
            (u.orders, u.damage, u.veteran, u.stack_pos) = (255, 0, false, [0, 3, 1, 2][k]);
        }
        (w.units[0].owner, w.units[0].x, w.units[0].type_id) = (1, 4, 1);
        let tile = w.map.stored_index(2, 0).unwrap();
        w.map.terrain[tile] = crate::movement::OCEAN_TERRAIN;
        assert_eq!(w.select_defender(&rules, &w.units[0], 2, 0), Some(2));
        w.units[1].type_id = 1;
        assert_eq!(w.select_defender(&rules, &w.units[0], 2, 0), Some(1));
        // On land each of them defends: the last of the equals.
        w.map.terrain[tile] = 0;
        w.units[1].type_id = 0;
        assert_eq!(w.select_defender(&rules, &w.units[0], 2, 0), Some(1));
        assert_eq!(w.select_defender(&rules, &w.units[0], 6, 0), None);
    }

    /// The oracle setting: WRE (owns wonder 6, Hadrianus' Wall) attacks
    /// barbarians, full movement (FallRome move unit 15).
    fn vs_barbarian() -> AttackContext {
        AttackContext {
            moves_left: 15,
            move_unit: 15,
            attacker_barbarian: false,
            defender_barbarian: true,
            attacker_great_wall: true,
            defender_great_wall: false,
            surprise: false,
            defender_human: false,
            attacker_human: false,
            difficulty: 0,
            defender_city_count: 0,
            defender_city_has_palace: false,
            defender_in_city: false,
        }
    }
    /// B. Horsemen (def 3, veteran) on Grassland/Plains (2) + river, as
    /// on all three defended tiles (map: ROMFALL.scn).
    fn horsemen_input(fortified: bool) -> DefenseInput {
        DefenseInput {
            defense: 3,
            flags: 0,
            domain: DOMAIN_LAND,
            veteran: true,
            terrain_defense: 2,
            river: true,
            fortified,
            fortress: false,
            in_city: false,
            city_walls_or_great_wall: false,
            attacker: Some((DOMAIN_LAND, 0)),
        }
    }
    fn legion(damage: i32) -> Fighter {
        // WRE Legion 4a veteran → 48, ×2 Great Wall vs barbarians = 96
        // (read live from the combat frame's [ebp-0xb0] in battles 3–5).
        let (a, reroll) = attack_in_context(attack_strength(4, ATTR_VETERAN), &vs_barbarian());
        assert!(!reroll);
        Fighter {
            strength: a,
            hp: 10,
            firepower: 1,
            damage,
            wonder7: false,
        }
    }
    fn horsemen() -> Fighter {
        // D read live from [ebp-0x60]: 54.
        Fighter {
            strength: defense_strength(&horsemen_input(false), &DefenseMultipliers::default()),
            hp: 10,
            firepower: 1,
            damage: 0,
            wonder7: false,
        }
    }

    #[test]
    fn strengths_match_live_frames() {
        assert_eq!(legion(0).strength, 96);
        assert_eq!(horsemen().strength, 54);
        let m = DefenseMultipliers::default();
        // Battle 5: the defender's orders were set to fortified → 81 live.
        assert_eq!(defense_strength(&horsemen_input(true), &m), 81);
        // Battle 1: Roman Inf 2a, not veteran: 16 ×2 = 32.
        assert_eq!(
            attack_in_context(attack_strength(2, 0), &vs_barbarian()).0,
            32
        );
    }

    #[test]
    fn defense_multiplier_precedence() {
        let m = DefenseMultipliers::default();
        let mut d = horsemen_input(true);
        d.veteran = false; // base 3·4·3 = 36
        d.fortress = true; // fortress replaces fortified, does not stack
        assert_eq!(defense_strength(&d, &m), 72);
        d.in_city = true;
        d.city_walls_or_great_wall = true;
        assert_eq!(defense_strength(&d, &m), 108);
        d.attacker = Some((DOMAIN_LAND, FLAG_NEGATES_WALLS)); // negates walls (and fortress)
        assert_eq!(defense_strength(&d, &m), 54); // only fortified remains
        d.domain = DOMAIN_SEA; // non-land: no multiplier at all
        assert_eq!(defense_strength(&d, &m), 36);
    }

    #[test]
    fn partial_move_and_barbarian_attacker() {
        let mut c = vs_barbarian();
        c.moves_left = 5; // a third of a move
        assert_eq!(attack_in_context(48, &c).0, 32); // 48·5/15 = 16, ×2
        let c = AttackContext {
            attacker_barbarian: true,
            defender_barbarian: false,
            attacker_great_wall: false,
            defender_human: true,
            difficulty: 2,
            defender_in_city: true,
            defender_city_count: 5,
            ..vs_barbarian()
        };
        // 48·3/4 = 36; fewer than 8 cities → re-roll on.
        assert_eq!(attack_in_context(48, &c), (36, true));
        let c = AttackContext {
            defender_city_count: 1,
            ..c
        };
        assert_eq!(attack_in_context(48, &c).0, 0); // last city is immune
    }

    /// Oracle battle 3 (FallRome, Dec 429): veteran WRE Legion (damage 1)
    /// attacks B. Horsemen NE. CRT state before/after read from 0x5e2590;
    /// unit records before/after read from the live unit array. Two
    /// mid-battle rolls polled from the live stack frame — (54,13) and
    /// (73,45) — are rounds 6 and 13 here.
    #[test]
    fn oracle_battle_3_is_bit_exact() {
        let mut r = CrtRand::new(0xa925_748c);
        let o = resolve(&mut r, legion(1), horsemen(), false);
        assert_eq!((o.attacker_damage, o.defender_damage), (4, 10));
        assert!(o.attacker_won);
        assert_eq!(o.rounds, 13);
        assert_eq!(r.draws(), 27);
        assert_eq!(r.state(), 0xb876_62c9);
    }

    /// Oracle battle 2: same pair, undamaged Legion.
    #[test]
    fn oracle_battle_2_is_bit_exact() {
        let mut r = CrtRand::new(0x3a69_6ba7);
        let o = resolve(&mut r, legion(0), horsemen(), false);
        assert_eq!((o.attacker_damage, o.defender_damage), (1, 10));
        assert_eq!(o.rounds, 11);
        assert_eq!(r.draws(), 23);
        assert_eq!(r.state(), 0xa925_748c);
    }

    /// Oracle battle 1: non-veteran WRE Roman Inf (2a → 16 ×2 = 32) loses
    /// to B. Horsemen, which ends with damage 5. The pre-battle state was
    /// not captured; it is the unique state 31 draws before battle 2's
    /// start that reproduces the outcome (searched over 400 back-steps).
    #[test]
    fn oracle_battle_1_back_solved() {
        let inv = 0xb9b3_3155u32; // 214013⁻¹ mod 2³²
        assert_eq!(214013u32.wrapping_mul(inv), 1);
        let mut x = 0x3a69_6ba7u32;
        for _ in 0..31 {
            x = x.wrapping_sub(2531011).wrapping_mul(inv);
        }
        let mut r = CrtRand::new(x);
        let att = Fighter {
            strength: 32,
            hp: 10,
            firepower: 1,
            damage: 0,
            wonder7: false,
        };
        let o = resolve(&mut r, att, horsemen(), false);
        assert_eq!((o.attacker_damage, o.defender_damage), (10, 5));
        assert!(!o.attacker_won);
        assert_eq!(o.rounds, 15);
        assert_eq!(r.state(), 0x3a69_6ba7);
    }

    /// Oracle battle 4 — the predictive one: the CRT slot was SEEDED to
    /// 0x12345678 by us (`rngslot.py set 0x12345678 --crt`), then the
    /// Legion (damage 4) attacked a different Horsemen (N, tile (21,29)).
    /// The original's result and end state equal this prediction; polled
    /// live rolls (22,27) and (67,21) are rounds 3 and 7.
    #[test]
    fn oracle_battle_4_chosen_seed_prediction() {
        let mut r = CrtRand::new(0x1234_5678);
        let o = resolve(&mut r, legion(4), horsemen(), false);
        assert_eq!((o.attacker_damage, o.defender_damage), (6, 10));
        assert_eq!(o.rounds, 12);
        assert_eq!(r.draws(), 25);
        assert_eq!(r.state(), 0x65e8_1e53);
    }

    /// A scenario's placeholder has no hit points. It can still be asked to defend, and is beaten.
    #[test]
    fn a_type_without_hit_points_can_be_attacked() {
        let rules = tot_kit::parse_rules(
            "@COSMIC\n3\n\n@UNITS\n\
             Nobody,nil,0,1.,0,0a,0d,0h,0f,1,0,1,nil,000000000000000\n\
             Legion,nil,0,1.,0,4a,2d,1h,1f,4,0,0,nil,000000000000000\n",
        );
        let mut w = crate::boot(&crate::tests_support::synthetic_save(), 1);
        w.game_flags |= GAME_FLAG_PERSISTENT_DAMAGE;
        for u in &mut w.units[2..] {
            u.id = 0;
        }
        let (x, y) = (w.units[0].x, w.units[0].y);
        (w.units[0].type_id, w.units[0].owner) = (0, 2);
        (w.units[1].type_id, w.units[1].owner, w.units[1].x) = (1, 1, x + 2);
        let attacker = w.units[1].clone();
        assert_eq!(w.select_defender(&rules, &attacker, x, y), Some(0));
        assert_eq!(crate::WorldState::hp_max(&rules, &w.units[0]), 1);
        assert_eq!(crate::WorldState::hp_max(&rules, &attacker), 10);
    }

    /// Oracle battle 5: the CRT seeded to 0x0badf00d by us, the defending
    /// Horsemen's orders set to fortified (D 81 read live), the Legion at
    /// damage 6 attacks N and dies; the defender ends at damage 2. Polled
    /// live roll (32,50) is round 6.
    #[test]
    fn oracle_battle_5_fortified_defender() {
        let mut r = CrtRand::new(0x0bad_f00d);
        let def = Fighter {
            strength: defense_strength(&horsemen_input(true), &DefenseMultipliers::default()),
            ..horsemen()
        };
        let o = resolve(&mut r, legion(6), def, false);
        assert_eq!((o.attacker_damage, o.defender_damage), (10, 2));
        assert!(!o.attacker_won);
        assert_eq!(o.rounds, 6);
        assert_eq!(r.draws(), 13);
        assert_eq!(r.state(), 0x8847_66e8);
    }

    /// Oracle battle 6 — promotion, predicted: a veteran WRE Roman Inf
    /// (A 24; no Great Wall bonus, the defender is the Anglo-Saxons, not
    /// barbarians) attacks E into B. Horsemen whose veteran bit we cleared
    /// (Grassland, no river: D 24). Seed 0x1008 was chosen so the defender
    /// wins AND passes the promotion roll; the original set its attr
    /// 0 → 0x2000 and ended at exactly this CRT state.
    #[test]
    fn oracle_battle_6_defender_promoted() {
        let a = attack_in_context(
            attack_strength(2, ATTR_VETERAN),
            &AttackContext {
                defender_barbarian: false,
                ..vs_barbarian()
            },
        )
        .0;
        let d = defense_strength(
            &DefenseInput {
                veteran: false,
                river: false,
                ..horsemen_input(false)
            },
            &DefenseMultipliers::default(),
        );
        assert_eq!((a, d), (24, 24)); // read live from the frame
        let mut r = CrtRand::new(0x1008);
        let o = resolve(
            &mut r,
            Fighter {
                strength: a,
                ..horsemen()
            },
            Fighter {
                strength: d,
                ..horsemen()
            },
            false,
        );
        assert_eq!((o.attacker_damage, o.defender_damage), (10, 8));
        assert!(!o.attacker_won);
        assert!(o.winner_promoted);
        assert_eq!(o.rounds, 18);
        assert_eq!(r.draws(), 37);
        assert_eq!(r.state(), 0x1872_bf7f);
    }

    #[test]
    fn strength_one_rolls_nothing() {
        let mut r = CrtRand::new(7);
        let att = Fighter {
            strength: 1,
            hp: 10,
            firepower: 1,
            damage: 9,
            wonder7: false,
        };
        let def = Fighter {
            strength: 1,
            hp: 10,
            firepower: 1,
            damage: 0,
            wonder7: false,
        };
        let o = resolve(&mut r, att, def, false);
        // 0 > 0 is false: the defender wins the only round; only the
        // trailing draw is consumed.
        assert_eq!(o.attacker_damage, 10);
        assert_eq!(r.draws(), 1);
    }
}
