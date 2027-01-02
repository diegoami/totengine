//! A program's order in words, where it is on the map, and what of it matters.
use super::super::*;
use crate::seat::Asked;
use engine::forecast::Forecast;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeSet;

/// What can stop a program that plays on by itself. The order is that of the box where the person chooses.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(in crate::client) enum Matter {
    Attack,
    Purchase,
    Sale,
    Disbanding,
    Treaty,
    Realm,
    UsedUp,
    Unguarded,
    /// More enemies stand near a city of ours than it has guards.
    Danger,
    /// An enemy near a city of ours who was not in sight before.
    Threat,
    Enemy,
    CityLost,
    Loss,
    Question,
    EndOfTurn,
}

impl Matter {
    pub(super) const ALL: [Self; 15] = [
        Self::Attack,
        Self::Purchase,
        Self::Sale,
        Self::Disbanding,
        Self::Treaty,
        Self::Realm,
        Self::UsedUp,
        Self::Unguarded,
        Self::Danger,
        Self::Threat,
        Self::Enemy,
        Self::CityLost,
        Self::Loss,
        Self::Question,
        Self::EndOfTurn,
    ];

    pub(super) fn name(self) -> &'static str {
        match self {
            Self::Attack => "an attack",
            Self::Purchase => "a purchase",
            Self::Sale => "a sale",
            Self::Disbanding => "a unit is disbanded",
            Self::Treaty => "a treaty, talks or war",
            Self::Realm => "research, taxes or government",
            Self::UsedUp => "a unit that is used up",
            Self::Unguarded => "a city left without a guard",
            Self::Danger => "a city of yours is in danger",
            Self::Threat => "an enemy comes near a city of yours",
            Self::Enemy => "an enemy comes into sight anywhere",
            Self::CityLost => "a city of yours is lost",
            Self::Loss => "a unit of yours is lost",
            Self::Question => "the game asks something",
            Self::EndOfTurn => "the end of each turn",
        }
    }
}

/// Orders of one sort, which the person can let pass for the rest of the turn with one yes. Attacks, wars, disbanding,
/// what uses a unit up and what leaves a city without a guard are of none.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum Sort {
    Sales,
    Purchases,
    Production,
    Research,
    Rates,
}

impl Sort {
    pub(super) fn of(order: &Value, asked: Option<&Asked>) -> Option<Self> {
        match asked {
            Some(Asked::Decision(Decision::Research { .. })) => return Some(Self::Research),
            Some(Asked::Decision(Decision::Rates { .. })) => return Some(Self::Rates),
            Some(_) => return None,
            None => {}
        }
        Some(match order["action"].as_str()? {
            "sell" => Self::Sales,
            "buy" => Self::Purchases,
            "build" | "work" | "specialist" => Self::Production,
            "research_goal" => Self::Research,
            "rates" => Self::Rates,
            _ => return None,
        })
    }

    pub(super) fn name(self) -> &'static str {
        match self {
            Self::Sales => "sales",
            Self::Purchases => "purchases",
            Self::Production => "production",
            Self::Research => "research",
            Self::Rates => "rates",
        }
    }
}

impl Words {
    /// Whether nothing about it is more than the sale, the purchase or the question that it is.
    pub(super) fn may_pass(&self) -> bool {
        use Matter::{Purchase, Question, Realm, Sale};
        let plain = [Purchase, Sale, Realm, Question];
        self.matters.iter().all(|m| plain.contains(m))
    }
}

/// An order as the person sees it.
#[derive(Debug, Clone, Default)]
pub(super) struct Words {
    /// "Attack", "Move", "Buy".
    pub(super) what: String,
    pub(super) lines: Vec<String>,
    /// The program's reason in its own words, where it gave one.
    pub(super) why: String,
    /// The unit that is to act.
    pub(super) unit: Option<Entity>,
    /// From where to where, for the arrow; or the place alone.
    pub(super) from: Option<(u16, u16)>,
    pub(super) to: Option<(u16, u16)>,
    /// How an attack is likely to end.
    pub(super) chance: Option<Forecast>,
    pub(super) matters: BTreeSet<Matter>,
    /// The game's own AI orders it, and the program that it leads has nothing to add.
    pub(super) standard: bool,
}

/// What a program says of an order that is the standard AI's alone (`tools/player/standard.py`). It is no reason, and most
/// orders would say it: the list and the panel say it once.
pub(super) const STANDARD: &str = "the standard AI would do this";

/// Takes that sentence out of the reasons; whether it was there.
pub(super) fn standard_alone(why: &mut String) -> bool {
    let alone = why == STANDARD;
    if alone {
        why.clear();
    }
    alone
}

/// A sentence and no more, whatever a program says.
pub(super) fn reason(said: Option<&Value>) -> String {
    let said = said.and_then(Value::as_str).unwrap_or_default();
    let words = said.split_whitespace().collect::<Vec<_>>().join(" ");
    words
        .chars()
        .filter(|c| !c.is_control())
        .take(160)
        .collect()
}

fn number(order: &Value, key: &str) -> Option<usize> {
    order[key].as_u64().map(|n| n as usize)
}

/// A soldier on land. A Diplomat is no guard: his leaving takes none away.
pub(super) fn guards(rules: &tot_kit::Rules, u: &engine::player::UnitView) -> bool {
    let kind = usize::from(u.type_id);
    rules.unit_domain(kind) == Some(0)
        && rules.unit_defense(kind).unwrap_or(0) > 0
        && !matches!(rules.unit_role(kind), Some(5..))
}

impl Client {
    /// "Roma", "2 steps from Roma", or the square's ground and place.
    pub(in crate::client) fn place_words(&self, v: &HumanView, at: (u16, u16)) -> String {
        let o = &v.observation;
        if let Some(c) = o.cities.iter().find(|c| (c.x, c.y) == at) {
            return c.name.clone();
        }
        let steps = |c: &engine::player::CityView| {
            let across = self.across((c.x, c.y), at).abs();
            let down = f64::from(c.y.abs_diff(at.1));
            ((across + down) / 2.) as usize
        };
        let same_map = |c: &&engine::player::CityView| {
            engine::several_maps::split((c.x, c.y)).0 == engine::several_maps::split(at).0
        };
        let near = o.cities.iter().filter(same_map).min_by_key(|c| steps(c));
        let tile = o.seen.get(paths::stored(o, at.0, at.1)).copied().flatten();
        let ground = tile.map_or("unknown land".into(), |t| self.ground_words(t.terrain, at));
        match near.map(|c| (steps(c), &c.name)).filter(|n| n.0 <= 12) {
            Some((1, city)) => format!("{ground} beside {city}"),
            Some((n, city)) => format!("{ground}, {n} squares from {city}"),
            None => format!("{ground} at ({}, {})", at.0, at.1),
        }
    }

    /// "Roma", "beside Roma", "near Roma": for the panel, where a move is told in one line.
    pub(in crate::client) fn place_in_short(&self, v: &HumanView, at: (u16, u16)) -> String {
        let whole = self.place_words(v, at);
        let o = &v.observation;
        if o.cities.iter().any(|c| (c.x, c.y) == at) {
            return whole;
        }
        if let Some((_, city)) = whole.rsplit_once(" beside ") {
            return format!("beside {city}");
        }
        if let Some((_, city)) = whole.rsplit_once(" squares from ") {
            return format!("near {city}");
        }
        whole
    }

    /// Foreign units or a foreign city on a square, as far as is seen.
    fn strangers(&self, v: &HumanView, at: (u16, u16)) -> Option<(u8, String)> {
        let o = &v.observation;
        let city = o
            .cities
            .iter()
            .find(|c| (c.x, c.y) == at && c.owner != o.civ);
        let mut units = o
            .units
            .iter()
            .filter(|u| (u.x, u.y) == at && u.owner != o.civ);
        let unit = units.next().map(|u| {
            let name = self.item_name(u.type_id as i8);
            let more = match units.count() {
                0 => String::new(),
                n => format!(" and {n} more"),
            };
            (u.owner, format!("{name}{more}"))
        });
        match (city, unit) {
            (Some(c), Some((_, units))) => Some((c.owner, format!("{} ({units})", c.name))),
            (Some(c), None) => Some((c.owner, c.name.clone())),
            (None, unit) => unit,
        }
    }

    pub(in crate::client) fn at_war_with(v: &HumanView, civ: u8) -> bool {
        let contact = v.contacts.iter().find(|c| c.civilization == civ);
        civ == 0
            || contact.is_some_and(|c| c.relationship == engine::human::ContactRelationship::War)
    }

    /// No other soldier of ours stays in the city when this unit goes.
    fn leaves_it_empty(&self, v: &HumanView, slot: usize) -> bool {
        let o = &v.observation;
        let Some(u) = o.units.iter().find(|u| u.index == slot) else {
            return false;
        };
        let own_city = o
            .cities
            .iter()
            .any(|c| c.owner == o.civ && (c.x, c.y) == (u.x, u.y));
        let Some(rules) = self.loaded.as_ref().map(|l| l.session.rules_in_force()) else {
            return false;
        };
        let soldier = |u: &engine::player::UnitView| guards(rules, u);
        own_city
            && soldier(u)
            && !o.units.iter().any(|w| {
                w.index != slot && w.owner == o.civ && (w.x, w.y) == (u.x, u.y) && soldier(w)
            })
    }

    /// The program's order in words.
    pub(super) fn order_words(&self, order: &Value) -> Words {
        let mut w = Words::default();
        let Some(v) = self.whole_view() else { return w };
        let Some(l) = &self.loaded else { return w };
        let o = &v.observation;
        let action = order["action"].as_str().unwrap_or("");
        let unit = number(order, "unit").and_then(|n| o.units.iter().find(|u| u.index == n));
        let city = number(order, "city").and_then(|n| o.cities.iter().find(|c| c.index == n));
        if let Some(u) = unit {
            w.unit = v.units.iter().copied().find(|e| e.slot == u.index);
            w.from = Some((u.x, u.y));
        } else if let Some(c) = city {
            w.from = Some((c.x, c.y));
        }
        let who = unit.map_or_else(String::new, |u| {
            let name = self.item_name(u.type_id as i8);
            let name = if u.veteran {
                format!("{name} (veteran)")
            } else {
                name
            };
            format!("{name}, {}", self.place_words(&v, (u.x, u.y)))
        });
        let town = city.map_or_else(String::new, |c| c.name.clone());
        let to = order["to"].as_array().and_then(|to| {
            let part = |i: usize| to.get(i)?.as_u64().and_then(|n| u16::try_from(n).ok());
            Some((part(0)?, part(1)?))
        });
        let shields = |item: i8| self.item_name(item);
        let item = match (order["unit_type"].as_i64(), order["improvement"].as_i64()) {
            (Some(k), _) => Some(k as i8),
            (_, Some(k)) => i8::try_from(-k).ok(),
            _ => None,
        };
        match action {
            "move" | "goto" => {
                let Some(to) = to else { return w };
                w.to = Some(to);
                w.lines.push(who);
                let strangers = self.strangers(&v, to);
                let foes = o.units.iter().any(|u| (u.x, u.y) == to && u.owner != o.civ);
                match strangers {
                    Some((civ, name)) if foes => {
                        w.what = "Attack".into();
                        let whose = self.civ_words(civ).1;
                        w.lines.push(format!("attacks {whose}: {name}"));
                        w.matters.insert(Matter::Attack);
                        if let Some(unit) = w.unit {
                            w.chance = l.session.preview_battle(unit, to);
                        }
                    }
                    Some((civ, name)) => {
                        w.what = "Into a city".into();
                        let whose = self.civ_words(civ).1;
                        w.lines
                            .push(format!("goes into {name} ({whose}), where nobody is seen"));
                        w.matters.insert(Matter::Attack);
                    }
                    None => {
                        w.what = if action == "goto" { "Go To" } else { "Move" }.into();
                        w.lines
                            .push(format!("goes to {}", self.place_words(&v, to)));
                    }
                }
                if order["sure"] == true {
                    w.matters.insert(Matter::Treaty);
                    w.lines.push("This breaks a treaty.".into());
                }
                if unit.is_some_and(|u| self.leaves_it_empty(&v, u.index)) {
                    w.matters.insert(Matter::Unguarded);
                    w.lines
                        .push("No other soldier of yours stays in the city.".into());
                }
            }
            "build" => {
                w.what = "Production".into();
                let new = item.map_or("?".into(), shields);
                let old = city.and_then(|c| c.building).map(shields);
                w.lines.push(match old {
                    Some(old) if old != new => format!("{town} builds {new} instead of {old}"),
                    _ => format!("{town} builds {new}"),
                });
            }
            "buy" => {
                w.what = "Buy".into();
                let p = v
                    .city_production
                    .iter()
                    .find(|p| Some(p.index) == number(order, "city"));
                let price = p.and_then(|p| p.hurry.as_ref().ok()).map_or(0, |q| q.price);
                let what = city.and_then(|c| c.building).map_or("?".into(), shields);
                w.lines.push(format!("{town} buys {what} for {price} gold"));
                w.lines.push(format!("You have {} gold.", o.treasury));
                w.matters.insert(Matter::Purchase);
            }
            "sell" => {
                w.what = "Sell".into();
                let what = item.map_or("?".into(), shields);
                let p = v
                    .city_production
                    .iter()
                    .find(|p| Some(p.index) == number(order, "city"));
                let quote = p.and_then(|p| {
                    let of = p
                        .improvements
                        .iter()
                        .find(|i| Some(i64::from(i.0)) == order["improvement"].as_i64());
                    of.and_then(|i| i.1.as_ref().ok())
                });
                let income = quote.map_or(0, |q| q.income);
                w.lines
                    .push(format!("{town} sells {what} for {income} gold"));
                w.matters.insert(Matter::Sale);
            }
            "work" | "specialist" => {
                w.what = "Workers".into();
                w.lines
                    .push(format!("{town}: other squares or specialists at work"));
            }
            "rates" => {
                w.what = "Rates".into();
                let rate = |key: &str| order[key].as_i64().unwrap_or(0) * 10;
                let (tax, science) = (rate("tax"), rate("science"));
                w.lines.push(format!(
                    "Taxes {tax} %, science {science} %, luxuries {} %",
                    100 - tax - science
                ));
                w.matters.insert(Matter::Realm);
            }
            "research_goal" | "revolution" => {
                w.what = if action == "revolution" {
                    "Revolution"
                } else {
                    "Research goal"
                }
                .into();
                if let Some(goal) = order["advance"].as_u64() {
                    let goal = self.tech_name(goal as usize);
                    w.lines.push(format!("Research goal: {goal}"));
                }
                w.matters.insert(Matter::Realm);
            }
            "talk" | "audience" => {
                w.what = "Talks".into();
                let civ = order["civ"].as_u64().unwrap_or(0) as u8;
                w.lines
                    .push(format!("asks the {} for talks", self.civ_words(civ).0));
                w.matters.insert(Matter::Treaty);
            }
            "disband" => {
                w.what = "Disband".into();
                w.lines.push(who);
                w.lines.push("is disbanded".into());
                w.matters.insert(Matter::Disbanding);
                if unit.is_some_and(|u| self.leaves_it_empty(&v, u.index)) {
                    w.matters.insert(Matter::Unguarded);
                }
            }
            "incite" => {
                w.what = "Buy a city".into();
                w.to = city.map(|c| (c.x, c.y));
                w.lines.push(who);
                let known = number(order, "city")
                    .and_then(|n| v.known_cities.iter().copied().find(|e| e.slot == n));
                let quote = w.unit.zip(known).and_then(|(unit, city)| {
                    let quote = l.session.preview_incite(unit, city).ok()?;
                    quote.ok()
                });
                let owner = city.map_or(0, |c| c.owner);
                let whose = self.civ_words(owner).1;
                w.lines.push(match quote {
                    Some(q) => format!("buys {town} ({whose}) for {} gold", q.price),
                    None => format!("buys {town} ({whose})"),
                });
                w.lines.push(format!(
                    "You have {} gold. The unit is used up.",
                    o.treasury
                ));
                w.matters.extend([Matter::Purchase, Matter::UsedUp]);
                if !Self::at_war_with(&v, owner) {
                    w.matters.insert(Matter::Treaty);
                    w.lines.push("You are not at war with them.".into());
                }
            }
            "bribe" | "mission" | "help_wonder" | "trade_route" | "found_city" | "join_city" => {
                w.what = match action {
                    "bribe" => "Bribe",
                    "mission" => "Mission",
                    "help_wonder" => "Help a wonder",
                    "trade_route" => "Trade route",
                    "join_city" => "Join the city",
                    _ => "Found a city",
                }
                .into();
                w.to = to.or(city.map(|c| (c.x, c.y)));
                w.lines.push(who);
                if !town.is_empty() {
                    w.lines.push(format!("at {town}"));
                }
                w.lines.push("The unit is used up.".into());
                w.matters.insert(Matter::UsedUp);
                if action == "bribe" {
                    w.matters.insert(Matter::Purchase);
                }
            }
            "end_turn" => {
                w.what = "End the turn".into();
                w.lines
                    .push("The program has nothing more to propose this turn.".into());
                w.matters.insert(Matter::EndOfTurn);
            }
            other => {
                w.what = match other {
                    "fortify" => "Fortify",
                    "sentry" => "Sleep",
                    "wake" => "Wake",
                    "skip" => "No orders",
                    "home_city" => "New home city",
                    "unload" => "Unload",
                    "pillage" => "Pillage",
                    "road" => "Build a road",
                    "irrigation" => "Irrigate",
                    "mine" => "Build a mine",
                    "fortress" => "Build a fortress",
                    "transform" => "Transform the land",
                    "pollution" => "Clean up pollution",
                    "airbase" => "Build an airbase",
                    "automate" => "Automate",
                    _ => "Order",
                }
                .into();
                w.to = to;
                if !who.is_empty() {
                    w.lines.push(who);
                }
                if !town.is_empty() {
                    w.lines.push(town);
                }
                if w.lines.is_empty() {
                    w.lines.push(other.replace('_', " "));
                }
            }
        }
        w
    }

    /// The program's answer to what the game asks.
    pub(super) fn answer_words(&self, asked: &Asked, answer: &Value) -> Words {
        let given = answer["answer"].as_i64();
        let yes = given == Some(1);
        let reply = |yes_words: &str, no_words: &str| {
            format!(
                "The program says: {}",
                if yes { yes_words } else { no_words }
            )
        };
        let mut w = Words {
            what: "A question".into(),
            matters: BTreeSet::from([Matter::Question]),
            ..Words::default()
        };
        match asked {
            Asked::LongMove(unit) => {
                let v = self.whole_view();
                w.unit = Some(*unit);
                w.from = v.and_then(|v| {
                    let u = v.observation.units.iter().find(|u| u.index == unit.slot)?;
                    Some((u.x, u.y))
                });
                w.lines.push("Shall the unit go on on its way?".into());
                w.lines.push(reply("yes", "no"));
            }
            Asked::Decision(d) => match d {
                Decision::Research { .. } => {
                    let advance = given.and_then(|n| usize::try_from(n).ok());
                    w.what = "Research".into();
                    let name = advance.map_or("?".into(), |a| self.tech_name(a));
                    w.lines.push(format!("Our scholars study {name} next."));
                    w.matters.insert(Matter::Realm);
                }
                Decision::Government { .. } => {
                    w.what = "Government".into();
                    let name = self.loaded.as_ref().and_then(|l| {
                        let names = l.session.rules_in_force().government_names();
                        let at = given.and_then(|n| usize::try_from(n).ok())?;
                        names.get(at).map(ToString::to_string)
                    });
                    w.lines
                        .push(format!("The new government: {}", name.unwrap_or_default()));
                    w.matters.insert(Matter::Realm);
                }
                Decision::Rates { .. } => {
                    w.what = "Rates".into();
                    w.lines
                        .push("The program leaves the rates as they are proposed.".into());
                    w.matters.insert(Matter::Realm);
                }
                Decision::ShipPart { .. } => {
                    w.lines
                        .push("What shall the part of the spaceship be?".into());
                }
                Decision::Founding { .. } => {
                    w.what = "A new city".into();
                    let name = self.loaded.as_ref();
                    let name = name.and_then(|l| l.session.proposed_city_name());
                    let name = answer["text"].as_str().map(str::to_string).or(name);
                    w.lines.push(match yes {
                        true => format!("It is called {}.", name.unwrap_or_default()),
                        false => "It is not founded after all.".into(),
                    });
                }
                Decision::Ransom { gold, .. } => {
                    w.what = "The barbarians".into();
                    w.lines.push(format!("They want {gold} gold for a city."));
                    w.lines.push(reply("pay", "do not pay"));
                }
                Decision::Emissary {
                    civ,
                    key,
                    gold,
                    about,
                    ..
                } => {
                    let troops = matches!(*key, "VIOLATOR" | "VIOLATORS");
                    w.what = "An emissary".into();
                    let whose = self.civ_words(*civ).0;
                    let city = about.city.map(usize::from);
                    let city = city.and_then(|c| self.loaded.as_ref()?.session.city_named(c));
                    let about = match *key {
                        _ if troops => format!(
                            "The {whose} want our troops away from {}.",
                            city.unwrap_or("their city".into())
                        ),
                        k if k.starts_with("TRIBUTE") => format!("The {whose} want {gold} gold."),
                        "PROPOSECEASE" | "WALLCEASE" | "GRANTCEASE" => {
                            format!("The {whose} propose a cease-fire.")
                        }
                        "PROPOSEPEACE" => format!("The {whose} propose peace."),
                        "EMISSARY" => format!("The {whose} send an emissary."),
                        "GIVECASH" | "CASHFORPEACE" | "GROVEL" if *gold > 0 => {
                            format!("The {whose} offer {gold} gold.")
                        }
                        _ => format!("The {whose} want something of us."),
                    };
                    w.lines.push(about);
                    if troops {
                        w.lines.push(self.where_the_troops_go(*civ));
                    }
                    w.lines.push(match *key {
                        _ if troops => reply("withdraw them", "refuse, and it is war"),
                        "EMISSARY" => reply("receive him", "send him away"),
                        _ => reply("agree", "refuse"),
                    });
                    w.matters.insert(Matter::Treaty);
                }
                Decision::Talks { other, .. } => {
                    w.what = "Talks".into();
                    w.lines
                        .push(format!("Talks with the {}.", self.civ_words(*other).0));
                    w.lines.push(format!(
                        "The program says: {}",
                        match given {
                            Some(1) => "let us speak of peace",
                            Some(2) => "we offer peace",
                            Some(3) => "of something else",
                            _ => "farewell",
                        }
                    ));
                    w.matters.insert(Matter::Treaty);
                }
                Decision::Audience { civ, .. } => {
                    w.what = "Talks".into();
                    w.lines
                        .push(format!("Talks with the {}.", self.civ_words(*civ).0));
                    w.matters.insert(Matter::Treaty);
                }
                Decision::Script { question, .. } => {
                    w.what = question.title.clone();
                    let option = given
                        .and_then(|n| question.options.get(usize::try_from(n).ok()?))
                        .cloned();
                    w.lines
                        .push(format!("The program says: {}", option.unwrap_or_default()));
                }
            },
        }
        w
    }
}
