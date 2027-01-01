//! Replays of `tools/person_talks_check.py`.
use super::*;
use crate::native_ai::relations::tests::{array, boot, changes, list, num, rules, world, Fields};
use std::collections::BTreeMap;

const VECTORS: &str = include_str!("../../../../../docs/evidence/person-talks-vectors.txt");
/// The same talks between the civs that the scenario option 0x8000 names.
const STAGED_TALKS: &str = include_str!("../../../../../docs/evidence/staged-talks-vectors.txt");

/// The whole talks (`tools/whole_talks_check.py`).
const WHOLE: &str = include_str!("../../../../../docs/evidence/whole-talks-vectors.txt");

/// Two parts where civs have spaceships (`--ships`).
const WITH_SHIPS: &str = include_str!("../../../../../docs/evidence/ship-talks-vectors.txt");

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
    if f.contains_key("ships") {
        w.corrections = crate::spaceship::SPACESHIP | crate::spaceship::COMPUTERS_SHIPS;
        for (c, row) in rows(f, "ships").iter().enumerate() {
            let ship = &mut w.ai_state.ships[c];
            (ship.flags, ship.arrival) = (row[0] as u8, row[1] as i16);
            ship.parts = std::array::from_fn(|k| row[2 + k] as i16);
        }
    }
    if f.contains_key("groups") {
        w.corrections |= whole::TALKS;
        let (stored, height) = (STORED, 16);
        w.map.stored_h = height;
        // Land of one mass everywhere, as the probe's.
        (w.map.terrain, w.map.landmass) = (vec![2; stored * height], vec![1; stored * height]);
        let ai = w.native_ai.as_mut().unwrap();
        for (c, row) in rows(f, "groups").iter().enumerate() {
            ai.tables[c].wonders = std::array::from_fn(|g| row[g] as u8);
        }
        for row in rows(f, "forbidden") {
            w.tech_groups.insert((row[0] as usize, row[1] as usize), 2);
        }
        for row in rows(f, "works") {
            w.cities[holders + row[0] as usize].building = -(row[1] as i8 + 40);
        }
    }
    if f.contains_key("kinds") {
        let mut stacks: BTreeMap<(u16, u16), Vec<usize>> = BTreeMap::new();
        for (i, kind) in rows(f, "kinds").concat().into_iter().enumerate() {
            let unit = &mut w.units[i];
            (unit.type_id, unit.orders, unit.home) = (kind as u8, 3, i as u16 % 3);
            // The last to come is the first of its stack.
            stacks.entry((unit.x, unit.y)).or_default().insert(0, i);
        }
        for stack in stacks.values() {
            w.number_stack(stack);
        }
        if f.contains_key("marks") {
            w.corrections |= troops::TROOPS;
            for (i, mark) in rows(f, "marks").concat().into_iter().enumerate() {
                w.memory_mut(i).flags = mark as u16;
                w.units[i].work = 3;
            }
            let tiles = w.map.terrain.len();
            w.map.improvements = vec![0; tiles];
            w.map.visible = vec![0; tiles];
            (w.map.owner, w.map.fertility) = (vec![0; tiles], vec![0; tiles]);
            w.map.site_bits = vec![0; tiles];
            let none = vec![false; tiles];
            (w.map.road, w.map.rail) = (none.clone(), none.clone());
            (w.map.special, w.map.river) = (none.clone(), none);
            for row in rows(f, "ground") {
                let at = w.map.stored_index(row[0] as u16, row[1] as u16).unwrap();
                w.map.improvements[at] |= row[2] as u8 & !0x30;
                w.map.road[at] |= row[2] & 0x10 != 0;
                w.map.rail[at] |= row[2] & 0x20 != 0;
            }
        }
        for row in rows(f, "sea") {
            let at = w.map.stored_index(row[0] as u16, row[1] as u16).unwrap();
            w.map.terrain[at] = crate::movement::OCEAN_TERRAIN;
        }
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
    let audience =
        after.units.iter().any(|u| u.orders == 3) || before.units.iter().any(|u| u.orders == 3);
    for (i, (unit, was)) in after.units.iter().zip(&before.units).enumerate() {
        if audience {
            let of = |u: &crate::Unit| (u.x, u.y, u.owner, u.orders, u.home);
            if of(unit) != of(was) {
                let (x, y, owner, orders, home) = of(unit);
                let home = home.min(0xff);
                let cells = cells.entry("units").or_default();
                cells.push(format!("{i}.0:{x},{y},{owner},{orders},{home}"));
            }
        } else if (unit.x, unit.y) != (was.x, was.y) {
            let moves = cells.entry("moves").or_default();
            moves.push(format!("{i}.0:{},{}", unit.x, unit.y));
        }
    }
    if audience {
        for (civ, (now, was)) in new.tables.iter().zip(old.tables.iter()).enumerate() {
            for (kind, n) in now
                .types
                .iter()
                .enumerate()
                .filter(|(k, n)| was.types[*k] != **n)
            {
                let cells = cells.entry("counts").or_default();
                cells.push(format!("{civ}.{kind}:{n}"));
            }
        }
    }
    if before.corrections & troops::TROOPS != 0 {
        for i in 0..after.units.len() {
            let of = |w: &WorldState| (w.memory_of(i).flags, w.units[i].work);
            if of(before) != of(after) {
                let (flags, work) = of(after);
                let marks = cells.entry("marks").or_default();
                marks.push(format!("{i}.0:{flags},{work}"));
            }
        }
        for (k, city) in after.cities.iter().enumerate() {
            if city.known_to != before.cities[k].known_to {
                let known = cells.entry("known").or_default();
                known.push(format!("{k}.0:{}", city.known_to));
            }
        }
    }
    if before.corrections & whole::TALKS != 0 {
        for a in 0..8 {
            let now = after.ai_state.reputation[a];
            if now != before.ai_state.reputation[a] {
                let cells = cells.entry("reputation").or_default();
                cells.push(format!("{a}.0:{now}"));
            }
        }
    }
    cells.into_iter().map(|(k, v)| (k, v.join("+"))).collect()
}

fn told(said: &[Said]) -> String {
    let one = |s: &Said| {
        let mut text = s.key.to_string();
        for (mark, value) in [('c', s.about.civ), ('a', s.about.advance)] {
            if let Some(value) = value.filter(|_| s.key != "CANCELALLIANCE0") {
                text.push_str(&format!(".{mark}{value}"));
            }
        }
        if let Some(city) = s.about.city {
            text.push_str(&format!(".t{city}.n{}", s.about.units));
        }
        if let Some(offered) = s.about.offered {
            text.push_str(&format!(".o{offered}"));
        }
        if s.gold != 0 || s.key == "GROVEL" {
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
    replay_with(vectors, kind, &rules())
}

fn replay_with(vectors: &'static str, kind: &str, rules: &Rules) -> BTreeMap<String, usize> {
    let base = boot();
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
        let (chosen, boxes): (Vec<_>, Vec<_>) =
            (said.split('+').filter(|s| *s != "-")).partition(|s| s.contains('#'));
        let mut chosen = chosen.into_iter();
        let mut other_choices = Vec::new();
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
            choose: &mut |q, choices| {
                let native = chosen.next()?;
                let shown = choices.iter().map(|c| match *c {
                    AudienceChoice::Leave => match q.key {
                        "MILITARYSOURCE" | "MILITARYUNIT" => -1,
                        _ => 0,
                    },
                    AudienceChoice::Line(n) => n.into(),
                    AudienceChoice::Advance(_) => 1,
                    AudienceChoice::Gold(sum) => sum,
                    AudienceChoice::Civ(civ) => civ.into(),
                    AudienceChoice::City(e) | AudienceChoice::Unit(e) => e.slot as i32,
                });
                let mut shown: Vec<i32> = shown.collect();
                if q.key == "TECHGIFT2" {
                    shown[2] = 2;
                }
                let (key, rest) = native.split_once('#').unwrap();
                let (list, value) = rest.split_once('=').unwrap();
                let list: Vec<i32> = list.split(',').map(|n| n.parse().unwrap()).collect();
                if (key, &list) != (q.key, &shown) {
                    other_choices.push(format!("{native} but {} {shown:?}", q.key));
                    return None;
                }
                let value: i32 = value.parse().unwrap();
                shown.iter().position(|&n| n == value)
            },
            open: None,
            said: Vec::new(),
        };
        let done = if kind == "drift" {
            w.drift_of_attitude(rules, civ, person, 0);
            Ok(())
        } else if kind == "leader" {
            w.turn_against_the_leader(&mut || (table.draw)(0, 0x7fff));
            Ok(())
        } else if kind == "weigh" {
            let mut parley = Parley {
                w: &mut w,
                rules,
                person,
                civ,
                table: &mut table,
                s: Situation::default(),
                again: false,
                door: None,
                wanted: -1,
                other: -1,
                offered: -1,
                began: false,
                since: -1,
                ceased: false,
            };
            parley.weigh(false);
            let s = &parley.s;
            let numbers = [s.war.into(), s.price, s.fear, s.mood, s.firmness.into()];
            found = Some(numbers.map(|n: i32| n.to_string()).join(","));
            Ok(())
        } else if f.get("speaks").is_some_and(|speaks| *speaks == "1") {
            w.hold_address(rules, person, civ, num(&f, "signed") != 0, &mut table)
        } else if f.get("barred").is_some_and(|barred| *barred == "1") {
            w.native_ai.as_mut().unwrap().barred[usize::from(person)] = 1 << civ;
            let cause = Cause::Audience;
            let window = w.open_window(rules, Meeting { person, civ, cause }, &[]);
            assert_eq!(window, (Vec::new(), None, None));
            Ok(())
        } else if kind == "audience" || kind == "troops" {
            w.hold_audience(rules, person, civ, &mut table)
        } else if kind == "demand" {
            w.hold_demand(rules, person, civ, &mut table)
        } else if kind == "plea" {
            let enemy = num(&f, "enemy") as u8;
            w.hold_plea(rules, person, civ, enemy, &mut table)
        } else {
            w.hold_talk(rules, person, civ, &mut table)
        };
        // Told by other routines than those whose boxes the probes record.
        let elsewhere = ["AMBASSADORS", "LEARNED", "ACTIVATEALLY"];
        table.said.retain(|s| !elsewhere.contains(&s.key));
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
            && other_choices.is_empty()
            && chosen.next().is_none()
            && said_by_us == boxes.join("+")
            && native.len() == ours.len()
            && native
                .iter()
                .all(|(k, v)| ours.get(k).is_some_and(|o| o == v));
        if !same {
            wrong.push(format!(
                "#{index} {done:?} {other_choices:?}\nnative {native:?} {said} {weighed:?}\nours   {ours:?} {said_by_us} {found:?}\nof     {}",
                &input[..input.len().min(2600)]
            ));
        }
    }
    assert!(
        wrong.is_empty(),
        "{} of {}\n{}",
        wrong.len(),
        seen["contexts"],
        wrong[..wrong.len().min(if kind == "audience" { 400 } else { 3 })].join("\n\n")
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

/// The round's close and the talks where civs have spaceships.
#[test]
fn native_ship_talks_vectors() {
    let seen = replay_with(WITH_SHIPS, "leader", &rules());
    assert_eq!(seen["contexts"], 600, "{seen:?}");
    let seen = replay_with(WITH_SHIPS, "window", &rules());
    assert_eq!(seen["contexts"], 600, "{seen:?}");
}

/// A talk the person asked for: the menu, what the civ answers, presents.
/// The rules of `tools/audience_check.py`.
fn audience_rules() -> Rules {
    let mut text = include_str!("../../../../../docs/evidence/civ-pass-rules.txt").to_string();
    for (kind, until) in [(10, "Alp"), (24, "Pot"), (38, "Rad"), (45, "Iro")] {
        let row = |until: &str| format!("Unit {kind}, {until},");
        assert!(text.contains(&row("nil")));
        text = text.replace(&row("nil"), &row(until));
    }
    // The probe's prices of a ship's parts.
    for (kind, was, price) in [(36, 5, 8), (37, 6, 16), (38, 7, 32)] {
        let row = |price: i32| format!("Building {kind}, {price},");
        assert!(text.contains(&row(was)));
        text = text.replace(&row(was), &row(price));
    }
    tot_kit::parse_rules(&text)
}

#[test]
fn native_audience_vectors() {
    let vectors = include_str!("../../../../../docs/evidence/audience-vectors.txt");
    let seen = replay_with(vectors, "audience", &audience_rules());
    assert_eq!(seen["contexts"], 4000, "{seen:?}");
}

/// A person's troops near a civ's cities (`tools/troops_check.py`).
#[test]
fn native_troops_vectors() {
    let vectors = include_str!("../../../../../docs/evidence/troops-vectors.txt");
    let seen = replay_with(vectors, "troops", &audience_rules());
    assert_eq!(seen["contexts"], 4000, "{seen:?}");
}

/// A unit's marks at the start of its owner's turn.
#[test]
fn native_marks_wear_off() {
    let vectors = include_str!("../../../../../docs/evidence/troops-vectors.txt");
    let mut w = boot();
    w.corrections |= whole::TALKS | troops::TROOPS;
    let blank = w.units[0].clone();
    w.units = vec![blank; 8].into();
    let mut seen = 0;
    for line in vectors.lines().filter(|l| l.starts_with("wear ")) {
        let row: Vec<usize> = line[5..].split(' ').map(|n| n.parse().unwrap()).collect();
        w.turn = row[0] as i16;
        for (slot, unit) in w.units.iter_mut().enumerate() {
            (unit.id, unit.owner) = (slot as u32 + 1, 1 + u8::from(slot != row[1]));
        }
        w.memory_mut(row[1]).flags = row[2] as u16;
        w.marks_wear_off(1);
        // Bit 0x2000, a veteran, is none of the memory's here and passes untouched.
        assert_eq!(usize::from(w.memory_of(row[1]).flags), row[3], "{line}");
        seen += 1;
    }
    assert_eq!(seen, 400);
}

/// A ship given away: its cargo stays in the city and is no longer aboard, and the ship goes nowhere of its own.
#[test]
fn a_ship_is_given_without_its_cargo() {
    let mut w = boot();
    (w.cities[1].x, w.cities[1].y) = (2, 2);
    let (from, to) = ((w.cities[0].x, w.cities[0].y), (2, 2));
    let blank = w.units[0].clone();
    w.units = vec![blank; 3].into();
    for (i, unit) in w.units.iter_mut().enumerate() {
        (unit.id, unit.owner, unit.x, unit.y) = (i as u32 + 1, 1, from.0, from.1);
        (unit.orders, unit.carrier, unit.goto, unit.home) = (3, Some(0), None, 0);
    }
    (w.units[0].orders, w.units[0].carrier) = (crate::goto::GOTO, None);
    w.units[0].goto = Some(from);
    // The third is aboard another.
    w.units[2].carrier = Some(7);
    w.number_stack(&[0, 1, 2]);
    w.give_unit_to(0, 2, 1);
    let ship = &w.units[0];
    assert_eq!((ship.owner, (ship.x, ship.y)), (2, to));
    assert_eq!(
        (ship.orders, ship.goto, ship.home),
        (0xff, None, crate::NO_HOME)
    );
    let cargo = &w.units[1];
    assert_eq!((cargo.owner, (cargo.x, cargo.y)), (1, from));
    assert_eq!((cargo.carrier, cargo.home), (None, 0));
    assert_eq!(w.units[2].carrier, Some(7));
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

#[test]
fn native_whole_talks_vectors() {
    let seen = replay_of(WHOLE, "window");
    assert_eq!(seen["contexts"], 5000);
    for key in [
        "EXCHANGE0",
        "EXCHANGEOTHER",
        "EXCHANGEPETTY",
        "LEARN",
        "CANCELTREATY0",
        "CANCELTREATY1",
        "CANCELTREATY2",
        "TRIBUTE9",
        "TAKECIV0",
        "TAKECIV8",
        "TAKECIV9",
        "OVERABARREL",
        "BEGONE0",
        "BEGONE1",
        "PROPOSEALLIANCE",
        "PERHAPSSOLIDARITY",
        "PERHAPSDIDNTPROVE",
        "ALLIANCE",
        "GIVECIV",
        "GROVEL",
        "ATTITUDEALLY",
        "WELCOMEALLY",
        "ALLYPLEA",
        "ALLYBRAG",
        "moves",
    ] {
        assert!(seen.get(key).is_some_and(|&n| n >= 3), "{key}: {seen:?}");
    }
}

#[test]
fn native_demands_and_calls_for_help_vectors() {
    let seen = replay_of(WHOLE, "demand");
    assert_eq!(seen["contexts"], 1500);
    for key in [
        "HELPME",
        "HELPME2",
        "HELPMEINSTEAD",
        "HELPMEINSTEAD2",
        "CRUSADE",
        "JIHAD",
    ] {
        assert!(seen.get(key).is_some_and(|&n| n >= 3), "{key}: {seen:?}");
    }
    let seen = replay_of(WHOLE, "plea");
    assert_eq!(seen["contexts"], 750);
    for key in ["DEMANDHELP", "HELPBONUS", "DIDNTHELP", "CANCELALLIANCE0"] {
        assert!(seen.get(key).is_some_and(|&n| n >= 3), "{key}: {seen:?}");
    }
}
