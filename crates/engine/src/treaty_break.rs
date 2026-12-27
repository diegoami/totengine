//! The treaty-break consequences `0x44af04(who, whom, third)` (#566): what the original does when
//! `who` breaks the treaty with `whom` (the loss incident `0x4a411a`, MAKEAGGRESSION, the battle,
//! Pillage and Paradrop call it; `third` is the civ whose opinion of `who` suffers, or -1).
//!
//! Executed natively on 2,000 contexts (`tools/treaty_break_check.py`, evidence
//! `docs/evidence/treaty-break*`), with the attitude changer `0x447160` and the treaty setter
//! `0x4545d2` run unchanged, the wonder test `0x444a61` answered by the case and the cascades
//! `0x454cc7` (clears alliances, with UI) and `0x44ab7d` (allies of the victim join, with UI)
//! recorded, not run.
//!
//! - `third >= 0`: the counter byte `0x5f68f0[third][who]` rises by one.
//! - **Alliance** (word bit 8, `who` to `whom`): `who`'s reputation rises by one when the
//!   difficulty is above 0 and `who` lacks the wonder `0x14`; with no `third` it rises once more
//!   and a human `who` lowers `counter[who][whom]`. `third`'s attitude of `who` falls by 25. The
//!   cascade `0x454cc7(who, whom)` runs and a human `who` gives `whom` word bit `0x10`; the routine
//!   ends there (no war is declared).
//! - **Peace or cease-fire** (bits 6): both bits 4 and 2 bring the reputation penalty block once
//!   (a power rank of 7 with more than four cities adds one when `third < 0`; the difficulty and
//!   wonder rule; a human `who` lowers `counter[who][whom]` when `third < 0`), then the same block
//!   again; `third` loses 15 of attitude. Any other treaty: `third` loses 5.
//! - **War**: a human `who` gives `whom` bit `0x10`; `0x4545d2(who, whom, 0x2000)`; a human `who`
//!   gets bits `0x80800` on the word, the turn stamp `0x5f7380[who][whom]` and the cascade
//!   `0x44ab7d(whom, who)`.

use crate::WorldState;
use tot_kit::Rules;

/// The wonder `0x444a61(who, 0x14)` tests.
const WONDER: usize = 0x14;
const WAR: u32 = 0x2000;

impl WorldState {
    /// `0x44af04(who, whom, third)`. The counter table `0x5f68f0` and the turn stamp
    /// `0x5f7380` are not held by the world: they are reported as `count:row:col:delta` and
    /// `stamp:who:whom:turn`, together with the cascades not ported, `454cc7:who:whom` and
    /// `44ab7d:whom:who`.
    pub fn treaty_break(&mut self, rules: &Rules, who: u8, whom: u8, third: i32) -> Vec<String> {
        // `0x444a61` finds no Eiffel Tower in a scenario without a Senate; games without the whole talks do.
        let wonder = if self.talks_whole() {
            self.holds_eiffel(rules, who & 7)
        } else {
            self.has_active_wonder(rules, who & 7, WONDER)
        };
        self.treaty_break_with(who, whom, third, wonder)
    }

    pub(crate) fn treaty_break_with(
        &mut self,
        who: u8,
        whom: u8,
        third: i32,
        wonder: bool,
    ) -> Vec<String> {
        let mut steps = Vec::new();
        let (a, b) = (usize::from(who & 7), usize::from(whom & 7));
        let human = self.is_human(who);
        if third >= 0 {
            steps.push(format!("count:{third}:{a}:1"));
        }
        // The penalty block both treaties repeat: reputation (rank 7 / city count, difficulty
        // and wonder) and, for a human, the counter of the pair.
        let penalty = |w: &mut Self, steps: &mut Vec<String>, rank_rule: bool| {
            let rep = &mut w.ai_state.reputation[a];
            if rank_rule && w.ai_state.power_ranks[a] == 7 && w.city_counts[a] > 4 && third < 0 {
                *rep = rep.wrapping_add(1);
            }
            if w.difficulty != 0 && !wonder {
                *rep = rep.wrapping_add(1);
            }
            if third < 0 && human {
                steps.push(format!("count:{a}:{b}:-1"));
            }
        };
        let word = self.diplomacy[a][b];
        if word & 8 != 0 {
            if self.difficulty != 0 && !wonder {
                self.ai_state.reputation[a] = self.ai_state.reputation[a].wrapping_add(1);
            }
            if third < 0 {
                self.ai_state.reputation[a] = self.ai_state.reputation[a].wrapping_add(1);
                if human {
                    steps.push(format!("count:{a}:{b}:-1"));
                }
            }
            if third >= 0 {
                self.attitude_change(third as usize & 7, a, -25);
            }
            steps.push(format!("454cc7:{who}:{whom}"));
            if human {
                self.diplomacy[b][a] |= 0x10;
            }
            return steps;
        }
        if word & 6 != 0 {
            if word & 4 != 0 && word & 2 != 0 {
                penalty(self, &mut steps, true);
            }
            penalty(self, &mut steps, true);
            if third >= 0 {
                self.attitude_change(third as usize & 7, a, -15);
            }
        } else if third >= 0 {
            self.attitude_change(third as usize & 7, a, -5);
        }
        if human {
            self.diplomacy[b][a] |= 0x10;
        }
        self.treaty_set(who, whom, WAR);
        if human {
            self.diplomacy[a][b] |= 0x80800;
            steps.push(format!("stamp:{a}:{b}:{}", self.turn));
            steps.push(format!("44ab7d:{whom}:{who}"));
        }
        steps
    }
}

#[cfg(test)]
mod tests {

    const VECTORS: &str = include_str!("../../../docs/evidence/treaty-break-vectors.txt");

    fn hex(t: &str) -> u32 {
        u32::from_str_radix(t, 16).unwrap()
    }

    fn pair(t: &str) -> (i32, i32) {
        let (a, b) = t.split_once(',').unwrap();
        (a.parse().unwrap(), b.parse().unwrap())
    }

    #[test]
    fn native_treaty_break_vectors() {
        let base = crate::boot(&crate::tests_support::synthetic_save(), 1);
        let (mut cases, mut seen) = (0, std::collections::BTreeSet::new());
        for line in VECTORS.lines().filter(|l| !l.starts_with('#')) {
            let (input, output) = line.split_once(" -> ").unwrap();
            let f: Vec<&str> = input.split(' ').collect();
            let (who, whom): (u8, u8) = (f[0].parse().unwrap(), f[1].parse().unwrap());
            let third: i32 = f[2].parse().unwrap();
            let (a, b) = (usize::from(who), usize::from(whom));
            let mut w = base.clone();
            w.diplomacy[a][b] = hex(f[3]);
            w.diplomacy[b][a] = hex(f[4]);
            w.human_mask = hex(f[5]) as u8;
            w.difficulty = f[6].parse().unwrap();
            let wonder = f[7] == "1";
            w.ai_state.power_ranks[a] = f[8].parse().unwrap();
            w.city_counts[a] = f[9].parse().unwrap();
            w.turn = f[10].parse().unwrap();
            w.ai_state.reputation[a] = f[11].parse().unwrap();
            if third >= 0 {
                w.ai_state.attitudes[third as usize][a] = f[12].parse().unwrap();
            }
            let counters = pair(f[13]);
            let o: Vec<&str> = output.split(' ').collect();
            let steps = w.treaty_break_with(who, whom, third, wonder);
            // Without a third civ the probe never seeds the cell it reads back.
            let (mut third_count, mut pair_count) =
                (if third >= 0 { counters.0 } else { 0 }, counters.1);
            let mut shown = Vec::new();
            let mut stamp = 0;
            let t = third.max(0) as usize;
            for s in &steps {
                let p: Vec<&str> = s.split(':').collect();
                match p[0] {
                    "count" => {
                        let (row, col, d): (usize, usize, i32) = (
                            p[1].parse().unwrap(),
                            p[2].parse().unwrap(),
                            p[3].parse().unwrap(),
                        );
                        if (row, col) == (t, a) {
                            third_count = (third_count + d).rem_euclid(256);
                        }
                        if (row, col) == (a, b) {
                            pair_count = (pair_count + d).rem_euclid(256);
                        }
                    }
                    "stamp" => stamp = p[3].parse().unwrap(),
                    _ => shown.push(s.clone()),
                }
                seen.insert(p[0].to_string());
            }
            let calls = if shown.is_empty() {
                "-".to_string()
            } else {
                shown.join("+")
            };
            assert_eq!(hex(o[0]), w.diplomacy[a][b], "{line}");
            assert_eq!(hex(o[1]), w.diplomacy[b][a], "{line}");
            assert_eq!(
                o[2].parse::<u8>().unwrap(),
                w.ai_state.attitudes[t][a],
                "{line}"
            );
            assert_eq!(pair(o[3]), (third_count, pair_count), "{line}");
            assert_eq!(
                o[4].parse::<u8>().unwrap(),
                w.ai_state.reputation[a],
                "{line}"
            );
            assert_eq!(o[5].parse::<i32>().unwrap(), stamp, "{line}");
            assert_eq!(o[6], calls, "{line}");
            cases += 1;
        }
        assert!(cases >= 2000, "{cases}");
        for key in ["count", "stamp", "454cc7", "44ab7d"] {
            assert!(seen.contains(key), "{key} not in {seen:?}");
        }
    }
}
