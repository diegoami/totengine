//! Replays of `tools/civ_talks_check.py`.
use super::*;
use crate::combat::CrtRand;
use crate::native_ai::NativeAi;
use std::collections::HashMap;

pub(crate) type Fields<'a> = HashMap<&'a str, &'a str>;

const LANDS: [usize; 4] = [1, 2, 254, 255];

fn contexts(
    kind: &str,
) -> impl Iterator<Item = (&'static str, Fields<'static>, Fields<'static>)> + '_ {
    let fields = |text: &'static str| -> Fields<'static> {
        text.split(' ').filter_map(|f| f.split_once('=')).collect()
    };
    include_str!("../../../../../docs/evidence/civ-talks-vectors.txt")
        .lines()
        .filter(move |l| l.split(' ').next() == Some(kind))
        .map(move |l| {
            let (input, output) = l.split_once(" -> ").unwrap();
            (l, fields(input), fields(output))
        })
}

pub(crate) fn num(f: &Fields, key: &str) -> i64 {
    f[key].parse().unwrap()
}

/// A list; nothing stands for `blank`.
pub(crate) fn list(text: &str, blank: i64) -> Vec<i64> {
    let value = |v: &str| {
        if v.is_empty() {
            blank
        } else {
            v.parse().unwrap()
        }
    };
    text.split(',').map(value).collect()
}

pub(crate) fn array<T>(f: &Fields, key: &str, default: T) -> [T; 8]
where
    T: TryFrom<i64> + Copy,
    T::Error: std::fmt::Debug,
{
    let v = f.get(key).map(|t| list(t, 0));
    std::array::from_fn(|i| v.as_ref().map_or(default, |v| T::try_from(v[i]).unwrap()))
}

pub(crate) fn rules() -> Rules {
    tot_kit::parse_rules(include_str!(
        "../../../../../docs/evidence/civ-pass-rules.txt"
    ))
}

pub(crate) fn boot() -> WorldState {
    crate::boot(&crate::tests_support::synthetic_save(), 1)
}

fn hex(text: &str) -> u128 {
    if text.is_empty() {
        0
    } else {
        u128::from_str_radix(text, 16).unwrap()
    }
}

pub(crate) fn world(base: &WorldState, f: &Fields) -> WorldState {
    let mut w = base.clone();
    w.human_mask = num(f, "humans") as u8;
    w.difficulty = num(f, "difficulty") as u8;
    w.turn = num(f, "turn") as i16;
    (w.game_mode, w.game_flags) = (0, 0);
    w.research_settings = Default::default();
    w.research_settings.flags = num(f, "options") as u16;
    w.research_settings.advance_count = 90;
    w.ai_state.scenario_flags = Some(num(f, "scenario") as u16);
    w.governments = array(f, "governments", 1);
    w.ai_state.leader_ids = array(f, "leaders", 0);
    w.ai_state.civ_flags = array(f, "flags", 0);
    w.ai_state.power_ranks = array(f, "ranks", 0);
    w.ai_state.reputation = array(f, "reputations", 0);
    w.ai_state.alive_mask = num(f, "alive") as u8;
    w.power_order = [0; 8];
    w.power_order[7] = num(f, "top") as u8;
    w.city_counts = array(f, "towns", 0);
    let acquired: [u8; 8] = array(f, "acquired", 0);
    let techs: Vec<u128> = f
        .get("techs")
        .map_or(vec![0; 8], |t| t.split(',').map(hex).collect());
    let words: Vec<Vec<u128>> = f["treaties"]
        .split('+')
        .map(|r| r.split(',').map(hex).collect())
        .collect();
    let liking = f.get("attitudes").map_or("", |t| *t);
    let rows = |key: &str, blank: i64| -> Option<Vec<Vec<i64>>> {
        Some(f.get(key)?.split('+').map(|r| list(r, blank)).collect())
    };
    let (lands, military, strength) = (rows("lands", 0), rows("military", 0), rows("strength", 0));
    let stamps = rows("stamps", -1);
    let power: [u16; 8] = array(f, "power", 0);
    let rockets: [u8; 8] = array(f, "rockets", 0);
    let mut ai = NativeAi::new(1);
    for c in 0..8 {
        w.techs[c] = crate::tests_support::known(&techs[c].to_le_bytes()[..13]);
        w.research[c] = Default::default();
        (w.research[c].acquired, w.research[c].target) = (acquired[c], -1);
        w.diplomacy[c] = std::array::from_fn(|k| words[c][k] as u32);
        w.ai_state.attitudes[c] = std::array::from_fn(|k| {
            let at = 2 * (8 * c + k);
            liking.get(at..at + 2).map_or(0, |v| hex(v) as u8)
        });
        w.ai_state.city_landmasses[c] = [0; 256];
        let table = &mut ai.tables[c];
        (table.attack_defence, table.types[MISSILE]) = (power[c], rockets[c]);
        for (i, land) in LANDS.into_iter().enumerate() {
            let of = |t: &Option<Vec<Vec<i64>>>| t.as_ref().map_or(0, |t| t[c][i]);
            w.ai_state.city_landmasses[c][land] = of(&lands) as u8;
            table.military[land] = of(&military) as u16;
            table.strength[land] = of(&strength) as u16;
        }
        if let Some(stamps) = &stamps {
            ai.plans[c].stamps = std::array::from_fn(|k| stamps[c][k] as i16);
        }
    }
    w.native_ai = Some(Box::new(ai));
    let wonders = list(f["wonders"], -1);
    w.wonders = std::array::from_fn(|i| wonders[i] as i16);
    let blank = w.cities[0].clone();
    w.units.clear();
    w.cities = (0..8)
        .map(|c| {
            let mut city = blank.clone();
            (city.city_id, city.map_id) = (1 + c as u32, 0);
            (city.owner, city.size) = (c, 1);
            city
        })
        .collect();
    w
}

fn stamps(w: &WorldState, c: usize) -> [i16; 8] {
    w.native_ai.as_ref().unwrap().plans[c].stamps
}

/// What differs between two worlds, as the probe writes it. The byte `0x5f68c7` is not kept.
pub(crate) fn changes(before: &WorldState, after: &WorldState) -> Vec<(&'static str, String)> {
    let mut out: Vec<(&'static str, Vec<String>)> = [
        "treaties",
        "attitudes",
        "stamps",
        "techs",
        "acquired",
        "flags",
    ]
    .map(|key| (key, Vec::new()))
    .to_vec();
    for a in 0..8 {
        for b in 0..8 {
            let word = after.diplomacy[a][b];
            if word != before.diplomacy[a][b] {
                out[0].1.push(format!("{a}.{b}:{word:x}"));
            }
            let liking = after.ai_state.attitudes[a][b];
            if liking != before.ai_state.attitudes[a][b] {
                out[1].1.push(format!("{a}.{b}:{liking}"));
            }
            let stamp = stamps(after, a)[b];
            if stamp != stamps(before, a)[b] {
                out[2].1.push(format!("{a}.{b}:{stamp}"));
            }
        }
        if after.techs[a] != before.techs[a] {
            let known = after.techs[a]
                .iter()
                .rev()
                .fold(0u128, |n, &byte| n << 8 | u128::from(byte));
            out[3].1.push(format!("{a}.0:{known:x}"));
        }
        let acquired = after.research[a].acquired;
        if acquired != before.research[a].acquired {
            out[4].1.push(format!("{a}.0:{acquired}"));
        }
        let flags = after.ai_state.civ_flags[a];
        if flags != before.ai_state.civ_flags[a] {
            out[5].1.push(format!("{a}.0:{flags}"));
        }
    }
    out.into_iter()
        .filter(|(_, cells)| !cells.is_empty())
        .map(|(key, cells)| (key, cells.join("+")))
        .collect()
}

/// Run every context of `kind` through `go` and compare all it leaves, the draws included. The outputs'
/// fields are counted.
fn replay(
    kind: &str,
    go: impl Fn(&mut WorldState, &Rules, &Fields, &mut Talks) -> i64,
) -> HashMap<&'static str, usize> {
    let (base, rules) = (boot(), rules());
    let (mut wrong, mut seen) = (Vec::new(), HashMap::new());
    for (line, f, o) in contexts(kind) {
        let before = world(&base, &f);
        let mut w = before.clone();
        let mut rng = CrtRand::new(num(&f, "seed") as u32);
        let mut talks = Talks {
            watcher: Watcher {
                viewer: num(&f, "viewer") as u8,
                player: num(&f, "player") as u8,
                revealed: f["revealed"] == "1",
            },
            rand: &mut || rng.rand() as i32,
            persons: Vec::new(),
            live: false,
        };
        let answer = go(&mut w, &rules, &f, &mut talks);
        let persons: Vec<_> = talks
            .persons
            .iter()
            .map(|p| match p {
                Person::Window(a, b) => format!("window:{a}:{b}"),
                Person::Address(a, b) => format!("address:{a}:{b}"),
                Person::Demand(a, b) => format!("demand:{a}:{b}"),
                Person::Plea(a, b) => format!("plea:{a}:{b}"),
            })
            .collect();
        let mut ours: HashMap<_, _> = changes(&before, &w).into_iter().collect();
        if !persons.is_empty() {
            ours.insert("border", persons.join("+"));
        }
        ours.insert("answer", answer.to_string());
        ours.insert("rand", rng.state().to_string());
        let mut native = o.clone();
        native.remove("patience");
        for key in native.keys() {
            *seen.entry(*key).or_insert(0) += 1;
        }
        *seen.entry("contexts").or_insert(0) += 1;
        if answer != 0 {
            *seen.entry("answered").or_insert(0) += 1;
        }
        let same = native.len() == ours.len()
            && native
                .iter()
                .all(|(k, v)| ours.get(k).is_some_and(|o| o == v));
        if !same {
            wrong.push(format!(
                "native {native:?}\nours   {ours:?}\nof     {}",
                &line[..line.len().min(1800)]
            ));
        }
    }
    assert!(
        wrong.is_empty(),
        "{} of {}\n{}",
        wrong.len(),
        seen["contexts"],
        wrong[..wrong.len().min(4)].join("\n\n")
    );
    seen
}

fn civ(f: &Fields, key: &str) -> u8 {
    num(f, key) as u8
}

#[test]
fn native_talks_hates_vectors() {
    let seen = replay("hates", |w, rules, f, _| {
        i64::from(w.wants_war(rules, civ(f, "a"), civ(f, "b")))
    });
    assert!(
        seen["contexts"] == 2000 && (600..1400).contains(&seen["answered"]),
        "{seen:?}"
    );
}

#[test]
fn native_talks_trade_vectors() {
    let seen = replay("trade", |w, rules, f, talks| {
        i64::from(w.exchange_advances(rules, civ(f, "a"), civ(f, "b"), talks.rand))
    });
    assert!(
        seen["contexts"] == 1000 && seen["techs"] > 400 && seen["treaties"] > 80,
        "{seen:?}"
    );
}

#[test]
fn native_talks_join_vectors() {
    let seen = replay("join", |w, _, f, talks| {
        i64::from(w.join_war(civ(f, "a"), civ(f, "target"), civ(f, "b"), talks.rand))
    });
    assert!(
        seen["contexts"] == 1000 && seen["answered"] > 300 && seen["stamps"] > 100,
        "{seen:?}"
    );
}

#[test]
fn native_talks_talk_vectors() {
    let seen = replay("talk", |w, rules, f, talks| {
        w.talk(rules, civ(f, "a"), civ(f, "b"), talks);
        0
    });
    assert!(
        seen["contexts"] == 1500 && seen["treaties"] > 1000 && seen["techs"] > 400,
        "{seen:?}"
    );
}

#[test]
fn native_talks_age_vectors() {
    // The part ends before the persons are turned to.
    let seen = replay("age", |w, rules, f, talks| {
        w.age_treaties(rules, civ(f, "civ"), talks);
        talks
            .persons
            .retain(|p| !matches!(p, Person::Address(..) | Person::Demand(..)));
        0
    });
    assert!(
        seen["contexts"] == 1500 && seen["stamps"] > 150 && seen["attitudes"] > 60,
        "{seen:?}"
    );
}

/// The whole of `0x5292d6`, the government's part first.
#[test]
fn native_talks_turn_vectors() {
    let seen = replay("turn", |w, rules, f, talks| {
        let me = civ(f, "civ");
        if !w.is_human(me) {
            w.computer_government_step(rules, me, talks.watcher.viewer);
        }
        w.age_treaties(rules, me, talks);
        0
    });
    assert!(
        seen["contexts"] == 1000 && seen["border"] > 60 && seen["techs"] > 200,
        "{seen:?}"
    );
}

/// The attitudes of `0x488499`, once, and only where a world has none.
#[test]
fn a_game_starts_with_drawn_attitudes() {
    let mut w = boot();
    w.human_mask = 1 << 3;
    w.difficulty = 5;
    w.ai_state.attitudes = [[0; 8]; 8];
    w.native_ai = Some(Box::new(NativeAi::new(9)));
    w.first_attitudes();
    let first = w.ai_state.attitudes;
    assert_eq!(first[0], [100; 8]);
    let mut values = std::collections::BTreeSet::new();
    for (a, row) in first.iter().enumerate().skip(1) {
        assert_eq!(row[0], 100);
        for (b, &liking) in row.iter().enumerate().skip(1) {
            assert_eq!(liking, first[b][a], "both think alike");
            assert!((10..90).contains(&liking));
            values.insert(liking);
        }
    }
    assert!(values.len() > 15 && values.iter().any(|&v| v >= 50) && values.iter().any(|&v| v < 50));
    w.first_attitudes();
    assert_eq!(w.ai_state.attitudes, first, "drawn once");
}
