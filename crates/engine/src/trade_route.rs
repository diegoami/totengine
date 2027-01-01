//! Establish trade route: the caravan's arrival routine `0x4338a8` (#566).
//!
//! Native-verified (`tools/trade_route_check.py`, `docs/evidence/trade-route-delivery-vectors.txt`,
//! evidence §Establish trade route). A caravan (or Freight) entering a city by the Caravan
//! Options menu ([`crate::caravan`], item 1) is used up and
//!
//! * pays a one-time **delivery bonus** from the distance between its home city and the
//!   destination, the two cities' cached trade, the commodity it carries and its techs
//!   ([`route_revenue`]), into the treasury and the research box (a food caravan, a
//!   negative commodity, feeds the destination instead: half a food box);
//! * lowers both civs' attitudes towards each other by 10;
//! * puts the route in both cities' slots with `0x433585` ([`WorldState::add_route`]): an
//!   existing route is kept, a free slot is filled, otherwise the weakest route is replaced
//!   when the partner's trade is not below its value; a second route follows for the best of
//!   the destination's three supplies, chosen with three CRT `rand()` draws.
//!
//! Writing a slot sets the city's refresh flag `0x20000` and runs the supply/demand refresh
//! `0x430232` ([`crate::supply_demand`]) on both cities, so the return route picks from the
//! destination's refreshed supplies. Not ported: the messages. The unit's commodity is its record byte `+0x0f` (`Unit::work`).

use tot_kit::Rules;

use crate::WorldState;

/// The unit type that earns half as much again (`0x433b07`, Freight).
pub const FREIGHT_TYPE: u8 = 0x31;
/// Techs the bonus tests (`0x49c820`): two that double it before turn 200 when both are
/// missing, two that take a third off.
const TECH_EARLY_A: usize = 0x26;
const TECH_EARLY_B: usize = 0x39;
const TECH_CUT_A: usize = 0x43;
const TECH_CUT_B: usize = 0x1e;
/// Improvements the routine reads (`0x43002e`): Airport and Superhighways.
const AIRPORT: usize = 32;
const SUPERHIGHWAYS: usize = 25;
/// The attitude change both civs get (`0x447160`).
const ATTITUDE_DROP: i32 = -10;

/// The commodity multiplier of the bonus (`0x433c1c..0x433caa`, jump table `0x433c76` on
/// `commodity - 3`): the share of the bonus added per demand match.
fn commodity_bonus(value: i32, commodity: i32) -> i32 {
    match commodity - 3 {
        0 | 2 | 5 | 7 => (value - (value >> 31)) >> 1,
        6 | 8 | 9 | 10 => value,
        11 => (value * 3 - ((value * 3) >> 31)) >> 1,
        12 => value * 2,
        _ => 0,
    }
}

/// Everything about a delivery the bonus formula reads, apart from the two cities.
#[derive(Debug, Clone, Copy)]
pub struct Delivery {
    pub civ: u8,
    pub unit_type: u8,
    /// The commodity the caravan carries (record byte `+0x0f`, signed).
    pub commodity: i32,
    /// The connection factor `0x471a13(civ, dest, home)`.
    pub connection: i32,
    /// `0x4a1ae0(civ)`: the research cost the bonus is capped by.
    pub research_cost: i32,
    /// Game-flags word `0x607640` (bit 4: four fifths of the distance, bit 8: five fourths).
    pub flags: u16,
}

/// The one-time delivery bonus (`0x4338a8..0x433dfb`), before the treasury gets it. `rand` is
/// the CRT `rand()` (one draw).
pub fn route_revenue(
    w: &WorldState,
    rules: &Rules,
    d: &Delivery,
    home: usize,
    dest: usize,
    rand: &mut dyn FnMut() -> i32,
) -> i32 {
    let (h, c) = (&w.cities[home], &w.cities[dest]);
    let mut v = w.route_distance(
        i32::from(c.x),
        i32::from(c.y),
        i32::from(h.x),
        i32::from(h.y),
    );
    if d.flags & 4 != 0 {
        v = v * 4 / 5;
    }
    if d.flags & 8 != 0 {
        let five = v * 5;
        v = (five + ((five >> 31) & 3)) >> 2;
    }
    v += 10;
    v = (i32::from(h.route_trade) + i32::from(c.route_trade)) * v / 24;
    let land = |x: u16, y: u16| w.map.stored_index(x, y).map(|i| w.map.landmass[i]);
    let (home_land, dest_land) = (land(h.x, h.y), land(c.x, c.y));
    if home_land != dest_land {
        v <<= 1;
    }
    if c.owner as u8 == d.civ {
        v >>= 1;
    }
    if d.unit_type == FREIGHT_TYPE {
        v += v >> 1;
    }
    let mut conn = d.connection;
    if c.has_building(AIRPORT) && h.has_building(AIRPORT) {
        conn += if home_land == dest_land { 1 } else { 2 };
    }
    conn += i32::from(c.has_building(SUPERHIGHWAYS)) + i32::from(h.has_building(SUPERHIGHWAYS));
    v += (conn * v) >> 1;
    let bonus = commodity_bonus(v, d.commodity);
    for k in 0..3 {
        if i32::from(c.route_demand[k]) == d.commodity {
            v = (v << 1) + bonus;
        }
    }
    let tech = |t| w.civ_has_tech(d.civ, t);
    if w.turn < 200 && !tech(TECH_EARLY_A) && !tech(TECH_EARLY_B) {
        v <<= 1;
    }
    if tech(TECH_CUT_A) {
        v -= v / 3;
    }
    if tech(TECH_CUT_B) {
        v -= v / 3;
    }
    let cap = (2 * d.research_cost / 3).clamp(200 + rand() % 10, 30000);
    let _ = rules;
    v.clamp(0, cap.max(0))
}

/// How a route ended up in a city's slots.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Slot {
    Kept,
    Filled,
    Replaced,
    Refused,
}

impl WorldState {
    /// The distance `0x566dad` between two tiles.
    fn route_distance(&self, x1: i32, y1: i32, x2: i32, y2: i32) -> i32 {
        crate::placement::diamond_distance(
            2 * self.map.stored_w as i32,
            self.game_flags & 0x8000 != 0,
            x1,
            // By the coordinates alone: `0x4338a8..0x433dfb` asks neither city for its map.
            crate::several_maps::without_map(y1.max(0) as u16).into(),
            x2,
            crate::several_maps::without_map(y2.max(0) as u16).into(),
        )
    }

    /// `0x433585(a, b, commodity)`: add the route `a -> b` to city `a`'s slots, keeping an
    /// existing one. `connection` is `0x471a13(owner, from, to)`; `refresh` is the
    /// supply/demand refresh `0x430232`, run on `a` then `b` after a slot is written.
    fn add_route(
        &mut self,
        a: usize,
        b: usize,
        commodity: i32,
        connection: &Connection,
        refresh: &Refresh,
    ) -> Slot {
        let count = i32::from(self.cities[a].route_count);
        for i in 0..count.max(0) as usize {
            let c = &self.cities[a];
            if c.route_partners.get(i) == Some(&(b as i16))
                && i32::from(c.route_commodities.get(i).copied().unwrap_or(0)) == commodity
            {
                return Slot::Kept;
            }
        }
        if count < 3 {
            let slot = count.max(0) as usize;
            self.cities[a].route_count += 1;
            self.set_route_slot(a, slot, b, commodity);
            refresh(self, a);
            refresh(self, b);
            return Slot::Filled;
        }
        let mut best = 9999;
        let mut weakest = 0;
        for i in 0..3 {
            if self.cities[a].route_commodities[i] < 0 && commodity < 0 {
                return Slot::Refused;
            }
            let Some(p) = usize::try_from(self.cities[a].route_partners[i])
                .ok()
                .filter(|&p| p < self.cities.len())
            else {
                continue;
            };
            let (ca, cp) = (&self.cities[a], &self.cities[p]);
            let mut value = i32::from(cp.route_trade);
            let mut conn = connection(self, (ca.owner & 15) as u8, (ca.x, ca.y), (cp.x, cp.y));
            if ca.has_building(AIRPORT) && cp.has_building(AIRPORT) {
                conn = conn.max(1);
            }
            if conn != 0 {
                value += (conn * value) >> 1;
            }
            if cp.owner == ca.owner {
                value >>= 1;
            }
            if value < best {
                best = value;
                weakest = i;
            }
        }
        if i32::from(self.cities[b].route_trade) < best {
            return Slot::Refused;
        }
        self.set_route_slot(a, weakest, b, commodity);
        refresh(self, a);
        refresh(self, b);
        Slot::Replaced
    }

    /// `0x433518`: write one route slot and set the city's refresh flag `0x20000`.
    pub(crate) fn set_route_slot(&mut self, a: usize, slot: usize, b: usize, commodity: i32) {
        let c = &mut self.cities[a];
        c.route_partners[slot] = b as i16;
        c.route_commodities[slot] = commodity.clamp(-1, 15) as i8;
        c.flags |= crate::founding::CITY_REFRESH;
    }

    /// The home city a caravan delivers from: its own, else the nearest city of its civ
    /// (`0x42fffc`), else city 0.
    fn caravan_home(&self, unit: usize) -> usize {
        let u = &self.units[unit];
        if u.home != crate::NO_HOME {
            return usize::from(u.home);
        }
        self.cities
            .iter()
            .enumerate()
            .filter(|(_, c)| c.city_id != 0 && c.map_id == 0 && c.owner as u8 == u.owner)
            .map(|(i, c)| {
                let d = self.route_distance(
                    i32::from(c.x),
                    i32::from(c.y),
                    i32::from(u.x),
                    i32::from(u.y),
                );
                (d, std::cmp::Reverse(i), i)
            })
            .min()
            .map_or(0, |(_, _, i)| i)
    }

    /// Apply the arrival of the caravan `unit` in `dest` (`0x4338a8`): the bonus, the route
    /// slots and the removal of the unit. `env` supplies the figures the engine has no model
    /// for in a test (the research cost, the food rows and the connection factor).
    pub(crate) fn apply_route(
        &mut self,
        rules: &Rules,
        unit: usize,
        dest: usize,
        research_cost: i32,
        food_rows: i32,
        hooks: &RouteHooks<'_>,
    ) -> RouteDelivery {
        let (connection, refresh) = (hooks.connection, hooks.refresh);
        let u = self.units[unit].clone();
        let civ = u.owner;
        let commodity = i32::from(u.work as i8);
        let home = self.caravan_home(unit);
        let (dc, hc) = (&self.cities[dest], &self.cities[home]);
        let delivery = Delivery {
            civ,
            unit_type: u.type_id,
            commodity,
            connection: connection(self, civ, (dc.x, dc.y), (hc.x, hc.y)),
            research_cost,
            flags: self.research_settings.flags,
        };
        let mut rng = self.combat_rng.clone();
        let revenue = route_revenue(self, rules, &delivery, home, dest, &mut || {
            rng.rand() as i32
        });
        self.combat_rng = rng;
        let owner = (self.cities[dest].owner & 15) as usize;
        for (a, b) in [(owner, usize::from(civ)), (usize::from(civ), owner)] {
            let v = i32::from(self.ai_state.attitudes[a][b]) + ATTITUDE_DROP;
            self.ai_state.attitudes[a][b] = v.clamp(0, 100) as u8;
        }
        let (gold, science) = self.paid(rules, revenue);
        if commodity >= 0 {
            self.treasury[usize::from(civ)] += gold;
            let r = &mut self.research[usize::from(civ)];
            r.progress = (i32::from(r.progress) + science) as i16;
        } else {
            let c = &mut self.cities[dest];
            let feast = (i32::from(c.size as i8) + 1) * food_rows / 2;
            c.food_box = (i32::from(c.food_box as i16) + feast) as i16 as u16;
        }
        self.remove_land_unit(unit);
        self.add_route(home, dest, commodity, connection, refresh);
        if commodity >= 0 {
            let supply = self.pick_supply(home, dest, commodity);
            self.add_route(dest, home, supply, connection, refresh);
        }
        RouteDelivery {
            revenue: if commodity >= 0 { gold } else { revenue },
            home,
        }
    }

    /// The loop at `0x434228`: the best of the destination's three supplies for the return
    /// route (three `rand()` draws), -1 when none qualifies.
    fn pick_supply(&mut self, home: usize, dest: usize, cargo: i32) -> i32 {
        let (mut best, mut choice) = (0, -1);
        for k in 0..3 {
            let mut score = (self.combat_rng.rand() & 7) as i32;
            let mut supply = i32::from(self.cities[dest].route_supply[k]);
            if supply >= 0 {
                score += 10;
            } else {
                supply = -supply;
            }
            if supply == cargo {
                continue;
            }
            if score >= 10 {
                for j in 0..3 {
                    if i32::from(self.cities[home].route_demand[j]) == supply {
                        score += 10;
                    }
                }
            }
            if score >= best {
                best = score;
                choice = supply;
            }
        }
        choice
    }
}

/// The connection factor `0x471a13(civ, from, to)`.
pub(crate) type Connection<'a> = dyn Fn(&WorldState, u8, (u16, u16), (u16, u16)) -> i32 + 'a;
/// The supply/demand refresh `0x430232(city)` ([`WorldState::refresh_supply_demand`]).
pub(crate) type Refresh<'a> = dyn Fn(&mut WorldState, usize) + 'a;

/// The two callees [`WorldState::apply_route`] takes from its caller: the connection factor
/// and the supply/demand refresh.
pub(crate) struct RouteHooks<'a> {
    pub connection: &'a Connection<'a>,
    pub refresh: &'a Refresh<'a>,
}

/// What an arrival delivered.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RouteDelivery {
    /// The bonus (zero for a food caravan, which feeds the city instead).
    pub revenue: i32,
    /// The city the caravan delivered from.
    pub home: usize,
}

impl WorldState {
    /// Establish trade route from the Caravan Options menu: the caravan `unit` of `civ`
    /// delivers to `dest` ([`crate::caravan`] says whether the menu offers it).
    pub fn establish_route(
        &mut self,
        rules: &Rules,
        civ: u8,
        unit: usize,
        dest: usize,
    ) -> Result<RouteDelivery, &'static str> {
        self.live_unit(civ, unit)?;
        match self.caravan_arrival(rules, civ, unit, dest) {
            crate::caravan::Arrival::Menu(items)
                if items.contains(&crate::caravan::ESTABLISH_ROUTE) => {}
            crate::caravan::Arrival::Route => {}
            _ => return Err("this caravan cannot establish a trade route there"),
        }
        let research_cost = self.research_cost(rules, civ).unwrap_or(0);
        let rows = self.city_growth_context(rules, dest).map_or(10, |g| g.rows);
        Ok(self.apply_route(
            rules,
            unit,
            dest,
            research_cost,
            rows,
            &RouteHooks {
                connection: &|w, civ, a, b| w.road_connection(rules, civ, a, b),
                refresh: &|w, city| {
                    w.refresh_supply_demand(rules, city);
                },
            },
        ))
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::combat::CrtRand;

    fn num(s: &str) -> i64 {
        s.parse().unwrap()
    }

    fn list(s: &str) -> Vec<i64> {
        if s == "-" {
            Vec::new()
        } else {
            s.split('+').map(num).collect()
        }
    }

    /// Fill city `slot` from the probe's city text (`x,y,owner,size,trade,count,p:c x3,
    /// supply,demand,flags`).
    fn describe(w: &mut WorldState, slot: usize, text: &str) {
        let p: Vec<&str> = text.split(',').collect();
        let c = &mut w.cities[slot];
        c.city_id = 900 + slot as u32;
        (c.x, c.y, c.owner) = (num(p[0]) as u16, num(p[1]) as u16, num(p[2]) as u16);
        c.size = num(p[3]) as _;
        c.route_trade = num(p[4]) as i16;
        c.route_count = num(p[5]) as i8;
        for k in 0..3 {
            let (partner, commodity) = p[6 + k].split_once(':').unwrap();
            c.route_partners[k] = num(partner) as i16;
            c.route_commodities[k] = num(commodity) as i8;
        }
        c.route_supply = std::array::from_fn(|k| list(p[9])[k] as i8);
        c.route_demand = std::array::from_fn(|k| list(p[10])[k] as i8);
        c.buildings = [0; 5];
        if p[11].contains('a') {
            c.buildings[AIRPORT / 8] |= 1 << (AIRPORT % 8);
        }
        if p[11].contains('h') {
            c.buildings[SUPERHIGHWAYS / 8] |= 1 << (SUPERHIGHWAYS % 8);
        }
        c.food_box = 0;
        c.flags = 0;
    }

    /// Every native arrival (`tools/trade_route_check.py`, 1,500 contexts): the bonus paid, the
    /// food caravan's feast, the attitude changes, the route slots of both cities and the
    /// `rand()` stream.
    #[test]
    fn native_trade_route_vectors() {
        let mut seen = [0; 5];
        let text = include_str!("../../../docs/evidence/trade-route-delivery-vectors.txt");
        for line in text.lines().filter(|l| !l.starts_with('#')) {
            for (n, is) in seen.iter_mut().zip(replay(line, None)) {
                *n += usize::from(is);
            }
        }
        let [goods, food, replaced, homeless, capped] = seen;
        assert!(
            goods >= 800 && food >= 100 && replaced >= 100 && homeless >= 50 && capped >= 100,
            "{goods} {food} {replaced} {homeless} {capped}"
        );
    }

    /// One arrival of `tools/trade_route_check.py`, with ToTPP's rows about trade if any are given
    /// (`tools/totpp_production_check.py`): whether it brought goods or food, replaced a route, came from nowhere, and
    /// brought 200 or more.
    pub(crate) fn replay(line: &str, rows: Option<&str>) -> [bool; 5] {
        let base = crate::boot(&crate::tests_support::synthetic_save(), 1);
        let unit_template = base.units.iter().find(|u| u.id != 0).unwrap().clone();
        let city_template = base.cities[0].clone();
        let mut rules = tot_kit::parse_rules("@COSMIC\n3\n2\n2\n10\n10\n\n");
        let f: Vec<&str> = line.split_whitespace().collect();
        let arrow = f.iter().position(|&t| t == "->").unwrap();
        assert_eq!(arrow, 22, "{line}");
        let (human, civ, unit_type, commodity) =
            (num(f[0]) as u8, num(f[1]) as u8, num(f[2]) as u8, num(f[3]));
        let (has_home, flags, turn) = (num(f[4]) != 0, num(f[5]) as u16, num(f[6]) as i16);
        let techs: Vec<bool> = f[7].chars().map(|c| c == '1').collect();
        let (connection, research_cost, seed) =
            (num(f[8]) as i32, num(f[9]) as i32, num(f[10]) as u32);
        let (treasury, bulbs, feast) = (num(f[11]) as i32, num(f[12]) as i16, num(f[13]) as i32);
        let lands: Vec<u8> = f[14].split(',').map(|v| v.parse().unwrap()).collect();
        let mut w = base.clone();
        if let Some(rows) = rows {
            crate::totpp::tests::add(&mut rules, rows);
            w.corrections |= crate::totpp::SCENARIO_PRODUCTION;
        }
        w.cities = (0..8)
            .map(|_| {
                let mut c = city_template.clone();
                c.city_id = 0;
                c
            })
            .collect();
        for slot in 0..7 {
            describe(&mut w, slot, f[15 + slot]);
        }
        let n = 200;
        let mut landmass = vec![0u8; n];
        for (slot, land) in [(2, lands[0]), (3, lands[1])] {
            let (x, y) = (w.cities[slot].x as usize, w.cities[slot].y as usize);
            landmass[y * 10 + x / 2] = land;
        }
        w.map = crate::MapState {
            stored_w: 10,
            stored_h: 20,
            terrain: vec![2; n],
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
            improvements: vec![0; n],
            visible: vec![0; n],
            known_improvements: std::array::from_fn(|_| vec![0; n]),
            owner: vec![15; n],
            resource_seed: 0,
            huts_enabled: false,
            other_seeds: Vec::new(),
        };
        w.human_mask = human;
        w.game_flags = 0x10;
        w.turn = turn;
        w.research_settings.flags = flags;
        w.techs = [[0; 32]; 8];
        for (t, on) in [TECH_EARLY_A, TECH_EARLY_B, TECH_CUT_A, TECH_CUT_B]
            .iter()
            .zip(&techs)
        {
            if *on {
                w.techs[usize::from(civ)][t >> 3] |= 1 << (t & 7);
            }
        }
        w.treasury[usize::from(civ)] = treasury;
        w.research[usize::from(civ)].progress = bulbs;
        w.ai_state.attitudes = [[50; 8]; 8];
        w.combat_rng = CrtRand::new(seed);
        let mut dead = unit_template.clone();
        dead.id = 0;
        w.units = vec![dead; 8].into();
        let (hx, hy) = (w.cities[2].x, w.cities[2].y);
        let u = &mut w.units[5];
        *u = unit_template.clone();
        (u.id, u.type_id, u.owner, u.x, u.y) = (100, unit_type, civ, hx, hy);
        u.work = commodity as u8;
        u.home = if has_home { 2 } else { crate::NO_HOME };
        let fixed = |_: &WorldState, _: u8, _: (u16, u16), _: (u16, u16)| connection;
        // The probe recorded the refreshes 0x430232 instead of running them.
        let refreshed = std::cell::RefCell::new(Vec::new());
        let record = |_: &mut WorldState, city: usize| {
            refreshed.borrow_mut().push(format!("refresh:{city}"));
        };
        let hooks = RouteHooks {
            connection: &fixed,
            refresh: &record,
        };
        let delivery = w.apply_route(&rules, 5, 3, research_cost, feast, &hooks);
        // The native outcome.
        let events: Vec<&str> = f[arrow + 1].split('+').collect();
        let (treasury_after, bulbs_after) = (num(f[arrow + 2]) as i32, num(f[arrow + 3]) as i16);
        assert_eq!(w.treasury[usize::from(civ)], treasury_after, "{line}");
        assert_eq!(w.research[usize::from(civ)].progress, bulbs_after, "{line}");
        assert!(events.contains(&"delete:5"), "{line}");
        let native: Vec<&str> = events
            .iter()
            .copied()
            .filter(|e| e.starts_with("refresh:"))
            .collect();
        assert_eq!(
            *refreshed.borrow(),
            native,
            "the refresh calls, in order: {line}"
        );
        assert_eq!(w.units[5].id, 0, "{line}");
        let mut attitudes = [[50i32; 8]; 8];
        for e in events.iter().filter(|e| e.starts_with("attitude:")) {
            let p: Vec<i64> = e["attitude:".len()..].split(':').map(num).collect();
            let cell = &mut attitudes[p[0] as usize][p[1] as usize];
            *cell = (*cell + p[2] as i32).clamp(0, 100);
        }
        for a in 0..8 {
            for b in 0..8 {
                assert_eq!(
                    i32::from(w.ai_state.attitudes[a][b]),
                    attitudes[a][b],
                    "{line}"
                );
            }
        }
        for (k, slot) in [2usize, 3].into_iter().enumerate() {
            let p: Vec<&str> = f[arrow + 4 + k].split(',').collect();
            let c = &w.cities[slot];
            assert_eq!(i64::from(c.route_count), num(p[0]), "{line}");
            let commodities = list(p[1]);
            let partners = list(p[2]);
            for i in 0..3 {
                assert_eq!(i64::from(c.route_commodities[i]), commodities[i], "{line}");
                assert_eq!(i64::from(c.route_partners[i]), partners[i], "{line}");
            }
            let flags = u32::from_str_radix(p[3].trim_start_matches("0x"), 16).unwrap();
            assert_eq!(c.flags, flags, "the refresh flag: {line}");
            assert_eq!(i64::from(c.food_box as i16), num(p[4]), "{line}");
        }
        assert_eq!(w.combat_rng.state(), num(f[arrow + 6]) as u32, "{line}");
        let goods = commodity >= 0;
        if goods {
            assert_eq!(delivery.revenue, treasury_after - treasury, "{line}");
        }
        // A full slot table before (three routes) is the replacement branch.
        let full = f[15 + 2].split(',').nth(5) == Some("3");
        [
            goods,
            !goods,
            goods && full,
            !has_home,
            goods && delivery.revenue >= 200,
        ]
    }
}
