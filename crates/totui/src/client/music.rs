//! The music (#322): which piece plays now. The adapters play it and say when it is over.
//!
//! As in the original (`docs/sounds.md`, section 6) one piece follows the other by lot, and events and scripts cut in. The lot is
//! drawn here, never from the game's numbers. A scenario whose scripts choose the music (`onSelectMusic`) is asked too, but by a
//! machine of its own on a copy of the board: nothing of the answer, its state or its random numbers reaches the game.

use std::collections::BTreeSet;
use std::sync::Arc;

use engine::events::Music;
use engine::scripts::{Hook, ScriptHost, ScriptNews};
use lua_host::LuaHost;

use super::*;

/// The disc's tracks from the second on, as ToTPP names their files.
const TRACKS: [&str; 13] = [
    "Funeral March",
    "Ode to Joy",
    "Crusade",
    "Alien",
    "Mongol Horde",
    "The Apocalypse",
    "Jurassic Jungle",
    "New World",
    "Tolkien",
    "Mars Expedition",
    "Jules Verne",
    "They're Here",
    "The Dome",
];
pub(super) const FUNERAL: Music = Music::Track(2);
pub(super) const JOY: Music = Music::Track(3);
/// Those in the background.
const BACKGROUND: std::ops::RangeInclusive<i32> = 4..=14;

/// The piece that plays, for the adapters. A new number is a new beginning.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Piece {
    pub serial: u64,
    /// The file, by the name it has in the folder `Music`.
    pub name: String,
}

#[derive(Default)]
pub(super) struct Musician {
    now: Option<Piece>,
    serial: u64,
    /// How many wishes of the scenario's are heard.
    heard: u64,
    track: i32,
    /// There is nothing to play until somebody asks for something.
    rests: bool,
    /// Files that could not be played.
    broken: BTreeSet<String>,
    /// The scenario's scripts once more, for the music alone.
    aside: Option<LuaHost>,
    lot: u64,
}

impl Musician {
    /// Another game is on the screen.
    pub(super) fn forget(&mut self) {
        // The numbers go on, or an adapter would take a new piece for the old one.
        *self = Self {
            serial: self.serial,
            lot: self.lot,
            ..Self::default()
        };
    }

    fn draw(&mut self, below: u64) -> u64 {
        if self.lot == 0 {
            let mut seed = [0; 8];
            let _ = getrandom::fill(&mut seed);
            self.lot = u64::from_le_bytes(seed) | 1;
        }
        self.lot ^= self.lot << 13;
        self.lot ^= self.lot >> 7;
        self.lot ^= self.lot << 17;
        self.lot % below
    }
}

impl Client {
    /// After each input. `past`: a saved game was loaded, and what lies behind it is not played again.
    pub(super) fn sync_music(&mut self, past: bool) {
        let Some(l) = &self.loaded else {
            self.musician.now = None;
            return;
        };
        let asked = l.session.scenario_music();
        let asked = asked.filter(|(n, _)| *n > self.musician.heard);
        let asked = asked.map(|(n, music)| (n, music.clone()));
        if let Some((n, _)) = asked {
            self.musician.heard = n;
        }
        if !self.options.music {
            (self.musician.now, self.musician.rests) = (None, false);
            return;
        }
        if let Some((_, music)) = asked.filter(|_| !past) {
            self.play(&music);
        }
        if self.musician.now.is_none() && !self.musician.rests {
            self.play_the_next();
        }
    }

    /// A piece begins at once, if its file is there; else what plays goes on.
    pub(super) fn play(&mut self, music: &Music) -> bool {
        let Some(l) = self.loaded.as_ref().filter(|_| self.options.music) else {
            return false;
        };
        let name = match music {
            Music::File(name) => name.as_str(),
            Music::Track(n) => {
                let track = usize::try_from(*n - 2).ok().and_then(|n| TRACKS.get(n));
                let Some(track) = track else { return false };
                track
            }
        };
        let musician = &mut self.musician;
        let name = l.resources.music.find(name);
        let Some(name) = name.filter(|n| !musician.broken.contains(n)) else {
            return false;
        };
        musician.serial += 1;
        let serial = musician.serial;
        (musician.now, musician.rests) = (Some(Piece { serial, name }), false);
        true
    }

    /// Pick Music: the disc's tracks whose files are there, by their numbers.
    pub(super) fn tracks(&self) -> Vec<(i32, &'static str)> {
        let Some(l) = &self.loaded else {
            return Vec::new();
        };
        let there = TRACKS.into_iter().zip(2..).map(|(name, n)| (n, name));
        there
            .filter(|(_, name)| l.resources.music.find(name).is_some())
            .collect()
    }

    /// Opens the list, or plays the track picked from it.
    pub(super) fn pick_music(&mut self, track: Option<i32>) -> Result<(), String> {
        if !self.options.music {
            return Err("The music is off: Shift+M".into());
        }
        let Some(track) = track else {
            if self.tracks().is_empty() {
                return Err("None of the disc's tracks is here: see the manual".into());
            }
            self.open(Modal::PickMusic);
            return Ok(());
        };
        if !self.play(&Music::Track(track)) {
            return Err("This piece cannot be played".into());
        }
        self.modal = None;
        Ok(())
    }

    /// The music of the last screen of a person's game, if it does not play already.
    pub(super) fn play_the_end(&mut self) {
        let name = self
            .loaded
            .as_ref()
            .and_then(|l| l.resources.music.find(TRACKS[1]));
        let plays = self.musician.now.as_ref().map(|p| &p.name);
        if name.is_some() && plays != name.as_ref() {
            self.play(&JOY);
        }
    }

    fn play_the_next(&mut self) {
        self.musician.now = None;
        let Some(l) = &self.loaded else { return };
        let there = |n: &i32| {
            let name = usize::try_from(*n - 2).ok().and_then(|n| TRACKS.get(n));
            name.is_some_and(|name| l.resources.music.find(name).is_some())
        };
        let chosen_by_scripts = l.resources.music_scripts.is_some();
        let last = self.musician.track;
        let mut lot: Vec<i32> = BACKGROUND
            .filter(|n| chosen_by_scripts || there(n))
            .collect();
        // Never the same twice running, where there is another.
        if lot.len() > 1 {
            lot.retain(|n| *n != last);
        }
        if l.resources.music.is_empty() || lot.is_empty() {
            self.musician.rests = true;
            return;
        }
        let track = lot[self.musician.draw(lot.len() as u64) as usize];
        self.musician.track = track;
        let played = match self.asked_of_scripts(track) {
            Some(music) => self.play(&music),
            None => self.play(&Music::Track(track)),
        };
        self.musician.rests = !played;
    }

    /// What the scenario's scripts want for this track, if they have a say in it.
    fn asked_of_scripts(&mut self, track: i32) -> Option<Music> {
        let l = self.loaded.as_ref()?;
        let files = Arc::clone(l.resources.music_scripts.as_ref()?);
        if self.musician.aside.is_none() {
            let host = LuaHost::new(files, self.musician.draw(u64::MAX));
            host.set_rules(l.session.rules_in_force());
            l.session.ask_aside(&host, Hook::Start);
            self.musician.aside = Some(host);
        }
        let host = self.musician.aside.as_ref()?;
        // What they had to say at the start, or to anything but this question, is no matter here.
        host.news();
        let l = self.loaded.as_ref()?;
        l.session.ask_aside(host, Hook::SelectMusic(track));
        host.news().into_iter().rev().find_map(|news| match news {
            ScriptNews::Music(music) => Some(music),
            _ => None,
        })
    }

    /// An adapter has come to the end of a piece, or could not play it.
    pub(super) fn music_is_over(&mut self, serial: u64, failed: bool) {
        let Some(piece) = self.musician.now.take_if(|p| p.serial == serial) else {
            return;
        };
        if failed {
            self.musician.broken.insert(piece.name);
        }
        self.play_the_next();
    }

    pub(super) fn piece(&self) -> Option<Piece> {
        self.musician.now.clone()
    }

    /// 0 to 10.
    pub(super) fn music_loudness(&self) -> u8 {
        if self.options.music {
            self.options.music_volume.min(10)
        } else {
            0
        }
    }

    /// The file of the piece that plays, by its name; no other is given out.
    pub fn music(&self, name: &str) -> Option<Vec<u8>> {
        self.musician.now.as_ref().filter(|p| p.name == name)?;
        self.loaded.as_ref()?.resources.music.bytes(name)
    }

    pub(super) fn switch_music(&mut self) {
        self.options.music = !self.options.music;
        let there = |c: &Self| {
            let music = c.loaded.as_ref().map(|l| &l.resources.music);
            music.is_some_and(|m| !m.is_empty())
        };
        let state = match (self.options.music, there(self)) {
            (true, true) => "Music on.",
            (true, false) => "Music on, but there are no pieces: see the manual.",
            _ => "Music off.",
        };
        self.keep_sound_options(state.into());
    }

    pub(super) fn set_music_volume(&mut self, by: i8) {
        let volume = &mut self.options.music_volume;
        *volume = volume.saturating_add_signed(by).min(10);
        let said = format!("Music: volume {volume} of 10.");
        self.keep_sound_options(said);
    }
}
