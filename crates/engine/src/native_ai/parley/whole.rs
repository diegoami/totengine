//! The rest of a computer civ's talks with a person, an ally's above all. Games that ask for [`TALKS`] have them; in
//! older ones allies do not talk and nothing here is said.
//!
//! Native by the replays of `tools/whole_talks_check.py`, box by box:
//!
//! * **Advances** (`0x449748`). A civ that knows no more than the person and likes it well enough offers an exchange,
//!   again and again while both have something. (An ally's gift is in the routine too, but for a talk the person
//!   opens: whoever has something to give and nothing to ask knows more, and leaves before.)
//! * **A third civ** (`0x450b2c`): the person is to break with the civ's enemy; for that it forgets a tribute or a war.
//! * **An ally's demands** (`0x450de4..0x4518e3`): an ally that is displeased, or was betrayed too often, wants gold or
//!   an advance for going on with the alliance. **Its end** (`0x4518fd`) follows when it means war or likes the person
//!   no more (50 of 100) and got nothing; each side's units go home from the other's cities.
//! * **The offer of an alliance** (`0x451f74`) comes from a civ at peace that is afraid, or when others lead after
//!   turn 200; it may ask for a war against its enemy first.
//! * For a cease-fire a frightened civ adds an advance, and one with its last city all it has (`0x4528f6`).
//! * **A call for help** (`0x44b355`): the person's ally went to war or was attacked. Refused it offers gold; refused
//!   again it ends the alliance, or remembers it.
//! * **A demand for help** (`0x52b2a4`): once in 32 turns a civ asks for an alliance against one it has fought, with gold
//!   and an advance if it is the weaker, or invites to a crusade.
//!
//! **Engine policy.** A box of the original with more than two answers is asked in several questions: `EXCHANGE`, then
//! `EXCHANGEOTHER` for the other advance; the list of what the person may take as one `LEARN` for each, the last one
//! not asked. Calls and demands wait for the end of the order in which they came up, as the other talks do. The
//! person's own menu and troops near the civ's cities are still left out.

use super::*;
use crate::ai_research::{value, ValueContext, ValueRules};

/// A correction, but not one that holds for every game of the policy ([`WorldState::corrected`]): only games that
/// asked for it have it, so that an older one goes on as it was. Persons are talked to by allies too, and about
/// everything.
pub(crate) const TALKS: u64 = 128;

/// The advance of these unit types is not given to a person who leads (`0x5f482b`, `0x5f48cb`, `0x5f4a5b`,
/// `0x5f4a83`, `0x5f4afb`, `0x5f4b23`), nor this one.
const GUARDED: [usize; 6] = [7, 11, 21, 22, 25, 26];
const GUARDED_ADVANCE: i32 = 34;
/// Civ word `0x5f68a0`: it exchanged advances with a person, and is a person's ally.
const EXCHANGED: u16 = 0x80;
const ALLIED: u16 = 0x100;
/// What a war for a friend puts on the word (`0x80800`).
const FOR_A_FRIEND: u32 = 0x8_0800;

/// Why a computer civ turns to a person.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Cause {
    /// Units of the two stand side by side (`0x450421`).
    Meeting,
    /// The person sent an emissary: the same talk, begun by the person ([`super::audience`]).
    Audience,
    /// It wants help against somebody (`0x52b2a4`).
    Demand,
    /// The person's troops stand near its cities (`0x529fbd`); a treaty of the two is of the last turn.
    Address { signed: bool },
    /// The person's ally is at war with this civ (`0x44b355`).
    Plea(u8),
}

fn advance(row: i32) -> Option<u8> {
    u8::try_from(row).ok()
}

impl WorldState {
    /// Whether the talks of this game are whole.
    pub(crate) fn talks_whole(&self) -> bool {
        self.corrections & TALKS != 0 && self.native_ai.as_ref().is_some_and(|ai| !ai.lent)
    }

    fn exists(&self, rules: &Rules, row: usize) -> bool {
        ValueRules::from_rules(rules).is_ok_and(|v| v.advances[row].prerequisites != [-2; 2])
    }

    /// `0x49c95d(civ, advance)`.
    pub(super) fn worth(&self, rules: &Rules, civ: u8, row: usize) -> i32 {
        self.worths(rules, civ)
            .and_then(|(v, context)| value(&v, &context, row))
            .unwrap_or(0)
    }

    fn worths(&self, rules: &Rules, civ: u8) -> Option<(ValueRules, ValueContext)> {
        let values = ValueRules::from_rules(rules).ok()?;
        let mut context = ValueContext::from_world(self, rules, civ).ok()?;
        if let Some(ai) = &self.native_ai {
            context.sea_units = ai.tables[usize::from(civ)].ships as i16;
        }
        Some((values, context))
    }

    /// The landmasses where `civ` has cities (not its only one) and fewer soldiers than `foe` strength.
    fn hard_pressed(&self, civ: u8, foe: u8) -> impl Iterator<Item = (i32, i32)> + '_ {
        let (c, f) = (usize::from(civ), usize::from(foe));
        let outpost = u8::from(self.city_counts[c] > 1);
        let tables = self.native_ai.as_ref().map(|ai| &ai.tables);
        (1..255).filter_map(move |land| {
            let tables = tables?;
            let army = i32::from(tables[c].military[land]);
            let threat = i32::from(tables[f].strength[land]);
            let settled = self.ai_state.city_landmasses[c][land] > outpost;
            (settled && army < threat).then_some((army, threat))
        })
    }

    /// `0x52b2bf..0x52b8e7`: the civ against which `civ` turns to the person this turn, and whether it needs help
    /// (else it is a crusade). Fights with others it forgets.
    fn enemy_to_name(&mut self, civ: u8, person: u8) -> Option<(u8, bool)> {
        let (c, p) = (usize::from(civ), usize::from(person));
        if self.turn & 31 != 4 * i16::from(civ) || self.grudge(civ, person) >= 6 {
            return None;
        }
        let strength = |w: &Self, k| w.might(k).0;
        for k in (1..8).filter(|&k| k != civ && k != person) {
            if self.ai_state.alive_mask >> k & 1 == 0 {
                continue;
            }
            if self.towards(civ, k) & FOUGHT != 0
                && self.towards(civ, person) & (WAR | ALLIANCE) == 0
                && !self.ai_hostile(p, usize::from(k))
                && self.towards(person, civ) & CONTACT != 0
                && self.towards(person, k) & CONTACT != 0
            {
                let (mine, theirs) = (strength(self, civ), strength(self, k));
                if 2 * mine <= theirs {
                    return Some((k, true));
                }
                let ranks = self.ai_state.power_ranks;
                if theirs > mine && (ranks[p] < 6 || ranks[c] < 6) {
                    return Some((k, false));
                }
            }
            self.diplomacy[c][usize::from(k)] &= !FOUGHT;
        }
        None
    }

    /// The civ's turn to make demands (`0x529f56`).
    pub(in super::super) fn await_demand(&mut self, civ: u8, person: u8) {
        if self.talks_whole() && self.enemy_to_name(civ, person).is_some() {
            self.await_talk(person, civ, Cause::Demand);
        }
    }

    /// The person's ally is at war with `enemy`.
    pub(in super::super) fn await_plea(&mut self, ally: u8, enemy: u8) {
        if self.talks_whole() {
            self.await_talk(self.viewer(), ally, Cause::Plea(enemy));
        }
    }

    /// `0x542233..0x542324`, `0x544df2`: an attack between two computer civs that had a peace; the ally of the person
    /// that was attacked calls for help.
    pub(in super::super) fn ally_attacked(&mut self, attacker: u8, attacked: u8) {
        let peace = (self.towards(attacker, attacked) | self.towards(attacked, attacker)) & PEACE;
        let person = self.viewer();
        if peace != 0
            && person != 0
            && !self.is_human(attacker)
            && !self.is_human(attacked)
            && self.towards(person, attacked) & ALLIANCE != 0
        {
            self.await_plea(attacked, attacker);
        }
    }

    /// `0x52b2a4(civ, person)`.
    pub(crate) fn hold_demand(
        &mut self,
        rules: &Rules,
        person: u8,
        civ: u8,
        table: &mut Table,
    ) -> Result<(), Question> {
        let Some((enemy, help)) = self.enemy_to_name(civ, person) else {
            return Ok(());
        };
        let mut talk = Parley::between(self, rules, person, civ, table);
        if help {
            talk.ask_for_help(enemy)
        } else {
            talk.call_a_crusade(enemy)
        }
    }

    /// `0x44b355(ally, enemy)`.
    pub(crate) fn hold_plea(
        &mut self,
        rules: &Rules,
        person: u8,
        ally: u8,
        enemy: u8,
        table: &mut Table,
    ) -> Result<(), Question> {
        if self.towards(ally, person) & ALLIANCE == 0
            || self.towards(person, enemy) & (WAR | ALLIANCE) != 0
        {
            return Ok(());
        }
        Parley::between(self, rules, person, ally, table).plead(enemy)
    }
}

/// What the two could teach each other (`0x4497bd..0x449b94`).
pub(super) struct Market {
    /// Advances each of them knows.
    pub(super) persons: i32,
    pub(super) civs: i32,
    /// What the best two of the person's are worth to the civ.
    pub(super) best: i32,
    pub(super) second: i32,
    /// The civ works on a wonder the person would be first with.
    pub(super) secret: bool,
}

impl Parley<'_, '_, '_> {
    pub(super) fn allied(&self) -> bool {
        self.word() & ALLIANCE != 0
    }

    /// `0x447160`: the attitude, and the mood of this talk with it.
    pub(super) fn like_less(&mut self, change: i32) {
        self.w
            .attitude_change(usize::from(self.civ), usize::from(self.person), change);
        self.s.mood += change;
    }

    pub(super) fn say_about(&mut self, key: &'static str, about: About) {
        self.table.said.push(Said {
            key,
            gold: 0,
            about,
            yes: None,
        });
    }

    pub(super) fn teach(&mut self, to: u8, row: i32) {
        let advance = row.max(0) as usize;
        if self.w.knows_advance_native(to, advance) && self.w.turn != 0 {
            // A native quirk: what the Great Library has just brought is granted again, and counted.
            let acquired = &mut self.w.research[usize::from(to)].acquired;
            *acquired = acquired.wrapping_add(1);
        }
        self.w.grant_advance_with_rules(self.rules, to, advance);
        if to == self.person {
            self.say_about("LEARNED", About::advance(row));
        }
    }

    /// The person breaks with `third` for the civ's sake (`0x44af04`); third parties that join are told.
    pub(super) fn break_with(&mut self, third: u8) {
        let word = self.w.towards(self.person, third);
        let ended = word & ALLIANCE != 0;
        // The civ's thanks count in this talk as well, whatever its attitude was.
        self.s.mood -= if ended {
            25
        } else if word & (CEASE_FIRE | PEACE) != 0 {
            15
        } else {
            5
        };
        let steps =
            self.w
                .treaty_break_with_cascade(self.rules, self.person, third, self.civ.into());
        if ended {
            self.say_about("CANCELALLIANCE0", About::civ(third));
        }
        let joined = |ally: &u8| {
            let step = format!("stamp:{}:{ally}:", self.person);
            *ally != third && steps.iter().any(|s| s.starts_with(&step))
        };
        for ally in (1..8).filter(joined).collect::<Vec<_>>() {
            self.say_about("ACTIVATEALLY", About::civ(ally));
        }
    }

    fn end_alliance(&mut self) {
        self.w.alliance_cascade(self.rules, self.civ, self.person);
        self.say_about("CANCELALLIANCE0", About::civ(self.civ));
    }

    pub(super) fn market(&mut self) -> Option<Market> {
        let (person, civ, rules) = (self.person, self.civ, self.rules);
        let w = &*self.w;
        let (values, own) = w.worths(rules, civ)?;
        let (_, his) = w.worths(rules, person)?;
        let mut m = Market {
            persons: 0,
            civs: 0,
            best: 0,
            second: 0,
            secret: false,
        };
        (self.wanted, self.other, self.offered) = (-1, -1, -1);
        let mut most = 0;
        for row in 0..w.advances(rules) {
            if values.advances[row].prerequisites == [-2; 2]
                || [person, civ]
                    .iter()
                    .any(|&k| w.tech_group_flag(rules, k, row) == 2)
            {
                continue;
            }
            let known = [person, civ].map(|k| w.knows_advance_native(k, row));
            m.persons += i32::from(known[0]);
            m.civs += i32::from(known[1]);
            let at = row as i32;
            if known == [false, true] {
                m.secret |= w.wonder_under_way(rules, civ, person, row);
                let worth = value(&values, &his, row)?;
                if worth >= most {
                    (most, self.offered) = (worth, at);
                }
            } else if known == [true, false] {
                let worth = value(&values, &own, row)?;
                if worth >= m.best {
                    if self.wanted >= 0 {
                        (self.other, m.second) = (self.wanted, m.best);
                    }
                    (m.best, self.wanted) = (worth, at);
                } else if worth >= m.second {
                    (m.second, self.other) = (worth, at);
                }
            }
        }
        Some(m)
    }

    /// `0x449748` as the talk begins with it: exchanges until one of the two will not go on.
    pub(super) fn advances(&mut self) -> Talk<()> {
        let p = usize::from(self.person);
        let ranks = self.w.ai_state.power_ranks;
        let leads = ranks[p] == 7 && self.w.city_counts[p] > 4;
        while let Some(m) = self.market() {
            let (ally, liking) = (self.allied(), degree(self.s.mood));
            if !ally {
                let word = self.word();
                if word & (WRONGED | FOUGHT) != 0
                    || self.answer_word() & OFFENDED != 0
                    || self.s.lost != 0
                    || self.s.war && m.civs >= 6
                    || liking >= 6
                {
                    return Ok(());
                }
            }
            if m.secret && self.w.difficulty >= 4 || m.civs > m.persons {
                return Ok(());
            }
            let peace = i32::from(self.word() & PEACE != 0);
            if leads
                && !ally
                && peace + 2 + i32::from(self.turn() <= 200) < liking
                && !self.guarded(self.wanted)
            {
                return Ok(());
            }
            if self.offered < 0
                || self.wanted < 0
                || !self.received()?
                || !self.exchange(&m, "EXCHANGE0")?
            {
                return Ok(());
            }
        }
        Ok(())
    }

    /// `0x449feb..0x44a064`.
    pub(super) fn guarded(&self, row: i32) -> bool {
        let tree = crate::research::TechTree::of(self.rules);
        let of = |kind| match self.rules.unit_prereq_raw(kind) {
            Some("nil") => -1,
            Some(name) => tree.by_abbrev(name).map_or(-2, |t| t as i32),
            None => -2,
        };
        row == GUARDED_ADVANCE || GUARDED.into_iter().any(|kind| of(kind) == row)
    }

    /// `0x44a3df..0x44a78d`. Whether the two go on.
    pub(super) fn exchange(&mut self, m: &Market, key: &'static str) -> Talk<bool> {
        let (person, civ) = (self.person, self.civ);
        let (p, c) = (usize::from(person), usize::from(civ));
        let about = About {
            offered: advance(self.offered),
            ..About::advance(self.wanted)
        };
        let mut worth = 2 * m.best;
        if !self.ask_about(key, 0, about)? {
            let other = About {
                advance: advance(self.other),
                ..about
            };
            if self.other < 0
                || self.other == self.wanted
                || !self.ask_about("EXCHANGEOTHER", 0, other)?
            {
                return Ok(false);
            }
            let leads = self.w.ai_state.power_ranks[p] == 7 && self.w.city_counts[p] > 4;
            let less = m.second < m.best && (m.civs > m.persons || degree(self.s.mood) > 4);
            if self.holds(civ, MARCO_POLO) || leads || less {
                self.say("EXCHANGEPETTY");
                *self.patience() += 1;
                return Ok(false);
            }
            std::mem::swap(&mut self.wanted, &mut self.other);
            worth = m.second;
        }
        self.teach(civ, self.wanted);
        self.choose_advance()?;
        (self.wanted, self.other) = (self.other, -1);
        self.like_less(-worth);
        for k in [c, p] {
            self.w.ai_state.civ_flags[k] |= EXCHANGED;
        }
        self.s.war = false;
        Ok(true)
    }

    /// `0x53b26b(person, civ)`: the person takes an advance of its choice.
    fn choose_advance(&mut self) -> Talk<()> {
        let rows = self.w.steal_list(self.rules, self.person, self.civ);
        let Some((&last, others)) = rows.split_last() else {
            return Ok(());
        };
        let mut left = About::list(&rows);
        let mut taken = last;
        for &row in others {
            let about = About {
                rows: left,
                ..About::advance(row as i32)
            };
            if self.ask_about("LEARN", 0, about)? {
                taken = row;
                break;
            }
            left[row / 8] &= !(1 << (row % 8));
        }
        self.teach(self.person, taken as i32);
        Ok(())
    }

    /// `0x450aa4..0x450fa3`: the enemy of the civ the person has no quarrel with, and what an ally holds against it.
    pub(super) fn third_party(&mut self, left: &mut Bargain, ceased: bool) -> Talk<()> {
        let (person, civ) = (self.person, self.civ);
        let (p, c) = (usize::from(person), usize::from(civ));
        if (1..8).contains(&self.s.third) && self.w.ai_state.alive_mask >> self.s.third & 1 == 0 {
            self.s.third = -1;
        }
        let ally = self.allied();
        if ally && self.s.race && self.s.ahead {
            self.s.third = -1;
        }
        if self.s.third > 0 && (self.s.firmness != 0 || ally) && self.received()? {
            // The door had another look at the situation.
            let third = self.s.third as u8;
            let word = self.w.towards(person, third);
            let key = if word & ALLIANCE != 0 {
                "CANCELTREATY0"
            } else if word & PEACE != 0 {
                "CANCELTREATY1"
            } else {
                "CANCELTREATY2"
            };
            if self.ask_about(key, 0, About::civ(third))? {
                self.break_with(third);
                (left.broke, self.s.war) = (true, false);
                (self.s.foe, self.s.third) = (-1, -1);
                if self.allied() {
                    (self.s.price, left.paid) = (0, true);
                } else if self.rand() & 1 != 0 {
                    self.s.price = 0;
                    if ceased {
                        self.set(CEASE_FIRE);
                    }
                }
            } else {
                if self.allied() {
                    if self.s.firmness != 0 {
                        self.like_less(20);
                    }
                    left.more = true;
                } else {
                    self.like_less(5);
                }
                *self.patience() += 1;
            }
        }
        if !self.allied() {
            return Ok(());
        }
        left.more |= self.grudge() > 4 && !left.paid;
        if self.wanted >= 0 {
            let ranks = self.w.ai_state.power_ranks;
            let behind = self.w.acquired(civ) < self.w.acquired(person);
            let richer = self.w.treasury[c] > self.w.treasury[p];
            if if ranks[c] < ranks[p] {
                behind || richer
            } else {
                behind && richer
            } {
                self.s.price = 0;
            }
        }
        if self.s.race && self.s.ahead {
            left.more = true;
            self.s.price = 0;
        }
        Ok(())
    }

    /// `0x4514d5..0x4518fd`: an advance instead of a war, or for an alliance.
    pub(super) fn take_advance(&mut self, left: &mut Bargain, ceased: bool) -> Talk<()> {
        let (person, civ) = (self.person, self.civ);
        left.more |= self.allied() && degree(self.s.mood) > 3;
        if self.s.firmness == 0 && !left.more
            || self.wanted < 0
            || self.s.price == NAMED
            || !self.received()?
        {
            return Ok(());
        }
        let manner = (self.table.draw)(0, 2) as usize;
        let key = if self.allied() {
            "TAKECIV9"
        } else if self.decadent() && manner < 2 {
            "TAKECIV8"
        } else {
            ["TAKECIV0", "TAKECIV1", "TAKECIV2"][manner]
        };
        if self.ask_about(key, 0, About::advance(self.wanted))? {
            self.yield_advance();
            self.wanted = std::mem::replace(&mut self.other, -1);
            if self.s.gates && self.s.war && self.wanted >= 0 {
                if self.ask_about("OVERABARREL", 0, About::advance(self.wanted))? {
                    self.yield_advance();
                    self.wanted = -1;
                    left.paid = true;
                }
            } else {
                left.paid = true;
            }
            if left.paid {
                self.s.war = false;
                if ceased {
                    self.set(CEASE_FIRE);
                }
                self.calm();
            }
        } else if self.allied() {
            let grudge = self.w.grudge(civ, person);
            self.like_less(grudge + 2);
            *self.patience() += 1;
        }
        self.s.price = NAMED;
        Ok(())
    }

    fn yield_advance(&mut self) {
        self.teach(self.civ, self.wanted);
        let worth = self.w.worth(self.rules, self.civ, self.wanted as usize);
        self.like_less(-(3 * worth / 2));
    }

    pub(super) fn calm(&mut self) {
        let patience = self.patience();
        if *patience != 0 {
            *patience -= 1;
        }
    }

    /// `0x4518fd..0x451a7b`: whether the alliance is over.
    pub(super) fn alliance_over(&mut self, paid: bool) -> Talk<bool> {
        let tired = self.s.war || self.s.mood >= 50 || self.s.race && self.s.ahead;
        if !self.allied() || !tired || paid {
            return Ok(false);
        }
        self.received()?;
        self.say(if self.s.price == NAMED {
            "BEGONE0"
        } else {
            "BEGONE1"
        });
        self.end_alliance();
        self.stamp(self.turn());
        self.s.breaks |= self.s.race && self.w.difficulty > 3;
        Ok(true)
    }

    /// `0x451f74..0x4524e6`. Whether an alliance was offered and not refused.
    pub(super) fn offer_alliance(&mut self, broke: bool) -> Talk<bool> {
        let (person, civ) = (self.person, self.civ);
        let (p, c) = (usize::from(person), usize::from(civ));
        if self.word() & PEACE == 0 || self.allied() || self.s.leads {
            return Ok(false);
        }
        let ranks = self.w.ai_state.power_ranks;
        let modest = ranks[p] < 6 && ranks[c] < 6;
        if modest && self.s.third <= 0 && self.turn() > 200 {
            let mut least = 8;
            for k in (1..8u8).filter(|&k| k != person && k != civ) {
                let rank = ranks[usize::from(k)];
                if ranks[c] <= rank
                    && ranks[p] <= rank
                    && rank <= least
                    && self.w.towards(person, k) & (CONTACT | WAR) == CONTACT
                    && self.w.towards(civ, k) & (WAR | ALLIANCE) == 0
                {
                    (self.s.third, least) = (k.into(), rank);
                }
            }
        }
        let bound = CEASE_FIRE | PEACE | ALLIANCE;
        let friend = |talk: &Self| {
            talk.s.third > 0 && talk.w.towards(person, talk.s.third as u8) & bound != 0
        };
        let friend = friend(self);
        let allies = (1..8).any(|k| self.w.towards(person, k) & ALLIANCE != 0);
        if self.s.fear == 0 && !modest && !friend
            || self.s.doubts <= 1 && !modest
            || allies
            || self.s.mood >= 25 && (self.s.mood >= 50 || !friend)
            || !friend && !broke && !modest
            || self.grudge() >= 4
            || self.word() & CEASE_FIRE != 0
            || self.s.lost >= 2
            || ranks[p] >= 6 && ranks[c] >= 5
            || !self.received()?
            || !self.ask("PROPOSEALLIANCE", 0)?
        {
            return Ok(false);
        }
        if self.s.third >= 0 {
            let third = self.s.third as u8;
            if !self.ask_about("PERHAPSSOLIDARITY", 0, About::civ(third))? {
                self.like_less(10);
                if self.s.fear == 0 || self.grudge() > 2 || self.s.mood > 25 {
                    self.say("PERHAPSDIDNTPROVE");
                }
                return Ok(true);
            }
            self.break_with(third);
            self.w.diplomacy[c][usize::from(third)] |= FOR_A_FRIEND;
            self.s.third = -1;
        }
        self.sign_alliance();
        Ok(true)
    }

    /// `0x44a7d8`.
    pub(super) fn sign_alliance(&mut self) {
        let (p, c) = (usize::from(self.person), usize::from(self.civ));
        self.w.attitude_change(c, p, -25);
        self.set(ALLIANCE);
        self.weigh(false);
        *self.patience() = 0;
        for k in [c, p] {
            self.w.ai_state.civ_flags[k] |= ALLIED;
        }
        self.s.breaks = false;
        self.stamp(self.turn());
        self.say("ALLIANCE");
    }

    /// `0x452758..0x4527e4`: an advance for a cease-fire.
    pub(super) fn give_advance(&mut self) -> Talk<bool> {
        if self.s.fear < 4
            || self.offered < 0
            || !self.ask_about("GIVECIV", 0, About::advance(self.offered))?
        {
            return Ok(false);
        }
        self.teach(self.person, self.offered);
        Ok(true)
    }

    /// `0x4528f6..0x452a9c`: all a civ with one city has. (One behind a Great Wall has signed already.)
    pub(super) fn grovel(&mut self) -> Talk<bool> {
        let (person, civ) = (self.person, self.civ);
        let gold = self.w.treasury[usize::from(civ)];
        if self.s.fear == 0
            || self.w.city_counts[usize::from(civ)] > 1
            || !self.ask("GROVEL", gold)?
        {
            return Ok(false);
        }
        self.pay(civ, person, gold);
        for row in 0..self.w.advances(self.rules) {
            if self.w.knows_advance_native(civ, row)
                && !self.w.knows_advance_native(person, row)
                && self.w.exists(self.rules, row)
            {
                self.teach(person, row as i32);
            }
        }
        Ok(true)
    }

    /// `0x453c17..0x453e46`: how the ally's own war goes.
    pub(super) fn news_of_the_war(&mut self) {
        if self.answer_word() & ALLIANCE == 0 {
            return;
        }
        let (foe, prey) = (self.s.foe, self.s.prey);
        let pressed = |one: u8, by: u8| self.w.hard_pressed(one, by).next().is_some();
        if foe > 0 && pressed(self.civ, foe as u8) {
            self.say_about("ALLYPLEA", About::civ(foe as u8));
        } else if prey > 0 && pressed(prey as u8, self.civ) {
            self.say_about("ALLYBRAG", About::civ(prey as u8));
        }
    }

    /// `0x44b3d9..0x44b6d9`.
    fn plead(mut self, enemy: u8) -> Talk<()> {
        let (person, ally) = (self.person, self.civ);
        if !self.received()? {
            self.like_less(100);
            return Ok(());
        }
        let mut comes = self.ask_about("DEMANDHELP", 0, About::civ(enemy))?;
        if !comes {
            let dread = if self.w.difficulty < 1 { 4 } else { 2 };
            let need = (self.w.hard_pressed(ally, enemy))
                .map(|(army, threat)| threat * dread / (army + 1))
                .sum();
            let purse = self.w.treasury[usize::from(ally)] / 50;
            let gold = 50 * within(need, 0, purse);
            if need != 0 && gold != 0 {
                comes = self.ask_about("HELPBONUS", gold, About::civ(enemy))?;
                if comes {
                    self.pay(ally, person, gold);
                }
            }
        }
        if comes {
            self.break_with(enemy);
            return Ok(());
        }
        self.say("DIDNTHELP");
        if self.s.mood > 50 {
            self.end_alliance();
        } else {
            self.like_less(100);
        }
        Ok(())
    }

    /// The civ will not ask again for so many turns.
    fn put_off(&mut self, turns: i32) {
        let (p, c) = (usize::from(self.person), usize::from(self.civ));
        let since = i32::from(self.plans().plans[p].stamps[c]);
        self.stamp(since.max(self.turn() - TALK_AGAIN + turns));
    }

    /// The person allies with the civ against `enemy`.
    fn take_arms(&mut self, enemy: u8) {
        let (p, k) = (usize::from(self.person), usize::from(enemy));
        self.set(PEACE | ALLIANCE);
        self.break_with(enemy);
        self.w.treaty_set(self.person, enemy, WAR);
        self.w.diplomacy[p][k] |= FOR_A_FRIEND;
        let turn = self.w.turn;
        self.plans().plans[p].stamps[k] = turn;
        self.stamp(i32::from(turn) + TALK_AGAIN);
    }

    /// `0x52b44b..0x52b87f`.
    fn ask_for_help(&mut self, enemy: u8) -> Talk<()> {
        let (person, civ) = (self.person, self.civ);
        if !self.received()? {
            self.put_off(1);
            return Ok(());
        }
        let gold = 50 * within(self.w.treasury[usize::from(civ)] / 100, 1, 10);
        let row = self.lure(enemy);
        let ally = self.w.towards(person, enemy) & ALLIANCE != 0;
        let key = match (ally, row >= 0) {
            (false, false) => "HELPME",
            (false, true) => "HELPME2",
            (true, false) => "HELPMEINSTEAD",
            (true, true) => "HELPMEINSTEAD2",
        };
        let about = About {
            civ: Some(enemy),
            ..About::advance(row)
        };
        if !self.ask_about(key, gold, about)? {
            self.put_off(2);
            return Ok(());
        }
        if row >= 0 {
            if !self.w.knows_advance_native(civ, row as usize) {
                self.teach(civ, row);
            }
            self.teach(person, row);
        }
        self.take_arms(enemy);
        self.pay(civ, person, gold);
        Ok(())
    }

    /// `0x52b4a4..0x52b5d6`: the advance the person would like best, though the civ knows it only of its enemy, if the
    /// person cannot tell.
    fn lure(&self, enemy: u8) -> i32 {
        let (person, civ) = (self.person, self.civ);
        let Some((values, his)) = self.w.worths(self.rules, person) else {
            return -1;
        };
        let blind = self.answer_word() & EMBASSY == 0
            && !self.holds(person, UNITED_NATIONS)
            && !self.holds(person, MARCO_POLO);
        let knows = |k, row| self.w.knows_advance_native(k, row);
        let mut best = (-99, -1);
        for row in 0..self.w.advances(self.rules) {
            if values.advances[row].prerequisites == [-2; 2]
                || knows(person, row)
                || !knows(civ, row) && !(blind && knows(enemy, row))
            {
                continue;
            }
            let worth = value(&values, &his, row).unwrap_or(i32::MIN);
            if worth > best.0 {
                best = (worth, row as i32);
            }
        }
        best.1
    }

    /// `0x52b8ed..0x52bb20`.
    fn call_a_crusade(&mut self, enemy: u8) -> Talk<()> {
        if !self.received()? {
            self.put_off(1);
            return Ok(());
        }
        let ally = self.w.towards(self.person, enemy) & ALLIANCE != 0;
        let key = if ally { "JIHAD" } else { "CRUSADE" };
        if self.ask_about(key, 0, About::civ(enemy))? {
            self.take_arms(enemy);
        } else {
            self.put_off(2);
        }
        Ok(())
    }
}

/// What came of the demands so far.
#[derive(Debug, Clone, Copy, Default)]
pub(super) struct Bargain {
    /// `[ebp-0x20]`: the person gave something.
    pub paid: bool,
    /// `[ebp-0x28]`: an ally wants something for the alliance.
    pub more: bool,
    /// `[ebp-0x14]`: the person broke with the third civ.
    pub broke: bool,
}

impl WorldState {
    /// `0x449935..0x449ac1`: the civ builds a wonder that needs the advance, still unbuilt, of a group of which the
    /// person has more.
    fn wonder_under_way(&self, rules: &Rules, civ: u8, person: u8, row: usize) -> bool {
        const FIRST: usize = 40;
        let Some(ai) = &self.native_ai else {
            return false;
        };
        let has = |k: u8, group: usize| ai.tables[usize::from(k)].wonders[group];
        let tree = crate::research::TechTree::of(rules);
        (0..self.wonders.len()).any(|wonder| {
            self.wonders[wonder] == -1
                && has(person, wonder / 7) > has(civ, wonder / 7)
                && (rules.improvement_prereq_raw(FIRST + wonder))
                    .is_some_and(|name| tree.by_abbrev(name) == Some(row))
                && self.cities.iter().any(|city| {
                    city.city_id != 0
                        && city.map_id == 0
                        && city.owner & 15 == u16::from(civ)
                        && i32::from(city.building) == -((FIRST + wonder) as i32)
                })
        })
    }
}
