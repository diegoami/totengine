//! The new-civ initializer `0x488499(civ)` (#566), ported from the unpatched `civ2.bak` in three
//! slices, each replayed against native Unicorn runs:
//!
//! * **A**, [`new_civ_setup`]: from the first instruction to `0x489235` (`tools/new_civ_check.py`,
//!   1,200 contexts, evidence §New civ initializer);
//! * **B**, [`start_search`]: the random start-position search `0x489235`..`0x4896e6`
//!   (`tools/start_position_check.py`), on map helpers that [`crate::site`] ports;
//! * **C**, [`finish_civ`]: from `0x4896e6` to the return, placing (or removing) the civ
//!   (`tools/new_civ_end_check.py`, 2,400 contexts of the whole routine).
//!
//! The routine is the game's whole "set a civ up" code (also the civil war's `0x53b99f` calls it for
//! the rebel civ). Slice A resets the civ's record, sets its attitudes of and by the other civs,
//! clears its per-type arrays, after turn 0 grants it technologies and for a computer civ picks its
//! leader. Slice C creates the starting units, which it does not run: unit creation and deletion,
//! the palette routines and the tile sweep are recorded as calls, not ported.
//!
//! **The result is a memory-write list**: the world does not hold most of these words (the counter
//! tables, the leader table, the turn stamps, the per-type arrays...), so the port reports every
//! byte the original writes as `(address, value)` ([`NewCivInit::writes`]), applied by
//! [`WorldState::apply_new_civ_writes`] for the words the engine models. The replay compares the
//! whole list with the native write log byte for byte.

use std::collections::BTreeMap;

/// The bit of the options `0x607638` that keeps eliminated players out ("Don't Restart Eliminated Players").
pub(crate) const NO_RESTART: u16 = 0x100;
const STRIDE: u32 = 3348;
const LEADER_COUNT: usize = 21;
const LEADER_STRIDE: u32 = 60;
const LEADERS: u32 = 0x606f4b;

/// One record of the leader table `0x606f4b` (stride 60).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Leader {
    /// Times the leader was used (`+0`).
    pub used: u8,
    /// The alternate-name flag (`+1`).
    pub alt: u8,
    /// Byte `+2`.
    pub flag2: u8,
    /// The civ the leader belongs to (word `+3`).
    pub owner: i16,
    /// The current name word (`+7`).
    pub name: i16,
    /// The two name words (`+13`, `+15`).
    pub names: [i16; 2],
}

/// What the routine reads from the world besides the CRT `rand()` and the technology filter.
#[derive(Debug, Clone)]
pub struct NewCivInputs {
    pub civ: u8,
    pub human_mask: u8,
    pub alive_mask: u8,
    pub turn: i16,
    pub difficulty: u8,
    pub net_mode: u8,
    pub game_mode: u8,
    /// Word `0x6705ae`.
    pub box_word: i16,
    pub leaders: [Leader; LEADER_COUNT],
    pub preset: [u8; 8],
    /// The discoverer byte `0x60766e + i` and the knowers mask `0x6076d2 + i` of each advance.
    pub discoverer: [u8; 100],
    pub knowers: [u8; 100],
    /// The civ's flag word `0x5f68a0` and name byte `0x5f7390`.
    pub flags: u16,
    pub name_byte: u8,
    /// The 48 signed bytes `0x5f73b9 + 8 k` of the civ's record.
    pub slots: [i8; 48],
    /// The 16 AI note records `0x5f7532 + 8 k`: x, y, a type byte (`+6`, negative = empty) and a
    /// flag byte (`+7`).
    pub notes: [(i16, i16, i8, i8); 16],
}

/// How the part ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NewCivEnd {
    /// The routine reaches `0x489235`, where the start-position search part begins.
    SearchStarts,
    /// The routine returned this answer.
    Returned(i32),
}

/// The part's effects: every byte written (final values), the advances granted
/// (`0x49dedf(civ, advance, civ, 0, 0)`), the `rand()` draws used and how it ended.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NewCivInit {
    pub writes: BTreeMap<u32, u8>,
    pub granted: Vec<u8>,
    /// The AI notes `0x4796d0(civ, x, y, type, flag, map)` the original calls (not ported): one per
    /// non-negative record, as `(x, y, type, flag)`.
    pub notes: Vec<(i16, i16, i8, i8)>,
    pub draws: usize,
    pub end: NewCivEnd,
    /// The leader pick's roll `rand() % (used + 1)`, which the original leaves in the stack slot
    /// `[ebp-0x460]` where slice C tests it as "failed" (0 for a human civ or a fresh leader).
    pub roll: i32,
}

struct Out {
    writes: BTreeMap<u32, u8>,
    /// The stack slot `[ebp-0x460]`: the leader pick's `rand() % (used + 1)` for a computer civ
    /// whose leader was used before, else 0. Slice C reads it as its failure flag.
    roll: i32,
}

impl Out {
    fn byte(&mut self, address: u32, v: u8) {
        self.writes.insert(address, v);
    }

    fn word(&mut self, address: u32, v: u16) {
        for (k, b) in v.to_le_bytes().into_iter().enumerate() {
            self.byte(address + k as u32, b);
        }
    }

    fn dword(&mut self, address: u32, v: u32) {
        for (k, b) in v.to_le_bytes().into_iter().enumerate() {
            self.byte(address + k as u32, b);
        }
    }

    fn get(&self, address: u32, default: u8) -> u8 {
        self.writes.get(&address).copied().unwrap_or(default)
    }
}

/// Run slice A of `0x488499(civ)`: `rand` is the CRT generator, `filter(i)` the answer of
/// `0x4a2098(civ, i)` (nonzero grants advance `i`).
pub fn new_civ_setup(
    i: &NewCivInputs,
    rand: &mut dyn FnMut() -> u32,
    filter: &dyn Fn(usize) -> bool,
) -> NewCivInit {
    let c = u32::from(i.civ);
    let b = c * STRIDE;
    let mut o = Out {
        writes: BTreeMap::new(),
        roll: 0,
    };
    let mut draws = 0usize;
    let mut granted = Vec::new();
    let mut draw = |rand: &mut dyn FnMut() -> u32| {
        draws += 1;
        rand()
    };
    let human = |civ: u32| i.human_mask & (1u32 << (civ & 31)) as u8 != 0;
    let mut notes = Vec::new();
    let finish =
        |o: Out, granted: Vec<u8>, notes: Vec<(i16, i16, i8, i8)>, draws: usize, end: NewCivEnd| {
            NewCivInit {
                writes: o.writes,
                granted,
                notes,
                draws,
                end,
                roll: o.roll,
            }
        };
    if human(c) && i.turn != 0 {
        return finish(o, granted, notes, draws, NewCivEnd::Returned(0));
    }
    o.dword(0x65be50, 1);
    // The record.
    o.dword(0x5f68aa + b, 0);
    o.word(0x5f68b0 + b, 0);
    o.byte(0x5f68b8 + b, 0);
    o.byte(0x5f68ba + b, 0);
    o.word(0x5f68b6 + b, if i.turn > 10 { i.turn as u16 } else { 10 });
    o.byte(0x5f68bd + b, 1);
    o.byte(0x5f68bc + b, 4);
    o.byte(0x5f68bb + b, 4);
    o.word(0x5f68c4 + b, 0);
    o.byte(0x5f68c6 + b, 0);
    o.byte(0x5f68c7 + b, 0);
    o.word(0x5f7370 + b, 0);
    for k in 0..10 {
        o.byte(0x5f7391 + b + k, 0);
    }
    for k in [0, 1, 3, 6] {
        o.byte(0x5f7391 + b + k, 1);
    }
    o.word(0x5f739c + b, 0);
    for j in 0..8u32 {
        o.byte(0x5f68f0 + b + j, 0);
        o.byte(0x5f68f0 + j * STRIDE + c, 0);
        o.byte(0x5f68f8 + b + j, 0);
        o.byte(0x5f68f8 + j * STRIDE + c, 0);
    }
    // The attitudes.
    o.byte(0x5f68e8 + b, 100);
    for j in 1..8u32 {
        if c == 0 {
            o.byte(0x5f68e8 + b + j, 100);
        } else if !human(j) {
            let v = (draw(rand) % 80 + 10) as u8;
            o.byte(0x5f68e8 + j * STRIDE + c, v);
            o.byte(0x5f68e8 + b + j, v);
        } else {
            let x = (draw(rand) % 80) as i32 + 5 * i32::from(i.difficulty) + 10;
            let v = x.clamp(10, 75) as u8;
            o.byte(0x5f68e8 + b + j, v);
            o.byte(0x5f68e8 + j * STRIDE + c, v);
        }
    }
    // 0x479d36(civ): the 48 slots; 0x479e8d(civ): the 16 pairs.
    for k in 0..48u32 {
        let at = 0x5f73b9 + b + 8 * k;
        let v = i.slots[k as usize];
        if v < 0 {
            o.byte(at - 1, 0xff);
        }
        o.byte(at, (if v > 0 { -v } else { v }) as u8);
    }
    for note in i.notes {
        if note.2 >= 0 {
            notes.push(note);
        }
    }
    for k in 0..16u32 {
        o.byte(0x5f7538 + b + 8 * k, 0xff);
        o.byte(0x5f7539 + b + 8 * k, 0);
    }
    for k in 0..256u32 {
        o.byte(0x5f7270 + b + k, 5);
    }
    o.word(0x5f6910 + b, 0);
    o.dword(0x5f5a98 + 4 * c, 0);
    o.word(0x5f690e + b, 0);
    o.word(0x5f6916 + b, 0);
    o.word(0x5f6918 + b, 0);
    o.word(0x5f6914 + b, 0);
    o.word(0x5f6912 + b, 0);
    o.word(0x5f691a + b, 0);
    for k in 0..4 {
        o.byte(0x5f68bf + b + k, 0);
    }
    for j in 0..8u32 {
        o.word(0x5f7380 + j * STRIDE + 2 * c, 0xffff);
    }
    let keep = !(1i32 << c);
    for k in 0..100u32 {
        o.byte(0x5f691c + b + k, 0xff);
        let known = i32::from(i.knowers[k as usize] as i8) & keep;
        o.byte(0x6076d2 + k, known as u8);
    }
    for j in 0..8u32 {
        o.dword(0x5f68c8 + b + 4 * j, 0);
        o.dword(0x5f68c8 + j * STRIDE + 4 * c, 0);
    }
    for k in 0..13 {
        o.byte(0x5f6900 + b + k, 0);
    }
    let mut alive = i.alive_mask;
    if i.turn != 0 {
        let was_alive = alive & (1u32 << c) as u8 != 0;
        alive &= !(1u32 << c) as u8;
        o.byte(0x60765a, alive);
        for adv in 0..99usize {
            let known = o.get(0x6076d2 + adv as u32, i.knowers[adv]);
            let discoverer = u32::from(i.discoverer[adv]);
            if human(discoverer) && known.count_ones() < 3 {
                continue;
            }
            if i.human_mask & known == 0 {
                continue;
            }
            let roll = if i.difficulty > 0 {
                draw(rand) % (u32::from(i.difficulty) + 1)
            } else {
                0
            };
            if roll == 0 || !filter(adv) {
                continue;
            }
            granted.push(adv as u8);
        }
        if was_alive {
            alive |= (1u32 << c) as u8;
            o.byte(0x60765a, alive);
        }
    }
    for k in 0..80u32 {
        o.byte(0x5f6980 + b + k, 0);
        o.byte(0x5f6a20 + b + k, 0);
        o.byte(0x5f69d0 + b + k, 0);
    }
    if c == 0 {
        o.dword(0x65be50, 0);
        return finish(o, granted, notes, draws, NewCivEnd::Returned(1));
    }
    if !human(c) {
        // The leader choice.
        let mut list: Vec<usize> = Vec::new();
        let mut pass = 0;
        while list.is_empty() && pass < 3 {
            for (n, l) in i.leaders.iter().enumerate() {
                if human(l.owner as u8 as u32) || i32::from(l.owner) != i32::from(i.civ) {
                    continue;
                }
                if l.used != 0 && pass < 1 {
                    continue;
                }
                list.push(n);
            }
            pass += 1;
        }
        if list.is_empty() {
            alive &= !(1u32 << c) as u8;
            o.byte(0x60765a, alive);
            o.dword(0x65be50, 0);
            return finish(o, granted, notes, draws, NewCivEnd::Returned(1));
        }
        let pick = if list.len() > 1 {
            draw(rand) as usize % list.len()
        } else {
            0
        };
        let mut cand = list[pick];
        if i.turn == 0 {
            let p = i.preset[usize::from(i.civ)] as i8;
            if p >= 0 {
                cand = p as usize;
                o.byte(0x5d5718 + c, 0xff);
            }
        }
        let rec = LEADERS + LEADER_STRIDE * cand as u32;
        let leader = i.leaders[cand];
        if leader.used > 0 {
            // `rand() % (used + 1)`: slice A never reads it, but it stays in the stack slot slice C
            // tests as its failure flag.
            o.roll = draw(rand) as i32 % (i32::from(leader.used) + 1);
        }
        o.word(0x5f68ae + b, cand as u16);
        o.byte(rec, leader.used.wrapping_add(1));
        o.byte(rec + 2, 0);
        let mut alt = leader.alt;
        if draw(rand) % 3 == 0 {
            alt = if alt == 0 { 1 } else { 0 };
            o.byte(rec + 1, alt);
        }
        let name = leader.names[usize::from(alt)];
        o.word(rec + 7, name as u16);
        o.byte(0x5f7390 + b, cand as u8);
        o.word(0x5f68a0 + b, i.flags & !0x200);
        if alt != 0 {
            o.byte(0x5f7390 + b, (cand as u8).wrapping_add(0x15));
            o.word(0x5f68a0 + b, (i.flags & !0x200) | 0x200);
        }
    }
    // `0x489235` itself tests the civ's alive bit (`0x60765a`) and returns 1 with `0x65be50` = 0
    // when it is clear: that test belongs to the next part, so the probe stops before it.
    finish(o, granted, notes, draws, NewCivEnd::SearchStarts)
}

/// What the start-position search asks of the map (`0x488499` after `0x489235`): each routine is
/// its own later port; the replay answers them by a hash of the position.
pub trait StartHelpers {
    /// The map selector `0x56e2c3(arg, 0, 0)`, called once before the search.
    fn select_map(&mut self, arg: i32);
    /// The tile quality `0x5703be(x, y)`.
    fn tile_quality(&self, x: i32, y: i32) -> i32;
    /// The landmass `0x5701d1(x, y, map)`.
    fn landmass(&self, x: i32, y: i32) -> usize;
    /// The ocean test `0x57012c(x, y, map)`.
    fn is_ocean(&self, x: i32, y: i32) -> bool;
    /// `0x57093f(x, y, map)`.
    fn site_a(&self, x: i32, y: i32) -> bool;
    /// `0x570599(x, y, map)`; a negative answer passes.
    fn site_b(&self, x: i32, y: i32) -> i32;
    /// `0x5706e4(x, y, map)` (its low byte).
    fn site_c(&self, x: i32, y: i32) -> bool;
    /// The distance `0x42fffc(x, y, -1, -1, -1)` leaves in `0x5e6f70` when a city is found.
    fn nearest_city_distance(&self, x: i32, y: i32) -> Option<i32>;
}

/// What the search reads besides the helpers and `rand()`.
#[derive(Debug, Clone)]
pub struct StartInputs {
    pub civ: u8,
    pub human_mask: u8,
    /// The alive mask `0x60765a` as slice A leaves it.
    pub alive_mask: u8,
    pub turn: i16,
    /// The flat-world flag (`[0x607638] & 0x8000`).
    pub flat: bool,
    /// The map width and height words `0x6705a0`, `0x6705a2`.
    pub width: i32,
    pub height: i32,
    /// Live units on the active map, `(x, y)`: only read at turn 0.
    pub units: Vec<(i32, i32)>,
    /// The landmass word table `0x61bcaa` (stride 40) by landmass.
    pub landmass_words: Vec<i16>,
    /// Per landmass, the other civs' (1..7) city counts summed.
    pub landmass_cities: Vec<u32>,
    /// The byte `0x606f80` of the civ's leader record: the map selector's argument.
    pub leader_byte: u8,
}

/// How the search ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StartEnd {
    /// The civ's alive bit was clear: `0x65be50` = 0, the routine returned 1.
    Returned(i32),
    /// A position was accepted (`0x4896e6`).
    Found {
        x: i32,
        y: i32,
        attempts: i32,
        dist: i32,
    },
}

/// The search's effects: its end, the draws it used and the map selector's argument.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StartSearch {
    pub end: StartEnd,
    pub draws: usize,
    pub map_call: Option<i32>,
}

/// The start-position search `0x489235`..`0x4896e6`: see the module comment of
/// `tools/start_position_check.py` for the ladder of tests.
pub fn start_search(
    i: &StartInputs,
    rand: &mut dyn FnMut() -> u32,
    helpers: &mut dyn StartHelpers,
) -> StartSearch {
    let mut draws = 0usize;
    let mut draw = |rand: &mut dyn FnMut() -> u32| {
        draws += 1;
        rand() as i32
    };
    if i.alive_mask & (1u32 << i.civ) as u8 == 0 {
        return StartSearch {
            end: StartEnd::Returned(1),
            draws,
            map_call: None,
        };
    }
    let human = i.human_mask & (1u32 << i.civ) as u8 != 0;
    helpers.select_map(i32::from(i.leader_byte));
    let map_call = Some(i32::from(i.leader_byte));
    let (w, h) = (i.width, i.height);
    let mut attempts: i32 = 0;
    loop {
        // x, then y.
        let mut x = if i.flat && w > 0x50 && attempts < 0x5dc {
            (if w - 0x11 > 0 {
                draw(rand) % (w - 0x10)
            } else {
                0
            }) + 8
        } else if w - 1 > 0 {
            draw(rand) % w
        } else {
            0
        };
        let y = if i.flat && h >= 0x28 && attempts < 0x5dc {
            (if h - 0x11 > 0 {
                draw(rand) % (h - 0x10)
            } else {
                0
            }) + 8
        } else if h - 1 > 0 {
            draw(rand) % h
        } else {
            0
        };
        // `x` and `y` get the same parity.
        if x & 1 != 0 {
            x -= 1;
        }
        if y & 1 != 0 {
            x += 1;
        }
        let mut dist = helpers.nearest_city_distance(x, y).unwrap_or(30);
        if i.turn == 0 {
            for &(ux, uy) in &i.units {
                let d = crate::placement::diamond_distance(w, i.flat, x, y, ux, uy);
                if dist > d {
                    dist = d;
                }
            }
        }
        let quality = helpers.tile_quality(x, y);
        let landmass = helpers.landmass(x, y);
        let words = i32::from(i.landmass_words.get(landmass).copied().unwrap_or(0));
        attempts += 1;
        if attempts > 2000 && !(human && i.turn == 0) {
            return StartSearch {
                end: StartEnd::Found {
                    x,
                    y,
                    attempts,
                    dist,
                },
                draws,
                map_call,
            };
        }
        let turn = i32::from(i.turn);
        let rejected = helpers.is_ocean(x, y)
            || 12 - (attempts >> 5) > quality
            || 16 - (attempts >> 7) > dist
            || (dist < 2 && attempts <= 2000)
            || dist < 1
            || 32 - (turn >> 4) - (attempts >> 6) > words
            || (turn > 200 && i.landmass_cities.get(landmass).copied().unwrap_or(0) != 0)
            || (helpers.site_a(x, y) && attempts <= 2000)
            || helpers.site_b(x, y) >= 0
            || helpers.site_c(x, y);
        if !rejected {
            return StartSearch {
                end: StartEnd::Found {
                    x,
                    y,
                    attempts,
                    dist,
                },
                draws,
                map_call,
            };
        }
    }
}

impl crate::WorldState {
    /// Apply the words of [`NewCivInit::writes`] the world models: the treasury, the government,
    /// the attitude and treaty rows and columns, the reputation, the civ word `+0x1c`, the leader
    /// id, the flag word, the city count, the population word, the losses by type and the alive mask. The rest of the
    /// writes (counter tables, leader table, stamps, per-type arrays, technology masks...) are
    /// state the engine does not hold.
    pub fn apply_new_civ_writes(&mut self, writes: &BTreeMap<u32, u8>) {
        let word = |a: u32| -> Option<u16> {
            Some(u16::from_le_bytes([
                *writes.get(&a)?,
                *writes.get(&(a + 1))?,
            ]))
        };
        let dword = |a: u32| -> Option<u32> {
            Some(u32::from_le_bytes([
                *writes.get(&a)?,
                *writes.get(&(a + 1))?,
                *writes.get(&(a + 2))?,
                *writes.get(&(a + 3))?,
            ]))
        };
        for r in 0..8u32 {
            let b = r * STRIDE;
            let u = r as usize;
            if let Some(v) = dword(0x5f68aa + b) {
                self.treasury[u] = v as i32;
            }
            if let Some(v) = writes.get(&(0x5f68bd + b)) {
                self.governments[u] = *v;
            }
            if let Some(v) = writes.get(&(0x5f68c6 + b)) {
                self.ai_state.reputation[u] = *v;
            }
            if let Some(v) = word(0x5f68c4 + b) {
                self.ai_state.civ_word_1c[u] = v as i16;
            }
            if let Some(v) = word(0x5f68ae + b) {
                self.ai_state.leader_ids[u] = v as i16;
            }
            if let Some(v) = word(0x5f68a0 + b) {
                self.ai_state.civ_flags[u] = v;
            }
            if let Some(v) = word(0x5f6910 + b) {
                self.city_counts[u] = v as i16;
            }
            if let Some(v) = word(0x5f6914 + b) {
                self.ai_state.population[u] = v as i16;
            }
            for kind in 0..80u32 {
                if let Some(v) = writes.get(&(0x5f69d0 + b + kind)) {
                    self.ai_state.casualties[u][kind as usize] = *v;
                }
            }
            for col in 0..8u32 {
                if let Some(v) = writes.get(&(0x5f68e8 + b + col)) {
                    self.ai_state.attitudes[u][col as usize] = *v;
                }
                if let Some(v) = dword(0x5f68c8 + b + 4 * col) {
                    self.diplomacy[u][col as usize] = v;
                }
            }
        }
        if let Some(v) = writes.get(&0x60765a) {
            self.ai_state.alive_mask = *v;
        }
    }
}

/// One unit record as slice C reads it: tile, map, owner byte (`+9`) and whether the slot is live
/// (the record's dword `+0x1e`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EndUnit {
    pub x: i32,
    pub y: i32,
    pub map: i32,
    pub owner: i8,
    pub live: bool,
}

/// The leader-table bytes slice C reads: the colour byte `0x606f4a + 60 * leader` (signed), the
/// first and second starting unit types `0x606f81`/`0x606f82`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct EndLeader {
    pub colour: i8,
    pub first: u8,
    pub second: u8,
}

/// What slice C (`0x4896e6` to the return) reads. The preset tables are the exe's `0x5d1508` and
/// `0x5d1538` (24 words each, by leader id) and the sweep's offsets `0x5d1620`/`0x5d1650` (21 signed
/// bytes each); they are inputs here, a wiring step supplies the original's constants.
#[derive(Debug, Clone)]
pub struct FinishInputs {
    pub civ: u8,
    pub human_mask: u8,
    /// The alive mask `0x60765a` as slices A and B leave it.
    pub alive_mask: u8,
    pub turn: i16,
    pub difficulty: u8,
    /// The words `0x607638` (bits `0x100`, `0x8000`) and `0x607640` (bit 2).
    pub game_flags: u16,
    pub option_word: u16,
    /// The map size words `0x6705a0`/`0x6705a2` and the active map `0x6762f8`.
    pub width: i32,
    pub height: i32,
    pub active_map: i32,
    /// The civ's leader word `0x5f68ae` after slice A, and its value on entry (restored on failure).
    pub leader: i16,
    pub saved_leader: i16,
    /// Slice A's [`NewCivInit::roll`].
    pub roll: i32,
    pub preset: [(i16, i16); 24],
    pub offsets: [(i8, i8); 21],
    pub leaders: [EndLeader; LEADER_COUNT],
    pub units: Vec<EndUnit>,
    /// The civ on screen `0x67a6e0`.
    pub current_civ: i32,
}

/// What slice C asks of the world: the tile's visibility byte (`0x56fff0(x, y, map)[+4]`), the
/// unit-type test `0x49ed55`, the palette reads `0x48c7e0` (three bytes) and `0x48c820`.
pub trait FinishEnv {
    fn visible(&self, x: i32, y: i32) -> u8;
    fn can_build(&self, civ: u8, kind: u8) -> bool;
    fn rgb(&self) -> (u8, u8, u8);
    fn shade(&self, civ: u8) -> i32;
}

/// Slice C's effects: the answer (1 placed, 0 civ removed, -1 removed and the game over), every
/// byte written (final values) and the callees not ported, in order: `delete:slot` (`0x56a8c2`),
/// `unit:type:civ:x:y:map` (`0x56a1c0`), `can:civ:-1:type` (`0x49ed55`), `rgb:8`, `shade:civ`,
/// `colour:ecx:word:index` (`0x58bc6d`), `sweep-start`/`sweep-end` and `claim:x:y:mask:1:1:map`
/// (`0x5711c9`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Finish {
    pub ret: i32,
    pub writes: BTreeMap<u32, u8>,
    pub calls: Vec<String>,
}

/// `0x566ae2`: a column wrapped into the map (unchanged on a flat world).
fn wrap_x(flat: bool, width: i32, x: i32) -> i32 {
    if flat {
        x
    } else if x < 0 {
        width + x
    } else if width > x {
        x
    } else {
        x - width
    }
}

/// Slice C of `0x488499(civ)`, from the search's accepted position `found = (x, y, attempts)` to
/// the return: see the module comment of `tools/new_civ_end_check.py`.
pub fn finish_civ(i: &FinishInputs, found: (i32, i32, i32), env: &dyn FinishEnv) -> Finish {
    let c = u32::from(i.civ);
    let b = c * STRIDE;
    let mut o = Out {
        writes: BTreeMap::new(),
        roll: 0,
    };
    let mut calls: Vec<String> = Vec::new();
    let human = i.human_mask & (1u32 << (c & 31)) as u8 != 0;
    let flat = i.game_flags & 0x8000 != 0;
    let inside = |x: i32, y: i32| x >= 0 && i.width > x && y >= 0 && i.height > y;
    let (mut x, mut y, mut attempts) = found;
    let leader = usize::try_from(i.leader).unwrap_or(0);
    // At turn 0 the leader's preset position replaces the searched one when it is on the map.
    if i.turn == 0 {
        let (px, py) = i.preset.get(leader).copied().unwrap_or((0, 0));
        if inside(i32::from(px), i32::from(py)) {
            x = i32::from(px);
            y = i32::from(py);
            attempts = 0;
        }
    }
    let rec = i.leaders.get(leader).copied().unwrap_or_default();
    let mut failed = i.roll != 0;
    if attempts > 2000 || y < 3 || i.height - 3 <= y {
        failed = true;
    }
    if !human {
        let v = (i32::from(rec.colour) + 3) as u8;
        o.byte(0x5f68bb + b, v);
        o.byte(0x5f68bc + b, 9u8.wrapping_sub(v));
    }
    // Too late, or no room: the civ is placed only if it is human.
    let mut removed = failed;
    if !removed {
        removed = if i.turn != 0 && i.game_flags & NO_RESTART != 0 {
            true
        } else {
            350 - 35 * i32::from(i.difficulty) < i32::from(i.turn)
        };
    }
    if removed && !human {
        let alive = i.alive_mask & !(1u32 << (c & 31)) as u8;
        o.byte(0x60765a, alive);
        o.word(0x5f68ae + b, i.saved_leader as u16);
        let left = (1..8).filter(|k| alive & (1u32 << k) as u8 != 0).count();
        let ret = if left < 2 {
            if i.option_word & 2 == 0 {
                o.dword(0x5f46f4, 3);
                o.word(0x607640, i.option_word | 2);
            }
            -1
        } else {
            0
        };
        o.dword(0x65be50, 0);
        return Finish {
            ret,
            writes: o.writes,
            calls,
        };
    }
    o.byte(0x5f68b8 + b, 1);
    // The barbarians' units near the start go.
    for (slot, u) in i.units.iter().enumerate().rev() {
        if !u.live || u.map != i.active_map || u.owner != 0 {
            continue;
        }
        if crate::placement::diamond_distance(i.width, flat, x, y, u.x, u.y) <= 8 {
            calls.push(format!("delete:{slot}"));
        }
    }
    if i.current_civ == c as i32 {
        o.word(0x61fb34, x as u16);
        o.word(0x61fb36, y as u16);
    }
    let unit = |kind: u8| format!("unit:{kind}:{}:{x}:{y}:{}", i.civ, i.active_map);
    calls.push(unit(rec.first));
    o.word(0x5f68b4 + b, x as u16);
    if i.turn > 20 && !failed && env.visible(x, y) & i.human_mask == 0 {
        calls.push(unit(rec.first));
        if i.turn > 40 {
            calls.push(format!("can:{}:-1:{}", i.civ, rec.second));
            if env.can_build(i.civ, rec.second) {
                calls.push(unit(rec.second));
            }
        }
    }
    // The civ's palette colour, then the 21 tiles around the start are shown to it.
    calls.push("rgb:8".to_string());
    let (a, bb, cc) = env.rgb();
    calls.push(format!("shade:{}", i.civ));
    let shade = env.shade(i.civ);
    let word = ((u32::from(cc) & 0xf8) >> 3)
        | ((u32::from(bb) & 0xf8) << 2)
        | ((u32::from(a) & 0xf8) << 7);
    calls.push(format!("colour:{:x}:{word}:{shade}", 0x5ec190 + 68 * c));
    calls.push("sweep-start".to_string());
    for (dx, dy) in i.offsets {
        let xx = wrap_x(flat, i.width, x + i32::from(dx));
        let yy = y + i32::from(dy);
        if inside(xx, yy) {
            calls.push(format!(
                "claim:{xx}:{yy}:{}:1:1:{}",
                1u32 << (c & 31),
                i.active_map
            ));
        }
    }
    calls.push("sweep-end".to_string());
    o.dword(0x65be50, 0);
    Finish {
        ret: 1,
        writes: o.writes,
        calls,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const VECTORS: &str = include_str!("../../../docs/evidence/new-civ-vectors.txt");

    /// The case generator of `tools/new_civ_check.py` (`Lcg`, `random_case`), draw for draw.
    struct Lcg(u32);

    impl Lcg {
        fn next(&mut self) -> u32 {
            self.0 = self.0.wrapping_mul(1664525).wrapping_add(1013904223);
            self.0 >> 16
        }

        fn below(&mut self, n: u32) -> u32 {
            self.next() % n
        }
    }

    struct Case {
        inputs: NewCivInputs,
        filter: Vec<bool>,
        draws: Vec<u32>,
    }

    fn case(seed: u32) -> Case {
        let mut g = Lcg(seed);
        let civ = [0u8, 1, 2, 3, 4, 5, 6, 7, 1, 2, 3][g.below(11) as usize];
        let k = g.below(5);
        let random_human = g.below(256) as u8;
        let human = [0, 0x02, 0x0a, 0xff, random_human][k as usize];
        let mut alive = g.below(256) as u8;
        if g.below(4) != 0 {
            alive |= 1 << civ;
        }
        let turn = [0i16, 0, 1, 5, 15, 120, 300][g.below(7) as usize];
        let (difficulty, net, mode) = (g.below(6) as u8, g.below(3) as u8, g.below(3) as u8);
        let box_word = [0i16, 1, 2, 4][g.below(4) as usize];
        let mut leaders = [Leader::default(); LEADER_COUNT];
        let sparse = g.below(20) == 0;
        for l in leaders.iter_mut() {
            let (near, mut other) = (g.below(100), g.below(8));
            if sparse {
                other = (u32::from(civ) + 1 + other % 7) % 8;
            }
            l.owner = if near < 20 && !sparse {
                i16::from(civ)
            } else {
                other as i16
            };
            l.used = [0u8, 0, 0, 1, 2, 5][g.below(6) as usize];
            l.alt = g.below(2) as u8;
            l.flag2 = g.below(256) as u8;
            l.name = g.below(30000) as i16;
            l.names = [g.below(30000) as i16, g.below(30000) as i16];
        }
        let mut preset = [0u8; 8];
        for p in preset.iter_mut() {
            let (pick, value) = (g.below(4), g.below(LEADER_COUNT as u32));
            *p = if pick < 3 { 255 } else { value as u8 };
        }
        let mut discoverer = [0u8; 100];
        discoverer.iter_mut().for_each(|d| *d = g.below(8) as u8);
        let mut knowers = [0u8; 100];
        knowers.iter_mut().for_each(|d| *d = g.below(256) as u8);
        let filter: Vec<bool> = (0..100).map(|_| g.below(2) == 1).collect();
        let draws: Vec<u32> = (0..400).map(|_| 1 + g.below(32767)).collect();
        let flags = g.below(65536) as u16;
        let name_byte = g.below(256) as u8;
        let mut slots = [0i8; 48];
        slots
            .iter_mut()
            .for_each(|s| *s = (g.below(256) as i32 - 128) as i8);
        let mut notes = [(0i16, 0i16, 0i8, 0i8); 16];
        for n in notes.iter_mut() {
            let (x, y) = (g.below(40) as i16, g.below(40) as i16);
            let t = [-1i8, 0, 1, 5, -1][g.below(5) as usize];
            *n = (x, y, t, g.below(10) as i8);
        }
        Case {
            inputs: NewCivInputs {
                civ,
                human_mask: human,
                alive_mask: alive,
                turn,
                difficulty,
                net_mode: net,
                game_mode: mode,
                box_word,
                leaders,
                preset,
                discoverer,
                knowers,
                flags,
                name_byte,
                slots,
                notes,
            },
            filter,
            draws,
        }
    }

    /// The native writes of a vector line as a byte map.
    fn expand(field: &str) -> BTreeMap<u32, u8> {
        let mut map = BTreeMap::new();
        if field.is_empty() {
            return map;
        }
        for run in field.split(',') {
            let (addr, data) = run.split_once(':').unwrap();
            let mut at = u32::from_str_radix(addr, 16).unwrap();
            for token in data.split('.') {
                if let Some((n, byte)) = token.split_once('x') {
                    let (n, byte) = (
                        n.parse::<u32>().unwrap(),
                        u8::from_str_radix(byte, 16).unwrap(),
                    );
                    for _ in 0..n {
                        map.insert(at, byte);
                        at += 1;
                    }
                } else {
                    for pair in token.as_bytes().chunks(2) {
                        let byte =
                            u8::from_str_radix(std::str::from_utf8(pair).unwrap(), 16).unwrap();
                        map.insert(at, byte);
                        at += 1;
                    }
                }
            }
        }
        map
    }

    /// The modelled words of a computer civ's setup land in the world.
    #[test]
    fn the_modelled_words_reach_the_world() {
        let mut world = crate::boot(&crate::tests_support::synthetic_save(), 1);
        world.treasury[2] = 500;
        world.diplomacy[2][1] = 0x2001;
        world.ai_state.attitudes[1][2] = 7;
        let mut found = None;
        for n in 0..400u32 {
            let seed = 0x488499 + 7919 * n;
            let c = case(seed);
            let draws = c.draws.clone();
            let mut used = 0;
            let mut rand = || {
                used += 1;
                draws[used - 1]
            };
            let got = new_civ_setup(&c.inputs, &mut rand, &|i| c.filter[i]);
            if c.inputs.civ == 2
                && c.inputs.human_mask & 4 == 0
                && got.end == NewCivEnd::SearchStarts
            {
                found = Some(got);
                break;
            }
        }
        let got = found.expect("a computer civ 2 reaching the search");
        world.apply_new_civ_writes(&got.writes);
        assert_eq!(world.treasury[2], 0);
        assert_eq!(world.governments[2], 1);
        assert_eq!(
            world.diplomacy[2][1], 0,
            "the treaty words are cleared both ways"
        );
        assert_eq!(world.diplomacy[1][2], 0);
        assert_eq!(
            world.ai_state.attitudes[1][2],
            world.ai_state.attitudes[2][1]
        );
        assert!(world.ai_state.attitudes[1][2] >= 10);
        assert_eq!(world.city_counts[2], 0);
        assert_eq!(
            world.ai_state.civ_flags[2] & 0x200 != 0,
            got.writes[&(0x5f7390 + 2 * STRIDE)] >= 0x15
        );
    }

    const START_VECTORS: &str = include_str!("../../../docs/evidence/start-position-vectors.txt");

    /// The position hash of `tools/start_position_check.py`.
    fn hash(x: i32, y: i32, salt: u64) -> u64 {
        let mut v =
            ((x as u64 * 73856093) ^ (y as u64 * 19349663) ^ (salt * 83492791)) & 0xffff_ffff;
        v ^= v >> 13;
        v = (v * 1274126177) & 0xffff_ffff;
        v >> 8
    }

    struct Hashed {
        map_calls: Vec<i32>,
    }

    impl StartHelpers for Hashed {
        fn select_map(&mut self, arg: i32) {
            self.map_calls.push(arg);
        }
        fn tile_quality(&self, x: i32, y: i32) -> i32 {
            (hash(x, y, 1) % 21) as i32
        }
        fn landmass(&self, x: i32, y: i32) -> usize {
            (hash(x, y, 2) % 9) as usize
        }
        fn is_ocean(&self, x: i32, y: i32) -> bool {
            hash(x, y, 3) % 100 < 25
        }
        fn site_a(&self, x: i32, y: i32) -> bool {
            hash(x, y, 4) % 100 < 30
        }
        fn site_b(&self, x: i32, y: i32) -> i32 {
            (hash(x, y, 5) % 5) as i32 - 2
        }
        fn site_c(&self, x: i32, y: i32) -> bool {
            hash(x, y, 6) % 100 < 20
        }
        fn nearest_city_distance(&self, x: i32, y: i32) -> Option<i32> {
            if hash(x, y, 7).is_multiple_of(4) {
                None
            } else {
                Some((hash(x, y, 9) % 25) as i32)
            }
        }
    }

    /// The extra inputs `extras()` of `tools/start_position_check.py` draws from the seed.
    struct Extras {
        flat: bool,
        width: i32,
        height: i32,
        units: Vec<(i32, i32, i32, bool)>,
        words: Vec<i16>,
        sums: Vec<Vec<u32>>,
        leader_bytes: Vec<u8>,
        leader_id: u16,
    }

    fn extras(seed: u32) -> Extras {
        let mut g = Lcg(seed ^ 0x5a5a5a5a);
        let flat = g.below(2) == 1;
        let width = [20, 40, 60, 90, 120][g.below(5) as usize];
        let height = [16, 20, 30, 50, 70][g.below(5) as usize];
        let mut units = Vec::new();
        for _ in 0..g.below(13) {
            let alive = g.below(3) != 0;
            let map = [0, 0, 0, 1][g.below(4) as usize];
            let x = g.below(width as u32) as i32;
            let y = g.below(height as u32) as i32;
            units.push((x, y, map, alive));
        }
        let words = (0..9).map(|_| g.below(41) as i16).collect();
        let mut sums = Vec::new();
        for _ in 0..8 {
            let mut row = Vec::new();
            for _ in 0..9 {
                let t = 1 + g.below(4);
                row.push([0, 0, 0, t][g.below(4) as usize]);
            }
            sums.push(row);
        }
        let leader_bytes = (0..21).map(|_| g.below(5) as u8).collect();
        let leader_id = g.below(21) as u16;
        Extras {
            flat,
            width,
            height,
            units,
            words,
            sums,
            leader_bytes,
            leader_id,
        }
    }

    /// Helpers with fixed answers, counting the attempts (one `tile_quality` call each).
    struct Fixed {
        calls: std::cell::Cell<i32>,
        quality: i32,
        distance: Option<i32>,
        site_a: bool,
        /// Accept only once this many attempts were made, and only a position with this x.
        accept_from: Option<(i32, i32)>,
    }

    impl Fixed {
        fn new() -> Self {
            Self {
                calls: std::cell::Cell::new(0),
                quality: 99,
                distance: Some(20),
                site_a: false,
                accept_from: None,
            }
        }
    }

    impl StartHelpers for Fixed {
        fn select_map(&mut self, _arg: i32) {}
        fn tile_quality(&self, _x: i32, _y: i32) -> i32 {
            self.calls.set(self.calls.get() + 1);
            self.quality
        }
        fn landmass(&self, _x: i32, _y: i32) -> usize {
            0
        }
        fn is_ocean(&self, x: i32, _y: i32) -> bool {
            self.accept_from
                .is_some_and(|(from, want)| self.calls.get() < from || x != want)
        }
        fn site_a(&self, _x: i32, _y: i32) -> bool {
            self.site_a
        }
        fn site_b(&self, _x: i32, _y: i32) -> i32 {
            -1
        }
        fn site_c(&self, _x: i32, _y: i32) -> bool {
            false
        }
        fn nearest_city_distance(&self, _x: i32, _y: i32) -> Option<i32> {
            self.distance
        }
    }

    fn start(turn: i16, flat: bool, width: i32, height: i32) -> StartInputs {
        StartInputs {
            civ: 2,
            human_mask: 0,
            alive_mask: 4,
            turn,
            flat,
            width,
            height,
            units: Vec::new(),
            landmass_words: vec![100],
            landmass_cities: vec![0],
            leader_byte: 0,
        }
    }

    fn found(i: &StartInputs, h: &mut Fixed) -> (i32, i32, i32) {
        let mut rand = || 0u32;
        match start_search(i, &mut rand, h).end {
            StartEnd::Found { x, y, attempts, .. } => (x, y, attempts),
            other => panic!("{other:?}"),
        }
    }

    /// The boundaries the recorded contexts do not reach (the hashed helpers give no control over
    /// the attempt number): each case isolates one test.
    #[test]
    fn native_start_position_vectors_boundaries() {
        // A flat map just wider than 80 (and at least 40 high) uses the margin: x and y start at 8.
        let mut h = Fixed::new();
        assert_eq!(found(&start(5, true, 81, 40), &mut h), (8, 8, 1));
        // Not wider (80) or not as high (39): the plain range, 0 for a zero draw.
        let mut h = Fixed::new();
        assert_eq!(found(&start(5, true, 80, 40), &mut h), (0, 8, 1));
        let mut h = Fixed::new();
        assert_eq!(found(&start(5, true, 81, 39), &mut h), (8, 0, 1));
        // The margin ends at the 1,500th attempt: x = 8 is only accepted from then on, so a search
        // that left the margin one attempt early would not stop there.
        let mut h = Fixed::new();
        h.accept_from = Some((1500, 8));
        assert_eq!(found(&start(5, true, 100, 50), &mut h), (8, 8, 1500));
        // A neighbouring city's distance below 2 rejects through attempt 2000, and 2001 accepts.
        let mut h = Fixed::new();
        h.distance = Some(1);
        assert_eq!(found(&start(5, false, 40, 30), &mut h).2, 2001);
        // So does a site test `0x57093f`.
        let mut h = Fixed::new();
        h.site_a = true;
        assert_eq!(found(&start(5, false, 40, 30), &mut h).2, 2001);
        // After turn 200 a landmass that holds other civs' cities is refused; at 200 it is not.
        let mut crowded = start(200, false, 40, 30);
        crowded.landmass_cities = vec![3];
        assert_eq!(found(&crowded, &mut Fixed::new()).2, 1);
        crowded.turn = 201;
        assert_eq!(found(&crowded, &mut Fixed::new()).2, 2001);
    }

    /// Slice A then slice B on the same seeded case against `tools/start_position_check.py`.
    #[test]
    fn native_start_position_vectors() {
        let (mut found, mut returned, mut late, mut turn0, mut later) = (0, 0, 0, 0, 0);
        for line in START_VECTORS.lines().filter(|l| !l.starts_with('#')) {
            let f: Vec<&str> = line.split(' ').collect();
            let seed: u32 = f[0].parse().unwrap();
            let Case {
                inputs,
                filter,
                draws,
            } = case(seed);
            let ex = extras(seed);
            let mut used = 0usize;
            let mut rand = || {
                let v = draws[used % draws.len()];
                used += 1;
                v
            };
            let a = new_civ_setup(&inputs, &mut rand, &|i| filter[i]);
            let b = u32::from(inputs.civ) * STRIDE;
            let (end, result, draws_total, x, y, attempts, dist, mut flag, map_calls);
            match a.end {
                NewCivEnd::Returned(v) => {
                    (end, result) = ("return", v);
                    (x, y, attempts, dist) = (0, 0, 0, 0);
                    map_calls = Vec::new();
                    draws_total = a.draws;
                    flag = a.writes.get(&0x65be50).copied().unwrap_or(0);
                }
                NewCivEnd::SearchStarts => {
                    let leader =
                        match (a.writes.get(&(0x5f68ae + b)), a.writes.get(&(0x5f68af + b))) {
                            (Some(&lo), Some(&hi)) => u16::from_le_bytes([lo, hi]),
                            _ => ex.leader_id,
                        };
                    let start = StartInputs {
                        civ: inputs.civ,
                        human_mask: inputs.human_mask,
                        alive_mask: a
                            .writes
                            .get(&0x60765a)
                            .copied()
                            .unwrap_or(inputs.alive_mask),
                        turn: inputs.turn,
                        flat: ex.flat,
                        width: ex.width,
                        height: ex.height,
                        units: ex
                            .units
                            .iter()
                            .filter(|u| u.2 == 0 && u.3)
                            .map(|u| (u.0, u.1))
                            .collect(),
                        landmass_words: ex.words.clone(),
                        landmass_cities: (0..9)
                            .map(|lm| (1..8).map(|civ| ex.sums[civ][lm]).sum())
                            .collect(),
                        leader_byte: ex.leader_bytes[usize::from(leader) % 21],
                    };
                    let mut helpers = Hashed {
                        map_calls: Vec::new(),
                    };
                    let got = start_search(&start, &mut rand, &mut helpers);
                    draws_total = a.draws + got.draws;
                    map_calls = helpers.map_calls;
                    flag = a.writes.get(&0x65be50).copied().unwrap_or(0);
                    match got.end {
                        StartEnd::Returned(v) => {
                            (end, result) = ("return", v);
                            (x, y, attempts, dist) = (0, 0, 0, 0);
                            flag = 0;
                        }
                        StartEnd::Found {
                            x: fx,
                            y: fy,
                            attempts: fa,
                            dist: fd,
                        } => {
                            (end, result) = ("search", 0);
                            (x, y, attempts, dist) = (fx, fy, fa, fd);
                        }
                    }
                }
            }
            let calls = if map_calls.is_empty() {
                "-".to_string()
            } else {
                map_calls
                    .iter()
                    .map(i32::to_string)
                    .collect::<Vec<_>>()
                    .join(",")
            };
            let mine = format!(
                "{seed} {} {} {end} {result} {draws_total} {x} {y} {attempts} {dist} {flag} {calls}",
                inputs.civ, inputs.turn
            );
            // The native `result` is the register at a stop: only a return's answer counts.
            let native: Vec<&str> = line.split(' ').collect();
            let mut want = native.clone();
            let own: Vec<String> = mine.split(' ').map(str::to_string).collect();
            if native[3] == "search" {
                want[4] = "0";
            }
            assert_eq!(own.join(" "), want.join(" "), "{line}");
            if end == "search" {
                found += 1;
                late += usize::from(attempts > 2000);
                if inputs.turn == 0 {
                    turn0 += 1;
                } else {
                    later += 1;
                }
            } else {
                returned += 1;
            }
        }
        assert!(
            found > 500 && returned > 400 && late > 10 && turn0 > 200 && later > 200,
            "{found} {returned} {late} {turn0} {later}"
        );
    }

    #[test]
    fn native_new_civ_vectors() {
        let (mut stops, mut returns, mut grants, mut leaders) = (0, 0, 0, 0);
        for line in VECTORS.lines().filter(|l| !l.starts_with('#')) {
            let f: Vec<&str> = line.splitn(9, ' ').collect();
            let seed: u32 = f[0].parse().unwrap();
            let Case {
                inputs,
                filter,
                draws,
            } = case(seed);
            let mut used = 0;
            let mut rand = || {
                let v = draws[used];
                used += 1;
                v
            };
            let got = new_civ_setup(&inputs, &mut rand, &|i| filter[i]);
            let ended = match got.end {
                NewCivEnd::SearchStarts => "stop".to_string(),
                NewCivEnd::Returned(_) => "return".to_string(),
            };
            assert_eq!(ended, f[3], "{line}");
            if let NewCivEnd::Returned(v) = got.end {
                assert_eq!(v.to_string(), f[4], "{line}");
                returns += 1;
            } else {
                stops += 1;
            }
            assert_eq!(got.draws.to_string(), f[5], "draws {line}");
            let native_grants: Vec<u8> = if f[6] == "-" {
                Vec::new()
            } else {
                f[6].split(',').map(|v| v.parse().unwrap()).collect()
            };
            assert_eq!(got.granted, native_grants, "grants {line}");
            grants += native_grants.len();
            let native_notes: Vec<(i16, i16, i8, i8)> = if f[7] == "-" {
                Vec::new()
            } else {
                f[7].split(',')
                    .map(|n| {
                        let v: Vec<i32> = n.split(':').map(|x| x.parse().unwrap()).collect();
                        (v[0] as i16, v[1] as i16, v[2] as i8, v[3] as i8)
                    })
                    .collect()
            };
            assert_eq!(got.notes, native_notes, "notes {line}");
            let native = expand(f.get(8).copied().unwrap_or(""));
            if got.writes != native {
                let mut diffs = Vec::new();
                for a in got.writes.keys().chain(native.keys()) {
                    if got.writes.get(a) != native.get(a) {
                        diffs.push(format!(
                            "{a:x}: port {:?} native {:?}",
                            got.writes.get(a),
                            native.get(a)
                        ));
                    }
                }
                diffs.sort();
                diffs.dedup();
                panic!(
                    "seed {seed} civ {}: {} byte differences, first {:?}\n{line}",
                    inputs.civ,
                    diffs.len(),
                    &diffs[..diffs.len().min(70)]
                );
            }
            leaders += usize::from(
                got.writes
                    .contains_key(&0x5f68ae_u32.wrapping_add(u32::from(inputs.civ) * STRIDE)),
            );
        }
        assert!(
            stops > 600 && returns > 300 && grants > 2000 && leaders > 300,
            "{stops} {returns} {grants} {leaders}"
        );
    }
    const END_VECTORS: &str = include_str!("../../../docs/evidence/new-civ-end-vectors.txt");

    /// The inputs `end_extras()` of `tools/new_civ_end_check.py` draws from the seed.
    struct EndExtras {
        turn: i16,
        preset: [(i16, i16); 24],
        offsets: [(i8, i8); 21],
        leaders: [EndLeader; LEADER_COUNT],
        owners: Vec<i8>,
        current: i32,
        rgb: (u8, u8, u8),
        shade: i32,
        can: bool,
        salt: u32,
        g100: bool,
        opt2: bool,
    }

    fn end_extras(seed: u32, civ: u8, turn: i16, difficulty: u8, ex: &Extras) -> EndExtras {
        let mut g = Lcg(seed ^ 0x0c0ffee);
        let mut turn = turn;
        if g.below(3) == 0 {
            let d = i16::from(difficulty);
            turn = [21, 30, 40, 41, 45, 200, 350 - 35 * d, 351 - 35 * d][g.below(8) as usize];
        }
        let mut preset = [(0i16, 0i16); 24];
        for p in &mut preset {
            let px = g.below(ex.width as u32 + 6) as i32 - 3;
            let py = g.below(ex.height as u32 + 6) as i32 - 3;
            *p = (px as i16, py as i16);
        }
        let mut offsets = [(0i8, 0i8); 21];
        for o in &mut offsets {
            let dx = g.below(9) as i32 - 4;
            let dy = g.below(9) as i32 - 4;
            *o = (dx as i8, dy as i8);
        }
        let mut leaders = [EndLeader::default(); LEADER_COUNT];
        for l in &mut leaders {
            l.colour = (g.below(40) as i32 - 20) as i8;
        }
        for l in &mut leaders {
            let first = g.below(60) as u8 + 1;
            let second = g.below(60) as u8 + 1;
            l.first = first;
            l.second = second;
        }
        let owners = ex
            .units
            .iter()
            .map(|_| [0, 0, 0, 1, 2][g.below(5) as usize])
            .collect();
        let current = if g.below(2) != 0 {
            i32::from(civ)
        } else {
            g.below(8) as i32
        };
        let rgb = (g.below(256) as u8, g.below(256) as u8, g.below(256) as u8);
        let shade = g.below(1000) as i32;
        let can = g.below(2) != 0;
        let salt = g.below(256);
        let g100 = g.below(4) == 0;
        let opt2 = g.below(2) == 1;
        EndExtras {
            turn,
            preset,
            offsets,
            leaders,
            owners,
            current,
            rgb,
            shade,
            can,
            salt,
            g100,
            opt2,
        }
    }

    /// The world's answers slice C asks, as the probe's setup writes them.
    struct EndEnv {
        row: i32,
        rgb: (u8, u8, u8),
        shade: i32,
        can: bool,
        salt: u32,
    }

    impl FinishEnv for EndEnv {
        fn visible(&self, x: i32, y: i32) -> u8 {
            let index = (self.row * y + (x >> 1)) as u32;
            (index.wrapping_mul(37).wrapping_add(self.salt) & 0xff) as u8
        }
        fn can_build(&self, _civ: u8, _kind: u8) -> bool {
            self.can
        }
        fn rgb(&self) -> (u8, u8, u8) {
            self.rgb
        }
        fn shade(&self, _civ: u8) -> i32 {
            self.shade
        }
    }

    /// Slices A, B and C on the same seeded case against `tools/new_civ_end_check.py`.
    #[test]
    fn native_new_civ_end_vectors() {
        let (mut placed, mut removed, mut over, mut kills, mut extra, mut preset, mut claims) =
            (0, 0, 0, 0, 0, 0, 0);
        for line in END_VECTORS.lines().filter(|l| !l.starts_with('#')) {
            let f: Vec<&str> = line.split(' ').collect();
            let seed: u32 = f[0].parse().unwrap();
            let Case {
                mut inputs,
                filter,
                draws,
            } = case(seed);
            let ex = extras(seed);
            let ee = end_extras(seed, inputs.civ, inputs.turn, inputs.difficulty, &ex);
            inputs.turn = ee.turn;
            let mut used = 0usize;
            let mut rand = || {
                let v = draws[used % draws.len()];
                used += 1;
                v
            };
            let a = new_civ_setup(&inputs, &mut rand, &|i| filter[i]);
            let b = u32::from(inputs.civ) * STRIDE;
            let head = format!("{seed} {} {}", inputs.civ, inputs.turn);
            let mut mine = format!("{head} skip");
            if a.end == NewCivEnd::SearchStarts {
                let leader = match (a.writes.get(&(0x5f68ae + b)), a.writes.get(&(0x5f68af + b))) {
                    (Some(&lo), Some(&hi)) => u16::from_le_bytes([lo, hi]),
                    _ => ex.leader_id,
                };
                let alive_mask = a
                    .writes
                    .get(&0x60765a)
                    .copied()
                    .unwrap_or(inputs.alive_mask);
                let start = StartInputs {
                    civ: inputs.civ,
                    human_mask: inputs.human_mask,
                    alive_mask,
                    turn: inputs.turn,
                    flat: ex.flat,
                    width: ex.width,
                    height: ex.height,
                    units: ex
                        .units
                        .iter()
                        .filter(|u| u.2 == 0 && u.3)
                        .map(|u| (u.0, u.1))
                        .collect(),
                    landmass_words: ex.words.clone(),
                    landmass_cities: (0..9)
                        .map(|lm| (1..8).map(|civ| ex.sums[civ][lm]).sum())
                        .collect(),
                    leader_byte: ex.leader_bytes[usize::from(leader) % 21],
                };
                let mut helpers = Hashed {
                    map_calls: Vec::new(),
                };
                let got = start_search(&start, &mut rand, &mut helpers);
                if let StartEnd::Found { x, y, attempts, .. } = got.end {
                    let fin = FinishInputs {
                        civ: inputs.civ,
                        human_mask: inputs.human_mask,
                        alive_mask,
                        turn: inputs.turn,
                        difficulty: inputs.difficulty,
                        game_flags: if ex.flat { 0x8000 } else { 0 }
                            | if ee.g100 { 0x100 } else { 0 },
                        option_word: if ee.opt2 { 2 } else { 0 },
                        width: ex.width,
                        height: ex.height,
                        active_map: 0,
                        leader: leader as i16,
                        saved_leader: ex.leader_id as i16,
                        roll: a.roll,
                        preset: ee.preset,
                        offsets: ee.offsets,
                        leaders: ee.leaders,
                        units: ex
                            .units
                            .iter()
                            .zip(&ee.owners)
                            .map(|(u, &owner)| EndUnit {
                                x: u.0,
                                y: u.1,
                                map: u.2,
                                owner,
                                live: u.3,
                            })
                            .collect(),
                        current_civ: ee.current,
                    };
                    let env = EndEnv {
                        row: (ex.width & !1) / 2,
                        rgb: ee.rgb,
                        shade: ee.shade,
                        can: ee.can,
                        salt: ee.salt,
                    };
                    let done = finish_civ(&fin, (x, y, attempts), &env);
                    let writes = if done.writes.is_empty() {
                        "-".to_string()
                    } else {
                        done.writes
                            .iter()
                            .map(|(a, v)| format!("{a:x}={v:x}"))
                            .collect::<Vec<_>>()
                            .join(",")
                    };
                    let calls = if done.calls.is_empty() {
                        "-".to_string()
                    } else {
                        done.calls.join(",")
                    };
                    mine = format!(
                        "{head} done {} {x} {y} {attempts} {} {} {writes} {calls}",
                        done.ret, a.roll, ex.leader_id
                    );
                    match done.ret {
                        1 => placed += 1,
                        0 => removed += 1,
                        _ => over += 1,
                    }
                    kills += usize::from(done.calls.iter().any(|c| c.starts_with("delete:")));
                    extra += usize::from(
                        done.calls.iter().filter(|c| c.starts_with("unit:")).count() >= 2,
                    );
                    claims += done
                        .calls
                        .iter()
                        .filter(|c| c.starts_with("claim:"))
                        .count();
                    preset += usize::from(
                        inputs.turn == 0
                            && done.ret == 1
                            && done.calls.iter().any(|c| {
                                c.starts_with("unit:") && !c.contains(&format!(":{x}:{y}:"))
                            }),
                    );
                }
            }
            assert_eq!(mine, line, "{line}");
        }
        assert!(
            placed > 600 && removed > 300 && over > 30 && kills > 150 && extra > 100,
            "{placed} {removed} {over} {kills} {extra} {preset} {claims}"
        );
        assert!(preset > 20 && claims > 8000, "{preset} {claims}");
    }
    fn end_base() -> (FinishInputs, EndEnv) {
        let mut leaders = [EndLeader::default(); LEADER_COUNT];
        for (k, l) in leaders.iter_mut().enumerate() {
            *l = EndLeader {
                colour: k as i8,
                first: 10 + k as u8,
                second: 40 + k as u8,
            };
        }
        (
            FinishInputs {
                civ: 2,
                human_mask: 0x01,
                alive_mask: 0b0000_1110,
                turn: 100,
                difficulty: 1,
                game_flags: 0,
                option_word: 0,
                width: 60,
                height: 30,
                active_map: 0,
                leader: 3,
                saved_leader: 5,
                roll: 0,
                preset: [(-1, -1); 24],
                offsets: [(0, 0); 21],
                leaders,
                units: Vec::new(),
                current_civ: 7,
            },
            EndEnv {
                row: 30,
                rgb: (0, 0, 0),
                shade: 0,
                can: false,
                salt: 0,
            },
        )
    }

    /// The boundaries the recorded cases do not reach exactly: the attempts and row limits of a
    /// failed placement, the turn limit `350 - 35 * difficulty` and the radius-8 clearing of
    /// barbarian units.
    #[test]
    fn native_new_civ_end_boundaries() {
        let ret = |tweak: &dyn Fn(&mut FinishInputs), found: (i32, i32, i32)| {
            let (mut i, env) = end_base();
            tweak(&mut i);
            finish_civ(&i, found, &env).ret
        };
        let none: &dyn Fn(&mut FinishInputs) = &|_| {};
        assert_eq!(ret(none, (10, 10, 2000)), 1);
        assert_eq!(ret(none, (10, 10, 2001)), 0);
        assert_eq!(ret(none, (10, 2, 5)), 0);
        assert_eq!(ret(none, (10, 3, 5)), 1);
        assert_eq!(ret(none, (10, 26, 5)), 1);
        assert_eq!(ret(none, (10, 27, 5)), 0);
        assert_eq!(ret(&|i| i.turn = 315, (10, 10, 5)), 1);
        assert_eq!(ret(&|i| i.turn = 316, (10, 10, 5)), 0);
        assert_eq!(ret(&|i| (i.turn, i.difficulty) = (175, 5), (10, 10, 5)), 1);
        assert_eq!(ret(&|i| (i.turn, i.difficulty) = (176, 5), (10, 10, 5)), 0);
        // A human is placed whatever the limit; the last civ left ends the game.
        assert_eq!(
            ret(&|i| (i.human_mask, i.turn) = (0x04, 316), (10, 10, 5)),
            1
        );
        assert_eq!(ret(&|i| i.alive_mask = 0b0000_0110, (10, 2, 5)), -1);
        assert_eq!(ret(&|i| i.alive_mask = 0b0000_1110, (10, 2, 5)), 0);
        // A searched position that gave up (more than 2,000 attempts) is replaced at turn 0 by an
        // inside preset, and the attempts restart from 0: the civ is placed there.
        let preset = |inside: bool| {
            move |i: &mut FinishInputs| {
                i.turn = 0;
                i.preset[3] = if inside { (12, 12) } else { (-1, -1) };
            }
        };
        assert_eq!(ret(&preset(true), (10, 10, 2001)), 1);
        assert_eq!(ret(&preset(false), (10, 10, 2001)), 0);
        // A human placed despite the failure flag gets no extra starting units (the routine's
        // earlier part returns before this for a human after turn 0, so only a direct call shows it).
        let units = |roll: i32| {
            let (mut i, env) = end_base();
            (i.human_mask, i.turn, i.roll) = (0x04, 30, roll);
            finish_civ(&i, (10, 11, 5), &env)
                .calls
                .iter()
                .filter(|c| c.starts_with("unit:"))
                .count()
        };
        assert_eq!((units(0), units(1)), (2, 1));
        // The barbarian clearing: find a unit tile at distance exactly 8 and one at 9.
        let (w, at) = (60, (20, 10));
        let spot = |want: i32| {
            (0..w)
                .flat_map(|x| (0..30).map(move |y| (x, y)))
                .find(|&(x, y)| {
                    crate::placement::diamond_distance(w, false, at.0, at.1, x, y) == want
                })
                .unwrap()
        };
        let (near, far) = (spot(8), spot(9));
        let unit = |(x, y): (i32, i32)| EndUnit {
            x,
            y,
            map: 0,
            owner: 0,
            live: true,
        };
        let (mut i, env) = end_base();
        i.units = vec![unit(near), unit(far)];
        let done = finish_civ(&i, (at.0, at.1, 5), &env);
        assert!(
            done.calls.contains(&"delete:0".to_string()),
            "{:?}",
            done.calls
        );
        assert!(!done.calls.contains(&"delete:1".to_string()));
    }
}
