//! The scroll bars at the map's edges, the borders that make the bars around it larger or smaller, and the map alone.
use super::chrome::{BAND_H, MENU_H};
use super::*;

/// Width of a scroll bar.
pub(super) const BAR: f64 = 12.;
/// The least length of what is dragged in it.
const THUMB: f64 = 28.;
/// The top bar's height can be anything between these.
pub(super) const BAND: (f64, f64) = (80., 260.);
/// The least width of the side bar, and of the map beside it.
pub(super) const SIDE_LEAST: f64 = 180.;
pub(super) const MAP_LEAST: f64 = 420.;
/// The least width of the top bar beside the small map.
const BAND_LEAST: f64 = 720.;
/// The line below the map, where the map is alone.
const EDGE: f64 = 738.;

/// A scroll bar: where it is, and where in it the part of the world that is seen begins and how long that is.
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct Bar {
    pub place: (f64, f64, f64, f64),
    pub from: f64,
    pub long: f64,
    /// What goes out at one end comes in at the other.
    pub round: bool,
}

impl Bar {
    /// How far from its beginning the thumb is taken hold of; beside it, in its middle.
    pub fn grab(&self, along: f64, track: f64) -> f64 {
        let mut off = along - self.from;
        if self.round {
            off = off.rem_euclid(track);
        }
        if (0. ..self.long).contains(&off) {
            off
        } else {
            self.long / 2.
        }
    }

    /// The part `seen` of `of` rows from the row `first` on, at this place; none where all are seen.
    pub(super) fn of_rows(
        place: (f64, f64, f64, f64),
        first: usize,
        seen: usize,
        of: usize,
    ) -> Option<Self> {
        let most = of.checked_sub(seen).filter(|&most| most > 0)?;
        let long = (place.3 * seen as f64 / of as f64).max(THUMB);
        let from = place.1 + first.min(most) as f64 / most as f64 * (place.3 - long);
        let round = false;
        Some(Self {
            place,
            from,
            long,
            round,
        })
    }

    /// The first row when the thumb begins at `to`.
    pub(super) fn row_at(&self, to: f64, seen: usize, of: usize) -> usize {
        let way = (self.place.3 - self.long).max(1.);
        let share = ((to - self.place.1) / way).clamp(0., 1.);
        (share * of.saturating_sub(seen) as f64).round() as usize
    }

    /// Across (0) or down (1).
    pub(super) fn draw(&self, axis: usize, draws: &mut Vec<Draw>) {
        let (x, y, w, h) = self.place;
        draws.push(rect(x, y, w, h, style::inset()));
        draws.push(rect(x + 1., y + 1., w - 2., h - 2., style::status()));
        let (start, track) = if axis == 0 { (x, w) } else { (y, h) };
        let end = start + track;
        let mut parts = vec![(self.from, self.long.min(end - self.from))];
        if self.from + self.long > end {
            parts.push((start, self.from + self.long - end));
        }
        for (from, long) in parts {
            let (x, y, w, h) = match axis {
                0 => (from, y + 2., long, h - 4.),
                _ => (x + 2., from, w - 4., long),
            };
            draws.push(rect(x, y, w, h, style::bar_thumb()));
            draws.push(rect(x, y, w, 1., style::band_light()));
        }
    }
}

impl Client {
    /// Height of the top bar.
    pub(super) fn band(&self) -> f64 {
        match self.enhancements.band {
            0 => BAND_H,
            // Of a low one the city window would cut a line.
            h if self.city_open => f64::from(h).clamp(BAND_H, BAND.1),
            h => f64::from(h).clamp(BAND.0, BAND.1),
        }
    }

    /// Width of the side bar that has this usual one.
    pub(super) fn side_width(&self, usual: f64) -> f64 {
        let own = f64::from(self.enhancements.side);
        if own == 0. {
            return usual;
        }
        // In a watched game the list of the civs has a width of its own.
        let least = if self.watching() { usual } else { SIDE_LEAST };
        // Where the small map stands in it, the top bar beside it needs room for its panels too.
        let beside = match !self.watching() && self.stage_w >= chrome::WIDE_MIN {
            true => BAND_LEAST,
            false => MAP_LEAST + 44.,
        };
        let most = self.stage_w - beside - 16. - self.plan_least();
        own.clamp(least, most.max(least))
    }

    /// Both bars are away and the map has their room; a watched game has its film for that.
    pub(super) fn alone(&self) -> bool {
        self.map_alone && self.loaded.is_some() && !self.city_open && !self.watching()
    }

    /// The border between top bar and map, and that between map and side bar.
    pub(super) fn borders(&self) -> [Option<(f64, f64, f64, f64)>; 2] {
        if !self.map_surface() || self.alone() {
            return [None, None];
        }
        let top = self.frame_top();
        let band = (!self.watching()).then_some((0., top - 8., self.band_end(), 10.));
        // Beside the small map as well, which reaches up to the menus.
        let up = if self.divide().is_some() {
            overview::TOP
        } else {
            top + 2.
        };
        let side = self.side().map(|(x, _)| (x - 8., up, 8., 738. - up));
        [band, side]
    }

    /// A border dragged to this place, or put back where it usually is.
    pub(super) fn move_border(&mut self, side: bool, to: Option<f64>, done: bool) {
        let before = self.anchor();
        if side {
            let own = to.map(|x| self.stage_w - 8. - x.clamp(0., self.stage_w));
            self.enhancements.side = own.map_or(0, |w| w.max(1.) as u16);
            // What is kept is what is seen.
            if own.is_some() {
                self.enhancements.side = self.side().map_or(0, |s| s.1 as u16);
            }
        } else {
            let own = to.map(|y| (y - MENU_H - 4.).clamp(BAND.0, BAND.1));
            self.enhancements.band = own.map_or(0, |h| h as u16);
        }
        self.keep_the_middle(before);
        if done {
            // Best effort, as with the other switches.
            if let Err(why) = storage::save_enhancements(&self.saves, &self.enhancements) {
                self.status = format!("The size is not kept: {why}.");
            }
        }
    }

    /// The left edge of the plan of the day dragged to this place, or put back where it usually is.
    pub(super) fn move_list_edge(&mut self, to: Option<f64>, done: bool) {
        let before = self.anchor();
        self.enhancements.list = match to {
            Some(x) => self.plan_wide_from(x),
            None => 0,
        };
        self.keep_the_middle(before);
        self.keep_near();
        if done {
            if let Err(why) = storage::save_enhancements(&self.saves, &self.enhancements) {
                self.status = format!("The width is not kept: {why}.");
            }
        }
    }

    pub(super) fn switch_alone(&mut self) -> Result<(), String> {
        if self.watching() {
            return self.watch_action(watch::Key::Film);
        }
        let before = self.anchor();
        self.map_alone = !self.map_alone;
        self.keep_the_middle(before);
        self.status = if self.map_alone {
            "The map alone; Shift+H or View brings the bars back."
        } else {
            "The bars are back."
        }
        .into();
        Ok(())
    }

    /// The scroll bars below the map and at its right.
    pub(super) fn scroll_bars(&self, o: &engine::player::Observation) -> [Option<Bar>; 2] {
        if self.filming() || self.city_open {
            return [None, None];
        }
        let (mx, my, mw, mh) = self.map_rect();
        let bar = |axis: usize| {
            let (place, start, track) = match axis {
                0 => ((mx, my + mh, mw, BAR), mx, mw),
                _ => ((mx + mw, my, BAR, mh), my, mh),
            };
            let (begin, world, round) = self.world_on(o, axis);
            let share = (track / world).min(1.);
            let long = (track * share).max(THUMB);
            let seen = (start - begin) / world;
            let from = if round {
                start + seen.rem_euclid(1.) * track
            } else if share < 1. {
                // The end of the world, or what lies beyond it.
                start + (seen / (1. - share)).clamp(0., 1.) * (track - long)
            } else {
                start
            };
            Some(Bar {
                place,
                from,
                long,
                round: round && share < 1.,
            })
        };
        [bar(0), bar(1)]
    }

    /// Where the world begins on the stage, how long it is, and whether it has no end.
    fn world_on(&self, o: &engine::player::Observation, axis: usize) -> (f64, f64, bool) {
        let half = [32. * self.zoom, 16. * self.zoom][axis];
        let pan = [self.pan.0, self.pan.1][axis];
        let tiles = f64::from([o.w2, o.h][axis]);
        if axis == 0 && o.wraps {
            return (pan - half, tiles * half, true);
        }
        (pan - half, (tiles + 1.) * half, false)
    }

    /// The thumb begins here now.
    pub(super) fn scroll_to(&mut self, axis: usize, to: f64) {
        let Some(v) = self.view() else { return };
        let o = &v.observation;
        let Some(bar) = self.scroll_bars(o)[axis] else {
            return;
        };
        let (start, track) = match axis {
            0 => (bar.place.0, bar.place.2),
            _ => (bar.place.1, bar.place.3),
        };
        let (_, world, _) = self.world_on(o, axis);
        if track >= world {
            return;
        }
        let half = [32. * self.zoom, 16. * self.zoom][axis];
        let seen = if bar.round {
            (to - start) / track
        } else {
            ((to - start) / (track - bar.long)).clamp(0., 1.) * (1. - track / world)
        };
        let pan = start - seen * world + half;
        match axis {
            0 => self.pan.0 = pan,
            _ => self.pan.1 = pan,
        }
        self.snap_pan();
    }

    pub(super) fn bars_draw(&self, draws: &mut Vec<Draw>, v: &HumanView) {
        for (axis, bar) in self.scroll_bars(&v.observation).into_iter().enumerate() {
            let Some(bar) = bar else { continue };
            bar.draw(axis, draws);
        }
        // Where the two meet.
        let (x, y, w, h) = self.map_rect();
        if !self.filming() && !self.city_open {
            draws.push(rect(x + w, y + h, BAR, BAR, style::inset()));
        }
    }

    /// Whose turn it is and what waits, in the line below a map without its bars.
    fn edge_words(&self, v: &HumanView) -> String {
        let o = &v.observation;
        let ground = |at: (u16, u16)| {
            let tile = o.seen.get(paths::stored(o, at.0, at.1)).copied().flatten();
            tile.map_or_else(String::new, |t| {
                format!(" · {}", self.ground_words(t.terrain, at))
            })
        };
        let unit = self
            .active
            .and_then(|a| o.units.iter().find(|u| u.index == a.slot));
        match v.phase {
            Phase::Human if v.decision.is_some() => "Resolve the required choice".into(),
            Phase::Human if self.moving && unit.is_some() => {
                let u = unit.unwrap();
                let moves = tips::moves_text(u.moves_left, o.movement_parts);
                let name = self.item_name(u.type_id as i8);
                format!("{name} · moves {moves}{}", ground((u.x, u.y)))
            }
            Phase::Human if !self.can_still_move(v) => "End of Turn".into(),
            Phase::Human => match self.inspect {
                Some(at) => format!("Viewing ({}, {}){}", at.0, at.1, ground(at)),
                None => "Viewing Pieces".into(),
            },
            Phase::Opponents if self.advancing => "Opponents are playing".into(),
            Phase::Opponents => "Opponents paused".into(),
            _ => "The game is over".into(),
        }
    }

    pub(super) fn edge_buttons(&self, v: &HumanView) -> Vec<Button> {
        let mut x = self.stage_w - 4.;
        let mut out = Vec::new();
        let mut add = |w: f64, label: String, action| {
            x -= w + 4.;
            out.push(Button {
                x,
                y: EDGE + 2.,
                w,
                h: 26.,
                label,
                action,
            });
        };
        add(140., "Bars [Shift+H]".into(), Action::Alone);
        let messages = format!("All messages ({})", self.notice_log.len());
        add(170., messages, Action::Messages);
        if v.phase == Phase::Opponents {
            let words = if self.advancing {
                "Pause opponents"
            } else {
                "Continue opponents"
            };
            add(170., words.into(), Action::Work);
        } else if v.phase == Phase::Human && v.decision.is_none() && !self.can_still_move(v) {
            add(170., "End turn [Ctrl+N]".into(), Action::End);
        }
        // Tab and Enter begin with the end of the turn.
        out.reverse();
        out
    }

    pub(super) fn edge_draw(&self, draws: &mut Vec<Draw>, v: &HumanView) {
        draws.push(rect(0., EDGE, self.stage_w, 768. - EDGE, style::status()));
        draws.push(rect(0., EDGE, self.stage_w, 1., style::gold_dim()));
        let buttons = self.edge_buttons(v);
        let end = buttons.first().map_or(self.stage_w, |b| b.x) - 12.;
        let half = (end - 24.) / 2.;
        let size = style::TYPE_SMALL;
        let y = EDGE + 8.;
        let words = ledger::cut(&self.edge_words(v), size, half);
        draws.push(text(12., y, &words, size, style::text_bright()));
        let told = self.deed_in_a_line().unwrap_or_else(|| self.feedback());
        let told = ledger::cut(&told, size, half);
        draws.push(text(24. + half, y, &told, size, style::gold()));
    }
}
