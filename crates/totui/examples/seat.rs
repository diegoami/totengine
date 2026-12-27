//! A person's seat of a scenario for another program: JSON lines over standard input and output, near to OpenCiv2's
//! protocol for bots (`docs/BOTS.md` of <https://github.com/openciv2/openciv2>), with what differs in
//! `docs/play/protocol.md`. The scenario is opened and begun as the clients do it, and nothing goes out that the seat
//! does not see ([`HumanSession::view`]), besides which cities are the scenario's objectives and its thresholds.
//!
//! cargo run --release -p totui --example seat -- SCENARIO CIV SEED [POLICY]
//!
//! SCENARIO lies in the installation of `CIVTOT_HOME`, CIV is a number, POLICY plays every other seat
//! (`original-units-1` without one). `tools/player/seat.py` is the other end, for a person at a prompt too.
use engine::campaign::AiPolicy;
use engine::city_look::CityStyles;
use engine::events::EventEngine;
use engine::human::{
    Command, Decision, Dispatch, Entity, HumanSession, HumanView, Notice, Phase, Request,
    ScenarioInput, TalksReply,
};
use engine::player::OrderResult;
use engine::production::Built;
use engine::victory::{objective_score, ObjectiveCountRule};
use serde_json::{json, Map, Value};
use std::io::{BufRead, Write};
use std::path::Path;
use tot_kit::{Rules, SaveFile};
use totui::resources::{Resources, ScenarioFiles};

type At = (u16, u16);

/// As the installation's ToTPP counts, a major objective for three; `arena` counts so too.
const RULE: ObjectiveCountRule = ObjectiveCountRule::TotppMajorObjectives;

struct Files {
    resources: Resources,
    files: ScenarioFiles,
    saved: SaveFile,
    identity: String,
}

impl Files {
    fn load(path: &str, civ: u8) -> Result<Self, String> {
        let home = std::env::var("CIVTOT_HOME").map_err(|_| "set CIVTOT_HOME")?;
        let (mut resources, mut files) = Resources::load_scenario(Path::new(&home), path)?;
        let saved = tot_kit::parse_sav(&files.bytes).map_err(|e| e.to_string())?;
        resources.use_events_of(&mut files, civ);
        let identity = resources.scenario_identity();
        Ok(Self {
            resources,
            files,
            saved,
            identity,
        })
    }

    fn rules(&self) -> &Rules {
        &self.resources.rules
    }

    fn events(&self) -> Option<EventEngine> {
        self.files.event_engine()
    }

    fn start(&self, civ: u8, policy: AiPolicy, seed: u64) -> Result<HumanSession, String> {
        let input = ScenarioInput {
            path: &self.files.path,
            snapshot: &self.files.bytes,
            rules: self.rules().clone(),
            events: self.events(),
        };
        let id = &self.identity;
        let mut s = HumanSession::scenario_initialized_current(input, civ, policy, seed, id)?;
        // The order of `Client::start_scenario`.
        s.ask_corrections()?;
        if s.may_run_opening_events() {
            submit(&mut s, Command::OpeningEvents)?;
        }
        if s.may_close_terrain() {
            submit(&mut s, Command::CloseTerrain)?;
        }
        s.ask_city_names()?;
        Ok(s)
    }

    fn restore(&self, text: &str) -> Result<HumanSession, String> {
        let source = Some((self.files.bytes.as_slice(), self.events()));
        HumanSession::restore_with(self.rules().clone(), &self.identity, text, source)
    }
}

fn submit(s: &mut HumanSession, command: Command) -> Result<Option<OrderResult>, &'static str> {
    let v = s.view();
    let id = s.next_request_id()?;
    let request = Request {
        civ: v.observation.civ,
        revision: v.revision,
        id,
        command,
    };
    s.submit(request).map(|r| r.result)
}

struct Seat {
    f: Files,
    styles: CityStyles,
    s: HumanSession,
    civ: u8,
    /// How much of the news has been told.
    events: u64,
    dispatches: u64,
    notices_of: Option<i16>,
    over: bool,
}

fn number(v: &Value, key: &str) -> Result<i64, String> {
    v[key].as_i64().ok_or(format!("{key}: a number is missing"))
}

fn place(v: &Value) -> Result<At, String> {
    let part = |i: usize| v["to"][i].as_u64().and_then(|n| u16::try_from(n).ok());
    Ok((part(0).ok_or("to: [x, y]")?, part(1).ok_or("to: [x, y]")?))
}

impl Seat {
    fn say(&self, value: &Value) {
        let mut out = std::io::stdout().lock();
        let _ = writeln!(out, "{value}");
        let _ = out.flush();
    }

    fn unit_name(&self, kind: u8) -> String {
        let names = self.f.rules().unit_names();
        names.get(usize::from(kind)).unwrap_or(&"?").to_string()
    }

    fn improvement_name(&self, id: usize) -> String {
        let row = self
            .f
            .rules()
            .section("IMPROVE")
            .and_then(|s| s.rows.get(id));
        let name = row.and_then(|r| r.first());
        name.map_or("?".into(), |n| n.to_string())
    }

    fn item(&self, item: i8) -> Value {
        match u8::try_from(item) {
            Ok(kind) => json!({"unit_type": kind, "name": self.unit_name(kind)}),
            Err(_) => {
                let id = usize::from(item.unsigned_abs());
                json!({"improvement": id, "name": self.improvement_name(id)})
            }
        }
    }

    fn advance_name(&self, id: usize) -> String {
        let defs = self.f.rules().tech_defs();
        defs.get(id).map_or("?".into(), |d| d.name.clone())
    }

    fn entity(list: &[Entity], index: i64) -> Result<Entity, String> {
        let wanted = usize::try_from(index).map_err(|_| "a negative index")?;
        let found = list.iter().copied().find(|e| e.slot == wanted);
        found.ok_or(format!("{index} is not there"))
    }

    fn date(&self, v: &HumanView) -> String {
        let labels = self.f.resources.labels.as_ref();
        let text = |(n, style)| engine::calendar::date_text(n, style, labels);
        v.observation.date.map_or(String::new(), text)
    }

    /// Objective cities: the file's marks. 1 point each, 3 for a major one.
    fn objectives(&self) -> Vec<Value> {
        let cities = self.f.saved.cities.iter().filter(|c| c.map_id() == 0);
        cities
            .filter_map(|c| {
                let points = match c.flags() {
                    f if f & 0x0400_0000 != 0 => 1,
                    f if f & 0x1000_0000 != 0 => 3,
                    _ => return None,
                };
                let name = &c.name();
                Some(json!({"city": name, "x": c.x(), "y": c.y(), "points": points}))
            })
            .collect()
    }

    fn hello(&self) -> Value {
        let r = self.f.rules();
        let v = self.s.view();
        let o = &v.observation;
        let row = |name: &str, i: usize| -> Vec<String> {
            let row = r.section(name).and_then(|s| s.rows.get(i));
            row.map_or(Vec::new(), |r| r.iter().map(|c| c.to_string()).collect())
        };
        let units: Vec<Value> = (0..r.unit_types())
            .map(|k| {
                json!({
                    "id": k, "name": self.unit_name(k as u8), "attack": r.unit_attack(k),
                    "defense": r.unit_defense(k), "move": r.unit_move(k).map(|m| m * o.movement_parts), "hp": r.unit_hits(k),
                    "firepower": r.unit_firepower(k), "cost": r.unit_cost(k), "hold": r.unit_hold(k),
                    "domain": r.unit_domain(k), "role": r.unit_role(k), "range": r.unit_range(k),
                    "requires": r.unit_prereq_raw(k), "obsolete_by": r.unit_until_raw(k),
                    "flags": r.unit_flags(k),
                })
            })
            .collect();
        let improvements: Vec<Value> = (1..67)
            .map(|k| {
                json!({"id": k, "name": self.improvement_name(k), "cost": r.improvement_cost(k),
                    "upkeep": r.improvement_upkeep(k), "requires": r.improvement_prereq_raw(k), "wonder": k > 39})
            })
            .collect();
        let terrain: Vec<Value> = (0..11)
            .map(|k| {
                json!({"id": k, "name": row("TERRAIN", k).first(), "move_cost": r.terrain_move_cost(k),
                    "defense": r.terrain_defense(k), "food": r.terrain_yield(k, 0),
                    "shields": r.terrain_yield(k, 1), "trade": r.terrain_yield(k, 2)})
            })
            .collect();
        let world = engine::boot(&self.f.saved, 0);
        let civs: Vec<Value> = (1..8u8)
            .filter(|&c| world.civ_alive(c))
            .map(|c| json!({"civ": c, "name": world.civ_name(c)}))
            .collect();
        let thresholds = self.f.saved.objectives.map(|t| {
            json!({"decisive_victory": t.decisive_victory, "marginal_victory": t.marginal_victory,
                "marginal_defeat": t.marginal_defeat, "decisive_defeat": t.decisive_defeat,
                "protagonist": t.protagonist()})
        });
        json!({
            "type": "hello", "version": 2, "player": self.civ, "civ": self.civ,
            "map": {"width": o.w2, "height": o.h, "flat": !o.wraps},
            "directions": [[1, -1], [2, 0], [1, 1], [0, 2], [-1, 1], [-2, 0], [-1, -1], [0, -2]],
            "city_squares": (0..21)
                .map(|k| [engine::yields::RADIUS_DX[k], engine::yields::RADIUS_DY[k]])
                .collect::<Vec<_>>(),
            "move_fragments": o.movement_parts,
            "unit_types": units, "improvements": improvements, "terrain": terrain,
            "advances": r.tech_defs().iter().enumerate()
                .map(|(i, d)| json!({"id": i, "name": d.name})).collect::<Vec<_>>(),
            "governments": r.government_names(),
            "scenario": {
                "file": self.f.files.path, "civs": civs,
                "last_turn": self.f.saved.calendar.as_ref().map(|c| c.maximum_turns),
                "objectives": self.objectives(), "thresholds": thresholds,
            },
        })
    }

    fn units(&self, v: &HumanView) -> Vec<Value> {
        (v.units.iter())
            .filter_map(|e| self.unit(v, e.slot))
            .collect()
    }

    fn unit(&self, v: &HumanView, slot: usize) -> Option<Value> {
        let e = v.units.iter().find(|e| e.slot == slot)?;
        let u = v.observation.units.iter().find(|u| u.index == slot)?;
        let health = v.unit_health.iter().find(|h| h.0 == slot);
        let orders = v.observation.unit_orders.iter().find(|o| o.0 == slot);
        let orders = orders.map_or(-1, |o| {
            if o.1 == 0xff {
                -1
            } else {
                i32::from(o.1 & 0x0f)
            }
        });
        let home = v.unit_homes.iter().find(|h| h.0 == slot).and_then(|h| h.1);
        let fuel = v.unit_fuel.iter().find(|f| f.0 == slot).map(|f| f.1);
        Some(json!({
            "index": slot, "id": e.id, "type": u.type_id, "name": self.unit_name(u.type_id),
            "x": u.x, "y": u.y, "moves_left": u.moves_left, "hp": health.map(|h| h.1),
            "hp_most": health.map(|h| h.2), "veteran": u.veteran, "orders": orders,
            "home_city": home, "fuel": fuel, "automated": v.automated.contains(&slot),
        }))
    }

    fn seen_units(&self, v: &HumanView) -> Vec<Value> {
        let foreign = v.observation.units.iter().filter(|u| u.owner != self.civ);
        foreign
            .map(|u| {
                let health = v.unit_health.iter().find(|h| h.0 == u.index);
                json!({"index": u.index, "owner": u.owner, "type": u.type_id, "name": self.unit_name(u.type_id),
                    "x": u.x, "y": u.y, "veteran": u.veteran, "hp": health.map(|h| h.1),
                    "hp_most": health.map(|h| h.2)})
            })
            .collect()
    }

    fn city(&self, v: &HumanView, slot: usize) -> Option<Value> {
        let o = &v.observation;
        let e = v.cities.iter().find(|e| e.slot == slot)?;
        let c = o.cities.iter().find(|c| c.index == slot)?;
        let money = o.city_economy.iter().find(|m| m.index == slot);
        let p = v.city_production.iter().find(|p| p.index == slot);
        let info = v.city_info.iter().find(|i| i.index == slot);
        let people = v.city_citizens.iter().find(|i| i.index == slot);
        let can = v.production_choices.iter().find(|p| p.0.slot == slot);
        let can = can.map_or(&[][..], |c| &c.1);
        let worked: Vec<usize> = people.map_or(Vec::new(), |p| {
            let tiles = p.radius.iter().enumerate();
            tiles.filter(|(_, t)| t.worked).map(|(i, _)| i).collect()
        });
        let own: Vec<Value> = info.map_or(Vec::new(), |i| {
            let list = i.improvements.iter();
            list.map(|b| json!({"id": b.id, "name": self.improvement_name(usize::from(b.id)), "wonder": b.wonder}))
                .collect()
        });
        Some(json!({
            "index": slot, "id": e.id, "name": c.name, "x": c.x, "y": c.y, "size": c.size,
            "building": c.building.map(|b| self.item(b)), "shield_box": c.shield_box,
            "required": p.and_then(|p| p.required), "turns": p.and_then(|p| p.turns),
            "price": p.and_then(|p| p.hurry.as_ref().ok().map(|q| q.price)),
            "no_price": p.and_then(|p| p.hurry.as_ref().err()),
            "food": money.map(|m| m.food_surplus), "shields": money.map(|m| m.net_shields),
            "tax": money.map(|m| m.finance.taxes), "science": money.map(|m| m.finance.science),
            "luxury": money.map(|m| m.finance.luxuries), "upkeep": money.map(|m| m.upkeep),
            "happy": money.map(|m| m.happy), "unhappy": money.map(|m| m.unhappy),
            "disorder": money.map(|m| m.unhappy > m.happy),
            "food_box": people.map(|p| p.food_box), "worked": worked,
            "specialists": people.map(|p| p.specialists.clone()),
            "support": v.city_support.iter().find(|s| s.0 == slot).map(|s| s.1),
            "improvements": own,
            "can_build": {
                "units": can.iter().filter(|i| **i >= 0).collect::<Vec<_>>(),
                "improvements": can.iter().filter(|i| **i < 0).map(|i| i.unsigned_abs()).collect::<Vec<_>>(),
            },
        }))
    }

    fn squares(&self, v: &HumanView, near: Option<At>) -> Vec<Value> {
        let o = &v.observation;
        let half = usize::from(o.w2 / 2);
        let seen = o.seen.iter().enumerate();
        seen.filter_map(|(i, t)| {
            let t = (*t)?;
            let (y, x) = (i / half, i % half * 2 + i / half % 2);
            if near.is_some_and(|n| usize::from(n.0).abs_diff(x) + usize::from(n.1).abs_diff(y) > 4)
            {
                return None;
            }
            let bits = o.improvements.get(i).copied().unwrap_or(0);
            Some(json!([
                x,
                y,
                t.terrain,
                u8::from(t.special),
                u8::from(t.river),
                bits
            ]))
        })
        .collect()
    }

    /// `turn`, or `state` when it is asked for.
    fn state(&self, kind: &str) -> Value {
        let v = self.s.view();
        let o = &v.observation;
        let rates = v.rates.as_ref();
        let known = |i: usize| o.techs.get(i / 8).is_some_and(|b| b >> (i % 8) & 1 != 0);
        let others: Vec<Value> = (v.contacts.iter())
            .map(|c| {
                json!({"civ": c.civilization, "name": c.name, "relation": format!("{:?}", c.relationship),
                    "talks": c.peace_talks_available})
            })
            .collect();
        // The walls stand on the map's picture of a city.
        let walled = |c: &engine::player::CityView| {
            let look = self.s.city_look(&self.styles, c.owner, c.size, (c.x, c.y));
            look.is_some_and(|l| l.walled)
        };
        let foreign: Vec<Value> = (o.cities.iter())
            .filter(|c| c.owner != self.civ)
            .map(|c| json!({"index": c.index, "owner": c.owner, "name": c.name, "x": c.x, "y": c.y, "size": c.size, "walled": walled(c)}))
            .collect();
        json!({
            "type": kind, "player": self.civ, "turn": o.turn, "date": self.date(&v),
            "civ": {
                "gold": o.treasury, "government": o.government, "tax": rates.map(|r| r.tax),
                "luxury": rates.map(|r| r.luxury), "science": rates.map(|r| r.science),
                "max_rate": rates.map(|r| r.cap), "researching": o.research.target,
                "research_progress": o.research.progress, "research_cost": o.research.cost,
                "advances": (0..100).filter(|&i| known(i)).collect::<Vec<_>>(),
            },
            "others": others, "units": self.units(&v), "seen_units": self.seen_units(&v),
            "cities": v.cities.iter().filter_map(|c| self.city(&v, c.slot)).collect::<Vec<_>>(),
            "seen_cities": foreign, "squares": self.squares(&v, None),
        })
    }

    /// What the person was told since the last look.
    fn news(&mut self) -> Vec<Value> {
        let v = self.s.view();
        let mut out = Vec::new();
        let message = |section: &str, text: String| json!({"type": "message", "section": section, "text": text});
        let fresh = (v.event_serial - self.events) as usize;
        for text in &v.event_texts[v.event_texts.len().saturating_sub(fresh)..] {
            out.push(message("EVENT", text.clone()));
        }
        self.events = v.event_serial;
        let fresh = (v.dispatch_serial - self.dispatches) as usize;
        for d in &v.dispatches[v.dispatches.len().saturating_sub(fresh)..] {
            out.push(self.dispatch(d));
        }
        self.dispatches = v.dispatch_serial;
        if self.notices_of != Some(v.observation.turn) && v.phase == Phase::Human {
            self.notices_of = Some(v.observation.turn);
            let city = |slot: &usize| {
                let c = v.observation.cities.iter().find(|c| c.index == *slot);
                c.map_or(format!("city {slot}"), |c| c.name.clone())
            };
            for n in &v.notices {
                let text = match n {
                    Notice::Grew(c) => format!("{} grew", city(c)),
                    Notice::Starved(c) => format!("{} starves", city(c)),
                    Notice::CityDestroyed(c) => format!("{} is destroyed", city(c)),
                    Notice::UnitDisbanded(c) => format!("a unit of {} disbanded", city(c)),
                    Notice::Production(c, Built::Unit(_)) => format!("{} built a unit", city(c)),
                    Notice::Production(c, Built::Improvement(i)) => {
                        format!(
                            "{} built {}",
                            city(c),
                            self.improvement_name(usize::from(*i))
                        )
                    }
                    other => format!("{other:?}"),
                };
                out.push(message("CITY", text));
            }
        }
        out
    }

    fn dispatch(&self, d: &Dispatch) -> Value {
        match d {
            Dispatch::Attacked {
                civ,
                kind,
                at,
                lost,
                won,
            } => {
                let names: Vec<String> = lost.iter().map(|k| self.unit_name(*k)).collect();
                let kind = kind.map(|k| self.unit_name(k));
                json!({"type": "message", "section": "ATTACKED", "civ": civ, "by": kind, "x": at.0, "y": at.1,
                    "lost": names, "won": won,
                    "text": format!("civ {civ}'s {} attacked at {},{}: {}, we lost {names:?}",
                        kind.clone().unwrap_or("unit".into()), at.0, at.1, if *won { "won" } else { "beaten off" })})
            }
            Dispatch::CityLost {
                civ,
                name,
                at,
                gold,
                razed,
            } => {
                json!({"type": "message", "section": "CITYCAPTURE", "civ": civ, "city": name, "x": at.0, "y": at.1,
                    "text": format!("civ {civ} took {name}, {gold} gold, razed {razed}")})
            }
            Dispatch::Spoke {
                civ,
                key,
                gold,
                about,
            } => {
                json!({"type": "message", "section": key, "civ": civ, "gold": gold,
                    "text": format!("civ {civ} says {key} {gold} {about:?}")})
            }
            other => json!({"type": "message", "section": "NEWS", "text": format!("{other:?}")}),
        }
    }

    /// The question that waits, and what each answer means.
    fn question(&self, d: &Decision) -> Value {
        let yes_no = |yes: &str, no: &str| json!([{"id": 0, "role": no}, {"id": 1, "role": yes}]);
        let (ask, options, mut with) = match d {
            Decision::Research {
                available, default, ..
            } => {
                let list = available.iter();
                let list: Vec<Value> = list
                    .map(|a| json!({"id": a, "advance": a, "text": self.advance_name(*a)}))
                    .collect();
                (
                    "research",
                    json!(list),
                    json!({"default": default.unwrap_or(available[0])}),
                )
            }
            Decision::Government { eligible, .. } => {
                let names = self.f.rules().government_names();
                let text = |g: &u8| names.get(usize::from(*g)).copied().unwrap_or("?");
                let list = eligible.iter();
                let list: Vec<Value> = list
                    .map(|g| json!({"id": g, "government": g, "text": text(g)}))
                    .collect();
                (
                    "government",
                    json!(list),
                    json!({"default": eligible.last()}),
                )
            }
            Decision::Rates { opening, .. } => (
                "rates",
                json!([{"id": 0, "role": "take"}]),
                json!({"default": 0, "tax": opening[0], "luxury": opening[1], "science": opening[2]}),
            ),
            Decision::Founding { .. } => (
                "city_name",
                yes_no("name", "cancel"),
                json!({"default": 1, "text": self.s.proposed_city_name()}),
            ),
            Decision::Ransom { city, gold, .. } => (
                "ransom",
                yes_no("pay", "refuse"),
                json!({"default": 0, "city": city.slot, "gold": gold}),
            ),
            Decision::Emissary {
                civ,
                key,
                gold,
                about,
                ..
            } => (
                "emissary",
                yes_no("accept", "refuse"),
                json!({"default": 0, "section": key, "civ": civ, "gold": gold, "about": format!("{about:?}")}),
            ),
            Decision::Talks { other, stage, .. } => (
                "talks",
                json!([{"id": 0, "role": "farewell"}, {"id": 1, "role": "peace"}, {"id": 2, "role": "offer"}, {"id": 3, "role": "back"}]),
                json!({"default": 0, "civ": other, "stage": format!("{stage:?}")}),
            ),
        };
        let m: &mut Map<String, Value> = with.as_object_mut().expect("an object");
        m.insert("type".into(), json!("question"));
        m.insert("ask".into(), json!(ask));
        m.insert("options".into(), options);
        with
    }

    fn answer(&self, d: &Decision, a: &Value, q: &Value) -> Result<Command, String> {
        let given = a["answer"].as_i64().or(q["default"].as_i64()).unwrap_or(0);
        let yes = given == 1;
        Ok(match d {
            Decision::Research { id, .. } => Command::Research {
                decision: *id,
                advance: given as usize,
            },
            Decision::Government { id, .. } => Command::Government {
                decision: *id,
                government: given as u8,
            },
            Decision::Rates { id, opening, .. } => Command::ReviewRates {
                decision: *id,
                science: a["science"].as_u64().map_or(opening[2], |n| n as u8),
                tax: a["tax"].as_u64().map_or(opening[0], |n| n as u8),
            },
            Decision::Founding { id, .. } if !yes => Command::CancelFound { decision: *id },
            Decision::Founding { id, .. } => {
                let proposed = q["text"].as_str().unwrap_or("New City");
                let name = a["text"].as_str().unwrap_or(proposed);
                Command::NameCity {
                    decision: *id,
                    name: engine::player::CityName::new(name)?,
                }
            }
            Decision::Ransom { id, .. } => Command::AnswerRansom {
                decision: *id,
                pay: yes,
            },
            Decision::Emissary { id, .. } => Command::AnswerEmissary { decision: *id, yes },
            Decision::Talks { id, .. } => Command::ReplyToTalks {
                decision: *id,
                reply: match given {
                    1 => TalksReply::PreviewPeace,
                    2 => TalksReply::OfferPeace,
                    3 => TalksReply::Back,
                    _ => TalksReply::Leave,
                },
            },
        })
    }

    /// Lets the others move and asks what is to be asked, until the person may give an order or the game is over.
    fn settle(&mut self, lines: &mut Lines) -> Result<Vec<Value>, String> {
        let mut told = Vec::new();
        loop {
            while self.s.phase() == Phase::Opponents {
                if self.s.advance(256) == 0 {
                    return Err("the round does not go on".into());
                }
            }
            told.extend(self.news());
            if self.s.deadline().is_some() || self.s.phase() != Phase::Human {
                return Ok(told);
            }
            if let Some(unit) = self.s.long_move_question() {
                submit(&mut self.s, Command::LongMove { unit, go_on: true })?;
                continue;
            }
            let Some(d) = self.s.view().decision else {
                return Ok(told);
            };
            let mut q = self.question(&d);
            // What was said before the question belongs to it.
            q["messages"] = json!(std::mem::take(&mut told));
            loop {
                self.say(&q);
                let a = lines.next()?;
                let sent = (self.answer(&d, &a, &q)).and_then(|c| Ok(submit(&mut self.s, c)?));
                match sent {
                    Ok(_) => break,
                    Err(why) => self.say(&json!({"type": "error", "error": why})),
                }
            }
        }
    }

    fn result_of_game(&self) -> Option<Value> {
        let v = self.s.view();
        if let Some(d) = self.s.deadline() {
            let o = objective_score(&d.board, self.civ, RULE);
            return Some(json!({
                "type": "game_over", "reason": "deadline", "turn": d.turn,
                "verdict": o.map(|o| o.verdict.name()), "won": o.is_some_and(|o| o.verdict.rank() < 2),
                "own": o.map(|o| o.own), "deciding": o.map(|o| o.deciding), "total": o.map(|o| o.total),
                "board": format!("{:016x}", d.board.checksum()),
            }));
        }
        (!matches!(v.phase, Phase::Human | Phase::Opponents)).then(|| {
            json!({"type": "game_over", "reason": format!("{:?}", v.phase), "turn": v.observation.turn,
                "won": null, "ending": format!("{:?}", v.ending), "event": format!("{:?}", v.game_over)})
        })
    }

    fn command(&self, a: &Value) -> Result<Command, String> {
        let v = self.s.view();
        let unit = || Self::entity(&v.units, number(a, "unit")?);
        let city = || Self::entity(&v.cities, number(a, "city")?);
        let any_city = || Self::entity(&v.known_cities, number(a, "city")?);
        let job = |job: u8| Ok::<_, String>(Command::TerrainJob { unit: unit()?, job });
        let sure = a["sure"].as_bool().unwrap_or(false);
        use engine::terrain_work as work;
        Ok(match a["action"].as_str().unwrap_or("") {
            "move" => {
                let (unit, to) = (unit()?, place(a)?);
                if sure {
                    return Ok(Command::MoveSure { unit, to });
                }
                if let Ok(engine::transport::Landfall::Unit(_)) = self.s.preview_landfall(unit, to)
                {
                    return Ok(Command::Landfall { unit, to });
                }
                if let Some((city, items)) = self.s.preview_caravan(unit, to)? {
                    return Err(format!(
                        "caravan options {items:?} at city {}: help_wonder or trade_route",
                        city.slot
                    ));
                }
                Command::Move { unit, to }
            }
            "goto" => Command::GoTo {
                unit: unit()?,
                to: place(a)?,
            },
            "found_city" => Command::BeginFound { unit: unit()? },
            "road" => job(work::ROAD)?,
            "irrigation" => job(work::IRRIGATE)?,
            "mine" => job(work::MINE)?,
            "transform" => job(work::TRANSFORM)?,
            "airbase" => job(work::AIRBASE)?,
            "fortress" => job(work::FORTRESS)?,
            "pollution" => job(work::POLLUTION)?,
            "pillage" => Command::Pillage {
                unit: unit()?,
                choice: a["choice"].as_u64().unwrap_or(0) as u8,
                sure,
            },
            "fortify" => Command::Fortify { unit: unit()? },
            "sentry" => Command::Sentry { unit: unit()? },
            "disband" => Command::Disband { unit: unit()? },
            "unload" => Command::Unload { unit: unit()? },
            "home_city" => Command::SetHomeCity { unit: unit()? },
            "automate" => Command::Automate { unit: unit()? },
            "wake" => Command::ClearOrders { unit: unit()? },
            "skip" => Command::Skip { unit: unit()? },
            "airlift" => {
                let city = Self::entity(&v.cities, number(a, "to_city")?)?;
                Command::Airlift {
                    unit: unit()?,
                    city,
                    risk: sure,
                }
            }
            "paradrop" => Command::Paradrop {
                unit: unit()?,
                to: place(a)?,
                sure,
            },
            "help_wonder" => Command::HelpWonder {
                unit: unit()?,
                city: city()?,
            },
            "trade_route" => Command::EstablishRoute {
                unit: unit()?,
                city: any_city()?,
            },
            "bribe" => Command::BribeUnit {
                unit: unit()?,
                to: place(a)?,
                sabotage: false,
            },
            "mission" => {
                let mission = number(a, "mission")? as u8;
                Command::DiplomatMission {
                    unit: unit()?,
                    city: any_city()?,
                    mission,
                    sure,
                }
            }
            "incite" => Command::InciteRevolt {
                unit: unit()?,
                city: any_city()?,
                choice: 1,
            },
            "build" => {
                let item = match (a["unit_type"].as_i64(), a["improvement"].as_i64()) {
                    (Some(k), _) => k,
                    (_, Some(i)) => -i,
                    _ => return Err("build: unit_type or improvement".into()),
                };
                Command::Production {
                    city: city()?,
                    item: item as i8,
                }
            }
            "buy" => {
                let city = city()?;
                let p = v.city_production.iter().find(|p| p.index == city.slot);
                Command::Buy {
                    city,
                    quote: p.ok_or("no production")?.hurry?,
                }
            }
            "sell" => {
                let city = city()?;
                let id = number(a, "improvement")?;
                let p = v
                    .city_production
                    .iter()
                    .find(|p| p.index == city.slot)
                    .ok_or("no production")?;
                let quote = p
                    .improvements
                    .iter()
                    .find(|i| i64::from(i.0) == id)
                    .ok_or("not there")?;
                Command::Sell {
                    city,
                    quote: quote.1?,
                }
            }
            "work" => Command::Worker {
                city: city()?,
                tile: number(a, "square")? as u8,
            },
            "specialist" => Command::Specialist {
                city: city()?,
                slot: number(a, "index")? as u8,
            },
            "rates" => Command::Rates {
                science: number(a, "science")? as u8,
                tax: number(a, "tax")? as u8,
            },
            "research_goal" => Command::Goal {
                advance: a["advance"].as_u64().map(|n| n as usize),
            },
            "revolution" => Command::Revolution,
            "talk" => Command::BeginTalks {
                other: number(a, "civ")? as u8,
            },
            "end_turn" => Command::EndTurn,
            other => return Err(format!("no action {other:?}")),
        })
    }

    /// A step into a city nobody defends is an order of its own; the clients choose it as this does.
    fn walk_in(&mut self, c: Command, why: &str) -> Result<Option<OrderResult>, String> {
        let (Command::Move { unit, to } | Command::MoveSure { unit, to }) = c else {
            return Err(why.into());
        };
        let v = self.s.view();
        let there = v.observation.cities.iter().find(|k| (k.x, k.y) == to);
        let there = there.filter(|_| why.contains("occupy it instead"));
        let city = there.and_then(|k| v.known_cities.iter().find(|e| e.slot == k.index));
        let city = *city.ok_or(why.to_string())?;
        let order = match c {
            Command::MoveSure { .. } => Command::OccupySure { unit, city },
            _ => Command::Occupy { unit, city },
        };
        Ok(submit(&mut self.s, order)?)
    }

    /// The questions a person's client can show, asked for before the first order that needs them.
    fn prepare(&mut self, command: &Command) -> Result<(), String> {
        if matches!(
            command,
            Command::GoTo { .. } | Command::Automate { .. } | Command::SetHomeCity { .. }
        ) && !self.s.asks_live_units()
        {
            submit(&mut self.s, Command::LiveUnits)?;
        }
        if *command == Command::EndTurn && !self.s.barbarians_move() && self.s.may_wake_barbarians()
        {
            submit(&mut self.s, Command::WakeBarbarians)?;
        }
        Ok(())
    }

    fn price(&self, a: &Value) -> Result<Value, String> {
        let v = self.s.view();
        let unit = Self::entity(&v.units, number(a, "unit")?)?;
        let city = Self::entity(&v.known_cities, number(a, "city")?)?;
        let u = v.observation.units.iter().find(|u| u.index == unit.slot);
        let c = v.observation.cities.iter().find(|c| c.index == city.slot);
        let (u, c) = (u.ok_or("no unit")?, c.ok_or("no city")?);
        if u.x.abs_diff(c.x) + u.y.abs_diff(c.y) != 2 {
            return Err("not beside the city".into());
        }
        let quote = self.s.preview_incite(unit, city)?;
        let quote = quote.map_err(|why| format!("{why:?}"))?;
        Ok(
            json!({"type": "result", "action": "price", "ok": true, "price": quote.price, "twice": quote.twice}),
        )
    }

    fn act(&mut self, a: &Value, lines: &mut Lines) -> Result<(), String> {
        let action = a["action"].as_str().unwrap_or("").to_string();
        let error =
            |why: String| json!({"type": "result", "action": action, "ok": false, "error": why});
        match action.as_str() {
            "state" => {
                self.say(&self.state("state"));
                return Ok(());
            }
            "save" => {
                let done = a["file"].as_str().ok_or("file".to_string()).and_then(|f| {
                    std::fs::write(f, self.s.checkpoint(&self.f.identity))
                        .map_err(|e| e.to_string())
                });
                self.say(&match done {
                    Ok(()) => json!({"type": "result", "action": action, "ok": true}),
                    Err(why) => error(why),
                });
                return Ok(());
            }
            "load" => {
                let text = a["file"].as_str().ok_or("file".to_string());
                let text = text.and_then(|f| std::fs::read_to_string(f).map_err(|e| e.to_string()));
                match text.and_then(|t| self.f.restore(&t)) {
                    Ok(s) => {
                        self.s = s;
                        let v = self.s.view();
                        (self.events, self.dispatches) = (v.event_serial, v.dispatch_serial);
                        self.over = false;
                        self.say(&json!({"type": "result", "action": action, "ok": true}));
                        self.settle(lines)?;
                        self.say(&self.state("turn"));
                    }
                    Err(why) => self.say(&error(why)),
                }
                return Ok(());
            }
            // What the price menu of Incite a Revolt shows a Diplomat beside the city.
            "price" => {
                self.say(&match self.price(a) {
                    Ok(v) => v,
                    Err(why) => error(why),
                });
                return Ok(());
            }
            _ if self.over => {
                self.say(&error("the game is over".into()));
                return Ok(());
            }
            _ => {}
        }
        let sent = self.command(a).and_then(|c| {
            self.prepare(&c)?;
            submit(&mut self.s, c).or_else(|why| self.walk_in(c, why))
        });
        let done = match sent {
            Ok(done) => done,
            Err(why) => {
                self.say(&error(why));
                return Ok(());
            }
        };
        let told = self.settle(lines)?;
        let v = self.s.view();
        let mut out = json!({"type": "result", "action": action, "ok": true, "messages": told});
        out["outcome"] = json!(done.as_ref().map(|d| d.to_string()));
        if let Some(OrderResult::Attacked { won }) = done {
            out["won"] = json!(won);
        }
        if let Some(slot) = a["unit"].as_u64() {
            let unit = self.unit(&v, slot as usize);
            if let Some(u) = &unit {
                let at = (
                    u["x"].as_u64().unwrap_or(0) as u16,
                    u["y"].as_u64().unwrap_or(0) as u16,
                );
                out["squares"] = json!(self.squares(&v, Some(at)));
            }
            out["unit"] = json!(unit);
        }
        if let Some(slot) = a["city"].as_u64() {
            out["city"] = json!(self.city(&v, slot as usize));
        }
        if action != "end_turn" {
            out["gold"] = json!(v.observation.treasury);
            out["seen_units"] = json!(self.seen_units(&v));
        }
        self.say(&out);
        if let Some(over) = self.result_of_game() {
            self.over = true;
            self.say(&over);
        } else if action == "end_turn" {
            self.say(&self.state("turn"));
        }
        Ok(())
    }
}

struct Lines(std::io::StdinLock<'static>);

impl Lines {
    /// The next message of the other program; an error ends the game.
    fn next(&mut self) -> Result<Value, String> {
        loop {
            let mut line = String::new();
            if self.0.read_line(&mut line).map_err(|e| e.to_string())? == 0 {
                return Err("end".into());
            }
            match serde_json::from_str::<Value>(&line) {
                Ok(v) if v.is_object() => return Ok(v),
                _ if line.trim().is_empty() => {}
                _ => println!("{}", json!({"type": "error", "error": "not a JSON object"})),
            }
        }
    }
}

fn main() -> Result<(), String> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [path, civ, seed, rest @ ..] = args.as_slice() else {
        return Err("seat SCENARIO CIV SEED [POLICY]".into());
    };
    let civ: u8 = civ.parse().map_err(|_| "CIV is a number")?;
    let seed: u64 = seed.parse().map_err(|_| "SEED is a number")?;
    let policy = AiPolicy::parse(rest.first().map_or("original-units-1", String::as_str))?;
    let f = Files::load(path, civ)?;
    if policy == AiPolicy::OriginalUnits1 {
        let events = f.files.events.as_ref();
        if let Some(why) = engine::native_ai::seat_blocker(&f.saved, f.rules(), events, civ) {
            return Err(format!("the original's AI does not play this seat: {why}"));
        }
    }
    let s = f.start(civ, policy, seed)?;
    let mut seat = Seat {
        styles: CityStyles::of(f.rules(), &f.files.bytes),
        f,
        s,
        civ,
        events: 0,
        dispatches: 0,
        notices_of: None,
        over: false,
    };
    let mut lines = Lines(std::io::stdin().lock());
    seat.say(&seat.hello());
    let run = |seat: &mut Seat, lines: &mut Lines| -> Result<(), String> {
        let told = seat.settle(lines)?;
        let mut first = seat.state("turn");
        first["messages"] = json!(told);
        seat.say(&first);
        loop {
            let a = lines.next()?;
            seat.act(&a, lines)?;
        }
    };
    match run(&mut seat, &mut lines) {
        Err(why) if why == "end" => Ok(()),
        other => other,
    }
}
