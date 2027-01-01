//! The original's post-victory reinforcement (#564, ninth slice), from the
//! unpatched `civ2.bak` routine `0x540f35(civ, x, y)` executed headlessly by
//! `tools/reinforce_check.py` (`docs/evidence/reinforce*`, evidence README
//! §Reinforcement).
//!
//! The battle routine `0x541425` calls it twice, at the end of an AI civ's
//! attack, with the tile the attack took or cleared. (It is not only the
//! aftermath of a nuke: that was the first guess.) It looks first for one
//! paratrooper to drop there and, with none, calls up the civ's land units
//! nearby:
//!
//! 1. **Paratroopers.** The first live unit of the civ, in slot order, whose
//!    type has the paratrooper flag, stands on a tile whose flag byte has
//!    `& 0xC2 == 2` and an owner (`0x57042e`: a city, not an airbase and not
//!    a polluted tile), has spent no movement or has the record flag `0x100`
//!    (set by the unit AI `0x506c4a` for units with orders 1 or 2; the engine
//!    does not model it, see [`WorldState::reinforcement`]), has not dropped
//!    this turn ([`crate::Unit::paradropped`]) and lies within the paradrop
//!    range of the tile, drops there with the executor `0x4a9014`
//!    ([`WorldState::paradrop`]). The routine then ends.
//! 2. **Land units.** Every live unit that belongs to the civ or to one of
//!    its allies (diplomacy word `& 8`, an owner that is not a human and not
//!    the owner of the tile), whose type is a land type with an attack
//!    strength, that has movement left, is not a role 1 unit standing on a
//!    city tile, lies at most [`RADIUS`] tiles from the tile and on its
//!    landmass, is asked of the pathfinder `0x48c9c5` with the budget twice
//!    its movement left. An answer above 0 other than 8 sends the unit there:
//!    orders `0x0c` (Go To), destination the tile, and the mission byte
//!    `0x4b` ([`MISSION`], an AI byte the engine does not keep).
//!
//! Verified: 2,000 native contexts. The pathfinder `0x48c9c5` is replaced in
//! those probes: the native vectors answer each call from the case, and
//! [`WorldState::reinforcement`] takes the answer from a closure that is handed
//! the same arguments. The live answer is [`WorldState::reinforcement_search`],
//! the port of the search itself ([`crate::pathfinder`], tenth slice; the
//! search is verified on its own native vectors). Its direction 0 never sends a
//! unit and its cost map is cached across the calls of a pass, so the order of
//! the units matters. The policy `original-units-1` calls it after a won
//! attack that emptied a city ([`crate::native_ai`]); the other policies and
//! people do not.

use crate::airdrop::FLAG_PARATROOPER;
use crate::goto::GOTO;
use crate::WorldState;
use tot_kit::Rules;

/// The reinforcement's reach from the tile, in the `0x566c40` distance.
pub const RADIUS: i32 = 6;
/// The AI mission byte `0x4b` the routine writes to record `+0x0e`.
pub const MISSION: u8 = 0x4b;
/// The pathfinder's answer that does not send the unit (besides the
/// negative and zero ones): the routine tests for 8, which the search never
/// returns (its directions are 0 to 7).
pub const NO_ORDER: i32 = 8;

/// What the engine asks of the pathfinder `0x48c9c5` for one unit.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RouteQuery {
    pub unit: usize,
    pub from: (u16, u16),
    pub to: (u16, u16),
    /// Twice the unit's movement left, in the routine's units.
    pub budget: u32,
    /// The globals `0x5d5850` and `0x5d5848`: the unit's civ and type.
    pub civ: u8,
    pub type_id: u8,
}

/// What the routine does.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Reinforcement {
    /// One paratrooper drops on the tile; nothing else happens.
    Drop { unit: usize },
    /// The units the routine sends to the tile, in slot order.
    GoTo(Vec<usize>),
}

impl WorldState {
    /// `0x57042e`: the owner of a tile whose flag byte has `& 0xC2 == 2`.
    fn refuge_owner(&self, at: (u16, u16)) -> Option<u8> {
        let i = self.map.stored_index(at.0, at.1)?;
        if self.map.improvements[i] & 0xC2 != 2 {
            return None;
        }
        self.tile_owner_nibble(at)
    }

    /// `0x570169`: the tile's owner nibble, 15 meaning none.
    fn tile_owner_nibble(&self, at: (u16, u16)) -> Option<u8> {
        let i = self.map.stored_index(at.0, at.1)?;
        let owner = self.map.owner[i] & 0x0F;
        (owner != 0x0F).then_some(owner)
    }

    /// What `0x540f35(civ, at)` does. `flagged(unit)` is the record flag
    /// `0x100` (the engine's AI never sets it, so live callers pass
    /// `|_| false`); `route` stands for the pathfinder `0x48c9c5`, asked once
    /// per candidate, in slot order.
    pub fn reinforcement(
        &self,
        rules: &Rules,
        civ: u8,
        at: (u16, u16),
        flagged: &dyn Fn(usize) -> bool,
        route: &mut dyn FnMut(&RouteQuery) -> i32,
    ) -> Reinforcement {
        let range = self.paradrop_range(rules);
        for (slot, u) in self.units.iter().enumerate() {
            if u.id == 0
                || u.owner != civ
                || rules.unit_flags(usize::from(u.type_id)).unwrap_or(0) & FLAG_PARATROOPER == 0
                || self.refuge_owner((u.x, u.y)).is_none()
                || (!self.unmoved(rules, slot) && !flagged(slot))
                || u.paradropped
                || self.air_distance((u.x, u.y), at) > range
            {
                continue;
            }
            return Reinforcement::Drop { unit: slot };
        }
        let owner_here = self.tile_owner_nibble(at);
        let landmass = self
            .map
            .stored_index(at.0, at.1)
            .map(|i| self.map.landmass[i]);
        let mut sent = Vec::new();
        for (slot, u) in self.units.iter().enumerate() {
            if u.id == 0 {
                continue;
            }
            if u.owner != civ {
                let word = self.diplomacy[usize::from(civ & 7)][usize::from(u.owner & 7)];
                if owner_here == Some(u.owner) || word & 8 == 0 || self.is_human(u.owner) {
                    continue;
                }
            }
            let t = usize::from(u.type_id);
            if rules.unit_domain(t).unwrap_or(0) != 0
                || rules.unit_attack(t).unwrap_or(0) as u8 == 0
                || u.moves_left == 0
            {
                continue;
            }
            if rules.unit_role(t) == Some(1) && self.refuge_owner((u.x, u.y)).is_some() {
                continue;
            }
            let here = self
                .map
                .stored_index(u.x, u.y)
                .map(|i| self.map.landmass[i]);
            if self.air_distance((u.x, u.y), at) > RADIUS || here != landmass {
                continue;
            }
            let answer = route(&RouteQuery {
                unit: slot,
                from: (u.x, u.y),
                to: at,
                budget: 2 * u.moves_left,
                civ: u.owner,
                type_id: u.type_id,
            });
            if answer > 0 && answer != NO_ORDER {
                sent.push(slot);
            }
        }
        Reinforcement::GoTo(sent)
    }

    /// The pathfinder's answer for one candidate: the original's search
    /// `0x48c9c5` ([`WorldState::route_search`]) with the flag globals
    /// `0x5d584c` and `0x5d5854` clear, as the routine leaves them. `cache` is
    /// the search's persistent cost map; pass the same one for every candidate
    /// of a pass, and across passes, as the original does (its answers depend
    /// on the call order through it).
    pub fn reinforcement_search(
        &self,
        rules: &Rules,
        cache: &mut crate::pathfinder::PathCache,
        q: &RouteQuery,
    ) -> i32 {
        let route = crate::pathfinder::Route {
            type_id: q.type_id,
            civ: Some(q.civ),
            from: q.from,
            to: q.to,
            budget: i32::try_from(q.budget).unwrap_or(i32::MAX),
            by_steps: false,
            roads_only: false,
        };
        self.route_search(rules, cache, &route).direction
    }

    /// Give the units the Go To order the routine writes: orders `0x0c` and
    /// the destination. (The mission byte [`MISSION`] is not kept.)
    pub fn order_reinforcements(&mut self, units: &[usize], to: (u16, u16)) {
        for &slot in units {
            if let Some(u) = self.units.get_mut(slot) {
                u.orders = GOTO;
                u.goto = Some(to);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The probe's unit types (`tools/air_units_check.py`): id, domain,
    /// moves, range, defense, hit points, firepower, hold, flags. Attack and
    /// role come from the case (land types) or are 4 and 0 / 3 (the rest).
    type ProbeType = (u8, u8, u32, u32, u32, u32, u32, u32, u32);
    const TYPES: [ProbeType; 13] = [
        (20, 0, 1, 0, 1, 1, 1, 0, 0),
        (21, 0, 1, 0, 2, 1, 1, 0, 0),
        (22, 0, 2, 0, 3, 2, 1, 0, 0),
        (23, 0, 1, 0, 4, 2, 1, 0, 0x100),
        (30, 2, 4, 0, 2, 2, 1, 3, 0),
        (31, 2, 5, 0, 9, 4, 2, 0, 0x81),
        (32, 2, 3, 0, 2, 3, 2, 0, 0x09),
        (40, 1, 10, 1, 3, 2, 2, 0, 0x11),
        (41, 1, 8, 2, 1, 2, 2, 0, 0x01),
        (42, 1, 6, 0, 3, 2, 2, 0, 0x4001),
        (43, 1, 14, 1, 4, 2, 2, 0, 0x11),
        (44, 1, 12, 1, 0, 1, 3, 0, 0x1000),
        (45, 1, 8, 4, 8, 2, 2, 0, 0),
    ];
    /// The attack of the probe's non-land types.
    const ATTACK: [(u8, u32); 9] = [
        (30, 4),
        (31, 1),
        (32, 10),
        (40, 4),
        (41, 12),
        (42, 10),
        (43, 8),
        (44, 18),
        (45, 8),
    ];

    fn rules(range: u32, land: &[(u8, u32, u32)]) -> Rules {
        let mut text = String::from("@COSMIC\n3 ; Road movement multiplier\n2 ; Trireme\n");
        for row in 2..19 {
            text += &format!("0 ; row {row}\n");
        }
        text += &format!("{range} ; Max paradrop range\n\n@UNITS\n");
        for id in 0..50u8 {
            let t = TYPES.iter().find(|t| t.0 == id).copied();
            let (_, domain, moves, rng, def, hp, fp, hold, flags) =
                t.unwrap_or((id, 0, 1, 0, 1, 1, 1, 0, 0));
            let (role, attack) = land
                .iter()
                .find(|l| l.0 == id)
                .map(|l| (l.1, l.2))
                .unwrap_or_else(|| {
                    let a = ATTACK.iter().find(|a| a.0 == id).map_or(1, |a| a.1);
                    (if [40, 43].contains(&id) { 3 } else { 0 }, a)
                });
            let flags: String = (0..15)
                .rev()
                .map(|b| if flags & (1 << b) != 0 { '1' } else { '0' })
                .collect();
            text += &format!(
                "Unit{id},nil,{domain},{moves},{rng},{attack}a,{def}d,{hp}h,{fp}f,1,{hold},{role},nil,{flags}\n"
            );
        }
        text += "\n@TERRAIN\n";
        for cost in [1, 1, 1, 2, 2, 3, 1, 2, 2, 2, 1] {
            text += &format!("T,{cost},1,0,0,0,no,0,0,0,no,0,0,0,no,no\n");
        }
        tot_kit::parse_rules(&text)
    }

    fn list(field: &str) -> Vec<&str> {
        if field == "-" {
            Vec::new()
        } else {
            field.split('+').collect()
        }
    }

    fn numbers(field: &str) -> Vec<i64> {
        field
            .split(',')
            .map(|v| match v.strip_prefix("0x") {
                Some(hex) => i64::from_str_radix(hex, 16).unwrap(),
                None => v.parse().unwrap(),
            })
            .collect()
    }

    fn index(x: u16, y: u16) -> usize {
        usize::from(y) * 10 + usize::from(x) / 2
    }

    /// One native context: the world, the civ, the tile, the rules and the
    /// record flag `0x100` of each unit slot.
    struct Probe {
        w: crate::WorldState,
        rules: Rules,
        civ: u8,
        at: (u16, u16),
        flag100: [bool; 16],
        answers: Vec<i32>,
        initial: Vec<(usize, u8)>,
    }

    fn probe(base: &crate::WorldState, f: &[&str]) -> Probe {
        let civ = f[0].parse::<u8>().unwrap();
        let t = numbers(f[1]);
        let at = (t[0] as u16, t[1] as u16);
        let p = numbers(f[2]);
        let land: Vec<(u8, u32, u32)> = list(f[3])
            .iter()
            .map(|r| {
                let v = numbers(r);
                (v[0] as u8, v[1] as u32, v[2] as u32)
            })
            .collect();
        let rules = rules(p[1] as u32, &land);
        let n = 200;
        let mut improvements = vec![0u8; n];
        let mut owner = vec![15u8; n];
        let mut landmass = vec![0u8; n];
        for s in list(f[6]) {
            let v = numbers(s);
            let i = index(v[0] as u16, v[1] as u16);
            (improvements[i], owner[i], landmass[i]) = (v[2] as u8, v[3] as u8, v[4] as u8);
        }
        let mut w = base.clone();
        w.map = crate::MapState {
            stored_w: 10,
            stored_h: 20,
            terrain: vec![0; n],
            landmass,
            landmass_values: vec![100; 2 * n],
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
        (w.human_mask, w.game_flags) = (p[0] as u8, 0x10);
        w.diplomacy = [[0; 8]; 8];
        for t in list(f[4]) {
            let (pair, word) = t.split_once(':').unwrap();
            let (a, b) = pair.split_once('>').unwrap();
            w.diplomacy[a.parse::<usize>().unwrap()][b.parse::<usize>().unwrap()] =
                u32::from_str_radix(word.trim_start_matches("0x"), 16).unwrap();
        }
        w.cities.clear();
        let mut unit = w.units[0].clone();
        unit.id = 0;
        w.units = vec![unit; 16].into();
        let mut flag100 = [false; 16];
        let mut initial = Vec::new();
        for s in list(f[5]) {
            let r = numbers(s);
            let slot = r[0] as usize;
            let u = &mut w.units[slot];
            (u.type_id, u.owner, u.id) = (r[1] as u8, r[2] as u8, 100 + slot as u32);
            (u.x, u.y, u.orders) = (r[3] as u16, r[4] as u16, r[5] as u8);
            (u.goto, u.damage, u.carrier, u.home) = (None, r[7] as u8, None, crate::NO_HOME);
            (u.moved, u.paradropped, u.veteran) = (false, r[8] & 0x10 != 0, false);
            flag100[slot] = r[8] & 0x100 != 0;
            initial.push((slot, u.orders));
            let (t, o, d) = (usize::from(u.type_id), u.owner, u.damage);
            w.units[slot].moves_left = w
                .movement_allowance(&rules, t, o, d)
                .saturating_sub(r[6] as u32);
        }
        let answers = f[7].split(',').map(|a| a.parse().unwrap()).collect();
        Probe {
            w,
            rules,
            civ,
            at,
            flag100,
            answers,
            initial,
        }
    }

    #[test]
    fn native_reinforcement_vectors() {
        let base = crate::boot(&crate::tests_support::synthetic_save(), 1);
        let mut seen = std::collections::BTreeMap::<&str, usize>::new();
        for line in include_str!("../../../docs/evidence/reinforce-vectors.txt")
            .lines()
            .filter(|l| !l.starts_with('#') && !l.is_empty())
        {
            let f: Vec<&str> = line.split_whitespace().collect();
            assert_eq!(f.len(), 12, "{line}");
            let mut p = probe(&base, &f);
            let mut calls = Vec::new();
            let answers = p.answers.clone();
            let flag100 = p.flag100;
            let civ = p.civ;
            let at = p.at;
            let got =
                p.w.reinforcement(&p.rules, civ, at, &|slot| flag100[slot], &mut |q| {
                    let answer = answers.get(calls.len()).copied().unwrap_or(0);
                    calls.push(format!(
                        "{},{},{},{},{},{},{}={answer}",
                        q.from.0, q.from.1, q.budget, q.civ, q.type_id, q.to.0, q.to.1
                    ));
                    answer
                });
            let want_calls = list(f[10]);
            assert_eq!(calls, want_calls, "{line}");
            let sent = match &got {
                Reinforcement::Drop { unit } => {
                    let t = numbers(f[9].strip_prefix("drop:").expect(line));
                    assert_eq!(
                        (*unit as i64, i64::from(at.0), i64::from(at.1)),
                        (t[0], t[1], t[2])
                    );
                    *seen.entry("drop").or_default() += 1;
                    Vec::new()
                }
                Reinforcement::GoTo(units) => {
                    assert_eq!(f[9], "none", "{line}");
                    units.clone()
                }
            };
            p.w.order_reinforcements(&sent, at);
            for s in list(f[11]) {
                let v = numbers(s);
                let slot = v[0] as usize;
                let u = &p.w.units[slot];
                let chosen = sent.contains(&slot);
                // The native mission byte is 0x4b exactly for the units sent.
                assert_eq!(v[4] == i64::from(MISSION), chosen, "{slot}: {line}");
                let want_goto = (v[2] >= 0).then(|| (v[2] as u16, v[3] as u16));
                assert_eq!(
                    (u64::from(u.orders), u.goto),
                    (v[1] as u64, want_goto),
                    "{line}"
                );
                if chosen {
                    *seen.entry("sent").or_default() += 1;
                } else {
                    let initial = p.initial.iter().find(|i| i.0 == slot).unwrap().1;
                    assert_eq!(u.orders, initial, "{line}");
                }
            }
            *seen.entry("cases").or_default() += 1;
            if want_calls.is_empty() && f[9] == "none" {
                *seen.entry("no-calls").or_default() += 1;
            }
            *seen.entry("calls").or_default() += calls.len();
        }
        let count = |k: &str| seen.get(k).copied().unwrap_or(0);
        assert_eq!(
            ["cases", "drop", "sent", "calls", "no-calls"].map(count),
            [2000, 277, 429, 892, 1080],
            "{seen:?}"
        );
    }
}
