//! The moment a scenario's deadline is reached (#890).
//!
//! **What the original does** (`tools/scenario_deadline_order_check.py`, its main loop in one piece
//! from `0x4743b8`): the round close counts the turn up; the date test `0x473e70` looks whether the
//! number is the scenario's Maximum Turns; if so, score, rating and Hall of Fame follow at once
//! (`0x4740f9`); **only then** the events of the new turn run, and play goes on into them. An `ENDGAME`
//! of the same turn therefore comes after the deadline and does not hide it.
//!
//! **What this does.** It keeps the board of that moment. Nothing is scored, nobody is declared the winner and
//! nothing ends: that is for whoever adjudicates (#856), at any time later, from
//! [`Deadline::board`]. No world state changes and no log line is written; a replay reaches the same
//! deadline again. A game without a limit never has one.

use crate::player::Game;
use crate::victory::{date_step, DateStep};
use crate::WorldState;

/// A scenario's deadline as it was reached.
#[derive(Debug, Clone)]
pub struct Deadline {
    /// The turn number that is the scenario's limit. No event of this turn has run.
    pub turn: i16,
    /// The board at that moment.
    pub board: Box<WorldState>,
}

impl Game {
    /// Called between the new turn number and the new turn's events.
    pub(crate) fn look_at_deadline(&mut self) {
        let w = &self.world;
        let Some(limit) = w.scenario_limit() else {
            return;
        };
        // A game whose end has been announced (flag 2, as a save may bring it) has no deadline left.
        let flags = w.research_settings.flags;
        if date_step(flags, 0, limit, w.turn, w.year) == DateStep::ScenarioEnd {
            self.deadline = Some(Deadline {
                turn: w.turn,
                board: Box::new(w.clone()),
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::events::EventEngine;
    use crate::human::{Command, Decision, HumanSession, Request};

    fn rules() -> tot_kit::Rules {
        tot_kit::parse_rules(&format!(
            "{}\n{}",
            include_str!("../tests/fixtures/campaign-rules.txt"),
            include_str!("../tests/fixtures/builtin-settings.txt")
        ))
    }

    /// The synthetic save as a scenario file with this Maximum Turns.
    fn scenario(limit: i16) -> Vec<u8> {
        let mut bytes = crate::tests_support::synthetic_save_bytes();
        bytes[660] = 0x50;
        bytes.extend([0; 1453 + 60]);
        let mut parameters = [0; 100];
        parameters[88..90].copy_from_slice(&limit.to_le_bytes());
        bytes.extend(parameters);
        bytes
    }

    fn session(save: &[u8], text: &str) -> HumanSession {
        let events = EventEngine::new(tot_kit::parse_events(text).unwrap());
        let policy = crate::campaign::AiPolicy::AiV1;
        HumanSession::scenario("d.scn", save, rules(), Some(events), 1, policy, 9).unwrap()
    }

    fn send(s: &mut HumanSession, command: Command) {
        let id = s.next_request_id().unwrap();
        let revision = s.view().revision;
        s.submit(Request {
            civ: 1,
            revision,
            id,
            command,
        })
        .unwrap();
    }

    fn end_turn(s: &mut HumanSession) {
        if let Some(Decision::Research { id, available, .. }) = s.view().decision {
            let advance = available[0];
            let decision = id;
            send(s, Command::Research { decision, advance });
        }
        send(s, Command::EndTurn);
        for _ in 0..100 {
            s.advance(1000);
        }
    }

    fn pay(trigger: &str, gold: i32, more: &str) -> String {
        format!(
            "@IF\n{trigger}\n@THEN\nCHANGEMONEY\nreceiver=Testers\namount={gold}\n{more}@ENDIF\n"
        )
    }

    /// The issue's fixture: a deadline and a TURN, a RANDOMTURN and an ENDGAME on one turn.
    #[test]
    fn the_deadline_is_seen_before_the_events_of_its_turn() {
        let turn = tot_kit::parse_sav(&scenario(0)).unwrap().turn;
        let next = format!("TURN\nturn={}", turn + 1);
        let end = "ENDGAME\nendscreens=yes\n";
        for (text, ends) in [
            (pay(&next, 1000, ""), false),
            (pay("RANDOMTURN\ndenominator=1", 1000, ""), false),
            (pay(&next, 1000, end), true),
        ] {
            let save = scenario(turn + 1);
            let mut s = session(&save, &text);
            assert!(s.deadline().is_none());
            let start = s.checkpoint("d");
            end_turn(&mut s);
            let deadline = s
                .deadline()
                .unwrap_or_else(|| panic!("no deadline: {text}"));
            assert_eq!((deadline.turn, deadline.board.turn), (turn + 1, turn + 1));
            // The event has paid since, and may have ended the game; the kept board knows nothing of it.
            let then = deadline.board.treasury[1];
            assert_eq!(s.view().observation.treasury, then + 1000, "{text}");
            assert!(deadline.board.game_over.is_none());
            assert_eq!(s.view().phase == crate::human::Phase::GameOver, ends);
            // A replay reaches it again.
            let events = Some(EventEngine::new(tot_kit::parse_events(&text).unwrap()));
            let checkpoint = s.checkpoint("d");
            let back = HumanSession::restore_with(rules(), "d", &checkpoint, Some((&save, events)))
                .unwrap();
            let again = back.deadline().unwrap();
            assert_eq!(again.board.checksum(), deadline.board.checksum());
            // Without a limit, or before it, there is none, and the game goes the same way.
            for limit in [0, turn + 2, turn] {
                let mut plain = session(&scenario(limit), &text);
                end_turn(&mut plain);
                assert!(plain.deadline().is_none(), "{limit}");
                assert_eq!(plain.view().observation, s.view().observation, "{limit}");
            }
            assert!(!start.contains("deadline") && !checkpoint.contains("deadline"));
        }
    }

    /// Every case of `tools/scenario_deadline_order_check.py`.
    #[test]
    fn native_scenario_deadline_order_vectors() {
        let civs = ["Reds", "Blues", "Greens", "Four", "Five", "Six", "Seven"];
        let (mut reached, mut ended) = (0, 0);
        for line in include_str!("../../../docs/evidence/scenario-deadline-order-vectors.txt")
            .lines()
            .filter(|l| !l.starts_with('#'))
        {
            let f: Vec<&str> = line.split('\t').collect();
            let text = f[3].trim_matches('"').replace("\\n", "\n");
            let mut s = session(&scenario(f[1].parse().unwrap()), &text);
            let game = s.game_mut();
            let w = &mut game.world;
            let (civ, unit) = (w.civs[0].clone(), w.units[0].clone());
            w.civs = (1..8u8)
                .map(|id| {
                    let mut c = civ.clone();
                    (c.id, c.plural) = (id, civs[usize::from(id) - 1].into());
                    c
                })
                .collect();
            w.units = (1..8u8)
                .map(|owner| {
                    let mut u = unit.clone();
                    (u.owner, u.id) = (owner, 100 + u32::from(owner));
                    u
                })
                .collect();
            w.treasury = [1000; 8];
            w.turn = f[0].parse().unwrap();
            w.advance_turn();
            w.combat_rng = crate::combat::CrtRand::new(f[2].parse().unwrap());
            let events = tot_kit::parse_events(&text).unwrap();
            game.events = Some(EventEngine::new(events));
            game.look_at_deadline();
            let board = game.deadline.as_ref().map(|d| (d.turn, d.board.treasury));
            let due = f[4] == "1";
            assert_eq!(
                board,
                due.then(|| (f[1].parse().unwrap(), [1000; 8])),
                "{line}"
            );
            game.world
                .round_events(&game.rules, game.events.as_mut().unwrap(), false);
            let gold: Vec<String> = game.world.treasury[1..]
                .iter()
                .map(i32::to_string)
                .collect();
            assert_eq!(gold.join(","), f[5], "{line}");
            assert_eq!(game.world.combat_rng.state().to_string(), f[6], "{line}");
            assert_eq!(game.world.game_over.is_some(), f[7] == "1", "{line}");
            reached += usize::from(due);
            ended += usize::from(due && f[7] == "1");
        }
        assert!(reached > 400 && ended > 100, "{reached} {ended}");
    }
}
