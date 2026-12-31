//! The original's AI and a person's troops near its cities (`native_ai::parley::troops`), in a session.
use super::*;
use crate::campaign::AiPolicy;
use crate::native_ai::parley::troops::TROOPS;
use crate::native_ai::tests::{config, rules_text};

const PEACE: u32 = 0x5;
/// The type that [`rules`] makes a Diplomat.
const ENVOY: usize = 46;

fn rules() -> Rules {
    let was = "Unit 46, nil, 0, 1., 0, 1a, 2d, 1h, 1f, 2, 0, 0, no,";
    let text = rules_text();
    assert!(text.contains(was));
    let envoy = "Unit 46, nil, 0, 2., 0, 0a, 0d, 1h, 1f, 3, 0, 6, no,";
    tot_kit::parse_rules(&text.replace(was, envoy))
}

/// The person at peace with a civ, `count` units beside its city and a city of their own.
fn begin(count: usize, but: u64) -> (HumanSession, u8, Vec<usize>) {
    let policy = AiPolicy::OriginalUnits1;
    let mut s = HumanSession::generated_with_policy(config(3), rules(), 1, policy).unwrap();
    s.ask_corrections_but(but).unwrap();
    // The others have come to know themselves.
    play(&mut s, 12, true);
    let mut found = None;
    s.edit_world_for_tests(|w, rules| {
        let own = |c: &crate::City| c.city_id != 0 && c.owner == 1;
        assert!(w.cities.iter().any(own));
        let (civ, at) = (w.cities.iter())
            .find(|c| c.city_id != 0 && c.owner > 1)
            .map(|c| (c.owner as u8, (c.x, c.y)))
            .unwrap();
        for unit in 0..w.units.len() {
            if w.units[unit].id != 0 && w.units[unit].owner == 1 {
                w.remove_land_unit(unit);
            }
        }
        let beside = crate::movement::NEIGHBOURS.iter().find_map(|&(dx, dy)| {
            let to = w.offset_tile(at.0, at.1, dx, dy)?;
            let free =
                w.map.terrain_at(to.0, to.1) != Some(10) && w.tile_stack(to.0, to.1).is_empty();
            (free && w.city_at(to.0, to.1).is_none()).then_some(to)
        });
        let beside = beside.unwrap();
        let units = (0..count).map(|_| w.spawn_unit(rules, 2, 1, beside.0, beside.1).unwrap());
        let units: Vec<usize> = units.collect();
        for (a, b) in [(1, civ), (civ, 1)] {
            w.diplomacy[usize::from(a)][usize::from(b)] = PEACE;
        }
        // Content, so that it speaks of nothing else.
        w.ai_state.attitudes[usize::from(civ)][1] = 30;
        found = Some((civ, units));
    });
    let (civ, units) = found.unwrap();
    (s, civ, units)
}

fn submit(s: &mut HumanSession, command: Command) {
    let request = Request {
        civ: 1,
        revision: s.view().revision,
        id: s.next_request_id().unwrap(),
        command,
    };
    s.submit(request).unwrap();
}

/// The person settles, answers no, and ends turns, until `turns` are over or the civ demands something of the troops.
fn play(s: &mut HumanSession, turns: i16, settle: bool) -> Vec<&'static str> {
    let last = s.view().observation.turn + turns;
    let (mut told, mut seen) = (Vec::new(), s.view().dispatch_serial);
    loop {
        let v = s.view();
        let new = (v.dispatch_serial - seen) as usize;
        for news in &v.dispatches[v.dispatches.len() - new.min(v.dispatches.len())..] {
            if let Dispatch::Spoke { key, .. } = news {
                told.push(*key);
            }
        }
        seen = v.dispatch_serial;
        if v.observation.turn >= last {
            return told;
        }
        match s.phase() {
            Phase::Opponents => assert!(s.advance(64) > 0),
            Phase::Human => {
                let command = match v.decision {
                    Some(Decision::Emissary { key, .. }) if key.starts_with("VIOLATOR") => {
                        return told
                    }
                    Some(Decision::Emissary { id, .. }) => Command::AnswerEmissary {
                        decision: id,
                        yes: false,
                    },
                    Some(Decision::Research { id, available, .. }) => Command::Research {
                        decision: id,
                        advance: available[0],
                    },
                    Some(Decision::Founding { id, .. }) => Command::NameCity {
                        decision: id,
                        name: crate::player::CityName::new("Home").unwrap(),
                    },
                    Some(other) => panic!("{other:?}"),
                    None if settle && v.observation.cities.is_empty() => {
                        let own = |u: &&crate::Unit| u.id != 0 && u.owner == 1 && u.type_id == 0;
                        let slot = s.game.world.units.iter().position(|u| own(&u)).unwrap();
                        let id = s.game.world.units[slot].id;
                        Command::BeginFound {
                            unit: Entity { slot, id },
                        }
                    }
                    None => Command::EndTurn,
                };
                submit(s, command);
            }
            other => panic!("{other:?}"),
        }
    }
}

#[test]
fn an_army_beside_a_city_is_asked_to_leave() {
    let (mut s, civ, units) = begin(3, 0);
    let told = play(&mut s, 12, false);
    // First it warns, and in the next turn it demands.
    assert_eq!(
        told.iter().filter(|k| **k == "INTRUDER").count(),
        1,
        "{told:?}"
    );
    let Some(Decision::Emissary { id, key, about, .. }) = s.view().decision else {
        panic!("{told:?}")
    };
    assert_eq!((key, about.units), ("VIOLATOR", 3));
    let named = s.city_named(about.city.unwrap().into()).unwrap();
    assert!(!named.is_empty());
    let go = s.troops_in_question(civ);
    assert_eq!(go.len(), 3);
    assert!(go.iter().all(|u| u.home.is_some()));
    submit(
        &mut s,
        Command::AnswerEmissary {
            decision: id,
            yes: true,
        },
    );
    let w = &s.game.world;
    let homes = |w: &crate::WorldState| {
        let home = |&u: &usize| w.city_at(w.units[u].x, w.units[u].y);
        units
            .iter()
            .filter(|u| home(u).is_some_and(|c| w.cities[c].owner == 1))
            .count()
    };
    assert_eq!(
        (homes(w), w.diplomacy[1][usize::from(civ)] & 0x2004),
        (3, 4)
    );
    // Who refuses has a war.
    let (mut stay, civ, units) = begin(3, 0);
    play(&mut stay, 12, false);
    let Some(Decision::Emissary { id, .. }) = stay.view().decision else {
        panic!("no demand")
    };
    submit(
        &mut stay,
        Command::AnswerEmissary {
            decision: id,
            yes: false,
        },
    );
    let w = &stay.game.world;
    let there = units
        .iter()
        .filter(|&&u| w.units[u].id != 0 && w.city_at(w.units[u].x, w.units[u].y).is_none());
    assert_eq!(
        (there.count(), w.diplomacy[1][usize::from(civ)] & 0x2004),
        (3, 0x2000)
    );
    // Nobody speaks of them in a game that did not ask for it.
    let (mut old, ..) = begin(3, TROOPS);
    assert!(play(&mut old, 12, false)
        .iter()
        .all(|k| !k.starts_with("INTRUD")));
    let open = old.view().decision;
    assert!(!matches!(open, Some(Decision::Emissary { key, .. }) if key.starts_with("VIOL")));
}

/// A unit steps at a neighbour's lone envoy near a city of the person's: it goes home and its civ takes offence; the unit stays.
#[test]
fn an_envoy_is_sent_home() {
    for (but, sent) in [(0, true), (TROOPS, false)] {
        let (mut s, civ, units) = begin(1, but);
        let unit = units[0];
        let mut found = None;
        s.edit_world_for_tests(|w, rules| {
            let own = w.cities.iter().find(|c| c.city_id != 0 && c.owner == 1);
            let home = own.map(|c| (c.x, c.y)).unwrap();
            let id = w.units[unit].id;
            w.place_at_head(&[unit], home);
            let to = crate::movement::NEIGHBOURS.iter().find_map(|&(dx, dy)| {
                let to = w.offset_tile(home.0, home.1, dx, dy)?;
                let land = w.map.terrain_at(to.0, to.1) != Some(10);
                (land && w.tile_stack(to.0, to.1).is_empty()).then_some(to)
            });
            let to = to.unwrap();
            let kind = ENVOY;
            let envoy = w.spawn_unit(rules, kind, civ, to.0, to.1).unwrap();
            w.units[unit].moves_left = 3;
            found = Some((Entity { slot: unit, id }, envoy, kind as u8, home, to));
        });
        let (unit, envoy, kind, home, to) = found.unwrap();
        assert_eq!(s.preview_expel(unit, to), Ok(sent.then_some((civ, kind))));
        let liked = s.game.world.ai_state.attitudes[usize::from(civ)][1];
        let request = Request {
            civ: 1,
            revision: s.view().revision,
            id: s.next_request_id().unwrap(),
            command: Command::Expel { unit, to },
        };
        let result = s.submit(request).ok().and_then(|r| r.result);
        let w = &s.game.world;
        let at = |slot: usize| (w.units[slot].x, w.units[slot].y);
        let city = w.city_at(at(envoy).0, at(envoy).1);
        let gone = city.is_some_and(|c| w.cities[c].owner == u16::from(civ));
        assert_eq!(
            (gone, result == Some(OrderResult::EnvoySentHome)),
            (sent, sent)
        );
        assert_eq!((at(unit.slot), w.units[unit.slot].moves_left), (home, 3));
        let now = w.ai_state.attitudes[usize::from(civ)][1];
        assert!((liked..=liked + 3).contains(&now));
        // Peace holds.
        assert_eq!(w.diplomacy[1][usize::from(civ)] & 0x2004, 4);
    }
}

/// In a game with several kinds of players only the civs of the original's AI speak, whatever stands near the others' cities,
/// and only their envoys can be sent home.
#[test]
fn another_bots_civ_says_nothing_of_troops() {
    let (mut s, civ, _) = begin(3, 0);
    for anothers in [false, true] {
        s.edit_world_for_tests(|w, rules| {
            let mut w = w.clone();
            if anothers {
                let ai = w.native_ai.as_mut().unwrap();
                (ai.civs, ai.others) = (ai.civs & !(1 << civ), 1 << civ);
            }
            let mut before = w.clone();
            w.relations_step(rules, civ);
            let waiting = &w.native_ai.as_ref().unwrap().waiting;
            let speaks = |m: &crate::native_ai::parley::Meeting| {
                matches!(m.cause, crate::native_ai::parley::Cause::Address { .. })
            };
            assert_eq!(waiting.iter().any(speaks), !anothers, "{waiting:?}");
            // Its mood still moves, as in a game without this rule.
            if anothers {
                assert_eq!(w.clone().count_troops(rules, civ, 1).units, 3);
                before.corrections &= !TROOPS;
                let was = before.ai_state.attitudes[usize::from(civ)][1];
                before.relations_step(rules, civ);
                let mood = before.ai_state.attitudes[usize::from(civ)][1];
                assert_ne!(mood, was);
                assert_eq!(w.ai_state.attitudes[usize::from(civ)][1], mood);
            }
        });
    }
}
