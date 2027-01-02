//! What the seat hears and says, as JSON (`docs/play/protocol.md`): one implementation for `examples/seat.rs`, where another
//! program holds the whole game, and for the clients, where it holds a person's side beside them. Nothing goes out that
//! the seat does not see ([`HumanSession::view`]), besides which cities are the scenario's objectives and its thresholds.

use crate::resources::Resources;
use crate::tidings;
use engine::city_look::CityStyles;
use engine::human::{
    Decision, Dispatch, Entity, HumanSession, HumanView, Notice, Phase, Report, ReportFamily,
};
use engine::player::OrderResult;
use engine::production::Built;
use engine::research::TechTree;
use engine::totpp::ways::{Cost, Ways};
use engine::victory::{objective_score, ObjectiveCountRule};
use serde_json::{json, Map, Value};
use std::rc::Rc;
use std::sync::Arc;
use tot_kit::{Rules, SaveFile};

type At = (u16, u16);

/// As the installation's ToTPP counts, a major objective for three; `arena` counts so too.
const RULE: ObjectiveCountRule = ObjectiveCountRule::TotppMajorObjectives;

/// The tables of `hello` that a scenario's rules may change during the game.
const TABLES: [&str; 6] = [
    "move_fragments",
    "ways",
    "unit_types",
    "improvements",
    "terrain",
    "terrain_of_maps",
];

/// What is known of the game from its file.
struct Known {
    /// The scenario's path, and its file; a generated world has neither.
    path: Option<String>,
    saved: Option<SaveFile>,
    styles: CityStyles,
    labels: Option<tot_kit::Labels>,
    civ: u8,
}

/// How much of the news has been told.
#[derive(Clone, Default)]
struct Told {
    events: u64,
    dispatches: u64,
    notices_of: Option<i16>,
}

pub struct Voice {
    known: Rc<Known>,
    told: Told,
    /// The tables of `hello` as last told.
    tables: Value,
    /// What the tables were last compared by.
    basis: Option<Basis>,
}

/// All that the tables of `hello` come from. The rules by what is derived from them once: it is made anew after any change.
#[derive(Clone)]
struct Basis {
    rules: Arc<TechTree>,
    ways: Ways,
    parts: u32,
    squares: usize,
}

impl Basis {
    fn of(s: &HumanSession) -> Self {
        let o = &s.glance().observation;
        Self {
            rules: TechTree::of(s.rules_in_force()),
            ways: o.ways,
            parts: o.movement_parts,
            squares: o.seen.len(),
        }
    }

    fn same(&self, other: &Self) -> bool {
        let figures = |b: &Self| (b.ways, b.parts, b.squares);
        Arc::ptr_eq(&self.rules, &other.rules) && figures(self) == figures(other)
    }
}

impl Voice {
    /// `path` is the scenario's in the installation, `bytes` its file.
    pub fn new(resources: &Resources, path: &str, bytes: &[u8], civ: u8) -> Result<Self, String> {
        Ok(Self {
            known: Rc::new(Known {
                path: Some(path.into()),
                saved: Some(tot_kit::parse_sav(bytes).map_err(|e| e.to_string())?),
                styles: CityStyles::of(&resources.rules, bytes),
                labels: resources.labels.clone(),
                civ,
            }),
            told: Told::default(),
            tables: Value::Null,
            basis: None,
        })
    }

    /// For a generated world: no scenario, no objectives, and of the civilizations only the seat's own is named beforehand.
    pub fn of_a_world(resources: &Resources, styles: &CityStyles, civ: u8) -> Self {
        Self {
            known: Rc::new(Known {
                path: None,
                saved: None,
                styles: styles.clone(),
                labels: resources.labels.clone(),
                civ,
            }),
            told: Told::default(),
            tables: Value::Null,
            basis: None,
        }
    }

    /// Another one that has told as much, for a copy of the game.
    pub fn copy(&self) -> Self {
        Self {
            known: self.known.clone(),
            told: self.told.clone(),
            tables: self.tables.clone(),
            basis: self.basis.clone(),
        }
    }

    fn ear<'a>(&'a self, s: &'a HumanSession) -> Ear<'a> {
        Ear {
            s,
            known: &self.known,
        }
    }

    /// The first word: the rules, the civs and the scenario's objectives.
    pub fn hello(&mut self, s: &HumanSession) -> Value {
        self.tables = self.ear(s).hello();
        self.basis = Some(Basis::of(s));
        self.tables.clone()
    }

    /// `turn`, or `state` when it is asked for.
    pub fn state(&mut self, s: &HumanSession, kind: &str) -> Value {
        let changed = self.changes(s);
        self.ear(s).state(kind, changed)
    }

    /// The tables of `hello` that are other now than when they were last told.
    fn changes(&mut self, s: &HumanSession) -> Value {
        let now = Basis::of(s);
        if self.basis.as_ref().is_some_and(|then| then.same(&now)) {
            return Value::Object(Map::new());
        }
        self.basis = Some(now);
        let hello = self.ear(s).hello();
        let mut changed = Map::new();
        for table in TABLES {
            if hello[table] != self.tables[table] {
                changed.insert(table.into(), hello[table].clone());
            }
        }
        if !changed.is_empty() {
            self.tables = hello;
        }
        changed.into()
    }

    /// What the person was told since the last look.
    pub fn news(&mut self, s: &HumanSession) -> Vec<Value> {
        let mut told = std::mem::take(&mut self.told);
        let news = self.ear(s).news(&mut told);
        self.told = told;
        news
    }

    /// All that has happened so far has been told.
    pub fn heard(&mut self, s: &HumanSession) {
        let v = s.glance();
        (self.told.events, self.told.dispatches) = (v.event_serial, v.dispatch_serial);
    }

    /// The question that waits, and what each answer means.
    pub fn question(&self, s: &HumanSession, d: &Decision) -> Value {
        self.ear(s).question(d)
    }

    /// "Continue moving unit?", where the game was told to ask it.
    pub fn long_move_question(&self, unit: Entity) -> Value {
        json!({"type": "question", "ask": "long_move", "unit": unit.slot, "default": 1,
            "options": [{"id": 0, "role": "stop"}, {"id": 1, "role": "go on"}]})
    }

    /// What an order came to, after the others have moved and all questions are answered.
    pub fn result(
        &self,
        s: &HumanSession,
        a: &Value,
        done: Option<&OrderResult>,
        told: Vec<Value>,
    ) -> Value {
        self.ear(s).result(a, done, told)
    }

    /// `game_over`, once the game is.
    pub fn result_of_game(&self, s: &HumanSession) -> Option<Value> {
        self.ear(s).result_of_game()
    }

    /// What the price menu of Incite a Revolt shows a Diplomat beside the city.
    pub fn price(&self, s: &HumanSession, a: &Value) -> Result<Value, String> {
        self.ear(s).price(a)
    }

    /// What each of several rates would bring, asked at once. It is no order.
    pub fn rates(&self, s: &HumanSession, a: &Value) -> Result<Value, String> {
        let asked = a["rates"]
            .as_array()
            .ok_or("rates: a list of {tax, science}")?;
        if asked.is_empty() || asked.len() > MOST_RATES {
            return Err(format!("rates: 1 to {MOST_RATES} at once"));
        }
        let of = |one: &Value| {
            let tenths = |key: &str| {
                let n = one[key].as_u64().and_then(|n| u8::try_from(n).ok());
                n.ok_or(format!("rates: {key} is a number from 0 to 10"))
            };
            let (tax, science) = (tenths("tax")?, tenths("science")?);
            Ok(match s.preview_rates_of(science, tax) {
                Ok((q, riots, lost)) => {
                    json!({"tax": tax, "science": science, "luxury": q.luxury, "taxes": q.taxes,
                    "taxes_lost": lost, "upkeep": q.maintenance, "research": q.science_output, "luxuries": q.luxuries, "disorder": riots})
                }
                Err(why) => json!({"tax": tax, "science": science, "error": why}),
            })
        };
        let rates = asked
            .iter()
            .map(of)
            .collect::<Result<Vec<Value>, String>>()?;
        Ok(json!({"type": "result", "action": "would_rates", "ok": true, "rates": rates}))
    }
}

/// So many rates can be asked at once: more than there are.
const MOST_RATES: usize = 66;

/// The game as the seat sees it.
struct Ear<'a> {
    s: &'a HumanSession,
    known: &'a Known,
}

impl tidings::Names for Ear<'_> {
    fn civ(&self, civ: u8) -> engine::human::CivNames {
        self.s.names_of(civ)
    }

    fn own(&self) -> u8 {
        self.known.civ
    }

    fn item(&self, item: i8) -> String {
        match u8::try_from(item) {
            Ok(kind) => self.unit_name(kind),
            Err(_) => self.improvement_name(usize::from(item.unsigned_abs())),
        }
    }

    fn advance(&self, id: usize) -> String {
        self.advance_name(id)
    }

    fn place(&self, at: At) -> String {
        format!("at {},{}", at.0, at.1)
    }

    /// The seat speaks the engine's own words; the section names the original's box.
    fn game_text(&self, _: &str) -> Option<String> {
        None
    }
}

impl Ear<'_> {
    /// The rules in force: scripts write into them, and an author may exchange them.
    fn rules(&self) -> &Rules {
        self.s.rules_in_force()
    }

    fn unit_name(&self, kind: u8) -> String {
        let names = self.rules().unit_names();
        names.get(usize::from(kind)).unwrap_or(&"?").to_string()
    }

    fn improvement_name(&self, id: usize) -> String {
        let row = self.rules().section("IMPROVE").and_then(|s| s.rows.get(id));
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
        let defs = self.rules().tech_defs();
        defs.get(id).map_or("?".into(), |d| d.name.clone())
    }

    fn date(&self, v: &HumanView) -> String {
        let labels = self.known.labels.as_ref();
        let text = |(n, style)| engine::calendar::date_text(n, style, labels);
        v.observation.date.map_or(String::new(), text)
    }

    /// Objective cities: the file's marks. 1 point each, 3 for a major one.
    fn objectives(&self) -> Vec<Value> {
        let cities = self.known.saved.iter().flat_map(|f| &f.cities);
        let cities = cities.filter(|c| c.map_id() == 0);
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
        let r = self.rules();
        let v = self.s.look();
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
        let tree = TechTree::of(r);
        let improvements: Vec<Value> = (1..67)
            .map(|k| {
                json!({"id": k, "name": self.improvement_name(k), "cost": r.improvement_cost(k),
                    "upkeep": r.improvement_upkeep(k), "requires": r.improvement_prereq_raw(k), "wonder": k > 39})
            })
            .collect();
        // A scenario may use more grounds than eleven, and close some to all units. Another map has its own by the same numbers.
        let terrain = |map: usize| -> Vec<Value> {
            (0..16)
                .map(|id| {
                    let k = engine::several_maps::ground_row(map) + id;
                    json!({"id": id, "name": row("TERRAIN", k).first(), "move_cost": r.terrain_move_cost(k),
                        "defense": r.terrain_defense(k), "food": r.terrain_yield(k, 0),
                        "shields": r.terrain_yield(k, 1), "trade": r.terrain_yield(k, 2),
                        "closed": engine::terrain_work::impassable(r, k)})
                })
                .collect()
        };
        let maps = o.seen.len() / self.surface().max(1);
        let of_maps = (maps > 1).then(|| (0..maps).map(terrain).collect::<Vec<_>>());
        let saved = self.known.saved.as_ref();
        let civs: Vec<Value> = match saved.map(|f| engine::boot(f, 0)) {
            Some(world) => (1..8u8)
                .filter(|&c| world.civ_alive(c))
                .map(|c| json!({"civ": c, "name": world.civ_name(c)}))
                .collect(),
            None => {
                let own = self.known.civ;
                vec![json!({"civ": own, "name": self.s.names_of(own).plural})]
            }
        };
        let thresholds = saved.and_then(|f| f.objectives).map(|t| {
            json!({"decisive_victory": t.decisive_victory, "marginal_victory": t.marginal_victory,
                "marginal_defeat": t.marginal_defeat, "decisive_defeat": t.decisive_defeat,
                "protagonist": t.protagonist()})
        });
        json!({
            "type": "hello", "version": 2, "commit": super::own_commit(), "characters": self.s.sheet_mark().map(|m| format!("{m:016x}")), "corrections": self.s.corrections_in_force(), "player": self.known.civ, "civ": self.known.civ,
            "difficulty": self.s.difficulty(),
            "barbarian_level": self.s.barbarian_level(),
            "difficulty_of_file": saved.map(|f| f.difficulty),
            "barbarian_level_of_file": saved.map(|f| f.barbarian_level),
            "map": {"width": o.w2, "height": o.h, "flat": !o.wraps, "maps": maps},
            "directions": [[1, -1], [2, 0], [1, 1], [0, 2], [-1, 1], [-2, 0], [-1, -1], [0, -2]],
            "city_squares": (0..21)
                .map(|k| [engine::yields::RADIUS_DX[k], engine::yields::RADIUS_DY[k]])
                .collect::<Vec<_>>(),
            "move_fragments": o.movement_parts, "ways": self.ways(),
            "unit_types": units, "improvements": improvements, "terrain": terrain(0), "terrain_of_maps": of_maps,
            "advances": r.tech_defs().iter().enumerate()
                .map(|(i, d)| json!({"id": i, "name": d.name, "requires": tree.techs.get(i).map(|t| t.prereqs)})).collect::<Vec<_>>(),
            "governments": r.government_names(),
            "scenario": {
                "file": self.known.path, "civs": civs,
                "last_turn": saved.and_then(|f| f.calendar.as_ref()).map(|c| c.maximum_turns),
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
        let foreign = v
            .observation
            .units
            .iter()
            .filter(|u| u.owner != self.known.civ);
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
        let surface = self.surface().max(1);
        let seen = o.seen.iter().enumerate();
        seen.filter_map(|(i, t)| {
            let t = (*t)?;
            let (map, i_there) = (i / surface, i % surface);
            let (y, x) = (i_there / half, i_there % half * 2 + i_there / half % 2);
            let (x, y) = engine::several_maps::place_on(map, (x as u16, y as u16));
            let (x, y) = (usize::from(x), usize::from(y));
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

    /// How many squares one map has.
    fn surface(&self) -> usize {
        let o = &self.s.glance().observation;
        usize::from(o.w2 / 2) * usize::from(o.h)
    }

    /// `turn`, or `state` when it is asked for.
    fn state(&self, kind: &str, changed: Value) -> Value {
        let v = self.s.look();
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
            let look = self
                .s
                .city_look(&self.known.styles, c.owner, c.size, (c.x, c.y));
            look.is_some_and(|l| l.walled)
        };
        let foreign: Vec<Value> = (o.cities.iter())
            .filter(|c| c.owner != self.known.civ)
            .map(|c| json!({"index": c.index, "owner": c.owner, "name": c.name, "x": c.x, "y": c.y, "size": c.size, "walled": walled(c)}))
            .collect();
        let mut out = json!({
            "type": kind, "player": self.known.civ, "turn": o.turn, "date": self.date(&v),
            "civ": {
                "gold": o.treasury, "government": o.government, "tax": rates.map(|r| r.tax),
                "luxury": rates.map(|r| r.luxury), "science": rates.map(|r| r.science),
                "max_rate": rates.map(|r| r.cap), "researching": o.research.target,
                "research_progress": o.research.progress, "research_cost": o.research.cost,
                "advances": (0..tot_kit::MOST_ADVANCES).filter(|&i| known(i)).collect::<Vec<_>>(),
            },
            "others": others, "units": self.units(&v), "seen_units": self.seen_units(&v),
            "cities": v.cities.iter().filter_map(|c| self.city(&v, c.slot)).collect::<Vec<_>>(),
            "seen_cities": foreign, "squares": self.squares(&v, None), "rules": changed,
        });
        // The spaceships as the window F10 shows them.
        let ships = self.s.ships();
        if !ships.is_empty() {
            let row = |s: &engine::human::ShipSeen| {
                json!({"civ": s.civ, "launched": s.ship.flags & engine::spaceship::LAUNCHED != 0, "parts": s.ship.parts, "chance": s.figures.chance,
                    "flight": s.figures.flight, "arrival": s.figures.arrival})
            };
            out["ships"] = ships.iter().map(row).collect();
        }
        if let Some(wonders) = self.wonders() {
            out["wonders"] = wonders;
        }
        out
    }

    /// Where wonders are points, as F7 lists them for everybody: each with its city's slot and name and whose that is, null for a lost one.
    fn wonders(&self) -> Option<Value> {
        let flags = self.known.saved.as_ref()?.ai_state.scenario_flags;
        if flags.is_none_or(|f| f & 4 == 0) {
            return None;
        }
        let Report::WorldWonders(rows) = self.s.any_report(ReportFamily::Wonders) else {
            return None;
        };
        let row = |w: &engine::human::WorldWonderRow| {
            let (index, name, owner) = w.city.clone()?;
            Some(json!({"index": index, "city": name, "owner": owner}))
        };
        let rows = rows
            .iter()
            .map(|w| json!({"wonder": w.wonder, "in": row(w)}));
        Some(rows.collect())
    }

    /// What a square costs a land unit by road, by railroad and along a river; null: the ground's own cost.
    fn ways(&self) -> Value {
        let parts = |c: Cost| match c {
            Cost::Parts(n) => Some(n),
            Cost::Ground => None,
        };
        let w = self.s.glance().observation.ways;
        json!({"road": parts(w.road), "rail": parts(w.rail), "river": parts(w.river)})
    }

    /// What the person was told since the last look.
    fn news(&self, told: &mut Told) -> Vec<Value> {
        let v = self.s.glance();
        let mut out = Vec::new();
        let message = |section: &str, text: String| json!({"type": "message", "section": section, "text": text});
        let fresh = (v.event_serial - told.events) as usize;
        for text in &v.event_texts[v.event_texts.len().saturating_sub(fresh)..] {
            out.push(message("EVENT", text.clone()));
        }
        told.events = v.event_serial;
        let fresh = (v.dispatch_serial - told.dispatches) as usize;
        for d in &v.dispatches[v.dispatches.len().saturating_sub(fresh)..] {
            out.push(self.dispatch(d));
        }
        told.dispatches = v.dispatch_serial;
        if told.notices_of != Some(v.observation.turn) && v.phase == Phase::Human {
            told.notices_of = Some(v.observation.turn);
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
            other => {
                json!({"type": "message", "section": tidings::section(other), "text": tidings::text(other, self)})
            }
        }
    }

    /// The question that waits, and what each answer means.
    fn question(&self, d: &Decision) -> Value {
        let yes_no = |yes: &str, no: &str| json!([{"id": 0, "role": no}, {"id": 1, "role": yes}]);
        let (ask, options, mut with) = match d {
            Decision::Research { available, .. } => {
                let list = available.iter();
                let list: Vec<Value> = list
                    .map(|a| json!({"id": a, "advance": a, "text": self.advance_name(*a)}))
                    .collect();
                (
                    "research",
                    json!(list),
                    json!({"default": super::proposed(d)}),
                )
            }
            Decision::Government { eligible, .. } => {
                let names = self.rules().government_names();
                let text = |g: &u8| names.get(usize::from(*g)).copied().unwrap_or("?");
                let list = eligible.iter();
                let list: Vec<Value> = list
                    .map(|g| json!({"id": g, "government": g, "text": text(g)}))
                    .collect();
                (
                    "government",
                    json!(list),
                    json!({"default": super::proposed(d)}),
                )
            }
            Decision::Rates { opening, .. } => (
                "rates",
                json!([{"id": 0, "role": "take"}]),
                json!({"default": 0, "tax": opening[0], "luxury": opening[1], "science": opening[2]}),
            ),
            Decision::ShipPart { open, .. } => {
                let names = [
                    "",
                    "propulsion",
                    "fuel",
                    "habitation",
                    "life support",
                    "solar panels",
                ];
                let list = open
                    .iter()
                    .map(|&k| json!({"id": k, "text": names[usize::from(k)]}));
                (
                    "ship_part",
                    json!(list.collect::<Vec<Value>>()),
                    json!({"default": super::proposed(d)}),
                )
            }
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
                match *key {
                    // A no is a war here: it takes one who says so.
                    "VIOLATOR" | "VIOLATORS" => {
                        let troops = self.s.troops_in_question(*civ);
                        let troops: Vec<Value> = (troops.into_iter())
                            .map(|t| json!({"unit": self.unit_name(t.kind), "at": [t.at.0, t.at.1], "goes_to": t.home}))
                            .collect();
                        let city = about.city.and_then(|c| self.s.city_named(c.into()));
                        json!({"default": 1, "section": key, "civ": civ, "gold": gold, "about": format!("{about:?}"), "city": city, "troops": troops})
                    }
                    _ => {
                        json!({"default": 0, "section": key, "civ": civ, "gold": gold, "about": format!("{about:?}")})
                    }
                },
            ),
            // An emissary that the person has sent.
            Decision::Audience {
                civ, key, choices, ..
            } => (
                "audience",
                (choices.iter().enumerate())
                    .map(|(id, choice)| json!({"id": id, "role": format!("{choice:?}")}))
                    .collect(),
                json!({"default": 0, "section": key, "civ": civ}),
            ),
            Decision::Script { question, .. } => (
                "script",
                question
                    .options
                    .iter()
                    .enumerate()
                    .map(|(id, role)| json!({"id": id, "role": role}))
                    .collect(),
                json!({"default": 0, "title": question.title, "text": question.text}),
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

    fn result_of_game(&self) -> Option<Value> {
        let v = self.s.glance();
        if let Some(d) = self.s.deadline() {
            let o = objective_score(&d.board, self.known.civ, RULE);
            return Some(json!({
                "type": "game_over", "reason": "deadline", "turn": d.turn,
                "verdict": o.map(|o| o.verdict.name()), "won": o.is_some_and(|o| o.verdict.rank() < 2),
                "own": o.map(|o| o.own), "deciding": o.map(|o| o.deciding), "total": o.map(|o| o.total),
                "board": format!("{:016x}", d.board.checksum()),
            }));
        }
        (!matches!(v.phase, Phase::Human | Phase::Opponents)).then(|| {
            // A generated world has no verdict of a scenario's: who conquers all or arrives first has won.
            use engine::victory::Cause;
            let cause = v.ending.filter(|_| self.known.path.is_none()).map(|e| e.cause);
            let won = cause.map(|c| matches!(c, Cause::Conquest | Cause::Spaceship));
            json!({"type": "game_over", "reason": format!("{:?}", v.phase), "turn": v.observation.turn,
                "verdict": cause.map(|c| format!("{c:?}")), "board": format!("{:016x}", self.s.board()), "won": won, "ending": format!("{:?}", v.ending), "event": format!("{:?}", v.game_over)})
        })
    }

    fn price(&self, a: &Value) -> Result<Value, String> {
        let v = self.s.glance();
        let one = |list: &[Entity], key: &str| -> Result<Entity, String> {
            let index = a[key].as_u64().ok_or(format!("{key} is a number"))? as usize;
            let found = list.iter().find(|e| e.slot == index).copied();
            found.ok_or(format!("no such {key}: {index}"))
        };
        let (unit, city) = (one(&v.units, "unit")?, one(&v.known_cities, "city")?);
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

    /// What an order came to, after the others have moved and all questions are answered.
    fn result(&self, a: &Value, done: Option<&OrderResult>, told: Vec<Value>) -> Value {
        let action = a["action"].as_str().unwrap_or("");
        // A step changes nothing that a city makes, as far as anybody is told.
        let v = match a["city"].is_u64() {
            true => self.s.look(),
            false => self.s.glance(),
        };
        let mut out = json!({"type": "result", "action": action, "ok": true, "messages": told});
        out["outcome"] = json!(done.map(|d| d.to_string()));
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
        if matches!(action, "key" | "pick") {
            // The unit in hand now: a script may have made another, a gun's shells for one.
            out["active"] = json!(self.s.unit_of_scripts().map(|u| u.slot));
        }
        if action != "end_turn" {
            out["gold"] = json!(v.observation.treasury);
            out["seen_units"] = json!(self.seen_units(&v));
        }
        out
    }
}
