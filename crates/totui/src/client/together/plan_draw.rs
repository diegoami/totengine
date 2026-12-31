//! The list of the day between the map and the column at its right: groups with their numbers, rows with a tick, and all the
//! arrows on the map.
use super::plan::{Group, Mark, Plan, Row};
use super::*;

const PAD: f64 = 10.;
const GAP: f64 = 6.;
const HEAD: f64 = 52.;
const GROUP: f64 = 26.;
const LINE: f64 = 16.;
const FOOT: f64 = 26.;
const BOX: f64 = 15.;
/// Left of the words is the tick.
const INDENT: f64 = 24.;

fn height(plan: &Plan, line: Result<usize, Group>) -> f64 {
    match line {
        Err(_) => GROUP,
        Ok(n) => {
            let row = &plan.rows[n];
            let more = [
                !row.detail.is_empty(),
                !row.why.is_empty(),
                row.chance.is_some(),
            ];
            LINE * (1. + more.iter().filter(|m| **m).count() as f64) + 8.
        }
    }
}

impl Client {
    /// What the list takes from the map.
    pub(in crate::client) fn plan_width(&self) -> f64 {
        let there = self.plan_open() && !self.watching() && !self.filming() && !self.alone();
        match there {
            true => (self.stage_w * 0.36).clamp(330., 500.) + GAP,
            false => 0.,
        }
    }

    fn plan_rect(&self) -> Option<(f64, f64, f64, f64)> {
        let wide = self.plan_width();
        if wide == 0. || self.city_open {
            return None;
        }
        let (x, y, w, h) = self.map_rect();
        let left = x + w + bars::BAR + GAP;
        Some((left, y, wide - GAP, h + bars::BAR))
    }

    /// The lines in sight, each with its top.
    fn plan_lines(&self) -> Vec<(Result<usize, Group>, f64, f64)> {
        let (Some((_, y, _, h)), Some(plan)) = (self.plan_rect(), self.plan()) else {
            return Vec::new();
        };
        let (mut at, end) = (y + HEAD, y + h - FOOT);
        let mut out = Vec::new();
        for line in plan.lines().into_iter().skip(plan.first) {
            let high = height(plan, line);
            if at + high > end {
                break;
            }
            out.push((line, at, high));
            at += high;
        }
        out
    }

    pub(super) fn plan_scroll(&mut self, by: isize) {
        let shown = self.plan_lines().len();
        if let Some(plan) = self.together.as_mut().and_then(|t| t.plan.as_mut()) {
            let all = plan.lines().len();
            let last = if plan.first == 0 && shown >= all {
                0
            } else {
                all.saturating_sub(4)
            };
            plan.first = plan.first.saturating_add_signed(by).min(last);
        }
    }

    fn on_the_plan(&self, x: f64, y: f64) -> bool {
        self.map_surface()
            && (self.plan_rect()).is_some_and(|(px, py, w, h)| {
                (px..px + w).contains(&x) && (py..py + h).contains(&y)
            })
    }

    pub(in crate::client) fn plan_wheel(&mut self, x: f64, y: f64, delta: i32) -> bool {
        let over = self.on_the_plan(x, y);
        if over {
            self.plan_scroll(delta as isize * 3);
        }
        over
    }

    /// A click on the list; whether it was one.
    pub(in crate::client) fn plan_click(&mut self, x: f64, y: f64) -> bool {
        if !self.on_the_plan(x, y) {
            return false;
        }
        let lines = self.plan_lines();
        let hit = lines
            .iter()
            .find(|(_, top, h)| (*top..top + h).contains(&y));
        let left = self.plan_rect().map_or(0., |r| r.0);
        let tick = x < left + PAD + INDENT;
        let Some(&(line, ..)) = hit else { return true };
        if let (Ok(n), false) = (line, tick) {
            self.choose_row(n);
            return true;
        }
        let Some(plan) = self.together.as_mut().and_then(|t| t.plan.as_mut()) else {
            return true;
        };
        match line {
            Ok(n) => plan.tick(n),
            Err(group) if tick => plan.tick_all(group),
            Err(group) => {
                if !plan.folded.remove(&group) {
                    plan.folded.insert(group);
                }
            }
        }
        true
    }

    pub(in crate::client) fn plan_draw(&self, draws: &mut Vec<Draw>) {
        let (Some((x, y, w, h)), Some(plan)) = (self.plan_rect(), self.plan()) else {
            return;
        };
        style::panel_frame(draws, x, y, w, h, true);
        let room = w - 2. * PAD;
        let line = |draws: &mut Vec<Draw>, x: f64, y: f64, w: f64, size, parts: Vec<Part>| {
            let edge = false;
            draws.push(Draw::Words {
                x,
                y,
                w,
                size,
                edge,
                parts,
            });
        };
        let bright = |s: &str| Part::new(s, style::TEXT_BRIGHT).bold();
        let title = vec![bright("The plan of the day")];
        line(draws, x + PAD, y + 6., room, style::TYPE_TITLE, title);
        let count = |g| plan.of(g).count();
        let counts = format!(
            "{} attack, {} move, {} cities, {} stay. Nothing is done yet.",
            count(Group::Attacks),
            count(Group::Moves),
            count(Group::Cities),
            count(Group::Stays)
        );
        let small = style::TYPE_SMALL;
        line(
            draws,
            x + PAD,
            y + 31.,
            room,
            small,
            vec![Part::new(counts, style::TEXT)],
        );
        for (at, top, high) in self.plan_lines() {
            match at {
                Err(group) => {
                    draws.push(rect(x + 3., top, w - 6., high - 2., "#00000066"));
                    let rows: Vec<&Row> = plan.of(group).map(|r| r.1).collect();
                    let on = rows.iter().filter(|r| r.mark == Mark::Yes).count();
                    let mark = match on {
                        0 => Mark::No,
                        _ => Mark::Yes,
                    };
                    let stays = group == Group::Stays;
                    if !stays {
                        tick_draw(draws, x + PAD, top + 5., mark, on < rows.len());
                    }
                    let sign = if plan.folded.contains(&group) {
                        "+"
                    } else {
                        "−"
                    };
                    let number = match stays {
                        true => rows.len().to_string(),
                        false => format!("{on} of {}", rows.len()),
                    };
                    let words = format!("{sign} {}: {number}", group.name());
                    let parts = vec![bright(&words)];
                    line(draws, x + PAD + INDENT, top + 4., room - INDENT, 15, parts);
                }
                Ok(n) => {
                    let row = &plan.rows[n];
                    if plan.chosen == Some(n) {
                        draws.push(rect(x + 3., top, w - 6., high, "#ffffff22"));
                    }
                    if row.group != Group::Stays {
                        tick_draw(draws, x + PAD, top + 3., row.mark, false);
                    }
                    self.row_draw(draws, row, (x + PAD + INDENT, top + 2.), room - INDENT);
                }
            }
        }
        let (now, then) = plan.gold;
        let sum =
            format!("Gold: {now} now, {then} after the cities. The wheel goes through the list.");
        let foot = vec![Part::new(sum, style::TEXT_DIM)];
        line(draws, x + PAD, y + h - FOOT + 6., room, small, foot);
    }

    fn row_draw(&self, draws: &mut Vec<Draw>, row: &Row, (x, y): (f64, f64), w: f64) {
        let dim = row.mark == Mark::No;
        let ink = |color| if dim { "#9a9684" } else { color };
        let you = if row.mark == Mark::You { "You: " } else { "" };
        let head = Part::new(format!("{you}{}", row.title), ink(style::TEXT)).bold();
        let mut lines = vec![head];
        if !row.detail.is_empty() {
            lines.push(Part::new(row.detail.clone(), ink(style::TEXT)));
        }
        if let Some(f) = &row.chance {
            let (words, color) = odds::in_a_line(f);
            lines.push(Part::new(words, ink(color)));
        }
        if !row.why.is_empty() {
            lines.push(Part::new(row.why.clone(), ink(style::TEXT_DIM)));
        }
        for (n, part) in lines.into_iter().enumerate() {
            let words = ledger::cut(&part.text, style::TYPE_SMALL, w);
            draws.push(Draw::Words {
                x,
                y: y + n as f64 * LINE,
                w,
                size: style::TYPE_SMALL,
                edge: false,
                parts: vec![Part {
                    text: words,
                    ..part
                }],
            });
        }
    }

    /// All that goes somewhere and is ticked, and thick what is looked at.
    pub(super) fn plan_arrows(&self, draws: &mut Vec<Draw>) {
        let Some(plan) = self.plan() else { return };
        let goes = |r: &&Row| r.mark == Mark::Yes && r.to.is_some() && r.to != r.from;
        for row in plan.rows.iter().filter(goes) {
            self.way_draw(draws, row.from, row.to, 0.5);
        }
        if let Some(row) = plan.chosen.and_then(|n| plan.rows.get(n)) {
            self.way_draw(
                draws,
                row.from,
                row.to.filter(|to| Some(*to) != row.from),
                1.,
            );
        }
    }
}

/// A box with a tick, or without; `some`: not all of what is below it.
fn tick_draw(draws: &mut Vec<Draw>, x: f64, y: f64, mark: Mark, some: bool) {
    draws.push(rect(x, y, BOX, BOX, "#c8c4b0"));
    draws.push(rect(x + 1., y + 1., BOX - 2., BOX - 2., "#1c1b16"));
    let ink = match mark {
        Mark::No => return,
        Mark::You => "#8fb8ff",
        Mark::Yes if some => "#b9a24a",
        Mark::Yes => "#ffd84a",
    };
    if some {
        draws.push(rect(x + 4., y + BOX / 2. - 1., BOX - 8., 3., ink));
        return;
    }
    for (a, b) in [((3., 7.), (6., 11.)), ((6., 11.), (12., 4.))] {
        draws.push(Draw::Line {
            x: x + a.0,
            y: y + a.1,
            x2: x + b.0,
            y2: y + b.1,
            color: ink.into(),
            width: 2.,
        });
    }
}

#[cfg(test)]
impl Client {
    /// The left upper corner of a row in sight.
    pub(super) fn plan_place(&self, n: usize) -> Option<(f64, f64)> {
        let (x, ..) = self.plan_rect()?;
        let lines = self.plan_lines();
        let line = lines.iter().find(|l| l.0 == Ok(n))?;
        Some((x + PAD, line.1))
    }

    pub(super) fn plan_middle(&self) -> (f64, f64) {
        let (x, y, w, h) = self.plan_rect().expect("the list");
        (x + w / 2., y + h / 2.)
    }
}
