//! Playing together with a program that knows the scenario ([`crate::programs`], `docs/play/together.md`): it runs beside the
//! client ([`link`]) and hears of the game what the seat's protocol says ([`crate::seat::voice`]). Each of its orders is a
//! proposal until the person says yes. The person can play by hand at any moment and give the word back; the program then
//! begins its day anew. Every game of a scenario is recorded, with a program or without ([`keeper`]).
//!
//! What is taken is given to the game in the program's own words, by the same code as in the program's own games
//! ([`crate::seat::order`]).
use super::*;
use crate::programs::{self, Program};
use crate::seat::{self, standard::Adviser, voice::Voice, Asked};
use engine::player::OrderResult;
use link::{Heard, Link};
use serde_json::{json, Value};
use std::collections::{BTreeMap, BTreeSet};
use std::time::{Duration, Instant};

mod draw;
mod keeper;
mod link;
mod plan;
mod plan_draw;
mod play;
#[cfg(test)]
mod tests;
mod words;

pub(super) use draw::Ask;
pub(super) use keeper::{Keeper, Stops};
use plan::{Drafting, Plan, Verdict, View};
pub(super) use play::Span;
pub(super) use words::Matter;
use words::{Sort, Words};

/// A program that says nothing for so long has lost its way.
const PATIENCE: Duration = Duration::from_secs(60);
/// A city in danger is no news again before so many turns without.
const CALM: i16 = 5;
/// So long may one tick work for a program that plays on.
const WORK: Duration = Duration::from_millis(40);
const MOMENT: Duration = Duration::from_millis(15);
/// A key that is pressed as a proposal comes was not meant for it.
const SEEN: Duration = Duration::from_millis(150);
const PLAN_WAITS: &str =
    "The plan of the day waits, and nothing of it is done. Shift+L brings it back.";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Mode {
    /// Each order waits for a word.
    Asks,
    /// It plays until something matters.
    PlaysOn,
    /// The person plays; the program waits.
    ByHand,
}

/// What the program is to hear once the others have moved and nothing is asked any more.
enum Due {
    Nothing,
    /// The board, for a day that begins or begins anew.
    Turn,
    /// What came of its order.
    Result(Value, Option<OrderResult>),
}

struct Proposal {
    number: u64,
    order: Value,
    /// It answers this.
    asked: Option<Asked>,
    words: Words,
    /// Where it stood as it was proposed, for the record.
    about: serde_json::Map<String, Value>,
    since: Instant,
}

impl Proposal {
    fn ends_the_turn(&self) -> bool {
        self.order["action"] == "end_turn"
    }

    fn sort(&self) -> Option<Sort> {
        Sort::of(&self.order, self.asked.as_ref()).filter(|_| self.words.may_pass())
    }
}

pub(super) struct Together {
    program: &'static Program,
    link: Link,
    voice: Voice,
    /// The game's own AI, for a program that is led by it; and as it was when the day of that turn began, for a day that begins again.
    adviser: Adviser,
    dawn: (Option<i16>, Adviser),
    /// The turn in which it was last said that the standard AI orders what has no reason.
    led: Option<i16>,
    mode: Mode,
    due: Due,
    told: Vec<Value>,
    /// The question that the program has been given and has yet to answer.
    asked: Option<Asked>,
    waiting: Option<Proposal>,
    /// What waits is not asked: it is shown for the time of the pace and then done.
    auto: bool,
    /// It has not even been shown: something else still stands there.
    untold: bool,
    /// How long it has had the word and said nothing, counted by ticks: while a box stands open nobody listens.
    silent: Duration,
    ticked: Instant,
    patience: Duration,
    /// How often it had to begin anew; until it has said so for the last time, what comes is of no use any more.
    begun: u64,
    stale: bool,
    /// Foreign units seen before, by slot, owner and kind.
    known: BTreeSet<(usize, u8, u8)>,
    /// The unit whose way has been taken with its first step, for this turn.
    going: Option<Entity>,
    /// The sorts of orders that the person has let pass for the rest of a turn, and that turn.
    today: BTreeSet<(i16, Sort)>,
    /// The same, ended by a No or an order by hand, until it is told.
    ended: BTreeSet<(i16, Sort)>,
    /// How far it goes while it plays on.
    span: Span,
    /// Since when a box stands open that only tells something: while it plays on such a box closes by itself.
    boxed: Option<Instant>,
    /// When the person has moved the map last.
    looked: Option<Instant>,
    /// The turn whose talks the person has left to it.
    talks: Option<i16>,
    /// The cities that have been in danger, by slot, and on which turn last.
    danger: BTreeMap<usize, i16>,
    /// Why it has stopped playing on.
    stopped: Option<String>,
    /// Its day on a copy, as long as that goes on, and the list that came of it.
    drafting: Option<Box<Drafting>>,
    plan: Option<Plan>,
    /// The turn for which the list has been made by itself: once.
    listed: Option<i16>,
    /// The cities that the person has taken over for good, by slot.
    mine: BTreeSet<usize>,
}

/// What a click or a key does here.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Do {
    Switch,
    Off,
    Yes,
    /// To this one, and to all others of its sort for the rest of the turn.
    YesToAll,
    No,
    ByHand,
    GoOn,
    /// The switch: the program plays by itself, or the person does.
    Autoplay,
    /// The box about it, and its rows.
    Configure,
    Far(Span),
    Usual,
    Great(super::options::GreatNews),
    /// The box behind "More".
    More,
    Remark,
    Stop(Matter),
    WholeWay,
    /// Whether each turn begins with the plan of the day.
    ListFirst,
    /// No building is ever sold.
    NeverSell,
    /// The city that is looked at in the list is the person's from now on, or the program's again.
    LeaveCity,
    SaveRecord,
    /// The plan of the day: the one that waits out of sight, or a new one.
    Plan,
    /// Out of sight, or a narrow strip and back: nothing is done, and the program waits.
    Close,
    Strip,
    Ticked,
    /// The rest of it, without showing each step.
    AtOnce,
    /// Without the list: each order is asked.
    OneByOne,
}

/// The boxes of this part.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Sheet {
    Remark,
    Configure,
    More,
}

impl Client {
    /// The program that can sit beside the person in the running game: the one that knows the scenario, or the standard AI.
    pub(super) fn program_here(&self) -> Option<&'static Program> {
        if self.watching() {
            return None;
        }
        let l = self.loaded.as_ref()?;
        let session = &l.session;
        let knows = session.scenario_origin().and_then(|origin| {
            let which = programs::Which::of(&origin.path, l.resources.known_by);
            programs::beside(which, session.glance().observation.civ)
        });
        let knows = knows.or_else(|| {
            let (program, other) = programs::for_a_new_game(
                session.new_game()?,
                session.policy().id(),
                session.glance().observation.civ,
            )?;
            other.is_empty().then_some(program)
        });
        knows.or_else(|| session.standard(false).is_ok().then(programs::standard))
    }

    /// A program sits beside the person and has the word: it proposes, or plays on.
    pub(super) fn program_leads(&self) -> bool {
        self.together
            .as_ref()
            .is_some_and(|t| t.mode != Mode::ByHand)
    }

    /// Ticks are needed for it: it has something to do, or something is expected of it.
    pub(super) fn program_ticks(&self) -> bool {
        let Some(t) = &self.together else {
            return false;
        };
        if t.mode == Mode::PlaysOn && self.box_that_tells() {
            return true;
        }
        let human = self.glance().is_some_and(|v| v.phase != Phase::Opponents);
        human
            && (t.waiting.is_none() || t.auto)
            && t.mode != Mode::ByHand
            && !self.plan_waits()
            && self.modal.is_none()
            && !self.city_open
            && self.menu.is_none()
    }

    /// The program plays its side, and the person looks on.
    pub(super) fn look_on_as_it_plays(&mut self) {
        if let Some(t) = &mut self.together {
            (t.span, t.mode) = (Span::Always, Mode::PlaysOn);
        }
        if let (Some(k), Some(l)) = (&mut self.keeper, &self.loaded) {
            k.record.plays_on(&l.session, "watched");
        }
        self.status = "The program plays, and you look on. Any key or click stops it.".into();
    }

    /// A box that only tells something and asks nothing.
    fn box_that_tells(&self) -> bool {
        let asked = self.glance().is_none_or(|v| v.decision.is_some());
        let over = (self.loaded.as_ref()).is_none_or(|l| l.session.deadline().is_some());
        let own = matches!(self.modal, Some(Modal::Together(_)));
        self.modal.is_some() && !own && !asked && !over && self.long_move().is_none()
    }

    /// While the program plays on such a box goes after a time to read it.
    fn turn_the_page(&mut self) -> bool {
        let tells = self.box_that_tells();
        let read = self.reading_time();
        let plays = |t: &&mut Box<Together>| t.mode == Mode::PlaysOn;
        let Some(t) = self.together.as_mut().filter(plays) else {
            return false;
        };
        if !tells {
            t.boxed = None;
            return false;
        }
        let since = *t.boxed.get_or_insert_with(Instant::now);
        if since.elapsed() >= read {
            t.boxed = None;
            if let Err(why) = self.action(Action::Cancel) {
                self.status = why;
            }
        }
        true
    }

    pub(super) fn program_plays_on(&self) -> bool {
        (self.together.as_ref()).is_some_and(|t| t.mode == Mode::PlaysOn)
    }

    /// It makes its plan of the day.
    fn program_drafts(&self) -> bool {
        (self.together.as_ref()).is_some_and(|t| t.drafting.is_some())
    }

    /// Milliseconds until it is worth asking again whether it has said something.
    pub(super) fn program_wait(&self) -> u32 {
        let thinks = |t: &Together| matches!(t.due, Due::Nothing) || t.asked.is_some();
        let waits = self.program_ticks()
            && !self.program_drafts()
            && self.together.as_deref().is_some_and(thinks);
        if self.together.as_ref().is_some_and(|t| t.auto) {
            self.teller_wait()
        } else if waits {
            30
        } else {
            0
        }
    }

    /// Seats the program beside the person.
    pub(super) fn program_on(&mut self) -> Result<(), String> {
        let program = self
            .program_here()
            .ok_or("No program knows this side of this game")?;
        let l = self.loaded.as_ref().ok_or("Start a game first")?;
        let civ = l.session.glance().observation.civ;
        let origin = l.session.scenario_origin();
        let mut voice = match (origin, l.scenario_snapshot.as_deref()) {
            (Some(origin), Some(bytes)) => Voice::new(&l.resources, &origin.path, bytes, civ)?,
            _ => Voice::of_a_world(&l.resources, &l.city_styles, civ),
        };
        let paid = paid_today(&l.session);
        let path = origin.map(|o| &o.path);
        let new_seed = l.session.new_game().map_or(1, |c| c.gameplay_seed.into());
        let seed = origin.map_or(new_seed, |o| o.seed);
        let game = json!({"scenario": path, "civ": civ, "seed": seed, "paid": paid});
        let link = Link::start(&program.module, &game)
            .map_err(|why| format!("{} cannot play: {why}.", capital(&program.name)))?;
        link.say(&voice.hello(&l.session));
        // On a black map its advice is not to give away what lies there. A scenario is known to all, and the games that were
        // counted were played with the whole board.
        let blind = origin.is_none() && l.session.standard(true).is_ok();
        if let Some(k) = &mut self.keeper {
            k.record.person(&l.session);
            k.record.program_on(&l.session, &program.id);
        }
        self.sit_down(program, link, voice);
        if let Some(t) = self.together.as_mut().filter(|_| blind) {
            t.adviser = Adviser::of_the_seat();
            t.dawn.1 = t.adviser.clone();
        }
        self.status = format!("{} plays with you.", capital(&program.name));
        if let Some(more) = self.what_it_sees().filter(|_| program.is_standard()) {
            self.status += &format!(" {more}");
        }
        Ok(())
    }

    /// What the standard AI knows in the running game, for the switch.
    pub(super) fn what_it_sees(&self) -> Option<&'static str> {
        let l = self.loaded.as_ref()?;
        self.program_here().filter(|p| p.is_standard())?;
        let scenario = l.session.scenario_origin().is_some();
        let blind = match &self.together {
            Some(t) => t.adviser.sees_as_the_seat(),
            None => !scenario && l.session.standard(true).is_ok(),
        };
        Some(match (scenario, blind) {
            (_, true) => "It sees only what you see.",
            (true, _) => "It sees the whole board, as the computer's sides do.",
            (false, _) => {
                "It sees the whole board: in a game with scripts it cannot be kept from that."
            }
        })
    }

    fn sit_down(&mut self, program: &'static Program, link: Link, voice: Voice) {
        self.together = Some(Box::new(Together {
            program,
            link,
            voice,
            adviser: Adviser::default(),
            dawn: Default::default(),
            led: None,
            mode: Mode::Asks,
            due: Due::Turn,
            told: Vec::new(),
            asked: None,
            waiting: None,
            silent: Duration::ZERO,
            ticked: Instant::now(),
            patience: PATIENCE,
            begun: 0,
            stale: false,
            known: BTreeSet::new(),
            going: None,
            today: BTreeSet::new(),
            ended: BTreeSet::new(),
            stopped: None,
            span: self.stops.span,
            boxed: None,
            looked: None,
            auto: false,
            untold: false,
            talks: None,
            danger: BTreeMap::new(),
            drafting: None,
            plan: None,
            listed: None,
            mine: BTreeSet::new(),
        }));
        self.look_out();
        self.know_the_dangers();
    }

    pub(super) fn program_off(&mut self, why: String) {
        if self.together.take().is_some() {
            self.status = why;
            // A question that the program was to answer is the person's now.
            if self.modal.is_none() {
                self.required();
            }
        }
    }

    /// It has crashed, or hangs: a sentence, and the game goes on by hand.
    fn program_fails(&mut self, why: &str) {
        let Some(t) = &self.together else { return };
        let name = capital(&t.program.name);
        let key = "J starts it again.";
        self.program_off(format!(
            "{name} {why}. The game goes on, and you play by hand. {key}"
        ));
        self.open(Modal::Notice {
            title: "Playing together",
            lines: event_lines(&self.status.clone()),
        });
    }

    /// What is done by keys and buttons.
    pub(super) fn together_does(&mut self, what: Do) -> Result<(), String> {
        match what {
            Do::Switch => match self.together.as_ref().map(|t| t.mode) {
                None => self.program_on(),
                Some(Mode::ByHand) => self.together_does(Do::GoOn),
                Some(_) => self.together_does(Do::ByHand),
            },
            Do::Off => {
                self.modal = None;
                self.refuse("by hand");
                self.program_off("You play alone.".into());
                Ok(())
            }
            Do::Yes => self.say_yes(),
            Do::YesToAll => {
                let turn = self.turn_now();
                if let Some(t) = &mut self.together {
                    let seen = t.waiting.as_ref().filter(|p| p.since.elapsed() >= SEEN);
                    let sort = seen.and_then(Proposal::sort);
                    t.today.extend(sort.map(|sort| (turn, sort)));
                }
                self.say_yes()
            }
            Do::No => self.say_no(),
            Do::ByHand => {
                self.by_hand();
                self.status = "You play. J gives the word back to the program.".into();
                Ok(())
            }
            Do::GoOn => {
                self.go_on(Mode::Asks);
                Ok(())
            }
            Do::Autoplay if self.program_plays_on() => {
                self.i_play();
                Ok(())
            }
            Do::Autoplay => self.let_it_play(self.stops.span),
            Do::Far(span) => {
                self.stops.span = span;
                if let Some(t) = &mut self.together {
                    t.span = span;
                }
                self.keep_stops();
                Ok(())
            }
            Do::Usual => {
                self.stops.usual();
                self.keep_stops();
                Ok(())
            }
            Do::Great(how) => {
                self.options.set_great(how);
                self.options.save(&self.saves)
            }
            Do::Remark | Do::Configure | Do::More => {
                if self.loaded.is_none() {
                    return Err("Start a game first".into());
                }
                if what == Do::Remark && self.keeper.is_none() {
                    return Err("Only a game of a scenario is recorded".into());
                }
                self.open(Modal::Together(match what {
                    Do::Remark => Sheet::Remark,
                    Do::More => Sheet::More,
                    _ => Sheet::Configure,
                }));
                Ok(())
            }
            Do::Stop(matter) => {
                self.stops.flip(matter);
                self.keep_stops();
                Ok(())
            }
            Do::WholeWay => {
                self.stops.whole_way = !self.stops.whole_way;
                self.keep_stops();
                Ok(())
            }
            Do::ListFirst => {
                self.stops.list_first = !self.stops.list_first;
                self.keep_stops();
                Ok(())
            }
            Do::NeverSell => {
                self.stops.never_sell = !self.stops.never_sell;
                self.keep_stops();
                Ok(())
            }
            Do::LeaveCity => {
                self.modal = None;
                self.leave_the_city();
                Ok(())
            }
            Do::SaveRecord => self.save_record(),
            Do::Close => {
                self.show_the_plan(View::Away);
                Ok(())
            }
            Do::Strip => {
                self.show_the_plan(View::Strip);
                Ok(())
            }
            Do::Plan if self.plan_waits() && !self.plan_in_full() => {
                self.show_the_plan(View::Full);
                Ok(())
            }
            Do::Plan => {
                if self.together.is_none() {
                    self.program_on()?;
                }
                // What stands there now is void: the plan has it again.
                self.refuse("a plan instead");
                match self.draft_the_day() {
                    true => Ok(()),
                    false => Err("There can be no plan just now: something is asked first".into()),
                }
            }
            Do::Ticked => {
                self.do_the_plan();
                Ok(())
            }
            Do::AtOnce => {
                if let Some(plan) = self.together.as_mut().and_then(|t| t.plan.as_mut()) {
                    plan.quick = true;
                }
                self.status = "The program does the rest of the plan at once.".into();
                Ok(())
            }
            Do::OneByOne => {
                self.plan_away();
                self.go_on(Mode::Asks);
                self.status = "The program asks before each order.".into();
                Ok(())
            }
        }
    }

    /// The keys of this part on the map; `None` leaves the key to the others.
    pub(super) fn together_key(&mut self, key: &str) -> Option<Result<(), String>> {
        if !self.map_surface() || self.watching() {
            return None;
        }
        if self.recorder_key(key) {
            return Some(Ok(()));
        }
        if key == "Escape" && self.program_plays_on() {
            return Some(self.together_does(Do::Autoplay));
        }
        let here = self.together.is_some() || self.program_here().is_some();
        // Letters of a search come before all that letters mean otherwise.
        if self.plan_typing() && self.plan_types(key) {
            return Some(Ok(()));
        }
        match key {
            "j" if here => return Some(self.together_does(Do::Switch)),
            "Shift+j" if here => return Some(self.together_does(Do::Autoplay)),
            "Shift+l" if here => return Some(self.together_does(Do::Plan)),
            "y" if self.keeper.is_some() => return Some(self.together_does(Do::Remark)),
            _ => {}
        }
        if self.plan_open() {
            if self.plan_types(key) {
                return Some(Ok(()));
            }
            match key {
                "Enter" if !self.tabbed => return Some(self.together_does(Do::Ticked)),
                "Escape" if !self.moving => return Some(self.together_does(Do::Close)),
                _ if self.plan_key(key) => return Some(Ok(())),
                _ => {}
            }
        }
        if self.plan_waits() {
            match key {
                // A unit in hand is put down first.
                "Escape" if self.moving => return None,
                "Enter" | "Escape" if !self.tabbed && !self.plan_open() => {
                    self.status = PLAN_WAITS.into();
                    return Some(Ok(()));
                }
                _ => {}
            }
        }
        let t = self.together.as_ref()?;
        let waits = t.waiting.is_some() && !t.auto;
        match key {
            // Enter never ends a turn as long as a program sits here, whoever plays.
            "Enter" => {
                if self.tabbed {
                    let buttons = self.buttons();
                    let chosen = buttons.get(self.focus_button);
                    let ends = chosen.is_some_and(|b| {
                        matches!(b.action, Action::End | Action::Together(Do::Yes))
                    });
                    if chosen.is_some() && !ends {
                        return None;
                    }
                }
                Some(self.enter())
            }
            "Escape" if t.mode != Mode::ByHand => {
                if self.goto_pick.is_some() || self.paradrop_pick.is_some() {
                    return None;
                }
                Some(self.together_does(Do::ByHand))
            }
            "Shift+y" if waits => Some(self.together_does(Do::YesToAll)),
            // In a game on several maps N goes to another one, and there Shift+N is the No.
            "n" if waits && self.maps() == 1 => Some(self.together_does(Do::No)),
            "Shift+n" if waits => Some(self.together_does(Do::No)),
            // The turn's end that the program proposes, given in the usual way.
            "Ctrl+n" if self.proposes_the_end() => Some(self.take_it()),
            _ => None,
        }
    }

    fn enter(&mut self) -> Result<(), String> {
        let end = "Enter does not end the turn. Ctrl+N or the button does.";
        let Some(t) = &self.together else {
            return Ok(());
        };
        match &t.waiting {
            Some(p) if p.ends_the_turn() => self.status = end.into(),
            Some(_) => return self.together_does(Do::Yes),
            None if t.mode == Mode::ByHand => self.status = end.into(),
            None if self.plan_goes_on() => return self.together_does(Do::AtOnce),
            None if self.plan_open() => return self.together_does(Do::Ticked),
            None => {}
        }
        Ok(())
    }

    /// The program proposes to end the turn.
    pub(super) fn proposes_the_end(&self) -> bool {
        let t = self.together.as_ref();
        t.and_then(|t| t.waiting.as_ref())
            .is_some_and(Proposal::ends_the_turn)
    }

    fn say_yes(&mut self) -> Result<(), String> {
        let Some(p) = self.together.as_ref().and_then(|t| t.waiting.as_ref()) else {
            return Ok(());
        };
        if p.since.elapsed() < SEEN {
            return Ok(());
        }
        let (unit, whole) = (p.words.unit, self.stops.whole_way);
        let step = p.order["action"] == "move";
        if let Some(t) = &mut self.together {
            t.going = unit.filter(|_| whole && step);
        }
        self.take_it()
    }

    /// Gives the order that waits to the game, or the answer.
    fn take_it(&mut self) -> Result<(), String> {
        let Some(t) = &mut self.together else {
            return Ok(());
        };
        let Some(p) = t.waiting.take() else {
            return Ok(());
        };
        (t.stopped, t.auto) = (None, false);
        t.silent = Duration::ZERO;
        let given = match &p.asked {
            None => self.give(&p),
            Some(asked) => self.give_answer(&p, asked),
        };
        self.look_out_for_losses();
        given
    }

    fn give(&mut self, p: &Proposal) -> Result<(), String> {
        let v = self.whole_view().ok_or("Start a game first")?;
        let order = &p.order;
        let ends = p.ends_the_turn();
        let slot = order["unit"].as_u64().map(|n| n as usize);
        let stood = slot.and_then(|slot| self.stands_at(slot));
        let l = self.loaded.as_mut().ok_or("Start a game first")?;
        let command = seat::command(&l.session, order);
        let fighters = command.ok().and_then(|c| self.who_fights(&c, &v));
        if ends {
            // While the others move the board is between two turns, and until the next begins nothing is written.
            self.write_the_record();
        }
        let l = self.loaded.as_mut().ok_or("Start a game first")?;
        if let Some(k) = &mut self.keeper {
            k.record.person(&l.session);
        }
        let done = seat::order(&mut l.session, order);
        let Some(t) = &mut self.together else {
            return Ok(());
        };
        match done {
            Ok(done) => {
                if let Some(k) = &mut self.keeper {
                    k.record.program(&l.session, order, Some(p.number));
                }
                t.due = Due::Result(order.clone(), done.clone());
                self.hear_order(done.as_ref(), fighters);
                if let Some(slot) = slot {
                    self.has_stepped(slot, stood);
                }
                if let Some(done) = &done {
                    self.status = done.to_string();
                }
                if ends {
                    self.advancing = true;
                    self.moving = false;
                }
                self.refresh();
                self.after_a_step(slot);
                Ok(())
            }
            Err(why) => {
                // As in its own games: it hears why, and thinks of something else.
                t.link.say(&refusal(order, &why, false));
                self.status = format!("The game does not take this order: {why}.");
                self.refresh();
                Ok(())
            }
        }
    }

    /// The unit in hand is the one that has just moved, as long as it can.
    fn after_a_step(&mut self, slot: Option<usize>) {
        let Some(v) = self.whole_view() else { return };
        let unit = slot.and_then(|slot| v.units.iter().copied().find(|e| e.slot == slot));
        if unit.is_some() {
            self.active = unit;
        } else if self.active.is_some_and(|a| !v.units.contains(&a)) {
            self.active = None;
        }
    }

    fn give_answer(&mut self, p: &Proposal, asked: &Asked) -> Result<(), String> {
        let l = self.loaded.as_mut().ok_or("Start a game first")?;
        if let Some(k) = &mut self.keeper {
            k.record.person(&l.session);
        }
        let done = seat::reply(&mut l.session, asked, &p.order);
        let Some(t) = &mut self.together else {
            return Ok(());
        };
        match done {
            Ok(()) => {
                if let Some(k) = &mut self.keeper {
                    k.record.program(&l.session, &p.order, Some(p.number));
                }
            }
            // As in its own games: the reason, and the same question again.
            Err(why) => t.link.say(&json!({"type": "error", "error": why})),
        }
        self.advancing = self.glance().is_some_and(|v| v.phase == Phase::Opponents);
        self.refresh();
        Ok(())
    }

    /// The proposal that waits is not taken. Its number and order, if there was one.
    fn refuse(&mut self, how: &str) -> Option<Proposal> {
        let t = self.together.as_mut()?;
        t.going = None;
        t.ended.append(&mut t.today);
        (t.stopped, t.auto) = (None, false);
        let p = t.waiting.take()?;
        if let Some(k) = &mut self.keeper {
            k.record.refused(&p.about, p.number, &p.order, how);
        }
        Some(p)
    }

    fn say_no(&mut self) -> Result<(), String> {
        let waiting = self.together.as_ref().and_then(|t| t.waiting.as_ref());
        if waiting.is_some_and(|p| p.since.elapsed() < SEEN) {
            return Ok(());
        }
        let Some(p) = self.refuse("no") else {
            return Ok(());
        };
        if p.asked.is_some() || p.ends_the_turn() {
            // There is no third way: the person answers, or goes on with the turn.
            self.play_by_hand();
            self.status = match p.asked {
                Some(_) => "Then answer it yourself. J gives the word back to the program.",
                None => "Then go on yourself. J gives the word back to the program.",
            }
            .into();
            return Ok(());
        }
        if let Some(t) = &mut self.together {
            t.link
                .say(&refusal(&p.order, "the person has said no", true));
            t.silent = Duration::ZERO;
        }
        self.status = match p.order["unit"].is_u64() {
            true => "No. The program leaves this unit idle today. Better move it yourself.",
            false if p.order["city"].is_u64() => {
                "No. The program leaves this city as it is today. Better order something yourself."
            }
            false => "No. The program does not ask for it again today.",
        }
        .into();
        Ok(())
    }

    /// The person plays from here on.
    pub(super) fn by_hand(&mut self) {
        if self.program_leads() {
            self.refuse("by hand");
            self.play_by_hand();
        }
    }

    fn play_by_hand(&mut self) {
        if let Some(t) = &mut self.together {
            t.mode = Mode::ByHand;
            (t.plan, t.drafting) = (None, None);
            t.ended.append(&mut t.today);
            t.asked = None;
            t.told.clear();
        }
        // What the program was to answer is asked of the person.
        if self.modal.is_none() {
            self.required();
        }
        if self.modal.is_none() && self.active.is_some() && self.may_go() {
            self.moving = true;
            self.inspect = None;
        }
    }

    fn may_go(&self) -> bool {
        self.whole_view().is_some_and(|v| {
            self.active
                .is_some_and(|a| self.ready_units(&v).contains(&a))
        })
    }

    /// The program has the word again and begins its day anew: what it was about to do is void.
    fn go_on(&mut self, mode: Mode) {
        // An open box of a question goes: the program is asked first.
        let asked = self.loaded.as_ref().and_then(|l| seat::asked(&l.session));
        if asked.is_some() {
            self.modal = None;
        }
        let paid = self
            .loaded
            .as_ref()
            .map_or(Vec::new(), |l| paid_today(&l.session));
        let Some(t) = &mut self.together else { return };
        t.begun += 1;
        t.adviser = t.dawn.1.clone();
        t.link
            .say(&json!({"type": "again", "count": t.begun, "paid": paid}));
        t.stale = true;
        t.mode = mode;
        t.due = Due::Turn;
        t.asked = None;
        (t.waiting, t.auto) = (None, false);
        t.going = None;
        t.stopped = None;
        t.silent = Duration::ZERO;
        self.moving = false;
        self.look_out();
        self.know_the_dangers();
        self.status = "The program looks at the board and begins its day anew.".into();
    }

    /// After an input: orders that are not the program's are the person's, and then it is the person who plays.
    pub(super) fn heed_the_person(&mut self) {
        let Some(l) = &self.loaded else { return };
        let Some(k) = &mut self.keeper else { return };
        let ordered = l.session.given(k.record.taken_up()).flatten().any(|c| {
            !matches!(
                c,
                Command::PickUnit { .. }
                    | Command::CloseProduction { .. }
                    | Command::AskLongMoves
                    | Command::LiveUnits
                    | Command::WakeBarbarians
            )
        });
        let new: Vec<_> = l.session.given(k.record.taken_up()).collect();
        if ordered && self.plan_waits() {
            if new.contains(&Some(Command::EndTurn)) {
                self.plan_away();
                self.go_on(Mode::Asks);
            } else {
                self.plan_is_told_of(&new);
            }
        } else if ordered && self.program_leads() {
            // It comes instead of what stood there.
            self.refuse("by hand");
            if let Some(t) = &mut self.together {
                t.mode = Mode::ByHand;
                (t.plan, t.drafting) = (None, None);
                t.asked = None;
                t.told.clear();
            }
            self.status = format!("{} You play now; J gives the word back.", self.status);
        }
        let plays = self.program_plays_on();
        if let (Some(k), Some(l)) = (&mut self.keeper, &self.loaded) {
            k.record.person(&l.session);
            if !plays {
                k.record.plays_no_more(&l.session);
            }
        }
        self.keep_the_record();
        self.write_what_is_new();
    }

    /// The program answers the game's questions now, so that they open no box of their own.
    pub(super) fn program_answers(&self) -> bool {
        self.program_leads()
    }

    /// One tick for the program: tells it what has happened, hears what it wants, and takes that at once while it plays on.
    pub(super) fn together_tick(&mut self) {
        if self.turn_the_page() {
            return;
        }
        let begun = Instant::now();
        let unseen = self.pace() == teller::Pace::AT_ONCE && self.something_plays();
        let quick = unseen || (self.plan()).is_some_and(|p| p.doing && p.quick && !p.halted);
        while self.program_ticks() && (quick || !self.shows_a_move()) {
            // While orders of one kind come in a row the next is heard at once.
            let heaps = self.heap_is_open() && self.together.as_ref().is_some_and(|t| !t.auto);
            if !self.may_go_on() && !heaps {
                return;
            }
            // One step at a time, so that each can be seen.
            let more = self.program_goes();
            if quick && !unseen {
                self.show_nothing_of_it();
            }
            if !unseen && self.shows_an_order() || begun.elapsed() > WORK {
                return;
            }
            if !more {
                // While it plays on its next word is mostly there in a moment, sooner than another tick.
                // A plan is hundreds of words, and one in each picture would take a long time.
                let drafts = self.program_drafts();
                let patient = quick || drafts || self.program_plays_on();
                if !patient || begun.elapsed() > if drafts { WORK } else { MOMENT } {
                    return;
                }
                std::thread::sleep(Duration::from_millis(1));
            }
        }
    }

    /// An order has just been carried out that the map shows.
    fn shows_an_order(&self) -> bool {
        let fought = self
            .together
            .as_ref()
            .is_some_and(|t| matches!(t.due, Due::Result(_, Some(OrderResult::Attacked { .. }))));
        fought || self.has_a_step_to_show()
    }

    /// One thing between the program and the game. Whether there may be more at once.
    fn program_goes(&mut self) -> bool {
        if self.together.as_ref().is_some_and(|t| t.auto && t.untold) {
            return self.tell_what_waits();
        }
        if self.together.as_ref().is_some_and(|t| t.auto) {
            // It has been looked at.
            if let Err(why) = self.take_it() {
                self.status = why;
            }
            return true;
        }
        let (Some(l), Some(t)) = (&mut self.loaded, &mut self.together) else {
            return false;
        };
        if l.session.phase() == Phase::Opponents {
            self.advancing = true;
            return false;
        }
        // The game first: what it asks, and what has come of the last order.
        if t.asked.is_none() && !matches!(t.due, Due::Nothing) {
            let going = l.session.phase() == Phase::Human && l.session.deadline().is_none();
            if going && matches!(seat::goes_on(&mut l.session), Ok(true)) {
                return true;
            }
            t.told.extend(t.voice.news(&l.session));
            if let Some(asked) = seat::asked(&l.session).filter(|_| going) {
                let mut q = asked.said(&t.voice, &l.session);
                q["messages"] = json!(std::mem::take(&mut t.told));
                if let Some(answer) = t.adviser.answer(&l.session) {
                    q["standard"] = answer;
                }
                t.link.say(&q);
                t.asked = Some(asked);
                t.silent = Duration::ZERO;
                return true;
            }
            return self.tell_what_came();
        }
        match t.link.hear() {
            Heard::Said(said) => {
                t.ticked = Instant::now();
                self.program_says(said)
            }
            Heard::Nothing => {
                t.silent += t.ticked.elapsed().min(Duration::from_millis(250));
                t.ticked = Instant::now();
                if t.silent > t.patience {
                    let long = t.patience.as_secs();
                    self.program_fails(&format!(
                        "has said nothing for {long} seconds and was ended"
                    ));
                }
                false
            }
            Heard::Ended(why) => {
                self.program_fails(&match why.is_empty() {
                    true => "has stopped".to_string(),
                    false => format!("has stopped with an error ({why})"),
                });
                false
            }
        }
    }

    /// The last order is done, and the others have moved after a turn's end.
    fn tell_what_came(&mut self) -> bool {
        self.look_out_for_enemies();
        let (Some(l), Some(t)) = (&mut self.loaded, &mut self.together) else {
            return false;
        };
        let told = std::mem::take(&mut t.told);
        let lost = lost_in(&told);
        let over = t.voice.result_of_game(&l.session);
        match std::mem::replace(&mut t.due, Due::Nothing) {
            Due::Turn => {
                let mut state = t.voice.state(&l.session, "turn");
                state["messages"] = json!(told);
                t.link.say(&state);
            }
            Due::Result(order, done) => {
                let ends = order["action"] == "end_turn";
                t.link
                    .say(&t.voice.result(&l.session, &order, done.as_ref(), told));
                if over.is_none() && ends {
                    t.link.say(&t.voice.state(&l.session, "turn"));
                }
                if ends {
                    t.going = None;
                }
            }
            Due::Nothing => {}
        }
        t.silent = Duration::ZERO;
        let turn = l.session.glance().observation.turn;
        if t.dawn.0 != Some(turn) {
            t.dawn = (Some(turn), t.adviser.clone());
        }
        if t.plan.as_ref().is_some_and(|p| p.turn != turn) {
            t.plan = None;
        }
        if over.is_some() {
            self.together = None;
            self.status = "The game is over.".into();
            return false;
        }
        if let Some((matter, lost)) = lost {
            self.stop_for(matter, &lost);
        }
        let Some(t) = &mut self.together else {
            return false;
        };
        if self.stops.list_first && t.mode == Mode::Asks && t.listed != Some(turn) {
            t.listed = Some(turn);
            // Why it has stopped stands beside the list.
            let why = t.stopped.take();
            let drafts = self.draft_the_day();
            if let Some(t) = &mut self.together {
                t.stopped = why;
            }
            if drafts {
                return true;
            }
        }
        true
    }

    /// An order, an answer or a question of the program's.
    fn program_says(&mut self, mut said: Value) -> bool {
        // For the person alone: neither the game nor the record hears of it.
        let why = said.as_object_mut().and_then(|o| o.remove("why"));
        let mut why = words::reason(why.as_ref());
        let (Some(l), Some(t)) = (&self.loaded, &mut self.together) else {
            return false;
        };
        let action = said["action"].as_str().unwrap_or("").to_string();
        if t.stale {
            // It had said this before it heard that the person has played.
            t.stale = !(action == "begun" && said["count"] == t.begun);
            return true;
        }
        t.silent = Duration::ZERO;
        if t.drafting.is_some() {
            return self.draft_goes_on(&said, why);
        }
        // Of the standard AI itself it need not be said.
        let standard = words::standard_alone(&mut why) && !t.program.is_standard();
        if let Some(asked) = t.asked.take() {
            if !action.is_empty() {
                t.asked = Some(asked);
                t.link
                    .say(&json!({"type": "error", "error": "the question first"}));
                return true;
            }
            let mut words = self.answer_words(&asked, &said);
            (words.why, words.standard) = (why, standard);
            return self.propose(said, Some(asked), words);
        }
        match action.as_str() {
            "state" => {
                let state = t.voice.state(&l.session, "state");
                t.link.say(&state);
                return true;
            }
            // What the game's own AI would order. It is no order, and nobody is asked.
            "standard" => {
                let advice = t.adviser.hear(&l.session, &said);
                t.link.say(&advice);
                return true;
            }
            "price" => {
                let price = t.voice.price(&l.session, &said);
                t.link
                    .say(&price.unwrap_or_else(|why| refusal(&said, &why, false)));
                return true;
            }
            "would_rates" => {
                let rates = t.voice.rates(&l.session, &said);
                t.link
                    .say(&rates.unwrap_or_else(|why| refusal(&said, &why, false)));
                return true;
            }
            // It answers a word that nobody has given: from here on it would hear of one order what came of another.
            "begun" => {
                self.program_fails("has lost its way in the talk with the game");
                return false;
            }
            // Files are none of its business.
            "save" | "load" | "board" | "" => {
                t.link.say(&refusal(&said, "not here", false));
                return true;
            }
            _ => {}
        }
        // What the game would not take is no proposal: the program hears so at once, as in its own games.
        if let Some(why) = seat::problem(&l.session, &said) {
            t.link.say(&refusal(&said, &why, false));
            return true;
        }
        if let Some(no) = self.never(&said) {
            if no["refused"] == true {
                if let (Some(k), Some(l)) = (&mut self.keeper, &self.loaded) {
                    let about = crate::seat::record::whereabouts(&l.session, &said);
                    k.record.proposals += 1;
                    let number = k.record.proposals;
                    k.record.refused(&about, number, &said, "the person's city");
                    k.record.instead_of = None;
                }
            }
            if let Some(t) = &mut self.together {
                t.link.say(&no);
            }
            return true;
        }
        let mut words = self.order_words(&said);
        (words.why, words.standard) = (why, standard);
        self.propose(said, None, words)
    }

    /// What has come after a heap of orders has its turn now.
    fn tell_what_waits(&mut self) -> bool {
        let deed =
            (self.together.as_ref()).and_then(|t| t.waiting.as_ref().map(|p| self.deed_of(p)));
        if let Some(t) = &mut self.together {
            t.untold = false;
        }
        let Some(mut deed) = deed else { return false };
        if deed.worth == teller::Worth::Nothing {
            self.rests(deed);
        } else {
            self.says_who_leads(&mut deed);
            self.tell(deed);
        }
        self.follow_the_program();
        true
    }

    /// That the standard AI orders what has no reason stands at one move of each turn, and not in a heap, whose words change.
    fn says_who_leads(&mut self, deed: &mut teller::Deed) {
        let turn = self.turn_now();
        let Some(t) = &mut self.together else { return };
        let its = t.waiting.as_ref().is_some_and(|p| p.words.standard);
        if its && deed.heap.is_none() && t.led != Some(turn) {
            t.led = Some(turn);
            let words = "The standard AI orders this, and all that has no reason.";
            deed.lines.push((words.into(), style::text_dim()));
        }
    }

    /// How long the question of the program's has stood there.
    pub(super) fn asked_for(&self) -> Option<Duration> {
        let t = self.together.as_ref().filter(|t| !t.auto)?;
        Some(t.waiting.as_ref()?.since.elapsed())
    }

    fn turn_now(&self) -> i16 {
        self.glance().map_or(0, |v| v.observation.turn)
    }

    fn propose(&mut self, order: Value, asked: Option<Asked>, words: Words) -> bool {
        let number = match &mut self.keeper {
            Some(k) => {
                k.record.proposals += 1;
                k.record.proposals
            }
            None => 0,
        };
        let turn = self.turn_now();
        let sort = Sort::of(&order, asked.as_ref()).filter(|_| words.may_pass());
        let passes = (self.together.as_ref())
            .is_some_and(|t| sort.is_some_and(|sort| t.today.contains(&(turn, sort))));
        let span = self.together.as_ref().map_or(Span::Always, |t| t.span);
        let stop = self.what_stops(span, &words).filter(|_| !passes);
        let about = self.loaded.as_ref().map_or_else(Default::default, |l| {
            crate::seat::record::whereabouts(&l.session, &order)
        });
        let Some(t) = &mut self.together else {
            return false;
        };
        let on = t.mode == Mode::PlaysOn;
        let plan = t.plan.as_mut().filter(|p| p.doing && asked.is_none());
        let mut taken = false;
        if let Some(plan) = plan.filter(|_| order["action"] != "end_turn") {
            match plan.verdict(&order, words.matters.is_empty()) {
                Verdict::Take => taken = !plan.halted,
                // Whether it plays on is another matter, and why it has stopped is said already.
                Verdict::Ask if on || plan.halted => {}
                Verdict::Ask => {
                    let why = plan.surprise.take();
                    t.stopped = Some(why.unwrap_or_else(|| "This is not in the plan.".into()));
                }
                Verdict::Refuse => {
                    t.link
                        .say(&refusal(&order, "the person has not ticked it", true));
                    if let Some(k) = &mut self.keeper {
                        k.record.refused(&about, number, &order, "not ticked");
                    }
                    return true;
                }
            }
        }
        // The rest of a way that was taken with its first step.
        let same = words.unit.is_some() && t.going == words.unit && order["action"] == "move";
        let waits = match on {
            true => stop.is_some(),
            false => !taken && !passes && (!same || !words.matters.is_empty()),
        };
        if on && waits {
            let why = match (span, stop) {
                (Span::Turn, _) | (_, None) => {
                    "All of this turn is done. Only its end is left.".into()
                }
                (_, Some(m)) => format!("Stopped: {}.", m.name()),
            };
            self.it_stops(&why);
            self.status = match span {
                Span::Turn => why,
                _ => "The program asks again.".into(),
            };
        }
        let Some(t) = &mut self.together else {
            return false;
        };
        if waits {
            t.going = None;
            if let Some(sort) = sort.filter(|s| t.ended.remove(&(turn, *s))) {
                let all = sort.name();
                t.stopped = Some(format!(
                    "It asks again: your No or your own order ended the yes to all {all}."
                ));
            }
        }
        t.waiting = Some(Proposal {
            number,
            order,
            asked,
            words,
            about,
            since: Instant::now(),
        });
        if waits {
            self.show_proposal();
            return false;
        }
        // What plays by itself is told before it is done. A single yes that goes on to the rest of a way is not.
        let plays = self.something_plays();
        let quick = self.plan().is_some_and(|p| p.doing && p.quick && !p.halted);
        let deed =
            (self.together.as_ref()).and_then(|t| t.waiting.as_ref().map(|p| self.deed_of(p)));
        if let Some(mut deed) = deed.filter(|_| !quick) {
            let rests = deed.worth == teller::Worth::Nothing;
            let waits = plays && (!self.at_once() || self.teller.paused);
            if self.heaps(&deed) {
                // One more of its kind: done at once, and the heap stands for them all.
                self.heap(deed);
            } else if waits && self.heap_is_open() && !self.may_go_on() {
                // The heap is to be read first; this one is told after it.
                if let Some(t) = &mut self.together {
                    (t.auto, t.untold) = (true, true);
                }
                return false;
            } else if rests {
                self.rests(deed);
            } else {
                self.follow_the_program();
                let heap = deed.heap.is_some();
                if !self.goes_further(&deed) {
                    self.says_who_leads(&mut deed);
                    self.tell(deed);
                }
                if waits && !heap {
                    if let Some(t) = &mut self.together {
                        (t.auto, t.untold) = (true, false);
                    }
                    return false;
                }
            }
        } else {
            self.follow_the_program();
        }
        if let Err(why) = self.take_it() {
            self.status = why;
        }
        true
    }

    /// The map goes to the proposal, and its unit is in hand, so that the ordinary keys are for it.
    fn show_proposal(&mut self) {
        let Some(p) = self.together.as_ref().and_then(|t| t.waiting.as_ref()) else {
            return;
        };
        let (unit, from, to) = (p.words.unit, p.words.from, p.words.to);
        if unit.is_some() {
            self.active = unit;
            self.moving = self.may_go();
            self.inspect = None;
        } else {
            self.moving = false;
            self.inspect = None;
        }
        if let Some(at) = to.or(from) {
            self.bring_into_sight(at);
        }
    }

    /// While it plays on the map follows what can be seen moving.
    fn follow_the_program(&mut self) {
        if self.looks_around() || self.pace() == teller::Pace::AT_ONCE || self.looks_back() {
            return;
        }
        let Some(p) = self.together.as_ref().and_then(|t| t.waiting.as_ref()) else {
            return;
        };
        if p.words.unit.is_some() {
            if let Some(at) = p.words.to {
                self.bring_into_sight(at);
            }
        }
    }

    pub(super) fn bring_into_sight(&mut self, at: (u16, u16)) {
        let (map, _) = engine::several_maps::split(at);
        let (x, y) = self.middle(at);
        let (mx, my, mw, mh) = self.map_rect();
        let edge = (96. * self.zoom).min(mw / 4.).min(mh / 4.);
        let well = (mx + edge..mx + mw - edge).contains(&x)
            && (my + edge..my + mh - edge).contains(&y)
            && map == self.map_shown
            && !self.on_the_panel(x, y);
        if !well {
            let (x, y) = self.show_map_of(at);
            self.center_on(x, y);
        }
    }

    /// Says yes to what waits, in the way the keys do it; whether something waited.
    #[cfg(test)]
    pub(super) fn yes_for_tests(&mut self) -> bool {
        let Some(p) = self.together.as_mut().and_then(|t| t.waiting.as_mut()) else {
            return false;
        };
        p.since -= Duration::from_secs(1);
        self.say_yes().unwrap();
        true
    }

    #[cfg(test)]
    pub(super) fn record_for_tests(&self) -> (PathBuf, Value) {
        let (k, l) = (self.keeper.as_ref().unwrap(), self.loaded.as_ref().unwrap());
        let record = serde_json::from_str(&k.record.text(&l.session)).unwrap();
        (k.path.clone(), record)
    }

    /// What the person can see for themselves as they give the word is no news.
    fn know_the_dangers(&mut self) {
        let Some(v) = self.whole_view() else { return };
        let danger = self.in_danger(&v).into_iter();
        if let Some(t) = &mut self.together {
            t.danger
                .extend(danger.map(|slot| (slot, v.observation.turn)));
        }
    }

    /// Whom one sees now is known.
    fn look_out(&mut self) {
        let Some(v) = self.whole_view() else { return };
        if let Some(t) = &mut self.together {
            let o = &v.observation;
            let foreign = o.units.iter().filter(|u| u.owner != o.civ);
            t.known
                .extend(foreign.map(|u| (u.index, u.owner, u.type_id)));
        }
    }

    /// Somebody at war with us whom we have not seen before.
    fn look_out_for_enemies(&mut self) {
        let Some(v) = self.whole_view() else { return };
        let Some(t) = &self.together else { return };
        let o = &v.observation;
        let strange = |u: &&engine::player::UnitView| {
            u.owner != o.civ
                && Self::at_war_with(&v, u.owner)
                && !t.known.contains(&(u.index, u.owner, u.type_id))
        };
        let new = o.units.iter().find(strange);
        let mut near = o.units.iter().filter(strange);
        let near = near.find(|u| self.beside_a_city(&v, (u.x, u.y)));
        if let Some(u) = new {
            let whose = self.civ_words(u.owner).1;
            let name = self.item_name(u.type_id as i8);
            let place = self.place_words(&v, (u.x, u.y));
            self.stop_for(
                Matter::Enemy,
                &format!("An enemy comes into sight: {whose} {name}, {place}."),
            );
        }
        if let Some(u) = near {
            let whose = self.civ_words(u.owner).1;
            let name = self.item_name(u.type_id as i8);
            let place = self.place_words(&v, (u.x, u.y));
            self.stop_for(
                Matter::Threat,
                &format!("An enemy comes near a city: {whose} {name}, {place}."),
            );
        }
        // Said once, and not again before the city has had some turns of calm.
        let (danger, turn) = (self.in_danger(&v), o.turn);
        let mut city = None;
        if let Some(t) = &mut self.together {
            for slot in danger {
                let before = t.danger.insert(slot, turn);
                if before.is_none_or(|last| turn > last.saturating_add(CALM)) {
                    city = city.or(Some(slot));
                }
            }
        }
        if let Some(c) = city.and_then(|n| o.cities.iter().find(|c| c.index == n)) {
            let why = format!(
                "{} is in danger: more enemies are near than it has guards.",
                c.name
            );
            self.stop_for(Matter::Danger, &why);
        }
        self.look_out();
    }

    /// An attack of ours that was lost.
    fn look_out_for_losses(&mut self) {
        let lost = self.together.as_ref().is_some_and(|t| {
            matches!(
                t.due,
                Due::Result(_, Some(OrderResult::Attacked { won: false }))
            )
        });
        if lost {
            self.stop_for(Matter::Loss, "The attack was lost.");
        }
    }

    fn stop_for(&mut self, matter: Matter, why: &str) {
        let stops = self.stops.stops(matter);
        if self.program_plays_on() {
            if stops
                && self
                    .together
                    .as_ref()
                    .is_some_and(|t| t.span == Span::Important)
            {
                self.it_stops(why);
            }
            return;
        }
        // To the plan of the day, and to a way taken with its first step, anything of this is a surprise.
        if let Some(t) = &mut self.together {
            t.going = None;
            if let Some(plan) = t.plan.as_mut().filter(|p| p.doing) {
                plan.surprise = Some(why.into());
            }
        }
    }
}

/// The cities where the person's side has bought something this turn. A program whose day begins a second time does not see
/// that by the board, and would pay there again.
fn paid_today(s: &HumanSession) -> Vec<usize> {
    let given: Vec<Command> = s.given(0).flatten().collect();
    let today = given
        .iter()
        .rev()
        .take_while(|c| !matches!(c, Command::EndTurn));
    let mut paid: Vec<usize> = today
        .filter_map(|c| match c {
            Command::Buy { city, .. } => Some(city.slot),
            _ => None,
        })
        .collect();
    paid.sort_unstable();
    paid.dedup();
    paid
}

/// What the program hears of an order that is not carried out; `person`: because somebody said no.
fn refusal(order: &Value, why: &str, person: bool) -> Value {
    let mut out = json!({"type": "result", "action": order["action"], "ok": false, "error": why});
    if person {
        out["refused"] = json!(true);
    }
    out
}

/// What the news say of own losses.
fn lost_in(told: &[Value]) -> Option<(Matter, String)> {
    let lost = told.iter().filter_map(|m| {
        let units = m["lost"].as_array().filter(|l| !l.is_empty());
        match m["section"].as_str() {
            Some("CITYCAPTURE" | "CIVILWAR") => Some((
                Matter::CityLost,
                format!("{} is lost.", m["city"].as_str().unwrap_or("A city")),
            )),
            Some("ATTACKED") => {
                let names: Vec<&str> = units?.iter().filter_map(Value::as_str).collect();
                let why = format!("Lost in an attack on us: {}.", names.join(", "));
                Some((Matter::Loss, why))
            }
            _ => None,
        }
    });
    // A city is told of before a unit.
    lost.min_by_key(|l| l.0 != Matter::CityLost)
}

fn capital(words: &str) -> String {
    let mut letters = words.chars();
    letters.next().map_or_else(String::new, |first| {
        first.to_uppercase().collect::<String>() + letters.as_str()
    })
}
