//! Applying event effects to the world (T1-7): the half of the
//! interpreter that changes state. [`crate::events::EventEngine::fire`]
//! decides *which* effects an event produces; [`WorldState::apply_effects`]
//! carries them out.
//!
//! Semantics come from the game's own `Macro.txt`:
//! - CHANGEMONEY adds `amount` to the receiver's treasury, within 0 and
//!   30,000 ([`changed_money`], native-verified). The treasury field is
//!   oracle-proven (save i32@10 of each civ-properties block; evidence
//!   §T1-7 treasury).
//! - CREATEUNIT creates `count` units at the first valid location and tries
//!   the others in order. **What counts as valid is not oracle-checked**:
//!   the engine requires a tile on the map, terrain matching the unit's
//!   domain (land not on ocean, sea only on ocean), and no other civ's
//!   units on it. Macro.txt only says "invalid for any reason".
//! - GIVETECHNOLOGY grants the advance through the research-completion
//!   routine (evidence §GIVETECHNOLOGY executor).
//! - TEXT, PLAYCDTRACK and DONTPLAYWONDERS do not touch game state; FLAG
//!   changes only the event engine's own flag words.

use tot_kit::Rules;

use crate::events::{Ctx, Effect, EventEngine};
use crate::movement::OCEAN_TERRAIN;
use crate::{Unit, WorldState};

/// What [`WorldState::apply_effects`] did with one effect.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Applied {
    /// A city was given an improvement or a wonder.
    Bestowed {
        city: usize,
        improvement: i32,
    },
    /// An advance group's state changed for so many civs.
    TechGroup {
        group: usize,
        civs: u32,
    },
    /// The links between maps changed that a unit type goes by.
    Ways {
        kind: usize,
    },
    /// A civ's betrayals, or what it thinks of another, changed.
    Reputation {
        civ: u8,
    },
    /// Treasury of civ `civ` is now `treasury`.
    Money {
        civ: u8,
        treasury: i32,
    },
    /// `count` units created at `at`; their indices start at `first`.
    Created {
        first: usize,
        count: u32,
        at: (u16, u16),
    },
    /// Civ `civ` was wiped out (DESTROYACIVILIZATION).
    Destroyed {
        civ: u8,
    },
    /// So many units of civ `civ` are on their way (MOVEUNIT).
    Sent {
        civ: u8,
        units: usize,
    },
    /// Civ `civ` received advance `advance` (GIVETECHNOLOGY).
    Advance {
        civ: u8,
        advance: usize,
    },
    /// Civ `civ` lost these advances, dependants first (TAKETECHNOLOGY).
    Taken {
        civ: u8,
        advances: Vec<usize>,
    },
    /// `who` and `whom` are at war (MAKEAGGRESSION). `consequences` marks
    /// the original's treaty-break call for a human party (0x44af04),
    /// which has run.
    War {
        who: u8,
        whom: u8,
        consequences: bool,
    },
    /// CHANGETERRAIN changed `tiles` tiles, destroying `cities` cities and
    /// removing `units` units on them.
    Terrain {
        tiles: usize,
        cities: usize,
        units: usize,
    },
    GameOver(crate::events::EventGameOver),
    /// The effect changes nothing in the modelled state (text, music).
    NoState,
    /// The effect could not be applied; the reason says why.
    Skipped(String),
}

impl WorldState {
    /// Civ id for an event civ name: the plural, case-insensitive
    /// ("Barbarians" = 0, the engine's label; see [`WorldState::civ_name`]).
    pub fn civ_by_name(&self, name: &str) -> Option<u8> {
        let n = name.trim();
        if n.eq_ignore_ascii_case("Barbarians") {
            return Some(0);
        }
        self.civs
            .iter()
            .find(|c| c.plural.eq_ignore_ascii_case(n))
            .map(|c| c.id)
    }

    /// MOVEUNIT (`0x4d26e2`): the units, the last slot first, that belong to the computer civ, stand between the
    /// corners and have no lasting orders, go to `to`; the AI leaves them alone on the way (mission `0x37`).
    ///
    /// The unpatched original compares the type with the unit's slot, so that a named type sends whoever stands
    /// in that slot; here it is compared with the unit's type, as in ToTPP (`[MoveUnitEvent]`), for which the
    /// scenarios that name one were made.
    fn send_units(
        &mut self,
        rules: &Rules,
        unit: Option<&str>,
        owner: &str,
        (rect, map): ([(i32, i32); 4], i32),
        to: (i32, i32),
        number: Option<i32>,
    ) -> Applied {
        const MISSION: u8 = 0x37;
        if self.corrections & crate::air::SENT_UNITS == 0 {
            return Applied::Skipped("this game began before MOVEUNIT was played".into());
        }
        let Some(civ) = self.civ_by_name(owner) else {
            return Applied::Skipped(format!("unknown civ {owner:?}"));
        };
        let lives = self.ai_state.alive_mask >> civ & 1 != 0;
        if !lives || self.is_human(civ) {
            return Applied::Skipped(format!("{owner:?} is no living computer civ"));
        }
        let kind = unit.map(|name| {
            let mut names = rules.unit_names().into_iter();
            names.position(|n| n.trim().eq_ignore_ascii_case(name.trim()))
        });
        if kind == Some(None) {
            return Applied::Skipped(format!("unknown unit {unit:?}"));
        }
        let tall = |y: i32| crate::several_maps::tall(map, y);
        let goal = (u16::try_from(to.0), u16::try_from(tall(to.1)));
        let there = usize::try_from(map).is_ok_and(|map| map < self.map.maps());
        let (Ok(x), Ok(y), true) = (goal.0, goal.1, there) else {
            return Applied::Skipped("off the map that is played".into());
        };
        let rect = rect.map(|(x, y)| (x, tall(y)));
        let mut sent = 0;
        for slot in (0..self.units.len()).rev() {
            let u = &self.units[slot];
            let t = usize::from(u.type_id);
            let (at, bound) = ((i32::from(u.x), i32::from(u.y)), &rect);
            let inside = bound[0].0 <= at.0
                && bound[1].0 >= at.0
                && bound[2].0 >= at.0
                && bound[3].0 <= at.0
                && bound[0].1 <= at.1
                && bound[1].1 <= at.1
                && bound[2].1 >= at.1
                && bound[3].1 >= at.1;
            // Asleep, at work, under way and on alert are lasting orders; no orders and fortified are not.
            let free = matches!(u.orders, 0..=2 | 0x80..=0xff);
            if u.id == 0
                || u.owner != civ
                || kind.flatten().is_some_and(|k| k != t)
                || rules.unit_attack(t).unwrap_or(0) as i8 >= 0x63
                || !free
                || !inside
                || self.map.stored_index(u.x, u.y).is_none()
            {
                continue;
            }
            let id = u.id;
            let unit = &mut self.units[slot];
            unit.orders = crate::goto::GOTO;
            unit.goto = Some((x, y));
            if !self.sent.contains(&(slot, id)) {
                self.sent.push((slot, id));
            }
            if let Some(ai) = &mut self.native_ai {
                ai.memory(slot, id).mission = MISSION;
            }
            sent += 1;
            if number.is_some_and(|n| n <= sent && n != -2) {
                break;
            }
        }
        Applied::Sent {
            civ,
            units: sent as usize,
        }
    }

    /// RECEIVEDTECHNOLOGY inputs: per civ, the advances it knows (native
    /// `0x49c820`: a living civ 1..=7, never advance 89), whether it lives,
    /// and its Future Technology count.
    pub fn event_advances(&self) -> ([[bool; tot_kit::MOST_ADVANCES]; 8], [bool; 8], [i32; 8]) {
        let mut known = [[false; tot_kit::MOST_ADVANCES]; 8];
        let mut alive = [false; 8];
        let mut future = [0; 8];
        for c in 1..8 {
            alive[c] = self.civ_alive(c as u8);
            future[c] = i32::from(self.research[c].future);
            if alive[c] {
                for (a, k) in known[c].iter_mut().enumerate() {
                    *k = a != 89 && self.techs[c][a / 8] & (1 << (a % 8)) != 0;
                }
            }
        }
        (known, alive, future)
    }

    /// Plural names of civs 0..=7 for flag `who=` resolution.
    pub fn event_civ_names(&self) -> [String; 8] {
        std::array::from_fn(|c| self.civ_name(c as u8))
    }

    /// Tell the events who is who before they are asked.
    pub(crate) fn brief(&self, events: &mut EventEngine) {
        events.civ_names = self.event_civ_names();
        events.leaders = self.ai_state.leader_ids;
        events.last_map = self.warming.maps.len() as i32 - 1;
        events.all_maps = self.map.maps() > 1;
        events.find_towns(&self.cities);
    }

    /// Apply effects in order; one [`Applied`] per effect.
    pub fn apply_effects(&mut self, rules: &Rules, effects: &[Effect]) -> Vec<Applied> {
        effects
            .iter()
            .map(|e| self.apply_effect(rules, e))
            .collect()
    }

    /// Fire a trigger and apply what it produces: the turn-loop entry
    /// point (UNITKILLED after a battle, CITYTAKEN, SCENARIOLOADED, ...).
    pub fn fire_event(
        &mut self,
        rules: &Rules,
        events: &mut EventEngine,
        trigger: &str,
        ctx: &Ctx,
    ) -> Vec<(Effect, Applied)> {
        if self.game_over.is_some() {
            return Vec::new();
        }
        self.brief(events);
        let effects = events.fire(trigger, ctx);
        let applied = self.apply_effects(rules, &effects);
        effects.into_iter().zip(applied).collect()
    }

    /// CITYPRODUCTION and CITYDESTROYED for what has happened to cities since the last time. The
    /// original asks at once, in the middle of a city's production or removal; here the events run
    /// when the order or the round's city passes are done. Without events the news are dropped.
    pub(crate) fn settle_city_news(
        &mut self,
        rules: &Rules,
        events: Option<&mut EventEngine>,
    ) -> Vec<(Effect, Applied)> {
        let mut out = Vec::new();
        let Some(events) = events else {
            self.city_news.clear();
            return out;
        };
        // An action may cost a city in its turn (CHANGETERRAIN).
        while !self.city_news.is_empty() && self.game_over.is_none() {
            for news in std::mem::take(&mut self.city_news) {
                self.brief(events);
                let effects = events.city_news(news, &rules.unit_names(), i32::from(self.turn));
                let applied = self.apply_effects(rules, &effects);
                out.extend(effects.into_iter().zip(applied));
            }
        }
        out
    }

    /// Ask the scenario whether `victim` may split in a civil war (`0x4d38ef`, asked first by
    /// `0x53b99f`), and apply what its NOSCHISM events do. True when they prevent the war.
    pub(crate) fn schism_prevented(
        &mut self,
        rules: &Rules,
        events: &mut EventEngine,
        victim: u8,
    ) -> bool {
        self.brief(events);
        let (prevented, effects) = events.no_schism(victim, i32::from(self.turn));
        self.apply_effects(rules, &effects);
        prevented
    }

    /// [`WorldState::step_unit`] plus the event hook: when the move was an
    /// attack, each reported death fires UNITKILLED (contexts from
    /// [`crate::combat::Battle::unitkilled_ctxs`]) and its effects are
    /// applied.
    pub fn move_unit_with_events(
        &mut self,
        rules: &Rules,
        events: &mut EventEngine,
        unit_idx: usize,
        x: u16,
        y: u16,
    ) -> (crate::movement::MoveOutcome, Vec<(Effect, Applied)>) {
        let out = self.step_unit(rules, unit_idx, x, y);
        // One UNITKILLED per death the original reports (#563: a stack kill
        // raises one for every unit on the tile, head first).
        let fired = match &out.battle {
            Some(b) => b
                .unitkilled_ctxs(self, rules)
                .into_iter()
                .flat_map(|ctx| self.fire_event(rules, events, "UNITKILLED", &ctx))
                .collect(),
            None => Vec::new(),
        };
        (out, fired)
    }

    pub(crate) fn apply_effect(&mut self, rules: &Rules, e: &Effect) -> Applied {
        match e {
            Effect::EndGame { endscreens } => {
                let outcome = *self.game_over.get_or_insert(crate::events::EventGameOver {
                    turn: self.turn,
                    endscreens: *endscreens,
                });
                Applied::GameOver(outcome)
            }
            Effect::PlayVideo(_) => Applied::NoState,
            Effect::ChangeMoney { receiver, amount } => {
                let Some(civ) = self.civ_by_name(receiver) else {
                    return Applied::Skipped(format!("unknown civ {receiver:?}"));
                };
                // `0x4d1afd`: only a living civ 1..=7 is paid or charged.
                if civ == 0 || !self.civ_alive(civ) {
                    return Applied::Skipped(format!("{receiver:?} is not a living civ"));
                }
                let t = &mut self.treasury[civ as usize];
                *t = changed_money(*t, *amount);
                Applied::Money { civ, treasury: *t }
            }
            Effect::MoveUnit {
                unit,
                owner,
                rect,
                map,
                to,
                number,
            } => self.send_units(rules, unit.as_deref(), owner, (*rect, *map), *to, *number),
            // Handler 0x4d2102: each unit scans the locations (from a CRT
            // `rand() % n` start under Randomize, no wraparound) for the
            // first valid one. InCapital puts it in the owner's first Palace
            // city instead (a sea unit only when that city is coastal),
            // valid location or not. Without either the action ends.
            Effect::CreateUnit {
                unit_name,
                owner,
                veteran,
                count,
                locations,
                randomize,
                in_capital,
                home,
            } => {
                let Some(civ) = self.civ_by_name(owner) else {
                    return Applied::Skipped(format!("unknown civ {owner:?}"));
                };
                if civ != 0 && !self.civ_alive(civ) {
                    return Applied::Skipped(format!("{owner:?} is not alive"));
                }
                let Some(type_id) = rules
                    .unit_names()
                    .iter()
                    .position(|n| n.trim().eq_ignore_ascii_case(unit_name.trim()))
                else {
                    return Applied::Skipped(format!("unknown unit {unit_name:?}"));
                };
                let domain = rules.unit_domain(type_id).unwrap_or(0);
                let locs: Vec<Option<(u16, u16)>> = locations
                    .iter()
                    .take(10)
                    .map(|&(x, y)| Some((u16::try_from(x).ok()?, u16::try_from(y).ok()?)))
                    .collect();
                let n = locs.len();
                let capital = in_capital
                    .then(|| {
                        self.cities.iter().position(|c| {
                            c.city_id != 0
                                && (c.owner & 0x0F) as u8 == civ
                                && c.has_building(crate::founding::PALACE)
                        })
                    })
                    .flatten();
                // The first city of that name; only the owner's can be home.
                let home_city = home
                    .as_ref()
                    .and_then(|h| {
                        self.cities
                            .iter()
                            .position(|c| c.city_id != 0 && c.name.trim().eq_ignore_ascii_case(h))
                    })
                    .filter(|&k| (self.cities[k].owner & 0x0F) as u8 == civ)
                    .map_or(crate::NO_HOME, |k| k as u16);
                let mut created = Vec::new();
                let mut first_at = None;
                for _ in 0..*count {
                    let start = if *randomize && n > 1 {
                        self.combat_rng.rand() as usize % n
                    } else {
                        0
                    };
                    let valid = (start..n).find_map(|k| {
                        locs[k].filter(|&(x, y)| self.can_place(rules, civ, type_id, x, y))
                    });
                    // The capital needs no valid location (`0x4d2464`).
                    let Some(at) = capital
                        .map(|k| &self.cities[k])
                        .filter(|c| domain != 2 || c.flags & 0x80 != 0)
                        .map(|c| (c.x, c.y))
                        .or(valid)
                    else {
                        break;
                    };
                    first_at.get_or_insert(at);
                    if let Some(index) = self.allocate_unit(
                        rules,
                        Unit {
                            type_id: type_id as u8,
                            owner: civ,
                            x: at.0,
                            y: at.1,
                            is_leader: false,
                            moves_left: self.movement_allowance(rules, type_id, civ, 0),
                            veteran: *veteran,
                            damage: 0,
                            orders: 0xff,
                            stack_pos: 0,
                            work: 0,
                            moved: false,
                            paradropped: false,
                            automated: false,
                            goto: None,
                            carrier: None,
                            home: home_city,
                            id: 0,
                        },
                    ) {
                        created.push(index);
                    }
                }
                match (created.first().copied(), first_at) {
                    (Some(first), Some(at)) => Applied::Created {
                        first,
                        count: created.len() as u32,
                        at,
                    },
                    (None, Some(_)) => Applied::Skipped("unit capacity exhausted".into()),
                    _ => Applied::Skipped("no valid location".into()),
                }
            }
            // Original executor 0x4d201e: the receiver (trigger
            // parties resolved first) must be a living civ 1..=7, then the
            // advance goes through the same grant as research completion,
            // 0x49dedf(civ, tech, 0, 0, 0) — modelled by
            // `grant_advance_with_rules` (bit/count/target, Leonardo, Library).
            Effect::GiveTechnology {
                receiver,
                technology,
            } => {
                let Some(civ) = self.civ_by_name(receiver) else {
                    return Applied::Skipped(format!("unknown civ {receiver:?}"));
                };
                if !(1..8).contains(&civ) || !self.civ_alive(civ) {
                    return Applied::Skipped(format!("{receiver:?} is not a living civilization"));
                }
                let Ok(advance) = usize::try_from(*technology) else {
                    return Applied::Skipped(format!("invalid advance {technology}"));
                };
                if advance >= rules.tech_defs().len().min(self.advances(rules)) {
                    return Applied::Skipped(format!("invalid advance {technology}"));
                }
                if self.grant_advance_with_rules(rules, civ, advance) {
                    Applied::Advance { civ, advance }
                } else {
                    Applied::Skipped("advance already known".into())
                }
            }
            // Handler 0x567ab4 → 0x4a2363: a living civ 1..=7 loses the
            // advance bit only (count, target and who-knows stay); with
            // Collapse, known advances that depend on it go first.
            Effect::DestroyCivilization(whom) => {
                if self.corrections & crate::air::CIVS_DESTROYED == 0 {
                    let why = "this game began before DESTROYACIVILIZATION was played";
                    return Applied::Skipped(why.into());
                }
                let lives = |c: &u8| (1..8).contains(c) && self.ai_state.alive_mask >> c & 1 != 0;
                let Some(civ) = self.civ_by_name(whom).filter(lives) else {
                    return Applied::Skipped(format!("{whom:?} is not a living civilization"));
                };
                self.wipe_out(civ);
                Applied::Destroyed { civ }
            }
            Effect::TakeTechnology {
                whom,
                technology,
                collapse,
            } => {
                let Some(civ) = self.civ_by_name(whom) else {
                    return Applied::Skipped(format!("unknown civ {whom:?}"));
                };
                if !(1..8).contains(&civ) || !self.civ_alive(civ) {
                    return Applied::Skipped(format!("{whom:?} is not a living civilization"));
                }
                let Some(advance) = usize::try_from(*technology)
                    .ok()
                    .filter(|&a| a < rules.tech_defs().len().min(self.advances(rules)))
                else {
                    return Applied::Skipped(format!("invalid advance {technology}"));
                };
                let advances = self.lose_advance(rules, civ, advance, *collapse);
                if advances.is_empty() {
                    Applied::Skipped("advance not known".into())
                } else {
                    Applied::Taken { civ, advances }
                }
            }
            // Handler `0x567874`, `tools/event_ways_check.py`.
            Effect::ChangeWays {
                unit_name,
                field,
                link,
                on,
            } => {
                let name = |n: &&str| n.trim().eq_ignore_ascii_case(unit_name.trim());
                let Some(kind) = rules.unit_names().iter().position(name) else {
                    return Applied::Skipped(format!("unknown unit {unit_name:?}"));
                };
                if self.map.maps() < 2 {
                    return Applied::Skipped("there is one map".into());
                }
                let links = self.links_of(rules, kind, (*field).into());
                let links = match on {
                    true => links | 1 << link,
                    false => links & !(1 << link),
                };
                self.ways.insert((kind as u8, *field), links);
                Applied::Ways { kind }
            }
            // Handler `0x567ba2`, `tools/event_gifts_check.py`.
            Effect::EnableTechnology {
                whom,
                technology,
                state,
            } => {
                let Some(group) = usize::try_from(*technology)
                    .ok()
                    .and_then(|t| crate::research::tech_group(rules, t))
                else {
                    return Applied::Skipped(format!("advance {technology} has no group"));
                };
                let mut civs: Vec<u8> = if whom.trim().eq_ignore_ascii_case("EVERYBODY") {
                    (1..8).collect()
                } else {
                    self.civ_by_name(whom).into_iter().collect()
                };
                civs.retain(|&c| self.civ_alive(c));
                let mut changed = 0;
                for civ in civs {
                    let leader = self.ai_state.leader_ids[usize::from(civ)];
                    if let Ok(leader) = usize::try_from(leader) {
                        self.tech_groups.insert((leader, group), *state);
                        changed += 1;
                    }
                }
                Applied::TechGroup {
                    group,
                    civs: changed,
                }
            }
            Effect::BestowImprovement {
                race,
                improvement,
                capital,
                wonders,
                randomize,
            } => match self.bestowed_city(race, *improvement, [*capital, *wonders, *randomize]) {
                Some(city) => {
                    self.bestow(rules, city, *improvement as usize);
                    Applied::Bestowed {
                        city,
                        improvement: *improvement,
                    }
                }
                None => Applied::Skipped("no city for the improvement".into()),
            },
            // Handler `0x5755fc`, `tools/event_cities_check.py`: `betray` is added to the civ's
            // betrayals, though Macro.txt says it sets them; `modifier` to what `who` thinks of
            // `whom`. Both are bytes and wrap.
            Effect::ModifyReputation { amount, .. } if *amount < 0 && !self.mended() => {
                Applied::Skipped("the original takes no negative number".into())
            }
            Effect::ModifyReputation { who, whom, amount } => {
                let Some(a) = self.civ_by_name(who).filter(|&c| self.civ_alive(c)) else {
                    return Applied::Skipped(format!("{who:?} is not a living civ"));
                };
                let value = match whom {
                    None => &mut self.ai_state.reputation[usize::from(a)],
                    Some(whom) => {
                        let Some(b) = self.civ_by_name(whom).filter(|&c| self.civ_alive(c)) else {
                            return Applied::Skipped(format!("{whom:?} is not a living civ"));
                        };
                        &mut self.ai_state.attitudes[usize::from(a)][usize::from(b)]
                    }
                };
                *value = value.wrapping_add(*amount as u8);
                Applied::Reputation { civ: a }
            }
            Effect::MakeAggression { who, whom } => {
                let (Some(a), Some(b)) = (self.civ_by_name(who), self.civ_by_name(whom)) else {
                    return Applied::Skipped(format!("unknown civ {who:?}/{whom:?}"));
                };
                if !(1..8).contains(&a) || !(1..8).contains(&b) || a == b {
                    return Applied::Skipped("needs two civilizations 1..=7".into());
                }
                if !self.civ_alive(a) || !self.civ_alive(b) {
                    return Applied::Skipped("both civilizations must be alive".into());
                }
                let consequences = self.make_aggression_with(Some(rules), a, b);
                Applied::War {
                    who: a,
                    whom: b,
                    consequences,
                }
            }
            Effect::ChangeTerrain {
                terrain,
                rect,
                map,
                exceptions,
            } => {
                if usize::try_from(*map).is_ok_and(|map| map >= self.map.maps()) || *map < 0 {
                    return Applied::Skipped(format!("map {map} is not modelled"));
                }
                let rect: Vec<(i32, i32)> = (rect.iter())
                    .map(|&(x, y)| (x, crate::several_maps::tall(*map, y)))
                    .collect();
                let Some(t) = u8::try_from(*terrain).ok().filter(|&t| t <= 10) else {
                    return Applied::Skipped(format!("invalid terrain {terrain}"));
                };
                self.change_terrain(rules, t, &rect, *exceptions)
            }
            Effect::Text { .. } | Effect::PlayTrack(_) | Effect::DontPlayWonders => {
                Applied::NoState
            }
        }
    }

    /// An advance taken from a civ (`0x4a2363`), and with `collapse` all that rest on it; the ones it lost.
    pub(crate) fn lose_advance(
        &mut self,
        rules: &Rules,
        civ: u8,
        advance: usize,
        collapse: bool,
    ) -> Vec<usize> {
        let prereqs: Vec<[Option<usize>; 2]> = if collapse {
            let tree = crate::research::TechTree::of(rules);
            tree.techs.iter().map(|t| t.prereqs).collect()
        } else {
            Vec::new()
        };
        let mut taken = Vec::new();
        self.take_advance(&prereqs, civ, advance, collapse, &mut taken);
        taken
    }

    /// `0x4a2363`: dependants first (with `collapse`), then the bit.
    pub(crate) fn take_advance(
        &mut self,
        prereqs: &[[Option<usize>; 2]],
        civ: u8,
        advance: usize,
        collapse: bool,
        taken: &mut Vec<usize>,
    ) {
        let c = civ as usize;
        let knows = |w: &WorldState, a: usize| w.techs[c][a / 8] & (1 << (a % 8)) != 0;
        if collapse {
            for t in 0..prereqs.len().min(tot_kit::MOST_ADVANCES) {
                if t != advance && knows(self, t) && depends_on(prereqs, t, advance) {
                    self.take_advance(prereqs, civ, t, collapse, taken);
                }
            }
        }
        if knows(self, advance) {
            self.techs[c][advance / 8] &= !(1 << (advance % 8));
            if self.mended() {
                self.research[c].acquired = self.research[c].acquired.wrapping_sub(1);
            }
            taken.push(advance);
        }
    }

    /// Treaty clear helper `0x454500`: both directions, with its cascades
    /// (alliance 4 → 8, war 0x2000 → 0x1800, contact 1 → 0x2000).
    pub(crate) fn treaty_clear(&mut self, a: u8, b: u8, mask: u32) {
        if mask & 4 != 0 {
            self.treaty_clear(a, b, 8);
        }
        if mask & 0x2000 != 0 {
            self.treaty_clear(a, b, 0x1800);
        }
        if mask & 1 != 0 {
            self.treaty_clear(a, b, 0x2000);
        }
        self.diplomacy[a as usize][b as usize] &= !mask;
        self.diplomacy[b as usize][a as usize] &= !mask;
    }

    /// Treaty set helper `0x4545d2`: both directions; 8 also sets 4, any
    /// of 0xe clears 0x2a60, war 0x2000 clears 0xe and adds 0x200000.
    pub(crate) fn treaty_set(&mut self, a: u8, b: u8, mut mask: u32) {
        if mask & 8 != 0 {
            self.treaty_set(a, b, 4);
        }
        if mask & 0xe != 0 {
            self.treaty_clear(a, b, 0x2a60);
        }
        if mask & 0x2000 != 0 {
            self.treaty_clear(a, b, 0xe);
            mask |= 0x200000;
        }
        self.diplomacy[a as usize][b as usize] |= mask;
        self.diplomacy[b as usize][a as usize] |= mask;
    }

    /// MAKEAGGRESSION (`0x53ac50`). Returns whether the original also calls
    /// its treaty-break consequences (`0x44af04`; run by
    /// [`WorldState::make_aggression_with`]):
    /// `whom` held a 0x6 treaty with `who` and either side is human.
    #[cfg(test)]
    pub(crate) fn make_aggression(&mut self, who: u8, whom: u8) -> bool {
        self.make_aggression_with(None, who, whom)
    }

    /// [`WorldState::make_aggression`]; with `rules` the consequences
    /// `0x44af04(who, whom, -1)` ([`WorldState::treaty_break`]) run at their
    /// place in the routine, after the first treaty clear and before the
    /// second (`0x53acd2`).
    pub(crate) fn make_aggression_with(
        &mut self,
        rules: Option<&Rules>,
        who: u8,
        whom: u8,
    ) -> bool {
        let (a, b) = (who as usize, whom as usize);
        self.treaty_clear(who, whom, 0x60);
        let consequences =
            self.diplomacy[b][a] & 6 != 0 && self.human_mask & ((1 << who) | (1 << whom)) != 0;
        if let (true, Some(rules)) = (consequences, rules) {
            self.treaty_break_with_cascade(rules, who, whom, -1);
        }
        self.treaty_clear(who, whom, 0xc);
        if self.diplomacy[a][b] & 1 != 0 {
            self.treaty_set(who, whom, 0x2000);
            // 0x4546dc: attitude bytes (civ +0x48) set to 100 both ways.
            self.ai_state.attitudes[a][b] = 100;
            self.ai_state.attitudes[b][a] = 100;
            if self.diplomacy[b][a] & 0x1000 == 0 && self.diplomacy[a][b] & 0x1000 == 0 {
                self.diplomacy[a][b] |= 0x1000;
            }
        }
        consequences
    }

    /// CHANGETERRAIN (`0x4d2a3a`): x from corner 1 to corner 2, y from
    /// corner 1 to corner 4, inclusive. Tiles whose terrain is in the
    /// exception mask are skipped. First every city there is destroyed and
    /// every unit removed; then the terrain is set and the rest of tile
    /// bytes 0–3 cleared (river, resource, improvements, landmass).
    fn change_terrain(
        &mut self,
        rules: &Rules,
        terrain: u8,
        rect: &[(i32, i32)],
        exceptions: u16,
    ) -> Applied {
        let (x1, y1, x2, y4) = (rect[0].0, rect[0].1, rect[1].0, rect[3].1);
        let mut tiles = Vec::new();
        for y in y1..=y4 {
            for x in x1..=x2 {
                let (Ok(xu), Ok(yu)) = (u16::try_from(x), u16::try_from(y)) else {
                    continue;
                };
                let Some(i) = self.map.stored_index(xu, yu) else {
                    continue;
                };
                if exceptions & (1 << (self.map.terrain[i] & 0x0F)) == 0 && !tiles.contains(&i) {
                    tiles.push(i);
                }
            }
        }
        let on = |w: &WorldState, x: u16, y: u16| {
            w.map.stored_index(x, y).is_some_and(|i| tiles.contains(&i))
        };
        let doomed: Vec<usize> = (0..self.cities.len())
            .filter(|&k| {
                let c = &self.cities[k];
                c.city_id != 0 && c.map_id == 0 && on(self, c.x, c.y)
            })
            .collect();
        let cities = doomed
            .into_iter()
            .filter(|&k| self.destroy_surface_city(rules, k))
            .count();
        let mut units = 0;
        for k in (0..self.units.len()).rev() {
            let u = &self.units[k];
            if u.id != 0 && on(self, u.x, u.y) {
                self.remove_land_unit(k);
                units += 1;
            }
        }
        // `0x4d2bff`.
        for y in y1..=y4 {
            for x in x1..=x2 {
                let (Ok(x), Ok(y)) = (u16::try_from(x), u16::try_from(y)) else {
                    continue;
                };
                if on(self, x, y) {
                    self.take_transporter_away((x, y));
                }
            }
        }
        for &i in &tiles {
            let m = &mut self.map;
            m.terrain[i] = terrain;
            m.river[i] = false;
            m.special[i] = false;
            m.improvements[i] = 0;
            m.road[i] = false;
            m.rail[i] = false;
            m.site_bits[i] = 0;
            m.landmass[i] = 0;
            // Remembered improvements of civs that see the tile
            // (0x57027a; inferred: refreshed from the cleared byte).
            for c in 1..8 {
                if m.visible[i] & (1 << c) != 0 {
                    if let Some(k) = m.known_improvements[c - 1].get_mut(i) {
                        *k = 0;
                    }
                }
            }
        }
        // `0x4d2d75..0x4d2de3`: every city of the map claims its tiles again, first slot first.
        for k in 0..self.cities.len() {
            let c = &self.cities[k];
            let here = crate::several_maps::same_map(c.y, y1.max(0) as u16);
            if c.city_id != 0 && c.map_id == 0 && here {
                self.claim_founded_tiles((c.x, c.y), (c.owner & 0xf) as u8);
            }
        }
        Applied::Terrain {
            tiles: tiles.len(),
            cities,
            units,
        }
    }

    /// The city BESTOWIMPROVEMENT chooses (`0x575159`, `tools/event_gifts_check.py`): the best rated by
    /// size, three for the capital and one for each wonder, the lower slot among equals; under
    /// Randomize one of ten places by a draw, and a place without a city gives nothing. A wonder
    /// that stands or is lost is not given. Where the city has the building the original looks
    /// further among the city slots 0..9, whosever they are; so does this.
    fn bestowed_city(
        &mut self,
        race: &str,
        improvement: i32,
        [capital, wonders, randomize]: [bool; 3],
    ) -> Option<usize> {
        let item = usize::try_from(improvement).ok()?;
        // No spaceship parts here.
        if !(1..68).contains(&item) || (36..40).contains(&item) {
            return None;
        }
        if item >= 40 && self.wonders.get(item - 40) != Some(&-1) {
            return None;
        }
        let civ = if race.trim().eq_ignore_ascii_case("ANYBODY") {
            None
        } else {
            Some(self.civ_by_name(race).filter(|&c| self.civ_alive(c))?)
        };
        let mut rated: Vec<(i32, usize)> = self
            .cities
            .iter()
            .enumerate()
            .filter(|(_, c)| c.city_id != 0 && civ.is_none_or(|v| (c.owner & 15) as u8 == v))
            .map(|(k, c)| {
                let held = self.wonders.iter().filter(|&&w| w == k as i16).count() as i32;
                let rating = i32::from(c.size)
                    + if wonders { held } else { 0 }
                    + if capital && c.has_building(crate::founding::PALACE) {
                        3
                    } else {
                        0
                    };
                (rating, k)
            })
            .collect();
        rated.sort_by_key(|&(rating, k)| (-rating, k));
        let place = if randomize {
            self.combat_rng.rand() as usize % 10
        } else {
            0
        };
        let mut city = rated.get(place).filter(|_| place < 10)?.1;
        if item < 36 {
            let has = |k: usize| self.cities.get(k).is_some_and(|c| c.has_building(item));
            let mut tries = 0;
            while has(city) {
                if tries == 10 {
                    return None;
                }
                tries += 1;
                city = (city + 1) % 10;
            }
            // The tenth step's find is not used.
            if tries == 10 {
                return None;
            }
        }
        self.cities
            .get(city)
            .is_some_and(|c| c.city_id != 0)
            .then_some(city)
    }

    fn bestow(&mut self, rules: &Rules, city: usize, item: usize) {
        if item >= 40 {
            self.wonders[item - 40] = city as i16;
            let owner = (self.cities[city].owner & 15) as u8;
            self.wonder_completed(rules, owner, item - 40);
            return;
        }
        if item == crate::founding::PALACE {
            self.take_old_palaces(city);
        }
        self.cities[city].buildings[item >> 3] |= 1 << (item & 7);
    }

    /// May CREATEUNIT put a unit of this type here (`0x4d227e`..`0x4d2448`,
    /// `tools/create_unit_check.py`)? On the map; on terrain the rules leave open to units, whatever
    /// the unit, unless its type may go anywhere (`0x57073a`). A ship on ocean, whoever is there, or
    /// in the owner's coastal city; any other unit off the ocean unless it flies, not in another
    /// civ's city and not beside another civ's units.
    fn can_place(&self, rules: &Rules, civ: u8, type_id: usize, x: u16, y: u16) -> bool {
        const ANY_TERRAIN: u8 = 0x10;
        let Some(tile) = self.map.stored_index(x, y) else {
            return false;
        };
        let t = self.map.terrain[tile];
        if rules.unit_advanced_flags(type_id) & ANY_TERRAIN == 0
            && crate::terrain_work::impassable(rules, self.map.ground(tile))
        {
            return false;
        }
        let ocean = t == OCEAN_TERRAIN;
        let domain = rules.unit_domain(type_id).unwrap_or(0);
        let city = self
            .cities
            .iter()
            .find(|c| c.city_id != 0 && c.map_id == 0 && (c.x, c.y) == (x, y));
        let own_city = city.is_some_and(|c| (c.owner & 0x0F) as u8 == civ);
        if domain == 2 {
            return ocean || (own_city && city.is_some_and(|c| c.flags & 0x80 != 0));
        }
        (!ocean || domain == 1)
            && (city.is_none() || own_city)
            && !self
                .units
                .iter()
                .any(|u| u.id != 0 && (u.x, u.y) == (x, y) && u.owner != civ)
    }
}

/// ChangeMoney `0x4d1a81`: the amount is kept as a signed word, and a sum outside 0..=30,000 becomes
/// 30,000, or 0 when the amount is negative. So a charge on a treasury that stays above 30,000 empties
/// it, and a payment on a debt it does not cover gives 30,000, as in the original.
fn changed_money(treasury: i32, amount: i32) -> i32 {
    let amount = i32::from(amount as i16);
    match treasury.wrapping_add(amount) {
        sum @ 0..=30_000 => sum,
        _ if amount < 0 => 0,
        _ => 30_000,
    }
}

/// `0x49c8d4`: advance `t` needs `of` somewhere in its prerequisite tree.
pub(crate) fn depends_on(prereqs: &[[Option<usize>; 2]], t: usize, of: usize) -> bool {
    let mut stack = vec![t];
    let mut seen = vec![false; prereqs.len()];
    while let Some(a) = stack.pop() {
        for p in prereqs.get(a).into_iter().flatten().flatten() {
            if *p == of {
                return true;
            }
            if *p < seen.len() && !seen[*p] {
                seen[*p] = true;
                stack.push(*p);
            }
        }
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests_support::synthetic_save;

    const RULES: &str = "@COSMIC\n3 ; road\n2 ; trireme\n2 ; food\n10 ; food rows\n\
10 ; shield rows\n@UNITS\nSettlers, nil, 0, 1., 0, 0a, 1d, 1h, 1f, 3, 0, 5, nil, 000000000000000\n\
Warriors, nil, 0, 1., 0, 1a, 1d, 1h, 1f, 1, 0, 1, nil, 000000000000000\n\
@IMPROVE\nNothing, 0, 0, nil\nPalace, 10, 0, nil\n\
@CIVILIZE\nAlphabet, 5, 1, nil, nil, 0, 3 ; Alp\nCode of Laws, 4, 1, Alp, nil, 0, 2 ; CoL\n\
Writing, 4, 2, Alp, nil, 0, 3 ; Wri\nMonarchy, 5, 1, CoL, nil, 0, 2 ; Mon\n\
Bronze Working, 6, -1, nil, nil, 0, 4 ; Bro\n\
@TERRAIN\nDesert, 1, 2, 0, 1, 0\nPlains, 1, 2, 1, 1, 0\nGrassland, 1, 2, 2, 0, 0\n";

    /// Synthetic save: civ 1 "Testers" (cities at (k+1, k+2), a Settlers
    /// at (3,4)), civ 2 renamed "Others" (a Warriors at (5,6)).
    fn world() -> (WorldState, Rules) {
        let mut w = crate::boot(&synthetic_save(), 1);
        if let Some(c) = w.civs.iter_mut().find(|c| c.id == 2) {
            c.plural = "Others".into();
        }
        (w, tot_kit::parse_rules(RULES))
    }

    /// Every context of `tools/move_unit_check.py`: the original's parser and handler on the text, with ToTPP's
    /// comparison of the type in the contexts `T`.
    #[test]
    fn native_move_unit_vectors() {
        let (mut base, _) = world();
        let names = [
            "Raiders",
            "Reds",
            "Blues",
            "Greens",
            "Old Golds",
            "Whites",
            "Blacks",
            "Greys",
        ];
        let civ = base.civs[0].clone();
        base.civs = (1..8)
            .map(|id| {
                let mut c = civ.clone();
                (c.id, c.plural) = (id, names[usize::from(id)].into());
                c
            })
            .collect();
        (base.map.stored_w, base.map.stored_h) = (20, 30);
        let types: Vec<String> = (0..80)
            .map(|i| {
                let name = match i {
                    12 => "Anybody".into(),
                    41 => "Unit 7".into(),
                    _ => format!("Unit {i}"),
                };
                let attack = if i == 9 { 99 } else { 1 };
                format!(
                    "{name}, nil, 0, 1., 0, {attack}a, 1d, 1h, 1f, 1, 0, 1, nil, 000000000000000"
                )
            })
            .collect();
        let rules = tot_kit::parse_rules(&format!("@UNITS\n{}\n", types.join("\n")));
        let unit = base.units[0].clone();
        base.corrections = crate::air::SENT_UNITS;
        // The engine's name for the original's civ 0, whatever the file calls it.
        let named = |c: usize| if c == 0 { "Barbarians" } else { names[c] }.to_string();
        let (mut contexts, mut sent) = (0, 0);
        let vectors = include_str!("../../../docs/evidence/move-unit-vectors.txt");
        for line in vectors.lines().filter(|l| !l.starts_with('#')) {
            let f: Vec<&str> = line.split('\t').collect();
            let number = |i: usize| f[i].parse::<usize>().unwrap();
            let list = |t: &str| -> Vec<i32> { t.split(',').map(|v| v.parse().unwrap()).collect() };
            let mut w = base.clone();
            w.ai_state.alive_mask = number(3) as u8;
            w.human_mask = number(4) as u8;
            w.units = (f[5].split(';').enumerate())
                .map(|(slot, text)| {
                    let v = list(text);
                    let mut u = unit.clone();
                    // Units on other maps are not in the engine's world.
                    let here = v[6] != 0 && v[5] == 0;
                    u.id = if here { slot as u32 + 1 } else { 0 };
                    (u.x, u.y, u.type_id) = (v[0] as u16, v[1] as u16, v[2] as u8);
                    (u.owner, u.orders, u.goto) = (v[3] as u8, v[4] as u8, None);
                    u
                })
                .collect();
            let text: Vec<String> = f[6]
                .split('|')
                .map(|l| match l.to_lowercase().as_str() {
                    "owner=raiders" => "owner=Barbarians".into(),
                    _ => l.to_string(),
                })
                .collect();
            let mut events = EventEngine::new(tot_kit::parse_events(&text.join("\n")).unwrap());
            assert!(events.sends_units());
            let ctx = Ctx {
                attacker: Some(named(number(1))),
                defender: Some(named(number(2))),
                unit: Some("Unit 3".into()),
                ..Default::default()
            };
            let before = w.clone();
            let applied = w.fire_event(&rules, &mut events, "UNITKILLED", &ctx);
            assert_eq!(applied.len(), 1, "{line}");
            let got: Vec<Vec<i32>> = (0..w.units.len())
                .filter(|&i| w.units[i].goto.is_some())
                .map(|i| {
                    let (x, y) = w.units[i].goto.unwrap();
                    vec![i as i32, x.into(), y.into()]
                })
                .collect();
            let want: Vec<Vec<i32>> = match f[7] {
                "-" => Vec::new(),
                some => some.split(';').map(list).collect(),
            };
            assert_eq!(got, want, "{line}");
            let mut under_way: Vec<_> = (w.sent.iter().rev())
                .map(|&(slot, id)| (slot as i32, id))
                .collect();
            under_way.sort_unstable();
            let ours: Vec<_> = (got.iter()).map(|g| (g[0], g[0] as u32 + 1)).collect();
            assert_eq!(under_way, ours, "{line}");
            for (new, old) in w.units.iter().zip(&before.units) {
                let orders = if new.goto.is_some() { 0x0c } else { old.orders };
                assert_eq!(new.orders, orders);
            }
            (contexts, sent) = (contexts + 1, sent + got.len());
            // A game that began before sends nobody.
            let mut old = before.clone();
            old.corrections = 0;
            let mut events = EventEngine::new(tot_kit::parse_events(&text.join("\n")).unwrap());
            old.fire_event(&rules, &mut events, "UNITKILLED", &ctx);
            assert!(old.units.iter().all(|u| u.goto.is_none()));
        }
        assert_eq!(contexts, 3000);
        assert!(sent > 2500, "{sent}");
    }

    /// DESTROYACIVILIZATION in a game: the civ's cities and units are gone at once, a computer civ's slot goes to a new
    /// tribe or stays empty, a person has lost; an older game does not know the action.
    #[test]
    fn an_event_destroys_a_civilization() {
        use crate::native_ai::tests::campaign;
        let bit = crate::air::CIVS_DESTROYED;
        let play = |rounds, asked: bool, person: bool, whom: &str| {
            let mut game = campaign(3, rounds).game;
            let civ = *game.world.living_civs().last().unwrap();
            let name = game.world.civ_name(civ);
            let whom = whom.replace('*', &name);
            let turn = game.world.turn + 2;
            let text = format!(
                "@IF\nTURN\nturn={turn}\n@THEN\nJUSTONCE\nDESTROYACIVILIZATION\nwhom={whom}\n@ENDIF\n"
            );
            let events = EventEngine::new(tot_kit::parse_events(&text).unwrap());
            assert!(events.destroys_civs() && !events.sends_units());
            game.events = Some(events);
            assert_eq!(game.useful_corrections() & bit, bit);
            if asked {
                game.correct(civ, bit).unwrap();
            }
            if person {
                game.world.human_mask = 1 << civ;
            }
            let held: Vec<u32> = (game.world.cities.iter())
                .filter(|c| c.city_id != 0 && c.owner == u16::from(civ))
                .map(|c| c.city_id)
                .collect();
            assert!(!held.is_empty());
            for _ in 0..4 {
                game.play_turn();
            }
            let stand = |id: &u32| game.world.cities.iter().any(|c| c.city_id == *id);
            let left = held.iter().filter(|id| stand(id)).count();
            let lost = game.ending().map(|e| e.cause);
            (left, held.len(), game.world.civ_alive(civ), lost)
        };
        // No tribe finds room in so small a world ([`crate::restart`]).
        let (left, held, alive, lost) = play(24, true, false, "*");
        assert_eq!((left, alive, lost), (0, false, None), "{held}");
        let (left, held, _, lost) = play(24, true, true, "*");
        let defeat = Some(crate::victory::Cause::Defeat);
        assert_eq!((left, lost), (0, defeat), "{held}");
        let (left, held, alive, _) = play(24, false, false, "*");
        assert_eq!((left, alive), (held, true), "an older game");
        let (left, held, ..) = play(24, true, false, "Nobody at all");
        assert_eq!(left, held);
        // Whoever is gone is left alone.
        let game = campaign(3, 24).game;
        let (mut w, rules) = (game.world, game.rules);
        w.corrections = bit;
        let civ = *w.living_civs().last().unwrap();
        let effect = Effect::DestroyCivilization(w.civ_name(civ));
        assert_eq!(w.apply_effect(&rules, &effect), Applied::Destroyed { civ });
        let again = w.apply_effect(&rules, &effect);
        assert!(matches!(again, Applied::Skipped(_)), "{again:?}");
    }

    #[test]
    fn take_technology_with_and_without_collapse() {
        let (mut w, rules) = world();
        for a in 0..5 {
            w.techs[1][0] |= 1 << a;
        }
        let acquired = w.research[1].acquired;
        let take = |collapse| Effect::TakeTechnology {
            whom: "Testers".into(),
            technology: 0,
            collapse,
        };
        let mut plain = w.clone();
        assert_eq!(
            plain.apply_effect(&rules, &take(false)),
            Applied::Taken {
                civ: 1,
                advances: vec![0]
            }
        );
        // Dependants first, in index order with depth first: Monarchy
        // (via Code of Laws), Code of Laws, Writing, then Alphabet.
        assert_eq!(
            w.apply_effect(&rules, &take(true)),
            Applied::Taken {
                civ: 1,
                advances: vec![3, 1, 2, 0]
            }
        );
        assert_eq!(w.techs[1][0], 1 << 4, "Bronze Working stays");
        assert_eq!(w.research[1].acquired, acquired, "the count is untouched");
        assert!(matches!(
            w.apply_effect(&rules, &take(false)),
            Applied::Skipped(_)
        ));
    }

    #[test]
    fn make_aggression_follows_the_treaty_helpers() {
        let (mut w, rules) = world();
        w.human_mask = 0;
        // contact + peace + alliance both ways, a 0x40 bit on one side.
        w.diplomacy[1][2] = 1 | 4 | 8 | 0x40;
        w.diplomacy[2][1] = 1 | 4 | 8;
        let war = Effect::MakeAggression {
            who: "Testers".into(),
            whom: "Others".into(),
        };
        let mut human = w.clone();
        assert_eq!(
            w.apply_effect(&rules, &war),
            Applied::War {
                who: 1,
                whom: 2,
                consequences: false
            }
        );
        assert_eq!(w.diplomacy[1][2], 1 | 0x2000 | 0x200000 | 0x1000);
        assert_eq!(w.diplomacy[2][1], 1 | 0x2000 | 0x200000);
        assert_eq!(
            (w.ai_state.attitudes[1][2], w.ai_state.attitudes[2][1]),
            (100, 100)
        );
        // A human party with a 0x6 treaty: the original's treaty-break
        // consequences run (and are reported).
        human.human_mask = 1 << 2;
        assert!(matches!(
            human.apply_effect(&rules, &war),
            Applied::War {
                consequences: true,
                ..
            }
        ));
        // Without contact, treaties still end but no war is declared.
        let (mut w, _) = world();
        w.human_mask = 0;
        w.diplomacy[1][2] = 4;
        w.diplomacy[2][1] = 4;
        w.apply_effect(&rules, &war);
        assert_eq!((w.diplomacy[1][2], w.diplomacy[2][1]), (0, 0));
        // With a human party the consequences run: they declare the war
        // themselves (`0x4545d2`), peace or not.
        let (mut w, _) = world();
        w.human_mask = 1 << 1;
        w.diplomacy[1][2] = 4;
        w.diplomacy[2][1] = 4;
        w.apply_effect(&rules, &war);
        assert_eq!(w.diplomacy[1][2] & 0x2000, 0x2000);
    }

    /// `tools/event_money_check.py`: 3,000 native payments, from the event's text to the treasuries.
    #[test]
    fn native_event_money_vectors() {
        let (mut base, rules) = world();
        let names = [
            "Reds",
            "Blues",
            "Greens",
            "Old Golds",
            "Whites",
            "Blacks",
            "Greys",
        ];
        let civ = base.civs[0].clone();
        base.civs = (1..8u8)
            .map(|id| crate::Civ {
                id,
                plural: names[usize::from(id) - 1].into(),
                ..civ.clone()
            })
            .collect();
        base.cities.clear();
        let unit = base.units[0].clone();
        let list = |t: &str| -> Vec<i32> { t.split(',').map(|v| v.parse().unwrap()).collect() };
        let (mut cases, mut changed) = (0, 0);
        for line in include_str!("../../../docs/evidence/event-money-vectors.txt")
            .lines()
            .filter(|l| !l.starts_with('#'))
        {
            let (given, after) = line.split_once(" -> ").unwrap();
            let f: Vec<&str> = given.split(' ').collect();
            let mut w = base.clone();
            let living: u8 = f[4].parse().unwrap();
            w.units = (1..8u8)
                .filter(|c| living >> c & 1 != 0)
                .map(|c| {
                    let mut u = unit.clone();
                    (u.owner, u.id) = (c, u32::from(c));
                    u
                })
                .collect();
            w.treasury = std::array::from_fn(|c| list(f[5])[c]);
            let gold = w.treasury;
            let text = format!(
                "@IF\nUNITKILLED\nunit=Warriors\nattacker=ANYBODY\ndefender=ANYBODY\n@THEN\n\
                 CHANGEMONEY\namount={}\nreceiver={}\n@ENDIF\n",
                f[0],
                f[1].replace('_', " ")
            );
            let mut events = EventEngine::new(tot_kit::parse_events(&text).unwrap());
            let ctx = Ctx {
                attacker: Some(w.civ_name(f[2].parse().unwrap())),
                defender: Some(w.civ_name(f[3].parse().unwrap())),
                unit: Some("Warriors".into()),
                ..Default::default()
            };
            assert_eq!(
                w.fire_event(&rules, &mut events, "UNITKILLED", &ctx).len(),
                1
            );
            assert_eq!(w.treasury.to_vec(), list(after), "{line}");
            cases += 1;
            changed += usize::from(w.treasury != gold);
        }
        assert_eq!(cases, 3000);
        assert!(changed > 1000, "{changed}");
    }

    /// City0 at (2,0), the Settlers at (4,2), the Others' Warriors at
    /// (4,0), City2 (with a Palace) at (6,2): all on the 8×4 map.
    fn placed() -> (WorldState, Rules) {
        let (mut w, rules) = world();
        (w.cities[0].x, w.cities[0].y, w.cities[0].city_id) = (2, 0, 1);
        (w.cities[2].x, w.cities[2].y, w.cities[2].city_id) = (6, 2, 3);
        w.cities[1].city_id = 2;
        w.cities[2].buildings[0] |= 1 << crate::founding::PALACE;
        (w.units[0].x, w.units[0].y, w.units[0].home) = (4, 2, crate::NO_HOME);
        (w.units[1].x, w.units[1].y) = (4, 0);
        (w, rules)
    }

    #[test]
    fn change_terrain_clears_tiles_cities_and_units() {
        let (mut w, rules) = placed();
        let at = |w: &WorldState, x, y| w.map.stored_index(x, y).unwrap();
        let (city, unit) = (at(&w, 2, 0), at(&w, 4, 2));
        w.map.road[city] = true;
        let change = |rect: Vec<(i32, i32)>, exceptions| Effect::ChangeTerrain {
            terrain: 0,
            rect,
            map: 0,
            exceptions,
        };
        // The tile's own terrain excepted: nothing happens.
        let before = w.map.terrain.clone();
        let own = 1 << w.map.terrain[city];
        assert_eq!(
            w.apply_effect(&rules, &change(vec![(2, 0); 4], own)),
            Applied::Terrain {
                tiles: 0,
                cities: 0,
                units: 0
            }
        );
        assert_eq!(w.map.terrain, before);
        // x 2..=2 from corners 1-2, y 0..=2 from corners 1 and 4.
        let rect = vec![(2, 0), (2, 9), (7, 7), (9, 2)];
        let Applied::Terrain { tiles, cities, .. } = w.apply_effect(&rules, &change(rect, 0))
        else {
            panic!()
        };
        assert_eq!((tiles, cities), (3, 1));
        assert_eq!(w.cities[0].city_id, 0);
        assert_eq!(w.map.terrain[city], 0);
        assert!(!w.map.road[city]);
        assert_eq!(w.map.improvements[city], 0);
        assert!(w.units.iter().any(|u| u.id != 0 && (u.x, u.y) == (4, 2)));
        let Applied::Terrain { units, .. } = w.apply_effect(&rules, &change(vec![(4, 2); 4], 0))
        else {
            panic!()
        };
        assert_eq!(units, 1);
        assert!(!w.units.iter().any(|u| u.id != 0 && (u.x, u.y) == (4, 2)));
        assert_eq!(w.map.terrain[unit], 0);
    }

    /// The changed tiles lose their claim and every city of the map claims its radius again.
    #[test]
    fn changed_terrain_is_claimed_again() {
        let (mut w, rules) = placed();
        let near = w.map.stored_index(4, 2).unwrap();
        let owner = (w.cities[0].owner & 7) as u8;
        (w.map.site_bits[near], w.map.fertility[near]) = (7, 15);
        let event = Effect::ChangeTerrain {
            terrain: 1,
            rect: vec![(4, 2); 4],
            map: 0,
            exceptions: 0,
        };
        w.apply_effect(&rules, &event);
        assert_ne!(w.cities[0].city_id, 0);
        assert_eq!((w.map.site_bits[near], w.map.fertility[near]), (owner, 7));
    }

    #[test]
    fn create_unit_in_capital_randomize_and_home() {
        let (mut w, rules) = placed();
        let create = |randomize, in_capital, count| Effect::CreateUnit {
            unit_name: "Warriors".into(),
            owner: "Testers".into(),
            veteran: true,
            count,
            locations: vec![(0, 0), (0, 2), (2, 2)],
            randomize,
            in_capital,
            home: Some("City1".into()),
        };
        let Applied::Created { first, at, .. } = w.apply_effect(&rules, &create(false, true, 1))
        else {
            panic!()
        };
        assert_eq!(at, (6, 2), "City2, the Palace city");
        assert_eq!((w.units[first].home, w.units[first].veteran), (1, true));
        // Randomize: one CRT draw per unit, scanning on from the start.
        let draws = w.combat_rng.draws();
        let Applied::Created { count, .. } = w.apply_effect(&rules, &create(true, false, 3)) else {
            panic!()
        };
        assert_eq!((count, w.combat_rng.draws() - draws), (3, 3));
        // Another civ's units or city block a tile.
        let others = |locations| Effect::CreateUnit {
            unit_name: "Warriors".into(),
            owner: "Others".into(),
            veteran: false,
            count: 1,
            locations,
            randomize: false,
            in_capital: false,
            home: Some("City1".into()),
        };
        assert!(matches!(
            w.apply_effect(&rules, &others(vec![(4, 2), (2, 0)])),
            Applied::Skipped(_)
        ));
        let Applied::Created { first, at, .. } =
            w.apply_effect(&rules, &others(vec![(4, 2), (4, 0)]))
        else {
            panic!()
        };
        assert_eq!(at, (4, 0));
        assert_eq!(w.units[first].home, crate::NO_HOME, "City1 is not theirs");
    }

    /// Every case of `tools/create_unit_check.py`, the original's handler whole: where each unit
    /// goes, its home city and the draws. The dead stand on every tile, in nobody's way.
    #[test]
    fn native_create_unit_vectors() {
        let numbers =
            |text: &str| -> Vec<i32> { text.split(',').filter_map(|n| n.parse().ok()).collect() };
        let rows = |text: &str| -> Vec<Vec<i32>> {
            text.split('+').filter(|r| *r != "-").map(numbers).collect()
        };
        let (mut cases, mut closed_first, mut nowhere) = (0, 0, 0);
        for line in include_str!("../../../docs/evidence/create-unit-vectors.txt")
            .lines()
            .filter(|l| !l.starts_with('#'))
        {
            let f: Vec<&str> = line.split(' ').collect();
            let (closed, kind) = (f[1].parse::<u16>().unwrap(), numbers(f[2]));
            let (domain, flags, owner) = (kind[0], kind[1], kind[2] as u8);
            let mut text = String::from("@COSMIC\n3\n2\n2\n10\n10\n@UNITS\n");
            for _ in 0..6 {
                text += &format!(
                    "Raider, nil, {domain}, 1.,0, 1a,1d, 1h,1f, 1,0, 0, nil, 000000000000000\n"
                );
            }
            text += "\n@UNITS_ADVANCED\n";
            for _ in 0..6 {
                text += &format!("0, 0, 0, 0, 0, 0, {flags:08b}\n");
            }
            text += "\n@TERRAIN\n";
            for t in 0..11 {
                let shut = if closed >> t & 1 == 1 { "yes" } else { "no" };
                text += &format!("T{t},1,2, 1,1,1, no,0,0,0, no,0,0,0, no, {shut}\n");
            }
            let rules = tot_kit::parse_rules(&text);
            assert_eq!(i32::from(rules.unit_advanced_flags(5)), flags);
            let mut w = crate::boot(&synthetic_save(), 0);
            let digit = |c: char| c.to_digit(16).unwrap() as u8;
            w.map.terrain = f[0].chars().map(digit).collect();
            w.ai_state.alive_mask = 0xff;
            w.civs[0].id = owner;
            w.civs[0].plural = "Raiders".into();
            for (k, civ) in w.civs.iter_mut().enumerate().skip(1) {
                civ.plural = format!("Other{k}");
            }
            let (city, unit) = (w.cities[0].clone(), w.units[0].clone());
            let cities = rows(f[3]);
            w.cities = cities
                .iter()
                .enumerate()
                .map(|(i, v)| {
                    let mut c = city.clone();
                    (c.x, c.y, c.owner) = (v[0] as u16, v[1] as u16, v[2] as u16);
                    (c.map_id, c.city_id) = (0, 500 + i as u32);
                    c.flags = 0x80 * v[3] as u32;
                    c.buildings = [(v[4] as u8) << crate::founding::PALACE, 0, 0, 0, 0];
                    c.name = ["Alpha", "Beta", "Gamma", "Delta"][i].into();
                    c
                })
                .collect();
            let stand = |x: i32, y: i32, owner: i32, id: u32| {
                let mut u = unit.clone();
                (u.x, u.y, u.owner, u.id) = (x as u16, y as u16, owner as u8, id);
                (u.type_id, u.home) = (5, crate::NO_HOME);
                u
            };
            let living = rows(f[4]);
            w.units = living
                .iter()
                .enumerate()
                .map(|(i, v)| stand(v[0], v[1], v[2], 100 + i as u32))
                .collect();
            // The engine calls a civ alive that has a unit; this one stands off the map.
            w.units.push(stand(900, 900, i32::from(owner), 99));
            // Killed on every tile, and none of the handler's business.
            w.units.extend(
                (0..4)
                    .flat_map(|y| (0..8).map(move |x| (x, y)))
                    .map(|(x, y)| {
                        let enemy = i32::from(owner) % 7 + 1;
                        stand(x, y, enemy, 0)
                    }),
            );
            let v: Vec<i64> = f[6].split(',').map(|n| n.parse().unwrap()).collect();
            w.combat_rng = crate::combat::CrtRand::new(v[4] as u32);
            let places = rows(f[5]);
            let applied = w.apply_effect(
                &rules,
                &Effect::CreateUnit {
                    unit_name: "Raider".into(),
                    owner: "Raiders".into(),
                    veteran: false,
                    count: v[0] as u32,
                    locations: places.iter().map(|p| (p[0], p[1])).collect(),
                    randomize: v[1] != 0,
                    in_capital: v[2] != 0,
                    home: (v[3] >= 0)
                        .then(|| ["Alpha", "Beta", "Gamma", "Delta"][v[3] as usize].into()),
                },
            );
            let mut made: Vec<_> = w
                .units
                .iter()
                .filter(|u| u.id >= 100 + living.len() as u32)
                .collect();
            made.sort_by_key(|u| u.id);
            let ours: Vec<Vec<i32>> = made
                .iter()
                .map(|u| vec![i32::from(u.x), i32::from(u.y)])
                .collect();
            cases += 1;
            assert_eq!(ours, rows(f[8]), "{line}\n{applied:?}");
            let homes: Vec<i32> = made.iter().map(|u| i32::from(u.home as u8)).collect();
            assert_eq!(homes, numbers(f[9]), "{line}");
            assert!(made.iter().all(|u| u.owner == owner), "{line}");
            assert_eq!(w.combat_rng.state().to_string(), f[10], "{line}");
            nowhere += usize::from(ours.is_empty());
            let first = &places[0];
            let at = w.map.terrain_at(first[0] as u16, first[1] as u16);
            let shut = flags & 0x10 == 0 && at.is_some_and(|t| closed >> t & 1 == 1);
            closed_first += usize::from(shut && !ours.is_empty());
        }
        assert_eq!(cases, 3010);
        assert!(
            closed_first > 50 && nowhere > 500,
            "{closed_first} {nowhere}"
        );
    }

    /// Every case of `tools/event_cities_check.py`: which events a completed item or a lost city
    /// runs, and both tables after ModifyReputation.
    #[test]
    fn native_event_cities_vectors() {
        let civs = [
            "Raiders",
            "Reds",
            "Blues",
            "Greens",
            "Old Golds",
            "Whites",
            "Blacks",
            "Greys",
        ];
        let names: Vec<String> = (0..80).map(|i| format!("Unit {i}")).collect();
        let units: Vec<&str> = names.iter().map(String::as_str).collect();
        let bytes = |t: &str| -> Vec<u8> { t.split(',').map(|n| n.parse().unwrap()).collect() };
        let mut seen = std::collections::BTreeMap::<&str, usize>::new();
        for line in include_str!("../../../docs/evidence/event-cities-vectors.txt")
            .lines()
            .filter(|l| !l.starts_with('#'))
        {
            let f: Vec<&str> = line.split('\t').collect();
            let text = f[1].trim_matches('"').replace("\\n", "\n");
            let alive: u8 = f[2].parse().unwrap();
            let mut events = EventEngine::new(tot_kit::parse_events(&text).unwrap());
            let (mut w, rules) = world();
            events.civ_names = civs.map(String::from);
            if f[0] == "destroyed" {
                let city = w.cities[0].clone();
                w.cities = ["Alpha", "Beta", "Gamma", "Beta", "Delta"]
                    .map(|name| crate::City {
                        name: name.into(),
                        ..city.clone()
                    })
                    .to_vec();
                events.find_towns(&w.cities);
            }
            for step in f[4].split(' ') {
                let s: Vec<&str> = step.split(':').collect();
                let n: Vec<i32> = s[0].split(',').map(|v| v.parse().unwrap()).collect();
                if f[0] == "reputation" {
                    let civ = w.civs[0].clone();
                    w.civs = (1..8u8)
                        .map(|id| {
                            let mut c = civ.clone();
                            (c.id, c.plural) = (id, civs[usize::from(id)].into());
                            c
                        })
                        .collect();
                    let unit = w.units[0].clone();
                    w.units = (1..8u8)
                        .filter(|c| alive >> c & 1 != 0)
                        .map(|owner| {
                            let mut u = unit.clone();
                            (u.owner, u.id) = (owner, 100 + u32::from(owner));
                            u
                        })
                        .collect();
                    w.cities.clear();
                    let t: Vec<&str> = f[3].split('|').collect();
                    let table = |t: &str| -> [[u8; 8]; 8] {
                        let mut rows = t.split('/').map(|r| bytes(r).try_into().unwrap());
                        std::array::from_fn(|_| rows.next().unwrap())
                    };
                    w.ai_state.reputation = bytes(t[0]).try_into().unwrap();
                    w.ai_state.attitudes = table(t[1]);
                    let ctx = Ctx {
                        attacker: Some(civs[n[0] as usize].into()),
                        defender: Some(civs[n[1] as usize].into()),
                        city: Some("Alpha".into()),
                        ..Default::default()
                    };
                    let effects = events.fire("CITYTAKEN", &ctx);
                    assert_eq!(effects.len(), 1, "{line}");
                    w.apply_effects(&rules, &effects);
                    assert_eq!(w.ai_state.reputation.to_vec(), bytes(t[2]), "{line}");
                    assert_eq!(w.ai_state.attitudes, table(t[3]), "{line}");
                    *seen.entry("reputation").or_default() += 1;
                    continue;
                }
                let owner = if f[0] == "built" {
                    n[1] as u8
                } else {
                    bytes(f[3])[n[0] as usize]
                };
                if alive >> owner & 1 == 0 {
                    // The dead build nothing here and lose no city.
                    assert_eq!(s[1], "-", "{line}");
                    continue;
                }
                let news = if f[0] == "built" {
                    crate::events::CityNews::Built {
                        item: n[0],
                        builder: owner,
                    }
                } else {
                    crate::events::CityNews::Destroyed {
                        slot: n[0] as usize,
                        owner,
                    }
                };
                let ran: Vec<String> = events
                    .city_news(news, &units, 1)
                    .iter()
                    .map(|e| match e {
                        Effect::ChangeMoney { amount, .. } => amount.trailing_zeros().to_string(),
                        e => panic!("{e:?}"),
                    })
                    .collect();
                let native = if s[1] == "-" { "" } else { s[1] };
                assert_eq!(ran.join(","), native, "{step} in {line}");
                *seen.entry(f[0]).or_default() += usize::from(!ran.is_empty());
            }
        }
        assert_eq!(seen["reputation"], 600);
        assert!(seen["built"] > 300 && seen["destroyed"] > 400, "{seen:?}");
    }

    /// From the city to the event: a lost city tells its events once, whatever took it, and a
    /// completed item when the round's city passes are done; without events nothing piles up.
    #[test]
    fn city_news_reach_the_events() {
        let (mut w, rules) = placed();
        let pay = |trigger: &str, n: i32| {
            format!("@IF\n{trigger}\n@THEN\nCHANGEMONEY\nreceiver=Testers\namount={n}\n@ENDIF\n")
        };
        let text = pay("CITYDESTROYED\ncity=City0\nowner=ANYBODY", 1)
            + &pay("CITYPRODUCTION\nbuilder=Testers\nunit=Warriors", 100);
        let mut events = EventEngine::new(tot_kit::parse_events(&text).unwrap());
        w.brief(&mut events);
        let gold = w.treasury[1];
        let change = Effect::ChangeTerrain {
            terrain: 0,
            rect: vec![(2, 0); 4],
            map: 0,
            exceptions: 0,
        };
        w.apply_effect(&rules, &change);
        assert_eq!((w.cities[0].city_id, w.treasury[1]), (0, gold));
        assert_eq!(w.settle_city_news(&rules, Some(&mut events)).len(), 1);
        assert!(w.settle_city_news(&rules, Some(&mut events)).is_empty());
        assert_eq!(w.treasury[1], gold + 1);
        w.city_news
            .push(crate::events::CityNews::Destroyed { slot: 0, owner: 1 });
        assert!(
            w.settle_city_news(&rules, Some(&mut events)).is_empty(),
            "once"
        );
        // Every city completes Warriors in this round.
        for c in w.cities.iter_mut().filter(|c| c.city_id != 0) {
            (c.building, c.shield_box) = (1, 200);
        }
        let cities = w.cities.iter().filter(|c| c.city_id != 0).count();
        let mut quiet = w.clone();
        let sum = w.run_turn(&rules, Some(&mut events));
        assert!(sum.built.len() >= 2 && sum.built.len() <= cities, "{sum:?}");
        let paid = sum
            .events
            .iter()
            .filter(|(e, _)| matches!(e, Effect::ChangeMoney { amount: 100, .. }));
        assert_eq!(paid.count(), sum.built.len());
        quiet.run_turn(&rules, None);
        assert!(quiet.city_news.is_empty() && w.city_news.is_empty());
    }

    /// Every case of `tools/event_gifts_check.py`: which city gets what, the draw, and the table of the
    /// advance groups. What follows a completed wonder is not in the vectors.
    #[test]
    fn native_event_gifts_vectors() {
        let civs = [
            "Raiders",
            "Reds",
            "Blues",
            "Greens",
            "Old Golds",
            "Whites",
            "Blacks",
            "Greys",
        ];
        let numbers = |t: &str| -> Vec<i64> { t.split(',').map(|n| n.parse().unwrap()).collect() };
        let (base, _) = world();
        let (mut gifts, mut wonders_given, mut nothing, mut changed) = (0, 0, 0, 0);
        for line in include_str!("../../../docs/evidence/event-gifts-vectors.txt")
            .lines()
            .filter(|l| !l.starts_with('#'))
        {
            let f: Vec<&str> = line.split('\t').collect();
            let text = f[1].trim_matches('"').replace("\\n", "\n");
            let alive: u8 = f[2].parse().unwrap();
            let parties = numbers(f[3]);
            let mut events = EventEngine::new(tot_kit::parse_events(&text).unwrap());
            let effects = events.fire(
                "CITYTAKEN",
                &Ctx {
                    city: Some("Alpha".into()),
                    attacker: Some(civs[parties[0] as usize].into()),
                    defender: Some(civs[parties[1] as usize].into()),
                    ..Default::default()
                },
            );
            assert_eq!(effects.len(), 1, "{line}");
            let mut w = base.clone();
            w.civs = (1..8u8)
                .map(|id| {
                    let mut c = base.civs[0].clone();
                    (c.id, c.plural) = (id, civs[usize::from(id)].into());
                    c
                })
                .collect();
            // A unit off the map keeps its civ alive.
            w.units = (1..8u8)
                .filter(|c| alive >> c & 1 != 0)
                .map(|owner| {
                    let mut u = base.units[0].clone();
                    (u.owner, u.id, u.x, u.y) = (owner, 100 + u32::from(owner), 900, 900);
                    u
                })
                .collect();
            w.cities.clear();
            if f[0] == "enable" {
                for (c, leader) in numbers(f[4]).into_iter().enumerate() {
                    w.ai_state.leader_ids[c] = leader as i16;
                }
                let rows = |t: &str| t.replace(',', "\n");
                let rules = tot_kit::parse_rules(&format!(
                    "@CIVILIZE2\n{}\n\n@LEADERS2\n{}\n",
                    rows(f[5]),
                    rows(f[6])
                ));
                w.apply_effects(&rules, &effects);
                let after: Vec<&str> = f[7].split(',').collect();
                let groups = numbers(f[5]);
                for (c, leader) in numbers(f[4]).into_iter().enumerate() {
                    for (tech, &group) in groups.iter().enumerate() {
                        let native = after[leader as usize].as_bytes()[group as usize] - b'0';
                        let ours = w.tech_group_flag(&rules, c as u8, tech);
                        assert_eq!(ours, native, "civ {c} advance {tech} in {line}");
                    }
                }
                changed += usize::from(f[6] != f[7]);
                continue;
            }
            // A civ that is dead by the table but has cities cannot be here: its cities go.
            let dead = |owner: u8| alive >> owner & 1 == 0;
            let rows: Vec<Vec<&str>> = f[4].split('+').map(|r| r.split(':').collect()).collect();
            if rows.iter().any(|r| dead(r[0].parse().unwrap())) {
                continue;
            }
            for (i, r) in rows.iter().enumerate() {
                let mut c = base.cities[0].clone();
                (c.owner, c.size) = (r[0].parse().unwrap(), r[1].parse().unwrap());
                (c.map_id, c.x, c.y) = (0, i as u16, 0);
                c.city_id = if r[2] == "1" { 500 + i as u32 } else { 0 };
                c.buildings = [0; 5];
                for b in r[3].split('/').filter(|b| *b != "-") {
                    let b: usize = b.parse().unwrap();
                    c.buildings[b >> 3] |= 1 << (b & 7);
                }
                w.cities.push(c);
            }
            for (slot, city) in w.wonders.iter_mut().zip(numbers(f[5])) {
                *slot = city as i16;
            }
            w.combat_rng = crate::combat::CrtRand::new(f[6].parse().unwrap());
            let before = w.clone();
            let Effect::BestowImprovement {
                race,
                improvement,
                capital,
                wonders,
                randomize,
            } = &effects[0]
            else {
                panic!("{effects:?}");
            };
            let city = w.bestowed_city(race, *improvement, [*capital, *wonders, *randomize]);
            assert_eq!(w.combat_rng.state().to_string(), f[10], "{line}");
            // The building bits and the wonders as the handler leaves them.
            let native: Vec<&str> = f[7].split(',').collect();
            let bits = |w: &WorldState| -> Vec<String> {
                let hex = |c: &crate::City| c.buildings.map(|b| format!("{b:02x}")).concat();
                w.cities.iter().map(hex).collect()
            };
            let mut wanted = before.wonders;
            for (slot, city) in wanted.iter_mut().zip(numbers(f[8])) {
                *slot = city as i16;
            }
            if let Some(city) = city {
                let item = *improvement as usize;
                if item >= 40 {
                    w.wonders[item - 40] = city as i16;
                    wonders_given += 1;
                } else {
                    w.cities[city].buildings[item >> 3] |= 1 << (item & 7);
                }
                gifts += 1;
                let owner = w.cities[city].owner;
                assert_eq!(f[9], format!("{owner},{item},{city}"), "{line}");
            } else if bits(&before) == native && w.wonders == wanted {
                nothing += 1;
            } else {
                // The original marks a dead slot, which is no city.
                let given = f[9].rsplit(',').next().unwrap().parse::<usize>().unwrap();
                assert_eq!(w.cities[given].city_id, 0, "{line}");
                continue;
            }
            assert_eq!(bits(&w), native, "{line}");
            assert_eq!(w.wonders, wanted, "{line}");
        }
        assert!(
            gifts > 350 && wonders_given > 150,
            "{gifts} {wonders_given}"
        );
        assert!(nothing > 200 && changed > 500, "{nothing} {changed}");
    }

    /// Through the action itself: a wonder has its city, a second gift of it goes nowhere, and a
    /// Palace takes the old one's place.
    #[test]
    fn a_gift_arrives() {
        let (mut w, rules) = placed();
        let gift = |improvement| Effect::BestowImprovement {
            race: "Testers".into(),
            improvement,
            capital: true,
            wonders: true,
            randomize: false,
        };
        w.wonders = [-1; 28];
        for (k, c) in w.cities.iter_mut().enumerate() {
            c.size = if k == 1 { 9 } else { 1 };
        }
        let given = |city, improvement| Applied::Bestowed { city, improvement };
        assert_eq!(w.apply_effect(&rules, &gift(65)), given(1, 65));
        assert_eq!(w.wonders[25], 1);
        assert!(matches!(
            w.apply_effect(&rules, &gift(65)),
            Applied::Skipped(_)
        ));
        assert!(w.cities[2].has_building(crate::founding::PALACE));
        assert_eq!(w.apply_effect(&rules, &gift(1)), given(1, 1));
        let palaces: Vec<usize> = (0..w.cities.len())
            .filter(|&k| w.cities[k].has_building(crate::founding::PALACE))
            .collect();
        assert_eq!(palaces, [1]);
    }
}
