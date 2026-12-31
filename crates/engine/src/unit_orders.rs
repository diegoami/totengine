//! Standing unit orders (#561): Fortify, Sleep, Clear orders, the per-civ
//! turn-start order pass and the order wakes that follow a move.
//!
//! Re-derived from unpatched `civ2.bak` and checked against native vectors
//! (`docs/evidence/unit-orders.json`, `tools/unit_orders_check.py`):
//!
//! * the human Fortify command `0x54895b`: refused at sea; an air unit needs
//!   a city or an airbase; otherwise orders become 1 (Fortifying) and the
//!   unit's whole movement is spent (`0x56cddc`);
//! * the human Sleep command `0x548a6e`: an air unit needs a city, or at sea
//!   a carrier in its stack (a missile may use a submarine instead); a
//!   coast-bound unit (flag `0x20`) needs land on its tile or a neighbour;
//!   otherwise orders become 3 (Sentry) through `0x5692f7`, without spending
//!   movement;
//! * the per-unit order dispatch `0x4a399a`, which the owner's unit loop runs
//!   at the start of each of its turns: Fortifying becomes Fortified (2);
//!   none, Fortified and Sentry are left alone;
//! * "Clear orders." (Unit Information choice 1, `0x4e5a95`, Labels.txt):
//!   orders become none (`0xff`);
//! * the human Disband command `0x547c1d`: refused for a human-owned unit
//!   whose `@UNITS_ADVANCED` flag `0x02` (non-disbandable) is set; on a city
//!   tile the city's shield box gains `cost * shield rows / 2` (truncated);
//!   then the unit is removed;
//! * the human Set Home City command `0x54884e`: on a city tile the unit's
//!   home becomes that city, except a Caravan-role unit (role 7) that already
//!   has a home (`CARAVANHOME`). Outside a city the original runs go-home
//!   `0x4a3a6f` ([`crate::go_home`]), which this module leaves to it.
//!
//! The wake after a move ports the order writes of the native observation
//! loops `0x41f8a7..0x4205a7` (sentry wake `0x41f63d`, goto wake `0x41f5e4`),
//! already verified against native vectors in `saved_knowledge::update`.
//! Settler jobs (orders 4..11) and goto (low nibble 12) are later issues
//! (#560, #562); this module leaves those bytes unchanged.

use tot_kit::Rules;

use crate::WorldState;

/// No standing order (`0xff`).
pub const NONE: u8 = 0xff;
/// Fortify was given this turn; becomes [`FORTIFIED`] at the owner's next turn.
pub const FORTIFYING: u8 = 1;
/// Fortified: the defence bonus applies (`combat`).
pub const FORTIFIED: u8 = 2;
/// Sleep (sentry): the unit sits until something wakes it.
pub const SENTRY: u8 = 3;

/// Rules unit flags the commands read (type record +4).
const FLAG_COAST: u32 = 0x20;
const FLAG_CARRIER: u32 = 0x80;
const FLAG_SUBMARINE: u32 = 0x08;
const FLAG_MISSILE: u32 = 0x1000;
const FLAG_EXTENDED_SIGHT: u32 = 0x01;
const FLAG_DETECTS_SUBMARINES: u32 = 0x4000;

/// The tile facts the commands test: terrain is ocean (`0x57012c`), the raw
/// improvement byte (tile +1) and the owner nibble (tile +5 `>> 4`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OrderTile {
    pub ocean: bool,
    pub improvements: u8,
    pub owner: u8,
}

impl OrderTile {
    /// `0x57042e`: the city bit without fortress/pollution, and an owner.
    pub fn city(self) -> bool {
        self.improvements & 0xc2 == 0x02 && self.owner != 0x0f
    }

    /// `0x5704a5`: the airbase bits (`0x42`), and an owner.
    pub fn airbase(self) -> bool {
        self.improvements & 0x42 == 0x42 && self.owner != 0x0f
    }
}

/// Whether the human Fortify command accepts a unit of `domain` on `tile`.
pub fn fortify_allowed(tile: OrderTile, domain: u8) -> bool {
    !tile.ocean && (domain != 1 || tile.city() || tile.airbase())
}

/// The stack facts the Sleep command counts (`0x56b64b` kinds 9 and 10).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct OrderStack {
    pub carrier: bool,
    pub submarine: bool,
}

/// Whether the human Sleep command accepts the unit. `land_near` is the
/// native neighbour list `0x5d1600/0x5d1610` (eight neighbours, then the
/// tile itself): true where the tile exists and is not ocean.
pub fn sentry_allowed(
    tile: OrderTile,
    domain: u8,
    flags: u32,
    stack: OrderStack,
    land_near: [bool; 9],
) -> bool {
    if domain == 1 {
        let at_sea_ok =
            tile.ocean && (stack.carrier || (flags & FLAG_MISSILE != 0 && stack.submarine));
        if !at_sea_ok && !tile.city() {
            return false;
        }
    }
    flags & FLAG_COAST == 0 || land_near.iter().any(|&land| land)
}

/// The owner's turn-start dispatch for one unit's orders (`0x4a399a`) for the
/// orders this module owns. Other orders are returned unchanged.
pub fn begin_turn_orders(orders: u8) -> u8 {
    if orders == FORTIFYING {
        FORTIFIED
    } else {
        orders
    }
}

/// Whether a unit with these orders waits for its owner's attention: no
/// standing order. Fortifying/Fortified/Sentry units are skipped by the
/// unit rotation, as the native loop reports "no activity" for them.
pub fn awaits_orders(orders: u8) -> bool {
    !matches!(orders, FORTIFYING | FORTIFIED | SENTRY)
        && !crate::terrain_work::is_job(orders)
        && !crate::goto::is_goto(orders)
}

/// The city box shields Disband adds on a city tile (`0x547dcb`): the unit
/// cost in rows times the shield-box rows (`0x5f5ebc`, @COSMIC row 4), halved
/// toward zero.
pub fn disband_refund(cost: u32, rows: u32) -> i32 {
    (cost as i32 * rows as i32) / 2
}

/// Whether the human Disband command accepts the unit (`0x547cb2`): the
/// non-disbandable flag binds human-owned units only.
pub fn disband_allowed(human_owned: bool, advanced_flags: u8) -> bool {
    !(human_owned && advanced_flags & 0x02 != 0)
}

/// Whether Set Home City may rehome the unit in a city (`0x5488bf`).
pub fn rehome_allowed(role: u8, home: u16) -> bool {
    !(role == 7 && home != crate::NO_HOME)
}

/// Native neighbour order `0x5d1600/0x5d1610`: eight neighbours, then the tile.
const NEIGHBOURS_AND_SELF: [(i32, i32); 9] = [
    (1, -1),
    (2, 0),
    (1, 1),
    (0, 2),
    (-1, 1),
    (-2, 0),
    (-1, -1),
    (0, -2),
    (0, 0),
];

/// The observation neighbourhood of `saved_knowledge::nearby`: eight
/// neighbours, then the outer ring (index 20 is the tile itself).
pub(crate) const NEARBY: [(i32, i32); 25] = [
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
];

#[derive(Clone, Copy)]
struct Sight {
    domain: u8,
    extended: bool,
    role: u8,
    submarine: bool,
    detects_submarines: bool,
}

impl Sight {
    fn of(rules: &Rules, type_id: u8) -> Sight {
        let id = usize::from(type_id);
        let flags = rules.unit_flags(id).unwrap_or(0);
        Sight {
            domain: rules.unit_domain(id).unwrap_or(0),
            extended: flags & FLAG_EXTENDED_SIGHT != 0,
            role: rules.unit_role(id).unwrap_or(0),
            submarine: flags & FLAG_SUBMARINE != 0,
            detects_submarines: flags & FLAG_DETECTS_SUBMARINES != 0,
        }
    }

    fn reaches(self, ocean: bool) -> bool {
        self.extended && (self.domain == 1 || ocean == (self.domain == 2))
    }
}

impl WorldState {
    fn order_tile(&self, x: u16, y: u16) -> Option<OrderTile> {
        let i = self.map.stored_index(x, y)?;
        Some(OrderTile {
            ocean: self.map.terrain[i] & 0x0f == crate::movement::OCEAN_TERRAIN,
            improvements: self.map.improvements[i],
            owner: self.map.owner[i],
        })
    }

    pub(crate) fn live_unit(&self, civ: u8, unit: usize) -> Result<&crate::Unit, &'static str> {
        self.units
            .get(unit)
            .filter(|u| u.id != 0 && u.owner == civ)
            .ok_or("not your unit")
    }

    /// Why the unit cannot fortify where it is.
    pub(crate) fn fortify_problem(
        &self,
        rules: &Rules,
        civ: u8,
        unit: usize,
    ) -> Result<(), &'static str> {
        let u = self.live_unit(civ, unit)?;
        let tile = self.order_tile(u.x, u.y).ok_or("unit is off the map")?;
        let domain = rules.unit_domain(usize::from(u.type_id)).unwrap_or(0);
        match fortify_allowed(tile, domain) {
            true => Ok(()),
            false => Err("cannot fortify here"),
        }
    }

    /// The human Fortify command (`0x54895b`).
    pub fn fortify_unit(
        &mut self,
        rules: &Rules,
        civ: u8,
        unit: usize,
    ) -> Result<(), &'static str> {
        self.fortify_problem(rules, civ, unit)?;
        let u = &mut self.units[unit];
        u.orders = FORTIFYING;
        u.moves_left = 0;
        Ok(())
    }

    /// Why the unit cannot sleep where it is.
    pub(crate) fn sentry_problem(
        &self,
        rules: &Rules,
        civ: u8,
        unit: usize,
    ) -> Result<(), &'static str> {
        let u = self.live_unit(civ, unit)?;
        let (x, y) = (u.x, u.y);
        let tile = self.order_tile(x, y).ok_or("unit is off the map")?;
        let id = usize::from(u.type_id);
        let domain = rules.unit_domain(id).unwrap_or(0);
        let flags = rules.unit_flags(id).unwrap_or(0);
        let mut stack = OrderStack::default();
        for other in self
            .units
            .iter()
            .filter(|o| o.id != 0 && o.x == x && o.y == y && o.owner == civ)
        {
            let f = rules.unit_flags(usize::from(other.type_id)).unwrap_or(0);
            stack.carrier |= f & FLAG_CARRIER != 0;
            stack.submarine |= f & FLAG_SUBMARINE != 0;
        }
        // The native loop wraps x through 0x566ae2 (#565).
        let land_near = NEIGHBOURS_AND_SELF.map(|(dx, dy)| {
            self.offset_tile(x, y, dx, dy)
                .and_then(|(nx, ny)| self.order_tile(nx, ny))
                .is_some_and(|t| !t.ocean)
        });
        match sentry_allowed(tile, domain, flags, stack, land_near) {
            true => Ok(()),
            false => Err("cannot sleep here"),
        }
    }

    /// The human Sleep command (`0x548a6e`).
    pub fn sentry_unit(&mut self, rules: &Rules, civ: u8, unit: usize) -> Result<(), &'static str> {
        self.sentry_problem(rules, civ, unit)?;
        // 0x5692f7: word +0x14 (here the carrier) is reset unless asleep.
        if self.units[unit].orders != SENTRY {
            self.units[unit].carrier = None;
        }
        self.units[unit].orders = SENTRY;
        Ok(())
    }

    /// The live city on the unit's tile (`0x42fe9b`): a city tile with an
    /// owner and a city record at those coordinates.
    pub(crate) fn city_on_tile(&self, x: u16, y: u16) -> Option<usize> {
        self.order_tile(x, y).filter(|t| t.city())?;
        self.city_at(x, y)
    }

    /// The human Disband command (`0x547c1d`, after its "Yes"). Returns the
    /// shields added to a city on the tile. What goes down with a ship: [`WorldState::lost_with`].
    pub fn disband_unit(
        &mut self,
        rules: &Rules,
        civ: u8,
        unit: usize,
    ) -> Result<i32, &'static str> {
        let u = self.live_unit(civ, unit)?;
        let (x, y, id) = (u.x, u.y, usize::from(u.type_id));
        if !disband_allowed(
            self.human_mask & (1 << civ) != 0,
            rules.unit_advanced_flags(id),
        ) {
            return Err("this unit cannot be disbanded");
        }
        let mut refund = 0;
        if let Some(city) = self.city_on_tile(x, y) {
            refund = disband_refund(
                rules.unit_cost(id).unwrap_or(0),
                rules.cosmic_row(4).unwrap_or(10),
            );
            let c = &mut self.cities[city];
            c.shield_box = (i32::from(c.shield_box as i16) + refund) as i16 as u16;
        }
        let lost = self.lost_with(rules, unit);
        self.kill_units(&lost);
        self.remove_land_unit(unit);
        Ok(refund)
    }

    /// The human Set Home City command in a city (`0x54884e`).
    pub fn rehome_unit(
        &mut self,
        rules: &Rules,
        civ: u8,
        unit: usize,
    ) -> Result<usize, &'static str> {
        let u = self.live_unit(civ, unit)?;
        let (x, y, home) = (u.x, u.y, u.home);
        let role = rules.unit_role(usize::from(u.type_id)).unwrap_or(0);
        let city = self.city_on_tile(x, y).ok_or("not in a city")?;
        if !rehome_allowed(role, home) {
            return Err("a caravan keeps its home city");
        }
        self.units[unit].home = city as u16;
        Ok(city)
    }

    /// "Clear orders." (Unit Information choice 1, `0x4e5a95`).
    pub fn clear_unit_orders(&mut self, civ: u8, unit: usize) -> Result<(), &'static str> {
        self.live_unit(civ, unit)?;
        self.units[unit].orders = NONE;
        Ok(())
    }

    /// Run the owner's turn-start order pass once per round (`0x4a399a` for
    /// every unit of `civ`). Schedulers call it before the civ acts; the
    /// first order of a civ's turn runs it too, so order-log replay repeats
    /// it at the same point. Returns whether it ran now.
    pub fn begin_civ_turn(&mut self, rules: &Rules, civ: u8) -> bool {
        if civ >= 8 || self.turn_begun & (1 << civ) != 0 {
            return false;
        }
        self.turn_begun |= 1 << civ;
        self.marks_wear_off(civ);
        // `0x5292d6` for a person among civs that talk: the Senate's die, marks a turn old.
        if self.native_ai.is_some() && self.is_human(civ) {
            self.relations_step(rules, civ);
        }
        self.begin_automation(rules, civ, false);
        // One pass in slot order, as the owner's unit loop reaches each unit:
        // Fortifying advances, terrain jobs (orders 4..10) do a turn of work
        // (0x4a2560, `terrain_work`).
        self.run_order_pass(rules, civ, 0);
        true
    }

    /// The pass from slot `first`; it stops where a person is asked "Continue moving unit?"
    /// and goes on after the answer (`goto`).
    pub(crate) fn run_order_pass(&mut self, rules: &Rules, civ: u8, first: usize) {
        if !self.sent.is_empty() {
            let units = &self.units;
            self.sent.retain(|&(slot, id)| {
                let unit = units.get(slot);
                unit.is_some_and(|u| u.id == id && crate::goto::is_goto(u.orders))
            });
        }
        for i in first..self.units.len() {
            let u = &self.units[i];
            if u.id == 0 || u.owner != civ {
                continue;
            }
            let orders = u.orders;
            if self.runs_natively(rules, i) {
                // The original's dispatcher carries them out in the unit's visit ([`crate::native_ai`]).
                continue;
            }
            if self.works_by_itself(i) {
                self.let_unit_work(rules, civ, i, true, None);
                if self.hold_order_pass(i + 1) {
                    return;
                }
            } else if crate::terrain_work::is_job(orders) {
                self.work_terrain_job(rules, i, orders);
            } else if crate::goto::is_goto(orders) {
                // Go To steps for human-owned units (`goto`, engine scope).
                if self.human_mask & (1 << civ) != 0 {
                    self.advance_goto(rules, i);
                    if self.hold_order_pass(i + 1) {
                        return;
                    }
                } else if self.sent.iter().any(|s| s.0 == i) {
                    // Only whom an event has sent, which takes the correction SENT_UNITS. Other Go To orders of a
                    // computer's units, as from the scenario's file, stay as they were.
                    self.march(rules, i);
                }
            } else {
                self.units[i].orders = begin_turn_orders(orders);
            }
        }
    }

    /// A computer's unit that an event has sent somewhere (MOVEUNIT) and that no AI of the original's runs: it goes on
    /// (engine policy). A defender in a city, and the last unit of one, stay, as the original's AI leaves them;
    /// they are the player's again.
    fn march(&mut self, rules: &Rules, unit: usize) {
        let u = &self.units[unit];
        let (at, civ) = ((u.x, u.y), u.owner);
        let at_home = (self.cities.iter())
            .any(|c| c.city_id != 0 && (c.x, c.y) == at && (c.owner & 0x0f) as u8 == civ);
        let alone = || {
            let mut here = self.units.iter().filter(|o| o.id != 0 && (o.x, o.y) == at);
            here.nth(1).is_none()
        };
        if at_home && (rules.unit_role(usize::from(u.type_id)) == Some(1) || alone()) {
            self.units[unit].orders = NONE;
        } else {
            self.advance_goto(rules, unit);
        }
    }

    /// Whether `civ`'s turn already began this round.
    pub(crate) fn turn_has_begun(&self, civ: u8) -> bool {
        civ < 8 && self.turn_begun & (1 << civ) != 0
    }

    /// Record that `civ`'s turn already began this round (a resumed save):
    /// its turn-start order pass must not run again.
    pub(crate) fn mark_turn_begun(&mut self, civ: u8) {
        if civ < 8 {
            self.turn_begun |= 1 << civ;
        }
    }

    /// The order writes of native unit observation after `scout` arrives
    /// on its tile: other civs' sentries and goto units near it wake, and so
    /// may the scout's own goto. Ported from `saved_knowledge::update`
    /// (`0x41f8a7..0x4205a7`); no visibility or contact effect is applied
    /// here.
    pub fn wake_orders_after_move(&mut self, rules: &Rules, scout: usize) {
        let Some(s) = self.units.get(scout).filter(|u| u.id != 0) else {
            return;
        };
        let (owner, sx, sy) = (s.owner, s.x, s.y);
        let sight = Sight::of(rules, s.type_id);
        let Some(origin) = self.order_tile(sx, sy) else {
            return;
        };
        let origin_ocean = origin.ocean;
        let own_human = self.human_mask & (1 << owner) != 0;
        let mut wakes: Vec<usize> = Vec::new();
        let mut wake_scout_goto = false;
        for (k, (dx, dy)) in NEARBY.iter().enumerate() {
            if k == 20 {
                continue;
            }
            // `saved_knowledge::nearby` wraps x once, as 0x566ae2 does.
            let Some((nx, ny)) = self.offset_tile(sx, sy, *dx, *dy) else {
                continue;
            };
            let Some(tile) = self.order_tile(nx, ny) else {
                continue;
            };
            let ocean = tile.ocean;
            let stack: Vec<usize> = self
                .units
                .iter()
                .enumerate()
                .filter(|(_, u)| u.id != 0 && u.x == nx && u.y == ny)
                .map(|(i, _)| i)
                .collect();
            let Some(&head) = stack.iter().min_by_key(|&&i| self.units[i].stack_pos) else {
                continue;
            };
            let other = self.units[head].owner;
            if other == owner {
                continue;
            }
            let neighbor = Sight::of(rules, self.units[head].type_id);
            let sentries = |w: &WorldState, out: &mut Vec<usize>| {
                for &i in &stack {
                    let u = &w.units[i];
                    let domain = rules.unit_domain(usize::from(u.type_id)).unwrap_or(0);
                    if u.orders == SENTRY && (domain != 0 || !ocean) {
                        out.push(i);
                    }
                }
            };
            let goto = |w: &WorldState, i: usize, role: u8, out: &mut Vec<usize>| {
                if w.units[i].orders & 15 == 12 && role != 7 {
                    out.push(i);
                }
            };
            if k < 8 {
                if sight.submarine && !ocean {
                    continue;
                }
                if !sight.submarine || neighbor.detects_submarines {
                    if self.diplomacy[usize::from(other)][usize::from(owner)] & 8 == 0 {
                        sentries(self, &mut wakes);
                    }
                    let other_human = self.human_mask & (1 << other) != 0;
                    let wake_other = if other_human {
                        ocean == origin_ocean
                    } else {
                        ocean || !origin_ocean
                    };
                    if wake_other {
                        goto(self, head, neighbor.role, &mut wakes);
                    }
                }
                if !neighbor.submarine || stack.len() > 1 || sight.detects_submarines {
                    let wake_scout = if own_human {
                        ocean == origin_ocean || sight.domain == 1
                    } else {
                        origin_ocean || !ocean || sight.domain == 1
                    };
                    wake_scout_goto |= wake_scout;
                }
            } else if !sight.submarine && neighbor.reaches(origin_ocean) {
                goto(self, head, neighbor.role, &mut wakes);
                sentries(self, &mut wakes);
            }
        }
        for i in wakes {
            self.units[i].orders = NONE;
        }
        if wake_scout_goto && self.units[scout].orders & 15 == 12 && sight.role != 7 {
            self.units[scout].orders = NONE;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Vector {
        command: String,
        land: [bool; 9],
        tile: OrderTile,
        domain: u8,
        flags: u32,
        moves: u32,
        spent: u32,
        orders: u8,
        goto: i64,
        after: u8,
        spent_after: u32,
        goto_after: i64,
        refused_or_result: u32,
    }

    fn vectors() -> Vec<Vector> {
        include_str!("../../../docs/evidence/unit-orders-vectors.txt")
            .lines()
            .filter(|l| !l.starts_with('#') && !l.is_empty())
            .filter(|l| !l.starts_with("disband ") && !l.starts_with("home "))
            .map(|line| {
                let f: Vec<&str> = line.split_whitespace().collect();
                let n = |i: usize| f[i].parse::<i64>().unwrap();
                let mut land: [bool; 9] = std::array::from_fn(|i| f[1].as_bytes()[i] == b'1');
                // The probe writes the unit's own terrain last: the ninth
                // native neighbour entry is the tile itself.
                land[8] = n(2) == 0;
                Vector {
                    command: f[0].into(),
                    land,
                    tile: OrderTile {
                        ocean: n(2) != 0,
                        improvements: n(4) as u8,
                        owner: n(5) as u8,
                    },
                    domain: n(6) as u8,
                    flags: n(7) as u32,
                    moves: n(8) as u32,
                    spent: n(9) as u32,
                    orders: n(11) as u8,
                    goto: n(12),
                    after: n(13) as u8,
                    spent_after: n(14) as u32,
                    goto_after: n(16),
                    refused_or_result: n(17) as u32,
                }
            })
            .collect()
    }

    #[test]
    fn fortify_matches_native_command() {
        let mut checked = 0;
        for v in vectors().iter().filter(|v| v.command == "fortify") {
            let allowed = fortify_allowed(v.tile, v.domain);
            assert_eq!(allowed, v.refused_or_result == 0, "refusal differs");
            if allowed {
                assert_eq!(v.after, FORTIFYING);
                // 0x56cddc writes the full allowance as spent: nothing left.
                assert_eq!(v.spent_after, 3 * v.moves);
            } else {
                assert_eq!((v.after, v.spent_after), (v.orders, v.spent));
            }
            checked += 1;
        }
        assert!(checked >= 500, "{checked}");
    }

    #[test]
    fn sentry_matches_native_command() {
        let mut checked = 0;
        for v in vectors().iter().filter(|v| v.command == "sentry") {
            // Every vector is a single-unit stack: the unit counts itself.
            let stack = OrderStack {
                carrier: v.flags & FLAG_CARRIER != 0,
                submarine: v.flags & FLAG_SUBMARINE != 0,
            };
            let allowed = sentry_allowed(v.tile, v.domain, v.flags, stack, v.land);
            assert_eq!(allowed, v.refused_or_result == 0, "refusal differs");
            let want = if allowed { SENTRY } else { v.orders };
            assert_eq!(v.after, want);
            assert_eq!(v.spent_after, v.spent, "Sleep never spends movement");
            // 0x5692f7 also clears the goto target unless already asleep.
            let goto = if allowed && v.orders != SENTRY {
                -1
            } else {
                v.goto
            };
            assert_eq!(v.goto_after, goto);
            checked += 1;
        }
        assert!(checked >= 500, "{checked}");
    }

    #[test]
    fn turn_start_dispatch_matches_native_loop() {
        let mut seen = [false; 4];
        for v in vectors().iter().filter(|v| v.command == "dispatch") {
            assert_eq!(begin_turn_orders(v.orders), v.after);
            assert_eq!(v.spent_after, v.spent);
            // 0x4a399a reports activity (1) only for the order it advanced.
            assert_eq!(v.refused_or_result, u32::from(v.orders == FORTIFYING));
            seen[match v.orders {
                NONE => 0,
                FORTIFYING => 1,
                FORTIFIED => 2,
                _ => 3,
            }] = true;
        }
        assert_eq!(seen, [true; 4]);
    }

    /// The runtime wake must make exactly the order writes of the verified
    /// SaveFile observation kernel (`saved_knowledge::unit_observation_after`,
    /// 2,200+ native vectors), for every live scout of the installed
    /// Original saves, with sentry and goto orders seeded on other units.
    #[test]
    fn installed_wake_matches_native_observation_kernel() {
        let Some(home) = std::env::var_os("CIVTOT_HOME") else {
            return;
        };
        let folder = std::path::Path::new(&home).join("Original");
        let rules = tot_kit::parse_rules(&tot_kit::latin1(
            &std::fs::read(folder.join("Rules.txt")).unwrap(),
        ));
        let (mut compared, mut woken) = (0, 0);
        for name in ["Ph_Auto.SAV", "Ph_Auto2.SAV", "Ca_Auto2.SAV"] {
            let mut save = tot_kit::parse_sav(&std::fs::read(folder.join(name)).unwrap()).unwrap();
            for (i, u) in save.units.iter_mut().enumerate() {
                if u.id() != 0 {
                    u.raw[17] = match i % 4 {
                        0 => SENTRY,
                        1 => 0x0c,
                        _ => u.raw[17],
                    };
                }
            }
            let world = crate::boot(&save, 1);
            for scout in 0..save.units.len() {
                let Ok(native) =
                    crate::saved_knowledge::unit_observation_after(&save, &rules, scout, false)
                else {
                    continue;
                };
                let mut ported = world.clone();
                ported.wake_orders_after_move(&rules, scout);
                for (slot, unit) in native.units.iter().enumerate() {
                    assert_eq!(
                        ported.units[slot].orders,
                        unit.orders(),
                        "{name}: scout {scout}, unit {slot}"
                    );
                    woken += usize::from(unit.orders() != save.units[slot].orders());
                }
                compared += 1;
            }
        }
        assert!(compared >= 50, "only {compared} scouts compared");
        assert!(woken > 0, "no wake was exercised");
        // Dense wake coverage comes from the native vectors in
        // tests/import_visibility.rs; this pins real-save stacks and owners.
    }

    #[test]
    fn disband_and_home_city_match_native_commands() {
        let (mut disbands, mut homes) = (0, 0);
        for line in include_str!("../../../docs/evidence/unit-orders-vectors.txt")
            .lines()
            .filter(|l| l.starts_with("disband ") || l.starts_with("home "))
        {
            let f: Vec<&str> = line.split_whitespace().collect();
            let n = |i: usize| f[i].parse::<i64>().unwrap();
            let (in_city, cost, rows, shields, role, home, nondisbandable) = (
                n(1) != 0,
                n(2),
                n(3),
                n(4),
                n(5) as u8,
                crate::home_of_byte(n(6) as u8),
                n(7) != 0,
            );
            let (removed, shields_after, home_after, go_home, keys) = (
                n(8) != 0,
                n(9),
                crate::home_of_byte(n(10) as u8),
                n(11) != 0,
                f[12],
            );
            if f[0] == "disband" {
                // Every vector is a human-owned unit.
                let allowed = disband_allowed(true, if nondisbandable { 2 } else { 0 });
                assert_eq!(allowed, removed, "{line}");
                assert_eq!(keys, if allowed { "DISBAND" } else { "NONDISBANDABLE" });
                let refund = if allowed && in_city {
                    disband_refund(cost as u32, rows as u32)
                } else {
                    0
                };
                if in_city {
                    assert_eq!(shields_after, shields + i64::from(refund), "{line}");
                }
                disbands += 1;
            } else {
                assert_eq!(go_home, !in_city, "{line}");
                let allowed = in_city && rehome_allowed(role, home);
                let want = if allowed { 2 } else { home };
                assert_eq!(home_after, want, "{line}");
                assert_eq!(
                    keys == "CARAVANHOME",
                    in_city && !rehome_allowed(role, home)
                );
                homes += 1;
            }
        }
        assert!(disbands >= 250 && homes >= 250, "{disbands} {homes}");
    }

    /// World-level Disband/Set Home City on the shared synthetic save, with
    /// city 2 placed on unit 0's tile and city 4 on unit 1's.
    #[test]
    fn disband_and_rehome_apply_to_the_world() {
        let rules = tot_kit::parse_rules(
            "@COSMIC\n3\n2\n2\n10\n8\n\n@UNITS\n\
             Settlers,nil,0,1,0,0,1,1,1,3,0,5,nil,000000000000000\n\
             Caravan,nil,0,1,0,0,1,1,1,5,0,7,nil,000000000000000\n\n\
             @UNITS_ADVANCED\n\
             11111111, 00000000, 0, 0,0,0, 00000000\n\
             11111111, 00000000, 0, 0,0,0, 00000010\n",
        );
        let mut w = crate::boot(&crate::tests_support::synthetic_save(), 1);
        for (unit, city, (x, y)) in [(0usize, 2usize, (1u16, 1u16)), (1, 4, (3, 1))] {
            (w.cities[city].x, w.cities[city].y) = (x, y);
            (w.units[unit].x, w.units[unit].y) = (x, y);
            w.cities[city].city_id = 900 + city as u32;
            let i = w.map.stored_index(x, y).unwrap();
            w.map.improvements[i] |= 0x02;
            w.map.owner[i] = 1;
            w.units[unit].owner = 1;
        }
        // The Caravan keeps its saved home; without one it may rehome.
        w.units[1].home = 0;
        assert_eq!(
            w.rehome_unit(&rules, 1, 1),
            Err("a caravan keeps its home city")
        );
        w.units[1].home = crate::NO_HOME;
        assert_eq!(w.rehome_unit(&rules, 1, 1), Ok(4));
        assert_eq!(w.units[1].home, 4);
        // Non-disbandable binds human owners only.
        w.human_mask = 1 << 1;
        assert_eq!(
            w.disband_unit(&rules, 1, 1),
            Err("this unit cannot be disbanded")
        );
        w.human_mask = 0;
        let before = w.cities[4].shield_box;
        assert_eq!(w.disband_unit(&rules, 1, 1), Ok(5 * 8 / 2));
        assert_eq!(w.cities[4].shield_box, before + 20);
        assert_eq!(w.units[1].id, 0);
        // Settlers on city 2's tile: refund 3 * 8 / 2 = 12, then it is gone.
        let before = w.cities[2].shield_box;
        assert_eq!(w.disband_unit(&rules, 1, 0), Ok(12));
        assert_eq!(w.cities[2].shield_box, before + 12);
        assert_eq!(w.units[0].id, 0);
        // Outside a city H is the original's goto home (#562): refused here.
        let mut w = crate::boot(&crate::tests_support::synthetic_save(), 1);
        (w.units[0].owner, w.units[0].x, w.units[0].y) = (1, 2, 2);
        assert_eq!(w.rehome_unit(&rules, 1, 0), Err("not in a city"));
        assert_eq!(w.disband_unit(&rules, 1, 0), Ok(0));
    }

    #[test]
    fn rotation_skips_standing_orders() {
        assert!(awaits_orders(NONE));
        assert!(!awaits_orders(FORTIFYING));
        assert!(!awaits_orders(FORTIFIED));
        assert!(!awaits_orders(SENTRY));
    }
}
