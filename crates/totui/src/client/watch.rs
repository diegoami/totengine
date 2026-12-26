//! Watching a game that plays itself: every civilization has a computer player
//! ([`HumanSession::watch_scenario`]) and the person looks on, with a pause, a single step, four
//! speeds, a choice of whose map to see and a camera that follows.
//!
//! Nothing here reaches the game. Its boxes close by themselves; a window the person opens holds
//! the game until it is closed. Meant to be filmed: large captions, no waiting for a key.

use std::time::{Duration, Instant};

use engine::campaign::AiPolicy;
use engine::human::{Sight, WatchStep};

use super::*;

/// The result waits this long for a "Stop here".
const RESULT: Duration = Duration::from_secs(20);
/// Real time one tick may work before the screen gets a turn.
const WORK: Duration = Duration::from_millis(200);
/// The camera jumps no more often than this, but for a city that changes hands.
const CAMERA: Duration = Duration::from_millis(1200);
const HEAD_H: f64 = 38.;
const HEAD: u32 = 22;
const CAPTION: u32 = 28;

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

    /// How long a picture stays: of plain moves, of a battle, of a city changing hands.
    fn holds(self) -> [Duration; 3] {
        let ms = match self {
            Self::Slow => [250, 1500, 3000],
            Self::Normal => [120, 350, 1200],
            Self::Fast => [100, 100, 700],
            Self::Fastest => [0, 0, 0],
        };
        ms.map(Duration::from_millis)
    }

    /// How long a message box stays; `None` keeps it in the log only.
    fn box_time(self) -> Option<Duration> {
        match self {
            Self::Slow => Some(Duration::from_secs(8)),
            Self::Normal => Some(Duration::from_secs(5)),
            Self::Fast => Some(Duration::from_millis(2500)),
            Self::Fastest => None,
        }
    }

    /// The moves shown in one picture.
    fn moves(self) -> usize {
        match self {
            Self::Slow => 1,
            Self::Normal => 12,
            Self::Fast | Self::Fastest => usize::MAX,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Key {
    Pause,
    Step,
    Speed(Speed),
    /// The next side to look from: the whole map, then each civ.
    View,
    Follow,
    /// Only the map with its head line and captions, to be filmed.
    Film,
}

/// What the last picture shows besides the map.
#[derive(Debug, Default)]
struct Picture {
    moves: Vec<((u16, u16), (u16, u16))>,
    /// Battles, and cities that changed.
    marks: Vec<((u16, u16), bool)>,
}

#[derive(Debug)]
pub(super) struct Watching {
    speed: Speed,
    paused: bool,
    follow: bool,
    film: bool,
    bot: AiPolicy,
    seed: u64,
    /// The civ whose figures go with the whole map.
    viewer: u8,
    begun: Instant,
    /// Tests turn the clock with it.
    skew: Duration,
    /// Nothing moves before this time.
    until: Duration,
    /// The message box that closes by itself, by its [`Client::modal_id`].
    own_box: Option<u64>,
    caption: Option<(String, Duration)>,
    camera: Duration,
    picture: Picture,
}

impl Watching {
    fn new(bot: AiPolicy, seed: u64, viewer: u8) -> Self {
        Self {
            speed: Speed::Normal,
            paused: false,
            follow: true,
            film: false,
            bot,
            seed,
            viewer,
            begun: Instant::now(),
            skew: Duration::ZERO,
            until: Duration::ZERO,
            own_box: None,
            caption: None,
            camera: Duration::ZERO,
            picture: Picture::default(),
        }
    }

    fn now(&self) -> Duration {
        self.begun.elapsed() + self.skew
    }
}

fn bot_name(bot: AiPolicy) -> &'static str {
    match bot {
        AiPolicy::OriginalUnits1 => "the original's AI",
        AiPolicy::BuiltIn1 => "ToTEngine's own AI",
        AiPolicy::AiV1 => "ToTEngine's first AI",
    }
}

/// The start box's button for the bot of a watched game.
pub(super) fn bot_label(bots: &[AiPolicy], chosen: AiPolicy) -> String {
    let name = bot_name(chosen);
    if bots.len() > 1 {
        format!("Bot: {name} (switch)")
    } else {
        format!("Bot: {name}")
    }
}

/// The bots that can play every civ of a scenario, the proposal first: the original's where the
/// engine lets it play this file, then the one the preflight found.
pub(super) fn bots_for(
    resources: &Resources,
    files: &crate::resources::ScenarioFiles,
    viewer: u8,
    fallback: AiPolicy,
) -> Vec<AiPolicy> {
    let original = AiPolicy::OriginalUnits1;
    let plays = watched_session(resources, files, viewer, original, 1).is_ok();
    plays
        .then_some(original)
        .into_iter()
        .chain([fallback])
        .collect()
}

fn watched_session(
    resources: &Resources,
    files: &crate::resources::ScenarioFiles,
    viewer: u8,
    bot: AiPolicy,
    seed: u64,
) -> Result<HumanSession, String> {
    let input = engine::human::ScenarioInput {
        path: &files.path,
        snapshot: &files.bytes,
        rules: resources.rules.clone(),
        events: files.events.clone().map(engine::events::EventEngine::new),
    };
    HumanSession::watch_scenario(input, viewer, bot, seed)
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
        let (resources, files, identity) = self.checked_scenario(choice)?;
        let atlas = Atlas::load(&resources)?;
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
        let bot = choice.bot;
        let session = watched_session(&resources, &files, viewer, bot, seed)?;
        self.enter_scenario(resources, atlas, session, identity, files.bytes)?;
        // The next game is another one unless the player types this seed again.
        self.seed = random_seed().unwrap_or_default();
        self.begin_watching(bot, seed, viewer);
        self.status = format!(
            "Watching {} · {} plays every civilization · seed {seed}",
            choice.path,
            self.watch.as_ref().map_or("", |w| bot_name(w.bot))
        );
        Ok(())
    }

    /// Starts the setup screen's game with a computer player in every seat, the opponents chosen
    /// there.
    pub(super) fn watch_generated(&mut self) -> Result<(), String> {
        let seed: u32 = (self.seed.trim().parse())
            .map_err(|_| "Seed must be a whole number from 0 to 4294967295")?;
        let (resources, atlas) = self.load_resources()?;
        let (bot, viewer) = (self.opponents, self.human);
        let session = HumanSession::watch_generated(
            self.setup_config(seed),
            resources.rules.clone(),
            viewer,
            bot,
        )?;
        self.report_return = None;
        self.begin(session, resources, atlas)?;
        self.remember_setup(None);
        self.seed = random_seed().unwrap_or_default();
        self.begin_watching(bot, u64::from(seed), viewer);
        self.status = format!(
            "Watching a new world · {} plays every civilization · seed {seed}",
            bot_name(bot)
        );
        Ok(())
    }

    fn begin_watching(&mut self, bot: AiPolicy, seed: u64, viewer: u8) {
        self.watch = Some(Box::new(Watching::new(bot, seed, viewer)));
        self.modal = None;
        self.moving = false;
        self.advancing = false;
        self.active = None;
        self.zoom = ZOOM_MEDIUM_OUT;
        self.center();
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
        let open = match &self.modal {
            None => false,
            Some(_) => w.own_box != Some(self.modal_id),
        };
        !w.paused
            && !open
            && !self.city_open
            && self.menu.is_none()
            && self.view().is_some_and(|v| v.phase == Phase::Opponents)
    }

    /// Milliseconds until the next picture is due.
    pub(super) fn watch_wait(&self) -> u32 {
        let wait = self.watch.as_ref().map_or(Duration::ZERO, |w| {
            w.until.saturating_sub(w.now()).min(Duration::from_secs(60))
        });
        wait.as_millis() as u32
    }

    pub(super) fn watch_tick(&mut self) {
        if !self.watch_running() {
            return;
        }
        let Some(w) = self.watch.as_mut() else { return };
        if w.now() < w.until {
            return;
        }
        if w.own_box.take().is_some() {
            self.modal = None;
            return;
        }
        let speed = w.speed;
        self.next_picture(speed);
    }

    /// Plays until there is something to see at this speed.
    fn next_picture(&mut self, speed: Speed) {
        let begun = Instant::now();
        let mut picture = Picture::default();
        let (mut battle, mut city) = (None, None);
        let mut news = Vec::new();
        loop {
            let Some(loaded) = self.loaded.as_mut() else {
                return;
            };
            let Some(step) = loaded.session.watch_step() else {
                break;
            };
            let round = step.civ.is_none();
            let mut changed = false;
            for sight in &step.sights {
                match sight {
                    Sight::Moved { from, to, .. } => picture.moves.push((*from, *to)),
                    Sight::City { at, .. } => {
                        picture.marks.push((*at, true));
                        city = Some(*at);
                        changed = true;
                    }
                    Sight::Gone { at, by, .. } if step.fought || by.is_some() => {
                        picture.marks.push((*at, false));
                        battle = Some(*at);
                    }
                    Sight::Gone { .. } => {}
                }
            }
            news.extend(self.told(&step));
            let next_civ = self.mover() != step.civ && !picture.moves.is_empty();
            let enough = match speed {
                Speed::Fastest => false,
                Speed::Fast => next_civ || changed,
                Speed::Slow | Speed::Normal => {
                    next_civ || changed || battle.is_some() || picture.moves.len() >= speed.moves()
                }
            };
            if round || enough || begun.elapsed() >= WORK {
                break;
            }
        }
        self.refresh();
        self.active = None;
        let whole = self
            .loaded
            .as_ref()
            .is_some_and(|l| l.session.watched_from().is_none());
        let turn = self.view().map_or(0, |v| v.observation.turn);
        for (line, big) in &news {
            if *big {
                self.notice_log.push((turn, line.clone()));
            }
        }
        if whole {
            // The figures shown are one civ's; the notices of its cities would read as everybody's.
            self.notice_turn = Some(turn);
        }
        let [plain, fight, taken] = speed.holds();
        let hold = match (city, battle) {
            (Some(_), _) => taken,
            (None, Some(_)) => fight,
            _ => plain,
        };
        let first_move = picture.moves.first().map(|m| m.1);
        let Some(w) = self.watch.as_mut() else { return };
        let now = w.now();
        w.until = now + hold;
        if let Some((line, _)) = news.into_iter().max_by_key(|(_, big)| *big) {
            w.caption = Some((line, now + hold.max(Duration::from_millis(1800))));
        }
        w.picture = picture;
        let spot = city.or(battle).or(first_move);
        let due = city.is_some() || now >= w.camera + CAMERA;
        if let Some((x, y)) = spot.filter(|_| w.follow && due) {
            if !self.comfortably_in_view(x, y) {
                self.center_on(x, y);
                if let Some(w) = self.watch.as_mut() {
                    w.camera = now;
                }
            }
        }
    }

    fn mover(&self) -> Option<u8> {
        self.loaded.as_ref()?.session.watched_mover()
    }

    /// A step in words, and whether it belongs in the message log.
    fn told(&self, step: &WatchStep) -> Vec<(String, bool)> {
        let Some(loaded) = &self.loaded else {
            return Vec::new();
        };
        let name = |civ: u8| loaded.session.watched_name(civ);
        let mut out = Vec::new();
        let mut fallen: Vec<(u8, Option<u8>, Vec<u8>)> = Vec::new();
        for sight in &step.sights {
            match sight {
                Sight::City {
                    name: city,
                    from,
                    to,
                    ..
                } => out.push((
                    match (from, to) {
                        (Some(from), Some(to)) => {
                            format!("{} take {city} from the {}", name(*to), name(*from))
                        }
                        (None, Some(to)) => format!("{} found {city}", name(*to)),
                        _ => format!("{city} is destroyed"),
                    },
                    true,
                )),
                Sight::Gone {
                    kind, owner, by, ..
                } if step.fought || by.is_some() => {
                    match fallen.iter_mut().find(|f| f.0 == *owner && f.1 == *by) {
                        Some(f) => f.2.push(*kind),
                        None => fallen.push((*owner, *by, vec![*kind])),
                    }
                }
                _ => {}
            }
        }
        for (owner, by, kinds) in fallen {
            let what = match kinds[..] {
                [kind] => format!("a unit of {}", self.item_name(kind as i8)),
                _ => format!("{} units", kinds.len()),
            };
            let line = match by {
                Some(by) => format!("{} destroy {what} of the {}", name(by), name(owner)),
                None => format!("{} lose {what} in an attack", name(owner)),
            };
            out.push((line, false));
        }
        out
    }

    /// After each input: a box that opened by itself also closes by itself.
    pub(super) fn sync_watch(&mut self) {
        if !self.watching() {
            return;
        }
        let own = match &self.modal {
            Some(Modal::Notice { .. }) => !self.hidden_terrain(),
            Some(Modal::Ending(_)) => true,
            _ => false,
        };
        let (id, over) = (
            self.modal_id,
            self.view().is_some_and(|v| v.phase == Phase::GameOver),
        );
        let result = matches!(self.modal, Some(Modal::Ending(_)));
        let Some(w) = self.watch.as_mut() else { return };
        if !own || over {
            w.own_box = None;
            return;
        }
        if w.own_box == Some(id) {
            return;
        }
        let time = if result {
            Some(RESULT)
        } else {
            w.speed.box_time()
        };
        match time {
            Some(time) => {
                w.own_box = Some(id);
                w.until = w.now() + time;
            }
            None => self.modal = None,
        }
    }

    pub(super) fn watch_action(&mut self, key: Key) -> Result<(), String> {
        if !self.watching() {
            return Err("Nothing is being watched".into());
        }
        let before = self.anchor();
        let Some(w) = self.watch.as_mut() else {
            return Ok(());
        };
        match key {
            Key::Pause => {
                w.paused = !w.paused;
                self.status = if w.paused { "Paused." } else { "Playing." }.into();
            }
            Key::Step => {
                w.paused = true;
                if w.own_box.take().is_some() {
                    self.modal = None;
                }
                self.next_picture(Speed::Slow);
                self.status = "One step. Space plays on.".into();
            }
            Key::Speed(speed) => {
                w.speed = speed;
                w.paused = false;
                w.until = w.now();
                if w.own_box.take().is_some() {
                    self.modal = None;
                }
                let name = Speed::ALL.iter().find(|s| s.0 == speed).map_or("", |s| s.1);
                self.status = format!("Speed: {name}.");
            }
            Key::Follow => {
                w.follow = !w.follow;
                self.status = if w.follow {
                    "The camera follows what happens."
                } else {
                    "The camera stays where you put it."
                }
                .into();
            }
            Key::Film => {
                w.film = !w.film;
                self.status = if w.film {
                    "Only the map; H brings the controls back."
                } else {
                    "The controls are back."
                }
                .into();
                // What was in the middle stays there.
                self.pan.0 += self.anchor().0 - before.0;
                self.pan.1 += self.anchor().1 - before.1;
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
                    Some((_, name)) => format!("The map as the {name} know it."),
                    None => "The whole map.".into(),
                };
                self.city = None;
                self.refresh();
                self.active = None;
            }
        }
        Ok(())
    }

    /// The keys of a watched game, before the map's own.
    pub(super) fn watch_key(&mut self, key: &str) -> Option<Result<(), String>> {
        // They work over the game's own boxes too, not over a window the person opened.
        let own = self.watch.as_ref().and_then(|w| w.own_box);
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
            _ => return None,
        };
        Some(self.watch_action(key))
    }

    /// The answer to the result box: on, or a stop.
    pub(super) fn answer_result(&mut self, play_on: bool) {
        self.modal = None;
        if let Some(w) = self.watch.as_mut() {
            w.own_box = None;
            w.until = Duration::ZERO;
            w.paused = !play_on;
        }
        self.status = if play_on {
            "The scenario is over; the game plays on."
        } else {
            "Stopped at the end of the scenario. Space plays on."
        }
        .into();
    }

    /// The control strip under the map.
    pub(super) fn watch_buttons(&self) -> Vec<Button> {
        let shown = self.watching() && !self.filming();
        let Some(w) = self.watch.as_ref().filter(|_| shown) else {
            return Vec::new();
        };
        let (mx, my, _, mh) = self.map_rect();
        let mut x = mx + 6.;
        let mut out = Vec::new();
        let mut add = |w: f64, label: String, action| {
            out.push(Button {
                x,
                y: my + mh + 6.,
                w,
                h: 34.,
                label,
                action,
            });
            x += w + 5.;
        };
        let pause = if w.paused {
            "Play [Space]"
        } else {
            "Pause [Space]"
        };
        add(108., pause.into(), Action::Watch(Key::Pause));
        add(70., "Step [S]".into(), Action::Watch(Key::Step));
        for (n, (speed, name)) in Speed::ALL.into_iter().enumerate() {
            let mark = if speed == w.speed { "● " } else { "" };
            let label = format!("{mark}{name} [{}]", n + 1);
            add(92., label, Action::Watch(Key::Speed(speed)));
        }
        let from = self.loaded.as_ref().and_then(|l| {
            let civ = l.session.watched_from()?;
            Some(l.session.watched_name(civ))
        });
        let from = from.unwrap_or_else(|| "Whole map".into());
        add(150., format!("{from} [V]"), Action::Watch(Key::View));
        let follow = if w.follow {
            "Follow: on [F]"
        } else {
            "Follow: off [F]"
        };
        add(112., follow.into(), Action::Watch(Key::Follow));
        add(80., "Film [H]".into(), Action::Watch(Key::Film));
        out
    }

    /// The strip, the head line, the marks on the map and the caption.
    pub(super) fn watch_draw(&self, draws: &mut Vec<Draw>, v: &HumanView) {
        let Some(w) = self.watch.as_ref().filter(|_| self.watching()) else {
            return;
        };
        let (mx, my, mw, mh) = self.map_rect();
        if !self.filming() {
            draws.push(rect(mx, my + mh, mw, chrome::STRIP_H, style::STATUS_BG));
            draws.push(rect(mx, my + mh, mw, 1., style::GOLD_DIM));
        }
        self.marks_draw(draws, v, &w.picture);

        draws.push(rect(mx, my, mw, HEAD_H, style::STATUS_BG));
        draws.push(rect(mx, my + HEAD_H, mw, 1., style::GOLD_DIM));
        let when = self
            .date_label(&v.observation)
            .map_or_else(String::new, |d| format!("{d} · "));
        let turn = v.observation.turn;
        let session = self.loaded.as_ref().map(|l| &l.session);
        let who = match session.and_then(|s| s.watched_mover().map(|c| s.watched_name(c))) {
            Some(name) if v.phase == Phase::Opponents => format!(" · {name}"),
            _ => String::new(),
        };
        draws.push(text(
            mx + 12.,
            my + 7.,
            &format!("{when}Turn {turn}{who}"),
            HEAD,
            style::TEXT_BRIGHT,
        ));
        let rule = result::installed_rule(&self.home);
        if let Some(o) = session.and_then(|s| s.watched_objectives(rule)) {
            let civ = u8::try_from(o.deciding_civ()).unwrap_or(o.seat);
            let name = session.map_or_else(String::new, |s| s.watched_name(civ));
            let line = format!("{name}: {} of {} objectives", o.deciding, o.total);
            let x = mx + mw - 12. - width(&line, HEAD);
            draws.push(text(x, my + 7., &line, HEAD, style::GOLD));
        }
        let about = format!("{} · seed {}", bot_name(w.bot), w.seed);
        let wide = 24. + about.len() as f64 * 6.2;
        draws.push(rect(mx, my + HEAD_H + 1., wide, 22., style::STATUS_BG));
        draws.push(text(
            mx + 12.,
            my + HEAD_H + 4.,
            &about,
            style::TYPE_SMALL,
            style::TEXT_BRIGHT,
        ));
        if let Some((line, _)) = w.caption.as_ref().filter(|c| w.now() < c.1) {
            let wide = width(line, CAPTION) + 36.;
            let (x, y) = (mx + (mw - wide) / 2., my + mh - 64.);
            draws.push(rect(x, y, wide, 46., style::INSET));
            draws.push(rect(x, y, wide, 2., style::GOLD));
            draws.push(text(x + 18., y + 8., line, CAPTION, style::TEXT_BRIGHT));
        }
    }

    fn marks_draw(&self, draws: &mut Vec<Draw>, v: &HumanView, picture: &Picture) {
        let spot = |(x, y): (u16, u16)| {
            let px = self.pan.0 + f64::from(x) * 32. * self.zoom;
            let py = self.pan.1 + f64::from(y) * 16. * self.zoom;
            let mut copies = self.copies(&v.observation, px).into_iter();
            copies.find(|&px| self.in_view(px, py)).map(|px| (px, py))
        };
        let mut line = |x, y, x2, y2, color: &str, width| {
            draws.push(Draw::Line {
                x,
                y,
                x2,
                y2,
                color: color.into(),
                width,
            })
        };
        for (from, to) in picture.moves.iter().rev().take(40) {
            if let (Some(a), Some(b)) = (spot(*from), spot(*to)) {
                // A step across the map's seam is no line across the screen.
                if (a.0 - b.0).abs() < 400. {
                    line(a.0, a.1, b.0, b.1, style::GOLD, 2.);
                }
            }
        }
        for (at, city) in &picture.marks {
            let Some((x, y)) = spot(*at) else { continue };
            let color = if *city { style::GOLD } else { style::MOVE_NONE };
            let (hw, hh) = ((40. * self.zoom).max(18.), (24. * self.zoom).max(11.));
            for (ax, ay, bx, by) in [
                (-hw, 0., 0., -hh),
                (0., -hh, hw, 0.),
                (hw, 0., 0., hh),
                (0., hh, -hw, 0.),
            ] {
                line(x + ax, y + ay, x + bx, y + by, color, 4.);
            }
        }
    }

    /// Well inside the map's window, clear of the head line and the caption.
    fn comfortably_in_view(&self, x: u16, y: u16) -> bool {
        let Some(v) = self.view() else { return true };
        let (mx, my, mw, mh) = self.map_rect();
        let px = self.pan.0 + f64::from(x) * 32. * self.zoom;
        let py = self.pan.1 + f64::from(y) * 16. * self.zoom;
        let across = mx + mw * 0.12..mx + mw * 0.88;
        let down = my + mh * 0.2..my + mh * 0.8;
        down.contains(&py)
            && (self.copies(&v.observation, px).into_iter()).any(|px| across.contains(&px))
    }
}

/// A line's width in the client's serif face, near enough to place it.
fn width(line: &str, size: u32) -> f64 {
    line.chars().count() as f64 * f64::from(size) * 0.47
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A new world from the setup screen, with each bot. Self-skips without CIVTOT_HOME.
    #[test]
    fn a_new_world_is_watched_from_the_setup_screen() {
        let Ok(home) = std::env::var("CIVTOT_HOME") else {
            eprintln!("skipping: CIVTOT_HOME unset");
            return;
        };
        for bot in [AiPolicy::BuiltIn1, AiPolicy::OriginalUnits1] {
            let scratch = tempfile::tempdir().unwrap();
            let mut c = Client::with_fallback(home.clone(), scratch.path().join("saves"), None);
            (c.seed, c.size) = ("5".into(), 2);
            if c.opponents != bot {
                c.switch_opponents();
            }
            click(&mut c, "Watch: the computer plays every civ");
            assert!(c.watching() && c.frame().advancing, "{}", c.status);
            assert!(c.status.contains(bot_name(bot)) && c.status.contains("seed 5"));
            key(&mut c, "4");
            for _ in 0..4000 {
                send(&mut c, Input::Tick);
                if c.view().unwrap().observation.turn >= 5 {
                    break;
                }
            }
            let v = c.view().unwrap();
            assert!(v.observation.turn >= 5 && v.decision.is_none(), "{bot:?}");
            assert!(!v.observation.cities.is_empty(), "{bot:?}");
        }
    }

    fn send(c: &mut Client, input: Input) {
        let id = 1 + c.receipts.keys().max().copied().unwrap_or(0);
        c.input(c.revision, id, input).unwrap();
    }

    fn key(c: &mut Client, key: &str) {
        send(c, Input::Key { key: key.into() });
    }

    fn click(c: &mut Client, label: &str) {
        let buttons = c.buttons();
        let b = buttons.iter().find(|b| b.label.contains(label));
        let b = b.unwrap_or_else(|| panic!("no {label}: {}", c.status));
        let (x, y) = (b.x + 3., b.y + 3.);
        send(c, Input::Click { x, y });
    }

    /// Turns the clock.
    fn pass(c: &mut Client, seconds: u64) {
        c.watch.as_mut().unwrap().skew += Duration::from_secs(seconds);
    }

    fn revision(c: &Client) -> u64 {
        c.view().unwrap().revision
    }

    /// Fall of Rome from the start box, with nobody at any seat. Self-skips without CIVTOT_HOME or
    /// the scenario.
    #[test]
    fn a_scenario_is_watched_paused_stepped_and_seen_from_other_sides() {
        let file = "FallRome/ROMFALL.scn";
        let Ok(home) = std::env::var("CIVTOT_HOME") else {
            eprintln!("skipping: CIVTOT_HOME unset");
            return;
        };
        if !Path::new(&home).join(file).is_file() {
            eprintln!("skipping: no FallRome scenario");
            return;
        }
        let scratch = tempfile::tempdir().unwrap();
        let mut c = Client::with_fallback(home, scratch.path().join("saves"), None);
        c.seed = "7".into();
        c.pick_scenario(file).unwrap();
        click(&mut c, "Watch: the computer plays every civ");
        assert!(c.watching() && c.modal.is_none(), "{}", c.status);
        let frame = c.frame();
        assert!(frame.watching && frame.advancing && frame.phase == "Opponents");
        assert_ne!(c.seed, "7", "the next game is another one");
        assert!(c.status.contains("seed 7"));

        // It moves by itself, but not before the last picture has had its time.
        send(&mut c, Input::Tick);
        let first = revision(&c);
        assert!(first > 1);
        assert!(c.frame().wait > 0);
        send(&mut c, Input::Tick);
        assert_eq!(revision(&c), first);
        pass(&mut c, 10);
        send(&mut c, Input::Tick);
        assert!(revision(&c) > first);
        assert!(c.receipts.len() < 3, "ticks leave no receipts");

        // Pause, one step, and on.
        key(&mut c, " ");
        pass(&mut c, 10);
        let still = revision(&c);
        send(&mut c, Input::Tick);
        assert_eq!(revision(&c), still);
        assert!(!c.frame().advancing);
        key(&mut c, "s");
        assert!(revision(&c) > still);
        click(&mut c, "Play [Space]");
        assert!(c.frame().advancing);

        // Another side's map is smaller than the whole one, which comes last again.
        let units = |c: &Client| c.view().unwrap().observation.units.len();
        let all = units(&c);
        key(&mut c, "v");
        assert!(units(&c) < all, "{}", c.status);
        for _ in 0..8 {
            if c.status == "The whole map." {
                break;
            }
            key(&mut c, "v");
        }
        assert_eq!((units(&c), c.view().unwrap().observation.civ), (all, 1));

        // Nothing here plays, and nothing is saved.
        let before = c.loaded.as_ref().unwrap().session.checkpoint("");
        assert!(c.order(Command::EndTurn).is_err());
        key(&mut c, "Ctrl+s");
        assert!(c.modal.is_none() && c.status.contains("not saved"));
        assert_eq!(c.loaded.as_ref().unwrap().session.checkpoint(""), before);

        // A box of the game closes by itself; a window of the person's holds the game.
        c.open(Modal::Notice {
            title: "Scenario event",
            lines: vec!["A new Warlord appears.".into()],
        });
        send(&mut c, Input::Tick);
        assert!(c.modal.is_some() && c.frame().advancing);
        // Paused, it stays; the keys work over it.
        key(&mut c, " ");
        pass(&mut c, 10);
        send(&mut c, Input::Tick);
        assert!(c.modal.is_some() && c.status == "Paused.");
        key(&mut c, " ");
        send(&mut c, Input::Tick);
        assert!(c.modal.is_none());
        key(&mut c, "?");
        assert!(c.modal.is_some() && !c.frame().advancing);
        let held = revision(&c);
        pass(&mut c, 100);
        send(&mut c, Input::Tick);
        assert_eq!(revision(&c), held);
        key(&mut c, "Escape");
        assert!(c.frame().advancing);

        // The strip ends within the narrowest stage.
        c.stage_w = f64::from(WIDTH);
        assert!(c
            .watch_buttons()
            .iter()
            .all(|b| b.x + b.w <= c.stage_w - 20.));
        // Only the map, all over the stage, and back by the same key.
        let labels = |c: &Client| c.buttons().len();
        let (shown, map) = (labels(&c), c.map_rect());
        key(&mut c, "h");
        assert_eq!((labels(&c), c.map_rect()), (0, (0., 0., c.stage_w, 768.)));
        assert!(c.frame().film && c.frame().advancing);
        key(&mut c, "h");
        assert_eq!((labels(&c), c.map_rect()), (shown, map));

        // Fastest: whole rounds.
        key(&mut c, "4");
        for _ in 0..4000 {
            send(&mut c, Input::Tick);
            if c.view().unwrap().observation.turn > 0 {
                break;
            }
        }
        assert_eq!(c.view().unwrap().observation.turn, 1);
        assert!(
            c.notice_log.iter().any(|(_, l)| l.contains(" take ")),
            "{:?}",
            c.notice_log
        );
    }
}
