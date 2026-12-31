//! What a computer civ says to a person: the talk that opens when units of the two meet (`0x450421`) and
//! how the civ's attitude moves in each of its turns (`0x529fbd`).
//!
//! Native by the replays below (`tools/person_talks_check.py`), box by box, for two civs without an alliance:
//!
//! * **The emissary at the door** (`0x449032`) may be sent away; a war he brings is declared all the same.
//! * The civ weighs the two up (`0x44729b`): how it likes the person, whom it could beat on which landmass, its
//!   fear, the person's broken treaties. Strong and displeased it asks for **tribute**, and refused it, or with
//!   nothing to ask, it goes to **war**. At war already it may offer a **cease-fire**, then **peace**, with money
//!   when it is afraid. The Great Wall and the United Nations hold it back, and hold the person to its treaties if
//!   the civ owns them; the Senate of a Republic or Democracy may overrule a no.
//! * A cease-fire holds until the next talk, sixteen turns later at the earliest.
//!
//! **A question stops nothing half done.** The talk runs on a copy of the world with the answers given so far;
//! without one it ends in [`Question`], the copy is thrown away, and the next answer runs it again from its
//! start. So an open question is its answers and nothing else.
//!
//! **The rest** is in [`whole`], and only in games that ask for it ([`whole::TALKS`]): advances, the demand to break
//! with a third civ, alliances, the grovelling of a last city, and every talk of allies. The original gets past
//! each of them the same way when there is nothing to say, and so do the older games. Troops near its
//! cities are in [`troops`], in games that ask for them; the person's own menu is in [`audience`]. **Engine policy:** the draws come from the AI block's own
//! stream; the local the attitude's change starts from, which nothing writes when no troops stand near, is 0 (it
//! was in 92 of 100 native turns); the count of attacks between the two (`0x5f68f8`) is not kept.

use super::relations::{
    AGENDA, ALLIANCE, CEASE_FIRE, CONTACT, EMBASSY, ENDING, FIRST_CONTACT, FOUGHT, GAVE_ADVANCE,
    GREAT_WALL, MARCO_POLO, MET, MISSILE, PEACE, REPUBLIC, REVENGE, SCENARIO, STAGED, TOTAL_WAR,
    UNITED_NATIONS, WAR, WRONGED,
};
use crate::diplomat::Detail;
use crate::placement::diamond_distance;
use crate::player::OrderResult;
use crate::rng::GameRng;
use crate::WorldState;
use tot_kit::Rules;

pub(crate) mod audience;
pub(crate) mod troops;
pub(crate) mod whole;

pub(crate) use audience::Answer;
pub use audience::AudienceChoice;
use whole::Bargain;
pub(crate) use whole::Cause;

const EIFFEL_TOWER: usize = 20;
/// Broken promises the two remember, `0x1000`.
const OFFENDED: u32 = 0x1000;
/// The civ has spoken of nuclear weapons.
const NUCLEAR: u32 = 0x100;
/// A treaty was signed since the word was looked at last.
const SIGNED: u32 = 0x4000;
const COALITION: u32 = 0x10_0000;
/// The person asked for the talk.
const ASKED: u32 = 0x40_0000;
const SPOKEN: u32 = 0x80_0000;
/// War was declared since the marks were last looked at.
const WAR_IS_NEW: u32 = 0x20_0000;
/// The bit of the game's flags that leaves the space race out.
const BLOODLUST: u16 = 0x80;
/// `0x607640`: the civs do not mind who flies first.
const NO_SPACE_RACE: u16 = 2;
/// `0x5f5e50`: no Senate in this scenario.
const NO_SENATE: u16 = 1;
/// The Senate's mood in a civ's flags.
const DOVES: u16 = 4;
const DEMOCRACY: u8 = 6;
/// The price after it has been named (`0x5f4674 = 999`).
const NAMED: i32 = 999;
const TALK_AGAIN: i32 = 16;

/// What a box names besides gold.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct About {
    /// A third civ.
    pub civ: Option<u8>,
    /// The advance asked for, given or offered to choose.
    pub advance: Option<u8>,
    /// What the civ gives for it.
    pub offered: Option<u8>,
    /// The advances still to choose from.
    pub rows: tot_kit::KnownAdvances,
    /// The slot of the city that the person's troops are near, and how many units there are.
    pub city: Option<u16>,
    pub units: u8,
}

impl About {
    /// Whether the advance is among those to choose from.
    pub fn offers(&self, row: usize) -> bool {
        self.rows
            .get(row / 8)
            .is_some_and(|b| b >> (row % 8) & 1 != 0)
    }

    /// [`Self::rows`] of these advances.
    pub fn list(rows: &[usize]) -> tot_kit::KnownAdvances {
        let mut list = [0; 32];
        rows.iter().for_each(|row| list[row / 8] |= 1 << (row % 8));
        list
    }

    fn civ(civ: u8) -> Self {
        About {
            civ: Some(civ),
            ..Self::default()
        }
    }

    fn advance(row: i32) -> Self {
        About {
            advance: u8::try_from(row).ok(),
            ..Self::default()
        }
    }
}

/// A question of the talk by its box in `Game.txt`, and the gold it names (0 for none).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Question {
    pub key: &'static str,
    pub gold: i32,
    pub about: About,
}

/// A box of the talk, and the answer if it asked for one.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Said {
    pub key: &'static str,
    pub gold: i32,
    pub about: About,
    pub yes: Option<bool>,
}

/// A talk is due, for units of the two that stand side by side or what else [`Cause`] says.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Meeting {
    pub person: u8,
    pub civ: u8,
    pub cause: Cause,
}

/// An attack of a computer civ's unit on a person's.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Blow {
    pub civ: u8,
    /// The attacker's type.
    pub kind: u8,
    pub rival: u8,
    pub at: (u16, u16),
    pub won: bool,
}

/// Who draws and who answers.
pub(crate) struct Table<'a> {
    /// A number from the first to the second, both counted; `rand()` is 0 to 0x7fff.
    pub draw: &'a mut dyn FnMut(i32, i32) -> i32,
    /// `None`: not answered yet.
    pub answer: &'a mut dyn FnMut(Question) -> Option<bool>,
    /// The index of a choice; `None`: not answered yet, and `open` keeps the choices.
    pub choose: &'a mut dyn FnMut(Question, &[AudienceChoice]) -> Option<usize>,
    pub open: Option<Vec<AudienceChoice>>,
    pub said: Vec<Said>,
}

/// The routine's own words, `0x5f4640` and after.
#[derive(Debug, Clone, Default)]
struct Situation {
    /// `0x5f4648`: how much the civ has to fear.
    fear: i32,
    /// `0x5f4674`: the tribute it could ask for.
    price: i32,
    /// `0x5f4654`: it means war; `0x5f4698` as first weighed.
    war: bool,
    meant_war: bool,
    /// `0x5f46a4`: 0 yielding, 1, 2 for a threat.
    firmness: u8,
    /// `0x5f4670`: its attitude, as this talk goes.
    mood: i32,
    /// `0x5f4678`: the person leads by far.
    leads: bool,
    /// `0x5f4684`: a wonder of the person's keeps it from war.
    held_back: bool,
    /// `0x5f4650`: cities it founded that are the person's.
    lost: i32,
    /// `0x5f4644`: it keeps no treaty with such a person.
    breaks: bool,
    /// `0x5f468c`, `0x5f4688`: a person may be first in space, and the civ ranks above this one.
    race: bool,
    ahead: bool,
    /// `0x5f4690`: its soldiers stand before an empty city.
    gates: bool,
    /// `0x5f469c`: what speaks against a war.
    doubts: i32,
    /// `0x5f4660`: its enemy the person has no war with; `0x5f4658` and `0x5f465c`: the strongest and the weakest
    /// it has fought. -1 for none.
    third: i32,
    foe: i32,
    prey: i32,
}

struct Parley<'w, 't, 'a> {
    w: &'w mut WorldState,
    rules: &'w Rules,
    person: u8,
    civ: u8,
    table: &'t mut Table<'a>,
    s: Situation,
    /// `0x5d016c`: the situation has been looked at before.
    again: bool,
    /// `0x5d0180` and `0x5d0184`: the emissary has been at the door, and came in.
    door: Option<bool>,
    /// `0x5f4680`, `0x5f4668`: the advances of the person's the civ wants most; `0x5f46a0`: the one of its own the
    /// person would. -1 for none; older games have none.
    wanted: i32,
    other: i32,
    offered: i32,
    /// `[ebp+0x18]`: the person began the talk.
    began: bool,
    /// `0x5f4664`: the turn of their last talk; `0x5f4694`: there was a cease-fire as this one began.
    since: i32,
    ceased: bool,
}

type Talk<T> = Result<T, Question>;

/// `0x454716`: 0 for worship to 8 for hate.
fn degree(mood: i32) -> i32 {
    match mood {
        ..0 => 0,
        0..=10 => 1,
        11..=25 => 2,
        26..=38 => 3,
        39..=61 => 4,
        62..=74 => 5,
        75..=89 => 6,
        90..=99 => 7,
        _ => 8,
    }
}

/// `0x566a30`: at least `low`, then at most `high`, which wins.
fn within(value: i32, low: i32, high: i32) -> i32 {
    value.max(low).min(high)
}

/// `0x44b6ed`: what a sum of gold is worth in liking.
fn favour(mut gold: i32) -> i32 {
    let (mut worth, mut each, mut step) = (0, 10, 50);
    while gold > 0 {
        worth += within(gold, 0, step) / each;
        each += 5;
        gold -= step;
        step = 100;
    }
    worth
}

impl WorldState {
    fn towards(&self, a: u8, b: u8) -> u32 {
        self.diplomacy[usize::from(a)][usize::from(b)]
    }

    /// The civ's strength in attack and defence (`0x5f6916`) and its nuclear missiles, from its last pass.
    fn might(&self, civ: u8) -> (i32, i32) {
        self.native_ai.as_ref().map_or((0, 0), |ai| {
            let t = &ai.tables[usize::from(civ)];
            (i32::from(t.attack_defence), i32::from(t.types[MISSILE]))
        })
    }

    /// The person's broken treaties less those the civ has let pass.
    fn grudge(&self, civ: u8, person: u8) -> i32 {
        let passed = self
            .native_ai
            .as_ref()
            .map_or(0, |ai| ai.plans[usize::from(civ)].pair[usize::from(person)]);
        i32::from(self.ai_state.reputation[usize::from(person)]) - i32::from(passed)
    }

    fn acquired(&self, civ: u8) -> i32 {
        i32::from(self.research[usize::from(civ)].acquired)
    }

    fn protected(&self, rules: &Rules, civ: u8) -> bool {
        self.has_active_wonder(rules, civ, GREAT_WALL)
            || self.has_active_wonder(rules, civ, UNITED_NATIONS)
    }

    /// `0x5537c9(civ)`: a person may be first in space. Without [`crate::spaceship::COMPUTERS_SHIPS`] no ship counts, so
    /// nobody is ahead of a person who knows Space Flight.
    pub(crate) fn fears_the_space_race(&self, rules: &Rules, civ: u8) -> bool {
        if self.computers_have_ships() {
            return self.fears_a_ship(rules, civ);
        }
        self.game_flags & BLOODLUST == 0
            && self.research_settings.flags & NO_SPACE_RACE == 0
            && self.difficulty != 0
            && !self.is_human(civ)
            && (1..8).any(|k| self.is_human(k) && self.knows_advance_native(k, SPACE_FLIGHT))
    }

    /// `0x444a61(civ, 20)`: the Eiffel Tower, which a scenario without a Senate leaves out as well.
    pub(crate) fn holds_eiffel(&self, rules: &Rules, civ: u8) -> bool {
        !self.no_senate_here() && self.has_active_wonder(rules, civ, EIFFEL_TOWER)
    }

    /// `0x46e354..0x46e6c8`, after the ranking at a round's close: against a person who leads by far the civs stand
    /// together ([`TOTAL_WAR`]). Those that fear for their treaties mark them as ending, the others like the
    /// person a little less each round. `rand` is the CRT's.
    pub(crate) fn turn_against_the_leader(&mut self, rand: &mut dyn FnMut() -> i32) {
        self.research_settings.flags &= !TOTAL_WAR;
        let ships = self.computers_have_ships();
        // `0x46e3f4`: on the two highest levels, against the last person whose ship is under way before anybody else.
        let flying = (1..8).filter(|&k| {
            ships && self.difficulty >= 4 && self.is_human(k) && self.ship_launched(k)
        });
        let leader = self.power_order[7];
        let leads = self.is_human(leader)
            && self.city_counts[usize::from(leader)] > 4
            && self.might(leader).1 == 0
            && self.turn > 200
            && self.difficulty != 0;
        let Some(person) = flying.max().or(leads.then_some(leader)) else {
            return;
        };
        let p = usize::from(person);
        self.research_settings.flags |= TOTAL_WAR;
        let wars = (1..8)
            .filter(|&k| self.towards(person, k) & WAR != 0)
            .count() as i32;
        for civ in 1..8u8 {
            let c = usize::from(civ);
            let word = self.towards(civ, person);
            if self.ai_state.alive_mask >> civ & 1 == 0
                || self.is_human(civ)
                || self.city_counts[c] < 2
                || i32::from(self.ai_state.reputation[p]) <= 3 + 3 * wars
                    && word & WRONGED == 0
                    && !self.space_race()
            {
                continue;
            }
            // One with a ship of its own under way has no use for a treaty.
            let own = ships && self.ship_launched(civ);
            if word & ALLIANCE != 0 {
                if own && self.difficulty > 3 {
                    self.diplomacy[c][p] |= ENDING;
                }
            } else if word & (CEASE_FIRE | PEACE) != 0 {
                if rand() & 31 <= i32::from(self.difficulty) || own {
                    self.diplomacy[c][p] |= ENDING;
                }
            } else {
                self.attitude_change(c, p, 1);
                self.diplomacy[c][p] |= CONTACT;
            }
        }
    }

    /// [`Self::turn_against_the_leader`] in a game of the policy with a person in it.
    pub(crate) fn after_the_ranking(&mut self) {
        if self.human_mask == 0 {
            return;
        }
        let Some(ai) = &self.native_ai else {
            return;
        };
        let mut rng = ai.rng.clone();
        self.turn_against_the_leader(&mut || rng.next_between(0, 0x7fff));
        if let Some(ai) = &mut self.native_ai {
            ai.rng = rng;
        }
    }

    fn no_senate_here(&self) -> bool {
        self.research_settings.flags & SCENARIO != 0
            && self.ai_state.scenario_flags.unwrap_or(0) & NO_SENATE != 0
    }

    /// `0x52a90e..0x52b29f`: how the civ's attitude towards the person changes in its turn, beginning from what the
    /// person's troops near its cities weigh ([`troops`]).
    pub(crate) fn drift_of_attitude(&mut self, rules: &Rules, civ: u8, person: u8, weight: i32) {
        let (c, p) = (usize::from(civ), usize::from(person));
        let word = self.towards(civ, person);
        let allied = word & ALLIANCE != 0;
        let ((mine, own_missiles), (theirs, missiles)) = (self.might(civ), self.might(person));
        let (aggression, civilized) = self.leader_temper(rules, c);
        let expansion = self.leader_expansion(rules, c);
        let (known, taught) = (self.acquired(civ), self.acquired(person));
        let mut change = weight;
        let (mut foes, mut wiser, mut besieged) = (0, 0, 0);
        for k in 1..8u8 {
            wiser += i32::from(self.acquired(k) > taught);
            foes += i32::from(self.ai_hostile(c, usize::from(k)));
            if self.towards(k, person) & WAR != 0 {
                besieged += 1 + i32::from(self.might(k).0 > theirs);
            }
        }
        if allied {
            if foes != 0 {
                if aggression < 1 || foes > 1 {
                    change -= (foes - aggression - 1).max(1);
                }
            } else {
                change += i32::from(self.treasury[p] > self.treasury[c]);
                change += i32::from(taught > known && self.difficulty != 0);
                change -= i32::from(taught < known);
                change += (theirs - mine).signum();
            }
            change += i32::from(known + 8 < taught);
        }
        change -= if word & PEACE != 0 { 2 } else { 0 };
        change -= i32::from(word & WAR == 0);
        let ranks = self.ai_state.power_ranks.map(i32::from);
        if self.turn > 200 && ranks[p] < 7 {
            let mut behind = if self.space_race() { 1 } else { 7 - ranks[p] };
            if self.turn < 400 {
                behind = (behind + 1) >> 1;
            }
            change -= behind;
        }
        let resented = self.grudge(civ, person) > besieged || word & WRONGED != 0;
        if ranks[p] == 7 && self.city_counts[p] >= 4 && self.turn > 200 && self.difficulty != 0 {
            let envy = i32::from(self.difficulty) / 3 + 1;
            change += if resented { envy } else { envy >> 1 };
        }
        if missiles != 0 {
            change -= 1;
            change -= i32::from(own_missiles == 0 && change > 0);
        }
        change += (3 * aggression + 2 * expansion).max(-2);
        let ahead = ranks[p] - ranks[c];
        change += if ahead >= 0 && allied {
            ahead
        } else {
            ahead / 2
        };
        if self.research_settings.flags & TOTAL_WAR == 0 || !resented {
            change -= i32::from(4 * mine < theirs);
            change -= i32::from(2 * mine < theirs);
            change -= i32::from(3 * mine / 2 < theirs);
        }
        if !allied {
            change += i32::from(theirs < mine);
            change += i32::from(2 * theirs < mine);
        }
        if self.protected(rules, person) {
            change = if change > 0 { change >> 1 } else { change - 1 };
        }
        change += i32::from(wiser == 0);
        if taught > known {
            change += 1 - civilized;
        }
        if word & WAR != 0 {
            change = change.max(0);
        }
        change += i32::from(self.holds_eiffel(rules, civ));
        if self.holds_eiffel(rules, person) {
            change = if change > 0 { change / 2 } else { change } - 1;
            change -= i32::from(change >= 0);
        }
        if word & CONTACT != 0 {
            self.attitude_change(c, p, change);
        }
    }

    /// Whether a person is to be spoken to before anything else happens.
    pub(crate) fn talk_is_due(&self) -> bool {
        self.native_ai
            .as_ref()
            .is_some_and(|ai| !ai.waiting.is_empty())
    }

    pub(super) fn await_window(&mut self, person: u8, civ: u8) {
        self.await_talk(person, civ, Cause::Meeting);
    }

    fn await_talk(&mut self, person: u8, civ: u8, cause: Cause) {
        if self.is_anothers(civ) {
            return;
        }
        if let Some(ai) = &mut self.native_ai {
            let meeting = Meeting { person, civ, cause };
            if !ai.waiting.contains(&meeting) {
                ai.waiting.push(meeting);
            }
        }
    }

    /// The talk of a meeting (`0x526ea2`) with the answers given so far, and the marks the meeting leaves: all
    /// that was said, and the question if one is open. The world is then of no use any more.
    pub(crate) fn open_window(
        &mut self,
        rules: &Rules,
        meeting: Meeting,
        answers: &[Answer],
    ) -> (Vec<Said>, Option<Question>, Option<Vec<AudienceChoice>>) {
        let Meeting { person, civ, cause } = meeting;
        let Some(ai) = &mut self.native_ai else {
            return (Vec::new(), None, None);
        };
        ai.waiting.retain(|&m| m != meeting);
        let mut rng = ai.rng.clone();
        // In older games allies do not talk.
        let silent = self.towards(civ, person) & ALLIANCE != 0 && !self.talks_whole();
        if !self.civ_alive(civ) || silent {
            return (Vec::new(), None, None);
        }
        // `0x45049b`: the scenario may forbid the person to address the civ, though not the meeting. Its scripts are asked
        // after its events (`0x450496`).
        let hook = crate::scripts::Hook::Negotiation {
            talker: person,
            listener: civ,
        };
        let addressed = matches!(cause, Cause::Meeting | Cause::Audience);
        if addressed && (self.barred(person, civ) || !self.scripts_would_allow(hook)) {
            // Nobody is sent then (`0x4279fc`).
            if cause == Cause::Meeting {
                self.meet_after_the_window(person, civ);
            }
            return (Vec::new(), None, None);
        }
        if cause == Cause::Audience {
            // `0x427a76`: before the emissary is sent.
            self.treaty_set(person, civ, MET | CONTACT);
        }
        // An answer of the other kind is none.
        let answers = std::cell::RefCell::new(answers.iter().copied());
        let mut table = Table {
            draw: &mut |low, high| rng.next_between(low, high),
            answer: &mut |_| {
                let answer = answers.borrow_mut().next()?;
                Some(answer == Answer::Said(true))
            },
            choose: &mut |_, _| match answers.borrow_mut().next()? {
                Answer::Chosen(n) => Some(n),
                Answer::Said(_) => Some(0),
            },
            open: None,
            said: Vec::new(),
        };
        let open = match cause {
            Cause::Meeting => self.hold_talk(rules, person, civ, &mut table),
            Cause::Audience => self.hold_audience(rules, person, civ, &mut table),
            Cause::Demand => self.hold_demand(rules, person, civ, &mut table),
            Cause::Address { signed } => self.hold_address(rules, person, civ, signed, &mut table),
            Cause::Plea(enemy) => self.hold_plea(rules, person, civ, enemy, &mut table),
        }
        .err();
        let (said, choices) = (table.said, table.open);
        if let Some(ai) = &mut self.native_ai {
            ai.rng = rng;
        }
        if cause == Cause::Meeting {
            self.meet_after_the_window(person, civ);
        }
        (said, open, choices)
    }

    /// The person sends an emissary to `civ`.
    pub(crate) fn await_audience(&mut self, person: u8, civ: u8) {
        self.await_talk(person, civ, Cause::Audience);
    }

    fn meet_after_the_window(&mut self, person: u8, civ: u8) {
        if self.towards(person, civ) & CONTACT == 0 {
            self.treaty_set(person, civ, FIRST_CONTACT);
        }
        self.treaty_set(person, civ, MET | CONTACT);
    }

    /// Keep for the person's news that `civ` struck at units on a tile.
    pub(super) fn tell_of_blow(
        &mut self,
        civ: u8,
        kind: u8,
        rival: u8,
        at: (u16, u16),
        result: &OrderResult,
    ) {
        let won = match *result {
            OrderResult::Attacked { won } => won,
            OrderResult::MissileStrike { intercepted } => !intercepted,
            _ => return,
        };
        if let Some(ai) = &mut self.native_ai {
            ai.blows.push(Blow {
                civ,
                kind,
                rival,
                at,
                won,
            });
        }
    }

    pub(super) fn tell_of_deed(&mut self, civ: u8, city: usize, deed: Detail) {
        if let Some(ai) = &mut self.native_ai {
            ai.deeds.push((civ, city, deed));
        }
    }

    /// The counters and stamps `0x44af04` and `0x44ab7d` write ([`WorldState::treaty_break`]), which only this
    /// block keeps.
    pub(crate) fn note_broken_treaties(&mut self, steps: &[String]) {
        let Some(ai) = &mut self.native_ai else {
            return;
        };
        for step in steps {
            let mut parts = step.split(':');
            let key = parts.next();
            let mut number = || parts.next().and_then(|v| v.parse::<i16>().ok());
            let (Some(a), Some(b), Some(value)) = (number(), number(), number()) else {
                continue;
            };
            let plans = &mut ai.plans[a as usize & 7];
            match key {
                Some("count") => {
                    let pair = &mut plans.pair[b as usize & 7];
                    *pair = pair.wrapping_add(value as i8);
                }
                Some("stamp") => plans.stamps[b as usize & 7] = value,
                _ => {}
            }
        }
    }

    /// The line of `@ATTITUDES` for how `civ` likes the person, as the Foreign Minister says it (`0x42754d`): weighed on a
    /// copy, for the weighing leaves marks. `None` under a policy without moods, and for a
    /// civ that another policy plays: it goes by none.
    pub(crate) fn mood_towards(&self, rules: &Rules, civ: u8, person: u8) -> Option<u8> {
        self.native_ai.as_ref()?;
        if self.is_human(civ) || self.is_anothers(civ) {
            return None;
        }
        let mut copy = self.clone();
        let mut table = Table {
            draw: &mut |low, _| low,
            answer: &mut |_| None,
            choose: &mut |_, _| None,
            open: None,
            said: Vec::new(),
        };
        let mut talk = Parley::between(&mut copy, rules, person, civ, &mut table);
        talk.weigh(false);
        Some(degree(talk.s.mood) as u8)
    }

    /// `0x450421(person, civ)`: the talk. `Err` when a question has no answer yet; the world is then of no
    /// use any more.
    pub(crate) fn hold_talk(
        &mut self,
        rules: &Rules,
        person: u8,
        civ: u8,
        table: &mut Table,
    ) -> Result<(), Question> {
        Parley::between(self, rules, person, civ, table).hold()
    }

    /// The same talk, begun by the person: at its end one says what one wants ([`audience`]).
    pub(crate) fn hold_audience(
        &mut self,
        rules: &Rules,
        person: u8,
        civ: u8,
        table: &mut Table,
    ) -> Result<(), Question> {
        let mut talk = Parley::between(self, rules, person, civ, table);
        talk.began = true;
        talk.hold()
    }
}

/// The advance that opens the space race (`0x60771e`).
const SPACE_FLIGHT: usize = 76;

impl<'w, 't, 'a> Parley<'w, 't, 'a> {
    fn between(
        w: &'w mut WorldState,
        rules: &'w Rules,
        person: u8,
        civ: u8,
        table: &'t mut Table<'a>,
    ) -> Self {
        Parley {
            w,
            rules,
            person,
            civ,
            table,
            s: Situation::default(),
            again: false,
            door: None,
            wanted: -1,
            other: -1,
            offered: -1,
            began: false,
            since: -1,
            ceased: false,
        }
    }
}

impl Parley<'_, '_, '_> {
    fn word(&self) -> u32 {
        self.w.towards(self.civ, self.person)
    }

    fn answer_word(&self) -> u32 {
        self.w.towards(self.person, self.civ)
    }

    fn set(&mut self, bits: u32) {
        self.w.treaty_set(self.civ, self.person, bits);
    }

    fn clear(&mut self, bits: u32) {
        self.w.treaty_clear(self.civ, self.person, bits);
    }

    fn plans(&mut self) -> &mut super::NativeAi {
        self.w.native_ai.as_mut().expect("a policy that talks")
    }

    fn patience(&mut self) -> &mut i8 {
        let civ = usize::from(self.civ);
        &mut self.plans().patience[civ]
    }

    fn stamp(&mut self, turn: i32) {
        let (person, civ) = (usize::from(self.person), usize::from(self.civ));
        self.plans().plans[person].stamps[civ] = turn as i16;
    }

    fn turn(&self) -> i32 {
        i32::from(self.w.turn)
    }

    fn grudge(&self) -> i32 {
        self.w.grudge(self.civ, self.person)
    }

    fn holds(&self, civ: u8, wonder: usize) -> bool {
        self.w.has_active_wonder(self.rules, civ, wonder)
    }

    fn say(&mut self, key: &'static str) {
        self.say_about(key, About::default());
    }

    fn ask(&mut self, key: &'static str, gold: i32) -> Talk<bool> {
        self.ask_about(key, gold, About::default())
    }

    fn ask_about(&mut self, key: &'static str, gold: i32, about: About) -> Talk<bool> {
        let question = Question { key, gold, about };
        let yes = (self.table.answer)(question).ok_or(question)?;
        self.table.said.push(Said {
            key,
            gold,
            about,
            yes: Some(yes),
        });
        Ok(yes)
    }

    fn rand(&mut self) -> i32 {
        (self.table.draw)(0, 0x7fff)
    }

    fn pay(&mut self, from: u8, to: u8, gold: i32) {
        self.w.treasury[usize::from(from)] -= gold;
        self.w.treasury[usize::from(to)] += gold;
    }

    /// `0x449032`: the emissary asks to be received, once in a talk. The first after the civ has nuclear missiles
    /// comes in without asking; a meeting's talk has looked at them before, so this is a demand's or a plea's.
    fn received(&mut self) -> Talk<bool> {
        if let Some(received) = self.door {
            return Ok(received);
        }
        let armed = self.w.might(self.civ).1 != 0 && self.word() & NUCLEAR == 0;
        self.weigh(false);
        let received = if armed {
            self.say("EMISSARYFORCE");
            true
        } else {
            self.ask("EMISSARY", 0)?
        };
        self.door = Some(received);
        if received {
            self.speaks_of_missiles();
        }
        Ok(received)
    }

    /// `0x448cee`.
    fn speaks_of_missiles(&mut self) {
        let (missiles, own) = (self.w.might(self.person).1, self.w.might(self.civ).1);
        if missiles != 0 && self.answer_word() & (NUCLEAR | PEACE) != NUCLEAR {
            self.say(if own == 0 { "YOURNUKES1" } else { "YOURNUKES2" });
            self.w.diplomacy[usize::from(self.person)][usize::from(self.civ)] |= NUCLEAR;
        }
    }

    /// `0x4471cb`: how much talk the civ stands.
    fn endurance(&self) -> i32 {
        let word = self.word();
        if word & WAR != 0 {
            return 2;
        }
        2 + i32::from(self.s.mood < 25) - i32::from(self.s.mood > 60)
            + i32::from(self.w.holds_eiffel(self.rules, self.person))
            + i32::from(word & PEACE != 0)
            + if word & ALLIANCE != 0 { 2 } else { 0 }
    }

    /// `0x44729b`: the situation between the two. `first`: at the talk's start, where a civ under a Senate of
    /// its own may give up the war it means or its government.
    fn weigh(&mut self, first: bool) {
        let (person, civ) = (self.person, self.civ);
        let (p, c) = (usize::from(person), usize::from(civ));
        let turn = self.turn();
        let difficulty = i32::from(self.w.difficulty);
        let ranks = self.w.ai_state.power_ranks.map(i32::from);
        let gold = self.w.treasury[p];
        let reputation = i32::from(self.w.ai_state.reputation[p]);
        let ((mine, own_missiles), (theirs, missiles)) = (self.w.might(civ), self.w.might(person));
        let leading = ranks[p] == 7 && self.w.city_counts[p] > 4;
        let mut s = Situation {
            firmness: 1,
            breaks: self.s.breaks,
            ..Situation::default()
        };
        self.weigh_landmasses(&mut s, ranks);
        if self.holds(civ, MARCO_POLO) {
            s.price += s.price / 4;
        }
        s.leads =
            leading && self.w.city_counts[c] > 1 && missiles == 0 && difficulty != 0 && turn > 200;
        s.mood = i32::from(self.w.ai_state.attitudes[c][p]);
        let wronged = self.word() & WRONGED != 0;
        if (s.leads || wronged && 3 * mine > theirs) && missiles == 0 {
            s.price = within(s.price, 2 * ranks[c], 9999);
            if !s.war {
                s.price = within(s.price, 0, gold / 50 / (8 - ranks[c]));
            }
            (s.war, s.fear) = (true, 0);
            s.mood = s.mood.max(75);
        }
        // `0x447330`: on the two highest levels a person's ship under way is enough, whatever else is.
        let flying = self.w.computers_have_ships()
            && difficulty >= 4
            && (1..8).any(|k| self.w.is_human(k) && self.w.ship_launched(k));
        let race = flying || self.w.fears_the_space_race(self.rules, civ);
        (s.race, s.ahead) = (race, ranks[c] > ranks[p]);
        s.war |= s.race && s.ahead;
        if own_missiles != 0 {
            self.w.diplomacy[c][p] |= NUCLEAR;
            if missiles == 0 {
                s.war = true;
                s.price = within(s.price, 100, 9999);
            }
        }
        // `0x447a30..0x447a4e` and four places after it: an ally is neither feared nor threatened.
        let ally = self.word() & ALLIANCE != 0;
        if missiles != 0 && !ally {
            if own_missiles == 0 {
                s.fear = ((reputation >> 1) + 1).max(4);
            } else {
                s.price = own_missiles * (s.price / 2) / missiles;
            }
        }
        s.fear /= 1 + (reputation - 1) / 2;
        let word = self.word();
        s.mood -= if ally { 25 } else { 0 };
        s.mood += if word & WAR != 0 { 25 } else { 0 };
        if reputation != 0 {
            s.mood += 5 * (self.grudge() - 1);
        }
        if s.mood <= 25 {
            s.price /= 2;
            s.war = false;
        } else if degree(s.mood) <= 3 {
            s.price = 2 * s.price / 3;
        } else if s.mood >= 75 {
            s.price = 3 * s.price / 2;
            s.war = true;
        }
        s.war |= word & REVENGE != 0;
        let idle = self.w.game_flags & BLOODLUST != 0 && self.w.science_rates[c] == 0;
        s.war |= idle;
        if s.fear != 0 {
            (s.war, s.firmness) = (false, 0);
        }
        if self.w.protected(self.rules, person) {
            s.leads = false;
            (s.held_back, s.war) = (s.war, false);
            s.mood -= 10;
            self.clear(AGENDA);
        }
        s.price += reputation * s.price / 2;
        let word = self.word();
        if word & WRONGED != 0 {
            s.price *= 2;
        } else if word & AGENDA != 0 {
            s.price /= 4;
        }
        s.gates = self.stands_at_the_gates();
        if s.gates {
            s.price *= 2;
        }
        s.price = 50 * within((difficulty + 1) * s.price / 32, 0, 20);
        if gold < s.price && 2 * gold > s.price && gold >= 50 {
            s.price = 50 * (gold / 50);
        }
        if s.price == 0 || 3 * mine < theirs {
            s.war = false;
        }
        if s.war {
            s.firmness = 2;
        } else if ally {
            s.firmness = 0;
        }
        s.meant_war = s.war;
        let doubts = self.doubts(&mut s, idle);
        s.doubts = doubts;
        if i32::from(self.w.ai_hostile(c, p)) < doubts
            && !s.leads
            && self.word() & (REVENGE | ALLIANCE) == 0
        {
            s.war = false;
            if (turn + i32::from(civ) + i32::from(person)) & 0x20 != 0 {
                s.price = 0;
            }
        }
        let cities = self.w.cities.iter();
        s.lost = cities
            .filter(|k| k.city_id != 0 && k.map_id == 0)
            .filter(|k| k.original_owner == civ && k.owner & 15 == u16::from(person))
            .count() as i32;
        self.judge_the_person(&mut s, race && difficulty > 2);
        self.friends_and_foes(&mut s);
        if first
            && s.war
            && i32::from(*self.patience()) < self.endurance_at(s.mood)
            && self.w.governments[c] >= REPUBLIC
            && self.word() & (ASKED | ALLIANCE) == 0
            && !self.w.no_senate_here()
        {
            if 2 * mine < 3 * theirs && !s.leads && self.word() & WRONGED == 0 {
                s.war = false;
            } else {
                self.fall_of_government();
            }
        }
        if s.fear == 0 {
            s.mood = s.mood.max(1);
        }
        let at_war = self.answer_word() & WAR != 0;
        if !at_war {
            s.mood = s.mood.min(99);
        }
        if s.firmness == 0 || ally {
            s.mood = s.mood.min(74);
        }
        if at_war {
            s.mood = s.mood.max(26);
        }
        self.s = s;
    }

    fn endurance_at(&mut self, mood: i32) -> i32 {
        let before = std::mem::replace(&mut self.s.mood, mood);
        let endurance = self.endurance();
        self.s.mood = before;
        endurance
    }

    /// `0x447402..0x44772d`: who could beat whom on which landmass.
    fn weigh_landmasses(&self, s: &mut Situation, ranks: [i32; 8]) {
        let Some(ai) = &self.w.native_ai else {
            return;
        };
        let (p, c) = (usize::from(self.person), usize::from(self.civ));
        let foes = (1..8)
            .filter(|&k| self.w.towards(self.person, k) & WAR != 0)
            .count() as i32;
        let dread = if self.w.difficulty == 0 { 4 } else { 2 };
        // Late in the game a small foothold does not count for one.
        let settled = self.turn() > 200 - 50 * foes && ranks[p] < 7 && ranks[c] < 7;
        // A civ of several cities does not fear for one alone.
        let outpost = i32::from(self.w.city_counts[c] > 1);
        for land in 1..256 {
            let of = |civ: usize| {
                let t = &ai.tables[civ];
                (
                    i32::from(self.w.ai_state.city_landmasses[civ][land]),
                    i32::from(t.military[land]),
                    i32::from(t.strength[land]),
                )
            };
            let ((homes, army, strength), (abroad, rivals, threat)) = (of(c), of(p));
            if homes > outpost && army < threat {
                s.fear += threat * dread / (army + 1);
                continue;
            }
            s.war |= army != 0 && rivals != 0;
            s.price += if abroad != 0 {
                if homes > 1 || settled {
                    strength - threat
                } else {
                    strength
                }
            } else if homes != 0 {
                (army - threat) / 2
            } else {
                (strength - threat) / 4
            };
        }
    }

    /// `0x447e14..0x447f53`: a soldier of the civ's within two squares of an empty city of the person's.
    fn stands_at_the_gates(&self) -> bool {
        let w = &self.w;
        let (width, flat) = (w.logical_width(), !w.wraps());
        let units = || w.units.iter().filter(|u| u.id != 0);
        w.cities
            .iter()
            .filter(|k| k.city_id != 0 && k.map_id == 0 && k.owner & 15 == u16::from(self.person))
            .filter(|k| !units().any(|u| (u.x, u.y) == (k.x, k.y)))
            .any(|k| {
                units().filter(|u| u.owner == self.civ).any(|u| {
                    let at = [u.x, u.y, k.x, k.y].map(i32::from);
                    diamond_distance(width, flat, at[0], at[1], at[2], at[3]) <= 2
                })
            })
    }

    /// `0x448113..0x44860b`: what speaks against a war, its other foes above all.
    fn doubts(&mut self, s: &mut Situation, idle: bool) -> i32 {
        let (person, civ) = (self.person, self.civ);
        let (p, c) = (usize::from(person), usize::from(civ));
        let ranks = self.w.ai_state.power_ranks;
        let mine = self.w.might(civ).0;
        let mut doubts = if self.word() & WRONGED != 0 { -2 } else { 0 };
        doubts -= i32::from(idle);
        let reputation = i32::from(self.w.ai_state.reputation[p]);
        if reputation != 0 {
            doubts -= (reputation - 1) / 2;
        }
        let mut avengers = false;
        (s.third, s.foe, s.prey) = (-1, -1, -1);
        let (mut most, mut least) = (0, 9999);
        for k in (1..8).filter(|&k| k != person && k != civ) {
            let word = self.w.towards(civ, k);
            let ally = self.w.towards(k, person);
            if word & ALLIANCE != 0 {
                doubts -= i32::from(ranks[p] > ranks[c]);
                if ranks[p] == 7
                    && self.w.city_counts[p] > 4
                    && self.w.turn > 200
                    && self.w.difficulty != 0
                    && ally & CONTACT != 0
                {
                    if s.fear != 0 {
                        s.fear = within(s.fear - 4, 0, 99);
                    } else if ally & WAR != 0 && !self.w.protected(self.rules, person) {
                        s.war = true;
                    }
                }
            }
            avengers |= word & REVENGE != 0;
            if self.w.ai_hostile(c, usize::from(k)) {
                let other = self.w.might(k).0;
                doubts += i32::from(4 * other > mine) + i32::from(other > mine);
                if self.w.towards(person, k) & (CONTACT | WAR) == CONTACT {
                    s.third = k.into();
                }
                if word & (WAR | FOUGHT) == WAR | FOUGHT {
                    if other > most {
                        (most, s.foe) = (other, k.into());
                    }
                    if other < least {
                        (least, s.prey) = (other, k.into());
                    }
                }
            }
        }
        if !avengers {
            self.clear(COALITION);
        }
        doubts -= self.w.leader_temper(self.rules, c).0;
        doubts - i32::from(mine > self.w.might(person).0)
    }

    /// `0x448750..0x448972`: whether it keeps treaties with this person at all.
    fn judge_the_person(&mut self, s: &mut Situation, race: bool) {
        let (mine, theirs) = (self.w.might(self.civ).0, self.w.might(self.person).0);
        let word = self.word();
        let grudge = self.grudge();
        let wronged = word & WRONGED != 0;
        if !self.again || grudge > 6 {
            s.breaks = (word & WAR == 0 || s.lost > 4)
                && word & ALLIANCE == 0
                && (s.war || race || s.held_back && grudge > 6 && wronged)
                && (theirs > mine || wronged || grudge > 6);
        }
        if s.breaks {
            (s.war, s.firmness) = (false, 0);
            s.mood = s.mood.min(30);
        }
    }

    /// `0x448977..0x448a42`: a scenario with the option [`STAGED`] settles whom its sixth and its third
    /// civ mean war with.
    fn friends_and_foes(&self, s: &mut Situation) {
        if !self.w.staged(STAGED) {
            return;
        }
        s.war = match (self.civ, self.person) {
            // An ally is turned on, and otherwise the seventh is judged as anybody is.
            (6, 7) => s.war || self.word() & ALLIANCE != 0,
            (6, 3) | (3, 1 | 6) => true,
            (6, _) => false,
            _ => s.war,
        };
    }

    /// [`WorldState::government_falls`] with the talk's own die.
    fn fall_of_government(&mut self) {
        let roll = self.rand();
        self.w
            .government_falls(self.rules, self.civ, self.person, roll);
    }

    /// `0x5250c8`: the Senate signs against the person's word.
    fn senate_overrules(&self) -> bool {
        let p = usize::from(self.person);
        let government = self.w.governments[p];
        if government < REPUBLIC || self.w.no_senate_here() {
            return false;
        }
        let mut hawks = if self.word() & OFFENDED != 0 { 25 } else { 0 };
        if self.holds(self.person, UNITED_NATIONS) {
            hawks = 50;
        }
        hawks += 15 * i32::from(self.w.ai_state.reputation[usize::from(self.civ)]);
        let die = self.w.native_ai.as_ref().map_or(0, |ai| ai.senate[p]);
        i32::from(die) >= within(hawks, 0, 75)
            && (government >= DEMOCRACY || self.w.ai_state.civ_flags[p] & DOVES != 0)
    }

    /// `0x450064`: the Senate stands behind a war that goes on.
    fn resolution(&mut self) {
        if self.w.governments[usize::from(self.person)] >= REPUBLIC && !self.w.no_senate_here() {
            self.say(if self.holds(self.person, UNITED_NATIONS) {
                "CONTINUEUN"
            } else {
                "CONTINUEHAWKS"
            });
        }
    }

    fn by_wonder(&self, civ: u8, wall: &'static str, nations: &'static str) -> &'static str {
        if self.holds(civ, GREAT_WALL) {
            wall
        } else {
            nations
        }
    }

    fn declare_war(&mut self, key: &'static str) {
        let (c, p) = (usize::from(self.civ), usize::from(self.person));
        self.set(WAR);
        let attitude = &mut self.w.ai_state.attitudes[c][p];
        *attitude = (*attitude).max(75);
        self.say(key);
        self.stamp(self.turn());
    }

    /// Whether the refused civ thinks of money, and how much it can give (`0x4526be`, `0x452f12`).
    fn second_thought(&mut self) -> Option<i32> {
        let mut odds = self.grudge() + 1;
        if self.word() & WRONGED != 0 {
            odds *= 2;
        }
        if odds > 1 && self.rand() % odds != 0 {
            return None;
        }
        let purse = self.w.treasury[usize::from(self.civ)] / 50;
        let gold = 50 * within(2 * self.s.fear - 4, 0, purse);
        Some(if self.w.protected(self.rules, self.civ) {
            gold / 2
        } else {
            gold
        })
    }

    fn sign(&mut self, bit: u32, key: &'static str) {
        let (c, p) = (usize::from(self.civ), usize::from(self.person));
        self.set(SIGNED | bit);
        if bit == CEASE_FIRE {
            self.clear(GAVE_ADVANCE);
        } else {
            *self.patience() = 0;
        }
        let attitude = &mut self.w.ai_state.attitudes[c][p];
        *attitude = (*attitude).min(50);
        self.weigh(false);
        self.stamp(self.turn());
        self.say(key);
        if bit == CEASE_FIRE {
            for row in &mut self.w.diplomacy[1..8] {
                row[p] &= !REVENGE;
            }
        }
    }

    /// `0x4505db..0x45075d`: what is left of its patience.
    fn recall_the_last_time(&mut self) {
        let patience = self.patience();
        *patience = (*patience).max(0);
        if self.answer_word() & REVENGE != 0 {
            *self.patience() = self.endurance() as i8;
        }
        if self.answer_word() & AGENDA != 0 {
            *self.patience() = 0;
            self.clear(WAR_IS_NEW);
        } else if self.w.computers_have_ships()
            && self.w.difficulty >= 4
            && self.word() & WAR != 0
            && self.w.ship_launched(self.civ)
            && self.w.ship_launched(self.person)
            && self.w.ship(self.civ).arrival > self.w.ship(self.person).arrival
        {
            // The person's ship will be there first.
            self.set(WAR_IS_NEW);
        }
    }

    /// `0x45078a..0x45090a`: whether it hears a person's envoy at all.
    fn lets_the_envoy_in(&mut self) -> bool {
        let new_war = self.word() & WAR_IS_NEW != 0;
        let tired =
            i32::from(*self.patience()) >= self.endurance() && self.answer_word() & SPOKEN != 0;
        if new_war || tired {
            self.say(if !new_war && self.allied() {
                "OUTAHEREALLY"
            } else {
                "OUTAHERE"
            });
            return false;
        }
        self.door = Some(true);
        self.speaks_of_missiles();
        true
    }

    fn hold(mut self) -> Talk<()> {
        let since = self.w.native_ai.as_ref().map_or(-1, |ai| {
            ai.plans[usize::from(self.person)].stamps[usize::from(self.civ)]
        });
        if !self.began {
            *self.patience() = 0;
        }
        self.since = i32::from(since);
        self.weigh(true);
        self.again = true;
        let ceased = self.word() & CEASE_FIRE != 0;
        self.ceased = ceased;
        let stranger = self.word() & CONTACT == 0;
        if self.began {
            self.recall_the_last_time();
            if !self.lets_the_envoy_in() {
                self.part(
                    Left {
                        goodbye: true,
                        ..Left::default()
                    },
                    ceased,
                );
                return Ok(());
            }
        } else {
            self.stamp(self.turn());
            self.clear(GAVE_ADVANCE | CEASE_FIRE);
        }
        self.set(SPOKEN);
        let mut asked = self.word() & ASKED != 0;
        self.clear(ASKED);
        // `0x450972..0x450a22`: between these civs nothing is asked for.
        if self.w.staged(STAGED) {
            let pair = (self.civ.min(self.person), self.civ.max(self.person));
            if pair == (3, 6) {
                self.s.price = 0;
            }
            if matches!(pair, (1, 3) | (3, 6)) {
                (asked, self.s.third) = (false, 0);
            }
        }
        let whole = self.w.talks_whole();
        if whole {
            self.advances()?;
        }
        let left = self.talk(i32::from(since), stranger, asked, ceased, whole)?;
        self.part(left, ceased);
        Ok(())
    }

    /// `0x450a49..0x453fce`, up to the person's menu.
    fn talk(
        &mut self,
        since: i32,
        stranger: bool,
        asked: bool,
        ceased: bool,
        whole: bool,
    ) -> Talk<Left> {
        let person = self.person;
        let mut left = Left {
            asked,
            ..Left::default()
        };
        if !self.s.war && !self.began && self.word() & (CEASE_FIRE | PEACE) != 0 && self.s.fear > 2
        {
            return Ok(left);
        }
        let mut deal = Bargain::default();
        if whole {
            self.third_party(&mut deal, ceased)?;
        }
        // `0x450fa3..0x450ff2`: nor by the sixth civ of the seventh, its ally.
        if self.w.staged(STAGED)
            && (self.civ, person) == (6, 7)
            && self.answer_word() & ALLIANCE != 0
        {
            (self.s.price, self.wanted, deal.more) = (0, -1, true);
        }
        deal.paid |= self.tribute(ceased, deal.more)?;
        if whole {
            self.take_advance(&mut deal, ceased)?;
            if self.alliance_over(deal.paid)? {
                return Ok(left);
            }
        }
        let paid = deal.paid;
        left.asked = asked && self.s.war;
        self.s.war &= !left.asked;
        if stranger
            && !paid
            && self.s.price == NAMED
            && !self.s.war
            && degree(self.s.mood) > if self.s.meant_war { 2 } else { 4 }
            && !self.w.protected(self.rules, person)
            && 6 - (self.rand() & 1) > i32::from(self.w.governments[usize::from(self.civ)])
        {
            self.s.war = true;
        }
        if self.s.war {
            self.threaten(since)?;
            return Ok(left);
        }
        if self.s.held_back && !self.allied() && self.received()? {
            let key = self.by_wonder(person, "ACCURSEDWALL", "ACCURSEDUN");
            self.say(key);
        }
        let (mut overruled, mut offered) = (false, false);
        if whole {
            offered = self.offer_alliance(deal.broke)?;
        }
        if self.word() & WAR != 0 && self.received()? {
            let mut refused = !self.ask(
                if paid {
                    "GRANTCEASE"
                } else if self.s.held_back || left.asked {
                    "WALLCEASE"
                } else {
                    "PROPOSECEASE"
                },
                0,
            )?;
            if refused {
                if self.w.protected(self.rules, self.civ) {
                    let key = self.by_wonder(self.civ, "WALLOVERCEASE", "UNOVERCEASE");
                    self.say(key);
                    refused = false;
                } else if self.senate_overrules() {
                    self.say("OVERRULECEASE");
                    refused = false;
                } else {
                    self.resolution();
                }
                overruled = !refused;
            }
            if refused {
                if let Some(gold) = self.second_thought() {
                    if whole && self.give_advance()? {
                        (refused, left.paid) = (false, true);
                    }
                    if refused && gold != 0 && self.ask("GIVECASH", gold)? {
                        self.pay(self.civ, person, gold);
                        (refused, left.paid) = (false, true);
                    }
                    if refused && whole && self.grovel()? {
                        (refused, left.paid) = (false, true);
                    }
                }
                if !refused {
                    // `0x452aa6`.
                    self.since = self.turn();
                }
            }
            if refused {
                self.say("CONTINUEWAR");
                self.stamp(self.turn());
                return Ok(left);
            }
            offered = true;
            self.sign(CEASE_FIRE, "CEASEFIRE");
            if self.grudge() > 6 {
                self.say("WORTHLESS");
            }
        }
        if self.word() & PEACE == 0 && self.wants_peace(paid || stranger) && self.received()? {
            offered = true;
            self.offer_peace(overruled, &mut left)?;
        }
        if self.door.is_none() {
            let word = self.word();
            if word & PEACE != 0 || self.s.fear == 0 && word & WAR == 0 && word & CONTACT != 0 {
                return Ok(left);
            }
        }
        if self.grudge() > 6 && self.word() & WRONGED != 0 {
            let allies = (1..8).any(|k| self.w.towards(self.civ, k) & ALLIANCE != 0);
            let stronger = self.w.might(self.civ).0 > self.w.might(person).0;
            self.s.breaks |= allies || self.s.leads || stronger;
        }
        if stranger {
            self.received()?;
        }
        if self.door != Some(true) {
            if !self.s.breaks {
                self.sent_away();
            }
            return Ok(left);
        }
        self.greet(offered, paid);
        self.please_withdraw();
        if whole {
            self.news_of_the_war();
        }
        left.goodbye = if self.began {
            self.menu()?
        } else {
            // The menu is answered "goodbye".
            let patience = self.patience();
            *patience = (*patience).max(0);
            true
        };
        Ok(left)
    }

    /// `0x451144..0x4514cb`: gold instead of a war. Whether it was paid.
    /// An ally asks when it wants `more` for the alliance, and for no more than half of what there is, or 100.
    fn tribute(&mut self, ceased: bool, more: bool) -> Talk<bool> {
        let (person, civ) = (self.person, self.civ);
        let gold = self.s.price;
        if gold <= 0
            || self.s.firmness != 2 && !more
            || self.w.treasury[usize::from(person)] < gold
            || !self.received()?
        {
            return Ok(false);
        }
        // The door had another look at the situation.
        let ally = self.allied();
        if ally {
            let half = self.w.treasury[usize::from(person)] / 2;
            self.s.price = self.s.price.min(half.max(100));
        }
        let gold = self.s.price;
        let mut manner = (self.table.draw)(0, 3);
        if manner == 3 && self.w.might(civ).0 < self.w.might(person).0 {
            manner = 2;
        }
        let key = if ally {
            "TRIBUTE9"
        } else if self.decadent() {
            "TRIBUTE8"
        } else {
            ["TRIBUTE0", "TRIBUTE1", "TRIBUTE1", "TRIBUTE3"][manner as usize]
        };
        let paid = self.ask(key, gold)?;
        if paid {
            self.pay(person, civ, gold);
            self.s.war = false;
            self.calm();
            let worth = favour(gold);
            self.w
                .attitude_change(usize::from(civ), usize::from(person), -worth);
            self.s.mood -= worth;
            if ceased {
                self.set(CEASE_FIRE);
            }
        }
        self.s.price = NAMED;
        Ok(paid)
    }

    /// `0x450ff2..0x451144`: the person has an industry or a philosophy the civ envies.
    fn decadent(&self) -> bool {
        let knows = |civ, advance| self.w.knows_advance_native(civ, advance);
        let either = |civ, [a, b]: [usize; 2]| knows(civ, a) || knows(civ, b);
        let envies = [[53, 0], [17, 81], [35, 35]]
            .into_iter()
            .find(|&pair| either(self.person, pair))
            .is_some_and(|pair| !either(self.civ, pair));
        envies
            && !(self.w.acquired(self.civ) >= self.w.acquired(self.person) && knows(self.civ, 17))
    }

    /// `0x451b83..0x451ee0`: the civ means war, and declares it, or bides its time.
    fn threaten(&mut self, since: i32) -> Talk<()> {
        let word = self.word();
        let hostile = self
            .w
            .ai_hostile(usize::from(self.civ), usize::from(self.person));
        let provoked =
            self.s.price > 50 && (word & PEACE != 0 || !hostile && since > 0 && word & AGENDA == 0);
        if provoked {
            self.received()?;
            let key = ["PROVOKE0", "PROVOKE1", "PROVOKE2"][(self.table.draw)(0, 2) as usize];
            self.declare_war(key);
        } else if self.s.price == NAMED {
            self.declare_war("REJECT0");
        } else if since < 0 || word & AGENDA != 0 || self.began {
            self.received()?;
            self.declare_war("RID0");
        }
        Ok(())
    }

    /// `0x452ba7..0x452d83`.
    fn wants_peace(&self, new: bool) -> bool {
        let (mine, theirs) = (self.w.might(self.civ).0, self.w.might(self.person).0);
        let mut liking = 3;
        liking -= i32::from(2 * theirs < mine) + i32::from(3 * theirs / 2 < mine);
        liking += i32::from(mine < theirs) + i32::from(2 * mine < theirs);
        self.s.held_back
            || new && self.word() & CEASE_FIRE == 0
            || (self.s.fear != 0 || degree(self.s.mood) <= liking)
                && !self.s.leads
                && self.grudge() + self.s.lost < self.s.fear + 4
    }

    /// `0x452da9..0x4530ed`.
    fn offer_peace(&mut self, overruled: bool, left: &mut Left) -> Talk<()> {
        let mut refused = !self.ask("PROPOSEPEACE", 0)?;
        if refused {
            // Whoever was overruled a moment ago is not always again.
            let civ = self.civ;
            if self.w.protected(self.rules, civ) && (!overruled || self.rand() & 1 != 0) {
                let key = self.by_wonder(civ, "WALLOVERPEACE", "UNOVERPEACE");
                self.say(key);
                refused = false;
            } else if self.senate_overrules() && (!overruled || self.rand() & 1 != 0) {
                self.say("OVERRULEPEACE");
                refused = false;
            } else if self.word() & SIGNED == 0 {
                self.resolution();
            }
        }
        if refused {
            if let Some(gold) = self.second_thought() {
                if gold != 0 && self.ask("CASHFORPEACE", gold)? {
                    self.pay(self.civ, self.person, gold);
                    (refused, left.paid) = (false, true);
                }
            }
        }
        if refused {
            self.say("NOPEACE");
        } else {
            self.sign(PEACE, "TREATY");
        }
        Ok(())
    }

    /// `0x4532f4..0x4535c2`: nobody spoke to the emissary, and the treaty is signed all the same if a wonder of
    /// the civ's or the Senate will have it.
    fn sent_away(&mut self) {
        let keys = if self.w.protected(self.rules, self.civ) {
            if self.word() & PEACE != 0 {
                return;
            }
            [
                self.by_wonder(self.civ, "WALLOVERPEACE", "UNOVERPEACE"),
                self.by_wonder(self.civ, "WALLOVERCEASE", "UNOVERCEASE"),
            ]
        } else if self.senate_overrules() {
            ["SENATEPEACE", "SENATECEASE"]
        } else {
            self.resolution();
            return;
        };
        if self.word() & PEACE == 0 && self.s.fear != 0 {
            self.say(keys[0]);
            self.set(PEACE);
            self.stamp(self.turn() + TALK_AGAIN);
        }
        if self.word() & WAR != 0 {
            self.say(keys[1]);
            self.set(CEASE_FIRE);
            self.stamp(self.turn());
        }
    }

    /// `0x4535e9..0x453b6f`.
    fn greet(&mut self, offered: bool, paid: bool) {
        let word = self.word();
        let sour = self.s.price == NAMED && !paid;
        if !offered && !sour && self.began {
            let fresh = *self.patience() <= 1;
            self.say(match (fresh, word) {
                (true, w) if w & ALLIANCE != 0 => "HOWDYALLY",
                (true, w) if w & PEACE != 0 => "HOWDYPEACE",
                (true, _) => "HOWDY",
                (false, w) if w & ALLIANCE != 0 => "DOODYALLY",
                (false, _) => "DOODY",
            });
            return;
        }
        if offered && self.began && word & (WRONGED | REVENGE) != 0 {
            return;
        }
        if !offered {
            self.say(match (sour, word) {
                (true, w) if w & ALLIANCE != 0 => "ATTITUDEALLY",
                (false, w) if w & ALLIANCE != 0 => "WELCOMEALLY",
                (true, w) if w & (CEASE_FIRE | PEACE) != 0 => "ATTITUDEPEACE",
                (true, _) => "ATTITUDE",
                (false, w) if w & PEACE != 0 => "WELCOMEPEACE",
                (false, _) => "WELCOME",
            });
            return;
        }
        // The one the person betrayed most.
        let p = usize::from(self.person);
        let pairs = self.plans().plans[p].pair;
        let mut betrayed: Option<usize> = None;
        for k in (1..8u8).filter(|&k| k != self.person && k != self.civ) {
            let least = betrayed.map_or(-1, |b| pairs[b]);
            if self.w.towards(self.civ, k) & WAR == 0 && pairs[usize::from(k)] <= least {
                betrayed = Some(usize::from(k));
            }
        }
        if let Some(k) = betrayed {
            self.plans().plans[p].pair[k] += 1;
            let bigger = self.w.might(self.civ).0 > self.w.might(self.person).0;
            self.say(if bigger {
                "NOTORIOUSBIG"
            } else {
                "NOTORIOUSSMALL"
            });
        }
    }

    /// `0x453fce..0x45425e`: the end of every talk.
    fn part(&mut self, left: Left, ceased: bool) {
        let (p, c) = (usize::from(self.person), usize::from(self.civ));
        self.clear(AGENDA);
        if self.s.breaks && self.answer_word() & (WAR | ALLIANCE) == 0 {
            self.w.diplomacy[c][p] |= ENDING;
        } else {
            self.w.diplomacy[c][p] &= !ENDING;
        }
        let endurance = self.endurance() + i32::from(left.asked);
        let patience = self.patience();
        if !left.goodbye {
            *patience += 1;
        }
        if left.paid || left.asked {
            *patience = (*patience).max(endurance as i8);
        }
        if ceased
            && self.word() & CEASE_FIRE == 0
            && self.answer_word() & (WAR | PEACE | ALLIANCE) == 0
        {
            self.say("CEASEEXPIRE");
        }
        if self.w.difficulty == 0
            && self.word() & WAR == 0
            && self.answer_word() & EMBASSY == 0
            && !self.holds(self.person, UNITED_NATIONS)
            && !self.holds(self.person, MARCO_POLO)
            && self.w.knows_advance_native(self.civ, WRITING)
        {
            self.w.diplomacy[p][c] |= EMBASSY;
            self.say("AMBASSADORS");
        }
    }
}

const WRITING: usize = 88;

/// How the talk ended.
#[derive(Debug, Clone, Copy, Default)]
struct Left {
    /// The person had asked for it, and the civ held its war back for that.
    asked: bool,
    /// It paid for a treaty.
    paid: bool,
    goodbye: bool,
}

impl WorldState {
    /// `0x528781(civ, 1)`: a Republic or Democracy that wants a war it may not have, or strikes a `person` it has a
    /// treaty with, changes its government. `roll` is the `rand()` it begins with.
    pub(crate) fn government_falls(&mut self, rules: &Rules, civ: u8, person: u8, roll: i32) {
        let c = usize::from(civ);
        let mut last = 5 - u8::from(roll % 3 != 0);
        let behind = self.acquired(person) - self.acquired(civ);
        let far = self.research_settings.flags & TOTAL_WAR != 0 && self.ai_state.power_ranks[c] < 6;
        let now = self.governments[c];
        let ai = self.native_ai.as_mut().expect("a policy that talks");
        let liked = &mut ai.passes[c].liked;
        if far && behind > 6 {
            liked[6] = -2;
        }
        if far && behind > 8 {
            liked[5] = -1;
        }
        let liked = *liked;
        if liked[0] > 0 {
            last = if now > 5 { 3 } else { 1 };
        }
        let mut best = (-999, 1);
        for g in self.eligible_governments(rules, civ) {
            if g <= last && liked[usize::from(g)] >= best.0 {
                best = (liked[usize::from(g)], g);
            }
        }
        self.change_computer_government(rules, civ, best.1, person);
    }
}

#[cfg(test)]
mod tests;
