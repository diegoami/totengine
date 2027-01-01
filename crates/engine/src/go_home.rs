//! Go home: the unit's nearest refuge and an aircraft's fuel budget (#564,
//! #562).
//!
//! Native-verified (`tools/go_home_check.py`, `docs/evidence/go-home-vectors.txt`,
//! evidence §Go home; 1,000 contexts on unpatched `civ2.bak`): the human Set
//! Home City command `0x54884e` calls `0x4a3a6f` when the unit is not in a
//! city (ten AI call sites do too). The routine never looks at the unit's
//! home city. It chooses a refuge and either orders the unit there or ends
//! its movement:
//!
//! * the nearest own city, by `0x566c40`, ties to the lowest city slot; a
//!   land unit (type domain 0) only counts cities on its own landmass, any
//!   other unit every city;
//! * an air unit (domain 1) also counts the nearest own unit that carries air
//!   units (flag `0x80`; for a missile, one that carries missiles, flag
//!   `0x08`), anywhere on the map, itself included, and the nearest owned
//!   airbase among the 45 tiles of the table [`AIRBASE_SEARCH`] around it
//!   (not ocean, not occupied by another civ);
//! * the city wins ties, then the airbase over the carrier; a unit that
//!   stands on an owned airbase already does nothing (a civ that is not
//!   human ends its movement);
//! * for a human's unit whose type has a range, the refuge must lie within
//!   `((range - (turns aloft + 1)) * allowance + moves left) / 3` tiles, the
//!   figure the unit panel shows as fuel ([`WorldState::unit_fuel`]), or
//!   nothing happens, silently;
//! * a refuge on the unit's own tile ends its movement (`0x56cddc`); any
//!   other becomes a Go To order (`0x0c`, destination at record
//!   `+0x14/+0x16`) and **no step is taken here**: the owner's order pass
//!   moves the unit.
//!
//! The routine runs for every call; the engine applies it to the human
//! command only. Go To itself keeps the engine's route policy ([`goto`]); the
//! native pathfinder `0x48e615` and any fuel limit in it are not ported.
//!
//! [`goto`]: crate::goto

use tot_kit::Rules;

use crate::air::{DOMAIN_AIR, FLAG_CARRIER, FLAG_SUBMARINE};
use crate::goto::GOTO;
use crate::movement::OCEAN_TERRAIN;
use crate::WorldState;

/// `@UNITS` flag bit 12: destroyed by its attack (missiles).
const FLAG_MISSILE: u32 = 1 << 12;
/// The distance no refuge reaches (`0x3e7`).
const FAR: i32 = 999;
/// The airbase search table `0x5d1620` (x) and `0x5d1650` (y), in order.
pub const AIRBASE_SEARCH: [(i32, i32); 45] = [
    (1, -1),
    (2, 0),
    (1, 1),
    (0, 2),
    (-1, 1),
    (-2, 0),
    (-1, -1),
    (0, -2),
    (2, -2),
    (2, 2),
    (-2, 2),
    (-2, -2),
    (1, -3),
    (3, -1),
    (3, 1),
    (1, 3),
    (-1, 3),
    (-3, 1),
    (-3, -1),
    (-1, -3),
    (0, 0),
    (4, 0),
    (-4, 0),
    (0, 4),
    (0, -4),
    (1, -5),
    (2, -4),
    (3, -3),
    (4, -2),
    (5, -1),
    (5, 1),
    (4, 2),
    (3, 3),
    (2, 4),
    (1, 5),
    (-1, 5),
    (-2, 4),
    (-3, 3),
    (-4, 2),
    (-5, 1),
    (-5, -1),
    (-4, -2),
    (-3, -3),
    (-2, -4),
    (-1, -5),
];

/// What the go-home routine did.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GoHome {
    /// Nothing: no refuge, one out of fuel range, or an owned airbase under
    /// a human's unit. The original says nothing either.
    Nothing,
    /// The refuge is the unit's own tile (or an AI unit stands on an
    /// airbase): its movement ended.
    Skipped,
    /// The unit got Go To orders to this tile.
    Going((u16, u16)),
}

impl WorldState {
    /// The airbase tile owner test of `0x57054f`: the tile's owner nibble
    /// when its occupied bit is set.
    fn occupant(&self, x: u16, y: u16) -> Option<u8> {
        let i = self.map.stored_index(x, y)?;
        self.unit_owner_at(i)
    }

    /// The go-home routine `0x4a3a6f` for `unit` (see the module notes).
    pub fn go_home(&mut self, rules: &Rules, unit: usize) -> GoHome {
        let Some(u) = self.units.get(unit).filter(|u| u.id != 0) else {
            return GoHome::Nothing;
        };
        let (here, owner, type_id) = ((u.x, u.y), u.owner, usize::from(u.type_id));
        let domain = rules.unit_domain(type_id).unwrap_or(0);
        let flags = rules.unit_flags(type_id).unwrap_or(0);
        let landmass = |x: u16, y: u16| self.map.stored_index(x, y).map(|i| self.map.landmass[i]);
        let own_landmass = if domain == 0 {
            landmass(here.0, here.1)
        } else {
            None
        };
        // The nearest own city.
        let mut city = (9999, here);
        for c in &self.cities {
            if c.city_id == 0 || c.map_id != 0 || (c.owner & 0x0F) as u8 != owner {
                continue;
            }
            if own_landmass.is_some() && landmass(c.x, c.y) != own_landmass {
                continue;
            }
            let d = self.air_distance(here, (c.x, c.y));
            if d < city.0 {
                city = (d, (c.x, c.y));
            }
        }
        let (mut carrier, mut base) = ((FAR, here), (FAR, here));
        if domain == DOMAIN_AIR {
            for v in self.units.iter().filter(|v| v.id != 0 && v.owner == owner) {
                let theirs = rules.unit_flags(usize::from(v.type_id)).unwrap_or(0);
                let carries = theirs & FLAG_CARRIER != 0
                    || (flags & FLAG_MISSILE != 0 && theirs & FLAG_SUBMARINE != 0);
                let d = self.air_distance(here, (v.x, v.y));
                if carries && d < carrier.0 {
                    carrier = (d, (v.x, v.y));
                }
            }
            let occupied = self.with_live_units(owner, |w| {
                AIRBASE_SEARCH.map(|(dx, dy)| {
                    w.offset_tile(here.0, here.1, dx, dy)
                        .and_then(|(x, y)| w.occupant(x, y))
                        .is_some_and(|o| o != owner)
                })
            });
            for (k, &(dx, dy)) in AIRBASE_SEARCH.iter().enumerate() {
                let Some(at) = self.offset_tile(here.0, here.1, dx, dy) else {
                    continue;
                };
                if self.map.terrain_at(at.0, at.1) == Some(OCEAN_TERRAIN)
                    || !self.airbase_at(at.0, at.1)
                    || occupied[k]
                {
                    continue;
                }
                let d = self.air_distance(here, at);
                if d < base.0 {
                    base = (d, at);
                }
            }
            // Already on an airbase: nothing to do, or a skip for the AI.
            if self.airbase_at(here.0, here.1) {
                if self.is_human(owner) {
                    return GoHome::Nothing;
                }
                self.units[unit].moves_left = 0;
                return GoHome::Skipped;
            }
        }
        let (mut dist, mut target) = (FAR, here);
        if city.0 < FAR {
            (dist, target) = city;
        }
        if dist > base.0 {
            (dist, target) = base;
        }
        if dist > carrier.0 {
            (dist, target) = carrier;
        }
        if dist >= FAR {
            return GoHome::Nothing;
        }
        let range = rules.unit_range(type_id).unwrap_or(0) as i32;
        if self.is_human(owner) && range != 0 {
            let u = &self.units[unit];
            let allowance = self.movement_allowance(rules, type_id, owner, u.damage) as i32;
            let parts = self.movement_parts(rules) as i32;
            let budget =
                ((range - (i32::from(u.work as i8) + 1)) * allowance + u.moves_left as i32) / parts;
            if self.air_distance(here, target) > budget {
                return GoHome::Nothing;
            }
        }
        if target == here {
            self.units[unit].moves_left = 0;
            return GoHome::Skipped;
        }
        let u = &mut self.units[unit];
        u.orders = GOTO;
        u.goto = Some(target);
        GoHome::Going(target)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::air::tests::rules;

    /// The refuge search table is the original's: 45 distinct offsets, the
    /// unit's own tile among them, none farther than 5 columns or rows.
    #[test]
    fn the_search_table_is_the_originals() {
        let mut seen = std::collections::BTreeSet::new();
        for &(dx, dy) in &AIRBASE_SEARCH {
            assert!(seen.insert((dx, dy)));
            assert_eq!((dx + dy) % 2, 0, "tiles keep their parity");
            assert!(dx.abs() <= 5 && dy.abs() <= 5);
        }
        assert!(seen.contains(&(0, 0)));
        assert_eq!(seen.len(), 45);
    }

    fn base_world() -> (WorldState, crate::Unit, crate::City) {
        let w = crate::boot(&crate::tests_support::synthetic_save(), 1);
        let unit = w.units.iter().find(|u| u.id != 0).unwrap().clone();
        let city = w.cities[0].clone();
        (w, unit, city)
    }

    /// Native vectors: `docs/evidence/go-home-vectors.txt`.
    #[test]
    fn native_go_home_vectors() {
        let rules = rules();
        let (base, template, city_template) = base_world();
        let (mut going, mut nothing, mut skipped) = (0, 0, 0);
        let (mut out_of_fuel, mut on_airbase, mut aloft_going) = (0, 0, 0);
        for line in include_str!("../../../docs/evidence/go-home-vectors.txt")
            .lines()
            .filter(|l| !l.starts_with('#') && !l.is_empty())
        {
            let f: Vec<&str> = line.split_whitespace().collect();
            let (humans, flat) = f[0].split_once(',').unwrap();
            let mut w = base.clone();
            let n = 200;
            let mut terrain = vec![10u8; n];
            let mut landmass = vec![1u8; n];
            let tiles: Vec<(u16, u16)> = (0..20u16)
                .flat_map(|y| {
                    (0..20u16)
                        .filter(move |x| (x + y) % 2 == 0)
                        .map(move |x| (x, y))
                })
                .collect();
            for (&(x, y), c) in tiles.iter().zip(f[1].chars()) {
                let i = usize::from(y) * 10 + usize::from(x) / 2;
                (terrain[i], landmass[i]) = if c.is_ascii_digit() {
                    (2, c as u8 - b'0' + 1)
                } else {
                    (10, c as u8 - b'a' + 10)
                };
            }
            let mut improvements = vec![0u8; n];
            let mut owner = vec![15u8; n];
            if f[2] != "-" {
                for t in f[2].split('+') {
                    let p: Vec<usize> = t.split(',').map(|v| v.parse().unwrap()).collect();
                    let i = p[1] * 10 + p[0] / 2;
                    (improvements[i], owner[i]) = (p[2] as u8, p[3] as u8);
                }
            }
            w.map = crate::MapState {
                stored_w: 10,
                stored_h: 20,
                terrain,
                landmass,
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
            w.human_mask = humans.parse().unwrap();
            w.techs = [[0; 32]; 8];
            w.diplomacy = [[0; 8]; 8];
            w.wonders.iter_mut().for_each(|c| *c = -1);
            w.game_flags = 0x10 | if flat == "1" { 0x8000 } else { 0 };
            w.cities = (0..8)
                .map(|_| {
                    let mut c = city_template.clone();
                    c.city_id = 0;
                    c
                })
                .collect();
            if f[3] != "-" {
                for r in f[3].split('+') {
                    let p: Vec<i64> = r.split(',').map(|v| v.parse().unwrap()).collect();
                    let c = &mut w.cities[p[0] as usize];
                    (c.x, c.y, c.owner, c.map_id) = (p[1] as u16, p[2] as u16, p[3] as u16, 0);
                    c.city_id = if p[4] != 0 { 901 + p[0] as u32 } else { 0 };
                }
            }
            let mut dead = template.clone();
            dead.id = 0;
            w.units = vec![dead; 16].into();
            let mut mover = None;
            for r in f[4].split('+') {
                let p: Vec<i64> = r.split(',').map(|v| v.parse().unwrap()).collect();
                let allowance = w.movement_allowance(&rules, p[1] as usize, p[2] as u8, p[6] as u8);
                let u = &mut w.units[p[0] as usize];
                (u.type_id, u.owner, u.id) = (p[1] as u8, p[2] as u8, 100 + p[0] as u32);
                (u.x, u.y, u.orders, u.goto) = (p[3] as u16, p[4] as u16, 0xff, None);
                (u.damage, u.work) = (p[6] as u8, p[7] as u8);
                u.moves_left = allowance.saturating_sub(p[5] as u32);
                mover.get_or_insert((p[0] as usize, p[1] as usize));
            }
            let (slot, typ) = mover.unwrap();
            let before = w.units[slot].moves_left;
            let mut as_ai = w.clone();
            as_ai.human_mask = 0;
            let result = w.go_home(&rules, slot);
            let (orders, gx, gy, skips): (i64, i64, i64, i64) = (
                f[5].parse().unwrap(),
                f[6].parse().unwrap(),
                f[7].parse().unwrap(),
                f[8].parse().unwrap(),
            );
            let u = &w.units[slot];
            if orders == 12 {
                assert_eq!(result, GoHome::Going((gx as u16, gy as u16)), "{line}");
                assert_eq!(
                    (u.orders, u.goto),
                    (12, Some((gx as u16, gy as u16))),
                    "{line}"
                );
                going += 1;
            } else if skips == 1 {
                assert_eq!(result, GoHome::Skipped, "{line}");
                assert_eq!(u.moves_left, 0, "{line}");
                skipped += 1;
            } else {
                assert_eq!(result, GoHome::Nothing, "{line}");
                assert_eq!(
                    (u.orders, u.goto, u.moves_left),
                    (0xff, None, before),
                    "{line}"
                );
                nothing += 1;
                // Only a human civ's rules refuse: by the fuel budget (the
                // AI's unit would go) or by standing on an airbase (it would
                // skip).
                match as_ai.go_home(&rules, slot) {
                    GoHome::Going(_) => out_of_fuel += 1,
                    GoHome::Skipped => on_airbase += 1,
                    GoHome::Nothing => {}
                }
            }
            aloft_going += usize::from(
                orders == 12
                    && rules.unit_range(typ).unwrap_or(0) != 0
                    && w.is_human(w.units[slot].owner),
            );
        }
        assert_eq!((going, skipped, nothing), (465, 70, 465));
        assert_eq!((out_of_fuel, on_airbase, aloft_going), (203, 93, 79));
    }

    /// #803: whose units stand on an airbase is asked of the live units once the game asks for it; the
    /// tile's own bit is stale either way here.
    #[test]
    fn an_airbase_is_held_by_the_live_units() {
        let rules = tot_kit::parse_rules(
            "@COSMIC\n3\n\n@UNITS\nFighter,nil,1,10,1,4,3,2,2,8,0,3,nil,000000000000000\n",
        );
        let base = crate::boot(&crate::tests_support::synthetic_save(), 1);
        let i = base.map.stored_index(6, 2).unwrap();
        let going = |asked: bool, bit: u8, rival: (u16, u16), dead: bool| {
            let mut w = base.clone();
            w.human_mask = 1 << 1;
            w.cities.clear();
            w.map.terrain[i] = 2;
            w.map.improvements[i] = 0x42 | bit;
            w.map.owner[i] = if bit == 0 { 1 } else { 2 };
            let mut u = w.units[0].clone();
            (u.id, u.type_id, u.owner, u.x, u.y) = (1, 0, 1, 2, 2);
            (u.orders, u.moves_left, u.work) = (0xff, 30, 0);
            let mut other = u.clone();
            (other.id, other.owner) = (if dead { 0 } else { 2 }, 2);
            (other.x, other.y) = rival;
            w.units = vec![u, other].into();
            w.long_moves.see_live_units(1, asked);
            let stored = (w.map.improvements.clone(), w.map.owner.clone());
            let went = w.go_home(&rules, 0) == GoHome::Going((6, 2));
            assert_eq!((&w.map.improvements, &w.map.owner), (&stored.0, &stored.1));
            went
        };
        assert!(
            going(false, 0, (6, 2), false),
            "a stale bit hides the rival"
        );
        assert!(!going(true, 0, (6, 2), false));
        assert!(going(true, 0, (6, 2), true), "a removed unit's record");
        let mut w = base.clone();
        w.long_moves.see_live_units(1, true);
        w.human_mask = 0;
        assert!(
            !w.asks_live_units(1),
            "a computer civ's units have their own way"
        );
        assert!(
            !going(false, 1, (0, 0), false),
            "a stale bit shows one that left"
        );
        assert!(going(true, 1, (0, 0), false));
    }
}
