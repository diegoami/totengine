//! Retiring and the ending screen ([`engine::victory`]), and the box "Continue moving unit?".
//!
//! The wording of the boxes, the score labels and the rating titles come from the player's own
//! installation (`Game.txt`, `Labels.txt`), read when the box opens. Without it, as with the open
//! demo, the client's own words are shown. The videos, the power graph and the hall of fame are
//! not shown.

use std::path::Path;

use engine::victory::{rating, Cause, Ending, Score};

use super::style;
use super::*;

/// One `@KEY` box of `Game.txt`: its title, its text and its choices.
#[derive(Debug, Default, PartialEq, Eq)]
pub(super) struct GameBox {
    pub(super) title: Option<String>,
    pub(super) text: Vec<String>,
    pub(super) options: Vec<String>,
}

pub(super) fn game_box(file: &str, key: &str) -> Option<GameBox> {
    let mut lines = file.lines().map(str::trim_end);
    lines.find(|l| l.strip_prefix('@') == Some(key))?;
    let mut out = GameBox::default();
    let mut options = false;
    for line in lines {
        if let Some(directive) = line.strip_prefix('@') {
            if let Some(title) = directive.strip_prefix("title=") {
                out.title = Some(title.into());
            } else if directive == "options" {
                options = true;
            } else if !directive.contains('=')
                && directive != "checkbox"
                // Two boxes of the installation have "@width-320".
                && !directive.starts_with("width")
            {
                break;
            }
        } else if line.is_empty() {
            if options {
                break;
            }
            options = !out.text.is_empty();
        } else if options {
            out.options.push(line.into());
        } else {
            out.text.push(line.into());
        }
    }
    Some(out)
}

/// The barbarian tribe that threatens the city at `(x, y)`: `@BARBARIANS`, a count and that many
/// names.
fn barbarian_tribe(file: &str, x: u16, y: u16) -> Option<String> {
    let mut lines = file.lines().map(str::trim);
    lines.find(|l| *l == "@BARBARIANS")?;
    let count: usize = lines.next()?.parse().ok().filter(|&n| n > 0)?;
    let line = (5 * usize::from(x) + 3 * usize::from(y)) % count;
    lines
        .nth(line)
        .filter(|l| !l.is_empty() && !l.starts_with('@'))
        .map(str::to_string)
}

/// The ending screen, composed when it opens.
#[derive(Clone, Debug)]
pub(super) struct Screen {
    /// An author's words, larger and before the rest.
    pub(super) words: Vec<String>,
    pub(super) title: &'static str,
    /// Heading flag and text, top to bottom.
    pub(super) lines: Vec<(bool, String)>,
    /// At which settings it was played, under the rest.
    pub(super) foot: Option<String>,
    /// The "keep playing" choices `(no, yes)`, when play can go on.
    pub(super) keep: Option<(String, String)>,
}

/// A yes-or-no box: retiring, and "Continue moving unit?".
#[derive(Clone, Debug)]
pub(super) struct Question {
    pub(super) title: String,
    pub(super) text: Vec<String>,
    pub(super) no: String,
    pub(super) yes: String,
}

/// From one line of an author's words to the next.
pub(super) const WORDS_LINE: f64 = 24.;

impl Client {
    /// The folders whose text files speak for the game: a scenario's own, `Original`, and the installation's root.
    fn text_folders(&self) -> Vec<PathBuf> {
        let home = self.home.trim();
        let Some(l) = self.loaded.as_ref().filter(|_| !home.is_empty()) else {
            return Vec::new();
        };
        let named = l.resources.profile.as_str();
        let own = match named.strip_prefix(crate::resources::SCENARIO_PROFILE) {
            Some(file) => file.rsplit_once('/').map(|(folder, _)| folder),
            None => Some(named),
        };
        let folders = own.into_iter().chain(["Original", ""]);
        folders.map(|f| Path::new(home).join(f)).collect()
    }

    /// The first of a text file's copies that has an answer.
    pub(super) fn in_text_file<T>(
        &self,
        file: &str,
        answer: impl Fn(&str) -> Option<T>,
    ) -> Option<T> {
        self.text_folders().iter().find_map(|folder| {
            let bytes = std::fs::read(crate::resources::file_in(folder, file)?).ok()?;
            answer(&tot_kit::latin1(&bytes))
        })
    }

    /// A text file of the game's folder, else of `Original`, else of the installation's root.
    pub(super) fn profile_text(&self, file: &str) -> Option<String> {
        self.in_text_file(file, |text| Some(text.to_string()))
    }

    /// A box that the author's own file does not have is the game's own (`0x486659`).
    pub(super) fn game_box(&self, key: &str) -> Option<GameBox> {
        self.in_text_file("Game.txt", |text| game_box(text, key))
    }

    pub(super) fn label(&self, index: usize, ours: &str) -> String {
        self.loaded
            .as_ref()
            .and_then(|l| l.resources.labels.as_ref())
            .and_then(|l| l.get(index))
            .unwrap_or(ours)
            .to_string()
    }

    /// Retire (`Ctrl+R`, Game menu): the confirmation; nothing changes until Yes.
    pub(super) fn open_retire(&mut self) -> Result<(), String> {
        if self.view().is_none_or(|v| v.phase != Phase::Human) {
            return Err("Wait for your turn".into());
        }
        let native = self
            .game_box("REALLYRETIRE")
            .filter(|b| b.options.len() == 2 && !b.text.is_empty());
        let question = match native {
            Some(b) => Question {
                title: b.title.unwrap_or_else(|| "Retire".into()),
                text: b.text,
                no: b.options[0].clone(),
                yes: b.options[1].clone(),
            },
            None => Question {
                title: "Retire".into(),
                text: vec!["Retire and end this game?".into()],
                no: "No".into(),
                yes: "Yes".into(),
            },
        };
        self.open(Modal::Retire(question));
        Ok(())
    }

    /// The unit whose Go To waits for the answer to "Continue moving unit?".
    pub(super) fn long_move(&self) -> Option<Entity> {
        self.loaded.as_ref()?.session.long_move_question()
    }

    /// Opens that box when a unit waits, with the unit in view.
    pub(super) fn open_long_move(&mut self) {
        let Some(unit) = self.long_move() else {
            return;
        };
        self.active = Some(unit);
        self.moving = false;
        self.inspect = self.active_position();
        self.center();
        let question = self
            .game_box("LONGMOVE")
            .filter(|b| b.options.len() == 2 && !b.text.is_empty())
            .map_or_else(
                || Question {
                    title: "A long journey".into(),
                    text: vec!["Shall this unit go on?".into()],
                    no: "No".into(),
                    yes: "Yes".into(),
                },
                |b| Question {
                    title: b.title.unwrap_or_else(|| "A long journey".into()),
                    text: b.text,
                    yes: b.options[0].clone(),
                    no: b.options[1].clone(),
                },
            );
        self.city_open = false;
        self.open(Modal::LongMove { unit, question });
        self.status = "A unit on a Go To waits for your answer.".into();
    }

    /// The answer to that box. The walk may stop at the next one, or at a box of its own.
    pub(super) fn answer_long_move(&mut self, unit: Entity, go_on: bool) -> Result<(), String> {
        self.modal = None;
        let answered = self.order(Command::LongMove { unit, go_on });
        match (&answered, go_on) {
            (Err(_), _) => self.required(),
            (Ok(()), false) => {
                self.status = "The unit stops and waits for orders.".into();
                self.required();
            }
            _ => (),
        }
        answered
    }

    /// The barbarians' demand, in the installation's words. The tribe is the original's line of
    /// `@BARBARIANS` in `City.txt`, `(5x + 3y) mod count` by the city's place (`0x50ae64`).
    pub(super) fn open_ransom(&mut self, decision: u64, city: Entity, gold: i32) {
        let Some(v) = self.view() else { return };
        let Some(c) = v.observation.cities.iter().find(|c| c.index == city.slot) else {
            return;
        };
        let (name, x, y) = (c.name.clone(), c.x, c.y);
        let tribe = self
            .profile_text("City.txt")
            .and_then(|file| barbarian_tribe(&file, x, y))
            .unwrap_or_else(|| "horde".into());
        let gold = gold.to_string();
        let fill = |s: &String| {
            s.replace("%STRING0", &tribe)
                .replace("%STRING1", &name)
                .replace("%NUMBER0", &gold)
        };
        let native = self
            .game_box("RANSOMCITY")
            .filter(|b| b.options.len() == 2 && !b.text.is_empty());
        let question = match native {
            Some(b) => Question {
                title: b.title.unwrap_or_else(|| "Barbarians".into()),
                text: b.text.iter().map(fill).collect(),
                no: fill(&b.options[0]),
                yes: fill(&b.options[1]),
            },
            None => Question {
                title: "Barbarians".into(),
                text: vec![format!(
                    "Barbarians will take {name} unless you pay {gold} gold."
                )],
                no: "Refuse".into(),
                yes: format!("Pay {gold} gold"),
            },
        };
        self.city_open = false;
        self.moving = false;
        self.inspect = Some((x, y));
        self.center_on(x, y);
        self.open(Modal::Ransom { decision, question });
        self.status = "The barbarians wait for your answer.".into();
    }

    /// The answer; the round goes on.
    pub(super) fn answer_ransom(&mut self, decision: u64, pay: bool) -> Result<(), String> {
        self.modal = None;
        let answered = self.order(Command::AnswerRansom { decision, pay });
        if answered.is_err() {
            self.required();
            return answered;
        }
        if self.view().is_some_and(|v| v.phase == Phase::Opponents) {
            self.advancing = true;
            self.status = "Opponents playing".into();
        }
        answered
    }

    /// Opens the ending screen once for each end, and the year-2000 warning once.
    pub(super) fn sync_ending(&mut self, v: &HumanView) {
        let now = v.ending.map(|e| (e.turn, e.cause.name()));
        if now != self.ending_seen {
            self.ending_seen = now;
            if let Some(end) = v.ending {
                self.open_ending(v, end);
            }
        }
        self.sync_deadline(v);
        if v.retirement_warning
            && self.warning_seen != Some(v.observation.turn)
            && self.modal.is_none()
            && v.phase == Phase::Human
        {
            self.warning_seen = Some(v.observation.turn);
            let lines = self.game_box("PLANRETIRE").map(|b| b.text).map_or_else(
                || vec!["Your retirement is planned in 20 years.".into()],
                |text| {
                    let (leader, civ, _) = self.names();
                    text.iter()
                        .map(|l| l.replace("%STRING0", &leader).replace("%STRING1", &civ))
                        .collect()
                },
            );
            self.open(Modal::Notice {
                title: "Retirement planned",
                lines,
            });
        }
    }

    pub(super) fn names(&self) -> (String, String, u8) {
        self.loaded
            .as_ref()
            .map(|l| l.session.score_names())
            .unwrap_or_default()
    }

    fn open_ending(&mut self, v: &HumanView, end: Ending) {
        let (leader, civ, difficulty) = self.names();
        let year = self.date_label(&v.observation).unwrap_or_else(|| {
            if end.year < 0 {
                format!("{} BC", -i32::from(end.year))
            } else {
                format!("{} AD", end.year)
            }
        });
        let fill = |text: &str| {
            text.replace("%STRING0", &leader)
                .replace("%STRING1", &civ)
                .replace("%STRING2", &year)
        };
        let (title, outcome) = match end.cause {
            Cause::Conquest => ("Conquest", "You have conquered the world."),
            Cause::Defeat => ("Defeat", "Your civilization has been destroyed."),
            Cause::DateLimit => ("Retirement", "Your reign has reached its final year."),
            Cause::Retired => ("Retirement", "You have retired."),
            Cause::Spaceship => (
                "Alpha Centauri",
                "Your spaceship is the first to reach Alpha Centauri.",
            ),
            Cause::RivalSpaceship => (
                "Alpha Centauri",
                "Another civilization is the first to reach Alpha Centauri.",
            ),
        };
        let mut lines = vec![
            (false, outcome.to_string()),
            (false, format!("Year: {year}")),
        ];
        if matches!(end.cause, Cause::DateLimit | Cause::Retired) {
            if let Some(b) = self.game_box("SCORE") {
                lines.extend(b.text.iter().map(|l| (false, fill(l))));
            }
        }
        match end.score {
            Some(score) => self.score_lines(&mut lines, difficulty, &leader, &score),
            None => lines.push((false, "No further score is recorded.".into())),
        }
        let keep = end.may_play_on().then(|| {
            self.game_box("KEEPPLAYING")
                .filter(|b| b.options.len() == 2)
                .map_or_else(
                    || ("No, I'm done.".into(), "Yes, keep playing.".into()),
                    |b| (b.options[0].clone(), b.options[1].clone()),
                )
        });
        self.city_open = false;
        self.menu = None;
        self.open(Modal::Ending(Screen {
            title,
            words: match end.cause {
                Cause::Spaceship => self.voyage(),
                _ => Vec::new(),
            },
            lines,
            foot: self.played_at(),
            keep,
        }));
        self.status = format!("Game over: {outcome}");
    }

    /// The score window's lines in its order (`0x42c848`), then the rating window's.
    fn score_lines(
        &self,
        lines: &mut Vec<(bool, String)>,
        difficulty: u8,
        leader: &str,
        score: &Score,
    ) {
        lines.push((true, self.label(343, "CIVILIZATION SCORE")));
        for (name, value) in self.score_parts(score) {
            lines.push((false, format!("{name}  {value}")));
        }
        let last = if score.is_bonus() {
            self.label(408, "Bonus Score")
        } else {
            self.label(407, "Total Score")
        };
        lines.push((false, format!("{last}  {}", score.final_score())));
        self.rating_lines(lines, difficulty, leader, score);
    }

    /// The parts of a score that the window names. Zero lines are left out, except citizens, achievements and barbarians.
    pub(super) fn score_parts(&self, score: &Score) -> Vec<(String, i32)> {
        let mut parts = Vec::new();
        for (value, always, index, ours) in [
            (score.citizens, true, Some(403), "Citizens"),
            (score.achievements, true, Some(404), "Achievements"),
            (score.pollution, false, Some(380), "Pollution:"),
            (score.peace, false, Some(406), "Peace"),
            (score.future, false, None, "Future Technology"),
            (score.barbarians, true, Some(15), "Barbarians"),
            (score.casualties, false, Some(345), "Casualties"),
            (score.ship, false, None, "Spaceship"),
            (score.betrayals, false, Some(851), "Betrayals"),
        ] {
            if always || value != 0 {
                let name = index.map_or_else(|| ours.into(), |i| self.label(i, ours));
                let name = name.trim().trim_end_matches(':');
                parts.push((name.to_string(), value));
            }
        }
        parts
    }

    /// The rating window's lines (`0x42c848`).
    pub(super) fn rating_lines(
        &self,
        lines: &mut Vec<(bool, String)>,
        difficulty: u8,
        leader: &str,
        score: &Score,
    ) {
        let (percent, title) = rating(difficulty, score);
        lines.push((true, self.label(412, "CIVILIZATION RATING")));
        lines.push((false, format!("{percent}%")));
        let female = self
            .loaded
            .as_ref()
            .is_some_and(|l| l.session.female_leader());
        let list = if female { "FEMALEFAME" } else { "MALEFAME" };
        let fame = self.game_box(list).and_then(|b| {
            let names: Vec<_> = b.text.into_iter().chain(b.options).collect();
            names.get(usize::from(title)).cloned()
        });
        if let Some(fame) = fame {
            let (first, second) = (
                self.label(413, "Looking back on your reign,"),
                self.label(414, "your people remember you as . . ."),
            );
            lines.push((false, format!("{first} {second}")));
            lines.push((false, fame.replace("%STRING0", leader)));
        }
    }

    pub(super) fn ending_buttons(&self, modal: &Modal) -> Vec<Button> {
        let button = |x, label: String, action| Button {
            x,
            y: 595.,
            w: 240.,
            h: 40.,
            label,
            action,
        };
        match modal {
            // The original's order: No first, and it has the focus.
            Modal::Retire(q) | Modal::Switch { question: q, .. } => vec![
                button(212., q.no.clone(), Action::Cancel),
                button(572., q.yes.clone(), Action::Accept),
            ],
            Modal::Ransom { question: q, .. } => vec![
                button(212., q.no.clone(), Action::Cancel),
                button(572., q.yes.clone(), Action::Accept),
            ],
            // As the original has them: home, attack, nothing.
            Modal::Envoy {
                question: q,
                attack,
                ..
            } => vec![
                button(152., q.yes.clone(), Action::Accept),
                button(396., attack.clone(), Action::AttackEnvoy),
                button(640., q.no.clone(), Action::Cancel),
            ],
            // Here Yes comes first.
            Modal::Emissary {
                question: q,
                yes_first: false,
                ..
            } => vec![
                button(212., q.no.clone(), Action::Cancel),
                button(572., q.yes.clone(), Action::Accept),
            ],
            Modal::Emissary { question: q, .. }
            | Modal::LongMove { question: q, .. }
            | Modal::OtherEdition { question: q, .. } => vec![
                button(212., q.yes.clone(), Action::Accept),
                button(572., q.no.clone(), Action::Cancel),
            ],
            Modal::Ending(s) => match &s.keep {
                Some((no, yes)) => vec![
                    button(212., no.clone(), Action::Cancel),
                    button(572., yes.clone(), Action::Accept),
                ],
                None if self.watching() => {
                    vec![button(212., "Close [Enter]".into(), Action::Accept)]
                }
                None => vec![
                    button(212., "Close [Enter]".into(), Action::Accept),
                    button(572., "Start screen [Esc]".into(), Action::Cancel),
                ],
            },
            _ => Vec::new(),
        }
    }

    pub(super) fn ending_draws(&self, modal: &Modal, draws: &mut Vec<Draw>) {
        let Modal::Ending(s) = modal else { return };
        for (i, line) in s.words.iter().enumerate() {
            let y = 156. + i as f64 * WORDS_LINE;
            draws.push(text(212., y, line, style::TYPE_BODY, style::text_bright()));
        }
        let top = match s.words.len() {
            0 => 156.,
            n => 168. + n as f64 * WORDS_LINE,
        };
        if let Some(foot) = &s.foot {
            draws.push(text(212., 576., foot, style::TYPE_SMALL, style::text_dim()));
        }
        // Up to 21 lines fit between the title and the foot.
        for (i, (heading, line)) in s.lines.iter().enumerate() {
            let color = if *heading {
                style::text_bright()
            } else {
                style::text()
            };
            draws.push(text(
                212.,
                top + i as f64 * 20.,
                line,
                style::TYPE_SMALL,
                color,
            ));
        }
    }

    /// Yes to retiring, or the accept button of the ending screen.
    pub(super) fn ending_accept(&mut self, modal: &Modal) -> Result<Option<bool>, String> {
        match modal {
            Modal::Retire(_) => {
                // The ending screen replaces this box when the frame is synced.
                self.order(Command::Retire)?;
                Ok(Some(true))
            }
            Modal::Ending(_) if self.watching() => {
                self.answer_result(true);
                Ok(Some(true))
            }
            Modal::Ending(s) => {
                if s.keep.is_some() {
                    self.order(Command::KeepPlaying)?;
                    self.status = "You keep playing; no further score is recorded.".into();
                    if self
                        .loaded
                        .as_ref()
                        .is_some_and(|l| l.session.phase() == Phase::Opponents)
                    {
                        self.advancing = true;
                    }
                }
                Ok(Some(true))
            }
            _ => Ok(None),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn game_boxes_split_into_title_text_and_options() {
        let file =
            "@OTHER\nno\n\n@ASK\n@width=320\n@title=A title\nOne?\n\nFirst\nSecond\n\n@NEXT\nx\n";
        assert_eq!(
            game_box(file, "ASK"),
            Some(GameBox {
                title: Some("A title".into()),
                text: vec!["One?".into()],
                options: vec!["First".into(), "Second".into()],
            })
        );
        let misspelt = file.replace("width=", "width-");
        assert_eq!(game_box(&misspelt, "ASK"), game_box(file, "ASK"));
        let list = "@LIST\na\nb\n@NEXT\nc\n";
        assert_eq!(game_box(list, "LIST").unwrap().text, ["a", "b"]);
        assert_eq!(game_box(file, "MISSING"), None);
    }
}
