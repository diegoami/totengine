//! The supply/demand refresh `0x430232(city)` (#566, task #22): which three commodities a
//! city supplies (record bytes `+0x3d..`, [`crate::City::route_supply`]) and which three it
//! demands (`+0x40..`, [`crate::City::route_demand`]).
//!
//! Native-verified (`tools/supply_demand_check.py`, 1,500 contexts in
//! `docs/evidence/supply-demand-vectors.txt`, evidence §Supply and demand): both score
//! arrays and the final bytes match for every context.
//!
//! * **Gate.** It runs when the city's flag `0x20000` ([`crate::founding::CITY_REFRESH`]) is
//!   set, the debug byte `0x607657` is set (the engine has none) or `(turn + city) & 15 == 0`,
//!   and clears `0x20000`.
//! * **Inputs** ([`Context`], [`Radius`]): the terrain of the 21 radius squares (glacier
//!   counted as tundra; a special resource adds 3 to its terrain's count), rivers and roads
//!   among them, the city's size, position and slot, the civ's advance count, leader id and
//!   eleven advances, thirteen improvements, the wonder test `0x444a61(civ, 10)`, the city
//!   tile's landmass number and that landmass's tile count, and whether anyone knows advance
//!   14 (byte `0x6076e0`).
//! * **Scores** ([`scores`]): two sixteen-entry arrays of hand-tuned integer formulas,
//!   demand (`0x5e6e50`) and supply (`0x5e6f78`).
//! * **Choice** ([`choose`]): of each pair only the larger score survives (the smaller, when
//!   positive, becomes 0); both arrays are bubble sorted (`0x411d62`, stable) and the top
//!   three non-negative entries become the lists; a position hash may then replace the
//!   second demand and the second supply (commodities 14 and 15 need advances `0x25` and
//!   `0x3a`).
//! * **Carried supplies** ([`WorldState::refresh_supply_demand`]): supplies already carried on
//!   one of the city's routes or by a caravan homed in it (Rules role 7, its commodity
//!   `Unit::work`) are negated, and so is the demand the partner's route back carries.
//!
//! Engine policy: the road count starts at 0. Natively it is the stack slot `ebp-0x130`,
//! which the routine never initialises, so the original adds whatever its caller left there.
//! The landmass tile count is counted on the live map; the original reads its table
//! `0x61bca8` word `+0`.

use tot_kit::Rules;

use crate::yields::{RADIUS_DX, RADIUS_DY};
use crate::WorldState;

/// Advances the formulas test (`0x49c820`).
const TECH_05: usize = 0x05;
const TECH_0A: usize = 0x0a;
const TECH_10: usize = 0x10;
const TECH_16: usize = 0x16;
const TECH_17: usize = 0x17;
const TECH_25: usize = 0x25;
const TECH_27: usize = 0x27;
const TECH_30: usize = 0x30;
const TECH_3A: usize = 0x3a;
const TECH_41: usize = 0x41;
const TECH_46: usize = 0x46;
/// The advance whose known-by-anyone byte (`0x6076d2 + 14`) scales supply 14.
pub const OIL_ADVANCE: usize = 14;
/// The wonder `0x444a61(civ, 10)` tests.
pub const WONDER: usize = 10;
/// Rules role of the caravans whose commodity counts as carried.
const TRADE_ROLE: u8 = 7;

/// What the routine counts on the 21 radius squares (`0x4304aa..0x43060d`).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Radius {
    /// Squares per terrain (`0x5700ff`), +3 for a special resource (`0x5707a6`); glacier
    /// (7) is folded into tundra (6).
    pub terrain: [i32; 11],
    /// Squares with a river (tile byte +0 bit `0x80`).
    pub rivers: i32,
    /// Squares with a road (tile byte +1 bit `0x10`).
    pub roads: i32,
}

/// Everything else the formulas read.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Context {
    /// The city's slot (the A9 formula tests its bit 1).
    pub slot: usize,
    pub x: i32,
    pub y: i32,
    pub size: i32,
    /// Map width in doubled-x units (`0x6705a0`) and height (`0x6705a2`).
    pub map_w: i32,
    pub map_h: i32,
    /// The owner's advance count (civ byte `+0x10`).
    pub advances: i32,
    /// The owner's leader id (civ word `+6`).
    pub leader: i32,
    /// The city tile's landmass number (byte +3) and its tile count.
    pub landmass: i32,
    pub landmass_size: i32,
    /// Someone knows advance 14 (byte `0x6076e0`).
    pub oil_known: bool,
    /// `0x444a61(owner, 10)`.
    pub wonder: bool,
    /// The owner's advances (zero for civ 0, which `0x49c820` answers no for).
    pub techs: tot_kit::KnownAdvances,
    /// The city's improvements.
    pub buildings: [u8; 5],
}

impl Context {
    fn tech(&self, t: usize) -> bool {
        self.techs[t >> 3] >> (t & 7) & 1 != 0
    }
    fn building(&self, b: usize) -> bool {
        self.buildings[b >> 3] >> (b & 7) & 1 != 0
    }
}

/// The two score arrays, before the pairwise cancel.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Scores {
    /// `0x5e6e50..`: what the city demands.
    pub demand: [i32; 16],
    /// `0x5e6f78..`: what it supplies.
    pub supply: [i32; 16],
}

/// C's `v / 2` (`cdq; sub eax, edx; sar eax, 1`).
fn half(v: i32) -> i32 {
    v / 2
}

/// `0x566a30(v, lo, hi)`.
fn clamp(v: i32, lo: i32, hi: i32) -> i32 {
    v.max(lo).min(hi)
}

/// `0x566e7c(v, s)`: shift left by `s`, right (arithmetic) by `-s`.
fn shift(v: i32, s: i32) -> i32 {
    match s {
        0 => v,
        s if s > 0 => v << s,
        s => v >> -s,
    }
}

/// The score formulas (`0x43060d..0x431b30`), in the routine's order.
pub fn scores(c: &Context, r: &Radius) -> Scores {
    let [d, p, g, f, hi, m, tu, gl, s, j, o] = r.terrain;
    let (rv, rd) = (r.rivers, r.roads);
    let (x, y, size, adv, land, leader) = (c.x, c.y, c.size, c.advances, c.landmass, c.leader);
    let big = c.landmass_size;
    let q = (size + 2) / 5;
    let dy = y - (c.map_h >> 1);
    let dx = x - (c.map_w >> 1);
    let (south, east) = (dy.max(0), dx.max(0));
    let (ady, adx) = (dy.abs(), dx.abs());
    let mut b = [0i32; 16];
    let mut a = [0i32; 16];

    b[0] = 6 * tu + 4 * f + 3 * j + 6 * gl + 3 * rv;
    if adv < 16 {
        b[0] <<= 1;
    }
    if adv < 24 {
        b[0] <<= 1;
    }
    if adv > 48 {
        b[0] = half(b[0]);
    } else if size < 3 {
        b[0] <<= 1;
    }
    if size >= 8 {
        b[0] = half(b[0]);
    }
    let rows = tu + 2 + i32::from(c.map_h / 3 < ady);
    b[1] = (half(rv) + 2 * hi + g) * rows;
    b[2] = 8 * o - ady;
    if size > 9 {
        b[2] >>= 1;
    }
    if adv > 32 {
        b[2] >>= 1;
    }
    b[3] = (3 * p + d - rv) * clamp(adv / 10, 1, 2);
    if c.tech(TECH_25) {
        b[3] = (3 * b[3]) >> 1;
    }
    if adv < 8 {
        b[3] >>= 1;
    }
    if adv < 16 {
        b[3] >>= 1;
    }
    b[4] = 3 * o + 4 * d + 2 * s - adv / 6;
    if !c.tech(TECH_41) {
        b[4] /= 3;
    }
    if c.building(9) {
        b[4] += b[4] >> 1;
    }
    if land & 1 != 0 && land <= 5 {
        b[4] += b[4] >> 1;
    }
    b[5] = shift((j + p + f + s + 1) * hi * 5, half(q).min(2) - 1);
    if land & 1 != 0 && land > 1 {
        b[5] += b[5] >> 1;
    }
    if adv < 20 {
        b[5] >>= 1;
    }
    b[6] = 5 * m + 5 * hi;
    if land != 0 && land & 1 == 0 {
        b[6] <<= 1;
    }
    b[7] = (5 * g - p + rv) * 2;
    if land != 0 && land & 3 == 0 {
        b[7] <<= 1;
    }
    let lo = clamp(5 * rv - g, 0, 4 * p);
    let hi8 = clamp(4 * p, 0, lo);
    b[8] = hi8 + half((c.map_w >> 1) - adx) + lo;
    if south != 0 {
        b[8] >>= 1;
    }
    b[8] = shift(b[8], clamp(q - 1, -2, 1));
    if (land - 2) & 3 == 0 {
        b[8] += b[8] >> 1;
    }
    if leader == 9 {
        b[8] <<= 1;
    }
    if size > 10 {
        b[8] >>= 1;
    }
    b[9] = (2 * f + j + 1) * (hi + 1);
    if b[9] != 0 {
        b[9] += 2 * east;
        if land != 0 && land % 5 == 0 {
            b[9] <<= 1;
        }
    }
    if leader == 11 {
        b[9] <<= 1;
    }
    b[10] = 8 * m;
    if b[10] != 0 {
        b[10] += hi + adx;
        if !c.tech(TECH_27) {
            b[10] >>= 1;
        }
        if land > 8 {
            b[10] += b[10] >> 1;
        }
        if size < 5 {
            b[10] >>= 1;
        }
    }
    if leader == 10 {
        b[9] <<= 1;
    }
    b[11] = (3 * j + 2 * d + 2 * s) * half(o + rv);
    if b[11] != 0 {
        if ady < 10 {
            b[11] <<= 1;
        }
        b[11] -= ady;
        if big <= 25 {
            b[11] += b[11] >> 1;
        }
        if big > 300 {
            b[11] >>= 1;
        }
        if land == 1 {
            b[11] >>= 1;
        }
    }
    b[12] = (m + 1) * (s + 1) * (d + 1) + p;
    if b[12] != 0 {
        b[12] = half(clamp(q, 1, 4) * b[12]);
        if land == 7 {
            b[12] += b[12] >> 1;
        }
    }
    b[13] = (m + half(hi) + 1) * (rv + 2);
    if m > 2 {
        b[13] <<= 1;
    }
    if size >= 5 {
        b[13] <<= 1;
    }
    if size >= 10 {
        b[13] <<= 1;
    }
    b[14] = 8 * tu + 12 * gl + 10 * d + 6 * s;
    if !c.oil_known {
        b[14] >>= 3;
    }
    if b[14] != 0 {
        if land == 17 {
            b[14] *= 3;
        } else if land > 1 && (land - 1) & 7 == 0 {
            b[14] += b[14] >> 1;
        }
        b[14] *= clamp(half(q) - 2, 1, 2);
    } else {
        b[14] = -1;
    }
    b[15] = (tu + d + 1) * (hi + rv + 1) * (m + 1);
    if !c.tech(TECH_3A) {
        b[15] = 0;
    }
    if b[15] != 0 {
        if land != 0 && land % 10 == 0 {
            b[15] += b[15] >> 1;
        }
        b[15] = b[15] * q.min(6) / 6;
    } else {
        b[15] = -1;
    }

    a[0] = 5 * (tu + gl) + half(3 * ady) + 2 * m + f;
    a[3] = 4 * hi + 4 * f + (adv / 10) * a[0] / 8;
    if size < 3 {
        a[0] <<= 1;
    }
    if c.tech(TECH_25) {
        a[0] /= 3;
    }
    if c.tech(TECH_30) {
        a[0] = 1;
    }
    if adv < 10 {
        a[0] <<= 1;
    }
    if adv < 20 {
        a[0] <<= 1;
    }
    if adv >= 48 {
        a[0] = half(a[0]);
    }
    a[1] = 2 * ((c.map_h >> 2) - ady).abs() + 2 * p + f;
    if c.tech(TECH_25) {
        a[1] <<= 1;
    }
    a[2] = ady + half(3 * (21 - o));
    if size < 4 {
        a[2] += a[2] >> 1;
    }
    if size >= 12 {
        a[2] = half(a[2]);
    }
    if adv >= 48 {
        a[2] = half(a[2]);
    }
    let (mut weight, mut left) = (8, size);
    while weight != 0 && left > 0 {
        let step = clamp(left, 0, 5);
        a[4] += step * weight;
        weight = half(weight);
        left -= step;
    }
    a[4] -= half(adv);
    a[5] = (ady + 10) * q + adv;
    if size < 5 {
        a[5] = 0;
    }
    if size < 8 {
        a[5] >>= 1;
    }
    if c.tech(TECH_25) {
        a[5] <<= 1;
    }
    if c.tech(TECH_17) {
        a[5] <<= 1;
    }
    if c.building(0x13) {
        a[5] <<= 1;
    }
    if c.building(0x14) || c.building(0x15) || c.building(0x1d) {
        a[5] >>= 3;
    }
    a[6] = (rv + rd + 1) * q;
    if a[6] <= b[6] {
        a[6] >>= 1;
    }
    if c.building(5) {
        a[6] += a[6] >> 1;
    }
    if c.building(0x0a) {
        a[6] += a[6] >> 1;
    }
    if c.tech(TECH_17) {
        a[6] += a[6] >> 1;
    }
    if c.tech(TECH_10) {
        a[6] /= 4;
    }
    if size < 5 {
        a[6] >>= 1;
    }
    a[7] = b[3] + rd;
    if c.tech(TECH_0A) {
        a[7] = half(a[7]);
    }
    if c.tech(TECH_30) {
        a[7] = half(a[7]);
    }
    a[8] = 4 * q + 4 + (x - y).abs();
    a[9] = 2 * ((c.map_h >> 1) - ady) - adx + (c.map_w >> 1) + 4 * j + half(p) + 4 * d + 2 * s;
    a[9] = shift(a[9], clamp(q - 1, -1, 1));
    if land == 1 && c.slot & 2 != 0 {
        a[9] += a[9] >> 1;
    }
    if size < 7 {
        a[9] >>= 1;
    }
    a[10] = size * 8;
    let sel = match (y + x) % 3 {
        1 => 12,
        2 => 13,
        _ => 10,
    };
    a[sel] = a[10];
    if c.building(0x0b) || c.wonder {
        a[sel] = (3 * a[sel]) >> 1;
    }
    if c.building(0x0a) {
        a[sel] = (3 * a[sel]) >> 1;
    }
    if c.tech(TECH_16) {
        a[sel] >>= 1;
    }
    if c.tech(TECH_10) {
        a[sel] >>= 1;
    }
    if leader == 17 {
        a[sel] <<= 1;
    }
    a[11] = big / 10 - (adv - 12).max(0);
    if size < 4 {
        a[11] = half(a[11]);
    }
    if big > 400 {
        if size >= 8 {
            a[11] <<= 1;
        }
        if -(x + y) & 3 == 0 {
            a[11] = 0;
        }
    }
    if c.tech(TECH_46) {
        a[11] >>= 1;
    }
    if c.tech(TECH_25) {
        a[14] = (adv / 3) * (q + 2);
        if a[14] <= b[14] {
            a[14] >>= 1;
        }
        if c.building(0x0f) {
            a[14] = half(3 * a[14]);
        } else {
            for limit in [5, 10, 20] {
                if size < limit {
                    a[14] >>= 1;
                }
            }
        }
        if c.tech(TECH_05) {
            a[14] *= 3;
        }
        if c.building(0x19) {
            a[14] <<= 1;
        }
        if c.building(0x0d) {
            a[14] >>= 1;
        }
        if c.building(0x12) {
            a[14] >>= 1;
        }
    } else {
        a[14] = -1;
    }
    if c.tech(TECH_3A) {
        a[15] = shift(adv * adv, clamp(q - 3, -3, 0));
        if c.building(0x15) || c.building(0x11) {
            a[15] <<= 1;
        }
    } else {
        a[15] = -1;
    }
    Scores {
        demand: a,
        supply: b,
    }
}

/// The three best non-negative commodities of `values` (`0x411d62`, then the loops at
/// `0x431bd4`/`0x431c40`): a stable ascending sort read from the top.
fn top_three(values: &[i32; 16]) -> [i32; 3] {
    let mut order: Vec<usize> = (0..16).collect();
    order.sort_by_key(|&i| values[i]);
    let mut picked = [-1; 3];
    let mut pos = order.len();
    for slot in &mut picked {
        // Natively the loop would run below the array; 21,500 native contexts never reach
        // it (there are always three non-negative scores), so the engine stops.
        while pos > 0 {
            pos -= 1;
            if values[order[pos]] >= 0 {
                *slot = order[pos] as i32;
                break;
            }
        }
    }
    picked
}

/// The pairwise cancel, the picks and the position hash (`0x431b30..0x43203d`): the city's
/// new supply and demand lists, before carried supplies are negated.
pub fn choose(c: &Context, scores: &Scores) -> ([i32; 3], [i32; 3]) {
    let (mut a, mut b) = (scores.demand, scores.supply);
    for i in 0..16 {
        if a[i] > b[i] {
            if b[i] > 0 {
                b[i] = 0;
            }
        } else if a[i] > 0 {
            a[i] = 0;
        }
    }
    let mut supply = top_three(&b);
    let mut demand = top_three(&a);
    let (x, y) = (c.x, c.y);
    let (mut extra_demand, mut extra_supply) = if c.advances >= 32 {
        ((5 * y + 3 * x) % 9 + 5, (7 * y + 13 * x) % 9 + 5)
    } else {
        ((5 * y + 3 * x) % 14, (7 * y + 13 * x) % 14)
    };
    if extra_supply == extra_demand {
        extra_supply = -2;
    }
    let mut late = 0;
    for k in 0..3 {
        if demand[k] >= 14 {
            late |= 1;
        }
        if supply[k] >= 14 {
            late |= 2;
        }
        if supply[k] == extra_demand || demand[k] == extra_demand {
            extra_demand = -2;
        }
        if supply[k] == extra_supply || demand[k] == extra_supply {
            extra_supply = -2;
        }
    }
    if extra_demand < 0 && late & 1 == 0 {
        if c.tech(TECH_25) && extra_demand & 1 != 0 {
            extra_demand = 14;
        } else if c.tech(TECH_3A) && extra_demand & 1 == 0 {
            extra_demand = 15;
        }
    }
    if extra_demand >= 0 {
        demand[1] = extra_demand;
    }
    if extra_supply < 0 && late & 2 == 0 {
        extra_supply = (extra_supply & 1) + 14;
        if extra_supply == 14 && !c.tech(TECH_25) {
            extra_supply = -1;
        }
        if extra_supply == 15 && !c.tech(TECH_3A) {
            extra_supply = -1;
        }
    }
    if extra_supply >= 0 {
        supply[1] = extra_supply;
    }
    (supply, demand)
}

/// Negate the entries of `list` equal to `value` (`neg` on the byte).
fn mark(list: &mut [i8; 3], value: i32) {
    for v in list.iter_mut() {
        if i32::from(*v) == value {
            *v = v.wrapping_neg();
        }
    }
}

impl WorldState {
    /// What [`scores`] reads for city `index`, from the live state.
    pub fn supply_demand_inputs(&self, rules: &Rules, index: usize) -> (Context, Radius) {
        let city = &self.cities[index];
        let civ = (city.owner & 0x0f) as u8;
        let (x, y) = (i32::from(city.x), i32::from(city.y));
        let map_w = 2 * self.map.stored_w as i32;
        let flat = self.game_flags & 0x8000 != 0;
        let mut radius = Radius::default();
        for k in 0..21 {
            let mut tx = x + RADIUS_DX[k];
            if !flat {
                if tx < 0 {
                    tx += map_w;
                } else if tx >= map_w {
                    tx -= map_w;
                }
            }
            let ty = y + RADIUS_DY[k];
            if tx < 0 || ty < 0 {
                continue;
            }
            let Some(i) = self.map.stored_index(tx as u16, ty as u16) else {
                continue;
            };
            let terrain = self.map.terrain[i] & 0x0f;
            let byte0 = terrain
                | if self.map.special[i] { 0x40 } else { 0 }
                | if self.map.river[i] { 0x80 } else { 0 };
            let Some(count) = radius.terrain.get_mut(usize::from(terrain)) else {
                continue;
            };
            *count += 1;
            if self.resource_at(byte0, tx, ty) != 0 {
                *count += 3;
            }
            radius.rivers += i32::from(self.map.river[i]);
            radius.roads += i32::from(self.map.improvements[i] & 0x10 != 0);
        }
        radius.terrain[6] += radius.terrain[7];
        radius.terrain[7] = 0;
        let landmass = self
            .map
            .stored_index(city.x, city.y)
            .and_then(|i| self.map.landmass.get(i).copied())
            .unwrap_or(0);
        let landmass_size = self.landmass_tiles(landmass);
        let context = Context {
            slot: index,
            x,
            y: crate::several_maps::own_row(self.map.stored_h as i32, y),
            size: i32::from(city.size as i8),
            map_w,
            map_h: self.map.stored_h as i32,
            advances: i32::from(self.research[usize::from(civ)].acquired),
            leader: i32::from(self.ai_state.leader_ids[usize::from(civ)]),
            landmass: i32::from(landmass),
            landmass_size,
            oil_known: self
                .techs
                .iter()
                .any(|t| t[OIL_ADVANCE >> 3] >> (OIL_ADVANCE & 7) & 1 != 0),
            wonder: self.has_active_wonder(rules, civ, WONDER),
            techs: if civ == 0 {
                [0; 32]
            } else {
                self.techs[usize::from(civ)]
            },
            buildings: city.buildings,
        };
        (context, radius)
    }

    /// Landmass `id`'s size as the refresh reads it: the table `0x61bca8` word `+0` the game
    /// carries ([`crate::MapState::landmass_sizes`]); on a map without one (a generated
    /// world, engine policy), its land tiles counted live. Where an installed autosave's word
    /// is filled in it equals that count (ocean squares carrying the same byte not counted);
    /// some landmasses carry 0, and the game keeps reading 0.
    pub fn landmass_tiles(&self, id: u8) -> i32 {
        if !self.map.landmass_sizes.is_empty() {
            return i32::from(
                self.map
                    .landmass_sizes
                    .get(usize::from(id))
                    .copied()
                    .unwrap_or(0),
            );
        }
        self.counted_land_tiles(id)
    }

    fn counted_land_tiles(&self, id: u8) -> i32 {
        let ocean = crate::movement::OCEAN_TERRAIN;
        let count = (0..self.map.landmass.len())
            .filter(|&i| self.map.landmass[i] == id && self.map.terrain[i] & 0x0f != ocean)
            .count();
        count.min(i16::MAX as usize) as i32
    }

    /// The gate of `0x430232`: the refresh flag, or the city's turn in sixteen.
    pub fn supply_demand_due(&self, index: usize) -> bool {
        self.cities[index].flags & crate::founding::CITY_REFRESH != 0
            || (i32::from(self.turn) + index as i32) & 15 == 0
    }

    /// `0x430232(city)`: refresh city `index`'s supply and demand lists when due, clearing
    /// its refresh flag. Returns whether it ran.
    pub fn refresh_supply_demand(&mut self, rules: &Rules, index: usize) -> bool {
        if index >= self.cities.len() || !self.supply_demand_due(index) {
            return false;
        }
        let (context, radius) = self.supply_demand_inputs(rules, index);
        self.apply_supply_demand(rules, index, &context, &radius);
        true
    }

    /// The refresh's body once due: clear the flag, score, choose, negate what is carried.
    pub(crate) fn apply_supply_demand(
        &mut self,
        rules: &Rules,
        index: usize,
        context: &Context,
        radius: &Radius,
    ) {
        self.cities[index].flags &= !crate::founding::CITY_REFRESH;
        let (supply, demand) = choose(context, &scores(context, radius));
        let mut supply = supply.map(|v| v as i8);
        let mut demand = demand.map(|v| v as i8);
        let city = &self.cities[index];
        for k in 0..usize::try_from(city.route_count).unwrap_or(0).min(3) {
            let carried = i32::from(city.route_commodities[k]);
            if carried < 0 {
                continue;
            }
            mark(&mut supply, carried);
            let Some(partner) = usize::try_from(city.route_partners[k])
                .ok()
                .and_then(|p| self.cities.get(p))
            else {
                continue;
            };
            let mut back = -1;
            for j in 0..usize::try_from(partner.route_count).unwrap_or(0).min(3) {
                if usize::try_from(partner.route_partners[j]) == Ok(index) {
                    back = i32::from(partner.route_commodities[j]);
                }
            }
            if back >= 0 {
                mark(&mut demand, back);
            }
        }
        for u in &self.units {
            let commodity = i32::from(u.work as i8);
            if u.id == 0 || usize::from(u.home) != index || commodity < 0 {
                continue;
            }
            if rules.unit_role(usize::from(u.type_id)) == Some(TRADE_ROLE) {
                mark(&mut supply, commodity);
            }
        }
        let city = &mut self.cities[index];
        city.route_supply = supply;
        city.route_demand = demand;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const W: usize = 16; // stored width; 32 in doubled-x units
    const H: usize = 30;
    const TECHS: [usize; 11] = [
        0x05, 0x0a, 0x10, 0x16, 0x17, 0x25, 0x27, 0x30, 0x3a, 0x41, 0x46,
    ];
    const BUILDINGS: [usize; 13] = [
        0x05, 0x09, 0x0a, 0x0b, 0x0d, 0x0f, 0x11, 0x12, 0x13, 0x14, 0x15, 0x19, 0x1d,
    ];

    fn num(s: &str) -> i64 {
        if let Some(h) = s.strip_prefix("0x") {
            i64::from_str_radix(h, 16).unwrap()
        } else {
            s.parse().unwrap()
        }
    }

    fn list(s: &str) -> Vec<i64> {
        if s == "-" {
            Vec::new()
        } else {
            s.split('+').map(num).collect()
        }
    }

    fn fields(s: &str) -> Vec<Vec<i64>> {
        if s == "-" {
            Vec::new()
        } else {
            s.split('+')
                .map(|t| t.split(':').map(num).collect())
                .collect()
        }
    }

    /// The probe's Rules: types 0x30 and 0x31 have role 7, the rest role 1.
    fn rules() -> Rules {
        let units: String = (0..0x32)
            .map(|i| {
                let role = if i >= 0x30 { 7 } else { 1 };
                format!("U{i},nil,0,1,0,0,1,1,1,10,0,{role},nil,000000000000000\n")
            })
            .collect();
        tot_kit::parse_rules(&format!("@COSMIC\n3\n2\n2\n10\n10\n\n@UNITS\n{units}\n"))
    }

    fn empty_map() -> crate::MapState {
        let n = W * H;
        crate::MapState {
            stored_w: W,
            stored_h: H,
            terrain: vec![0; n],
            landmass: vec![0; n],
            landmass_values: vec![100; n],
            landmass_sizes: Vec::new(),
            fertile_land: Vec::new(),
            site_bits: vec![0; n],
            fertility: vec![0; n],
            special: vec![false; n],
            river: vec![false; n],
            road: vec![false; n],
            rail: vec![false; n],
            improvements: vec![0; n],
            visible: vec![0; n],
            known_improvements: std::array::from_fn(|_| vec![0; n]),
            owner: vec![15; n],
            resource_seed: 0,
            huts_enabled: false,
            other_seeds: Vec::new(),
        }
    }

    /// Every native refresh (`tools/supply_demand_check.py`, 1,500 contexts): the gate, the
    /// map scan, both score arrays before the cancel, the final supply and demand bytes
    /// (carried supplies and the partner's route back negated) and the cleared flag. The
    /// landmass tile count and the wonder test are the probe's numbers (the engine counts the
    /// live map and asks `has_active_wonder`).
    #[test]
    fn native_supply_demand_vectors() {
        let base = crate::boot(&crate::tests_support::synthetic_save(), 1);
        let unit_template = base.units.iter().find(|u| u.id != 0).unwrap().clone();
        let city_template = base.cities[0].clone();
        let rules = rules();
        let (mut ran, mut skipped, mut carried, mut hashed) = (0, 0, 0, 0);
        for line in include_str!("../../../docs/evidence/supply-demand-vectors.txt")
            .lines()
            .filter(|l| !l.starts_with('#'))
        {
            let f: Vec<&str> = line.split_whitespace().collect();
            assert_eq!(f[24], "->", "{line}");
            let slot = num(f[0]) as usize;
            let (x, y, size, owner) = (num(f[1]), num(f[2]), num(f[3]), num(f[4]) as usize);
            let (flags, turn, debug, flat) = (num(f[5]) as u32, num(f[6]), num(f[7]), num(f[8]));
            let (seed, landmass, advances, leader) =
                (num(f[9]) as u16, num(f[10]) as u8, num(f[11]), num(f[12]));
            let techs: Vec<bool> = f[13].chars().map(|c| c == '1').collect();
            let buildings: Vec<bool> = f[14].chars().map(|c| c == '1').collect();
            let (wonder, known14, stale) = (num(f[15]) != 0, num(f[16]), num(f[17]));
            let (supply_before, demand_before) = (list(f[18]), list(f[19]));
            let (routes, units) = (fields(f[20]), fields(f[21]));
            let landmass_size = num(f[22]) as i32;

            let mut w = base.clone();
            w.turn = turn as i16;
            w.game_flags = if flat == 1 { 0x8000 } else { 0 };
            w.map = empty_map();
            w.map.resource_seed = seed;
            let tiles = f[23].as_bytes();
            for k in 0..21 {
                let t = &f[23][4 * k..4 * k + 4];
                if tiles[4 * k] == b'-' {
                    continue;
                }
                let (b0, b1) = (
                    u8::from_str_radix(&t[..2], 16).unwrap(),
                    u8::from_str_radix(&t[2..], 16).unwrap(),
                );
                let mut tx = x as i32 + RADIUS_DX[k];
                if flat == 0 {
                    tx = tx.rem_euclid(2 * W as i32);
                }
                let i = w
                    .map
                    .stored_index(tx as u16, (y as i32 + RADIUS_DY[k]) as u16)
                    .unwrap();
                w.map.terrain[i] = b0 & 0x0f;
                w.map.special[i] = b0 & 0x40 != 0;
                w.map.river[i] = b0 & 0x80 != 0;
                w.map.improvements[i] = b1;
            }
            let centre = w.map.stored_index(x as u16, y as u16).unwrap();
            w.map.landmass[centre] = landmass;
            w.techs = [[0; 32]; 8];
            for (k, &t) in TECHS.iter().enumerate() {
                if techs[k] {
                    w.techs[owner][t >> 3] |= 1 << (t & 7);
                }
            }
            if known14 != 0 {
                // The known-by-anyone byte: some other civ knows advance 14.
                let other = if owner == 7 { 6 } else { 7 };
                w.techs[other][OIL_ADVANCE >> 3] |= 1 << (OIL_ADVANCE & 7);
            }
            w.research[owner].acquired = advances as u8;
            w.ai_state.leader_ids[owner] = leader as i16;
            w.wonders = [-1; 28];
            w.cities = (0..12)
                .map(|_| {
                    let mut c = city_template.clone();
                    c.city_id = 0;
                    c.route_count = 0;
                    c
                })
                .collect();
            {
                let c = &mut w.cities[slot];
                c.city_id = 900 + slot as u32;
                (c.x, c.y, c.map_id) = (x as u16, y as u16, 0);
                c.size = size as u16;
                c.owner = owner as u16;
                c.flags = flags;
                c.buildings = [0; 5];
                for (k, &b) in BUILDINGS.iter().enumerate() {
                    if buildings[k] {
                        c.buildings[b >> 3] |= 1 << (b & 7);
                    }
                }
                c.route_count = routes.len() as i8;
                c.route_commodities = [-1; 3];
                c.route_partners = [-1; 3];
                for (k, r) in routes.iter().enumerate() {
                    c.route_partners[k] = r[0] as i16;
                    c.route_commodities[k] = r[1] as i8;
                }
                c.route_supply = std::array::from_fn(|k| supply_before[k] as i8);
                c.route_demand = std::array::from_fn(|k| demand_before[k] as i8);
            }
            for (k, r) in routes.iter().enumerate() {
                let p = &mut w.cities[r[0] as usize];
                p.route_count = k as i8 + 1;
                p.route_commodities = [-1; 3];
                p.route_partners = [-1; 3];
                p.route_commodities[k] = r[2] as i8;
                p.route_partners[k] = slot as i16;
            }
            w.units = units
                .iter()
                .enumerate()
                .map(|(i, u)| {
                    let mut unit = unit_template.clone();
                    unit.id = if u[0] != 0 { 700 + i as u32 } else { 0 };
                    (unit.home, unit.type_id, unit.work) =
                        (crate::home_of_byte(u[1] as u8), u[2] as u8, u[3] as u8);
                    unit
                })
                .collect();

            let out = &f[25..];
            // The engine has no debug byte 0x607657: a debug case runs the body directly.
            let due = w.supply_demand_due(slot) || debug != 0;
            assert_eq!(due, out[0] != "-", "the gate: {line}");
            if !due {
                skipped += 1;
                assert!(!w.refresh_supply_demand(&rules, slot), "{line}");
            } else {
                ran += 1;
                let (mut context, mut radius) = w.supply_demand_inputs(&rules, slot);
                assert_eq!(
                    (
                        context.x,
                        context.y,
                        context.size,
                        context.map_w,
                        context.map_h
                    ),
                    (x as i32, y as i32, size as i32, 32, 30),
                    "{line}"
                );
                assert_eq!(context.landmass, i32::from(landmass), "{line}");
                assert_eq!(context.oil_known, known14 != 0, "{line}");
                context.landmass_size = landmass_size;
                context.wonder = wonder;
                radius.roads += stale as i32;
                let s = scores(&context, &radius);
                let (demand, supply) = (list(out[0]), list(out[1]));
                for i in 0..16 {
                    assert_eq!(
                        i64::from(s.demand[i]),
                        demand[i],
                        "demand score {i}: {line}"
                    );
                    assert_eq!(
                        i64::from(s.supply[i]),
                        supply[i],
                        "supply score {i}: {line}"
                    );
                }
                let (picked, _) = choose(&context, &s);
                if picked[1] >= 14 {
                    hashed += 1;
                }
                w.apply_supply_demand(&rules, slot, &context, &radius);
            }
            let c = &w.cities[slot];
            let (supply_after, demand_after) = (list(out[2]), list(out[3]));
            for k in 0..3 {
                assert_eq!(
                    i64::from(c.route_supply[k]),
                    supply_after[k],
                    "supply {k}: {line}"
                );
                assert_eq!(
                    i64::from(c.route_demand[k]),
                    demand_after[k],
                    "demand {k}: {line}"
                );
            }
            if due && (supply_after.iter().chain(&demand_after)).any(|&v| v < 0) {
                carried += 1;
            }
            assert_eq!(i64::from(c.flags), num(out[4]), "flags: {line}");
        }
        assert_eq!((ran, skipped), (1046, 454));
        assert!(carried > 100 && hashed > 20, "{carried} {hashed}");
    }

    /// The refresh reads the saved table word `+0`; where an autosave's word is filled in, it
    /// is the live count of the landmass's land tiles (the fallback for maps without a table).
    #[test]
    fn landmass_sizes_match_installed_saves() {
        let Ok(home) = std::env::var("CIVTOT_HOME") else {
            return;
        };
        let (mut filled, mut zero) = (0, 0);
        // Autosaves written by the game.
        for name in [
            "Original/Ph_Auto2.SAV",
            "Original/Ca_Auto2.SAV",
            "ORACLE1.SAV",
            "Fantasy/Ya_Auto.SAV",
            "Scenario/Hannibal/Ha_Auto.SAV",
            "Scenario/FallRome/Va_Auto.SAV",
        ] {
            let Ok(bytes) = std::fs::read(std::path::Path::new(&home).join(name)) else {
                continue;
            };
            let Ok(sav) = tot_kit::parse_sav(&bytes) else {
                continue;
            };
            let w = crate::boot(&sav, 1);
            for city in w.cities.iter().filter(|c| c.city_id != 0 && c.map_id == 0) {
                let i = w.map.stored_index(city.x, city.y).unwrap();
                let id = w.map.landmass[i];
                let table = &sav.landmass_table[40 * usize::from(id)..];
                let saved = i32::from(i16::from_le_bytes([table[0], table[1]]));
                assert_eq!(w.landmass_tiles(id), saved, "{name}: landmass {id}");
                if saved == 0 {
                    zero += 1;
                } else {
                    assert_eq!(w.counted_land_tiles(id), saved, "{name}: landmass {id}");
                    filled += 1;
                }
            }
        }
        if filled + zero > 0 {
            assert!(filled > 20 && zero > 20, "{filled} {zero}");
        }
    }
}
