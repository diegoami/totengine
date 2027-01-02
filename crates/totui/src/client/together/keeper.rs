//! The record of every game of a scenario ([`crate::seat::record`]), written beside the saves as each turn begins and at
//! the end; and what the person has chosen to stop a program that plays on, kept beside them too.
use super::super::*;
use super::{Matter, Span};
use crate::client::teller::Pace;
use crate::seat::record::{Game, Record};
use crate::seat::world::World;
use crate::seat::Settings;
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;
use std::time::{Duration, Instant};

pub(in crate::client) struct Keeper {
    pub(super) record: Record,
    pub(super) path: PathBuf,
    /// The turn that has been written, and whether the end of the game has.
    turn: Option<i16>,
    ended: bool,
    /// What was in the file when it was written last, and when that was.
    written: (usize, usize),
    since: Instant,
}

impl Keeper {
    pub(super) fn new(record: Record, path: PathBuf) -> Self {
        Self {
            written: record.size(),
            record,
            path,
            turn: None,
            ended: false,
            since: Instant::now(),
        }
    }

    #[cfg(test)]
    pub(in crate::client) fn text_for_tests(&self, session: &HumanSession) -> String {
        self.record.text(session)
    }

    #[cfg(test)]
    pub(in crate::client) fn game_for_tests(&self) -> Game {
        self.record.game.clone()
    }

    fn write(&mut self, session: &HumanSession) -> Result<(), String> {
        self.record.write(session, &self.path)?;
        (self.written, self.since) = (self.record.size(), Instant::now());
        Ok(())
    }
}

/// So often at most while a program plays on without asking.
const OFTEN: Duration = Duration::from_secs(1);
/// The number of the file's form. Until the third everything stopped the program at first; what is chosen there beside the
/// matters is taken up, and of older ones nothing.
const FORM: u8 = 3;
const FORM_BEFORE: u8 = 2;
/// What is important from the start: the fate of the person's cities, and war and peace.
const IMPORTANT: [Matter; 3] = [Matter::Treaty, Matter::Danger, Matter::CityLost];

/// Which matters stop a program that plays on.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(in crate::client) struct Stops {
    form: u8,
    /// Those that do not, so that a new one stops until somebody switches it off.
    passes: BTreeSet<Matter>,
    /// A yes to a unit's first step is one to the rest of its way today, as far as nothing on it matters.
    pub(super) whole_way: bool,
    /// Each turn begins with the plan of the day.
    #[serde(default = "yes")]
    pub(super) list_first: bool,
    /// The program is not to sell buildings.
    #[serde(default)]
    pub(super) never_sell: bool,
    /// How far the program was let play last, and how fast that is shown.
    #[serde(default)]
    pub(super) span: Span,
    #[serde(default)]
    pub(in crate::client) pace: Pace,
}

fn yes() -> bool {
    true
}

impl Default for Stops {
    fn default() -> Self {
        Self {
            form: FORM,
            passes: (Matter::ALL.into_iter())
                .filter(|m| !IMPORTANT.contains(m))
                .collect(),
            whole_way: true,
            list_first: true,
            never_sell: false,
            span: Span::default(),
            pace: Pace::default(),
        }
    }
}

impl Stops {
    pub(super) fn stops(&self, matter: Matter) -> bool {
        !self.passes.contains(&matter)
    }

    pub(super) fn flip(&mut self, matter: Matter) {
        if !self.passes.remove(&matter) {
            self.passes.insert(matter);
        }
    }

    /// What is important as at first.
    pub(super) fn usual(&mut self) {
        self.passes = Self::default().passes;
    }

    fn path(saves: &Path) -> Option<PathBuf> {
        saves.parent().map(|p| p.join("together.json"))
    }

    pub(in crate::client) fn load(saves: &Path) -> Self {
        let read = || {
            let text = std::fs::read_to_string(Self::path(saves)?).ok()?;
            let mut stops: Self = serde_json::from_str(&text).ok()?;
            if stops.form == FORM_BEFORE {
                let now = Self::default();
                (stops.form, stops.passes) = (now.form, now.passes);
            }
            (stops.form == FORM).then_some(stops)
        };
        read().unwrap_or_default()
    }

    fn save(&self, saves: &Path) -> Result<(), String> {
        let path = Self::path(saves).ok_or("no folder")?;
        let folder = path.parent().ok_or("no folder")?;
        std::fs::create_dir_all(folder).map_err(|e| e.to_string())?;
        let text = serde_json::to_string(self).map_err(|e| e.to_string())?;
        std::fs::write(path, text).map_err(|e| e.to_string())
    }
}

/// Where the records are: beside the folder of the saves.
fn folder(saves: &Path) -> PathBuf {
    let beside = saves.parent().map(|p| p.join("records"));
    let path = beside.unwrap_or_else(|| "records".into());
    // As one can open it from anywhere.
    std::path::absolute(&path).unwrap_or(path)
}

impl Client {
    pub(in crate::client) fn keep_stops(&mut self) {
        if let Err(why) = self.stops.save(&self.saves) {
            self.status = format!("This choice is not kept: {why}.");
        }
    }

    /// Whose game runs now, as a record names it.
    fn game_of_record(&self, settings: Settings) -> Option<Game> {
        let session = &self.loaded.as_ref()?.session;
        let world = World::of(session);
        let (scenario, seed) = match (session.scenario_origin(), world) {
            (Some(origin), _) => (origin.path.clone(), origin.seed),
            (None, Some(w)) => (w.word(), w.config.gameplay_seed.into()),
            (None, None) => return None,
        };
        Some(Game {
            scenario,
            civ: session.glance().observation.civ,
            seed,
            opponents: session.seats(),
            settings,
            world,
        })
    }

    /// A new game has begun, of a scenario or on a world of its own: it is recorded from here on.
    pub(in crate::client) fn begin_the_record(&mut self, settings: Settings) {
        self.keeper = None;
        let Some(game) = self.game_of_record(settings) else {
            return;
        };
        let path = Record::free_path(&game, &folder(&self.saves));
        let edition = self.loaded.as_ref().map(|l| l.resources.edition());
        let mut record = Record::new(game, edition);
        if let Some(l) = &self.loaded {
            record.person(&l.session);
        }
        self.keeper = Some(Keeper::new(record, path));
        self.keep_the_record();
    }

    /// A saved game was opened: its record goes on, with all that the file beside the saves knows of who gave what. Where the
    /// file has more than the save, that was another way the game went, and it is left as it is.
    pub(in crate::client) fn take_up_the_record(&mut self) {
        self.keeper = None;
        let Some(l) = &self.loaded else { return };
        let of = |origin: &engine::human::ScenarioOrigin| Settings {
            all_maps: origin.all_maps,
            woman: origin.woman,
            leader: origin.leader,
            ..Settings::default()
        };
        let settings = l
            .session
            .scenario_origin()
            .map_or_else(Settings::default, of);
        let Some(game) = self.game_of_record(settings) else {
            return;
        };
        let Some(session) = self.loaded.as_ref().map(|l| &l.session) else {
            return;
        };
        if session.is_watched() {
            return;
        }
        let folder = folder(&self.saves);
        let known = Record::files_of(&game, &folder).into_iter();
        let known = known.filter_map(|path| {
            let text = std::fs::read_to_string(&path).ok()?;
            let (record, kept, left_out) = Record::again(&text, &game, session)?;
            Some((record, kept, left_out, path))
        });
        // The one that knows most of this game.
        let best = known.max_by_key(|(_, kept, left_out, _)| (*kept, usize::MAX - left_out));
        let (record, path) = match best {
            Some((record, _, 0, path)) => (record, path),
            Some((record, ..)) => (record, Record::free_path(&game, &folder)),
            None => {
                // A save is bound to the files it began with, so these are still the same.
                let edition = self.loaded.as_ref().map(|l| l.resources.edition());
                let mut record = Record::new(game.clone(), edition);
                record.person(session);
                (record, Record::free_path(&game, &folder))
            }
        };
        self.keeper = Some(Keeper::new(record, path));
        self.keep_the_record();
    }

    /// The window is being closed.
    #[cfg(feature = "desktop")]
    pub(in crate::client) fn closes(&mut self) {
        self.write_the_record();
        self.together = None;
    }

    /// Writes what has been ordered since the turn began: the person leaves the game, or takes up another.
    pub(in crate::client) fn write_the_record(&mut self) {
        let (Some(l), Some(k)) = (&self.loaded, &mut self.keeper) else {
            return;
        };
        // In the others' moves the board is between two turns, and a record stops at one's own.
        if l.session.phase() == Phase::Opponents || k.ended {
            return;
        }
        k.record.person(&l.session);
        if !k.record.is_empty() {
            if let Err(why) = k.write(&l.session) {
                self.status = format!("The record of this game was not written: {why}.");
            }
        }
    }

    /// After each input: whatever the person has said or ordered, and each yes, is in the file at once, so that it is there
    /// however the client ends. Only of a program that plays on up to a second may be missing.
    pub(super) fn write_what_is_new(&mut self) {
        let plays_on = self.program_plays_on();
        let new = self.keeper.as_ref().is_some_and(|k| {
            k.written != k.record.size() && (!plays_on || k.since.elapsed() > OFTEN)
        });
        if new {
            self.write_the_record();
        }
    }

    /// The same, and nobody plays any more. Where the record of a whole game lies is still to be told: its last screen leads
    /// to the start screen.
    pub(in crate::client) fn leave_the_record(&mut self) {
        self.write_the_record();
        (self.together, self.keeper) = (None, None);
    }

    /// Writes the record as a turn begins, and at the end of the game.
    pub(super) fn keep_the_record(&mut self) {
        let Some(v) = self.whole_view() else { return };
        let Some(k) = &mut self.keeper else { return };
        let over = v.phase != Phase::Human && v.phase != Phase::Opponents
            || self
                .loaded
                .as_ref()
                .is_some_and(|l| l.session.deadline().is_some());
        if !over && k.ended {
            // The person keeps playing after the end of a new game: so does the record.
            k.ended = false;
            self.record_is_saved = None;
        }
        let turn = v.observation.turn;
        let begins = v.phase == Phase::Human && k.turn != Some(turn);
        if !begins && (!over || k.ended) {
            return;
        }
        let points = v
            .cities
            .iter()
            .map(|c| i64::from(self.objective_points(&v, c.slot)))
            .sum();
        let (Some(l), Some(k)) = (&self.loaded, &mut self.keeper) else {
            return;
        };
        if begins || over {
            k.record.turn(&l.session, points);
        }
        k.turn = Some(turn);
        if k.record.is_empty() && !over {
            // Nobody has ordered anything yet: no file for a game that is only looked at.
            return;
        }
        let done = k.write(&l.session);
        let path = k.path.display().to_string();
        match done {
            Ok(()) if over && !k.ended => {
                k.ended = true;
                let line = format!("The record of this game is saved: {path}");
                self.notice_log.push((turn, line));
                let shares = self.keeper.as_ref().map_or((0, 0), |k| k.record.shares());
                self.record_is_saved = Some((path, shares));
            }
            Ok(()) => {}
            Err(why) => self.status = format!("The record of this game was not written: {why}."),
        }
    }

    /// Game, Save the record of this game; and where it is.
    pub(super) fn save_record(&mut self) -> Result<(), String> {
        let (Some(l), Some(k)) = (&self.loaded, &mut self.keeper) else {
            return Err("A game that you only watch is not recorded".into());
        };
        k.record.person(&l.session);
        let turn = l.session.glance().observation.turn;
        k.write(&l.session)?;
        let remarks = k.record.remarks();
        let path = k.path.display().to_string();
        let shares = self.keeper.as_ref().map_or((0, 0), |k| k.record.shares());
        self.show_where_the_record_is(&path, Some((turn, remarks)), shares);
        Ok(())
    }

    pub(super) fn show_where_the_record_is(
        &mut self,
        path: &str,
        so_far: Option<(i16, usize)>,
        (program, person): (usize, usize),
    ) {
        let mut lines = vec![match so_far {
            Some((turn, remarks)) => format!(
                "Up to turn {turn}, with {remarks} {} of yours. It goes on being written each turn.",
                if remarks == 1 { "remark" } else { "remarks" }
            ),
            None => "The whole game is in it, to its end.".into(),
        }];
        if program > 0 {
            lines.push(format!(
                "The program gave {program} orders, and you gave {person} of your own."
            ));
        }
        lines.push(String::new());
        // Whole, however long it is.
        let letters: Vec<char> = path.chars().collect();
        lines.extend(letters.chunks(60).map(|c| c.iter().collect::<String>()));
        lines.push(String::new());
        lines.push(
            "To have the program learn from it, attach this file in a chat with Claude.".into(),
        );
        self.open(Modal::Notice {
            title: "The record of this game",
            lines,
        });
    }

    /// The game is over and its last boxes have been read: where the record of it is.
    pub(in crate::client) fn tell_of_the_record(&mut self) {
        let plays = |s: &HumanSession| {
            matches!(s.phase(), Phase::Human | Phase::Opponents) && s.deadline().is_none()
        };
        if self.loaded.as_ref().is_some_and(|l| plays(&l.session)) {
            // They keep playing, and the record goes on.
            self.record_is_saved = None;
        }
        // The last words of a scenario's author come first.
        let shown = self.glance().is_none_or(|v| match v.ending {
            Some(e) => self.ending_seen == Some((e.turn, e.cause.name())),
            None => self.end_shown || v.game_over.is_none(),
        });
        let said = shown && self.event_boxes.is_empty() && self.picture_boxes.is_empty();
        let free = self.modal.is_none() && !self.city_open && !self.advancing;
        if free && said {
            if let Some((path, shares)) = self.record_is_saved.take() {
                self.show_where_the_record_is(&path, None, shares);
            }
        }
    }

    /// What the person has typed is kept, with where they are.
    pub(in crate::client) fn keep_the_remark(&mut self) -> Result<(), String> {
        let text = self.entry.trim().to_string();
        if text.is_empty() {
            return Err("Type a remark first, or Esc".into());
        }
        let (unit, place) = self.remark_goes_to();
        let proposal = self.together.as_ref().and_then(|t| t.waiting.as_ref());
        let proposal = proposal.map(|p| (p.number, p.order.clone()));
        let (Some(l), Some(k)) = (&self.loaded, &mut self.keeper) else {
            return Err("A game that you only watch is not recorded".into());
        };
        let proposal = proposal.as_ref().map(|(n, order)| (*n, order));
        k.record.person(&l.session);
        k.record.remark(&l.session, &text, unit, place, proposal);
        k.write(&l.session)?;
        self.modal = None;
        self.status = "Your remark is in the record of this game.".into();
        Ok(())
    }
}
