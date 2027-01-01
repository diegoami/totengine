//! The original's AI for a person's seat ([`crate::human::Standard`]): what it would do with this civ, said and not done.
//!
//! It thinks on a **shadow**: a copy of the board on which the civ is a computer's. What it does there is read off as a
//! [`Wish`], the seat makes an ordinary order of it, and the next shadow is a copy of the board as it stands after that. So one
//! visit of the unit loop is stopped after each of its runs ([`NativeAi::told`]), and nothing it came to on the shadow is believed:
//! the shadow has dice of its own.
//!
//! What lasts from one shadow to the next is the AI's own: its tables and plans, the missions and go-to orders of its units, its
//! generator. The go-to orders a person's units would show are kept here and never given to them.
//!
//! **Engine policy**, for a person's side is not ruled as a computer's:
//! * the cities are asked as a computer's are in their city pass, but when the person's turn has begun;
//! * a computer pays a part of its gold towards an item every turn, a gold for a shield; a person buys it whole, and dearly where
//!   much is missing. So what it would have paid is put into one purse, and of the cities it pays for those are served first that
//!   stand in danger, then those where a shield costs least;
//! * upgrades, units fetched by a city and roads made as a present are the computer's alone, and are left out.

use super::NativeAi;
use crate::ai_purchase::DEFENDER_LOST;
use crate::combat::CrtRand;
use crate::diplomat::Detail;
use crate::human::Standing;
use crate::player::{Order, OrderResult};
use crate::terrain_work::is_job;
use crate::unit_orders::{FORTIFIED, FORTIFYING, NONE, SENTRY};
use crate::WorldState;
use std::collections::{BTreeMap, BTreeSet};
use tot_kit::Rules;

/// Runs of one unit in a turn, after which it is left alone.
const RUNS: u32 = 30;

/// What a run did besides what can be seen of the units.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Told {
    Step(Order),
    /// The mission of the envoy whose step it was.
    Mission(Detail),
    Bribe((u16, u16)),
    Expel((u16, u16)),
    Job(u8),
    Drop((u16, u16)),
    Pillage,
    Cross(usize),
    Found,
    Join,
}

/// What the AI would have done. Units and cities by their slots on the board.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Wish {
    Step {
        unit: usize,
        order: Order,
    },
    Mission {
        unit: usize,
        to: (u16, u16),
        detail: Detail,
    },
    Bribe {
        unit: usize,
        to: (u16, u16),
    },
    Expel {
        unit: usize,
        to: (u16, u16),
    },
    Job {
        unit: usize,
        job: u8,
    },
    Drop {
        unit: usize,
        to: (u16, u16),
    },
    Pillage {
        unit: usize,
    },
    Cross {
        unit: usize,
        map: usize,
    },
    Found {
        unit: usize,
    },
    Join {
        unit: usize,
    },
    /// It went into the city's wonder.
    Help {
        unit: usize,
    },
    Disband {
        unit: usize,
    },
    Fortify {
        unit: usize,
    },
    Sentry {
        unit: usize,
    },
    Airlift {
        unit: usize,
        city: usize,
    },
    Build {
        city: usize,
        item: i8,
    },
    Sell {
        city: usize,
        improvement: u8,
    },
    /// To be paid out of the purse. `urgent`: nobody is in the city, or it has just lost a defender.
    Buy {
        city: usize,
        urgent: bool,
    },
    Rates {
        science: u8,
        tax: u8,
    },
    Government(u8),
    Treaty {
        with: u8,
        now: Standing,
    },
}

impl Wish {
    pub fn unit(self) -> Option<usize> {
        Some(match self {
            Wish::Step { unit, .. }
            | Wish::Mission { unit, .. }
            | Wish::Bribe { unit, .. }
            | Wish::Expel { unit, .. }
            | Wish::Job { unit, .. }
            | Wish::Drop { unit, .. }
            | Wish::Pillage { unit }
            | Wish::Cross { unit, .. }
            | Wish::Found { unit }
            | Wish::Join { unit }
            | Wish::Help { unit }
            | Wish::Disband { unit }
            | Wish::Fortify { unit }
            | Wish::Sentry { unit }
            | Wish::Airlift { unit, .. } => unit,
            _ => return None,
        })
    }
}

/// The standing orders the AI has given a unit.
#[derive(Debug, Clone, Copy)]
struct Mark {
    id: u32,
    orders: u8,
    goto: Option<(u16, u16)>,
}

/// What a turn leaves of a city: its item, box and buildings, and who stands in it.
type Left = (i8, u16, [u8; 5], Vec<Named>);

/// A unit or a city: its slot and its number.
pub(crate) type Named = (usize, u32);

#[derive(Debug, Clone)]
pub(crate) struct Mind {
    civ: u8,
    ai: Option<Box<NativeAi>>,
    marks: BTreeMap<usize, Mark>,
    /// The units that are done for the turn. By slot and number, here and below: older files have one number for many.
    rest: BTreeSet<Named>,
    runs: BTreeMap<Named, u32>,
    /// The gold put aside for purchases.
    purse: i64,
    /// The cities it pays for today, and whether that is urgent.
    paid: Vec<(usize, bool)>,
    /// The cities as the last turn left them.
    cities: BTreeMap<Named, Left>,
}

impl Mind {
    pub fn new(civ: u8) -> Self {
        Self {
            civ,
            ai: None,
            marks: BTreeMap::new(),
            rest: BTreeSet::new(),
            runs: BTreeMap::new(),
            purse: 0,
            paid: Vec::new(),
            cities: BTreeMap::new(),
        }
    }

    /// The unit is left alone until the next turn.
    pub fn leave(&mut self, unit: Named) {
        self.rest.insert(unit);
    }

    /// Gold for purchases.
    pub fn purse(&self) -> i64 {
        self.purse
    }

    pub fn spent(&mut self, gold: i32) {
        self.purse -= i64::from(gold);
    }

    /// The board on which the civ is a computer's. `seen`: what is hidden has been taken out of `real`, so nobody else's plans are
    /// read there either.
    fn shadow(&mut self, real: &WorldState, seen: bool) -> WorldState {
        let mut w = real.clone();
        w.human_mask &= !(1 << self.civ);
        w.rng = crate::rng::Lcg64::new(1);
        w.combat_rng = CrtRand::new(1);
        let theirs = real.native_ai.as_deref().filter(|_| !seen);
        let begins = self.ai.is_none() && theirs.is_none();
        let mut ai = (self.ai.take()).unwrap_or_else(|| match theirs {
            Some(ai) => Box::new(ai.clone()),
            None => Box::new(NativeAi::new(real.rng_seed as u32)),
        });
        ai.civs |= 1 << self.civ;
        ai.lent = false;
        ai.waiting.clear();
        ai.told = Some(Vec::new());
        w.native_ai = Some(ai);
        if begins {
            w.first_attitudes();
        }
        for (&slot, mark) in &self.marks {
            let Some(u) = w.units.get_mut(slot).filter(|u| u.id == mark.id) else {
                continue;
            };
            // What the person's unit works at, it goes on with, and what it has finished is done.
            if u.owner == self.civ && !is_job(u.orders) && !is_job(mark.orders) {
                (u.orders, u.goto) = (mark.orders, mark.goto);
            }
        }
        for (slot, u) in w.units.iter_mut().enumerate() {
            if u.owner == self.civ && self.rest.contains(&(slot, u.id)) {
                u.moves_left = 0;
            }
        }
        w
    }

    /// The AI goes on from here, as far as it is its own.
    fn keep(&mut self, mut w: WorldState) {
        self.ai = w.native_ai.take();
        let own = w.units.iter().enumerate();
        let own = own.filter(|(_, u)| u.id != 0 && u.owner == self.civ);
        self.marks = own
            .map(|(slot, u)| {
                let (id, orders, goto) = (u.id, u.orders, u.goto);
                (slot, Mark { id, orders, goto })
            })
            .collect();
    }

    /// The turn begins: cities, rates, government, treaties, and who is disbanded; the units' plans are made.
    pub fn day(&mut self, real: &WorldState, rules: &Rules, seen: bool) -> Vec<Wish> {
        self.rest.clear();
        self.runs.clear();
        let civ = self.civ;
        let c = usize::from(civ);
        let mut w = self.shadow(real, seen);
        let ai = w.native_ai.as_mut().unwrap();
        // The others' plans are as they have left them, or worked out as for a civ of another policy.
        match real.native_ai.as_deref().filter(|_| !seen) {
            Some(theirs) => {
                for other in (0..8).filter(|&o| o != c) {
                    ai.tables[other] = theirs.tables[other].clone();
                    ai.plans[other] = theirs.plans[other].clone();
                }
                ai.others = theirs.others & !(1 << civ);
            }
            None => ai.others = 0xfe & !(1 << civ),
        }
        let mut wishes = self.cities(&mut w, real, rules);
        w.begin_native_units(rules, civ);
        for (slot, u) in real.units.iter().enumerate() {
            let now = &w.units[slot];
            if u.id != 0 && u.owner == civ && now.id != u.id {
                wishes.push(Wish::Disband { unit: slot });
            }
        }
        let (science, tax) = (w.science_rates[c], w.tax_rates[c]);
        wishes.push(Wish::Rates { science, tax });
        for (slot, city) in own_cities(real, civ) {
            let now = &w.cities[slot];
            if now.city_id != city.city_id {
                continue;
            }
            if now.building != city.building {
                let item = now.building;
                wishes.push(Wish::Build { city: slot, item });
            }
            let gone = (1..40u8).find(|&i| has(&city.buildings, i) && !has(&now.buildings, i));
            wishes.extend(gone.map(|improvement| Wish::Sell {
                city: slot,
                improvement,
            }));
        }
        wishes.extend(self.purchases(&w, rules));
        if w.governments[c] != real.governments[c] {
            wishes.push(Wish::Government(w.governments[c]));
        }
        for with in (1..8u8).filter(|&o| o != civ) {
            let bond = |w: &WorldState| Standing::of(w.diplomacy[c][usize::from(with)]);
            if let Some(now) = bond(&w).filter(|_| bond(&w) != bond(real)) {
                wishes.push(Wish::Treaty { with, now });
            }
        }
        self.keep(w);
        wishes
    }

    /// The city pass of a computer civ without what the person's own has done already.
    fn cities(&mut self, w: &mut WorldState, real: &WorldState, rules: &Rules) -> Vec<Wish> {
        let civ = self.civ;
        let mut wishes = Vec::new();
        w.begin_production_round(civ);
        let own: Vec<usize> = own_cities(real, civ).map(|(slot, _)| slot).collect();
        let before = std::mem::take(&mut self.cities);
        let first = before.is_empty();
        for &slot in &own {
            let Some(totals) = w.refresh_city_totals(rules, slot, false) else {
                continue;
            };
            w.publish_production_totals(rules, slot, &totals);
            let city = &w.cities[slot];
            let (id, item, stock) = (city.city_id, city.building, city.shield_box);
            let finished = match before.get(&(slot, id)) {
                Some((was, held, buildings, _)) => {
                    *was == item && stock < *held || *buildings != city.buildings
                }
                // Founded or taken since; what a scenario begins with is its author's choice, until it is finished.
                None => !first || stock == 0,
            };
            let asks =
                finished || city.flags & 1 != 0 || !w.can_set_production(rules, civ, slot, item);
            let place: Vec<(u16, u16)> = real.units.iter().map(|u| (u.x, u.y)).collect();
            if asks {
                w.ask_production(rules, slot);
            }
            // A computer's city turn takes this mark away again, a person's never does.
            let fell = before.get(&(slot, id)).is_some_and(|(.., there)| {
                let gone = |&(u, id): &Named| real.units.get(u).is_none_or(|u| u.id != id);
                there.iter().any(gone)
            });
            let city = &mut w.cities[slot];
            city.flags = city.flags & !DEFENDER_LOST | if fell { DEFENDER_LOST } else { 0 };
            let (x, y) = (city.x, city.y);
            let urgent = fell || w.tile_stack(x, y).is_empty();
            let gold = w.treasury[usize::from(civ)];
            let rows = w.shield_rows(rules, civ);
            w.buy_native_production(rules, slot, &totals, rows);
            let paid = i64::from(gold) - i64::from(w.treasury[usize::from(civ)]);
            if paid > 0 {
                self.purse += paid;
                self.paid.push((slot, urgent));
            }
            // Who came by air for it.
            for (unit, u) in real.units.iter().enumerate() {
                let now = (w.units[unit].x, w.units[unit].y);
                let (x, y) = (w.cities[slot].x, w.cities[slot].y);
                if u.id != 0 && u.owner == civ && now != place[unit] && now == (x, y) {
                    wishes.push(Wish::Airlift { unit, city: slot });
                }
            }
            if let Some(totals) = w.refresh_city_totals(rules, slot, true) {
                w.publish_production_totals(rules, slot, &totals);
                w.like_governments(rules, slot, &totals);
                let scratch = w.production_work_scratch(rules, slot);
                w.production_city_work_requests(rules, slot, scratch);
                w.note_city_mood(slot, totals.mood.happy - totals.mood.unhappy);
            }
            w.finish_production_city(civ, slot);
        }
        w.finish_civ_pass(rules, civ);
        let gold = i64::from(real.treasury[usize::from(civ)]);
        self.purse = self.purse.min(gold.max(0));
        wishes
    }

    /// The cities it pays for, those in danger first and then by what a shield costs a person there: the fewer are missing the
    /// less each costs, and twice as much where the box is empty.
    fn purchases(&mut self, w: &WorldState, rules: &Rules) -> Vec<Wish> {
        let dear = |slot: usize| {
            let city = &w.cities[slot];
            let cost = match usize::try_from(city.building) {
                Ok(unit) => rules.unit_cost(unit),
                Err(_) => rules.improvement_cost(city.building.unsigned_abs().into()),
            };
            let whole = cost.unwrap_or(0) as i32 * rules.cosmic_row(4).unwrap_or(10) as i32;
            let missing = whole - i32::from(city.shield_box as i16);
            (city.shield_box == 0, missing)
        };
        let mut paid = std::mem::take(&mut self.paid);
        paid.sort_by_key(|&(slot, urgent)| (!urgent, dear(slot), slot));
        let wishes = paid.into_iter();
        wishes
            .map(|(city, urgent)| Wish::Buy { city, urgent })
            .collect()
    }

    /// The person's turn is over: the cities as they are left.
    pub fn night(&mut self, real: &WorldState) {
        self.cities = own_cities(real, self.civ)
            .map(|(i, c)| {
                let there = real.tile_stack(c.x, c.y).into_iter();
                let there = there.map(|u| (u, real.units[u].id)).collect();
                let left = (c.building, c.shield_box, c.buildings, there);
                ((i, c.city_id), left)
            })
            .collect();
    }

    /// What the unit loop does next. `None`: it is through.
    pub fn visit(&mut self, real: &WorldState, rules: &Rules, seen: bool) -> Option<Vec<Wish>> {
        let mut w = self.shadow(real, seen);
        loop {
            let OrderResult::UnitAi { unit, .. } = w.run_unit_ai(rules, None, self.civ) else {
                self.keep(w);
                return None;
            };
            let told = w.native_ai.as_mut().unwrap().told.replace(Vec::new());
            let told = told.unwrap_or_default();
            let Some(id) = real.units.get(unit).map(|u| u.id) else {
                continue;
            };
            let runs = self.runs.entry((unit, id)).or_default();
            *runs += 1;
            let after = &w.units[unit];
            // A step that came to nothing on the shadow, or a blow, may come to something else on the board.
            let here = (after.x, after.y) == (real.units[unit].x, real.units[unit].y);
            let open = here && told.iter().any(|deed| matches!(deed, Told::Step(_)));
            if *runs > RUNS || after.id == id && after.moves_left == 0 && !open {
                self.rest.insert((unit, id));
                if after.id == id {
                    w.units[unit].moves_left = 0;
                }
            }
            let wishes = read(real, &w, unit, &told);
            if !wishes.is_empty() {
                self.keep(w);
                return Some(wishes);
            }
        }
    }

    /// The advance it would take up.
    pub fn research(&mut self, real: &WorldState, rules: &Rules, seen: bool) -> Option<usize> {
        let mut w = self.shadow(real, seen);
        w.choose_native_research(rules, self.civ);
        let chosen = usize::try_from(w.research[usize::from(self.civ)].target).ok();
        self.keep(w);
        chosen
    }

    /// Whether it would rather have war with `other`.
    pub fn wants_war(&mut self, real: &WorldState, rules: &Rules, seen: bool, other: u8) -> bool {
        let w = self.shadow(real, seen);
        let wants = w.wants_war(rules, self.civ, other);
        self.keep(w);
        wants
    }
}

fn has(buildings: &[u8; 5], i: u8) -> bool {
    buildings[usize::from(i / 8)] >> (i % 8) & 1 != 0
}

fn own_cities(w: &WorldState, civ: u8) -> impl Iterator<Item = (usize, &crate::City)> {
    let cities = w.cities.iter().enumerate();
    cities.filter(move |(_, c)| c.city_id != 0 && c.map_id == 0 && c.owner & 15 == u16::from(civ))
}

/// What the run of `unit` has come to on the shadow `w` of `real`.
fn read(real: &WorldState, w: &WorldState, unit: usize, told: &[Told]) -> Vec<Wish> {
    let (was, now) = (&real.units[unit], &w.units[unit]);
    let mut out = Vec::new();
    // Whoever the ship takes along has to be asleep on it first.
    let aboard = |(slot, u): (usize, &crate::Unit)| {
        let there = w.units.get(slot)?;
        let same = u.id != 0 && u.owner == was.owner && slot != unit && there.id == u.id;
        let went = (there.x, there.y) == (now.x, now.y) && (u.x, u.y) != (there.x, there.y);
        (same && went && u.orders != SENTRY).then_some(Wish::Sentry { unit: slot })
    };
    for &deed in told {
        match deed {
            Told::Step(order) => {
                if now.id == was.id && (was.x, was.y) != (now.x, now.y) {
                    out.extend(real.units.iter().enumerate().filter_map(aboard));
                }
                out.push(Wish::Step { unit, order });
            }
            Told::Mission(detail) => {
                if let Some(Wish::Step { order, .. }) = out.pop() {
                    let to = match order {
                        Order::Move { to, .. } => Some(to),
                        _ => None,
                    };
                    out.extend(to.map(|to| Wish::Mission { unit, to, detail }));
                }
            }
            Told::Bribe(to) => {
                out.push(Wish::Bribe { unit, to });
                // The step onto the place of the bribed is part of it.
                return out;
            }
            Told::Expel(to) => out.push(Wish::Expel { unit, to }),
            Told::Job(job) => {
                if was.orders != job {
                    out.push(Wish::Job { unit, job });
                }
            }
            Told::Drop(to) => out.push(Wish::Drop { unit, to }),
            Told::Pillage => out.push(Wish::Pillage { unit }),
            Told::Cross(map) => out.push(Wish::Cross { unit, map }),
            Told::Found => out.push(Wish::Found { unit }),
            Told::Join => out.push(Wish::Join { unit }),
        }
    }
    if !out.is_empty() {
        return out;
    }
    if now.id != was.id {
        // Gone without a word: a caravan into a wonder, or an envoy that nobody needs.
        let helped = w.cities.iter().zip(&real.cities);
        let helped = helped
            .filter(|(a, b)| a.city_id != 0 && a.city_id == b.city_id)
            .any(|(a, b)| a.shield_box > b.shield_box);
        return vec![match helped {
            true => Wish::Help { unit },
            false => Wish::Disband { unit },
        }];
    }
    let still = |orders: u8| matches!(orders, FORTIFYING | FORTIFIED);
    if now.moves_left == 0 {
        if still(now.orders) && !still(was.orders) {
            return vec![Wish::Fortify { unit }];
        }
        if now.orders == SENTRY && was.orders != SENTRY {
            return vec![Wish::Sentry { unit }];
        }
    }
    debug_assert!(now.orders != NONE || was.id == now.id);
    Vec::new()
}

#[cfg(test)]
mod tests {
    use super::super::tests::{campaign, rules};
    use super::*;

    /// The same board: the civ's units once led by the computer and once by what the AI says it would do, both with the same
    /// dice. They come to stand in the same places.
    #[test]
    fn the_standard_ai_says_what_a_computer_does() {
        let rules = rules();
        let (mut units, mut moved) = (0, 0);
        for seed in 1..=16 {
            let game = campaign(seed, 40).game;
            for civ in game.world.living_civs().into_iter().filter(|&c| c > 1) {
                let start = game.world.clone();
                let mut led = start.clone();
                let mut mind = Mind::new(civ);
                mind.ai = led.native_ai.clone();
                let mut own = start.clone();
                while own.run_unit_ai(&rules, None, civ) != OrderResult::UnitAiDone {}
                while let Some(wishes) = mind.visit(&led, &rules, false) {
                    for wish in wishes {
                        match wish {
                            Wish::Step { order, .. } => {
                                led.apply_order(&rules, None, civ, order);
                            }
                            Wish::Found { unit } => {
                                led.found_native_city(&rules, unit).unwrap();
                            }
                            Wish::Fortify { unit } => led.units[unit].moves_left = 0,
                            Wish::Job { unit, job } => {
                                led.units[unit].orders = job;
                                led.work_terrain_job(&rules, unit, job);
                                led.units[unit].moves_left = 0;
                            }
                            other => panic!("seed {seed}, civ {civ}: {other:?}"),
                        }
                    }
                }
                for (slot, u) in start.units.iter().enumerate() {
                    if u.id == 0 || u.owner != civ {
                        continue;
                    }
                    let at = |w: &WorldState| {
                        let u = &w.units[slot];
                        (u.id, u.x, u.y)
                    };
                    assert_eq!(at(&led), at(&own), "seed {seed}, civ {civ}, unit {slot}");
                    units += 1;
                    moved += usize::from((u.x, u.y) != (own.units[slot].x, own.units[slot].y));
                }
                assert_eq!(led.cities.len(), own.cities.len(), "seed {seed}, civ {civ}");
            }
        }
        assert!(units > 60 && moved > 15, "{units} units, {moved} moved");
    }

    /// What the AI has told a unit to do lasts, but for work: that is the board's to say, and what is done is done.
    #[test]
    fn a_standard_order_lasts_and_finished_work_does_not() {
        use crate::goto::GOTO;
        use crate::terrain_work::ROAD;
        let game = campaign(1, 2).game;
        let slot = game
            .world
            .units
            .iter()
            .position(|u| u.id != 0 && u.owner > 0);
        let slot = slot.unwrap();
        let (id, civ) = (game.world.units[slot].id, game.world.units[slot].owner);
        let shown = |on_board: u8, of_the_ai: u8| {
            let mut w = game.world.clone();
            w.units[slot].orders = on_board;
            let mut mind = Mind::new(civ);
            let goto = Some((3, 3));
            let orders = of_the_ai;
            mind.marks.insert(slot, Mark { id, orders, goto });
            mind.shadow(&w, false).units[slot].orders
        };
        assert_eq!(shown(NONE, GOTO), GOTO);
        assert_eq!(shown(FORTIFIED, GOTO), GOTO);
        assert_eq!(shown(ROAD, GOTO), ROAD);
        assert_eq!(shown(NONE, ROAD), NONE);
    }

    /// In older files all units have the same number. One that rests does not silence the others.
    #[test]
    fn standard_orders_for_units_of_one_number() {
        let mut w = campaign(1, 30).game.world;
        let own = |w: &WorldState| -> Vec<usize> {
            let all = w.units.iter().enumerate();
            let own = all.filter(|(_, u)| u.id != 0 && u.owner == 1);
            own.map(|(slot, _)| slot).collect()
        };
        let another = w.units[own(&w)[0]].clone();
        w.units.extend([another.clone(), another]);
        for slot in own(&w) {
            (w.units[slot].id, w.units[slot].moves_left) = (2, 3);
        }
        let mut mind = Mind::new(1);
        let first = own(&w)[0];
        mind.leave((first, 2));
        let shadow = mind.shadow(&w, false);
        let waiting = own(&w)
            .into_iter()
            .filter(|&slot| shadow.units[slot].moves_left > 0);
        assert!(own(&w).len() > 1);
        assert_eq!(waiting.count(), own(&w).len() - 1);
        assert_eq!(shadow.units[first].moves_left, 0);
    }

    /// Towns in danger first, then where least is missing; a mark of a lost defender is looked up anew each day.
    #[test]
    fn standard_purchases_and_the_lost_defender() {
        let rules = rules();
        let mut w = campaign(3, 40).game.world;
        let town = own_cities(&w, 1).map(|(slot, _)| slot).next().unwrap();
        let more = [w.cities[town].clone(), w.cities[town].clone()];
        let at = w.cities.len();
        w.cities.extend(more);
        for (slot, stock) in [(town, 5), (at, 9), (at + 1, 1)] {
            let city = &mut w.cities[slot];
            (city.building, city.shield_box) = (2, stock);
        }
        let mut mind = Mind::new(1);
        mind.paid = vec![(town, false), (at, false), (at + 1, true)];
        let wishes = mind.purchases(&w, &rules);
        let order: Vec<(usize, bool)> = wishes
            .iter()
            .map(|wish| match wish {
                Wish::Buy { city, urgent } => (*city, *urgent),
                other => panic!("{other:?}"),
            })
            .collect();
        assert_eq!(order, [(at + 1, true), (at, false), (town, false)]);

        let mut w = campaign(3, 40).game.world;
        // How often the chooser is asked, and whether the town's purchase is urgent.
        let day = |mind: &mut Mind, w: &WorldState| {
            let mut shadow = mind.shadow(w, false);
            shadow.begin_native_units(&rules, 1);
            let asked = |w: &WorldState| w.native_ai.as_ref().unwrap().tally.production_choices;
            let before = asked(&shadow);
            mind.cities(&mut shadow, w, &rules);
            let urgent = mind.paid.contains(&(town, true));
            (asked(&shadow) - before, urgent)
        };
        let (x, y) = (w.cities[town].x, w.cities[town].y);
        let guard = w.tile_stack(x, y)[0];
        w.treasury[1] = 5000;
        let city = &mut w.cities[town];
        (city.building, city.shield_box) = (2, 5);
        city.flags |= DEFENDER_LOST;
        let mut mind = Mind::new(1);
        mind.night(&w);
        assert_eq!(day(&mut mind, &w), (0, false), "an old mark");
        mind.night(&w);
        w.units[guard].id = 0;
        let (asked, urgent) = day(&mut mind, &w);
        assert!(asked > 0 && urgent, "asked {asked} times");
    }

    /// What a run has come to is read off the shadow: work, a stand, a sleep; and nothing where the unit does so already.
    #[test]
    fn a_standard_wish_is_read_off_the_shadow() {
        use crate::terrain_work::ROAD;
        let w = campaign(1, 2).game.world;
        let unit = w.units.iter().position(|u| u.id != 0 && u.owner > 0);
        let unit = unit.unwrap();
        let wish = |was: u8, now: u8, told: &[Told]| {
            let (mut real, mut shadow) = (w.clone(), w.clone());
            real.units[unit].orders = was;
            (shadow.units[unit].orders, shadow.units[unit].moves_left) = (now, 0);
            read(&real, &shadow, unit, told)
        };
        let job = Told::Job(ROAD);
        assert_eq!(wish(NONE, ROAD, &[job]), [Wish::Job { unit, job: ROAD }]);
        assert_eq!(wish(ROAD, ROAD, &[job]), []);
        assert_eq!(wish(NONE, FORTIFYING, &[]), [Wish::Fortify { unit }]);
        assert_eq!(wish(FORTIFIED, FORTIFYING, &[]), []);
        assert_eq!(wish(NONE, SENTRY, &[]), [Wish::Sentry { unit }]);
        assert_eq!(wish(NONE, NONE, &[]), []);
    }
}
