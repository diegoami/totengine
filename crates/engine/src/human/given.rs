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
