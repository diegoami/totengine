//! Turn-start unit upkeep (#564): healing and helicopter attrition, from the
//! unpatched `civ2.bak` per-civ unit pass `0x471cdf`
//! (`tools/unit_upkeep_check.py`, `docs/evidence/unit-upkeep*`).
//!
//! A civ's turn start (`0x4725c8`) runs the pass just before the civ's city
//! pass. For every live unit of the civ, in slot order, it clears the
//! record's "tried to move" flag ([`crate::Unit::moved`], `0x40`) and its
//! "dropped this turn" flag ([`crate::Unit::paradropped`], `0x10`, #564), and
//! then:
//!
//! * a unit that moved, of a range-0 air type (a helicopter) without
//!   `@UNITS_ADVANCED` flag `0x04`, outside a city loses a tenth of its hit
//!   points; this never destroys it (damage stays below its hit points);
//! * a damaged unit that did not move heals. The base is 1, plus 1 on a
//!   fortress; a land unit within distance 3 of its civ's nearest city gets
//!   1 more, and 1 more again if that city has Barracks. In the city itself
//!   the amount doubles, and doubles again with the building for its domain
//!   (Barracks, Airport, Port Facility). The result is multiplied by a tenth
//!   of the unit's hit points. With that building in the city, or for an
//!   air unit on an airbase owned by a civ other than the barbarians, the
//!   unit heals completely;
//! * a unit healed to full under sentry orders wakes up, unless it is a
//!   land unit at sea (aboard a ship).
//!
//! The "nearest city" is the original's `0x42ffcc` with a landmass filter
//! that never applies: the last city slot of the civ at the least diamond
//! distance (`0x566dad`); the distance used is then `0x566c40` (wrapped
//! Manhattan / 2), or 9999 when the civ has no city.
//!
//! The move routine also heals a unit that rests in an allied city and
//! clears its flag (`0x54d1ca`..`0x54d2bd`); alliances are outside this
//! slice.

use crate::WorldState;
use tot_kit::Rules;

/// Unit record flag `0x40`: the unit tried to move this turn.
pub const MOVED: u16 = 0x40;
/// Improvement numbers of the buildings that double healing (`0x43002e`).
pub const BARRACKS: usize = 2;
pub const AIRPORT: usize = 32;
pub const PORT_FACILITY: usize = 34;
/// `@UNITS_ADVANCED` flag `0x04`: a range-0 air unit keeps its hit points
/// outside cities (type byte `+0x24`).
pub const ADVANCED_NO_ATTRITION: u8 = 0x04;
const SENTRY: u8 = 3;
const NO_CITY: i32 = 9999;

impl WorldState {
    /// The nearest city of `civ` for healing (`0x42ffcc`), with its
    /// `0x566c40` distance; `None` when the civ has no city on the map.
    fn upkeep_city(&self, civ: u8, x: u16, y: u16) -> Option<(usize, i32)> {
        let w2 = 2 * self.map.stored_w as i32;
        let flat = self.game_flags & 0x8000 != 0;
        let mut best: Option<(usize, i32)> = None;
        for (i, c) in self.cities.iter().enumerate() {
            let here = crate::several_maps::same_map(c.y, y);
            if c.city_id == 0 || c.map_id != 0 || !here || c.owner & 0xFF != u16::from(civ) {
                continue;
            }
            let d = crate::placement::diamond_distance(
                w2, flat, x as i32, y as i32, c.x as i32, c.y as i32,
            );
            // `cmp best, d; jl skip`: ties go to the later slot.
            if best.is_none_or(|(_, b)| d <= b) {
                best = Some((i, d));
            }
        }
        best.map(|(i, _)| {
            let c = &self.cities[i];
            let mut dx = (x as i32 - c.x as i32).abs();
            if !flat && w2 / 2 < dx {
                dx = w2 - dx;
            }
            (i, (dx + (y as i32 - c.y as i32).abs()) >> 1)
        })
    }

    /// The owner's turn-start unit upkeep (`0x471cdf`); see the module docs.
    pub(crate) fn unit_upkeep(&mut self, rules: &Rules, civ: u8) {
        for i in 0..self.units.len() {
            let u = &self.units[i];
            if u.id == 0 || u.owner != civ {
                continue;
            }
            let (t, x, y) = (usize::from(u.type_id), u.x, u.y);
            let moved = std::mem::take(&mut self.units[i].moved);
            // The same `and 0xffaf` clears the paradrop flag `0x10` too.
            self.units[i].paradropped = false;
            let domain = rules.unit_domain(t).unwrap_or(0);
            // `0x568d14`: the type's hit points byte (h·10), sign-extended.
            let hp = i32::from((rules.unit_hits(t).unwrap_or(1) * 10) as u8 as i8);
            let tile = self.map.stored_index(x, y);
            let improvements = tile.map_or(0, |k| self.map.improvements[k]);
            let damage = i32::from(self.units[i].damage);
            if moved {
                if domain == crate::air::DOMAIN_AIR
                    && rules.unit_range(t).unwrap_or(0) == 0
                    && improvements & 0x82 != 0x02
                    && rules.unit_advanced_flags(t) & ADVANCED_NO_ATTRITION == 0
                {
                    // `0x566a30(v, 0, hp - 1)`: min(max(v, 0), hp - 1).
                    let worn = (damage + hp / 10).max(0).min(hp - 1);
                    self.units[i].damage = worn as u8;
                }
                continue;
            }
            if damage == 0 {
                continue;
            }
            let mut heal = 1;
            let near = self.upkeep_city(civ, x, y);
            let distance = near.map_or(NO_CITY, |(_, d)| d);
            let has = |b: usize| near.is_some_and(|(c, _)| self.cities[c].has_building(b));
            if improvements & 0x42 == 0x40 {
                heal += 1;
            }
            if distance <= 3 && domain == 0 {
                heal += 1;
                if has(BARRACKS) {
                    heal += 1;
                }
            }
            let mut full = false;
            if distance == 0 {
                let building = match domain {
                    0 => Some(BARRACKS),
                    1 => Some(AIRPORT),
                    2 => Some(PORT_FACILITY),
                    _ => None,
                };
                if building.is_some_and(has) {
                    full = true;
                    heal <<= 1;
                }
                heal <<= 1;
            }
            heal *= hp / 10;
            if full {
                heal = damage;
            }
            if domain == crate::air::DOMAIN_AIR && self.airbase_owner(x, y).is_some_and(|o| o > 0) {
                heal = damage;
            }
            let left = damage - damage.min(heal);
            self.units[i].damage = left as u8;
            if left == 0 && self.units[i].orders == SENTRY {
                let at_sea = tile.is_some_and(|k| self.map.terrain[k] & 0x0F == 10);
                if domain != 0 || !at_sea {
                    self.units[i].orders = crate::unit_orders::NONE;
                }
            }
        }
    }

    /// The owner of an airbase tile (`0x5704a5`): `None` when the tile has
    /// no airbase or no owner (nibble 15).
    fn airbase_owner(&self, x: u16, y: u16) -> Option<u8> {
        let k = self.map.stored_index(x, y)?;
        let owner = self.map.owner[k] & 0x0F;
        (self.map.improvements[k] & crate::air::AIRBASE == crate::air::AIRBASE && owner != 0x0F)
            .then_some(owner)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Probe unit types of `tools/unit_upkeep_check.py`: (id, domain, range,
    /// hit points, `@UNITS_ADVANCED` flags).
    const TYPES: [(u8, u8, u32, u32, u8); 10] = [
        (20, 0, 0, 1, 0),
        (22, 0, 0, 2, 0),
        (24, 0, 0, 3, 4),
        (30, 2, 0, 2, 0),
        (31, 2, 0, 4, 0),
        (40, 1, 1, 2, 0),
        (41, 1, 2, 2, 0),
        (42, 1, 0, 2, 0),
        (43, 1, 0, 3, 0),
        (46, 1, 0, 2, 4),
    ];

    fn rules() -> Rules {
        let mut text = String::from("@UNITS\n");
        let mut advanced = String::from("\n@UNITS_ADVANCED\n");
        for id in 0..50u8 {
            let t = TYPES
                .iter()
                .find(|t| t.0 == id)
                .copied()
                .unwrap_or((id, 0, 0, 1, 0));
            text += &format!(
                "Unit{id},nil,{},1,{},1a,1d,{}h,1f,1,0,1,nil,000000000000000\n",
                t.1, t.2, t.3
            );
            advanced += &format!("11111111,nil,nil,nil,nil,0,{:08b}\n", t.4);
        }
        tot_kit::parse_rules(&(text + &advanced))
    }

    fn fields(field: &str) -> Vec<Vec<&str>> {
        if field == "-" {
            return Vec::new();
        }
        field.split('+').map(|r| r.split(',').collect()).collect()
    }

    fn num(v: &str) -> i64 {
        v.parse().unwrap()
    }

    /// Every native vector of `0x471cdf` (#564), replayed through
    /// [`WorldState::unit_upkeep`]: each unit's flag `0x40` (the other
    /// flags are the probe's and pass through), damage and orders.
    #[test]
    fn native_unit_upkeep_vectors() {
        let base = crate::boot(&crate::tests_support::synthetic_save(), 1);
        let rules = rules();
        for (number, t) in TYPES.iter().enumerate() {
            assert_eq!(rules.unit_advanced_flags(usize::from(t.0)), t.4, "{number}");
            assert_eq!(rules.unit_range(usize::from(t.0)), Some(t.2), "{number}");
        }
        let (mut healed, mut worn, mut woke, mut cases) = (0, 0, 0, 0);
        for line in include_str!("../../../docs/evidence/unit-upkeep-vectors.txt")
            .lines()
            .filter(|l| !l.starts_with('#') && !l.is_empty())
        {
            let f: Vec<&str> = line.split_whitespace().collect();
            assert_eq!(f[4], "->");
            let civ: u8 = f[0].parse().unwrap();
            let mut w = base.clone();
            let n = 200;
            let index = |x: i64, y: i64| (y as usize) * 10 + x as usize / 2;
            let mut terrain = vec![10u8; n];
            let mut improvements = vec![0u8; n];
            let mut owner = vec![15u8; n];
            for r in fields(f[2]) {
                let k = index(num(r[0]), num(r[1]));
                terrain[k] = if r[2] == "o" {
                    10
                } else {
                    r[2].parse().unwrap()
                };
                improvements[k] = r[3].parse().unwrap();
                owner[k] = r[4].parse().unwrap();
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
            w.game_flags = 0x10;
            let template = w.cities[0].clone();
            w.cities = vec![template; 8];
            for c in &mut w.cities {
                c.city_id = 0;
            }
            for r in fields(f[1]) {
                let c = &mut w.cities[num(r[0]) as usize];
                (c.x, c.y, c.owner, c.map_id) =
                    (num(r[1]) as u16, num(r[2]) as u16, num(r[3]) as u16, 0);
                c.city_id = 901 + num(r[0]) as u32;
                c.buildings = [0; 5];
                if r[4] != "none" {
                    for b in r[4].split('.') {
                        let b: usize = b.parse().unwrap();
                        c.buildings[b >> 3] |= 1 << (b & 7);
                    }
                }
            }
            let mut unit = w.units[0].clone();
            unit.id = 0;
            w.units = vec![unit; 16].into();
            let before = fields(f[3]);
            for r in &before {
                let u = &mut w.units[num(r[0]) as usize];
                (u.type_id, u.owner, u.id) = (num(r[1]) as u8, num(r[2]) as u8, 100);
                (u.x, u.y) = (num(r[3]) as u16, num(r[4]) as u16);
                (u.moved, u.damage, u.orders) =
                    (num(r[5]) & 0x40 != 0, num(r[6]) as u8, num(r[7]) as u8);
            }
            w.unit_upkeep(&rules, civ);
            for (r, a) in before.iter().zip(fields(f[5])) {
                assert_eq!(r[0], a[0], "{line}");
                let u = &w.units[num(a[0]) as usize];
                assert_eq!(u.moved, num(a[1]) & 0x40 != 0, "moved: {line}");
                assert_eq!(i64::from(u.damage), num(a[2]), "damage: {line}");
                assert_eq!(i64::from(u.orders), num(a[3]), "orders: {line}");
                healed += i32::from(num(a[2]) < num(r[6]));
                worn += i32::from(num(a[2]) > num(r[6]));
                woke += i32::from(num(a[3]) != num(r[7]));
            }
            assert_eq!(f[6], "-", "no popups: {line}");
            cases += 1;
        }
        assert_eq!((cases, healed, worn, woke), (1000, 1794, 283, 123));
    }
}
