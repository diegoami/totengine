//! Somebody in the person's seat: `builtin-1`'s orders given as a person's commands, and the questions
//! answered. For games that are to last, not for good play.
use engine::ai::BuiltInAi;
use engine::human::{Command, Decision, HumanSession, HumanView, Phase, Request};
use engine::player::{CityName, Order, Player};
use tot_kit::Rules;

pub struct Pilot {
    ai: BuiltInAi,
    /// What it says to an emissary's question.
    pub answer: fn(&str, u64) -> bool,
    /// Every question asked, with the answer.
    pub asked: Vec<(&'static str, bool)>,
    /// Go on without orders of its own.
    pub idle: bool,
}

pub fn send(s: &mut HumanSession, command: Command) -> Result<(), &'static str> {
    let civ = s.view().observation.civ;
    let request = Request {
        civ,
        revision: s.view().revision,
        id: s.next_request_id()?,
        command,
    };
    s.submit(request).map(|_| ())
}

impl Pilot {
    pub fn new(rules: &Rules, civ: u8, answer: fn(&str, u64) -> bool) -> Self {
        Pilot {
            ai: BuiltInAi::new(rules, 77, civ).unwrap(),
            answer,
            asked: Vec::new(),
            idle: false,
        }
    }

    /// The reply to an open question, if there is one.
    pub fn reply(&mut self, v: &HumanView) -> Option<Command> {
        Some(match v.decision.clone()? {
            Decision::Research { id, available, .. } => Command::Research {
                decision: id,
                advance: available[0],
            },
            Decision::Government { id, eligible } => Command::Government {
                decision: id,
                government: *eligible.last().unwrap(),
            },
            Decision::Rates { id, opening, .. } => Command::ReviewRates {
                decision: id,
                tax: opening[0],
                science: opening[2],
            },
            Decision::Founding { id, .. } => Command::NameCity {
                decision: id,
                name: CityName::new(&format!("Town {id}")).unwrap(),
            },
            Decision::Emissary { id, key, .. } => {
                let yes = (self.answer)(key, id);
                self.asked.push((key, yes));
                Command::AnswerEmissary { decision: id, yes }
            }
            Decision::Audience { id, choices, .. } => Command::AnswerAudience {
                decision: id,
                choice: (id * 7 / 3) as usize % choices.len(),
            },
            Decision::ShipPart { id, open } => Command::ShipPart {
                decision: id,
                kind: open[0],
            },
            Decision::Ransom { id, .. } => Command::AnswerRansom {
                decision: id,
                pay: true,
            },
            Decision::Script { id, question } => {
                let (option, boxes) = question.first_answer();
                Command::AnswerScript {
                    decision: id,
                    option,
                    boxes,
                }
            }
            Decision::Talks { .. } => unreachable!("it opens no talks"),
        })
    }

    /// One command of the person's turn: a reply, an order, or the end of the turn.
    pub fn step(&mut self, s: &mut HumanSession) {
        assert_eq!(s.phase(), Phase::Human);
        let v = s.view();
        if let Some(reply) = self.reply(&v) {
            send(s, reply).unwrap();
            return;
        }
        if let Some(unit) = s.long_move_question() {
            send(s, Command::LongMove { unit, go_on: true }).unwrap();
            return;
        }
        if self.idle {
            send(s, Command::EndTurn).unwrap();
            return;
        }
        for _ in 0..40 {
            let v = s.view();
            let unit = |slot: usize| v.units.iter().copied().find(|e| e.slot == slot);
            let city = |slot: usize| {
                let mut all = v.cities.iter().chain(&v.known_cities).copied();
                all.find(|e| e.slot == slot)
            };
            let command = match self.ai.act(&v.observation) {
                Order::Move { unit: u, to } => unit(u).map(|unit| Command::MoveSure { unit, to }),
                Order::OccupyCity { unit: u, city: c } => unit(u)
                    .zip(city(c))
                    .map(|(unit, city)| Command::OccupySure { unit, city }),
                Order::FoundCity { unit: u } => unit(u).map(|unit| Command::BeginFound { unit }),
                Order::SetProduction { city: c, item } => {
                    city(c).map(|city| Command::Production { city, item })
                }
                Order::EndTurn => Some(Command::EndTurn),
                _ => None,
            };
            if command.is_some_and(|c| send(s, c).is_ok()) {
                return;
            }
        }
        send(s, Command::EndTurn).unwrap();
    }
}
