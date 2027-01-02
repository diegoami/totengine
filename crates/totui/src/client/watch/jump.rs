//! Moving through a watched game: to a turn, to the next thing that matters, to the end, and back. On the way the game
//! is played as fast as the engine goes and nothing is told; it is the same game, for the steps are the same. A game has
//! no way back, so what lies behind is reached by playing it again from its start.

use super::*;
use crate::resources::ScenarioFiles;
use crate::seat::Recorded;

/// Where the game plays on to without telling.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Goal {
    Turn(i16),
    /// A city of the followed side changes hands, a civ is gone, or an event of the scenario speaks.
    Matters,
    End,
}

/// How a watched game began, to begin it again.
pub(super) enum Origin {
    Scenario(Box<ScenarioFiles>, LineUp, u64),
    World(Box<NewGameConfig>, LineUp),
    Recorded(Box<ScenarioFiles>, Box<Recorded>, String),
    RecordedWorld(Box<Recorded>),
}

impl Origin {
    pub(super) fn begin(
        &self,
        resources: &Resources,
        viewer: u8,
    ) -> Result<(HumanSession, Option<Box<replay::Played>>), String> {
        match self {
            Self::Scenario(files, lineup, seed) => {
                crate::watched::session(resources, files, viewer, *lineup, None, *seed)
                    .map(|s| (s, None))
            }
            Self::World(config, lineup) => HumanSession::watch_generated_with_events(
                **config,
                resources.rules.clone(),
                resources.kind_events(),
                viewer,
                *lineup,
            )
            .map(|s| (s, None)),
            Self::RecordedWorld(recorded) => replay::Played::begin_world(resources, recorded)
                .map(|(s, played)| (s, Some(Box::new(played)))),
            Self::Recorded(files, recorded, identity) => {
                replay::Played::begin(resources, files, recorded, identity)
                    .map(|(s, played)| (s, Some(Box::new(played))))
            }
        }
    }
}

/// How a game is moved through.
pub(super) struct Travel {
    pub(super) origin: Origin,
    /// The turn it began on.
    first: i16,
    pub(super) goal: Option<Goal>,
    /// It has just come to something that matters, which is told at every speed.
    pub(super) heed: bool,
    /// The scenario's texts shown when the round being played began.
    texts: u64,
    /// The engine's own time for the rounds so far.
    worked: Duration,
    rounds: u32,
}

impl std::fmt::Debug for Travel {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "Travel({:?} from turn {})", self.goal, self.first)
    }
}

impl Travel {
    pub(super) fn new(origin: Origin, first: i16) -> Self {
        Self {
            origin,
            first,
            goal: None,
            heed: false,
            texts: 0,
            worked: Duration::ZERO,
            rounds: 0,
        }
    }

    pub(super) fn worked(&mut self, time: Duration, over: bool) {
        self.worked += time;
        self.rounds += u32::from(over);
    }

    /// How long so many rounds take, by those played.
    fn time_for(&self, rounds: i16) -> Option<Duration> {
        let rounds = u32::try_from(rounds).ok()?;
        (self.rounds > 0).then(|| self.worked * rounds / self.rounds)
    }
}

fn in_words(time: Duration) -> String {
    match time.as_secs_f64() {
        s if s < 1.5 => "about a second".into(),
        s if s < 90. => format!("about {} seconds", s.round()),
        s => format!("about {} minutes", (s / 60.).round().max(2.)),
    }
}

/// What the typed text names.
fn turn_of(text: &str) -> Result<i16, String> {
    let turn = text.trim().parse().ok().filter(|t| *t >= 0);
    turn.ok_or_else(|| "Type a turn, a whole number from 0.".into())
}

impl Client {
    fn watched_turn(&self) -> i16 {
        self.view().map_or(0, |v| v.observation.turn)
    }

    /// The scenario's last turn, while it has not come.
    pub(in crate::client) fn last_turn(&self) -> Option<i16> {
        let l = self.loaded.as_ref()?;
        let (_, limit) = result::limit_of(l.scenario_snapshot.as_ref());
        (limit > 0 && l.session.deadline().is_none()).then_some(limit)
    }

    /// Sets out for a goal; what is on the screen is told no further.
    pub(super) fn watch_go(&mut self, goal: Goal) -> Result<(), String> {
        if !self.watching() {
            return Err("Nothing is being watched".into());
        }
        let now = self.watched_turn();
        match goal {
            Goal::End if self.last_turn().is_none() => {
                let over = (self.loaded.as_ref()).is_some_and(|l| l.session.deadline().is_some());
                return Err(if over {
                    "The scenario is over; a turn can be gone back to (G)."
                } else {
                    "This game has no last turn. A turn can be gone to (G)."
                }
                .into());
            }
            Goal::Turn(turn) if turn < now => self.begin_again()?,
            _ => {}
        }
        self.modal = None;
        self.hush();
        let Some(w) = self.watch.as_mut() else {
            return Ok(());
        };
        (w.own_box, w.paused) = (None, false);
        w.travel.goal = Some(goal);
        self.on_the_way();
        Ok(())
    }

    pub(in crate::client) fn travelling(&self) -> bool {
        (self.watch.as_ref()).is_some_and(|w| w.travel.goal.is_some())
    }

    /// Leaves off telling, between two rounds with the stage as the game stands.
    fn hush(&mut self) {
        self.list_the_rest();
        let Some(w) = self.watch.as_mut() else { return };
        w.show.hush();
        if w.show.played_steps().is_empty() {
            self.open_show();
        }
    }

    /// Stays where the game is; whether it was on its way.
    pub(super) fn stop_travel(&mut self) -> bool {
        let goal = self.watch.as_mut().and_then(|w| w.travel.goal.take());
        if goal.is_some() {
            self.hush();
            self.status = format!("This is turn {}.", self.watched_turn());
        }
        goal.is_some()
    }

    /// The same game from its start, as it was begun.
    pub(in crate::client) fn begin_again(&mut self) -> Result<(), String> {
        let (Some(l), Some(w)) = (self.loaded.as_mut(), self.watch.as_mut()) else {
            return Err("Nothing is being watched".into());
        };
        l.show_first_files();
        let (session, played) = w.travel.origin.begin(&l.resources, w.viewer)?;
        l.session = session;
        w.played = played;
        w.show = Show::default();
        self.chronicle = Chronicle::default();
        // What was told of the game is told anew; how it is watched stays.
        let watch = self.watch.take();
        self.reset_notices();
        self.watch = watch;
        self.refresh();
        self.active = None;
        Ok(())
    }

    /// Plays on without telling, a slice of time, until the goal or the end.
    pub(super) fn travel(&mut self) {
        let begun = Instant::now();
        let living = |c: &Self| -> Vec<(u8, String)> {
            let l = c.loaded.as_ref();
            l.map(|l| l.session.watched_civs()).unwrap_or_default()
        };
        while self.travelling() {
            let before = living(self);
            let shown = self.event_seen;
            if let Some(w) = self
                .watch
                .as_mut()
                .filter(|w| w.show.played_steps().is_empty())
            {
                w.travel.texts = shown;
            }
            if !self.play_round(begun) {
                break;
            }
            self.refresh();
            self.active = None;
            let Some(goal) = self.watch.as_ref().and_then(|w| w.travel.goal) else {
                return;
            };
            let after = living(self);
            let gone: Vec<_> = before.into_iter().filter(|c| !after.contains(c)).collect();
            let Some(v) = self.view() else { return };
            let turn = v.observation.turn;
            let spoken = (self.watch.as_ref()).is_some_and(|w| v.event_serial > w.travel.texts);
            if goal == Goal::Matters && (spoken || !gone.is_empty() || self.city_matters()) {
                self.arrive_and_tell(gone);
                return;
            }
            self.log_round();
            self.sync_event_boxes(&v);
            self.open_show();
            let Some(l) = &self.loaded else { return };
            let over = l.session.deadline().is_some_and(|d| d.turn == turn)
                || l.session.phase() != Phase::Opponents
                || (self.watch.as_ref())
                    .is_some_and(|w| w.played.as_ref().is_some_and(|p| p.ended()));
            if over || matches!(goal, Goal::Turn(to) if turn >= to) {
                self.stop_travel();
                return;
            }
            if begun.elapsed() >= WORK {
                break;
            }
        }
        self.on_the_way();
    }

    /// The round just played has a city of the followed side that changed hands; any city, where all are followed.
    fn city_matters(&self) -> bool {
        let Some(w) = &self.watch else { return false };
        let mine = |civ: Option<u8>| match w.follow {
            Follow::Civ(c) => civ == Some(c),
            _ => true,
        };
        let sights = w.show.played_steps().iter().flat_map(|s| &s.sights);
        let mut taken = sights.filter_map(|s| match s {
            Sight::City { from, to, .. } if from.is_some() => Some((*from, *to)),
            _ => None,
        });
        taken.any(|(from, to)| mine(from) || mine(to))
    }

    /// Tells the round just played, at any speed.
    fn arrive_and_tell(&mut self, gone: Vec<(u8, String)>) {
        if let Some(w) = self.watch.as_mut() {
            w.travel.goal = None;
            w.travel.heed = true;
        }
        self.status = format!("Turn {}. N goes on to the next.", self.watched_turn());
        self.tell_round();
        if let Some(w) = self.watch.as_mut() {
            for (civ, name) in gone {
                let side = Side::new(&name);
                w.show.say(civ, format!("{} are gone", side.named));
            }
        }
    }

    /// What stands on the screen on the way.
    fn on_the_way(&mut self) {
        let turn = self.watched_turn();
        let Some(goal) = self.watch.as_ref().and_then(|w| w.travel.goal) else {
            return;
        };
        let to = match goal {
            Goal::Turn(to) => format!("On to turn {to}"),
            Goal::Matters => "On to the next thing that matters".into(),
            Goal::End => "On to the end".into(),
        };
        let line = format!("{to} · now at turn {turn} · Space stops");
        self.status = line.clone();
        if let Some(w) = self.watch.as_mut() {
            w.show.caption = Some((w.viewer, line));
        }
    }

    /// The turn the command line asks for.
    pub(in crate::client) fn go_to_turn(&mut self, turn: Option<i16>) -> Result<(), String> {
        turn.map_or(Ok(()), |turn| self.watch_go(Goal::Turn(turn)))
    }

    /// The box's own word.
    pub(in crate::client) fn accept_turn(&mut self) -> Result<(), String> {
        let turn = turn_of(&self.entry)?;
        self.watch_go(Goal::Turn(turn))
    }

    /// What the box says of the turn that is typed.
    pub(in crate::client) fn turn_box_lines(&self) -> Vec<String> {
        let now = self.watched_turn();
        let Some(w) = &self.watch else {
            return Vec::new();
        };
        let mut lines = vec![match self.last_turn() {
            Some(last) => format!("Turn (this is {now}, the last is {last}):"),
            None => format!("Turn (this is {now}):"),
        }];
        let Ok(to) = turn_of(&self.entry) else {
            return lines;
        };
        let to = self.last_turn().map_or(to, |last| to.min(last));
        let back = to < now;
        let rounds = to - if back { w.travel.first } else { now };
        let time = w.travel.time_for(rounds.max(0)).map(in_words);
        let time = time.unwrap_or_else(|| "some time".into());
        if back {
            lines.push("It lies behind: the same game is played again from its start.".into());
        }
        if rounds > 0 {
            lines.push(format!("That takes {time}. Space stops on the way."));
        }
        lines
    }
}
