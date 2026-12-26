//! Replay of `tools/civ_talks_step_check.py`: a computer civ's unit steps onto others under every treaty.
use super::*;
use crate::air::tests::{probe_world, records, rules_with_roles};
use crate::native_ai::NativeAi;
use std::collections::BTreeMap;

const DIPLOMAT: u8 = 24;

#[test]
fn native_talks_step_vectors() {
    let base = crate::boot(&crate::tests_support::synthetic_save(), 1);
    let rules = rules_with_roles(|t| if t == DIPLOMAT { 6 } else { 0 });
    let mut seen = BTreeMap::<&str, usize>::new();
    let text = include_str!("../../../../../docs/evidence/civ-talks-step-vectors.txt");
    for line in text.lines().filter(|l| !l.starts_with('#')) {
        let (step, more) = line.split_once(" | ").unwrap();
        let f: Vec<&str> = step.split(' ').collect();
        let more: Vec<&str> = more.split(' ').collect();
        let probe = probe_world(&base, &rules, &f);
        let (mut w, mover, dest) = (probe.w, probe.mover, probe.dest);
        w.ai_state.alive_mask = 0xff;
        w.diplomacy = [[0; 8]; 8];
        for t in f[f.len() - 3].split('+').filter(|t| *t != "-") {
            let (pair, word) = t.split_once(":0x").unwrap();
            let (a, b) = pair.split_once('>').unwrap();
            w.diplomacy[a.parse::<usize>().unwrap()][b.parse::<usize>().unwrap()] =
                u32::from_str_radix(word, 16).unwrap();
        }
        if more[1] != "-" {
            for (i, t) in records(more[1]).iter().enumerate() {
                let mut city = base.cities[0].clone();
                (city.city_id, city.map_id) = (77 + i as u32, 0);
                (city.x, city.y, city.owner, city.size) =
                    (t[0] as u16, t[1] as u16, t[2] as u16, t[3] as u16);
                city.buildings = [(t[4] as u8) << 1, 0, 0, 0, 0];
                let at = w.map.stored_index(city.x, city.y).unwrap();
                (w.map.terrain[at], w.map.owner[at]) = (1, t[2] as u8);
                w.map.improvements[at] |= 2;
                w.cities.push(city);
            }
        }
        let other: usize = more[0].parse().unwrap();
        w.native_ai = Some(Box::new(NativeAi::new(1)));
        // The Barracks and Port Facility of the city stepped onto, and the mover's "tried to move".
        let (buildings, tried) = f[f.len() - 1].split_once(',').unwrap();
        w.units[mover].moved = tried == "1";
        if let Some(c) = w.city_at(dest.0, dest.1) {
            for (built, id) in buildings
                .chars()
                .zip([crate::upkeep::BARRACKS, crate::upkeep::PORT_FACILITY])
            {
                w.cities[c].buildings[id >> 3] |= u8::from(built == '1') << (id & 7);
            }
        }

        let domain = rules.unit_domain(usize::from(w.units[mover].type_id));
        let popups = f[12];
        if popups.contains("FUEL") || popups.contains("FIGHTER") {
            continue;
        }
        let treaty = w.treaty_on_step(&rules, mover, dest);
        let fought = popups.contains("AGGRESSION:");
        // A ship that may not attack the city or tile is turned back before any treaty is asked.
        if domain == Some(2) && !fought && f[11] == "0" {
            continue;
        }
        assert_eq!(fought, treaty == TreatyStep::Fight, "{treaty:?} {line}");
        let after = records(f[15]);
        let state = |w: &WorldState, slot: usize| {
            let u = &w.units[slot];
            [u.x, u.y, u16::from(u.orders), u16::from(u.damage)].map(i64::from)
        };
        let native = |slot: usize| {
            let r = after.iter().find(|r| r[0] as usize == slot).unwrap();
            [r[2], r[3], r[4], r[6]]
        };
        let words = |w: &WorldState| [w.diplomacy[1][other], w.diplomacy[other][1]];
        let told: Vec<u32> = more[2]
            .split(',')
            .map(|v| u32::from_str_radix(v, 16).unwrap())
            .collect();
        let kind = match treaty {
            TreatyStep::Free => {
                assert!(!popups.contains("AGGRESSION:"), "{line}");
                "free"
            }
            TreatyStep::Fight => {
                // The probe stops at the call of MAKEAGGRESSION, which has its own replays.
                let mut expected = w.clone();
                (expected.diplomacy[1][other], expected.diplomacy[other][1]) = (told[0], told[1]);
                expected.make_aggression_with(Some(&rules), 1, other as u8);
                w.fight_ends_treaties(&rules, mover, other as u8, dest);
                assert_eq!(w.diplomacy, expected.diplomacy, "{line}");
                "fight"
            }
            TreatyStep::Rest | TreatyStep::Stop | TreatyStep::Ally => {
                let left = w.units[mover].moves_left;
                let direction = f[5].parse().unwrap();
                assert!(!w.take_step(&rules, None, 1, mover, direction), "{line}");
                let mut ours = state(&w, mover);
                let result = if treaty == TreatyStep::Ally {
                    "1"
                } else {
                    "0"
                };
                assert_eq!(f[11], result, "{treaty:?} {line}");
                if treaty == TreatyStep::Ally {
                    assert_eq!(w.units[mover].moves_left, left.saturating_sub(MOVE));
                } else if treaty == TreatyStep::Stop {
                    assert_eq!(w.units[mover].moves_left, left);
                } else {
                    assert_eq!(w.units[mover].moves_left, 0);
                }
                let r = after.iter().find(|r| r[0] as usize == mover).unwrap();
                let spent = f[8].split('+').next().unwrap().split(',').nth(6).unwrap();
                let native_spends = r[5] - spent.parse::<i64>().unwrap();
                match treaty {
                    TreatyStep::Ally => assert_eq!(native_spends, 3, "{line}"),
                    TreatyStep::Stop => assert_eq!(native_spends, 0, "{line}"),
                    _ => {}
                }
                // Our go-to is over when the unit arrives; the native record has none.
                if treaty == TreatyStep::Ally {
                    ours[2] = native(mover)[2];
                }
                assert_eq!(ours, native(mover), "{treaty:?} {line}");
                assert_eq!(words(&w).to_vec(), told, "{line}");
                match treaty {
                    TreatyStep::Rest => "rest",
                    TreatyStep::Stop => "stop",
                    _ => "ally",
                }
            }
            TreatyStep::Expel { envoy } => {
                let liking = w.ai_state.attitudes;
                assert!(!w.take_step(&rules, None, 1, mover, f[5].parse().unwrap()));
                assert_eq!(w.ai_state.attitudes, liking);
                assert_eq!(words(&w).to_vec(), told, "{line}");
                assert_eq!(state(&w, envoy), native(envoy), "{line}");
                assert_eq!((f[11], f[13]), ("0", "0"), "{line}");
                assert_eq!(native(mover), state(&w, mover), "{line}");
                "expel"
            }
        };
        *seen.entry(kind).or_default() += 1;
    }
    for (kind, least) in [
        ("free", 100),
        ("fight", 400),
        ("rest", 50),
        ("ally", 20),
        ("stop", 30),
        ("expel", 50),
    ] {
        assert!(seen.get(kind).is_some_and(|&n| n >= least), "{seen:?}");
    }
}
