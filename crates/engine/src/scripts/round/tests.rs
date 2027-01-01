//! When each civ's cities are worked, with [`CITIES_FIRST`] and without.
use super::CITIES_FIRST;
use crate::campaign::AiPolicy;
use crate::events::EventEngine;
use crate::first_round::PLAYER_BEGINS;
use crate::human::difficulty_tests::{Files, RESOURCES};
use crate::human::{Command, Decision, HumanSession, Phase, Request, ScenarioStart};
use crate::lineup::LineUp;
use crate::turn::WORKED;
use tot_kit::Rules;

fn rules() -> Rules {
    tot_kit::parse_rules(&format!(
        "{}\n{}",
        include_str!("../../../tests/fixtures/campaign-rules.txt"),
        include_str!("../../../tests/fixtures/builtin-settings.txt")
    ))
}

/// The little save as a scenario's file, with this Maximum Turns: the civs 1 and 2 have cities. It begins on turn 1.
fn file(limit: i16) -> Vec<u8> {
    let mut bytes = crate::tests_support::synthetic_save_bytes();
    bytes[660] = 0x50;
    bytes.extend([0; 1453 + 60]);
    let mut parameters = [0; 100];
    parameters[88..90].copy_from_slice(&limit.to_le_bytes());
    bytes.extend(parameters);
    bytes
}

/// An event that pays the first civ on this turn.
fn pay(turn: i16) -> Option<EventEngine> {
    let text = format!(
        "@IF\nTURN\nturn={turn}\n@THEN\nCHANGEMONEY\nreceiver=Testers\namount=1000\n@ENDIF\n"
    );
    Some(EventEngine::new(tot_kit::parse_events(&text).unwrap()))
}

fn send(s: &mut HumanSession, command: Command) {
    let request = Request {
        civ: s.view().observation.civ,
        revision: s.view().revision,
        id: s.next_request_id().unwrap(),
        command,
    };
    s.submit(request).unwrap();
}

/// Who has been worked since the last time, and on which turn.
fn worked() -> Vec<(i16, u8)> {
    let all = WORKED.take();
    all.into_iter().map(|(turn, civ, _)| (turn, civ)).collect()
}

fn begin(save: &[u8], events: Option<EventEngine>, human: u8, asks: u64) -> HumanSession {
    let policy = AiPolicy::AiV1;
    WORKED.take();
    let mut s = HumanSession::scenario("t.scn", save, rules(), events, human, policy, 9).unwrap();
    s.ask_corrections_but(!asks).unwrap();
    s
}

/// Until the person has the turn again, or the game is over.
fn end_turn(s: &mut HumanSession) {
    if let Some(Decision::Research { id, available, .. }) = s.view().decision {
        let advance = available[0];
        send(
            s,
            Command::Research {
                decision: id,
                advance,
            },
        );
    }
    let turn = s.view().observation.turn;
    send(s, Command::EndTurn);
    loop {
        while s.phase() == Phase::Opponents {
            s.advance(1000);
        }
        // An emissary in the middle of the round is sent away.
        match s.view().decision {
            Some(Decision::Emissary { id, .. }) if s.view().observation.turn == turn => {
                let (decision, yes) = (id, false);
                send(s, Command::AnswerEmissary { decision, yes });
            }
            _ => break,
        }
    }
}

/// The events of the first turn, then the person's cities, then the first orders; from then on each civ at its own start,
/// the barbarians first. Without the correction all are worked at the round's end.
#[test]
fn the_events_then_the_cities_then_the_orders() {
    let save = file(0);
    let mut s = begin(&save, pay(1), 1, CITIES_FIRST);
    assert_eq!(worked(), [], "the events have not run yet");
    let before = s.view().observation.treasury;
    send(&mut s, Command::OpeningEvents);
    assert_eq!(WORKED.take(), [(1, 1, before + 1000)]);
    end_turn(&mut s);
    assert_eq!(worked(), [(1, 2), (2, 0), (2, 1)]);
    end_turn(&mut s);
    assert_eq!(worked(), [(2, 2), (3, 0), (3, 1)]);

    // Without events there is nothing to wait for.
    begin(&save, None, 1, CITIES_FIRST);
    assert_eq!(worked(), [(1, 1)]);

    let mut s = begin(&save, pay(1), 1, 0);
    send(&mut s, Command::OpeningEvents);
    assert_eq!(worked(), []);
    end_turn(&mut s);
    assert_eq!(worked(), (0..8).map(|civ| (1, civ)).collect::<Vec<_>>());
}

/// A civ before the player has no turn in the first round, and its cities no work.
#[test]
fn the_civs_before_the_player_are_not_worked() {
    let mut s = begin(&file(0), pay(9), 2, CITIES_FIRST | PLAYER_BEGINS);
    if s.may_run_opening_events() {
        send(&mut s, Command::OpeningEvents);
    }
    while s.phase() == Phase::Opponents {
        s.advance(1);
    }
    assert_eq!(worked(), [(1, 2)]);
    end_turn(&mut s);
    assert_eq!(worked(), [(2, 0), (2, 1), (2, 2)]);
}

/// Before the deadline nothing follows the last orders, and the game says so.
#[test]
fn the_last_orders_bring_no_more_work() {
    for (asks, last) in [
        (CITIES_FIRST, vec![(1, 2)]),
        (0, (0..8).map(|c| (1, c)).collect()),
    ] {
        let mut s = begin(&file(2), None, 1, asks);
        worked();
        assert_eq!(s.cities_work_again(), asks == 0);
        // A city that has nothing left to eat: nobody warns of what will not come.
        let c = &mut s.game_mut().world.cities[0];
        (c.city_id, c.x, c.y) = (77, 2, 2);
        (c.size, c.food_box, c.worked) = (9, 0, 0);
        assert_eq!(s.city_warnings().is_empty(), asks != 0);
        worked();
        send(&mut s, Command::EndTurn);
        let mut seen = Vec::new();
        while s.deadline().is_none() {
            seen.extend(worked());
            s.advance(1);
        }
        seen.extend(worked().into_iter().filter(|w| w.0 == 1));
        assert_eq!(seen, last);
        assert_eq!(s.deadline().unwrap().turn, 2);
    }
    assert!(begin(&file(3), None, 1, CITIES_FIRST).cities_work_again());
    assert!(begin(&file(0), None, 1, CITIES_FIRST).cities_work_again());
}

/// A game saved at the first orders comes back with its cities worked once.
#[test]
fn a_save_at_the_first_orders_is_not_worked_twice() {
    let save = file(0);
    let mut s = begin(&save, pay(1), 1, CITIES_FIRST);
    send(&mut s, Command::OpeningEvents);
    let (text, gold) = (s.checkpoint("x"), s.view().observation.treasury);
    worked();
    let source = Some((save.as_slice(), pay(1)));
    let mut again = HumanSession::restore_with(rules(), "x", &text, source).unwrap();
    assert_eq!(worked(), [(1, 1)]);
    assert_eq!(again.view().observation.treasury, gold);
    assert_eq!(again.checkpoint("x"), text);
    end_turn(&mut again);
    end_turn(&mut s);
    assert_eq!(again.checkpoint("x"), s.checkpoint("x"));
}

/// A turn that goes on from a save of the original has had its work; whoever comes later has it at their own start.
#[test]
fn a_resumed_turn_is_not_worked_again() {
    let save = crate::tests_support::rail_loop_save((23, 7), (40, 32), true);
    let mut s = begin(&save, None, 1, CITIES_FIRST);
    assert_eq!(s.corrections_in_force(), CITIES_FIRST);
    assert_eq!(worked(), []);
    end_turn(&mut s);
    assert_eq!(worked(), [(1, 2), (2, 0), (2, 1)]);
}

/// Whoever plays the others, one computer player for all or another in each seat, the cities of each are worked once a round,
/// at the civ's own turn: The Fall of Rome.
#[test]
fn a_mixed_line_up_is_worked_in_the_same_order() {
    let Some(f) = Files::of("FallRome/ROMFALL.scn") else {
        return;
    };
    let mixed = LineUp::from(AiPolicy::OriginalUnits1)
        .with(2, AiPolicy::BuiltIn2)
        .with(4, AiPolicy::AiV1)
        .with(6, AiPolicy::BuiltIn1);
    for seats in [mixed, AiPolicy::OriginalUnits1.into()] {
        WORKED.take();
        let start = ScenarioStart::default();
        let mut s = HumanSession::scenario_begun(f.input(), 1, seats, 7, RESOURCES, start).unwrap();
        s.ask_corrections_but(!CITIES_FIRST).unwrap();
        if s.may_run_opening_events() {
            send(&mut s, Command::OpeningEvents);
        }
        let first = s.view().observation.turn;
        assert_eq!(worked(), [(first, 1)]);
        for turn in first..first + 2 {
            end_turn(&mut s);
            let round = (2..8)
                .map(|civ| (turn, civ))
                .chain([(turn + 1, 0), (turn + 1, 1)]);
            assert_eq!(worked(), round.collect::<Vec<_>>(), "{seats:?}");
        }
    }
}

/// Who heals as the turn begins has the moves of the state it is in then, in both orders of a round.
#[test]
fn the_healed_have_their_moves() {
    // The Runners have three moves.
    let text = include_str!("../../../tests/fixtures/campaign-rules.txt");
    let text = text.replace("Runners, nil, 0, 1.,", "Runners, nil, 0, 3.,");
    let others = include_str!("../../../tests/fixtures/builtin-settings.txt");
    let (rules, swift) = (tot_kit::parse_rules(&format!("{text}\n{others}")), 1);
    let moves = |asks: u64| {
        let save = file(0);
        let policy = AiPolicy::AiV1;
        let mut s =
            HumanSession::scenario("t.scn", &save, rules.clone(), None, 1, policy, 9).unwrap();
        s.ask_corrections_but(!asks).unwrap();
        let world = &mut s.game_mut().world;
        world.game_flags |= crate::combat::GAME_FLAG_PERSISTENT_DAMAGE;
        let unit = world.units.iter().position(|u| u.owner == 1).unwrap();
        // It has a home that keeps it.
        let home = &mut world.cities[0];
        (home.city_id, home.x, home.y, home.size) = (77, 2, 2, 5);
        world.units[unit].home = 0;
        world.map.terrain.fill(1);
        let hits = rules.unit_hits(swift).unwrap() as u8 * 10;
        let hurt = hits / 10 * 7;
        (world.units[unit].type_id, world.units[unit].damage) = (swift as u8, hurt);
        let before = world.movement_allowance(&rules, swift, 1, hurt);
        end_turn(&mut s);
        let world = &s.game_mut().world;
        let u = &world.units[unit];
        assert_eq!((u.owner, usize::from(u.type_id)), (1, swift));
        let whole = world.movement_allowance(&rules, swift, 1, u.damage);
        assert!(
            u.damage < hurt && whole > before,
            "{asks} turn {} {u:?} {whole} {before} hits {hits}",
            world.turn
        );
        assert_eq!(u.moves_left, whole);
        whole
    };
    assert_eq!(moves(CITIES_FIRST), moves(0));
}
