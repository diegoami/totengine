//! The rest of the original's turn-start strategy pass `0x505df1(civ)` (track E5, #117): what comes before the tables of
//! [`crate::strategy_tables`] and what comes after them, from the unpatched `civ2.bak` executed by `tools/strategy_missions_check.py`
//! (evidence `strategy-missions.md`).
//!
//! 1. *drops* (`0x505df1..0x5063c6`, [`WorldState::strategy_drops`]): for each empty city of a civ at war with a computer civ that
//!    knows how to build type 13 (Paratroopers) and counted one in its last pass, an own city within the paradrop range of it gets a unit that
//!    can paradrop, taken from an own city too far from the target but within the range of the first. The unit's movement is spent.
//! 2. *stance* (`0x50840f..0x508595`): a computer civ without settlers and cities is destroyed (`0x48bb52`, reported); every eighth
//!    turn it chooses a government (`0x528781`, ported down to the change itself `0x52588e`, reported). Then the weights of the 48 AI
//!    notes: an eighth of the military units, 3 to 99, twice that for a note of kind 0.
//! 3. *missions* (`0x508595..0x50996c`): the units, last slot first. A few old ones are upgraded in a fortress or disbanded; the others
//!    take the best AI note of their role and get go-to orders (mission `0x31`) to it, or orders `0x10` when they stand on it.
//! 4. *close* (`0x50996c..0x509a4c`): two city flags, then the AI notes grow old (`0x479d36`): a note no longer positive is dropped,
//!    the others turn negative, and the plan notes are written as AI notes again.
//!
//! The barbarians (civ 0) skip parts 2 and 3. Parts 2 to 4 are [`WorldState::strategy_missions`]. The policy `original-units-1` calls
//! both ([`crate::native_ai`]). The one draw is the CRT `rand()`, in a branch for one scenario only.
//!
//! Engine policy and limits: one map, no network game, a road multiplier of 3. A tile's units are asked through `unit_owner_at`.

use crate::ai_ferry::notes::plan_note;
use crate::ai_ferry::AiSlot;
use crate::placement::diamond_distance;
use crate::site::SiteMap;
use crate::strategy_tables::{CivTables, UnitMarks, EXPAND, MARK_80, MARK_FOUNDER};
use crate::WorldState;
use tot_kit::Rules;

/// The unit type whose advance and count open the drops.
const PARATROOPERS: usize = 13;
/// The unit type (Bomber) whose attack an aircraft needs to answer notes that are not of its role.
const BOMBER: usize = 28;
const WARRIORS: u8 = 2;
/// Types the scenario branch moves.
const SCENARIO_TYPES: [u8; 2] = [10, 22];

/// Orders 4 to 15, but for go-to, are jobs.
const FIRST_JOB: i32 = 4;
const GOTO: u8 = 0x0C;
const SLEEP: u8 = 3;
const ALERT: u8 = 0x10;
const NO_ORDERS: u8 = 0xFF;
/// Mission bytes (`+0x0e`).
const NO_MISSION: u8 = 0x3F;
const TO_NOTE: u8 = 0x31;
const MISSILE: u8 = 0x21;
const LEFT_ALONE: u8 = 0x37;

const DEFENDER: i32 = 1;
const NAVAL: i32 = 2;
const SETTLER: i32 = 5;
const CARAVAN: i32 = 7;
const NAVAL_SPECIAL: i32 = 0x12;
const FOUNDER: i32 = 0x15;
const AIR: i32 = 1;

/// Unit type flags (`+4`).
const PARADROPS: u32 = 0x100;
const FLAG_4000: u32 = 0x4000;
const WAR: u32 = 0x2000;
/// City flags the close part clears.
const CITY_200: u32 = 0x200;
const CITY_400: u32 = 0x400;
/// The mark of a landmass where the civ is threatened.
const THREATENED: u8 = 0x10;

/// What the pass reads besides the world and its own state.
#[derive(Debug, Clone, Copy)]
pub struct MissionInputs {
    pub civ: usize,
    /// The byte `0x607655`, the civ whose turn it is: plan notes of kinds 2 and 3 send units only for this one.
    pub active: i32,
    /// `0x67a6e0`, the civ on screen: a unit it sees is disbanded where it could be upgraded.
    pub viewer: usize,
    /// The byte `0x607653`, a person's civ: its number of advances bounds the choice of a government.
    pub player: usize,
    /// [`crate::strategy_tables::StrategyReport::settlers`].
    pub settlers: i32,
}

/// The state the pass keeps between turns and the world does not hold (decision 0010, "The new block").
#[derive(Debug)]
pub struct MissionState<'a> {
    pub tables: &'a mut [CivTables; 8],
    /// `0x5f7532`: the civ's plan notes.
    pub plan: &'a mut [AiSlot; 16],
    /// By unit slot; of word `+6` the pass also reads and writes bits 1 and 2. Bits `0x2000` and `0x8000` are the world's
    /// (`Unit::veteran`, `Unit::automated`).
    pub marks: &'a mut Vec<UnitMarks>,
    /// Byte `+0x0e` by unit slot.
    pub missions: &'a mut Vec<u8>,
    /// `0x5f7372`: how the civ likes each government, 0 to 6. Written by the civ's city pass (`0x4709d1`).
    pub governments: &'a mut [i16; 7],
}

/// What the original does in the middle of the pass and this port leaves to its caller.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MissionCall {
    /// `0x48bb52(civ, by)`: the civ has no cities and no settlers. `by` is 0 before the missions, -1 when its last settler was disbanded.
    Destroyed { by: i32 },
    /// `0x52588e(civ, government)`: the civ chose this government, maybe the one it has.
    Government(u8),
}

/// The caller's side of a [`MissionCall`]. It may change the world and the state; what it adds to the world's units it must add to
/// the marks and missions.
pub type Calls<'c> = dyn FnMut(&mut WorldState, &mut MissionState, MissionCall) + 'c;

/// What the missions did besides the state.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct MissionReport {
    /// Units that got go-to orders, in order; one can be there twice.
    pub sent: Vec<usize>,
    /// Units disbanded for their age.
    pub disbanded: Vec<usize>,
    /// Units upgraded, with their old type.
    pub upgraded: Vec<(usize, u8)>,
}

/// The frame variables that pass from part to part.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Frame {
    /// `-0x884`.
    human: bool,
    /// `-0x958`: an eighth of the military units, 3 to 99.
    base: i32,
    /// `-0x944`: per AI note, `base` (twice for kind 0) and one more for each unit sent.
    loads: [i32; 48],
    /// `-0x85c`: civ 3 of the one scenario with bit `0x8000`.
    scenario: bool,
}

/// A unit type's row, as the original's signed bytes.
#[derive(Debug, Clone, Copy)]
struct TypeRow {
    domain: i32,
    moves: i32,
    range: i32,
    attack: i32,
    cost: i32,
    role: i32,
    flags: u32,
    /// The advances that end and begin it: -1 for `nil`, -2 for `no`.
    until: i32,
    prereq: i32,
    civs: u8,
}

fn type_rows(rules: &Rules) -> Vec<TypeRow> {
    let byte = |v: Option<u32>| i32::from(v.unwrap_or(0) as u8 as i8);
    let advance = |raw: Option<&str>| match raw {
        None | Some("nil") | Some("") => -1,
        Some(raw) => rules.advance_slot(raw).map_or(-2, |slot| slot as i32),
    };
    let count = rules.section("UNITS").map_or(0, |s| s.rows.len());
    (0..count)
        .map(|t| TypeRow {
            domain: byte(rules.unit_domain(t).map(u32::from)),
            moves: byte(rules.unit_move(t)),
            range: byte(rules.unit_range(t)),
            attack: byte(rules.unit_attack(t)),
            cost: byte(rules.unit_cost(t)),
            role: byte(rules.unit_role(t).map(u32::from)),
            flags: rules.unit_flags(t).unwrap_or(0),
            until: advance(rules.unit_until_raw(t)),
            prereq: advance(rules.unit_prereq_raw(t)),
            civs: rules.unit_civ_mask(t),
        })
        .collect()
}

/// `0x49c820`.
fn knows(w: &WorldState, civ: usize, advance: i32) -> bool {
    match usize::try_from(advance) {
        Err(_) => advance != -2,
        Ok(id) => w.knows_advance_native(civ as u8, id),
    }
}

fn unit_at(w: &WorldState, u: usize) -> (i32, i32) {
    let unit = &w.units[u];
    (i32::from(unit.x as i16), i32::from(unit.y as i16))
}

/// `0x57054f` is below 0: nobody's unit stands there.
fn empty(w: &WorldState, (x, y): (u16, u16)) -> bool {
    w.map
        .stored_index(x, y)
        .and_then(|i| w.unit_owner_at(i))
        .is_none()
}

impl WorldState {
    /// `0x505df1..0x5063c6`, before [`WorldState::strategy_tables`]: see the module documentation. `count` is `tables[civ].types[13]`
    /// of the civ's last pass. Returns the units moved, with the city each went to.
    pub fn strategy_drops(
        &mut self,
        rules: &Rules,
        civ: usize,
        count: u8,
        marks: &mut [UnitMarks],
    ) -> Vec<(usize, usize)> {
        let mut moved = Vec::new();
        let types = type_rows(rules);
        let known = types
            .get(PARATROOPERS)
            .is_some_and(|t| knows(self, civ, t.prereq));
        if !known || count == 0 || self.is_human(civ as u8) {
            return moved;
        }
        let range = self.paradrop_range(rules);
        let own: Vec<(usize, (u16, u16))> = (0..self.cities.len())
            .filter(|&c| self.cities[c].city_id != 0 && usize::from(self.cities[c].owner) == civ)
            .map(|c| (c, (self.cities[c].x, self.cities[c].y)))
            .collect();
        let dropper = |w: &WorldState, u: &usize| {
            types[usize::from(w.units[*u].type_id)].flags & PARADROPS != 0
        };
        for t in 0..self.cities.len() {
            let city = &self.cities[t];
            let (owner, target) = (usize::from(city.owner), (city.x, city.y));
            if city.city_id == 0
                || owner == civ
                || self.diplomacy[civ][owner & 7] & WAR == 0
                || !empty(self, target)
            {
                continue;
            }
            'bases: for &(b, base) in &own {
                if self.air_distance(target, base) > range {
                    continue;
                }
                if self.garrison(base).iter().any(|u| dropper(self, u)) {
                    break;
                }
                for &(_, from) in &own {
                    if self.air_distance(target, from) <= range
                        || self.air_distance(base, from) > range
                    {
                        continue;
                    }
                    let unit = self
                        .garrison(from)
                        .into_iter()
                        .find(|u| dropper(self, u) && self.units[*u].moves_left != 0);
                    if let Some(u) = unit {
                        self.hop(u, base);
                        marks[u].seen = 0;
                        moved.push((u, b));
                        break 'bases;
                    }
                }
            }
        }
        moved
    }

    /// `0x5691ed` and `0x568fdf`: the stack on a tile.
    fn garrison(&self, (x, y): (u16, u16)) -> Vec<usize> {
        usize::try_from(self.unit_head_at(i32::from(x), i32::from(y), false))
            .map_or_else(|_| Vec::new(), |head| self.stack_chain(head))
    }

    /// `0x569afe` and `0x56cddc`: to the head of the stack on another tile, its movement spent.
    fn hop(&mut self, u: usize, to: (u16, u16)) {
        let from = (self.units[u].x, self.units[u].y);
        let owner = self.units[u].owner;
        self.place_at_head(&[u], to);
        self.units[u].moves_left = 0;
        if self.tile_stack(from.0, from.1).is_empty() {
            if let Some(i) = self.map.stored_index(from.0, from.1) {
                self.map.improvements[i] &= !1;
            }
        }
        if let Some(i) = self.map.stored_index(to.0, to.1) {
            self.map.improvements[i] |= 1;
            self.map.owner[i] = owner;
        }
    }

    /// `0x50840f..0x509a4c`, after [`WorldState::strategy_tables`]: see the module documentation. `rand` is the CRT `rand()`
    /// (`0x5b11d0`). In the world it writes the civ's units (orders, go-to, carrier, type, veteran, moves left; the disbanded ones
    /// die), its cities' shield boxes and flags; in the state the civ's notes and counts, the units' marks and missions.
    pub fn strategy_missions(
        &mut self,
        rules: &Rules,
        inputs: MissionInputs,
        state: &mut MissionState,
        rand: &mut dyn FnMut() -> i32,
        calls: &mut Calls,
    ) -> MissionReport {
        let mut pass = Pass::new(self, rules, inputs, state, rand, calls);
        // `0x50840f`: the barbarians go straight to the end.
        if inputs.civ != 0 {
            pass.stance();
            pass.missions();
        }
        pass.close();
        pass.report
    }
}

struct Pass<'a, 's, 'c> {
    w: &'a mut WorldState,
    rules: &'a Rules,
    types: Vec<TypeRow>,
    sites: SiteMap<'static>,
    i: MissionInputs,
    s: &'a mut MissionState<'s>,
    rand: &'a mut dyn FnMut() -> i32,
    calls: &'a mut Calls<'c>,
    f: Frame,
    report: MissionReport,
}

impl<'a, 's, 'c> Pass<'a, 's, 'c> {
    fn new(
        w: &'a mut WorldState,
        rules: &'a Rules,
        inputs: MissionInputs,
        state: &'a mut MissionState<'s>,
        rand: &'a mut dyn FnMut() -> i32,
        calls: &'a mut Calls<'c>,
    ) -> Self {
        assert!(inputs.civ < 8);
        assert!(
            state.marks.len() >= w.units.len() && state.missions.len() >= w.units.len(),
            "the pass needs the marks and missions of every unit slot"
        );
        Pass {
            types: type_rows(rules),
            sites: SiteMap::from_world(w).held(),
            f: Frame {
                human: w.is_human(inputs.civ as u8),
                base: 0,
                loads: [0; 48],
                scenario: false,
            },
            w,
            rules,
            i: inputs,
            s: state,
            rand,
            calls,
            report: MissionReport::default(),
        }
    }

    fn call(&mut self, call: MissionCall) {
        (self.calls)(self.w, self.s, call);
        self.sites = SiteMap::from_world(self.w).held();
    }

    fn distance(&self, a: (i32, i32), b: (i32, i32)) -> i32 {
        diamond_distance(self.sites.width, self.sites.flat, a.0, a.1, b.0, b.1)
    }

    /// `0x570f15`: the tile's improvement bits.
    fn bits(&self, (x, y): (i32, i32)) -> u8 {
        self.sites.record(x, y, 0)[1]
    }

    /// `0x57042e`: the owner of the city on a tile, below 0 for none.
    fn city_owner(&self, (x, y): (i32, i32)) -> i32 {
        self.sites.city_owner(x, y, 0)
    }

    fn row(&self, u: usize) -> TypeRow {
        self.types[usize::from(self.w.units[u].type_id)]
    }

    fn orders(&self, u: usize) -> i32 {
        i32::from(self.w.units[u].orders as i8)
    }

    /// `0x56b64b(unit, 2)`: the units of its stack.
    fn stack(&self, u: i32) -> i32 {
        self.w.stack_sum(self.rules, u, 2)
    }

    /// Part 2, `0x50840f..0x508595`.
    fn stance(&mut self) {
        let civ = self.i.civ;
        if !self.f.human {
            if self.i.settlers == 0 && self.w.city_counts[civ] == 0 {
                self.call(MissionCall::Destroyed { by: 0 });
            }
            if (i32::from(self.w.turn) + civ as i32) & 7 == 0 {
                if let Some(government) = self.government() {
                    self.call(MissionCall::Government(government));
                }
            }
        }
        let military = i32::from(self.s.tables[civ].military_units as i16);
        let base = (military >> 3).clamp(3, 99);
        self.f.base = base;
        self.f.loads = self.s.tables[civ]
            .notes
            .map(|note| if note.kind == 0 { 2 * base } else { base });
        self.f.scenario = self.w.research_settings.flags & 0x80 != 0
            && self.w.ai_state.scenario_flags.unwrap_or(0) & 0x8000 != 0
            && civ == 3
            && !self.f.human;
    }

    /// `0x528781(civ, 0)`: the best liked government the civ may have; none where a scenario forbids the change.
    fn government(&mut self) -> Option<u8> {
        let civ = self.i.civ;
        let current = self.w.governments[civ];
        let flags = self.w.research_settings.flags;
        if flags & 0x80 != 0
            && self.w.ai_state.scenario_flags.unwrap_or(0) & 0x10 != 0
            && current >= 1
        {
            return None;
        }
        let liked = &mut *self.s.governments;
        if flags & 1 != 0 && self.w.ai_state.power_ranks[civ] < 6 {
            // Far behind the person's civ in advances: no Democracy, then no Republic either.
            let behind = i32::from(self.w.research[self.i.player & 7].acquired)
                - i32::from(self.w.research[civ].acquired);
            if behind > 6 {
                liked[6] = -2;
            }
            if behind > 8 {
                liked[5] = -1;
            }
        }
        let last = match (liked[0] > 0, current <= 5) {
            (false, _) => 6,
            (true, false) => 3,
            (true, true) => 1,
        };
        let mut best = (-999, 1);
        for g in self.w.eligible_governments(self.rules, civ as u8) {
            if g <= last && liked[usize::from(g)] >= best.0 {
                best = (liked[usize::from(g)], g);
            }
        }
        Some(best.1)
    }

    /// `0x505b1f`: go-to orders with a mission.
    fn send(&mut self, u: usize, (x, y): (i32, i32)) {
        let unit = &mut self.w.units[u];
        unit.orders = GOTO;
        unit.goto = Some((x as u16, y as u16));
        unit.carrier = None;
        self.s.missions[u] = TO_NOTE;
        self.report.sent.push(u);
    }

    /// Part 3, `0x508595..0x50996c`.
    fn missions(&mut self) {
        for u in (0..self.w.units.len()).rev() {
            let unit = &self.w.units[u];
            if unit.id != 0
                && usize::from(unit.owner) == self.i.civ
                && (!self.f.human || unit.automated)
            {
                self.unit(u);
            }
        }
    }

    /// `0x508627..0x509967`.
    fn unit(&mut self, u: usize) {
        if self.row(u).attack >= 99 {
            self.s.missions[u] = MISSILE;
            return;
        }
        let orders = self.orders(u);
        if orders == i32::from(ALERT) {
            return;
        }
        if orders < i32::from(ALERT) && orders != i32::from(GOTO) {
            self.s.missions[u] = NO_MISSION;
            if orders >= FIRST_JOB {
                return;
            }
        }
        let at = unit_at(self.w, u);
        if orders == i32::from(SLEEP)
            || !self.sites.inside(at.0, at.1)
            || self.s.missions[u] == LEFT_ALONE
        {
            return;
        }
        if self.f.scenario && self.scenario_move(u, at) {
            return;
        }
        let land = self.sites.landmass(at.0, at.1, 0);
        if i32::from(self.w.turn) & u as i32 & 0xF == 0
            && !self.f.human
            && self.outdated(u, at, land)
        {
            return;
        }
        self.take_note(u, at, land);
    }

    /// `0x5087af..0x508a57`: in one scenario civ 3 sends its units of types 10 and 22, on rows 40 to 92, to fixed places. Whether the
    /// unit is done with.
    fn scenario_move(&mut self, u: usize, at: (i32, i32)) -> bool {
        let civ = self.i.civ as i32;
        let turn = i32::from(self.w.turn);
        let kind = self.w.units[u].type_id;
        if !SCENARIO_TYPES.contains(&kind) || !(40..=92).contains(&at.1) {
            return false;
        }
        let held = |p: &Self, (x, y): (i32, i32)| p.sites.owner(x, y, 0) == civ;
        let first = (43, 53);
        let garrison = || self.stack(self.w.unit_head_at(first.0, first.1, false));
        if turn == 1 || !held(self, first) || kind == 10 && garrison() < 3 {
            self.send(u, first);
            self.s.marks[u].flags &= !3;
            return true;
        }
        if kind == 22 && (4..=12).contains(&turn) {
            // The bits chosen here are put back as they were at `0x508a57`, so a unit without them draws every turn.
            let mut road = self.s.marks[u].flags & 3;
            if road == 0 {
                road = if (self.rand)() % 3 != 0 { 1 } else { 2 };
            }
            if road & 1 != 0 && !held(self, (76, 34)) {
                self.send(u, (76, 34));
            } else if road & 2 != 0 && !(held(self, (62, 72)) && held(self, (67, 91))) {
                self.send(u, (67, 91));
            }
        }
        false
    }

    /// `0x508a6e..0x508eb9`: a unit whose advance is past, or Warriors of a civ that expands by sea under a better government. Whether
    /// the unit is gone.
    fn outdated(&mut self, u: usize, at: (i32, i32), land: usize) -> bool {
        let civ = self.i.civ;
        let row = self.row(u);
        let old = row.until >= 0 && knows(self.w, civ, row.until);
        let spare = self.w.governments[civ] > 1
            && self.s.tables[civ].policy[land] == EXPAND
            && self.w.units[u].type_id == WARRIORS;
        if !old && !spare
            || self.w.adjacent_enemy(at, civ) >= 0
            || self.city_owner(at) >= 0 && self.stack(u as i32) <= 1
            || self.sites.is_ocean(at.0, at.1, 0)
            || self.w.ai_state.landmass_flags[civ][land] & THREATENED != 0
        {
            return false;
        }
        let viewer = self.i.viewer;
        if old
            && self.s.marks[u].seen >> (viewer & 7) & 1 == 0
            && civ != viewer
            && self.bits(at) & 0x42 == 0x40
        {
            self.upgrade(u, row);
            return false;
        }
        self.disband(u, row, at);
        true
    }

    /// `0x508d06..0x508dfe`: the first type of the same role that the civ may have and that begins with the advance that ends this one.
    fn upgrade(&mut self, u: usize, row: TypeRow) {
        let civ = self.i.civ;
        let Some(new) = self
            .types
            .iter()
            .position(|t| t.civs >> civ & 1 != 0 && t.prereq == row.until && t.role == row.role)
        else {
            return;
        };
        let old = self.w.units[u].type_id;
        // The original keeps the movement spent, not what is left.
        let whole = |w: &WorldState, kind: usize| {
            let unit = &w.units[u];
            w.movement_allowance(self.rules, kind, unit.owner, unit.damage)
        };
        let spent = whole(self.w, usize::from(old)).saturating_sub(self.w.units[u].moves_left);
        let left = whole(self.w, new).saturating_sub(spent);
        let unit = &mut self.w.units[u];
        unit.type_id = new as u8;
        unit.veteran = false;
        unit.moves_left = left;
        self.report.upgraded.push((u, old));
    }

    /// `0x508e03..0x508eb9`: a city on the tile gets half its cost; then `0x56c652` on land.
    fn disband(&mut self, u: usize, row: TypeRow, at: (i32, i32)) {
        let civ = self.i.civ;
        if let Some(c) = self.w.original_city_at(at.0 as u16, at.1 as u16) {
            let rows = self.w.shield_rows(self.rules, self.w.cities[c].owner as u8);
            let city = &mut self.w.cities[c];
            city.shield_box = city.shield_box.wrapping_add((row.cost * rows / 2) as u16);
        }
        let kind = usize::from(self.w.units[u].type_id);
        self.w.kill_units(&[u]);
        // Units asleep in it wake (`0x56abac`), wherever they are.
        for unit in &mut self.w.units {
            if unit.orders == SLEEP && unit.carrier == Some(u as u16) {
                unit.orders = NO_ORDERS;
                unit.carrier = None;
            }
        }
        let t = &mut self.s.tables[civ];
        if row.role <= 4 {
            t.military_units = t.military_units.saturating_sub(1);
        }
        t.units = t.units.saturating_sub(1);
        // The original counts its 80 types. ToTPP's further ones have no place in the table: their units are asked.
        let left = t.types.get_mut(kind).map(|n| {
            *n = n.saturating_sub(1);
            *n
        });
        let last = left.map_or_else(
            || {
                !(self.w.units.iter()).any(|o| {
                    o.id != 0 && usize::from(o.owner) == civ && usize::from(o.type_id) == kind
                })
            },
            |n| n == 0,
        );
        self.report.disbanded.push(u);
        if row.role == SETTLER && self.w.city_counts[civ] == 0 && last {
            self.call(MissionCall::Destroyed { by: -1 });
        }
    }

    /// `0x508ebe..0x509967`: the unit takes the best note.
    fn take_note(&mut self, u: usize, at: (i32, i32), land: usize) {
        let civ = self.i.civ;
        let row = self.row(u);
        let role = if row.role == SETTLER && self.s.marks[u].flags & MARK_FOUNDER != 0 {
            FOUNDER
        } else {
            row.role
        };
        if role == CARAVAN && self.w.units[u].orders == GOTO {
            // On its way to somebody else's city.
            let to = self.w.units[u].goto.map_or((-1, -1), |(x, y)| {
                (i32::from(x as i16), i32::from(y as i16))
            });
            let owner = self.city_owner(to);
            if owner >= 0 && owner != civ as i32 {
                return;
            }
        }
        if row.role == 0 && row.attack == 0 {
            return;
        }
        let (best, role) = self.best_note(u, at, land, role);
        let Some(best) = best else {
            return;
        };
        let note = self.s.tables[civ].notes[best];
        let to = (i32::from(note.x), i32::from(note.y));
        if to == at {
            self.w.units[u].orders = ALERT;
            self.s.marks[u].flags |= MARK_80;
            return;
        }
        if role == DEFENDER && self.bits(at) & 0x42 == 0x40 {
            // It holds a fortress: only an odd note takes it away, and then the place is noted for another.
            if note.value & 1 == 0 {
                return;
            }
            plan_note(&mut self.s.plan[..], at, 0, DEFENDER, 2);
        }
        let holder = self.city_owner(to);
        if row.flags & PARADROPS != 0 && holder != civ as i32 {
            return;
        }
        self.send(u, to);
        if row.role == SETTLER && holder >= 0 {
            self.s.tables[civ].notes[best].value = 0;
        }
        self.f.loads[best] += 1;
    }

    /// `0x508fdc..0x509642`: the note with the least distance for its worth, and the role, which a note of kind `0x12` changes for good.
    fn best_note(
        &self,
        u: usize,
        at: (i32, i32),
        land: usize,
        mut role: i32,
    ) -> (Option<usize>, i32) {
        let row = self.row(u);
        let bomber =
            row.domain == AIR && row.attack >= self.types.get(BOMBER).map_or(0, |t| t.attack);
        let base = self.f.base;
        let mut best = (9999, None);
        for (i, note) in self.s.tables[self.i.civ].notes.iter().enumerate() {
            let (kind, value) = (i32::from(note.kind), i32::from(note.value));
            let to = (i32::from(note.x), i32::from(note.y));
            if note.map != 0 || kind == -1 || value <= 0 || !self.sites.inside(to.0, to.1) {
                continue;
            }
            if kind == NAVAL_SPECIAL && role == NAVAL && row.flags & FLAG_4000 != 0 {
                role = NAVAL_SPECIAL;
            }
            let near = kind == role && self.sites.landmass(to.0, to.1, 0) == land;
            if !near && !(bomber && (kind == role || kind == NAVAL)) {
                continue;
            }
            let load = self.f.loads[i];
            let weight = if kind == 0 { load / 2 } else { load };
            let mut cost = self.distance(at, to);
            if row.domain != AIR {
                cost = weight * cost / (value + 1);
            } else if row.range == 1 {
                if (row.moves - 2) >> 1 < cost {
                    continue;
                }
            } else {
                if value & 1 == 0 || ((i32::from(self.w.turn) >> 1) + i as i32) & 1 == 0 {
                    continue;
                }
                let factor = if row.moves >= cost { 4 } else { 2 };
                cost = factor * cost / (value + 1);
            }
            if matches!(self.w.units[u].orders, 1 | 2) {
                // Fortified: only for a note worth it, or one nobody was sent to, and never out of a city.
                if value < 2 || value * base < cost && weight != base || self.city_owner(at) >= 0 {
                    continue;
                }
            }
            if self.f.human && load == base && self.bits(to) & 0x82 == 0x80 {
                cost /= 8;
            }
            if cost < best.0 && 4 * value > cost / base {
                best = (cost, Some(i));
            }
        }
        (best.1, role)
    }

    /// Part 4, `0x50996c..0x509a4c`.
    fn close(&mut self) {
        let civ = self.i.civ;
        for city in &mut self.w.cities {
            if city.city_id != 0 && usize::from(city.owner) == civ {
                if city.flags & CITY_400 == 0 {
                    city.flags &= !CITY_200;
                }
                city.flags &= !CITY_400;
            }
        }
        // `0x479d36`.
        for note in &mut self.s.tables[civ].notes {
            if note.value < 0 {
                note.kind = -1;
            }
            note.value = -i32::from(note.value).abs() as i8;
        }
        let left: Vec<i32> = self.w.units.iter().map(|u| u.moves_left as i32).collect();
        for plan in *self.s.plan {
            if plan.kind < 0 {
                continue;
            }
            let sent = self.w.ai_note(
                self.rules,
                &mut self.s.tables[civ].notes,
                civ as i32,
                (i32::from(plan.x), i32::from(plan.y)),
                i32::from(plan.kind),
                i32::from(plan.value),
                0,
                self.i.active,
                &left,
            );
            for (u, _, _) in sent {
                self.w.units[u].carrier = None;
                self.report.sent.push(u);
            }
        }
    }
}

#[cfg(test)]
pub(crate) mod tests;
