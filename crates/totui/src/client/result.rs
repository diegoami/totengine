//! The end of a scenario (#856): the warning five turns before the deadline, and the result when it
//! is reached. Play goes on afterwards without a question, as in the original (`0x4740f9`).
//!
//! The board counted is [`engine::deadline::Deadline::board`], from before the events of that turn.
//! The lines are those of the original's score window for a scenario with objectives
//! (`0x42b99e..0x42bc93`, read, not executed), in its order; the last ones name the counting rule,
//! which the original does not say.

use std::path::Path;

use engine::deadline::Deadline;
use engine::victory::{
    date_step, objective_score, scenario_result, DateStep, ObjectiveCountRule, ObjectiveScore,
    ScenarioResult,
};

use super::ending::Screen;
use super::*;

pub(super) const PLAY_GOES_ON: &str = "The scenario is over; its result stands. You can play on.";

/// What has been shown of a scenario's end, and when it comes.
#[derive(Debug, Default)]
pub(super) struct ScenarioEnd {
    /// The deadline whose result was shown.
    shown: Option<i16>,
    warned: Option<i16>,
    /// The scenario's flags and turn limit, once read from its file.
    limit: Option<(u16, i16)>,
}

/// The flags and Maximum Turns of a scenario file; 0 without a limit.
pub(super) fn limit_of(snapshot: Option<&Vec<u8>>) -> (u16, i16) {
    snapshot
        .and_then(|bytes| tot_kit::parse_sav(bytes).ok())
        .and_then(|save| Some((save.research_settings.flags, save.calendar?.maximum_turns)))
        .unwrap_or_default()
}

/// The rule an installation counts by: ToTPP's `[MajorObjective]` when its `TOTPP.ini` switches it
/// on, else the unpatched game's.
pub(super) fn installed_rule(home: &str) -> ObjectiveCountRule {
    let ini = (!home.trim().is_empty())
        .then(|| std::fs::read(Path::new(home.trim()).join("TOTPP.ini")).ok())
        .flatten()
        .map(|bytes| tot_kit::latin1(&bytes))
        .unwrap_or_default();
    if major_objectives(&ini) {
        ObjectiveCountRule::TotppMajorObjectives
    } else {
        ObjectiveCountRule::Original
    }
}

fn major_objectives(ini: &str) -> bool {
    ini.lines()
        .map(str::trim)
        .skip_while(|l| !l.eq_ignore_ascii_case("[MajorObjective]"))
        .skip(1)
        .take_while(|l| !l.starts_with('['))
        .filter_map(|l| l.split_once('='))
        .any(|(key, value)| key.trim().eq_ignore_ascii_case("Enabled") && value.trim() == "1")
}

/// So many lines fit between a screen's title and its buttons.
const SCREEN_LINES: usize = 21;
const GAME_OVER: &str = "Game over. Save a checkpoint, load a game or start a new game.";

fn rule_lines(rule: ObjectiveCountRule) -> [&'static str; 2] {
    match rule {
        ObjectiveCountRule::Original => [
            "Counted as the unpatched game does: one point for each objective city.",
            "",
        ],
        ObjectiveCountRule::TotppMajorObjectives => [
            "Counted as the installed ToTPP does: one point for each objective city,",
            "three for each major objective.",
        ],
    }
}

/// A civ's adjective. A scenario's name table can hold scraps of older names where it should stand
/// ("ls" for the Huns); then, and where it repeats the plural, it is made from the plural.
pub(super) fn adjective_of(plural: &str, adjective: &str) -> String {
    let alike = (plural.chars().zip(adjective.chars()))
        .take_while(|(a, b)| a == b)
        .count();
    if alike >= 3 && adjective != plural {
        return adjective.into();
    }
    plural.strip_suffix('s').unwrap_or(plural).into()
}

/// A civ of the board as an adjective, "West Roman"; its plain name without one.
fn adjective(deadline: &Deadline, civ: i16) -> String {
    let board = &deadline.board;
    let entry = board.civs.iter().find(|c| i16::from(c.id) == civ);
    entry
        .map(|c| adjective_of(&c.plural, c.names.get(2).map_or("", String::as_str)))
        .unwrap_or_else(|| u8::try_from(civ).map_or_else(|_| String::new(), |c| board.civ_name(c)))
}

impl Client {
    /// Opens the warning and the result, each once and on its own turn. A game loaded later keeps
    /// quiet: the player has seen them.
    pub(super) fn sync_deadline(&mut self, v: &HumanView) {
        let turn = v.observation.turn;
        let Some(loaded) = &self.loaded else { return };
        let reached = loaded.session.deadline().map(|d| d.turn);
        if reached == Some(turn) && self.scenario_end.shown != reached {
            self.scenario_end.shown = reached;
            self.open_result();
            return;
        }
        let (flags, limit) = *self
            .scenario_end
            .limit
            .get_or_insert_with(|| limit_of(loaded.scenario_snapshot.as_ref()));
        if self.scenario_end.warned != Some(turn)
            && self.modal.is_none()
            && (v.phase == Phase::Human || self.watching())
            && date_step(flags, 0, limit, turn, 0) == DateStep::ScenarioWarning
        {
            self.scenario_end.warned = Some(turn);
            let lines = self.game_box("SCENARIOENDS").map_or_else(
                || vec!["The scenario ends in five turns.".into()],
                |b| b.text,
            );
            self.open(Modal::Notice {
                title: "Scenario rules",
                lines,
            });
        }
    }

    /// The game has been ended by an event or a script: once, after all the texts that came before, and in a watched game after
    /// all is told.
    pub(super) fn sync_event_end(&mut self, v: &HumanView) {
        let told = |c: &Self| !c.watching() || c.watch.as_ref().is_some_and(|w| w.told());
        let over = v.game_over.is_some() && v.ending.is_none() && !self.end_shown;
        if !over
            || self.modal.is_some()
            || self.city_open
            || !self.event_boxes.is_empty()
            || !told(self)
        {
            return;
        }
        let end = self.loaded.as_ref().and_then(|l| l.session.ended_board());
        let Some(end) = end else { return };
        self.end_shown = true;
        // A verdict only where the author asks for the original's closing screens: without them the original gives none, and by
        // its objectives a game that the author calls won can look lost.
        let judged = v.game_over.is_some_and(|over| over.endscreens);
        let date = self
            .date_label(&v.observation)
            .unwrap_or_else(|| format!("turn {}", end.turn));
        let mut below = vec![(
            false,
            format!("{date}. The scenario's author ends the game here."),
        )];
        let seat = self.judged_seat(&end);
        let rule = installed_rule(&self.home);
        let rules = self.loaded.as_ref().map(|l| &l.resources.rules);
        if let Some(result) = rules.and_then(|r| scenario_result(&end.board, r, seat, rule)) {
            if judged {
                self.result_lines(&mut below, &end, &result);
            } else {
                self.counted_lines(&mut below, &end, &result);
            }
            if result.objectives.is_some() {
                let how = rule_lines(rule).into_iter().filter(|l| !l.is_empty());
                below.extend(how.map(|l| (false, l.into())));
            }
        }
        let words = self.words_end.as_ref().or(self.last_words.as_ref());
        let words = words.filter(|(turn, _)| *turn + 1 >= v.observation.turn);
        let mut words = words.map_or_else(Vec::new, |(_, words)| {
            let mut words = event_lines(words);
            words.retain(|l| !l.trim().is_empty());
            words
        });
        // What an author says last matters most.
        let room = (SCREEN_LINES.saturating_sub(below.len()) as f64 * 20. - 12.)
            / super::ending::WORDS_LINE;
        let left_out = words.len().saturating_sub(room as usize);
        if left_out > 0 {
            words.drain(..=left_out.min(words.len() - 1));
            words.insert(0, "…".into());
        }
        self.menu = None;
        // The box with these same words, and what else was told of the round.
        if let Some(w) = self.watch.as_mut() {
            w.end_the_telling();
        }
        self.open(Modal::Ending(Screen {
            title: "The end of the scenario",
            words,
            lines: below,
            foot: self.played_at(),
            keep: None,
        }));
        self.status = self.game_over_line().into();
    }

    /// A watched game cannot be saved.
    pub(super) fn game_over_line(&self) -> &'static str {
        if self.watching() {
            "The scenario is over."
        } else {
            GAME_OVER
        }
    }

    /// The civ by whose side an end is counted: the person's; in a watched game, where it is nobody's seat, the side that
    /// the scenario is about, else the one the person follows.
    fn judged_seat(&self, deadline: &Deadline) -> u8 {
        let person = (self.loaded.as_ref()).map_or(1, |l| l.session.view().observation.civ);
        (deadline.board.scenario_objectives)
            .and_then(|o| o.protagonist())
            .and_then(|civ| u8::try_from(civ).ok())
            .or_else(|| self.watched_side())
            .filter(|_| self.watching())
            .map_or(person, |civ| self.played_side().unwrap_or(civ))
    }

    fn open_result(&mut self) {
        let Some(loaded) = &self.loaded else { return };
        let Some(deadline) = loaded.session.deadline() else {
            return;
        };
        let watching = self.watching();
        let board = &deadline.board;
        let seat = self.judged_seat(deadline);
        let rule = installed_rule(&self.home);
        let result = scenario_result(&deadline.board, &loaded.resources.rules, seat, rule);
        let (mut leader, mut civ, difficulty) = self.names();
        if let Some(entry) = board.civs.iter().find(|c| watching && c.id == seat) {
            leader = entry.names.first().cloned().unwrap_or_default();
            civ = board.civ_name(seat);
        }
        let date = self
            .date_label(&loaded.session.view().observation)
            .unwrap_or_else(|| format!("turn {}", deadline.turn));
        // The first line only: the installed box carries stray lines after it.
        let over = self
            .game_box("SCENARIOEND")
            .and_then(|b| b.text.into_iter().next())
            .unwrap_or_else(|| "The scenario is over.".into());
        let mut lines = vec![(false, over)];
        if let Some(b) = self.game_box("SCORE") {
            lines.extend(b.text.iter().map(|l| {
                let line = l
                    .replace("%STRING0", &leader)
                    .replace("%STRING1", &civ)
                    .replace("%STRING2", &date);
                (false, line)
            }));
        } else {
            lines.push((false, format!("{civ}, {date}")));
        }
        let verdict =
            (result.as_ref()).and_then(|r| r.objectives.as_ref().map(|o| o.verdict.name()));
        let recorded = self.recorded_end(verdict);
        let after = match recorded.last() {
            Some(line) => line.clone(),
            None => PLAY_GOES_ON.to_string(),
        };
        let mut status = after.clone();
        match &result {
            None => lines.push((
                false,
                "Its objectives lie on maps this client does not count, so there is no result."
                    .into(),
            )),
            Some(result) => {
                self.result_lines(&mut lines, deadline, result);
                self.rating_lines(&mut lines, difficulty, &leader, &result.score);
                if watching {
                    lines.extend(self.verdicts_of_others(deadline, seat, rule));
                }
                if let Some(o) = &result.objectives {
                    // The original's lines tell of the side that the file names. What it is for the person comes before them.
                    if !watching && u8::try_from(o.deciding_civ()) != Ok(seat) {
                        lines.insert(0, (true, format!("For you: {}.", o.verdict.name())));
                    }
                    lines.extend(
                        rule_lines(o.rule)
                            .into_iter()
                            .filter(|l| !l.is_empty())
                            .map(|l| (false, l.into())),
                    );
                    status = format!("{}. {after}", o.verdict.name());
                }
            }
        }
        let goes_on = watching && recorded.is_empty();
        lines.extend(recorded.into_iter().enumerate().map(|(i, l)| (i == 0, l)));
        self.city_open = false;
        self.menu = None;
        self.open(Modal::Ending(Screen {
            title: "Scenario complete",
            words: Vec::new(),
            lines,
            foot: self.played_at(),
            // "Stop here" is the box's No.
            keep: goes_on.then(|| ("Stop here [Esc]".into(), "Play on [Enter]".into())),
        }));
        // Enter is the answer it names: on, when the game plays itself.
        self.focus_button = usize::from(goes_on);
        self.status = status;
    }

    /// Without a protagonist each civ is judged by its own objectives: the verdicts of the others,
    /// two to a line.
    fn verdicts_of_others(
        &self,
        deadline: &Deadline,
        seat: u8,
        rule: ObjectiveCountRule,
    ) -> Vec<(bool, String)> {
        let board = &deadline.board;
        if (board.scenario_objectives).is_none_or(|o| o.protagonist().is_some()) {
            return Vec::new();
        }
        let others: Vec<String> = (board.living_civs().into_iter())
            .filter(|&civ| civ != 0 && civ != seat)
            .filter_map(|civ| {
                let o = objective_score(board, civ, rule)?;
                let verdict = self.label(435 + o.verdict.rank(), o.verdict.name());
                Some(format!("{}: {}, {verdict}", board.civ_name(civ), o.own))
            })
            .collect();
        (others.chunks(2))
            .map(|pair| (false, pair.join("  ·  ")))
            .collect()
    }

    /// The score window's lines for a scenario.
    fn result_lines(
        &self,
        lines: &mut Vec<(bool, String)>,
        deadline: &Deadline,
        result: &ScenarioResult,
    ) {
        lines.push((true, self.label(343, "CIVILIZATION SCORE")));
        match &result.objectives {
            Some(o) => self.objective_lines(lines, deadline, o),
            None => lines.push((
                false,
                "The scenario sets no objectives, so nobody wins or loses by them.".into(),
            )),
        }
        let total = self.label(407, "Total Score");
        lines.push((false, format!("{total}: {}", result.score.final_score())));
    }

    /// The score window's lines where objectives decide (`0x42b98f..0x42bc93`), each with its kind: the objectives, what each
    /// outcome needs, and which it would be now.
    pub(super) fn score_by_objectives(&self, o: &ObjectiveScore) -> Vec<(u8, String)> {
        let adjective = |civ: i16| {
            let session = self.loaded.as_ref().map(|l| &l.session);
            let names = session.zip(u8::try_from(civ).ok());
            let names = names.map(|(s, civ)| s.names_of(civ));
            names.map_or(String::new(), |n| adjective_of(&n.plural, &n.adjective))
        };
        let whose = adjective(o.deciding_civ());
        let objectives = self.label(434, "Objectives");
        let total = self.label(433, "Total Objectives");
        let mut lines = vec![
            (0, format!("{total}: {}", o.total)),
            (0, format!("{whose} {objectives}: {}", o.deciding)),
        ];
        if o.deciding_civ() != i16::from(o.seat) {
            let own = adjective(i16::from(o.seat));
            lines.push((0, format!("{own} {objectives}: {}", o.own)));
        }
        let t = &o.thresholds;
        for (label, ours, threshold) in [
            (435, "Decisive Victory", t.decisive_victory),
            (436, "Marginal Victory", t.marginal_victory),
            (438, "Marginal Defeat", t.marginal_defeat),
            (439, "Decisive Defeat", t.decisive_defeat),
        ] {
            let label = self.label(label, ours);
            lines.push((1, format!("{whose} {label}: {threshold}")));
        }
        let verdict = o.deciding_verdict();
        let label = self.label(435 + verdict.rank(), verdict.name());
        lines.push((2, format!("{whose} {label}")));
        lines
    }

    /// The objectives and the points without what they would mean.
    fn counted_lines(
        &self,
        lines: &mut Vec<(bool, String)>,
        deadline: &Deadline,
        result: &ScenarioResult,
    ) {
        if let Some(o) = &result.objectives {
            self.counts(lines, deadline, o);
        }
        let total = self.label(407, "Total Score");
        lines.push((false, format!("{total}: {}", result.score.final_score())));
    }

    fn counts(&self, lines: &mut Vec<(bool, String)>, deadline: &Deadline, o: &ObjectiveScore) {
        let objectives = self.label(434, "Objectives");
        let whose = adjective(deadline, o.deciding_civ());
        lines.push((
            false,
            format!("{}: {}", self.label(433, "Total Objectives"), o.total),
        ));
        lines.push((false, format!("{whose} {objectives}: {}", o.deciding)));
        if o.deciding_civ() != i16::from(o.seat) {
            let own = adjective(deadline, i16::from(o.seat));
            lines.push((false, format!("{own} {objectives}: {}", o.own)));
        }
    }

    fn objective_lines(
        &self,
        lines: &mut Vec<(bool, String)>,
        deadline: &Deadline,
        o: &ObjectiveScore,
    ) {
        self.counts(lines, deadline, o);
        let whose = adjective(deadline, o.deciding_civ());
        let t = &o.thresholds;
        for (label, ours, threshold) in [
            (435, "Decisive Victory", t.decisive_victory),
            (436, "Marginal Victory", t.marginal_victory),
            (438, "Marginal Defeat", t.marginal_defeat),
            (439, "Decisive Defeat", t.decisive_defeat),
        ] {
            let label = self.label(label, ours);
            lines.push((false, format!("{whose} {label}: {threshold}")));
        }
        // The original words the verdict from the protagonist's side, whoever is asked.
        let verdict = o.deciding_verdict();
        let label = self.label(435 + verdict.rank(), verdict.name());
        lines.push((true, format!("{whose} {label}")));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scraps_in_a_name_table_are_no_adjectives() {
        for (plural, stored, wanted) in [
            ("West Romans", "West Roman", "West Roman"),
            ("Huns", "ls", "Hun"),
            ("Anglo-Saxons", "Anglo-Saxons", "Anglo-Saxon"),
            ("French", "", "French"),
        ] {
            assert_eq!(adjective_of(plural, stored), wanted);
        }
    }

    #[test]
    fn the_ini_switches_the_major_objectives() {
        let on = "[A]\r\nEnabled=0\r\n[MajorObjective]\r\nEnabled=1\r\n[B]\r\nEnabled=0\r\n";
        assert!(major_objectives(on));
        assert!(!major_objectives(&on.replace("Enabled=1", "Enabled=0")));
        assert!(!major_objectives(
            "[A]\nEnabled=1\n[MajorObjective]\n[B]\nEnabled=1\n"
        ));
        assert!(!major_objectives(""));
        assert_eq!(installed_rule(" "), ObjectiveCountRule::Original);
    }

    /// Fall of Rome as the West Romans, with the stored Maximum Turns replaced; the session and
    /// the client's copy of the file agree.
    fn rome(home: &str, saves: &Path, limit: i16) -> Client {
        let path = "Scenario/FallRome/429dec.sav";
        let (resources, mut files) =
            crate::resources::Resources::load_scenario(home.as_ref(), path)
                .expect("the installed save of the opening");
        // Maximum Turns, then the protagonist and the four thresholds.
        let words = |limit: i16| -> Vec<u8> {
            [limit, 1, 42, 37, 31, 26]
                .iter()
                .flat_map(|w| w.to_le_bytes())
                .collect()
        };
        let stored = words(111);
        let at: Vec<usize> = (0..files.bytes.len() - 12)
            .filter(|&i| files.bytes[i..i + 12] == stored[..])
            .collect();
        assert_eq!(at.len(), 1);
        files.bytes[at[0]..at[0] + 12].copy_from_slice(&words(limit));
        let identity = resources.scenario_identity();
        let session = HumanSession::scenario_initialized_current(
            engine::human::ScenarioInput {
                path: &files.path,
                snapshot: &files.bytes,
                rules: resources.rules.clone(),
                events: files.event_engine(),
            },
            1,
            engine::campaign::AiPolicy::BuiltIn1,
            7,
            &identity,
        )
        .unwrap();
        let atlas = Atlas::load(&resources).unwrap();
        let mut c = Client::with_fallback(home.into(), saves.to_path_buf(), None);
        c.begin(session, resources, atlas).unwrap();
        c.loaded.as_mut().unwrap().scenario_snapshot = Some(files.bytes);
        c
    }

    fn send(c: &mut Client, input: Input) {
        let id = c.receipts.len() as u64 + 1;
        c.input(c.revision, id, input).unwrap();
    }

    fn enter(c: &mut Client) {
        send(
            c,
            Input::Key {
                key: "Enter".into(),
            },
        );
    }

    /// AE 1200 BC is about no one side: F chooses whose result it is, and all are judged.
    /// Self-skips without CIVTOT_HOME or the scenario.
    #[test]
    fn without_a_protagonist_every_civ_has_its_verdict() {
        let path = "Scenario/ToT_AE-1200BC/ae-1200b.scn";
        let home = std::env::var("CIVTOT_HOME").unwrap_or_default();
        if home.is_empty() || !Path::new(&home).join(path).is_file() {
            eprintln!("skipping: no AE 1200 BC");
            return;
        }
        let (resources, mut files) =
            crate::resources::Resources::load_scenario(home.as_ref(), path).unwrap();
        // Maximum Turns, the protagonist (none) and the thresholds: the limit becomes one turn.
        let save = tot_kit::parse_sav(&files.bytes).unwrap();
        let o = save.objectives.unwrap();
        assert_eq!(o.protagonist(), None);
        let words = |limit: i16| -> Vec<u8> {
            let (v, m) = (o.decisive_victory, o.marginal_victory);
            [limit, 0, v, m, o.marginal_defeat, o.decisive_defeat]
                .iter()
                .flat_map(|w| w.to_le_bytes())
                .collect()
        };
        let stored = words(save.calendar.unwrap().maximum_turns);
        let at: Vec<usize> = (0..files.bytes.len() - 12)
            .filter(|&i| files.bytes[i..i + 12] == stored[..])
            .collect();
        assert_eq!(at.len(), 1);
        files.bytes[at[0]..at[0] + 12].copy_from_slice(&words(save.turn as i16 + 1));

        let scratch = tempfile::tempdir().unwrap();
        let mut c = Client::with_fallback(home, scratch.path().join("saves"), None);
        c.pick_scenario(path).unwrap();
        let Some(Modal::ScenarioStart(choice)) = c.modal.take() else {
            panic!("no preflight");
        };
        c.start_watching(&choice).unwrap();
        c.modal = None;
        let bot = engine::campaign::AiPolicy::BuiltIn1;
        let input = engine::human::ScenarioInput {
            path: &files.path,
            snapshot: &files.bytes,
            rules: resources.rules.clone(),
            events: files.event_engine(),
        };
        let mut session = HumanSession::watch_scenario(input, 1, bot, 7).unwrap();
        while session.deadline().is_none() {
            session.watch_step().expect("the round goes on");
        }
        let civs = session.watched_civs();
        let board = session.deadline().unwrap().board.clone();
        c.loaded.as_mut().unwrap().session = session;

        let rule = installed_rule(&c.home);
        let mut sides = Vec::new();
        for _ in 0..2 {
            let side = c.watched_side().unwrap();
            c.open_result();
            let Some(Modal::Ending(screen)) = c.modal.take() else {
                panic!("no result");
            };
            assert!(screen.lines.len() <= 21, "{} lines", screen.lines.len());
            let foot = screen.foot.unwrap();
            assert!(foot.ends_with(", as its author made it."), "{foot}");
            let text: Vec<&str> = screen.lines.iter().map(|l| l.1.as_str()).collect();
            let text = text.join("\n");
            // The others in short; the one followed has the window's own lines.
            for (civ, name) in &civs {
                let o = objective_score(&board, *civ, rule).unwrap();
                let line = format!("{name}: {}, {}", o.own, o.verdict.name());
                assert_eq!(text.contains(&line), *civ != side, "{line}\n{text}");
            }
            sides.push(side);
            c.watch_action(crate::client::watch::Key::Follow).unwrap();
        }
        assert_ne!(sides[0], sides[1]);
    }

    /// Self-skips without CIVTOT_HOME or the save.
    #[test]
    fn a_scenario_warns_and_shows_its_result_at_the_deadline() {
        let Ok(home) = std::env::var("CIVTOT_HOME") else {
            eprintln!("skipping: CIVTOT_HOME unset");
            return;
        };
        if !Path::new(&home)
            .join("Scenario/FallRome/429dec.sav")
            .is_file()
        {
            eprintln!("skipping: no FallRome save");
            return;
        }
        let scratch = tempfile::tempdir().unwrap();
        // Five turns before: the warning, once.
        let mut c = rome(&home, scratch.path(), 5);
        send(&mut c, Input::Tick);
        let Some(Modal::Notice { lines, .. }) = &c.modal else {
            panic!("no warning");
        };
        assert!(lines.concat().contains("five turns"), "{lines:?}");
        enter(&mut c);
        send(&mut c, Input::Tick);
        assert!(c.modal.is_none());

        // The deadline: the result comes before the barbarians' question and the turn's events.
        let mut c = rome(&home, scratch.path(), 1);
        send(&mut c, Input::Tick);
        assert!(c.modal.is_none(), "no warning four turns after its time");
        c.order(Command::EndTurn).unwrap();
        for _ in 0..4000 {
            if c.modal.is_some() {
                break;
            }
            send(&mut c, Input::Tick);
        }
        let Some(Modal::Ending(screen)) = &c.modal else {
            panic!("no result: {}", c.status);
        };
        let shown: Vec<&str> = screen.lines.iter().map(|(_, l)| l.as_str()).collect();
        let d = c.loaded.as_ref().unwrap().session.deadline().unwrap();
        let rule = installed_rule(&home);
        let result = scenario_result(
            &d.board,
            &c.loaded.as_ref().unwrap().resources.rules,
            1,
            rule,
        )
        .unwrap();
        let o = result.objectives.unwrap();
        // The board of the opening round, some objectives poorer.
        assert!(rule == ObjectiveCountRule::Original || (30..36).contains(&o.own));
        for wanted in [
            "This scenario is now complete.".to_string(),
            format!("West Roman Objectives: {}", o.own),
            "West Roman Decisive Victory: 42".into(),
            "West Roman Marginal Victory: 37".into(),
            "West Roman Marginal Defeat: 31".into(),
            "West Roman Decisive Defeat: 26".into(),
            format!("West Roman {}", o.verdict.name()),
            format!("Total Score: {}", o.verdict.points() + 10 * o.own),
        ] {
            assert!(shown.contains(&wanted.as_str()), "{wanted}\n{shown:#?}");
        }
        assert!(shown.iter().any(|l| l.starts_with("Counted as")));
        assert!(shown.len() <= 21, "{} lines fit the box", shown.len());
        // It waits for the player, then the round goes on without a question.
        let revision = c.view().unwrap().revision;
        send(&mut c, Input::Tick);
        assert_eq!(c.view().unwrap().revision, revision);
        enter(&mut c);
        for _ in 0..4000 {
            let v = c.view().unwrap();
            if v.phase == Phase::Human && v.decision.is_none() {
                break;
            }
            if let Some(Decision::Ransom { id, .. }) = v.decision {
                c.answer_ransom(id, false).unwrap();
            }
            send(&mut c, Input::Tick);
        }
        let v = c.view().unwrap();
        assert_eq!((v.phase, v.observation.turn), (Phase::Human, 1));
        assert!(v.game_over.is_none());
        assert!(!matches!(c.modal, Some(Modal::Ending(_))), "shown once");
    }

    #[test]
    fn a_result_without_objectives_says_that_nobody_wins() {
        let save = engine::tests_support::synthetic_save();
        let board = engine::boot(&save, 1);
        let rules = tot_kit::parse_rules("");
        let rule = ObjectiveCountRule::Original;
        let result = scenario_result(&board, &rules, 1, rule).unwrap();
        assert!(result.objectives.is_none());
        let scratch = tempfile::tempdir().unwrap();
        let c = Client::with_fallback(String::new(), scratch.path().into(), None);
        let mut lines = Vec::new();
        let board = Box::new(board);
        let deadline = Deadline { turn: 1, board };
        c.result_lines(&mut lines, &deadline, &result);
        let text: Vec<&str> = lines.iter().map(|l| l.1.as_str()).collect();
        assert!(text.contains(&"The scenario sets no objectives, so nobody wins or loses by them."));
        assert!(text.last().unwrap().starts_with("Total Score: "));
    }
}
