//! Go To (#562): a standing order that walks a unit to a destination over
//! several turns.
//!
//! Native-verified (`tools/goto_check.py`, `docs/evidence/goto-vectors.txt`,
//! evidence §Go To): Go To orders are `0x0c`, with the destination at record
//! `+0x14/+0x16`. The original sets them two ways: its map drag (in the
//! map-window click handler, `0x40e83b`) writes the dragged-to tile and then
//! takes one step at once through `0x4a3369`; its **G** command `0x5493c7`
//! lists cities and writes the chosen one's tile without stepping. The
//! owner's order dispatch `0x4a399a` sends orders 12 and `0x1c` to
//! `0x4a3369`, which takes one step per call: no route (the pathfinder's
//! negative answer, also given at the destination itself) clears the
//! orders, a move onto the destination clears `0x0c` orders but keeps the
//! `0x1c` variant, and the destination words are never cleared
//! ([`step_orders`]). The goto wake `0x41f5e4` (ported in `unit_orders`)
//! stops a unit that meets a foreign one.
//!
//! **Engine policy, not native:** which way the unit walks. The original
//! asks its pathfinder `0x48e615` for each step; this module takes the first
//! step of the cheapest route over the tiles the owner has explored, with
//! the movement rules of [`WorldState::move_unit`] (terrain, roads and
//! railroads, domain), around foreign units, through the seam on wrapping
//! worlds. A Go To unit never attacks. A refused step clears the orders:
//! `0x4a3369` itself keeps them, but the native move routine `0x54c69b`
//! (not executed by the probe) writes orders `0xff` on several of its own
//! paths, so the native result of a refused step is not claimed. The record
//! attribute bit `0x80` that `0x4a3369` clears on each move and sets on
//! arrival is not modelled. Porting `0x48e615` is a follow-up on #562.
//!
//! Engine scope: Go To runs for human-owned units. The AI policies choose
//! their own moves, and Go To bytes saved on AI units are left to them.

use std::cmp::Reverse;
use std::collections::BinaryHeap;

use tot_kit::Rules;

use crate::movement::OCEAN_TERRAIN;
use crate::unit_orders::NONE;
use crate::WorldState;

/// Go To orders (`0x0c`; the low nibble 12 also marks the `0x1c` variant).
pub const GOTO: u8 = 0x0c;

/// What one Go To step did, as `0x4a3369` sees it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StepOutcome {
    /// The pathfinder found no route (it answers so at the destination too).
    NoRoute,
    /// The move routine refused the step.
    Refused,
    /// The unit moved; `arrived` when it now stands on the destination.
    Moved { arrived: bool },
}

/// The orders after one native Go To step (`0x4a3369`): no route clears
/// them, arriving clears `0x0c` but keeps the `0x1c` variant, anything else
/// keeps them. The destination words are left as they are.
pub fn step_orders(orders: u8, outcome: StepOutcome) -> u8 {
    match outcome {
        StepOutcome::NoRoute => NONE,
        StepOutcome::Moved { arrived: true } if orders & 0x10 == 0 => NONE,
        _ => orders,
    }
}

/// Whether these orders are a Go To.
pub fn is_goto(orders: u8) -> bool {
    orders & 0x0f == 12
}

const NEIGHBOURS: [(i32, i32); 8] = [
    (1, -1),
    (2, 0),
    (1, 1),
    (0, 2),
    (-1, 1),
    (-2, 0),
    (-1, -1),
    (0, -2),
];

impl WorldState {
    fn logical(&self, i: usize) -> (u16, u16) {
        let w = self.map.stored_w;
        let y = (i / w) as u16;
        (((i % w) * 2) as u16 + (y & 1), y)
    }

    /// The cost in thirds of entering stored tile `to` for a unit of
    /// `domain` owned by `civ`, or `None` when the route may not enter it.
    fn route_cost(
        &self,
        rules: &Rules,
        civ: u8,
        domain: u8,
        to: usize,
        target: usize,
    ) -> Option<u32> {
        if self.map.visible.get(to).is_none_or(|v| v & (1 << civ) == 0) {
            return None;
        }
        let (x, y) = self.logical(to);
        let foreign = self
            .units
            .iter()
            .any(|u| u.id != 0 && u.owner != civ && (u.x, u.y) == (x, y));
        if foreign {
            return None;
        }
        let terrain = self.map.terrain[to] & 0x0f;
        let ocean = terrain == OCEAN_TERRAIN;
        let own_city = self.map.improvements[to] & 0xc2 == 0x02 && self.map.owner[to] == civ;
        match domain {
            0 if ocean => return None,
            2 if !ocean && !(own_city || to == target) => return None,
            _ => {}
        }
        if self.map.rail[to] {
            return Some(0);
        }
        if self.map.road[to] {
            let mult = rules.road_multiplier().unwrap_or(3).max(1);
            return Some((3 / mult).max(1));
        }
        Some(
            3 * rules
                .terrain_move_cost(usize::from(terrain))
                .unwrap_or(1)
                .max(1),
        )
    }

    /// The first step of the cheapest known route from `unit` to `target`
    /// (engine policy; see the module documentation).
    pub fn goto_step(&self, rules: &Rules, unit: usize, target: (u16, u16)) -> Option<(u16, u16)> {
        let u = self.units.get(unit).filter(|u| u.id != 0)?;
        let (civ, domain) = (
            u.owner,
            rules.unit_domain(usize::from(u.type_id)).unwrap_or(0),
        );
        let origin = self.map.stored_index(u.x, u.y)?;
        let goal = self.map.stored_index(target.0, target.1)?;
        if origin == goal {
            return None;
        }
        let n = self.map.terrain.len();
        let mut best = vec![u32::MAX; n];
        let mut first: Vec<Option<usize>> = vec![None; n];
        let mut heap = BinaryHeap::new();
        best[origin] = 0;
        heap.push(Reverse((0u32, origin)));
        while let Some(Reverse((cost, at))) = heap.pop() {
            if cost > best[at] {
                continue;
            }
            if at == goal {
                return first[at].map(|i| self.logical(i));
            }
            let (x, y) = self.logical(at);
            for &(dx, dy) in &NEIGHBOURS {
                let Some((nx, ny)) = self.offset_tile(x, y, dx, dy) else {
                    continue;
                };
                let next = self
                    .map
                    .stored_index(nx, ny)
                    .expect("offset tiles are on the map");
                let Some(step) = self.route_cost(rules, civ, domain, next, goal) else {
                    continue;
                };
                let total = cost + step;
                if total < best[next] {
                    best[next] = total;
                    first[next] = Some(first[at].unwrap_or(next));
                    heap.push(Reverse((total, next)));
                }
            }
        }
        None
    }

    /// The human Go To command: set the destination and orders, then step
    /// while movement lasts (the original's map drag steps at once through
    /// `0x4a3369`).
    pub fn start_goto(
        &mut self,
        rules: &Rules,
        civ: u8,
        unit: usize,
        to: (u16, u16),
    ) -> Result<(), &'static str> {
        let u = self
            .units
            .get(unit)
            .filter(|u| u.id != 0 && u.owner == civ)
            .ok_or("not your unit")?;
        if self.map.stored_index(to.0, to.1).is_none() {
            return Err("not on the map");
        }
        if (u.x, u.y) == to {
            return Err("already there");
        }
        if self.goto_step(rules, unit, to).is_none() {
            return Err("no known route");
        }
        let u = &mut self.units[unit];
        u.orders = GOTO;
        u.goto = Some(to);
        self.advance_goto(rules, unit);
        Ok(())
    }

    /// Walk a Go To unit while it has movement, one `0x4a3369` step at a
    /// time ([`step_orders`]); a refused step clears the orders (engine
    /// policy, see the module notes).
    pub(crate) fn advance_goto(&mut self, rules: &Rules, unit: usize) {
        let civ = self.units[unit].owner;
        while let Some(u) = self.units.get(unit).filter(|u| u.id != 0) {
            if !is_goto(u.orders) || u.moves_left == 0 {
                break;
            }
            let Some(target) = u.goto else {
                self.units[unit].orders = NONE;
                break;
            };
            let step = if (u.x, u.y) == target {
                None
            } else {
                self.goto_step(rules, unit, target)
            };
            let Some((x, y)) = step else {
                self.units[unit].orders = step_orders(u.orders, StepOutcome::NoRoute);
                break;
            };
            let out = self.move_unit(rules, unit, x, y);
            self.reveal(civ);
            if !out.moved {
                self.units[unit].orders = NONE;
                break;
            }
            let Some(u) = self.units.get_mut(unit).filter(|u| u.id != 0) else {
                break;
            };
            let arrived = (u.x, u.y) == target;
            u.orders = step_orders(u.orders, StepOutcome::Moved { arrived });
            if arrived {
                break;
            }
        }
    }

    /// The tile of `unit`'s live home city.
    pub(crate) fn home_city_tile(&self, unit: usize) -> Option<(u16, u16)> {
        let home = usize::from(self.units.get(unit)?.home);
        self.cities
            .get(home)
            .filter(|c| c.city_id != 0)
            .map(|c| (c.x, c.y))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rules() -> Rules {
        tot_kit::parse_rules(
            "@COSMIC\n3\n\n@UNITS\n\
             Settlers,nil,0,1,0,0,1,1,1,3,0,5,nil,000000000000000\n\
             Warriors,nil,0,1,0,1,1,1,1,1,0,1,nil,000000000000000\n\
             Trireme,nil,2,3,0,1,1,1,1,4,2,4,nil,000000000000000\n\n\
             @TERRAIN\n\
             Desert,1,2,0,1,0,yes,1,5,5,yes,1,5,3,Pln,no\n\
             Plains,1,2,1,1,0,yes,1,5,1,For,0,15,0,Grs,no\n\
             Grassland,1,2,2,0,0,yes,1,5,2,For,0,10,0,Hil,no\n\
             Forest,2,3,1,2,0,Pln,0,5,0,no,0,0,0,Grs,no\n\
             Hills,2,4,1,0,0,yes,1,10,1,yes,3,10,0,Pln,no\n\
             Mountains,3,6,0,1,0,no,0,0,0,yes,1,10,0,Hil,no\n\
             Tundra,1,2,1,0,0,yes,1,10,1,no,0,0,0,Des,no\n\
             Glacier,2,2,0,0,0,no,0,0,0,yes,1,15,0,Tun,no\n\
             Swamp,2,2,1,0,0,Grs,0,15,0,For,0,15,0,Pln,no\n\
             Jungle,2,2,1,0,0,Grs,0,15,0,For,0,15,0,Pln,no\n\
             Ocean,1,2,1,0,2,no,0,0,0,no,0,0,0,no,no\n",
        )
    }

    /// A 16x6 grassland world (logical width 16), explored by civ 1, with
    /// the Warriors (type 1) as unit 0 at `at`.
    fn world(at: (u16, u16)) -> WorldState {
        let mut w = crate::boot(&crate::tests_support::synthetic_save(), 1);
        let (sw, sh) = (8usize, 6usize);
        w.map.stored_w = sw;
        w.map.stored_h = sh;
        let n = sw * sh;
        for v in [
            &mut w.map.terrain,
            &mut w.map.improvements,
            &mut w.map.landmass,
            &mut w.map.site_bits,
            &mut w.map.fertility,
        ] {
            *v = vec![0; n];
        }
        w.map.terrain = vec![2; n];
        w.map.visible = vec![0xff; n];
        w.map.owner = vec![0x0f; n];
        w.map.road = vec![false; n];
        w.map.rail = vec![false; n];
        w.map.river = vec![false; n];
        w.map.special = vec![false; n];
        w.map.landmass_values = vec![0; n];
        for k in &mut w.map.known_improvements {
            *k = vec![0; n];
        }
        for u in &mut w.units {
            u.id = 0;
        }
        let u = &mut w.units[0];
        (u.id, u.owner, u.type_id, u.x, u.y, u.orders) = (9, 1, 1, at.0, at.1, NONE);
        w.human_mask = 1 << 1;
        let rules = rules();
        w.start_turn(&rules);
        w
    }

    #[test]
    fn go_to_walks_over_turns_and_clears_on_arrival() {
        let rules = rules();
        let mut w = world((2, 2));
        w.start_goto(&rules, 1, 0, (8, 2)).unwrap();
        // Warriors move 1: one tile now, the rest at later turn starts.
        assert_eq!((w.units[0].x, w.units[0].y), (4, 2));
        assert_eq!((w.units[0].orders, w.units[0].goto), (GOTO, Some((8, 2))));
        for expect in [(6, 2), (8, 2)] {
            w.start_turn(&rules);
            w.turn_begun = 0;
            w.begin_civ_turn(&rules, 1);
            assert_eq!((w.units[0].x, w.units[0].y), expect);
        }
        // 0x4a3369 clears the orders on arrival and leaves the destination.
        assert_eq!((w.units[0].orders, w.units[0].goto), (NONE, Some((8, 2))));
    }

    #[test]
    fn go_to_routes_across_the_seam_and_around_foreign_units() {
        let rules = rules();
        let mut w = world((2, 2));
        // The short way to column 14 runs west through the seam.
        assert_eq!(w.goto_step(&rules, 0, (14, 2)), Some((0, 2)));
        w.game_flags |= crate::movement::GAME_FLAG_FLAT;
        assert_eq!(w.goto_step(&rules, 0, (14, 2)), Some((4, 2)));
        w.game_flags &= !crate::movement::GAME_FLAG_FLAT;
        // A foreign unit on the straight line is walked around, never attacked.
        let enemy = &mut w.units[1];
        (enemy.id, enemy.owner, enemy.type_id, enemy.x, enemy.y) = (10, 2, 1, 4, 2);
        let step = w.goto_step(&rules, 0, (6, 2)).unwrap();
        assert_ne!(step, (4, 2));
        // Unexplored tiles are unknown to the route.
        let mut w = world((2, 2));
        let i = w.map.stored_index(4, 2).unwrap();
        w.map.visible.fill(0);
        let origin = w.map.stored_index(2, 2).unwrap();
        w.map.visible[origin] = 0xff;
        w.map.visible[i] = 0xff;
        assert_eq!(w.start_goto(&rules, 1, 0, (8, 2)), Err("no known route"));
        assert_eq!(w.units[0].orders, NONE);
    }

    /// Every native Go To vector (`tools/goto_check.py`): the orders after
    /// each `0x4a3369` step, the untouched destination words, the attribute
    /// bit `0x80` (recorded, not modelled), the dispatch of orders 12 and
    /// `0x1c`, and the G city list's writes.
    #[test]
    fn native_go_to_vectors_match_step_orders() {
        let text = include_str!("../../../docs/evidence/goto-vectors.txt");
        let num = |s: &str| s.parse::<i32>().unwrap();
        let mut seen = [0usize; 6];
        for line in text.lines().filter(|l| !l.starts_with('#')) {
            let f: Vec<&str> = line.split(' ').collect();
            let (kind, to, o) = (f[0], f[3], &f[17..]);
            if kind == "city" {
                assert_eq!(o.len(), 7, "{line}");
                let cities: Vec<&str> = f[16].split('+').collect();
                // The G command never moves or steps.
                assert_eq!((o[5], o[6]), ("0", "0"), "{line}");
                let chosen = num(o[4]);
                let dest = format!("{},{}", o[1], o[2]);
                if chosen >= 0 {
                    let city: Vec<&str> = cities[chosen as usize].split(',').collect();
                    assert_eq!(num(o[0]), i32::from(GOTO), "{line}");
                    assert_eq!(dest, format!("{},{}", city[0], city[1]), "{line}");
                    seen[4] += 1;
                } else {
                    assert_eq!((o[0], dest.as_str()), (f[8], to), "{line}");
                    seen[5] += 1;
                }
                continue;
            }
            assert_eq!(o.len(), 13, "{line}");
            // The map drag writes orders 0x0c before its one step.
            let orders = if kind == "drag" {
                GOTO
            } else {
                num(f[8]) as u8
            };
            let answer = num(o[8].split('+').next().unwrap());
            assert_ne!(
                answer, 8,
                "the pathfinder answers no route at the destination"
            );
            let arrived = format!("{},{}", o[2], o[3]) == to;
            let outcome = if answer < 0 {
                StepOutcome::NoRoute
            } else if f[13] == "0" {
                StepOutcome::Refused
            } else {
                StepOutcome::Moved { arrived }
            };
            assert_eq!(num(o[0]) as u8, step_orders(orders, outcome), "{line}");
            assert_eq!(format!("{},{}", o[6], o[7]), to, "{line}");
            let attr = num(f[11]);
            let want_attr = match outcome {
                StepOutcome::Moved { arrived } => {
                    attr & !0x80
                        | if arrived && orders & 0x10 == 0 {
                            0x80
                        } else {
                            0
                        }
                }
                _ => attr,
            };
            assert_eq!(num(o[1]), want_attr, "{line}");
            if kind == "dispatch" {
                assert!(is_goto(orders));
                assert_eq!((o[11], o[12]), ("1", "1"), "{line}");
            }
            seen[match outcome {
                StepOutcome::NoRoute => 0,
                StepOutcome::Refused => 1,
                StepOutcome::Moved { arrived: false } => 2,
                StepOutcome::Moved { arrived: true } => 3,
            }] += 1;
        }
        assert!(seen.iter().all(|&n| n >= 10), "{seen:?}");
    }
}
