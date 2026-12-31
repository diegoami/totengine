//! What a person has been given and has given so far, for a record of the game that is written beside it, and whether the
//! game would take an order. Both only look.
use super::{Command, HumanSession, Operation};
use crate::player::{Order, OrderResult};

impl HumanSession {
    /// How many inputs the game has had, the others' moves among them.
    pub fn inputs(&self) -> usize {
        self.journal.len()
    }

    /// The inputs from this one on; `None` where the others moved.
    pub fn given(&self, from: usize) -> impl Iterator<Item = Option<Command>> + '_ {
        let rest = self.journal.get(from..).unwrap_or_default();
        rest.iter().map(|op| match op {
            Operation::Input(request) => Some(request.command),
            Operation::Advance(_) => None,
        })
    }

    /// The checksum of the board as it stands, by which two games are told apart. It says nothing about what is on it.
    pub fn board(&self) -> u64 {
        self.game.world.checksum()
    }

    /// Why the game would not take this order now, tried on a copy as [`HumanSession::submit`] tries it; the board, the
    /// dice and the log stay as they are. `None` where it would, and where nobody can tell beforehand: of the few commands
    /// that are no plain order, and in a game with scripts, which hear of an order as it is given.
    ///
    /// Only the refusal gets out, never what the order would have come to: that would tell of hidden units and of the dice.
    pub fn refusal(&self, command: Command) -> Option<&'static str> {
        let world = &self.game.world;
        if world.has_scripts() {
            return None;
        }
        let order = match command {
            Command::Move { unit, to } => Order::Move {
                unit: unit.slot,
                to,
            },
            Command::MoveSure { unit, to } => Order::MoveSure {
                unit: unit.slot,
                to,
            },
            Command::Landfall { unit, to } => Order::Landfall {
                unit: unit.slot,
                to,
            },
            Command::GoTo { unit, to } => Order::GoTo {
                unit: unit.slot,
                to,
            },
            Command::Fortify { unit } => Order::Fortify { unit: unit.slot },
            Command::Sentry { unit } => Order::Sentry { unit: unit.slot },
            Command::ClearOrders { unit } => Order::ClearOrders { unit: unit.slot },
            Command::Skip { unit } => Order::SkipUnit { unit: unit.slot },
            Command::Disband { unit } => Order::Disband { unit: unit.slot },
            Command::SetHomeCity { unit } => Order::SetHomeCity { unit: unit.slot },
            Command::Unload { unit } => Order::Unload { unit: unit.slot },
            Command::TerrainJob { unit, job } => Order::TerrainJob {
                unit: unit.slot,
                job,
            },
            Command::InciteRevolt { unit, city, choice } => Order::InciteRevolt {
                unit: unit.slot,
                city: city.slot,
                choice,
            },
            Command::Buy { city, quote } => Order::BuyProduction {
                city: city.slot,
                quote,
            },
            Command::Sell { city, quote } => Order::SellImprovement {
                city: city.slot,
                quote,
            },
            Command::Worker { city, tile } => Order::ToggleWorker {
                city: city.slot,
                tile,
            },
            Command::Rates { science, tax } => Order::SetRates { science, tax },
            Command::Production { city, item } => {
                let rules = &self.game.rules;
                match world.quote_production_change(rules, self.human, city.slot, item) {
                    Ok(quote) => Order::QuotedProduction {
                        city: city.slot,
                        quote,
                    },
                    Err(why) => return Some(why),
                }
            }
            _ => return None,
        };
        let mut events = self.game.events.clone();
        let mut copy = world.clone();
        match copy.apply_order(&self.game.rules, events.as_mut(), self.human, order) {
            OrderResult::Rejected(why) => Some(why),
            _ => None,
        }
    }
}

#[cfg(test)]
pub(super) mod tests {
    use super::super::*;
    use crate::rng::GameRng;

    pub(crate) fn game() -> HumanSession {
        let rules = tot_kit::parse_rules(concat!(
            include_str!("../../tests/fixtures/campaign-rules.txt"),
            "\n",
            include_str!("../../tests/fixtures/builtin-settings.txt")
        ));
        let config = NewGameConfig {
            civilizations: 2,
            ..Default::default()
        };
        let mut s = HumanSession::generated(config, rules, 1).unwrap();
        if let Some(Decision::Research { id, available, .. }) = s.view().decision {
            let advance = available[0];
            give(
                &mut s,
                Command::Research {
                    decision: id,
                    advance,
                },
            )
            .unwrap();
        }
        s
    }

    pub(crate) fn give(s: &mut HumanSession, command: Command) -> Result<Response, &'static str> {
        let request = Request {
            civ: 1,
            revision: s.view().revision,
            id: s.next_request_id()?,
            command,
        };
        s.submit(request)
    }

    /// What the check says is what the order meets with, for every step and some orders more; and looking changes nothing.
    #[test]
    fn a_refusal_is_known_before_the_order_is_given() {
        let s = game();
        let unit = s.view().units[0];
        let at = {
            let v = s.view();
            let u = v.observation.units.iter().find(|u| u.index == unit.slot);
            u.map(|u| (u.x, u.y)).unwrap()
        };
        let steps = [
            (1, -1),
            (2, 0),
            (1, 1),
            (0, 2),
            (-1, 1),
            (-2, 0),
            (-1, -1),
            (0, -2),
            (4, 0),
            (0, 0),
        ];
        let mut commands: Vec<Command> = steps
            .iter()
            .map(|(dx, dy)| Command::Move {
                unit,
                to: ((at.0 as i32 + dx) as u16, (at.1 as i32 + dy) as u16),
            })
            .collect();
        commands.extend([
            Command::Fortify { unit },
            Command::Sentry { unit },
            Command::Skip { unit },
            Command::Disband { unit },
            Command::SetHomeCity { unit },
            Command::Rates { science: 6, tax: 4 },
            Command::Rates {
                science: 10,
                tax: 10,
            },
            Command::TerrainJob { unit, job: 5 },
            Command::TerrainJob { unit, job: 99 },
        ]);
        let state = |s: &HumanSession| {
            let w = &s.game.world;
            let dice = (w.rng.state(), w.rng.draws(), w.combat_rng.draws());
            (s.board(), dice, s.game.log().len(), s.inputs(), s.revision)
        };
        let (mut refused, mut taken) = (0, 0);
        for command in commands {
            let before = state(&s);
            let said = s.refusal(command);
            assert_eq!(state(&s), before, "{command:?}");
            let met = give(&mut game(), command).err();
            assert_eq!(said, met, "{command:?}");
            match met {
                Some(_) => refused += 1,
                None => taken += 1,
            }
        }
        assert!(refused >= 4 && taken >= 6, "{refused} {taken}");
    }

    #[test]
    fn the_inputs_are_told_in_their_order() {
        let mut s = game();
        let unit = s.view().units[0];
        let from = s.inputs();
        give(&mut s, Command::Skip { unit }).unwrap();
        give(&mut s, Command::EndTurn).unwrap();
        while s.phase() == Phase::Opponents {
            s.advance(8);
        }
        let given: Vec<_> = s.given(from).collect();
        assert_eq!(
            given[..2],
            [Some(Command::Skip { unit }), Some(Command::EndTurn)]
        );
        assert!(given.len() > 2 && given[2..].iter().all(Option::is_none));
        assert_eq!(s.inputs(), from + given.len());
        assert_eq!(s.given(s.inputs() + 5).count(), 0);
    }
}
