//! Watching a game that plays itself: every civilization has a computer player
//! ([`HumanSession::watch_scenario`]) and the person looks on, with a pause, a single step, four
//! speeds, a choice of whose map to see and of whom the camera follows.
//!
//! A round is played first and then told, scene by scene ([`show`]); [`draw`] puts it on the
//! screen. Nothing here reaches the game. Its boxes close by themselves; a window the person opens
//! holds the game until it is closed. Meant to be filmed: large captions, no waiting for a key.

use std::time::{Duration, Instant};

use engine::campaign::AiPolicy;
use engine::human::{Sight, Standing, WatchStep};
use engine::lineup::LineUp;

use super::*;

mod draw;
mod jump;
mod list;
mod own;
mod replay;
pub(in crate::client) use replay::Started;
mod show;
#[cfg(test)]
mod tests;

pub(super) use draw::{color, edge, ink, letters, letters_on_map, plate, plate_of};
use list::Told;
pub(super) use list::{coloured, Chronicle};
use show::{Show, Side};

pub(super) const LIST_WIDE: f64 = list::WIDE;
pub(super) const LIST_OWN: f64 = list::OWN;
pub(super) const LIST_NARROW: f64 = list::NARROW;

/// Real time one tick may work before the screen gets a turn.
const WORK: Duration = Duration::from_millis(150);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Speed {
    Slow,
    Normal,
    Fast,
    Fastest,
}

impl Speed {
    const ALL: [(Self, &'static str); 4] = [
        (Self::Slow, "Slow"),
        (Self::Normal, "Normal"),
        (Self::Fast, "Fast"),
        (Self::Fastest, "Fastest"),
    ];

    /// How long a message box stays; `None` keeps it in the log only.
    fn box_time(self) -> Option<Duration> {
        match self {
            Self::Slow => Some(Duration::from_secs(8)),
            Self::Normal => Some(Duration::from_secs(5)),
            Self::Fast => Some(Duration::from_millis(2500)),
            Self::Fastest => None,
        }
    }
}

/// Whose story is told.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Follow {
    Civ(u8),
    Everybody,
    /// The camera stays where it is, and what happens there is told.
    Here,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Key {
    Pause,
    Step,
    Speed(Speed),
    /// The next side to look from: the whole map, then each civ.
    View,
    /// The next to follow: each civ, everybody, nobody.
    Follow,
    /// Only the map with its head line, captions and the civs, to be filmed.
    Film,
    /// The list of the civs, there or not.
    List,
    /// What is told in words: the list of events, a line for each scene, or nothing.
    Told,
    /// Back in the list of events by so many, or forward.
    Scroll(isize),
    /// Closer or farther.
    Zoom(i32),
    /// The box that asks for a turn.
    GoTo,
    /// On without telling, to the next thing that matters or to the scenario's end.
    Matters,
    End,
    /// Stays where it is on the way there.
    Halt,
}

#[derive(Debug)]
pub(super) struct Watching {
    speed: Speed,
    paused: bool,
    follow: Follow,
    film: bool,
    list: bool,
    told: Told,
    lineup: LineUp,
    /// One side is played by the orders of a recorded game.
    played: Option<Box<replay::Played>>,
    travel: jump::Travel,
    seed: u64,
    /// The civ whose figures go with the whole map.
    viewer: u8,
    /// Time as the show counts it: it stands while nothing runs.
    clock: Duration,
    ticked: Instant,
    /// The message box that closes by itself, by its [`Client::modal_id`], and when.
    own_box: Option<(u64, Duration)>,
    /// Device pixels to a pixel of the stage, as the adapter reports it.
    pixels: f64,
    /// Device pixels to a pixel of the installed pictures; whole from 1 on, so that they are sharp.
    level: usize,
    show: Show,
}

/// The magnifications of the pictures.
const LEVELS: [f64; 7] = [0.25, 0.5, 1., 2., 3., 4., 6.];

impl Watching {
    /// The widest of the levels that shows a unit well: about a quarter larger than the original.
    fn usual_level(pixels: f64) -> usize {
        let wanted = (pixels * 1.25).round().max(1.);
        LEVELS.iter().rposition(|&l| l <= wanted).unwrap_or(2)
    }

    /// Takes the last caption and card off the screen.
    pub(super) fn end_the_telling(&mut self) {
        self.show.hush();
    }

    /// Nothing of the last round is left to tell.
    pub(super) fn told(&self) -> bool {
        self.show.idle() && self.travel.goal.is_none()
    }

    fn zoom(&self) -> f64 {
        LEVELS[self.level] / self.pixels
    }
}

pub(super) fn bot_name(bot: AiPolicy) -> &'static str {
    match bot {
        AiPolicy::OriginalUnits1 => "the original's AI",
        AiPolicy::Character1 => "a ToTEngine character",
        AiPolicy::BuiltIn1 => "ToTEngine's own AI",
        AiPolicy::BuiltIn2 => "ToTEngine's new AI",
        AiPolicy::AiV1 => "ToTEngine's first AI",
    }
}

/// Who plays, as the status line says it.
fn whole_words(lineup: &LineUp) -> String {
    match lineup.alike() {
        Some(bot) => format!("{} plays every civilization", bot_name(bot)),
        None => seats::who(lineup),
    }
}

impl Client {
    /// The running game is a watched one.
    pub(super) fn watching(&self) -> bool {
        self.watch.is_some() && self.loaded.as_ref().is_some_and(|l| l.session.is_watched())
    }

    /// Starts the scenario of the preflight with a computer player in every seat.
    pub(super) fn start_watching(
        &mut self,
        choice: &scenario::ScenarioChoice,
    ) -> Result<(), String> {
        let viewer = choice
            .preflight
            .civs
            .get(choice.civ)
            .ok_or("Choose a civilization")?
            .civ;
        let seed = match self.seed.trim().parse() {
            Ok(seed) => seed,
            Err(_) => random_seed()?.parse().map_err(|_| "seed")?,
        };
        let (resources, files, drawn) = self.drawn_scenario(choice, seed)?;
        let identity = resources.scenario_identity();
        let atlas = Atlas::load(&resources)?;
        let lineup = choice.lineup();
        let session = crate::watched::session(&resources, &files, viewer, lineup, None, seed)?;
        self.enter_scenario(resources, atlas, session, identity, files.bytes.clone())?;
        self.tell_of_the_lot(drawn);
        // The next game is another one unless the player types this seed again.
        self.seed = random_seed().unwrap_or_default();
        if self.keep_seats(choice) {
            self.remember_setup(None);
        }
        let origin = jump::Origin::Scenario(Box::new(files), lineup, seed);
        self.begin_watching(lineup, seed, viewer, Follow::Civ(viewer), origin);
        self.status = format!(
            "Watching {} · {}{} · seed {seed}",
            choice.path,
            whole_words(&lineup),
            choice.chosen_levels()
        );
        Ok(())
    }

    /// Starts the setup screen's game with a computer player in every seat, the opponents chosen
    /// there.
    pub(super) fn watch_generated(&mut self) -> Result<(), String> {
        let seed: u32 = (self.seed.trim().parse())
            .map_err(|_| "Seed must be a whole number from 0 to 4294967295")?;
        let (resources, atlas) = self.load_resources()?;
        let (mut lineup, viewer) = (self.world_lineup(), self.human);
        for civ in 1..8 {
            lineup = lineup.with(civ, setup::able(lineup.of(civ), &resources.rules));
        }
        let config = self.setup_config(seed);
        let session = HumanSession::watch_generated_with_events(
            config,
            resources.rules.clone(),
            resources.kind_events(),
            viewer,
            lineup,
        )?;
        self.report_return = None;
        self.begin(session, resources, atlas)?;
        self.remember_setup(None);
        self.seed = random_seed().unwrap_or_default();
        // Chosen for one game, like the opponents.
        self.world_seats = None;
        let origin = jump::Origin::World(Box::new(config), lineup);
        self.begin_watching(lineup, u64::from(seed), viewer, Follow::Everybody, origin);
        self.status = format!(
            "Watching a new world · {} · seed {seed}",
            whole_words(&lineup)
        );
        Ok(())
    }

    /// Whom it follows, how fast from 0, and whether it stands.
    #[cfg(test)]
    pub(super) fn watch_for_tests(&self) -> (Follow, usize, bool) {
        let w = self.watch.as_ref().expect("a watched game");
        let speed = Speed::ALL.iter().position(|s| s.0 == w.speed);
        (w.follow, speed.unwrap(), w.paused)
    }

    #[cfg(test)]
    pub(super) fn travelling_for_tests(&self) -> bool {
        self.travelling()
    }

    /// Where units stand on the stage.
    #[cfg(test)]
    pub(super) fn stage_for_tests(&self) -> Vec<(u16, u16)> {
        let w = self.watch.as_ref().expect("a watched game");
        w.show.pieces.iter().map(|p| p.at).collect()
    }

    /// Tells one scene: the camera goes there and words are said.
    #[cfg(test)]
    pub(super) fn tell_for_tests(&mut self, at: (u16, u16), words: &str) {
        let show = &mut self.watch.as_mut().expect("a watched game").show;
        show.beats.push_back(show::Beat::Pan(at, false));
        show.say(1, words.into());
    }

    /// Whether all of the last round has been told.
    #[cfg(test)]
    pub(super) fn watch_told_for_tests(&self) -> bool {
        self.watch.as_ref().is_none_or(|w| w.told())
    }

    /// Ends the beat or box on the screen at the next tick. The rounds told so far.
    #[cfg(test)]
    pub(super) fn watch_hurry_for_tests(&mut self) -> u32 {
        let w = self.watch.as_mut().expect("a watched game");
        w.clock += Duration::from_secs(30);
        w.show.told_for_tests()
    }

    /// Whom the camera follows, how fast and with what on the screen, as the command line asked.
    pub(super) fn show_from(&mut self, follow: Option<Follow>, speed: Option<usize>, film: bool) {
        if let (Some(follow), Some(w)) = (follow, self.watch.as_mut()) {
            w.follow = follow;
            self.look_home();
            self.open_show();
        }
        let status = self.status.clone();
        let speed = speed
            .and_then(|s| Speed::ALL.get(s))
            .map(|s| Key::Speed(s.0));
        for key in speed.into_iter().chain(film.then_some(Key::Film)) {
            let _ = self.watch_action(key);
        }
        self.status = status;
    }

    fn begin_watching(
        &mut self,
        lineup: LineUp,
        seed: u64,
        viewer: u8,
        follow: Follow,
        origin: jump::Origin,
    ) {
        let first = self.view().map_or(0, |v| v.observation.turn);
        let pixels = self.stage_pixels;
        self.watch = Some(Box::new(Watching {
            speed: Speed::Normal,
            paused: false,
            follow,
            film: false,
            list: true,
            told: Told::List,
            lineup,
            played: None,
            travel: jump::Travel::new(origin, first),
            seed,
            viewer,
            clock: Duration::ZERO,
            ticked: Instant::now(),
            own_box: None,
            pixels,
            level: Watching::usual_level(pixels),
            show: Show::default(),
        }));
        self.modal = None;
        self.moving = false;
        self.advancing = false;
        self.active = None;
        self.inspect = None;
        self.zoom = self.watch.as_ref().map_or(1., |w| w.zoom());
        self.look_home();
        self.open_show();
    }

    /// Puts the camera where the side that is followed is at home.
    fn look_home(&mut self) {
        let (Some(civ), Some(l)) = (self.watched_side(), &self.loaded) else {
            return;
        };
        if let Some(at) = l.session.watched_home(civ) {
            self.look_at(at);
        }
    }

    /// The adapter's report of how many device pixels the stage's height has.
    pub(super) fn set_stage_pixels(&mut self, height: u32) {
        let pixels = f64::from(height.clamp(384, 8192)) / 768.;
        if (pixels - self.stage_pixels).abs() < 1e-6 {
            return;
        }
        self.stage_pixels = pixels;
        if !self.watching() {
            return;
        }
        let Some(w) = self.watch.as_mut() else { return };
        // The same choice, seen from the usual one.
        let off = w.level as i32 - Watching::usual_level(w.pixels) as i32;
        w.pixels = pixels;
        let level = Watching::usual_level(pixels) as i32 + off;
        self.set_level(level);
    }

    fn set_level(&mut self, level: i32) {
        self.set_level_at(level, self.anchor());
    }

    /// So many levels nearer; what is at that place stays there, where the end of the map allows it.
    pub(super) fn zoom_level(&mut self, by: i32, at: (f64, f64)) {
        if let Some(level) = self.watch.as_ref().map(|w| w.level as i32) {
            self.set_level_at(level + by, at);
        }
    }

    fn set_level_at(&mut self, level: i32, (ax, ay): (f64, f64)) {
        let Some(w) = self.watch.as_mut() else { return };
        w.level = level.clamp(0, LEVELS.len() as i32 - 1) as usize;
        let zoom = w.zoom();
        let k = zoom / self.zoom;
        self.pan = (ax - (ax - self.pan.0) * k, ay - (ay - self.pan.1) * k);
        self.zoom = zoom;
        self.keep_on_map();
        self.snap_pan();
    }

    /// Whole device pixels, or the pictures blur.
    pub(super) fn snap_pan(&mut self) {
        let pixels = match &self.watch {
            Some(w) if self.watching() => w.pixels,
            _ => self.land,
        };
        self.pan.0 = (self.pan.0 * pixels).round() / pixels;
        self.pan.1 = (self.pan.1 * pixels).round() / pixels;
    }

    /// The date and the turn that a watched game's head line shows.
    pub(super) fn told_date(&self) -> Option<(Option<String>, i16)> {
        let w = self.watch.as_ref().filter(|_| self.watching())?;
        let (date, turn) = match w.show.head.when.rsplit_once(" · ") {
            Some((date, turn)) => (Some(date.to_string()), turn),
            None => (None, w.show.head.when.as_str()),
        };
        Some((date, turn.strip_prefix("Turn ")?.parse().ok()?))
    }

    /// Only the map is on the screen, with the head line, the captions and the game's boxes.
    pub(super) fn filming(&self) -> bool {
        self.watch.as_ref().is_some_and(|w| w.film) && self.watching() && !self.city_open
    }

    /// The game moves on by itself now.
    pub(super) fn watch_running(&self) -> bool {
        let Some(w) = self.watch.as_ref().filter(|_| self.watching()) else {
            return false;
        };
        let held = self.modal.is_some() && w.own_box.map(|b| b.0) != Some(self.modal_id);
        // What the last round brought is still told when the game is over.
        let goes_on = !w.show.idle() && w.travel.goal.is_none()
            || w.played.as_ref().is_none_or(|p| !p.done())
                && self
                    .loaded
                    .as_ref()
                    .is_some_and(|l| l.session.phase() == Phase::Opponents);
        !w.paused && !held && !self.city_open && self.menu.is_none() && goes_on
    }

    /// Milliseconds until something changes on the screen.
    pub(super) fn watch_wait(&self) -> u32 {
        let wait = self.watch.as_ref().map_or(Duration::ZERO, |w| {
            let until = match w.own_box {
                Some((_, until)) => until,
                None => w.show.until(),
            };
            until.saturating_sub(w.clock)
        });
        wait.as_millis().min(200) as u32
    }

    pub(super) fn watch_tick(&mut self) {
        if !self.watch_running() {
            return;
        }
        let Some(w) = self.watch.as_mut() else { return };
        // A pause, or a slow machine, is not time that passed.
        w.clock += w.ticked.elapsed().min(Duration::from_millis(250));
        w.ticked = Instant::now();
        if let Some((_, until)) = w.own_box {
            if w.clock >= until {
                w.own_box = None;
                self.modal = None;
            }
            return;
        }
        if self.travelling() {
            return self.travel();
        }
        self.show_tick();
    }

    /// After each input: a message that opened by itself also closes by itself. The result does not: whoever went away
    /// finds it, and the game has not gone on behind it.
    pub(super) fn sync_watch(&mut self) {
        if !self.watching() {
            return;
        }
        let own = matches!(self.modal, Some(Modal::Notice { .. })) && !self.hidden_terrain();
        let id = self.modal_id;
        let over = self.view().is_some_and(|v| v.phase == Phase::GameOver);
        let Some(w) = self.watch.as_mut() else { return };
        // Nothing comes after a recorded game, so what its end says stays.
        if !own || over || w.played.as_ref().is_some_and(|p| p.ended()) && w.show.idle() {
            w.own_box = None;
            return;
        }
        if w.own_box.map(|b| b.0) == Some(id) {
            return;
        }
        match w.speed.box_time() {
            Some(time) => w.own_box = Some((id, w.clock + time)),
            None => self.modal = None,
        }
    }

    pub(super) fn watch_action(&mut self, key: Key) -> Result<(), String> {
        if !self.watching() {
            return Err("Nothing is being watched".into());
        }
        // The keys that stop, step or tell end a journey first.
        let telling = matches!(key, Key::Pause | Key::Step | Key::Speed(_) | Key::Halt);
        let halted = telling && self.stop_travel();
        let anchor = self.anchor();
        let Some(w) = self.watch.as_mut() else {
            return Ok(());
        };
        match key {
            Key::Pause if halted => {
                w.paused = true;
                self.status.push_str(" Space plays on.");
            }
            Key::Halt => {}
            Key::GoTo => {
                self.open(Modal::GoToTurn);
                self.entry.clear();
            }
            Key::Matters => return self.watch_go(jump::Goal::Matters),
            Key::End => return self.watch_go(jump::Goal::End),
            Key::Pause => {
                w.paused = !w.paused;
                self.chronicle.forget_the_place();
                self.status = if w.paused { "Paused." } else { "Playing." }.into();
            }
            Key::Step => {
                w.paused = true;
                self.chronicle.forget_the_place();
                if w.own_box.take().is_some() {
                    self.modal = None;
                }
                self.show_step();
                self.status = "One step. Space plays on.".into();
            }
            Key::Speed(speed) => {
                w.speed = speed;
                w.paused = false;
                self.chronicle.forget_the_place();
                if w.own_box.take().is_some() {
                    self.modal = None;
                }
                let name = Speed::ALL.iter().find(|s| s.0 == speed).map_or("", |s| s.1);
                self.status = format!("Speed: {name}.");
                if speed == Speed::Fastest {
                    // Nothing more of this round is told.
                    self.open_show();
                }
            }
            Key::Follow => {
                let civs = self
                    .loaded
                    .as_ref()
                    .map(|l| l.session.watched_civs())
                    .unwrap_or_default();
                let next = |after: u8| civs.iter().find(|c| c.0 > after).map(|c| Follow::Civ(c.0));
                w.follow = match w.follow {
                    Follow::Civ(civ) => next(civ).unwrap_or(Follow::Everybody),
                    Follow::Everybody => Follow::Here,
                    Follow::Here => next(0).unwrap_or(Follow::Everybody),
                };
                self.status = match w.follow {
                    Follow::Civ(_) => format!("Following {}.", Side::new(&self.followed()).the()),
                    Follow::Everybody => "Following everybody.".into(),
                    Follow::Here => "The camera stays where you put it.".into(),
                };
            }
            Key::Film => {
                w.film = !w.film;
                self.status = if w.film {
                    "Only the map; H brings the controls back, L and M hide the civilizations and the events."
                } else {
                    "The controls are back."
                }
                .into();
                self.keep_the_middle(anchor);
                self.keep_on_map();
                self.snap_pan();
            }
            Key::List => {
                w.list = !w.list;
                let how = if w.list { "shown" } else { "hidden" };
                self.status = format!("The list of civilizations is {how} (L).");
            }
            Key::Told => {
                let (next, words) = match w.told {
                    Told::List => (Told::Captions, "One line for each scene (M)."),
                    Told::Captions => (Told::Nothing, "Nothing is told in words (M)."),
                    Told::Nothing => (Told::List, "The list of events (M)."),
                };
                w.told = next;
                self.status = words.into();
                self.keep_the_middle(anchor);
            }
            Key::Scroll(by) => self.scroll_list(by),
            Key::Zoom(by) => {
                let level = w.level as i32 + by;
                self.set_level(level);
            }
            Key::View => {
                let loaded = self.loaded.as_mut().ok_or("Start a game first")?;
                let civs = loaded.session.watched_civs();
                let next = match loaded.session.watched_from() {
                    None => civs.first(),
                    Some(civ) => civs.iter().find(|c| c.0 > civ),
                };
                if next.is_none() {
                    // The figures go back to the side the watching began with.
                    loaded.session.watch_from(Some(w.viewer))?;
                }
                loaded.session.watch_from(next.map(|c| c.0))?;
                self.status = match next {
                    Some((_, name)) => format!("The map as known to {}.", Side::new(name).the()),
                    None => "The whole map.".into(),
                };
                self.city = None;
                self.refresh();
                self.active = None;
                self.open_show();
            }
        }
        Ok(())
    }

    /// What was in the middle of the map stays there when the map's window changes.
    pub(super) fn keep_the_middle(&mut self, before: (f64, f64)) {
        let now = self.anchor();
        self.pan.0 += now.0 - before.0;
        self.pan.1 += now.1 - before.1;
        self.snap_pan();
    }

    /// The one civ the camera follows, else the one whose figures go with the map.
    pub(super) fn watched_side(&self) -> Option<u8> {
        self.watch.as_ref().map(|w| match w.follow {
            Follow::Civ(civ) => civ,
            _ => w.viewer,
        })
    }

    /// The side a recorded game's orders play.
    pub(super) fn played_side(&self) -> Option<u8> {
        self.watch.as_ref()?.played.as_ref().map(|p| p.civ)
    }

    /// What there is to say at the end of a recorded game; nothing for any other.
    pub(super) fn recorded_end(&self, verdict: Option<&str>) -> Vec<String> {
        let played = self.watch.as_ref().and_then(|w| w.played.as_ref());
        played.map(|p| p.end_lines(verdict)).unwrap_or_default()
    }

    /// The name of what the camera follows.
    fn followed(&self) -> String {
        let follow = self.watch.as_ref().map(|w| w.follow);
        match (follow, &self.loaded) {
            (Some(Follow::Civ(civ)), Some(l)) => l.session.watched_name(civ),
            (Some(Follow::Here), _) => "nobody".into(),
            _ => "everybody".into(),
        }
    }

    /// The keys of a watched game, before the map's own.
    pub(super) fn watch_key(&mut self, key: &str) -> Option<Result<(), String>> {
        // They work over the game's own boxes too, not over a window the person opened.
        let own = self.watch.as_ref().and_then(|w| w.own_box).map(|b| b.0);
        let blocked = self.modal.is_some() && own != Some(self.modal_id);
        if !self.watching() || blocked || self.city_open {
            return None;
        }
        let key = match key {
            " " => Key::Pause,
            "s" => Key::Step,
            "1" | "2" | "3" | "4" => {
                Key::Speed(Speed::ALL[usize::from(key.as_bytes()[0] - b'1')].0)
            }
            "v" => Key::View,
            "f" => Key::Follow,
            "h" => Key::Film,
            "l" => Key::List,
            "m" => Key::Told,
            "PageUp" if self.list_shown() => Key::Scroll(8),
            "PageDown" if self.list_shown() => Key::Scroll(-8),
            "g" => Key::GoTo,
            "n" => Key::Matters,
            "End" => Key::End,
            "Escape" if self.travelling() => Key::Halt,
            "z" | "+" | "=" => Key::Zoom(1),
            "x" | "-" => Key::Zoom(-1),
            _ => return None,
        };
        Some(self.watch_action(key))
    }

    /// The answer to the result box: on, or a stop.
    pub(super) fn answer_result(&mut self, play_on: bool) {
        self.modal = None;
        if self.view().is_some_and(|v| v.phase == Phase::GameOver) {
            self.status = self.game_over_line().into();
            return;
        }
        if let Some(w) = self.watch.as_mut() {
            w.own_box = None;
            if let Some(played) = &w.played {
                self.status = played.end_lines(None).pop().unwrap_or_default();
                return;
            }
            w.paused = !play_on;
        }
        self.status = if play_on {
            "The scenario is over; the game plays on."
        } else {
            "Stopped at the end of the scenario. Space plays on."
        }
        .into();
    }
}
