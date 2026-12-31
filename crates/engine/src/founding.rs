//! Founding a city (v0.6.0, #75): what `create_city` (`civ2.bak`
//! `0x432810`) puts in a new city record, plus the engine's own rules where
//! the original is not decoded yet.
//!
//! **Decoded from `0x432810`** (record offsets = RAM city table offsets):
//! - x/y @0/@2, owner @10 and original owner @12 = the founder;
//! - size 1, flags = [`CITY_REFRESH`] (`0x20000`), a transient
//!   "refresh pending" bit that create_city's own supply/demand refresh
//!   (`0x43335a` → `0x430232`, [`crate::supply_demand`]) clears at once,
//!   after filling the city's supply and demand lists;
//! - flag `0x80` when a neighbour is ocean (`0x4332e0`). The original also
//!   sets `0x200000` when a neighbouring water body is larger than one tile
//!   (`0x4332c8`, via the landmass table); **not modelled** (the engine map
//!   keeps no landmass table);
//! - city id = the next free id; boxes and worked tiles start at 0;
//!   improvements cleared;
//! - **the civ's first city gets the Palace** (`0x4300af(city, 1)`);
//! - the tile gets the city bit (byte +1 `0x02`) and loses a fortress (`0x40`);
//! - **a computer civ's first city founded late** gets help (#884, native, `tools/late_first_city_check.py`),
//!   in games that ask for it;
//! - the tiles around are claimed (`0x43334e` calls `0x4326d7`, [`crate::fertility`]);
//! - **build item** = among buildable units of Rules role 1 (defend), the
//!   best defence / cost; ties go to the later unit (`0x432d47`..
//!   `0x432e02`).
//!
//! **Engine rules (not decoded; flagged):**
//! - **Validity:** a Settlers-role unit (Rules role 5) of the civ, on land,
//!   with no city within distance 1.
//! - **Founding:** consumes the unit.
//! - **Name:** `"<plural> <n>"`. The original picks from per-tribe name
//!   lists (`0x4323af`).
//! - **First worked tile:** the radius tile with the most food, then
//!   shields, then trade. The original's worker assignment is not decoded.
//! - **Settlers cost one population when they complete** (classic rule;
//!   a size-1 city keeps the box until it grows). The original's
//!   population cost is not located yet.

use tot_kit::Rules;

use crate::movement::OCEAN_TERRAIN;
use crate::yields::{CENTRE, RADIUS_DX, RADIUS_DY};
use crate::{City, WorldState};

/// Rules role of settler-type units.
pub const ROLE_SETTLE: u8 = 5;
const ROLE_DEFEND: u8 = 1;
pub(crate) const PALACE: usize = 1;
/// City flag bit 17: set by `create_city` (and two unidentified writers,
/// `0x433503`/`0x433570`), cleared by the city-totals refresh `0x430232`
/// (which otherwise runs every 16th turn per city). Never present in a
/// saved city (evidence §City founding).
pub const CITY_REFRESH: u32 = 0x20000;

/// [`WorldState::corrected`]: a computer civ whose first city comes late gets help with it (#884).
pub(crate) const LATE_FIRST_CITY: u64 = 4;
/// The turn from which its surroundings are irrigated; after it the city is larger and has a unit.
const LATE: i16 = 40;
/// Temple, Marketplace and Library.
const HELP: [usize; 3] = [4, 5, 6];

impl WorldState {
    /// `0x432ed5..0x43318d`: what a computer civ gets with its first city, as after a tribe's restart. It sees the
    /// city's surroundings. From turn 40 on the neighbours that can be irrigated are; after turn 40 the city has a size
    /// of 2 to 10, by the turn, and three buildings, and a unit of the kind it was to build, unless that is what
    /// the tribe begins with. What a person sees is left as it is, a city too; the unit comes all the same.
    fn late_first_city(&mut self, rules: &Rules, idx: usize) {
        let (x, y, civ) = {
            let c = &self.cities[idx];
            (c.x, c.y, (c.owner & 0x0f) as u8)
        };
        if self.city_counts[usize::from(civ)] != 1 || self.is_human(civ) {
            return;
        }
        let watched = |w: &Self, i: usize| w.map.visible[i] & w.human_mask != 0;
        let rows = crate::terrain_work::terrain_rows_from(rules, crate::several_maps::ground_of(y));
        for k in 0..CENTRE {
            let Some(at) = self.offset_tile(x, y, RADIUS_DX[k], RADIUS_DY[k]) else {
                continue;
            };
            let i = self.map.stored_index(at.0, at.1).unwrap();
            self.map.visible[i] |= 1 << civ;
            // `yes` in the terrain's column for irrigation (record `+6`, -2).
            let waters = (rows.get(usize::from(self.map.terrain[i] & 0x0f)))
                .is_some_and(|r| r.results[0] == -2);
            if self.turn >= LATE && k < 8 && !watched(self, i) && waters {
                self.map.improvements[i] |= crate::pillage::IRRIGATION;
            }
        }
        if self.turn <= LATE {
            return;
        }
        if (self.map.stored_index(x, y)).is_some_and(|i| !watched(self, i)) {
            let city = &mut self.cities[idx];
            city.size = ((self.turn - 20) / 20).clamp(2, 10) as u16;
            for b in HELP {
                city.buildings[b >> 3] |= 1 << (b & 7);
            }
        }
        let settlers = rules
            .section("INITIAL_SETTINGS")
            .and_then(|s| {
                let leader = usize::try_from(self.ai_state.leader_ids[usize::from(civ)]).ok()?;
                s.rows.get(leader)?.get(1)?.trim().parse::<i32>().ok()
            })
            .unwrap_or(0);
        let item = i32::from(self.cities[idx].building);
        if let Some(kind) = usize::try_from(item).ok().filter(|_| item != settlers) {
            self.spawn_unit(rules, kind, civ, x, y);
        }
    }

    /// Why `unit` cannot found a city here, if it cannot.
    pub fn found_city_problem(&self, rules: &Rules, unit: usize) -> Option<&'static str> {
        let u = self.units.get(unit)?;
        if u.id == 0 {
            return Some("no such unit");
        }
        if rules.unit_role(u.type_id as usize) != Some(ROLE_SETTLE) {
            return Some("not a settler");
        }
        if self
            .map
            .terrain_at(u.x, u.y)
            .is_none_or(|t| t == OCEAN_TERRAIN)
        {
            return Some("not on land");
        }
        let w2 = 2 * self.map.stored_w as i32;
        let too_close = self.cities.iter().filter(|c| c.city_id != 0).any(|c| {
            crate::placement::diamond_distance(
                w2, false, c.x as i32, c.y as i32, u.x as i32, u.y as i32,
            ) <= 1
        });
        if too_close {
            return Some("too close to a city");
        }
        if self.available_city_slot().is_none() {
            return Some("city capacity reached");
        }
        self.scripts_forbid_city(unit, false)
    }

    /// Whether `civ` may build unit type `t` now (its Rules prerequisite is
    /// known, or none).
    pub fn can_build_unit(&self, rules: &Rules, civ: u8, t: usize) -> bool {
        if civ >= 8 || t >= rules.unit_count() || rules.unit_civ_mask(t) & (1 << civ) == 0 {
            return false;
        }
        match rules.unit_prereq_raw(t) {
            None | Some("nil") => true,
            Some("no") => false,
            Some(abbrev) => {
                let tree = crate::research::TechTree::of(rules);
                self.units_of_nobodys_advance(rules) && self.nobodys_advance(&tree, abbrev)
                    || tree.by_abbrev(abbrev).is_some_and(|k| {
                        self.techs
                            .get(civ as usize)
                            .and_then(|b| b.get(k >> 3))
                            .is_some_and(|b| b >> (k & 7) & 1 != 0)
                    })
            }
        }
    }

    /// The same in a city with the row `y`: field B of `@UNITS_ADVANCED` bars a type from maps, and no city there builds
    /// it (`0x49ed9f`). A game on the first map alone does not ask (engine policy: older games stay as they were).
    pub(crate) fn can_build_unit_at(&self, rules: &Rules, civ: u8, y: u16, t: usize) -> bool {
        let barred = self.map.maps() > 1
            && rules.unit_map_field(t, 1) >> crate::several_maps::map_of(y) & 1 != 0;
        !barred && self.can_build_unit(rules, civ, t)
    }

    /// The decoded initial build item: the buildable defender (role 1) with
    /// the best defence per cost, ties to the later unit; the first
    /// buildable unit if there is no defender.
    pub fn initial_build(&self, rules: &Rules, civ: u8, y: u16) -> i8 {
        let n = rules.unit_names().len();
        let mut item = (0..n)
            .find(|&t| self.can_build_unit_at(rules, civ, y, t))
            .unwrap_or(0);
        let mut best = 0;
        for t in 2..n.min(80) {
            if rules.unit_role(t) != Some(ROLE_DEFEND) || !self.can_build_unit_at(rules, civ, y, t)
            {
                continue;
            }
            let cost = rules.unit_cost(t).unwrap_or(1).max(1) as i32;
            let score = rules.unit_defense(t).unwrap_or(0) as i32 / cost;
            if score >= best {
                best = score;
                item = t;
            }
        }
        item as i8
    }

    /// Found a city with `unit` (checked by [`WorldState::found_city_problem`]);
    /// returns the new city's index.
    pub fn found_city(&mut self, rules: &Rules, unit: usize) -> Result<usize, &'static str> {
        if let Some(why) = self.found_city_problem(rules, unit) {
            return Err(why);
        }
        self.found_city_from_unit(rules, unit)
    }

    /// The original AI already selected the site before calling the founding callback.
    pub(crate) fn found_native_city(
        &mut self,
        rules: &Rules,
        unit: usize,
    ) -> Result<usize, &'static str> {
        let u = &self.units[unit];
        if self
            .map
            .terrain_at(u.x, u.y)
            .is_none_or(|t| t == OCEAN_TERRAIN)
        {
            return Err("not on land");
        }
        if self.city_at(u.x, u.y).is_some() {
            return Err("city already here");
        }
        // The original's unit AI is asked at `0x4a327e`.
        if let Some(why) = self.scripts_forbid_city(unit, false) {
            return Err(why);
        }
        self.found_city_from_unit(rules, unit)
    }

    fn found_city_from_unit(&mut self, rules: &Rules, unit: usize) -> Result<usize, &'static str> {
        let (x, y, civ) = {
            let u = &self.units[unit];
            (u.x, u.y, u.owner)
        };
        let idx = self
            .create_city(rules, civ, x, y)
            .ok_or("city capacity reached")?;
        self.units[unit].id = 0;
        self.units[unit].x = 0xFFFF;
        self.units[unit].y = 0xFFFF;
        Ok(idx)
    }

    /// Shared city creation for settlers and hut tribes. Creating a city
    /// does not itself consume a unit (`0x54af76` calls `0x432810`).
    pub(crate) fn available_city_slot(&self) -> Option<usize> {
        self.cities
            .iter()
            .position(|c| c.city_id == 0)
            .or_else(|| (self.cities.len() < self.most_cities()).then_some(self.cities.len()))
    }

    pub(crate) fn create_city(&mut self, rules: &Rules, civ: u8, x: u16, y: u16) -> Option<usize> {
        let idx = self.available_city_slot()?;
        let first = !self
            .cities
            .iter()
            .any(|c| c.city_id != 0 && (c.owner & 0x0F) as u8 == civ);
        let n = self
            .cities
            .iter()
            .filter(|c| c.city_id != 0 && (c.owner & 0x0F) as u8 == civ)
            .count()
            + 1;
        let plural = self
            .civs
            .iter()
            .find(|c| c.id == civ)
            .map_or_else(|| format!("Civ{civ}"), |c| c.plural.clone());
        let w2 = 2 * self.map.stored_w as i32;
        let coastal = (0..8).any(|k| {
            let (dx, dy) = [
                (1, -1),
                (2, 0),
                (1, 1),
                (0, 2),
                (-1, 1),
                (-2, 0),
                (-1, -1),
                (0, -2),
            ][k];
            let nx = self.column(x as i32 + dx) as u16;
            let ny = y as i32 + dy;
            ny >= 0 && self.map.terrain_at(nx, ny as u16) == Some(OCEAN_TERRAIN)
        });
        let mut buildings = [0u8; 5];
        if first {
            buildings[PALACE >> 3] |= 1 << (PALACE & 7);
        }
        // Imported identities are preserved; retain the creation counter when
        // the city carrying the highest identity is destroyed.
        let max = self.cities.iter().map(|c| c.city_id).max().unwrap_or(0);
        self.next_city_id = self.next_city_id.max(max.wrapping_add(1));
        let city_id = self.next_city_id;
        self.next_city_id = self.next_city_id.wrapping_add(1);
        let building = self.initial_build(rules, civ, y);
        // The original leaves a city without a list nameless; ours keeps the number (engine policy).
        let named = self.next_city_name(rules, civ);
        if let Some((leader, counter, _)) = &named {
            self.name_counters[*leader] = *counter;
        }
        let name = (named.and_then(|(_, _, name)| name)).unwrap_or_else(|| format!("{plural} {n}"));
        let city = City {
            map_id: 0,
            name,
            x,
            y,
            size: 1,
            owner: civ as u16,
            city_id,
            original_owner: civ,
            // Original 0x432b4f..0x432ba9 initializes global knowledge
            // only if the Apollo table entry is nonnegative.
            known_to: if self.wonders[25] >= 0 { 255 } else { 0 },
            known_sizes: [u8::from(self.wonders[25] >= 0); 8],
            gross_food: 0,
            gross_shields: 0,
            gross_trade: 0,
            net_science: 0,
            net_taxes: 0,
            happy: 0,
            unhappy: 0,
            specialists: 0,
            route_trade: 0,
            route_count: 0,
            route_commodities: [-1; 3],
            route_partners: [-1; 3],
            route_supply: [0; 3],
            route_demand: [0; 3],
            food_box: 0,
            shield_box: 0,
            worked: 1 << CENTRE,
            buildings,
            flags: CITY_REFRESH | if coastal { 0x80 } else { 0 },
            building,
        };
        if idx == self.cities.len() {
            self.cities.push(city);
        } else {
            self.cities[idx] = city;
        }
        self.city_counts[civ as usize] = self.city_counts[civ as usize].wrapping_add(1);
        // first worked tile (engine rule): most food, then shields, trade
        let best = (0..CENTRE)
            .filter(|&k| {
                let ty = y as i32 + RADIUS_DY[k];
                ty >= 0
                    && self.map.stored_index(0, ty as u16).is_some()
                    && (0..w2).contains(&self.column(x as i32 + RADIUS_DX[k]))
                    && self.cities.iter().filter(|c| c.city_id != 0).all(|c| {
                        !(c.x as i32 == self.column(x as i32 + RADIUS_DX[k]) && c.y as i32 == ty)
                    })
            })
            .max_by_key(|&k| {
                let v = self.tile_yield(rules, idx, k);
                (v[0], v[1], v[2], std::cmp::Reverse(k))
            });
        if let Some(k) = best {
            self.cities[idx].worked |= 1 << k;
        }
        // `0x432a3c`.
        self.take_transporter_away((x, y));
        if let Some(i) = self.map.stored_index(x, y) {
            // `0x432a56` and `0x432a70`: the city bit set, the fortress bit cleared; both would read as an airbase.
            self.map.improvements[i] = self.map.improvements[i] & !0x40 | 0x02;
            self.map.owner[i] = civ & 0x0F;
        }
        if self.corrected(LATE_FIRST_CITY) {
            self.late_first_city(rules, idx);
        }
        self.claim_founded_tiles((x, y), civ);
        self.track_production_foundation(idx);
        // create_city ends with the supply/demand refresh (0x43335a), which clears the
        // refresh flag it set.
        self.refresh_supply_demand(rules, idx);
        // yields so the turn loop does not skip the young city
        let out = self.city_output(rules, idx);
        let c = &mut self.cities[idx];
        c.gross_food = out.food.clamp(0, 255) as u8;
        c.gross_shields = out.shields.clamp(0, 255) as u8;
        c.gross_trade = out.trade.clamp(0, u16::MAX as i32) as u16;
        // `0x4333e9`, at the end of the original's routine: for villages, new tribes and scripts too.
        self.tell_scripts(crate::scripts::Hook::CityFounded { city: idx });
        Some(idx)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests_support::synthetic_save;

    const RULES: &str = "@COSMIC\n3 ; road\n2 ; trireme\n2 ; food\n10 ; food rows\n\
10 ; shield rows\n@UNITS\nSettlers, nil, 0, 1., 0, 0a, 1d, 1h, 1f, 3, 0, 5, nil, 000000000000000\n\
Engineers, nil, 0, 2., 0, 0a, 2d, 2h, 1f, 4, 0, 5, Exp, 000000000000000\n\
Warriors, nil, 0, 1., 0, 1a, 1d, 1h, 1f, 1, 0, 1, nil, 000000000000000\n\
Phalanx, nil, 0, 1., 0, 1a, 2d, 1h, 1f, 2, 0, 1, nil, 000000000000000\n\
Pikemen, nil, 0, 1., 0, 1a, 2d, 1h, 1f, 2, 0, 1, Feu, 000000000000000\n\
@IMPROVE\nNothing, 0, 0, nil\nPalace, 10, 0, nil\n\
@TERRAIN\nDesert, 1, 2, 0, 1, 0\nPlains, 1, 2, 1, 1, 0\nGrassland, 1, 2, 2, 0, 0\n";

    /// Every founding of `tools/late_first_city_check.py` (#884).
    #[test]
    fn native_late_first_city_vectors() {
        let (mut larger, mut units, mut watered) = (0, 0, 0);
        for line in include_str!("../../../docs/evidence/late-first-city-vectors.txt")
            .lines()
            .filter(|l| !l.starts_with('#'))
        {
            let list = |f: &str| -> Vec<Vec<i64>> {
                (f.split('+').filter(|r| *r != "-"))
                    .map(|r| r.split(',').map(|v| v.parse().unwrap()).collect())
                    .collect()
            };
            let f: Vec<&str> = line.split(' ').collect();
            let n = |k: usize| f[k].parse::<i64>().unwrap();
            let (at, irrigable) = (list(f[5])[0].clone(), n(6));
            let mut text = String::from("@TERRAIN\n");
            for t in 0..11 {
                let yes = if irrigable >> t & 1 != 0 { "yes" } else { "no" };
                text += &format!("Ground, 1, 2, 1, 1, 1, {yes}, 1, 5, 1, no, 0, 0, 0, no, no\n");
            }
            text += "\n@UNITS\n";
            for t in 0..24 {
                text += &format!(
                    "Unit{t}, nil, 0, 1., 0, 1a, 1d, 1h, 1f, 1, 0, 1, nil, 000000000000000\n"
                );
            }
            text += "\n@INITIAL_SETTINGS\n0,0,1\n0,0,1\n0,0,1\n0,0,1\n0,0,1\n";
            text += &format!("0,{},1\n", f[8]);
            let rules = tot_kit::parse_rules(&text);
            let mut w = crate::boot(&synthetic_save(), 1);
            let civ = n(1) as u8;
            (w.turn, w.human_mask) = (n(0) as i16, n(2) as u8);
            w.game_flags = if f[4] == "1" { 0x8010 } else { 0x10 };
            w.ai_state.leader_ids = [5; 8];
            w.units.iter_mut().for_each(|u| u.id = 0);
            w.map.stored_w = 10;
            w.map.stored_h = 20;
            w.map.terrain = vec![0; 200];
            w.map.improvements = vec![0; 200];
            w.map.visible = vec![0; 200];
            w.map.owner = vec![0x0f; 200];
            for t in list(f[9]) {
                let i = w.map.stored_index(t[0] as u16, t[1] as u16).unwrap();
                w.map.terrain[i] = t[2] as u8;
                w.map.improvements[i] = t[3] as u8;
                w.map.visible[i] = t[4] as u8;
            }
            w.city_counts[usize::from(civ)] = n(3) as i16;
            let mut city = w.cities[0].clone();
            (city.x, city.y, city.owner) = (at[0] as u16, at[1] as u16, u16::from(civ));
            (city.size, city.buildings, city.building) = (1, [0; 5], n(7) as i8);
            w.cities = vec![city];
            let before = w.map.clone();
            w.late_first_city(&rules, 0);
            let c = &mut w.cities[0];
            if n(3) == 1 {
                // The Palace of a first city is `create_city`'s.
                c.buildings[0] |= 1 << PALACE;
            }
            let built: String = c.buildings.iter().map(|b| format!("{b:02x}")).collect();
            assert_eq!(
                (c.size.to_string(), built.as_str()),
                (f[11].to_string(), f[12]),
                "{line}"
            );
            let unit = w.units.iter().find(|u| u.id != 0);
            assert_eq!(unit.map_or(-1, |u| i64::from(u.type_id)), n(13), "{line}");
            assert!(unit.is_none_or(|u| (u.x, u.y, u.owner) == (at[0] as u16, at[1] as u16, civ)));
            // The new unit's own sight is not the block's.
            let mut changed = Vec::new();
            for y in 0..20u16 {
                for x in (y % 2..20).step_by(2) {
                    let i = w.map.stored_index(x, y).unwrap();
                    let now = (w.map.improvements[i], w.map.visible[i]);
                    if now != (before.improvements[i], before.visible[i]) {
                        changed.push(vec![i64::from(x), i64::from(y), now.0.into(), now.1.into()]);
                    }
                    watered += usize::from(now.0 != before.improvements[i]);
                }
            }
            assert_eq!(changed, list(f[14]), "{line}");
            larger += usize::from(f[11] != "1");
            units += usize::from(unit.is_some());
        }
        assert_eq!((larger, units, watered), (276, 337, 799));
    }

    #[test]
    fn native_city_slot_vectors() {
        let rules = tot_kit::parse_rules(RULES);
        for line in include_str!("../../../docs/evidence/city-allocation-vectors.txt")
            .lines()
            .filter(|l| !l.starts_with('#'))
        {
            let mut fields = line.split_whitespace();
            let kind = fields.next().unwrap();
            let v: Vec<i64> = fields.map(|x| x.parse().unwrap()).collect();
            let mut w = crate::boot(&synthetic_save(), 1);
            if kind == "I" {
                w.cities.clear();
                w.next_city_id = v[0] as u32;
                let slot = w.create_city(&rules, 1, 6, 0).unwrap();
                assert_eq!(w.cities[slot].city_id as i64, v[1], "{line}");
                assert_eq!(w.next_city_id as i64, v[2], "{line}");
                assert!(w.destroy_surface_city(&rules, slot));
                let slot = w.create_city(&rules, 1, 6, 0).unwrap();
                assert_eq!(
                    w.cities[slot].city_id as i64, v[2],
                    "counter survives deletion"
                );
                continue;
            }
            let template = w.cities[0].clone();
            w.cities.resize(v[0] as usize, template);
            w.cities.truncate(v[0] as usize);
            for (k, c) in w.cities.iter_mut().enumerate() {
                c.city_id = 0x10000 + k as u32;
            }
            if kind == "A" {
                w.human_mask = if v[1] != 0 { 2 } else { 0 };
                if v[2] >= 0 {
                    w.cities[v[2] as usize].city_id = 0;
                }
                assert_eq!(
                    w.available_city_slot().map_or(-1, |i| i as i64),
                    v[3],
                    "{line}"
                );
                let result = w.create_city(&rules, 1, 6, 0);
                assert_eq!(result.map_or(-1, |i| i as i64), v[3], "{line}");
                assert_eq!(w.cities.len() as i64, v[4], "{line}");
            } else {
                // Leave another trailing dead record: native deletion removes
                // exactly the selected last slot, without trimming earlier ones.
                if w.cities.len() > 1 {
                    let n = w.cities.len();
                    w.cities[n - 2].city_id = 0;
                }
                w.cities[v[1] as usize].city_id = 1;
                w.cities[v[1] as usize].map_id = 0;
                assert!(w.destroy_surface_city(&rules, v[1] as usize));
                assert_eq!(w.cities.len() as i64, v[2], "{line}");
            }
        }
    }

    /// The decoded first build: best defence/cost among buildable role-1
    /// units, ties to the later one (Warriors 1/1 = Phalanx 2/2 → Phalanx;
    /// Pikemen needs Feudalism).
    #[test]
    fn initial_build_is_the_best_affordable_defender() {
        let rules = tot_kit::parse_rules(RULES);
        let w = crate::boot(&synthetic_save(), 1);
        assert_eq!(w.initial_build(&rules, 1, 0), 3);
    }

    /// Founding: only settlers, only on land away from cities; the settler
    /// is consumed, the city starts at size 1 with the tile marked, and a
    /// civ's first city gets the Palace.
    #[test]
    fn founding_rules() {
        let rules = tot_kit::parse_rules(RULES);
        let mut w = crate::boot(&synthetic_save(), 1);
        for (i, c) in w.cities.iter_mut().enumerate() {
            c.city_id = i as u32 + 1;
        }
        let mut u = w.units[0].clone();
        u.type_id = 2; // Warriors
        u.owner = 3;
        u.x = 7;
        u.y = 3;
        u.id = 99;
        w.units.push(u.clone());
        let warrior = w.units.len() - 1;
        assert_eq!(w.found_city(&rules, warrior), Err("not a settler"));
        let near = w.cities[0].clone();
        u.type_id = 0;
        u.x = near.x + 1;
        u.y = near.y + 1;
        u.id = 100;
        w.units.push(u.clone());
        assert_eq!(
            w.found_city(&rules, w.units.len() - 1),
            Err("too close to a city")
        );
        // a civ with no city founds its first one far from the others
        w.cities.retain(|c| c.owner != 3);
        u.x = 6;
        u.y = 0;
        u.id = 101;
        let far_ok = w.cities.iter().all(|c| {
            crate::placement::diamond_distance(8, false, c.x as i32, c.y as i32, 6, 0) > 1
        });
        assert!(far_ok, "the fixture tile (6,0) is clear of cities");
        w.units.push(u);
        let s = w.units.len() - 1;
        let site = w.map.stored_index(6, 0).unwrap();
        w.map.improvements[site] = 0x40 | 0x10;
        {
            let c = w.found_city(&rules, s).unwrap();
            assert_eq!(w.units[s].id, 0, "settler consumed");
            let city = &w.cities[c];
            assert_eq!((city.size, city.owner, city.building), (1, 3, 3));
            assert!(city.has_building(PALACE), "first city gets the Palace");
            let i = w.map.stored_index(6, 0).unwrap();
            // The original on every byte: `(before & 0xbf) | 2` (tools/ai_visit_staged_check.py).
            assert_eq!(
                w.map.improvements[i] & 0x52,
                0x12,
                "a fortress goes, a road stays"
            );
            assert_eq!(
                city.flags & CITY_REFRESH,
                0,
                "create_city's own supply/demand refresh clears it"
            );
            assert!(
                city.route_supply.iter().all(|&v| (0..16).contains(&v)),
                "the refresh chose three supplies: {:?}",
                city.route_supply
            );
            w.run_turn(&rules, None);
            assert_eq!(w.cities[c].flags & CITY_REFRESH, 0);
        }
    }
}
