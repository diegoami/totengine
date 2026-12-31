//! What a person says to a computer civ in an audience: the lines of `DIPLOMACYMENU` and the civ's answers (`0x44b755`),
//! and presents (`0x44f361`). The menu comes at the end of the same talk as a meeting's (`0x453e46..0x453fce`), again and
//! again until the person has said goodbye or the civ's patience is at its end.
//!
//! Native by the replays of `tools/audience_check.py`, box by box. Proposals (`0x44dfb9`) are at the end: an exchange of
//! knowledge, and a war for a price. The exchange of maps is not offered.
//!
//! The original's own ways, kept: whoever has broken more than two promises is told `NOBETRAYWEAK`, whether the civ is weak
//! or not; a tribute or a present asked of an ally uses up all of the civ's patience at once; and the money an ally asks for
//! an advance goes to nobody.

use super::*;
use crate::human::Entity;

/// The lines of `DIPLOMACYMENU`.
const ALLY: u8 = 1;
const PEACE_LINE: u8 = 2;
const PRESENT: u8 = 3;
const TRIBUTE: u8 = 4;
const WITHDRAW: u8 = 5;
const CANCEL: u8 = 6;
const PROPOSAL: u8 = 7;
const GIFT: u8 = 8;

/// A treaty broken for another's sake, a war for a friend (`0x80800`).
const FOR_A_FRIEND: u32 = 0x8_0800;
/// `0x20000` of the third civ's word of the person makes the war cheaper; no routine of ours sets it.
const BRIBED: u32 = 0x2_0000;
/// A list of units holds no more.
const MOST_IN_LIST: usize = 9;

/// What one can choose in an audience ([`crate::human::Decision::Audience`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AudienceChoice {
    /// Always the first: goodbye in the menu, never mind elsewhere.
    Leave,
    /// A line of the box, by its number in `Game.txt`.
    Line(u8),
    Advance(u8),
    Gold(i32),
    City(Entity),
    Unit(Entity),
    /// Another civ.
    Civ(u8),
}

/// What the person has answered to the questions of a talk so far.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Answer {
    Said(bool),
    /// The index of a choice.
    Chosen(usize),
}

impl Answer {
    /// The answers of an audience as the order log has them.
    pub fn log(answers: &[Answer]) -> String {
        let words = answers.iter().map(|a| match a {
            Answer::Said(true) => "y".into(),
            Answer::Said(false) => "n".into(),
            Answer::Chosen(n) => n.to_string(),
        });
        words.collect::<Vec<_>>().join(",")
    }

    pub fn read(text: &str) -> Option<Vec<Answer>> {
        let words = text.split(',').filter(|w| *w != "-");
        let read = words.map(|w| match w {
            "y" => Some(Answer::Said(true)),
            "n" => Some(Answer::Said(false)),
            n => n.parse().ok().map(Answer::Chosen),
        });
        read.collect()
    }
}

use AudienceChoice::{Advance, City, Civ, Gold, Leave, Line, Unit};

/// Why the civ would sign, besides that it likes to (`[ebp-0x18]`, `[ebp-0x24]`).
#[derive(Clone, Copy, Default)]
struct Reasons {
    /// The third civ has fought it, and is as strong as the person would have it.
    enemy: bool,
    /// The third civ is the person's ally.
    friend: bool,
    /// It has found one to stand against.
    found: bool,
    /// A wonder of the person's: it signs whatever is refused.
    wonder: bool,
}

impl Reasons {
    /// The person has refused something; whether it signs all the same.
    fn refused(&mut self) -> bool {
        *self = Reasons {
            wonder: self.wonder,
            ..Reasons::default()
        };
        self.wonder
    }
}

impl Parley<'_, '_, '_> {
    fn choose(&mut self, key: &'static str, choices: Vec<AudienceChoice>) -> Talk<AudienceChoice> {
        let question = Question {
            key,
            gold: self.w.treasury[usize::from(self.person)],
            about: About::default(),
        };
        self.choose_about(question, choices)
    }

    fn choose_about(
        &mut self,
        question: Question,
        choices: Vec<AudienceChoice>,
    ) -> Talk<AudienceChoice> {
        match (self.table.choose)(question, &choices) {
            Some(n) => Ok(choices.get(n).copied().unwrap_or(Leave)),
            None => {
                self.table.open = Some(choices);
                Err(question)
            }
        }
    }

    fn rank(&self, civ: u8) -> i32 {
        i32::from(self.w.ai_state.power_ranks[usize::from(civ)])
    }

    fn acquired_by(&self, civ: u8) -> i32 {
        self.w.acquired(civ)
    }

    fn purse(&self, civ: u8) -> i32 {
        self.w.treasury[usize::from(civ)]
    }

    fn betrayals(&self) -> i32 {
        i32::from(self.w.ai_state.reputation[usize::from(self.person)])
    }

    /// `0x453e46..0x453fce`: the menu. Whether the person said goodbye.
    pub(super) fn menu(&mut self) -> Talk<bool> {
        let mut gifts = 0;
        loop {
            let patience = self.patience();
            *patience = (*patience).max(0);
            let lines = self.lines();
            let over = match self.choose("DIPLOMACYMENU", lines)? {
                Line(GIFT) => {
                    self.give(&mut gifts)?;
                    false
                }
                Line(PROPOSAL) => {
                    self.propose()?;
                    false
                }
                Line(ALLY) => self.ask_alliance()?,
                Line(PEACE_LINE) => self.ask_peace()?,
                Line(CANCEL) => self.cancel_alliance(),
                Line(line) => self.demand(line)?,
                _ => return Ok(true),
            };
            if over {
                return Ok(false);
            }
            *self.patience() += 1;
            if i32::from(*self.patience()) >= self.endurance() {
                self.say(if self.allied() {
                    "PATIENCEALLY"
                } else {
                    "PATIENCE"
                });
                return Ok(false);
            }
        }
    }

    /// `0x450115`: the lines that apply.
    fn lines(&self) -> Vec<AudienceChoice> {
        let word = self.word();
        let ally = word & ALLIANCE != 0;
        let peace = !ally && word & PEACE != 0;
        let republic = self.w.governments[usize::from(self.person)] >= REPUBLIC;
        let shown = [
            (ALLY, peace),
            (PEACE_LINE, !peace && !ally),
            (PRESENT, ally),
            (TRIBUTE, !ally && !republic),
            (WITHDRAW, peace && word & SIGNED == 0),
            (CANCEL, ally),
            (PROPOSAL, true),
            (GIFT, true),
        ];
        let lines = shown.into_iter().filter(|l| l.1).map(|l| Line(l.0));
        std::iter::once(Leave).chain(lines).collect()
    }

    /// The third civ is one the person does not fight though it knows it, and it has fought the civ (`0x44ba3f`, `0x44c7d3`).
    fn common_enemy(&self) -> bool {
        let Ok(third @ 1..) = u8::try_from(self.s.third) else {
            return false;
        };
        let word = self.w.towards(self.person, third);
        if self.w.ai_hostile(self.person.into(), third.into()) || word & CONTACT == 0 {
            return false;
        }
        let mine = self.w.might(self.civ).0;
        let bound = if word & PEACE != 0 {
            3 * mine / 2
        } else {
            2 * mine
        };
        self.w.towards(self.civ, third) & FOUGHT != 0 && self.w.might(third).0 >= bound
    }

    /// `0x44b785..0x44be91`.
    fn wants_alliance(&mut self) -> Option<Reasons> {
        let (person, civ) = (self.person, self.civ);
        let (theirs, own) = (self.rank(person), self.rank(civ));
        let easy = self.w.difficulty <= 1;
        let allies = (1..8)
            .filter(|&k| self.w.towards(person, k) & ALLIANCE != 0)
            .count() as i32;
        let mut need = i32::from(self.s.third == -1) - i32::from(easy);
        if own < 5 && theirs < 5 {
            need -= 1 + i32::from(!easy && allies == 0);
        }
        let weaker = self.w.might(civ).0 < self.w.might(person).0;
        if theirs < own {
            need += i32::from(own > 5) + i32::from(own > 6) - i32::from(theirs < 6 && weaker);
        }
        if self.s.leads {
            need += 1;
        } else {
            need -= i32::from(theirs - own > 2);
        }
        need -= i32::from(self.s.fear != 0);

        let mut why = Reasons::default();
        let mut wants = need < self.s.doubts;
        wants &= degree(self.s.mood) <= 3;
        wants |= self.w.difficulty == 0;
        wants &= theirs != 7 || allies == 0;
        wants &= self.grudge() <= if self.w.difficulty == 0 { 4 } else { 2 };
        wants |= theirs <= 3 && 20 * theirs < self.turn();
        if self.common_enemy() {
            (wants, why.enemy) = (true, true);
        }
        if !why.enemy
            && theirs < 7
            && own < 7
            && self.turn() >= 100
            && 7 - theirs > allies
            && degree(self.s.mood) <= 4
        {
            let mut least = 8;
            let mut found = -1;
            for k in (1..8u8).filter(|&k| k != civ && k != person) {
                let known = self.w.towards(person, k) & CONTACT != 0;
                let rank = self.rank(k);
                if rank < own
                    || theirs > rank
                    || !known && self.w.towards(civ, k) & CONTACT == 0
                    || self.w.towards(person, k) & WAR != 0
                    || self.w.towards(civ, k) & ALLIANCE != 0
                {
                    continue;
                }
                if rank - i32::from(known) < least {
                    (found, least) = (i32::from(k), rank - i32::from(known));
                }
            }
            if self.s.third > 0 && self.rank(self.s.third as u8) != 7 {
                found = self.s.third;
            }
            if found > 0 {
                self.s.third = found;
                (wants, why.found) = (true, true);
            }
        }
        wants &= self.word() & WRONGED == 0 && self.grudge() <= 4;
        if self.s.third >= 0 && self.w.towards(person, self.s.third as u8) & ALLIANCE != 0 {
            (wants, why.friend) = (true, true);
        }
        wants &= self.s.mood <= 75;
        wants &= *self.patience() <= 4 || self.w.difficulty == 0;
        wants.then_some(why)
    }

    /// `0x44bed9..0x44c020`, `0x44ca2b..0x44cb72`: such a person's word is worth nothing.
    fn mistrusts(&mut self, promises: i32, cities: i32, key: &'static str) -> bool {
        let wronged = self.word() & WRONGED != 0;
        let broken = self.grudge() > promises;
        if !wronged && !broken && self.s.lost <= cities {
            return false;
        }
        self.say(if !wronged && broken {
            "NOBETRAYWEAK"
        } else {
            key
        });
        *self.patience() += 1;
        true
    }

    /// An advance or gold first (`0x44c18f..0x44c581`, `0x44cc45..0x44d028`). `free`: it asks for none; the two flags: a
    /// reason of its own to go without the one and the other. Whether it signs.
    fn bargain(
        &mut self,
        free: bool,
        (no_advance, no_gold): (bool, bool),
        promises: i32,
        why: &mut Reasons,
        paid: &mut bool,
    ) -> Talk<bool> {
        let (person, civ) = (self.person, self.civ);
        if free {
            return Ok(true);
        }
        if !no_advance && self.wanted > 0 {
            let key = ["PERHAPSSECRET0", "PERHAPSSECRET1"][(self.table.draw)(0, 1) as usize];
            if self.ask_about(key, 0, About::advance(self.wanted))? {
                *paid = true;
                self.teach(civ, self.wanted);
                let worth = self.w.worth(self.rules, civ, self.wanted as usize);
                self.like_less(-2 * worth);
                (self.wanted, self.other) = (self.other, -1);
            } else if !why.refused() {
                return Ok(false);
            }
        }
        if no_gold || *paid {
            return Ok(true);
        }
        let (mine, theirs) = (self.w.might(civ).0, self.w.might(person).0);
        let share = (self.purse(person) / 50).wrapping_mul(mine) / (mine + theirs + 1);
        let mut gold = 50 * (share + promises);
        if mine < theirs {
            gold *= 2;
        }
        while self.purse(person) < gold {
            gold -= 50;
        }
        if gold > 0 {
            let key = ["PERHAPSTHROWIN0", "PERHAPSTHROWIN1"][(self.table.draw)(0, 1) as usize];
            if !self.ask(key, gold)? {
                return Ok(why.refused());
            }
            *paid = true;
            self.pay(person, civ, gold);
            self.like_less(-favour(gold));
        }
        Ok(true)
    }

    /// `0x44c5ac`, `0x44d053`: the person is to break with the third civ. `None`: nothing comes of it, and whether the talk
    /// is over with it.
    fn solidarity(&mut self, needed: bool, paid: bool) -> Talk<Option<Option<u8>>> {
        let Ok(third @ 1..) = u8::try_from(self.s.third) else {
            return Ok(Some(None));
        };
        if self.ask_about("PERHAPSSOLIDARITY", 0, About::civ(third))? {
            self.break_with(third);
            self.s.third = -1;
            return Ok(Some(Some(third)));
        }
        if !needed && self.rank(self.person) != 7 {
            return Ok(Some(None));
        }
        *self.patience() += 1;
        self.say(if paid {
            "PERHAPSTHANKSANYWAY"
        } else {
            "PERHAPSBYE"
        });
        Ok(None)
    }

    fn ask_alliance(&mut self) -> Talk<bool> {
        let Some(mut why) = self.wants_alliance() else {
            if self.mistrusts(2, 0, "ALLIANCENOBETRAY") {
                return Ok(false);
            }
            let (theirs, own) = (self.rank(self.person), self.rank(self.civ));
            let cities = self.w.city_counts[usize::from(self.person)];
            let winning = cities >= 4 && (theirs == 7 || theirs - own > 2 && theirs > 4);
            let patience = *self.patience();
            self.say(if winning {
                "ALLIANCENOWINNING"
            } else if degree(self.s.mood) > 3 {
                "ALLIANCENODISLIKE"
            } else if theirs < own {
                "ALLIANCENOSMALL"
            } else if patience > 2 {
                "ALLIANCENOPATIENCE"
            } else {
                "ALLIANCENOTHANKS"
            });
            return Ok(false);
        };
        let breaks = self.s.breaks;
        let free = |talk: &mut Self| {
            *talk.patience() <= 1 && talk.s.mood <= 25 && talk.betrayals() == 0 && !talk.s.breaks
        };
        let mut paid = false;
        let promises = 2 * self.betrayals();
        let asks = !free(self);
        let ways = ((why.enemy || why.friend) && !breaks, why.enemy && !breaks);
        if !self.bargain(!asks, ways, promises, &mut why, &mut paid)? {
            self.say("ALLIANCENOPATIENCE");
            return Ok(false);
        }
        let needed = why.enemy || why.friend || why.found || self.grudge() > 2 || self.s.breaks;
        match self.solidarity(needed, paid)? {
            None => return Ok(!paid),
            Some(Some(third)) => {
                if why.found {
                    self.w.treaty_set(self.civ, third, WAR | CONTACT);
                    self.w.treaty_set(self.person, third, CONTACT);
                }
                self.w.diplomacy[usize::from(self.civ)][usize::from(third)] |= FOR_A_FRIEND;
            }
            Some(None) => {}
        }
        self.sign_alliance();
        Ok(false)
    }

    fn ask_peace(&mut self) -> Talk<bool> {
        let (person, civ) = (self.person, self.civ);
        let mut why = Reasons::default();
        let mut wants = self.grudge() <= if self.w.difficulty == 0 { 6 } else { 4 };
        wants &= self.s.mood <= 50 && !self.s.leads;
        if self.common_enemy() {
            (wants, why.enemy) = (true, true);
        }
        why.friend = self.s.third > 0 && self.w.towards(person, self.s.third as u8) & ALLIANCE != 0;
        wants |= why.friend;
        let aggression = self.w.leader_temper(self.rules, civ.into()).0;
        if self.word() & WRONGED != 0 && self.grudge() > 2 - aggression
            || self.grudge() > 6
            || self.s.mood > 75
        {
            (wants, why) = (false, Reasons::default());
        }
        why.wonder = self.w.protected(self.rules, person);
        if !wants && !why.wonder {
            if self.mistrusts(4, 1, "PEACENOBETRAY") {
                return Ok(false);
            }
            let (theirs, own) = (self.rank(person), self.rank(civ));
            self.say(if self.s.leads || own + 2 < theirs {
                "PEACENOWINNING"
            } else if self.s.mood > 50 || theirs < own && self.s.mood > 25 {
                "PEACENODISLIKE"
            } else {
                "PEACENOPATIENCE"
            });
            return Ok(false);
        }
        let free = *self.patience() <= 1 && self.s.mood <= 50 && self.grudge() <= 1;
        let mut paid = false;
        let promises = self.betrayals();
        let ways = (why.enemy || why.friend, why.friend);
        if !self.bargain(free, ways, promises, &mut why, &mut paid)? {
            self.say("PEACENOPATIENCE");
            return Ok(false);
        }
        let needed = why.enemy || why.friend || self.grudge() > 3;
        if self.solidarity(needed, paid)?.is_none() {
            return Ok(!paid);
        }
        self.sign(PEACE, "TREATY");
        Ok(false)
    }

    /// The civ goes to war over it (`0x44d238`, `0x44dd77`).
    fn provoked(&mut self) -> bool {
        let key = ["PROVOKE0", "PROVOKE1", "PROVOKE2"][(self.table.draw)(0, 2) as usize];
        self.s.breaks = false;
        self.set(WAR);
        self.stamp(self.turn());
        self.say(key);
        true
    }

    /// `0x44d18f`: a present, a tribute, or that the civ's troops withdraw.
    fn demand(&mut self, line: u8) -> Talk<bool> {
        let (person, civ) = (self.person, self.civ);
        let calm = *self.patience() < 2;
        if line < WITHDRAW {
            *self.patience() = self.endurance() as i8;
        } else {
            *self.patience() += 1;
        }
        if self.s.breaks || self.word() & (ENDING | 0x40) != 0 {
            return Ok(self.provoked());
        }
        let (theirs, own) = (self.rank(person), self.rank(civ));
        if line == PRESENT && theirs < own {
            self.s.fear = own - theirs;
        }
        let mut gold = 50 * within(self.s.fear, 0, self.purse(civ) / 50);
        let passed = self.turn() - self.since;
        if passed < 8 {
            (gold, self.offered) = (0, -1);
        }
        if passed < 16 {
            gold /= 2;
        }
        let word = self.word();
        if word & PEACE == 0 {
            gold /= 2;
        }
        if self.w.protected(self.rules, civ) {
            gold = 0;
        }
        let (known, more) = (self.acquired_by(person), self.acquired_by(civ));
        let weaker = self.w.might(civ).0 < self.w.might(person).0 || theirs < own;
        let ally = word & ALLIANCE != 0;
        if ally && self.offered >= 0 && known + i32::from(self.w.difficulty) < more && weaker {
            (gold, self.s.fear) = (0, 1);
        }
        let shielded = self.w.protected(self.rules, person) && self.grudge() <= 6;
        let withdrawn = self.withdraws(shielded) && self.send_troops_home();
        self.like_less(match line {
            WITHDRAW => 2,
            PRESENT if more > known && theirs < own || theirs < 4 && line == PRESENT => 0,
            PRESENT if theirs < own => 5,
            _ => 10,
        });
        if withdrawn {
            self.say("APOLOGIZE");
            if line == WITHDRAW {
                return Ok(false);
            }
        }
        if line != WITHDRAW && (gold != 0 || self.offered >= 0 && self.s.fear != 0) {
            if self.offered >= 0 && (gold == 0 || more > known) {
                self.say_about("GIVEMORECIV", About::advance(self.offered));
                self.teach(person, self.offered);
                self.offered = -1;
            } else {
                self.say_gold(
                    if line == PRESENT {
                        "GIVEMOREALLY"
                    } else {
                        "GIVEMORE"
                    },
                    gold,
                );
                self.pay(civ, person, gold);
            }
            if self.word() & PEACE == 0 {
                if !self.ceased {
                    self.set(GAVE_ADVANCE);
                }
                self.set(CEASE_FIRE);
            }
            return Ok(false);
        }
        if ally {
            if self.ally_gives(calm)? {
                return Ok(false);
            }
            let (known, more) = (self.acquired_by(person), self.acquired_by(civ));
            if more > known && theirs < own || theirs < 4 {
                self.say("SYMPATHY");
            } else if self.s.meant_war || self.s.mood > 50 || self.s.leads {
                self.say("TAUNTALLY");
                self.dissolve();
                return Ok(true);
            } else if !withdrawn {
                self.say("FEEBLEALLY");
            }
            return Ok(false);
        }
        if withdrawn {
            return Ok(false);
        }
        if self.s.meant_war || self.s.mood > 75 {
            let quiet =
                self.s.fear != 0 || shielded || self.word() & SIGNED != 0 || self.s.mood <= 25;
            if !quiet || self.rand() % 3 == 0 && line != WITHDRAW {
                return Ok(self.provoked());
            }
        }
        self.say(if line == WITHDRAW {
            "NOVIOLATORS"
        } else {
            "FEEBLE"
        });
        Ok(false)
    }

    fn say_gold(&mut self, key: &'static str, gold: i32) {
        self.say(key);
        if let Some(said) = self.table.said.last_mut() {
            said.gold = gold;
        }
    }

    /// `0x44d579..0x44d658`: whether it calls back its soldiers at the person's cities.
    fn withdraws(&mut self, shielded: bool) -> bool {
        let word = self.word();
        if word & PEACE == 0 || word & ALLIANCE != 0 {
            return false;
        }
        if !(self.s.meant_war || self.s.mood >= 75) || self.s.fear != 0 || shielded {
            return true;
        }
        let government = i32::from(self.w.governments[usize::from(self.civ)]);
        5 + (self.rand() & 1) <= government || word & SIGNED != 0 || self.s.mood <= 25
    }

    /// `0x44d658..0x44d812`: the units of the civ on land within two squares of a city of the person's go to its own city
    /// nearest to them. Whether there were any.
    ///
    /// **Engine policy:** on all maps; the original looks at the one the player has before them (`0x6762f8`).
    fn send_troops_home(&mut self) -> bool {
        let mut any = false;
        for unit in 0..self.w.units.len() {
            let u = &self.w.units[unit];
            let at = (u.x, u.y);
            if u.id == 0
                || u.owner != self.civ
                || self.rules.unit_role(u.type_id.into()).unwrap_or(0) > 5
                || self.w.on_ocean(at)
            {
                continue;
            }
            let near = self.w.nearest_city_of(at, &[self.person]);
            if near.is_none_or(|c| self.w.squares_between(at, c) > 2) {
                continue;
            }
            let Some(home) = self.w.nearest_city_of(at, &[self.civ]) else {
                continue;
            };
            let home = (self.w.cities[home].x, self.w.cities[home].y);
            self.w.place_at_head(&[unit], home);
            self.w.set_noticed(unit, 0);
            self.w.units[unit].orders = 0xff;
            any = true;
        }
        any
    }

    /// `0x449748` as an ally's present: an advance, or one for gold. Whether anything came of it.
    fn ally_gives(&mut self, calm: bool) -> Talk<bool> {
        let (person, civ) = (self.person, self.civ);
        let Some(m) = self.market() else {
            return Ok(false);
        };
        if m.secret && self.w.difficulty >= 4 || self.offered < 0 || self.wanted >= 0 {
            return Ok(false);
        }
        let (known, more) = (self.acquired_by(person), self.acquired_by(civ));
        let civilization = self.w.leader_temper(self.rules, civ.into()).1;
        if known + 6 - civilization - within(more / 12, 0, 5) < more
            && (*self.patience() < 2 || calm)
        {
            self.say_about("EXCHANGEGIFT2", About::advance(self.offered));
            self.teach(person, self.offered);
            self.offered = -1;
            return Ok(true);
        }
        self.sell_an_advance("SELLTECH2")
    }

    /// `0x449411`: whether the person can pay for one, whatever is answered.
    fn sell_an_advance(&mut self, key: &'static str) -> Talk<bool> {
        if self.offered < 0 {
            return Ok(false);
        }
        let person = self.person;
        let price = self.price_of_an_advance();
        if self.purse(person) < price {
            return Ok(false);
        }
        if self.ask_about(key, price, About::advance(self.offered))? {
            // A native quirk: nobody gets the money.
            self.w.treasury[usize::from(person)] -= price;
            self.teach(person, self.offered);
        }
        Ok(true)
    }

    /// `0x44dfb9`: an exchange of knowledge as often as the civ will, or a war.
    fn propose(&mut self) -> Talk<()> {
        loop {
            match self.choose("FAVORMENU", vec![Leave, Line(1), Line(2)])? {
                Line(1) => {
                    let went_on = self.exchange_knowledge()?;
                    if !went_on || i32::from(*self.patience()) + 1 >= self.endurance() {
                        return Ok(());
                    }
                    *self.patience() += 1;
                }
                Line(2) => {
                    let others = (1..8u8).filter(|&k| {
                        k != self.civ
                            && k != self.person
                            && self.w.ai_state.alive_mask >> k & 1 != 0
                    });
                    let choices = std::iter::once(Leave).chain(others.map(Civ)).collect();
                    if let Civ(enemy) = self.choose("MUSTATTACK", choices)? {
                        return self.hire(enemy);
                    }
                }
                _ => {
                    *self.patience() -= 1;
                    return Ok(());
                }
            }
        }
    }

    fn will_not_trade(&mut self) -> bool {
        let mad = (self.table.draw)(0, 2) != 0;
        self.say(if mad {
            "NOEXCHANGEMAD"
        } else {
            "NOEXCHANGEMEDIUM"
        });
        false
    }

    /// `0x449748` as a proposal. Whether the two exchanged something.
    fn exchange_knowledge(&mut self) -> Talk<bool> {
        let (person, civ) = (self.person, self.civ);
        let Some(m) = self.market() else {
            return Ok(false);
        };
        let (ally, liking) = (self.allied(), degree(self.s.mood));
        let word = self.word();
        if !ally
            && (word & (WRONGED | FOUGHT) != 0
                || self.answer_word() & OFFENDED != 0
                || self.s.lost != 0
                || self.s.war && m.civs >= 6
                || liking >= 6)
        {
            return Ok(self.will_not_trade());
        }
        if m.secret && self.w.difficulty >= 4 {
            self.say("NOEXCHANGEWONDER");
            return Ok(false);
        }
        let peace = i32::from(word & PEACE != 0);
        if m.civs > m.persons && !ally && peace + 4 < liking {
            if !self.sell_an_advance("SELLTECH")? {
                self.say("NOEXCHANGEMEDIUM");
            }
            return Ok(false);
        }
        let leads = self.rank(person) == 7 && self.w.city_counts[usize::from(person)] > 4;
        let early = i32::from(self.turn() <= 200);
        let jealous = leads && !ally && peace + 2 + early < liking && !self.guarded(self.wanted);
        if !jealous && ally && self.wanted < 0 && self.offered >= 0 {
            let (known, more) = (self.acquired_by(person), self.acquired_by(civ));
            let civilization = self.w.leader_temper(self.rules, civ.into()).1;
            if known + 6 - civilization - within(more / 12, 0, 5) < more && *self.patience() < 2 {
                self.say_about("EXCHANGEGIFT", About::advance(self.offered));
                self.teach(person, self.offered);
                self.offered = -1;
                *self.patience() += 2;
                return Ok(false);
            }
        }
        if jealous || self.offered < 0 || self.wanted < 0 {
            if !self.sell_an_advance("SELLTECH")? {
                self.say("NOEXCHANGENOW");
            }
            return Ok(false);
        }
        let key = if self.s.war || liking > 4 {
            "EXCHANGE0"
        } else {
            "EXCHANGE1"
        };
        self.exchange(&m, key)
    }

    /// `0x44e0de..0x44ed20`: a war against `enemy`, for gold or for the two advances it wants most.
    fn hire(&mut self, enemy: u8) -> Talk<()> {
        let (person, civ) = (self.person, self.civ);
        let e = usize::from(enemy);
        let about = About::civ(enemy);
        let word = self.w.towards(civ, enemy);
        if word & CONTACT == 0 {
            self.say_about("NOCONTACT", about);
            return Ok(());
        }
        if word & WAR != 0 {
            self.say_about("ATWAR", about);
            return Ok(());
        }
        let friends = word & ALLIANCE != 0;
        let alone = self.w.towards(person, enemy) & WAR == 0;
        let mut price = self.price_of_a_war(enemy, word, alone);
        let mut doubts = self.grudge() - self.w.leader_temper(self.rules, civ.into()).0;
        doubts += if self.word() & WRONGED != 0 { 2 } else { 0 };
        doubts += i32::from(alone);
        doubts += i32::from(self.rank(enemy) < self.rank(person));
        doubts += i32::from(self.rank(civ) < self.rank(person));
        if self.allied() {
            doubts /= 2;
        }
        if doubts > 6
            && (friends
                || self.word() & WRONGED != 0
                || alone
                || self.rank(enemy) < self.rank(person))
        {
            self.say("HELLNOWEWONTGO");
            return Ok(());
        }
        let rich = self.purse(civ) >= 1000 && self.purse(person) < self.purse(civ);
        let agreed = if friends {
            self.ask_about("ETERNALALLIES", price, about)?
        } else if rich && self.wanted >= 0 && self.other >= 0 {
            price = -1;
            // The second advance it asks for stands where another box has what is offered.
            let about = About {
                civ: Some(enemy),
                advance: u8::try_from(self.wanted).ok(),
                offered: u8::try_from(self.other).ok(),
                ..About::default()
            };
            self.ask_about("CYBERCOP", 0, about)?
        } else {
            self.ask_about("MERCENARY", price, about)?
        };
        if !agreed {
            return Ok(());
        }
        if price < 0 {
            self.teach(civ, self.wanted);
            self.teach(civ, self.other);
            (self.wanted, self.other) = (-1, -1);
        } else if self.purse(person) < price {
            self.say("UNFORTUNATE");
            return Ok(());
        } else {
            self.pay(person, civ, price);
        }
        self.w.treaty_set(civ, enemy, WAR | 0x401);
        self.w.diplomacy[usize::from(civ)][e] |= FOR_A_FRIEND;
        self.w.diplomacy[usize::from(civ)][usize::from(person)] |= COALITION;
        self.say_about("MERCDECLARE", about);
        // The enemy hears who paid for it.
        let word = self.w.towards(person, enemy);
        if word & (ALLIANCE | PEACE) != 0 && self.rand() & 1 == 0 {
            self.w.attitude_change(e, usize::from(person), 25);
            if word & ALLIANCE != 0 {
                self.say_about("MERCBETRAYALLY", about);
                self.w.alliance_cascade(self.rules, person, enemy);
                self.say_about("CANCELALLIANCE0", about);
            } else {
                self.say_about("MERCBETRAY", about);
                self.w.treaty_set(person, enemy, WAR);
                self.w.diplomacy[e][usize::from(person)] |= WRONGED;
            }
        }
        Ok(())
    }

    /// `0x44e26c..0x44e62d`. `word`: the civ's towards the enemy; `alone`: the person has no war with it.
    fn price_of_a_war(&self, enemy: u8, word: u32, alone: bool) -> i32 {
        let (person, civ) = (self.person, self.civ);
        let betrayals = i32::from(self.w.ai_state.reputation[usize::from(enemy)]);
        let worth = self.grudge() + self.purse(civ) / 100 - betrayals;
        let mut price = 50 * within(worth * (self.w.might(enemy).0 / 2) / 50, 2, 500);
        if word & (CEASE_FIRE | PEACE) == 0 {
            price -= price / 3;
        }
        if self.purse(person) > self.purse(civ) {
            price += price / 3;
        }
        if word & ALLIANCE != 0 {
            price = within(3 * price.min(7000), 500, 25_000);
        }
        if self.rank(enemy) == 7 && self.w.city_counts[usize::from(enemy)] > 4 {
            price /= 2;
        }
        if alone {
            price += price / 3;
        }
        if self.allied() {
            if (1..8).all(|k| self.w.towards(civ, k) & WAR == 0) {
                price -= price / 4;
            }
            if self.w.towards(enemy, person) & OFFENDED != 0 {
                price -= price / 4;
            }
            if self.rank(civ) > self.rank(person) {
                price -= price / 3;
            }
        }
        if self.w.towards(enemy, person) & BRIBED != 0 {
            if self.w.towards(person, enemy) & BRIBED == 0 {
                price /= 2;
            }
            if self.rank(enemy) > self.rank(person) {
                price /= 2;
            }
        }
        50 * within(price / 100, 1, 500)
    }

    /// `0x449430..0x449655`.
    fn price_of_an_advance(&self) -> i32 {
        let (person, civ) = (self.person, self.civ);
        let row = self.offered as usize;
        let mut price = 20 * self.w.worth(self.rules, civ, row);
        if self.s.mood > 50 {
            price = self.s.mood * price / 50;
        }
        let leads = self.rank(person) == 7 && self.w.city_counts[usize::from(person)] > 4;
        if leads && self.turn() > 200 && self.w.difficulty != 0 {
            price *= 2;
        }
        let knows = |techs: &&tot_kit::KnownAdvances| techs[row / 8] >> (row % 8) & 1 != 0;
        let knowers = self.w.techs.iter().filter(knows).count() as i32;
        price = 10 * (price / (knowers - 1).max(1));
        for much in [1500, 3000] {
            if self.purse(person) > much {
                price = 3 * price / 2;
            }
        }
        if self.allied() {
            let (known, more) = (self.acquired_by(person), self.acquired_by(civ));
            price -= if more > known {
                price - price / 2
            } else {
                price / 4
            };
            if known + 4 < more {
                price /= 2;
            }
        }
        if price < 0 {
            price = 30_000;
        }
        price.max(100)
    }

    /// `0x44de6b`.
    fn cancel_alliance(&mut self) -> bool {
        self.clear(ALLIANCE);
        self.like_less(50);
        self.weigh(false);
        self.say("CANCELALLY");
        let betrayals = &mut self.w.ai_state.reputation[usize::from(self.person)];
        *betrayals = betrayals.wrapping_add(1);
        self.dissolve();
        false
    }

    /// `0x454cc7(person, civ)`.
    fn dissolve(&mut self) {
        self.w.alliance_cascade(self.rules, self.person, self.civ);
        self.say_about("CANCELALLIANCE0", About::civ(self.civ));
    }

    /// `0x44f361`.
    fn give(&mut self, gifts: &mut i8) -> Talk<()> {
        let kinds = vec![Leave, Line(1), Line(2), Line(3)];
        match self.choose("GIFTMENU", kinds)? {
            Line(1) => self.give_knowledge(gifts),
            Line(2) => self.give_gold(gifts),
            Line(3) => self.give_unit(),
            _ => {
                *self.patience() -= 1;
                Ok(())
            }
        }
    }

    fn thanks(&mut self, gifts: &mut i8) {
        self.say("ACCEPT");
        *self.patience() -= *gifts + 2;
        *gifts += 1;
    }

    fn give_knowledge(&mut self, gifts: &mut i8) -> Talk<()> {
        self.market();
        let Ok(wanted) = u8::try_from(self.wanted) else {
            self.say("KNOWNO");
            return Ok(());
        };
        let mut choices = vec![Leave, Advance(wanted)];
        let other = u8::try_from(self.other).ok();
        choices.extend(other.map(Advance));
        let key = if other.is_some() {
            "TECHGIFT2"
        } else {
            "TECHGIFT"
        };
        // A native quirk: the lesser advance is thanked for by the worth of the better one.
        let worth = self.w.worth(self.rules, self.civ, wanted.into());
        let Advance(given) = self.choose(key, choices)? else {
            self.say("WASTING");
            return Ok(());
        };
        self.teach(self.civ, given.into());
        self.like_less(-worth * if given == wanted { 4 } else { 2 });
        self.thanks(gifts);
        Ok(())
    }

    fn give_gold(&mut self, gifts: &mut i8) -> Talk<()> {
        let fifties = self.purse(self.person) / 50;
        let mut sums: Vec<i32> = (1..=4)
            .map(|quarter| 50 * (quarter * fifties / 4))
            .collect();
        sums.dedup();
        sums.retain(|&sum| sum > 0);
        let choices = std::iter::once(Leave).chain(sums.into_iter().map(Gold));
        let Gold(sum) = self.choose("MONEYGIFT", choices.collect())? else {
            self.say("WASTING");
            return Ok(());
        };
        self.pay(self.person, self.civ, sum);
        self.like_less(-(3 * favour(sum) / 2));
        self.thanks(gifts);
        Ok(())
    }

    fn give_unit(&mut self) -> Talk<()> {
        let (person, civ) = (self.person, self.civ);
        let own =
            |c: &crate::City| c.city_id != 0 && c.map_id == 0 && c.owner & 15 == person.into();
        let cities = self.w.cities.iter().enumerate().filter(|(_, c)| own(c));
        let cities = cities.map(|(slot, c)| {
            City(Entity {
                slot,
                id: c.city_id,
            })
        });
        let choices: Vec<_> = std::iter::once(Leave).chain(cities).collect();
        if choices.len() == 1 {
            self.say("MILITARYNONE");
            *self.patience() -= 1;
            return Ok(());
        }
        let City(Entity { slot: city, .. }) = self.choose("MILITARYSOURCE", choices)? else {
            *self.patience() -= 1;
            return Ok(());
        };
        let at = (self.w.cities[city].x, self.w.cities[city].y);
        let mut stack = self.w.tile_stack(at.0, at.1);
        stack.retain(|&unit| self.w.units[unit].owner == person);
        if stack.is_empty() {
            self.say("MILITARYNONE");
            *self.patience() -= 1;
            return Ok(());
        }
        let home = self.w.nearest_city_of(at, &[civ]);
        let safe = degree(self.s.mood) <= 4
            && self.acquired_by(civ) <= self.acquired_by(person)
            && self.rank(civ) <= self.rank(person)
            && self.w.might(civ).0 <= self.w.might(person).0;
        let Some(home) = home.filter(|_| safe) else {
            self.say("MILITARYNO");
            return Ok(());
        };
        let units = stack.into_iter().take(MOST_IN_LIST);
        let units = units.map(|slot| {
            let id = self.w.units[slot].id;
            Unit(Entity { slot, id })
        });
        let choices = std::iter::once(Leave).chain(units).collect();
        let Unit(Entity { slot: unit, .. }) = self.choose("MILITARYUNIT", choices)? else {
            *self.patience() -= 1;
            return Ok(());
        };
        let kind = usize::from(self.w.units[unit].type_id);
        let tree = crate::research::TechTree::of(self.rules);
        let row = |raw: Option<&str>| match raw {
            Some("nil") => -1,
            Some(name) => tree.by_abbrev(name).map_or(-2, |t| t as i32),
            None => -2,
        };
        let obsolete = row(self.rules.unit_until_raw(kind));
        if obsolete >= 0 && self.w.knows_advance_native(civ, obsolete as usize) {
            self.say("MILITARYNO");
            return Ok(());
        }
        self.w.give_unit_to(unit, civ, home);
        let needed = row(self.rules.unit_prereq_raw(kind));
        let known = |w: &WorldState, row: i32| match row {
            -1 => true,
            0.. => w.knows_advance_native(civ, row as usize),
            _ => false,
        };
        let cost = 3 * self.rules.unit_cost(kind).unwrap_or(0) as i32;
        let known_before = known(self.w, needed);
        self.like_less(-if known_before { cost / 2 } else { cost });
        self.say("ACCEPT");
        if !known_before && needed >= 0 {
            let tree: Vec<_> = tree.techs.iter().map(|t| t.prereqs).collect();
            let step = (0..self.w.advances(self.rules)).find(|&row| {
                !self.w.knows_advance_native(civ, row)
                    && (row == needed as usize
                        || crate::effects::depends_on(&tree, needed as usize, row))
            });
            // A native quirk: the first advance of all is no step.
            if let Some(step) = step.filter(|&row| row > 0) {
                if self.rand() & 1 == 0 {
                    self.say("BREAKTHROUGH");
                    self.teach(civ, step as i32);
                }
            }
        }
        Ok(())
    }
}

impl WorldState {
    fn on_ocean(&self, (x, y): (u16, u16)) -> bool {
        self.map
            .stored_index(x, y)
            .is_some_and(|i| self.map.terrain[i] == crate::movement::OCEAN_TERRAIN)
    }

    fn squares_between(&self, (x, y): (u16, u16), city: usize) -> i32 {
        let c = &self.cities[city];
        diamond_distance(
            2 * self.map.stored_w as i32,
            !self.wraps(),
            i32::from(x),
            i32::from(y),
            i32::from(c.x),
            i32::from(c.y),
        )
    }

    /// `0x44fca7..0x44fda4`: the unit goes to `civ`, into its city, and has no home. A ship's cargo stays where it is.
    ///
    /// **Engine policy:** the cargo no longer names the ship as its own, and what the person had told the unit to go to is
    /// forgotten; the original leaves both words of the records as they are.
    pub(super) fn give_unit_to(&mut self, unit: usize, civ: u8, city: usize) {
        let kind = usize::from(self.units[unit].type_id);
        let was = usize::from(self.units[unit].owner);
        if let Some(ai) = &mut self.native_ai {
            if let Some(count) = ai.tables[was].types.get_mut(kind) {
                *count = count.wrapping_sub(1);
            }
            if let Some(count) = ai.tables[usize::from(civ)].types.get_mut(kind) {
                *count = count.wrapping_add(1);
            }
        }
        self.units[unit].owner = civ;
        self.set_noticed(unit, 0);
        let at = (self.cities[city].x, self.cities[city].y);
        self.place_at_head(&[unit], at);
        let given = &mut self.units[unit];
        given.home = crate::NO_HOME;
        (given.carrier, given.goto) = (None, None);
        if given.orders == crate::goto::GOTO {
            given.orders = 0xff;
        }
        let ship = u16::try_from(unit).ok();
        for other in &mut self.units {
            if other.id != 0 && other.carrier.is_some() && other.carrier == ship {
                other.carrier = None;
            }
        }
    }
}
