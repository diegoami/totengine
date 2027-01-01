//! The unit AI's ferry ring search: `0x50ee31` from `0x5135f7` to `0x514344` (#114), from the
//! unpatched `civ2.bak` routine executed by the `tools/ai_ring_*_check.py` probes (evidence README
//! §The ferry ring search).
//!
//! The ring search walks the eight neighbours of the unit's tile (the offsets `0x5d1600`/`0x5d1610`,
//! index `-0x5c`) and scores the ones that pass its gates. The routine is ported in blocks, each
//! entered from a sentinel frame by its own probe:
//!
//! * **the tile gate** (`0x513629`..`0x5137ff`, [`WorldState::ring_gate`]): the wrapped column and
//!   the row are on the map (`0x4030f0`); the tile is not ocean (`0x57012c`); the unit's type may
//!   stand on it (`0x57073a`: the type's `@UNITS_ADVANCED` field G bit `0x10`, else the landing
//!   table's byte for the terrain is not -2); no foreign unit holds it (`0x57054f`, the tile owner
//!   of a tile with a unit); an own stack there has fewer than two units (`0x5691ed` and the stack
//!   counter `0x56b64b(head, 2)`). It then sets `-0x130` to 1 when the nearest city `-0x84`
//!   belongs to another civ that has treaty bit 4 with this one (`0x5f68c8`) and the nearest
//!   distance `-0x178` is at most 3. The block leaves at `0x5137ff` with the tile accepted or at
//!   `0x514287` when the ring is exhausted.
//!
//! * **the stack scan** (`0x5137ff`..`0x513b77`, [`WorldState::ring_scan`]): the accepted tile's
//!   landmass `-0x174` (`0x5701d1`) is read and the flags `-0xd8`, `-0x140` and `-0xbc` start at 0.
//!   With role-mask bit `0x80` and the tile on the nearest city's landmass `-0x100`, the unit's
//!   stack is walked from its head (`0x56909a`/`0x568fdf`): a member whose type role is 7 sets
//!   `-0x40` to its home city (byte `+0x12`, 255 none), the last one winning; with none, `-0x40`
//!   is the civ's own city nearest to the tile (`0x42fffc`), at least 0. `-0x140` is 1 unless the
//!   unit's mission byte `+0xe` is `0x33`; it drops to 0 when the `-0x40` city shares the landmass
//!   `-0x100` and lies within 16 steps of the nearest city (`0x566dad`), when the nearest city
//!   is the civ's own and smaller than 8 or within 16 steps of the `-0x40` city, and when the
//!   nearest city is one of its trade partners. Without the mask bit a set `-0x130` goes on to the
//!   next tile (`0x513629`); every other path ends at `0x513b77`.
//! * **the tile flag** (`0x513b77`..`0x513fef`, [`WorldState::ring_flag`]): `-0xd8`, whether to
//!   land on the tile, from the per-civ, per-landmass tables `0x5f6a70` (word), `0x5f6e70`
//!   (city count byte, weighed by `0x50cd73`), `0x5f7270` (counter) and `0x5f7170` (mark byte) and
//!   the landmass records `0x61bca8`: raised when the word is below the weight and the counter is not 4,
//!   when no cities and the word is below 8, when the counter's bit meets mask bits 0/1, when the
//!   nearest city (another, far from the own, within 3 of the unit, on this landmass) is a human
//!   civ's at war with this one, when go-to orders `0x0c` aim at this landmass without mission
//!   `0x33` (also `-0x16c = 1`), when the unit is hurt (class above 1) and when the tile is a city
//!   tile held by no or another civ that is hostile (`0x45485b(me, holder)`; for no holder the
//!   routine reads the bytes before the treaty row, so its answer is an input). Without mask bit
//!   `0x20` and with the mark byte clear, a landmass with no words and at least 50 tiles is marked
//!   (`0x5f7170 |= 0x80`, `-0xbc = 1`), any other clears `-0xd8`; a mark byte with bits 1/4 clears it
//!   for `-0xa4`; `-0x13c` clears it. The unit's byte `+0xf` takes the turn's low three bits when
//!   `-0x16c` is set and the tile is not wanted (`-0x13c` clear and `-0xd8` clear, else `-0x140`
//!   clear).
//! * **the actions** (`0x513fef`..`0x514287`, [`WorldState::ring_act`]): a wanted tile (`-0xd8`)
//!   on a landmass record whose word `0x61bcaa` is at least 5 and a row strictly inside the map
//!   (`1 < y < height - 2`, the map height `0x6705a2`) lets a unit with a full move (`0x568f99` not
//!   below the move unit `0x5f5eb8`; not at distance 0 with `-0xf4 == 1`) take the coast
//!   direction `0x5057b1` (`-0xc4`; any direction but none/8 sets the mission byte `+0xe = 0x62`
//!   and leaves at `0x51b1cf`); else it lands: the AI note `0x4796d0(me, x, y, 2, 5, map)` when the
//!   civ's counter `0x5f7270` is 0, mission `0x55`, spend all movement (`0x56cddc`), orders `0xff`,
//!   the mask loses bit `0x80` when `-0x140` is clear, and `0x505a80(unit, mask, -0xbc)` clears
//!   the sentried (orders 3) stack mates whose role bit is in the mask, only the first when
//!   `-0xbc` is set (`0x51b1ca`). Without `-0xd8`, a set `-0x140` on such a row does the same with
//!   mission `0x75`, the mask `0x80` (`| 2` when `-0x130` is clear), the stack clear before the
//!   orders (`0x51b1c5`). Otherwise a turn whose low two bits are clear drops the unit's orders
//!   to `0xff`, and the scan goes on (`0x513629`).
//! * **the tail** (`0x514287`..`0x514344`, [`WorldState::ring_tail`]): a unit whose moves left are
//!   at most the move unit and whose orders are go-to `0x0c` tells the AI the midpoint of its
//!   tile and destination (`0x4796d0(me, x, y, 2, 3, map)`).
//!
//! * **the whole search** ([`WorldState::ring_search`]) runs the blocks in the original's order over the
//!   ring, carrying the locals that persist across tiles (`-0x16c`, the mark bytes, the unit's orders and
//!   byte `+0xf`); `tools/ai_ring_check.py` checks the composition against the whole routine.
//!
//! **Not wired** (the built-in AI has none of the unit AI's frame).

use crate::site::SiteMap;
use crate::WorldState;
use std::collections::BTreeMap;
use tot_kit::Rules;

/// The ring's offsets `0x5d1600`/`0x5d1610`, directions 0..7.
pub const RING: [(i32, i32); 8] = [
    (1, -1),
    (2, 0),
    (1, 1),
    (0, 2),
    (-1, 1),
    (-2, 0),
    (-1, -1),
    (0, -2),
];

/// `@UNITS_ADVANCED` field G bit `0x10`: the type stands on any terrain (`0x57073a`).
const STANDS_ANYWHERE: u8 = 0x10;

fn put(f: &mut BTreeMap<u32, u32>, off: u32, v: i64) {
    f.insert(off, v as i32 as u32);
}

/// What the tile gate reads from the unit AI's frame and tables.
#[derive(Debug, Clone)]
pub struct RingGateInputs {
    /// The loop index `-0x5c` on entry (the previous index: -1 starts the scan).
    pub start: i32,
    /// The nearest city `-0x84` (a slot, -1 none).
    pub nearest: i32,
    /// The nearest city's distance `-0x178`.
    pub nearest_dist: i32,
    /// The landing table's row of the active map (`0x66f8c6 + 24 * terrain`), per terrain.
    pub landing: [i8; 16],
}

/// What the tile gate answers.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RingGate {
    /// The exit: `5137ff` (a tile accepted) or `514287` (the ring is exhausted).
    pub stop: &'static str,
    /// Every frame local written (final values).
    pub frame: BTreeMap<u32, u32>,
}

impl WorldState {
    /// The ring search's tile gate (`0x513629`..`0x5137ff`); see the module documentation.
    pub fn ring_gate(&self, rules: &Rules, unit: usize, inp: &RingGateInputs) -> RingGate {
        let mut out = RingGate {
            stop: "514287",
            frame: BTreeMap::new(),
        };
        let Some(u) = self.units.get(unit).filter(|u| u.id != 0) else {
            return out;
        };
        let me = i32::from(u.owner & 0x0F);
        let (ux, uy) = (i32::from(u.x), i32::from(u.y));
        let anywhere = rules.unit_advanced_flags(usize::from(u.type_id)) & STANDS_ANYWHERE != 0;
        let mut sites = SiteMap::from_world(self);
        sites.landing = [inp.landing; 4];
        let mut i = inp.start + 1;
        loop {
            put(&mut out.frame, 0x5c, i64::from(i));
            if i >= 8 {
                return out;
            }
            let (dx, dy) = RING[i as usize];
            let x = self.wrap_x(dx + ux);
            let y = dy + uy;
            put(&mut out.frame, 0x17c, i64::from(x));
            put(&mut out.frame, 0x70, i64::from(y));
            i += 1;
            if !sites.inside(x, y) || sites.is_ocean(x, y, 0) {
                continue;
            }
            if !(anywhere || !sites.site_c(x, y, 0)) {
                continue;
            }
            let holder = sites.unit_owner(x, y, 0);
            put(&mut out.frame, 0x74, i64::from(holder));
            if holder >= 0 && holder != me {
                continue;
            }
            if holder == me {
                let head = self.unit_head_at(x, y, false);
                if self.stack_sum(rules, head, 2) >= 2 {
                    continue;
                }
            }
            let mut near_hostile = 0;
            if inp.nearest >= 0 {
                put(&mut out.frame, 0x134, i64::from(inp.nearest));
                // A slot past the city table reads the native table's zeroed record (owner 0).
                let owner = self
                    .cities
                    .get(inp.nearest as usize)
                    .map_or(0, |c| i32::from(c.owner as u8 as i8));
                let word = self
                    .diplomacy
                    .get(me as usize & 7)
                    .and_then(|row| row.get(owner as usize & 7))
                    .copied()
                    .unwrap_or(0);
                if owner != me && word & 4 != 0 && inp.nearest_dist <= 3 {
                    near_hostile = 1;
                }
            }
            put(&mut out.frame, 0x130, near_hostile);
            // The gate accepted tile `i - 1`: the loop index stays at the value written above.
            out.stop = "5137ff";
            return out;
        }
    }
}

/// What the stack scan reads from the unit AI's frame.
#[derive(Debug, Clone)]
pub struct RingScanInputs {
    /// The role mask `-8`.
    pub mask: u32,
    /// The nearest city `-0x84` (a slot, -1 none).
    pub nearest: i32,
    /// The nearest city's landmass `-0x100` (-1 for none).
    pub nearest_lm: i32,
    /// The hostile flag `-0x130` from the gate.
    pub hostile: i32,
    /// The accepted tile `-0x17c`/`-0x70`.
    pub tile: (i32, i32),
    /// The unit's mission byte `+0xe` (the engine does not host it).
    pub mission: i32,
}

/// What the stack scan answers.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RingScan {
    /// The exit: `513b77` (the scoring block) or `513629` (the next ring tile).
    pub stop: &'static str,
    /// Every frame local written (final values).
    pub frame: BTreeMap<u32, u32>,
}

impl WorldState {
    /// The ring search's stack scan (`0x5137ff`..`0x513b77`); see the module documentation.
    pub fn ring_scan(&self, rules: &Rules, unit: usize, inp: &RingScanInputs) -> RingScan {
        let mut out = RingScan {
            stop: "513b77",
            frame: BTreeMap::new(),
        };
        let Some(u) = self.units.get(unit).filter(|u| u.id != 0) else {
            return out;
        };
        let me = u.owner & 0x0F;
        let sites = SiteMap::from_world(self);
        let lm = sites.landmass(inp.tile.0, inp.tile.1, 0) as i32;
        put(&mut out.frame, 0x174, i64::from(lm));
        for off in [0xd8, 0x140, 0xbc] {
            put(&mut out.frame, off, 0);
        }
        if inp.mask & 0x80 == 0 {
            if inp.hostile != 0 {
                out.stop = "513629";
            }
            return out;
        }
        put(&mut out.frame, 0x134, i64::from(inp.nearest));
        if lm != inp.nearest_lm {
            return out;
        }
        // (`-0x40` starts at -1; the final write below always replaces it.)
        let mut chosen = -1i32;
        let mut cur = self.stack_head(unit as i32);
        put(&mut out.frame, 0xc8, i64::from(cur));
        while cur >= 0 {
            let member = &self.units[cur as usize];
            if rules.unit_role(usize::from(member.type_id)).unwrap_or(0) as i8 == 7 {
                chosen = if member.home == crate::NO_HOME {
                    -1
                } else {
                    i32::from(member.home)
                };
                put(&mut out.frame, 0x40, i64::from(chosen));
            }
            cur = self.stack_next(cur);
            put(&mut out.frame, 0xc8, i64::from(cur));
        }
        if chosen < 0 {
            chosen = self
                .nearest_own_city(me, inp.tile.0 as u16, inp.tile.1 as u16)
                .map_or(-1, |c| c as i32);
        }
        let chosen = chosen.max(0);
        put(&mut out.frame, 0x40, i64::from(chosen));
        let mut flag = inp.mission != 0x33;
        // A slot past the city table reads the native table's zeroed record.
        let record = |slot: i32| -> (i32, i32, i32, i32, i32, [i16; 3]) {
            self.cities
                .get(slot.max(0) as usize)
                .map_or((0, 0, 0, 0, 0, [0; 3]), |c| {
                    (
                        i32::from(c.x),
                        i32::from(c.y),
                        i32::from(c.owner as u8 as i8),
                        i32::from(c.size as u8 as i8),
                        i32::from(c.route_count),
                        c.route_partners,
                    )
                })
        };
        let near = record(inp.nearest);
        let picked = record(chosen);
        let apart = self.step_distance((near.0, near.1), (picked.0, picked.1));
        if sites.landmass(picked.0, picked.1, 0) as i32 == inp.nearest_lm && apart < 0x10 {
            flag = false;
        }
        if near.2 == i32::from(me) && (near.3 < 8 || apart < 0x10) {
            flag = false;
        }
        put(&mut out.frame, 0x78, 0);
        let mut k = 0usize;
        while picked.4 > k as i32 {
            if picked
                .5
                .get(k)
                .is_some_and(|&p| i32::from(p) == inp.nearest)
            {
                flag = false;
            }
            k += 1;
            put(&mut out.frame, 0x78, k as i64);
        }
        put(&mut out.frame, 0x140, i64::from(flag));
        out
    }
}

/// What the tile flag reads from the unit AI's frame and the AI's tables.
#[derive(Debug, Clone)]
pub struct RingFlagInputs {
    /// The role mask `-8`.
    pub mask: u32,
    /// The nearest city `-0x84`, the own nearest `-0x3c` and their distances `-0x178`/`-0x38`.
    pub nearest: i32,
    pub own_slot: i32,
    pub nearest_dist: i32,
    pub own_dist: i32,
    /// The nearest city's landmass `-0x100` and the tile's `-0x174`.
    pub nearest_lm: i32,
    pub lm: i32,
    /// The word `0x5f6a70[me][lm]`, the count byte `0x5f6e70`, the counter `0x5f7270` and the mark
    /// byte `0x5f7170` of the civ on the tile's landmass.
    pub words: u32,
    pub cities: u8,
    pub counter: u8,
    pub mark: u8,
    /// The landmass record's words `0x61bca8` (+0) and `0x61bcaa` (+2).
    pub lm_size: i32,
    pub lm_cities: i32,
    /// The frame locals `-0xa4`, `-0xd4`, `-0x13c`, `-0x16c` and `-0x140`.
    pub a4: i32,
    pub health: i32,
    pub f13c: i32,
    pub f16c: i32,
    pub f140: i32,
    /// The tile's holder `-0x74` and the answer of `0x45485b(me, -1)`.
    pub holder: i32,
    pub hostile_none: bool,
    /// The unit's mission byte `+0xe`.
    pub mission: i32,
    /// The tile `-0x17c`/`-0x70`.
    pub tile: (i32, i32),
}

/// What the tile flag answers and does.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RingFlag {
    /// The only exit: `513fef`.
    pub stop: &'static str,
    /// Every frame local written (final values).
    pub frame: BTreeMap<u32, u32>,
    /// The mark byte `0x5f7170[me][lm]` afterwards.
    pub mark: u8,
}

impl WorldState {
    /// The ring search's tile flag (`0x513b77`..`0x513fef`); see the module documentation. The
    /// unit's byte `+0xf` (`work`) changes as the original writes it.
    pub fn ring_flag(&mut self, unit: usize, inp: &RingFlagInputs) -> RingFlag {
        let mut out = RingFlag {
            stop: "513fef",
            frame: BTreeMap::new(),
            mark: inp.mark,
        };
        let Some(u) = self.units.get(unit).filter(|u| u.id != 0).cloned() else {
            return out;
        };
        let me = usize::from(u.owner & 0x0F) & 7;
        let sites = SiteMap::from_world(self);
        let mut want = 0i32;
        let mut f16c = inp.f16c;
        let weight = crate::ferry_helpers::landmass_city_weight(inp.cities);
        if (inp.words as i32) < weight && inp.counter != 4 {
            want = 1;
            put(&mut out.frame, 0xd8, 1);
        }
        if inp.cities == 0 && inp.words < 8 {
            want = 1;
            put(&mut out.frame, 0xd8, 1);
        }
        if ((1u32 << (inp.counter & 31)) & inp.mask) & 3 != 0 {
            want = 1;
            put(&mut out.frame, 0xd8, 1);
        }
        if inp.mask & 1 != 0
            && inp.nearest >= 0
            && inp.own_slot != inp.nearest
            && inp.own_dist > 10
            && inp.nearest_dist < 4
            && inp.lm == inp.nearest_lm
        {
            let owner = self
                .cities
                .get(inp.nearest as usize)
                .map_or(0, |c| usize::from(c.owner as u8));
            if u32::from(self.human_mask) & (1u32 << (owner & 31)) != 0
                && self.diplomacy[me][owner & 7] & 0x2000 != 0
            {
                want = 1;
                put(&mut out.frame, 0xd8, 1);
            }
        }
        if u.orders as i8 == 0x0c {
            let (gx, gy) = u
                .goto
                .map_or((-1, -1), |(x, y)| (i32::from(x), i32::from(y)));
            if sites.landmass(gx, gy, 0) as i32 == inp.lm && inp.mission != 0x33 {
                want = 1;
                put(&mut out.frame, 0xd8, 1);
                f16c = 1;
                put(&mut out.frame, 0x16c, 1);
            }
        }
        let mut mark = inp.mark;
        if inp.mask & 0x20 == 0 && mark == 0 {
            if inp.words != 0 || inp.lm_size < 0x32 {
                want = 0;
                put(&mut out.frame, 0xd8, 0);
            } else {
                mark |= 0x80;
                put(&mut out.frame, 0xbc, 1);
            }
        }
        if inp.a4 != 0 && mark & 5 != 0 {
            want = 0;
            put(&mut out.frame, 0xd8, 0);
        }
        if inp.health > 1 {
            want = 1;
            put(&mut out.frame, 0xd8, 1);
        }
        if inp.a4 == 0
            && sites.city_owner(inp.tile.0, inp.tile.1, 0) >= 0
            && inp.holder != me as i32
        {
            let hostile = if inp.holder < 0 {
                inp.hostile_none
            } else {
                self.ai_hostile(me, inp.holder as usize)
            };
            if hostile {
                want = 1;
                put(&mut out.frame, 0xd8, 1);
            }
        }
        if inp.f13c != 0 {
            want = 0;
            put(&mut out.frame, 0xd8, 0);
        }
        if f16c != 0 {
            let turn_bits = (self.turn & 7) as u8;
            if inp.f13c == 0 {
                if want == 0 {
                    self.units[unit].work = turn_bits;
                }
            } else if inp.f140 == 0 {
                self.units[unit].work = turn_bits;
            }
        }
        out.mark = mark;
        out
    }
}

/// What the actions read from the unit AI's frame and tables.
#[derive(Debug, Clone)]
pub struct RingActInputs {
    /// `-0xd8`: the tile is wanted.
    pub want: i32,
    /// The landmass record's word `0x61bcaa`.
    pub lm_cities: i32,
    /// The tile's row `-0x70`.
    pub tile_y: i32,
    /// The nearest city's distance `-0x178` and the frame local `-0xf4`.
    pub near_dist: i32,
    pub f4: i32,
    /// The move unit byte `0x5f5eb8` and the answer of `0x568f99(unit)` (read only on one path).
    pub move_byte: i32,
    pub moves: i32,
    /// The civ's counter `0x5f7270` on the tile's landmass.
    pub counter: u8,
    /// The frame locals `-0x140`, `-0x130` and `-0xbc`.
    pub f140: i32,
    pub f130: i32,
    pub bc: i32,
    /// The role mask `-8`.
    pub mask: u32,
}

/// What the actions answer and do.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RingAct {
    /// The exit: `51b1cf`, `51b1ca`, `51b1c5` or `513629`.
    pub stop: &'static str,
    /// Every frame local written (final values).
    pub frame: BTreeMap<u32, u32>,
    /// The mission byte `+0xe` written, reported.
    pub mission_write: Option<u8>,
    /// The AI notes `0x4796d0(me, x, y, 2, 5, 0)` (`me:x:y`) and the unit's movement spent.
    pub notes: Vec<(i32, i32, i32)>,
    pub spent: bool,
}

impl WorldState {
    /// `0x505a80(unit, mask, flag)`: clear the sentried stack members whose role bit is in the mask.
    fn ring_clear_stack(&mut self, rules: &Rules, unit: usize, mask: u32, flag: i32) {
        for cur in self.stack_chain(unit) {
            if self.units[cur].orders as i8 != 3 {
                continue;
            }
            let role = rules
                .unit_role(usize::from(self.units[cur].type_id))
                .unwrap_or(0);
            if (1u32 << (u32::from(role) & 31)) & mask != 0 {
                self.units[cur].orders = 0xff;
                if flag != 0 {
                    return;
                }
            }
        }
    }

    /// The ring search's actions (`0x513fef`..`0x514287`); see the module documentation. The
    /// unit's and its stack mates' orders change as the original writes them.
    pub fn ring_act(&mut self, rules: &Rules, unit: usize, inp: &RingActInputs) -> RingAct {
        let mut out = RingAct {
            stop: "513629",
            frame: BTreeMap::new(),
            mission_write: None,
            notes: Vec::new(),
            spent: false,
        };
        let Some(u) = self.units.get(unit).filter(|u| u.id != 0).cloned() else {
            return out;
        };
        let me = i32::from(u.owner & 0x0F);
        let at = (i32::from(u.x), i32::from(u.y));
        let height = self.map.stored_h as i32;
        let row = crate::several_maps::own_row(height, inp.tile_y);
        let inside = row > 1 && height - 2 > row;
        let mut mask = inp.mask;
        let landing = inp.want != 0 && inp.lm_cities >= 5 && inside;
        if landing {
            if inp.moves >= inp.move_byte && !(inp.near_dist == 0 && inp.f4 == 1) {
                let coast = self.coast_direction(rules, unit);
                put(&mut out.frame, 0xc4, i64::from(coast));
                if coast >= 0 && coast != 8 {
                    out.mission_write = Some(0x62);
                    out.stop = "51b1cf";
                    return out;
                }
            }
            if inp.counter == 0 {
                out.notes.push((me, at.0, at.1));
            }
            out.mission_write = Some(0x55);
            out.spent = true;
            self.units[unit].orders = 0xff;
            if inp.f140 == 0 {
                mask &= !0x80;
                put(&mut out.frame, 0x8, i64::from(mask));
            }
            self.ring_clear_stack(rules, unit, mask, inp.bc);
            out.stop = "51b1ca";
        } else if inp.f140 != 0 && inside {
            if inp.counter == 0 {
                out.notes.push((me, at.0, at.1));
            }
            out.mission_write = Some(0x75);
            out.spent = true;
            mask = 0x80;
            put(&mut out.frame, 0x8, i64::from(mask));
            if inp.f130 == 0 {
                mask |= 2;
                put(&mut out.frame, 0x8, i64::from(mask));
            }
            self.ring_clear_stack(rules, unit, mask, inp.bc);
            self.units[unit].orders = 0xff;
            out.stop = "51b1c5";
        } else if self.turn & 3 == 0 {
            self.units[unit].orders = 0xff;
        }
        out
    }
}

/// What the tail reads: the answer of `0x568f99(unit)` and the move unit `0x5f5eb8`.
#[derive(Debug, Clone)]
pub struct RingTailInputs {
    pub moves: i32,
    pub move_byte: i32,
}

/// What the tail answers.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RingTail {
    /// The only exit: `514344`.
    pub stop: &'static str,
    /// Every frame local written (final values).
    pub frame: BTreeMap<u32, u32>,
    /// The AI note `0x4796d0(me, x, y, 2, 3, 0)`, as `me:x:y`.
    pub note: Option<(i32, i32, i32)>,
}

impl WorldState {
    /// The ring search's tail (`0x514287`..`0x514344`); see the module documentation.
    pub fn ring_tail(&self, unit: usize, inp: &RingTailInputs) -> RingTail {
        let mut out = RingTail {
            stop: "514344",
            frame: BTreeMap::new(),
            note: None,
        };
        let Some(u) = self.units.get(unit).filter(|u| u.id != 0) else {
            return out;
        };
        if inp.moves > inp.move_byte || u.orders as i8 != 0x0c {
            return out;
        }
        let (gx, gy) = u
            .goto
            .map_or((-1, -1), |(x, y)| (i32::from(x), i32::from(y)));
        let mut x = (gx + i32::from(u.x)) >> 1;
        let y = (gy + i32::from(u.y)) >> 1;
        put(&mut out.frame, 0x17c, i64::from(x));
        put(&mut out.frame, 0x70, i64::from(y));
        if x & 1 != 0 {
            x -= 1;
            put(&mut out.frame, 0x17c, i64::from(x));
        }
        if y & 1 != 0 {
            x += 1;
            put(&mut out.frame, 0x17c, i64::from(x));
        }
        out.note = Some((i32::from(u.owner & 0x0F), x, y));
        out
    }
}

/// The per-landmass tables of the unit AI's ring search for the civ: the word `0x5f6a70`, the city
/// count `0x5f6e70`, the counter `0x5f7270`, the mark byte `0x5f7170` and the landmass record's words
/// `0x61bca8` (+0) and `0x61bcaa` (+2).
#[derive(Debug, Clone, Copy, Default)]
pub struct RingTables {
    pub words: u32,
    pub cities: u8,
    pub counter: u8,
    pub mark: u8,
    pub lm_size: i32,
    pub lm_cities: i32,
}

/// What the whole ring search reads from the unit AI's frame and tables.
#[derive(Debug, Clone)]
pub struct RingSearchInputs {
    /// The role mask `-8`.
    pub mask: u32,
    /// The nearest city `-0x84`, its distance `-0x178` and landmass `-0x100`.
    pub nearest: i32,
    pub nearest_dist: i32,
    pub nearest_lm: i32,
    /// The own nearest city `-0x3c` and its distance `-0x38`.
    pub own_slot: i32,
    pub own_dist: i32,
    /// The frame locals `-0xa4`, `-0xd4`, `-0xf4` and `-0x16c`.
    pub a4: i32,
    pub health: i32,
    pub f4: i32,
    pub f16c: i32,
    /// The mission byte `+0xe`, the move unit `0x5f5eb8` and the answer of `0x568f99(unit)`.
    pub mission: i32,
    pub move_byte: i32,
    pub moves: i32,
    /// The answer of `0x45485b(me, -1)`.
    pub hostile_none: bool,
    /// The landing table's row (`0x66f8c6`), per terrain.
    pub landing: [i8; 16],
    /// The tables per landmass (0..8).
    pub tables: Vec<RingTables>,
}

/// What the whole ring search did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RingSearch {
    /// The exit: `514344`, `51b1cf`, `51b1ca` or `51b1c5`.
    pub stop: &'static str,
    /// The mission byte `+0xe` written last, reported.
    pub mission_write: Option<u8>,
    /// The AI notes `(me, x, y, kind)` (`0x4796d0(me, x, y, 2, kind, 0)`) in order.
    pub notes: Vec<(i32, i32, i32, i32)>,
    /// The direction local `-0xc4` for the shared apply block.
    pub direction: Option<i32>,
    /// The mark bytes `0x5f7170[me][lm]` afterwards.
    pub marks: Vec<u8>,
    /// The spend-all-movement calls.
    pub spends: usize,
}

impl WorldState {
    /// The whole ring search (`0x5135f7`..`0x514344`): the five blocks in the original's order,
    /// carrying the locals that persist across ring tiles. The unit's and its stack mates' orders and
    /// the unit's byte `+0xf` change as the original writes them.
    pub fn ring_search(
        &mut self,
        rules: &Rules,
        unit: usize,
        inp: &RingSearchInputs,
    ) -> RingSearch {
        let mut out = RingSearch {
            stop: "514344",
            mission_write: None,
            notes: Vec::new(),
            direction: None,
            marks: inp.tables.iter().map(|t| t.mark).collect(),
            spends: 0,
        };
        if self.units.get(unit).is_none_or(|u| u.id == 0) {
            return out;
        }
        let f13c = i32::from(inp.mask == 0x80);
        let mut f16c = inp.f16c;
        let mut start = -1;
        let frame = |f: &BTreeMap<u32, u32>, off: u32, dflt: i32| -> i32 {
            f.get(&off).map_or(dflt, |&v| v as i32)
        };
        loop {
            let gate = self.ring_gate(
                rules,
                unit,
                &RingGateInputs {
                    start,
                    nearest: inp.nearest,
                    nearest_dist: inp.nearest_dist,
                    landing: inp.landing,
                },
            );
            if gate.stop == "514287" {
                let tail = self.ring_tail(
                    unit,
                    &RingTailInputs {
                        moves: inp.moves,
                        move_byte: inp.move_byte,
                    },
                );
                if let Some((who, x, y)) = tail.note {
                    out.notes.push((who, x, y, 3));
                }
                return out;
            }
            let index = frame(&gate.frame, 0x5c, 0);
            let tile = (frame(&gate.frame, 0x17c, 0), frame(&gate.frame, 0x70, 0));
            let scan = self.ring_scan(
                rules,
                unit,
                &RingScanInputs {
                    mask: inp.mask,
                    nearest: inp.nearest,
                    nearest_lm: inp.nearest_lm,
                    hostile: frame(&gate.frame, 0x130, 0),
                    tile,
                    mission: inp.mission,
                },
            );
            start = index;
            if scan.stop == "513629" {
                continue;
            }
            let lm = frame(&scan.frame, 0x174, 0);
            let t = inp.tables.get(lm as usize).copied().unwrap_or_default();
            let flag = self.ring_flag(
                unit,
                &RingFlagInputs {
                    mask: inp.mask,
                    nearest: inp.nearest,
                    own_slot: inp.own_slot,
                    nearest_dist: inp.nearest_dist,
                    own_dist: inp.own_dist,
                    nearest_lm: inp.nearest_lm,
                    lm,
                    words: t.words,
                    cities: t.cities,
                    counter: t.counter,
                    mark: out.marks.get(lm as usize).copied().unwrap_or(0),
                    lm_size: t.lm_size,
                    lm_cities: t.lm_cities,
                    a4: inp.a4,
                    health: inp.health,
                    f13c,
                    f16c,
                    f140: frame(&scan.frame, 0x140, 0),
                    holder: frame(&gate.frame, 0x74, -1),
                    hostile_none: inp.hostile_none,
                    mission: inp.mission,
                    tile,
                },
            );
            if let Some(m) = out.marks.get_mut(lm as usize) {
                *m = flag.mark;
            }
            if flag.frame.contains_key(&0x16c) {
                f16c = 1;
            }
            let act = self.ring_act(
                rules,
                unit,
                &RingActInputs {
                    want: frame(&flag.frame, 0xd8, 0),
                    lm_cities: t.lm_cities,
                    tile_y: tile.1,
                    near_dist: inp.nearest_dist,
                    f4: inp.f4,
                    move_byte: inp.move_byte,
                    moves: inp.moves,
                    counter: t.counter,
                    f140: frame(&scan.frame, 0x140, 0),
                    f130: frame(&gate.frame, 0x130, 0),
                    bc: frame(&flag.frame, 0xbc, 0),
                    mask: inp.mask,
                },
            );
            for &(who, x, y) in &act.notes {
                out.notes.push((who, x, y, 5));
            }
            out.spends += usize::from(act.spent);
            if act.mission_write.is_some() {
                out.mission_write = act.mission_write;
            }
            if let Some(&direction) = act.frame.get(&0xc4) {
                out.direction = Some(direction as i32);
            }
            if act.stop != "513629" {
                out.stop = act.stop;
                return out;
            }
        }
    }
}

#[cfg(test)]
pub(crate) mod tests {
    //! The replays of `docs/evidence/ai-ring-*-vectors.txt`.
    use super::*;

    /// 64 zero treaty words, for vectors that carry none.
    const ZERO_WORDS: &str = "0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0";
    use crate::WorldState;

    pub(crate) fn num(field: &str) -> i64 {
        if let Some(hex) = field.strip_prefix("0x") {
            i64::from_str_radix(hex, 16).unwrap()
        } else {
            field.parse::<i64>().unwrap()
        }
    }

    pub(crate) fn nums(field: &str) -> Vec<i64> {
        field.split(',').map(num).collect()
    }

    /// The rules of a ring case: every unit type is a land type with the role and the advanced
    /// byte (and optionally the hold byte) given by `types` (`id:hexbyte:hexrole[:hexhold]+...`).
    pub(crate) fn ring_rules(types: &str) -> Rules {
        let mut adv = BTreeMap::new();
        let mut extra = BTreeMap::new();
        for t in types.split('+').filter(|t| *t != "-") {
            let v: Vec<&str> = t.split(':').collect();
            adv.insert(
                v[0].parse::<usize>().unwrap(),
                (
                    u8::from_str_radix(v[1], 16).unwrap(),
                    u8::from_str_radix(v[2], 16).unwrap(),
                    v.get(3).map_or(0, |h| u8::from_str_radix(h, 16).unwrap()),
                ),
            );
            // Optional attack and cost (decimal) for the probes that sum them.
            if let (Some(a), Some(c)) = (v.get(4), v.get(5)) {
                extra.insert(
                    v[0].parse::<usize>().unwrap(),
                    (a.parse::<i32>().unwrap(), c.parse::<i32>().unwrap()),
                );
            }
        }
        let mut text = String::from("@COSMIC\n3 ; Road movement multiplier\n\n@UNITS\n");
        let mut advanced = String::from("@UNITS_ADVANCED\n");
        for id in 0..50usize {
            let (flag, role, hold) = adv.get(&id).copied().unwrap_or((0, 0, 0));
            let (attack, cost) = extra.get(&id).copied().unwrap_or((1, 1));
            text += &format!(
                "Unit{id},nil,0,1,0,{attack}a,1d,1h,1f,{cost},{hold},{role},nil,000000000000000\n"
            );
            advanced += &format!("11111111,0,0,0,0,0,{flag:08b}\n");
        }
        text += "\n@TERRAIN\n";
        for terrain in 0..11 {
            // The probes close the ocean in the landing table.
            let closed = if terrain == 10 { "yes" } else { "no" };
            text += &format!("T,1,1,0,0,0,no,0,0,0,no,0,0,0,no,{closed}\n");
        }
        text += "\n";
        text += &advanced;
        tot_kit::parse_rules(&text)
    }

    /// The world of a ring vector: the 20x20 map from the tile words, the cities (`x,y,owner,flags,size,routes`),
    /// the units (`slot,type,owner,x,y,stackpos,orders,home`) and the treaty words.
    pub(crate) fn ring_world(
        base: &WorldState,
        cities: &str,
        units: &str,
        tiles: &str,
        words: &str,
    ) -> WorldState {
        let n = 200;
        let (mut improvements, mut owner_nib) = (vec![0u8; n], vec![0xFu8; n]);
        let (mut terrain, mut landmass) = (vec![2u8; n], vec![1u8; n]);
        for (i, t) in tiles.split(',').enumerate() {
            assert!(t.len() >= 5, "{t}");
            improvements[i] = u8::from_str_radix(&t[0..2], 16).unwrap();
            owner_nib[i] = u8::from_str_radix(&t[2..3], 16).unwrap();
            terrain[i] = u8::from_str_radix(&t[3..4], 16).unwrap();
            landmass[i] = u8::from_str_radix(&t[4..], 16).unwrap();
        }
        let mut w = base.clone();
        w.map = crate::MapState {
            stored_w: 10,
            stored_h: 20,
            terrain,
            landmass,
            landmass_values: vec![0; 256],
            landmass_sizes: Vec::new(),
            fertile_land: Vec::new(),
            site_bits: vec![0; n],
            fertility: vec![0; n],
            special: vec![false; n],
            river: vec![false; n],
            road: vec![false; n],
            rail: vec![false; n],
            improvements,
            visible: vec![0; n],
            known_improvements: std::array::from_fn(|_| vec![0; n]),
            owner: owner_nib,
            resource_seed: 0,
            huts_enabled: false,
            other_seeds: Vec::new(),
        };
        let template = w.cities[0].clone();
        w.cities.clear();
        let mut dead = template.clone();
        dead.city_id = 0;
        dead.owner = 0;
        dead.flags = 0;
        (dead.x, dead.y, dead.size) = (0, 0, 0);
        (dead.route_count, dead.route_partners) = (0, [0; 3]);
        w.cities.push(dead);
        for (i, c) in cities.split('+').filter(|c| *c != "-").enumerate() {
            let (head, routes) = c.rsplit_once(',').unwrap();
            let v = nums(head);
            assert_eq!(v.len(), 5, "{c}");
            let mut city = template.clone();
            city.route_count = 0;
            city.route_partners = [0; 3];
            for (k, p) in routes.split('/').filter(|p| *p != "-").enumerate() {
                city.route_partners[k] = p.parse::<i16>().unwrap();
                city.route_count += 1;
            }
            city.x = v[0] as u16;
            city.y = v[1] as u16;
            city.owner = v[2] as u16;
            city.map_id = 0;
            city.city_id = 901 + i as u32;
            city.flags = v[3] as u32;
            city.size = v[4] as u16;
            w.cities.push(city);
        }
        let mut proto = w.units[0].clone();
        proto.id = 0;
        w.units = vec![proto; 16].into();
        for rec in units.split('+') {
            let v = nums(rec);
            assert_eq!(v.len(), 8, "{rec}");
            let r = &mut w.units[v[0] as usize];
            (r.type_id, r.owner, r.id) = (v[1] as u8, v[2] as u8, 100 + v[0] as u32);
            (r.x, r.y) = (v[3] as u16, v[4] as u16);
            r.stack_pos = v[5] as u16;
            r.orders = v[6] as u8;
            r.home = crate::home_of_byte(v[7] as u8);
        }
        let words: Vec<u32> = words
            .split(',')
            .map(|v| u32::from_str_radix(v, 16).unwrap())
            .collect();
        assert_eq!(words.len(), 64);
        for (k, &word) in words.iter().enumerate() {
            w.diplomacy[k / 8][k % 8] = word;
        }
        w
    }

    /// The `type:flag+...;landing` field of a vector: the advanced bytes and the landing row.
    pub(crate) fn types_field(field: &str) -> (Rules, [i8; 16]) {
        let (types, landing) = field.split_once(';').unwrap();
        let mut row = [0i8; 16];
        for (i, v) in landing.split(',').enumerate() {
            row[i] = u8::from_str_radix(v, 16).unwrap() as i8;
        }
        (ring_rules(types), row)
    }

    pub(crate) fn frame_of(field: &str) -> BTreeMap<u32, u32> {
        if field == "-" {
            return BTreeMap::new();
        }
        field
            .split('+')
            .map(|p| {
                let (o, v) = p.split_once('=').unwrap();
                (
                    u32::from_str_radix(o, 16).unwrap(),
                    u32::from_str_radix(v, 16).unwrap(),
                )
            })
            .collect()
    }

    #[test]
    fn native_ring_gate_vectors() {
        let base = crate::boot(&crate::tests_support::synthetic_save(), 1);
        let mut seen = BTreeMap::<String, usize>::new();
        for line in include_str!("../../../../docs/evidence/ai-ring-gate-vectors.txt")
            .lines()
            .filter(|l| !l.starts_with('#') && !l.is_empty())
        {
            let (case, outcome) = line.split_once(" -> ").unwrap();
            let f: Vec<&str> = case.split_whitespace().collect();
            assert_eq!(f.len(), 6, "{}", &line[..60.min(line.len())]);
            let g = nums(f[0]);
            let w = {
                let mut w = ring_world(&base, f[1], f[2], f[3], f[4]);
                w.human_mask = g[3] as u8;
                w
            };
            let (rules, landing) = types_field(f[5]);
            let mover = nums(f[2].split('+').next().unwrap())[0] as usize;
            let inp = RingGateInputs {
                start: g[0] as i32,
                nearest: g[1] as i32,
                nearest_dist: g[2] as i32,
                landing,
            };
            let got = w.ring_gate(&rules, mover, &inp);
            let want: Vec<&str> = outcome.split_whitespace().collect();
            let short = &line[..line.len().min(200)];
            assert_eq!(got.stop, want[0], "stop\n{short}");
            assert_eq!(got.frame, frame_of(want[1]), "frame\n{short}");
            *seen.entry(got.stop.to_string()).or_default() += 1;
        }
        assert_eq!(seen.get("5137ff"), Some(&1498));
        assert_eq!(seen.get("514287"), Some(&502));
    }

    #[test]
    fn native_ring_scan_vectors() {
        let base = crate::boot(&crate::tests_support::synthetic_save(), 1);
        let mut seen = BTreeMap::<String, usize>::new();
        for line in include_str!("../../../../docs/evidence/ai-ring-scan-vectors.txt")
            .lines()
            .filter(|l| !l.starts_with('#') && !l.is_empty())
        {
            let (case, outcome) = line.split_once(" -> ").unwrap();
            let f: Vec<&str> = case.split_whitespace().collect();
            assert_eq!(f.len(), 6, "{}", &line[..60.min(line.len())]);
            let g = nums(f[0]);
            let mut w = ring_world(&base, f[1], f[2], f[3], f[4]);
            w.human_mask = g[7] as u8;
            let (rules, _) = types_field(f[5]);
            let mover = nums(f[2].split('+').next().unwrap())[0] as usize;
            let inp = RingScanInputs {
                mask: g[0] as u32,
                nearest: g[1] as i32,
                nearest_lm: g[2] as i32,
                hostile: g[3] as i32,
                tile: (g[4] as i32, g[5] as i32),
                mission: g[6] as i32,
            };
            let got = w.ring_scan(&rules, mover, &inp);
            let want: Vec<&str> = outcome.split_whitespace().collect();
            let short = &line[..line.len().min(200)];
            assert_eq!(got.stop, want[0], "stop\n{short}");
            assert_eq!(got.frame, frame_of(want[1]), "frame\n{short}");
            *seen.entry(got.stop.to_string()).or_default() += 1;
        }
        assert_eq!(seen.get("513b77"), Some(&1763));
        assert_eq!(seen.get("513629"), Some(&237));
    }

    #[test]
    fn native_ring_flag_vectors() {
        let base = crate::boot(&crate::tests_support::synthetic_save(), 1);
        let mut seen = BTreeMap::<String, usize>::new();
        let (mut hostile_calls, mut marks, mut works) = (0usize, 0usize, 0usize);
        for line in include_str!("../../../../docs/evidence/ai-ring-flag-vectors.txt")
            .lines()
            .filter(|l| !l.starts_with('#') && !l.is_empty())
        {
            let (case, outcome) = line.split_once(" -> ").unwrap();
            let f: Vec<&str> = case.split_whitespace().collect();
            assert_eq!(f.len(), 8, "{}", &line[..60.min(line.len())]);
            let g = nums(f[0]);
            assert_eq!(g.len(), 24, "{}", f[0]);
            let mut w = ring_world(&base, f[1], f[2], f[3], f[4]);
            w.human_mask = g[23] as u8;
            let att = nums(f[6]);
            for (k, &a) in att.iter().enumerate() {
                w.ai_state.attitudes[k / 8][k % 8] = a as u8;
            }
            let extra: Vec<&str> = f[7].split(',').collect();
            let mover = nums(f[2].split('+').next().unwrap())[0] as usize;
            let work0 = u8::from_str_radix(extra[0], 16).unwrap();
            w.units[mover].work = work0;
            w.units[mover].goto = {
                let (x, y) = (num(extra[1]), num(extra[2]));
                (x >= 0 && y >= 0).then_some((x as u16, y as u16))
            };
            w.turn = g[19] as i16;
            let want: Vec<&str> = outcome.split_whitespace().collect();
            let hostile_none = want
                .get(3)
                .and_then(|c| c.split('+').find_map(|p| p.strip_suffix("=1")))
                .is_some_and(|p| p.ends_with(":-1"));
            let inp = RingFlagInputs {
                mask: g[0] as u32,
                nearest: g[1] as i32,
                own_slot: g[2] as i32,
                own_dist: g[3] as i32,
                nearest_dist: g[4] as i32,
                nearest_lm: g[5] as i32,
                lm: g[6] as i32,
                words: g[7] as u32,
                cities: g[8] as u8,
                counter: g[9] as u8,
                mark: g[10] as u8,
                lm_size: g[11] as i32,
                lm_cities: g[12] as i32,
                a4: g[13] as i32,
                health: g[14] as i32,
                f13c: g[15] as i32,
                f16c: g[16] as i32,
                f140: g[17] as i32,
                holder: g[18] as i32,
                hostile_none,
                mission: g[20] as i32,
                tile: (g[21] as i32, g[22] as i32),
            };
            let got = w.ring_flag(mover, &inp);
            let short = &line[..line.len().min(200)];
            assert_eq!(got.stop, want[0], "stop\n{short}");
            assert_eq!(got.frame, frame_of(want[1]), "frame\n{short}");
            let after: Vec<i64> = want[2].split(',').map(num).collect();
            assert_eq!(i64::from(w.units[mover].work), after[0], "work\n{short}");
            assert_eq!(i64::from(got.mark), after[1], "mark\n{short}");
            hostile_calls += usize::from(want[3] != "-");
            marks += usize::from(got.mark != inp.mark);
            works += usize::from(w.units[mover].work != work0);
            *seen.entry(got.stop.to_string()).or_default() += 1;
        }
        assert_eq!(seen.get("513fef"), Some(&2000));
        assert_eq!((hostile_calls, marks, works), (697, 16, 225));
    }

    /// The `moves=` and `NOTE:` entries of a vector's call log.
    fn logged(calls: &str) -> (Option<i32>, Vec<(i32, i32, i32)>, usize) {
        let (mut moves, mut notes, mut spends) = (None, Vec::new(), 0);
        for p in calls.split('+').filter(|p| *p != "-") {
            if let Some(m) = p.strip_prefix("moves=") {
                moves = Some(i64::from_str_radix(m, 16).unwrap() as i32);
            } else if let Some(n) = p.strip_prefix("NOTE:") {
                let v: Vec<i32> = n.split(':').map(|v| v.parse().unwrap()).collect();
                notes.push((v[0], v[1], v[2]));
            } else if p.starts_with("spend:") {
                spends += 1;
            }
        }
        (moves, notes, spends)
    }

    #[test]
    fn native_ring_act_vectors() {
        let base = crate::boot(&crate::tests_support::synthetic_save(), 1);
        let mut seen = BTreeMap::<String, usize>::new();
        for line in include_str!("../../../../docs/evidence/ai-ring-act-vectors.txt")
            .lines()
            .filter(|l| !l.starts_with('#') && !l.is_empty())
        {
            let (case, outcome) = line.split_once(" -> ").unwrap();
            let f: Vec<&str> = case.split_whitespace().collect();
            assert_eq!(f.len(), 7, "{}", &line[..60.min(line.len())]);
            let g = nums(f[0]);
            assert_eq!(g.len(), 17, "{}", f[0]);
            let mut w = ring_world(&base, f[1], f[2], f[3], f[4]);
            w.human_mask = g[16] as u8;
            w.turn = g[14] as i16;
            for (k, a) in nums(f[6]).iter().enumerate() {
                w.ai_state.attitudes[k / 8][k % 8] = *a as u8;
            }
            let (rules, _) = types_field(f[5]);
            let mover = nums(f[2].split('+').next().unwrap())[0] as usize;
            let want: Vec<&str> = outcome.split_whitespace().collect();
            let (moves, notes, spends) = logged(want[4]);
            let inp = RingActInputs {
                want: g[0] as i32,
                lm_cities: g[2] as i32,
                tile_y: g[4] as i32,
                near_dist: g[6] as i32,
                f4: g[7] as i32,
                move_byte: g[8] as i32,
                moves: moves.unwrap_or(0),
                counter: g[9] as u8,
                f140: g[10] as i32,
                f130: g[11] as i32,
                bc: g[12] as i32,
                mask: g[13] as u32,
            };
            let got = w.ring_act(&rules, mover, &inp);
            let short = &line[..line.len().min(200)];
            assert_eq!(got.stop, want[0], "stop\n{short}");
            assert_eq!(got.frame, frame_of(want[1]), "frame\n{short}");
            let mission = got.mission_write.map_or(g[15], i64::from);
            assert_eq!(mission, num(want[2]), "mission\n{short}");
            for p in want[3].split('+') {
                let (slot, orders) = p.split_once(':').unwrap();
                let slot = slot.parse::<usize>().unwrap();
                assert_eq!(
                    i64::from(w.units[slot].orders),
                    i64::from_str_radix(orders, 16).unwrap(),
                    "orders slot {slot}\n{short}"
                );
            }
            assert_eq!(got.notes, notes, "notes\n{short}");
            assert_eq!(usize::from(got.spent), spends, "spend\n{short}");
            *seen.entry(got.stop.to_string()).or_default() += 1;
        }
        assert_eq!(seen.get("513629"), Some(&686));
        assert_eq!(seen.get("51b1c5"), Some(&926));
        assert_eq!(seen.get("51b1ca"), Some(&195));
        assert_eq!(seen.get("51b1cf"), Some(&193));
    }

    #[test]
    fn native_ring_tail_vectors() {
        let base = crate::boot(&crate::tests_support::synthetic_save(), 1);
        let mut notes_seen = 0usize;
        for line in include_str!("../../../../docs/evidence/ai-ring-tail-vectors.txt")
            .lines()
            .filter(|l| !l.starts_with('#') && !l.is_empty())
        {
            let (case, outcome) = line.split_once(" -> ").unwrap();
            let f: Vec<&str> = case.split_whitespace().collect();
            assert_eq!(f.len(), 6, "{}", &line[..60.min(line.len())]);
            let g = nums(f[0]);
            let mut w = ring_world(&base, f[1], f[2], f[3], ZERO_WORDS);
            w.human_mask = g[3] as u8;
            let mover = nums(f[2].split('+').next().unwrap())[0] as usize;
            w.units[mover].goto = (g[1] >= 0 && g[2] >= 0).then_some((g[1] as u16, g[2] as u16));
            let want: Vec<&str> = outcome.split_whitespace().collect();
            let (moves, notes, _) = logged(want[2]);
            let inp = RingTailInputs {
                moves: moves.unwrap(),
                move_byte: g[0] as i32,
            };
            let got = w.ring_tail(mover, &inp);
            let short = &line[..line.len().min(200)];
            assert_eq!(got.stop, want[0], "stop\n{short}");
            assert_eq!(got.frame, frame_of(want[1]), "frame\n{short}");
            assert_eq!(
                got.note.into_iter().collect::<Vec<_>>(),
                notes,
                "note\n{short}"
            );
            notes_seen += notes.len();
        }
        assert_eq!(notes_seen, 540);
    }

    #[test]
    fn native_ring_search_vectors() {
        let base = crate::boot(&crate::tests_support::synthetic_save(), 1);
        let mut seen = BTreeMap::<String, usize>::new();
        let (mut notes_seen, mut tiles_marked) = (0usize, 0usize);
        for line in include_str!("../../../../docs/evidence/ai-ring-vectors.txt")
            .lines()
            .filter(|l| !l.starts_with('#') && !l.is_empty())
        {
            let (case, outcome) = line.split_once(" -> ").unwrap();
            let f: Vec<&str> = case.split_whitespace().collect();
            assert_eq!(f.len(), 9, "{}", &line[..60.min(line.len())]);
            let g = nums(f[0]);
            assert_eq!(g.len(), 14, "{}", f[0]);
            let mut w = ring_world(&base, f[1], f[2], f[3], f[4]);
            w.human_mask = g[13] as u8;
            w.turn = nums(f[0])[10] as i16;
            for (k, a) in nums(f[6]).iter().enumerate() {
                w.ai_state.attitudes[k / 8][k % 8] = *a as u8;
            }
            let tables: Vec<RingTables> = f[7]
                .split('+')
                .map(|t| {
                    let v = nums(t);
                    RingTables {
                        words: v[0] as u32,
                        cities: v[1] as u8,
                        counter: v[2] as u8,
                        mark: v[3] as u8,
                        lm_size: v[4] as i32,
                        lm_cities: v[5] as i32,
                    }
                })
                .collect();
            let extra: Vec<&str> = f[8].split(',').collect();
            let mover = nums(f[2].split('+').next().unwrap())[0] as usize;
            let work0 = u8::from_str_radix(extra[0], 16).unwrap();
            w.units[mover].work = work0;
            w.units[mover].goto = {
                let (x, y) = (num(extra[1]), num(extra[2]));
                (x >= 0 && y >= 0).then_some((x as u16, y as u16))
            };
            let (rules, _) = types_field(f[5]);
            let want: Vec<&str> = outcome.split_whitespace().collect();
            let calls = want[4];
            let (moves, _, _) = logged(calls);
            let me = i32::from(w.units[mover].owner & 0x0F);
            let hostile_none = calls.contains(&format!("hostile:{me}:-1=1"));
            let mut landing = [0i8; 16];
            landing[10] = -2;
            let inp = RingSearchInputs {
                mask: g[0] as u32,
                nearest: g[1] as i32,
                nearest_dist: g[2] as i32,
                nearest_lm: g[3] as i32,
                own_dist: g[4] as i32,
                own_slot: g[5] as i32,
                a4: g[6] as i32,
                health: g[7] as i32,
                f4: g[8] as i32,
                f16c: g[9] as i32,
                mission: g[11] as i32,
                move_byte: g[12] as i32,
                moves: moves.unwrap_or(0),
                hostile_none,
                landing,
                tables,
            };
            let got = w.ring_search(&rules, mover, &inp);
            let short = &line[..line.len().min(200)];
            assert_eq!(got.stop, want[0], "stop\n{short}");
            let after: Vec<i64> = want[1].split(',').map(num).collect();
            assert_eq!(i64::from(w.units[mover].work), after[0], "work\n{short}");
            let mission = got.mission_write.map_or(g[11], i64::from);
            assert_eq!(mission, after[1], "mission\n{short}");
            let marks: Vec<u8> = want[2]
                .split(',')
                .map(|m| u8::from_str_radix(m, 16).unwrap())
                .collect();
            assert_eq!(got.marks, marks, "marks\n{short}");
            for p in want[3].split('+') {
                let (slot, orders) = p.split_once(':').unwrap();
                let slot = slot.parse::<usize>().unwrap();
                assert_eq!(
                    i64::from(w.units[slot].orders),
                    i64::from_str_radix(orders, 16).unwrap(),
                    "orders slot {slot}\n{short}"
                );
            }
            let want_notes: Vec<(i32, i32, i32, i32)> = calls
                .split('+')
                .filter_map(|p| p.strip_prefix("NOTE:"))
                .map(|n| {
                    let v: Vec<i32> = n.split(':').map(|v| v.parse().unwrap()).collect();
                    (v[0], v[1], v[2], v[4])
                })
                .collect();
            assert_eq!(got.notes, want_notes, "notes\n{short}");
            let (_, _, spends) = logged(calls);
            assert_eq!(got.spends, spends, "spend\n{short}");
            notes_seen += want_notes.len();
            tiles_marked +=
                usize::from(got.marks != inp.tables.iter().map(|t| t.mark).collect::<Vec<_>>());
            *seen.entry(got.stop.to_string()).or_default() += 1;
        }
        assert_eq!(seen.get("514344"), Some(&1275));
        assert_eq!(seen.get("51b1c5"), Some(&55));
        assert_eq!(seen.get("51b1ca"), Some(&453));
        assert_eq!(seen.get("51b1cf"), Some(&217));
        assert_eq!((notes_seen, tiles_marked), (375, 619));
    }
}
