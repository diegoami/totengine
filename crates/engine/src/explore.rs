//! The original AI's ship coast-following direction `0x5057b1` and its hostility test `0x45485b`
//! (#560, #561, #114), from the unpatched `civ2.bak` routines executed by `tools/explore_dir_check.py`
//! (`docs/evidence/explore-dir*`, evidence README §Coast direction).
//!
//! `0x5057b1(unit)` tries the nine tiles of the table `0x5d1600`/`0x5d1610` around the unit (its eight
//! neighbours, then its own tile as direction 8). A candidate must be on the map, **ocean** and, but for the
//! own tile, free of units. Its score counts the eight tiles around it that are on the map, land, not "-2" in
//! the landing table, free of units, and not claimed (`0x5703be` below 8) by a human civ whose treaty word with
//! the unit's civ has bit 2 or 4; each is worth 1, and a city of another civ the unit's civ is hostile to
//! (`0x45485b`) is worth 13 when the candidate is the own tile. The best score wins, a later direction beating an
//! equal one, and the answer is the direction or -1 when no tile qualifies.
//!
//! The landing table is that of the rules ([`crate::site::SiteMap::of_the_ai`]).

use crate::site::SiteMap;
use crate::WorldState;
use tot_kit::Rules;

/// The nine offsets of `0x5d1600`/`0x5d1610` (the ninth is the own tile).
const OFFSETS: [(i32, i32); 9] = [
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

impl WorldState {
    /// `0x45485b(who, whom)`: whether `who` treats `whom` as hostile: at war (word bit `0x2000`)
    /// always, allied (bit 8) never, in contact without peace (`word & 5 == 1`) when its attitude is
    /// 50 or more.
    pub fn ai_hostile(&self, who: usize, whom: usize) -> bool {
        let word = self.diplomacy[who & 7][whom & 7];
        if word & 0x2000 != 0 {
            true
        } else if word & 8 != 0 {
            false
        } else if word & 5 == 1 {
            self.ai_state.attitudes[who & 7][whom & 7] >= 0x32
        } else {
            false
        }
    }

    /// `0x5057b1(unit)`: see the module documentation.
    pub fn coast_direction(&self, rules: &Rules, unit: usize) -> i32 {
        let u = &self.units[unit];
        let civ = usize::from(u.owner & 0x0F) & 7;
        let (x, y) = (i32::from(u.x), i32::from(u.y));
        let sites = SiteMap::of_the_ai(self, rules);
        let (mut best, mut answer) = (-1, -1);
        for (d, &(dx, dy)) in OFFSETS.iter().enumerate() {
            let (tx, ty) = (self.wrap_x(x + dx), y + dy);
            if !sites.inside(tx, ty) || !sites.is_ocean(tx, ty, 0) {
                continue;
            }
            if d != 8 && sites.unit_owner(tx, ty, 0) >= 0 {
                continue;
            }
            let mut score = 0;
            for &(ex, ey) in &OFFSETS[..8] {
                let (nx, ny) = (self.wrap_x(tx + ex), ty + ey);
                if !sites.inside(nx, ny)
                    || sites.is_ocean(nx, ny, 0)
                    || sites.site_c(nx, ny, 0)
                    || sites.unit_owner(nx, ny, 0) >= 0
                {
                    continue;
                }
                let q = sites.quality(nx, ny);
                if q < 8
                    && self.human_mask & (1 << q) != 0
                    && self.diplomacy[civ][q as usize] & 6 != 0
                {
                    continue;
                }
                let owner = sites.city_owner(nx, ny, 0);
                if owner >= 0
                    && owner as usize != civ
                    && self.ai_hostile(civ, owner as usize)
                    && d == 8
                {
                    score += 12;
                }
                score += 1;
            }
            if best <= score {
                best = score;
                answer = d as i32;
            }
        }
        answer
    }
}

#[cfg(test)]
mod tests {
    use crate::pathfinder::tests::{list, numbers};
    use crate::unit_ai::tests::build_world;

    fn hex(s: &str) -> u64 {
        u64::from_str_radix(s, 16).unwrap()
    }

    #[test]
    fn native_explore_dir_vectors() {
        let lines = include_str!("../../../docs/evidence/explore-dir-vectors.txt").lines();
        let lines = lines.filter(|l| !l.starts_with('#') && !l.is_empty());
        assert_eq!(replay(lines.map(|l| (l.to_string(), 0))), 3000);
    }

    #[test]
    fn native_coast_with_barred_ground_vectors() {
        let lines = crate::site::barred_ground("coast");
        assert_eq!(replay(lines.map(|(line, bars, _)| (line, bars))), 1000);
    }

    fn replay(lines: impl Iterator<Item = (String, u16)>) -> usize {
        let base = crate::boot(&crate::tests_support::synthetic_save(), 1);
        let mut seen = std::collections::BTreeMap::<i32, usize>::new();
        for (line, bars) in lines {
            let rules = crate::site::barring(tot_kit::Rules::default(), bars);
            let f: Vec<&str> = line.split_whitespace().collect();
            assert_eq!(f.len(), 10, "{}", &line[..60]);
            let slot: usize = f[0].parse().unwrap();
            let mut w = build_world(
                &base,
                f[6],
                f[2],
                f[1],
                slot,
                f[7].parse().unwrap(),
                0xFF,
                f[3].parse().unwrap(),
                0,
                true,
            );
            for (i, t) in f[6].split(',').enumerate() {
                w.map.fertility[i] = u8::from_str_radix(&t[4..5], 16).unwrap();
                w.map.terrain[i] = u8::from_str_radix(&t[5..6], 16).unwrap();
            }
            for (k, v) in f[4].split(',').enumerate() {
                w.diplomacy[k / 8][k % 8] = hex(v) as u32;
            }
            for (k, v) in f[5].split(',').enumerate() {
                w.ai_state.attitudes[k / 8][k % 8] = v.parse().unwrap();
            }
            for u in list(f[1]).iter().map(|u| numbers(u)) {
                let s = &mut w.units[u[0] as usize];
                (s.id, s.type_id, s.owner) = (100 + u[0] as u32, u[1] as u8, u[2] as u8);
                (s.x, s.y) = (u[3] as u16, u[4] as u16);
            }
            let got = w.coast_direction(&rules, slot);
            assert_eq!(got, f[9].parse::<i32>().unwrap(), "{}", &line[..80]);
            *seen.entry(got).or_default() += 1;
        }
        seen.values().sum()
    }
}
