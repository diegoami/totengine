//! T1-7 acceptance against the real install (skips without CIVTOT_HOME):
//! FallRome's own Events.txt fired against the booted ROMFALL.scn, with
//! the effects applied to the world state.

use engine::effects::Applied;
use engine::events::{Ctx, Effect, EventEngine};

#[test]
fn original_events_victory_terminates_a_full_round_and_stays_terminal() {
    let Some(home) = std::env::var_os("CIVTOT_HOME").map(std::path::PathBuf::from) else {
        eprintln!("skipping: CIVTOT_HOME not set");
        return;
    };
    let dir = home.join("Original");
    let sav = tot_kit::parse_sav_file(&dir.join("Ph_Auto2.SAV")).unwrap();
    let read = |name| tot_kit::latin1(&std::fs::read(dir.join(name)).unwrap());
    let rules = tot_kit::parse_rules(&read("Rules.txt"));
    let file = tot_kit::parse_events(&read("Events.txt")).unwrap();
    assert_eq!(file.events.len(), 1);
    assert_eq!(
        file.events[0]
            .trigger
            .param("futuretech")
            .and_then(|v| v.number()),
        Some(5)
    );
    assert!(file.events[0].trigger.param("technology").is_none());
    for seed in 1..=16 {
        let mut w = engine::boot(&sav, seed);
        let human = sav.human_mask.trailing_zeros() as u8;
        assert!(w.civ_alive(human));
        w.research[human as usize].future = 5;
        // Controlled saved world: keep all future counters stable while
        // the actual city/turn loop and CRT RANDOMTURN rolls execute.
        w.science_rates = [0; 8];
        let mut events = EventEngine::new(file.clone());
        let mut won = false;
        for _ in 0..64 {
            let sum = w.run_turn(&rules, Some(&mut events));
            if w.game_over.is_some() {
                assert!(matches!(&sum.events[..], [
                    (Effect::PlayVideo(name), Applied::NoState),
                    (Effect::Text { .. }, Applied::NoState),
                    (Effect::EndGame { endscreens: true }, Applied::GameOver(_)),
                ] if name == "Scene6.avi"));
                let before = w.checksum();
                let rng = w.combat_rng.clone();
                assert!(w.run_turn(&rules, Some(&mut events)).events.is_empty());
                assert_eq!(w.checksum(), before);
                assert_eq!(w.combat_rng, rng);
                won = true;
                break;
            }
            assert!(sum.events.is_empty());
        }
        assert!(won, "seed {seed} did not reach the Original event");
    }
    let gaps = engine::scenario::event_gaps(&file);
    assert!(
        !gaps.iter().any(|g| g.contains("do nothing yet")),
        "{gaps:?}"
    );
    assert!(
        gaps.iter().any(|g| g.contains("videos are not played")),
        "{gaps:?}"
    );
    assert!(
        gaps.iter()
            .any(|g| g.contains("ending and scoring screens")),
        "{gaps:?}"
    );
}

struct Fixture {
    w: engine::WorldState,
    rules: tot_kit::Rules,
    events: EventEngine,
}

fn fallrome() -> Option<Fixture> {
    let home = std::path::PathBuf::from(std::env::var_os("CIVTOT_HOME")?);
    let sav = tot_kit::parse_sav_file(&home.join("FallRome/ROMFALL.scn")).ok()?;
    let lossy = |f: &str| {
        std::fs::read(home.join("FallRome").join(f))
            .ok()
            .map(|b| String::from_utf8_lossy(&b).into_owned())
    };
    let rules = tot_kit::parse_rules(&lossy("Rules.txt")?);
    let events = EventEngine::new(tot_kit::parse_events(&lossy("Events.txt")?).ok()?);
    Some(Fixture {
        w: engine::boot(&sav, 1),
        rules,
        events,
    })
}

#[test]
fn treasuries_boot_from_the_civ_blocks() {
    let Some(f) = fallrome() else {
        eprintln!("skipping: CIVTOT_HOME/FallRome not present");
        return;
    };
    // barbarians, WRE … Huns as stored in ROMFALL.scn
    assert_eq!(f.w.treasury, [4050, 10000, 200, 100, 100, 200, 10000, 208]);
}

#[test]
fn fallrome_events_change_the_world() {
    let Some(Fixture {
        mut w,
        rules,
        mut events,
    }) = fallrome()
    else {
        eprintln!("skipping: CIVTOT_HOME/FallRome not present");
        return;
    };
    // SCENARIOLOADED: music only
    let out = w.fire_event(&rules, &mut events, "SCENARIOLOADED", &Ctx::default());
    assert!(out.iter().all(|(_, a)| *a == Applied::NoState), "{out:?}");

    // A West Roman unit kills a Merchant: +50 gold
    let merchant = Ctx {
        unit: Some("Merchant".into()),
        attacker: Some("West Romans".into()),
        defender: Some("Vandals".into()),
        ..Default::default()
    };
    let out = w.fire_event(&rules, &mut events, "UNITKILLED", &merchant);
    assert!(out.contains(&(
        Effect::ChangeMoney {
            receiver: "West Romans".into(),
            amount: 50
        },
        Applied::Money {
            civ: 1,
            treasury: 10050
        }
    )));
    assert_eq!(w.treasury[1], 10050);

    // Theodoric I dies: one veteran Theodoric II for the Visigoths at the
    // first valid location
    let before = w.units.len();
    let king = Ctx {
        unit: Some("Theodoric I".into()),
        attacker: Some("West Romans".into()),
        defender: Some("Visigoths".into()),
        ..Default::default()
    };
    let out = w.fire_event(&rules, &mut events, "UNITKILLED", &king);
    let created: Vec<_> = out
        .iter()
        .filter_map(|(_, a)| match a {
            Applied::Created { first, count, at } => Some((*first, *count, *at)),
            _ => None,
        })
        .collect();
    assert_eq!(created, [(before, 1, (24, 60))], "{out:?}");
    let u = &w.units[before];
    assert_eq!(
        rules.unit_names()[u.type_id as usize].trim(),
        "Theodoric II"
    );
    assert_eq!((u.owner, u.veteran), (5, true));
    // JUSTONCE
    let again = w.fire_event(&rules, &mut events, "UNITKILLED", &king);
    assert!(again.is_empty());
    assert_eq!(w.units.len(), before + 1);

    // Tyras taken from the Huns: GIVETECHNOLOGY receiver=TRIGGERATTACKER
    // gives the attacker advance 99 ("Mixing") through the shared grant (#327).
    let tyras = Ctx {
        attacker: Some("Byzantines".into()),
        defender: Some("Huns".into()),
        city: Some("Tyras".into()),
        ..Default::default()
    };
    let byz = w.civ_by_name("Byzantines").unwrap();
    let knows = |w: &engine::WorldState| w.techs[byz as usize][99 / 8] & (1 << (99 % 8)) != 0;
    assert!(!knows(&w));
    let out = w.fire_event(&rules, &mut events, "CITYTAKEN", &tyras);
    assert!(
        out.iter().any(
            |(e, a)| matches!(e, Effect::GiveTechnology { technology: 99, .. })
                && *a
                    == Applied::Advance {
                        civ: byz,
                        advance: 99
                    }
        ),
        "{out:?}"
    );
    assert!(knows(&w));
}

/// #866: the shipped events that name any unit or any city, and nothing else, by their own word.
/// Every one of Midgard's nine and of Roman Civil Wars' twenty-one is met by a fitting happening.
#[test]
fn shipped_events_of_any_unit_and_any_city_are_met() {
    let Some(home) = std::env::var_os("CIVTOT_HOME").map(std::path::PathBuf::from) else {
        eprintln!("skipping: CIVTOT_HOME not set");
        return;
    };
    // Counted in the files; one of Midgard's nine waits three turns (DELAY).
    for (dir, trigger, place, wildcard, events, texts, units) in [
        ("Midgard", "UNITKILLED", "unit", "anyunit", 9, 8, 0),
        (
            "Scenario/Roman Civil Wars",
            "CITYTAKEN",
            "city",
            "anycity",
            21,
            1,
            19,
        ),
    ] {
        let Ok(raw) = std::fs::read(home.join(dir).join("Events.txt")) else {
            eprintln!("skipping: {dir} not installed");
            continue;
        };
        let mut file = tot_kit::parse_events(&tot_kit::latin1(&raw)).unwrap();
        file.events.retain(|e| {
            e.trigger.keyword == trigger
                && e.trigger
                    .param(place)
                    .and_then(|v| v.word())
                    .is_some_and(|w| w.trim().eq_ignore_ascii_case(wildcard))
        });
        assert_eq!(file.events.len(), events, "{dir}");
        let (mut told, mut made) = (0, 0);
        for e in &file.events {
            let mut one = file.clone();
            // The first half alone: its partner after @AND is another trigger's matter.
            one.events = vec![tot_kit::Event {
                and: None,
                ..e.clone()
            }];
            let party = |k: &str| match e.trigger.param(k).and_then(|v| v.word()) {
                Some(w) if !w.trim().eq_ignore_ascii_case("anybody") => Some(w.to_string()),
                _ => Some("Somebody Else".into()),
            };
            let ctx = Ctx {
                unit: Some("Any Old Unit".into()),
                city: Some("Any Old Town".into()),
                attacker: party("attacker"),
                defender: party("defender"),
                ..Default::default()
            };
            let mut engine = EventEngine::new(one);
            let effects = engine.fire(trigger, &ctx);
            told += effects
                .iter()
                .filter(|e| matches!(e, Effect::Text { .. }))
                .count();
            made += effects
                .iter()
                .filter(|e| matches!(e, Effect::CreateUnit { .. }))
                .count();
        }
        assert_eq!((told, made), (texts, units), "{dir}");
    }
}

/// #328: Roman Civil Wars' flags. Each Gaulish city lost sets one
/// continuous Gaul flag; the turn-start CHECKFLAG pass gives the Gauls
/// advance 33 once six of the thirteen are set (Threshold=6).
#[test]
fn roman_civil_wars_gaul_flags_reach_the_threshold() {
    let Some(home) = std::env::var_os("CIVTOT_HOME").map(std::path::PathBuf::from) else {
        eprintln!("skipping: CIVTOT_HOME not set");
        return;
    };
    let dir = home.join("Scenario/Roman Civil Wars");
    let Ok(sav) = tot_kit::parse_sav_file(&dir.join("RomCivWars.SCN")) else {
        eprintln!("skipping: Roman Civil Wars not installed");
        return;
    };
    let read = |f: &str| tot_kit::latin1(&std::fs::read(dir.join(f)).unwrap());
    let rules = tot_kit::parse_rules(&read("Rules.txt"));
    let file = tot_kit::parse_events(&read("Events.txt")).unwrap();
    assert!(file.init_flags);
    // Cities whose loss by the Gauls sets a flag, in file order.
    let cities: Vec<String> = file
        .events
        .iter()
        .filter(|e| {
            e.trigger.keyword == "CITYTAKEN"
                && e.trigger.param("defender").and_then(|v| v.word()) == Some("Gauls")
                && e.actions.iter().any(|a| {
                    a.keyword == "FLAG" && a.param("state").and_then(|v| v.word()) == Some("on")
                })
        })
        .filter_map(|e| {
            e.trigger
                .param("city")
                .and_then(|v| v.word())
                .map(String::from)
        })
        .collect();
    assert!(cities.len() >= 6, "{cities:?}");
    let mut w = engine::boot(&sav, 1);
    let gauls = w.civ_by_name("Gauls").expect("Gauls civ");
    let mut events = EventEngine::new(file);
    let turn = Ctx {
        turn: Some(i32::from(w.turn) + 1),
        ..Default::default()
    };
    let gives_33 = |effects: &[Effect]| {
        effects.iter().any(|e| {
            matches!(e, Effect::GiveTechnology { receiver, technology: 33 } if receiver == "Gauls")
        })
    };
    let mut never = |_| false;
    for (n, city) in cities.iter().take(6).enumerate() {
        let ctx = Ctx {
            attacker: Some("Roman Senate".into()),
            defender: Some("Gauls".into()),
            city: Some(city.clone()),
            ..Default::default()
        };
        w.fire_event(&rules, &mut events, "CITYTAKEN", &ctx);
        assert_eq!(
            events.flags[usize::from(gauls)].count_ones() as usize,
            n + 1
        );
        events.civ_names = w.event_civ_names();
        let fx = start(&mut events, &turn, &mut never);
        assert_eq!(gives_33(&fx), n == 5, "after {} captures: {fx:?}", n + 1);
        if n == 5 {
            let applied = w.apply_effects(&rules, &fx);
            assert!(
                applied.contains(&Applied::Advance {
                    civ: gauls,
                    advance: 33
                }),
                "{applied:?}"
            );
        }
    }
    // Continuous flags survive the pass; JUSTONCE keeps the gift single.
    assert_eq!(events.flags[usize::from(gauls)].count_ones(), 6);
    assert!(!gives_33(&start(&mut events, &turn, &mut never)));
}

fn start(eng: &mut EventEngine, ctx: &Ctx, roll: &mut dyn FnMut(i32) -> bool) -> Vec<Effect> {
    eng.turn_start(ctx, roll, &|_, _| false, &|_| 0)
}

/// #328: AE 1200 BC's turn events. Turn 45 floods (128,60) to terrain 2
/// (CHANGETERRAIN over a one-tile maprect), and the every-turn
/// MAKEAGGRESSION keeps the Hittites at war with the Egyptians.
#[test]
fn ae_1200bc_floods_and_declares_war() {
    let Some(home) = std::env::var_os("CIVTOT_HOME").map(std::path::PathBuf::from) else {
        eprintln!("skipping: CIVTOT_HOME not set");
        return;
    };
    let dir = home.join("Scenario/ToT_AE-1200BC");
    let Ok(sav) = tot_kit::parse_sav_file(&dir.join("ae-1200b.scn")) else {
        eprintln!("skipping: AE 1200 BC not installed");
        return;
    };
    let read = |f: &str| tot_kit::latin1(&std::fs::read(dir.join(f)).unwrap());
    let rules = tot_kit::parse_rules(&read("Rules.txt"));
    let mut events = EventEngine::new(tot_kit::parse_events(&read("Events.txt")).unwrap());
    let mut w = engine::boot(&sav, 1);
    let tile = w.map.stored_index(128, 60).unwrap();
    assert_ne!(w.map.terrain[tile], 2);
    events.civ_names = w.event_civ_names();
    let (known, alive, future) = w.event_advances();
    let turn = Ctx {
        turn: Some(45),
        ..Default::default()
    };
    let fx = events.turn_start(
        &turn,
        &mut |_| false,
        &|c, a| match a {
            usize::MAX => alive[c],
            _ => known[c].get(a).copied().unwrap_or(false),
        },
        &|c| future[c],
    );
    let applied = w.apply_effects(&rules, &fx);
    assert!(
        applied
            .iter()
            .any(|a| matches!(a, Applied::Terrain { tiles: 1, .. })),
        "{applied:?}"
    );
    assert_eq!(w.map.terrain[tile], 2);
    let (hit, egy) = (
        w.civ_by_name("Hittites").unwrap() as usize,
        w.civ_by_name("Egyptians").unwrap() as usize,
    );
    assert!(applied
        .iter()
        .any(|a| matches!(a, Applied::War { who, whom, .. } if (*who as usize, *whom as usize) == (hit, egy))));
    if w.diplomacy[hit][egy] & 1 != 0 {
        assert_ne!(w.diplomacy[hit][egy] & 0x2000, 0, "at war after contact");
    }
}
