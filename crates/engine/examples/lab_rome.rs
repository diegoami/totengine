//! The lab's scripted West Rome in Fall of Rome (#855, #882): a player in the person's seat that
//! sends the commands a client sends and knows what a client shows ([`HumanSession::view`]), and
//! besides which cities are objectives, read from the scenario file.
//!
//! cargo run --release -p engine --example lab_rome -- play SCENARIO BOT SEED STRATEGY OUT.cth [TURNS]
//! cargo run --release -p engine --example lab_rome -- replay SCENARIO OUT.cth
//!
//! cargo run --release -p engine --example lab_rome -- bench SCENARIO BOT SEED
//!
//! `bench` gives BOT every seat, West Rome's too. LAB_STORY=1 prints when objectives changed hands.
//! BOT plays the other seats. `play` writes the engine's checkpoint and prints the result at the
//! deadline; `replay` makes the game again from it in a process of its own and prints the same line,
//! with the checksum of the deadline's board. The checkpoint derives from the installation's files:
//! keep it private.
use engine::campaign::AiPolicy;
use engine::events::EventEngine;
use engine::human::{
    Command, ContactRelationship, Decision, Entity, HumanSession, HumanView, Phase, Request,
    ScenarioInput, TalksReply,
};
use engine::player::UnitView;
use engine::victory::{objective_score, ObjectiveCountRule};
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use tot_kit::Rules;

const DEPS: &str = "totengine-scenario-dependencies 1\nlab\n";
const WALLS: i8 = -8;
const GOLD: i8 = -38;

type At = (u16, u16);

struct Files {
    bytes: Vec<u8>,
    rules: Rules,
    events: String,
}

impl Files {
    fn load(path: &str) -> Result<Self, String> {
        let file = Path::new(path);
        let beside = |wanted: &str| {
            let dir = std::fs::read_dir(file.parent()?).ok()?;
            let entry = dir
                .flatten()
                .find(|e| e.file_name().to_string_lossy().eq_ignore_ascii_case(wanted))?;
            Some(tot_kit::latin1(&std::fs::read(entry.path()).ok()?))
        };
        Ok(Self {
            bytes: std::fs::read(file).map_err(|e| e.to_string())?,
            rules: tot_kit::parse_rules(&beside("Rules.txt").ok_or("no Rules.txt beside it")?),
            events: beside("Events.txt").ok_or("no Events.txt beside it")?,
        })
    }

    fn events(&self) -> Option<EventEngine> {
        tot_kit::parse_events(&self.events)
            .ok()
            .map(EventEngine::new)
    }
}

/// How the seat is played. `EndTurn` is the control.
#[derive(Clone, Copy, PartialEq)]
enum Strategy {
    EndTurn,
    /// Garrisons by the worth of a city, walls and hurried defenders, peace where it is offered.
    Hold,
    /// The same, and lost objectives are taken back.
    Retake,
    /// [`Strategy::Hold`], and safe cities pay for it with caravans.
    Trade,
    /// Garrisons, but the enemies beside a city are killed by the odds, idle buildings are sold,
    /// and spare attackers retake objectives.
    Active,
}

/// The objectives of West Rome turn by turn: each change with its place, points and new owner.
#[derive(Default)]
struct Story {
    held: BTreeMap<At, u8>,
    points: Vec<(i16, i32)>,
    lines: Vec<String>,
}

impl Story {
    fn note(&mut self, v: &HumanView, worth: &BTreeMap<At, i32>) {
        let turn = v.observation.turn;
        let mut points = 0;
        for c in &v.observation.cities {
            let at = (c.x, c.y);
            let w = worth.get(&at).copied().unwrap_or(0);
            points += if c.owner == 1 { w } else { 0 };
            let old = self.held.insert(at, c.owner);
            if w > 0 && old.is_some_and(|o| o != c.owner && (o == 1 || c.owner == 1)) {
                let sign = if c.owner == 1 { '+' } else { '-' };
                let (name, other) = (&c.name, if c.owner == 1 { old.unwrap() } else { c.owner });
                self.lines.push(format!("{turn}:{sign}{w} {name}({other})"));
            }
        }
        self.points.push((turn, points));
    }

    fn print(&self) {
        let every = |t: &&(i16, i32)| {
            [1, 2, 3, 5, 10, 20, 30, 40, 50, 60, 70, 80, 90, 100, 110].contains(&t.0)
        };
        let row: Vec<String> = (self.points.iter())
            .filter(every)
            .map(|(t, p)| format!("{t}:{p}"))
            .collect();
        println!("points {}", row.join(" "));
        println!("story {}", self.lines.join(", "));
    }
}

struct Player<'a> {
    s: HumanSession,
    rules: &'a Rules,
    strategy: Strategy,
    /// Objective points by place.
    worth: BTreeMap<At, i32>,
    sent: usize,
    routes: usize,
    tried: BTreeSet<usize>,
    tune: BTreeMap<String, usize>,
    story: Story,
    refused: BTreeMap<String, usize>,
}

fn apart(o: &HumanView, a: At, b: At) -> i32 {
    let w2 = i32::from(o.observation.w2);
    let mut dx = (i32::from(a.0) - i32::from(b.0)).abs();
    if o.observation.wraps {
        dx = dx.min(w2 - dx);
    }
    let dy = (i32::from(a.1) - i32::from(b.1)).abs();
    // Steps on the diamond grid.
    dy.max((dx + dy) / 2)
}

impl Player<'_> {
    /// What the seat can build and what it earns, on standard output.
    fn means(&self) {
        let v = self.s.view();
        let names = self.rules.unit_names();
        let mut can: BTreeMap<i8, usize> = BTreeMap::new();
        for i in v.production_choices.iter().flat_map(|c| &c.1) {
            *can.entry(*i).or_default() += 1;
        }
        let can: Vec<String> = (can.iter())
            .map(|(i, n)| match usize::try_from(*i) {
                Ok(k) => format!("{}x{n}", names.get(k).unwrap_or(&"?")),
                _ => format!("{i}x{n}"),
            })
            .collect();
        let (taxes, upkeep) = (v.observation.city_economy.iter())
            .fold((0, 0), |s, e| (s.0 + e.finance.taxes, s.1 + e.upkeep));
        let shields: i32 = v
            .observation
            .city_economy
            .iter()
            .map(|e| e.net_shields)
            .sum();
        let mut kinds: BTreeMap<u8, usize> = BTreeMap::new();
        for u in v.observation.units.iter().filter(|u| u.owner == 1) {
            *kinds.entry(u.type_id).or_default() += 1;
        }
        let kinds: Vec<String> = (kinds.iter())
            .map(|(k, n)| format!("{n} {}", names[usize::from(*k)]))
            .collect();
        println!(
            "turn {} gold {} taxes {taxes} upkeep {upkeep} shields {shields} rates {:?} research {:?} contacts {:?}\n  can {}\n  has {}",
            v.observation.turn,
            v.observation.treasury,
            v.rates,
            v.observation.research.target,
            v.contacts
                .iter()
                .map(|c| (c.civilization, c.relationship, c.peace_talks_available))
                .collect::<Vec<_>>(),
            can.join(", "),
            kinds.join(", ")
        );
    }

    /// Notes which objectives West Rome holds, for the story of a game.
    fn note(&mut self) {
        let v = self.s.view();
        self.story.note(&v, &self.worth);
    }

    fn send(&mut self, command: Command) -> bool {
        let revision = self.s.view().revision;
        let sent = self.s.next_request_id().and_then(|id| {
            self.s.submit(Request {
                civ: 1,
                revision,
                id,
                command,
            })
        });
        match sent {
            Ok(_) => self.sent += 1,
            Err(why) => *self.refused.entry(why.into()).or_default() += 1,
        }
        sent.is_ok()
    }

    fn attack(&self, kind: u8) -> f64 {
        let k = usize::from(kind);
        let hits = f64::from(self.rules.unit_hits(k).unwrap_or(1));
        let fire = f64::from(self.rules.unit_firepower(k).unwrap_or(1));
        f64::from(self.rules.unit_attack(k).unwrap_or(0)) * hits * fire
    }

    fn defense(&self, kind: u8) -> f64 {
        let k = usize::from(kind);
        let hits = f64::from(self.rules.unit_hits(k).unwrap_or(1));
        let fire = f64::from(self.rules.unit_firepower(k).unwrap_or(1));
        f64::from(self.rules.unit_defense(k).unwrap_or(0)) * hits * fire
    }

    fn soldier(&self, u: &UnitView) -> bool {
        self.rules.unit_domain(usize::from(u.type_id)) == Some(0)
            && self.rules.unit_attack(usize::from(u.type_id)).unwrap_or(0) > 0
            && self.rules.unit_role(usize::from(u.type_id)).unwrap_or(0) < 5
    }

    /// Foreign soldiers in sight that may attack.
    fn enemies(&self, v: &HumanView) -> Vec<UnitView> {
        let quiet: BTreeSet<u8> = (v.contacts.iter())
            .filter(|c| {
                matches!(
                    c.relationship,
                    ContactRelationship::Peace | ContactRelationship::Alliance
                )
            })
            .map(|c| c.civilization)
            .collect();
        (v.observation.units.iter())
            .filter(|u| u.owner != 1 && !quiet.contains(&u.owner) && self.soldier(u))
            .cloned()
            .collect()
    }

    /// A number of the policy, which LAB_TUNE ("major=4 price=900") may replace for a trial.
    fn knob(&self, name: &str, usual: usize) -> usize {
        self.tune.get(name).copied().unwrap_or(usual)
    }

    fn worth(&self, at: At) -> i32 {
        self.worth.get(&at).copied().unwrap_or(0)
    }

    /// Defenders a city should have.
    fn need(&self, v: &HumanView, at: At, enemies: &[UnitView]) -> usize {
        let near = (enemies.iter())
            .filter(|u| apart(v, (u.x, u.y), at) <= 3)
            .count();
        if self.strategy == Strategy::Active {
            // Money is there; what a city can feed is the limit.
            let near = near.div_ceil(2);
            return match self.worth(at) {
                3.. => self.knob("major", 3) + near.min(5),
                1 | 2 => self.knob("minor", 2) + near.min(4),
                _ => self.knob("other", 1) + near.min(self.knob("othermore", 1)),
            };
        }
        let base = match self.worth(at) {
            3.. => 2,
            1 | 2 => 2,
            _ => 1,
        };
        let more = match self.worth(at) {
            0 => near.div_ceil(3).min(2),
            _ => near.div_ceil(2).min(4),
        };
        base + more
    }

    fn entity(v: &HumanView, slot: usize) -> Option<Entity> {
        v.units.iter().copied().find(|e| e.slot == slot)
    }

    fn garrisons(&self, v: &HumanView) -> BTreeMap<At, Vec<UnitView>> {
        let mut out: BTreeMap<At, Vec<UnitView>> = BTreeMap::new();
        for u in &v.observation.units {
            if u.owner == 1 && self.soldier(u) {
                out.entry((u.x, u.y)).or_default().push(u.clone());
            }
        }
        out
    }

    fn turn(&mut self) {
        if self.strategy == Strategy::EndTurn {
            return;
        }
        self.talk();
        if self.strategy == Strategy::Active {
            self.economize();
            self.strike_by_odds();
            self.post();
            self.build();
            self.strike_by_odds();
            self.rest();
            return;
        }
        self.strike();
        self.post();
        self.build();
        if self.strategy == Strategy::Trade {
            self.trade();
        }
        if self.strategy == Strategy::Retake {
            self.strike();
        }
        self.rest();
    }

    /// Peace with whoever will hear of it.
    fn talk(&mut self) {
        let v = self.s.view();
        for c in v.contacts.iter().filter(|c| c.peace_talks_available) {
            if (v.observation.turn + i16::from(c.civilization)) % 3 != 0
                || matches!(
                    c.relationship,
                    ContactRelationship::Peace | ContactRelationship::Alliance
                )
                || !self.send(Command::BeginTalks {
                    other: c.civilization,
                })
            {
                continue;
            }
            for reply in [
                TalksReply::PreviewPeace,
                TalksReply::OfferPeace,
                TalksReply::Leave,
            ] {
                if let Some(Decision::Talks { id, .. }) = self.s.view().decision {
                    self.send(Command::ReplyToTalks {
                        decision: id,
                        reply,
                    });
                }
            }
        }
    }

    /// The chance that an attack wins, by the original's rounds: each costs the loser the winner's
    /// firepower, out of ten points for each hit.
    fn odds(&self, a: (u8, f64), d: (u8, f64), bonus: f64) -> f64 {
        let k = |u: u8| usize::from(u);
        let strength = f64::from(self.rules.unit_attack(k(a.0)).unwrap_or(0)) * 8.;
        let holds = f64::from(self.rules.unit_defense(k(d.0)).unwrap_or(1)) * 8. * bonus;
        let p = if strength > holds {
            1. - holds / (2. * strength)
        } else {
            strength / (2. * holds)
        };
        let fire = |u: u8| f64::from(self.rules.unit_firepower(k(u)).unwrap_or(1)).max(1.);
        let life =
            |u: (u8, f64)| 10. * f64::from(self.rules.unit_hits(k(u.0)).unwrap_or(1)).max(1.) * u.1;
        let wins = (life(d) / fire(a.0)).ceil().max(1.) as usize;
        let losses = (life(a) / fire(d.0)).ceil().max(1.) as usize;
        // So many won rounds before so many lost ones.
        let (mut chance, mut term) = (0., p.powi(wins as i32));
        for lost in 0..losses {
            chance += term;
            term *= (1. - p) * (wins + lost) as f64 / (lost + 1) as f64;
        }
        chance
    }

    fn ground(&self, v: &HumanView, at: At) -> f64 {
        let i = usize::from(at.1) * usize::from(v.observation.w2 / 2) + usize::from(at.0 / 2);
        let tile = v.observation.seen.get(i).copied().flatten();
        let row = tile.map_or(2, |t| {
            self.rules
                .terrain_defense(usize::from(t.terrain))
                .unwrap_or(2)
        });
        f64::from(row) / 2.
    }

    /// Every attack from where a unit stands whose odds are worth it, the surest first.
    fn strike_by_odds(&mut self) {
        for _ in 0..60 {
            let v = self.s.view();
            let calm: BTreeSet<u8> = (v.contacts.iter())
                .filter(|c| c.relationship != ContactRelationship::War)
                .map(|c| c.civilization)
                .collect();
            let foes: Vec<UnitView> = (v.observation.units.iter())
                .filter(|u| u.owner != 1 && !calm.contains(&u.owner))
                .filter(|u| self.rules.unit_domain(usize::from(u.type_id)) == Some(0))
                .cloned()
                .collect();
            let health = |slot: usize| {
                let row = v.unit_health.iter().find(|h| h.0 == slot);
                row.map_or(1., |h| f64::from(h.1) / f64::from(h.2.max(1)))
            };
            let posts = self.garrisons(&v);
            let cities: BTreeMap<At, u8> = (v.observation.cities.iter())
                .map(|c| ((c.x, c.y), c.owner))
                .collect();
            let mut best: Option<(f64, Entity, At)> = None;
            for &unit in &v.units {
                let Some(u) = v.observation.units.iter().find(|u| u.index == unit.slot) else {
                    continue;
                };
                if u.moves_left < 3 || !self.soldier(u) || self.tried.contains(&unit.slot) {
                    continue;
                }
                let here = (u.x, u.y);
                let alone =
                    cities.get(&here) == Some(&1) && posts.get(&here).map_or(0, Vec::len) < 2;
                let mut tiles: BTreeMap<At, Vec<&UnitView>> = BTreeMap::new();
                for f in foes.iter().filter(|f| apart(&v, here, (f.x, f.y)) == 1) {
                    tiles.entry((f.x, f.y)).or_default().push(f);
                }
                for (at, stack) in tiles {
                    let city = cities.contains_key(&at);
                    let bonus = if city { 3. } else { self.ground(&v, at) * 1.25 };
                    let win = (stack.iter())
                        .map(|f| {
                            self.odds(
                                (u.type_id, health(u.index)),
                                (f.type_id, health(f.index)),
                                bonus,
                            )
                        })
                        .fold(1., f64::min);
                    let price = |k: u8| {
                        f64::from(self.rules.unit_cost(usize::from(k)).unwrap_or(5)).min(15.)
                    };
                    let prize = price(stack[0].type_id) + 3. + 6. * f64::from(self.worth(at));
                    let value = win * prize - (1. - win) * price(u.type_id);
                    // The last defender goes only for a sure thing: he comes back to an open gate.
                    if win < if alone { 0.9 } else { 0.55 } || value <= 0. {
                        continue;
                    }
                    if best.is_none_or(|b| win * 10. + value > b.0) {
                        best = Some((win * 10. + value, unit, at));
                    }
                }
            }
            let Some((_, unit, to)) = best else { break };
            if !self.send(Command::Move { unit, to }) {
                self.tried.insert(unit.slot);
            }
        }
        self.tried.clear();
        self.strike();
    }

    /// Sells one building a turn in each city where the treasury gains and nobody riots or starves.
    fn economize(&mut self) {
        for city in self.s.view().cities {
            // A quote names the treasury, which the last sale changed.
            let v = self.s.view();
            let row = v.city_production.iter().find(|p| p.index == city.slot);
            let Some(row) = row else { continue };
            let mut best = None;
            for (improvement, quote) in &row.improvements {
                // Palace, barracks, walls and the coast's guns stay.
                if matches!(improvement, 1 | 2 | 8 | 28) {
                    continue;
                }
                let Ok(quote) = quote else { continue };
                let Ok(p) = self.s.preview_sale(city, *improvement) else {
                    continue;
                };
                let (a, b) = (&p.after, &p.before);
                let gain = (a.taxes - a.upkeep) - (b.taxes - b.upkeep);
                let safe = (a.unhappy <= a.happy || a.unhappy <= b.unhappy)
                    && (a.food_surplus >= 0 || a.food_surplus >= b.food_surplus)
                    && a.net_shields >= b.net_shields;
                if gain > 0 && safe && best.is_none_or(|(g, _)| gain > g) {
                    best = Some((gain, *quote));
                }
            }
            if let Some((_, quote)) = best {
                self.send(Command::Sell { city, quote });
            }
        }
    }

    /// Attacks beside a unit that promise well, and empty cities beside it.
    fn strike(&mut self) {
        for _ in 0..3 {
            let v = self.s.view();
            let enemies = self.enemies(&v);
            let posts = self.garrisons(&v);
            let own: BTreeSet<At> = (v.observation.cities.iter())
                .filter(|c| c.owner == 1)
                .map(|c| (c.x, c.y))
                .collect();
            let mut acted = false;
            for unit in v.units.clone() {
                let v = self.s.view();
                let Some(u) = v.observation.units.iter().find(|u| u.index == unit.slot) else {
                    continue;
                };
                if u.moves_left < 3 || !self.soldier(u) {
                    continue;
                }
                let here = (u.x, u.y);
                // An empty foreign city beside us.
                let open = v.observation.cities.iter().find(|c| {
                    c.owner != 1
                        && apart(&v, here, (c.x, c.y)) == 1
                        && !v.observation.units.iter().any(|e| (e.x, e.y) == (c.x, c.y))
                        && !v.contacts.iter().any(|k| {
                            k.civilization == c.owner
                                && k.relationship == ContactRelationship::Peace
                        })
                });
                if let Some(c) = open {
                    let city = v.known_cities.iter().copied().find(|e| e.slot == c.index);
                    if city.is_some_and(|city| self.send(Command::Occupy { unit, city })) {
                        acted = true;
                        continue;
                    }
                }
                let inside = own.contains(&here);
                let left = posts.get(&here).map_or(0, Vec::len);
                if inside && left <= self.need(&v, here, &[]) {
                    continue;
                }
                let health = |slot: usize| {
                    let row = v.unit_health.iter().find(|h| h.0 == slot);
                    row.map_or(1., |h| f64::from(h.1) / f64::from(h.2.max(1)))
                };
                // The best defender of each tile beside us; a city or a fortified post counts more.
                let mut tiles: BTreeMap<At, f64> = BTreeMap::new();
                for e in enemies.iter().filter(|e| apart(&v, here, (e.x, e.y)) == 1) {
                    let at = (e.x, e.y);
                    let city = v.observation.cities.iter().any(|c| (c.x, c.y) == at);
                    let bonus = if city { 2. } else { 1.2 };
                    let d = self.defense(e.type_id) * health(e.index) * bonus;
                    let old = tiles.entry(at).or_default();
                    *old = old.max(d);
                }
                let force = self.attack(u.type_id) * health(u.index);
                let best = tiles
                    .into_iter()
                    .filter(|(_, d)| force > 1.3 * d)
                    .max_by(|a, b| {
                        let gain = |t: &(At, f64)| {
                            let city = self.worth(t.0) as f64;
                            city * 4. + force / t.1.max(1.)
                        };
                        gain(a).total_cmp(&gain(b))
                    });
                if let Some((to, _)) = best {
                    acted |= self.send(Command::Move { unit, to });
                }
            }
            if !acted {
                return;
            }
        }
    }

    /// Sends spare soldiers to the cities that lack them, the worthiest and most threatened first,
    /// and with [`Strategy::Retake`] the best attackers against lost objectives nearby.
    fn post(&mut self) {
        let v = self.s.view();
        let enemies = self.enemies(&v);
        let mut posts = self.garrisons(&v);
        let orders: BTreeMap<usize, u8> = v.observation.unit_orders.iter().copied().collect();
        let cities: Vec<At> = (v.observation.cities.iter())
            .filter(|c| c.owner == 1)
            .map(|c| (c.x, c.y))
            .collect();
        let mut want: Vec<(i32, At, usize)> = Vec::new();
        let mut spare: Vec<UnitView> = Vec::new();
        for &at in &cities {
            let need = self.need(&v, at, &enemies);
            let mut there = posts.remove(&at).unwrap_or_default();
            there.sort_by(|a, b| self.defense(b.type_id).total_cmp(&self.defense(a.type_id)));
            if there.len() > need {
                spare.extend(there.split_off(need));
            } else if there.len() < need {
                want.push((self.worth(at) * 10 + need as i32, at, need - there.len()));
            }
        }
        // Who stands in the open is on his way or free.
        for stack in posts.into_values() {
            let free = |u: &UnitView| orders.get(&u.index).is_none_or(|o| o & 0x0f != 0x0c);
            spare.extend(stack.into_iter().filter(|u| free(u)));
        }
        spare.retain(|u| u.moves_left > 0);
        want.sort_by_key(|w| std::cmp::Reverse(w.0));
        for (_, at, count) in want {
            for _ in 0..count {
                let near = (spare.iter().enumerate())
                    .map(|(i, u)| (apart(&v, (u.x, u.y), at), i))
                    .filter(|(d, _)| *d <= 12)
                    .min();
                let Some((_, i)) = near else { break };
                let u = spare.swap_remove(i);
                if let Some(unit) = Self::entity(&v, u.index) {
                    self.send(Command::GoTo { unit, to: at });
                }
            }
        }
        if !matches!(self.strategy, Strategy::Retake | Strategy::Active) {
            return;
        }
        // Whose cities are open to attack, and what taking one is worth in steps of the way there.
        let calm: BTreeSet<u8> = (v.contacts.iter())
            .filter(|c| c.relationship != ContactRelationship::War)
            .map(|c| c.civilization)
            .collect();
        let active = self.strategy == Strategy::Active;
        let reach = if active {
            self.knob("reach", 12) as i32
        } else {
            9
        };
        let lost: Vec<(At, i32)> = (v.observation.cities.iter())
            .filter(|c| c.owner != 1 && !calm.contains(&c.owner))
            .map(|c| ((c.x, c.y), c.owner, self.worth((c.x, c.y))))
            .filter(|(_, _, worth)| active || *worth > 0)
            .map(|(at, owner, worth)| {
                let huns = if owner == 7 {
                    self.knob("huns", 2) as i32
                } else {
                    0
                };
                (at, 3 * worth + huns)
            })
            .collect();
        for u in spare {
            let here = (u.x, u.y);
            let goal = (lost.iter())
                .filter(|(at, _)| apart(&v, here, *at) <= reach)
                .map(|&(at, prize)| (apart(&v, here, at) - prize, at))
                .min();
            let (Some((_, at)), true) = (goal, self.attack(u.type_id) >= 40.) else {
                continue;
            };
            if apart(&v, here, at) <= 1 {
                continue;
            }
            // To the free tile beside it that is nearest to us.
            let beside = [
                (1, 1),
                (1, -1),
                (-1, 1),
                (-1, -1),
                (2, 0),
                (-2, 0),
                (0, 2),
                (0, -2),
            ]
            .into_iter()
            .map(|(dx, dy)| (at.0.wrapping_add_signed(dx), at.1.wrapping_add_signed(dy)))
            .filter(|t| {
                !v.observation
                    .units
                    .iter()
                    .any(|e| (e.x, e.y) == *t && e.owner != 1)
            })
            .min_by_key(|t| apart(&v, here, *t));
            if let (Some(to), Some(unit)) = (beside, Self::entity(&v, u.index)) {
                self.send(Command::GoTo { unit, to });
            }
        }
    }

    /// What each city builds, and what the treasury hurries.
    fn build(&mut self) {
        let v = self.s.view();
        let enemies = self.enemies(&v);
        let posts = self.garrisons(&v);
        let mut hurry: Vec<(i32, Entity)> = Vec::new();
        for &city in &v.cities {
            let Some(c) = v.observation.cities.iter().find(|c| c.index == city.slot) else {
                continue;
            };
            let at = (c.x, c.y);
            let choices = v.production_choices.iter().find(|p| p.0 == city);
            let choices = choices.map(|p| p.1.as_slice()).unwrap_or_default();
            let have = posts.get(&at).map_or(0, Vec::len);
            let need = self.need(&v, at, &enemies);
            let near = enemies
                .iter()
                .filter(|e| apart(&v, (e.x, e.y), at) <= 3)
                .count();
            let units = || {
                choices.iter().copied().filter(|&i| {
                    let k = i as usize;
                    // Rows after the last unit are remarks of the file.
                    (0..61).contains(&i)
                        && self.rules.unit_domain(k) == Some(0)
                        && self.rules.unit_role(k).unwrap_or(9) < 5
                })
            };
            let guard = units().max_by(|a, b| {
                let worth = |i: i8| {
                    let cost = f64::from(self.rules.unit_cost(i as usize).unwrap_or(99));
                    self.defense(i as u8).powf(1.5) / cost.max(1.)
                };
                worth(*a).total_cmp(&worth(*b))
            });
            let sword = units().max_by(|a, b| {
                let worth = |i: i8| {
                    let cost = f64::from(self.rules.unit_cost(i as usize).unwrap_or(99));
                    self.attack(i as u8).powf(1.5) / cost.max(1.)
                };
                worth(*a).total_cmp(&worth(*b))
            });
            let walls = choices.contains(&WALLS).then_some(WALLS);
            let killer = units().find(|&i| self.rules.unit_attack(i as usize) >= Some(15));
            let armed = posts.get(&at).into_iter().flatten();
            let killers =
                armed.filter(|u| self.rules.unit_attack(usize::from(u.type_id)) >= Some(8));
            let killers = killers.count();
            let active = self.strategy == Strategy::Active;
            // While there is money every city arms for the campaign.
            let rich = usize::from(v.observation.treasury > self.knob("rich", 1000) as i32);
            let wanted = match self.worth(at) {
                0 => 1 + near / 3 + rich * self.knob("arm", 1),
                _ => self.knob("killers", 2) + near / 2,
            };
            let kill = active && killer.is_some() && killers < wanted;
            let item = if kill && have >= 2 && near > 0 {
                killer
            } else if active && self.worth(at) > 0 && have >= 2 && walls.is_some() {
                walls
            } else if kill && have >= need {
                killer
            } else if have < need {
                guard
            } else if self.worth(at) > 0 && walls.is_some() {
                walls
            } else if self.strategy == Strategy::Retake && have < need + 2 {
                sword
            } else if let Some(caravan) = self
                .caravan(choices)
                .filter(|_| self.strategy == Strategy::Trade && near == 0 && c.size > 3)
            {
                Some(caravan)
            } else if have < need + 1 {
                guard
            } else {
                choices.contains(&GOLD).then_some(GOLD).or(guard)
            };
            if let Some(item) = item.filter(|i| Some(*i) != c.building) {
                if let Ok(quote) = self.s.preview_production(city, item) {
                    self.send(Command::QuotedProduction { city, quote });
                }
            }
            let economy = v
                .observation
                .city_economy
                .iter()
                .find(|e| e.index == city.slot);
            let feeds = economy.is_some_and(|e| e.net_shields > 0);
            if active {
                if feeds || have < 2 || near > 0 {
                    let missing = need.saturating_sub(have) as i32;
                    hurry.push((self.worth(at) * 10 + missing * 8 + near as i32 * 3, city));
                }
            } else if item != Some(GOLD) && (have < need || (near > 0 && self.worth(at) > 0)) {
                let missing = need.saturating_sub(have) as i32;
                hurry.push((self.worth(at) * 10 + missing * 5 + near as i32, city));
            }
        }
        hurry.sort_by_key(|h| std::cmp::Reverse(h.0));
        for (_, city) in hurry {
            let v = self.s.view();
            let row = v.city_production.iter().find(|p| p.index == city.slot);
            if let Some(Ok(quote)) = row.map(|p| p.hurry) {
                let purse = v.observation.treasury;
                let (keep, most) = if self.strategy == Strategy::Active {
                    (150, self.knob("price", 1500) as i32)
                } else {
                    (60, 400)
                };
                if quote.price <= purse - keep && quote.price < most {
                    self.send(Command::Buy { city, quote });
                }
            }
        }
    }

    fn caravan(&self, choices: &[i8]) -> Option<i8> {
        let trader = |i: &i8| *i >= 0 && self.rules.unit_role(*i as usize) == Some(7);
        choices.iter().copied().find(trader)
    }

    /// Caravans go to a city far enough to pay and near enough to be reached, and trade there.
    fn trade(&mut self) {
        let v = self.s.view();
        let enemies = self.enemies(&v);
        let safe: Vec<At> = (v.observation.cities.iter())
            .filter(|c| c.owner == 1)
            .map(|c| (c.x, c.y))
            .filter(|&at| !enemies.iter().any(|e| apart(&v, (e.x, e.y), at) <= 2))
            .collect();
        for unit in v.units.clone() {
            let v = self.s.view();
            let Some(u) = v.observation.units.iter().find(|u| u.index == unit.slot) else {
                continue;
            };
            if self.rules.unit_role(usize::from(u.type_id)) != Some(7) || u.moves_left == 0 {
                continue;
            }
            if let Ok(Some((city, ..))) = self.s.preview_goto_gate(unit) {
                if self.send(Command::EstablishRoute { unit, city }) {
                    self.routes += 1;
                    continue;
                }
            }
            let here = (u.x, u.y);
            if v.observation
                .unit_orders
                .iter()
                .any(|o| o.0 == u.index && o.1 & 0x0f == 0x0c)
            {
                continue;
            }
            let mut goals: Vec<(i32, At)> = (safe.iter())
                .map(|&at| (apart(&v, here, at), at))
                .filter(|(d, _)| (6..=20).contains(d))
                .collect();
            goals.sort_by_key(|g| std::cmp::Reverse(g.0));
            for (_, to) in goals.into_iter().take(6) {
                if self.send(Command::GoTo { unit, to }) {
                    break;
                }
            }
            if let Ok(Some((city, ..))) = self.s.preview_goto_gate(unit) {
                self.routes += usize::from(self.send(Command::EstablishRoute { unit, city }));
            }
        }
    }

    /// Whoever is left in a city digs in.
    fn rest(&mut self) {
        let v = self.s.view();
        let orders: BTreeMap<usize, u8> = v.observation.unit_orders.iter().copied().collect();
        for unit in v.units.clone() {
            let Some(u) = v.observation.units.iter().find(|u| u.index == unit.slot) else {
                continue;
            };
            let idle = orders.get(&u.index).is_none_or(|&o| o == 0xff);
            if idle && u.moves_left > 0 && self.soldier(u) {
                self.send(Command::Fortify { unit });
            }
        }
    }

    /// Answers a question; true when the round or the turn goes on by it.
    fn answer(&mut self, decision: Decision) -> bool {
        let v = self.s.view();
        let command = match decision {
            Decision::Research {
                id,
                available,
                default,
            } => Command::Research {
                decision: id,
                advance: default.unwrap_or(available[0]),
            },
            Decision::Ransom { id, city, gold } => {
                let c = v.observation.cities.iter().find(|c| c.index == city.slot);
                let worth = c.map_or(0, |c| self.worth((c.x, c.y)));
                Command::AnswerRansom {
                    decision: id,
                    pay: self.strategy != Strategy::EndTurn && gold < 700 * worth,
                }
            }
            // Peace is worth a little gold.
            Decision::Emissary { id, gold, .. } => Command::AnswerEmissary {
                decision: id,
                yes: self.strategy != Strategy::EndTurn
                    && gold <= (v.observation.treasury / 3).max(50),
            },
            Decision::Government { id, eligible } => Command::Government {
                decision: id,
                government: eligible.iter().copied().max().unwrap_or(1),
            },
            Decision::Rates { id, opening, .. } => Command::ReviewRates {
                decision: id,
                science: opening[2],
                tax: opening[0],
            },
            Decision::Talks { id, .. } => Command::ReplyToTalks {
                decision: id,
                reply: TalksReply::Leave,
            },
            Decision::Founding { id, .. } => Command::CancelFound { decision: id },
        };
        self.send(command)
    }

    fn play(&mut self, turns: i16) -> Result<(), String> {
        if self.s.may_run_opening_events() {
            self.send(Command::OpeningEvents);
        }
        if self.s.may_close_terrain() {
            self.send(Command::CloseTerrain);
        }
        self.send(Command::AskLongMoves);
        self.send(Command::LiveUnits);
        let mut played = -1;
        loop {
            while self.s.phase() == Phase::Opponents {
                if self.s.advance(256) == 0 {
                    return Err("the round does not go on".into());
                }
            }
            let v = self.s.view();
            if v.phase != Phase::Human || v.observation.turn >= turns {
                return Ok(());
            }
            if let Some(decision) = v.decision {
                if !self.answer(decision) {
                    return Err(format!("no answer was accepted: {:?}", self.refused));
                }
            } else if let Some(unit) = self.s.long_move_question() {
                self.send(Command::LongMove { unit, go_on: true });
            } else if played < v.observation.turn {
                played = v.observation.turn;
                self.note();
                if std::env::var_os("LAB_MEANS").is_some() && played % 15 == 0 {
                    self.means();
                }
                self.turn();
            } else {
                if !self.s.barbarians_move() && self.s.may_wake_barbarians() {
                    self.send(Command::WakeBarbarians);
                }
                if !self.send(Command::EndTurn) {
                    return Err(format!("the turn does not end: {:?}", self.refused));
                }
            }
        }
    }
}

fn result(s: &HumanSession) -> String {
    let v = s.view();
    let Some(d) = s.deadline() else {
        return format!("turn {}: no deadline reached", v.observation.turn);
    };
    let rule = ObjectiveCountRule::TotppMajorObjectives;
    match objective_score(&d.board, 1, rule) {
        Some(o) => format!(
            "turn {} board {:016x}: {} of {} objectives, {}",
            d.turn,
            d.board.checksum(),
            o.own,
            o.total,
            o.verdict.name()
        ),
        None => "no objectives".into(),
    }
}

/// Objective points by place, as ToTPP counts them.
fn worth_of(saved: &tot_kit::SaveFile) -> BTreeMap<At, i32> {
    (saved.cities.iter())
        .filter(|c| c.map_id() == 0)
        .map(|c| {
            let points = match c.flags() {
                f if f & 0x0400_0000 != 0 => 1,
                f if f & 0x1000_0000 != 0 => 3,
                _ => 0,
            };
            ((c.x(), c.y()), points)
        })
        .collect()
}

/// The bench: a computer in every seat, and the story of West Rome's objectives.
fn bench(files: &Files, bot: &str, seed: u64) -> Result<(), String> {
    let input = ScenarioInput {
        path: "FallRome/ROMFALL.scn",
        snapshot: &files.bytes,
        rules: files.rules.clone(),
        events: files.events(),
    };
    let mut s = HumanSession::watch_scenario(input, 1, AiPolicy::parse(bot)?, seed)?;
    let saved = tot_kit::parse_sav(&files.bytes).map_err(|e| e.to_string())?;
    let worth = worth_of(&saved);
    let mut story = Story::default();
    story.note(&s.view(), &worth);
    while let Some(step) = s.watch_step() {
        if step.civ.is_none() {
            let v = s.view();
            story.note(&v, &worth);
            if v.observation.turn >= 111 {
                break;
            }
        }
    }
    println!("{bot} seed {seed} bench | {}", result(&s));
    if std::env::var_os("LAB_STORY").is_some() {
        story.print();
    }
    Ok(())
}

fn main() -> Result<(), String> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    match args[..] {
        ["play", path, bot, seed, strategy, out, ref rest @ ..] => {
            let files = Files::load(path)?;
            let policy = AiPolicy::parse(bot)?;
            let seed: u64 = seed.parse().map_err(|_| "seed")?;
            let strategy = match strategy {
                "end-turn" => Strategy::EndTurn,
                "hold" => Strategy::Hold,
                "retake" => Strategy::Retake,
                "trade" => Strategy::Trade,
                "active" => Strategy::Active,
                other => return Err(format!("no strategy {other}")),
            };
            let turns = rest
                .first()
                .map_or(Ok(111), |t| t.parse())
                .map_err(|_| "turns")?;
            let input = ScenarioInput {
                path: "FallRome/ROMFALL.scn",
                snapshot: &files.bytes,
                rules: files.rules.clone(),
                events: files.events(),
            };
            let s = HumanSession::scenario_initialized_current(input, 1, policy, seed, DEPS)?;
            let saved = tot_kit::parse_sav(&files.bytes).map_err(|e| e.to_string())?;
            let worth = worth_of(&saved);
            let mut p = Player {
                s,
                rules: &files.rules,
                strategy,
                worth,
                sent: 0,
                routes: 0,
                tried: BTreeSet::new(),
                tune: (std::env::var("LAB_TUNE").unwrap_or_default().split(' '))
                    .filter_map(|t| t.split_once('='))
                    .filter_map(|(k, n)| Some((k.to_string(), n.parse().ok()?)))
                    .collect(),
                story: Story::default(),
                refused: BTreeMap::new(),
            };
            let known: i32 = p.worth.values().sum();
            p.play(turns)?;
            let v = p.s.view();
            println!(
                "{bot} seed {seed} {} | {} | {} cities, {} units, {} gold, {} orders, {} refused, {} routes, {known} points known",
                args[4],
                result(&p.s),
                v.cities.len(),
                v.units.len(),
                v.observation.treasury,
                p.sent,
                p.refused.values().sum::<usize>(),
                p.routes,
            );
            if std::env::var_os("LAB_STORY").is_some() {
                p.story.print();
            }
            if std::env::var_os("LAB_REFUSED").is_some() {
                println!("{:#?}", p.refused);
            }
            std::fs::write(out, p.s.checkpoint(DEPS)).map_err(|e| e.to_string())
        }
        ["bench", path, bot, seed] => {
            let seed = seed.parse().map_err(|_| "seed")?;
            bench(&Files::load(path)?, bot, seed)
        }
        ["replay", path, checkpoint] => {
            let files = Files::load(path)?;
            let text = std::fs::read_to_string(checkpoint).map_err(|e| e.to_string())?;
            let source = Some((files.bytes.as_slice(), files.events()));
            let s = HumanSession::restore_with(files.rules.clone(), DEPS, &text, source)?;
            println!("replayed | {}", result(&s));
            Ok(())
        }
        _ => Err("play SCENARIO BOT SEED STRATEGY OUT [TURNS] | replay SCENARIO CHECKPOINT".into()),
    }
}
