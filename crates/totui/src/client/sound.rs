//! What is to be heard (#322): cues made from what the client knows already, for the adapters to play.
//!
//! A cue has a number, like the entries of the list of events: an adapter plays those above the last it has heard, so a
//! refresh or a new page plays nothing again. Nothing here reaches the engine or a saved game.
//!
//! Which file belongs to which cue is read from the original's program: `docs/sounds.md`, whose sections are named here, and
//! `docs/evidence/sounds.json`.

use std::collections::{BTreeMap, VecDeque};
use std::sync::Arc;
use std::time::{Duration, Instant};

use engine::human::{Dispatch, Notice, Sight, Work};
use engine::player::OrderResult;
use engine::production::Built;

use super::*;
use crate::sounds::{Pcm, Place, SoundFiles};

/// So many begin in one second at most, the weightiest first; the scenario's own come besides.
const A_SECOND: usize = 4;
/// At the fastest speed of a watched game, where a round takes half a second.
const A_SECOND_FAST: usize = 1;
/// So many of the scenario's own in one go.
const OWN: usize = 3;
/// The frame keeps the last cues for an adapter that was busy.
const KEPT: usize = 24;
/// Of the decoded files so many samples are kept.
const SAMPLES_KEPT: usize = 24 * 1024 * 1024;
/// The name of a sound that is made here, to judge the loudness by and to hear whether anything is heard.
pub(super) const TONE: &str = "test tone";

/// The end of a fight is heard after its noise, and between them the gun, once for each time here. The original has it with
/// each explosion that it draws; here a battle has its own lengths ([`super::battles`]), so the times are ours.
const AFTER: u32 = 1200;
const GUN: [u32; 2] = [300, 750];

/// A sound for the adapters.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct SoundCue {
    pub serial: u64,
    /// The file, by the name it has in [`crate::sounds::SoundFiles`].
    pub name: String,
    /// Milliseconds until it begins.
    #[serde(skip_serializing_if = "is_zero")]
    pub after: u32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum Cue {
    /// `true` for a step that a rule forbids.
    Step(bool),
    Fight(Fight),
    Founded,
    /// The person took a city or lost it.
    CityFalls,
    /// No unit is left to move.
    NobodyLeft,
    /// By its id; also what a civ of others has finished.
    Finished(u8),
    /// A caravan, or another type, arrives; `true` where it helps to build a wonder.
    Caravan(u8, bool),
    Government,
    Sale,
    /// Bought, or a city renamed.
    Agreed,
    Disorder,
    Spy,
    UnitSabotaged,
    Nuke,
    /// A unit of this type is out of fuel.
    NoFuel(u8),
    LostAtSea,
    /// The person's Partisans rise about a lost city.
    Partisans,
    /// An audience with a civ opens.
    Audience(u8),
    /// A civ answers in it, by the key of its words.
    Answer(u8, &'static str),
    /// The city window shows something else.
    Look,
    /// A choice in the boxes before a game, and the game that begins after them.
    Confirmed,
    Begun,
    /// The scenario's own, by the name its author gives.
    Own(String),
    /// Something to judge the loudness by.
    Sample,
}

/// An attack by units' types.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Fight {
    pub(super) attacker: u8,
    pub(super) defender: Option<u8>,
    /// The attacker won, if it is decided already.
    pub(super) won: Option<bool>,
    pub(super) in_city: bool,
    /// Its end alone, after its noise was heard.
    pub(super) end: bool,
}

/// A wonder's id is this much above its slot.
const WONDERS: u8 = 40;
const MANHATTAN_PROJECT: u8 = WONDERS + 23;
/// By the leader's place in `@LEADERS`: whose drums a civ has.
const DRUMS: &[u8; 21] = b"CBCACCACACABCBCBCCBCA";

impl Cue {
    fn weight(&self) -> u8 {
        match self {
            Self::Own(_) | Self::Sample => 100,
            Self::Nuke => 95,
            Self::CityFalls | Self::Audience(_) => 90,
            Self::Answer(..) => 88,
            Self::Partisans => 62,
            Self::Finished(id) if *id >= WONDERS => 80,
            Self::Begun => 70,
            Self::Confirmed => 30,
            Self::Government => 75,
            Self::Disorder => 65,
            Self::Fight(_) => 60,
            Self::Founded => 55,
            Self::NoFuel(_) | Self::LostAtSea => 50,
            Self::Finished(_) => 40,
            Self::Caravan(..) | Self::Sale | Self::Agreed => 35,
            Self::Spy | Self::UnitSabotaged => 35,
            Self::NobodyLeft => 20,
            Self::Step(_) | Self::Look => 10,
        }
    }
}

/// What the client has heard of the game, and what is to be played.
#[derive(Default)]
pub(super) struct Hearing {
    pending: Vec<Cue>,
    out: VecDeque<SoundCue>,
    /// What sounds again and again: the drums of an audience, and with whom it is.
    drums: Option<(u8, SoundCue)>,
    serial: u64,
    /// When the last ones began.
    begun: Vec<Instant>,
    /// How much of the session is heard already.
    known: Known,
    /// A saved game has been loaded: what lies behind it is not heard again.
    loaded: bool,
    decoded: BTreeMap<String, Option<Arc<Pcm>>>,
    /// The installation's sounds before a game has brought its own, and the folder they are from.
    menu: Option<(String, SoundFiles)>,
}

/// In the place of a civ, whose drums they are: the start menu's.
const MENU: u8 = u8::MAX;

#[derive(Default)]
struct Known {
    scenario: u64,
    sights: u64,
    turn: Option<i16>,
    dispatches: u64,
    /// The question that stands, and whose it is.
    audience: Option<(u64, u8)>,
    /// The cities that celebrated at the last turn's begin.
    joy: Option<Vec<usize>>,
    /// The person had units left to move.
    moving: bool,
    /// Counted on, for the lot of the cheers: no number of the game's.
    cheers: usize,
}

impl Hearing {
    /// Another game is on the screen.
    pub(super) fn forget(&mut self) {
        self.known = Known::default();
        // The menu's own are of no game: they go on until one begins.
        self.pending.retain(|cue| *cue == Cue::Confirmed);
        self.drums.take_if(|d| d.0 != MENU);
        self.decoded.clear();
    }

    #[cfg(test)]
    pub(super) fn waiting_for_tests(&self) -> usize {
        self.pending.len()
    }

    pub(super) fn a_save_is_loaded(&mut self) {
        self.loaded = true;
    }

    pub(super) fn cue(&mut self, cue: Cue) {
        self.pending.push(cue);
    }
}

impl Client {
    pub(super) fn cue(&mut self, cue: Cue) {
        self.hearing.cue(cue);
    }

    /// The attack that an order may be: the unit's type, and what stands in its way.
    pub(super) fn who_fights(&self, command: &Command, v: &HumanView) -> Option<Fight> {
        let (unit, to) = match command {
            Command::Move { unit, to } | Command::MoveSure { unit, to } => (*unit, Some(*to)),
            Command::GoTo { unit, .. } => (*unit, None),
            _ => (self.active?, None),
        };
        let o = &v.observation;
        let own = o.units.iter().find(|u| u.index == unit.slot)?;
        let foe = to.and_then(|to| {
            let mut there = o.units.iter().filter(|u| (u.x, u.y) == to);
            there.find(|u| u.owner != o.civ)
        });
        Some(Fight {
            attacker: own.type_id,
            defender: foe.map(|u| u.type_id),
            won: None,
            in_city: o.cities.iter().any(|c| Some((c.x, c.y)) == to),
            end: false,
        })
    }

    /// What the person's own order did.
    pub(super) fn hear_order(&mut self, result: Option<&OrderResult>, fight: Option<Fight>) {
        let kind = fight.map_or(0, |f| f.attacker);
        let cue = match result {
            Some(OrderResult::Moved | OrderResult::GoToSet) => Cue::Step(false),
            Some(OrderResult::Attacked { won }) => {
                let Some(fight) = fight else { return };
                Cue::Fight(Fight {
                    won: Some(*won),
                    ..fight
                })
            }
            Some(OrderResult::MissileStrike { intercepted: false }) => Cue::Nuke,
            Some(OrderResult::Occupied { .. }) => Cue::CityFalls,
            Some(OrderResult::Founded(_)) => Cue::Founded,
            Some(OrderResult::ImprovementSold(_)) => Cue::Sale,
            Some(OrderResult::ProductionBought | OrderResult::CityRenamed) => Cue::Agreed,
            Some(OrderResult::GovernmentSet) => Cue::Government,
            Some(OrderResult::RouteEstablished(_)) => Cue::Caravan(kind, false),
            Some(OrderResult::WonderHelped(..)) => Cue::Caravan(kind, true),
            Some(OrderResult::MissionDone { .. } | OrderResult::Bribed { .. }) => Cue::Spy,
            Some(OrderResult::UnitSabotaged { .. }) => Cue::UnitSabotaged,
            Some(OrderResult::OutOfFuel { .. }) => Cue::NoFuel(kind),
            Some(OrderResult::LostAtSea { .. }) => Cue::LostAtSea,
            _ => return,
        };
        self.cue(cue);
    }

    /// The scenario's own sounds since the last time. In a watched game they wait for their place in the telling.
    pub(super) fn hear_scenario(&mut self) {
        let Some(l) = &self.loaded else { return };
        let (made, names) = l.session.scenario_sounds();
        let new = usize::try_from(made.saturating_sub(self.hearing.known.scenario));
        let new = new.unwrap_or(names.len()).min(names.len());
        let names = names[names.len() - new..].to_vec();
        self.hearing.known.scenario = made;
        for name in names {
            if !self.watching() {
                self.cue(Cue::Own(name));
            } else if !self.travelling() {
                self.tell_sound(name);
            }
        }
    }

    /// What is new in the person's game: the others' moves in sight, the turn's news, the cities' moods.
    fn hear_the_game(&mut self) {
        if let Some(v) = self.whole_view().filter(|_| !self.watching()) {
            self.hear_view(&v);
        }
    }

    pub(super) fn hear_view(&mut self, v: &HumanView) {
        let me = v.observation.civ;
        let new = usize::try_from(v.sight_serial.saturating_sub(self.hearing.known.sights));
        let new = new.unwrap_or(v.sights.len()).min(v.sights.len());
        self.hearing.known.sights = v.sight_serial;
        for seen in &v.sights[v.sights.len() - new..] {
            match &seen.sight {
                Sight::Battle {
                    attacker,
                    defender,
                    at,
                    won,
                    ..
                } => self.cue(Cue::Fight(Fight {
                    attacker: attacker.1,
                    defender: Some(defender.1),
                    won: Some(*won),
                    in_city: (v.observation.cities.iter()).any(|c| (c.x, c.y) == *at),
                    end: false,
                })),
                Sight::City { from, to, .. } if *from == Some(me) && *to != Some(me) => {
                    self.cue(Cue::CityFalls);
                }
                _ => {}
            }
        }
        let new = usize::try_from(
            v.dispatch_serial
                .saturating_sub(self.hearing.known.dispatches),
        );
        let new = new.unwrap_or(v.dispatches.len()).min(v.dispatches.len());
        self.hearing.known.dispatches = v.dispatch_serial;
        for told in &v.dispatches[v.dispatches.len() - new..] {
            match told {
                Dispatch::Wonder {
                    wonder,
                    work: Work::Built,
                    ..
                } => self.cue(Cue::Finished(WONDERS.saturating_add(*wonder))),
                Dispatch::CivDestroyed { .. } => {
                    self.play(&music::FUNERAL);
                }
                Dispatch::Partisans { .. } => self.cue(Cue::Partisans),
                Dispatch::Spoke { civ, key, .. } => self.cue(Cue::Answer(*civ, key)),
                _ => {}
            }
        }
        // The question itself is an answer too; it stands until the person has answered.
        let asked = match &v.decision {
            Some(Decision::Emissary { id, civ, key, .. }) => Some((*id, *civ, Some(*key))),
            Some(Decision::Talks { id, other, .. }) => Some((*id, *other, None)),
            _ => None,
        };
        if let Some((id, civ, key)) = asked {
            if self.hearing.known.audience.map(|a| a.1) != Some(civ) {
                self.cue(Cue::Audience(civ));
            }
            if self.hearing.known.audience.map(|a| a.0) != Some(id) {
                if let Some(key) = key {
                    self.cue(Cue::Answer(civ, key));
                }
            }
        }
        self.hearing.known.audience = asked.map(|a| (a.0, a.1));
        let turn = Some(v.observation.turn);
        let mine = v.phase == Phase::Human;
        if mine && self.hearing.known.turn != turn {
            self.hearing.known.turn = turn;
            for notice in &v.notices {
                match notice {
                    Notice::Production(_, Built::Wonder(w)) => {
                        self.cue(Cue::Finished(WONDERS.saturating_add(*w)));
                    }
                    Notice::Production(_, Built::Improvement(i)) => self.cue(Cue::Finished(*i)),
                    _ => {}
                }
            }
            let cities = self.loaded.as_ref().map(|l| l.session.city_moods());
            let cities = cities.unwrap_or_default();
            if cities.iter().any(|c| c.1) {
                self.cue(Cue::Disorder);
            }
            // "We love the king" day has no sound, but its music.
            let joy = cities.iter().filter(|c| c.2).map(|c| c.0).collect();
            let before = self.hearing.known.joy.replace(joy).unwrap_or_default();
            let known = self.hearing.known.joy.iter().flatten();
            if known.clone().any(|id| !before.contains(id)) {
                self.play(&music::JOY);
            }
        }
        let moving = mine && self.can_still_move(v);
        if std::mem::replace(&mut self.hearing.known.moving, moving) && mine && !moving {
            self.cue(Cue::NobodyLeft);
        }
    }

    /// After each input: takes up what is new and chooses what is heard of it.
    pub(super) fn listen(&mut self) {
        self.look_for_the_menus_sounds();
        self.hear_scenario();
        self.hear_the_game();
        self.choose();
    }

    #[cfg(test)]
    pub(super) fn choose_for_tests(&mut self) {
        self.choose();
    }

    fn choose(&mut self) {
        let mut pending = std::mem::take(&mut self.hearing.pending);
        self.beat_the_drums();
        let past = std::mem::take(&mut self.hearing.loaded);
        self.sync_music(past);
        if past || !self.options.sound {
            return;
        }
        pending.sort_by_key(|cue| std::cmp::Reverse(cue.weight()));
        let now = Instant::now();
        let fastest = self.at_the_fastest();
        let hearing = &mut self.hearing;
        hearing
            .begun
            .retain(|t| now.duration_since(*t) < Duration::from_secs(1));
        let most = if fastest { A_SECOND_FAST } else { A_SECOND };
        let mut room = most.saturating_sub(hearing.begun.len());
        let mut own = OWN;
        let mut chosen: Vec<(String, u32)> = Vec::new();
        for cue in pending {
            let its_own = matches!(cue, Cue::Own(_) | Cue::Sample);
            let room = if its_own { &mut own } else { &mut room };
            if *room == 0 {
                continue;
            }
            let mut files = self.files_of(&cue);
            // Two at once are but louder.
            files.retain(|new| !chosen.contains(new));
            if files.is_empty() {
                continue;
            }
            *room -= 1;
            if !its_own {
                self.hearing.begun.push(now);
            }
            chosen.extend(files);
        }
        for (name, after) in chosen {
            let hearing = &mut self.hearing;
            hearing.serial += 1;
            if hearing.out.len() == KEPT {
                hearing.out.pop_front();
            }
            let serial = hearing.serial;
            hearing.out.push_back(SoundCue {
                serial,
                name,
                after,
            });
        }
    }

    #[cfg(test)]
    pub(super) fn forget_the_noise_for_tests(&mut self) {
        self.hearing.begun.clear();
    }

    /// A cue's files, as many as there are, and when each begins.
    fn files_of(&mut self, cue: &Cue) -> Vec<(String, u32)> {
        let Some(l) = &self.loaded else {
            let name = match cue {
                Cue::Confirmed => self.sound_files().and_then(|s| s.find("Menuok")),
                Cue::Sample => Some(TONE.into()),
                _ => None,
            };
            return name.map(|name| (name, 0)).into_iter().collect();
        };
        // A scenario may exchange its Rules, and with them `@SOUNDS`, during the game.
        let (rules, sounds) = (l.session.rules_in_force(), &l.resources.sounds);
        let cheers = ["Cheers1", "Cheers2", "Cheers3"][self.hearing.known.cheers % 3];
        let one = match cue {
            Cue::Finished(MANHATTAN_PROJECT) => {
                let both = [("Newonder", 0), ("Largexpl", AFTER)].into_iter();
                return both
                    .filter_map(|(name, after)| Some((sounds.find(name)?, after)))
                    .collect();
            }
            Cue::Audience(civ) => {
                let fanfare = format!("Fanfare{}", l.session.audience_music(*civ).0 + 1);
                let name = sounds.find(&fanfare);
                return name.map(|name| (name, 0)).into_iter().collect();
            }
            Cue::Answer(civ, key) => {
                let drums = tone(key).and_then(|t| sounds.find(&self.drums_of(*civ, t)));
                return drums.map(|name| (name, 0)).into_iter().collect();
            }
            Cue::Fight(fight) => {
                let files = noise(rules, fight);
                let found = files.into_iter();
                return found
                    .filter_map(|(name, after)| Some((sounds.find(&name)?, after)))
                    .collect();
            }
            Cue::Own(name) => name,
            Cue::Sample => return vec![(TONE.into(), 0)],
            Cue::Step(false) | Cue::Look => "Movpiece",
            Cue::Partisans => "Infantry",
            Cue::Confirmed => "Menuok",
            Cue::Begun => "Menuend",
            Cue::Step(true) => "Neg1",
            Cue::Founded => "Bldcity",
            Cue::CityFalls => "Barracks",
            Cue::NobodyLeft => "Endoturn",
            Cue::Finished(id) => finished(*id).unwrap_or(cheers),
            Cue::Caravan(FREIGHT, _) => "Diesel",
            Cue::Caravan(_, false) => "Mrktplce",
            Cue::Caravan(_, true) => cheers,
            Cue::Government => "Newgovt",
            Cue::Sale => "Sell",
            Cue::Agreed => "Pos1",
            Cue::Disorder => "Civdisor",
            Cue::Spy => "Spysound",
            Cue::UnitSabotaged => "Smallexp",
            Cue::Nuke => "Nukexplo",
            Cue::NoFuel(..30) => "Engnsput",
            Cue::NoFuel(_) => "Jetsputr",
            Cue::LostAtSea => "Boatsink",
        };
        if one == cheers {
            self.hearing.known.cheers += 1;
        }
        sounds.find(one).map(|name| (name, 0)).into_iter().collect()
    }

    /// The last cues, for the frame; nothing while the sound is off.
    pub(super) fn cues(&self) -> Vec<SoundCue> {
        let on = self.options.sound;
        self.hearing.out.iter().filter(|_| on).cloned().collect()
    }

    /// A file of the drums of a civ's culture: `L` goes on and on, `Y`, `0` and `N` answer.
    fn drums_of(&self, civ: u8, what: char) -> String {
        let session = self.loaded.as_ref().map(|l| &l.session);
        let leader = session.map_or(0, |s| s.audience_music(civ).1);
        let culture = DRUMS.get(usize::from(leader)).map_or('C', |&c| c.into());
        format!("Drum{culture}{what}")
    }

    /// While a civ is spoken with its drums go on, from the end of the fanfare.
    fn beat_the_drums(&mut self) {
        let menu = self.loaded.is_none() && !self.closed;
        let with = match menu {
            true => Some(MENU),
            false => self.hearing.known.audience.map(|a| a.1),
        };
        if self.hearing.drums.as_ref().map(|d| d.0) == with {
            return;
        }
        self.hearing.drums = None;
        let Some(civ) = with else { return };
        if civ == MENU {
            let Some(name) = self.sound_files().and_then(|s| s.find("Menuloop")) else {
                return;
            };
            self.hearing.serial += 1;
            let serial = self.hearing.serial;
            self.hearing.drums = Some((
                MENU,
                SoundCue {
                    serial,
                    name,
                    after: 0,
                },
            ));
            return;
        }
        let fanfare = self.files_of(&Cue::Audience(civ)).pop();
        let fanfare = fanfare.and_then(|f| self.sound(&f.0));
        let after = fanfare.map_or(0, |pcm| (pcm.seconds() * 1000.) as u32);
        let sounds = self.loaded.as_ref().map(|l| &l.resources.sounds);
        let name = sounds.and_then(|s| s.find(&self.drums_of(civ, 'L')));
        let Some(name) = name else { return };
        self.hearing.serial += 1;
        let serial = self.hearing.serial;
        let drums = SoundCue {
            serial,
            name,
            after,
        };
        self.hearing.drums = Some((civ, drums));
    }

    /// What goes on and on until the frame names it no more.
    pub(super) fn drums(&self) -> Option<SoundCue> {
        let drums = self.hearing.drums.as_ref().map(|d| d.1.clone());
        drums.filter(|_| self.options.sound)
    }

    /// How loud, 0 to 10.
    pub(super) fn loudness(&self) -> u8 {
        if self.options.sound {
            self.options.volume.min(10)
        } else {
            0
        }
    }

    /// The files that sounds are taken from now: the game's, or before one the installation's.
    fn sound_files(&self) -> Option<&SoundFiles> {
        match &self.loaded {
            Some(l) => Some(&l.resources.sounds),
            None => self.hearing.menu.as_ref().map(|m| &m.1),
        }
    }

    /// Before a game: whether the folder that is entered has sounds for the start menu.
    fn look_for_the_menus_sounds(&mut self) {
        let home = self.home.trim();
        let known = self.hearing.menu.as_ref().is_some_and(|m| m.0 == home);
        if self.loaded.is_some() || known {
            return;
        }
        let mut files = SoundFiles::default();
        let root = Path::new(home).canonicalize().ok();
        if let Some(root) = root.filter(|_| !home.is_empty()) {
            files.add(Place::Installation, &root, &root);
        }
        let hearing = &mut self.hearing;
        hearing.menu = Some((home.to_string(), files));
        hearing.decoded.clear();
        hearing.drums = None;
    }

    /// What is in the file of a cue; `None` is silence.
    pub fn sound(&mut self, name: &str) -> Option<Arc<Pcm>> {
        if name == TONE {
            return Some(Arc::new(two_notes()));
        }
        if let Some(known) = self.hearing.decoded.get(name) {
            return known.clone();
        }
        let sounds = self.sound_files()?;
        // Only by the name that a cue has: nothing else is looked for.
        sounds.find(name).filter(|n| n == name)?;
        let pcm = sounds.read(name).map(Arc::new);
        let length = |p: &Option<Arc<Pcm>>| p.as_ref().map_or(0, |p| p.samples.len());
        let decoded = &mut self.hearing.decoded;
        if decoded.values().map(length).sum::<usize>() + length(&pcm) > SAMPLES_KEPT {
            decoded.clear();
        }
        decoded.insert(name.into(), pcm.clone());
        pcm
    }

    /// The adapter has no way to be heard: one line says what to do, and the game goes on in silence.
    pub fn sound_fails(&mut self, why: &str) {
        self.status = why.into();
        self.revision += 1;
    }

    pub(super) fn switch_sound(&mut self) {
        self.options.sound = !self.options.sound;
        let state = if self.options.sound { "on" } else { "off" };
        self.keep_sound_options(format!("Sound {state}."));
        self.sample();
    }

    pub(super) fn set_volume(&mut self, by: i8) {
        self.options.volume = self.options.volume.saturating_add_signed(by).min(10);
        self.keep_sound_options(format!("Volume {} of 10.", self.options.volume));
        self.sample();
    }

    /// Something to judge the loudness by.
    pub(super) fn sample(&mut self) {
        self.cue(Cue::Sample);
    }

    pub(super) fn keep_sound_options(&mut self, said: String) {
        self.status = match self.options.save(&self.saves) {
            Ok(()) => said,
            Err(why) => format!("{said} Not saved: {why}"),
        };
    }
}

/// Two notes of a third of a second, at half the full loudness.
fn two_notes() -> Pcm {
    const RATE: u32 = 22_050;
    let note = |pitch: f64| {
        (0..RATE / 3).map(move |i| {
            let at = f64::from(i) / f64::from(RATE);
            let fades = (1. - at * 3.) * (at * 200.).min(1.);
            ((at * pitch * std::f64::consts::TAU).sin() * fades * 16_384.) as i16
        })
    };
    Pcm {
        rate: RATE,
        channels: 1,
        samples: note(523.25).chain(note(784.)).collect(),
    }
}

/// How a civ's words sound: `Y` agrees, `0` is lukewarm, `N` refuses or threatens; `tones` in the evidence. No others sound.
pub(super) fn tone(key: &str) -> Option<char> {
    Some(match key {
        "ACCEPT" | "ALLIANCE" | "ALLYPLEA" | "CEASEFIRE" | "DOODY" | "DOODYALLY" | "GIVEMORE"
        | "GIVEMOREALLY" | "GIVEMORECIV" | "HOWDY" | "HOWDYALLY" | "HOWDYPEACE" | "MAPYES"
        | "TREATY" | "WELCOME" | "WELCOMEALLY" | "WELCOMEPEACE" => 'Y',
        "ALLIANCENOPATIENCE"
        | "ALLIANCENOSMALL"
        | "ALLIANCENOTHANKS"
        | "ALLYBRAG"
        | "APOLOGIZE"
        | "ATWAR"
        | "EXCHANGEGIFT"
        | "EXCHANGEGIFT2"
        | "EXCHANGEPETTY"
        | "FEEBLE"
        | "FEEBLEALLY"
        | "HELLNOWEWONTGO"
        | "MAPNO"
        | "NOBETRAYWEAK"
        | "NOCONTACT"
        | "NOEXCHANGEMEDIUM"
        | "NOTORIOUSBIG"
        | "NOTORIOUSSMALL"
        | "NOVIOLATORS"
        | "OUTAHEREALLY"
        | "PATIENCE"
        | "PATIENCEALLY"
        | "PEACENOPATIENCE"
        | "PERHAPSBYE"
        | "PERHAPSSECRET0"
        | "PERHAPSSECRET1"
        | "PERHAPSSOLIDARITY"
        | "PERHAPSTHANKSANYWAY"
        | "PERHAPSTHROWIN0"
        | "PERHAPSTHROWIN1"
        | "SYMPATHY"
        | "UNFORTUNATE" => '0',
        "ACCURSEDUN" | "ACCURSEDWALL" | "ALLIANCENOBETRAY" | "ALLIANCENODISLIKE"
        | "ALLIANCENOWINNING" | "ATTITUDE" | "ATTITUDEALLY" | "ATTITUDEPEACE" | "BEGONE0"
        | "BEGONE1" | "CANCELALLY" | "CONTINUEWAR" | "ETERNALALLIES" | "GIVECASH" | "GIVECIV"
        | "GROVEL" | "KNOWNO" | "MERCBETRAY" | "MERCBETRAYALLY" | "MILITARYNO"
        | "NOEXCHANGEMAD" | "NOPEACE" | "NOTORIOUSHATE" | "OUTAHERE" | "OVERABARREL"
        | "PEACENOBETRAY" | "PEACENODISLIKE" | "PEACENOWINNING" | "PERHAPSDIDNTPROVE"
        | "PROVOKE0" | "PROVOKE1" | "PROVOKE2" | "REJECT0" | "RID0" | "TAUNTALLY" | "TRIBUTE0"
        | "TRIBUTE1" | "TRIBUTE2" | "TRIBUTE3" | "TRIBUTE8" | "TRIBUTE9" | "WASTING"
        | "WORTHLESS" => 'N',
        _ => return None,
    })
}

/// What the original refuses with a sound: closed ground, a zone of control, an attack by a unit without one, a city for a unit that cannot take it, a second
/// sale in a turn.
pub(super) const REFUSED: &[&str] = &[
    engine::movement::ZONE_REFUSED,
    engine::movement::CLOSED_REFUSED,
    "only ground units may occupy an enemy city",
    "This unit cannot attack.",
    "an improvement was already sold this turn",
];

const FREIGHT: u8 = 49;

/// What a city finishes: section 4, `production` in the evidence. The others are cheered.
fn finished(id: u8) -> Option<&'static str> {
    Some(match id {
        2 => "Barracks",
        9 => "Aqueduct",
        10 => "Newbank",
        11 => "Cathedrl",
        22 => "Stkmarkt",
        36..=38 => "Bldspcsh",
        39.. => "Newonder",
        _ => return None,
    })
}

/// The file that the Rules name for a type in `@SOUNDS`: its line, up to a space, a comma or a `;`. An empty line or one
/// that begins with `;` ends the section.
fn named_by_the_rules(rules: &tot_kit::Rules, kind: u8) -> Option<&str> {
    let lines = rules.section("SOUNDS")?.raw_lines.iter();
    let mut lines = lines.take_while(|l| !l.trim().is_empty() && !l.starts_with(';'));
    let line = lines.nth(usize::from(kind))?;
    let name = line.split([' ', '\t', ',', ';', '\r']).next()?;
    (!name.is_empty() && !name.starts_with('<')).then_some(name)
}

/// What an attack begins with, and the gun that is heard with its explosions: section 5.
pub(super) fn attack(
    rules: &tot_kit::Rules,
    kind: u8,
    against_air: bool,
) -> (Option<String>, Option<&'static str>) {
    if let Some(name) = named_by_the_rules(rules, kind) {
        return (Some(name.into()), None);
    }
    let id = usize::from(kind);
    let flags = rules.unit_flags(id).unwrap_or(0);
    let strength = rules.unit_attack(id).unwrap_or(0);
    let begins = |name: &str| (Some(name.to_string()), None);
    let jet = kind >= 30;
    match (kind, rules.unit_domain(id).unwrap_or(0)) {
        (54..=61, _) => begins(&format!("Extra{}", kind - 53)),
        (51..=53, _) => begins(&format!("Custom{}", kind - 50)),
        _ if flags & SPENT != 0 && strength >= 99 => (None, None),
        _ if flags & SPENT != 0 => begins("Missile"),
        (_, 1) if against_air => begins(if jet { "Jetcombt" } else { "Aircombt" }),
        (_, 1) if rules.unit_range(id) == Some(0) => begins("Helishot"),
        (_, 1) => begins(if jet { "Jetbomb" } else { "Divebomb" }),
        (_, 2) if flags & engine::air::FLAG_SUBMARINE != 0 => begins("Torpedos"),
        (37..=40, 2) => (None, Some("Navbttle")),
        (_, 2) => (None, Some("Biggun")),
        (17, _) => begins("Elephant"),
        (15 | 16 | 18 | 19, _) => begins("Swrdhors"),
        (20 | 21, _) => begins("Cavalry"),
        (7 | 9 | 10 | 11, _) => begins("Infantry"),
        (8 | 12 | 13 | 14, _) => begins("Mchnguns"),
        (23, _) => begins("Catapult"),
        (24..=26, _) => (Some("Fire---".into()), Some("Medgun")),
        (22, _) => (None, Some("Medgun")),
        _ => begins("Swordfgt"),
    }
}

/// The flag of a type that is destroyed after attacking.
const SPENT: u32 = 1 << 12;

/// What is heard when a unit of type `kind` falls: section 5, `fall` in the evidence. `shelter`: it defended in a city.
fn fall(rules: &tot_kit::Rules, kind: u8, shelter: bool, gun: bool) -> Option<&'static str> {
    let id = usize::from(kind);
    let missile = rules.unit_flags(id).unwrap_or(0) & SPENT != 0;
    if rules.unit_domain(id) == Some(1) && !shelter && !missile {
        return Some(if kind >= 30 { "Jetcrash" } else { "Divcrash" });
    }
    gun.then_some("Largexpl")
}

/// The files of a fight, and when each begins.
fn noise(rules: &tot_kit::Rules, fight: &Fight) -> Vec<(String, u32)> {
    let domain = |kind: u8| rules.unit_domain(usize::from(kind));
    let against_air = fight.defender.and_then(domain) == Some(1);
    let (begins, gun) = attack(rules, fight.attacker, against_air);
    let mut all = Vec::new();
    let mut after = 0;
    if !fight.end {
        all.extend(begins.map(|name| (name, 0)));
        all.extend(gun.iter().flat_map(|g| GUN.map(|at| (g.to_string(), at))));
        after = AFTER;
    }
    let fallen = match fight.won {
        Some(true) => fight.defender.map(|kind| (kind, fight.in_city)),
        Some(false) => Some((fight.attacker, false)),
        None => None,
    };
    let fell = fallen.and_then(|(kind, shelter)| fall(rules, kind, shelter, gun.is_some()));
    all.extend(fell.map(|name| (name.to_string(), after)));
    all
}
