//! The unit AI's role-7 land logic, the caravan destination choice: `0x50ee31` from `0x51073e`
//! (the role == 7 branch) to the tails `0x51b229`..`0x51b23d`, from the unpatched `civ2.bak`
//! routine executed by `tools/ai_caravan_check.py` (`docs/evidence/ai-caravan*`, evidence README
//! §The AI's caravan destination choice). Reached for a unit whose effective role `-0xe0` is 7
//! (the Caravan family).
//!
//! A unit whose orders byte `+0x11` is already the go-to orders keeps them (tail `51b23d`).
//! Otherwise the land path scores every live city of the active map that shares the unit's
//! tile's landmass as a **value** (the strictly greatest wins, init 0): the diamond distance to
//! the home city (`0x566dad`) times the two cities' cached trade (`route_trade`, the delivery
//! formula's trade term) over 24; an own city halves; a foreign city scales by
//! `(200 − attitude) / 100` (the attitude `0x4546ae(me, c)` clamped by `0x566a30` to 0..100,
//! the clamp kept in the frame `-0xc8`); a city **in** the home city's established trade routes
//! (`route_count` `+0x3c`, the partner slots `+0x46`) halves — the caravan prefers new
//! destinations; the value multiplies by `(5 − route_count[i]) / 5`; and a city owned by the
//! same civ as the nearest city on the unit's landmass (nearest `-0x84`, not the own nearest
//! `-0x3c`) divides by 3, and by 2 again when that owner is human. Every division is the x86
//! signed truncating form (`idiv` and the compiler's `cdq/sub/sar` pair). The winner takes the
//! go-to orders `0x505b1f(unit, 0x63, x, y)` — the establish-trade-route mission — tail
//! `51b22e`. Without a winner the record byte `+0x12` (`Unit::home`) names the assigned mission
//! city: 255 none, or its landmass differs from the unit's → the rest of the unit AI (tail
//! `510ee4`); otherwise the same mission heads there (tail `51b229`). The home city is that
//! same record byte (255 none → the own nearest city `-0x3c`; still none → the disband
//! `0x56c652(unit, 1)` — reported — tail `51b233`). A slot past the city table reads the
//! native table's zeroed record (0, 0, owner 0, no trade, no routes).
//!
//! The section's ocean branch (the disembark ring `0x510793`..`0x51099c`: the best of the eight
//! neighbours that are on-map land the type may stand on (`0x57073a`) whose landmass holds own
//! cities (`0x5f7170 + 3348*me + lm`), scored by the counts
//! `0x5f6f70 + 3348*me + lm`, its own for the other civs too — mission byte `+0xe = 0x74`,
//! answer `-0xc4 = j`, tail `51b238`) is [`WorldState::caravan_ashore`]. The counts are those of the
//! mover's own sea (`-0xfc`), the same for every neighbour, so the first neighbour that passes wins.
//! Without one the land path follows. The probe's mover never sits on ocean (0 ring entries in the
//! 2,000 contexts); the ring is held to the original by `tools/caravan_ashore_check.py`.
//!
//! **Not wired** (the built-in AI has none of the unit AI's frame).

use crate::coast_goto::GOTO_ORDERS;
use crate::site::SiteMap;
use crate::WorldState;
use std::collections::BTreeMap;

/// What the section reads besides the world: the near-city frame locals (the
/// prologue's nearest-city answers) and the city count word `0x607668`.
#[derive(Debug, Clone)]
pub struct CaravanInputs {
    /// The own nearest city `-0x3c` (a slot, -1 none).
    pub own_nearest: i32,
    /// The nearest city `-0x84` (a slot, -1 none).
    pub nearest: i32,
    /// The nearest city's landmass `-0x100`.
    pub nearest_lm: i32,
    /// The city count word `0x607668`: the loop's slot bound (signed).
    pub city_count: usize,
}

/// What the section answers and writes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CaravanTarget {
    /// The tail the block left by.
    pub stop: &'static str,
    /// Every frame local written (final values).
    pub frame: BTreeMap<u32, u32>,
    /// The go-to destination issued (`0x505b1f(unit, 0x63, x, y)`); the
    /// engine applies the unit's orders `0xc` and destination. The record
    /// byte `+0xe = 0x63` the routine also writes is unmodelled.
    pub goto: Option<(i32, i32)>,
    /// The useless-caravan disband (`0x56c652(unit, 1)`), reported.
    pub disband: bool,
    /// The chosen city (world index) and its value, when one was adopted.
    pub target: Option<(usize, i32)>,
}

/// A city record's read fields; a slot past the table reads the native
/// table's zeroed record.
struct CityView {
    x: i32,
    y: i32,
    owner: u8,
    trade: i32,
    route_count: i32,
    route_partners: [i16; 3],
}

impl WorldState {
    fn city_view(&self, slot: usize) -> CityView {
        match self.cities.get(slot) {
            Some(c) => CityView {
                x: i32::from(c.x),
                y: i32::from(c.y),
                owner: c.owner as u8,
                trade: i32::from(c.route_trade),
                route_count: i32::from(c.route_count),
                route_partners: c.route_partners,
            },
            None => CityView {
                x: 0,
                y: 0,
                owner: 0,
                trade: 0,
                route_count: 0,
                route_partners: [0; 3],
            },
        }
    }

    /// The ring `0x510793..0x51099c` of a caravan on the sea: the neighbour it steps ashore to. `own` is its civ's
    /// marks by landmass (`0x5f7170`), `size` its entry in `0x5f6f70` for the mover's own sea, `landing` the grounds'
    /// bytes (`0x66f8c6`).
    pub(crate) fn caravan_ashore(
        &self,
        rules: &tot_kit::Rules,
        unit: usize,
        landing: [i8; 16],
        own: &[u8],
        size: u8,
    ) -> Option<usize> {
        let u = self.units.get(unit).filter(|u| u.id != 0)?;
        if u.orders == GOTO_ORDERS || !self.is_ocean_tile(i32::from(u.x), i32::from(u.y)) {
            return None;
        }
        // The score is half its own count and twice its own again for each other civ: the routine reads the mover's
        // civ in both cases (`0x51091c`). It is the same for every neighbour, and has to be above 0.
        if size == 0 {
            return None;
        }
        let mut sites = SiteMap::from_world(self);
        sites.landing[0] = landing;
        let anywhere = rules.unit_advanced_flags(usize::from(u.type_id)) & 0x10 != 0;
        (0..8).find(|&j| {
            let (dx, dy) = crate::ai_rest::SITE_RING[j];
            let x = self.wrap_x(i32::from(u.x) + i32::from(dx));
            let y = i32::from(u.y) + i32::from(dy);
            sites.inside(x, y)
                && !sites.is_ocean(x, y, 0)
                && (anywhere || !sites.site_c(x, y, 0))
                && own.get(sites.landmass(x, y, 0)).is_some_and(|&n| n != 0)
        })
    }

    /// The unit AI's role-7 land logic; see the module documentation. The
    /// go-to orders are applied (world state); the disband is only reported.
    pub fn caravan_city_choice(&mut self, unit: usize, inp: &CaravanInputs) -> CaravanTarget {
        let mut out = CaravanTarget {
            stop: "",
            frame: BTreeMap::new(),
            goto: None,
            disband: false,
            target: None,
        };
        let Some(u) = self.units.get(unit).filter(|u| u.id != 0) else {
            return out;
        };
        let site = SiteMap::from_world(self);
        let me = u.owner;
        let (ux, uy) = (i32::from(u.x), i32::from(u.y));
        // Go-to orders standing: keep them.
        if u.orders == GOTO_ORDERS {
            out.stop = "51b23d";
            return out;
        }
        // The land path's inits run before the home selection and disband.
        out.frame.insert(0x34, 0);
        out.frame.insert(0x160, (-1i32) as u32);
        let mut best = 0i32;
        let mut best_city: Option<usize> = None;
        // The home city: the record byte `+0x12` (255 none), else the own
        // nearest city.
        let mut home = i32::from(u.home);
        if home == 0xFF {
            home = -1;
        }
        if home < 0 {
            home = inp.own_nearest;
        }
        out.frame.insert(0x40, home as u32);
        if home < 0 {
            // No home, no own nearest city: the caravan dies.
            out.disband = true;
            out.stop = "51b233";
            return out;
        }
        let home = home as usize;
        let home_city = self.city_view(home);
        let count = inp.city_count.min(self.cities.len());
        let unit_lm = site.landmass(ux, uy, 0);
        // The loop's frame locals; each keeps its own last writer, exactly as
        // the native frame does (`-0x174` for every live city of the map,
        // `-0xc0`/`-0x5c`/`-0x6c` for every landmass-passing one, `-0xc8`
        // for the last foreign one).
        let mut f174: Option<u32> = None;
        let mut fc0: Option<u32> = None;
        let mut f5c: Option<u32> = None;
        let mut f6c: Option<i32> = None;
        let mut fc8: Option<u32> = None;
        for i in 0..count {
            let city = self.city_view(i);
            if self.cities[i].city_id == 0 || self.cities[i].map_id != 0 {
                continue;
            }
            let city_lm = site.landmass(city.x, city.y, 0);
            f174 = Some(city_lm as u32);
            if city_lm != unit_lm {
                continue;
            }
            // The home city's established trade routes: is `i` a partner?
            // `-0xc0` inits 1 (not a partner) and clears on a match;
            // `-0x5c` ends at the loop's exit value (the count, floored at 0).
            let mut member = false;
            for (j, &p) in home_city.route_partners.iter().enumerate() {
                if j as i32 >= home_city.route_count.max(0) {
                    break;
                }
                if i32::from(p) == i as i32 {
                    member = true;
                }
            }
            fc0 = Some(u32::from(!member));
            f5c = Some(home_city.route_count.max(0) as u32);
            // The diamond distance to the home city, times the two cities'
            // cached trade, over 24.
            let mut value = crate::placement::diamond_distance(
                2 * self.map.stored_w as i32,
                !self.wraps(),
                city.x,
                city.y,
                home_city.x,
                home_city.y,
            );
            value = (home_city.trade + city.trade).wrapping_mul(value) / 24;
            if city.owner == me {
                value /= 2;
            } else {
                let att =
                    i32::from(self.ai_state.attitudes[me as usize & 7][city.owner as usize & 7]);
                let clamped = att.clamp(0, 100);
                fc8 = Some(clamped as u32);
                value = (200 - clamped).wrapping_mul(value) / 100;
            }
            // A city in the home routes halves: new destinations are worth more.
            if member {
                value /= 2;
            }
            // The route-poor multiplier: (5 − route_count[i]) / 5.
            value = (5 - city.route_count).wrapping_mul(value) / 5;
            // The near-city term: the nearest city on the unit's landmass,
            // not the own nearest — when its owner **differs** from `i`'s,
            // the value divides by 3, and by 2 again when that owner is
            // human (`0x510d3d` jumps past the division on equal owners).
            if inp.nearest >= 0
                && inp.nearest != inp.own_nearest
                && inp.nearest_lm == unit_lm as i32
            {
                let near_owner = self.city_view(inp.nearest as usize).owner;
                if near_owner != city.owner {
                    value /= 3;
                    if u32::from(self.human_mask) & 1u32.wrapping_shl(u32::from(near_owner)) != 0 {
                        value /= 2;
                    }
                }
            }
            f6c = Some(value);
            // The strictly greatest value wins (init 0).
            if value > best {
                best = value;
                best_city = Some(i);
            }
        }
        out.frame.insert(0x34, best as u32);
        out.frame
            .insert(0x160, best_city.map_or(-1i32, |s| s as i32) as u32);
        out.frame.insert(0x134, count as u32);
        if let Some(v) = f174 {
            out.frame.insert(0x174, v);
        }
        if let Some(v) = fc0 {
            out.frame.insert(0xc0, v);
        }
        if let Some(v) = f5c {
            out.frame.insert(0x5c, v);
        }
        if let Some(v) = f6c {
            out.frame.insert(0x6c, v as u32);
        }
        if let Some(v) = fc8 {
            out.frame.insert(0xc8, v);
        }
        let Some(slot) = best_city else {
            // No winner: the record byte names the assigned mission city;
            // 255 none, or a landmass mismatch, leaves to the rest of the
            // unit AI.
            let record = i32::from(u.home);
            if record == 0xFF {
                out.stop = "510ee4";
                return out;
            }
            out.frame.insert(0x134, record as u32);
            let mission = self.city_view(record as usize);
            if site.landmass(mission.x, mission.y, 0) != unit_lm {
                out.stop = "510ee4";
                return out;
            }
            self.units[unit].orders = GOTO_ORDERS;
            self.units[unit].goto = Some((mission.x as u16, mission.y as u16));
            out.goto = Some((mission.x, mission.y));
            out.stop = "51b229";
            return out;
        };
        out.frame.insert(0x134, slot as u32);
        let winner = self.city_view(slot);
        // `0x505b1f(unit, 0x63, x, y)`: the establish-trade-route mission.
        self.units[unit].orders = GOTO_ORDERS;
        self.units[unit].goto = Some((winner.x as u16, winner.y as u16));
        out.goto = Some((winner.x, winner.y));
        out.target = Some((slot, best));
        out.stop = "51b22e";
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;

    /// A decimal or `0x`-prefixed field.
    fn num(field: &str) -> i64 {
        match field.strip_prefix("0x") {
            Some(hex) => i64::from_str_radix(hex, 16).unwrap(),
            None => field.parse().unwrap_or_else(|_| panic!("num {field}")),
        }
    }

    /// The vector's world: 200 tiles of `improvements, terrain, owner`
    /// (the harness's landmass: 2 ocean, 1 land), the city list and the unit.
    #[allow(clippy::too_many_arguments)]
    fn build(
        base: &WorldState,
        tiles: &str,
        cities: &str,
        humans: i64,
        attitudes: &[i64],
        me: usize,
        slot: usize,
        unit_type: i64,
        owner: i64,
        x: i64,
        y: i64,
        orders: u8,
        goto: (i64, i64),
        home: i64,
        routes: Option<&[i64]>,
    ) -> WorldState {
        let n = 200;
        let (mut improvements, mut owner_nib) = (vec![0u8; n], vec![0xFu8; n]);
        let mut terrain = vec![2u8; n];
        for (i, t) in tiles.split(',').enumerate() {
            assert_eq!(t.len(), 4, "{t}");
            improvements[i] = u8::from_str_radix(&t[0..2], 16).unwrap();
            owner_nib[i] = u8::from_str_radix(&t[2..3], 16).unwrap();
            terrain[i] = u8::from_str_radix(&t[3..4], 16).unwrap();
        }
        let landmass: Vec<u8> = terrain
            .iter()
            .map(|&t| if t == 10 { 2 } else { 1 })
            .collect();
        let mut w = base.clone();
        w.map = crate::MapState {
            stored_w: 10,
            stored_h: 20,
            terrain,
            landmass,
            landmass_values: vec![0; 256],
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
            owner: owner_nib,
            resource_seed: 0,
            huts_enabled: false,
            other_seeds: Vec::new(),
        };
        w.human_mask = humans as u8;
        for (c, &a) in attitudes.iter().enumerate() {
            w.ai_state.attitudes[me][c] = a as u8;
        }
        let template = w.cities[0].clone();
        w.cities.clear();
        // The harness's dead slot 0 reads as a zeroed record.
        let mut dead = template.clone();
        dead.city_id = 0;
        dead.x = 0;
        dead.y = 0;
        dead.route_trade = 0;
        dead.route_count = 0;
        w.cities.push(dead);
        let city_list: Vec<&str> = if cities == "-" {
            Vec::new()
        } else {
            cities.split('+').collect()
        };
        for (i, c) in city_list.iter().enumerate() {
            let v: Vec<i64> = c.split(',').map(|p| p.parse().unwrap()).collect();
            let mut city = template.clone();
            (city.x, city.y, city.owner, city.map_id, city.city_id) =
                (v[0] as u16, v[1] as u16, v[2] as u16, 0, 901 + i as u32);
            city.flags = v[3] as u32;
            city.route_trade = 0;
            w.cities.push(city);
        }
        // The home city's trade routes: the count `+0x3c` and the partner
        // slots `+0x46` (the vector holds them only for the home city).
        if home != 255 {
            if let Some(partners) = routes {
                let hc = &mut w.cities[home as usize];
                hc.route_count = partners.len() as i8;
                for (j, &p) in partners.iter().enumerate() {
                    hc.route_partners[j] = p as i16;
                }
            }
        }
        let mut unit_t = w.units[0].clone();
        unit_t.id = 0;
        w.units = vec![unit_t; 16];
        let u = &mut w.units[slot];
        (u.type_id, u.owner, u.id) = (unit_type as u8, owner as u8, 100 + slot as u32);
        (u.x, u.y) = (x as u16, y as u16);
        u.orders = orders;
        u.goto = Some((goto.0 as u16, goto.1 as u16));
        u.home = home as u8;
        w
    }

    /// The 2,000 native contexts of `tools/ai_caravan_check.py`, replayed.
    /// The replay of `docs/evidence/caravan-ashore-vectors.txt` (`tools/caravan_ashore_check.py`).
    #[test]
    fn native_caravan_ashore_vectors() {
        let base = crate::boot(&crate::tests_support::synthetic_save(), 1);
        let (mut lines, mut ashore) = (0, 0);
        for line in include_str!("../../../docs/evidence/caravan-ashore-vectors.txt")
            .lines()
            .filter(|l| !l.starts_with('#'))
        {
            let f: Vec<&str> = line.split(' ').collect();
            let row = |s: &str, by: char| -> Vec<u16> {
                s.split(by).map(|v| v.parse().unwrap()).collect()
            };
            let (at, barred) = (row(f[2], ','), f[4].parse::<u32>().unwrap());
            let landing = std::array::from_fn(|t| if barred >> t & 1 != 0 { -2 } else { 0 });
            let mut text = String::from("@UNITS\n");
            for t in 0..50 {
                text += &format!(
                    "Unit{t}, nil, 0, 1., 0, 0a, 1d, 1h, 1f, 1, 0, 7, nil, 000000000000000\n"
                );
            }
            text += "\n@UNITS_ADVANCED\n";
            for _ in 0..50 {
                let bits = if f[5] == "1" { "00010000" } else { "00000000" };
                text += &format!("11111111, 00000000, 0, 0, 0, 0, {bits}\n");
            }
            let rules = tot_kit::parse_rules(&text);
            let mut w = base.clone();
            w.game_flags = if f[1] == "1" { 0x8010 } else { 0x10 };
            (w.map.stored_w, w.map.stored_h) = (10, 20);
            w.map.terrain = vec![10; 200];
            w.map.landmass = vec![0; 200];
            w.map.improvements = vec![0; 200];
            w.map.visible = vec![0; 200];
            w.map.owner = vec![0x0f; 200];
            w.map.fertility = vec![0; 200];
            w.map.site_bits = vec![0; 200];
            w.map.special = vec![false; 200];
            w.map.river = vec![false; 200];
            for t in f[8].split('+').filter(|t| *t != "-").map(|t| row(t, ',')) {
                let i = w.map.stored_index(t[0], t[1]).unwrap();
                (w.map.terrain[i], w.map.landmass[i]) = (t[2] as u8, t[3] as u8);
            }
            let u = &mut w.units[0];
            (u.id, u.owner, u.type_id, u.x, u.y) = (77, f[0].parse().unwrap(), 49, at[0], at[1]);
            u.orders = 255;
            let bytes = |s: &str| row(s, '.').iter().map(|&v| v as u8).collect::<Vec<_>>();
            let size = bytes(f[7])[usize::from(w.units[0].owner)];
            let got = w.caravan_ashore(&rules, 0, landing, &bytes(f[6]), size);
            assert_eq!(got.map_or(-1, |j| j as i32).to_string(), f[10], "{line}");
            lines += 1;
            ashore += usize::from(got.is_some());
        }
        assert!(lines == 1200 && ashore > 300, "{lines} {ashore}");
    }

    #[test]
    fn native_caravan_city_choice_vectors() {
        let base = crate::boot(&crate::tests_support::synthetic_save(), 1);
        let mut seen = BTreeMap::<String, usize>::new();
        let mut gotos = 0;
        let mut disbands = 0;
        for line in include_str!("../../../docs/evidence/ai-caravan-vectors.txt")
            .lines()
            .filter(|l| !l.starts_with('#') && !l.is_empty())
        {
            let (case, outcome) = line.split_once(" -> ").unwrap();
            let f: Vec<&str> = case.split_whitespace().collect();
            assert_eq!(f.len(), 6, "{}", &line[..60]);
            let globals: Vec<&str> = f[0].split(',').collect();
            // The unit field's route list carries commas: parse positionally
            // from both ends (slot,type,owner,x,y,orders,gx,gy,arg,home,
            // [routes], near_city).
            let raw: Vec<&str> = f[1].split(',').collect();
            assert!(raw.len() >= 12, "{}", &line[..60]);
            let unit: Vec<i64> = raw[..10].iter().map(|v| num(v)).collect();
            let near_city = num(raw[raw.len() - 1]);
            let routes_str = raw[10..raw.len() - 1].join(",");
            let routes: Option<Vec<i64>> = if routes_str == "255" || routes_str.is_empty() {
                None
            } else {
                Some(routes_str.split(',').map(num).collect())
            };
            let trade: Vec<i64> = f[2].split(',').map(num).collect();
            let attitudes: Vec<i64> = f[3].split(',').map(num).collect();
            let me = unit[2] as usize;
            let slot = unit[0] as usize;
            let home = unit[9];
            let mut w = build(
                &base,
                f[5],
                f[4],
                globals[1].parse().unwrap(),
                &attitudes,
                me,
                slot,
                unit[1],
                unit[2],
                unit[3],
                unit[4],
                unit[5] as u8,
                (unit[6], unit[7]),
                home,
                routes.as_deref(),
            );
            // The cached trade words, keyed by the city-table slot.
            for (s, &t) in trade.iter().enumerate() {
                if s > 0 && s < w.cities.len() {
                    w.cities[s].route_trade = t as i16;
                }
            }
            let nearest = if near_city != 0 {
                near_city
            } else if f[4] != "-" {
                1
            } else {
                -1
            };
            let inp = CaravanInputs {
                own_nearest: near_city as i32,
                nearest: nearest as i32,
                nearest_lm: 1,
                city_count: globals[0].parse().unwrap(),
            };
            let before = (w.units[slot].orders, w.units[slot].goto);
            let got = w.caravan_city_choice(slot, &inp);
            let want: Vec<&str> = outcome.split_whitespace().collect();
            assert_eq!(got.stop, want[0], "stop\n{}", &line[..160]);
            let want_frame: BTreeMap<u32, u32> = if want[1] == "-" {
                BTreeMap::new()
            } else {
                want[1]
                    .split('+')
                    .map(|p| {
                        let (o, v) = p.split_once('=').unwrap();
                        (
                            u32::from_str_radix(o, 16).unwrap(),
                            u32::from_str_radix(v, 16).unwrap(),
                        )
                    })
                    .collect()
            };
            assert_eq!(got.frame, want_frame, "frame\n{}", &line[..160]);
            let after: Vec<i64> = want[2].split(',').map(num).collect();
            let disband = want[3] == "1";
            assert_eq!(got.disband, disband, "disband\n{}", &line[..160]);
            if let Some((gx, gy)) = got.goto {
                gotos += 1;
                assert_eq!(w.units[slot].orders, 0xC, "orders\n{}", &line[..160]);
                assert_eq!(
                    w.units[slot].goto,
                    Some((gx as u16, gy as u16)),
                    "goto\n{}",
                    &line[..160]
                );
                assert_eq!(
                    (after[2], after[3]),
                    (i64::from(gx), i64::from(gy)),
                    "record goto\n{}",
                    &line[..160]
                );
            } else {
                assert_eq!(
                    (w.units[slot].orders, w.units[slot].goto),
                    before,
                    "the unit is untouched\n{}",
                    &line[..160]
                );
            }
            // The engine does not model the record byte +0xe (0x63) the
            // mission writes with the go-to orders.
            let _ = after[1];
            if disband {
                disbands += 1;
            }
            *seen.entry(got.stop.to_string()).or_default() += 1;
        }
        assert_eq!(gotos, 1139, "{gotos}");
        assert_eq!(disbands, 94, "{disbands}");
        eprintln!("{seen:?}");
    }
}
