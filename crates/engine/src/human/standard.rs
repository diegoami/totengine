//! The original's AI as the adviser of a person's seat: what it would order here, one order at a time.
//!
//! [`Standard::next`] says the next order and gives none. Whoever asked gives it to the game as any person's order, or another one,
//! or leaves it ([`Standard::leave`]); then it is asked again and looks at the board as it has become. So a game led by it is a
//! person's game by a person's rules, and its record holds ordinary orders. How it thinks: [`crate::native_ai::lent`].
//!
//! **It keeps house as a person must**, since a computer's side pays nothing for its buildings: of its rates and purchases that is taken
//! which the upkeep allows ([`House`]).
//!
//! **It knows more than the person sees**, as the original's does: every unit and city, and the others' plans. With `seen` it is
//! given the board of a [`super::Draft`], which has nothing that is hidden.
use super::{AudienceChoice, Command, Decision, Entity, HumanSession, Phase, Standing};
use crate::diplomat;
use crate::native_ai::lent::{Mind, Wish};
use crate::player::Order;
use crate::WorldState;
use std::collections::VecDeque;

/// Turns in a row that it has to want another government, since a person's comes at the price of an anarchy, and turns from one
/// change to the next.
const SURE: u8 = 3;
/// The original's AI thinks of its government in every eighth turn alone (`0x50840f`), so that it never wants another three turns
/// in a row. One that [governs](Standard::governing) has to want the same so many of these times in a row.
const TWICE: u8 = 2;
const THINKS: i32 = 8;
const SETTLED: i16 = 25;
/// With plenty of gold, so many turns are to be lived on it.
const LASTS: i32 = 30;
/// Gold for a shield that is paid where no city is in danger.
const FAIR: i32 = 3;
/// Turns between two audiences with the same civ.
const TALKS: i16 = 8;
/// The lines of `DIPLOMACYMENU`.
const ALLY: u8 = 1;
const PEACE: u8 = 2;
const CANCEL: u8 = 6;

/// What an order is about.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Part {
    Cities,
    Realm,
    Talks,
    Units,
}

impl Part {
    pub fn name(self) -> &'static str {
        match self {
            Part::Cities => "cities",
            Part::Realm => "realm",
            Part::Talks => "talks",
            Part::Units => "units",
        }
    }
}

/// An order that the AI would give now.
#[derive(Debug, Clone, Copy)]
pub struct Advice {
    pub part: Part,
    pub command: Command,
}

/// A unit as it was when it was spoken of.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Last {
    slot: usize,
    id: u32,
    at: (u16, u16),
    moves: u32,
    orders: u8,
}

#[derive(Debug, Clone)]
pub struct Standard {
    mind: Mind,
    /// It is given no more than the person sees.
    seen: bool,
    /// It changes the government of the side, leads its spaceship, and has its say in research too where it is `seen`.
    governs: bool,
    /// Where it is `seen` and governs: the board as the person saw it last, without what they do not know, for a question that stands open
    /// when there is none to look at.
    board: Option<Box<WorldState>>,
    /// The turn in which it last spoke of the launch.
    launch: i16,
    turn: i16,
    wishes: VecDeque<Wish>,
    last: Option<Last>,
    government: (u8, u8),
    changed: i16,
    talked: [i16; 8],
    talk: Option<(u8, Standing)>,
}

impl HumanSession {
    /// The original's AI for this seat. `seen`: it is to know no more than the person does; not in a game with scripts.
    pub fn standard(&self, seen: bool) -> Result<Standard, &'static str> {
        if self.is_watched() {
            return Err("nobody has a seat in this game");
        }
        if seen && self.game.world.has_scripts() {
            return Err("in a game with scripts it cannot be kept from what is hidden");
        }
        if !self.game.world.counts_as_original(&self.game.rules) {
            return Err(crate::native_ai::ROAD_MULTIPLIER);
        }
        Ok(Standard {
            mind: Mind::new(self.human),
            seen,
            governs: false,
            board: None,
            launch: i16::MIN,
            turn: i16::MIN,
            wishes: VecDeque::new(),
            last: None,
            government: (0, 0),
            changed: i16::MIN,
            talked: [i16::MIN; 8],
            talk: None,
        })
    }
}

fn unit(w: &WorldState, slot: usize) -> Entity {
    let id = w.units[slot].id;
    Entity { slot, id }
}

fn city(w: &WorldState, slot: usize) -> Entity {
    let id = w.cities[slot].city_id;
    Entity { slot, id }
}

impl Standard {
    /// This one changes the government when it wants another, answers what to learn also where it knows no more than the person does, and
    /// chooses the parts of a spaceship and launches it by the rule of the computer's own. Without it none of that is ever done, which
    /// was a mistake; programs that were judged so go on without it.
    pub fn governing(mut self, governs: bool) -> Self {
        self.governs = governs;
        self
    }

    pub fn governs(&self) -> bool {
        self.governs
    }

    /// What it would order now. `None`: nothing more in this turn, or it is not the person's move.
    pub fn next(&mut self, s: &HumanSession) -> Option<Advice> {
        if s.phase() != Phase::Human || s.decision.is_some() || s.long_move_question().is_some() {
            return None;
        }
        let draft = match self.seen {
            true => Some(s.draft()?),
            false => None,
        };
        let board = draft.as_ref().map_or(s, |d| d.session());
        let (w, rules) = (&board.game.world, &board.game.rules);
        self.look_at_the_last(w);
        if self.turn != w.turn {
            self.turn = w.turn;
            self.wishes = self.mind.day(w, rules, self.seen).into();
            let another = |wish: &Wish| matches!(wish, Wish::Government(_));
            let thinks = (i32::from(w.turn) + i32::from(s.human)) % THINKS == 0;
            let silent = !self.wishes.iter().any(another) && (thinks || !self.governs);
            if w.governments[usize::from(s.human)] != 0 && silent {
                self.government = (0, 0);
            }
        }
        loop {
            while let Some(wish) = self.wishes.pop_front() {
                let Some(advice) = self.order(s, wish) else {
                    if let Some(slot) = wish.unit() {
                        // The next wish of the same run depends on this one, unless it was only for the passage.
                        if !matches!(wish, Wish::Sentry { .. }) {
                            self.mind.leave((slot, w.units[slot].id));
                        }
                    }
                    continue;
                };
                self.last = wish.unit().map(|slot| last(w, slot));
                return Some(advice);
            }
            match self.mind.visit(w, rules, self.seen) {
                Some(wishes) => self.wishes = wishes.into(),
                None => {
                    if self.governs && self.launch != w.turn && w.would_launch(rules, s.human) {
                        self.launch = w.turn;
                        let command = Command::LaunchShip;
                        if s.refusal(command).is_none() {
                            let part = Part::Realm;
                            return Some(Advice { part, command });
                        }
                    }
                    if self.governs && self.seen {
                        self.board = Some(Box::new(without_their_secrets(w, rules, s.human)));
                    }
                    self.mind.night(&s.game.world);
                    return None;
                }
            }
        }
    }

    /// No to what it said last: the unit is left alone in this turn.
    pub fn leave(&mut self) {
        if let Some(last) = self.last.take() {
            self.mind.leave((last.slot, last.id));
            self.wishes.retain(|wish| wish.unit() != Some(last.slot));
        }
    }

    /// Nobody gave the order, and no other: that is a no as well.
    fn look_at_the_last(&mut self, w: &WorldState) {
        let same = |l: &Last| w.units.get(l.slot).is_some_and(|_| last(w, l.slot) == *l);
        if self.last.as_ref().is_some_and(same) {
            self.leave();
        }
        self.last = None;
    }

    /// The order that does it, by a person's rules; nothing where they have none.
    fn order(&mut self, s: &HumanSession, wish: Wish) -> Option<Advice> {
        let (w, rules, us) = (&s.game.world, &s.game.rules, s.human);
        // A wish may be older than what has happened since.
        let alive = |slot: usize| {
            let u = w.units.get(slot);
            u.is_some_and(|u| u.id != 0 && u.owner == us)
        };
        if wish.unit().is_some_and(|slot| !alive(slot)) {
            return None;
        }
        let taken = |all: &[Command]| all.iter().copied().find(|&c| s.refusal(c).is_none());
        let units = |command: Option<Command>| {
            let part = Part::Units;
            command.map(|command| Advice { part, command })
        };
        let cities = |command: Command| {
            let part = Part::Cities;
            Some(Advice { part, command })
        };
        let realm = |command: Command| {
            let part = Part::Realm;
            Some(Advice { part, command })
        };
        match wish {
            Wish::Step { unit: u, order } => {
                let unit = unit(w, u);
                units(match order {
                    Order::OccupyCity { city: c, .. } => {
                        let city = city(w, c);
                        taken(&[
                            Command::Occupy { unit, city },
                            Command::OccupySure { unit, city },
                        ])
                    }
                    Order::Move { to, .. } => {
                        let caravan = rules.unit_role(usize::from(w.units[u].type_id))
                            == Some(crate::caravan::ROLE_CARAVAN);
                        let gate = w.city_at(to.0, to.1).filter(|_| caravan);
                        let gate = gate.map(|c| city(w, c));
                        let trade =
                            gate.and_then(|city| taken(&[Command::EstablishRoute { unit, city }]));
                        trade.or_else(|| {
                            taken(&[Command::Move { unit, to }, Command::MoveSure { unit, to }])
                        })
                    }
                    _ => None,
                })
            }
            Wish::Mission {
                unit: u,
                to,
                detail,
            } => {
                let (unit, city) = (unit(w, u), city(w, w.city_at(to.0, to.1)?));
                use diplomat::Detail as D;
                let mission = match detail {
                    D::None | D::Declined => diplomat::ESTABLISH_EMBASSY,
                    D::Sabotaged { .. } => diplomat::INDUSTRIAL_SABOTAGE,
                    D::Poisoned { .. } => diplomat::POISON_WATER,
                    D::Incited { .. } => {
                        let choice = 1;
                        let pays = Command::InciteRevolt { unit, city, choice };
                        return units(taken(&[pays]));
                    }
                    _ => diplomat::STEAL_TECHNOLOGY,
                };
                units(taken(&[false, true].map(|sure| Command::DiplomatMission {
                    unit,
                    city,
                    mission,
                    sure,
                })))
            }
            Wish::Bribe { unit: u, to } => {
                let (unit, sabotage) = (unit(w, u), false);
                units(taken(&[Command::BribeUnit { unit, to, sabotage }]))
            }
            Wish::Expel { unit: u, to } => {
                let unit = unit(w, u);
                units(taken(&[Command::Expel { unit, to }]))
            }
            Wish::Job { unit: u, job } => {
                let unit = unit(w, u);
                units(taken(&[Command::TerrainJob { unit, job }]))
            }
            Wish::Drop { unit: u, to } => {
                let unit = unit(w, u);
                units(taken(&[false, true].map(|sure| Command::Paradrop {
                    unit,
                    to,
                    sure,
                })))
            }
            Wish::Pillage { unit: u } => {
                let (unit, choice) = (unit(w, u), 0);
                units(taken(&[false, true].map(|sure| Command::Pillage {
                    unit,
                    choice,
                    sure,
                })))
            }
            Wish::Cross { unit: u, map } => {
                let unit = unit(w, u);
                units(taken(&[Command::Cross { unit, map }]))
            }
            Wish::Found { unit: u } => {
                let unit = unit(w, u);
                units(taken(&[Command::BeginFound { unit }]))
            }
            Wish::Join { unit: u } => {
                let unit = unit(w, u);
                units(taken(&[Command::JoinCity { unit }]))
            }
            Wish::Help { unit: u } => {
                let at = (w.units[u].x, w.units[u].y);
                let (unit, city) = (unit(w, u), city(w, w.city_at(at.0, at.1)?));
                units(taken(&[Command::HelpWonder { unit, city }]))
            }
            Wish::Disband { unit: u } => {
                let unit = unit(w, u);
                units(taken(&[Command::Disband { unit }]))
            }
            Wish::Fortify { unit: u } => {
                let unit = unit(w, u);
                units(taken(&[Command::Fortify { unit }]))
            }
            Wish::Sentry { unit: u } => {
                let unit = unit(w, u);
                units(taken(&[Command::Sentry { unit }]))
            }
            Wish::Airlift { unit: u, city: c } => {
                let (unit, city) = (unit(w, u), city(w, c));
                units(taken(&[false, true].map(|risk| Command::Airlift {
                    unit,
                    city,
                    risk,
                })))
            }
            Wish::Build { city: c, item } => {
                let fits = w.can_set_production(rules, us, c, item);
                let city = city(w, c);
                fits.then(|| cities(Command::Production { city, item }))?
            }
            Wish::Sell {
                city: c,
                improvement,
            } => {
                let quote = w.quote_sale(rules, us, c, improvement).ok()?;
                let city = city(w, c);
                cities(Command::Sell { city, quote })
            }
            Wish::Buy { city: c, urgent } => {
                let quote = w.quote_hurry(rules, us, c).ok()?;
                let city = city(w, c);
                let kept = quote.treasury - upkeep(w, rules, us);
                let missing = i32::from(quote.required) - i32::from(quote.stored);
                let fair = urgent || quote.price <= FAIR * missing;
                let paid = i64::from(quote.price) <= self.mind.purse();
                (quote.price > 0 && quote.price <= kept && fair && paid).then(|| {
                    self.mind.spent(quote.price);
                    cities(Command::Buy { city, quote })
                })?
            }
            Wish::Rates { science, tax } => {
                let c = usize::from(us);
                let (science, tax) = House::new(w, rules, us).rates(science, tax);
                let new = (science, tax) != (w.science_rates[c], w.tax_rates[c]);
                new.then(|| realm(Command::Rates { science, tax }))?
            }
            Wish::Government(wish) => {
                let (before, turns) = self.government;
                let turns = if before == wish { turns + 1 } else { 1 };
                let sure = if self.governs { TWICE } else { SURE };
                self.government = (wish, turns.min(sure));
                let now = w.governments[usize::from(us)];
                let free = now != 0 && w.turn.saturating_sub(self.changed) >= SETTLED;
                let may = w.eligible_governments(rules, us).contains(&wish);
                (turns >= sure && free && may && s.refusal(Command::Revolution).is_none()).then(
                    || {
                        self.changed = w.turn;
                        realm(Command::Revolution)
                    },
                )?
            }
            Wish::Treaty { with, now } => {
                let due = w.turn.saturating_sub(self.talked[usize::from(with)]) >= TALKS;
                (due && s.audience(with).is_ok()).then(|| {
                    self.talked[usize::from(with)] = w.turn;
                    self.talk = Some((with, now));
                    let command = Command::Audience { civ: with };
                    let part = Part::Talks;
                    Some(Advice { part, command })
                })?
            }
        }
    }

    /// What it would answer to the game's question; `None` where it has no opinion of its own.
    pub fn answer(&mut self, s: &HumanSession) -> Option<Command> {
        let (w, rules) = (&s.game.world, &s.game.rules);
        match s.decision.as_ref()? {
            Decision::Research { id, available, .. } => {
                let advance = match self.seen {
                    // There is no board of what is seen while a question is open: the last one, with what the person has learnt since.
                    true => {
                        let board = self.board.as_deref_mut()?;
                        let us = usize::from(s.human);
                        board.turn = w.turn;
                        board.techs[us] = w.techs[us];
                        board.research[us] = w.research[us].clone();
                        self.mind.research(board, rules, true)
                    }
                    false => self.mind.research(w, rules, false),
                };
                let advance = advance.filter(|a| available.contains(a))?;
                Some(Command::Research {
                    decision: *id,
                    advance,
                })
            }
            Decision::Government { id, eligible } => {
                let government = Some(self.government.0).filter(|g| eligible.contains(g))?;
                Some(Command::Government {
                    decision: *id,
                    government,
                })
            }
            Decision::ShipPart { id, open } if self.governs => Some(Command::ShipPart {
                decision: *id,
                kind: w.part_for(s.human, open)?,
            }),
            Decision::Emissary { id, civ, key, .. } => {
                let peace = matches!(
                    *key,
                    "PROPOSECEASE"
                        | "WALLCEASE"
                        | "GRANTCEASE"
                        | "PROPOSEPEACE"
                        | "PROPOSEALLIANCE"
                );
                let yes = *key == "EMISSARY"
                    || key.starts_with("VIOLATOR")
                    || peace && (self.seen || !self.mind.wants_war(w, rules, false, *civ));
                let decision = *id;
                Some(Command::AnswerEmissary { decision, yes })
            }
            Decision::Audience {
                id, civ, choices, ..
            } => {
                let line = match self.talk.take() {
                    Some((with, now)) if with == *civ => match now {
                        Standing::Alliance => ALLY,
                        Standing::Peace | Standing::CeaseFire => PEACE,
                        Standing::War => CANCEL,
                    },
                    _ => 0,
                };
                let said = |c: &AudienceChoice| *c == AudienceChoice::Line(line);
                Some(Command::AnswerAudience {
                    decision: *id,
                    choice: choices.iter().position(said).unwrap_or(0),
                })
            }
            _ => None,
        }
    }
}

/// The board without what a person is not told of the others: which advances they have, where there is no embassy.
fn without_their_secrets(w: &WorldState, rules: &tot_kit::Rules, us: u8) -> WorldState {
    let mut out = w.clone();
    for civ in (1..8u8).filter(|&c| c != us && !super::foreign::tells(w, rules, us, c)) {
        out.techs[usize::from(civ)].fill(0);
    }
    out
}

fn last(w: &WorldState, slot: usize) -> Last {
    let u = &w.units[slot];
    Last {
        slot,
        id: u.id,
        at: (u.x, u.y),
        moves: u.moves_left,
        orders: u.orders,
    }
}

/// The gold that the buildings of all cities take each turn, which a computer's side does not pay.
fn upkeep(w: &WorldState, rules: &tot_kit::Rules, civ: u8) -> i32 {
    let own = |c: &&crate::City| c.city_id != 0 && c.owner & 15 == u16::from(civ);
    let of = |c: &crate::City| -> i32 {
        let there = (1..36).filter(|&b| c.has_building(b));
        there.map(|b| w.improvement_upkeep(rules, civ, b)).sum()
    };
    w.cities.iter().filter(own).map(of).sum()
}

/// What a split of the income would bring, tried on a copy.
struct House<'a> {
    w: WorldState,
    rules: &'a tot_kit::Rules,
    civ: u8,
    /// Gold that has to come in each turn: less than the upkeep as long as there is plenty.
    needed: i32,
}

impl<'a> House<'a> {
    fn new(w: &WorldState, rules: &'a tot_kit::Rules, civ: u8) -> Self {
        let (upkeep, gold) = (upkeep(w, rules, civ), w.treasury[usize::from(civ)]);
        let plenty = (gold - upkeep).max(0) / LASTS;
        let w = w.clone();
        Self {
            w,
            rules,
            civ,
            needed: upkeep - plenty,
        }
    }

    /// Gold that is missing (0 or less), cities in disorder (0 or less), and science.
    fn try_out(&mut self, science: u8, tax: u8) -> (i32, i32, i32) {
        let c = usize::from(self.civ);
        (self.w.science_rates[c], self.w.tax_rates[c]) = (science, tax);
        let (mut gold, mut angry, mut beakers) = (0, 0, 0);
        for slot in 0..self.w.cities.len() {
            let city = &self.w.cities[slot];
            if city.city_id == 0 || city.owner & 15 != u16::from(self.civ) {
                continue;
            }
            let Some(totals) = self.w.city_totals(self.rules, slot, false) else {
                continue;
            };
            if totals.mood.unhappy > totals.mood.happy {
                angry += 1;
            } else {
                gold += totals.finance.taxes;
                beakers += totals.finance.science;
            }
        }
        ((gold - self.needed).min(0), -angry, beakers)
    }

    /// What the AI wants, if a person's side can afford it; else what comes nearest to that: the upkeep is paid, no city is in
    /// disorder, and then as much science as goes.
    fn rates(mut self, science: u8, tax: u8) -> (u8, u8) {
        let most = crate::rates::max_rate(self.w.governments[usize::from(self.civ)]);
        let (science, tax) = within(most, science, tax);
        let wanted = self.try_out(science, tax);
        if (wanted.0, wanted.1) == (0, 0) {
            return (science, tax);
        }
        let luxury = 10 - science - tax;
        let mut best = (wanted, (science, tax));
        for luxury in luxury..=(luxury + 3).min(most) {
            for tax in (0..=most.min(10 - luxury)).filter(|t| 10 - luxury - t <= most) {
                let split = (10 - luxury - tax, tax);
                let came = self.try_out(split.0, split.1);
                if came > best.0 {
                    best = (came, split);
                }
            }
        }
        best.1
    }
}

/// Rates in tenths that a person's government allows: no share above `most`, and the rest is for luxuries.
fn within(most: u8, science: u8, tax: u8) -> (u8, u8) {
    let (science, mut tax) = (science.min(most), tax.min(most));
    let rest = 10u8.saturating_sub(science + tax);
    tax += rest.saturating_sub(most);
    (science, tax)
}

#[cfg(test)]
mod tests {
    use super::super::given::tests::give;
    use super::*;
    use crate::campaign::AiPolicy::OriginalUnits1;
    use crate::newgame::NewGameConfig;

    fn game(seed: u32) -> HumanSession {
        let rules = tot_kit::parse_rules(concat!(
            include_str!("../../tests/fixtures/campaign-rules.txt"),
            "\n",
            include_str!("../../tests/fixtures/builtin-settings.txt")
        ));
        let config = NewGameConfig {
            civilizations: 3,
            gameplay_seed: seed,
            world: crate::worldgen::WorldConfig {
                seed,
                width: 40,
                height: 50,
                ..Default::default()
            },
            ..Default::default()
        };
        HumanSession::generated_with_policy(config, rules, 1, OriginalUnits1).unwrap()
    }

    /// The AI's answer, or the first that is offered.
    fn answer(s: &mut HumanSession, ai: &mut Standard) {
        while let Some(decision) = s.view().decision {
            let command = ai.answer(s).or(match decision {
                Decision::Research { id, available, .. } => Some(Command::Research {
                    decision: id,
                    advance: available[0],
                }),
                Decision::Founding { id, .. } => Some(Command::NameCity {
                    decision: id,
                    name: crate::player::CityName::new("Town").unwrap(),
                }),
                Decision::Government { id, eligible } => Some(Command::Government {
                    decision: id,
                    government: eligible[0],
                }),
                Decision::Rates { id, opening, .. } => Some(Command::ReviewRates {
                    decision: id,
                    science: opening[2],
                    tax: opening[0],
                }),
                _ => None,
            });
            give(s, command.unwrap()).unwrap();
        }
    }

    /// A whole stretch of a person's game led by it: every order is taken, asking changes nothing of the game, and the side grows.
    #[test]
    fn it_leads_a_persons_side_by_ordinary_orders() {
        for (seed, seen) in [(7, false), (9, true)] {
            let mut s = game(seed);
            let mut ai = s.standard(seen).unwrap();
            let (mut given, mut refused) = (0, 0);
            for _ in 0..100 {
                answer(&mut s, &mut ai);
                loop {
                    let before = (s.board(), s.inputs(), s.revision);
                    let Some(advice) = ai.next(&s) else { break };
                    assert_eq!((s.board(), s.inputs(), s.revision), before);
                    match give(&mut s, advice.command) {
                        Ok(_) => given += 1,
                        Err(_) => {
                            refused += 1;
                            ai.leave();
                        }
                    }
                    answer(&mut s, &mut ai);
                }
                give(&mut s, Command::EndTurn).unwrap();
                while s.phase() == Phase::Opponents {
                    assert!(s.advance(256) > 0);
                    answer(&mut s, &mut ai);
                }
                if s.phase() != Phase::Human {
                    break;
                }
            }
            assert!(given > 40, "seen {seen}: {given} orders");
            assert!(refused * 20 < given, "seen {seen}: {refused} of {given}");
            assert!(s.view().cities.len() > 1, "seen {seen}");
        }
    }

    /// The governments of a side it leads for so many turns, a turn each; the person answers what it leaves open.
    fn reign(seed: u32, turns: usize, governs: bool) -> Vec<u8> {
        let mut s = game(seed);
        // Monarchy, which this side would learn much later.
        const MONARCHY: usize = 54;
        s.game.world.techs[1][MONARCHY / 8] |= 1 << (MONARCHY % 8);
        // Who does not say it has one that leaves the government alone.
        let mut ai = s.standard(true).unwrap();
        if governs {
            ai = ai.governing(true);
        }
        let mut out = Vec::new();
        while out.len() < turns && s.phase() == Phase::Human {
            answer(&mut s, &mut ai);
            while let Some(advice) = ai.next(&s) {
                if give(&mut s, advice.command).is_err() {
                    ai.leave();
                }
                answer(&mut s, &mut ai);
            }
            out.push(s.game.world.governments[1]);
            give(&mut s, Command::EndTurn).unwrap();
            while s.phase() == Phase::Opponents {
                assert!(s.advance(256) > 0);
                answer(&mut s, &mut ai);
            }
        }
        out
    }

    /// It leaves Despotism by an anarchy where it is to govern, and not where the program was judged without that.
    #[test]
    fn one_that_governs_leaves_despotism() {
        for seed in [7, 9] {
            assert!(reign(seed, 80, false).iter().all(|&g| g == 1));
            let governments = reign(seed, 80, true);
            let anarchy = governments.iter().position(|&g| g == 0);
            let then = anarchy.and_then(|a| governments[a..].iter().find(|&&g| g != 0));
            assert_eq!(then, Some(&2), "{governments:?}");
        }
    }

    /// What it would learn next once its day is over and the game asks.
    fn learns(s: &HumanSession, governs: bool) -> Option<Command> {
        let mut s = s.clone();
        let mut ai = s.standard(true).unwrap();
        if governs {
            ai = ai.governing(true);
        }
        while ai.next(&s).is_some() {
            ai.leave();
        }
        s.decision = Some(Decision::Research {
            id: 1,
            available: (s.game.world).human_research_candidates(&s.game.rules, 1),
            default: None,
        });
        ai.answer(&s)
    }

    /// Where it governs it has a say in research with no more than the person's sight, and then the others' advances count only where the
    /// person is told of them.
    #[test]
    fn research_goes_by_what_the_person_is_told() {
        let mut s = game(1);
        let mut ai = s.standard(true).unwrap();
        answer(&mut s, &mut ai);
        assert_eq!(learns(&s, false), None);
        let choice = learns(&s, true).expect("it knows what to learn");
        let w = &mut s.game.world;
        w.treasury[2] = 9999;
        // They know all there is, and nobody tells us so.
        for civ in [2, 3] {
            w.techs[civ].fill(0xff);
            w.diplomacy[1][civ] &= !0x80;
        }
        let board = without_their_secrets(w, &s.game.rules, 1);
        assert!([2, 3].iter().all(|&c| board.techs[c] == [0; 32]));
        assert_eq!(board.techs[1], w.techs[1]);
        assert_eq!(learns(&s, true), Some(choice));
        s.game.world.diplomacy[1][2] |= 0x80;
        let told = without_their_secrets(&s.game.world, &s.game.rules, 1);
        assert_eq!((told.techs[2], told.techs[3]), ([0xff; 32], [0; 32]));
    }

    /// The parts of the ship and its launch, by the rule of the computer's own; spoken of once a day.
    #[test]
    fn it_leads_the_ship_where_it_governs() {
        for governs in [false, true] {
            let mut s = game(1);
            let mut ai = s.standard(true).unwrap();
            if governs {
                ai = ai.governing(true);
            }
            answer(&mut s, &mut ai);
            let ship = |s: &mut HumanSession, parts: [i16; 6]| {
                let w = &mut s.game.world;
                w.wonders[crate::spaceship::APOLLO] = 0;
                w.ai_state.ships[1].flags = crate::spaceship::BEGUN;
                w.ai_state.ships[1].parts = parts;
            };
            ship(&mut s, [21, 2, 1, 1, 1, 0]);
            let asked = |s: &mut HumanSession, ai: &mut Standard, open: Vec<u8>| {
                let before = s.decision.replace(Decision::ShipPart { id: 7, open });
                let said = ai.answer(s);
                s.decision = before;
                said
            };
            let kind = |kind| governs.then_some(Command::ShipPart { decision: 7, kind });
            assert_eq!(asked(&mut s, &mut ai, vec![1, 2]), kind(2));
            assert_eq!(asked(&mut s, &mut ai, vec![3, 4, 5]), kind(5));
            let launches = |s: &HumanSession, ai: &mut Standard| {
                let mut n = 0;
                while let Some(advice) = ai.next(s) {
                    n += usize::from(advice.command == Command::LaunchShip);
                    ai.leave();
                }
                n
            };
            // With so much gold a person's ship would be a reason for the computer to hurry.
            s.game.world.treasury[1] = 2000;
            assert_eq!(
                launches(&s, &mut ai),
                0,
                "without solar panels it has no chance"
            );
            ship(&mut s, [21, 5, 5, 1, 1, 1]);
            assert_eq!(launches(&s, &mut ai), usize::from(governs));
            assert_eq!(launches(&s, &mut ai), 0, "once a day");
        }
    }

    /// With `seen` it says the same whatever is hidden.
    #[test]
    fn what_is_hidden_is_not_used() {
        let advice = |s: &HumanSession| {
            let mut ai = s.standard(true).unwrap();
            let mut out = Vec::new();
            while let Some(advice) = ai.next(s) {
                out.push(format!("{advice:?}"));
                ai.leave();
            }
            out
        };
        let mut s = game(1);
        let mut ai = s.standard(true).unwrap();
        answer(&mut s, &mut ai);
        let before = advice(&s);
        assert!(!before.is_empty());
        let sight = s.game.world.visible_indices(&s.game.rules, 1);
        let w = &mut s.game.world;
        let mut hidden = 0;
        for slot in 0..w.units.len() {
            let u = &w.units[slot];
            let at = w.map.stored_index(u.x, u.y);
            if u.id != 0 && u.owner > 1 && at.is_some_and(|i| sight.binary_search(&i).is_err()) {
                w.units[slot].id = 0;
                hidden += 1;
            }
        }
        w.treasury[2] = 9999;
        w.rng = crate::rng::Lcg64::new(77);
        assert!(hidden > 1);
        assert_eq!(advice(&s), before);
    }

    /// A no leaves the unit alone for the day, and so does silence.
    #[test]
    fn what_is_left_alone_is_not_spoken_of_again() {
        for aloud in [true, false] {
            let mut s = game(1);
            let mut ai = s.standard(false).unwrap();
            answer(&mut s, &mut ai);
            let mut spoken = Vec::new();
            while let Some(advice) = ai.next(&s) {
                spoken.push(format!("{:?}", advice.command));
                if aloud {
                    ai.leave();
                }
                assert!(spoken.len() < 50, "{spoken:?}");
            }
            let mut once = spoken.clone();
            once.dedup();
            assert_eq!(once, spoken);
            assert!(!spoken.is_empty());
        }
    }

    #[test]
    fn rates_stay_within_what_the_government_allows() {
        assert_eq!(within(6, 9, 1), (6, 1));
        assert_eq!(within(6, 1, 2), (1, 3));
        assert_eq!(within(8, 5, 5), (5, 5));
        for most in [6, 7, 8, 10] {
            for science in 0..=10 {
                for tax in 0..=10 - science {
                    let (s, t) = within(most, science, tax);
                    assert!(s <= most && t <= most && s + t <= 10 && 10 - s - t <= most);
                }
            }
        }
    }
}
