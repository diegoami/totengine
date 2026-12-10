//! The Caravan arrival menu and Help Wonder (#566).
//!
//! Native-verified (`tools/caravan_check.py`, `docs/evidence/caravan-vectors.txt`,
//! evidence §Caravan arrival): when a unit of role 7 (Caravan, Freight) is
//! about to step onto a city, the move routine `0x54c69b` asks `0x54bf25`
//! first, and a non-zero answer ends the move (the unit is used up). The
//! routine builds the "Caravan Options" menu a human sees: **Keep moving**
//! (0), **Establish trade route** (1) unless the city is the unit's home, and
//! **Help build WONDER** (2) when the city builds a wonder (production item
//! `<= -0x28`). The menu is shown only to the human whose turn it is, for a
//! caravan entering one of its own cities; otherwise the routine's own flag
//! decides: set means the route routine `0x4338a8`, clear means move on. The
//! flag is cleared for a computer civ's caravan that is home in this city or
//! entering an own city whose flag byte `+0x07` has bit 2, and for a Go To
//! (orders `0x0c`) whose destination is not this city.
//!
//! Help Wonder adds the unit type's cost times the shield row factor
//! (`0x5f5ebc`, @COSMIC row 4: the same figure as Disband's refund) to the
//! city's shield box, tells how many shields the wonder still needs and
//! removes the unit. Establish trade route (`0x4338a8`) is in
//! [`crate::trade_route`]. Not ported: the support refresh flag `0x20000` the
//! original sets on the home city (the engine recomputes support itself). A Go
//! To meets the menu at its destination ([`crate::goto`]). A step whose answer
//! is the route without a menu takes it at once, in a move order or a Go To,
//! before any attack ([`WorldState::caravan_route_on_step`]).

use tot_kit::Rules;

use crate::WorldState;

/// Menu ids: the native dialog item ids.
pub const KEEP_MOVING: u8 = 0;
pub const ESTABLISH_ROUTE: u8 = 1;
pub const HELP_WONDER: u8 = 2;

/// The Caravan-like role (`@UNITS` role 7).
pub const ROLE_CARAVAN: u8 = 7;
/// Production items `<= -0x28` are wonders (improvement ids from 40).
const FIRST_WONDER: i32 = 0x28;
/// The orders byte of a Go To (`0x0c`).
const GOTO_ORDERS: u8 = 0x0c;
/// City flag byte `+0x07`, bit 2: the AI keeps its caravan out.
const CITY_NO_CARAVAN: u32 = 0x0200;
/// Unit type flag `0x02`: ignores zones of control.
const IGNORES_ZOC: u32 = 0x02;

/// What `0x54bf25` does when a caravan is about to enter a city.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Arrival {
    /// The unit moves on (the routine returns 0 without a menu).
    Pass,
    /// No menu: the routine's flag is set and it establishes the trade
    /// route at once (a computer civ, another active player or a foreign
    /// city).
    Route,
    /// The menu of the item ids offered, in order; "Keep moving" first. A
    /// cancelled box and "Keep moving" both move on.
    Menu(Vec<u8>),
}

/// What Help Wonder reports (`0x41b080` numbers 0 and 1 of the message).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WonderHelp {
    /// Shields the unit added.
    pub added: i32,
    /// Shields the wonder still needs after them (never below 0).
    pub remaining: i32,
}

impl WorldState {
    /// What `0x54bf25(unit, city)` does for the caravan `unit` entering
    /// `city`, with `active` the civ whose turn is on screen (`0x67a6e0`).
    /// [`Arrival::Pass`] for a unit that is not a caravan.
    pub fn caravan_arrival(&self, rules: &Rules, active: u8, unit: usize, city: usize) -> Arrival {
        let (Some(u), Some(c)) = (
            self.units.get(unit).filter(|u| u.id != 0),
            self.cities.get(city).filter(|c| c.city_id != 0),
        ) else {
            return Arrival::Pass;
        };
        if rules.unit_role(usize::from(u.type_id)) != Some(ROLE_CARAVAN) {
            return Arrival::Pass;
        }
        let civ = u.owner;
        let human = self.human_mask & (1 << civ) != 0;
        let own_city = c.owner as u8 == civ;
        let mut flag = true;
        // 0x54bfb9: a computer civ's caravan is not routed into its home city.
        if usize::from(u.home) == city && !human {
            flag = false;
        }
        if own_city {
            // 0x54c009: a computer civ keeps flagged cities out of reach.
            if !human && c.flags & CITY_NO_CARAVAN != 0 {
                flag = false;
            }
            // 0x54c04a: a Go To passes through unless this city is its goal.
            if u.orders == GOTO_ORDERS && u.goto != Some((c.x, c.y)) {
                flag = false;
            }
        }
        if human && active == civ && own_city && flag {
            let mut items = vec![KEEP_MOVING];
            if usize::from(u.home) != city {
                items.push(ESTABLISH_ROUTE);
            }
            if i32::from(c.building) <= -FIRST_WONDER {
                items.push(HELP_WONDER);
            }
            return Arrival::Menu(items);
        }
        if flag {
            Arrival::Route
        } else {
            Arrival::Pass
        }
    }

    /// The city whose trade route the step of `unit` onto `to` establishes
    /// at once, without a menu ([`Arrival::Route`]): the move routine
    /// `0x54c69b` asks `0x54bf25` for a land unit (`0x54ccc6`) whose step
    /// ends on a city, before its attack, capture and allied-rest branches,
    /// for every civ, with the mover as the civ on screen. Before it comes
    /// only the zone-of-control refusal of a step from land onto an empty
    /// tile (`0x54ccd3`: both ends in a zone, the type without flag `0x02`),
    /// asked here with the engine's own zone test.
    pub fn caravan_route_on_step(
        &self,
        rules: &Rules,
        unit: usize,
        to: (u16, u16),
    ) -> Option<usize> {
        let u = self.units.get(unit).filter(|u| u.id != 0)?;
        let t = usize::from(u.type_id);
        // The role is asked by `caravan_arrival`.
        if rules.unit_domain(t).unwrap_or(0) != 0 {
            return None;
        }
        let city = self.city_on_tile(to.0, to.1)?;
        let empty = !self.units.iter().any(|o| o.id != 0 && (o.x, o.y) == to);
        let from_land = self.map.terrain_at(u.x, u.y) != Some(crate::movement::OCEAN_TERRAIN);
        if empty
            && from_land
            && rules.unit_flags(t).unwrap_or(0) & IGNORES_ZOC == 0
            && self.is_zoc(rules, u.owner, u.x, u.y)
            && self.is_zoc(rules, u.owner, to.0, to.1)
        {
            return None;
        }
        (self.caravan_arrival(rules, u.owner, unit, city) == Arrival::Route).then_some(city)
    }

    /// The menu a human sees for the caravan `unit` about to step onto
    /// `to`: the native items, or `None` when no menu is shown or nothing
    /// but "Keep moving" would be on it.
    pub fn human_caravan_menu(
        &self,
        rules: &Rules,
        civ: u8,
        unit: usize,
        to: (u16, u16),
    ) -> Option<(usize, Vec<u8>)> {
        let city = self.city_on_tile(to.0, to.1)?;
        let Arrival::Menu(items) = self.caravan_arrival(rules, civ, unit, city) else {
            return None;
        };
        (items.len() > 1).then_some((city, items))
    }

    /// Help build WONDER (`0x54c3f6` onward): the caravan `unit` of `civ`
    /// gives its shields to `city`, which must be building a wonder and be
    /// on the unit's way (adjacent or the unit's own tile is the caller's
    /// business, as in the move routine).
    pub fn caravan_help_wonder(
        &mut self,
        rules: &Rules,
        civ: u8,
        unit: usize,
        city: usize,
    ) -> Result<WonderHelp, &'static str> {
        let u = self.live_unit(civ, unit)?;
        match self.caravan_arrival(rules, civ, unit, city) {
            Arrival::Menu(items) if items.contains(&HELP_WONDER) => {}
            _ => return Err("this caravan cannot help build a wonder there"),
        }
        let rows = rules.cosmic_row(4).unwrap_or(10) as i32;
        let added = rules.unit_cost(usize::from(u.type_id)).unwrap_or(0) as i32 * rows;
        let c = &mut self.cities[city];
        c.shield_box = (i32::from(c.shield_box as i16) + added) as i16 as u16;
        let wonder = usize::from(c.building.unsigned_abs());
        let needed = rules.improvement_cost(wonder).unwrap_or(0) as i32 * rows;
        let remaining = (needed - i32::from(c.shield_box as i16)).max(0);
        self.remove_land_unit(unit);
        Ok(WonderHelp { added, remaining })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rules(cost: i64, row: i64, costs: &[i64]) -> Rules {
        let improve: String = costs
            .iter()
            .enumerate()
            .map(|(i, c)| format!("Imp{i},{c},1,nil\n"))
            .collect();
        tot_kit::parse_rules(&format!(
            "@COSMIC\n3\n2\n2\n10\n{row}\n\n@UNITS\n\
             Caravan,nil,0,1,0,0,1,1,1,{cost},0,7,nil,000000000000000\n\n@IMPROVE\n{improve}\n"
        ))
    }

    /// The replay text of the order round-trips.
    #[test]
    fn help_wonder_order_text_round_trips() {
        let order = crate::player::Order::HelpWonder { unit: 5, city: 3 };
        assert_eq!(order.to_string(), "help-wonder 5 3");
        assert_eq!(crate::player::Order::parse("help-wonder 5 3"), Some(order));
        assert_eq!(crate::player::Order::parse("help-wonder 5"), None);
    }

    /// Every native Caravan arrival (`tools/caravan_check.py`, 1,500 contexts): the menu
    /// items, what each pick does and what Help Wonder adds and reports.
    #[test]
    fn native_caravan_arrival_vectors() {
        let base = crate::boot(&crate::tests_support::synthetic_save(), 1);
        let unit_template = base.units.iter().find(|u| u.id != 0).unwrap().clone();
        let city_template = base.cities[0].clone();
        let num = |s: &str| s.parse::<i64>().unwrap();
        let (mut passes, mut routes, mut menus, mut wonders, mut full) = (0, 0, 0, 0, 0);
        for line in include_str!("../../../docs/evidence/caravan-vectors.txt")
            .lines()
            .filter(|l| !l.starts_with('#'))
        {
            let f: Vec<&str> = line.split_whitespace().collect();
            let goto: Vec<u16> = f[1].split(',').map(|v| v.parse().unwrap()).collect();
            let city_xy: Vec<u16> = f[0].split(',').map(|v| v.parse().unwrap()).collect();
            let (civ, city_owner, cost) = (num(f[2]) as u8, num(f[3]) as u16, num(f[4]));
            let (home, orders, flag7, prod) = (num(f[5]), num(f[6]) as u8, num(f[7]), num(f[8]));
            let (stock, human, active) = (num(f[9]), num(f[10]) as u8, num(f[11]) as u8);
            let (battle, row, pick, imp_cost) = (num(f[13]), num(f[14]), num(f[15]), num(f[16]));
            let (ret, items, calls, numbers) = (num(f[18]), f[19], f[20], f[21]);
            let stock_after = num(f[22]);
            // The improvement cost table holds the one cost the case read.
            let mut costs = vec![2; 0x4b];
            costs[prod.unsigned_abs() as usize % 0x4b] = imp_cost;
            let rules = rules(cost, row, &costs);
            let mut w = base.clone();
            w.cities = (0..8)
                .map(|_| {
                    let mut c = city_template.clone();
                    c.city_id = 0;
                    c
                })
                .collect();
            let c = &mut w.cities[3];
            c.city_id = 903;
            (c.x, c.y, c.owner) = (city_xy[0], city_xy[1], city_owner);
            c.flags = (flag7 as u32) << 8;
            c.building = prod as i8;
            c.shield_box = stock as u16;
            let mut dead = unit_template.clone();
            dead.id = 0;
            w.units = vec![dead; 8];
            let u = &mut w.units[5];
            *u = unit_template.clone();
            (u.id, u.type_id, u.owner, u.orders) = (100, 0, civ, orders);
            u.home = home as u8;
            u.goto = Some((goto[0], goto[1]));
            w.human_mask = human;
            if battle != 0 {
                // The battle-in-progress word `0x6031b8` is not modelled.
                assert_eq!((ret, items), (0, "-"), "{line}");
                continue;
            }
            let arrival = w.caravan_arrival(&rules, active, 5, 3);
            let listed: Vec<u8> = if items == "-" {
                Vec::new()
            } else {
                items.split('+').map(|v| v.parse().unwrap()).collect()
            };
            if listed.is_empty() {
                if calls.starts_with("route") {
                    assert_eq!(arrival, Arrival::Route, "{line}");
                    routes += 1;
                } else {
                    assert_eq!(arrival, Arrival::Pass, "{line}");
                    passes += 1;
                }
                continue;
            }
            assert_eq!(arrival, Arrival::Menu(listed.clone()), "{line}");
            menus += 1;
            let helped = calls.contains("delete");
            assert_eq!(helped, pick == 2 && listed.contains(&HELP_WONDER), "{line}");
            if !helped {
                continue;
            }
            wonders += 1;
            let got = w.caravan_help_wonder(&rules, civ, 5, 3).unwrap();
            assert_eq!(
                numbers,
                format!("0={}+1={}", got.added, got.remaining),
                "{line}"
            );
            assert_eq!(
                i64::from(w.cities[3].shield_box as i16),
                stock_after,
                "{line}"
            );
            assert_eq!(w.units[5].id, 0, "{line}");
            assert_eq!(ret, 1, "{line}");
            if got.remaining == 0 {
                full += 1;
            }
            // Only a Help Wonder choice is legal on the same menu twice.
        }
        assert!(
            passes >= 100 && routes >= 100 && menus >= 100 && wonders >= 40 && full >= 5,
            "{passes} {routes} {menus} {wonders} {full}"
        );
    }
}
