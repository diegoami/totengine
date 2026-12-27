//! Replays of `tools/person_talks_check.py`.
use super::*;
use crate::native_ai::relations::tests::{array, boot, changes, list, num, rules, world, Fields};
use std::collections::BTreeMap;

const VECTORS: &str = include_str!("../../../../../docs/evidence/person-talks-vectors.txt");
/// The same talks between the civs that the scenario option 0x8000 names.
const STAGED_TALKS: &str = include_str!("../../../../../docs/evidence/staged-talks-vectors.txt");

const STORED: usize = 10;

fn fields(text: &'static str) -> Fields<'static> {
    text.split(' ').filter_map(|f| f.split_once('=')).collect()
}

fn rows(f: &Fields, key: &str) -> Vec<Vec<i64>> {
    match f[key] {
        "-" => Vec::new(),
        text => text.split('+').map(|r| list(r, 0)).collect(),
    }
}

/// The context of `civ-talks-vectors.txt` with what only a person's talks read.
fn scene(base: &WorldState, f: &Fields) -> WorldState {
    let mut w = world(base, f);
    // The probe's small round map.
    w.map.stored_w = STORED;
    w.game_flags = num(f, "bloodlust") as u16;
    w.treasury = array(f, "gold", 0);
    w.science_rates = array(f, "sciences", 0);
    let (pair, likes) = (rows(f, "pair"), rows(f, "likes"));
    let (dice, patience) = (array(f, "dice", 0), array(f, "patience", 0));
    let ai = w.native_ai.as_mut().unwrap();
    (ai.senate, ai.patience) = (dice, patience);
    for c in 0..8 {
        ai.plans[c].pair = std::array::from_fn(|k| pair[c][k] as i8);
        ai.passes[c].liked = std::array::from_fn(|g| likes[c][g] as i16);
    }
    let blank = w.cities[0].clone();
    let holders = w.cities.len();
    // The wonders' holders stay, on another map.
    for city in &mut w.cities {
        city.map_id = 1;
    }
    let mut soldiers = rows(f, "soldiers");
    for (i, row) in rows(f, "cities").iter().enumerate() {
        let mut city = blank.clone();
        (city.x, city.y, city.map_id) = (row[0] as u16, row[1] as u16, 0);
        (city.owner, city.original_owner) = (row[2] as u16, row[3] as u8);
        city.city_id = (holders + 1 + i) as u32;
        w.cities.push(city);
        if row[4] != 0 {
            soldiers.push(vec![row[0], row[1], row[2]]);
        }
    }
    let blank = base.units[0].clone();
    for (i, row) in soldiers.iter().enumerate() {
        let mut unit = blank.clone();
        (unit.x, unit.y, unit.owner) = (row[0] as u16, row[1] as u16, row[2] as u8);
        unit.id = i as u32 + 1;
        w.units.push(unit);
    }
    w
}

/// What a talk leaves besides the words of [`changes`].
fn more(before: &WorldState, after: &WorldState) -> Vec<(&'static str, String)> {
    let mut cells: BTreeMap<&'static str, Vec<String>> = BTreeMap::new();
    let ai = |w: &WorldState| w.native_ai.as_ref().unwrap().clone();
    let (old, new) = (ai(before), ai(after));
    for a in 0..8 {
        let mut note = |key, changed: bool, text: String| {
            if changed {
                cells.entry(key).or_default().push(text);
            }
        };
        let (gold, was) = (after.treasury[a], before.treasury[a]);
        note("gold", gold != was, format!("{a}.0:{gold}"));
        let now = after.governments[a];
        note(
            "governments",
            now != before.governments[a],
            format!("{a}.0:{now}"),
        );
        let left = new.patience[a];
        note("patience", left != old.patience[a], format!("{a}.0:{left}"));
        for b in 0..8 {
            let pair = new.plans[a].pair[b];
            note(
                "pair",
                pair != old.plans[a].pair[b],
                format!("{a}.{b}:{pair}"),
            );
        }
    }
    cells.into_iter().map(|(k, v)| (k, v.join("+"))).collect()
}

fn told(said: &[Said]) -> String {
    let one = |s: &Said| {
        let mut text = s.key.to_string();
        if s.gold != 0 {
            text.push_str(&format!(":{}", s.gold));
        }
        match s.yes {
            Some(true) => text.push_str(":yes"),
            Some(false) => text.push_str(":no"),
            None => {}
        }
        text
    };
    said.iter().map(one).collect::<Vec<_>>().join("+")
}

fn replay(kind: &str) -> BTreeMap<String, usize> {
    replay_of(VECTORS, kind)
}

fn replay_of(vectors: &'static str, kind: &str) -> BTreeMap<String, usize> {
    let (base, rules) = (boot(), rules());
    let (mut wrong, mut seen) = (Vec::new(), BTreeMap::new());
    let of_kind = |l: &&str| l.split(' ').next() == Some(kind);
    for (index, line) in vectors.lines().filter(of_kind).enumerate() {
        let (input, output) = line.split_once(" -> ").unwrap();
        let (f, mut native) = (fields(input), fields(output));
        let before = scene(&base, &f);
        let mut w = before.clone();
        let (person, civ) = (num(&f, "person") as u8, num(&f, "civ") as u8);
        let said = native.remove("said").unwrap();
        let numbers = native.remove("draws").unwrap();
        let weighed = native.remove("weighed");
        let mut found = None;
        let mut draws = numbers.split(',').filter(|d| *d != "-");
        // `AMBASSADORS` goes through another box routine and is not in the probe's list.
        let boxes: Vec<_> = said.split('+').filter(|s| *s != "-").collect();
        let mut answers = boxes
            .iter()
            .filter(|b| b.ends_with(":yes") || b.ends_with(":no"));
        let mut strayed = false;
        let mut table = Table {
            draw: &mut |low, high| {
                let value = draws.next().map_or(-1, |d| d.parse().unwrap());
                strayed |= !(low..=high).contains(&value);
                value.clamp(low, high)
            },
            answer: &mut |q| {
                let native = answers.next()?;
                native.starts_with(q.key).then(|| native.ends_with(":yes"))
            },
            said: Vec::new(),
        };
        let done = if kind == "drift" {
            w.drift_of_attitude(&rules, civ, person);
            Ok(())
        } else if kind == "leader" {
            w.turn_against_the_leader(&mut || (table.draw)(0, 0x7fff));
            Ok(())
        } else if kind == "weigh" {
            let mut parley = Parley {
                w: &mut w,
                rules: &rules,
                person,
                civ,
                table: &mut table,
                s: Situation::default(),
                again: false,
                door: None,
            };
            parley.weigh(false);
            let s = &parley.s;
            let numbers = [s.war.into(), s.price, s.fear, s.mood, s.firmness.into()];
            found = Some(numbers.map(|n: i32| n.to_string()).join(","));
            Ok(())
        } else {
            w.hold_talk(&rules, person, civ, &mut table)
        };
        table.said.retain(|s| s.key != "AMBASSADORS");
        let said_by_us = told(&table.said);
        let mut ours: BTreeMap<_, _> = changes(&before, &w).into_iter().collect();
        ours.extend(more(&before, &w));
        let flags = w.research_settings.flags;
        if flags != before.research_settings.flags {
            ours.insert("against", flags.to_string());
        }
        for s in &table.said {
            *seen.entry(s.key.to_string()).or_insert(0) += 1;
        }
        for key in native.keys() {
            *seen.entry(key.to_string()).or_insert(0) += 1;
        }
        *seen.entry("contexts".into()).or_insert(0) += 1;
        let same = done.is_ok()
            && found.as_deref() == weighed
            && !strayed
            && draws.next().is_none()
            && said_by_us == boxes.join("+")
            && native.len() == ours.len()
            && native
                .iter()
                .all(|(k, v)| ours.get(k).is_some_and(|o| o == v));
        if !same {
            wrong.push(format!(
                "#{index} {done:?}\nnative {native:?} {said} {weighed:?}\nours   {ours:?} {said_by_us} {found:?}\nof     {}",
                &input[..input.len().min(2600)]
            ));
        }
    }
    assert!(
        wrong.is_empty(),
        "{} of {}\n{}",
        wrong.len(),
        seen["contexts"],
        wrong[..wrong.len().min(3)].join("\n\n")
    );
    seen
}

#[test]
fn native_drift_of_attitude_vectors() {
    let seen = replay("drift");
    assert!(
        seen["contexts"] == 1500 && seen["attitudes"] > 1000,
        "{seen:?}"
    );
}

#[test]
fn native_against_the_leader_vectors() {
    let seen = replay("leader");
    assert!(
        seen["contexts"] == 1000
            && seen["against"] > 300
            && seen["treaties"] > 100
            && seen["attitudes"] > 100,
        "{seen:?}"
    );
}

#[test]
fn native_parley_vectors() {
    let seen = replay("window");
    assert_eq!(seen["contexts"], 3500);
    for key in [
        "TRIBUTE0",
        "TRIBUTE1",
        "TRIBUTE3",
        "TRIBUTE8",
        "PROVOKE0",
        "PROVOKE1",
        "PROVOKE2",
        "REJECT0",
        "RID0",
        "GRANTCEASE",
        "WALLCEASE",
        "PROPOSECEASE",
        "GIVECASH",
        "PROPOSEPEACE",
        "CASHFORPEACE",
        "CEASEEXPIRE",
        "OVERRULEPEACE",
        "SENATEPEACE",
        "WALLOVERPEACE",
        "UNOVERCEASE",
        "YOURNUKES1",
        "governments",
    ] {
        assert!(seen.get(key).is_some_and(|&n| n >= 3), "{key}: {seen:?}");
    }
}

#[test]
fn native_staged_talks_vectors() {
    assert_eq!(replay_of(STAGED_TALKS, "weigh")["contexts"], 304);
    let seen = replay_of(STAGED_TALKS, "window");
    assert_eq!(seen["contexts"], 1000);
    for key in ["TRIBUTE1", "RID0", "PROPOSECEASE", "PROPOSEPEACE"] {
        assert!(seen.get(key).is_some_and(|&n| n >= 3), "{key}: {seen:?}");
    }
}

#[test]
fn native_degrees_and_favours() {
    let table = |key: &str| -> Vec<i32> {
        let line = VECTORS.lines().find(|l| l.starts_with(key)).unwrap();
        let (_, values) = line.split_once(" -> ").unwrap();
        values.split(',').map(|v| v.parse().unwrap()).collect()
    };
    let ours: Vec<i32> = (-5..130).map(degree).collect();
    assert_eq!(ours, table("degree "));
    let ours: Vec<i32> = (-1..120).map(|v| favour(10 * v)).collect();
    assert_eq!(ours, table("favour "));
}
