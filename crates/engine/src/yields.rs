//! Tile yields (T1-4, v0.4.0): food, shields and trade of one city tile,
//! decoded from the original's tile-yield function (`civ2.bak` `0x4c22a7`,
//! `(city, radius index, kind)`); evidence §T1-4 tile yields.
//!
//! **Native check:** all 3,276 per-radius triples match original execution
//! on standard and FallRome contexts; 312 fixed/auto-worker city-total
//! recomputations match too (evidence §Native workers and combined city totals).
//! Saved prior totals can be stale, including two FallRome food values and
//! Aventicum's shield count.
//!
//! The record's shields and trade are stored *after* waste, corruption and
//! building multipliers. `city_output` applies those decoded stages,
//! including capital connections and recurring trade-route arrows.
//!
//! Not modelled: the network-game doubling branch (`0x607652`/`0x6031bc`,
//! off in single-player games), and AI side effects the function triggers
//! (`0x4c2943`, `0x4c2a7b`) that do not change the yield.

use tot_kit::Rules;

use crate::movement::OCEAN_TERRAIN;
use crate::{City, WorldState};

/// City radius, doubled-x diamond offsets; index 20 is the centre
/// (`0x5d1620` dx / `0x5d1650` dy).
pub const RADIUS_DX: [i32; 21] = [
    1, 2, 1, 0, -1, -2, -1, 0, 2, 2, -2, -2, 1, 3, 3, 1, -1, -3, -3, -1, 0,
];
pub const RADIUS_DY: [i32; 21] = [
    -1, 0, 1, 2, 1, 0, -1, -2, -2, 2, 2, -2, -3, -1, 1, 3, 3, 1, -1, -3, 0,
];
pub const CENTRE: usize = 20;

/// Yield kinds, as the original's `kind` argument.
pub const FOOD: usize = 0;
pub const SHIELDS: usize = 1;
pub const TRADE: usize = 2;

const GRASSLAND: u8 = 2;
// improvement / wonder / advance ids the yield code tests
const SUPERMARKET: usize = 0x18;
const SUPERHIGHWAYS: usize = 0x19;
const HARBOUR: usize = 0x1e;
const OFFSHORE_PLATFORM: usize = 0x1f;
const COLOSSUS: usize = 2;
const KING_RICHARDS: usize = 8;
const RAILROAD_TECH: usize = 0x43;

/// Special resource on a land tile (`0x5707a6`): 0 none, 1 or 2 = the
/// terrain's first or second special (@TERRAIN rows 11+t / 22+t).
/// Byte +0 bit `0x40` suppresses it; grassland has none (its shield is
/// [`grassland_shield`]).
pub fn special(seed: u16, terrain_byte: u8, x: i32, y: i32) -> usize {
    if terrain_byte & 0x40 != 0 || terrain_byte & 0x0F == GRASSLAND {
        return 0;
    }
    let a = (x + y) >> 1;
    let b = x - a;
    let v = seed as i32 + 11 * (a >> 2) + 13 * (b >> 2);
    if (a & 3) + 4 * (b & 3) != v & 15 {
        return 0;
    }
    let k = 1 << ((seed >> 4) & 3);
    if a & k == b & k {
        2
    } else {
        1
    }
}

/// Grassland yields its shield only here (`0x4095b0`).
pub fn grassland_shield(x: i32, y: i32) -> bool {
    let a = (x + y) >> 1;
    (-x - a) & 2 == 0
}

impl WorldState {
    pub(crate) fn civ_has_tech(&self, civ: u8, tech: usize) -> bool {
        civ > 0
            && self
                .techs
                .get(civ as usize)
                .and_then(|t| t.get(tech >> 3))
                .is_some_and(|b| b >> (tech & 7) & 1 != 0)
    }

    fn wonder_in(&self, rules: &Rules, wonder: usize, city_idx: usize) -> bool {
        self.wonders
            .get(wonder)
            .is_some_and(|&c| c == city_idx as i16)
            && self.active_wonder_city(rules, wonder) == Some(city_idx)
    }

    /// Food, shields and trade of radius tile `k` of city `city_idx`.
    pub fn tile_yield(&self, rules: &Rules, city_idx: usize, k: usize) -> [i32; 3] {
        let Some(city) = self.cities.get(city_idx) else {
            return [0; 3];
        };
        let w2 = 2 * self.map.stored_w as i32;
        let x = (city.x as i32 + RADIUS_DX[k]).rem_euclid(w2.max(1));
        let y = city.y as i32 + RADIUS_DY[k];
        if y < 0 || y >= self.map.stored_h as i32 {
            return [0; 3];
        }
        let Some(i) = self.map.stored_index(x as u16, y as u16) else {
            return [0; 3];
        };
        let terrain = self.map.terrain[i];
        let byte0 = terrain
            | if self.map.special[i] { 0x40 } else { 0 }
            | if self.map.river[i] { 0x80 } else { 0 };
        let row = special(self.map.resource_seed, byte0, x, y) * 11 + terrain as usize;
        let t = terrain as usize;
        let f = self.map.improvements[i];
        let centre = f & 0xC2 == 2;
        let civ = (city.owner & 0x0F) as u8;
        let gov = self.governments.get(civ as usize).copied().unwrap_or(0);
        let celebrating = city.flags & 2 != 0;
        let irr = rules.irrigation_bonus(t).unwrap_or(0);
        let mine = rules.mine_bonus(t).unwrap_or(0);
        let mut out = [0; 3];
        for (kind, o) in out.iter_mut().enumerate() {
            let mut v = rules.terrain_yield(row, kind).unwrap_or(0);
            if terrain == OCEAN_TERRAIN {
                v += match kind {
                    FOOD => city.has_building(HARBOUR) as i32,
                    SHIELDS => city.has_building(OFFSHORE_PLATFORM) as i32,
                    _ => self.wonder_in(rules, COLOSSUS, city_idx) as i32,
                };
            } else if kind == FOOD {
                if f & 0x04 != 0 || centre {
                    v += irr;
                    if city.has_building(SUPERMARKET) && (f & 0x08 != 0 || centre) {
                        v += v / 2;
                    }
                }
            } else if kind == SHIELDS {
                if f & 0x0C == 0x08 || (centre && irr == 0) {
                    v += mine;
                }
                if terrain == GRASSLAND && !grassland_shield(x, y) {
                    v = 0;
                }
                if k == CENTRE && v == 0 {
                    v = 1;
                }
            } else {
                if byte0 & 0x80 != 0 {
                    v += 1;
                }
                if (f & 0x10 != 0 || centre) && (terrain <= GRASSLAND || v != 0) {
                    v += 1;
                }
                if v != 0 && self.wonder_in(rules, COLOSSUS, city_idx) {
                    v += 1;
                }
            }
            if kind == SHIELDS && self.wonder_in(rules, KING_RICHARDS, city_idx) {
                v += 1;
            }
            if kind == SHIELDS
                && (f & 0x20 != 0 || (centre && self.civ_has_tech(civ, RAILROAD_TECH)))
            {
                v += v / 2;
            }
            if v > 2 && !celebrating && gov <= 1 {
                v -= 1;
            }
            if v != 0 && kind == TRADE && gov >= if celebrating { 2 } else { 5 } {
                v += 1;
            }
            if kind == TRADE && (f & 0x10 != 0 || centre) && city.has_building(SUPERHIGHWAYS) {
                v += v / 2;
            }
            if f & 0x82 == 0x80 {
                v = (v + 1) >> 1;
            }
            *o = v.max(0);
        }
        out
    }

    /// Sum of [`WorldState::tile_yield`] over the city's worked tiles.
    pub fn worked_yield(&self, rules: &Rules, city_idx: usize) -> [i32; 3] {
        let worked = self.cities.get(city_idx).map_or(0, |c: &City| c.worked);
        (0..21)
            .filter(|&k| worked >> k & 1 != 0)
            .map(|k| self.tile_yield(rules, city_idx, k))
            .fold([0; 3], |a, y| [a[0] + y[0], a[1] + y[1], a[2] + y[2]])
    }
}

/// A city's output after the city-totals stage (`0x4c45ff`), as far as
/// it is decoded. Evidence §T1-4 city totals.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct CityOutput {
    pub food: i32,
    /// Shields after the production multipliers and waste.
    pub shields: i32,
    /// Trade including recurring route arrows, after final corruption.
    pub trade: i32,
    pub corruption: i32,
    pub waste: i32,
}

const PALACE: usize = 1;
const COURTHOUSE: usize = 7;
const FACTORY: usize = 15;
const MFG_PLANT: usize = 16;
const POWER_PLANTS: [usize; 4] = [19, 20, 21, 29];
const HOOVER_DAM: usize = 22;
const COMMUNISM: u8 = 3;
const FUNDAMENTALISM: u8 = 4;
const DEMOCRACY: u8 = 6;

impl WorldState {
    /// Distance from city `idx` to its civ's capital (`0x4c13fe`): 0 in the
    /// city with the Palace, else the nearest same-civ Palace city, 32
    /// with none. Uses the placement distance metric (`0x566dad`).
    pub fn capital_distance(&self, idx: usize) -> i32 {
        let Some(c) = self.cities.get(idx) else {
            return 32;
        };
        if c.has_building(PALACE) {
            return 0;
        }
        let w2 = 2 * self.map.stored_w as i32;
        self.cities
            .iter()
            .filter(|o| o.owner == c.owner && o.has_building(PALACE))
            .map(|o| {
                crate::placement::diamond_distance(
                    w2,
                    self.game_flags & 0x8000 != 0,
                    c.x as i32,
                    c.y as i32,
                    o.x as i32,
                    o.y as i32,
                )
            })
            .fold(32, i32::min)
    }

    /// Another city of the civ of city `idx` has a Palace (`0x653880 >= 0` after `0x4c13fe`): the
    /// city's own does not count, nor a razed city's; one on another map does, and those are the
    /// dead slots with a map number ([`crate::boot`]).
    fn palace_elsewhere(&self, idx: usize) -> bool {
        let Some(c) = self.cities.get(idx) else {
            return false;
        };
        self.cities.iter().enumerate().any(|(i, o)| {
            i != idx
                && (o.city_id != 0 || o.map_id != 0)
                && o.owner == c.owner
                && o.has_building(PALACE)
        })
    }

    /// `0x4c35a2`: corruption (`waste == false`) or the waste base of
    /// `amount`. Non-communist: `amount·d·3 / (f·20)` with `d` the capital
    /// distance (capped at 16 for waste; under anarchy/despotism a human
    /// civ adds its difficulty level, clamped to 32) and
    /// `f = 4 + (g≥1)+(g≥2)+(g≥3)+(g≥5)` (`0x4c3551`, g = government +1
    /// while celebrating). Communism uses the @COSMIC "palace distance"
    /// value instead of `d` (not oracle-checked: no communist city in the
    /// corpus). Clamped to [0, amount]; a Courthouse or the Palace halves.
    pub fn corruption(&self, rules: &Rules, idx: usize, amount: i32, waste: bool) -> i32 {
        let Some(c) = self.cities.get(idx) else {
            return 0;
        };
        if amount <= 0 {
            return 0;
        }
        let civ = (c.owner & 0x0F) as usize;
        let gov = self.governments.get(civ).copied().unwrap_or(0);
        let g = gov as i32 + (c.flags & 2 != 0) as i32;
        let f = 4 + (g >= 1) as i32 + (g >= 2) as i32 + (g >= 3) as i32 + (g >= 5) as i32;
        let d = if gov == COMMUNISM {
            rules.cosmic_row(16).unwrap_or(0) as i32
        } else {
            let mut d = self.capital_distance(idx);
            if waste {
                d = d.min(16);
            }
            if g <= 1 && d != 0 && self.human_mask >> civ & 1 != 0 {
                d = (self.difficulty as i32 + d).clamp(0, 32);
            }
            d
        };
        let mut v = (amount * d * 3 / (f * 20)).clamp(0, amount);
        if c.has_building(COURTHOUSE) || c.has_building(PALACE) {
            v >>= 1;
        }
        v
    }

    /// Shields city `idx` pays for its units (`0x4c19e0` / `0x4c18af`).
    /// Units count when alive, owned by the city's civ, homed here, and
    /// of a Rules role below 6 (diplomacy/trade units are free). The n-th
    /// counted unit costs a shield once n exceeds the government's free
    /// allowance:
    /// - anarchy, despotism: the city size;
    /// - monarchy, communism, fundamentalism: @COSMIC rows 13/14/15;
    /// - republic, democracy: none.
    ///
    /// Fundamentalism exempts type flag `+5 & 0x08` (Rules bit 11).
    /// Exempt units still consume an ordinal in the free-unit allowance.
    pub fn unit_support(&self, rules: &Rules, idx: usize) -> i32 {
        let Some(c) = self.cities.get(idx) else {
            return 0;
        };
        let civ = (c.owner & 0x0F) as u8;
        let gov = self.governments.get(civ as usize).copied().unwrap_or(0);
        let free = std::array::from_fn(|k| rules.cosmic_row(13 + k).unwrap_or(0) as i32);
        let mut n = 0;
        let mut support = 0;
        for u in &self.units {
            if u.id == 0 || u.owner != civ || u.home as usize != idx {
                continue;
            }
            if rules.unit_role(u.type_id as usize).unwrap_or(0) >= 6 {
                continue;
            }
            n += 1;
            support += crate::support::unit_cost(
                gov,
                c.size as u8 as i8 as i32,
                free,
                n,
                rules.unit_flags(u.type_id as usize).unwrap_or(0) & 0x800 != 0,
            );
        }
        support
    }

    /// Food, shields and trade of city `idx` after the decoded city-totals
    /// stages.
    ///
    /// Oracle-checked against game-written records:
    /// - trade after corruption: exact in 145/145 ROMFALL cities without
    ///   trade routes and 10/10 standard-game cities;
    /// - shields after multipliers, unit support and waste: 145/146 and
    ///   10/10.
    ///
    /// Recurring routes use partner cities' cached pre-route trade.
    pub fn city_output(&self, rules: &Rules, idx: usize) -> CityOutput {
        let Some(c) = self.cities.get(idx) else {
            return CityOutput::default();
        };
        let [food, tile_shields, trade] = self.worked_yield(rules, idx);
        let food = food + self.food_route_balance(idx);
        let civ = (c.owner & 0x0F) as u8;
        let gov = self.governments.get(civ as usize).copied().unwrap_or(0);
        let route_arrows = if c.route_count > 0 {
            self.trade_route_income(rules, idx, self.pre_route_trade(rules, idx))
                .iter()
                .sum::<i32>()
        } else {
            0
        };
        let trade = trade + route_arrows;
        let corruption = if gov == FUNDAMENTALISM || gov == DEMOCRACY {
            0
        } else {
            self.corruption(rules, idx, trade, false)
        };
        // production multipliers (0x4c3919)
        let q = 2 * c.has_building(FACTORY) as i32 + 2 * c.has_building(MFG_PLANT) as i32;
        let powered = POWER_PLANTS.iter().any(|&b| c.has_building(b))
            || self.has_active_wonder(rules, civ, HOOVER_DAM);
        let p = if powered { 2.min(q) } else { 0 };
        let mut shields = tile_shields + tile_shields * p / 4 + tile_shields * q / 4;
        // waste
        let support = self.unit_support(rules, idx);
        // 0x4c3c9e..0x4c3d17: no waste for civ 0 and two governments, nor in a city that builds a
        // Palace (item -1) while no other city of its civ has one.
        let first_palace = c.building == -(PALACE as i8) && !self.palace_elsewhere(idx);
        let mut waste = if civ == 0 || gov == FUNDAMENTALISM || gov == DEMOCRACY || first_palace {
            0
        } else {
            self.corruption(rules, idx, shields - support, true)
        };
        if waste > 0 {
            let conn = self.capital_connection(rules, idx);
            waste = waste * (3 - conn) / 3;
            waste /= (gov as i32 >> 1) + 1;
            waste = waste.clamp(0, shields);
        }
        shields -= waste;
        CityOutput {
            food,
            shields,
            trade: trade - corruption,
            corruption,
            waste,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `tools/palace_waste_check.py`: 1,000 native city totals on authored worlds, with the
    /// waste a city that builds the only Palace does not pay (#804).
    #[test]
    fn native_palace_waste_vectors() {
        let rules = tot_kit::parse_rules(include_str!(
            "../../../docs/evidence/palace-waste-rules.txt"
        ));
        let base = crate::boot(&crate::tests_support::synthetic_save(), 1);
        let (city0, unit0) = (base.cities[0].clone(), base.units[0].clone());
        let (mut exempt, mut wasted, mut two_palaces, mut mismatches) = (0, 0, 0, Vec::new());
        for line in include_str!("../../../docs/evidence/palace-waste-vectors.txt")
            .lines()
            .filter(|l| !l.starts_with('#'))
        {
            let f: Vec<&str> = line.split(' ').collect();
            let int = |t: &str| t.parse::<i64>().unwrap();
            let rows = |t: &str| -> Vec<Vec<i64>> {
                t.split('+')
                    .filter(|r| *r != "-")
                    .map(|r| r.split(',').map(int).collect())
                    .collect()
            };
            let (w, h) = (10, 16);
            let hex = |k: usize, n: usize| u8::from_str_radix(&f[8][k..k + n], 16).unwrap();
            let improvements: Vec<u8> = (0..w * h).map(|i| hex(3 * i + 1, 2)).collect();
            let mut world = base.clone();
            (world.human_mask, world.difficulty) = (int(f[0]) as u8, int(f[1]) as u8);
            world.game_flags = if f[2] == "1" { 0x8000 } else { 0 };
            world.governments = std::array::from_fn(|c| rows(f[5])[0][c] as u8);
            world.techs = [[0; 13]; 8];
            for civ in 0..8 {
                world.techs[civ][RAILROAD_TECH / 8] =
                    (int(f[4]) as u8 >> civ & 1) << (RAILROAD_TECH % 8);
            }
            world.diplomacy = [[0; 8]; 8];
            world.wonders = [-1; 28];
            let split = f[3] == "1";
            let mut owner = vec![15; w * h];
            world.cities = rows(f[6])
                .iter()
                .enumerate()
                .map(|(i, c)| {
                    let mut city = city0.clone();
                    (city.x, city.y, city.map_id) = (c[0] as u16, c[1] as u16, c[2] as u16);
                    // As `boot` has it: a city on another map is a dead slot of the engine.
                    let here = c[3] == 1 && c[2] == 0;
                    city.city_id = if here { i as u32 + 1 } else { 0 };
                    (city.owner, city.size, city.flags) = (c[4] as u16, c[5] as u16, c[6] as u32);
                    city.buildings = std::array::from_fn(|k| (c[7] >> (8 * k)) as u8);
                    (city.building, city.worked) = (c[8] as i8, c[9] as u32);
                    (city.specialists, city.route_count) = (0, 0);
                    if here {
                        owner[c[1] as usize * w + c[0] as usize / 2] = c[4] as u8;
                    }
                    city
                })
                .collect();
            world.units = rows(f[7])
                .iter()
                .enumerate()
                .map(|(i, u)| {
                    let mut unit = unit0.clone();
                    (unit.type_id, unit.owner, unit.home) = (u[0] as u8, u[1] as u8, u[2] as u8);
                    unit.id = if u[3] == 1 { i as u32 + 1 } else { 0 };
                    let home = &world.cities[u[2] as usize];
                    (unit.x, unit.y, unit.stack_pos) = (home.x, home.y, i as u16);
                    unit
                })
                .collect();
            world.map = crate::MapState {
                stored_w: w,
                stored_h: h,
                terrain: (0..w * h).map(|i| hex(3 * i, 1)).collect(),
                landmass: (0..w * h)
                    .map(|i| 1 + u8::from(split && i % w >= w / 2))
                    .collect(),
                landmass_values: vec![100; 256],
                landmass_sizes: Vec::new(),
                site_bits: vec![0; w * h],
                fertility: vec![0; w * h],
                special: vec![true; w * h],
                river: vec![false; w * h],
                road: improvements.iter().map(|b| b & 0x10 != 0).collect(),
                rail: improvements.iter().map(|b| b & 0x20 != 0).collect(),
                improvements,
                visible: vec![0; w * h],
                known_improvements: std::array::from_fn(|_| vec![0; w * h]),
                owner,
                resource_seed: 0,
                huts_enabled: false,
            };
            let out = world.city_output(&rules, 0);
            let got = [
                i64::from(world.unit_support(&rules, 0)),
                i64::from(out.waste),
                i64::from(out.shields),
            ];
            let want = [int(f[13]), int(f[14]), int(f[15])];
            assert_eq!(
                i64::from(world.palace_elsewhere(0)),
                i64::from(int(f[10]) >= 0),
                "{line}"
            );
            // Not this rule: with two Palaces in one civ, the original takes the connection of a
            // city with its own from the other one (`0x4c1771`), `capital_connection` from itself.
            // Only Communism charges waste there.
            let city = &world.cities[0];
            if city.has_building(PALACE)
                && world.palace_elsewhere(0)
                && world.governments[usize::from(city.owner)] == COMMUNISM
            {
                two_palaces += 1;
            } else if got != want {
                mismatches.push(format!("engine {got:?}, original {want:?}: {line}"));
            }
            wasted += usize::from(want[1] > 0);
            exempt += usize::from(world.cities[0].building == -1 && int(f[10]) < 0);
        }
        assert!(exempt > 200 && wasted > 300, "{exempt} {wasted}");
        assert!(two_palaces < 10, "{two_palaces}");
        assert!(
            mismatches.is_empty(),
            "{} mismatches, the first: {}",
            mismatches.len(),
            mismatches.join("\n")
        );
    }
}
