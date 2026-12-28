//! The unit AI's role-`0x15` settler block and generic role code run **in sequence** (track D, #114): `0x50ee31` from `0x517c24` to its return, the block kernels
//! chained by their stop addresses over one carried frame, replayed against `tools/ai_whole_check.py` (which executes the unpatched
//! `civ2.bak` routine from the same frame and stops at the epilogue `0x51b2ba` or at the exit `0x5125a8` out of the range).
//!
//! Each block has its own replay; what this adds is the hand-over between them. A block's inputs come from [`UnitAiFrame`] (the frame
//! locals the preceding section wrote, then every earlier block's writes), from the unit record as the earlier blocks left it (orders,
//! the step byte, the mission byte, the go-to), or from [`ComposeInputs`] (the tables and the answers of the callees the engine does not
//! model). The callees that must be asked where the original calls them (the draws, the defender, the odds, the note) are a [`Callees`]: the
//! replay answers from the recorded context, the engine ([`crate::native_ai`]) from the world. A local that is read and was never written is
//! reported to it too: the replay panics, the engine ends the visit and counts it. Neither goes on with a default.
//!
//! The go-to `0x505b1f(unit, mission, x, y)` (the settler block's and the join-city block's) is modelled here, because the finishing block reads what it writes:
//! orders `0x0c`, the mission byte and the destination.

use super::ahead::AheadInputs;
use super::empty::EmptyInputs;
use super::foe::{FoeInputs, TypeStat};
use super::goto_block::GotoInputs;
use super::hold::HoldInputs;
use super::join::JoinInputs;
use super::penalty::{direction_penalty, PenaltyInputs};
use super::pick::{pick, PickInputs, UpdateInputs};
use super::role1::Role1Inputs;
use super::score::ScoreInputs;
use super::seize::SeizeInputs;
use super::settler::{SettlerDestInputs, TerrainBytes};
use super::shore::ShoreInputs;
use super::strike::{StrikeCallees, StrikeInputs, StrikeType};
use super::tail::{finish, TailInputs, TailUnit};
use super::terr::TerrInputs;
use super::tile::TileInputs;
use super::walk::WalkInputs;
use crate::WorldState;
use std::collections::BTreeMap;
use tot_kit::Rules;

/// The unit AI's frame: the locals by their offset below `ebp`.
#[derive(Debug, Clone, Default)]
pub struct UnitAiFrame {
    /// What the preceding section left.
    pub entry: BTreeMap<u32, u32>,
    /// What the composed blocks wrote (final values).
    pub writes: BTreeMap<u32, u32>,
}

impl UnitAiFrame {
    /// The frame at the entry of the composed code.
    pub fn new(entry: BTreeMap<u32, u32>) -> Self {
        UnitAiFrame {
            entry,
            writes: BTreeMap::new(),
        }
    }

    /// The local `-off`, if the preceding section or an earlier block wrote it.
    pub fn get(&self, off: u32) -> Option<i32> {
        self.writes
            .get(&off)
            .or_else(|| self.entry.get(&off))
            .map(|&v| v as i32)
    }

    pub(crate) fn set(&mut self, off: u32, value: i32) {
        self.writes.insert(off, value as u32);
    }

    fn apply(&mut self, writes: &BTreeMap<u32, u32>) {
        self.writes.extend(writes.iter().map(|(&k, &v)| (k, v)));
    }
}

/// The unit record's fields the composed code reads and writes besides the orders (which are the world's).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnitRecord {
    /// Flag word `+6`.
    pub flags: u16,
    /// Spent movement `+0xa`.
    pub spent: u8,
    /// Byte `+0xb`.
    pub b0b: u8,
    /// The step byte `+0xd`.
    pub step: u8,
    /// Mission byte `+0xe`.
    pub mission: u8,
    /// Go-to `+0x14`/`+0x16`.
    pub goto: (i16, i16),
}

/// The tables and callee answers the composed code reads.
#[derive(Debug, Clone)]
pub struct ComposeInputs {
    /// The bytes `0x5d11f0`, `0x5d11f1`, `0x5d11f2` of every terrain.
    pub terrain_bytes: [[i8; 16]; 3],
    /// The active map's landing row.
    pub landing: [i8; 16],
    /// The terrain table rows the settler block reads (bytes `+0xc`, `+0xd` of the eleven terrains).
    pub work: Vec<TerrainBytes>,
    /// The type bytes of every unit type.
    pub types: BTreeMap<u8, StrikeType>,
    /// The hold byte `+0x11` of every unit type.
    pub holds: BTreeMap<u8, i32>,
    /// The reputation bytes `0x5f68c6`, one per civ.
    pub reputation: [u8; 8],
    /// The pair counters `0x5f68f0 + 3348 * me + other`.
    pub pair: [i8; 8],
    /// The civs-present byte `0x60765b` and the byte `0x607658`.
    pub present: u8,
    pub b658: u8,
    /// The city counts `0x5f6e70[civ][-0xfc]` (the join block reads this civ's).
    pub counts: [u8; 8],
    /// The bytes `0x5f68bd`, one per civ.
    pub civ_byte: [u8; 8],
    /// The word `0x61bcaa + 40 * -0xfc`.
    pub limit: i16,
    /// The mark byte `0x5f7170 + 3348 * me + -0xfc`.
    pub mark: u8,
    /// The words `0x607640`, `0x5f5e50` and `0x607638`.
    pub game_word: u16,
    pub option_word: u16,
    pub rules_word: u16,
    /// The byte `0x607652` and the word `0x6031bc`.
    pub b652: u8,
    pub w31bc: u16,
    /// `0x4359f9(-0x3c, 0, 0)`.
    pub water: i32,
    /// The move unit `0x5f5eb8`, the moves left `0x568f99` and the allowance `0x568da2` of the unit.
    pub move_unit: i32,
    pub moves: i32,
    pub allowance: u8,
    /// The type domain and role bytes of the unit.
    pub domain: i8,
    pub role_byte: i8,
}

/// Whoever answers for the original's routines during a composed run.
pub trait Callees: StrikeCallees {
    /// The local `-off` is read and was never written. The answer lets the run come to its end; a
    /// caller that does not panic here must throw the run's result away.
    fn missing(&self, off: u32) -> i32;

    /// `0x4a7eb3(target, civ)`: the civ asks for a lone unit beside the mover. The walk goes on over what
    /// that leaves. A replay whose probe records the call does nothing.
    fn bribe(&mut self, _world: &mut WorldState, _rules: &Rules, _target: usize, _civ: u8) {}
}

/// Where a composed run begins: the address the code before it jumps to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Entry {
    /// `0x517c24`, the role-`0x15` settler block.
    SettlerCity,
    /// `0x518a71`, the walk set-up.
    Walk,
    /// `0x51aca2`, the direction `-0xc4` is applied.
    Apply,
    /// `0x51add9`, the finishing block.
    Finish,
}

/// A join's city slot and native size write. The dispatcher applies the size and removal together.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CityJoin {
    pub city: usize,
    pub size: u8,
}

/// What a composed run did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Composed {
    /// `51b2ba` (the routine returns) or `5125a8` (it leaves for the sea-domain pass).
    pub stop: &'static str,
    /// The block entries in order.
    pub trace: Vec<u32>,
    /// The calls in order.
    pub calls: Vec<String>,
    /// The frame.
    pub writes: BTreeMap<u32, u32>,
    /// The unit record afterwards, and its orders.
    pub record: UnitRecord,
    pub orders: u8,
    /// The routine's answer `-0xe8` (when it returns).
    pub answer: Option<i32>,
    /// The size write and unit removal at the join exit, still to be applied.
    pub join: Option<CityJoin>,
}

struct Run<'a, C> {
    world: &'a mut WorldState,
    rules: &'a Rules,
    unit: usize,
    inp: &'a ComposeInputs,
    frame: UnitAiFrame,
    rec: UnitRecord,
    trace: Vec<u32>,
    calls: Vec<String>,
    join: Option<CityJoin>,
    ask: &'a mut C,
}

impl<C: Callees> Run<'_, C> {
    fn f(&self, off: u32) -> i32 {
        self.frame.get(off).unwrap_or_else(|| self.ask.missing(off))
    }

    fn log_draws(&mut self, draws: &[(i32, i32)]) {
        for (lo, hi) in draws {
            self.calls.push(format!("rand:{lo}:{hi}"));
        }
    }

    fn mover_type(&self) -> StrikeType {
        self.inp
            .types
            .get(&self.world.units[self.unit].type_id)
            .copied()
            .unwrap_or_default()
    }

    fn type_bytes(&self, id: i32) -> StrikeType {
        u8::try_from(id)
            .ok()
            .and_then(|id| self.inp.types.get(&id).copied())
            .unwrap_or_default()
    }

    fn set_orders(&mut self, orders: u8) {
        self.world.units[self.unit].orders = orders;
    }

    fn tail_inputs(&self) -> TailInputs {
        TailInputs {
            domain: self.inp.domain,
            role: self.inp.role_byte,
            allowance: self.inp.allowance,
            move_unit: self.inp.move_unit as u8,
            role4_in_stack: self.world.stack_role_count(self.rules, self.unit as i32, 4) != 0,
            f144: self.f(0x144),
            f12c: self.f(0x12c),
        }
    }

    fn tail_unit(&self) -> TailUnit {
        let u = &self.world.units[self.unit];
        TailUnit {
            orders: u.orders,
            mission: self.rec.mission,
            flags: self.rec.flags,
            spent: self.rec.spent,
            at: (u.x as i16, u.y as i16),
            goto: self.rec.goto,
        }
    }

    fn take_tail(&mut self, tail: super::tail::TailOutcome) {
        self.set_orders(tail.unit.orders);
        self.rec.mission = tail.unit.mission;
        self.rec.flags = tail.unit.flags;
        self.rec.spent = tail.unit.spent;
        self.rec.goto = tail.unit.goto;
        for _ in 0..tail.spends {
            self.calls.push(format!("spend:{}", self.unit));
        }
        if tail.answer_written {
            self.frame.set(0xe8, 0);
        }
    }

    /// `0x51add9..`: the finishing block.
    fn finishing(&mut self) {
        self.trace.push(0x51add9);
        let tail = finish(self.tail_unit(), &self.tail_inputs());
        self.take_tail(tail);
    }

    /// `0x51aca2..`: apply the direction `-0xc4`, then finish.
    fn apply_direction(&mut self) {
        self.trace.push(0x51aca2);
        let inp = self.tail_inputs();
        let dir = self.f(0xc4);
        let tile = (self.f(0xd0), self.f(0xe4));
        let out = self.world.apply_dir(
            self.rules,
            self.unit,
            self.tail_unit(),
            self.rec.step,
            dir,
            tile,
            self.inp.landing,
            &inp,
        );
        self.rec.step = out.step;
        if let Some((x, y)) = out.tile {
            self.frame.set(0xd0, x);
            self.frame.set(0xe4, y);
        }
        self.trace.push(0x51add9);
        self.take_tail(out.tail);
    }

    /// `0x505b1f(unit, mission, x, y)`: orders `0x0c`, the mission byte and the destination.
    fn go_to(&mut self, mission: u8, x: i32, y: i32) {
        self.calls
            .push(format!("goto:{}:{mission}:{x}:{y}", self.unit));
        self.set_orders(0x0c);
        self.rec.mission = mission;
        self.rec.goto = (x as i16, y as i16);
    }

    /// `0x517c24..0x518349`, the role-`0x15` settler block. `true` when it ends the unit's turn.
    fn settler_city(&mut self) -> bool {
        self.trace.push(0x517c24);
        let out = self.world.settler_city_work(
            self.rules,
            self.unit,
            &SettlerDestInputs {
                role: self.f(0xe0),
                f128: self.f(0x128),
                b0: self.f(0xb0),
                own_dist: self.f(0x38),
                own_slot: self.f(0x3c),
                f158: self.f(0x158),
                f7c: self.f(0x7c),
                landmass: self.f(0xfc),
                landing: self.inp.landing,
                terrain: self.inp.work.clone(),
                // The rest belongs to the earlier settler blocks.
                f0: 0,
                f150: 0,
                f4: 0,
                map: 0,
                uflags: 0,
                seed: 0,
                civ_byte: 0,
                ai_slots: Vec::new(),
                civ_word: 0,
                rotation: 0,
                city_table: [0; 21],
                lm_words: [0; 256],
                counts: [[0; 256]; 8],
            },
        );
        self.frame.apply(&out.frame);
        if let Some(orders) = out.orders_write {
            self.set_orders(orders);
        }
        if let Some(mission) = out.mission_write {
            self.rec.mission = mission as u8;
        }
        if let Some((mission, x, y)) = out.goto {
            self.go_to(mission as u8, x, y);
        }
        out.stop != "518349"
    }

    /// `0x518349..0x518a71`, the gate blocks before the walk. `Some(stop)` when the routine is over.
    fn role_gates(&mut self) -> Option<&'static str> {
        self.trace.push(0x518349);
        let goto = self.world.goto_block(
            self.rules,
            self.unit,
            &GotoInputs {
                role: self.f(0xe0),
                f128: self.f(0x128),
                f90: self.f(0x90),
                goto: (i32::from(self.rec.goto.0), i32::from(self.rec.goto.1)),
            },
        );
        self.frame.apply(&goto.frame);
        if let Some(orders) = goto.orders_write {
            self.set_orders(orders);
        }
        match goto.stop {
            "5125a8" => return Some("5125a8"),
            "51b0e9" => {
                self.finishing();
                return Some("51b2ba");
            }
            _ => {}
        }

        self.trace.push(0x518588);
        let best = self.type_bytes(self.f(0x104));
        let me = usize::from(self.world.units[self.unit].owner & 0x0F);
        let role1 = self.world.role1_block(
            self.rules,
            self.unit,
            &Role1Inputs {
                role: self.f(0xe0),
                f7c: self.f(0x7c),
                fa0: self.f(0xa0),
                f128: self.f(0x128),
                f38: self.f(0x38),
                f158: self.f(0x158),
                f84: self.f(0x84),
                f3c: self.f(0x3c),
                f178: self.f(0x178),
                ff0: self.f(0xf0),
                fb8: self.f(0xb8),
                attack: best.attack as i8,
                defense: best.defense as i8,
                flags: self.rec.flags,
                reputation: self.inp.reputation,
                pair: self.inp.pair,
            },
        );
        self.frame.apply(&role1.frame);
        if let Some((civ, kind, x, y, radius)) = role1.clear {
            debug_assert_eq!(civ as usize, me);
            self.calls
                .push(format!("req:{civ}:{kind}:{x}:{y}:{radius}"));
        }
        if let Some(mission) = role1.mission_write {
            self.rec.mission = mission;
        }
        match role1.stop {
            "51b0df" => {
                self.apply_direction();
                return Some("51b2ba");
            }
            "51b0e4" => return None,
            _ => {}
        }

        self.trace.push(0x51890d);
        let join = self.world.join_block(
            self.unit,
            &JoinInputs {
                f150: self.f(0x150),
                fc: self.f(0xfc),
                f54: self.f(0x54),
                f38: self.f(0x38),
                f3c: self.f(0x3c),
                counter: self.inp.counts[me & 7],
                limit: self.inp.limit,
            },
        );
        if let Some((city, size)) = join.size_write {
            self.join = Some(CityJoin { city, size });
        }
        if let Some(city) = join.removed {
            self.calls.push(format!("rm:{}:1", self.unit));
            self.calls.push(format!("refresh:{city}"));
        }
        if let Some((x, y)) = join.goto {
            self.go_to(0x42, x, y);
        }
        match join.stop {
            "51b0da" => Some("51b2ba"),
            "51b0d5" => {
                self.finishing();
                Some("51b2ba")
            }
            _ => None,
        }
    }

    /// `0x518a71..0x518c2a`.
    fn walk(&mut self) {
        self.trace.push(0x518a71);
        let best = self.type_bytes(self.f(0x104));
        let out = self.world.walk_setup(
            self.rules,
            self.unit,
            &WalkInputs {
                role: self.f(0xe0),
                f38: self.f(0x38),
                fa0: self.f(0xa0),
                ff4: self.f(0xf4),
                attack: best.attack as i8,
                defense: best.defense as i8,
                mark: self.inp.mark,
                game_word: self.inp.game_word,
                option_word: self.inp.option_word,
            },
        );
        self.frame.apply(&out.frame);
        if let Some(step) = out.step_write {
            self.rec.step = step;
        }
    }

    /// One pass of the direction loop's body from the tile score on; it returns when the loop goes on at `0x518c2f`.
    fn tile(&mut self) {
        let terrain = (self.f(0x164) & 15) as usize;
        let t0 = i32::from(self.inp.terrain_bytes[0][terrain]);
        let t1 = i32::from(self.inp.terrain_bytes[1][terrain]);
        let tile = (self.f(0x17c), self.f(0x70));
        let owner = self.f(0x74);

        self.trace.push(0x518e9b);
        let score = self.world.tile_score(
            self.rules,
            self.unit,
            &ScoreInputs {
                from_gate: true,
                role: self.f(0xe0),
                f154: self.f(0x154),
                f7c: self.f(0x7c),
                f178: self.f(0x178),
                f84: self.f(0x84),
                f3c: self.f(0x3c),
                b0b: self.rec.b0b,
                move_unit: self.inp.move_unit,
                tile,
                owner,
                head: self.f(0x50),
                t0,
                t1,
            },
            &mut |lo, hi| self.ask.rand(lo, hi),
        );
        self.frame.apply(&score.frame);
        self.log_draws(&score.draws);
        if score.stop == "518c2f" {
            return;
        }

        self.trace.push(0x519484);
        let penalty = direction_penalty(
            &PenaltyInputs {
                step: self.rec.step as i8,
                index: self.f(0x5c),
                score: self.f(0x14),
                f144: self.f(0x144),
            },
            &mut |lo, hi| self.ask.rand(lo, hi),
        );
        self.frame.apply(&penalty.frame);
        self.log_draws(&penalty.draws);

        self.trace.push(0x519547);
        let me = usize::from(self.world.units[self.unit].owner & 0x0F) & 7;
        let attitude = self.world.ai_state.attitudes[me];
        let terr = self.world.territory(
            self.rules,
            self.unit,
            &TerrInputs {
                f178: self.f(0x178),
                f84: self.f(0x84),
                score: self.f(0x14),
                tile,
                owner,
                head: self.f(0x50),
                reputation: self.inp.reputation,
                pair: self.inp.pair,
                attitude,
            },
        );
        self.frame.apply(&terr.frame);
        if terr.stop == "518c2f" {
            return;
        }

        self.trace.push(0x519949);
        let stats = self
            .inp
            .types
            .iter()
            .map(|(&id, t)| {
                (
                    id,
                    TypeStat {
                        attack: t.attack,
                        defense: t.defense,
                        hold: self.inp.holds.get(&id).copied().unwrap_or(0),
                        flags: t.flags,
                    },
                )
            })
            .collect();
        let foe = self.world.foe_checks(
            self.rules,
            self.unit,
            &FoeInputs {
                f154: self.f(0x154),
                f144: self.f(0x144),
                tile,
                owner,
                head: self.f(0x50),
                stats,
            },
        );
        self.frame.apply(&foe.frame);
        match foe.stop {
            "518c2f" => return,
            "51a65f" => {
                if !self.empty(tile, owner) {
                    return;
                }
            }
            "51a634" => self.own_stack(tile, owner, t1),
            _ => {
                if !self.foreign_stack(tile, owner, t1, attitude) {
                    return;
                }
            }
        }

        self.trace.push(0x51a76d);
        let shore = self.world.shore_terms(
            self.unit,
            &ShoreInputs {
                tile,
                owner,
                head: self.f(0x50),
                score: self.f(0x14),
                f38: self.f(0x38),
                f144: self.f(0x144),
                water: self.inp.water,
            },
        );
        self.frame.apply(&shore.frame);
        if shore.stop == "518c2f" {
            return;
        }

        self.trace.push(0x51a820);
        let ahead = self.world.lookahead(
            self.rules,
            self.unit,
            &AheadInputs {
                index: self.f(0x5c),
                f64: self.f(0x64),
                f144: self.f(0x144),
                f154: self.f(0x154),
                score: self.f(0x14),
                b652: self.inp.b652,
                w31bc: self.inp.w31bc,
                terrain_bytes: self.inp.terrain_bytes[2],
                landing: self.inp.landing,
            },
        );
        self.frame.apply(&ahead.frame);

        self.trace.push(0x51aade);
        let update = self.world.best_update(
            self.rules,
            self.unit,
            &UpdateInputs {
                score: self.f(0x14),
                tile,
                f118: self.f(0x118),
                fa8: self.f(0xa8),
                best: self.f(0x34),
                best_raw: self.f(0xf8),
                index: self.f(0x5c),
                move_unit: self.inp.move_unit,
                moves: self.inp.moves,
            },
        );
        self.frame.apply(&update.frame);
    }

    /// `0x51a65f`; `false` when the tile is skipped.
    fn empty(&mut self, tile: (i32, i32), owner: i32) -> bool {
        self.trace.push(0x51a65f);
        let empty = self.world.empty_tile(
            self.unit,
            &EmptyInputs {
                tile,
                owner,
                score: self.f(0x14),
                reputation: self.inp.reputation,
                landing: self.inp.landing,
            },
        );
        self.frame.apply(&empty.frame);
        empty.stop != "518c2f"
    }

    /// `0x519b27` and what follows for a foreign stack; `true` when the loop body goes on at `0x51a76d`.
    fn foreign_stack(&mut self, tile: (i32, i32), owner: i32, t1: i32, attitude: [u8; 8]) -> bool {
        self.trace.push(0x519b27);
        let hold = self.world.hold_check(
            self.rules,
            self.unit,
            &HoldInputs {
                role: self.f(0xe0),
                tile,
                owner,
                head: self.f(0x50),
                best: self.f(0x34),
                index: self.f(0x5c),
                present: self.inp.present,
                attack: self.mover_type().attack,
                reputation: self.inp.reputation,
                attitude,
            },
            &mut |lo, hi| self.ask.rand(lo, hi),
        );
        self.frame.apply(&hold.frame);
        self.log_draws(&hold.draws);
        match hold.stop {
            "518c2f" => false,
            "519cc9" => {
                self.seize(tile, owner);
                false
            }
            _ => self.strike(true, tile, owner, t1) == "51a62f",
        }
    }

    fn own_stack(&mut self, tile: (i32, i32), owner: i32, t1: i32) {
        let stop = self.strike(false, tile, owner, t1);
        debug_assert_eq!(stop, "51a65a");
    }

    fn bribe(&mut self, target: i32, civ: i32) {
        if let Ok(target) = usize::try_from(target) {
            self.ask.bribe(self.world, self.rules, target, civ as u8);
        }
    }

    fn seize(&mut self, tile: (i32, i32), owner: i32) {
        self.trace.push(0x519cc9);
        let head = self.f(0x50);
        let head_orders = usize::try_from(head)
            .ok()
            .and_then(|h| self.world.units.get(h))
            .map_or(0, |u| u.orders);
        let out = self.world.seize_check(
            self.rules,
            self.unit,
            &SeizeInputs {
                role: self.f(0xe0),
                f4: self.f(0xf4),
                f84: self.f(0x84),
                f3c: self.f(0x3c),
                f144: self.f(0x144),
                tile,
                owner,
                head,
                present: self.inp.present,
                b658: self.inp.b658,
                head_orders,
                counts: self.inp.counts,
            },
            &mut |lo, hi| self.ask.rand(lo, hi),
        );
        self.frame.apply(&out.frame);
        self.log_draws(&out.draws);
        if let Some((unit, civ)) = out.capture {
            self.calls.push(format!("capture:{unit}:{civ}"));
            self.bribe(unit, civ);
        }
    }

    fn strike(&mut self, from_stack: bool, tile: (i32, i32), owner: i32, t1: i32) -> &'static str {
        self.trace
            .push(if from_stack { 0x51a01d } else { 0x51a634 });
        let out = self.world.strike(
            self.rules,
            self.unit,
            &StrikeInputs {
                from_stack,
                role: self.f(0xe0),
                f44: self.f(0x44),
                f4: self.f(0xf4),
                f144: self.f(0x144),
                f84: self.f(0x84),
                f3c: self.f(0x3c),
                f104: self.f(0x104),
                f10c: self.f(0x10c),
                index: self.f(0x5c),
                score: self.f(0x14),
                fa8: self.f(0xa8),
                tile,
                owner,
                t1,
                head: self.f(0x50),
                present: self.inp.present,
                game_word: self.inp.rules_word,
                civ_byte: self.inp.civ_byte,
                types: self.inp.types.clone(),
            },
            self.ask,
        );
        self.frame.apply(&out.frame);
        self.calls.extend(out.calls);
        if let Some((unit, civ)) = out.capture {
            self.bribe(unit, civ);
        }
        out.stop
    }

    /// The direction loop `0x518c32..0x518c2f` and the pick after it.
    fn walk_loop(&mut self) {
        loop {
            assert!(self.trace.len() < 512, "the direction loop did not end");
            self.trace.push(0x518c32);
            let gate = self.world.tile_gate(
                self.rules,
                self.unit,
                &TileInputs {
                    index: self.f(0x5c),
                    f144: self.f(0x144),
                    f158: self.f(0x158),
                    f9c: self.f(0x9c),
                    f7c: self.f(0x7c),
                    landing: self.inp.landing,
                },
            );
            self.frame.apply(&gate.frame);
            match gate.stop {
                "51abec" => break,
                "518e9b" => self.tile(),
                _ => {}
            }
            // `0x518c2f`: the next direction.
            let next = self.f(0x5c) + 1;
            self.frame.set(0x5c, next);
        }
        self.trace.push(0x51abec);
        let out = pick(&PickInputs {
            f4c: self.f(0x4c),
            f60: self.f(0x60),
            fc4: self.f(0xc4),
            best: self.f(0x34),
            best_raw: self.f(0xf8),
            fa0: self.f(0xa0),
            f8c: self.f(0x8c),
            move_unit: self.inp.move_unit,
            moves: self.inp.moves,
        });
        self.frame.apply(&out.frame);
        if let Some(mission) = out.mission_write {
            self.rec.mission = mission;
        }
        if out.stop == "51aca2" {
            self.apply_direction();
        } else {
            self.finishing();
        }
    }
}

impl WorldState {
    /// `0x50ee31` from `at` to its return, for the live unit `unit`; see the module documentation.
    #[allow(clippy::too_many_arguments)]
    pub fn unit_ai_from<C: Callees>(
        &mut self,
        rules: &Rules,
        unit: usize,
        at: Entry,
        entry: UnitAiFrame,
        record: UnitRecord,
        inp: &ComposeInputs,
        ask: &mut C,
    ) -> Composed {
        let mut run = Run {
            world: self,
            rules,
            unit,
            inp,
            frame: entry,
            rec: record,
            trace: Vec::new(),
            calls: Vec::new(),
            join: None,
            ask,
        };
        let stop = match at {
            Entry::Finish => {
                run.finishing();
                "51b2ba"
            }
            Entry::Apply => {
                run.apply_direction();
                "51b2ba"
            }
            Entry::Walk => {
                run.walk();
                run.walk_loop();
                "51b2ba"
            }
            Entry::SettlerCity => {
                if run.settler_city() {
                    run.finishing();
                    "51b2ba"
                } else {
                    match run.role_gates() {
                        Some(stop) => stop,
                        None => {
                            run.walk();
                            run.walk_loop();
                            "51b2ba"
                        }
                    }
                }
            }
        };
        run.trace
            .push(if stop == "5125a8" { 0x5125a8 } else { 0x51b2ba });
        let answer = (stop == "51b2ba").then(|| run.f(0xe8));
        #[cfg(test)]
        crate::native_ai::tests::visits_live::path(|| {
            run.trace
                .iter()
                .map(|a| format!("{a:x}"))
                .collect::<Vec<_>>()
                .join(",")
        });
        Composed {
            stop,
            orders: run.world.units[unit].orders,
            trace: run.trace,
            calls: run.calls,
            writes: run.frame.writes,
            record: run.rec,
            answer,
            join: run.join,
        }
    }
}

#[cfg(test)]
mod tests {
    //! The replay of `docs/evidence/ai-whole-vectors.txt`.
    use super::*;
    use crate::ai_ferry::ring::tests::{frame_of, nums, ring_world, types_field};
    use crate::ai_ferry::strike::Defender;

    fn list<T: std::str::FromStr>(s: &str) -> Vec<T>
    where
        T::Err: std::fmt::Debug,
    {
        if s == "-" {
            return Vec::new();
        }
        s.split('/').map(|v| v.parse().unwrap()).collect()
    }

    fn hex_bytes<const N: usize>(s: &str) -> [i8; N] {
        let v: Vec<i8> = s
            .split('/')
            .map(|v| u8::from_str_radix(v, 16).unwrap() as i8)
            .collect();
        v.try_into().unwrap()
    }

    /// The recorded answers of one context, in call order. A call the context has no answer for
    /// fails the test; the draws begin again at their end, as the probe gave them.
    struct Recorded {
        rand: Vec<i32>,
        defenders: Vec<i32>,
        odds: Vec<i32>,
        notes: Vec<i32>,
        /// Every unit's flag word `+6` and hit points `0x568d14`, `0x568d3e`.
        flags: BTreeMap<i32, u16>,
        hit_points: BTreeMap<i32, (i32, i32)>,
        asked: [usize; 4],
    }

    impl Recorded {
        fn next(&mut self, kind: usize) -> i32 {
            let at = self.asked[kind];
            self.asked[kind] += 1;
            match kind {
                0 => self.rand[at % self.rand.len()],
                1 => self.defenders[at],
                2 => self.odds[at],
                _ => self.notes[at],
            }
        }
    }

    impl StrikeCallees for Recorded {
        fn rand(&mut self, low: i32, high: i32) -> i32 {
            low.max(high.min(self.next(0)))
        }
        fn defender(&mut self, world: &WorldState, _: &Rules, _: i32, _: usize) -> Defender {
            let slot = self.next(1);
            if slot < 0 {
                let (hp_a, hp_b, flags, orders) = (0, 0, 0, 0);
                return Defender {
                    slot,
                    hp_a,
                    hp_b,
                    flags,
                    orders,
                };
            }
            let (hp_a, hp_b) = self.hit_points[&slot];
            Defender {
                slot,
                hp_a,
                hp_b,
                flags: self.flags[&slot],
                orders: world.units[slot as usize].orders,
            }
        }
        fn odds(&mut self, _: &WorldState, _: &Rules, _: usize, _: i32) -> i32 {
            self.next(2)
        }
        fn note(&mut self, _: i32, _: (i32, i32), _: i32) -> i32 {
            self.next(3)
        }
    }

    impl Callees for Recorded {
        fn missing(&self, off: u32) -> i32 {
            panic!("frame local -{off:#x} read before any write")
        }
    }

    #[test]
    fn native_whole_vectors() {
        let base = crate::boot(&crate::tests_support::synthetic_save(), 1);
        let mut reached = BTreeMap::<u32, usize>::new();
        for (number, line) in include_str!("../../../../docs/evidence/ai-whole-vectors.txt")
            .lines()
            .filter(|l| !l.starts_with('#') && !l.is_empty())
            .enumerate()
        {
            let (case, outcome) = line.split_once(" -> ").unwrap();
            let f: Vec<&str> = case.split_whitespace().collect();
            assert_eq!(f.len(), 8, "case {number}");
            let env: BTreeMap<&str, &str> = f[7]
                .split(';')
                .map(|kv| kv.split_once('=').unwrap())
                .collect();
            let int = |k: &str| nums(env[k])[0];
            let mut w = ring_world(&base, f[0], f[1], f[2], f[3]);
            w.human_mask = int("humans") as u8;
            if int("rules") & 0x8000 != 0 {
                w.game_flags |= 0x8000;
            }
            w.map.resource_seed = int("seed") as u16;
            w.map.huts_enabled = int("huts") != 0;
            for (i, v) in f[5].split(',').enumerate() {
                w.map.site_bits[i] = v.parse().unwrap();
            }
            for (i, v) in f[6].split(',').enumerate() {
                w.map.visible[i] = u8::from_str_radix(v, 16).unwrap();
            }
            for (n, v) in list::<u8>(env["attitudes"]).into_iter().enumerate() {
                w.ai_state.attitudes[n / 8][n % 8] = v;
            }
            let (rules, landing) = types_field(f[4]);
            let mut types = BTreeMap::new();
            let mut holds = BTreeMap::new();
            for t in env["types"].split('+') {
                let v: Vec<i64> = t.split(':').map(|n| n.parse().unwrap()).collect();
                types.insert(
                    v[0] as u8,
                    StrikeType {
                        attack: v[1] as i32,
                        defense: v[2] as i32,
                        cost: v[3] as i32,
                        flags: v[4] as u8,
                        fuel: v[5] as i32,
                        domain: v[6] as i32,
                    },
                );
                holds.insert(v[0] as u8, v[7] as i32);
            }
            let mut flags = BTreeMap::new();
            let mut hit_points = BTreeMap::new();
            for u in env["units"].split('+') {
                let v: Vec<i32> = u.split(':').map(|n| n.parse().unwrap()).collect();
                flags.insert(v[0], v[1] as u16);
                hit_points.insert(v[0], (v[2], v[3]));
            }
            let mover = nums(f[1].split('+').next().unwrap())[0] as usize;
            let t: Vec<&str> = env["terrain"].split(',').collect();
            for t in list::<usize>(env["rivers"]) {
                w.map.river[t] = true;
            }
            for (civ, c) in env["techs"].split('/').enumerate() {
                let (a, b) = c.split_once(':').unwrap();
                w.techs[civ] = Default::default();
                w.techs[civ][0] = a.parse().unwrap();
                w.techs[civ][8] = b.parse().unwrap();
            }
            let work = env["work"]
                .split('/')
                .map(|row| {
                    let (c, d) = row.split_once(':').unwrap();
                    let mut bytes = TerrainBytes::default();
                    bytes[4] = c.parse().unwrap();
                    bytes[5] = d.parse().unwrap();
                    bytes
                })
                .collect();
            let inp = ComposeInputs {
                work,
                terrain_bytes: [hex_bytes(t[0]), hex_bytes(t[1]), hex_bytes(t[2])],
                landing,
                types,
                holds,
                reputation: list::<u8>(env["rep"]).try_into().unwrap(),
                pair: list::<i8>(env["pair"]).try_into().unwrap(),
                present: int("present") as u8,
                b658: int("b658") as u8,
                counts: list::<u8>(env["counts"]).try_into().unwrap(),
                civ_byte: list::<u8>(env["civb"]).try_into().unwrap(),
                limit: int("limit") as i16,
                mark: int("mark") as u8,
                game_word: int("game") as u16,
                option_word: int("option") as u16,
                rules_word: int("rules") as u16,
                b652: int("b652") as u8,
                w31bc: int("w31bc") as u16,
                water: int("water") as i32,
                move_unit: int("move") as i32,
                moves: int("moves") as i32,
                allowance: int("allowance") as u8,
                domain: int("domain") as i8,
                role_byte: int("rolebyte") as i8,
            };
            let mut ask = Recorded {
                rand: list(env["rand"]),
                defenders: list(env["defenders"]),
                odds: list(env["odds"]),
                notes: list(env["notes"]),
                flags,
                hit_points,
                asked: [0; 4],
            };
            let rec = list::<i64>(env["record"]);
            let record = UnitRecord {
                flags: rec[0] as u16,
                spent: rec[1] as u8,
                b0b: rec[2] as u8,
                step: rec[3] as u8,
                mission: rec[4] as u8,
                goto: (rec[5] as i16, rec[6] as i16),
            };
            let entry = UnitAiFrame::new(frame_of(env["frame"]));
            let before: Vec<u16> = w.cities.iter().skip(1).map(|c| c.size).collect();
            let got = w.unit_ai_from(
                &rules,
                mover,
                Entry::SettlerCity,
                entry,
                record,
                &inp,
                &mut ask,
            );
            assert_eq!(
                ask.asked[1..],
                [ask.defenders.len(), ask.odds.len(), ask.notes.len()],
                "answers used by case {number}"
            );
            let mut sizes: Vec<u16> = w.cities.iter().skip(1).map(|c| c.size).collect();
            assert_eq!(sizes, before, "city sizes before dispatch of case {number}");
            if let Some(join) = got.join {
                // Project the size byte written in the native run, whose removal was stubbed.
                if let Some(size) = join.city.checked_sub(1).and_then(|i| sizes.get_mut(i)) {
                    *size = u16::from(join.size);
                }
            }

            let want: Vec<&str> = outcome.split_whitespace().collect();
            let trace: Vec<u32> = want[1]
                .split('+')
                .map(|a| u32::from_str_radix(a, 16).unwrap())
                .collect();
            assert_eq!(got.trace, trace, "trace of case {number}");
            assert_eq!(got.stop, want[0], "stop of case {number}");
            assert_eq!(got.writes, frame_of(want[2]), "frame of case {number}");
            let after = list::<i64>(want[3]);
            let r = &got.record;
            assert_eq!(
                [
                    i64::from(got.orders),
                    i64::from(r.mission),
                    i64::from(r.flags),
                    i64::from(r.spent),
                    i64::from(r.step),
                    i64::from(r.goto.0),
                    i64::from(r.goto.1)
                ],
                after[..],
                "record of case {number}"
            );
            assert_eq!(sizes, list::<u16>(want[4]), "city sizes of case {number}");
            assert_eq!(
                got.join.is_some(),
                want[6].split('+').any(|call| call.starts_with("rm:")),
                "pending join of case {number}"
            );
            let answer = got.answer.map_or("-".to_string(), |a| a.to_string());
            assert_eq!(answer, want[5], "answer of case {number}");
            let calls = if got.calls.is_empty() {
                "-".to_string()
            } else {
                got.calls.join("+")
            };
            assert_eq!(calls, want[6], "calls of case {number}");

            let mut seen = got.trace.clone();
            seen.sort_unstable();
            seen.dedup();
            for address in seen {
                *reached.entry(address).or_default() += 1;
            }
        }
        let shares: Vec<(u32, usize)> = reached.into_iter().collect();
        assert_eq!(
            shares,
            [
                (0x5125a8, 44),
                (0x517c24, 2000),
                (0x518349, 1617),
                (0x518588, 1403),
                (0x51890d, 1275),
                (0x518a71, 1299),
                (0x518c32, 1299),
                (0x518e9b, 1130),
                (0x519484, 1114),
                (0x519547, 1114),
                (0x519949, 1112),
                (0x519b27, 556),
                (0x519cc9, 421),
                (0x51a01d, 293),
                (0x51a634, 302),
                (0x51a65f, 863),
                (0x51a76d, 961),
                (0x51a820, 960),
                (0x51aade, 960),
                (0x51abec, 1299),
                (0x51aca2, 1116),
                (0x51add9, 1941),
                (0x51b2ba, 1956),
            ],
            "cases reaching each block"
        );
    }
}
