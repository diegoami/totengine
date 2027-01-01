//! The war cascade `0x44ab7d(victim, aggressor)` (#566): when `aggressor` declares war on
//! `victim` (the treaty-break consequences `0x44af04` call it as `44ab7d:whom:who` for a human
//! `who`), every ally of the victim that has met the aggressor joins the war.
//!
//! Executed natively on 2,000 contexts (`tools/war_cascade_check.py`, evidence §War cascade), the
//! whole routine with the attitude changer `0x447160` and the treaty setter `0x4545d2` unchanged
//! and the message boxes and network notices recorded. The routine:
//!
//! 1. Ends at once unless the victim's word of the aggressor has the contact bit (`1`).
//! 2. For each civ `i` in 1..=7 other than the two: the victim's word of `i` has the alliance bit
//!    (`8`), `i`'s word of the aggressor has neither the alliance bit nor the war bit (`0x2008`)
//!    and has contact (`1`).
//! 3. Only when the aggressor or the victim is a human's: a message (the aggressor human and the
//!    victim not: `ACTIVATEALLY` at the aggressor's screen, else a network notice `0x38` from
//!    network mode 3; the aggressor not and the victim human: `ALLYHELPS` at the victim's screen,
//!    else the notice `0x39`), `0x4545d2(i, aggressor, 0x2401)` (war, with the bits `0x400` and
//!    `1`) and the bits `0x80800` on `i`'s word of the aggressor. A human aggressor also raises
//!    `i`'s attitude of the aggressor by 100 (`0x447160`, before the war), puts `0x80800` on the
//!    victim's word of the aggressor and stamps the turn `0x5f7380[aggressor][i]`.
//!
//! Two computer civs' war never reaches the allies (a native quirk). The stamp table is not world
//! state, so the stamps are reported as `stamp:aggressor:i:turn`, as in [`crate::treaty_break`].

use crate::WorldState;
use tot_kit::Rules;

/// What the messages read besides the world: the civ whose machine runs the game (`0x67a6e0`) and
/// the network mode (`0x607652`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CascadeContext {
    pub active: u8,
    pub net_mode: u8,
}

impl Default for CascadeContext {
    /// No screen and no network game: no message is shown or sent.
    fn default() -> Self {
        Self {
            active: u8::MAX,
            net_mode: 0,
        }
    }
}

const CONTACT: u32 = 1;
const ALLIANCE: u32 = 8;
/// The war bit and the alliance bit: an ally already at war with the aggressor does not join.
const AT_WAR_OR_ALLIED: u32 = 0x2008;
/// `0x4545d2(i, aggressor, 0x2401)`: war, with the bits `0x400` and the contact bit.
const JOIN_WAR: u32 = 0x2401;
/// The bits a human's war puts on the words (`0x80800`).
const WAR_MARK: u32 = 0x80800;

impl WorldState {
    /// `0x44ab7d(victim, aggressor)`. The steps are the calls and writes the world does not hold, in
    /// order: `box:ACTIVATEALLY`, `box:ALLYHELPS`, `net:0x38`, `net:0x39` and
    /// `stamp:aggressor:i:turn`.
    pub fn war_cascade(&mut self, victim: u8, aggressor: u8, ctx: &CascadeContext) -> Vec<String> {
        let mut steps = Vec::new();
        let (v, g) = (usize::from(victim & 7), usize::from(aggressor & 7));
        if self.diplomacy[v][g] & CONTACT == 0 {
            return steps;
        }
        let (aggressor_human, victim_human) = (self.is_human(aggressor), self.is_human(victim));
        for i in 1..8usize {
            if i == v || i == g {
                continue;
            }
            if self.diplomacy[v][i] & ALLIANCE == 0
                || self.diplomacy[i][g] & AT_WAR_OR_ALLIED != 0
                || self.diplomacy[i][g] & CONTACT == 0
            {
                continue;
            }
            let ally = i as u8;
            if aggressor_human {
                if !victim_human {
                    if ctx.active == aggressor {
                        steps.push("box:ACTIVATEALLY".to_string());
                    } else if ctx.net_mode >= 3 {
                        steps.push("net:0x38".to_string());
                    }
                }
            } else if victim_human {
                if ctx.active == victim {
                    steps.push("box:ALLYHELPS".to_string());
                } else if ctx.net_mode >= 3 {
                    steps.push("net:0x39".to_string());
                }
            } else {
                continue;
            }
            if aggressor_human {
                self.attitude_change(i, g, 100);
            }
            self.treaty_set(ally, aggressor, JOIN_WAR);
            self.diplomacy[i][g] |= WAR_MARK;
            if aggressor_human {
                self.diplomacy[v][g] |= WAR_MARK;
                steps.push(format!("stamp:{g}:{i}:{}", self.turn));
            }
        }
        steps
    }

    /// The unit expulsion `0x454917(civ, other)`: every live unit of `civ` for which the nearest city
    /// of `civ` or `other` (a tie goes to the higher slot, `0x435dd0`) is `other`'s goes to a city of
    /// its own. A unit on land is skipped when `other` holds no city on its landmass
    /// (`city_landmasses`) or its type's role is 7; it goes to the nearest city of `civ` (a tie
    /// goes to the higher slot). A unit on the ocean goes to the nearest city of `civ` (the lower
    /// slot on a tie) that touches the body of water it floats on (`0x4358f8`). The unit is detached,
    /// placed there with its orders cleared. The steps are `detach:unit` and `place:unit:x:y`.
    /// (The original also moves the selection cursor when the unit is the selected one: not
    /// modelled.)
    pub fn expel_units(&mut self, rules: &Rules, civ: u8, other: u8) -> Vec<String> {
        let mut steps = Vec::new();
        for u in 0..self.units.len() {
            let unit = &self.units[u];
            if unit.id == 0 || unit.owner != civ {
                continue;
            }
            let at = (unit.x, unit.y);
            let type_id = usize::from(unit.type_id);
            let Some(near) = self.nearest_city_of(at, &[civ, other]) else {
                continue;
            };
            if self.cities[near].owner as u8 != other {
                continue;
            }
            let Some(tile) = self.map.stored_index(at.0, at.1) else {
                continue;
            };
            let landmass = self.map.landmass[tile];
            let ocean = self.map.terrain[tile] & 0x0f == crate::movement::OCEAN_TERRAIN;
            if !ocean
                && (self.ai_state.city_landmasses[usize::from(other & 7)][usize::from(landmass)]
                    == 0
                    || rules.unit_role(type_id) == Some(7))
            {
                continue;
            }
            let home = if ocean {
                self.nearest_port_of(at, civ, landmass)
            } else {
                self.nearest_city_of(at, &[civ])
            };
            let Some(home) = home else {
                continue;
            };
            if self.cities[home].owner as u8 != civ {
                continue;
            }
            let to = (self.cities[home].x, self.cities[home].y);
            steps.push(format!("detach:{u}"));
            self.place_at_head(&[u], to);
            steps.push(format!("place:{u}:{}:{}", to.0, to.1));
            self.units[u].orders = crate::unit_orders::NONE;
        }
        steps
    }

    /// `0x435dd0` with a civ filter: the nearest city on the surface map owned by one of `civs`;
    /// a tie goes to the higher slot.
    pub(crate) fn nearest_city_of(&self, at: (u16, u16), civs: &[u8]) -> Option<usize> {
        self.cities
            .iter()
            .enumerate()
            .filter(|(_, c)| c.city_id != 0 && c.map_id == 0 && civs.contains(&(c.owner as u8)))
            .filter(|(_, c)| crate::several_maps::same_map(c.y, at.1))
            .map(|(i, c)| (self.city_distance(at, c), std::cmp::Reverse(i), i))
            .min()
            .map(|(_, _, i)| i)
    }

    /// The loop of `0x454917` for a unit on the ocean: the nearest city of `civ` touching the body of
    /// water `body`; a tie goes to the lower slot (the distance must fall below the best).
    fn nearest_port_of(&self, at: (u16, u16), civ: u8, body: u8) -> Option<usize> {
        let mut best: Option<(i32, usize)> = None;
        for (i, c) in self.cities.iter().enumerate() {
            if c.city_id == 0
                || c.map_id != 0
                || !crate::several_maps::same_map(c.y, at.1)
                || c.owner as u8 != civ
                || !self.touches_water(i, body)
            {
                continue;
            }
            let d = self.city_distance(at, c);
            if best.is_none_or(|(b, _)| d < b) {
                best = Some((d, i));
            }
        }
        best.map(|(_, i)| i)
    }

    fn city_distance(&self, at: (u16, u16), c: &crate::City) -> i32 {
        crate::placement::diamond_distance(
            2 * self.map.stored_w as i32,
            self.game_flags & 0x8000 != 0,
            i32::from(at.0),
            i32::from(at.1),
            i32::from(c.x),
            i32::from(c.y),
        )
    }

    /// The alliance cascade `0x454cc7(who, whom)`: the alliance bit leaves both words
    /// ([`WorldState::treaty_clear`], `0x454500`), then each civ's units standing by the other's
    /// cities are expelled ([`WorldState::expel_units`]), `who`'s first. The original's messages
    /// are not shown.
    pub fn alliance_cascade(&mut self, rules: &Rules, who: u8, whom: u8) -> Vec<String> {
        self.treaty_clear(who, whom, ALLIANCE);
        let mut steps = self.expel_units(rules, who, whom);
        steps.extend(self.expel_units(rules, whom, who));
        steps
    }

    /// The treaty-break consequences `0x44af04` followed by the war cascade `0x44ab7d` they call for
    /// a human aggressor (the step `44ab7d:whom:who`). The engine passes no screen
    /// ([`CascadeContext::default`]), so the cascade's messages are not shown. The steps are those
    /// of both routines.
    pub fn treaty_break_with_cascade(
        &mut self,
        rules: &Rules,
        who: u8,
        whom: u8,
        third: i32,
    ) -> Vec<String> {
        let mut steps = self.treaty_break(rules, who, whom, third);
        let pairs = |steps: &[String], key: &str| -> Vec<(u8, u8)> {
            steps
                .iter()
                .filter_map(|s| s.strip_prefix(key))
                .filter_map(|s| s.split_once(':'))
                .filter_map(|(a, b)| Some((a.parse().ok()?, b.parse().ok()?)))
                .collect()
        };
        // The alliance case ends the routine before any war (`454cc7`); a war calls `44ab7d`.
        for (a, b) in pairs(&steps.clone(), "454cc7:") {
            steps.extend(self.alliance_cascade(rules, a, b));
        }
        for (victim, aggressor) in pairs(&steps.clone(), "44ab7d:") {
            steps.extend(self.war_cascade(victim, aggressor, &CascadeContext::default()));
        }
        self.note_broken_treaties(&steps);
        steps
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const VECTORS: &str = include_str!("../../../docs/evidence/war-cascade-vectors.txt");

    fn hex(t: &str) -> u32 {
        u32::from_str_radix(t, 16).unwrap()
    }

    fn list(t: &str) -> Vec<u32> {
        t.split(',').map(hex).collect()
    }

    /// The `a.b=value` cells of a changed-cells column.
    fn cells(t: &str, radix: u32) -> Vec<((usize, usize), u32)> {
        if t == "-" {
            return Vec::new();
        }
        t.split(',')
            .map(|c| {
                let (k, v) = c.split_once('=').unwrap();
                let (a, b) = k.split_once('.').unwrap();
                (
                    (a.parse().unwrap(), b.parse().unwrap()),
                    u32::from_str_radix(v, radix).unwrap(),
                )
            })
            .collect()
    }

    /// The wiring: a human breaking the peace with civ 2 drags civ 3, 2's ally that has met the
    /// aggressor, into the war; a computer's war does not.
    #[test]
    fn a_humans_war_brings_the_victims_allies_in() {
        let rules = tot_kit::Rules::default();
        let mut base = crate::boot(&crate::tests_support::synthetic_save(), 1);
        base.diplomacy = [[0; 8]; 8];
        base.diplomacy[1][2] = 0x5; // peace with contact
        base.diplomacy[2][1] = 0x5;
        base.diplomacy[2][3] = 0x8; // 2 is allied with 3
        base.diplomacy[3][2] = 0x8;
        base.diplomacy[3][1] = 0x1; // 3 has met 1
        base.diplomacy[1][3] = 0x1;
        let mut human = base.clone();
        human.human_mask = 1 << 1;
        let steps = human.treaty_break_with_cascade(&rules, 1, 2, -1);
        assert!(steps.contains(&"44ab7d:2:1".to_string()), "{steps:?}");
        assert!(
            steps.contains(
                &"stamp:1:3:0"
                    .to_string()
                    .replace(":0", &format!(":{}", human.turn))
            ),
            "{steps:?}"
        );
        assert_ne!(human.diplomacy[3][1] & 0x2000, 0, "3 joins the war");
        assert_eq!(human.diplomacy[3][1] & 0x80800, 0x80800);
        let mut computer = base.clone();
        computer.human_mask = 0;
        computer.treaty_break_with_cascade(&rules, 1, 2, -1);
        assert_eq!(computer.diplomacy[3][1] & 0x2000, 0, "no human, no cascade");
    }

    const EXPEL_VECTORS: &str = include_str!("../../../docs/evidence/alliance-cascade-vectors.txt");

    fn expel_world(base: &crate::WorldState, f: &[&str]) -> (crate::WorldState, Rules) {
        let (a, b): (u8, u8) = (f[0].parse().unwrap(), f[1].parse().unwrap());
        let n = 200;
        let center = (10i32, 10i32);
        let mut terrain: Vec<u8> = (0..n).map(|_| crate::movement::OCEAN_TERRAIN).collect();
        // Water north of row 10 is body 2, south of it body 5; land west of column 10 is mass 1,
        // east of it mass 3 (`tools/alliance_cascade_check.py`).
        let mut landmass: Vec<u8> = (0..n).map(|i| if i / 10 < 10 { 2 } else { 5 }).collect();
        let window = (center.1 - 4..=center.1 + 4)
            .flat_map(|y| (center.0 - 4..=center.0 + 4).map(move |x| (x, y)))
            .filter(|(x, y)| (x + y) % 2 == 0);
        for (((x, y), c), m) in window.zip(f[2].chars()).zip(f[3].chars()) {
            let i = (y * 10 + x / 2) as usize;
            terrain[i] = if c == 'o' { 10 } else { c as u8 - b'0' };
            landmass[i] = m as u8 - b'0';
        }
        let mut w = base.clone();
        w.map = crate::MapState {
            stored_w: 10,
            stored_h: 20,
            terrain,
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
            improvements: vec![0; n],
            visible: vec![0; n],
            known_improvements: std::array::from_fn(|_| vec![0; n]),
            owner: vec![15; n],
            resource_seed: 0,
            huts_enabled: false,
            other_seeds: Vec::new(),
        };
        w.game_flags = 0x10;
        let template = w.cities[0].clone();
        w.cities.clear();
        for (i, c) in f[4].split('+').enumerate() {
            let v: Vec<u16> = c.split(',').map(|v| v.parse().unwrap()).collect();
            let mut city = template.clone();
            (city.x, city.y, city.owner, city.map_id, city.city_id) =
                (v[0], v[1], v[2], 0, 901 + i as u32);
            w.cities.push(city);
        }
        let mut unit = w.units[0].clone();
        unit.id = 0;
        w.units = vec![unit; 16].into();
        for r in f[5].split('+') {
            let v: Vec<i64> = r.split(',').map(|v| v.parse().unwrap()).collect();
            let u = &mut w.units[v[0] as usize];
            (u.type_id, u.owner, u.id) = (v[1] as u8, v[2] as u8, 100 + v[0] as u32);
            (u.x, u.y, u.orders) = (v[3] as u16, v[4] as u16, v[5] as u8);
            u.goto = None;
            u.carrier = None;
        }
        let roles: Vec<usize> = f[6].split(',').map(|v| v.parse().unwrap()).collect();
        let mut text = String::from("@UNITS\n");
        for id in 0..50usize {
            let role = if roles.contains(&id) { 7 } else { 0 };
            text += &format!("Unit{id},nil,0,1,0,1,1,1,1,1,0,{role},nil,000000000000000\n");
        }
        let rules = tot_kit::parse_rules(&text);
        w.ai_state.city_landmasses = [[0; 256]; 8];
        for (mass, count) in [1usize, 2, 3, 5].into_iter().zip(f[7].split(',')) {
            w.ai_state.city_landmasses[usize::from(b)][mass] = count.parse().unwrap();
        }
        let words: Vec<u32> = f[9].split(',').map(hex).collect();
        w.diplomacy = [[0; 8]; 8];
        w.diplomacy[usize::from(a)][usize::from(b)] = words[0];
        w.diplomacy[usize::from(b)][usize::from(a)] = words[1];
        (w, rules)
    }

    /// `tools/alliance_cascade_check.py`: the whole routine `0x454cc7` on 2,000 random worlds: the
    /// alliance bit cleared, and the units each civ keeps next to the other's cities moved, the
    /// calls recorded and the units' end positions compared.
    #[test]
    fn native_alliance_cascade_vectors() {
        let base = crate::boot(&crate::tests_support::synthetic_save(), 1);
        let (mut cases, mut moved, mut both, mut ships, mut land_kept) = (0, 0, 0, 0, 0);
        for line in EXPEL_VECTORS.lines().filter(|l| !l.starts_with('#')) {
            let (input, output) = line.split_once(" -> ").unwrap();
            let f: Vec<&str> = input.split(' ').collect();
            let (mut w, rules) = expel_world(&base, &f);
            let (a, b): (u8, u8) = (f[0].parse().unwrap(), f[1].parse().unwrap());
            let before = w.units.clone();
            let steps = w.alliance_cascade(&rules, a, b);
            let o: Vec<&str> = output.split(' ').collect();
            let calls: Vec<String> = steps
                .iter()
                .flat_map(|s| match s.strip_prefix("place:") {
                    Some(p) => vec![format!("place:{p}:0:1")],
                    None => vec![s.clone()],
                })
                .collect();
            let native: Vec<String> = if o[0] == "-" {
                Vec::new()
            } else {
                o[0].split('+').map(str::to_string).collect()
            };
            assert_eq!(calls, native, "{line}");
            let words: Vec<u32> = o[2].split(',').map(hex).collect();
            assert_eq!(
                (
                    w.diplomacy[usize::from(a)][usize::from(b)],
                    w.diplomacy[usize::from(b)][usize::from(a)]
                ),
                (words[0], words[1]),
                "{line}"
            );
            let states: Vec<&str> = o[3].split('+').collect();
            for (r, st) in f[5].split('+').zip(states) {
                let slot: usize = r.split(',').next().unwrap().parse().unwrap();
                let v: Vec<i64> = st.split(',').map(|v| v.parse().unwrap()).collect();
                let u = &w.units[slot];
                assert_eq!(
                    (i64::from(u.x), i64::from(u.y), i64::from(u.orders)),
                    (v[1], v[2], v[3]),
                    "slot {slot}: {line}"
                );
                if before[slot].orders != u.orders || (before[slot].x, before[slot].y) != (u.x, u.y)
                {
                    moved += 1;
                    let t = w.map.stored_index(before[slot].x, before[slot].y).unwrap();
                    ships += usize::from(w.map.terrain[t] & 0x0f == crate::movement::OCEAN_TERRAIN);
                } else {
                    land_kept += 1;
                }
            }
            both += usize::from(steps.iter().filter(|s| s.starts_with("place:")).count() > 1);
            cases += 1;
        }
        assert!(cases >= 2000, "{cases}");
        assert!(
            moved > 900 && both > 250 && ships > 200 && land_kept > 2000,
            "{moved} {both} {ships} {land_kept}"
        );
    }

    /// The wiring: a human breaking an alliance has it cleared from both words; a computer's
    /// break is left alone (the original calls the cascade for every `0x44af04`, the engine only
    /// reaches it for a human).
    #[test]
    fn a_humans_broken_alliance_is_cleared() {
        let rules = tot_kit::Rules::default();
        let mut base = crate::boot(&crate::tests_support::synthetic_save(), 1);
        base.diplomacy = [[0; 8]; 8];
        base.diplomacy[1][2] = 0x9;
        base.diplomacy[2][1] = 0x9;
        let mut human = base.clone();
        human.human_mask = 1 << 1;
        let steps = human.treaty_break_with_cascade(&rules, 1, 2, -1);
        assert!(steps.contains(&"454cc7:1:2".to_string()), "{steps:?}");
        assert_eq!(human.diplomacy[1][2] & 8, 0);
        assert_eq!(human.diplomacy[2][1] & 8, 0);
    }

    /// `tools/war_cascade_check.py`: the whole routine on 2,000 random worlds, with every changed
    /// treaty word, attitude, stamp and recorded message compared.
    #[test]
    fn native_war_cascade_vectors() {
        let base = crate::boot(&crate::tests_support::synthetic_save(), 1);
        let (mut cases, mut joined, mut boxes, mut notices, mut human_war) = (0, 0, 0, 0, 0);
        for line in VECTORS.lines().filter(|l| !l.starts_with('#')) {
            let (input, output) = line.split_once(" -> ").unwrap();
            let f: Vec<&str> = input.split(' ').collect();
            let (v, g): (u8, u8) = (f[0].parse().unwrap(), f[1].parse().unwrap());
            let (row, column) = (list(f[2]), list(f[3]));
            let attitudes: Vec<u8> = f[4].split(',').map(|a| a.parse().unwrap()).collect();
            let mut w = base.clone();
            w.diplomacy = [[0; 8]; 8];
            w.ai_state.attitudes = Default::default();
            for i in 0..8usize {
                w.diplomacy[usize::from(v)][i] = row[i];
                w.diplomacy[i][usize::from(g)] = column[i];
                w.ai_state.attitudes[i][usize::from(g)] = attitudes[i];
            }
            w.human_mask = hex(f[5]) as u8;
            let ctx = CascadeContext {
                active: f[6].parse().unwrap(),
                net_mode: f[7].parse().unwrap(),
            };
            w.turn = f[9].parse().unwrap();
            let mut expect_words = w.diplomacy;
            let mut expect_attitudes = w.ai_state.attitudes;
            let o: Vec<&str> = output.split(' ').collect();
            for ((a, b), x) in cells(o[0], 16) {
                expect_words[a][b] = x;
            }
            for ((a, b), x) in cells(o[1], 16) {
                expect_attitudes[a][b] = x as u8;
            }
            let steps = w.war_cascade(v, g, &ctx);
            let mut stamps = Vec::new();
            let mut calls = Vec::new();
            for s in &steps {
                match s.split_once(':') {
                    Some(("stamp", rest)) => {
                        let p: Vec<usize> = rest.split(':').map(|n| n.parse().unwrap()).collect();
                        stamps.push(((p[0], p[1]), p[2] as u32));
                    }
                    _ => calls.push(s.clone()),
                }
            }
            stamps.sort_unstable();
            let mut native_stamps = cells(o[2], 16);
            native_stamps.sort_unstable();
            assert_eq!(w.diplomacy, expect_words, "{line}");
            assert_eq!(w.ai_state.attitudes, expect_attitudes, "{line}");
            assert_eq!(stamps, native_stamps, "{line}");
            let native_calls = if o[3] == "-" {
                Vec::new()
            } else {
                o[3].split('+').map(str::to_string).collect()
            };
            assert_eq!(calls, native_calls, "{line}");
            cases += 1;
            joined += usize::from(o[0] != "-");
            boxes += calls.iter().filter(|c| c.starts_with("box:")).count();
            notices += calls.iter().filter(|c| c.starts_with("net:")).count();
            human_war += usize::from(!stamps.is_empty());
        }
        assert!(cases >= 2000, "{cases}");
        assert!(
            joined > 900 && boxes > 150 && notices > 500 && human_war > 400,
            "{joined} {boxes} {notices} {human_war}"
        );
    }
}
