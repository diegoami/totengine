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
        let calls: Vec<(u8, u8)> = steps
            .iter()
            .filter_map(|s| s.strip_prefix("44ab7d:"))
            .filter_map(|s| s.split_once(':'))
            .filter_map(|(a, b)| Some((a.parse().ok()?, b.parse().ok()?)))
            .collect();
        for (victim, aggressor) in calls {
            steps.extend(self.war_cascade(victim, aggressor, &CascadeContext::default()));
        }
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
