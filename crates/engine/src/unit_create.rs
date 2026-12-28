//! Original unit creation `0x56a1c0(type, civ, x, y, map)` (#566), from the unpatched `civ2.bak`.
//!
//! The routine takes the first free slot of the unit table (or appends one, within the limits
//! `engine::allocation` checks on the engine's own table), counts the unit for its civ (the word
//! `0x5f690e` for the types whose role is at most 4, the per-type byte `0x5f6980 + type`, the
//! dword `0x5f5a98 + 4 * civ`), gives it the next unit id (`0x5d1500`), fills its 40-byte record,
//! finds the nearest city with `0x42ffcc` (a civ's unit takes it as its **home** when it is the
//! civ's own), places the unit (`0x569856`), refreshes it (`0x41f704`) and, for a human's unit
//! after turn 0, shows the first-unit notices and remembers them in the word `0x607644`.
//!
//! Like [`crate::new_civ`], the result is a **memory-write list** ([`Create::writes`]): the world
//! lacks most of these words (the per-type counters, the unit-id counter, the tutorial flags), so
//! the port reports every byte the original writes and the replay compares them byte for byte with
//! a Unicorn write log (`tools/unit_create_check.py`, 1,500 contexts, evidence §Unit creation).
//! The placement, refresh, notice and box callees are **recorded** ([`Create::calls`]), not ported;
//! the network branches (`[0x607652] >= 3`) are not run.

use std::collections::BTreeMap;

const STRIDE: u32 = 3348;
const UNITS: u32 = 0x607c58;
const UNIT_STRIDE: u32 = 40;

/// What the routine reads. The tables the original keeps in memory are the fields: the unit
/// table's live flags (record dword `+0x1e`), the civ's words and the unit type's two bytes.
#[derive(Debug, Clone)]
pub struct CreateInputs {
    pub kind: u8,
    pub civ: u8,
    pub x: i32,
    pub y: i32,
    pub map: i32,
    /// The byte `0x607652`; the network branches (3 and up) are not ported.
    pub net_mode: u8,
    pub human_mask: u8,
    pub turn: i16,
    /// The word `0x607666` and, per slot below it, whether the record is live.
    pub count: i16,
    pub live: Vec<bool>,
    /// The civ's word `0x5f690e`, the per-type byte `0x5f6980 + type` and the dword
    /// `0x5f5a98 + 4 * civ`.
    pub civ_units: i16,
    pub type_count: u8,
    pub built: u32,
    /// The unit-id counter `0x5d1500`, the tutorial word `0x607644`, the help byte `0x60763b`
    /// and the notice argument `[0x5d0a14]`.
    pub id_counter: u32,
    pub tutorial: u16,
    pub help: u8,
    pub text_id: i32,
    /// The type's signed bytes `0x5f4709 + 40 * type` and `0x5f4712 + 40 * type` (the role).
    pub kind_a: i8,
    pub role: i8,
}

/// What the nearest-city search `0x42ffcc(x, y, map, -1, -1, -1)` finds: the city's slot and its
/// owner byte.
pub trait CreateEnv {
    fn nearest_city(&self, x: i32, y: i32, map: i32) -> Option<(usize, i8)>;
}

/// The routine's effects: the slot (-1 when the table is full), every byte written (final
/// values) and the callees not ported, in order: `place:slot:x:y:map:1` (`0x569856`),
/// `refresh:slot:1` (`0x41f704`), `notice:text:addr:slot` (`0x477090`) and `box:addr`
/// (`0x40cf90`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Create {
    pub ret: i32,
    pub writes: BTreeMap<u32, u8>,
    pub calls: Vec<String>,
}

struct Out(BTreeMap<u32, u8>);

impl Out {
    fn byte(&mut self, address: u32, v: u8) {
        self.0.insert(address, v);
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
}

/// `0x56a1c0` for a game that is not networked (`net_mode < 3`).
pub fn create_unit(i: &CreateInputs, env: &dyn CreateEnv) -> Create {
    let c = u32::from(i.civ);
    let b = c * STRIDE;
    let human = i.human_mask & (1u32 << (c & 31)) as u8 != 0;
    let mut o = Out(BTreeMap::new());
    let mut calls: Vec<String> = Vec::new();
    // The busy flag is raised on entry and cleared on every return.
    o.dword(0x65be1c, 0);
    let mut slot = 0usize;
    while (slot as i32) < i32::from(i.count) && i.live.get(slot).copied().unwrap_or(false) {
        slot += 1;
    }
    if slot as i32 == i32::from(i.count) {
        let full = i.count >= 0x800 || i.civ_units > 0x79c || (!human && i.count >= 0x7f8);
        if full {
            if human && i.net_mode < 3 {
                calls.push("box:5de8dc".to_string());
            }
            return Create {
                ret: -1,
                writes: o.0,
                calls,
            };
        }
        o.word(0x607666, (i.count as u16).wrapping_add(1));
    }
    let u = UNITS + UNIT_STRIDE * slot as u32;
    let mut civ_units = i.civ_units;
    if i.role <= 4 {
        civ_units = civ_units.wrapping_add(1);
        o.word(0x5f690e + b, civ_units as u16);
    }
    o.byte(
        0x5f6980 + b + u32::from(i.kind),
        i.type_count.wrapping_add(1),
    );
    o.dword(0x5f5a98 + 4 * c, i.built.wrapping_add(1));
    o.byte(u + 8, i.kind);
    o.byte(u + 9, i.civ);
    o.dword(u + 0x1e, i.id_counter);
    o.dword(0x5d1500, i.id_counter.wrapping_add(1));
    o.byte(u + 0xa, 0);
    o.byte(u + 0xc, 0);
    o.byte(u + 0xe, 0x58);
    o.word(u + 6, 0);
    o.byte(u + 0xb, 0);
    o.byte(u + 0x11, 0xff);
    o.byte(u + 0x12, 0xff);
    if let Some((city, owner)) = env.nearest_city(i.x, i.y, i.map) {
        if i.civ != 0 && i32::from(owner) == i32::from(i.civ) {
            o.byte(u + 0x12, city as u8);
        }
    }
    o.byte(u + 0xf, 0);
    o.byte(u + 0x10, 0);
    o.byte(u + 0xd, 0xff);
    for word in [0x1a, 0x1c, 0, 2, 0x14, 0x16, 0x18] {
        o.word(u + word, 0xffff);
    }
    o.word(u + 4, i.map as u16);
    o.byte(u + 0x22, 2);
    o.byte(u + 0x23, 0);
    o.byte(u + 0x24, 2);
    o.byte(u + 0x25, 0);
    calls.push(format!("place:{slot}:{}:{}:{}:1", i.x, i.y, i.map));
    calls.push(format!("refresh:{slot}:1"));
    // The first-unit notices of a human's game, remembered in the word `0x607644`.
    if i.turn != 0 && human && i.net_mode == 0 {
        let notice = |calls: &mut Vec<String>, text: u32| {
            calls.push(format!("notice:{}:{text:x}:{slot}", i.text_id));
        };
        let mut remember = |calls: &mut Vec<String>, bit: u16, text: u32| {
            if i.tutorial & bit == 0 {
                if i.help & 1 != 0 {
                    notice(calls, text);
                }
                o.word(0x607644, i.tutorial | bit);
            }
        };
        if i.kind_a == 2 {
            remember(&mut calls, 4, 0x5de8ec);
        } else if i.kind_a == 1 {
            remember(&mut calls, 2, 0x5de8f4);
        } else if i.role == 7 {
            remember(&mut calls, 0x10, 0x5de8fc);
        } else if i.help & 1 != 0 && i.role <= 4 {
            if civ_units == 1 {
                notice(&mut calls, 0x5de904);
            }
            if civ_units == 2 {
                notice(&mut calls, 0x5de910);
            }
        }
    }
    Create {
        ret: slot as i32,
        writes: o.0,
        calls,
    }
}

impl crate::WorldState {
    /// The home city the creation routine `0x56a1c0` (constructor `56a51d..56a579`) gives a new
    /// unit of `civ` at (x, y): the nearest city on the map (any owner, the later slot on a tie)
    /// when it is the civ's own, else 0xff; a civ-0 unit has none. Callers that the original
    /// follows with an explicit clear (the hut's AI path `54bd93`, nomads) do not use it.
    pub(crate) fn original_home(&self, civ: u8, x: u16, y: u16) -> u16 {
        if civ == 0 {
            return crate::NO_HOME;
        }
        match self.nearest_city(x, y) {
            Some((i, _)) if i32::from(self.cities[i].owner as u8 as i8) == i32::from(civ) => {
                i as u16
            }
            _ => crate::NO_HOME,
        }
    }

    /// The home of a hut's mercenary: the creation routine's rule holds on the displayed (human)
    /// path, while the hut's AI path clears it at `54bd93` (evidence §Hut mercenaries).
    pub(crate) fn hut_mercenary_home(&self, civ: u8, x: u16, y: u16) -> u16 {
        if self.human_mask & (1 << civ) != 0 {
            self.original_home(civ, x, y)
        } else {
            crate::NO_HOME
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::site::{nearest_city_in, SiteCity};

    const VECTORS: &str = include_str!("../../../docs/evidence/unit-create-vectors.txt");

    /// The case generator of `tools/unit_create_check.py` (`Lcg`, `random_case`), draw for draw.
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

    struct Env {
        cities: Vec<SiteCity>,
        owners: Vec<i8>,
        width: i32,
        flat: bool,
    }

    impl CreateEnv for Env {
        fn nearest_city(&self, x: i32, y: i32, map: i32) -> Option<(usize, i8)> {
            nearest_city_in(&self.cities, self.width, self.flat, map as usize, x, y)
                .map(|(slot, _)| (slot, self.owners[slot]))
        }
    }

    fn case(seed: u32) -> (CreateInputs, Env) {
        let mut g = Lcg(seed);
        let kind = g.below(61) as u8;
        let civ = g.below(8) as u8;
        let width = 2 * (4 + g.below(8)) as i32;
        let height = 4 + g.below(8);
        let x = g.below(width as u32) as i32;
        let y = g.below(height) as i32;
        let map = g.below(2) as i32;
        let net_mode = [0, 0, 0, 1, 2][g.below(5) as usize];
        let mut human = g.below(256) as u8;
        if g.below(2) != 0 {
            human |= 1 << civ;
        } else {
            human &= !(1u32 << civ) as u8;
        }
        let turn = [0, 0, 1, 5, 30, 120][g.below(6) as usize];
        let shape = g.below(10);
        let count: i16 = match shape {
            8 => [0x7f7, 0x7f8, 0x7ff, 0x800][g.below(4) as usize],
            9 => 0,
            7 => 6,
            _ => g.below(14) as i16,
        };
        let full = shape == 7 || shape == 8;
        let live = (0..count)
            .map(|_| full || g.below(4) != 0)
            .collect::<Vec<_>>();
        let civ_units = [0, 1, 2, 3, 0x79b, 0x79c, 0x79d, 50][g.below(8) as usize];
        let type_count = [0, 1, 7, 255][g.below(4) as usize];
        let built = [0, 5, 999, 0xffff_ffff][g.below(4) as usize];
        let id_counter = [0, 1, 77777, 0xffff_ffff][g.below(4) as usize];
        let mut tutorial = g.below(65536) as u16;
        if g.below(4) != 0 {
            tutorial &= !0x16;
        }
        let help = g.below(256) as u8;
        let text_id = g.below(500) as i32;
        let kind_a: Vec<i8> = (0..61)
            .map(|_| [0, 1, 2, 3, -1, 5][g.below(6) as usize])
            .collect();
        let role: Vec<i8> = (0..61).map(|_| g.below(12) as i8 - 1).collect();
        let flat = g.below(3) == 0;
        let mut cities = Vec::new();
        let mut owners = Vec::new();
        for _ in 0..g.below(7) {
            let cx = g.below(width as u32) as i32;
            let cy = g.below(height) as i32;
            let cmap = g.below(2) as usize;
            let owner = if g.below(2) != 0 {
                civ
            } else {
                g.below(8) as u8
            };
            let live = g.below(5) != 0;
            cities.push(SiteCity {
                x: cx,
                y: cy,
                map: cmap,
                live,
            });
            owners.push(owner as i8);
        }
        (
            CreateInputs {
                kind,
                civ,
                x,
                y,
                map,
                net_mode,
                human_mask: human,
                turn,
                count,
                live,
                civ_units,
                type_count,
                built,
                id_counter,
                tutorial,
                help,
                text_id,
                kind_a: kind_a[usize::from(kind)],
                role: role[usize::from(kind)],
            },
            Env {
                cities,
                owners,
                width,
                flat,
            },
        )
    }

    fn encode(seed: u32, i: &CreateInputs, got: &Create) -> String {
        let writes = if got.writes.is_empty() {
            "-".to_string()
        } else {
            got.writes
                .iter()
                .map(|(a, v)| format!("{a:x}={v:x}"))
                .collect::<Vec<_>>()
                .join(",")
        };
        let calls = if got.calls.is_empty() {
            "-".to_string()
        } else {
            got.calls.join(",")
        };
        format!(
            "{seed} {} {} {} {} {} -> {} {writes} {calls}",
            i.kind, i.civ, i.x, i.y, i.map, got.ret
        )
    }

    #[test]
    fn native_unit_creation_vectors() {
        let (mut refused, mut appended, mut reused, mut homed, mut notices) = (0, 0, 0, 0, 0);
        let mut n = 0;
        for line in VECTORS.lines().filter(|l| !l.starts_with('#')) {
            let seed: u32 = line.split(' ').next().unwrap().parse().unwrap();
            let (inputs, env) = case(seed);
            let got = create_unit(&inputs, &env);
            assert_eq!(encode(seed, &inputs, &got), line, "{line}");
            n += 1;
            match got.ret {
                r if r < 0 => refused += 1,
                r if r == i32::from(inputs.count) => appended += 1,
                _ => reused += 1,
            }
            if got.ret >= 0 {
                let home = UNITS + UNIT_STRIDE * got.ret as u32 + 0x12;
                homed += usize::from(got.writes[&home] != 0xff);
            }
            notices += got
                .calls
                .iter()
                .filter(|c| c.starts_with("notice:"))
                .count();
        }
        assert_eq!(n, 2000);
        assert!(
            refused > 100 && appended > 500 && reused > 500 && homed > 400 && notices > 80,
            "{refused} {appended} {reused} {homed} {notices}"
        );
    }
    /// The wiring: the engine's home city for a new unit is the native routine's, on every tile of
    /// a world with cities of several civs, for every civ.
    #[test]
    fn a_new_units_home_is_the_originals() {
        let mut world = crate::boot(&crate::tests_support::synthetic_save(), 1);
        let (w, h) = (2 * world.map.stored_w, world.map.stored_h);
        assert!(world.cities.len() >= 2);
        let spots = [
            (1, 1),
            (3, 1),
            (5, 3),
            (2, 2),
            (6, 0),
            (4, 2),
            (0, 0),
            (7, 3),
        ];
        for (k, c) in world.cities.iter_mut().enumerate() {
            (c.x, c.y) = spots[k % spots.len()];
            c.city_id = k as u32 + 1;
            c.owner = if k == 7 { 0 } else { (k % 3 + 1) as u16 };
        }
        world.cities[5].city_id = 0;
        let env = Env {
            cities: world
                .cities
                .iter()
                .map(|c| SiteCity {
                    x: i32::from(c.x),
                    y: i32::from(c.y),
                    map: usize::from(c.map_id),
                    live: c.city_id != 0,
                })
                .collect(),
            owners: world.cities.iter().map(|c| c.owner as u8 as i8).collect(),
            width: w as i32,
            flat: world.game_flags & 0x8000 != 0,
        };
        let mut owned = 0;
        for civ in 0..4u8 {
            for y in 0..h {
                for x in (y % 2..w).step_by(2) {
                    let mut i = case(56000).0;
                    (i.civ, i.x, i.y, i.map, i.count, i.live) =
                        (civ, x as i32, y as i32, 0, 0, vec![]);
                    (i.civ_units, i.role, i.net_mode, i.human_mask) = (0, 9, 0, 0);
                    let native = create_unit(&i, &env);
                    let home = crate::home_of_byte(native.writes[&(UNITS + 0x12)]);
                    assert_eq!(
                        world.original_home(civ, x as u16, y as u16),
                        home,
                        "{civ} {x},{y}"
                    );
                    owned += usize::from(home != crate::NO_HOME);
                }
            }
        }
        assert!(owned > 8, "{owned}");
        // A hut's mercenary keeps the home only on the human path.
        for civ in 1..4u8 {
            for (x, y) in [(1u16, 1u16), (3, 1), (5, 3), (2, 2)] {
                world.human_mask = 1 << civ;
                let home = world.original_home(civ, x, y);
                assert_eq!(world.hut_mercenary_home(civ, x, y), home);
                world.human_mask = 0;
                assert_eq!(world.hut_mercenary_home(civ, x, y), crate::NO_HOME);
            }
        }
    }
}
