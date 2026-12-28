use super::*;
use crate::human::{Command, HumanSession, Phase, Request};
use crate::player::{Observation, Order, Player};
use std::sync::{Arc, Mutex};

const RULES: &str = "@COSMIC\n3 ; road\n2 ; trireme\n2 ; food each citizen eats\n\
10 ; rows in food box\n10 ; rows in shield box\n1 ; settlers eat (low)\n2 ; settlers eat (high)\n\
@UNITS\nSettlers, nil, 0, 1., 0, 0a, 1d, 1h, 1f, 3, 0, 5, nil, 000000000000000\n\
Warriors, nil, 0, 1., 0, 1a, 1d, 1h, 1f, 1, 0, 1, nil, 000000000000000\n\
@TERRAIN\nDesert, 1, 1, 0, 1, 0\nGrassland, 1, 1, 2, 0, 0\n";

/// Notes its civ and ends its turn.
struct Caller(u8, Arc<Mutex<Vec<u8>>>);

impl Player for Caller {
    fn fresh(&self) -> Box<dyn Player> {
        Box::new(Caller(self.0, self.1.clone()))
    }
    fn act(&mut self, _: &Observation) -> Order {
        self.1.lock().unwrap().push(self.0);
        Order::EndTurn
    }
}

/// The civs 1 and 2 of the little save, whose file names `about`; and who is called up.
fn game(about: u8) -> (Game, Arc<Mutex<Vec<u8>>>) {
    let save = crate::tests_support::synthetic_save_bytes();
    let mut game = Game::new("t.sav", &save, 5, tot_kit::parse_rules(RULES), None).unwrap();
    (game.opening, game.about, game.world.human_mask) = (true, about, 0);
    let calls = Arc::default();
    for civ in [1, 2] {
        assert!(game.world.civ_alive(civ));
        game.players[usize::from(civ)] = Some(Box::new(Caller(civ, Arc::clone(&calls))));
    }
    (game, calls)
}

/// The first round begins with the civ, and the next one is whole.
#[test]
fn the_civs_before_the_player_wait_a_round() {
    for (asks, called) in [(true, [2, 1, 2].as_slice()), (false, &[1, 2, 1, 2])] {
        let (mut game, calls) = game(2);
        if asks {
            game.correct(2, PLAYER_BEGINS).unwrap();
        }
        game.play_turn();
        game.play_turn();
        assert_eq!(*calls.lock().unwrap(), called);
    }
}

/// A person begins, whomever the file names; without one it is the civ of the file, if it lives. Where nobody would move
/// before, or the scenario has begun, there is nothing to correct.
#[test]
fn who_begins() {
    let begins = |about, person: Option<u8>, opening| {
        let (mut game, _) = game(about);
        game.world.human_mask = person.map_or(0, |p| 1 << p);
        game.opening = opening;
        let asked = game.useful_corrections() & PLAYER_BEGINS != 0;
        assert_eq!(asked, game.correct(1, PLAYER_BEGINS).is_ok());
        assert_eq!(asked, game.begins != 0);
        game.begins
    };
    for (about, person, first) in [
        (1, None, 0),
        (2, None, 2),
        (2, Some(1), 0),
        (1, Some(2), 2),
        // Nobody of the file's, one who is dead, and no civ at all.
        (0, None, 0),
        (5, None, 0),
        (9, None, 0),
    ] {
        assert_eq!(begins(about, person, true), first, "{about} {person:?}");
        assert_eq!(begins(about, person, false), 0);
    }
}

/// In a person's game the turn is theirs before anybody has given an order; everybody has one in the next round, and a
/// saved game comes back the same.
#[test]
fn a_persons_game_begins_with_the_person() {
    let mut save = crate::tests_support::rail_loop_save((23, 7), (40, 32), false);
    save[660] |= 0x40;
    let rules = || {
        tot_kit::parse_rules(&format!(
            "{}\n{}",
            include_str!("../../tests/fixtures/campaign-rules.txt"),
            include_str!("../../tests/fixtures/builtin-settings.txt")
        ))
    };
    let policy = crate::campaign::AiPolicy::BuiltIn1;
    for asks in [true, false] {
        let mut s = HumanSession::scenario("t.scn", &save, rules(), None, 2, policy, 9).unwrap();
        let without = if asks { 0 } else { PLAYER_BEGINS };
        s.ask_corrections_but(without).unwrap();
        let orders = |s: &HumanSession| {
            let log = s.order_log();
            let of = |civ: &str| {
                log.lines()
                    .filter(|l| l.split(' ').nth(3) == Some(civ) && l.starts_with("T "))
                    .count()
            };
            (of("1") > 0, of("2") > 0)
        };
        while s.phase() == Phase::Opponents {
            s.advance(1);
        }
        assert_eq!(s.phase(), Phase::Human);
        assert_eq!((s.view().observation.turn, orders(&s)), (1, (!asks, false)));
        let request = Request {
            civ: 2,
            revision: s.view().revision,
            id: s.next_request_id().unwrap(),
            command: Command::EndTurn,
        };
        s.submit(request).unwrap();
        while s.phase() == Phase::Opponents {
            s.advance(1);
        }
        assert_eq!((s.view().observation.turn, orders(&s)), (2, (true, true)));
        let text = s.checkpoint("x");
        let again = HumanSession::restore_with(rules(), "x", &text, Some((&save, None))).unwrap();
        assert_eq!(again.checkpoint("x"), text);
    }
}
