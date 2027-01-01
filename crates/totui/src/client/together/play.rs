//! "Let the AI play": the program goes on by itself, for this turn, until something important, or until the person stops it.
//! Here is how that begins, what ends it, how fast it is shown, and the box in which the person chooses.
use super::super::watch::Speed;
use super::*;
use serde::{Deserialize, Serialize};

/// For so long the map stays where the person has moved it while the program plays.
const LOOKS: Duration = Duration::from_secs(8);
/// So long each order stands at the slow speed.
const SLOW: Duration = Duration::from_millis(900);

/// How far it goes without asking.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(in crate::client) enum Span {
    /// All of this turn but its end.
    Turn,
    /// Turn after turn, until one of the ticked matters comes up.
    #[default]
    Important,
    /// Turn after turn to the end of the scenario.
    Always,
}

impl Span {
    pub(super) const ALL: [Self; 3] = [Self::Turn, Self::Important, Self::Always];

    pub(super) fn name(self) -> &'static str {
        match self {
            Self::Turn => "This turn",
            Self::Important => "Until something important",
            Self::Always => "Until I stop it",
        }
    }

    /// Below its button in the box.
    pub(super) fn about(self) -> &'static str {
        match self {
            Self::Turn => "It does all of this turn and stops before the turn ends.",
            Self::Important => "Turn after turn. \"What stops it\" says what is important.",
            Self::Always => "Turn after turn to the end of the scenario. It asks nothing.",
        }
    }

    /// While it goes on.
    pub(super) fn going(self) -> &'static str {
        match self {
            Self::Turn => "It stops before this turn ends.",
            Self::Important => "It goes on until something important.",
            Self::Always => "It goes on until you stop it.",
        }
    }

    /// As the record has it.
    fn word(self) -> &'static str {
        match self {
            Self::Turn => "this turn",
            Self::Important => "until something important",
            Self::Always => "until stopped",
        }
    }
}

impl Client {
    /// How fast it is to be shown, while the program plays by itself.
    pub(in crate::client) fn pace(&self) -> Option<Speed> {
        self.program_plays_on().then_some(self.stops.speed)
    }

    /// Steps are short: as the person has it in the options, or as they let the program play.
    pub(in crate::client) fn slides_fast(&self) -> bool {
        self.options.fast_slide || matches!(self.pace(), Some(Speed::Fast | Speed::Fastest))
    }

    /// Nothing of it is shown step by step.
    pub(in crate::client) fn shows_no_steps(&self) -> bool {
        self.pace() == Some(Speed::Fastest)
    }

    /// At the slow speed the next order waits a moment.
    pub(super) fn rests_between(&self) -> Option<Duration> {
        let t = self.together.as_ref()?;
        let since = t.given.filter(|_| self.pace() == Some(Speed::Slow))?;
        SLOW.checked_sub(since.elapsed()).filter(|d| !d.is_zero())
    }

    /// The person moves the map by hand and is to see what they look for.
    pub(in crate::client) fn looks_around(&self) -> bool {
        let t = self.together.as_ref().filter(|t| t.mode == Mode::PlaysOn);
        t.is_some_and(|t| t.looked.is_some_and(|l| l.elapsed() < LOOKS))
    }

    pub(in crate::client) fn has_looked(&mut self) {
        if let Some(t) = &mut self.together {
            t.looked = Some(Instant::now());
        }
    }

    /// "turn 5 of 111".
    pub(super) fn turn_words(&self) -> String {
        let turn = self.turn_now();
        let last = self.last_turn().filter(|last| *last >= turn);
        let last = last.map_or_else(String::new, |last| format!(" of {last}"));
        format!("turn {turn}{last}")
    }

    /// The box in which the person says how far it is to go; what was chosen last is in the frame.
    pub(super) fn ask_how_far(&mut self) -> Result<(), String> {
        if self.loaded.is_none() {
            return Err("Start a game first".into());
        }
        self.open(Modal::Together(Sheet::Play));
        let at = Span::ALL.iter().position(|s| *s == self.stops.span);
        self.focus_button = at.unwrap_or(0);
        Ok(())
    }

    /// What Enter does in that box.
    pub(in crate::client) fn play_as_last(&mut self) -> Result<(), String> {
        self.together_does(Do::Play(self.stops.span))
    }

    /// The digits in that box.
    pub(super) fn how_far_key(&self, key: &str) -> Option<Span> {
        if !matches!(self.modal, Some(Modal::Together(Sheet::Play))) {
            return None;
        }
        let n: usize = key.parse().ok()?;
        Span::ALL.get(n.checked_sub(1)?).copied()
    }

    /// The program goes on by itself from here, whatever stands there now: the list, a proposal, or the person's own play.
    pub(super) fn let_it_play(&mut self, span: Span) -> Result<(), String> {
        self.modal = None;
        if self.stops.span != span {
            self.stops.span = span;
            self.keep_stops();
        }
        if self.together.is_none() {
            self.program_on()?;
        }
        if span == Span::Turn && self.proposes_the_end() {
            let done = "All of this turn is done. Only its end is left.";
            if let Some(t) = &mut self.together {
                t.stopped = Some(done.into());
            }
            self.status = done.into();
            return Ok(());
        }
        if let (Some(k), Some(l)) = (&mut self.keeper, &self.loaded) {
            k.record.person(&l.session);
            k.record.plays_on(&l.session, span.word());
        }
        let turn = self.turn_now();
        let Some(t) = &mut self.together else {
            return Ok(());
        };
        let talks = (t.waiting.as_ref())
            .is_some_and(|p| p.words.unit.is_none() && p.words.matters.contains(&Matter::Treaty));
        if talks {
            t.talks = Some(turn);
        }
        (t.span, t.looked, t.boxed, t.given) = (span, None, None, None);
        t.doing = Vec::new();
        let (mode, drafts) = (t.mode, t.drafting.is_some());
        if self.plan_waits() {
            // What is ticked there, and the person's own hand, hold for the day.
            self.do_the_plan();
        } else if drafts || mode == Mode::ByHand {
            if let Some(t) = &mut self.together {
                t.drafting = None;
            }
            self.go_on(Mode::PlaysOn);
        }
        if let Some(t) = &mut self.together {
            (t.mode, t.stopped) = (Mode::PlaysOn, None);
        }
        self.status = "The program plays. Any key or a click on the map stops it.".into();
        // What stands there now is taken with it.
        self.take_it()
    }

    /// The person wants to play: at once, whatever stands on the screen.
    pub(super) fn i_play(&mut self) {
        if self.box_that_tells() {
            self.modal = None;
        }
        self.by_hand();
        self.status = "You play. J gives the word back to the program.".into();
    }

    /// Any key or click on the map stops a program that plays on, and does nothing else. Whether it did. What is for the
    /// playing itself, or only moves the map, does not stop it.
    pub(in crate::client) fn stop_playing_on(&mut self, input: &Input) -> bool {
        if !self.program_plays_on() {
            return false;
        }
        let boxed = self.modal.is_some() || self.city_open || self.menu.is_some();
        match input {
            Input::Click { x, y } | Input::DoubleClick { x, y, .. } => {
                let hit = self.card_keys_now().into_iter();
                let hit = hit.filter(|b| b.contains(*x, *y)).map(|b| b.action).next();
                if let Some(Action::Together(what)) = hit {
                    if what == Do::IPlay && boxed {
                        self.i_play();
                        return true;
                    }
                    return false;
                }
                // The small map and its switches.
                let (ox, oy, w, h) = self.overview_rect();
                let there = (ox..ox + w).contains(x) && (oy..oy + h).contains(y);
                if !boxed && !self.alone() && there {
                    self.has_looked();
                    return false;
                }
            }
            Input::Key { key } => {
                let key = key.strip_prefix("Digit").unwrap_or(key);
                if matches!(key, "1" | "2" | "3" | "4" | "y" | "Escape") {
                    return false;
                }
            }
            Input::Drag { .. } | Input::RightClick { .. } => {}
            _ => return false,
        }
        // A box that has opened in between is answered as ever.
        if boxed {
            return false;
        }
        self.it_stops("You have stopped it.");
        self.status = "The program asks again before each order.".into();
        true
    }

    /// The program asks from here on, and says why.
    pub(super) fn it_stops(&mut self, why: &str) {
        if let Some(t) = &mut self.together {
            t.mode = Mode::Asks;
            t.stopped = Some(why.into());
            t.going = None;
            if let Some(plan) = t.plan.as_mut().filter(|p| p.doing) {
                plan.halted = true;
            }
        }
    }

    /// The keys that work while it plays.
    pub(super) fn playing_key(&mut self, key: &str) -> Option<Result<(), String>> {
        if !self.program_plays_on() {
            return None;
        }
        let what = match key {
            "Escape" => Do::IPlay,
            _ => Do::Pace(
                Speed::ALL
                    .get(key.parse::<usize>().ok()?.checked_sub(1)?)?
                    .0,
            ),
        };
        Some(self.together_does(what))
    }

    /// What of an order stops a program that plays on.
    pub(super) fn what_stops(&self, span: Span, words: &Words) -> Option<Matter> {
        let turn = self.turn_now();
        let talks = self
            .together
            .as_ref()
            .is_some_and(|t| t.talks == Some(turn));
        words.matters.iter().copied().find(|m| match span {
            Span::Turn => *m == Matter::EndOfTurn,
            // A talk has many steps. Who let it go on at one of them has left this turn's talks to it, but no step to war.
            Span::Important if *m == Matter::Treaty && talks && words.unit.is_none() => false,
            Span::Important => self.stops.stops(*m),
            Span::Always => false,
        })
    }

    /// The cities of ours, by slot, with more enemies within two steps who can attack than guards in them: one unguarded
    /// city with an enemy near is such a one.
    pub(super) fn in_danger(&self, v: &HumanView) -> BTreeSet<usize> {
        let o = &v.observation;
        let Some(l) = &self.loaded else {
            return BTreeSet::new();
        };
        let rules = l.session.rules_in_force();
        let foes: Vec<_> = (o.units.iter())
            .filter(|u| u.owner != o.civ && Self::at_war_with(v, u.owner))
            .filter(|u| rules.unit_attack(usize::from(u.type_id)).unwrap_or(0) > 0)
            .filter(|u| rules.unit_domain(usize::from(u.type_id)) == Some(0))
            .collect();
        let own = o.cities.iter().filter(|c| c.owner == o.civ);
        own.filter(|c| {
            let near = foes.iter().filter(|u| self.near(c, (u.x, u.y))).count();
            let here = |u: &&engine::player::UnitView| {
                u.owner == o.civ && (u.x, u.y) == (c.x, c.y) && words::guards(rules, u)
            };
            near > o.units.iter().filter(here).count()
        })
        .map(|c| c.index)
        .collect()
    }

    /// Within two steps of a city of ours.
    pub(super) fn beside_a_city(&self, v: &HumanView, at: (u16, u16)) -> bool {
        let o = &v.observation;
        let mut own = o.cities.iter().filter(|c| c.owner == o.civ);
        own.any(|c| self.near(c, at))
    }

    fn near(&self, c: &engine::player::CityView, at: (u16, u16)) -> bool {
        let map = |at| engine::several_maps::split(at).0;
        let across = self.across((c.x, c.y), at).abs();
        let down = f64::from(c.y.abs_diff(at.1));
        map((c.x, c.y)) == map(at) && (across + down) / 2. <= 2.
    }
}
