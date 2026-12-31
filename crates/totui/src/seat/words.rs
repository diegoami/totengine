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
