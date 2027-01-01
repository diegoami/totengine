//! What a scenario's script asks the person, one box for each question, and the keys it listens to.
//!
//! ToTPP's boxes have a title, lines of text, options with round marks and boxes to tick. Its pictures stand above the
//! text, side by side. Enter takes what is marked; there is no way out without an answer, as Escape gives none in ToTPP that a script could read.

use engine::scripts::{ScriptPicture, ScriptQuestion};

use super::*;

/// The options and boxes to tick that fit beside a few lines of text.
const ROWS: usize = 12;
const LINE: f64 = 20.;
const ROW: f64 = 29.;

/// A question as it stands on the screen.
#[derive(Clone)]
pub(super) struct Asked {
    /// None if it only tells something, with a picture.
    decision: Option<u64>,
    pub(super) title: String,
    /// The names of its pictures and their sizes on the screen.
    pictures: Vec<(String, f64, f64)>,
    lines: Vec<String>,
    /// The first line that is shown.
    top: usize,
    options: Vec<String>,
    boxes: Vec<(String, bool)>,
}

impl Asked {
    /// The rows of options, then those to tick, as many as are shown.
    fn rows(&self) -> (usize, usize) {
        let options = self.options.len().min(ROWS);
        (options, self.boxes.len().min(ROWS - options.min(ROWS)))
    }

    /// The lines of text there is room for above the rows.
    fn room(&self) -> usize {
        let (options, boxes) = self.rows();
        ((585. - self.below() - ROW * (options + boxes) as f64) / LINE) as usize
    }

    pub(super) fn only_tells(&self) -> bool {
        self.decision.is_none()
    }

    /// Where the text begins, below the pictures.
    fn below(&self) -> f64 {
        let highest = self.pictures.iter().map(|p| p.2).fold(0., f64::max);
        160. + if highest > 0. { highest + 12. } else { 0. }
    }

    /// Shrinks the pictures into the width of the box, and into the height that leaves room for some of the text.
    fn fit(&mut self) {
        let (options, boxes) = self.rows();
        let words = LINE * self.lines.len().min(4) as f64;
        let height = 585. - 172. - ROW * (options + boxes) as f64 - words;
        if height < 40. {
            self.pictures.clear();
        }
        let gaps = 8. * self.pictures.len().saturating_sub(1) as f64;
        let wide: f64 = self.pictures.iter().map(|p| p.1).sum();
        let high = self.pictures.iter().map(|p| p.2).fold(0., f64::max);
        let by = ((600. - gaps) / wide).min(height / high).min(1.);
        for (_, w, h) in &mut self.pictures {
            (*w, *h) = ((*w * by).max(1.).floor(), (*h * by).max(1.).floor());
        }
    }

    /// Moves the text by a page; false if it all fits.
    fn turn(&mut self, by: i32) -> bool {
        let room = self.room().max(1);
        let last = self.lines.len().saturating_sub(room);
        let top = self.top as i64 + i64::from(by) * room as i64;
        self.top = top.clamp(0, last as i64) as usize;
        last != 0
    }

    pub(super) fn choices(&self) -> Vec<(i32, String)> {
        let options = self.options.iter().enumerate();
        options.map(|(i, o)| (i as i32, o.clone())).collect()
    }
}

impl Client {
    /// Something told with a picture: a box like the others, with nothing to answer. False if it has no picture to show.
    pub(super) fn open_told_box(&mut self, text: &str, pictures: Vec<ScriptPicture>) -> bool {
        if self.sized(&pictures).is_empty() {
            return false;
        }
        let question = ScriptQuestion {
            text: vec![text.into()],
            pictures,
            ..Default::default()
        };
        self.open_script_box(None, question);
        true
    }

    /// The names and sizes of the pictures there are. Each that is not there is said once in the messages.
    fn sized(&mut self, pictures: &[ScriptPicture]) -> Vec<(String, f64, f64)> {
        let mut found = Vec::new();
        for picture in pictures {
            let name = atlas::told_picture(picture);
            match self.atlas().and_then(|a| a.picture(&name)) {
                Some(p) => found.push((name, p.w.into(), p.h.into())),
                None => {
                    let file: String = picture.file.chars().take(80).collect();
                    let line = format!("A picture of the scenario cannot be shown: {file}");
                    if !self.notice_log.iter().any(|(_, l)| *l == line) {
                        let turn = self.view().map_or(0, |v| v.observation.turn);
                        self.notice_log.push((turn, line));
                    }
                }
            }
        }
        found
    }

    pub(super) fn open_script_box(&mut self, decision: Option<u64>, question: ScriptQuestion) {
        self.city_open = false;
        self.moving = false;
        self.menu = None;
        let wrapped = |l: &String| {
            let lines = l.lines().flat_map(|l| {
                let lines = pedia::wrap(unmarked(l), 68);
                if lines.is_empty() {
                    vec![String::new()]
                } else {
                    lines
                }
            });
            lines.collect::<Vec<_>>()
        };
        let title = question.title.lines().next().unwrap_or_default();
        let first = (!question.options.is_empty()).then_some(0);
        let mut asked = Asked {
            decision,
            pictures: self.sized(&question.pictures),
            title: if title.is_empty() {
                "The scenario"
            } else {
                title
            }
            .into(),
            lines: question.text.iter().flat_map(wrapped).collect(),
            top: 0,
            options: question.options,
            boxes: question.boxes,
        };
        asked.fit();
        self.open(Modal::Script(asked));
        self.choice = first;
        if decision.is_some() {
            self.status = "The scenario waits for your answer.".into();
        }
    }

    /// The answer as it is marked; the game goes on.
    pub(super) fn answer_script(&mut self) -> Result<(), String> {
        let Some(Modal::Script(asked)) = &self.modal else {
            return Ok(());
        };
        let Some(decision) = asked.decision else {
            self.modal = None;
            return Ok(());
        };
        let ticked = asked.boxes.iter().take(64).enumerate();
        let command = Command::AnswerScript {
            decision,
            option: self.choice.and_then(|c| c.try_into().ok()).unwrap_or(0),
            boxes: ticked.map(|(i, (_, on))| u64::from(*on) << i).sum(),
        };
        self.modal = None;
        let answered = self.order(command);
        if answered.is_err() {
            self.required();
            return answered;
        }
        self.follow_script_unit();
        if self.view().is_some_and(|v| v.phase == Phase::Opponents) {
            self.advancing = true;
            self.status = "Opponents playing".into();
        }
        answered
    }

    pub(super) fn tick(&mut self, row: usize) {
        if let Some(Modal::Script(asked)) = &mut self.modal {
            if let Some((_, on)) = asked.boxes.get_mut(row) {
                *on = !*on;
            }
        }
    }

    pub(super) fn turn_script_text(&mut self, by: i32) -> bool {
        match &mut self.modal {
            Some(Modal::Script(asked)) => asked.turn(by),
            _ => false,
        }
    }

    pub(super) fn script_buttons(&self, modal: &Modal) -> Vec<Button> {
        let Modal::Script(asked) = modal else {
            return Vec::new();
        };
        let mut all = Vec::new();
        let (options, boxes) = asked.rows();
        let top = 585. - ROW * (options + boxes) as f64;
        let mut row = |label: String, action| {
            all.push(Button {
                x: 212.,
                y: top + ROW * all.len() as f64,
                w: 600.,
                h: 27.,
                label,
                action,
            });
        };
        let page = self.page * ROWS;
        for (i, option) in asked.options.iter().enumerate().skip(page).take(ROWS) {
            let mark = if self.choice == Some(i as i32) {
                "●"
            } else {
                "○"
            };
            row(format!("{mark} {option}"), Action::Choose(i as i32));
        }
        for (i, (label, on)) in asked.boxes.iter().enumerate().take(boxes) {
            let mark = if *on { "☑" } else { "☐" };
            row(format!("{mark} {label}"), Action::Tick(i));
        }
        let mut wide = |x, w, label: &str, action| {
            all.push(Button {
                x,
                y: 595.,
                w,
                h: 40.,
                label: label.into(),
                action,
            });
        };
        wide(212., 240., "OK [Enter]", Action::Accept);
        if asked.options.len() > ROWS {
            wide(462., 90., "Options ▲", Action::Page(-1));
            wide(557., 90., "Options ▼", Action::Page(1));
        }
        if asked.lines.len() > asked.room() {
            wide(652., 78., "Text ▲", Action::ScriptText(-1));
            wide(734., 78., "Text ▼", Action::ScriptText(1));
        }
        all
    }

    pub(super) fn script_draws(&self, asked: &Asked, draws: &mut Vec<Draw>) {
        let mut x = 212.;
        for (sprite, w, h) in &asked.pictures {
            draws.push(Draw::Sprite {
                x,
                y: 160.,
                w: *w,
                h: *h,
                sprite: sprite.clone(),
            });
            x += w + 8.;
        }
        let shown = asked.lines.iter().skip(asked.top).take(asked.room());
        for (i, line) in shown.enumerate() {
            let y = asked.below() + LINE * i as f64;
            draws.push(text(212., y, line, style::TYPE_SMALL, style::text()));
        }
    }

    /// Tells the scenario's scripts of a key on the map. The game does with it what it does otherwise, as in ToTPP, unless
    /// a box has opened or the key is a digit of the upper row, which is a script's alone. True if it is done with.
    pub(super) fn script_key(&mut self, key: &str) -> bool {
        let digit = key.starts_with("Digit");
        let listens = |l: &Loaded| l.session.scripts_hear_keys();
        if !self.loaded.as_ref().is_some_and(listens) || !self.map_surface() {
            return false;
        }
        let Some(code) = script_code(key) else {
            return false;
        };
        let free = |v: HumanView| v.phase == Phase::Human && v.decision.is_none();
        if self.modal.is_some() || self.city_open || !self.view().is_some_and(free) {
            return digit;
        }
        let can =
            |unit: &Entity| (self.loaded.as_ref()).is_some_and(|l| l.session.may_be_in_hand(*unit));
        let unit = self.active.filter(can);
        // A unit that is gone in the meantime, or a move that waits for its yes: the key is for the game alone.
        if self.order(Command::PressKey { code, unit }).is_err() {
            return digit;
        }
        self.follow_script_unit();
        digit || self.modal.is_some()
    }

    /// Tells the scenario's scripts of the unit in hand as soon as it waits for its order: once, until another does or the
    /// next turn begins.
    pub(super) fn tell_of_unit(&mut self) {
        let hears = |l: &Loaded| l.session.scripts_hear_units();
        if !self.loaded.as_ref().is_some_and(hears) {
            return;
        }
        let Some(unit) = self.active.filter(|_| self.moving && self.map_surface()) else {
            return;
        };
        let Some(v) = self.view() else {
            return;
        };
        let told = Some((unit, v.observation.turn));
        if self.told_unit == told || v.phase != Phase::Human || v.decision.is_some() {
            return;
        }
        self.told_unit = told;
        let (chosen, words) = (self.clicked.take() == Some(unit), self.status.clone());
        if self.order(Command::PickUnit { unit, chosen }).is_ok() {
            self.follow_script_unit();
            let turn = v.observation.turn;
            // What a script has put in its place is known to it; not so the next one if the unit is gone.
            let held = self
                .loaded
                .as_ref()
                .and_then(|l| l.session.unit_of_scripts());
            if let Some(held) = held.filter(|&held| Some(held) == self.active) {
                self.told_unit = Some((held, turn));
            }
            if self.modal.is_none() {
                self.status = words;
            }
        }
    }

    /// Takes the unit in hand that a script has made the active one.
    fn follow_script_unit(&mut self) {
        let session = self.loaded.as_ref().map(|l| &l.session);
        let unit = session.and_then(|s| s.unit_of_scripts());
        if unit.is_some() && unit != self.active {
            self.active = unit;
            self.refresh();
            self.center();
        }
    }
}

/// The number ToTPP has for a key: letters and digits by their capitals' ASCII, 256 more with Shift, 512 with Ctrl.
fn script_code(key: &str) -> Option<u16> {
    if let Some(key) = key.strip_prefix("Shift+") {
        return Some(256 + script_code(key)?);
    }
    if let Some(key) = key.strip_prefix("Ctrl+") {
        return Some(512 + script_code(key)?);
    }
    if let Some(digit) = key.strip_prefix("Digit") {
        return Some(48 + digit.parse::<u16>().ok().filter(|d| *d < 10)?);
    }
    if let Some(n) = key.strip_prefix('F').and_then(|n| n.parse::<u16>().ok()) {
        return (1..=12).contains(&n).then_some(175 + n);
    }
    Some(match key {
        "ArrowUp" => 192,
        "ArrowDown" => 193,
        "ArrowLeft" => 194,
        "ArrowRight" => 195,
        "Home" => 196,
        "PageUp" => 197,
        "PageDown" => 198,
        "End" => 199,
        "Enter" => 208,
        "Escape" => 210,
        "Tab" => 211,
        "ShiftTab" => 256 + 211,
        "Backspace" => 214,
        "Delete" => 217,
        // Of the number pad.
        "+" => 171,
        "-" => 173,
        _ => match key.as_bytes() {
            [n @ b'0'..=b'9'] => 160 + u16::from(n - b'0'),
            [c] if c.is_ascii_alphabetic() || *c == b' ' => c.to_ascii_uppercase().into(),
            _ => return None,
        },
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keys_have_the_numbers_of_totpp() {
        let keys = [
            ("k", 75),
            ("Shift+k", 331),
            ("Ctrl+s", 595),
            ("Digit1", 49),
            ("1", 161),
            ("0", 160),
            ("-", 173),
            ("F3", 178),
            ("F12", 187),
            ("Tab", 211),
            ("ShiftTab", 467),
            ("Backspace", 214),
            ("Home", 196),
            (" ", 32),
        ];
        for (key, code) in keys {
            assert_eq!(script_code(key), Some(code), "{key}");
        }
        for key in ["?", "Alt+Enter", "F13", "Digit10", ""] {
            assert_eq!(script_code(key), None, "{key}");
        }
    }
}
