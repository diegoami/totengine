//! Treaties and talks of computer civs: what a civ's turn does with them (`0x5294bb..0x529db8` of
//! `0x5292d6`) and what two civs do when they meet (`0x526aca`).
//!
//! Native by the replays below (`tools/civ_talks_check.py`):
//!
//! * **A meeting** is a unit coming to stand beside another civ's unit or empty city, on land
//!   ([`crate::refresh`]). It sets the contact bit. Two computer civs that have just met, or whose turn it is
//!   (`(turn + a + b) & 3 == 0`), then settle how they stand: **war**, if one of them wants it
//!   ([`WorldState::wants_war`]) and no Great Wall or United Nations of the other forbids it; else they exchange
//!   advances ([`WorldState::exchange_advances`]) and make **peace**; with peace already, an **alliance**
//!   against a third civ, or its end.
//! * **War is the rule, peace the exception**: a civ wants war unless something speaks against it, first of all that
//!   it shares a landmass with cities of its own and is not four times as strong there.
//! * **The turn** makes marks and treaties older. Every sixteenth turn a civ loses contact with those it has
//!   not met since, and with the contact the *war*; peace and alliances stay. Allies exchange advances every
//!   eighth turn.
//! * No gold and no unit changes hands between computer civs. The routine that hands units to an ally at war
//!   (`0x5289a4`) passes over every unit on the map and never gives one.
//!
//! **The border to a person's talks.** The original decides in the same routines *that* a person is addressed;
//! those places are kept as [`Person`]: the window of a meeting (`0x450421`) and a computer civ's turn to speak
//! (`0x529fbd`) go on in [`super::parley`], and so do its demands (`0x52b2a4`) and an ally's call for help
//! (`0x44b355`) in games that ask for them ([`super::parley::whole`]).
//!
//! **Engine policy:** the draws come from the AI block's own stream. The word `0x65a360` (whom a person met) is not kept.

use crate::ai_research::{value, ValueContext, ValueRules};
use crate::rng::GameRng;
use crate::WorldState;
use tot_kit::Rules;

pub(super) const CONTACT: u32 = 1;
pub(super) const CEASE_FIRE: u32 = 2;
pub(super) const PEACE: u32 = 4;
pub(super) const ALLIANCE: u32 = 8;
/// The other broke a treaty with it, or did it another wrong.
pub(super) const WRONGED: u32 = 0x10;
/// The treaty is about to end.
pub(super) const ENDING: u32 = 0x20;
pub(super) const ENDED: u32 = 0x40;
pub(super) const EMBASSY: u32 = 0x80;
/// They met since the marks were last looked at.
pub(super) const MET: u32 = 0x400;
/// They have fought since the last treaty.
pub(super) const FOUGHT: u32 = 0x200;
/// It wants revenge; `REVENGE_NEW` keeps it once from being forgotten.
pub(super) const REVENGE: u32 = 0x800;
pub(super) const REVENGE_NEW: u32 = 0x80000;
pub(super) const WAR: u32 = 0x2000;
pub(super) const FIRST_CONTACT: u32 = 0x4000;
/// A person is to be talked to.
pub(super) const AGENDA: u32 = 0x10000;
/// An ally was given an advance.
pub(super) const GAVE_ADVANCE: u32 = 0x40000;
/// Word `+6` of a unit: it stood near a civ's city lately, and somebody has counted it there since its owner's turn began
/// ([`super::parley::troops`]).
pub(super) const MARKED: u16 = 0x20;
pub(super) const COUNTED: u16 = 0x04;
/// Marks of the last turn's talks.
pub(super) const LAST_TURN: u32 = 0x00a0_4000;

pub(super) const GREAT_WALL: usize = 6;
pub(super) const MARCO_POLO: usize = 9;
pub(super) const UNITED_NATIONS: usize = 24;
/// The nuclear missile, by type.
pub(super) const MISSILE: usize = 45;
pub(super) const REPUBLIC: u8 = 5;

/// `0x607640`: total war against a person who leads; a scenario.
pub(super) const TOTAL_WAR: u16 = 1;
pub(super) const SCENARIO: u16 = 0x80;
/// `0x5f5e50`: no exchange of advances; the scenario with civs that wait.
pub(super) const NO_EXCHANGE: u16 = 0x20;
pub(super) const STAGED: u16 = 0x8000;

/// Who looks on, for the turns that depend on it.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) struct Watcher {
    /// `0x67a6e0`: the person at the screen, 0 for nobody.
    pub viewer: u8,
    /// `0x607653`, the person's civ, 0 for nobody.
    pub player: u8,
    /// `0x607657`: everything is shown.
    pub revealed: bool,
}

/// A place where the original turns to a person, and the two arguments of its call.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Person {
    Window(u8, u8),
    Address(u8, u8),
    Demand(u8, u8),
    Plea(u8, u8),
}

/// What a talk or a turn's step needs besides the world.
pub(crate) struct Talks<'a> {
    pub watcher: Watcher,
    pub rand: &'a mut dyn FnMut() -> i32,
    pub persons: Vec<Person>,
    /// In a game, a window of a person's waits for the end of the order ([`super::parley::Meeting`]) and an
    /// address moves the civ's attitude; a replay of the probes only names them.
    pub live: bool,
}

/// What the talks came to, for reports ([`super::Tally`]).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Relations {
    pub meetings: u64,
    pub first_contacts: u64,
    pub contacts_lost: u64,
    pub wars: u64,
    pub wars_ended: u64,
    pub peaces: u64,
    pub alliances: u64,
    pub alliances_ended: u64,
    pub advances: u64,
    /// Treaties a computer's attack or capture broke.
    pub broken: u64,
}

fn pairs() -> impl Iterator<Item = (usize, usize)> {
    (1..8).flat_map(|a| (a + 1..8).map(move |b| (a, b)))
}

impl WorldState {
    fn word(&self, a: u8, b: u8) -> u32 {
        self.diplomacy[usize::from(a)][usize::from(b)]
    }

    fn word_mut(&mut self, a: u8, b: u8) -> &mut u32 {
        &mut self.diplomacy[usize::from(a)][usize::from(b)]
    }

    fn rank(&self, civ: u8) -> u8 {
        self.ai_state.power_ranks[usize::from(civ)]
    }

    fn hostile(&self, a: u8, b: u8) -> bool {
        self.ai_hostile(usize::from(a), usize::from(b))
    }

    /// Bits of `0x5f5e50`, which count in a scenario only.
    pub(super) fn staged(&self, bit: u16) -> bool {
        self.research_settings.flags & SCENARIO != 0
            && self.ai_state.scenario_flags.unwrap_or(0) & bit != 0
    }

    pub(super) fn stamp(&self, a: u8, b: u8) -> i16 {
        let ai = self.native_ai.as_ref();
        ai.map_or(-1, |ai| ai.plans[usize::from(a)].stamps[usize::from(b)])
    }

    fn set_stamp(&mut self, a: u8, b: u8, turn: i16) {
        if let Some(ai) = &mut self.native_ai {
            ai.plans[usize::from(a)].stamps[usize::from(b)] = turn;
        }
    }

    /// A person far ahead of the game: the strongest civ, past turn 200, with more than four cities.
    fn leads_far(&self, civ: u8) -> bool {
        self.is_human(civ)
            && self.difficulty != 0
            && self.city_counts[usize::from(civ)] > 4
            && self.turn > 200
    }

    /// Whether the person at the screen hears of the two.
    fn overheard(&self, rules: &Rules, watcher: Watcher, a: u8, b: u8) -> bool {
        let v = watcher.viewer;
        self.word(v, a) & EMBASSY != 0
            || self.word(v, b) & EMBASSY != 0
            || self.has_active_wonder(rules, v, UNITED_NATIONS)
            || self.has_active_wonder(rules, v, MARCO_POLO)
            || watcher.revealed
    }

    /// `0x525db4(a, b)`: whether `a` would rather have war with `b`.
    pub(crate) fn wants_war(&self, rules: &Rules, a: u8, b: u8) -> bool {
        let Some(ai) = &self.native_ai else {
            return false;
        };
        if self.word(a, b) & (REVENGE | WRONGED) != 0 {
            return true;
        }
        let table = |civ: u8| &ai.tables[usize::from(civ)];
        let power = |civ| table(civ).attack_defence;
        // A stronger person whom one of the two fears.
        for person in (1..8).filter(|&p| self.is_human(p)) {
            for (one, other) in [(a, b), (b, a)] {
                if self.hostile(one, person)
                    && power(person) > power(other)
                    && self.word(person, other) & ALLIANCE == 0
                {
                    return false;
                }
            }
        }
        if table(b).types[MISSILE] > table(a).types[MISSILE] {
            return false;
        }
        // What speaks against it.
        let mut doubts = 0;
        for k in (1..8).filter(|&k| k != a && k != b) {
            let person = self.is_human(k);
            let ally = self.word(a, k) & ALLIANCE != 0;
            let foe = self.word(b, k) & WAR != 0;
            doubts += i32::from(self.hostile(a, k));
            if ally && person && self.word(b, k) & ALLIANCE != 0 {
                doubts += 1;
                doubts += i32::from(self.rank(a) < self.rank(k) && self.rank(k) > self.rank(b));
            }
            doubts -= i32::from(ally && person && foe);
            doubts -= i32::from(self.rank(k) == 7 && self.turn >= 200 && foe);
        }
        doubts += i32::from(!self.hostile(a, b));
        doubts += i32::from(self.word(a, b) & ALLIANCE != 0);
        doubts -= self.leader_temper(rules, usize::from(a)).0;
        // The landmasses where both stand.
        let (mine, theirs) = (table(a), table(b));
        let (mut strength, mut resistance, mut cities) = (0, 1, 0);
        for land in 1..255 {
            let at_home = i32::from(self.ai_state.city_landmasses[usize::from(a)][land]);
            let own = i32::from(mine.strength[land]);
            let foreign = i32::from(theirs.strength[land]);
            let units = i32::from(theirs.military[land]);
            if at_home != 0 && i32::from(mine.military[land]) + own < foreign {
                return false;
            }
            if own != 0 && units != 0 {
                strength += own;
                resistance += (foreign >> 1) + units;
                cities += at_home;
            }
        }
        4 * strength / resistance >= doubts + 4 || cities == 0
    }

    /// `0x5263ac(a, b)`: each gives the other the advance it values most, a draw of 0 to 2 added; an ally
    /// that is far behind is given one without a return, once. Whether anything was exchanged.
    pub(crate) fn exchange_advances(
        &mut self,
        rules: &Rules,
        a: u8,
        b: u8,
        rand: &mut dyn FnMut() -> i32,
    ) -> bool {
        if self.staged(NO_EXCHANGE) {
            return false;
        }
        let acquired = |w: &Self, civ: u8| i32::from(w.research[usize::from(civ)].acquired);
        let top = self.power_order[7];
        let led = self.leads_far(top)
            && acquired(self, top) > acquired(self, a)
            && acquired(self, top) > acquired(self, b);
        let Some([for_a, for_b]) = self.best_advances(rules, a, b, rand) else {
            return false;
        };
        let give = |w: &mut Self, civ: u8, advance: usize| {
            w.grant_advance_with_rules(rules, civ, advance);
            w.tally(|t| t.relations.advances += 1);
        };
        let (to, from, advance) = match (for_a, for_b) {
            (Some(first), Some(second)) => {
                give(self, a, first);
                give(self, b, second);
                return true;
            }
            (Some(advance), None) => (a, b, advance),
            (None, Some(advance)) => (b, a, advance),
            (None, None) => return false,
        };
        let word = self.word(to, from);
        let behind =
            acquired(self, to) + 2 * (6 - i32::from(self.difficulty)) < acquired(self, from);
        if word & ALLIANCE == 0 || !(behind || led) || word & GAVE_ADVANCE != 0 {
            return false;
        }
        self.treaty_set(a, b, GAVE_ADVANCE);
        give(self, to, advance);
        true
    }

    /// What each of the two would take of the other's advances. `None` under rules that cannot be scored.
    fn best_advances(
        &self,
        rules: &Rules,
        a: u8,
        b: u8,
        rand: &mut dyn FnMut() -> i32,
    ) -> Option<[Option<usize>; 2]> {
        let tables = ValueRules::from_rules(rules).ok()?;
        let context = |civ: u8| {
            let mut context = ValueContext::from_world(self, rules, civ).ok()?;
            if let Some(ai) = &self.native_ai {
                context.sea_units = ai.tables[usize::from(civ)].ships as i16;
            }
            Some(context)
        };
        let contexts = [context(a)?, context(b)?];
        let mut best: [Option<(i32, usize)>; 2] = [None; 2];
        for advance in 0..self.advances(rules) {
            if tables.advances[advance].prerequisites == [-2; 2]
                || [a, b]
                    .iter()
                    .any(|&civ| self.tech_group_flag(rules, civ, advance) == 2)
            {
                continue;
            }
            let known = [a, b].map(|civ| self.knows_advance_native(civ, advance));
            let taker = match known {
                [false, true] => 0,
                [true, false] => 1,
                _ => continue,
            };
            let worth = value(&tables, &contexts[taker], advance)? + rand() % 3;
            if best[taker].is_none_or(|(most, _)| most < worth) {
                best[taker] = Some((worth, advance));
            }
        }
        Some(best.map(|b| b.map(|(_, advance)| advance)))
    }

    /// `0x52687e(a, target, b)`: `a` declares war on the `target` of its new alliance with `b`.
    pub(crate) fn join_war(
        &mut self,
        a: u8,
        target: u8,
        b: u8,
        rand: &mut dyn FnMut() -> i32,
    ) -> bool {
        if self.word(a, target) & (WAR | ALLIANCE) != 0 {
            return false;
        }
        if self.word(b, target) & WAR == 0 {
            if self.word(a, target) & self.word(b, target) & WRONGED != 0 {
                *self.word_mut(a, target) |= ENDING;
                *self.word_mut(b, target) |= ENDING;
            }
            return false;
        }
        if self.is_human(target) {
            if self.word(a, target) & WRONGED == 0 {
                if i32::from(self.stamp(target, a)) - i32::from(self.turn) < 6 {
                    return false;
                }
                if self.rank(target) < 7 && rand() % 3 != 0 {
                    return false;
                }
            }
            self.set_stamp(target, a, self.turn);
            self.set_stamp(target, b, self.turn);
        }
        self.treaty_set(a, target, WAR);
        true
    }

    /// `0x526aca(a, b)`: the two meet, or `a`'s turn brings them together.
    pub(crate) fn talk(&mut self, rules: &Rules, a: u8, b: u8, talks: &mut Talks) {
        if a == 0 || b == 0 || self.turn == 0 || self.barred(a, b) {
            return;
        }
        // `0x526b10`.
        let hook = crate::scripts::Hook::Negotiation {
            talker: a,
            listener: b,
        };
        if !self.scripts_allow(hook) {
            return;
        }
        for (person, other) in [(a, b), (b, a)] {
            // One that another policy plays sends nobody ([`super::mixed`]).
            let speaks = !self.is_anothers(other);
            if self.is_human(person) && talks.watcher.viewer == person && speaks {
                let since = self.stamp(person, other);
                let word = self.word(person, other);
                if word & CONTACT == 0
                    || word & AGENDA != 0
                    || since < 0
                    || i32::from(self.turn) - i32::from(since) >= 16
                {
                    talks.persons.push(Person::Window(person, other));
                    if talks.live {
                        // What follows the talk follows the window ([`WorldState::open_window`]).
                        self.await_window(person, other);
                        return;
                    }
                }
            }
        }
        let known = self.word(a, b) & CONTACT != 0;
        if !known {
            self.treaty_set(a, b, FIRST_CONTACT);
        }
        self.treaty_set(a, b, MET | CONTACT);
        if self.is_human(a) || self.is_human(b) {
            return;
        }
        if known && (i32::from(self.turn) + i32::from(a) + i32::from(b)) & 3 != 0 {
            return;
        }
        if self.staged(STAGED) && matches!((a, b), (3, 1) | (1, 3)) && self.turn <= 4 {
            return;
        }
        let attacks = |w: &Self, one: u8, other: u8| {
            w.wants_war(rules, one, other)
                && !w.has_active_wonder(rules, other, GREAT_WALL)
                && !w.has_active_wonder(rules, other, UNITED_NATIONS)
                && (w.governments[usize::from(one)] < REPUBLIC || w.word(one, other) & REVENGE != 0)
        };
        if attacks(self, a, b) || attacks(self, b, a) {
            self.begin_war(rules, a, b, known, talks);
            return;
        }
        self.exchange_advances(rules, a, b, talks.rand);
        if self.word(a, b) & PEACE == 0 {
            self.treaty_set(a, b, PEACE);
        } else {
            self.ally_or_part(rules, a, b, talks);
        }
    }

    /// `0x5283c2..0x528759`.
    fn begin_war(&mut self, rules: &Rules, a: u8, b: u8, known: bool, talks: &mut Talks) {
        if self.word(a, b) & WAR != 0 && known {
            return;
        }
        let viewer = talks.watcher.viewer;
        if viewer != 0 {
            // An ally that did not want the war calls for help.
            let ally = [(a, b), (b, a)]
                .into_iter()
                .find(|&(one, _)| self.word(viewer, one) & ALLIANCE != 0);
            if let Some((one, other)) = ally {
                if !self.wants_war(rules, one, other) {
                    talks.persons.push(Person::Plea(one, other));
                    if talks.live {
                        self.await_plea(one, other);
                    }
                }
            }
        }
        self.treaty_clear(a, b, PEACE);
        self.treaty_set(a, b, WAR);
        if self.word(a, b) & WRONGED != 0 {
            self.treaty_clear(a, b, WRONGED);
            *self.word_mut(a, b) |= REVENGE;
        }
    }

    /// `0x527bce..0x5283bd`: two civs at peace look for a third to stand against together.
    pub(super) fn ally_or_part(&mut self, rules: &Rules, a: u8, b: u8, talks: &mut Talks) {
        let allied = self.word(a, b) & ALLIANCE != 0;
        // The strongest civ and one of the stronger half need nobody, nor each other.
        let content = [(a, b), (b, a)]
            .iter()
            .any(|&(one, other)| self.rank(one) == 7 && self.rank(other) >= 4);
        let stays = allied && !content;
        let mut bound = 0;
        let mut target = None;
        let mut against_leader = false;
        for k in (1..8).filter(|&k| k != a && k != b) {
            if (self.word(a, k) | self.word(b, k)) & ALLIANCE != 0 {
                bound += 1;
                continue;
            }
            against_leader = self.rank(k) == 7 && self.leads_far(k);
            let found = against_leader
                || self.difficulty != 0
                    && if stays {
                        (self.word(a, k) | self.word(b, k)) & PEACE == 0
                    } else {
                        !content
                            && [a, b]
                                .iter()
                                .all(|&c| self.hostile(c, k) && self.rank(c) <= self.rank(k))
                    };
            if found {
                target = Some(k);
                break;
            }
        }
        if self.staged(STAGED) && matches!((a, b), (6, 7) | (7, 6)) && self.turn >= 2 {
            target = None;
        }
        let betrayals = i32::from(self.ai_state.reputation[usize::from(talks.watcher.player)]);
        let target = target.filter(|_| against_leader && betrayals >= bound || bound == 0 || stays);
        let Some(target) = target else {
            self.treaty_clear(a, b, ALLIANCE);
            return;
        };
        if !allied {
            let mut declared = false;
            let person = self.is_human(target);
            let viewer = talks.watcher.viewer;
            // The original asks the two for war only where it also shows a message.
            if self.overheard(rules, talks.watcher, a, b)
                || person && (self.word(viewer, a) | self.word(viewer, b)) & CONTACT != 0
            {
                declared |= self.join_war(a, target, b, talks.rand);
                declared |= self.join_war(b, target, a, talks.rand);
            }
            // `0x528227` asks for the first civ's war with the person again, not for the second's.
            let flying = self.computers_have_ships() && self.ship_launched(target);
            if person && !flying && !declared && self.word(a, target) & WAR == 0 {
                self.treaty_set(a, target, AGENDA);
                self.treaty_set(b, target, AGENDA);
            }
        }
        self.treaty_set(a, b, ALLIANCE);
    }

    /// `0x5294bb..0x529db8`: the civ's marks and treaties grow older, with the talks that are due. Then, for
    /// a computer civ, the places where it would turn to the persons.
    pub(crate) fn age_treaties(&mut self, rules: &Rules, civ: u8, talks: &mut Talks) {
        if civ == 0 {
            return;
        }
        // `0x5f68be`, a hundred-sided die for a senate, and the civ word's bit 4.
        let die = ((talks.rand)() % 100) as u8;
        if (talks.rand)() % 3 == 0 {
            self.ai_state.civ_flags[usize::from(civ)] ^= 4;
        }
        let turn = self.turn;
        if let Some(ai) = &mut self.native_ai {
            ai.senate[usize::from(civ)] = die;
            let patience = &mut ai.patience[usize::from(civ)];
            if turn % 3 == 0 && *patience != 0 {
                *patience = patience.wrapping_sub(1);
            }
        }
        let mut signed = [false; 8];
        for other in 1..8u8 {
            signed[usize::from(other)] = self.word(civ, other) & FIRST_CONTACT != 0;
            *self.word_mut(civ, other) &= !LAST_TURN;
            if self.ai_state.alive_mask >> other & 1 == 0 || other == civ || self.is_human(civ) {
                continue;
            }
            self.age_treaty(rules, civ, other, talks);
        }
        if self.is_human(civ) {
            return;
        }
        let person = talks.watcher.viewer;
        if person != 0 && self.is_human(person) {
            if self.word(civ, person) & CONTACT != 0 {
                talks.persons.push(Person::Address(civ, person));
                if talks.live {
                    self.address(rules, civ, person, signed[usize::from(person)]);
                }
            }
            talks.persons.push(Person::Demand(civ, person));
            if talks.live {
                self.await_demand(civ, person);
            }
        }
    }

    /// The step for one other living civ (`0x529670..0x529db3`).
    fn age_treaty(&mut self, rules: &Rules, civ: u8, other: u8, talks: &mut Talks) {
        if self.word(civ, other) & ENDING != 0 {
            let betrayals = i32::from(self.ai_state.reputation[usize::from(other)]);
            let odds = (3 - (betrayals >> 2)).clamp(1, 3);
            if odds == 1 || (talks.rand)() % odds == 0 {
                if self.word(civ, other) & ALLIANCE != 0 {
                    self.attitude_change(usize::from(civ), usize::from(other), 100);
                    self.set_stamp(other, civ, -1);
                    *self.word_mut(civ, other) &= !ENDING;
                } else {
                    let word = self.word_mut(civ, other);
                    *word &= !(ENDING | PEACE | CEASE_FIRE);
                    *word |= REVENGE_NEW | REVENGE | ENDED;
                    let since = self.stamp(other, civ).max(self.turn.wrapping_sub(8));
                    self.set_stamp(other, civ, since);
                }
            }
        }
        if self.is_human(other) {
            return;
        }
        let turn = self.turn;
        let word = self.word_mut(civ, other);
        *word &= !GAVE_ADVANCE;
        if turn & 31 == 0 {
            if *word & REVENGE_NEW == 0 {
                *word &= !REVENGE;
            }
            *word &= !REVENGE_NEW;
        }
        let word = *word;
        if turn & 15 == 0 {
            if word & MET == 0 {
                if word & ALLIANCE != 0 {
                    self.exchange_advances(rules, civ, other, talks.rand);
                } else if word & PEACE != 0 && self.research_settings.flags & TOTAL_WAR != 0 {
                    self.talk(rules, civ, other, talks);
                }
                // Whom it did not meet it forgets, and a war with them, unless one of the two wants revenge.
                if self.word(civ, other) & CONTACT != 0
                    && (self.word(civ, other) | self.word(other, civ)) & REVENGE == 0
                {
                    self.treaty_clear(civ, other, CONTACT);
                }
            }
            *self.word_mut(civ, other) &= !MET;
        } else if turn & 7 == 0 && word & ALLIANCE != 0 && word & MET == 0 {
            self.exchange_advances(rules, civ, other, talks.rand);
        }
    }

    /// Run `what` with the persons as they are and the block's own draws, and count what came of it.
    pub(super) fn talking(&mut self, what: impl FnOnce(&mut Self, &mut Talks)) {
        let Some(ai) = &self.native_ai else {
            return;
        };
        let (mut rng, live) = (ai.rng.clone(), !ai.lent);
        let before = self.diplomacy;
        let mut talks = Talks {
            watcher: Watcher {
                viewer: self.viewer(),
                player: self.viewer(),
                revealed: false,
            },
            rand: &mut || rng.next_between(0, 0x7fff),
            persons: Vec::new(),
            live,
        };
        what(self, &mut talks);
        let after = self.diplomacy;
        let ai = self.native_ai.as_mut().unwrap();
        ai.rng = rng;
        let t = &mut ai.tally.relations;
        for (a, b) in pairs() {
            let (old, new) = (before[a][b], after[a][b]);
            let count = |bit: u32, begun: &mut u64, ended: &mut u64| {
                *begun += u64::from(new & !old & bit != 0);
                *ended += u64::from(old & !new & bit != 0);
            };
            count(CONTACT, &mut t.first_contacts, &mut t.contacts_lost);
            count(WAR, &mut t.wars, &mut t.wars_ended);
            count(PEACE, &mut t.peaces, &mut 0);
            count(ALLIANCE, &mut t.alliances, &mut t.alliances_ended);
        }
    }

    /// The attitudes a game starts with (`0x488499` for each civ, native: [`crate::new_civ`]): the later civ's
    /// draws stand for both. A world that has some keeps them.
    pub(super) fn first_attitudes(&mut self) {
        if self.ai_state.attitudes != [[0; 8]; 8] {
            return;
        }
        let (humans, difficulty) = (self.human_mask, i32::from(self.difficulty));
        let Some(ai) = &mut self.native_ai else {
            return;
        };
        let attitudes = &mut self.ai_state.attitudes;
        attitudes[0] = [100; 8];
        for civ in 1..8 {
            attitudes[civ][0] = 100;
            for other in 1..8 {
                let mut liking = ai.rng.next_between(0, 0x7fff) % 80 + 10;
                if humans >> other & 1 != 0 {
                    liking = (liking + 5 * difficulty).clamp(10, 75);
                }
                attitudes[civ][other] = liking as u8;
                attitudes[other][civ] = liking as u8;
            }
        }
    }

    /// `0x4d3450(talker, listener)` as last looked up.
    pub(super) fn barred(&self, talker: u8, listener: u8) -> bool {
        self.native_ai
            .as_ref()
            .is_some_and(|ai| ai.barred[usize::from(talker)] >> listener & 1 != 0)
    }

    /// Look up whom the scenario's events forbid to talk to whom.
    pub(crate) fn look_up_bars(&mut self, events: &crate::events::EventEngine) {
        if self.native_ai.is_none() {
            return;
        }
        let barred = std::array::from_fn(|talker| {
            let bit = |listener: u8| {
                let barred = self.talk_forbidden(events, talker as u8, listener);
                u8::from(barred) << listener
            };
            (1..8).map(bit).sum()
        });
        if let Some(ai) = &mut self.native_ai {
            ai.barred = barred;
        }
    }

    /// The civ's turn, after its government (`0x5294bb`).
    pub(crate) fn relations_step(&mut self, rules: &Rules, civ: u8) {
        self.talking(|world, talks| world.age_treaties(rules, civ, talks));
    }

    /// Two civs' units have come to stand side by side.
    pub(crate) fn meet_natively(&mut self, rules: &Rules, civ: u8, other: u8) {
        self.talking(|world, talks| world.talk(rules, civ, other, talks));
        self.tally(|t| t.relations.meetings += 1);
        #[cfg(test)]
        super::tests::visits_live::met(self, civ, other);
    }
}

#[cfg(test)]
pub(crate) mod tests;
