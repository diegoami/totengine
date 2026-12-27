//! Sea transport (#563): boarding, carrying, landfall and Unload, re-derived
//! from unpatched `civ2.bak` and checked against native vectors
//! (`docs/evidence/sea-transport.json`, `tools/sea_transport_check.py`).
//!
//! The original move `0x54c69b(unit, direction, 3)` was executed on 800
//! contexts of one human civilization's units (no foreign units, so no
//! combat). Its rules, as this module implements them:
//!
//! * **Stacks.** A unit entering a tile goes to the head of the tile's stack
//!   (`0x569856` through `0x569113`); a ship moves with its cargo as one
//!   group, ship first. When a ship leaves, the units it leaves behind are
//!   re-ordered ships first, otherwise keeping their order.
//! * **Room.** A land unit may step onto an ocean tile only when the own
//!   ships there hold more than the land units already there (holds summed,
//!   `0x56b64b` mode 6).
//! * **Boarding.** The unit spends all its movement and joins the first ship
//!   in the stack with a hold (its carrier), which is woken. The carrier then
//!   gathers cargo where it lies, as a moving ship does: the gathered units
//!   are sentried with record word `+0x14` naming the carrier.
//! * **Cargo selection.** A ship takes land units in stack order, up to its
//!   hold: first the sentried units that name it, then every other eligible
//!   one. Sentried units that name another unit are never taken; at sea any
//!   other land unit is eligible, in port only sentried ones are.
//! * **Carrying.** Cargo moves with the ship without spending movement and
//!   is sentried and named; a ship always pays one movement point. A ship
//!   with a hold entering its own city wakes every sentried unit there.
//! * **Landfall.** A ship steered onto land without a city and without
//!   foreign units (the move attacks those, or meets a city first) offers
//!   to land the first land unit in its stack that is not sentried for
//!   another ship and has a full move left (`LANDFALL`); with none,
//!   `NOLANDFALL` when some unit only lacked the move. That unit's orders
//!   are cleared and it makes an ordinary land move.
//! * **Unload** (`0x549b3d`) wakes every sentried land unit in the stack and
//!   makes the last of them that can still move the active unit.
//!
//! Unloading onto land is an ordinary land move. Record attribute bits
//! (`0x40`, `0x1000`, `0x4000`) are recorded by the probe, not modelled.
//! The computer's additional cargo selection rules are checked separately
//! in `docs/evidence/ai-ship-cargo.json` for `original-units-1` ships.

use tot_kit::Rules;

use crate::unit_orders::{FORTIFIED, FORTIFYING, NONE, SENTRY};
use crate::WorldState;

/// What a ship steered onto land without a city offers (`0x54c69b`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Landfall {
    /// No land unit could land: nothing is said.
    Nobody,
    /// A land unit could land but has no full move left (`NOLANDFALL`).
    NoMovesLeft,
    /// This unit can make landfall (`LANDFALL`).
    Unit(usize),
}

impl WorldState {
    fn domain_of(&self, rules: &Rules, unit: usize) -> u8 {
        rules
            .unit_domain(usize::from(self.units[unit].type_id))
            .unwrap_or(0)
    }

    fn hold_of(&self, rules: &Rules, unit: usize) -> usize {
        rules
            .unit_hold(usize::from(self.units[unit].type_id))
            .unwrap_or(0) as usize
    }

    /// The live units on a tile, head of the stack first.
    pub fn tile_stack(&self, x: u16, y: u16) -> Vec<usize> {
        let mut stack: Vec<usize> = (0..self.units.len())
            .filter(|&i| self.units[i].id != 0 && (self.units[i].x, self.units[i].y) == (x, y))
            .collect();
        stack.sort_by_key(|&i| (self.units[i].stack_pos, i));
        stack
    }

    pub(crate) fn number_stack(&mut self, stack: &[usize]) {
        for (pos, &i) in stack.iter().enumerate() {
            self.units[i].stack_pos = pos as u16;
        }
    }

    /// Move `group` to the head of the stack at `to`, in order, closing the
    /// gaps it leaves.
    pub(crate) fn place_at_head(&mut self, group: &[usize], to: (u16, u16)) {
        let mut origins: Vec<(u16, u16)> = group
            .iter()
            .map(|&i| (self.units[i].x, self.units[i].y))
            .filter(|&at| at != to)
            .collect();
        origins.dedup();
        let rest: Vec<usize> = self
            .tile_stack(to.0, to.1)
            .into_iter()
            .filter(|i| !group.contains(i))
            .collect();
        for &i in group {
            (self.units[i].x, self.units[i].y) = to;
        }
        for (x, y) in origins {
            let left = self.tile_stack(x, y);
            self.number_stack(&left);
        }
        let stack: Vec<usize> = group.iter().copied().chain(rest).collect();
        self.number_stack(&stack);
    }

    /// Room for more land units on an ocean tile: the own ships' holds less
    /// the land units there (`0x56b64b` mode 6).
    pub fn cargo_room(&self, rules: &Rules, owner: u8, x: u16, y: u16) -> i64 {
        self.tile_stack(x, y)
            .into_iter()
            .filter(|&i| self.units[i].owner == owner)
            .map(|i| match self.domain_of(rules, i) {
                2 => self.hold_of(rules, i) as i64,
                0 => -1,
                _ => 0,
            })
            .sum()
    }

    /// The land units `ship` takes from the stack at its tile, in order.
    pub(crate) fn select_cargo(&self, rules: &Rules, ship: usize, from_land: bool) -> Vec<usize> {
        let (x, y) = (self.units[ship].x, self.units[ship].y);
        let stack = self.tile_stack(x, y);
        let land = || {
            stack
                .iter()
                .copied()
                .filter(|&i| self.domain_of(rules, i) == 0)
        };
        let named =
            |i: usize| self.units[i].orders == SENTRY && self.units[i].carrier == Some(ship as u16);
        let region = self
            .map
            .stored_index(x, y)
            .and_then(|i| self.map.landmass.get(i))
            .copied()
            .unwrap_or(0);
        // The second pass of 0x56b9a4 distinguishes passenger ownership. Apply it
        // when the ship is dispatched by the original's experimental policy.
        let native = self
            .native_ai
            .as_ref()
            .filter(|_| self.runs_natively(rules, ship));
        let rest = land().filter(|&i| {
            let u = &self.units[i];
            if named(i) {
                return false;
            }
            if let Some(ai) = native.filter(|_| self.human_mask & (1 << u.owner) == 0) {
                !from_land
                    || (!matches!(u.orders, FORTIFYING | FORTIFIED)
                        && (ai.tables[usize::from(u.owner)].policy[usize::from(region)] != 1
                            || rules.unit_role(usize::from(u.type_id)).unwrap_or(0) >= 5))
            } else if u.orders == SENTRY {
                u.carrier.is_none()
            } else {
                !from_land
            }
        });
        land()
            .filter(|&i| named(i))
            .chain(rest)
            .take(self.hold_of(rules, ship))
            .collect()
    }

    fn name_cargo(&mut self, cargo: &[usize], ship: usize) {
        for &i in cargo {
            let u = &mut self.units[i];
            u.orders = SENTRY;
            u.carrier = Some(ship as u16);
            u.goto = None;
        }
    }

    /// A land unit steps onto an ocean tile with room (checked by the
    /// caller): it joins the carrier and spends its movement.
    pub(crate) fn board(&mut self, rules: &Rules, unit: usize, to: (u16, u16)) {
        self.place_at_head(&[unit], to);
        let owner = self.units[unit].owner;
        let Some(carrier) = self.tile_stack(to.0, to.1).into_iter().find(|&i| {
            self.units[i].owner == owner
                && self.domain_of(rules, i) == 2
                && self.hold_of(rules, i) > 0
        }) else {
            return;
        };
        self.name_cargo(&[unit], carrier);
        self.units[unit].moves_left = 0;
        let cargo = self.select_cargo(rules, carrier, false);
        self.name_cargo(&cargo, carrier);
        self.units[carrier].orders = NONE;
    }

    /// A ship steps to `to` (ocean, or its own city) taking its cargo.
    /// Answers with all that moved.
    pub(crate) fn sail(&mut self, rules: &Rules, ship: usize, to: (u16, u16)) -> Vec<usize> {
        let from = (self.units[ship].x, self.units[ship].y);
        let from_land = self
            .map
            .terrain_at(from.0, from.1)
            .is_some_and(|t| t != crate::movement::OCEAN_TERRAIN);
        let cargo = self.select_cargo(rules, ship, from_land);
        if self.runs_natively(rules, ship) {
            let at_sea = !from_land
                || self.map.terrain_at(to.0, to.1) == Some(crate::movement::OCEAN_TERRAIN);
            if let Some(ai) = &mut self.native_ai {
                ai.tally.ship_steps += 1;
                if at_sea && !cargo.is_empty() {
                    ai.tally.loaded_water_steps += 1;
                    ai.tally.passenger_water_steps += cargo.len() as u64;
                }
            }
        }
        // A Carrier's air units, a Submarine's missiles (#564).
        let aircraft = self.air_cargo(rules, ship);
        for &i in &aircraft {
            // Sentried aircraft stay sentried; any other order is cleared.
            if self.units[i].orders != SENTRY {
                self.units[i].orders = NONE;
            }
        }
        let group: Vec<usize> = std::iter::once(ship)
            .chain(cargo.iter().copied())
            .chain(aircraft)
            .collect();
        self.place_at_head(&group, to);
        self.name_cargo(&cargo, ship);
        // The units left behind: ships first.
        self.ships_first(rules, from);
        let owner = self.units[ship].owner;
        let city = self
            .city_at(to.0, to.1)
            .is_some_and(|c| self.cities[c].owner == u16::from(owner));
        if city && self.hold_of(rules, ship) > 0 && self.human_mask & (1 << owner) != 0 {
            for i in self.tile_stack(to.0, to.1) {
                if self.units[i].orders == SENTRY {
                    self.units[i].orders = NONE;
                }
            }
        }
        group
    }

    /// Re-order a tile's stack ships first, otherwise keeping its order, as
    /// the original does where a ship leaves or dies.
    pub(crate) fn ships_first(&mut self, rules: &Rules, (x, y): (u16, u16)) {
        let (ships, others): (Vec<usize>, Vec<usize>) = self
            .tile_stack(x, y)
            .into_iter()
            .partition(|&i| self.domain_of(rules, i) == 2);
        let order: Vec<usize> = ships.into_iter().chain(others).collect();
        self.number_stack(&order);
    }

    /// What steering `ship` onto land without a city at its neighbour
    /// would offer.
    pub fn landfall(&self, rules: &Rules, ship: usize) -> Landfall {
        let (x, y) = (self.units[ship].x, self.units[ship].y);
        let mut lacking = false;
        for i in self.tile_stack(x, y) {
            if self.domain_of(rules, i) != 0 {
                continue;
            }
            let u = &self.units[i];
            if u.orders == SENTRY && u.carrier.is_some_and(|c| usize::from(c) != ship) {
                continue;
            }
            lacking = true;
            if u.moves_left >= self.movement_parts(rules) {
                return Landfall::Unit(i);
            }
        }
        if lacking {
            Landfall::NoMovesLeft
        } else {
            Landfall::Nobody
        }
    }

    /// What steering `ship` to `(x, y)` offers, or `None` when that move is
    /// not a landfall (`0x54c69b`): `ship` must be a live ship and `(x, y)`
    /// an adjacent land tile with no city of any civ and no foreign unit.
    /// Foreign units there are attacked and a city is entered or refused
    /// (`OCCUPY`) by the ordinary move instead.
    pub fn landfall_at(&self, rules: &Rules, ship: usize, (x, y): (u16, u16)) -> Option<Landfall> {
        let s = self.units.get(ship).filter(|u| u.id != 0)?;
        let land = self
            .map
            .terrain_at(x, y)
            .is_some_and(|t| t != crate::movement::OCEAN_TERRAIN);
        let foreign = self
            .units
            .iter()
            .any(|u| u.id != 0 && (u.x, u.y) == (x, y) && u.owner != s.owner);
        if self.domain_of(rules, ship) != 2
            || !land
            || foreign
            || self.city_at(x, y).is_some()
            || !self.adjacent((s.x, s.y), (x, y))
            || self.terrain_closed && self.closed_to(rules, ship, (x, y))
        {
            return None;
        }
        Some(self.landfall(rules, ship))
    }

    /// "Make Landfall": the [`Landfall::Unit`] of `ship` makes an ordinary
    /// land move to `(x, y)`, a landfall tile ([`Self::landfall_at`]), with
    /// its orders cleared first. `None` when there is no such unit or tile.
    pub fn make_landfall(
        &mut self,
        rules: &Rules,
        ship: usize,
        x: u16,
        y: u16,
    ) -> Option<crate::movement::MoveOutcome> {
        let Some(Landfall::Unit(unit)) = self.landfall_at(rules, ship, (x, y)) else {
            return None;
        };
        self.units[unit].orders = NONE;
        Some(self.step_unit(rules, unit, x, y))
    }

    /// The Unload command (`0x549b3d`) on `unit`'s stack: wakes the sentried
    /// land units and returns the last of them that can move.
    pub fn unload_stack(&mut self, rules: &Rules, unit: usize) -> Option<usize> {
        let (x, y) = (self.units[unit].x, self.units[unit].y);
        let mut active = None;
        for i in self.tile_stack(x, y) {
            if self.domain_of(rules, i) != 0 || self.units[i].orders != SENTRY {
                continue;
            }
            self.units[i].orders = NONE;
            if self.units[i].moves_left > 0 {
                active = Some(i);
            }
        }
        active
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::combat::CrtRand;

    const TYPES: [(u8, u8, u8, u8); 8] = [
        (20, 0, 1, 0),
        (21, 0, 2, 0),
        (22, 0, 3, 0),
        (30, 2, 3, 0),
        (31, 2, 3, 1),
        (32, 2, 3, 2),
        (33, 2, 4, 3),
        (34, 2, 5, 4),
    ];
    const MOVE_COST: [u8; 11] = [1, 1, 1, 2, 2, 3, 1, 2, 2, 2, 1];
    const DX: [i32; 8] = [1, 2, 1, 0, -1, -2, -1, 0];
    const DY: [i32; 8] = [-1, 0, 1, 2, 1, 0, -1, -2];

    /// Rules with the probe's unit types (id: domain, moves, hold) and the
    /// Original @TERRAIN move column.
    fn rules(computer: bool) -> Rules {
        let mut text = String::from("@UNITS\n");
        for id in 0..35u8 {
            let (domain, moves, hold) = TYPES
                .iter()
                .find(|t| t.0 == id)
                .map_or((0, 1, 0), |t| (t.1, t.2, t.3));
            let role = if computer {
                match id {
                    21 => 5,
                    22 => 7,
                    30 => 2,
                    31..=34 => 4,
                    _ => 1,
                }
            } else {
                1
            };
            text += &format!(
                "Unit{id},nil,{domain},{moves},0,1,1,1,1,1,{hold},{role},nil,000000000000000\n"
            );
        }
        text += "\n@TERRAIN\n";
        for (t, cost) in MOVE_COST.iter().enumerate() {
            text += &format!("T{t},{cost},1,0,0,0,no,0,0,0,no,0,0,0,no,no\n");
        }
        tot_kit::parse_rules(&text)
    }

    /// A CRT state whose next `rand()` is `value`.
    fn rand_giving(value: u32) -> CrtRand {
        let inverse = (0..32).fold(1u32, |x, _| {
            x.wrapping_mul(2u32.wrapping_sub(214013u32.wrapping_mul(x)))
        });
        let next = value << 16;
        CrtRand::new(next.wrapping_sub(2531011).wrapping_mul(inverse))
    }

    fn list(field: &str) -> Vec<i64> {
        if field == "-" {
            return Vec::new();
        }
        field.split('+').map(|v| v.parse().unwrap()).collect()
    }

    fn records(field: &str) -> Vec<Vec<i64>> {
        field
            .split('+')
            .map(|r| r.split(',').map(|v| v.parse().unwrap()).collect())
            .collect()
    }

    /// Every native vector of `0x54c69b` and `0x549b3d` replayed through
    /// `step_unit`, the landfall
    /// pair and `unload_stack`: positions, orders, movement, the carrier of
    /// sentried units, both tile stacks in order, and what is offered.
    #[test]
    fn native_sea_transport_vectors() {
        let checked = replay_sea_vectors(
            include_str!("../../../docs/evidence/sea-transport-vectors.txt"),
            false,
        );
        assert_eq!(checked.len(), 8, "{checked:?}");
        assert!(checked.values().all(|&n| n >= 100), "{checked:?}");
    }

    #[test]
    fn native_ship_cargo_vectors() {
        let checked = replay_sea_vectors(
            include_str!("../../../docs/evidence/ai-ship-cargo-vectors.txt"),
            true,
        );
        assert_eq!(checked.len(), 3, "{checked:?}");
        assert!(checked.values().all(|&n| n == 800), "{checked:?}");
    }

    fn replay_sea_vectors(
        vectors: &str,
        computer: bool,
    ) -> std::collections::BTreeMap<&str, usize> {
        let rules = rules(computer);
        assert_eq!(rand_giving(1234).rand(), 1234);
        let mut base = crate::boot(&crate::tests_support::synthetic_save(), 1);
        base.human_mask = if computer { 0 } else { 1 << 1 };
        if computer {
            let units = std::mem::take(&mut base.units);
            assert_eq!(
                base.run_unit_ai(&rules, None, 1),
                crate::player::OrderResult::UnitAiDone
            );
            base.units = units;
        }
        let mut checked = std::collections::BTreeMap::<&str, usize>::new();
        for line in vectors
            .lines()
            .filter(|l| !l.starts_with('#') && !l.is_empty())
        {
            let f: Vec<&str> = line.split_whitespace().collect();
            let kind = f[0];
            let mut w = base.clone();
            let n = 200;
            // The mover's 9x9 window (on-map tiles, row-major); ocean elsewhere.
            let mover_at: Vec<i32> = f[7]
                .split(',')
                .skip(2)
                .take(2)
                .map(|v| v.parse().unwrap())
                .collect();
            let (mx, my) = (mover_at[0], mover_at[1]);
            let mut terrain = vec![10u8; n];
            let window = (my - 4..=my + 4)
                .flat_map(|y| (mx - 4..=mx + 4).map(move |x| (x, y)))
                .filter(|(x, y)| (x + y) % 2 == 0);
            for ((x, y), c) in window.zip(f[1].chars()) {
                terrain[(y * 10 + x / 2) as usize] = if c == 'o' { 10 } else { c as u8 - b'0' };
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
                improvements: vec![0; n],
                visible: vec![0; n],
                known_improvements: std::array::from_fn(|_| vec![0; n]),
                owner: vec![15; n],
                resource_seed: 0,
                huts_enabled: false,
                other_seeds: Vec::new(),
            };
            if computer {
                w.native_ai.as_mut().unwrap().tables[1].policy[1] = f[16].parse().unwrap();
            }
            let template = w.cities[0].clone();
            w.cities.clear();
            if f[2] != "-" {
                let at: Vec<u16> = f[2].split(',').map(|v| v.parse().unwrap()).collect();
                let mut city = template;
                (city.x, city.y, city.owner, city.map_id, city.city_id) = (at[0], at[1], 1, 0, 900);
                w.cities.push(city);
            }
            let mut unit = w.units[0].clone();
            unit.id = 0;
            w.units = vec![unit; 16];
            let mover = f[3].parse::<usize>().unwrap();
            let direction: usize = f[4].parse().unwrap();
            w.combat_rng = rand_giving(f[5].parse().unwrap());
            let choice = f[6] == "1";
            let full =
                |type_id: u8| 3 * u32::from(TYPES.iter().find(|t| t.0 == type_id).unwrap().2);
            for r in records(f[7]) {
                let u = &mut w.units[r[0] as usize];
                (u.type_id, u.owner, u.id) = (r[1] as u8, 1, 100 + r[0] as u32);
                (u.x, u.y, u.orders) = (r[2] as u16, r[3] as u16, r[4] as u8);
                u.moves_left = full(u.type_id).saturating_sub(r[5] as u32);
                (u.goto, u.damage, u.veteran) = (None, 0, false);
                // The sea stack pass can wake a passenger without clearing
                // the carrier word. Only a sentried passenger gets priority.
                u.carrier = ((computer || r[4] == 3) && r[6] >= 0).then_some(r[6] as u16);
            }
            for stack in [list(f[8]), list(f[9])] {
                for (pos, &s) in stack.iter().enumerate() {
                    w.units[s as usize].stack_pos = pos as u16;
                }
            }
            let (ox, oy) = (w.units[mover].x, w.units[mover].y);
            let (dx, dy) = if kind == "unload-command" {
                (ox, oy)
            } else {
                (
                    (ox as i32 + DX[direction]) as u16,
                    (oy as i32 + DY[direction]) as u16,
                )
            };
            let mut offered = "-".to_string();
            let result = match kind {
                "unload-command" => w.unload_stack(&rules, mover).map_or(-1, |u| u as i64),
                "beach" => {
                    let offer = w.landfall(&rules, mover);
                    let c = u8::from(choice);
                    match offer {
                        Landfall::Nobody => {}
                        Landfall::NoMovesLeft => offered = format!("NOLANDFALL={c}"),
                        Landfall::Unit(_) => offered = format!("LANDFALL={c}"),
                    }
                    match offer {
                        Landfall::Unit(_) if choice => {
                            w.make_landfall(&rules, mover, dx, dy).unwrap();
                            1
                        }
                        _ => 0,
                    }
                }
                _ => {
                    let before = w.units[mover].moves_left;
                    let out = w.step_unit(&rules, mover, dx, dy);
                    // A computer ship that pays for an unsuccessful step returns zero.
                    i64::from(out.moved || (!computer && w.units[mover].moves_left != before))
                }
            };
            assert_eq!(result.to_string(), f[10], "result: {line}");
            assert_eq!(offered, f[11], "offer: {line}");
            for r in records(f[13]) {
                let (s, u) = (r[0] as usize, &w.units[r[0] as usize]);
                assert_eq!(
                    (i64::from(u.x), i64::from(u.y)),
                    (r[1], r[2]),
                    "{s} at: {line}"
                );
                assert_eq!(i64::from(u.orders), r[3], "{s} orders: {line}");
                let left = full(u.type_id).saturating_sub(r[4] as u32);
                assert_eq!(u.moves_left, left, "{s} movement: {line}");
                if r[3] == 3 {
                    assert_eq!(u.carrier.map_or(-1, i64::from), r[6], "{s} carrier: {line}");
                }
            }
            let stack =
                |x, y| -> Vec<i64> { w.tile_stack(x, y).into_iter().map(|i| i as i64).collect() };
            assert_eq!(stack(ox, oy), list(f[14]), "origin stack: {line}");
            assert_eq!(stack(dx, dy), list(f[15]), "destination stack: {line}");
            *checked.entry(kind).or_default() += 1;
        }
        checked
    }

    /// #563 acceptance at engine level: Settlers board a Trireme, cross the
    /// sea, Unload wakes them, they step ashore on another landmass and found
    /// a city. The order log's text replays to the same world.
    #[test]
    fn settlers_ferried_by_trireme_found_a_city_on_another_landmass() {
        use crate::player::{Order, OrderResult};
        let Some(home) = std::env::var_os("CIVTOT_HOME") else {
            return;
        };
        let rules = tot_kit::parse_rules(&tot_kit::latin1(
            &std::fs::read(std::path::Path::new(&home).join("Original/Rules.txt")).unwrap(),
        ));
        let id = |name: &str| {
            rules
                .unit_names()
                .iter()
                .position(|n| n.trim() == name)
                .unwrap() as u8
        };
        let mut w = crate::boot(&crate::tests_support::synthetic_save(), 1);
        let n = 200;
        // Land west of x = 6 (landmass 1) and from x = 14 (landmass 2).
        let x_of = |i: usize| 2 * (i % 10) + (i / 10) % 2;
        let terrain: Vec<u8> = (0..n)
            .map(|i| if (6..14).contains(&x_of(i)) { 10 } else { 2 })
            .collect();
        w.map = crate::MapState {
            stored_w: 10,
            stored_h: 20,
            landmass: (0..n)
                .map(|i| match x_of(i) {
                    x if x < 6 => 1,
                    x if x >= 14 => 2,
                    _ => 3,
                })
                .collect(),
            terrain,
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
            visible: vec![0xff; n],
            known_improvements: std::array::from_fn(|_| vec![0; n]),
            owner: vec![15; n],
            resource_seed: 0,
            huts_enabled: false,
            other_seeds: Vec::new(),
        };
        w.cities.iter_mut().for_each(|c| c.city_id = 0);
        let mut settlers = w.units[0].clone();
        (settlers.type_id, settlers.owner, settlers.x, settlers.y) = (id("Settlers"), 1, 4, 10);
        (
            settlers.orders,
            settlers.carrier,
            settlers.goto,
            settlers.stack_pos,
        ) = (NONE, None, None, 0);
        let mut trireme = settlers.clone();
        (trireme.type_id, trireme.x, trireme.id) = (id("Trireme"), 6, settlers.id + 1);
        w.units = vec![settlers, trireme];
        w.human_mask = 1 << 1;
        w.start_turn(&rules);
        let initial = w.clone();
        let turn = |w: &mut WorldState| w.start_turn(&rules);
        // `None` marks a turn start.
        let mut log: Vec<Option<Order>> = Vec::new();
        let apply = |w: &mut WorldState, log: &mut Vec<Option<Order>>, order: Order| {
            log.push(Some(order));
            w.apply_order(&rules, None, 1, order)
        };
        assert_eq!(
            apply(
                &mut w,
                &mut log,
                Order::Move {
                    unit: 0,
                    to: (6, 10)
                }
            ),
            OrderResult::Moved,
            "the Settlers board"
        );
        assert_eq!((w.units[0].orders, w.units[0].carrier), (SENTRY, Some(1)));
        log.push(None);
        turn(&mut w);
        for x in [8, 10, 12] {
            assert_eq!(
                apply(
                    &mut w,
                    &mut log,
                    Order::Move {
                        unit: 1,
                        to: (x, 10)
                    }
                ),
                OrderResult::Moved
            );
        }
        assert_eq!(
            (w.units[0].x, w.units[0].y),
            (12, 10),
            "the cargo sails along"
        );
        log.push(None);
        turn(&mut w);
        assert_eq!(
            apply(&mut w, &mut log, Order::Unload { unit: 1 }),
            OrderResult::Unloaded(Some(0))
        );
        assert_eq!(
            apply(
                &mut w,
                &mut log,
                Order::Move {
                    unit: 0,
                    to: (14, 10)
                }
            ),
            OrderResult::Moved
        );
        log.push(None);
        turn(&mut w);
        assert!(matches!(
            apply(&mut w, &mut log, Order::FoundCity { unit: 0 }),
            OrderResult::Founded(_)
        ));
        let city = w.city_at(14, 10).expect("a city on the far shore");
        assert_eq!(w.cities[city].owner, 1);
        let at = |x, y| w.map.landmass[w.map.stored_index(x, y).unwrap()];
        assert_ne!(at(14, 10), at(4, 10), "another landmass");
        // Replay the log's text on the initial world.
        let mut replay = initial;
        for entry in &log {
            match entry {
                Some(order) => {
                    let parsed = Order::parse(&order.to_string()).unwrap();
                    assert_eq!(&parsed, order);
                    replay.apply_order(&rules, None, 1, parsed);
                }
                None => replay.start_turn(&rules),
            }
        }
        assert_eq!(replay.checksum(), w.checksum());
        assert_eq!(replay.units, w.units);
    }
}
