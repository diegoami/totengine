//! The AI's missile-launch decision block `0x50cdf5`, from the unpatched
//! `civ2.bak` routine executed by `tools/ai_missile_check.py`
//! (`docs/evidence/ai-missile*`). The unit AI's dispatch (`0x50ee31`, after
//! part F) calls it for a unit whose type's attack byte `0x5f470c` is 0x63 or
//! more and keeps the answer as the unit's direction.
//!
//! The block scans the live cities of the active map for a target: another
//! civ's city, no SDI Defense (`0x43002e(city, 0x11)`), a signed size byte
//! above 4, an owner whose word `0x5f6916` satisfies `2 * word[c] > 3 *
//! word[me]` — or peace bit 0x10 towards me; a city that fails both is still
//! scored when the undecoded civ byte `0x5f69ad + 3348*c` is clear and
//! `2 * word[c] > word[me]` (the re-test compares the plain word, its `xor
//! edx, edx` dropping the factor 3) — and an embassy without the
//! alliance bit (treaty word `& 0x104 == 0x100`). The byte `0x5f69ad + 3348*c`
//! is read on the remaining path, but its branch re-tests the failed word
//! comparison and always skips: it never changes the outcome. Each candidate
//! is scored over the 3x3 around its tile (`0x5d1600`/`0x5d1610`, directions
//! 0..7): a tile holding my units costs 2, an embassy holder's stack pays its
//! size one per unit (`0x5691ed`/`0x568fdf`), any other holder costs 99, and
//! the signed size byte is halved towards zero. A candidate scoring above the
//! best must also lie within `0x568da2(unit) / byte[0x5f5eb8]` of my first
//! live city (`0x566c40`, the wrapped Manhattan distance halved). The launch
//! needs the best score to reach `10 - max(0, 5 - word[0x5f6910 + 3348*me])`
//! and a second unit of the type (`0x5f6980`); then the first 3x3 tile around
//! the chosen city that is no city tile (`0x57042e`) and holds no units
//! (`0x57054f`: the unit flag with an owner nibble other than 0xf) takes the
//! missile (`0x569afe`, the unlink `0x569547` plus the placement `0x569856`
//! — reported here, owned by the later wiring slice, together with the clear
//! of the record byte `+0xb`, which the engine does not model), and the
//! answer is the direction `j ^ 4` of the tile. When the
//! victim is a human civ (byte `0x60765b`), an unmarked holder takes treaty
//! `0x20000`, loses peace `0x10` and gains `0x4545d2(me, c, 0x10000)`, while
//! a holder already carrying the `0x20000` mark (the branch tests byte `+2`
//! of the treaty word) only drops the stamp word
//! `0x5f7380[c][me]` by 2 — a table the engine does not keep, so the write is
//! reported.

use crate::site::SiteMap;
use crate::WorldState;

/// The 3x3 tile offsets of `0x5d1600`/`0x5d1610`, directions 0..7 (the launch
/// scan's table; the scoring loop runs it with the ninth entry, the centre
/// `(0, 0)`, so a garrison inside the city counts too).
const OFFSETS: [(i32, i32); 8] = [
    (1, -1),
    (2, 0),
    (1, 1),
    (0, 2),
    (-1, 1),
    (-2, 0),
    (-1, -1),
    (0, -2),
];

/// The scoring loop's nine offsets: the ring plus the centre.
const RING9: [(i32, i32); 9] = [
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

/// The SDI Defense improvement (`0x43002e(city, 0x11)`).
const SDI: usize = 0x11;

/// What `0x50cdf5` reads besides the world: the per-civ and per-unit tables
/// the engine does not keep, and the movement allowance the probe answers per
/// case.
#[derive(Debug, Clone)]
pub struct MissileInputs {
    /// `0x568da2(unit)`, the movement allowance: the launch roll's bound.
    pub allowance: i32,
    /// The byte `0x5f5eb8`, the allowance's divisor.
    pub move_unit: u8,
    /// The per-civ words `0x5f6916`: the launch gate's count.
    pub unit_words: [i16; 8],
    /// The per-civ words `0x5f6910`: the threshold's city count.
    pub city_words: [i16; 8],
    /// The per-civ bytes `0x5f69ad`: the re-test's gate on the failed path.
    pub byte_69ad: [u8; 8],
    /// The per-type unit count `0x5f6980 + 3348 * me + type`.
    pub type_count: u8,
    /// The city count word `0x607668`: the loop's slot bound; cities beyond
    /// it are invisible even when live.
    pub city_count: usize,
    /// The stamp words `0x5f7380[c][me]`, read by the marked-victim branch.
    pub stamps: [i16; 8],
}

/// What `0x50cdf5` answers and writes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MissileLaunch {
    /// The dispatch's answer local `-0xc4`: the direction `j ^ 4` of the
    /// launch tile, or 8.
    pub answer: i32,
    /// The tile the missile was placed on, when it launched.
    pub launch: Option<(i32, i32)>,
    /// The chosen city (the world's city index) and its score, once a
    /// candidate survived the threshold and the per-type count.
    pub target: Option<(usize, i32)>,
    /// The marked-victim branch's stamp write: (c, the word after the `-2`).
    /// The stamp table is not world state, so the engine does not keep it.
    pub stamp: Option<(usize, i16)>,
}

impl WorldState {
    /// `0x50cdf5(unit)`: see the module documentation. The treaty and orders
    /// writes are applied (world state); the missile's own move is only
    /// reported in [`MissileLaunch::launch`].
    pub fn missile_launch(&mut self, unit: usize, inp: &MissileInputs) -> MissileLaunch {
        let mut out = MissileLaunch {
            answer: 8,
            launch: None,
            target: None,
            stamp: None,
        };
        let Some(u) = self.units.get(unit).filter(|u| u.id != 0) else {
            return out;
        };
        let me = u.owner;
        let site = SiteMap::from_world(self);
        let count = inp.city_count.min(self.cities.len());
        let mut best = -1i32;
        let mut best_city = None;
        for (slot, city) in self.cities.iter().take(count).enumerate() {
            // The live dword `+0x56` and the map word `+4` against the active map.
            if city.city_id == 0 || city.map_id != 0 {
                continue;
            }
            let c = city.owner as u8;
            if c == me {
                continue;
            }
            // `0x43002e(slot, 0x11)`: the city's SDI Defense bit.
            if city.buildings[SDI / 8] & (1 << (SDI % 8)) != 0 {
                continue;
            }
            if city.size as u8 as i8 <= 4 {
                continue;
            }
            let row = me as usize & 7;
            let col = c as usize & 7;
            let word = self.diplomacy[row][col];
            let wc = i32::from(inp.unit_words[col]);
            let wm = i32::from(inp.unit_words[row]);
            // The gate: `2 * word[c] > 3 * word[me]`, else peace bit 0x10;
            // a city that fails both is still scored when the byte `0x5f69ad`
            // is clear and the re-test `2 * word[c] > word[me]` passes.
            let mut scored = 2 * wc > 3 * wm || word & 0x10 != 0;
            if !scored && inp.byte_69ad[col] == 0 {
                scored = 2 * wc > wm;
            }
            if !scored {
                continue;
            }
            // An embassy without the alliance bit.
            if word & 0x104 != 0x100 {
                continue;
            }
            // The score: the 3x3 around the city, the centre included.
            let mut score = 0i32;
            for (dx, dy) in RING9 {
                let x = self.wrap_x(i32::from(city.x) + dx);
                let y = i32::from(city.y) + dy;
                if !site.inside(x, y) {
                    continue;
                }
                // `0x57054f`: -1 without the unit flag or with owner 0xf.
                let record = site.record(x, y, 0);
                let occ = i32::from(record[5] >> 4);
                if record[1] & 1 == 0 || occ == 0xf {
                    continue;
                }
                if occ <= 0 {
                    continue;
                }
                if occ == i32::from(me & 7) {
                    score -= 2;
                } else if self.diplomacy[row][occ as usize & 7] & 0x104 == 0x100 {
                    // The stack's size, one per unit.
                    let mut head = self.unit_head_at(x, y, false);
                    while head >= 0 {
                        score += 1;
                        head = self.stack_next(head);
                    }
                } else {
                    score -= 99;
                }
            }
            score += i32::from(city.size as u8 as i8 >> 1);
            if score <= best {
                continue;
            }
            // The roll: within allowance / move-unit of my first live city.
            let mut rolled = false;
            for other in self.cities.iter().take(count) {
                if other.city_id == 0 || other.map_id != 0 || other.owner as u8 != me {
                    continue;
                }
                let d = self.air_distance((other.x, other.y), (city.x, city.y));
                if d <= inp.allowance / i32::from(inp.move_unit) {
                    rolled = true;
                    break;
                }
            }
            if !rolled {
                continue;
            }
            best = score;
            best_city = Some(slot);
        }
        let Some(slot) = best_city else {
            return out;
        };
        // The threshold `10 - max(0, 5 - word[0x5f6910 + 3348*me])` and the
        // second unit of the type (`0x5f6980`).
        let clamp = (5 - i32::from(inp.city_words[me as usize & 7])).max(0);
        if 10 - clamp > best || inp.type_count <= 1 {
            return out;
        }
        out.target = Some((slot, best));
        let (cx, cy, owner) = {
            let city = &self.cities[slot];
            (i32::from(city.x), i32::from(city.y), city.owner as u8)
        };
        for (j, (dx, dy)) in OFFSETS.iter().enumerate() {
            let x = self.wrap_x(cx + dx);
            let y = cy + dy;
            if !site.inside(x, y) {
                continue;
            }
            // `0x57042e < 0`: the tile is no city tile.
            if site.city_owner(x, y, 0) >= 0 {
                continue;
            }
            // `0x57054f < 0`: no units hold the tile.
            let record = site.record(x, y, 0);
            if record[1] & 1 != 0 && record[5] >> 4 != 0xf {
                continue;
            }
            // `0x569afe(unit, x, y, 0, 1)`: the unlink `0x569547` and the
            // placement `0x569856` are the wiring slice's; the record byte
            // `+0xb` it clears is not modelled.
            out.launch = Some((x, y));
            let col = (owner & 7) as usize;
            if self.human_mask & (1 << (owner & 7)) != 0 {
                // The mark test reads byte `+2` of the treaty word: bit
                // `0x20000`. A holder already marked only drops the stamp
                // word `0x5f7380[c][me]` by 2.
                if self.diplomacy[me as usize & 7][col] & 0x20000 != 0 {
                    out.stamp = Some((col, inp.stamps[col] - 2));
                } else {
                    self.diplomacy[me as usize & 7][col] |= 0x20000;
                    self.diplomacy[me as usize & 7][col] &= !0x10;
                    self.treaty_set(me, owner, 0x10000);
                }
            }
            out.answer = (j ^ 4) as i32;
            return out;
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;

    /// The vector's `-`-joined signed fields.
    fn joined(field: &str) -> Vec<i64> {
        field.split('+').map(|v| v.parse().unwrap()).collect()
    }

    fn hex(field: &str) -> u32 {
        u32::from_str_radix(field.trim_start_matches("0x"), 16).unwrap()
    }

    /// A decimal or `0x`-prefixed field.
    fn num(field: &str) -> i64 {
        match field.strip_prefix("0x") {
            Some(hex) => i64::from_str_radix(hex, 16).unwrap(),
            None => field.parse().unwrap(),
        }
    }

    /// The vector's world: 200 tiles of `improvements, owner nibble, terrain`,
    /// the city list and the units in placement order (the last of a tile's
    /// same-owner group is the stack's head, the engine's `stack_pos` 0).
    #[allow(clippy::too_many_arguments)]
    fn build(
        base: &WorldState,
        tiles: &str,
        cities: &str,
        units: &str,
        slot0: i64,
        humans: i64,
        difficulty: i64,
        treaties: &BTreeMap<(usize, usize), u32>,
    ) -> WorldState {
        let n = 200;
        let (mut improvements, mut owner) = (vec![0u8; n], vec![0xFu8; n]);
        let mut terrain = vec![2u8; n];
        for (i, t) in tiles.split(',').enumerate() {
            assert_eq!(t.len(), 4, "{t}");
            improvements[i] = u8::from_str_radix(&t[0..2], 16).unwrap();
            owner[i] = u8::from_str_radix(&t[2..3], 16).unwrap();
            terrain[i] = u8::from_str_radix(&t[3..4], 16).unwrap();
        }
        let mut w = base.clone();
        w.map = crate::MapState {
            stored_w: 10,
            stored_h: 20,
            terrain,
            landmass: vec![1; n],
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
            owner,
            resource_seed: 0,
            huts_enabled: false,
            other_seeds: Vec::new(),
        };
        (w.human_mask, w.game_flags, w.difficulty) = (humans as u8, 0x10, difficulty as u8);
        let template = w.cities[0].clone();
        w.cities.clear();
        if slot0 == 0 {
            // The harness's first city sits in slot 0; the engine keeps a dead
            // slot 0 in front of the live ones.
            let mut dead = template.clone();
            dead.city_id = 0;
            w.cities.push(dead);
        }
        for (i, c) in cities.split('+').enumerate() {
            let v: Vec<i64> = c.split(',').map(|p| p.parse().unwrap()).collect();
            let mut city = template.clone();
            (city.x, city.y, city.owner, city.map_id, city.city_id) =
                (v[0] as u16, v[1] as u16, v[2] as u16, 0, 901 + i as u32);
            city.size = v[3] as u16;
            if v[4] != 0 {
                // Improvement 17 (SDI Defense), record byte +0x38 bit 1.
                city.buildings[SDI / 8] |= 1 << (SDI % 8);
            }
            w.cities.push(city);
        }
        let mut unit = w.units[0].clone();
        unit.id = 0;
        w.units = vec![unit; 16].into();
        let mut order: Vec<(usize, u8, (u16, u16))> = Vec::new();
        for u in units.split('+') {
            let v: Vec<i64> = u.split(',').map(|p| p.parse().unwrap()).collect();
            let slot = v[4] as usize;
            let u = &mut w.units[slot];
            (u.type_id, u.owner, u.id) = (v[0] as u8, v[1] as u8, 100 + slot as u32);
            (u.x, u.y) = (v[2] as u16, v[3] as u16);
            u.orders = 0xff;
            order.push((slot, v[1] as u8, (v[2] as u16, v[3] as u16)));
        }
        // The placement's stack order: the last placed of a tile's same-owner
        // group is the head, so number the groups in reverse placement order.
        let mut pos: BTreeMap<((u16, u16), u8), u16> = BTreeMap::new();
        for (slot, owner, at) in order.iter().rev() {
            let count = pos.entry((*at, *owner)).or_insert(0);
            w.units[*slot].stack_pos = *count;
            *count += 1;
        }
        for (&(a, b), &word) in treaties {
            w.diplomacy[a][b] = word;
        }
        w
    }

    fn parse_treaties(field: &str) -> BTreeMap<(usize, usize), u32> {
        field
            .split('+')
            .map(|p| {
                let (pair, word) = p.split_once(':').unwrap();
                let (a, b) = pair.split_once('>').unwrap();
                ((a.parse().unwrap(), b.parse().unwrap()), hex(word))
            })
            .collect()
    }

    /// The 2,000 native contexts of `tools/ai_missile_check.py`, replayed.
    #[test]
    fn native_missile_launch_vectors() {
        let base = crate::boot(&crate::tests_support::synthetic_save(), 1);
        let mut seen = BTreeMap::<String, usize>::new();
        let mut launches = 0;
        let mut stamp_writes = 0;
        for line in include_str!("../../../docs/evidence/ai-missile-vectors.txt")
            .lines()
            .filter(|l| !l.starts_with('#') && !l.is_empty())
        {
            let (case, outcome) = line.split_once(" -> ").unwrap();
            let f: Vec<&str> = case.split_whitespace().collect();
            assert_eq!(f.len(), 12, "{}", &line[..60]);
            let globals: Vec<&str> = f[0].split(',').collect();
            let unit_words: Vec<i16> = joined(f[1]).iter().map(|&v| v as i16).collect();
            let city_words: Vec<i16> = joined(f[2]).iter().map(|&v| v as i16).collect();
            let byte_69ad: Vec<u8> = joined(f[3]).iter().map(|&v| v as u8).collect();
            let stamps: Vec<i16> = joined(f[4]).iter().map(|&v| v as i16).collect();
            let unit: Vec<i64> = f[6].split(',').map(num).collect();
            let treaties = parse_treaties(f[10]);
            let mut w = build(
                &base,
                f[11],
                f[8],
                f[9],
                f[7].parse().unwrap(),
                globals[1].parse().unwrap(),
                globals[0].parse().unwrap(),
                &treaties,
            );
            // f[3] is the undecoded byte 0x5f69ad: read by the original but
            // dead (its branch always skips), so the replay ignores it.
            let slot = unit[0] as usize;
            let inp = MissileInputs {
                allowance: globals[3].parse().unwrap(),
                move_unit: globals[2].parse().unwrap(),
                unit_words: unit_words.clone().try_into().unwrap(),
                city_words: city_words.clone().try_into().unwrap(),
                type_count: f[5].parse().unwrap(),
                city_count: globals[4].parse().unwrap(),
                byte_69ad: byte_69ad.clone().try_into().unwrap(),
                stamps: stamps.clone().try_into().unwrap(),
            };
            let before = (w.units[slot].x, w.units[slot].y, w.units[slot].orders);
            let got = w.missile_launch(slot, &inp);
            let want: Vec<&str> = outcome.split_whitespace().collect();
            let answer: i32 = want[0].parse().unwrap();
            assert_eq!(got.answer, answer, "answer\n{}", &line[..80]);
            let after: Vec<i64> = want[1].split(',').map(num).collect();
            let (launch_x, launch_y) = (after[0] as i32, after[1] as i32);
            if answer == 8 {
                assert_eq!(got.launch, None, "launch\n{}", &line[..80]);
                assert_eq!(got.stamp, None, "stamp\n{}", &line[..80]);
            } else {
                launches += 1;
                assert_eq!(
                    got.launch,
                    Some((launch_x, launch_y)),
                    "launch\n{}",
                    &line[..80]
                );
            }
            // The unit record's modelled fields are untouched: the move and the
            // byte `+0xb` clear are the wiring slice's.
            assert_eq!(
                (w.units[slot].x, w.units[slot].y, w.units[slot].orders),
                before,
                "the unit is untouched\n{}",
                &line[..80]
            );
            if let Some((c, v)) = got.stamp {
                stamp_writes += 1;
                let after_stamps = joined(want[5]);
                assert_eq!(i64::from(v), after_stamps[c], "stamp word\n{}", &line[..80]);
                assert_ne!(
                    i64::from(stamps[c]),
                    after_stamps[c],
                    "stamp write\n{}",
                    &line[..80]
                );
            }
            for (pair, word) in parse_treaties(want[4]) {
                assert_eq!(
                    w.diplomacy[pair.0][pair.1],
                    word,
                    "treaty {pair:?}\n{}",
                    &line[..80]
                );
            }
            if got.target.is_some() {
                *seen.entry("target".into()).or_default() += 1;
            }
        }
        assert_eq!(launches, 354, "{launches}");
        assert_eq!(stamp_writes, 17, "{stamp_writes}");
        eprintln!("{seen:?}");
    }
}
