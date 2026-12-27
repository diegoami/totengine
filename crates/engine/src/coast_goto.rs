//! The AI's "go to the coast beside a target" routine `0x505b6f(unit, arg, x, y)` and its go-to
//! orders `0x505b1f(unit, arg, x, y)` (#560, #561, #114), from the unpatched `civ2.bak` routines
//! executed by `tools/coast_goto_check.py` (`docs/evidence/coast-goto*`, evidence README §Coast go-to).
//!
//! For a ship whose target tile is on land, the first of the twenty tiles around the target (the table
//! `0x5d1620`/`0x5d1650`, [`crate::go_home::AIRBASE_SEARCH`]'s first twenty) that is on the map, **ocean**, one
//! the unit's type may stand on (`0x57073a`: the landing table does not hold -2 for the terrain, or the
//! type's `@UNITS_ADVANCED` field G has bit `0x10`: under the engine's ocean-only policy, only such
//! types), on the unit's own landmass and has a land neighbour of the target's landmass that is not a
//! city and not "-2" in the landing table, replaces the target. Then the unit gets go-to orders: orders `0xc`,
//! byte `+0xe` = `arg`, the destination words `+0x14`/`+0x16`.

use crate::go_home::AIRBASE_SEARCH;
use crate::site::SiteMap;
use crate::WorldState;
use tot_kit::Rules;

/// `@UNITS_ADVANCED` field G bit: the type may stand on any terrain (`0x57073a`).
pub const STANDS_ANYWHERE: u8 = 0x10;
/// The go-to orders byte.
pub const GOTO_ORDERS: u8 = 0x0C;

/// What `0x505b6f` did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CoastGoto {
    /// The destination it gave the unit.
    pub target: (i32, i32),
    /// The unit's byte `+0xe` afterwards.
    pub byte_e: u8,
}

impl WorldState {
    /// `0x505b6f(unit, arg, x, y)`: see the module documentation. The unit's orders and Go To
    /// destination change as `0x505b1f` writes them.
    pub fn coast_goto(&mut self, rules: &Rules, unit: usize, arg: u8, x: i32, y: i32) -> CoastGoto {
        let u = &self.units[unit];
        let t = usize::from(u.type_id);
        let mut sites = SiteMap::from_world(self);
        for (map, landing) in sites.landing.iter_mut().enumerate() {
            let closed = crate::terrain_work::closed_terrains(rules, map);
            *landing = std::array::from_fn(|t| if closed >> t & 1 != 0 { -2 } else { -1 });
        }
        let own_landmass = sites.landmass(i32::from(u.x), i32::from(u.y), 0);
        let target_landmass = sites.landmass(x, y, 0);
        let anywhere = rules.unit_advanced_flags(t) & STANDS_ANYWHERE != 0;
        let mut target = (x, y);
        'tiles: for &(dx, dy) in &AIRBASE_SEARCH[..20] {
            let (tx, ty) = (self.wrap_x(x + dx), y + dy);
            if !sites.inside(tx, ty) || !sites.is_ocean(tx, ty, 0) {
                continue;
            }
            // `0x57073a`: landable unless the landing table says -2 for the terrain.
            if !(anywhere || !sites.site_c(tx, ty, 0)) || sites.landmass(tx, ty, 0) != own_landmass
            {
                continue;
            }
            let mut found = false;
            for &(ex, ey) in &AIRBASE_SEARCH[..8] {
                let (nx, ny) = (self.wrap_x(tx + ex), ty + ey);
                if sites.inside(nx, ny)
                    && !sites.is_ocean(nx, ny, 0)
                    && !sites.site_c(nx, ny, 0)
                    && sites.landmass(nx, ny, 0) == target_landmass
                    && sites.city_owner(nx, ny, 0) < 0
                {
                    found = true;
                }
            }
            if found {
                target = (tx, ty);
                break 'tiles;
            }
        }
        // `0x505b1f`.
        let unit = &mut self.units[unit];
        unit.orders = GOTO_ORDERS;
        unit.goto = Some((target.0 as u16, target.1 as u16));
        CoastGoto {
            target,
            byte_e: arg,
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::pathfinder::tests::{list, numbers};
    use crate::unit_ai::tests::build_world;

    #[test]
    fn native_coast_goto_vectors() {
        let base = crate::boot(&crate::tests_support::synthetic_save(), 1);
        let mut moved = 0usize;
        for line in include_str!("../../../docs/evidence/coast-goto-vectors.txt")
            .lines()
            .filter(|l| !l.starts_with('#') && !l.is_empty())
        {
            let f: Vec<&str> = line.split_whitespace().collect();
            assert_eq!(f.len(), 9, "{}", &line[..60]);
            let slot: usize = f[1].parse().unwrap();
            let mut w = build_world(
                &base,
                f[4],
                f[3],
                f[2],
                slot,
                f[5].parse().unwrap(),
                0xFF,
                0,
                0,
                false,
            );
            for (i, t) in f[4].split(',').enumerate() {
                w.map.landmass[i] = u8::from_str_radix(&t[4..5], 16).unwrap();
            }
            // Rules: the advanced flags per type.
            let adv: Vec<Vec<i64>> = list(f[0]).iter().map(|t| numbers(t)).collect();
            let mut text = String::from("@COSMIC\n3 ; Road movement multiplier\n\n@UNITS\n");
            let mut advanced = String::from("@UNITS_ADVANCED\n");
            for id in 0..50i64 {
                text += &format!("Unit{id},nil,0,1,0,1a,1d,1h,1f,1,0,0,nil,000000000000000\n");
                let flag = adv.iter().find(|t| t[0] == id).map_or(0, |t| t[1]);
                advanced += &format!("11111111,0,0,0,0,0,{flag:08b}\n");
            }
            text += "\n@TERRAIN\n";
            for terrain in 0..11 {
                // The probe closed the ocean in the landing table.
                let closed = if terrain == 10 { "yes" } else { "no" };
                text += &format!("T,1,1,0,0,0,no,0,0,0,no,0,0,0,no,{closed}\n");
            }
            text += "\n";
            text += &advanced;
            let rules = tot_kit::parse_rules(&text);
            let args = numbers(f[6]);
            let got = w.coast_goto(&rules, slot, args[0] as u8, args[1] as i32, args[2] as i32);
            let after: Vec<i64> = f[8].split(',').map(|v| v.parse().unwrap()).collect();
            assert_eq!(
                u64::from(w.units[slot].orders),
                after[0] as u64,
                "orders\n{}",
                &line[..80]
            );
            assert_eq!(i64::from(got.byte_e), after[1], "byte e");
            assert_eq!(
                (got.target.0 as i64, got.target.1 as i64),
                (after[2], after[3]),
                "target\n{}",
                &line[..80]
            );
            moved += usize::from(got.target != (args[1] as i32, args[2] as i32));
        }
        eprintln!("moved {moved}");
    }
}
