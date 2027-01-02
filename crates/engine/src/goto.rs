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
//! Which way the unit walks is the original's step finder `0x48e615`
//! ([`crate::step_finder`], 800 native contexts): the route search over the
//! live map within 23 steps, else the coarse-region fallback and a greedy choice. Like the original it reads
//! the true map, not the owner's explored tiles, so a Go To can head through
//! ground the player has not seen; the move then reveals it. A Go To unit
//! never attacks: the search does not treat a foreign unit as a wall, so a
//! step onto one is refused and clears the orders (engine policy). **Engine policy, not native:** the search's cost map lives
//! only for one walk ([`PathCache`] per [`WorldState::advance_goto`] call, the
//! original keeps one for the whole game); the finder's `last direction`
//! input is the previous step of the same walk (the engine keeps no record
//! `+0x0d`), and record flag `0x8000` is never set. A refused step clears the
//! orders: `0x4a3369` itself keeps them, but the move routine `0x54c69b`
//! writes orders `0xff` when a zone of control refuses the step. A step that
//! fails the partial-move roll answers 1 and keeps them, so the unit walks on
//! next turn (both native-checked, `tools/movement_step_check.py`, #803). The
//! record attribute bit `0x80` that `0x4a3369` clears on each move and sets
//! on arrival is not modelled. The finder's coarse-region fallback `0x48dd22`
//! is ported ([`crate::region`]): a destination 23 or more steps away, or one
//! the search cannot reach, is steered through a waypoint in the next coarse
//! block. The region maps the original saves with the game are built from
//! the map on a walk's first need ([`crate::region::RegionCache::lazy`], engine
//! policy), not read from the file.
//!
//! # The units the search goes round (#803)
//!
//! The search takes a tile for another civ's by its unit bit and owner nibble
//! (`0x57054f`). In the original both are right after every ordinary step, so a
//! person's Go To goes round the units that stand there now, seen by the person
//! or not (`tools/goto_units_check.py`: 1,000 walks among units that had moved).
//! The engine's ordinary moves do not write the bit. In a game that has asked
//! for it ([`crate::human::Command::LiveUnits`]) each question of a person's Go
//! To and go-home is put with the live units on the map
//! ([`WorldState::with_live_units`]); a game recorded before keeps the stale
//! bits, so it replays as it went.
//!
//! # When steps are free (#818)
//!
//! A railroad step costs nothing, so movement does not end a walk over
//! railroads, and the finder does send units round in circles: near a coarse
//! block's edge the next waypoint is behind the unit. The original walks the
//! circle too. What ends it is a count in its move routine
//! (`0x550cbb..0x550dc6`, record byte `+0x10`, 0 again when the unit is
//! chosen or its turn starts): each step of the person at the screen on orders
//! `0x0c` counts one, a step straight back sixteen, and at 48 the box
//! `LONGMOVE`, "Continue moving unit?", comes up and the count starts again.
//! "No" clears the orders; as long as the person says "Yes" the walk goes on
//! for ever. `tools/goto_loop_check.py` runs whole turns: 324 walks, replayed
//! step for step ([`WorldState::walk_goto`]). A computer civ's unit is never
//! asked; its unit loop `0x51b414` spends its movement after the twenty-first
//! run ([`crate::native_ai`]).
//!
//! **Who answers.** A person at a client is asked, as in the original: the client
//! turns the box on for its civ ([`LongMoves`], `Game::ask_long_moves`), the walk
//! stops at the question with its orders kept, and the answer ends it or goes on
//! with a new count. At a turn's start the units after it wait with it, as they do
//! behind the original's box. **Engine policy:** everyone else, headless callers
//! and every game recorded before the box, gets the automatic answer: "No" when
//! the walk has come back to a tile, else "Yes", so a long journey is not cut short
//! and every walk ends. The `0x1c` variant, which the original does not count, is
//! counted too and always answered so. As above, the last direction is this walk's
//! own: the first step is never one straight back, where the record byte `+0x0d`
//! remembers an earlier order's.
//!
//! A caravan (role 7) whose step would enter its Go To city meets the
//! Caravan Options menu first, as every step of the native move routine
//! `0x54c69b` does (`0x54cf62`, [`crate::caravan`]; the routine's Go To
//! branch is in the 1,500 native contexts): a city on the way that is not
//! the destination is passed through, the destination stops the walk
//! before the step with the orders cleared ([`WorldState::goto_caravan_gate`]),
//! and the clients ask the menu. **Engine policy:** a walk that reaches the
//! gate at a later turn start only wakes the unit, and the player's next
//! step meets the same menu; a Go To into a foreign city does not establish
//! the route the native flag would (no step onto a foreign city does yet).
//!
//! The G command's list of cities is [`crate::goto_list`].
//!
//! The original's go-home routine `0x4a3a6f` (Set Home City outside a city)
//! writes the same orders for the nearest refuge: [`crate::go_home`].
//!
//! Engine scope: Go To runs for human-owned units. The AI policies choose
//! their own moves, and Go To bytes saved on AI units are left to them.

use std::collections::BTreeSet;
use tot_kit::Rules;

use crate::movement::NEIGHBOURS;
use crate::native_ai::automated::{Rounds, Work};
use crate::pathfinder::PathCache;
use crate::player::{Order, OrderResult};
use crate::region::RegionCache;
use crate::step_finder::StepRequest;
use crate::unit_orders::NONE;
use crate::WorldState;

/// Go To orders (`0x0c`; the low nibble 12 also marks the `0x1c` variant).
pub const GOTO: u8 = 0x0c;

/// Go To steps after which the original asks "Continue moving unit?" (`0x550d4b`).
const LONG_MOVE: u32 = 0x30;
/// What a step straight back counts for besides itself (`0x550d2d`).
const TURN_BACK: u32 = 0x0f;

/// The original's count of a person's Go To steps in one turn (record byte `+0x10`,
/// `0x550cbb..0x550dc6`): the only thing that ends a walk whose steps are free.
#[derive(Clone, Copy, Debug, Default)]
struct StepCount(u32);

impl StepCount {
    /// A step in `direction` after one in `last`: whether the box comes up,
    /// which starts the count again whatever the answer.
    fn step(&mut self, last: Option<u8>, direction: u8) -> bool {
        self.0 += 1;
        if last.is_some_and(|last| last ^ 4 == direction) {
            self.0 += TURN_BACK;
        }
        let asks = self.0 >= LONG_MOVE;
        if asks {
            self.0 = 0;
        }
        asks
    }
}

/// A step a Go To walk has just taken.
struct WalkStep {
    #[cfg_attr(not(test), allow(dead_code))]
    direction: u8,
    /// The original asks "Continue moving unit?" here.
    asks: bool,
    /// The walk has been twice on some tile by now.
    came_back: bool,
}

/// What a step of a walk is answered with.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Answer {
    Yes,
    No,
    /// The person has to say: the walk stops here until then.
    Ask,
}

/// The engine's own answer to "Continue moving unit?".
fn goes_on(step: &WalkStep) -> Answer {
    if step.asks && step.came_back {
        Answer::No
    } else {
        Answer::Yes
    }
}

/// How a walk stopped.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum WalkEnd {
    Over,
    /// A zone of control or closed terrain refused the step, for this reason.
    Refused(&'static str),
    /// At "Continue moving unit?".
    Asked,
}

#[cfg(test)]
impl WorldState {
    pub(crate) fn ask_about_long_moves(&mut self, civ: u8) {
        self.long_moves.asked |= 1 << civ;
    }
}

#[cfg(test)]
impl LongMoves {
    pub(crate) fn see_live_units(&mut self, civ: u8, on: bool) {
        self.live_units = u8::from(on) << civ;
    }
}

/// What a walk remembers from step to step, and over the box.
#[derive(Clone, Debug)]
struct Walk {
    count: StepCount,
    been: BTreeSet<(u16, u16)>,
    came_back: bool,
    cache: PathCache,
    regions: RegionCache,
    last: Option<u8>,
}

impl Walk {
    fn from(at: (u16, u16)) -> Self {
        Self {
            count: StepCount::default(),
            been: BTreeSet::from([at]),
            came_back: false,
            cache: PathCache::default(),
            regions: RegionCache::lazy(),
            last: None,
        }
    }
}

/// The civs whose person is asked "Continue moving unit?", the walk that waits
/// for the answer, and the civs whose person's Go To asks the live units. Interaction state like [`WorldState::turn_begun`]: not part of the
/// world's checksum, and a checkpoint rebuilds it by replaying its commands.
#[derive(Clone, Debug, Default)]
pub(crate) struct LongMoves {
    asked: u8,
    live_units: u8,
    waiting: Option<Box<Waiting>>,
}

/// Whose steps the box came up for.
#[derive(Clone, Debug)]
enum Way {
    GoTo(Walk),
    /// An automated unit's work ([`crate::native_ai`]'s `automated`).
    Automated(Rounds),
}

#[derive(Clone, Debug)]
struct Waiting {
    unit: usize,
    id: u32,
    way: Way,
    /// The turn's order pass stopped with it: the slot it goes on from.
    pass: Option<usize>,
}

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

/// The correction ([`WorldState::corrections`]) by which a Go To into a foreign city that nobody defends takes it. Without it the
/// unit walks in and the city stays the other's, as in every game recorded before. The original's Go To takes its last step by
/// the ordinary move (`tools/goto_city_check.py`): it takes the city, after the question about a treaty if there is one, and in an ally's city it
/// rests. Engine policy: under a treaty the walk ends beside the city, for a Go To has nobody to ask; the person's own step asks.
pub(crate) const TAKES_TOWNS: u64 = 1 << 44;
/// The bits of a treaty word for which the original asks before a city is taken (`0x54e8e6`): cease-fire, peace, alliance.
const TREATIES: u32 = 0xe;

/// Whether these orders are a Go To.
pub fn is_goto(orders: u8) -> bool {
    orders & 0x0f == 12
}

impl WorldState {
    /// The next Go To step for `unit` through the original's step finder: the
    /// tile it names, with the finder's changes to the unit (orders cleared,
    /// movement spent) applied when it gives up. `last` is the previous
    /// direction of this walk. `None` when there is no step.
    fn finder_step(
        &mut self,
        rules: &Rules,
        cache: &mut PathCache,
        regions: &mut RegionCache,
        unit: usize,
        last: Option<u8>,
    ) -> Option<(u16, u16, u8)> {
        let u = self.units.get(unit).filter(|u| u.id != 0)?;
        let allowance = self.movement_allowance(rules, usize::from(u.type_id), u.owner, u.damage);
        let req = StepRequest {
            // 0x4a3369: the civ is -1 for the 0x1c variant, else the owner.
            civ: (u.orders & 0x10 == 0).then_some(u.owner),
            last_direction: last,
            spent: u.moves_left < allowance,
            flag_8000: false,
        };
        let (x, y) = (u.x, u.y);
        let owner = u.owner;
        let answer = self.with_live_units(owner, |w| {
            w.step_finder_regions(rules, cache, regions, unit, &req)
        });
        if answer.direction < 0 {
            let u = &mut self.units[unit];
            u.orders = step_orders(u.orders, StepOutcome::NoRoute);
            if answer.spend_movement {
                u.moves_left = 0;
            }
            return None;
        }
        let (dx, dy) = NEIGHBOURS[answer.direction as usize];
        let (nx, ny) = self.offset_tile(x, y, dx, dy)?;
        Some((nx, ny, answer.direction as u8))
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
        // Over other maps it is first to a passage ([`crate::journey`]).
        let to = self.plan_journey(rules, unit, to)?;
        let u = &mut self.units[unit];
        if (u.x, u.y) == to {
            // The unit stands on it.
            let from = (u.x, u.y);
            (u.orders, u.goto) = (GOTO, Some(to));
            self.advance_goto(rules, unit);
            let u = &self.units[unit];
            return match u.id != 0 && (u.x, u.y) == from && !is_goto(u.orders) {
                true => Err(crate::crossing::NOT_LET_IN),
                false => Ok(()),
            };
        }
        // Ask the finder first: a route it cannot give, or gives up on, leaves
        // the unit as it was.
        let saved = (u.orders, u.goto, u.moves_left);
        (u.orders, u.goto) = (GOTO, Some(to));
        if self
            .finder_step(
                rules,
                &mut PathCache::default(),
                &mut RegionCache::lazy(),
                unit,
                None,
            )
            .is_none()
        {
            let u = &mut self.units[unit];
            (u.orders, u.goto, u.moves_left) = saved;
            self.journeys.remove(&unit);
            return Err("no known route");
        }
        let from = (self.units[unit].x, self.units[unit].y);
        let refused = self.advance_goto(rules, unit);
        let u = &self.units[unit];
        match refused {
            // Not one step: the order is refused with the step's reason.
            Some(why) if u.id != 0 && (u.x, u.y) == from => Err(why),
            _ => Ok(()),
        }
    }

    /// Walk a Go To unit while it has movement, one `0x4a3369` step at a
    /// time ([`step_orders`]). A step a zone of control refuses clears the
    /// orders, as `0x54c69b` does (the reason, when the walk ended there); one that fails
    /// the partial-move roll keeps them, and the walk goes on next turn.
    ///
    /// Steps along a railroad are free, so movement alone does not end every
    /// walk: where the original asks "Continue moving unit?" ([`StepCount`]),
    /// a walk that has come back to a tile is over, and any other goes on
    /// (engine policy). No tile comes twice without ending the walk at the
    /// next box, so a walk is never longer than the map has tiles and 48 more.
    ///
    /// A person who is asked ([`LongMoves`]) decides instead: the walk stops at the
    /// box, at most 48 steps after it began or was last allowed to go on.
    pub(crate) fn advance_goto(&mut self, rules: &Rules, unit: usize) -> Option<&'static str> {
        let u = &self.units[unit];
        self.go_on_walking(rules, unit, Walk::from((u.x, u.y)))
    }

    fn go_on_walking(
        &mut self,
        rules: &Rules,
        unit: usize,
        mut walk: Walk,
    ) -> Option<&'static str> {
        let u = &self.units[unit];
        let id = u.id;
        // The original never asks about the 0x1c variant.
        let person = u.orders & 0x10 == 0
            && u.owner < 8
            && self.long_moves.asked & self.human_mask & (1 << u.owner) != 0;
        let end = self.walk_goto(rules, unit, &mut walk, &mut |step| {
            if person && step.asks {
                Answer::Ask
            } else {
                goes_on(&step)
            }
        });
        if end == WalkEnd::Asked {
            self.long_moves.waiting = Some(Box::new(Waiting {
                unit,
                id,
                way: Way::GoTo(walk),
                pass: None,
            }));
        }
        match end {
            WalkEnd::Refused(why) => Some(why),
            _ => None,
        }
    }

    /// Have an automated unit work ([`WorldState::work_automated`]); the box it stops at waits here.
    pub(crate) fn let_unit_work(
        &mut self,
        rules: &Rules,
        civ: u8,
        unit: usize,
        chosen: bool,
        from: Option<Rounds>,
    ) {
        let id = self.units[unit].id;
        if let Work::Asks(at) = self.work_automated(rules, None, civ, unit, chosen, from) {
            self.long_moves.waiting = Some(Box::new(Waiting {
                unit,
                id,
                way: Way::Automated(at),
                pass: None,
            }));
        }
    }

    /// Whether a Go To of the person of `civ` asks the live units.
    pub(crate) fn asks_live_units(&self, civ: u8) -> bool {
        civ < 8 && self.long_moves.live_units & self.human_mask & (1 << civ) != 0
    }

    /// `ask` with every tile's unit bit and owner as the live units have them, when the person of
    /// `civ` plays so; the stored ones are put back. Writing them for good would change every
    /// fingerprint.
    pub(crate) fn with_live_units<T>(&mut self, civ: u8, ask: impl FnOnce(&Self) -> T) -> T {
        if !self.asks_live_units(civ) {
            return ask(self);
        }
        let kept = (self.map.improvements.clone(), self.map.owner.clone());
        self.show_live_units();
        let answer = ask(self);
        (self.map.improvements, self.map.owner) = kept;
        answer
    }

    /// Make every tile's unit bit and owner those of the live units.
    pub(crate) fn show_live_units(&mut self) {
        const UNITS_HERE: u8 = 1;
        for bits in &mut self.map.improvements {
            *bits &= !UNITS_HERE;
        }
        for u in self.units.iter().filter(|u| u.id != 0) {
            if let Some(tile) = self.map.stored_index(u.x, u.y) {
                self.map.improvements[tile] |= UNITS_HERE;
                self.map.owner[tile] = self.map.owner[tile] & 0xF0 | u.owner;
            }
        }
    }

    /// Whether the person of `civ` is asked "Continue moving unit?".
    pub(crate) fn asks_long_moves(&self, civ: u8) -> bool {
        civ < 8 && self.long_moves.asked & (1 << civ) != 0
    }

    /// The unit of `civ` whose walk waits for the answer: its slot and id.
    pub(crate) fn long_move_question(&self, civ: u8) -> Option<(usize, u32)> {
        let w = self.long_moves.waiting.as_ref()?;
        let u = self.units.get(w.unit)?;
        (u.id != 0 && u.id == w.id && u.owner == civ).then_some((w.unit, w.id))
    }

    /// The turn's order pass stops at a question and goes on from `next` after the
    /// answer. False when nothing waits.
    pub(crate) fn hold_order_pass(&mut self, next: usize) -> bool {
        match &mut self.long_moves.waiting {
            Some(w) => {
                w.pass = Some(next);
                true
            }
            None => false,
        }
    }

    /// The answer to the box: "Yes" walks on with a new count, anything else clears the
    /// orders (`0x550d73`). Then the turn's order pass goes on, if it was held.
    fn answer_long_move(&mut self, rules: &Rules, civ: u8, yes: bool) {
        let Some(w) = self.long_moves.waiting.take() else {
            return;
        };
        match w.way {
            Way::GoTo(_) if !yes => self.units[w.unit].orders = NONE,
            Way::GoTo(walk) => {
                if !self.goto_step_done(w.unit) {
                    self.go_on_walking(rules, w.unit, walk);
                }
            }
            Way::Automated(at) => {
                if !yes {
                    self.stop_automation(w.unit);
                }
                self.let_unit_work(rules, civ, w.unit, false, Some(at));
            }
        }
        if let Some(next) = w.pass {
            if !self.hold_order_pass(next) {
                self.run_order_pass(rules, civ, next);
            }
        }
    }

    /// The orders of a unit that has just moved; whether it has arrived.
    fn goto_step_done(&mut self, unit: usize) -> bool {
        let u = &self.units[unit];
        let at = (u.x, u.y);
        let journey = self.journey_of(unit);
        let arrived = Some(at) == u.goto && journey.is_none_or(|j| j.to == at);
        if arrived {
            self.journeys.remove(&unit);
        }
        let u = &mut self.units[unit];
        u.orders = step_orders(u.orders, StepOutcome::Moved { arrived });
        arrived
    }

    /// [`Self::advance_goto`], asking `answer` after every step.
    fn walk_goto(
        &mut self,
        rules: &Rules,
        unit: usize,
        walk: &mut Walk,
        answer: &mut dyn FnMut(WalkStep) -> Answer,
    ) -> WalkEnd {
        let civ = self.units[unit].owner;
        while let Some(u) = self.units.get(unit).filter(|u| u.id != 0) {
            if !is_goto(u.orders) || u.moves_left == 0 {
                break;
            }
            if u.goto.is_none() {
                self.units[unit].orders = NONE;
                break;
            }
            if self.go_through(rules, unit) {
                // On another map now, or without orders.
                (walk.cache, walk.regions) = (PathCache::default(), RegionCache::lazy());
                walk.last = None;
                continue;
            }
            let Some((x, y, direction)) =
                self.finder_step(rules, &mut walk.cache, &mut walk.regions, unit, walk.last)
            else {
                break;
            };
            // 0x54cf62: a caravan's step onto a city that takes the route at
            // once (a foreign city, a computer civ's) ends the walk there,
            // before any attack.
            if let Some(city) = self.caravan_route_on_step(rules, unit, (x, y)) {
                if self.establish_route(rules, civ, unit, city).is_err() {
                    self.units[unit].orders = NONE;
                }
                break;
            }
            // 0x54d0ef: a Diplomat's step onto a foreign city is a mission;
            // the walk stops before it, orders cleared (engine policy: the
            // player picks the mission with the next step).
            if self.diplomat_target(rules, unit, (x, y)).is_some() {
                self.units[unit].orders = NONE;
                break;
            }
            if self.at_a_foreign_city(rules, unit, (x, y)) {
                break;
            }
            // The search does not treat a foreign unit as a wall, and a Go To
            // never attacks: a step onto one is refused (engine policy).
            if self
                .units
                .iter()
                .any(|o| o.id != 0 && o.owner != civ && (o.x, o.y) == (x, y))
            {
                self.runs_into(rules, unit, (x, y));
                self.units[unit].orders = NONE;
                break;
            }
            // 0x54cf62: a caravan's step onto its Go To city meets the Caravan
            // Options menu before the step. The walk stops at the gate and
            // wakes the unit; the player's answer is the next command.
            if self.human_caravan_menu(rules, civ, unit, (x, y)).is_some() {
                self.units[unit].orders = NONE;
                break;
            }
            let out = self.step_unit(rules, unit, x, y);
            self.reveal(rules, civ);
            if out.exhausted {
                break;
            }
            if !out.moved {
                self.units[unit].orders = NONE;
                return if out.zone_refused {
                    WalkEnd::Refused(crate::movement::ZONE_REFUSED)
                } else if out.closed_refused {
                    WalkEnd::Refused(crate::movement::CLOSED_REFUSED)
                } else {
                    WalkEnd::Over
                };
            }
            let asks = walk.count.step(walk.last.replace(direction), direction);
            let Some(u) = self.units.get_mut(unit).filter(|u| u.id != 0) else {
                break;
            };
            walk.came_back |= !walk.been.insert((u.x, u.y));
            match answer(WalkStep {
                direction,
                asks,
                came_back: walk.came_back,
            }) {
                Answer::Yes => (),
                Answer::No => {
                    // 0x550d73: "No" clears the orders.
                    u.orders = NONE;
                    break;
                }
                Answer::Ask => return WalkEnd::Asked,
            }
            if self.goto_step_done(unit) {
                break;
            }
        }
        WalkEnd::Over
    }

    /// The step before the unit leads into a foreign city that nobody defends, or into an ally's: then the walk ends here, before
    /// the step ([`TAKES_TOWNS`]).
    fn at_a_foreign_city(&mut self, rules: &Rules, unit: usize, to: (u16, u16)) -> bool {
        if self.corrections & TAKES_TOWNS == 0 {
            return false;
        }
        let civ = self.units[unit].owner;
        let of_another = |c: &crate::City| (c.owner & 15) as u8 != civ;
        let Some(city) = self
            .city_at(to.0, to.1)
            .filter(|&c| of_another(&self.cities[c]))
        else {
            return false;
        };
        if self.allied_rest(rules, unit, to).is_some() {
            return true;
        }
        let guard = |u: &crate::Unit| u.id != 0 && u.owner != civ && (u.x, u.y) == to;
        if self.units.iter().any(guard) {
            return false;
        }
        let other = usize::from(self.cities[city].owner & 7);
        let treaty = self.diplomacy[usize::from(civ & 7)][other] & TREATIES != 0;
        let u = &self.units[unit];
        if treaty || self.non_capturing(rules, unit, to.0, to.1) {
            self.units[unit].orders = NONE;
        } else {
            self.at_gates.push((unit, u.id, city));
        }
        true
    }

    /// Whose Go To has come to an empty foreign city takes it now, as by the step of a person's hand. What the last of them came to.
    pub(crate) fn enter_cities(
        &mut self,
        rules: &Rules,
        mut events: Option<&mut crate::events::EventEngine>,
    ) -> Option<OrderResult> {
        let mut last = None;
        for (unit, id, city) in std::mem::take(&mut self.at_gates) {
            let Some(civ) = self.units.get(unit).filter(|u| u.id == id).map(|u| u.owner) else {
                continue;
            };
            let order = Order::OccupyCity { unit, city };
            let result = self.apply_order(rules, events.as_deref_mut(), civ, order);
            // Without the movement for the step it tries again next turn; and where another of ours was first it walks on into
            // what is our city now.
            let ours = (self.cities[city].owner & 15) as u8 == civ;
            let goes_on = match result {
                OrderResult::MovementExhausted => true,
                OrderResult::Rejected(_) => ours,
                _ => false,
            };
            if let Some(u) = self.units.get_mut(unit).filter(|u| u.id == id && !goes_on) {
                u.orders = NONE;
            }
            last = Some(result);
        }
        last
    }

    /// The Caravan Options menu a Go To walk of the own `unit` stopped at:
    /// the unit stands next to its destination city with its orders
    /// cleared, and the step would meet the menu. The city, its items and
    /// the destination tile.
    pub fn goto_caravan_gate(
        &self,
        rules: &Rules,
        civ: u8,
        unit: usize,
    ) -> Option<(usize, Vec<u8>, (u16, u16))> {
        let u = self
            .units
            .get(unit)
            .filter(|u| u.id != 0 && u.orders == NONE)?;
        let to = u.goto?;
        let next = NEIGHBOURS
            .iter()
            .any(|&(dx, dy)| self.offset_tile(u.x, u.y, dx, dy) == Some(to));
        if !next {
            return None;
        }
        let (city, items) = self.human_caravan_menu(rules, civ, unit, to)?;
        Some((city, items, to))
    }
}

impl crate::player::Game {
    /// From here on the person of `civ` is asked "Continue moving unit?". The log gets a
    /// line, so that a game without one replays by the automatic answer.
    pub(crate) fn ask_long_moves(&mut self, civ: u8) -> Result<(), &'static str> {
        if !self.begin_turn(civ) {
            return Err("no turn to play");
        }
        if self.world.asks_long_moves(civ) {
            return Err("already asked");
        }
        self.world.long_moves.asked |= 1 << civ;
        self.log_line(&format!("Q {} {civ} ask-long-moves", self.world.turn));
        Ok(())
    }

    /// From here on the Go To of the person of `civ` goes round the units that stand on the map now.
    /// The log gets a line, so that a game without one replays with the stored unit bits.
    pub(crate) fn ask_live_units(&mut self, civ: u8) -> Result<(), &'static str> {
        if !self.begin_turn(civ) {
            return Err("no turn to play");
        }
        if self.world.asks_live_units(civ) {
            return Err("already asked");
        }
        self.world.long_moves.live_units |= 1 << civ;
        self.log_line(&format!("Q {} {civ} live-units", self.world.turn));
        Ok(())
    }

    /// The person's answer to the box ([`WorldState::long_move_question`]).
    pub(crate) fn answer_long_move(&mut self, civ: u8, yes: bool) -> Result<(), &'static str> {
        if !self.begin_turn(civ) {
            return Err("no turn to play");
        }
        self.world
            .long_move_question(civ)
            .ok_or("no unit waits for that answer")?;
        self.world.answer_long_move(&self.rules, civ, yes);
        self.take_the_towns();
        let answer = if yes { "yes" } else { "no" };
        self.log_line(&format!("Q {} {civ} long-move {answer}", self.world.turn));
        self.check_endings();
        Ok(())
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    fn answer(yes: bool) -> Answer {
        if yes {
            Answer::Yes
        } else {
            Answer::No
        }
    }

    fn rules() -> Rules {
        tot_kit::parse_rules(
            "@COSMIC\n3\n\n@UNITS\n\
             Settlers,nil,0,1,0,0,1,1,1,3,0,5,nil,000000000000000\n\
             Warriors,nil,0,1,0,1,1,1,1,1,0,1,nil,000000000000000\n\
             Trireme,nil,2,3,0,1,1,1,1,4,2,4,nil,000000000000000\n\
             Caravan,nil,0,3,0,0,1,1,1,5,0,7,nil,000000000000000\n\n\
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

    /// Unit 0 becomes a Caravan (type 3) with its home in city slot 0, and
    /// civ 1 owns a city in slot 1 at (4,2) building a road and a city in
    /// slot 2 at (6,2) building the wonder `0x28`.
    fn caravan_world() -> WorldState {
        let mut w = world((2, 2));
        w.units[0].type_id = 3;
        w.units[0].home = 0;
        w.units[0].moves_left = 9;
        for c in &mut w.cities {
            c.city_id = 0;
        }
        for (slot, x, building) in [(0usize, 10u16, 0i8), (1, 4, 0), (2, 6, -0x28)] {
            let c = &mut w.cities[slot];
            (c.city_id, c.owner, c.x, c.y, c.building) = (700 + slot as u32, 1, x, 2, building);
            let i = w.map.stored_index(x, 2).unwrap();
            (w.map.improvements[i], w.map.owner[i]) = (0x02, 1);
        }
        w
    }

    /// `0x54cf62` asks the Caravan Options routine on every step: a Go To
    /// passes through an own city on the way and stops before its
    /// destination city, orders cleared, where the menu is asked.
    #[test]
    fn go_to_caravan_stops_at_its_destination_city_menu() {
        let rules = rules();
        let mut w = caravan_world();
        w.start_goto(&rules, 1, 0, (6, 2)).unwrap();
        let u = &w.units[0];
        assert_eq!((u.x, u.y, u.orders, u.goto), (4, 2, NONE, Some((6, 2))));
        assert!(u.moves_left > 0);
        let menu = vec![
            crate::caravan::KEEP_MOVING,
            crate::caravan::ESTABLISH_ROUTE,
            crate::caravan::HELP_WONDER,
        ];
        assert_eq!(w.goto_caravan_gate(&rules, 1, 0), Some((2, menu, (6, 2))));
        // Not another civ's unit, and not a unit that still walks.
        assert_eq!(w.goto_caravan_gate(&rules, 2, 0), None);
        w.units[0].orders = GOTO;
        assert_eq!(w.goto_caravan_gate(&rules, 1, 0), None);
        // Not a unit that is not next to its destination.
        w.units[0].orders = NONE;
        w.units[0].x = 2;
        assert_eq!(w.goto_caravan_gate(&rules, 1, 0), None);
    }

    /// Only "Keep moving" on the menu (the caravan's home city, no wonder):
    /// no box, and the Go To enters the city.
    #[test]
    fn go_to_caravan_enters_a_city_with_nothing_to_offer() {
        let rules = rules();
        let mut w = caravan_world();
        w.cities[2].building = 0;
        w.units[0].home = 2;
        w.start_goto(&rules, 1, 0, (6, 2)).unwrap();
        let u = &w.units[0];
        assert_eq!((u.x, u.y, u.orders), (6, 2, NONE));
        assert_eq!(w.goto_caravan_gate(&rules, 1, 0), None);
    }

    /// A unit of another role walks into its destination city.
    #[test]
    fn go_to_non_caravan_enters_its_destination_city() {
        let rules = rules();
        let mut w = caravan_world();
        w.units[0].type_id = 1;
        w.units[0].moves_left = 9;
        w.start_goto(&rules, 1, 0, (6, 2)).unwrap();
        assert_eq!((w.units[0].x, w.units[0].y), (6, 2));
    }

    /// The Warriors at (2, 2), and at (6, 2) a city of civ 2, whose word with civ 1 is `word`.
    fn before_a_town(word: u32, corrections: u64) -> WorldState {
        let mut w = caravan_world();
        (w.units[0].type_id, w.units[0].moves_left, w.units[0].damage) = (1, 3, 0);
        w.cities[1].city_id = 0;
        let between = w.map.stored_index(4, 2).unwrap();
        w.map.improvements[between] = 0;
        let (i, town) = (w.map.stored_index(6, 2).unwrap(), &mut w.cities[2]);
        (town.owner, town.size) = (2, 3);
        w.map.owner[i] = 2;
        w.diplomacy = Default::default();
        (w.diplomacy[1][2], w.diplomacy[2][1]) = (word, word);
        w.corrections = corrections;
        w.turn_begun = 0;
        w
    }

    /// One order a turn, and then the turns go by until the unit has no Go To left.
    fn go_there(w: &mut WorldState) -> Vec<OrderResult> {
        let rules = rules();
        let mut told = Vec::new();
        let to = Order::GoTo {
            unit: 0,
            to: (6, 2),
        };
        told.push(w.apply_order(&rules, None, 1, to));
        for _ in 0..4 {
            if w.units[0].id == 0 || !is_goto(w.units[0].orders) {
                break;
            }
            (w.turn_begun, w.units[0].moves_left) = (0, 3);
            let begun = w.begin_civ_turn(&rules, 1);
            assert!(begun);
            told.extend(w.enter_cities(&rules, None));
        }
        assert!(w.at_gates.is_empty());
        told
    }

    /// As the original does by the vectors of `goto_city_check.py`: it takes the empty city of an enemy, and rests at an ally's. Under a
    /// treaty the original asks; here the walk ends beside the city. Games recorded before go on as they went.
    #[test]
    fn go_to_takes_an_empty_enemy_city() {
        for word in [0, 0x2000, 0x1000] {
            let mut w = before_a_town(word, TAKES_TOWNS);
            let told = go_there(&mut w);
            assert!(
                matches!(told.last(), Some(OrderResult::Occupied { city: 2, .. })),
                "{word:#x}: {told:?}"
            );
            let u = &w.units[0];
            assert_eq!((u.x, u.y, u.orders), (6, 2, NONE));
            assert_eq!(w.cities[2].owner & 15, 1, "{word:#x}");
        }
        for word in [2, 4, 0x2004] {
            let mut w = before_a_town(word, TAKES_TOWNS);
            let told = go_there(&mut w);
            let u = &w.units[0];
            assert_eq!((u.x, u.y, u.orders), (4, 2, NONE), "{word:#x} {told:?}");
            assert_eq!(w.cities[2].owner & 15, 2);
            assert_eq!(w.diplomacy[1][2], word, "no treaty is broken");
        }
        // An older game: in the city, which stays the other's.
        let mut w = before_a_town(0, 0);
        go_there(&mut w);
        assert_eq!((w.units[0].x, w.units[0].y), (6, 2));
        assert_eq!(w.cities[2].owner & 15, 2);
    }

    /// Two come to the city in one turn: the first takes it, and the second walks in after it.
    #[test]
    fn two_go_into_one_city() {
        let rules = rules();
        let mut w = before_a_town(0, TAKES_TOWNS);
        let first = w.units[0].clone();
        w.units[1] = crate::Unit {
            id: first.id + 50,
            ..first
        };
        for u in &mut w.units[..2] {
            (u.x, u.y, u.orders, u.goto) = (4, 2, GOTO, Some((6, 2)));
        }
        for turn in 0..2 {
            w.turn_begun = 0;
            w.begin_civ_turn(&rules, 1);
            w.enter_cities(&rules, None);
            assert_eq!(w.cities[2].owner & 15, 1);
            let second = &w.units[1];
            assert_eq!(
                (second.x, is_goto(second.orders)),
                ([4, 6][turn], turn == 0)
            );
            w.units[1].moves_left = 3;
        }
    }

    #[test]
    fn go_to_rests_at_an_allys_city_and_enters_its_own() {
        for guarded in [false, true] {
            let mut w = before_a_town(8, TAKES_TOWNS);
            if guarded {
                let d = &mut w.units[1];
                (d.id, d.owner, d.type_id, d.x, d.y) = (77, 2, 1, 6, 2);
            }
            go_there(&mut w);
            let u = &w.units[0];
            assert_eq!(
                (u.x, u.y, u.orders, u.moves_left),
                (4, 2, NONE, 0),
                "{guarded}"
            );
            assert_eq!(w.cities[2].owner & 15, 2);
        }
        let mut w = before_a_town(0, TAKES_TOWNS);
        w.cities[2].owner = 1;
        go_there(&mut w);
        assert_eq!(
            (w.units[0].x, w.units[0].y, w.units[0].orders),
            (6, 2, NONE)
        );
        assert_eq!(w.cities[2].owner & 15, 1);
    }

    /// Engine policy, as before: a Go To attacks nobody, a city's defenders neither.
    #[test]
    fn go_to_stops_before_a_defended_city() {
        let mut w = before_a_town(0, TAKES_TOWNS);
        let d = &mut w.units[1];
        (d.id, d.owner, d.type_id, d.x, d.y, d.damage) = (77, 2, 1, 6, 2, 0);
        go_there(&mut w);
        assert_eq!((w.units[0].x, w.units[0].orders), (4, NONE));
        assert_eq!((w.units[1].id, w.units[1].damage), (77, 0));
        assert_eq!(w.cities[2].owner & 15, 2);
    }

    /// Every native context whose unit goes into or stays before the city, by its kind, treaty and answer.
    #[test]
    fn native_go_to_city_vectors() {
        let text = include_str!("../../../docs/evidence/goto-city-vectors.txt");
        let (mut taken, mut left, mut rested) = (0, 0, 0);
        for line in text.lines().filter(|l| !l.starts_with('#')) {
            let parts: Vec<Vec<&str>> = (line.split(" | "))
                .map(|p| p.split_whitespace().collect())
                .collect();
            // The Go To's unit move is the plain step's, and so is what comes of it.
            assert_eq!(parts[2], [format!("{}:3", parts[0][5])], "{line}");
            assert_eq!(parts[1][1..3], parts[3][1..3], "{line}");
            if parts[0][0] != "land-city-empty" {
                continue;
            }
            let word = u32::from_str_radix(&parts[0][2][2..], 16).unwrap();
            let mut w = before_a_town(word, TAKES_TOWNS);
            go_there(&mut w);
            let (owner, x) = (w.cities[2].owner & 15, w.units[0].x);
            if parts[3][1].contains("CAPTURE") && word & TREATIES == 0 {
                taken += 1;
                assert_eq!((owner, x), (1, 6), "{line}");
            } else {
                let rests = parts[3][1] == "ALLIEDREPAIR";
                *(if rests { &mut rested } else { &mut left }) += 1;
                assert_eq!((owner, x), (2, 4), "{line}");
            }
        }
        assert!(
            taken > 100 && left > 100 && rested > 100,
            "{taken} {left} {rested}"
        );
    }

    /// `0x54cf62` before the attack: a caravan stepping onto a foreign city
    /// takes the route at once, defenders or not, and is used up; the walk
    /// ends there and nothing is attacked (#566).
    #[test]
    fn go_to_caravan_takes_the_route_at_a_foreign_city() {
        let rules = rules();
        let mut w = caravan_world();
        w.cities[2].owner = 2;
        let d = &mut w.units[1];
        (d.id, d.owner, d.type_id, d.x, d.y, d.damage) = (77, 2, 1, 6, 2, 0);
        w.start_goto(&rules, 1, 0, (6, 2)).unwrap();
        assert_eq!(w.units[0].id, 0, "the caravan is used up");
        assert_eq!((w.units[1].id, w.units[1].damage), (77, 0), "no battle");
        assert!(
            w.cities[0].route_partners.contains(&2),
            "{:?}",
            w.cities[0].route_partners
        );
    }

    /// The move order asks the same check before its attack, rest and
    /// capture branches, and the treaty preview asks nothing for it.
    #[test]
    fn caravan_step_onto_a_foreign_or_computer_city_establishes_the_route() {
        use crate::player::{Order, OrderResult};
        let rules = rules();
        let mut w = caravan_world();
        (w.units[0].x, w.units[0].y) = (4, 2);
        w.cities[2].owner = 2;
        let d = &mut w.units[1];
        (d.id, d.owner, d.type_id, d.x, d.y) = (77, 2, 1, 6, 2);
        w.diplomacy[1][2] |= 0x04; // peace: an attack would ask first
        assert_eq!(w.caravan_route_on_step(&rules, 0, (6, 2)), Some(2));
        assert_eq!(w.step_incident(&rules, 0, (6, 2)), None);
        let r = w.apply_order(
            &rules,
            None,
            1,
            Order::Move {
                unit: 0,
                to: (6, 2),
            },
        );
        assert!(matches!(r, OrderResult::RouteEstablished(_)), "{r:?}");
        assert_eq!((w.units[0].id, w.units[1].id), (0, 77));

        // A human's own city: the menu, not the route; the step moves on.
        let mut w = caravan_world();
        (w.units[0].x, w.units[0].y) = (2, 2);
        assert_eq!(w.caravan_route_on_step(&rules, 0, (4, 2)), None);
        // A computer civ's caravan routes into its own city.
        w.human_mask = 0;
        assert_eq!(w.caravan_route_on_step(&rules, 0, (4, 2)), Some(1));
        // Not a unit of another role.
        w.units[0].type_id = 1;
        assert_eq!(w.caravan_route_on_step(&rules, 0, (4, 2)), None);
    }

    /// `0x54ccd3` comes first but never keeps a caravan from a city: the zone
    /// test `0x56b307` answers no on a city tile (`0x56b32f`; #803, the
    /// contexts of `tools/movement_step_check.py` with a city at the end of
    /// the step), with or without defenders.
    #[test]
    fn a_zone_of_control_never_keeps_a_caravan_from_a_city() {
        let rules = rules();
        let mut w = caravan_world();
        (w.units[0].x, w.units[0].y) = (4, 2);
        w.cities[2].owner = 2;
        assert_eq!(w.caravan_route_on_step(&rules, 0, (6, 2)), Some(2));
        // A zone at the start only is not enough.
        let e = &mut w.units[1];
        (e.id, e.owner, e.type_id, e.x, e.y) = (77, 2, 1, 2, 2);
        assert_eq!(w.caravan_route_on_step(&rules, 0, (6, 2)), Some(2));
        (w.units[1].x, w.units[1].y) = (5, 3);
        assert_eq!(w.caravan_route_on_step(&rules, 0, (6, 2)), Some(2));
        let extra = w.units[1].clone();
        w.units.push(extra);
        let d = &mut w.units[2];
        (d.id, d.owner, d.type_id, d.x, d.y) = (78, 2, 1, 6, 2);
        assert_eq!(w.caravan_route_on_step(&rules, 0, (6, 2)), Some(2));
    }

    /// A gate met at a later turn start only wakes the unit (engine policy).
    #[test]
    fn go_to_caravan_wakes_at_the_gate_on_a_later_turn() {
        let rules = rules();
        let mut w = caravan_world();
        w.units[0].moves_left = 3;
        w.start_goto(&rules, 1, 0, (6, 2)).unwrap();
        assert_eq!((w.units[0].x, w.units[0].orders), (4, GOTO));
        w.start_turn(&rules);
        w.turn_begun = 0;
        w.begin_civ_turn(&rules, 1);
        let u = &w.units[0];
        assert_eq!((u.x, u.y, u.orders), (4, 2, NONE));
        assert!(w.goto_caravan_gate(&rules, 1, 0).is_some());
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

    /// The units of a computer civ that an event has sent (MOVEUNIT) walk at its turn's start, in games that play the
    /// action; its garrisons stay.
    #[test]
    fn a_computers_sent_units_march_and_its_garrisons_stay() {
        let rules = rules();
        let sent = |corrections: u64, change: &dyn Fn(&mut WorldState)| {
            let mut w = world((2, 2));
            (w.human_mask, w.corrections) = (0, corrections);
            if corrections != 0 {
                w.sent = vec![(0, w.units[0].id)];
            }
            for c in &mut w.cities {
                c.city_id = 0;
            }
            (w.units[0].orders, w.units[0].goto) = (GOTO, Some((8, 2)));
            change(&mut w);
            for _ in 0..3 {
                w.start_turn(&rules);
                w.turn_begun = 0;
                w.begin_civ_turn(&rules, 1);
            }
            (w.units[0].x, w.units[0].orders)
        };
        let on = crate::air::SENT_UNITS;
        assert_eq!(sent(on, &|_| ()), (8, NONE));
        assert_eq!(sent(0, &|_| ()), (2, GOTO), "an older game");
        let other = |w: &mut WorldState| w.sent.clear();
        assert_eq!(sent(on, &other), (2, GOTO), "whom no event has sent");
        let another = |w: &mut WorldState| w.sent[0].1 += 1;
        assert_eq!(sent(on, &another), (2, GOTO), "a later unit in the slot");
        // The original's AI for another civ makes every correction hold ([`WorldState::corrected`]), but not this one.
        let beside = |w: &mut WorldState| {
            let mut ai = crate::native_ai::NativeAi::new(1);
            ai.civs = 1 << 2;
            w.native_ai = Some(Box::new(ai));
            assert!(w.corrected(on));
        };
        assert_eq!(sent(0, &beside), (2, GOTO), "beside the original's AI");
        assert_eq!(sent(on, &beside), (8, NONE));
        let city = |w: &mut WorldState, owner: u16| {
            let c = &mut w.cities[0];
            (c.city_id, c.x, c.y, c.owner, c.map_id) = (7, 2, 2, owner, 0);
        };
        assert_eq!(sent(on, &|w| city(w, 1)), (2, NONE), "a defender");
        // The Settlers are no defenders: they stay as the last of the city, and go when another holds it.
        let settlers = |w: &mut WorldState| {
            city(w, 1);
            w.units[0].type_id = 0;
        };
        assert_eq!(sent(on, &settlers), (2, NONE), "the last one");
        let relieved = |w: &mut WorldState| {
            settlers(w);
            let mut other = w.units[0].clone();
            (other.id, other.type_id, other.orders, other.goto) = (10, 1, NONE, None);
            w.units[1] = other;
        };
        assert_eq!(sent(on, &relieved), (8, NONE));
    }

    /// The first tile the finder names for unit 0 toward `target`.
    fn first_step(w: &mut WorldState, rules: &Rules, target: (u16, u16)) -> Option<(u16, u16)> {
        let u = &mut w.units[0];
        (u.orders, u.goto) = (GOTO, Some(target));
        let step = w.finder_step(
            rules,
            &mut PathCache::default(),
            &mut RegionCache::absent(),
            0,
            None,
        );
        step.map(|(x, y, _)| (x, y))
    }

    #[test]
    fn go_to_routes_across_the_seam() {
        let rules = rules();
        let mut w = world((2, 2));
        // The short way to column 14 runs west through the seam.
        assert_eq!(first_step(&mut w, &rules, (14, 2)), Some((0, 2)));
        w.game_flags |= crate::movement::GAME_FLAG_FLAT;
        assert_eq!(first_step(&mut w, &rules, (14, 2)), Some((4, 2)));
        w.game_flags &= !crate::movement::GAME_FLAG_FLAT;
    }

    /// The search does not treat a foreign unit as a wall, so a Go To step
    /// onto one is refused (never an attack) and the orders are cleared.
    #[test]
    fn go_to_never_attacks_a_foreign_unit() {
        let rules = rules();
        let mut w = world((2, 2));
        let enemy = &mut w.units[1];
        (enemy.id, enemy.owner, enemy.type_id, enemy.x, enemy.y) = (10, 2, 1, 4, 2);
        w.start_goto(&rules, 1, 0, (6, 2)).unwrap();
        assert_eq!((w.units[0].x, w.units[0].y), (2, 2));
        assert_eq!(w.units[0].orders, NONE);
        assert_eq!((w.units[1].id, w.units[1].damage), (10, 0));
    }

    /// The original's finder reads the true map, not the owner's explored
    /// tiles (a behaviour change from the old engine route): a Go To heads
    /// through ground the player has not seen.
    #[test]
    fn go_to_does_not_need_explored_ground() {
        let rules = rules();
        let mut w = world((2, 2));
        w.map.visible.fill(0);
        let origin = w.map.stored_index(2, 2).unwrap();
        w.map.visible[origin] = 0xff;
        w.start_goto(&rules, 1, 0, (8, 2)).unwrap();
        assert_eq!((w.units[0].x, w.units[0].y), (4, 2));
        assert_eq!(w.units[0].orders, GOTO);
    }

    /// No route and no greedy neighbour: the finder gives up. A human's unit
    /// keeps its movement (`0x48e615` spends it only for the AI or flag
    /// `0x8000`), the command is refused and the unit is left as it was.
    #[test]
    fn go_to_refuses_an_unreachable_destination() {
        let rules = rules();
        let mut w = world((2, 2));
        let (a, b) = (
            w.map.stored_index(2, 2).unwrap(),
            w.map.stored_index(8, 2).unwrap(),
        );
        w.map.terrain.fill(crate::movement::OCEAN_TERRAIN);
        (w.map.terrain[a], w.map.terrain[b]) = (2, 2);
        let before = (w.units[0].orders, w.units[0].goto, w.units[0].moves_left);
        assert_eq!(w.start_goto(&rules, 1, 0, (8, 2)), Err("no known route"));
        let u = &w.units[0];
        assert_eq!((u.orders, u.goto, u.moves_left), before);
        assert_eq!((u.x, u.y), (2, 2));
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
            if kind == "list" {
                continue; // replayed by goto_list::tests::native_g_list_vectors
            }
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

    /// A flat plain where Warriors stand at (2, 2) with nine thirds left and
    /// an enemy's at `enemy`, so that a Go To east along row 2 meets it.
    fn beside_an_enemy(enemy: (u16, u16)) -> WorldState {
        let mut w = world((2, 2));
        for i in 0..w.map.terrain.len() {
            // Only row 2 is land, and the enemy's own tile.
            w.map.terrain[i] = if i / 8 == 2 { 2 } else { 10 };
        }
        let i = w.map.stored_index(enemy.0, enemy.1).unwrap();
        w.map.terrain[i] = 2;
        w.units[0].moves_left = 9;
        let e = &mut w.units[1];
        (e.id, e.owner, e.type_id, e.x, e.y) = (77, 2, 1, enemy.0, enemy.1);
        (e.moves_left, e.orders) = (0, NONE);
        w
    }

    /// A Go To a zone of control stops: the walk ends before the refused step
    /// with the orders cleared and nothing spent on it (`0x54cdcc`, then
    /// `0x550e90`); one refused at its first step is no order at all.
    #[test]
    fn go_to_stops_at_a_zone_of_control() {
        let rules = rules();
        // The enemy at (5, 3) holds (4, 2) and (6, 2).
        let mut w = beside_an_enemy((5, 3));
        w.start_goto(&rules, 1, 0, (8, 2)).unwrap();
        let u = &w.units[0];
        assert_eq!((u.x, u.y, u.orders, u.moves_left), (4, 2, NONE, 6));
        // At (3, 3) it holds the start and (4, 2).
        let mut w = beside_an_enemy((3, 3));
        assert_eq!(
            w.start_goto(&rules, 1, 0, (8, 2)),
            Err(crate::movement::ZONE_REFUSED)
        );
        assert_eq!((w.units[0].x, w.units[0].moves_left), (2, 9));
    }

    /// A Go To step the unit cannot fully pay takes the partial-move roll;
    /// a failed one keeps the orders (`0x54ec2d` answers 1), so the walk goes
    /// on next turn.
    #[test]
    fn go_to_goes_on_after_a_failed_roll() {
        let rules = rules();
        let failing = |cost: u32, left: u32| {
            (1..)
                .find(|&s| crate::combat::CrtRand::new(s).rand() % cost >= left)
                .unwrap()
        };
        let mut w = world((2, 2));
        w.map.terrain.fill(4); // Hills: two points.
        w.units[0].moves_left = 1;
        w.combat_rng = crate::combat::CrtRand::new(failing(6, 1));
        w.start_goto(&rules, 1, 0, (6, 2)).unwrap();
        let u = &w.units[0];
        assert_eq!((u.x, u.moves_left, u.orders), (2, 0, GOTO));
        // A fresh turn's first step takes no roll.
        w.start_turn(&rules);
        w.turn_begun = 0;
        w.begin_civ_turn(&rules, 1);
        assert_eq!((w.units[0].x, w.units[0].orders), (4, GOTO));
    }

    /// Go To pays what its search counts: a road needs one at both ends, so
    /// the walk along an unbroken road takes nine tiles a turn.
    #[test]
    fn go_to_pays_what_its_search_counts() {
        let rules = rules();
        let mut w = world((2, 2));
        for x in [4u16, 6, 8] {
            let i = w.map.stored_index(x, 2).unwrap();
            w.map.road[i] = true;
            w.map.improvements[i] = 0x10;
        }
        w.units[0].moves_left = 5;
        w.start_goto(&rules, 1, 0, (8, 2)).unwrap();
        // Onto the road a full point, then a third a tile.
        assert_eq!((w.units[0].x, w.units[0].moves_left), (8, 0));
    }

    /// The probe's 50 x 34 world from its letters (`tools/goto_loop_check.py`), as
    /// `region::tests` numbers landmasses: the connected parts of land and of ocean.
    fn lettered(text: &str) -> WorldState {
        let (sw, sh) = (25usize, 34usize);
        let n = sw * sh;
        assert_eq!(text.len(), n);
        let mut w = world((2, 2));
        (w.map.stored_w, w.map.stored_h) = (sw, sh);
        let of = |f: fn(u8) -> u8| text.bytes().map(f).collect::<Vec<u8>>();
        w.map.terrain = of(|c| match c {
            b'o' => 10,
            b'h' | b's' | b'H' => 4,
            _ => 2,
        });
        w.map.improvements = of(|c| match c {
            b'G' | b'H' => 0x30,
            b'r' | b's' => 0x10,
            _ => 0,
        });
        w.map.road = w.map.improvements.iter().map(|b| b & 0x10 != 0).collect();
        w.map.rail = w.map.improvements.iter().map(|b| b & 0x20 != 0).collect();
        for v in [&mut w.map.site_bits, &mut w.map.fertility] {
            *v = vec![0; n];
        }
        w.map.landmass = vec![0; n];
        w.map.visible = vec![0xff; n];
        w.map.owner = vec![0x0f; n];
        w.map.river = vec![false; n];
        w.map.special = vec![false; n];
        w.map.landmass_values = vec![0; 256];
        w.map.huts_enabled = false;
        for k in &mut w.map.known_improvements {
            *k = vec![0; n];
        }
        let mut id = 0usize;
        for start in 0..n {
            if w.map.landmass[start] != 0 {
                continue;
            }
            id += 1;
            let mut open = vec![start];
            w.map.landmass[start] = (id % 250 + 1) as u8;
            while let Some(i) = open.pop() {
                let y = i / sw;
                let x = 2 * (i % sw) + y % 2;
                for (dx, dy) in NEIGHBOURS {
                    let Some((nx, ny)) = w.offset_tile(x as u16, y as u16, dx, dy) else {
                        continue;
                    };
                    let j = w.map.stored_index(nx, ny).unwrap();
                    if w.map.landmass[j] == 0
                        && (w.map.terrain[j] == 10) == (w.map.terrain[start] == 10)
                    {
                        w.map.landmass[j] = (id % 250 + 1) as u8;
                        open.push(j);
                    }
                }
            }
        }
        w
    }

    /// The probe's unit type 20, a land unit of `moves`, over the native terrain costs. Type 2, which
    /// the region distances walk with, is a copy of it there.
    fn walker(moves: u32) -> Rules {
        let like = |id: u8| format!("{id},0,0,{},0", 3 * moves);
        crate::pathfinder::tests::rules(&[&like(20), &like(2)])
    }

    fn pair(field: &str) -> (u16, u16) {
        let (x, y) = field.split_once(',').unwrap();
        (x.parse().unwrap(), y.parse().unwrap())
    }

    /// Unit 0 becomes the probe's walker, on Go To orders.
    fn on_the_way(w: &mut WorldState, from: (u16, u16), to: (u16, u16), left: u32) {
        let u = &mut w.units[0];
        (u.type_id, u.x, u.y, u.moves_left) = (20, from.0, from.1, left);
        (u.orders, u.goto) = (GOTO, Some(to));
    }

    /// #818: whole walks of the original's own turn, step for step: where the box comes up,
    /// what the answer does, and how the unit stands when it is over.
    #[test]
    fn native_go_to_loop_vectors() {
        let mut map = String::new();
        let (mut walks, mut asked, mut asked_in_circles) = (0, 0, 0);
        for line in include_str!("../../../docs/evidence/goto-loop-vectors.txt")
            .lines()
            .filter(|l| !l.starts_with('#'))
        {
            let f: Vec<&str> = line.split_whitespace().collect();
            if f[0] == "map" {
                map = f[2].to_string();
                continue;
            }
            let moves: u32 = f[2].parse().unwrap();
            let rules = walker(moves);
            let mut w = lettered(&map);
            let left = 3 * moves - f[3].parse::<u32>().unwrap();
            on_the_way(&mut w, pair(f[0]), pair(f[1]), left);
            w.combat_rng = crate::combat::CrtRand::new(f[4].parse().unwrap());
            let mut answers = f[5].bytes();
            let (mut steps, mut boxes, mut circles) = (String::new(), Vec::new(), false);
            let mut walk = Walk::from(pair(f[0]));
            w.walk_goto(&rules, 0, &mut walk, &mut |step| {
                steps += &step.direction.to_string();
                assert!(steps.len() < 1000, "no end: {line}");
                circles = step.came_back;
                if !step.asks {
                    return Answer::Yes;
                }
                boxes.push(steps.len().to_string());
                answer(answers.next() == Some(b'0'))
            });
            let or_none = |s: String| if s.is_empty() { "-".into() } else { s };
            let u = &w.units[0];
            let spent = 3 * moves - u.moves_left;
            assert_eq!(or_none(steps), f[6], "steps: {line}");
            assert_eq!(or_none(boxes.join("+")), f[7], "boxes: {line}");
            assert_eq!((u.x, u.y), pair(f[8]), "{line}");
            assert_eq!(spent, f[9].parse::<u32>().unwrap().min(3 * moves), "{line}");
            assert_eq!(format!("{:x}", u.orders), f[10], "{line}");
            assert_eq!(
                w.combat_rng.state(),
                f[12].parse::<u32>().unwrap(),
                "{line}"
            );
            walks += 1;
            asked += usize::from(f[7] != "-");
            asked_in_circles += usize::from(f[7] != "-" && circles);
        }
        // Both kinds of walk the box ends: in circles, and long without ever coming back.
        assert_eq!((walks, asked, asked_in_circles), (324, 57, 25));
    }

    /// #803: whole walks of the original's own turn among units of four civs that made ordinary steps
    /// first, step for step. The stored unit bits are those from before the steps, as in a game of ours.
    #[test]
    fn native_go_to_sees_the_live_units() {
        // Civ 2 at war with the person's civ 1, civ 3 at peace, civ 4 allied; all at war with each other.
        let words = [(2, 0x2001), (3, 0x2005), (4, 0x2009)];
        let (mut map, mut walks, mut stale_differs) = ("", 0, 0);
        let mut digest = 0xcbf2_9ce4_8422_2325_u64;
        for line in include_str!("../../../docs/evidence/goto-units-vectors.txt")
            .lines()
            .filter(|l| !l.starts_with('#'))
        {
            let f: Vec<&str> = line.split_whitespace().collect();
            if f[0] == "map" {
                map = f[1];
                continue;
            }
            let moves: u32 = f[2].parse().unwrap();
            let rules = walker(moves);
            let mut w = lettered(map);
            w.human_mask = 1 << 1;
            w.diplomacy = [[0x2001; 8]; 8];
            for (other, word) in words {
                (w.diplomacy[1][other], w.diplomacy[other][1]) = (word, word);
            }
            if f[3] == "1" {
                w.map.visible.iter_mut().for_each(|v| *v &= !(1 << 1));
            }
            w.combat_rng = crate::combat::CrtRand::new(f[4].parse().unwrap());
            let first = w.units[0].clone();
            w.units.clear();
            for (i, at) in f[0].split('+').enumerate() {
                let n: Vec<u16> = at.split(',').map(|n| n.parse().unwrap()).collect();
                let mut u = first.clone();
                (u.id, u.type_id, u.x, u.y) = (i as u32 + 1, 20, n[0], n[1]);
                (u.owner, u.moves_left) = (n[2] as u8, 3 * moves);
                u.orders = crate::unit_orders::FORTIFIED;
                w.units.push(u);
            }
            w.show_live_units();
            for step in f[5].split('+').filter(|s| *s != "-") {
                let (i, d) = pair(step);
                let (u, (dx, dy)) = (&w.units[usize::from(i)], NEIGHBOURS[usize::from(d)]);
                let (x, y) = w.offset_tile(u.x, u.y, dx, dy).unwrap();
                w.step_unit(&rules, usize::from(i), x, y);
                w.units[usize::from(i)].orders = crate::unit_orders::FORTIFIED;
            }
            let places: Vec<String> = w.units.iter().map(|u| format!("{},{}", u.x, u.y)).collect();
            assert_eq!(places.join("+"), f[6], "after the steps: {line}");
            // The original's spent byte counts past the allowance.
            let native: Vec<String> = f[7]
                .split('+')
                .map(|turn| {
                    let mut t: Vec<String> = turn.split(',').map(String::from).collect();
                    t[3] = t[3].parse::<u32>().unwrap().min(3 * moves).to_string();
                    t.join(",")
                })
                .collect();
            let native = native.join("+");
            let walk_turns = |w: &mut WorldState| -> String {
                let mut turns = Vec::new();
                for _ in f[7].split('+') {
                    (w.units[0].orders, w.units[0].goto) = (GOTO, Some(pair(f[1])));
                    w.units[0].moves_left = 3 * moves;
                    let mut steps = String::new();
                    let mut walk = Walk::from((w.units[0].x, w.units[0].y));
                    w.walk_goto(&rules, 0, &mut walk, &mut |step| {
                        assert!(!step.asks, "{line}");
                        steps += &step.direction.to_string();
                        Answer::Yes
                    });
                    let u = &w.units[0];
                    let steps = if steps.is_empty() { "-" } else { &steps };
                    let spent = 3 * moves - u.moves_left;
                    turns.push(format!("{steps},{},{},{spent},{:x}", u.x, u.y, u.orders));
                }
                turns.join("+")
            };
            let mut old = w.clone();
            w.long_moves.live_units = 1 << 1;
            let bits = (w.map.improvements.clone(), w.map.owner.clone());
            assert_eq!(walk_turns(&mut w), native, "{line}");
            assert_eq!(w.combat_rng.state().to_string(), f[8], "{line}");
            // What the map stores is as an unasked game has it, but for the owner of an entered tile.
            assert_eq!(w.map.improvements, bits.0, "{line}");
            let changed = (0..bits.1.len()).filter(|&i| w.map.owner[i] != bits.1[i]);
            assert!(changed.into_iter().all(|i| w.map.owner[i] == 1), "{line}");
            walks += 1;
            if walks % 4 == 0 {
                // A game that has not asked: the search reads the bits from before the steps.
                let turns = walk_turns(&mut old);
                stale_differs += usize::from(turns != native);
                for byte in turns.bytes() {
                    digest = (digest ^ u64::from(byte)).wrapping_mul(0x100_0000_01b3);
                }
            }
        }
        assert_eq!((walks, stale_differs), (1000, 34));
        // Taken from the code before there was `Command::LiveUnits`: such a game walks as it did.
        assert_eq!(digest, 5_763_134_206_368_566_765);
    }

    /// The same walks with the person asked: each stops at the box with its orders kept, and with the
    /// probe's answers ends as the original's did, every box counted (native: the same vectors).
    #[test]
    fn a_person_is_asked_where_the_original_asks() {
        in_time("a walk that asks", || {
            let mut map = "";
            let (mut asked, mut walked_on, mut refused) = (0, 0, 0);
            for line in include_str!("../../../docs/evidence/goto-loop-vectors.txt")
                .lines()
                .filter(|l| !l.starts_with('#'))
            {
                let f: Vec<&str> = line.split_whitespace().collect();
                if f[0] == "map" {
                    map = f[2];
                    continue;
                }
                let moves: u32 = f[2].parse().unwrap();
                let rules = walker(moves);
                let mut w = lettered(map);
                on_the_way(
                    &mut w,
                    pair(f[0]),
                    pair(f[1]),
                    3 * moves - f[3].parse::<u32>().unwrap(),
                );
                w.combat_rng = crate::combat::CrtRand::new(f[4].parse().unwrap());
                w.long_moves.asked = 1 << w.units[0].owner;
                w.human_mask = w.long_moves.asked;
                let (civ, mut answers, mut boxes) = (w.units[0].owner, f[5].bytes(), 0);
                w.advance_goto(&rules, 0);
                while let Some((unit, _)) = w.long_move_question(civ) {
                    boxes += 1;
                    assert_eq!((unit, w.units[0].orders), (0, GOTO), "{line}");
                    let yes = answers.next() == Some(b'0');
                    w.answer_long_move(&rules, civ, yes);
                    walked_on += usize::from(yes);
                    refused += usize::from(!yes);
                    assert!(boxes < 50, "{line}");
                }
                let native = f[7].split('+').filter(|b| *b != "-").count();
                assert_eq!(boxes, native, "boxes: {line}");
                let u = &w.units[0];
                assert_eq!((u.x, u.y), pair(f[8]), "{line}");
                assert_eq!(
                    3 * moves - u.moves_left,
                    f[9].parse::<u32>().unwrap().min(3 * moves),
                    "{line}"
                );
                assert_eq!(format!("{:x}", u.orders), f[10], "{line}");
                assert_eq!(w.combat_rng.state().to_string(), f[12], "{line}");
                asked += usize::from(boxes > 0);
            }
            assert_eq!(asked, 57);
            assert!(walked_on >= 20 && refused >= 20, "{walked_on} {refused}");
        });
    }

    /// At a turn's start the units after the walk wait behind the box, and go on after the answer;
    /// the `0x1c` variant and a civ whose person is not asked keep the automatic answer.
    #[test]
    fn the_turns_order_pass_waits_behind_the_box() {
        in_time("an order pass that asks", || {
            let (map, f) = native_loops(2).swap_remove(0);
            let moves: u32 = f[2].parse().unwrap();
            let rules = walker(moves);
            let ready = |asked: bool, orders: u8| {
                let mut w = lettered(&map);
                on_the_way(&mut w, pair(&f[0]), pair(&f[1]), 3 * moves);
                w.units[0].orders = orders;
                let civ = w.units[0].owner;
                w.human_mask = 1 << civ;
                w.long_moves.asked = u8::from(asked) << civ;
                let mut second = w.units[0].clone();
                (second.id, second.orders) = (w.units[0].id + 1, crate::unit_orders::FORTIFYING);
                w.units.push(second);
                assert!(w.begin_civ_turn(&rules, civ));
                (w, civ)
            };
            let last = |w: &WorldState| w.units.last().unwrap().orders;
            for orders in [GOTO, 0x1c] {
                let (w, civ) = ready(false, orders);
                assert_eq!((w.long_move_question(civ), w.units[0].orders), (None, NONE));
                assert_eq!(last(&w), crate::unit_orders::FORTIFIED);
            }
            let (w, civ) = ready(true, 0x1c);
            assert_eq!((w.long_move_question(civ), w.units[0].orders), (None, NONE));
            let (mut w, civ) = ready(true, GOTO);
            for _ in 0..20 {
                assert!(w.long_move_question(civ).is_some());
                assert_eq!(last(&w), crate::unit_orders::FORTIFYING, "it waits");
                w.answer_long_move(&rules, civ, true);
            }
            w.answer_long_move(&rules, civ, false);
            assert_eq!((w.long_move_question(civ), w.units[0].orders), (None, NONE));
            assert!(w.units[0].moves_left > 0);
            assert_eq!(last(&w), crate::unit_orders::FORTIFIED);
        });
    }

    /// Run `work` on a thread of its own and fail if it is not done in time: a walk without end must
    /// fail its test, not hang the suite (#818).
    pub(crate) fn in_time<T: Send + 'static>(
        what: &str,
        work: impl FnOnce() -> T + Send + 'static,
    ) -> T {
        let (done, wait) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            let _ = done.send(work());
        });
        wait.recv_timeout(std::time::Duration::from_secs(120))
            .unwrap_or_else(|e| panic!("{what}: {e}"))
    }

    /// The probe's walks whose loop has `tiles` tiles: the map, and the start of the line.
    fn native_loops(tiles: usize) -> Vec<(String, Vec<String>)> {
        let mut map = "";
        let mut found = Vec::new();
        for line in include_str!("../../../docs/evidence/goto-loop-vectors.txt")
            .lines()
            .filter(|l| !l.starts_with('#'))
        {
            let f: Vec<&str> = line.split_whitespace().collect();
            if f[0] == "map" {
                map = f[2];
            } else if f[7] != "-" && f[6].len() > 2 * tiles {
                let (steps, n) = (f[6].as_bytes(), f[6].len());
                let period = (2..=n / 2).find(|p| steps[n - p..] == steps[n - 2 * p..n - p]);
                let round = |axis: fn((i32, i32)) -> i32| -> i32 {
                    let d = |c: &u8| axis(NEIGHBOURS[usize::from(c - b'0')]);
                    steps[n - tiles..].iter().map(d).sum()
                };
                if period == Some(tiles) && round(|d| d.0) == 0 && round(|d| d.1) == 0 {
                    found.push((map.to_string(), f.iter().map(|s| s.to_string()).collect()));
                }
            }
        }
        found
    }

    /// #818, the two-tile case and longer railroad loops, as the game meets them: a person's order,
    /// and the order kept at the next turn's start. Both ended never before.
    #[test]
    fn a_persons_go_to_round_a_railroad_loop_ends() {
        for tiles in [2, 3, 4, 8] {
            let loops = native_loops(tiles);
            assert!(!loops.is_empty(), "{tiles}");
            for (map, f) in loops {
                let what = format!("{tiles} tiles: {}", f.join(" "));
                in_time(&what.clone(), move || {
                    let moves = f[2].parse().unwrap();
                    let (rules, to) = (walker(moves), pair(&f[1]));
                    let mut ordered = lettered(&map);
                    on_the_way(&mut ordered, pair(&f[0]), to, 3 * moves);
                    let mut kept = ordered.clone();
                    ordered.units[0].orders = NONE;
                    ordered.start_goto(&rules, 1, 0, to).unwrap();
                    assert!(kept.begin_civ_turn(&rules, 1));
                    for w in [&ordered, &kept] {
                        let u = &w.units[0];
                        // Over, and the unit asks for orders with what it has left.
                        assert_eq!((u.orders, u.goto), (NONE, Some(to)), "{what}");
                        assert!(u.moves_left > 0 && (u.x, u.y) != to, "{what}");
                    }
                    assert_eq!(ordered.units[0].x, kept.units[0].x);
                });
            }
        }
    }

    /// The bound itself, on every walk of the probe: a walk goes on past the box while each tile is new,
    /// and ends at the first box after it came back to one.
    #[test]
    fn a_go_to_is_never_longer_than_the_map() {
        let mut map = "";
        let (mut past_the_box, mut in_circles) = (0, 0);
        for line in include_str!("../../../docs/evidence/goto-loop-vectors.txt")
            .lines()
            .filter(|l| !l.starts_with('#'))
        {
            let f: Vec<&str> = line.split_whitespace().collect();
            if f[0] == "map" {
                map = f[2];
                continue;
            }
            let moves: u32 = f[2].parse().unwrap();
            let rules = walker(moves);
            let mut w = lettered(map);
            on_the_way(&mut w, pair(f[0]), pair(f[1]), 3 * moves);
            let (mut steps, mut boxes, mut over) = (0u32, 0, false);
            let mut walk = Walk::from(pair(f[0]));
            w.walk_goto(&rules, 0, &mut walk, &mut |step| {
                steps += 1;
                assert!(!over && steps <= 850 + LONG_MOVE, "{line}");
                boxes += u32::from(step.asks);
                over = step.asks && step.came_back;
                goes_on(&step)
            });
            past_the_box += usize::from(boxes > 0 && !over && steps > LONG_MOVE);
            in_circles += usize::from(over);
            assert!(!over || w.units[0].orders == NONE, "{line}");
        }
        assert!(past_the_box >= 20 && in_circles >= 20);
    }

    /// Nobody asked: whole walks by the automatic answer end as they did before there was a box, so
    /// a game recorded then replays to the same world. The digest was taken from the code before it.
    #[test]
    fn the_automatic_answer_is_what_it_was() {
        in_time("a walk that answers itself", || {
            let (mut map, mut digest) = ("", 0xcbf2_9ce4_8422_2325_u64);
            for line in include_str!("../../../docs/evidence/goto-loop-vectors.txt")
                .lines()
                .filter(|l| !l.starts_with('#'))
            {
                let f: Vec<&str> = line.split_whitespace().collect();
                if f[0] == "map" {
                    map = f[2];
                    continue;
                }
                let moves: u32 = f[2].parse().unwrap();
                let mut w = lettered(map);
                on_the_way(&mut w, pair(f[0]), pair(f[1]), 3 * moves);
                w.combat_rng = crate::combat::CrtRand::new(f[4].parse().unwrap());
                w.human_mask = 1 << w.units[0].owner;
                w.advance_goto(&walker(moves), 0);
                digest = (digest ^ w.checksum() ^ u64::from(w.combat_rng.state()))
                    .wrapping_mul(0x100_0000_01b3);
            }
            assert_eq!(digest, 9_284_942_843_188_585_646);
        });
    }

    /// The count alone: a step, a step straight back, and the box at 48.
    #[test]
    fn the_box_comes_at_forty_eight() {
        let boxes = |steps: &[u8]| -> Vec<usize> {
            let (mut count, mut last) = (StepCount::default(), None);
            let asks = |(i, &d): (usize, &u8)| count.step(last.replace(d), d).then_some(i + 1);
            steps.iter().enumerate().filter_map(asks).collect()
        };
        assert_eq!(boxes(&[1; 100]), [48, 96]);
        assert_eq!(boxes(&[7, 3, 7, 3, 7, 3, 7]), [4, 7]);
        assert_eq!(
            boxes(&[0, 2, 4, 6].repeat(12)),
            [48],
            "round a square is not straight back"
        );
    }

    /// A computer civ's unit goes round the same loops: its unit loop spends the movement after the
    /// twenty-first run (native: `goto-loop.json`, `computer`), and `builtin-1` walks no Go To at all.
    #[test]
    fn a_computer_units_go_to_round_a_railroad_loop_ends() {
        for tiles in [2, 3, 8] {
            let (map, f) = native_loops(tiles).swap_remove(0);
            in_time("a computer civ's turn", move || {
                let moves = f[2].parse().unwrap();
                let (rules, from) = (walker(moves), pair(&f[0]));
                let mut w = lettered(&map);
                on_the_way(&mut w, from, pair(&f[1]), 3 * moves);
                w.units[0].owner = 2;
                w.begin_civ_turn(&rules, 2);
                assert_eq!((w.units[0].x, w.units[0].y), from);
                let mut visits = 0;
                while w.run_unit_ai(&rules, None, 2) != crate::player::OrderResult::UnitAiDone {
                    visits += 1;
                    assert!(visits < 3);
                }
                assert_eq!((visits, w.units[0].moves_left), (1, 0), "{f:?}");
            });
        }
    }

    /// #818 as it was found: in Constantine the person's unit 180 has a standing Go To over railroads, and
    /// civ 5's turn 4 never began. Only the person's turns run here (the opponents take minutes in a debug
    /// build). Skips without the installation.
    #[test]
    fn constantines_standing_go_to_ends() {
        let Some(home) = std::env::var_os("CIVTOT_HOME") else {
            eprintln!("skipping: CIVTOT_HOME not set");
            return;
        };
        in_time("Const.scn", move || {
            let folder = std::path::Path::new(&home).join("Scenario/ToT_Constantine");
            let read = |name: &str| std::fs::read(folder.join(name)).unwrap();
            let rules = tot_kit::parse_rules(&tot_kit::latin1(&read("Rules.txt")));
            let mut w = crate::boot(&tot_kit::parse_sav(&read("Const.scn")).unwrap(), 1);
            w.human_mask = 1 << 5;
            let u = &w.units[180];
            assert_eq!((u.owner, u.orders, u.goto), (5, GOTO, Some((134, 84))));
            for _ in 0..8 {
                w.start_turn(&rules);
                w.turn_begun = 0;
                assert!(w.begin_civ_turn(&rules, 5));
            }
            assert_eq!(w.units[180].orders, NONE);
        });
    }
}
