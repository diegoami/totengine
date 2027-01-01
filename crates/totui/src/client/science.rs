//! The F6 science advisor window (layout B, #315).
//!
//! Read-only: it shows the running project, the goal and the advances from
//! the civilization's own view. Its only commands are the existing goal
//! chooser and Clear goal; research rules are unchanged (native list rules,
//! #195). With the opt-in goal-estimates setting it also shows the path to
//! the goal with a turn estimate, and lets the available list sort by name.
use super::*;
use engine::research::TechTree;

use super::ledger::{say, say_centred, FOOT_Y, LEFT, WIDE};

const BOX_Y: f64 = 188.;
const KEYS_Y: f64 = 262.;
/// The lists begin here; lower where the lines of the path to the goal stand over them.
const LISTS_Y: f64 = 300.;
const PATH_H: f64 = 30.;
const ROW: f64 = 23.;
/// The advances one can take up next stand at the left, those one knows beside them in two columns.
const NEXT_W: f64 = 272.;
const KNOWN_X: f64 = LEFT + NEXT_W + 10.;
const KNOWN_W: f64 = (WIDE - NEXT_W - 10.) / 2.;

impl Client {
    fn known_advances(o: &engine::player::Observation, count: usize) -> Vec<bool> {
        (0..count)
            .map(|t| o.techs.get(t / 8).is_some_and(|b| b & (1 << (t % 8)) != 0))
            .collect()
    }

    /// The unknown advances the goal still needs, in an order they can be
    /// researched (prerequisites first, then by advance number).
    fn goal_path(&self, v: &HumanView) -> Option<Vec<usize>> {
        let goal = v.goal?;
        let rules = &self.loaded.as_ref()?.resources.rules;
        let tree = TechTree::from_rules(rules);
        let n = tree.techs.len();
        let mut known = Self::known_advances(&v.observation, n);
        let mut need = vec![false; n];
        let mut stack = vec![goal];
        while let Some(t) = stack.pop() {
            if t >= n || known[t] || std::mem::replace(&mut need[t], true) {
                continue;
            }
            stack.extend(tree.techs[t].prereqs.iter().flatten().copied());
        }
        let mut path = Vec::new();
        while let Some(next) = (0..n).find(|&t| need[t] && tree.can_research(t, &known)) {
            known[next] = true;
            need[next] = false;
            path.push(next);
        }
        Some(path)
    }

    /// Science per turn at the current rates, as the Science Advisor adds it up. A quote of the rates sees trade routes with
    /// partners that it has worked already, and comes to a little more.
    pub(super) fn science_per_turn(&self, v: &HumanView) -> Option<i32> {
        v.rates?;
        Some(engine::human::trade(&self.all_of(v)).1.science)
    }

    /// The known advances in the order of the Rules, as the original lists them.
    pub(super) fn known_list(&self, v: &HumanView) -> Vec<usize> {
        let count = self
            .loaded
            .as_ref()
            .map_or(0, |l| TechTree::from_rules(&l.resources.rules).techs.len());
        let known = Self::known_advances(&v.observation, count).into_iter();
        known.enumerate().filter(|k| k.1).map(|k| k.0).collect()
    }

    /// Where the lists begin, their first row, and how many rows there are.
    fn science_lists(&self) -> (f64, f64, usize) {
        let down = if self.enhancements.goal_estimates {
            PATH_H
        } else {
            0.
        };
        let first = LISTS_Y + down + 26.;
        let rows = ((FOOT_Y + 32. - first) / ROW) as usize;
        (LISTS_Y + down, first, rows)
    }

    pub(super) fn science_pages(&self) -> usize {
        let known = self.view().map_or(0, |v| self.known_list(&v).len());
        known.div_ceil(2 * self.science_lists().2).max(1)
    }

    pub(super) fn science_buttons(&self) -> Vec<Button> {
        let button = |x, y, w, h, label: &str, action| Button {
            x,
            y,
            w,
            h,
            label: label.into(),
            action,
        };
        let (lists, ..) = self.science_lists();
        let mut b = vec![button(
            LEFT + 8.,
            KEYS_Y,
            130.,
            28.,
            "Set goal…",
            Action::GoalList,
        )];
        if self.view().is_some_and(|v| v.goal.is_some()) {
            b.push(button(
                LEFT + 146.,
                KEYS_Y,
                118.,
                28.,
                "Clear goal",
                Action::ClearGoal,
            ));
        }
        if self.enhancements.goal_estimates {
            let label = match self.science_by_name {
                true => "Sort: name",
                false => "Sort: listed",
            };
            b.push(button(
                LEFT + NEXT_W - 98.,
                lists - 3.,
                98.,
                24.,
                label,
                Action::ScienceSort,
            ));
        }
        if self.science_pages() > 1 {
            let right = LEFT + WIDE - 6.;
            let (up, down) = (Action::Page(-1), Action::Page(1));
            b.push(button(right - 190., lists - 3., 92., 24., "Previous", up));
            b.push(button(right - 92., lists - 3., 92., 24., "Next", down));
        }
        b
    }

    /// An advance with the icon of its kind and age.
    fn advance_draw(
        &self,
        draws: &mut Vec<Draw>,
        at: (f64, f64),
        tech: usize,
        room: f64,
        color: &str,
        more: &str,
    ) {
        let defs = self.loaded.as_ref().and_then(|l| {
            let techs = l.resources.rules.tech_defs();
            techs.get(tech).map(|t| (t.category, t.epoch))
        });
        if let Some((Some(kind), Some(epoch))) = defs {
            let sprite = format!("advance-{kind}-{epoch}");
            if self.has_picture(&sprite) {
                draws.push(Draw::Sprite {
                    x: at.0,
                    y: at.1,
                    w: 36.,
                    h: 20.,
                    sprite,
                });
            }
        }
        let words = self.tech_name(tech) + more;
        let to = (at.0 + 42., at.1 + 1.);
        let size = ledger::fitting(&words, ledger::ROWS, room - 44.);
        say(draws, to, &words, size, color, room - 44.);
    }

    /// The flasks so far in a row as wide as the whole cost, closer together the more they are (`0x4a1ae0`), or a plain bar
    /// without the picture.
    fn flasks_draw(&self, draws: &mut Vec<Draw>, y: f64, progress: i32, cost: i32) {
        let (x, w) = (LEFT + 12., WIDE - 24.);
        draws.push(rect(x, y, w, 16., style::inset()));
        if cost <= 0 {
            return;
        }
        let share = (f64::from(progress) / f64::from(cost)).clamp(0., 1.);
        if !self.has_picture("resource-science") {
            draws.push(rect(x, y, w * share, 16., style::link()));
            return;
        }
        // More than one at every third place cannot be told apart.
        let most = (w / 3.) as i32;
        let step = (w - 16.) / f64::from(cost.min(most).max(1));
        let step = step.min(17.);
        let whole = ((w - 16.) / step).floor();
        let shown = (whole * share).round() as usize;
        for i in 0..shown {
            draws.push(Draw::Sprite {
                x: x + i as f64 * step,
                y,
                w: 16.,
                h: 16.,
                sprite: "resource-science".into(),
            });
        }
    }

    pub(super) fn science_draws(&self, draws: &mut Vec<Draw>, v: &HumanView) {
        let o = &v.observation;
        let estimates = self.enhancements.goal_estimates;
        let topic = o
            .research
            .target
            .map_or_else(|| "none yet".to_string(), |t| self.tech_name(t));
        let line = format!("{}: {topic}", self.label(0xec, "Researching"));
        say_centred(draws, BOX_Y, &line, style::TYPE_BODY, style::text_bright());
        let cost = o.research.cost.unwrap_or(0);
        let progress = i32::from(o.research.progress);
        self.flasks_draw(draws, BOX_Y + 22., progress, cost);
        ledger::outline(
            draws,
            (LEFT + 4., BOX_Y - 3., WIDE - 8., 45.),
            style::gold_dim(),
        );
        let science = self.science_per_turn(v).filter(|s| *s > 0);
        let turns = |bulbs: i32| science.map(|s| (bulbs.max(0) + s - 1) / s);
        let known_or = |n: Option<i32>| n.map_or_else(|| "?".to_string(), |n| n.to_string());
        let mut bulbs = format!(
            "{progress} of {} · {} a turn",
            known_or(o.research.cost),
            known_or(self.science_per_turn(v))
        );
        // The original's own words and sum: what one costs by what all cities bring in (`0x42186c..0x4218b9`).
        if let Some(every) = turns(cost).filter(|_| cost > 0) {
            let (each, of) = (
                self.label(0x170, "Discoveries Every"),
                self.label(0x171, "Turns"),
            );
            bulbs += &format!(" · {each} {every} {of}");
        }
        if estimates && o.research.target.is_some() && cost > 0 {
            if let Some(t) = turns(cost - progress) {
                bulbs.push_str(&format!(" · about {t} turns"));
            }
        }
        say_centred(draws, BOX_Y + 48., &bulbs, style::TYPE_BODY, style::text());
        let goal = v
            .goal
            .map_or_else(|| "none".to_string(), |g| self.tech_name(g));
        let goal = format!("{}: {goal}", self.label(0x173, "Goal"));
        let at = LEFT + 282.;
        let room = LEFT + WIDE - 8. - at;
        say(
            draws,
            (at, KEYS_Y + 5.),
            &goal,
            style::TYPE_BODY,
            style::text_bright(),
            room,
        );
        let path = if estimates { self.goal_path(v) } else { None };
        if let Some(path) = &path {
            let names: Vec<String> = path.iter().map(|&t| self.tech_name(t)).collect();
            let line = format!("Path: {}", names.join(" → "));
            let (x, room, size) = (LEFT + 8., WIDE - 16., style::TYPE_SMALL);
            say(draws, (x, 293.), &line, size, style::text_bright(), room);
            // Each advance costs at least the current one, so this is a lower
            // bound; the running project finishes first either way.
            let current_on_path = o.research.target.is_some_and(|t| path.contains(&t));
            let after = path.len() - usize::from(current_on_path);
            let bulbs_left = (cost - progress).max(0) + after as i32 * cost;
            let estimate = match turns(bulbs_left) {
                Some(t) if cost > 0 => format!(
                    "{} advance{} · at least about {t} turns at today's science rate (estimate)",
                    path.len(),
                    if path.len() == 1 { "" } else { "s" }
                ),
                _ => format!(
                    "{} advances · no estimate without science output",
                    path.len()
                ),
            };
            say(draws, (x, 309.), &estimate, size, style::gold(), room);
        }
        let (lists, first, rows) = self.science_lists();
        let per_page = 2 * rows;
        // Available next.
        let mut available: Vec<(usize, String)> = o
            .research
            .available
            .iter()
            .map(|&t| (t, self.tech_name(t)))
            .collect();
        if estimates && self.science_by_name {
            available.sort_by_key(|(_, n)| n.to_lowercase());
        }
        let title = format!("Available next ({})", available.len());
        let (size, bright) = (style::TYPE_BODY, style::text_bright());
        say(draws, (LEFT + 8., lists), &title, size, bright, 162.);
        let shown = if available.len() > rows {
            rows - 1
        } else {
            rows
        };
        for (row, (t, _)) in available.iter().take(shown).enumerate() {
            let toward = path.as_ref().is_some_and(|p| p.contains(t));
            let (color, more) = match toward {
                true => (style::gold(), " · toward goal"),
                false => (style::text(), ""),
            };
            let at = (LEFT + 8., first + row as f64 * ROW);
            self.advance_draw(draws, at, *t, NEXT_W - 8., color, more);
        }
        if available.len() > shown {
            let line = format!("+{} more in the research choice", available.len() - shown);
            let at = (LEFT + 8., first + shown as f64 * ROW + 2.);
            say(
                draws,
                at,
                &line,
                style::TYPE_SMALL,
                style::text_dim(),
                NEXT_W - 8.,
            );
        }
        // All that one knows, page by page.
        let known = self.known_list(v);
        let pages = self.science_pages();
        let page = self.page.min(pages - 1);
        let mut title = format!("Known advances ({})", known.len());
        if pages > 1 {
            title += &format!(" · page {}/{pages}", page + 1);
        }
        say(draws, (KNOWN_X, lists), &title, size, bright, 330.);
        for (i, &t) in known
            .iter()
            .skip(page * per_page)
            .take(per_page)
            .enumerate()
        {
            let x = KNOWN_X + (i / rows) as f64 * KNOWN_W;
            let at = (x, first + (i % rows) as f64 * ROW);
            self.advance_draw(draws, at, t, KNOWN_W, style::text(), "");
        }
        let line = "The goal only steers the next suggestion; the running project never changes.";
        let at = (LEFT + 8., FOOT_Y + 34.);
        say(
            draws,
            at,
            line,
            style::TYPE_SMALL,
            style::text_dim(),
            WIDE - 16.,
        );
    }
}
