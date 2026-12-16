//! Original unit placement `0x569856(slot, x, y, map, notify)` (#566), with its stack search
//! `0x569113` and head walk `0x56909a`, from the unpatched `civ2.bak`.
//!
//! The routine puts a unit on a tile. It looks for a live unit of the **same owner** already
//! standing there (`0x569113`: the lowest slot whose map word, column, row and owner byte match),
//! walks that unit's stack back to its head (`0x56909a`: the previous-link word `+0x1a` until it is
//! -1 or points at the unit itself), sets the unit's position (words `+0`, `+2`, `+4`) and links it
//! in front of that head: its previous link is -1, its next link `+0x1c` is the head, and the
//! head's previous link is the new unit. On a tile with no same-owner unit it marks the tile's unit
//! flag (byte `+1`, bit 1) and gives the tile the unit's owner (the high nibble of byte `+5`, 0xf
//! when the owner byte is outside 0..8), when the tile is inside the map.
//!
//! Like [`crate::unit_create`] the result is a memory-write list ([`Place::writes`]) replayed
//! against a Unicorn write log (`tools/unit_place_check.py`, 2,000 contexts, evidence §Unit
//! placement). The stack integrity check `0x568860` (it only repairs broken lists) is recorded
//! (`check:slot`), not ported: the cases hold consistent stacks. The network branches
//! (`[0x607652] >= 3`) are not run.

use std::collections::BTreeMap;

const UNITS: u32 = 0x607c58;
const UNIT_STRIDE: u32 = 40;

/// One record of the unit table as the placement reads it. The new unit's own entry stands in the
/// table with its position still -1 (creation leaves `0xffff` there).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PlaceEntry {
    pub x: i32,
    pub y: i32,
    pub map: i32,
    pub owner: i8,
    pub live: bool,
    /// The previous-link word `+0x1a` (-1 at the head of a stack).
    pub prev: i16,
}

#[derive(Debug, Clone)]
pub struct PlaceInputs {
    pub slot: usize,
    pub x: i32,
    pub y: i32,
    pub map: i32,
    pub width: i32,
    pub height: i32,
    pub units: Vec<PlaceEntry>,
}

/// The tile accessor `0x56fff0(x, y, map)` for a tile inside the map: the address of its 6-byte
/// record and the record.
pub trait PlaceEnv {
    fn tile(&self, x: i32, y: i32, map: i32) -> (u32, [u8; 6]);
}

/// The placement's effects: every byte written (final values) and the callees not ported,
/// `check:slot` (`0x568860`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Place {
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
}

/// `0x569856` for a game that is not networked.
pub fn place_unit(i: &PlaceInputs, env: &dyn PlaceEnv) -> Place {
    let mut o = Out(BTreeMap::new());
    let mut calls = Vec::new();
    for k in 0..4 {
        o.byte(0x65be3c + k, 0);
    }
    let owner = i32::from(i.units[i.slot].owner);
    // `0x569113`: the first live unit of this owner on the tile, then `0x56909a`: its stack's head.
    let found = i.units.iter().position(|e| {
        e.live && e.map == i.map && e.x == i.x && e.y == i.y && i32::from(e.owner) == owner
    });
    let mut head: i32 = -1;
    if let Some(k) = found {
        calls.push(format!("check:{k}"));
        let mut cur = k;
        loop {
            let prev = i32::from(i.units[cur].prev);
            if prev < 0 || prev as usize == cur || prev as usize >= i.units.len() {
                break;
            }
            cur = prev as usize;
        }
        head = cur as i32;
    }
    let u = UNITS + UNIT_STRIDE * i.slot as u32;
    o.word(u, i.x as u16);
    o.word(u + 2, i.y as u16);
    o.word(u + 4, i.map as u16);
    o.word(u + 0x1a, 0xffff);
    o.word(u + 0x1c, head as u16);
    if head >= 0 {
        o.word(UNITS + UNIT_STRIDE * head as u32 + 0x1a, i.slot as u16);
    } else if i.x >= 0 && i.width > i.x && i.y >= 0 && i.height > i.y {
        let (at, rec) = env.tile(i.x, i.y, i.map);
        o.byte(at + 1, rec[1] | 1);
        let nibble = if (0..=8).contains(&owner) {
            owner as u8
        } else {
            0xf
        };
        o.byte(at + 5, (rec[5] & 0xf) | (nibble << 4));
    }
    Place { writes: o.0, calls }
}

#[cfg(test)]
mod tests {
    use super::*;

    const VECTORS: &str = include_str!("../../../docs/evidence/unit-place-vectors.txt");
    const BUFFER: u32 = 0x740000;
    const BUFFER_STEP: u32 = 0x10000;

    /// The case generator of `tools/unit_place_check.py` (`Lcg`, `random_case`), draw for draw.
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
        width: i32,
        records: [Vec<[u8; 6]>; 2],
    }

    impl PlaceEnv for Env {
        fn tile(&self, x: i32, y: i32, map: i32) -> (u32, [u8; 6]) {
            let index = ((self.width / 2) * y + (x >> 1)) as usize;
            (
                BUFFER + BUFFER_STEP * map as u32 + 6 * index as u32,
                self.records[map as usize][index],
            )
        }
    }

    fn tile_record(g: &mut Lcg) -> [u8; 6] {
        let flags = if g.below(2) != 0 {
            [0x00, 0x01, 0x02, 0x03, 0x42, 0xc2, 0x80][g.below(7) as usize]
        } else {
            g.below(256) as u8
        };
        let first = g.below(256) as u8;
        let second = g.below(256) as u8;
        let third = g.below(256) as u8;
        let fourth = g.below(256) as u8;
        let last = g.below(256) as u8;
        [first, flags, second, third, fourth, last]
    }

    fn case(seed: u32) -> (PlaceInputs, Env) {
        const OWNERS: [i32; 8] = [0, 1, 2, 3, 7, 8, 9, 200];
        let mut g = Lcg(seed);
        let width = 2 * (3 + g.below(4)) as i32;
        let height = 3 + g.below(4) as i32;
        let _net = g.below(3);
        let _notify = g.below(2);
        let map = g.below(2) as i32;
        let count = 1 + g.below(14) as usize;
        let slot = g.below(count as u32) as usize;
        let owner = OWNERS[g.below(8) as usize];
        let (x, y) = if g.below(6) == 0 {
            (
                g.below(width as u32 + 4) as i32 - 2,
                g.below(height as u32 + 4) as i32 - 2,
            )
        } else {
            (g.below(width as u32) as i32, g.below(height as u32) as i32)
        };
        struct Raw {
            x: i32,
            y: i32,
            map: i32,
            owner: i32,
            live: bool,
        }
        let mut raw = Vec::new();
        for _ in 0..count {
            let ux = if g.below(2) != 0 {
                x
            } else {
                g.below(width as u32) as i32
            };
            let uy = if g.below(2) != 0 {
                y
            } else {
                g.below(height as u32) as i32
            };
            let umap = if g.below(4) != 0 {
                map
            } else {
                g.below(2) as i32
            };
            let uowner = if g.below(2) != 0 {
                owner
            } else {
                OWNERS[g.below(8) as usize]
            };
            let live = g.below(5) != 0;
            raw.push(Raw {
                x: ux,
                y: uy,
                map: umap,
                owner: uowner,
                live,
            });
        }
        raw[slot].live = true;
        let mut order: Vec<usize> = (0..count).collect();
        for k in (1..count).rev() {
            let j = g.below(k as u32 + 1) as usize;
            order.swap(k, j);
        }
        let mut prev = vec![-1i16; count];
        let mut last: std::collections::HashMap<(i32, i32, i32, i32), usize> = Default::default();
        for &i in &order {
            let u = &raw[i];
            if !u.live || i == slot {
                continue;
            }
            let key = (u.x, u.y, u.map, u.owner);
            if let Some(&before) = last.get(&key) {
                prev[i] = before as i16;
            }
            last.insert(key, i);
        }
        let per = (width / 2 * height + width / 2 + 2) as usize;
        let records = [
            (0..per).map(|_| tile_record(&mut g)).collect::<Vec<_>>(),
            (0..per).map(|_| tile_record(&mut g)).collect::<Vec<_>>(),
        ];
        let units = raw
            .iter()
            .enumerate()
            .map(|(i, u)| PlaceEntry {
                x: if i == slot { -1 } else { u.x },
                y: if i == slot { -1 } else { u.y },
                map: u.map,
                owner: if i == slot {
                    owner as u8 as i8
                } else {
                    u.owner as u8 as i8
                },
                live: u.live,
                prev: prev[i],
            })
            .collect();
        (
            PlaceInputs {
                slot,
                x,
                y,
                map,
                width,
                height,
                units,
            },
            Env { width, records },
        )
    }

    #[test]
    fn native_unit_placement_vectors() {
        let (mut linked, mut claimed, mut outside, mut deep) = (0, 0, 0, 0);
        let mut n = 0;
        for line in VECTORS.lines().filter(|l| !l.starts_with('#')) {
            let f: Vec<&str> = line.split(' ').collect();
            let seed: u32 = f[0].parse().unwrap();
            let (inputs, env) = case(seed);
            let got = place_unit(&inputs, &env);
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
            let notify = line.split(' ').nth(5).unwrap();
            let mine = format!(
                "{seed} {} {} {} {} {notify} -> {writes} {calls}",
                inputs.slot, inputs.x, inputs.y, inputs.map
            );
            assert_eq!(mine, line, "{line}");
            n += 1;
            if !got.calls.is_empty() {
                linked += 1;
                let found: usize = got.calls[0][6..].parse().unwrap();
                let head = (UNITS + UNIT_STRIDE * inputs.slot as u32 + 0x1c, 0u32);
                let head = got.writes[&head.0] as usize | (got.writes[&(head.0 + 1)] as usize) << 8;
                deep += usize::from(head != found && head != 0xffff);
            } else if got
                .writes
                .keys()
                .any(|&a| (BUFFER..BUFFER + 0x20000).contains(&a))
            {
                claimed += 1;
            } else {
                outside += 1;
            }
        }
        assert_eq!(n, 2000);
        assert!(
            linked > 800 && claimed > 600 && outside > 50 && deep > 100,
            "{linked} {claimed} {outside} {deep}"
        );
    }
    /// What the consistent cases cannot reach, read from the disassembly: the head walk follows a
    /// previous link to slot 0 (a word of 0 is a slot, only a negative word ends it) and stops at a
    /// unit linked to itself.
    #[test]
    fn the_head_walk_follows_links_blindly_and_stops_at_a_self_link() {
        let at = (2, 2);
        let entry = |owner: i8, prev: i16| PlaceEntry {
            x: at.0,
            y: at.1,
            map: 0,
            owner,
            live: true,
            prev,
        };
        let env = Env {
            width: 8,
            records: [vec![[0; 6]; 64], vec![]],
        };
        let run = |units: Vec<PlaceEntry>, slot: usize| {
            let mut units = units;
            units[slot] = PlaceEntry {
                x: -1,
                y: -1,
                ..units[slot]
            };
            let inputs = PlaceInputs {
                slot,
                x: at.0,
                y: at.1,
                map: 0,
                width: 8,
                height: 4,
                units,
            };
            let got = place_unit(&inputs, &env);
            let next = UNITS + UNIT_STRIDE * slot as u32 + 0x1c;
            (
                got.writes[&next] as u16 | (got.writes[&(next + 1)] as u16) << 8,
                got.calls,
            )
        };
        // Slot 2 stands on the tile and links back to slot 0 (another owner's), whose link ends it.
        let units = vec![entry(5, -1), entry(7, -1), entry(1, 0), entry(1, -1)];
        assert_eq!(run(units, 3), (0, vec!["check:2".to_string()]));
        let units = vec![entry(5, -1), entry(1, 1), entry(1, -1), entry(1, -1)];
        assert_eq!(run(units, 3).0, 1, "a self-link is the head");
    }
    /// The wiring: a created unit claims its tile exactly when the native placement does, with the
    /// same owner nibble, whether the tile holds a same-owner unit, a foreign one, both or none.
    #[test]
    fn a_created_units_tile_is_claimed_as_the_original_does() {
        let rules = tot_kit::parse_rules(
            "@UNITS\nWarrior,nil,0,1.,0,1a,1d,1h,1f,1,0,1,nil,000000000000000\n\
             Settler,nil,0,1.,0,0a,1d,1h,1f,1,0,5,nil,000000000000000\n",
        );
        let (mut claimed, mut kept) = (0, 0);
        for owner in [0u8, 1, 5, 7] {
            for (same, foreign) in [(false, false), (true, false), (false, true), (true, true)] {
                let mut w = crate::boot(&crate::tests_support::synthetic_save(), 1);
                let template = w.units[0].clone();
                w.units.clear();
                w.map.owner.fill(0xe);
                let at = (2u16, 2u16);
                let mut entries = Vec::new();
                let mut push = |w: &mut crate::WorldState, who: u8, id: u32| {
                    let mut u = template.clone();
                    (u.owner, u.x, u.y, u.id) = (who, at.0, at.1, id);
                    w.units.push(u);
                    entries.push(PlaceEntry {
                        x: i32::from(at.0),
                        y: i32::from(at.1),
                        map: 0,
                        owner: who as i8,
                        live: true,
                        prev: -1,
                    });
                };
                if same {
                    push(&mut w, owner, 10);
                }
                if foreign {
                    push(&mut w, owner.wrapping_add(1), 11);
                }
                let slot = w.units.len();
                entries.push(PlaceEntry {
                    x: -1,
                    y: -1,
                    map: 0,
                    owner: owner as i8,
                    live: true,
                    prev: -1,
                });
                let mut unit = template.clone();
                (unit.owner, unit.x, unit.y) = (owner, at.0, at.1);
                assert_eq!(w.allocate_unit(&rules, unit), Some(slot));
                let tile = w.map.stored_index(at.0, at.1).unwrap();
                let env = Env {
                    width: 2 * w.map.stored_w as i32,
                    records: [vec![[0, 0, 0, 0, 0, 0x0e]; 64], vec![]],
                };
                let inputs = PlaceInputs {
                    slot,
                    x: i32::from(at.0),
                    y: i32::from(at.1),
                    map: 0,
                    width: 2 * w.map.stored_w as i32,
                    height: w.map.stored_h as i32,
                    units: entries,
                };
                let native = place_unit(&inputs, &env);
                let (address, _) = env.tile(2, 2, 0);
                let expected = native.writes.get(&(address + 5)).map_or(0xe, |b| b >> 4);
                assert_eq!(
                    w.map.owner[tile], expected,
                    "owner {owner} same {same} foreign {foreign}"
                );
                if native.writes.contains_key(&(address + 5)) {
                    claimed += 1;
                } else {
                    kept += 1;
                }
            }
        }
        assert!(claimed >= 8 && kept >= 4, "{claimed} {kept}");
    }
}
