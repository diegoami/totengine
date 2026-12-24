//! Movement kernel (T1-3): terrain costs, roads/railroads, domains, zone
//! of control.
//!
//! Movement is tracked in **thirds of a movement point** (`moves_left`):
//! a unit with rate 1 starts each turn with 3. Terrain cost `c` costs
//! `3*c` thirds; a road tile costs `1` third (three road tiles per point,
//! `@COSMIC` road multiplier 3); railroad costs 0; and a unit with any
//! movement left can always enter one tile (classic "always move at least
//! once" rule). Zone of control follows classic Civ2: moving from a tile
//! adjacent to an enemy into another such tile consumes all remaining
//! movement.
//!
//! Rules source: the *scenario's* Rules.txt (never the global one —
//! scenarios override @UNITS/@TERRAIN; issue #30). Column identifications
//! are evidence-backed in `tot_kit::rules` (`unit_move` field 3,
//! `terrain_move_cost` field 1, `road_multiplier` @COSMIC).

use tot_kit::Rules;

use crate::WorldState;

pub(crate) struct MovementRoute {
    pub road: bool,
    pub rail: bool,
}

/// Outcome of a single [`WorldState::move_unit`] attempt.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct MoveOutcome {
    pub moved: bool,
    /// Cost charged, in thirds of a movement point. A checked native
    /// step can spend more than the unit's remaining allowance.
    pub cost_thirds: u32,
    /// Movement was terminated by zone of control.
    pub zoc_ended: bool,
    /// The partial-move roll failed: the unit stayed and has no movement
    /// left (`cost_thirds` is what it lost).
    pub exhausted: bool,
    /// The destination held another civ's units: the move became an
    /// attack (T1-6, [`WorldState::attack`]); the unit did not move.
    pub battle: Option<crate::combat::Battle>,
    /// The unit entered a goody hut ([`crate::MapState::hut_at`]). The hut
    /// is gone: the tile is now owned.
    pub hut: bool,
    /// What the hut gave ([`WorldState::enter_hut`]; partly decoded, #79).
    pub hut_outcome: Option<crate::huts::HutOutcome>,
    /// A Trireme lost at sea after this step or attack, with its cargo
    /// (the ship first; [`crate::losses`]). Empty when nothing sank.
    pub lost_at_sea: Vec<crate::Unit>,
    /// An air unit's fuel check after this step or attack (#564,
    /// [`crate::air`]); `None` for other units, or when nothing happened.
    pub landing: Option<crate::air::Landing>,
    /// A missile's strike on a foreign city (`0x54e6e8`,
    /// [`WorldState::missile_strike`]); the missile is gone either way.
    pub strike: Option<crate::nuclear::Blast>,
}

/// Ocean terrain id in every Rules.txt observed (id 10 — the #44 lesson:
/// an off-by-one parser shifts this; `Rules::terrain_semantic_ok` guards).
pub const OCEAN_TERRAIN: u8 = 10;

/// Neighbouring tiles on the logical diamond grid (x + y is even for every
/// tile): the 8 offsets (±1, ±1), (±2, 0), (0, ±2). Oracle battles used
/// three of them: NE (21,31)→(22,30), N (21,31)→(21,29), E (24,34)→(26,34).
/// This is the plain grid test; on a world that wraps east-west use
/// [`WorldState::adjacent`], which also joins the seam.
pub fn is_adjacent(a: (u16, u16), b: (u16, u16)) -> bool {
    let dx = (a.0 as i32 - b.0 as i32).abs();
    let dy = (a.1 as i32 - b.1 as i32).abs();
    matches!((dx, dy), (1, 1) | (2, 0) | (0, 2))
}

/// Original 0x568da2 inputs, normalized to the engine's three thirds per point.
#[derive(Debug, Clone, Copy)]
pub struct MovementInput {
    pub moves: u32,
    pub domain: u8,
    pub flags: u32,
    pub max_hp: i32,
    pub damage: u8,
    pub persistent_damage: bool,
    pub nuclear_power: bool,
    pub lighthouse: bool,
    pub magellan: bool,
}

pub fn movement_allowance(c: &MovementInput) -> u32 {
    if c.moves == 0 {
        return 0;
    }
    let mut value = c.moves.saturating_mul(3);
    if c.domain == 2 {
        value += 3 * u32::from(c.nuclear_power) + 6 * u32::from(c.magellan);
        if c.lighthouse && c.flags & 32 == 0 {
            value += 3;
        }
    }
    if c.damage != 0 && c.persistent_damage && c.domain != 1 {
        let hp = c.max_hp.max(1);
        value =
            (i64::from(value) * i64::from((hp - c.damage as i32).max(0)) / i64::from(hp)) as u32;
        if !value.is_multiple_of(3) {
            value += 3 - value % 3;
        }
        value = value.max(if c.domain == 2 { 6 } else { 3 });
    }
    value
}

/// Game-flags word bit `0x8000` (`0x607638`): the world does not wrap.
pub const GAME_FLAG_FLAT: u16 = 0x8000;

pub(crate) const NEIGHBOURS: [(i32, i32); 8] = [
    (1, -1),
    (2, 0),
    (1, 1),
    (0, 2),
    (-1, 1),
    (-2, 0),
    (-1, -1),
    (0, -2),
];

impl WorldState {
    /// Whether the world wraps east-west (the game-flags flat bit is clear).
    pub fn wraps(&self) -> bool {
        self.game_flags & GAME_FLAG_FLAT == 0
    }

    /// The original's x correction `0x566ae2`: on a wrapping world one step
    /// past either edge comes back by the logical width; a flat world leaves
    /// `x` alone (callers then reject it as off the map).
    pub fn wrap_x(&self, x: i32) -> i32 {
        let w2 = 2 * self.map.stored_w as i32;
        if !self.wraps() {
            x
        } else if x < 0 {
            x + w2
        } else if x >= w2 {
            x - w2
        } else {
            x
        }
    }

    /// The tile `(dx, dy)` away from `(x, y)`, through the seam on a wrapping
    /// world, or `None` off the map.
    pub fn offset_tile(&self, x: u16, y: u16, dx: i32, dy: i32) -> Option<(u16, u16)> {
        let nx = self.wrap_x(i32::from(x) + dx);
        let ny = i32::from(y) + dy;
        let (nx, ny) = (u16::try_from(nx).ok()?, u16::try_from(ny).ok()?);
        self.map.stored_index(nx, ny).map(|_| (nx, ny))
    }

    /// Whether `b` is one of `a`'s eight neighbours, across the seam on a
    /// wrapping world (#565).
    pub fn adjacent(&self, a: (u16, u16), b: (u16, u16)) -> bool {
        NEIGHBOURS
            .iter()
            .any(|&(dx, dy)| self.offset_tile(a.0, a.1, dx, dy) == Some(b))
    }

    pub fn movement_allowance(&self, rules: &Rules, type_id: usize, owner: u8, damage: u8) -> u32 {
        let domain = rules.unit_domain(type_id).unwrap_or(0);
        movement_allowance(&MovementInput {
            moves: rules.unit_move(type_id).unwrap_or(0),
            domain,
            flags: rules.unit_flags(type_id).unwrap_or(0),
            max_hp: rules.unit_hits(type_id).unwrap_or(1) as i32 * 10,
            damage,
            persistent_damage: self.game_flags & crate::combat::GAME_FLAG_PERSISTENT_DAMAGE != 0,
            nuclear_power: domain == 2
                && owner > 0
                && self
                    .techs
                    .get(owner as usize)
                    .is_some_and(|bits| bits[59 / 8] & (1 << (59 % 8)) != 0),
            lighthouse: domain == 2 && self.has_active_wonder(rules, owner, 3),
            magellan: domain == 2 && self.has_active_wonder(rules, owner, 12),
        })
    }

    /// Reset movement using original naval bonuses and damage rounding.
    /// Unknown unit types get 0 (they cannot move until the rules table
    /// is fixed — loud in tests via the boot summary).
    pub fn start_turn(&mut self, rules: &Rules) {
        let allowances: Vec<_> = self
            .units
            .iter()
            .map(|u| self.movement_allowance(rules, u.type_id as usize, u.owner, u.damage))
            .collect();
        for (u, moves) in self.units.iter_mut().zip(allowances) {
            u.moves_left = moves;
        }
    }

    /// One ordinary step of `unit_idx` to logical tile (x, y): what every move
    /// order, Go To, landfall and occupation runs. A land unit that has spent
    /// movement and has less left than the step costs takes the original's
    /// partial-move roll (`0x54eb47`), a person's unit as a computer civ's.
    pub fn step_unit(&mut self, rules: &Rules, unit_idx: usize, x: u16, y: u16) -> MoveOutcome {
        self.move_unit_with_routes(rules, unit_idx, x, y, None, true)
    }

    /// The staged scenario code's step, without the partial-move roll.
    /// Move `unit_idx` to logical tile (x, y). Returns what happened; the
    /// unit stays put when the move is illegal (domain, impassable
    /// destination, or no movement left).
    pub fn move_unit(&mut self, rules: &Rules, unit_idx: usize, x: u16, y: u16) -> MoveOutcome {
        self.move_unit_with_routes(rules, unit_idx, x, y, None, false)
    }

    /// Use a checked route connection when the caller supplies one. The
    /// original field-departure rule can spend movement without moving.
    pub(crate) fn move_unit_with_routes(
        &mut self,
        rules: &Rules,
        unit_idx: usize,
        x: u16,
        y: u16,
        route: Option<MovementRoute>,
        partial_movement_roll: bool,
    ) -> MoveOutcome {
        let none = MoveOutcome {
            moved: false,
            cost_thirds: 0,
            zoc_ended: false,
            exhausted: false,
            battle: None,
            hut: false,
            hut_outcome: None,
            lost_at_sea: Vec::new(),
            landing: None,
            strike: None,
        };
        let Some(unit) = self.units.get(unit_idx) else {
            return none;
        };
        // one step per request: the destination must be a neighbour
        // (reviewer finding #62 — no teleporting moves or attacks)
        if unit.id == 0 || !self.adjacent((unit.x, unit.y), (x, y)) || unit.moves_left == 0 {
            return none;
        }
        let owner = unit.owner;
        // The move routine marks every attempt that reaches it, refused or
        // not (`0x54cbfe`); the owner's next turn-start upkeep reads and
        // clears the mark.
        self.units[unit_idx].moved = true;
        let unit = &self.units[unit_idx];
        if self
            .units
            .iter()
            .any(|u| u.id != 0 && (u.x, u.y) == (x, y) && u.owner != owner)
        {
            if self.attack_from_ship_refused(rules, unit_idx) {
                // `AMPHIB` (#563): refused, but the unit is woken.
                self.units[unit_idx].orders = crate::unit_orders::NONE;
                self.units[unit_idx].carrier = None;
                return none;
            }
            // A land unit does not attack onto the ocean (no message; seen
            // with ships and aircraft there, #564).
            if rules.unit_domain(usize::from(unit.type_id)).unwrap_or(0) == 0
                && self.map.terrain_at(x, y) == Some(OCEAN_TERRAIN)
            {
                return none;
            }
            if self.air_attack_refused(rules, unit_idx, x, y) {
                return none; // `FIGHTER` (#564)
            }
            let battle = self.attack(rules, unit_idx, x, y);
            let mut landing = None;
            let lost_at_sea = if battle.is_some() {
                // A surviving air attacker: its charge, a missile spent, and
                // the fuel check on its own tile (#564).
                if self.units[unit_idx].id != 0 && !self.after_air_attack(rules, unit_idx) {
                    landing = self.air_landing(rules, unit_idx, true);
                }
                self.trireme_check(rules, unit_idx)
            } else {
                Vec::new()
            };
            return MoveOutcome {
                battle,
                lost_at_sea,
                landing,
                ..none
            };
        }
        if self.missile_strike_applies(rules, unit_idx, x, y) {
            let strike = self.missile_strike(rules, unit_idx, x, y);
            return MoveOutcome {
                strike: Some(strike),
                ..none
            };
        }
        if self.occupy_refused(rules, unit_idx, x, y) {
            // `OCCUPY` (#564); the refusal exit wakes the unit (`0x550e90`).
            self.units[unit_idx].orders = crate::unit_orders::NONE;
            return none;
        }
        let domain = rules.unit_domain(unit.type_id as usize).unwrap_or(0);
        let Some(dest_terrain) = self.map.terrain_at(x, y) else {
            return none; // outside the decodable grid
        };
        let is_ocean = dest_terrain == OCEAN_TERRAIN;
        // Domain gating (#563, `0x54c69b`): a ship enters ocean or its own
        // city (landfall is [`WorldState::landfall`]); a land unit enters an
        // ocean tile only to board an own ship with room.
        let own_city = self
            .city_at(x, y)
            .is_some_and(|c| self.cities[c].owner == u16::from(owner));
        let boarding = domain == 0 && is_ocean;
        match domain {
            2 if !is_ocean && !own_city => return none,
            0 if is_ocean && self.cargo_room(rules, owner, x, y) <= 0 => return none,
            _ => {}
        }
        let Some(dest_idx) = self.map.stored_index(x, y) else {
            return none;
        };
        let base_cost = rules
            .terrain_move_cost(dest_terrain as usize)
            .unwrap_or(1)
            .max(1);
        let mut cost = base_cost * 3; // thirds
        let route = route.unwrap_or_else(|| MovementRoute {
            road: self.map.road[dest_idx],
            rail: self.map.rail[dest_idx],
        });
        if domain == 2 || domain == crate::air::DOMAIN_AIR {
            // A ship or an air unit always pays one movement point, a ship
            // in port too.
            cost = 3;
        } else if route.rail {
            cost = 0;
        } else if route.road {
            // road multiplier: M road tiles per movement point
            let mult = rules.road_multiplier().unwrap_or(3).max(1);
            cost = (3 / mult).max(1);
        }
        // ZOC: leaving an enemy-adjacent tile into another enemy-adjacent
        // tile consumes all remaining movement (classic Civ2).
        // Air units ignore zones of control (#564).
        let origin_zoc = self.is_zoc(rules, unit.owner, unit.x, unit.y);
        let dest_zoc = self.is_zoc(rules, unit.owner, x, y);
        let zoc_ended = origin_zoc && dest_zoc && domain != crate::air::DOMAIN_AIR;
        let remaining = unit.moves_left;
        // The partial-move roll is for land units only (`0x54eb47`).
        if partial_movement_roll && domain == 0 {
            let allowance =
                self.movement_allowance(rules, usize::from(unit.type_id), owner, unit.damage);
            if !zoc_ended
                && remaining < allowance
                && remaining < cost
                && self.combat_rng.rand() % cost >= remaining
            {
                self.units[unit_idx].moves_left = 0;
                return MoveOutcome {
                    cost_thirds: remaining,
                    exhausted: true,
                    ..none
                };
            }
        }
        let charge = if partial_movement_roll {
            cost
        } else {
            cost.min(remaining)
        };
        // Entering a tile puts the unit (with a ship, its cargo) at the head
        // of the stack there (#563).
        if domain == 2 {
            self.sail(rules, unit_idx, (x, y));
        } else {
            self.place_at_head(&[unit_idx], (x, y));
        }
        let unit = &mut self.units[unit_idx];
        let civ = unit.owner;
        unit.moves_left = if zoc_ended {
            0
        } else {
            unit.moves_left.saturating_sub(charge)
        };
        if boarding {
            self.board(rules, unit_idx, (x, y));
        }
        let hut = self.map.hut_at(x, y);
        self.map.owner[dest_idx] = civ & 0x0F;
        // Arrival observation's order writes: nearby sentries/goto units wake
        // (`unit_orders`). Visibility and contact stay with their own code.
        self.wake_orders_after_move(rules, unit_idx);
        let hut_outcome = hut.then(|| self.enter_hut(rules, unit_idx));
        let lost_at_sea = self.trireme_check(rules, unit_idx);
        let landing = self.air_landing(rules, unit_idx, false);
        MoveOutcome {
            moved: true,
            cost_thirds: charge,
            zoc_ended,
            exhausted: false,
            battle: None,
            hut,
            hut_outcome,
            lost_at_sea,
            landing,
            strike: None,
        }
    }

    /// True when (x, y) is adjacent ([`WorldState::adjacent`]) to any unit of
    /// another civilization. `owner` 0 (barbarians) is hostile to everyone;
    /// everyone is hostile to owner 0.
    pub(crate) fn is_zoc(&self, _rules: &Rules, owner: u8, x: u16, y: u16) -> bool {
        self.units
            .iter()
            .any(|u| u.id != 0 && u.owner != owner && self.adjacent((u.x, u.y), (x, y)))
    }
}

#[cfg(test)]
mod tests {
    /// #565: the native x correction 0x566ae2 joins the seam on a wrapping
    /// world and leaves a flat world's edges closed.
    #[test]
    fn adjacency_and_moves_cross_the_seam_only_on_wrapping_worlds() {
        let mut w = world_with_map();
        let w2 = 2 * w.map.stored_w as i32;
        assert_eq!((w.wrap_x(-1), w.wrap_x(w2), w.wrap_x(3)), (w2 - 1, 0, 3));
        assert!(w.wraps());
        let east = (w2 as u16 - 1, 1);
        assert!(w.adjacent((0, 0), east), "diagonal across the seam");
        assert!(w.adjacent((1, 1), (w2 as u16 - 1, 1)), "two columns across");
        assert!(
            !is_adjacent((0, 0), east),
            "the plain grid test stays closed"
        );
        // A knight walks east off the map onto column 0 of the same world.
        let rules = tot_kit::parse_rules(rules_text());
        w.start_turn(&rules);
        (w.units[0].x, w.units[0].y) = (w2 as u16 - 1, 1);
        w.units[2].id = 0; // no enemy ZOC in the way
        let out = w.move_unit(&rules, 0, 0, 2);
        assert!(out.moved, "{out:?}");
        assert_eq!((w.units[0].x, w.units[0].y), (0, 2));
        w.game_flags |= GAME_FLAG_FLAT;
        assert!(!w.wraps());
        assert!(!w.adjacent((0, 0), east));
        assert_eq!(w.offset_tile(0, 0, -1, 1), None);
        assert!(
            !w.move_unit(&rules, 0, w2 as u16 - 1, 1).moved,
            "a flat edge is closed"
        );
    }

    use super::*;
    use crate::rng::Lcg64;
    use crate::Unit;

    #[test]
    fn original_maximum_movement_and_world_adapter() {
        let advances: String = (0..100)
            .map(|n| format!("Advance{n},0,0,nil,nil,0,0 ; {}\n", tot_kit::ADVANCE_IDS[n]))
            .collect();
        let mut cases = 0;
        for line in include_str!("../../../docs/evidence/movement-allowance-vectors.txt")
            .lines()
            .filter(|l| !l.starts_with('#'))
        {
            let v: Vec<i32> = line
                .split_whitespace()
                .map(|x| x.parse().unwrap())
                .collect();
            let input = MovementInput {
                moves: v[0] as u32,
                domain: v[1] as u8,
                flags: v[2] as u32,
                max_hp: v[3],
                damage: v[4] as u8,
                persistent_damage: v[5] != 0,
                nuclear_power: v[6] != 0,
                lighthouse: v[7] != 0 && v[9] == 0,
                magellan: v[8] != 0,
            };
            assert_eq!(movement_allowance(&input), v[10] as u32, "pure {line}");
            let rules = tot_kit::parse_rules(&format!(
                "@UNITS\nTest,nil,{},{}.,0,1a,1d,{}h,1f,1,0,0,nil,{:015b}\n@CIVILIZE\n{}@ENDWONDER\nnil\nnil\nnil\nAFl\nnil\nnil\nnil\nnil\nnil\nnil\nnil\nnil\nnil\n",
                v[1], v[0], v[3]/10, v[2], advances));
            let mut w = crate::boot(&crate::tests_support::synthetic_save(), 1);
            w.techs = [[0; 13]; 8];
            w.wonders = [-1; 28];
            w.cities[0].city_id = 1;
            w.cities[0].owner = 1;
            if v[6] != 0 {
                w.techs[1][59 / 8] |= 1 << (59 % 8);
            }
            if v[7] != 0 {
                w.wonders[3] = 0;
            }
            if v[8] != 0 {
                w.wonders[12] = 0;
            }
            if v[9] != 0 {
                w.techs[7][0] |= 1;
            }
            w.game_flags = if v[5] != 0 { 16 } else { 0 };
            w.units.truncate(1);
            w.units[0].type_id = 0;
            w.units[0].owner = 1;
            w.units[0].damage = v[4] as u8;
            assert_eq!(
                w.movement_allowance(&rules, 0, 1, v[4] as u8),
                v[10] as u32,
                "world {line}"
            );
            w.start_turn(&rules);
            assert_eq!(w.units[0].moves_left, v[10] as u32, "turn {line}");
            cases += 1;
        }
        assert_eq!(cases, 1024);
    }

    #[test]
    fn dead_slots_cannot_move_or_exert_zone_of_control() {
        let rules = tot_kit::parse_rules(rules_text());
        let mut w = world_with_map();
        w.units.truncate(1);
        w.units[0].x = 0;
        w.units[0].y = 0;
        let mut corpse = w.units[0].clone();
        corpse.id = 0;
        corpse.owner = 2;
        corpse.x = 1;
        corpse.y = 1;
        w.units.push(corpse);
        let dest = w.map.stored_index(2, 0).unwrap();
        w.map.terrain[dest] = 1;
        w.start_turn(&rules);
        assert!(!w.move_unit(&rules, 1, 3, 1).moved);
        let out = w.move_unit(&rules, 0, 2, 0);
        assert!(out.moved && !out.zoc_ended);
        assert_eq!(w.units[0].moves_left, 3);
    }

    fn rules_text() -> &'static str {
        "@COSMIC\r\n3       ; Road movement multiplier\r\n\
         @TERRAIN\r\nDesert,  1, 2,  0,1,0,  no, 0, 0, 0,  no, 0, 0, 0,  no, no\r\n\
         Plains,  1, 2,  1,1,0,  yes, 1, 5, 1,  For, 0,15, 0,  Grs, no\r\n\
         Grassland,  1, 2,  2,1,0,  yes, 1, 5, 2,  For, 0,10, 0,  Hil, no\r\n\
         Forest,  2, 3,  1,2,0,  Pln, 0, 5, 5,  no,  0, 5, 0,  Grs, no\r\n\
         Hills,   2, 4,  1,0,0,  yes, 1,10, 0,  yes, 3,10, 1,  Pln, no\r\n\
         Mountains,3,6,  0,1,0,  no,  0, 0, 0,  yes, 1,10, 6,  Hil, no\r\n\
         Tundra,  1, 2,  1,0,0,  yes, 1,10, 1,  no,  0, 0, 0,  Drt, no\r\n\
         Glacier, 2, 2,  0,0,0,  no,  0, 0, 0,  yes, 1,15, 3,  Tun, no\r\n\
         Swamp,   2, 3,  1,0,0,  Grs, 0,15, 6,  For, 0,15, 0,  Pln, no\r\n\
         Jungle,  2, 3,  1,0,0,  Grs, 0,15, 6,  For, 0,15, 0,  Pln, no\r\n\
         Ocean,   1, 2,  1,0,2,  no,  0, 0, 0,  no,  0, 0, 0,  no, no\r\n\
         @UNITS\r\n\
         Settlers,     Exp, 0,  1.,0,  0a,1d,  2h,1f,  4,0,  5, nil, 000000000000000\r\n\
         Knights,      Ldr, 0,  2.,0,  4a,2d,  1h,1f,  4,0,  0, Chi, 000000000000000\r\n\
         Trireme,      Nav, 2,  3.,0,  1a,1d,  1h,1f,  4,2,  4, Map, 000000000100000\r\n"
    }

    fn world_with_map() -> WorldState {
        // 4x4 stored grid. Logical (x, y) maps to stored y*4 + x/2 (the
        // game's accessor, evidence §Map tile framing).
        //   tile (2,0) [stored 1]  = ocean
        //   stored row 2           = road strip (logical y=2)
        let surface = 16usize;
        let mut terrain = vec![1u8; surface];
        let mut road = vec![false; surface];
        terrain[1] = OCEAN_TERRAIN;
        for r in road.iter_mut().take(12).skip(8) {
            *r = true;
        }
        let improvements = road.iter().map(|&r| if r { 0x10 } else { 0 }).collect();
        WorldState {
            game_over: None,
            production_context: None,
            power_order: [0; 8],
            game_mode: 0,
            ai_state: tot_kit::SavedAiState::default(),
            calendar: Some(tot_kit::CalendarSettings::default()),
            free_research: [0; 8],
            city_counts: [0; 8],
            next_unit_id: 2,
            next_city_id: 1,
            turn: 1,
            year: -4000,
            difficulty: 4,
            rivals: 1,
            seed_word: 0x0200,
            game_flags: 0x10,
            human_mask: 0x02,
            wonders: [-1; 28],
            treasury: [0; 8],
            governments: [0; 8],
            science_rates: [0; 8],
            tax_rates: [0; 8],
            diplomacy: [[0; 8]; 8],
            research: [tot_kit::ResearchState::default(); 8],
            research_settings: tot_kit::ResearchSettings::default(),
            techs: [[0; 13]; 8],
            civs: vec![],
            units: vec![
                Unit {
                    type_id: 1, // Knights, move 2
                    owner: 1,
                    x: 5,
                    y: 1,
                    is_leader: false,
                    moves_left: 6,
                    veteran: false,
                    damage: 0,
                    orders: 0xff,
                    stack_pos: 0,
                    work: 0,
                    moved: false,
                    paradropped: false,
                    automated: false,
                    goto: None,
                    carrier: None,
                    home: 0xff,
                    id: 1,
                },
                Unit {
                    type_id: 2, // Trireme, sea on (2,0)=ocean
                    owner: 1,
                    x: 2,
                    y: 0,
                    is_leader: false,
                    moves_left: 9,
                    veteran: false,
                    damage: 0,
                    orders: 0xff,
                    stack_pos: 0,
                    work: 0,
                    moved: false,
                    paradropped: false,
                    automated: false,
                    goto: None,
                    carrier: None,
                    home: 0xff,
                    id: 1,
                },
                Unit {
                    type_id: 1,
                    owner: 2, // enemy knight for ZOC
                    x: 7,
                    y: 3,
                    is_leader: false,
                    moves_left: 6,
                    veteran: false,
                    damage: 0,
                    orders: 0xff,
                    stack_pos: 0,
                    work: 0,
                    moved: false,
                    paradropped: false,
                    automated: false,
                    goto: None,
                    carrier: None,
                    home: 0xff,
                    id: 1,
                },
            ],
            cities: vec![],
            map: crate::MapState {
                stored_w: 4,
                stored_h: 4,
                terrain,
                landmass: vec![1; surface],
                landmass_values: vec![100; 256],
                landmass_sizes: Vec::new(),
                site_bits: vec![0; surface],
                fertility: vec![0; surface],
                special: vec![false; surface],
                river: vec![false; surface],
                road,
                rail: vec![false; surface],
                improvements,
                visible: vec![0; surface],
                known_improvements: std::array::from_fn(|_| Vec::new()),
                owner: vec![0xF; surface],
                resource_seed: 0,
                huts_enabled: false,
            },
            rng: Lcg64::new(1),
            combat_rng: crate::combat::CrtRand::new(1),
            rng_seed: 1,
            turn_begun: 0,
        }
    }

    #[test]
    fn start_turn_sets_moves_from_rules() {
        let rules = tot_kit::parse_rules(rules_text());
        let mut w = world_with_map();
        w.start_turn(&rules);
        assert_eq!(w.units[0].moves_left, 6, "Knights move 2 ⇒ 6 thirds");
        assert_eq!(w.units[1].moves_left, 9, "Trireme move 3 ⇒ 9 thirds");
    }

    #[test]
    fn plains_cost_one_point_three_thirds() {
        let rules = tot_kit::parse_rules(rules_text());
        let mut w = world_with_map();
        w.start_turn(&rules);
        // (5,1) → (6,0) NE: plains, no road (road only on stored row 2)
        let out = w.move_unit(&rules, 0, 6, 0);
        assert!(out.moved);
        assert_eq!(out.cost_thirds, 3);
        assert_eq!(w.units[0].moves_left, 3);
    }

    #[test]
    fn road_costs_one_third() {
        let rules = tot_kit::parse_rules(rules_text());
        let mut w = world_with_map();
        w.start_turn(&rules);
        let out = w.move_unit(&rules, 0, 6, 2); // SE, stored row 2 road
        assert!(out.moved);
        assert_eq!(out.cost_thirds, 1);
    }

    #[test]
    fn terrain_cost_scales_and_min_charge() {
        let rules = tot_kit::parse_rules(rules_text());
        let mut w = world_with_map();
        // forest (cost 2 ⇒ 6 thirds) at (6,0); unit has 6 ⇒ lands with 0
        let idx = w.map.stored_index(6, 0).unwrap();
        w.map.terrain[idx] = 3; // Forest
        let out = w.move_unit(&rules, 0, 6, 0);
        assert!(out.moved);
        assert_eq!(out.cost_thirds, 6);
        assert_eq!(w.units[0].moves_left, 0);
    }

    #[test]
    fn entering_a_hut_takes_it() {
        let rules = tot_kit::parse_rules(rules_text());
        let mut w = world_with_map();
        w.start_turn(&rules);
        w.map.huts_enabled = true;
        // pick the first seed that puts a hut on (6,0), NE of the knight
        w.map.resource_seed = (0..u16::MAX)
            .find(|&s| crate::placement::hut_hash(s, 6, 0))
            .unwrap();
        assert!(w.map.hut_at(6, 0));
        let out = w.move_unit(&rules, 0, 6, 0);
        assert!(out.moved && out.hut);
        let i = w.map.stored_index(6, 0).unwrap();
        assert_eq!(w.map.owner[i], 1, "entering makes the tile the civ's");
        assert!(!w.map.hut_at(6, 0), "an owned tile holds no hut");
        // back and forth: the hut does not come back
        w.units[0].moves_left = 6;
        assert!(!w.move_unit(&rules, 0, 5, 1).hut);
        assert!(!w.move_unit(&rules, 0, 6, 0).hut);
    }

    #[test]
    fn domain_gating() {
        let rules = tot_kit::parse_rules(rules_text());
        // Without a ship, a land unit at (3,1) cannot step onto ocean (2,0).
        let mut w = world_with_map();
        w.start_turn(&rules);
        w.units[0].x = 3;
        w.units[1].id = 0;
        assert!(!w.move_unit(&rules, 0, 2, 0).moved);
        // With the own Trireme (hold 2) there it boards (#563): sentried,
        // carried by the Trireme, its movement spent; the Trireme is woken.
        let mut w = world_with_map();
        w.start_turn(&rules);
        w.units[0].x = 3;
        w.units[1].orders = crate::unit_orders::SENTRY;
        assert!(w.move_unit(&rules, 0, 2, 0).moved);
        let knight = &w.units[0];
        assert_eq!((knight.x, knight.y), (2, 0));
        assert_eq!(knight.orders, crate::unit_orders::SENTRY);
        assert_eq!((knight.carrier, knight.moves_left), (Some(1), 0));
        assert_eq!(w.units[1].orders, crate::unit_orders::NONE);
        assert_eq!(
            w.tile_stack(2, 0),
            vec![0, 1],
            "the newcomer heads the stack"
        );
        // A ship cannot steer onto land without a city: (2,0) -> (4,0).
        assert!(!w.move_unit(&rules, 1, 4, 0).moved);
    }

    #[test]
    fn zoc_ends_movement_when_crossing() {
        let rules = tot_kit::parse_rules(rules_text());
        let mut w = world_with_map();
        w.start_turn(&rules);
        // enemy knight at (7,3). Put our knight adjacent at (5,3) (E of
        // it is the enemy) and move NE to (6,2) — also adjacent ⇒ ZOC end.
        w.units[0].x = 5;
        w.units[0].y = 3;
        let out = w.move_unit(&rules, 0, 6, 2);
        assert!(out.moved);
        assert!(out.zoc_ended);
        assert_eq!(w.units[0].moves_left, 0);
    }

    #[test]
    fn no_moves_left_means_no_move() {
        let rules = tot_kit::parse_rules(rules_text());
        let mut w = world_with_map();
        w.start_turn(&rules);
        w.units[0].moves_left = 0;
        assert!(!w.move_unit(&rules, 0, 6, 0).moved);
    }

    /// Reviewer finding #62: one request moves or attacks one step only.
    #[test]
    fn non_adjacent_destinations_are_refused() {
        let rules = tot_kit::parse_rules(rules_text());
        let mut w = world_with_map();
        w.start_turn(&rules);
        // empty land two steps away (E of E)
        let out = w.move_unit(&rules, 0, 9, 1);
        assert!(!out.moved && out.battle.is_none());
        assert_eq!(
            (w.units[0].x, w.units[0].y, w.units[0].moves_left),
            (5, 1, 6)
        );
        // the enemy at (7,3) is two steps away: no battle, either entry point
        assert!(w.move_unit(&rules, 0, 7, 3).battle.is_none());
        assert!(w.attack(&rules, 0, 7, 3).is_none());
        assert_eq!(w.units.len(), 3);
        // the eight diamond neighbours, and nothing else
        let n: Vec<_> = (0..12u16)
            .flat_map(|x| (0..8u16).map(move |y| (x, y)))
            .filter(|&t| is_adjacent((5, 3), t))
            .collect();
        assert_eq!(
            n,
            [
                (3, 3),
                (4, 2),
                (4, 4),
                (5, 1),
                (5, 5),
                (6, 2),
                (6, 4),
                (7, 3)
            ]
        );
    }
}
