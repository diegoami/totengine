//! A recorded game in the watching screen: one side is played by the orders of a file ([`crate::seat::Recorded`]), and
//! what happens is told as in any watched game. The game runs in a session of its own, as when it was played; the
//! screen's session only looks on ([`HumanSession::look_on`]).

use super::*;
use crate::seat::{self, Recorded};
use std::path::Path;

/// How the recorded game ended here.
#[derive(Debug, Clone, PartialEq, Eq)]
enum End {
    /// On the recorded board, on another, or the file names none.
    Board(Option<bool>),
    /// Where the record stops, before the scenario does: on the recorded board, or on another.
    Stopped(bool),
    /// This build does not play it to its end.
    Broken(String),
}

/// What has come of opening a record.
pub(in crate::client) enum Started {
    /// It is shown, and followed is whom a word named.
    Shows(Option<Follow>),
    /// Nothing yet: the scenario here is of another edition, in a player's words.
    OtherEdition(String),
}

pub(super) struct Played {
    recorded: Recorded,
    /// The side that is played, and what it is called.
    pub(super) civ: u8,
    side: String,
    player: HumanSession,
    end: Option<End>,
    /// The end has been told as well.
    said: bool,
}

impl std::fmt::Debug for Played {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "Played({}, {:?})", self.civ, self.end)
    }
}

impl Played {
    /// The recorded game at its start, and the session that looks on.
    pub(super) fn begin(
        resources: &Resources,
        files: &crate::resources::ScenarioFiles,
        recorded: &Recorded,
        identity: &str,
    ) -> Result<(HumanSession, Self), String> {
        let (civ, seed) = (recorded.civ, recorded.seed);
        let player = recorded.begin(resources, files, civ, identity)?;
        // Its own game is only there to be put aside, so the simplest bot will do.
        let bots = AiPolicy::BuiltIn1.into();
        let screen = crate::watched::session(resources, files, civ, bots, None, seed)?;
        Self::looked_on(screen, player, recorded)
    }

    /// The same of a new game on a generated world.
    pub(super) fn begin_world(
        resources: &Resources,
        recorded: &Recorded,
    ) -> Result<(HumanSession, Self), String> {
        let player = recorded.begin_world(resources)?;
        let world = recorded.world.ok_or("it is a scenario's")?;
        let (rules, events) = (resources.rules.clone(), resources.kind_events());
        let (civ, bots) = (recorded.civ, AiPolicy::BuiltIn1);
        let screen =
            HumanSession::watch_generated_with_events(world.config, rules, events, civ, bots)?;
        Self::looked_on(screen, player, recorded)
    }

    fn looked_on(
        mut screen: HumanSession,
        mut player: HumanSession,
        recorded: &Recorded,
    ) -> Result<(HumanSession, Self), String> {
        let civ = recorded.civ;
        screen.look_on(&mut player)?;
        let played = Self {
            recorded: recorded.clone(),
            civ,
            side: screen.watched_name(civ),
            player,
            end: None,
            said: false,
        };
        Ok((screen, played))
    }

    /// Nothing is left to play or to tell.
    pub(super) fn done(&self) -> bool {
        self.said
    }

    pub(super) fn ended(&self) -> bool {
        self.end.is_some()
    }

    /// The next step of the game `screen` looks on at; none when it has ended.
    pub(super) fn step(&mut self, screen: &mut HumanSession) -> Option<WatchStep> {
        if self.end.is_some() {
            return None;
        }
        let recorded = &mut self.recorded;
        let (went, step) = screen.played_step(&mut self.player, |player| recorded.step(player));
        let board = screen.deadline().map(|d| d.board.checksum());
        self.end = match (went, board) {
            (Err(why), _) => Some(End::Broken(why)),
            (_, Some(_)) if self.recorded.unfinished() => {
                Some(End::Broken("it was over before its last order".into()))
            }
            (_, Some(board)) => Some(End::Board(self.recorded.board.map(|b| b == board))),
            (Ok(true), None) => None,
            (Ok(false), None) if self.recorded.stops.is_some() && !self.recorded.unfinished() => {
                let same = self.recorded.stops == Some(screen.board());
                Some(End::Stopped(same))
            }
            (Ok(false), None) => Some(End::Broken(
                "its orders end before the scenario does".into(),
            )),
        };
        Some(step)
    }

    /// A program plays to a plan; in a person's game nobody knows.
    pub(super) fn how(&self) -> &'static str {
        match self.recorded.by_person {
            true => "played by a person",
            false => "played to a plan",
        }
    }

    /// That this is another game than the recorded one, and where that one is to be seen.
    fn otherwise(&self) -> Vec<String> {
        let mut lines =
            vec!["This build of ToTEngine plays the recorded game otherwise.".to_string()];
        lines.push(match &self.recorded.commit {
            Some(commit) => {
                format!("To see it, use the build it was made with: git checkout {commit}")
            }
            None => "A recording belongs to the build it was made with; the file does not name it."
                .into(),
        });
        lines.extend(self.recorded.likely_cause().map(String::from));
        lines
    }

    /// What the end says of the recording, with the played side's own verdict when the scenario has given one.
    pub(super) fn end_lines(&self, verdict: Option<&str>) -> Vec<String> {
        let verdict = verdict.map_or(String::new(), |v| format!("{v}, "));
        let first = format!(
            "{}: {verdict}{}, by recorded orders.",
            self.side,
            self.how()
        );
        let last = match &self.end {
            Some(End::Board(Some(true))) => "The board is the recorded one, to the last unit.",
            Some(End::Stopped(true)) => "The record stops here, and the board is the recorded one.",
            Some(End::Board(None)) => {
                let mut lines = vec![first];
                lines.push("The file does not say which board it ended on.".into());
                // Nobody can tell whether this is the recorded game.
                if let Some(commit) = &self.recorded.commit {
                    lines.push(format!(
                        "It was made with the build {commit}; another may play it otherwise."
                    ));
                }
                return lines;
            }
            Some(End::Board(Some(false)) | End::Stopped(false)) => {
                let mut lines = vec![first];
                lines.extend(self.otherwise());
                return lines;
            }
            Some(End::Broken(why)) => {
                let mut lines = self.otherwise();
                lines.insert(1, format!("It stopped here: {why}."));
                return lines;
            }
            None => return vec![first],
        };
        vec![first, last.into()]
    }
}

impl Client {
    /// Shows the recorded game of a file, and whom `follow` names. `file` is a path of the computer, its scenario one of the Test of Time folder.
    /// Where that is of another edition than the recorded game's, it is only said, unless it is to be shown `anyway`.
    pub(in crate::client) fn start_replay(
        &mut self,
        file: &str,
        follow: Option<&str>,
        anyway: bool,
    ) -> Result<Started, String> {
        let wrong = |why: String| format!("--replay={file}: {why}");
        let recorded = Recorded::load(Path::new(file)).map_err(wrong)?;
        if recorded.world.is_some() {
            return self
                .show_recorded_world(recorded, follow, anyway)
                .map_err(wrong);
        }
        let path = self.scenario_named(&recorded.scenario).or_else(|why| {
            // Whoever recorded it may call the scenario's folder otherwise.
            let edition = recorded.edition.as_ref();
            let home = Path::new(self.home.trim());
            let found =
                edition.and_then(|e| crate::resources::recorded_start(home, &recorded.scenario, e));
            found.ok_or_else(|| wrong(why))
        })?;
        // Its orders were given on the first map, unless it says otherwise.
        let all_maps = recorded.settings.all_maps;
        self.pick_scenario_on(&path, Some(all_maps))
            .map_err(wrong)?;
        let Some(Modal::ScenarioStart(mut choice)) = self.modal.take() else {
            return Err(wrong("the client has no start box for its scenario".into()));
        };
        let civs = &choice.preflight.civs;
        let Some(seat) = civs.iter().position(|c| c.civ == recorded.civ) else {
            let civ = recorded.civ;
            return Err(wrong(format!("civilization {civ} is not in {path}")));
        };
        let names: Vec<_> = civs.iter().map(|c| (c.civ, c.name.clone())).collect();
        let follow = follow.map(|who| start::followed(who, &names)).transpose()?;
        choice.civ = seat;
        let other = self.show_recorded(&choice, recorded, anyway);
        Ok(match other.map_err(wrong)? {
            Some(said) => Started::OtherEdition(said),
            None => Started::Shows(follow),
        })
    }

    /// The same of a new game on a generated world.
    fn show_recorded_world(
        &mut self,
        mut recorded: Recorded,
        follow: Option<&str>,
        anyway: bool,
    ) -> Result<Started, String> {
        let options = recorded.world.ok_or("it is a scenario's")?.config.options;
        let packed = match options.pack {
            Some(pack) => self.modpack_of_a_save(pack, options.kind)?,
            None => None,
        };
        let (resources, atlas) = match packed {
            Some(packed) => packed,
            None => self.load_kind(options.kind)?,
        };
        recorded.compare(&resources);
        if let Some(other) = recorded.other_edition.as_ref().filter(|_| !anyway) {
            return Ok(Started::OtherEdition(other.said.clone()));
        }
        let (screen, played) = Played::begin_world(&resources, &recorded)?;
        let follow = follow
            .map(|who| start::followed(who, &screen.watched_civs()))
            .transpose()?;
        let (seed, civ) = (recorded.seed, recorded.civ);
        let opponents = recorded.opponents.against(civ);
        let side = Side::new(&played.side).the();
        self.report_return = None;
        self.begin(screen, resources, atlas)?;
        let origin = jump::Origin::RecordedWorld(Box::new(recorded));
        self.begin_watching(opponents, seed, civ, Follow::Civ(civ), origin);
        self.status = format!(
            "Watching a new game · {side} {}, by recorded orders, against {} · seed {seed}",
            played.how(),
            seats::who(&opponents)
        );
        if let Some(w) = self.watch.as_mut() {
            w.played = Some(Box::new(played));
        }
        Ok(Started::Shows(follow))
    }

    fn show_recorded(
        &mut self,
        choice: &scenario::ScenarioChoice,
        mut recorded: Recorded,
        anyway: bool,
    ) -> Result<Option<String>, String> {
        let (seed, opponents) = (recorded.seed, recorded.opponents);
        let seat = choice.preflight.civs.get(choice.civ);
        let civ = seat.ok_or("Choose a civilization")?.civ;
        recorded.civ = civ;
        let (mut resources, mut files, identity) = self.checked_scenario(choice)?;
        files.only = recorded.corrections;
        (files.difficulty, files.barbarians) = (recorded.difficulty, recorded.barbarians);
        let mut identity = identity;
        if recorded.settings != seat::Settings::default() {
            let home = self.home.clone();
            let settings = &recorded.settings;
            settings.take(Path::new(&home), &mut resources, &mut files, civ, seed)?;
            identity = resources.scenario_identity();
        }
        recorded.compare(&resources);
        if let Some(other) = recorded.other_edition.as_ref().filter(|_| !anyway) {
            return Ok(Some(other.said.clone()));
        }
        seat::refuses(opponents, &resources, &files, civ)?;
        let atlas = Atlas::load(&resources)?;
        let (screen, played) = Played::begin(&resources, &files, &recorded, &identity)?;
        let side = Side::new(&played.side).the();
        let bytes = files.bytes.clone();
        let origin = jump::Origin::Recorded(Box::new(files), Box::new(recorded), identity.clone());
        self.enter_scenario(resources, atlas, screen, identity, bytes)?;
        let opponents = opponents.against(civ);
        self.begin_watching(opponents, seed, civ, Follow::Civ(civ), origin);
        self.status = format!(
            "Watching {} · {side} {}, by recorded orders, against {} · seed {seed}",
            choice.path,
            played.how(),
            seats::who(&opponents)
        );
        if let Some(w) = self.watch.as_mut() {
            w.played = Some(Box::new(played));
        }
        Ok(None)
    }

    /// The end of the recorded game, after its last round: the scenario's result has a box of its own.
    pub(super) fn tell_replay_end(&mut self) {
        let Some(played) = self.watch.as_mut().and_then(|w| w.played.as_mut()) else {
            return;
        };
        played.said = true;
        let lines = played.end_lines(None);
        let broken = matches!(played.end, Some(End::Broken(_)));
        self.status = lines.last().cloned().unwrap_or_default();
        if broken {
            self.open(Modal::Notice {
                title: "The recorded game",
                lines,
            });
        }
    }
}
