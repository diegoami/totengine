//! Visits staged on small generated worlds, held against the original's unit loop `0x51b414`: 2,800 authored
//! situations of the kinds in which the driver once differed (`docs/tracks/fragments/row7.md`). The probe
//! `tools/ai_visit_staged_check.py` has the original make each visit; the replay makes it again.

use super::land_whole::{export_rules, export_world, overlay};
use super::settler_whole::settler_overlays;
use super::visits_live::{one_visit, visit_overlays, visit_rules, Visit};
use super::{campaign, rules_text};
use crate::goto::GOTO;
use crate::movement::{NEIGHBOURS, OCEAN_TERRAIN};
use crate::player::UNSEEING;
use crate::rng::{GameRng, OrigRng};
use crate::unit_orders::{NONE, SENTRY};
use crate::{Unit, WorldState};
use std::fs::File;
use std::io::{BufWriter, Write};
use tot_kit::Rules;

const SEEDS: u32 = 4;
/// Rounds played before the staging.
const ROUNDS: u32 = 90;
const PER_SEED: usize = 500;
/// More of two kinds, after the others: envoys beside units in the open, and hopeless attackers.
const BRIBES: usize = 100;
const VECTORS: &str = include_str!("../../../../../docs/evidence/ai-visit-staged-vectors.txt");
/// More worlds, in which every land type that attacks or defends has a role the original knows from ships and aeroplanes.
const LAND_ROLES: [(u32, u8); 3] = [(5, 2), (6, 3), (7, 4)];
/// And worlds in which these land types carry so many others, most with friends on their square.
const LAND_HOLDS: [(u32, u8); 3] = [(8, 1), (9, 2), (10, 3)];
/// And worlds whose ships all have a role the original knows from land units and aeroplanes.
const SHIP_ROLES: [(u32, u8); 8] = [
    (11, 0),
    (12, 1),
    (13, 3),
    (14, 5),
    (15, 6),
    (16, 7),
    (17, 0),
    (18, 1),
];
/// From this seed on the warship is a submarine.
const SUBMARINES: u32 = 17;
/// The situations there, most of them with a ship to visit, and how many a seed.
const SHIP_KINDS: [usize; 6] = [0, 7, 9, 2, 11, 1];
const SHIP_SEED: usize = 350;
const SHIP_VECTORS: &str =
    include_str!("../../../../../docs/evidence/ai-visit-ship-roles-vectors.txt");
const HOLD_VECTORS: &str =
    include_str!("../../../../../docs/evidence/ai-visit-land-carriers-vectors.txt");
const ROLE_VECTORS: &str =
    include_str!("../../../../../docs/evidence/ai-visit-land-roles-vectors.txt");

const RAIDER: u8 = 3;
pub(super) const RIDER: u8 = 4;
pub(super) const SOLID: u8 = 5;
const GUARD: u8 = 6;
const ENVOY: u8 = 7;
const TRADER: u8 = 8;
const WALL: u8 = 9;
const DROPPER: u8 = 10;
const RAFT: u8 = 11;
pub(super) const WARSHIP: u8 = 12;
pub(super) const TRANSPORT: u8 = 13;
const PLANE: u8 = 14;
const MISSILE: u8 = 15;
const NUCLEAR: u8 = 16;
/// The type the original's coarse sea map is searched with (`0x48dbe4`).
const SEA_STAND_IN: u8 = 33;
/// The type whose advance a civ must know to bribe.
const DIPLOMAT: u8 = 46;

/// The fixture's rules with staged types in place of its unused ones, and a paradrop range.
pub(super) fn staged_rules() -> Rules {
    let staged = [
        (
            RAIDER,
            "0, 1., 0, 6a, 1d, 2h, 1f, 4, 0, 0, no, 000000000000000",
        ),
        (
            RIDER,
            "0, 2., 0, 4a, 1d, 1h, 1f, 4, 0, 0, no, 000000000000001",
        ),
        (
            SOLID,
            "0, 1., 0, 6a, 3d, 1h, 1f, 4, 0, 0, no, 000000000000000",
        ),
        (
            GUARD,
            "0, 1., 0, 1a, 2d, 1h, 1f, 2, 0, 1, no, 000000000000000",
        ),
        (
            ENVOY,
            "0, 2., 0, 0a, 0d, 1h, 1f, 3, 0, 6, no, 000000000000010",
        ),
        (
            TRADER,
            "0, 1., 0, 0a, 1d, 1h, 1f, 5, 0, 7, no, 000000000000010",
        ),
        (
            WALL,
            "0, 1., 0, 1a, 9d, 2h, 1f, 4, 0, 1, no, 000000000000000",
        ),
        (
            DROPPER,
            "0, 1., 0, 4a, 4d, 2h, 1f, 6, 0, 0, no, 000000100000000",
        ),
        (
            RAFT,
            "2, 3., 0, 1a, 1d, 1h, 1f, 4, 2, 4, no, 000000000100000",
        ),
        (
            WARSHIP,
            "2, 5., 0, 9a, 4d, 2h, 1f, 6, 0, 2, no, 000000000000001",
        ),
        (
            TRANSPORT,
            "2, 5., 0, 0a, 3d, 3h, 1f, 5, 4, 4, no, 000000000000000",
        ),
        (
            PLANE,
            "1, 8., 1, 2a, 3d, 1h, 1f, 6, 0, 3, no, 000000000010001",
        ),
        (
            MISSILE,
            "1, 9., 1, 20a, 0d, 1h, 3f, 6, 0, 0, no, 001000000000000",
        ),
        (
            NUCLEAR,
            "1, 9., 1, 99a, 0d, 1h, 1f, 6, 0, 0, no, 001000000000000",
        ),
        (
            SEA_STAND_IN,
            "2, 3., 0, 1a, 1d, 1h, 1f, 4, 2, 4, no, 000000000000000",
        ),
        (
            DIPLOMAT,
            "0, 2., 0, 0a, 0d, 1h, 1f, 3, 0, 6, T07, 000000000000010",
        ),
    ];
    let mut text = rules_text();
    for (id, row) in staged {
        let old = format!("Unit {id}, nil, 0, 1., 0, 1a, 2d, 1h, 1f, 2, 0, 0, no, 000000000000000");
        assert!(text.contains(&old), "{id}");
        text = text.replace(&old, &format!("Unit {id}, nil, {row}"));
    }
    // The twentieth row of @COSMIC.
    let at = text.find("@COSMIC\n").unwrap() + 8;
    let start = at + text[at..].match_indices('\n').nth(18).unwrap().0 + 1;
    let end = start + text[start..].find('\n').unwrap();
    text.replace_range(start..end, "8");
    let rules = tot_kit::parse_rules(&text);
    assert_eq!(rules.cosmic_row(19), Some(8));
    rules
}

/// The role of the ships in a world of [`SHIP_ROLES`].
fn ship_role(seed: u32) -> Option<u8> {
    let found = SHIP_ROLES.iter().find(|(s, _)| *s == seed);
    found.map(|&(_, role)| role)
}

/// The staged rules of a seed of [`LAND_ROLES`], [`LAND_HOLDS`] or [`SHIP_ROLES`], and of the others as they are.
fn rules_of(seed: u32) -> Rules {
    let mut rules = staged_rules();
    if ship_role(seed).is_some() && seed >= SUBMARINES {
        let rows = &mut rules.sections.get_mut("UNITS").unwrap().rows;
        rows[usize::from(WARSHIP)][13] = "000000000001001".into();
    }
    if let Some(role) = ship_role(seed) {
        for t in 0..rules.unit_types() {
            // Not the type that stands for all ships on the coarse map.
            if rules.unit_domain(t) == Some(2) && t != usize::from(SEA_STAND_IN) {
                rules.sections.get_mut("UNITS").unwrap().rows[t][11] = role.to_string();
            }
        }
    }
    let changed = |list: &[(u32, u8)], column| {
        let found = list.iter().find(|(s, _)| *s == seed);
        found.map(|&(_, value)| (column, value))
    };
    if let Some((column, value)) = changed(&LAND_ROLES, 11).or(changed(&LAND_HOLDS, 10)) {
        for t in 0..rules.unit_types() {
            let plain =
                rules.unit_domain(t) == Some(0) && matches!(rules.unit_role(t), Some(0 | 1));
            if plain && rules.unit_hold(t) == Some(0) {
                rules.sections.get_mut("UNITS").unwrap().rows[t][column] = value.to_string();
            }
        }
    }
    rules
}

pub(super) struct Stage<'a> {
    pub(super) w: WorldState,
    rules: &'a Rules,
    pub(super) rng: OrigRng,
    pub(super) civ: u8,
    pub(super) rival: u8,
}

type Tile = (u16, u16);

impl<'a> Stage<'a> {
    pub(super) fn new(w: WorldState, rules: &'a Rules, seed: u32, civ: u8, rival: u8) -> Self {
        Stage {
            w,
            rules,
            rng: OrigRng::new(seed),
            civ,
            rival,
        }
    }

    pub(super) fn draw(&mut self, n: usize) -> usize {
        self.rng.next_below(n as u32) as usize
    }

    pub(super) fn chance(&mut self, percent: usize) -> bool {
        self.draw(100) < percent
    }

    pub(super) fn pick<T: Copy>(&mut self, of: &[T]) -> Option<T> {
        (!of.is_empty()).then(|| of[self.draw(of.len())])
    }

    /// Friends on the square of a land carrier, more often than not: asleep for it or for nobody, dug in, or free.
    fn load(&mut self, unit: usize) {
        let u = &self.w.units[unit];
        let (at, kind) = ((u.x, u.y), usize::from(u.type_id));
        let carrier =
            self.rules.unit_domain(kind) == Some(0) && self.rules.unit_hold(kind) > Some(0);
        if !carrier || !self.chance(70) {
            return;
        }
        for _ in 0..1 + self.draw(3) {
            let type_id = self.pick(&[RAIDER, GUARD, WALL, SOLID, TRADER, RIDER]);
            let orders = self.pick(&[SENTRY, SENTRY, 2, NONE]);
            let (Some(type_id), Some(orders)) = (type_id, orders) else {
                continue;
            };
            let slot = self.put(type_id, self.civ, at, orders);
            if orders == SENTRY && self.chance(50) {
                self.w.units[slot].carrier = Some(unit as u16);
            }
        }
    }

    fn ocean(&self, at: Tile) -> bool {
        self.w.map.terrain_at(at.0, at.1) == Some(OCEAN_TERRAIN)
    }

    pub(super) fn free(&self, at: Tile) -> bool {
        self.w.city_at(at.0, at.1).is_none()
            && !self.w.units.iter().any(|u| u.id != 0 && (u.x, u.y) == at)
    }

    fn ring(&self, at: Tile) -> Vec<Tile> {
        NEIGHBOURS
            .iter()
            .filter_map(|&(dx, dy)| self.w.offset_tile(at.0, at.1, dx, dy))
            .collect()
    }

    /// The free tiles of the map on one kind of ground.
    pub(super) fn tiles(&self, ocean: bool) -> Vec<Tile> {
        (0..self.w.map.stored_h as u16)
            .flat_map(|y| (0..self.w.map.stored_w as u16).map(move |x| (2 * x + (y & 1), y)))
            .filter(|&at| self.ocean(at) == ocean && self.free(at))
            .collect()
    }

    pub(super) fn cities(&self, civ: u8) -> Vec<usize> {
        (0..self.w.cities.len())
            .filter(|&c| {
                let city = &self.w.cities[c];
                city.city_id != 0 && city.owner == u16::from(civ)
            })
            .collect()
    }

    pub(super) fn city_tile(&self, city: usize) -> Tile {
        (self.w.cities[city].x, self.w.cities[city].y)
    }

    fn clear(&mut self, at: Tile) {
        for u in &mut self.w.units {
            if (u.x, u.y) == at {
                u.id = 0;
            }
        }
    }

    pub(super) fn put(&mut self, type_id: u8, owner: u8, at: Tile, orders: u8) -> usize {
        let id = self.w.units.iter().map(|u| u.id).max().unwrap_or(0) + 1;
        let moves_left = self
            .w
            .movement_allowance(self.rules, usize::from(type_id), owner, 0);
        let slot = self.w.units.len();
        self.w.units.push(Unit {
            type_id,
            owner,
            x: at.0,
            y: at.1,
            is_leader: false,
            moves_left,
            veteran: false,
            damage: 0,
            orders,
            stack_pos: 0,
            work: 0,
            moved: false,
            paradropped: false,
            automated: false,
            goto: None,
            carrier: None,
            home: crate::NO_HOME,
            id,
        });
        self.w.place_at_head(&[slot], at);
        let tile = self.w.map.stored_index(at.0, at.1).unwrap();
        self.w.map.owner[tile] = owner;
        slot
    }

    pub(super) fn send(&mut self, unit: usize, to: Tile) {
        (self.w.units[unit].orders, self.w.units[unit].goto) = (GOTO, Some(to));
    }

    /// Spend some of the unit's movement, never the last of it.
    pub(super) fn tire(&mut self, unit: usize) {
        let left = self.w.units[unit].moves_left;
        if left > 1 {
            self.w.units[unit].moves_left = 1 + self.draw(left as usize - 1) as u32;
        }
    }

    pub(super) fn near(
        &self,
        tiles: &[Tile],
        at: Tile,
        reach: std::ops::RangeInclusive<i32>,
    ) -> Vec<Tile> {
        let p = |t: Tile| (i32::from(t.0), i32::from(t.1));
        tiles
            .iter()
            .copied()
            .filter(|&t| reach.contains(&self.w.step_distance(p(at), p(t))))
            .collect()
    }

    /// One situation: the unit to visit, or nothing where the map has no room for it.
    fn set(&mut self, kind: usize) -> Option<usize> {
        let (civ, rival) = (self.civ, self.rival);
        match kind {
            // A ship on its way over open sea, with or without cargo.
            0 | 1 => {
                let sea = self.tiles(true);
                let at = self.pick(&sea)?;
                let ship = self.pick(&[RAFT, WARSHIP, TRANSPORT])?;
                let slot = self.put(ship, civ, at, NONE);
                if ship != WARSHIP {
                    for _ in 0..self.draw(3) {
                        let cargo = self.pick(&[RAIDER, SOLID, 0, TRADER, ENVOY])?;
                        let aboard = self.put(cargo, civ, at, SENTRY);
                        self.w.units[aboard].carrier = Some(slot as u16);
                    }
                }
                let mut goals = self.near(&sea, at, 1..=18);
                goals.extend(self.cities(civ).into_iter().map(|c| self.city_tile(c)));
                if self.chance(80) {
                    let to = self.pick(&goals)?;
                    self.send(slot, to);
                }
                Some(slot)
            }
            // An attack on a stack in the open, or on a city's last defenders with friends near by.
            2..=4 => {
                let in_city = kind != 2;
                let to = if in_city {
                    let cities = self.cities(rival);
                    let to = self.pick(&cities).map(|c| self.city_tile(c))?;
                    self.clear(to);
                    to
                } else {
                    let land = self.tiles(false);
                    self.pick(&land)?
                };
                for _ in 0..1 + usize::from(self.chance(25)) {
                    let guard = self.pick(&[GUARD, 0, TRADER, RAFT])?;
                    let guard = if guard == RAFT && !in_city {
                        GUARD
                    } else {
                        guard
                    };
                    let slot = self.put(guard, rival, to, NONE);
                    self.w.units[slot].damage = 9 * self.draw(2) as u8;
                }
                let from: Vec<Tile> = self
                    .ring(to)
                    .into_iter()
                    .filter(|&t| self.free(t))
                    .collect();
                let from = self.pick(&from)?;
                let mover = if self.ocean(from) {
                    self.pick(&[WARSHIP, RAFT, PLANE])?
                } else {
                    self.pick(&[RAIDER, RIDER, SOLID, PLANE, MISSILE])?
                };
                let mover = if kind == 4 && self.chance(25) {
                    NUCLEAR
                } else {
                    mover
                };
                let land = self.near(&self.tiles(false), to, 1..=7);
                for _ in 0..self.draw(6) {
                    let friend = self.pick(&[RAIDER, RIDER, GUARD, TRADER])?;
                    if let Some(at) = self.pick(&land).filter(|&t| t != from) {
                        let slot = self.put(friend, civ, at, NONE);
                        self.tire(slot);
                    }
                }
                if self.chance(30) {
                    let base = self.pick(&self.cities(civ)).map(|c| self.city_tile(c))?;
                    let slot = self.put(DROPPER, civ, base, 2);
                    if self.chance(50) {
                        self.w.memory_mut(slot).flags |= crate::native_ai::FORTIFY;
                        self.tire(slot);
                    }
                }
                let slot = self.put(mover, civ, from, NONE);
                self.w.units[slot].veteran = true;
                if self.chance(70) {
                    self.send(slot, to);
                }
                if self.chance(40) {
                    self.tire(slot);
                }
                if self.chance(25) {
                    self.w.memory_mut(slot).flags |= crate::native_ai::FORTIFY;
                }
                if mover == NUCLEAR {
                    // On its way already, with friends out of the blast's reach, and seldom an SDI in its way.
                    if self.chance(80) {
                        let sdi = crate::nuclear::SDI_DEFENSE;
                        for city in &mut self.w.cities {
                            city.buildings[sdi / 8] &= !(1 << (sdi % 8));
                        }
                    }
                    self.send(slot, to);
                    self.tire(slot);
                    let around = self.near(&land, to, 2..=4);
                    for _ in 0..3 {
                        if let Some(at) = self.pick(&around) {
                            self.put(RIDER, civ, at, NONE);
                        }
                    }
                }
                // The last slot of all: with its death the count of units changes.
                if self.chance(25) {
                    let last = self.put(GUARD, rival, to, NONE);
                    self.w.units[last].damage = 9;
                }
                Some(slot)
            }
            // A Diplomat or a strong attacker nears a rival with some movement gone.
            5 | 6 => {
                let land = self.tiles(false);
                let goal = if self.chance(50) {
                    self.pick(&self.cities(rival)).map(|c| self.city_tile(c))?
                } else {
                    let at = self.pick(&land)?;
                    self.put(GUARD, rival, at, NONE);
                    at
                };
                let at = self.near(&land, goal, 1..=5);
                let at = self.pick(&at).filter(|&t| self.free(t))?;
                let type_id = self.pick(&[ENVOY, RAIDER, RIDER, RIDER, SOLID])?;
                let slot = self.put(type_id, civ, at, NONE);
                if self.chance(85) {
                    self.send(slot, goal);
                }
                if self.chance(80) {
                    self.tire(slot);
                }
                if self.chance(30) {
                    self.w.memory_mut(slot).step = self.draw(8) as u8;
                }
                Some(slot)
            }
            // A transport arrives, or finds its way shut.
            7 => {
                let sea = self.tiles(true);
                let at = self.pick(&sea)?;
                let to: Vec<Tile> = self
                    .ring(at)
                    .into_iter()
                    .filter(|&t| self.free(t))
                    .collect();
                let to = self.pick(&to)?;
                let slot = self.put(TRANSPORT, civ, at, NONE);
                self.w.units[slot].work = self.draw(256) as u8;
                if self.ocean(to) && self.chance(50) {
                    self.put(WARSHIP, rival, to, NONE);
                }
                self.send(slot, to);
                if self.chance(60) {
                    self.tire(slot);
                }
                Some(slot)
            }
            // Any ground unit before a rival's empty city.
            8 => {
                let to = self.pick(&self.cities(rival)).map(|c| self.city_tile(c))?;
                self.clear(to);
                let from: Vec<Tile> = self
                    .ring(to)
                    .into_iter()
                    .filter(|&t| self.free(t) && !self.ocean(t))
                    .collect();
                let from = self.pick(&from)?;
                let type_id = self.pick(&[0, 0, RAIDER, GUARD, TRADER, ENVOY, SOLID])?;
                let slot = self.put(type_id, civ, from, NONE);
                self.send(slot, to);
                if self.chance(40) {
                    self.tire(slot);
                }
                Some(slot)
            }
            // A ship beside land units that lost theirs.
            9 => {
                let sea = self.tiles(true);
                let to = self.pick(&sea)?;
                // Now and then a ship lies there that can carry nobody.
                if self.chance(30) {
                    self.put(WARSHIP, rival, to, NONE);
                }
                for _ in 0..1 + self.draw(2) {
                    let lost = self.pick(&[0, GUARD, SOLID, TRADER])?;
                    let slot = self.put(lost, rival, to, SENTRY);
                    self.w.units[slot].damage = self.draw(9) as u8;
                }
                let from: Vec<Tile> = self
                    .ring(to)
                    .into_iter()
                    .filter(|&t| self.free(t) && self.ocean(t))
                    .collect();
                let from = self.pick(&from)?;
                let ship = self.pick(&[WARSHIP, WARSHIP, RAFT, PLANE])?;
                let slot = self.put(ship, civ, from, NONE);
                if self.chance(60) {
                    self.send(slot, to);
                }
                Some(slot)
            }
            // Own stacks in the way, and a way straight back.
            10 => {
                let land = self.tiles(false);
                let at = self.pick(&land)?;
                let to: Vec<Tile> = self
                    .ring(at)
                    .into_iter()
                    .filter(|&t| self.free(t) && !self.ocean(t))
                    .collect();
                let to = self.pick(&to)?;
                for _ in 0..self.draw(6) {
                    let friend = self.pick(&[GUARD, SOLID, 0])?;
                    self.put(friend, civ, to, 2);
                }
                let type_id = self.pick(&[RIDER, RAIDER, SOLID, ENVOY, TRADER])?;
                let slot = self.put(type_id, civ, at, NONE);
                self.send(slot, to);
                if self.chance(60) {
                    self.tire(slot);
                }
                let direction = (0..8u8).find(|&d| {
                    let (dx, dy) = NEIGHBOURS[usize::from(d)];
                    self.w.offset_tile(at.0, at.1, dx, dy) == Some(to)
                });
                if self.chance(50) {
                    self.w.memory_mut(slot).step = direction? ^ 4;
                }
                Some(slot)
            }
            // An envoy beside units of a rival in the open, or beside a ship.
            12 => {
                let ship = self.chance(15);
                let ground = self.tiles(ship);
                let to = self.pick(&ground)?;
                let type_id = if ship {
                    self.pick(&[RAFT, TRANSPORT, WARSHIP])?
                } else {
                    self.pick(&[0, RAIDER, SOLID, GUARD, GUARD, RIDER, TRADER, ENVOY])?
                };
                let there = self.put(type_id, rival, to, 2);
                self.w.units[there].damage = self.draw(9) as u8;
                if self.chance(15) {
                    self.put(GUARD, rival, to, NONE);
                }
                let from: Vec<Tile> = self
                    .ring(to)
                    .into_iter()
                    .filter(|&t| self.free(t) && !self.ocean(t))
                    .collect();
                let from = self.pick(&from)?;
                let slot = self.put(ENVOY, civ, from, NONE);
                self.send(slot, to);
                if self.chance(40) {
                    self.tire(slot);
                }
                let (c, r) = (usize::from(civ), usize::from(rival));
                self.w.treasury[c] = self.pick(&[0, 200, 600, 2000, 9000, 9000])?;
                self.w.treasury[r] = self.pick(&[0, 200, 1000, 4000])?;
                self.w.governments[c] = self.pick(&[1, 3, 4])?;
                self.w.governments[r] = self.pick(&[1, 2, 3, 4, 5, 6])?;
                let bits = self.pick(&[0x1, 0x2001, 0x5, 0x9])?;
                self.w.diplomacy[c][r] = bits;
                self.w.diplomacy[r][c] = bits;
                let known = u8::from(self.chance(85)) << 7;
                self.w.techs[c][0] = self.w.techs[c][0] & 0x7f | known;
                Some(slot)
            }
            // A weak attacker beside a unit dug in, alone, which it may buy instead.
            13 => {
                let land = self.tiles(false);
                let to = self.pick(&land)?;
                let type_id = self.pick(&[WALL, WALL, WALL, SOLID])?;
                self.put(type_id, rival, to, 2);
                let tile = self.w.map.stored_index(to.0, to.1).unwrap();
                self.w.map.improvements[tile] |= 0x40;
                let from: Vec<Tile> = self
                    .ring(to)
                    .into_iter()
                    .filter(|&t| self.free(t) && !self.ocean(t))
                    .collect();
                let from = self.pick(&from)?;
                let type_id = self.pick(&[RIDER, RIDER, RAIDER, SOLID])?;
                let slot = self.put(type_id, civ, from, NONE);
                self.w.native_ai.as_mut().unwrap().tables[usize::from(civ)].policy = [0; 256];
                let (c, r) = (usize::from(civ), usize::from(rival));
                self.w.treasury[c] = self.pick(&[200, 2000, 9000, 9000])?;
                self.w.treasury[r] = self.pick(&[0, 200, 1000])?;
                let bits = self.pick(&[0x1, 0x2001, 0x2001, 0x5])?;
                self.w.diplomacy[c][r] = bits;
                self.w.diplomacy[r][c] = bits;
                self.w.techs[c][0] |= 0x80;
                Some(slot)
            }
            // A unit of the game as it stands, or hurt.
            _ => {
                let units: Vec<usize> = (0..self.w.units.len())
                    .filter(|&u| {
                        self.w.units[u].owner == civ
                            && self.w.can_act(u)
                            && self.w.orders_kind(self.rules, self.w.units[u].type_id)
                    })
                    .collect();
                let slot = self.pick(&units)?;
                if self.chance(50) {
                    self.tire(slot);
                }
                if self.chance(35) {
                    self.w.units[slot].damage = 1 + self.draw(8) as u8;
                }
                Some(slot)
            }
        }
    }
}

/// The situations of one seed: key, world and unit.
fn situations(seed: u32, rules: &Rules) -> Vec<(String, WorldState, usize)> {
    let mut base = campaign(seed, ROUNDS).game.world;
    // The sea's map is made with the type 33, which is a ship only under the staged rules.
    base.native_ai.as_mut().unwrap().regions = crate::region::RegionCache::lazy();
    if LAND_ROLES.iter().any(|(s, _)| *s == seed) {
        base.corrections |= crate::native_ai::EVERY_LAND_ROLE;
    }
    let carriers = LAND_HOLDS.iter().any(|(s, _)| *s == seed);
    if carriers {
        base.corrections |= crate::native_ai::LAND_CARRIERS;
    }
    let ships = ship_role(seed).is_some();
    if ships {
        base.corrections |= crate::native_ai::SHIPS_AS_ORIGINAL;
    }
    let civs: Vec<u8> = (1..8u8)
        .filter(|&c| {
            base.cities
                .iter()
                .any(|t| t.city_id != 0 && t.owner == u16::from(c))
        })
        .collect();
    let mut rng = OrigRng::new(0x7e57 + seed);
    let mut out = Vec::new();
    let mut number = 0;
    let wanted = if ships {
        SHIP_SEED
    } else {
        PER_SEED + 2 * BRIBES
    };
    while out.len() < wanted {
        number += 1;
        let civ = civs[rng.next_below(civs.len() as u32) as usize];
        let rival = civs[rng.next_below(civs.len() as u32) as usize];
        if civ == rival {
            continue;
        }
        let mut stage = Stage {
            w: base.clone(),
            rules,
            rng: OrigRng::new(rng.next_u32()),
            civ,
            rival,
        };
        if stage.chance(80) {
            for (a, b) in [(civ, rival), (rival, civ)] {
                stage.w.diplomacy[usize::from(a)][usize::from(b)] = 0x2001;
            }
        }
        let kind = if ships {
            SHIP_KINDS[number % SHIP_KINDS.len()]
        } else if out.len() < PER_SEED {
            number % 12
        } else {
            12 + usize::from(out.len() >= PER_SEED + BRIBES)
        };
        let Some(unit) = stage.set(kind) else {
            continue;
        };
        if carriers {
            stage.load(unit);
        }
        stage.w.reveal(rules, civ);
        stage.w.combat_rng = crate::combat::CrtRand::new(stage.rng.next_u32());
        let pass = stage.draw(2) as u8;
        let turn = stage.w.turn;
        stage.w.native_ai.as_mut().unwrap().cursor = crate::native_ai::Cursor {
            turn,
            civ,
            pass,
            slot: unit as i32 - 1,
        };
        if !stage.w.can_act(unit) {
            continue;
        }
        // In every other situation all who see a unit have noticed it; in the rest a unit put there is new.
        if number % 2 == 1 {
            for slot in 0..stage.w.units.len() {
                stage.w.set_noticed(slot, stage.w.watchers(rules, slot));
            }
        }
        let crt = stage.w.combat_rng.state();
        let key = format!("{seed}/{number}-{kind}:{unit}:{pass}:{crt:08x}");
        out.push((key, stage.w, unit));
    }
    out
}

fn made(world: &WorldState, rules: &Rules, unit: usize) -> Visit {
    left(world, rules, unit).0
}

/// The visit and the world after it.
fn left(world: &WorldState, rules: &Rules, unit: usize) -> (Visit, WorldState) {
    let mut w = world.clone();
    let civ = w.units[unit].owner;
    let visit = one_visit(|| {
        w.visit_unit(rules, None, civ, unit);
    });
    (visit, w)
}

/// The unit that changed sides.
fn bribed(after: &WorldState, before: &WorldState, civ: u8) -> Option<usize> {
    (0..before.units.len()).find(|&k| {
        let (old, new) = (&before.units[k], &after.units[k]);
        old.id == new.id && new.id != 0 && old.owner != civ && new.owner == civ
    })
}

/// An envoy that bought a ship is aboard it. The original marks a passenger (flag `0x1000`) and leaves the row
/// of its old goal in the record; the engine does neither (evidence, sea transport), for anybody.
fn as_a_passenger(visit: &mut Visit, after: &WorldState, before: &WorldState, unit: usize) -> bool {
    let (Some(goal), Some(_), Some(run)) = (
        before.units[unit].goto,
        after.units[unit].carrier,
        visit.runs.last_mut(),
    ) else {
        return false;
    };
    let mut fields: Vec<String> = run.split(',').map(str::to_string).collect();
    fields[2] = (fields[2].parse::<u16>().unwrap() | 0x1000).to_string();
    fields[11] = fields[11].replacen("-1", &goal.1.to_string(), 1);
    *run = fields.join(",");
    true
}

/// The game's fixed ground: one probe file a seed.
#[test]
#[ignore = "native oracle input export, invoked by tools/ai_visit_staged_check.py"]
fn export_staged_visits() {
    let path = std::env::var("TOTENGINE_STAGED_EXPORT").expect("path to the scratch overlay file");
    for seed in (1..=SEEDS)
        .chain(LAND_ROLES.map(|(seed, _)| seed))
        .chain(LAND_HOLDS.map(|(seed, _)| seed))
        .chain(SHIP_ROLES.map(|(seed, _)| seed))
    {
        let rules = rules_of(seed);
        let mut out = BufWriter::new(File::create(format!("{path}.{seed}")).unwrap());
        let mut ours = String::new();
        visit_rules(&mut out, &rules);
        export_rules(&mut out, &rules);
        for (key, world, unit) in situations(seed, &rules) {
            writeln!(out, "world {}", world.units.len()).unwrap();
            export_world(&mut out, &world, &rules);
            settler_overlays(&mut out, &world, &rules);
            visit_overlays(&mut out, &world, &rules);
            // The regions table is written anew by the probe.
            overlay(&mut out, 0x5d5850, &(-1i32).to_le_bytes());
            writeln!(out, "unit {key} {} {unit}", world.units[unit].owner).unwrap();
            ours += &made(&world, &rules, unit).line(&world, &rules);
        }
        out.flush().unwrap();
        std::fs::write(format!("{path}.{seed}.engine"), ours).unwrap();
    }
}

#[test]
fn native_staged_visits() {
    let (visits, left_out, others) = replayed(VECTORS, 1..=SEEDS);
    assert_eq!(visits + left_out, SEEDS as usize * (PER_SEED + 2 * BRIBES));
    assert!(left_out <= 40, "{left_out}");
    assert_eq!(others, (116, 37, 1));
}

/// Land units of the roles 2, 3 and 4 are the original's to order like any other.
#[test]
fn native_staged_visits_of_every_land_role() {
    let (visits, left_out, others) = replayed(ROLE_VECTORS, LAND_ROLES.map(|(seed, _)| seed));
    assert_eq!(visits + left_out, 3 * (PER_SEED + 2 * BRIBES));
    assert_eq!(left_out, 5);
    assert_eq!(others, (48, 5, 3));
}

/// Land units that carry others are the original's to order like any other, whoever stands on their square: nobody comes
/// along, and those asleep for one that falls wake up.
#[test]
fn native_staged_visits_of_land_carriers() {
    let (visits, left_out, others) = replayed(HOLD_VECTORS, LAND_HOLDS.map(|(seed, _)| seed));
    assert_eq!(visits + left_out, 3 * (PER_SEED + 2 * BRIBES));
    assert_eq!((left_out, others), (1, (84, 21, 3)));
}

/// Ships of the roles of land units and aeroplanes are the original's to order.
#[test]
fn native_staged_visits_of_every_ship_role() {
    let (visits, left_out, others) = replayed(SHIP_VECTORS, SHIP_ROLES.map(|(seed, _)| seed));
    assert_eq!(visits + left_out, SHIP_ROLES.len() * SHIP_SEED);
    assert_eq!((left_out, others), (0, (0, 0, 0)));
}

/// Mines and forts that a scenario makes ships without movement stay where they are: whatever their owner knows and has
/// built, the loop finds nothing that can act.
#[test]
fn a_ship_role_without_movement_is_never_visited() {
    let mut rules = rules_of(SHIP_ROLES[0].0);
    let rows = &mut rules.sections.get_mut("UNITS").unwrap().rows;
    rows[usize::from(WARSHIP)][3] = "0.".into();
    let mut base = campaign(1, 30).game.world;
    base.corrections |= crate::native_ai::SHIPS_AS_ORIGINAL;
    let civ = base.living_civs()[0];
    base.techs[usize::from(civ)].fill(0xff);
    let mut stage = Stage::new(base, &rules, 1, civ, 0);
    let sea = stage.tiles(true);
    let at = stage.pick(&sea).unwrap();
    let mine = stage.put(WARSHIP, civ, at, NONE);
    assert!(stage.w.orders_kind(&rules, WARSHIP));
    stage.w.start_turn(&rules);
    assert!(!stage.w.can_act(mine));
}

/// Make every visit of the seeds again: how many were compared and left out, and of the first the bribes, those that
/// agree without the bought unit's sight, and the envoys that came aboard.
fn replayed(
    vectors: &str,
    seeds: impl IntoIterator<Item = u32>,
) -> (usize, usize, (u64, usize, usize)) {
    let mut vectors = vectors.lines().filter(|l| !l.starts_with('#'));
    let (mut visits, mut left_out, mut bribes, mut saw_more, mut aboard) = (0, 0, 0, 0, 0);
    for seed in seeds {
        let rules = rules_of(seed);
        for (key, world, unit) in situations(seed, &rules) {
            let line = vectors.next().expect("a native visit for each situation");
            let (native_key, native) = line.split_once(' ').unwrap();
            assert_eq!(native_key, key);
            // The probe names the visits in which the original read a local it had never written.
            if let Some(native) = native.strip_prefix("stale ") {
                assert!(native.contains(" | "), "{line}");
                left_out += 1;
                continue;
            }
            let (mut visit, after) = left(&world, &rules, unit);
            let civ = world.units[unit].owner;
            if bribed(&after, &world, civ).is_some() {
                aboard += usize::from(as_a_passenger(&mut visit, &after, &world, unit));
            }
            let mut agrees = visit.agrees(native);
            // The engine shows a civ what each of its units has around it, a unit just bribed too; the
            // original's sees nothing before it moves. Without its sight the whole visit is the original's.
            if let (Err(_), Some(bought)) = (&agrees, bribed(&after, &world, civ)) {
                UNSEEING.set(Some(bought));
                visit = made(&world, &rules, unit);
                UNSEEING.set(None);
                agrees = visit.agrees(native);
                saw_more += 1;
            }
            if let Err(why) = agrees {
                if std::env::var("ZZ").is_ok() {
                    let u = &world.units[unit];
                    eprintln!(
                        "ZZ|{key}|t{}|{why}|{native}|{}",
                        u.type_id,
                        visit.runs.join(" / ")
                    );
                    continue;
                }
                panic!(
                    "{key}: {why}\nnative {native}\nengine {}",
                    visit.runs.join(" / ")
                );
            }
            visits += 1;
            bribes += visit.tally.bribes - world.native_ai.as_ref().unwrap().tally.bribes;
        }
    }
    assert_eq!(vectors.next(), None, "unreplayed native visits");
    (visits, left_out, (bribes, saw_more, aboard))
}

/// Print one situation's way: `TOTENGINE_VISIT_PATHS=1 TOTENGINE_STAGED_KEY=1/549-9`.
#[test]
#[ignore = "a look at one staged visit"]
fn look_at_a_staged_visit() {
    let wanted = std::env::var("TOTENGINE_STAGED_KEY").unwrap();
    let seed = wanted.split('/').next().unwrap().parse().unwrap();
    let rules = rules_of(seed);
    for (key, world, unit) in situations(seed, &rules) {
        if key.starts_with(&wanted) {
            let u = &world.units[unit];
            if let Some(p) = u.goto.and_then(|to| world.envoy_offer(&rules, unit, to)) {
                let t = &world.units[p.target];
                eprintln!(
                    "{p:?} of civ {} type {} for civ {}, gold {:?}, governments {:?}",
                    t.owner, t.type_id, u.owner, world.treasury, world.governments
                );
            }
            let visit = made(&world, &rules, unit);
            for (run, path) in visit.runs.iter().zip(&visit.paths) {
                eprintln!("{run}\n    {path}");
            }
        }
    }
}
