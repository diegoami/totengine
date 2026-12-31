//! A person's commands as the words of a recorded game (`docs/play/protocol.md`), so that a game played in a client is kept
//! as one that a program has played: [`crate::seat::order`] and [`crate::seat::reply`] make the same commands of them again.

use engine::human::{Command, TalksReply};
use engine::terrain_work as work;
use serde_json::{json, Value};

/// Whether the command answers what the game has asked.
pub(super) fn answers(c: &Command) -> bool {
    matches!(
        c,
        Command::Research { .. }
            | Command::Government { .. }
            | Command::ReviewRates { .. }
            | Command::NameCity { .. }
            | Command::CancelFound { .. }
            | Command::ShipPart { .. }
            | Command::AnswerRansom { .. }
            | Command::AnswerEmissary { .. }
            | Command::AnswerAudience { .. }
            | Command::AnswerScript { .. }
            | Command::ReplyToTalks { .. }
            | Command::LongMove { .. }
    )
}

/// The one of `inputs` at `at` in words, or nothing: what [`crate::seat::begin`] and [`crate::seat::order`] do by themselves
/// has no words of its own. `inputs` are the game's from its beginning, with `None` where the others moved.
pub fn of(inputs: &[Option<Command>], at: usize) -> Option<Value> {
    let c = (*inputs.get(at)?)?;
    let next = inputs.get(at + 1).copied().flatten();
    let mut words = plain(&c, next.as_ref())?;
    // Only an answer follows while a question is open, but for these two.
    if matches!(c, Command::Goal { .. } | Command::CloseProduction { .. }) {
        let rest = inputs[at + 1..].iter().copied();
        let mut rest = rest.skip_while(|c| {
            matches!(
                c,
                Some(Command::Goal { .. } | Command::CloseProduction { .. })
            )
        });
        if rest.next().flatten().is_some_and(|c| answers(&c)) {
            words["during"] = json!(true);
        }
    }
    Some(words)
}

fn plain(c: &Command, next: Option<&Command>) -> Option<Value> {
    // Every command is named here, so that a new one cannot be forgotten.
    Some(match *c {
        // Of the beginning of a game.
        Command::OpeningEvents
        | Command::CloseTerrain
        | Command::Corrections { .. }
        | Command::CityNames { .. } => return None,
        Command::WakeBarbarians if matches!(next, Some(Command::EndTurn)) => return None,
        Command::WakeBarbarians => json!({"action": "wake_barbarians"}),
        Command::LiveUnits
            if matches!(
                next,
                Some(Command::GoTo { .. } | Command::Automate { .. } | Command::SetHomeCity { .. })
            ) =>
        {
            return None
        }
        Command::LiveUnits => json!({"action": "live_units"}),
        Command::AskLongMoves => json!({"action": "ask_long_moves"}),
        Command::LongMove { go_on, .. } => json!({"answer": i64::from(go_on)}),
        // Answers.
        Command::Research { advance, .. } => json!({"answer": advance}),
        Command::Government { government, .. } => json!({"answer": government}),
        Command::ReviewRates { science, tax, .. } => {
            json!({"answer": 0, "science": science, "tax": tax})
        }
        Command::NameCity { name, .. } => json!({"answer": 1, "text": name.as_str()}),
        Command::CancelFound { .. } => json!({"answer": 0}),
        Command::ShipPart { kind, .. } => json!({"answer": kind}),
        Command::AnswerRansom { pay, .. } => json!({"answer": i64::from(pay)}),
        Command::AnswerEmissary { yes, .. } => json!({"answer": i64::from(yes)}),
        Command::AnswerAudience { choice, .. } => json!({"answer": choice}),
        Command::AnswerScript { option, boxes, .. } => json!({"answer": option, "boxes": boxes}),
        Command::ReplyToTalks { reply, .. } => json!({"answer": match reply {
            TalksReply::Leave => 0,
            TalksReply::PreviewPeace => 1,
            TalksReply::OfferPeace => 2,
            TalksReply::Back => 3,
        }}),
        // Units. `plain`: the step itself, not what a menu would offer instead of it.
        Command::Move { unit, to } => {
            json!({"action": "move", "unit": unit.slot, "to": [to.0, to.1], "plain": true})
        }
        Command::MoveSure { unit, to } => {
            json!({"action": "move", "unit": unit.slot, "to": [to.0, to.1], "sure": true, "plain": true})
        }
        Command::Occupy { unit, city } => {
            json!({"action": "occupy", "unit": unit.slot, "city": city.slot})
        }
        Command::OccupySure { unit, city } => {
            json!({"action": "occupy", "unit": unit.slot, "city": city.slot, "sure": true})
        }
        Command::Expel { unit, to } => {
            json!({"action": "expel", "unit": unit.slot, "to": [to.0, to.1]})
        }
        Command::Landfall { unit, to } => {
            json!({"action": "landfall", "unit": unit.slot, "to": [to.0, to.1]})
        }
        Command::GoTo { unit, to } => {
            json!({"action": "goto", "unit": unit.slot, "to": [to.0, to.1]})
        }
        Command::Paradrop { unit, to, sure } => {
            json!({"action": "paradrop", "unit": unit.slot, "to": [to.0, to.1], "sure": sure})
        }
        Command::BribeUnit { unit, to, sabotage } => {
            json!({"action": "bribe", "unit": unit.slot, "to": [to.0, to.1], "sabotage": sabotage})
        }
        Command::JoinCity { unit } => json!({"action": "join_city", "unit": unit.slot}),
        Command::BeginFound { unit } => json!({"action": "found_city", "unit": unit.slot}),
        Command::TerrainJob { unit, job } => match job {
            work::ROAD => json!({"action": "road", "unit": unit.slot}),
            work::IRRIGATE => json!({"action": "irrigation", "unit": unit.slot}),
            work::MINE => json!({"action": "mine", "unit": unit.slot}),
            work::TRANSFORM => json!({"action": "transform", "unit": unit.slot}),
            work::AIRBASE => json!({"action": "airbase", "unit": unit.slot}),
            work::FORTRESS => json!({"action": "fortress", "unit": unit.slot}),
            work::POLLUTION => json!({"action": "pollution", "unit": unit.slot}),
            _ => json!({"action": "job", "unit": unit.slot, "job": job}),
        },
        Command::Pillage { unit, choice, sure } => {
            json!({"action": "pillage", "unit": unit.slot, "choice": choice, "sure": sure})
        }
        Command::Fortify { unit } => json!({"action": "fortify", "unit": unit.slot}),
        Command::Sentry { unit } => json!({"action": "sentry", "unit": unit.slot}),
        Command::ClearOrders { unit } => json!({"action": "wake", "unit": unit.slot}),
        Command::Skip { unit } => json!({"action": "skip", "unit": unit.slot}),
        Command::Wait { unit } => json!({"action": "wait", "unit": unit.slot}),
        Command::Disband { unit } => json!({"action": "disband", "unit": unit.slot}),
        Command::SetHomeCity { unit } => json!({"action": "home_city", "unit": unit.slot}),
        Command::Automate { unit } => json!({"action": "automate", "unit": unit.slot}),
        Command::Unload { unit } => json!({"action": "unload", "unit": unit.slot}),
        Command::Cross { unit, map } => {
            json!({"action": "cross", "unit": unit.slot, "map": map})
        }
        Command::CityTransport { unit, city } => {
            json!({"action": "city_transport", "unit": unit.slot, "city": city.slot})
        }
        Command::BuildTransporter { unit, map, kind } => {
            json!({"action": "transporter", "unit": unit.slot, "map": map, "kind": kind})
        }
        Command::Airlift { unit, city, risk } => {
            json!({"action": "airlift", "unit": unit.slot, "to_city": city.slot, "sure": risk})
        }
        Command::HelpWonder { unit, city } => {
            json!({"action": "help_wonder", "unit": unit.slot, "city": city.slot})
        }
        Command::EstablishRoute { unit, city } => {
            json!({"action": "trade_route", "unit": unit.slot, "city": city.slot})
        }
        Command::DiplomatMission {
            unit,
            city,
            mission,
            sure,
        } => {
            json!({"action": "mission", "unit": unit.slot, "city": city.slot, "mission": mission, "sure": sure})
        }
        Command::StealSpecific {
            unit,
            city,
            advance,
            sure,
        } => {
            json!({"action": "steal", "unit": unit.slot, "city": city.slot, "advance": advance, "sure": sure})
        }
        Command::SabotageSpecific {
            unit,
            city,
            target,
            sure,
        } => {
            json!({"action": "sabotage", "unit": unit.slot, "city": city.slot, "target": target, "sure": sure})
        }
        Command::InciteRevolt { unit, city, choice } => {
            json!({"action": "incite", "unit": unit.slot, "city": city.slot, "choice": choice})
        }
        Command::PickUnit { unit, chosen } => {
            json!({"action": "pick", "unit": unit.slot, "chosen": chosen})
        }
        Command::PressKey { code, unit } => match unit {
            Some(unit) => json!({"action": "key", "code": code, "unit": unit.slot, "plain": true}),
            None => json!({"action": "key", "code": code}),
        },
        // Cities.
        Command::Production { city, item } => built(city.slot, item),
        Command::QuotedProduction { city, quote } => built(city.slot, quote.item),
        Command::CloseProduction { city } => {
            json!({"action": "close_production", "city": city.slot})
        }
        Command::RenameCity { city, name } => {
            json!({"action": "rename", "city": city.slot, "text": name.as_str()})
        }
        Command::Buy { city, .. } => json!({"action": "buy", "city": city.slot}),
        Command::Sell { city, quote } => {
            json!({"action": "sell", "city": city.slot, "improvement": quote.improvement})
        }
        Command::Worker { city, tile } => {
            json!({"action": "work", "city": city.slot, "square": tile})
        }
        Command::Specialist { city, slot } => {
            json!({"action": "specialist", "city": city.slot, "index": slot})
        }
        // The realm.
        Command::Rates { science, tax } => {
            json!({"action": "rates", "science": science, "tax": tax})
        }
        Command::Goal { advance } => json!({"action": "research_goal", "advance": advance}),
        Command::Revolution => json!({"action": "revolution"}),
        Command::LaunchShip => json!({"action": "launch_ship"}),
        Command::BeginTalks { other } => json!({"action": "talk", "civ": other}),
        Command::Audience { civ } => json!({"action": "audience", "civ": civ}),
        Command::EndTurn => json!({"action": "end_turn"}),
        Command::Retire => json!({"action": "retire"}),
        Command::KeepPlaying => json!({"action": "keep_playing"}),
    })
}

fn built(city: usize, item: i8) -> Value {
    if item >= 0 {
        json!({"action": "build", "city": city, "unit_type": item})
    } else {
        json!({"action": "build", "city": city, "improvement": item.unsigned_abs()})
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::seat::{answer, command, submit};
    use engine::human::{Decision, Entity, HumanSession};
    use engine::player::CityName;

    /// A person's game with a city and a unit.
    fn game() -> (HumanSession, Entity, Entity) {
        let rules = tot_kit::parse_rules(concat!(
            include_str!("../../../engine/tests/fixtures/campaign-rules.txt"),
            "\n",
            include_str!("../../../engine/tests/fixtures/builtin-settings.txt")
        ));
        let config = engine::newgame::NewGameConfig {
            civilizations: 2,
            ..Default::default()
        };
        let mut s = HumanSession::generated(config, rules, 1).unwrap();
        if let Some(d) = s.view().decision {
            let first = answer(&s, &d, &json!({})).unwrap();
            submit(&mut s, first).unwrap();
        }
        s.edit_world_for_tests(|w, _| {
            let own = w.units.iter().find(|u| u.id != 0 && u.owner == 1);
            let mut second = own.unwrap().clone();
            second.id = 999;
            w.units.push(second);
        });
        let founder = s.view().units[0];
        submit(&mut s, Command::BeginFound { unit: founder }).unwrap();
        let d = s.view().decision.unwrap();
        let named = answer(&s, &d, &json!({"answer": 1})).unwrap();
        submit(&mut s, named).unwrap();
        let v = s.view();
        (s, v.units[0], v.cities[0])
    }

    /// What a person orders comes out of its words again as the very same command. (`Buy`, `Sell` and `Cross` need a price or
    /// a way that is really there: the games of [`crate::client`] give the first two.)
    #[test]
    fn every_order_is_the_same_after_its_words() {
        let (s, unit, city) = game();
        let (to, sure) = ((3, 5), true);
        let name = CityName::new("Nova Roma").unwrap();
        let mut orders = vec![
            Command::BeginTalks { other: 2 },
            Command::Worker { city, tile: 3 },
            Command::Specialist { city, slot: 2 },
            Command::Move { unit, to },
            Command::MoveSure { unit, to },
            Command::Occupy { unit, city },
            Command::OccupySure { unit, city },
            Command::Production { city, item: 2 },
            Command::Production { city, item: 0 },
            Command::Production { city, item: -7 },
            Command::Production { city, item: -39 },
            Command::CloseProduction { city },
            Command::RenameCity { city, name },
            Command::BeginFound { unit },
            Command::JoinCity { unit },
            Command::Rates { science: 6, tax: 3 },
            Command::Goal { advance: Some(4) },
            Command::Goal { advance: None },
            Command::Revolution,
            Command::EndTurn,
            Command::Retire,
            Command::KeepPlaying,
            Command::Skip { unit },
            Command::Wait { unit },
            Command::WakeBarbarians,
            Command::PickUnit { unit, chosen: true },
            Command::PickUnit {
                unit,
                chosen: false,
            },
            Command::PressKey {
                code: 75,
                unit: None,
            },
            Command::PressKey {
                code: 178,
                unit: Some(unit),
            },
            Command::Audience { civ: 2 },
            Command::Fortify { unit },
            Command::Sentry { unit },
            Command::ClearOrders { unit },
            Command::Disband { unit },
            Command::SetHomeCity { unit },
            Command::Automate { unit },
            Command::GoTo { unit, to },
            Command::AskLongMoves,
            Command::LiveUnits,
            Command::CityTransport { unit, city },
            Command::BuildTransporter {
                unit,
                map: 1,
                kind: 32,
            },
            Command::LaunchShip,
            Command::Unload { unit },
            Command::Landfall { unit, to },
            Command::Expel { unit, to },
            Command::HelpWonder { unit, city },
            Command::EstablishRoute { unit, city },
            Command::InciteRevolt {
                unit,
                city,
                choice: 1,
            },
            Command::InciteRevolt {
                unit,
                city,
                choice: 2,
            },
        ];
        orders.extend((4..=11).map(|job| Command::TerrainJob { unit, job }));
        for yes in [sure, !sure] {
            orders.extend([
                Command::Paradrop {
                    unit,
                    to,
                    sure: yes,
                },
                Command::Pillage {
                    unit,
                    choice: 3,
                    sure: yes,
                },
                Command::Airlift {
                    unit,
                    city,
                    risk: yes,
                },
                Command::DiplomatMission {
                    unit,
                    city,
                    mission: 4,
                    sure: yes,
                },
                Command::StealSpecific {
                    unit,
                    city,
                    advance: 9,
                    sure: yes,
                },
                Command::SabotageSpecific {
                    unit,
                    city,
                    target: 8,
                    sure: yes,
                },
                Command::BribeUnit {
                    unit,
                    to,
                    sabotage: yes,
                },
            ]);
        }
        // The person saw the menus and chose the step.
        let step = of(&[Some(Command::Move { unit, to })], 0).unwrap();
        assert_eq!(step["plain"], true);
        for c in orders {
            let words = of(&[Some(c)], 0).unwrap_or_else(|| panic!("no words for {c:?}"));
            assert_eq!(command(&s, &words), Ok(c), "{words}");
        }
    }

    /// The answers likewise, each to its question.
    #[test]
    fn every_answer_is_the_same_after_its_words() {
        let (s, unit, city) = game();
        let id = 7;
        let name = CityName::new("Nova Roma").unwrap();
        let question = engine::scripts::ScriptQuestion {
            options: vec!["a".into(), "b".into()],
            ..Default::default()
        };
        let founding = Decision::Founding { id, unit };
        let ransom = Decision::Ransom {
            id,
            city,
            gold: 100,
        };
        let talks = Decision::Talks {
            id,
            other: 2,
            stage: engine::human::TalksStage::Proposal,
        };
        let pairs = [
            (
                Decision::Research {
                    id,
                    available: vec![3, 9],
                    default: None,
                },
                Command::Research {
                    decision: id,
                    advance: 9,
                },
            ),
            (
                Decision::Government {
                    id,
                    eligible: vec![1, 2],
                },
                Command::Government {
                    decision: id,
                    government: 1,
                },
            ),
            (founding.clone(), Command::NameCity { decision: id, name }),
            (founding, Command::CancelFound { decision: id }),
            (
                Decision::ShipPart {
                    id,
                    open: vec![1, 4],
                },
                Command::ShipPart {
                    decision: id,
                    kind: 4,
                },
            ),
            (
                ransom.clone(),
                Command::AnswerRansom {
                    decision: id,
                    pay: true,
                },
            ),
            (
                ransom,
                Command::AnswerRansom {
                    decision: id,
                    pay: false,
                },
            ),
            (
                Decision::Script { id, question },
                Command::AnswerScript {
                    decision: id,
                    option: 1,
                    boxes: 5,
                },
            ),
            (
                talks.clone(),
                Command::ReplyToTalks {
                    decision: id,
                    reply: TalksReply::OfferPeace,
                },
            ),
            (
                talks.clone(),
                Command::ReplyToTalks {
                    decision: id,
                    reply: TalksReply::Back,
                },
            ),
            (
                talks.clone(),
                Command::ReplyToTalks {
                    decision: id,
                    reply: TalksReply::PreviewPeace,
                },
            ),
            (
                talks,
                Command::ReplyToTalks {
                    decision: id,
                    reply: TalksReply::Leave,
                },
            ),
        ];
        for (question, c) in pairs {
            let words = of(&[Some(c)], 0).unwrap();
            assert!(answers(&c), "{c:?}");
            assert_eq!(answer(&s, &question, &words), Ok(c), "{words}");
        }
        for (go_on, said) in [(true, 1), (false, 0)] {
            let c = Command::LongMove { unit, go_on };
            assert_eq!(of(&[Some(c)], 0), Some(json!({"answer": said})));
        }
    }

    /// What the reader does by itself has no words, and what was ordered over an open question says so.
    #[test]
    fn helpers_and_orders_over_a_question() {
        let (_, unit, city) = game();
        let goal = Command::Goal { advance: Some(4) };
        let research = Command::Research {
            decision: 1,
            advance: 4,
        };
        let close = Command::CloseProduction { city };
        let go = Command::GoTo { unit, to: (3, 5) };
        let said = |inputs: &[Option<Command>]| -> Vec<Option<bool>> {
            let words = (0..inputs.len()).map(|i| of(inputs, i));
            words.map(|w| w.map(|w| w["during"] == true)).collect()
        };
        let end = Some(Command::EndTurn);
        assert_eq!(
            said(&[Some(Command::WakeBarbarians), end, None]),
            [None, Some(false), None]
        );
        assert_eq!(
            said(&[Some(Command::LiveUnits), Some(go)]),
            [None, Some(false)]
        );
        assert_eq!(said(&[Some(Command::LiveUnits), end]), [Some(false); 2]);
        assert_eq!(
            said(&[Some(goal), Some(close), Some(research)]),
            [Some(true), Some(true), Some(false)]
        );
        // The question came only with what followed.
        assert_eq!(
            said(&[Some(goal), None, Some(research)]),
            [Some(false), None, Some(false)]
        );
        assert_eq!(said(&[Some(goal), end, Some(research)]), [Some(false); 3]);
    }
}
