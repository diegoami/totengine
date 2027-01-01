//! The unit AI's role-6 section, the diplomat-target selection: `0x50ee31` from `0x50fe86` to
//! the shared tails `0x51b242`..`0x51b25b`, from the unpatched `civ2.bak` routine executed by
//! `tools/ai_diplomat_check.py` (`docs/evidence/ai-diplomat*`, evidence README §The AI's
//! diplomat targets). Reached for a unit whose effective role `-0xe0` is 6 (the Diplomat
//! family; Spies included).
//!
//! A unit with go-to orders (`+0x11 == 0xc`) whose destination city (`0x42fe9b`: on map, the
//! tile a city tile with an owner (`0x57042e`), then the live city's slot) is foreign and
//! untreatied (`& 0xe == 0`) keeps its mission (`-0xa0 = 1`, tail `51b25b`). Otherwise, from a
//! tile that is no ocean tile (`0x57012c`, tail `51b256`), every live city within the count
//! word that shares the unit's tile's landmass (`0x5701d1`) is scored. (The routine's
//! ocean-branch ring scan — neighbour tiles a type may stand on, `0x57073a` — is unreachable:
//! the same ocean test already exited at `0x50ff7a`, so the in-loop test at `0x51008f` never
//! branches; not ported.) Own cities score `99 - distance`; foreign cities start at 100 and
//! run the adjustments — only against a treaty holder (`& 0xe`): the human gate, the city flag
//! `+6 & 8`, the `0x5537c9` answer halving the score and jumping straight to the peace block
//! (past every rank and goodwill gate), the rank gate, and (for non-Spies without a wide rates
//! gap over the civ bytes `0x5f68b8`) the goodwill tests — my government below 5, the holder
//! at rank 7 or more, alliances at least even on those bytes — then the strategic tables
//! (`0x5f6a70` wants, `0x5f6c70` fears, `0x5f6e70` land counts): a treaty holder is halved, or
//! dropped, unless an alliance, a weak holder government, satisfied wants or an empty land
//! count says otherwise. Then the peace word `0x2000` pays 100, else the holder's attitude
//! (`0x4546ae`), the score divides by the distance plus one (parity-class mismatches between
//! the record byte `+0x12` and the slot pay 8 distance unless the tile's road forgives a close
//! city), a holder city with the record flag `+6 & 8` — which only no-treaty cities can carry
//! past the adjustments — is halved again over its flag and civ byte with the `0x5537c9`
//! answer forcing its score to 1, and finally the score gains 100. The best city takes the
//! unit via `0x505b1f(unit, 0x53, x, y)` (the engine applies the go-to orders; the byte `+0xe`
//! the routine also writes is not modelled); a unit without any candidate and without orders
//! is disbanded (`0x56c652(unit, 1)` — reported, the deletion kernel stays out of the block).
//!
//! **Not wired** (the built-in AI has none of the unit AI's frame).

use crate::coast_goto::GOTO_ORDERS;
use crate::site::SiteMap;
use crate::WorldState;
use std::collections::BTreeMap;

/// The Spy type (`0x2f` = 47): it skips the goodwill tests.
const SPY: u8 = 0x2f;

/// What the section reads besides the world: the civ-record and AI-strategy
/// tables the engine does not keep, the city count bound, and the answer of
/// the compound AI-mode test `0x5537c9` (meaning not decoded).
#[derive(Debug, Clone)]
pub struct DiplomatInputs {
    /// The `0x5537c9(me)` answer: a non-zero answer halves a treaty holder's
    /// score (and forces a flag-8 city's score to 1).
    pub advisor: i32,
    /// The per-civ rank bytes `0x607772`.
    pub rank: [u8; 8],
    /// The government bytes `0x5f68bd`.
    pub governments: [u8; 8],
    /// The per-civ bytes `0x5f68b8` (beside the rates word; meaning not decoded).
    pub byte_68b8: [u8; 8],
    /// The wants word `0x5f6a70 + 3348*me + 2*landmass`.
    pub wants: i16,
    /// The fears words `0x5f6c70 + 3348*c + 2*landmass`.
    pub fears: [i16; 8],
    /// The landmass city-count byte `0x5f6e70 + 3348*me + landmass`.
    pub landmass_count: u8,
    /// The city count word `0x607668`: the loop's slot bound; cities beyond
    /// it are invisible even when live.
    pub city_count: usize,
    /// The unit record's byte `+0x12`: its remainder mod 3 against the slot's
    /// sets the distance penalty of a parity-class foreign city.
    pub record_b12: u16,
}

/// What the section answers and writes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DiplomatTarget {
    /// The tail the block left by.
    pub stop: &'static str,
    /// Every frame local written (the offsets are the positive distances from
    /// the frame's `ebp`).
    pub frame: BTreeMap<u32, u32>,
    /// The go-to destination issued (`0x505b1f(unit, 0x53, x, y)`); the
    /// engine applies the unit's orders `0xc` and destination.
    pub goto: Option<(i32, i32)>,
    /// The useless-diplomat disband (`0x56c652(unit, 1)`), reported.
    pub disband: bool,
    /// The chosen city (world index) and its score, when one was adopted.
    pub target: Option<(usize, i32)>,
}

impl WorldState {
    /// The unit AI's role-6 section; see the module documentation. The go-to
    /// orders are applied (world state); the disband is only reported.
    pub fn diplomat_city_choice(&mut self, unit: usize, inp: &DiplomatInputs) -> DiplomatTarget {
        let mut out = DiplomatTarget {
            stop: "",
            frame: BTreeMap::new(),
            goto: None,
            disband: false,
            target: None,
        };
        let Some(u) = self.units.get(unit).filter(|u| u.id != 0) else {
            return out;
        };
        let site = SiteMap::from_world(self);
        let me = u.owner;
        let row = me as usize & 7;
        let (ux, uy) = (i32::from(u.x), i32::from(u.y));
        let unit_type = u.type_id;
        let orders = u.orders;
        let goto = u.goto;
        // Block A: a running mission into a foreign, untreatied city stands.
        if orders == GOTO_ORDERS {
            // `0x42fe9b`: on map, the tile a city tile with an owner
            // (`0x57042e`), then the live city's slot at the tile — the scan
            // bounded by the city count word, like every loop here.
            let slot = goto.and_then(|(gx, gy)| {
                let (gx, gy) = (i32::from(gx), i32::from(gy));
                if !site.inside(gx, gy) || site.city_owner(gx, gy, 0) < 0 {
                    return None;
                }
                let count = inp.city_count.min(self.cities.len());
                (0..count).find(|&i| {
                    let c = &self.cities[i];
                    c.city_id != 0 && c.map_id == 0 && (c.x, c.y) == (gx as u16, gy as u16)
                })
            });
            out.frame
                .insert(0x134, slot.map_or(-1i32, |s| s as i32) as u32);
            let foreign = slot
                .map(|s| self.cities[s].owner as u8)
                .filter(|&c| c != me)
                .map(|c| self.diplomacy[row][c as usize & 7] & 0xe == 0);
            if foreign == Some(true) {
                out.frame.insert(0xa0, 1);
                out.stop = "51b25b";
                return out;
            }
        }
        // Block B: score every reachable city. The unit's tile must be land
        // (`0x57012c`, tail `51b256`); the in-loop repeat of that test then
        // never branches, so the routine's ring scan stays unreachable.
        if site.is_ocean(ux, uy, 0) {
            out.stop = "51b256";
            return out;
        }
        out.frame.insert(0x20, inp.advisor as u32);
        out.frame.insert(0x34, (-999i32) as u32);
        out.frame.insert(0x160, (-1i32) as u32);
        out.frame.insert(0x134, 0);
        let count = inp.city_count.min(self.cities.len());
        let mut best = -999i32;
        let mut best_city: Option<usize> = None;
        let unit_lm = site.landmass(ux, uy, 0);
        let road = i32::from((site.record(ux, uy, 0)[1] & 0x10) >> 4);
        for i in 0..count {
            let city = &self.cities[i];
            if city.city_id == 0 || !city.lies_by(u.y) {
                continue;
            }
            // Reachable: the city must share the unit's tile's landmass.
            let city_lm = site.landmass(i32::from(city.x), i32::from(city.y), 0);
            out.frame.insert(0x174, city_lm as u32);
            if city_lm != unit_lm {
                continue;
            }
            let c = city.owner as u8;
            out.frame.insert(0x74, c as u32);
            let col = c as usize & 7;
            let w2 = 2 * self.map.stored_w as i32;
            let mut d = crate::placement::diamond_distance(
                w2,
                !self.wraps(),
                ux,
                uy,
                i32::from(city.x),
                i32::from(city.y),
            );
            out.frame.insert(0x6c, d as u32);
            // The parity classes of the record byte `+0x12` (unsigned) and the
            // slot: a mismatch pays 8 distance unless the tile's road forgives
            // a close city.
            if i32::from(inp.record_b12) % 3 != (i % 3) as i32 && road + 3 < d {
                d += 8;
                out.frame.insert(0x6c, d as u32);
            }
            let word = self.diplomacy[row][col];
            let mut score;
            if c == me {
                score = 0x63 - d;
                out.frame.insert(0x14, score as u32);
            } else {
                score = 0x64;
                out.frame.insert(0x14, score as u32);
                // The adjustments run only against a treaty holder.
                let mut skip = false;
                let mut to_peace = false;
                if word & 0xe != 0 {
                    if self.human_mask & (1 << (c & 7)) == 0 || city.flags & 0x8 != 0 {
                        skip = true;
                    } else {
                        // The `0x5537c9` answer halves the score and jumps
                        // straight to the peace block, past every rank and
                        // goodwill gate.
                        if inp.advisor != 0 {
                            score >>= 1;
                            out.frame.insert(0x14, score as u32);
                            to_peace = true;
                        }
                        if !to_peace && inp.rank[col] < inp.rank[row] {
                            skip = true;
                        } else if !to_peace
                            && unit_type != SPY
                            && i32::from(inp.byte_68b8[col]) - i32::from(inp.byte_68b8[row]) < 10
                        {
                            // The goodwill tests: my government below 5, the
                            // holder at rank 7 or more, alliances at least
                            // even on the civ byte `0x5f68b8`.
                            let goodwill_drops = i32::from(inp.governments[row]) >= 5
                                || inp.rank[col] < 7
                                || (word & 8 != 0
                                    && i32::from(inp.byte_68b8[col])
                                        < i32::from(inp.byte_68b8[row]));
                            if goodwill_drops {
                                skip = true;
                            }
                        }
                    }
                }
                if skip {
                    continue;
                }
                // The wants test at `0x510471` (skipped by the `0x5537c9` jump):
                // a treaty holder is halved, or dropped, on the strategic tables.
                if word & 0xe != 0 && !to_peace {
                    let halve = word & 8 != 0
                        || i32::from(inp.governments[col]) < 5
                        || i32::from(inp.wants) >= i32::from(inp.fears[col])
                        || inp.landmass_count == 0;
                    if !halve {
                        continue;
                    }
                    score >>= 1;
                    out.frame.insert(0x14, score as u32);
                }
                // The peace word `0x2000` pays 100, else the holder's attitude.
                if word & 0x2000 != 0 {
                    score += 100;
                } else {
                    score += i32::from(self.ai_state.attitudes[row][col]);
                }
                out.frame.insert(0x14, score as u32);
                score /= d + 1;
                out.frame.insert(0x14, score as u32);
                // A flag-8 city is halved again — and the `0x5537c9` answer
                // forces its score to 1. No-treaty cities reach this block
                // without the earlier flag-8 skip.
                if city.flags & 0x8 != 0 {
                    score >>= 1;
                    out.frame.insert(0x14, score as u32);
                    if i32::from(inp.byte_68b8[row]) + 6 < i32::from(inp.byte_68b8[col]) {
                        score >>= 1;
                        out.frame.insert(0x14, score as u32);
                    }
                    if inp.advisor != 0 {
                        score = 1;
                        out.frame.insert(0x14, score as u32);
                    }
                }
                score += 100;
                out.frame.insert(0x14, score as u32);
            }
            if score > best {
                best = score;
                best_city = Some(i);
                out.frame.insert(0x34, score as u32);
                out.frame.insert(0x160, i as u32);
            }
        }
        // The loop's counter ends at the bound.
        out.frame.insert(0x134, count as u32);
        let Some(slot) = best_city else {
            // No candidate: keep running orders, else the diplomat dies.
            if orders == GOTO_ORDERS {
                out.stop = "51b251";
            } else {
                out.disband = true;
                out.stop = "51b24c";
            }
            return out;
        };
        out.frame.insert(0xa0, 1);
        out.frame.insert(0x134, slot as u32);
        let (cx, cy, owner) = {
            let city = &self.cities[slot];
            (i32::from(city.x), i32::from(city.y), city.owner as u8)
        };
        if orders == GOTO_ORDERS && owner == me {
            out.stop = "51b247";
            return out;
        }
        // `0x505b1f(unit, 0x53, x, y)`: the engine applies the go-to orders
        // (the byte `+0xe` the routine also writes is not modelled).
        self.units[unit].orders = GOTO_ORDERS;
        self.units[unit].goto = Some((cx as u16, cy as u16));
        out.goto = Some((cx, cy));
        out.target = Some((slot, best));
        out.stop = "51b242";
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

    /// A decimal or `0x`-prefixed field.
    fn num(field: &str) -> i64 {
        match field.strip_prefix("0x") {
            Some(hex) => i64::from_str_radix(hex, 16).unwrap(),
            None => field.parse().unwrap_or_else(|_| panic!("num {field}")),
        }
    }

    fn parse_treaties(field: &str) -> BTreeMap<(usize, usize), u32> {
        if field == "-" {
            return BTreeMap::new();
        }
        field
            .split('+')
            .map(|p| {
                let (pair, word) = p.split_once(':').unwrap();
                let (a, b) = pair.split_once('>').unwrap();
                ((a.parse().unwrap(), b.parse().unwrap()), num(word) as u32)
            })
            .collect()
    }

    /// The vector's world: 200 tiles of `improvements, owner nibble, terrain`
    /// (the harness's landmass: 2 ocean, 1 land), the city list and the unit.
    #[allow(clippy::too_many_arguments)]
    fn build(
        base: &WorldState,
        tiles: &str,
        cities: &str,
        unit: &str,
        slot0: i64,
        humans: i64,
        attitudes: &[i64],
        me: usize,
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
        let landmass: Vec<u8> = terrain
            .iter()
            .map(|&t| if t == 10 { 2 } else { 1 })
            .collect();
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
            owner,
            resource_seed: 0,
            huts_enabled: false,
            other_seeds: Vec::new(),
        };
        w.human_mask = humans as u8;
        let template = w.cities[0].clone();
        w.cities.clear();
        if slot0 == 0 {
            let mut dead = template.clone();
            dead.city_id = 0;
            w.cities.push(dead);
        }
        if cities != "-" {
            for (i, c) in cities.split('+').enumerate() {
                let v: Vec<i64> = c.split(',').map(|p| p.parse().unwrap()).collect();
                let mut city = template.clone();
                (city.x, city.y, city.owner, city.map_id, city.city_id) =
                    (v[0] as u16, v[1] as u16, v[2] as u16, 0, 901 + i as u32);
                city.flags = v[3] as u32;
                w.cities.push(city);
            }
        }
        let mut unit_t = w.units[0].clone();
        unit_t.id = 0;
        w.units = vec![unit_t; 16].into();
        let v: Vec<i64> = unit.split(',').map(num).collect();
        let slot = v[0] as usize;
        let u = &mut w.units[slot];
        (u.type_id, u.owner, u.id) = (v[1] as u8, v[2] as u8, 100 + slot as u32);
        (u.x, u.y) = (v[3] as u16, v[4] as u16);
        u.orders = v[5] as u8;
        u.goto = Some((v[7] as u16, v[8] as u16));
        for (c, &a) in attitudes.iter().enumerate() {
            w.ai_state.attitudes[me][c] = a as u8;
        }
        w
    }

    /// The 2,000 native contexts of `tools/ai_diplomat_check.py`, replayed.
    #[test]
    fn native_diplomat_target_vectors() {
        let base = crate::boot(&crate::tests_support::synthetic_save(), 1);
        let mut seen = BTreeMap::<String, usize>::new();
        let mut gotos = 0;
        let mut disbands = 0;
        for line in include_str!("../../../docs/evidence/ai-diplomat-vectors.txt")
            .lines()
            .filter(|l| !l.starts_with('#') && !l.is_empty())
        {
            let (case, outcome) = line.split_once(" -> ").unwrap();
            let f: Vec<&str> = case.split_whitespace().collect();
            assert_eq!(f.len(), 12, "{}", &line[..60]);
            let globals: Vec<&str> = f[0].split(',').collect();
            let rank: Vec<u8> = joined(f[1]).iter().map(|&v| v as u8).collect();
            let governments: Vec<u8> = joined(f[2]).iter().map(|&v| v as u8).collect();
            let byte_68b8: Vec<u8> = joined(f[3]).iter().map(|&v| v as u8).collect();
            let attitudes = joined(f[4]);
            let strategic_parts: Vec<&str> = f[5].split(',').collect();
            let wants: i64 = strategic_parts[0].parse().unwrap();
            let fears = joined(strategic_parts[1]);
            let landmass_count: i64 = strategic_parts[2].parse().unwrap();
            let unit: Vec<i64> = f[6].split(',').map(num).collect();
            let treaties = parse_treaties(f[10]);
            let me = unit[2] as usize;
            let mut w = build(
                &base,
                f[11],
                f[9],
                f[6],
                f[8].parse().unwrap(),
                globals[2].parse().unwrap(),
                &attitudes,
                me,
            );
            for (&(a, b), &word) in &treaties {
                w.diplomacy[a][b] = word;
            }
            let slot = unit[0] as usize;
            let inp = DiplomatInputs {
                advisor: globals[1].parse().unwrap(),
                rank: rank.clone().try_into().unwrap(),
                governments: governments.clone().try_into().unwrap(),
                byte_68b8: byte_68b8.clone().try_into().unwrap(),
                wants: wants as i16,
                fears: fears
                    .iter()
                    .map(|&v| v as i16)
                    .collect::<Vec<_>>()
                    .try_into()
                    .unwrap(),
                landmass_count: landmass_count as u8,
                city_count: globals[0].parse().unwrap(),
                record_b12: unit[10] as u16,
            };
            let before_orders = w.units[slot].orders;
            let before_goto = w.units[slot].goto;
            let got = w.diplomat_city_choice(slot, &inp);
            let want: Vec<&str> = outcome.split_whitespace().collect();
            assert_eq!(got.stop, want[0], "stop\n{}", &line[..160]);
            let want_frame: BTreeMap<u32, u32> = if want[1] == "-" {
                BTreeMap::new()
            } else {
                want[1]
                    .split('+')
                    .map(|p| {
                        let (o, v) = p.split_once('=').unwrap();
                        (
                            u32::from_str_radix(o, 16).unwrap(),
                            u32::from_str_radix(v, 16).unwrap(),
                        )
                    })
                    .collect()
            };
            assert_eq!(got.frame, want_frame, "frame\n{}", &line[..160]);
            let after: Vec<i64> = want[2].split(',').map(num).collect();
            let disband = want[3] == "1";
            assert_eq!(got.disband, disband, "disband\n{}", &line[..160]);
            if let Some((gx, gy)) = got.goto {
                gotos += 1;
                assert_eq!(w.units[slot].orders, 0xC, "orders\n{}", &line[..160]);
                assert_eq!(
                    w.units[slot].goto,
                    Some((gx as u16, gy as u16)),
                    "goto\n{}",
                    &line[..160]
                );
                assert_eq!(
                    (after[2], after[3]),
                    (i64::from(gx), i64::from(gy)),
                    "record goto\n{}",
                    &line[..160]
                );
            } else {
                assert_eq!(
                    (w.units[slot].orders, w.units[slot].goto),
                    (before_orders, before_goto),
                    "the unit is untouched\n{}",
                    &line[..160]
                );
            }
            // The engine does not model the record byte +0xe (0x53) the
            // routine writes with the go-to orders.
            let _ = after;
            if disband {
                disbands += 1;
            }
            *seen.entry(got.stop.to_string()).or_default() += 1;
        }
        assert_eq!(gotos, 1313, "{gotos}");
        assert_eq!(disbands, 287, "{disbands}");
        eprintln!("{seen:?}");
    }
}
