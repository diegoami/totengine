//! The map of the whole known world: a rectangle at the top of the column at the right, with a row of switches for what is
//! shown on it, and the same map large over the main one.
//!
//! What the original's small map does, read in its routines (`0x406e61`, `0x40733c` of the Multiplayer Gold Edition): a
//! square is whole pixels, twice as wide as high; a city is one square in its owner's colour; of the units only the one in
//! hand is there, and it blinks; a world that wraps is centred on what the main map shows. So it is here. The switches, the
//! dark ground and the size are ours. Everything comes from the civ's filtered view: what it does not know is not there,
//! whatever is switched on.
//!
//! The ground is one picture with one pixel to half a square, drawn so and so many device pixels large. It gets another name
//! when it changes, and an adapter asks for it only then.
use super::atlas::Sprite;
use super::*;
use std::borrow::Cow;
use std::collections::{BTreeMap, BTreeSet};

type Area = (f64, f64, f64, f64);
type Rgb = [u8; 3];

/// Names of the pictures made here.
pub(super) const GROUND: &str = "overview-ground-";
const SYMBOL: &str = "overview-symbol-";

/// The map's upper edge: right under the line of the menus.
pub(super) const TOP: f64 = chrome::MENU_H + 4.;
/// Around the map in its panel.
const PAD: f64 = 4.;
/// Height of the row of switches.
pub(super) const ROW: f64 = 26.;
/// Between the map and what stands below it: the line that is dragged.
pub(super) const GAP: f64 = 8.;
/// The lower end of the column.
const FOOT: f64 = 760.;
/// So much of the column the map takes of its own accord, and so much at most.
const USUAL: f64 = 0.45;
const MOST: f64 = 0.7;
const LEAST: f64 = 80.;
/// How much larger than whole the world is drawn, by steps of plus and minus.
pub(super) const SCALES: [f64; 6] = [1., 1.5, 2., 3., 4., 6.];

/// The panel's ground, and that of squares nobody has seen.
/// Around a city, and around one that the scenario counts.
pub(super) const EDGE: &str = style::fixed::TOWN_EDGE;
pub(super) const WAR: &str = style::fixed::FOE;

/// What can be shown or hidden.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Mark {
    Towns,
    Troops,
    Fleets,
    Goals,
    Borders,
    Roads,
    Finds,
}

/// The keys of the row.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Key {
    Show(Mark),
    Less,
    More,
    /// The map large over the main one, and away again.
    Large,
    /// Only the row is left of the small one, or all is back.
    Fold,
}

pub(super) const MARKS: [Mark; 7] = [
    Mark::Towns,
    Mark::Troops,
    Mark::Fleets,
    Mark::Goals,
    Mark::Borders,
    Mark::Roads,
    Mark::Finds,
];

impl Mark {
    /// Its bit among the choices that are not the usual ones.
    fn bit(self) -> u16 {
        1 << self as u16
    }

    fn usual(self) -> bool {
        matches!(self, Self::Towns | Self::Fleets | Self::Goals)
    }

    fn words(self) -> &'static str {
        match self {
            Self::Towns => "Cities",
            Self::Troops => "Land units",
            Self::Fleets => "Ships and aircraft",
            Self::Goals => "Objectives of the scenario",
            Self::Borders => "Land around the cities, in their owners' colours",
            Self::Roads => "Roads and railroads",
            Self::Finds => "Resources",
        }
    }
}

/// How the world lies in a place on the stage. It is counted in units: one is half a square across and a whole one down.
/// The square (x, y) begins at the unit (x, y) and is two wide.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Chart {
    /// Device pixels to a pixel of the stage.
    sharp: f64,
    /// Device pixels to a unit.
    pub scale: f64,
    /// The first device pixel.
    at: (f64, f64),
    /// The first unit that is shown, and how many are.
    pub from: (i32, i32),
    pub units: (i32, i32),
    /// The world's width in units, and whether it has no end across.
    wide: i32,
    wraps: bool,
}

impl Chart {
    /// The world in this place, so many times as large as it is when all of it fits, with `middle` in the middle.
    fn new(
        o: &engine::player::Observation,
        sharp: f64,
        (x, y, w, h): Area,
        factor: f64,
        middle: (f64, f64),
    ) -> Self {
        // The uneven rows begin half a square further right; on a round world that half comes in at the left.
        let wide = i32::from(o.w2) + i32::from(!o.wraps);
        let high = i32::from(o.h);
        let (left, top) = ((x * sharp).ceil(), (y * sharp).ceil());
        let room = (
            (((x + w) * sharp).floor() - left).max(1.),
            (((y + h) * sharp).floor() - top).max(1.),
        );
        let whole = (room.0 / f64::from(wide)).min(room.1 / f64::from(high));
        let scale = even(whole * factor);
        let fits = |room: f64, all: i32| ((room / scale + 1e-6).floor() as i32).clamp(1, all);
        let units = (fits(room.0, wide), fits(room.1, high));
        let begin = |middle: f64, units: i32| (middle - f64::from(units) / 2.).round() as i32;
        let from = (
            match begin(middle.0, units.0) {
                u if o.wraps => u.rem_euclid(wide),
                u => u.clamp(0, wide - units.0),
            },
            begin(middle.1, units.1).clamp(0, high - units.1),
        );
        let gap = |room: f64, units: i32| ((room - f64::from(units) * scale) / 2.).floor().max(0.);
        Self {
            sharp,
            scale,
            at: (left + gap(room.0, units.0), top + gap(room.1, units.1)),
            from,
            units,
            wide,
            wraps: o.wraps,
        }
    }

    fn device(&self, u: f64, v: f64) -> (f64, f64) {
        (
            self.at.0 + (u * self.scale).round(),
            self.at.1 + (v * self.scale).round(),
        )
    }

    /// What of the stage the map covers.
    pub(super) fn place(&self) -> Area {
        let (x, y) = self.at;
        let (x2, y2) = self.device(f64::from(self.units.0), f64::from(self.units.1));
        let s = self.sharp;
        (x / s, y / s, (x2 - x) / s, (y2 - y) / s)
    }

    /// The unit under a place of the stage, or the nearest that is shown.
    pub(super) fn under(&self, x: f64, y: f64) -> (f64, f64) {
        let along = |at: f64, first: f64, units: i32| {
            ((at * self.sharp - first) / self.scale).clamp(0., f64::from(units))
        };
        (
            f64::from(self.from.0) + along(x, self.at.0, self.units.0),
            f64::from(self.from.1) + along(y, self.at.1, self.units.1),
        )
    }

    /// The square under a place of the stage.
    pub(super) fn square(&self, o: &engine::player::Observation, x: f64, y: f64) -> (u16, u16) {
        // By the pixels that the squares have: where a unit is no whole number of them, those are rounded.
        let along = |at: f64, first: f64, units: i32| {
            let pixel = at * self.sharp - first + 1e-6;
            let unit = (pixel / self.scale).floor();
            let begins = |unit: f64| (unit * self.scale).round();
            let unit = if pixel < begins(unit) {
                unit - 1.
            } else if pixel >= begins(unit + 1.) {
                unit + 1.
            } else {
                unit
            };
            (unit as i32).clamp(0, units - 1)
        };
        let u = self.from.0 + along(x, self.at.0, self.units.0);
        let row = self.from.1 + along(y, self.at.1, self.units.1);
        let odd = row & 1;
        let col = (u - odd).div_euclid(2) * 2 + odd;
        let col = if self.wraps {
            col.rem_euclid(i32::from(o.w2))
        } else {
            col.clamp(odd, i32::from(o.w2) - 2 + odd)
        };
        (col as u16, row as u16)
    }

    /// A square's device pixels, as left, top, right and bottom; `None` where it is not shown.
    pub(super) fn pixels(&self, x: u16, y: u16) -> Option<[f64; 4]> {
        let mut u = i32::from(x) - self.from.0;
        if self.wraps {
            u = u.rem_euclid(self.wide);
            // Its left half is beyond the left edge.
            if u == self.wide - 1 && self.units.0 < self.wide {
                u = -1;
            }
        }
        let v = i32::from(y) - self.from.1;
        if u < -1 || u >= self.units.0 || !(0..self.units.1).contains(&v) {
            return None;
        }
        let (left, top) = self.device(f64::from(u.max(0)), f64::from(v));
        let end = (u + 2).min(self.units.0);
        let (right, bottom) = self.device(f64::from(end), f64::from(v + 1));
        Some([left, top, right, bottom])
    }

    /// The same, at least so large, around the same middle and inside the map.
    fn mark(&self, [l, t, r, b]: [f64; 4], least: (f64, f64)) -> [f64; 4] {
        let (x2, y2) = self.device(f64::from(self.units.0), f64::from(self.units.1));
        let grown = |a: f64, b: f64, least: f64, from: f64, to: f64| {
            let more = (least - (b - a)).max(0.);
            let a = (a - (more / 2.).floor()).min(to - least).max(from);
            (a, (a + least.max(b - a)).min(to))
        };
        let (l, r) = grown(l, r, least.0, self.at.0, x2);
        let (t, b) = grown(t, b, least.1, self.at.1, y2);
        [l, t, r, b]
    }

    fn dot(&self, [l, t, r, b]: [f64; 4], color: &str, blink: bool) -> Draw {
        let s = self.sharp;
        Draw::Dot {
            x: l / s,
            y: t / s,
            w: (r - l) / s,
            h: (b - t) / s,
            color: color.into(),
            blink,
        }
    }

    /// The same with one device pixel more on every side, as far as the map goes.
    fn around(&self, [l, t, r, b]: [f64; 4]) -> [f64; 4] {
        let (x2, y2) = self.device(f64::from(self.units.0), f64::from(self.units.1));
        [
            (l - 1.).max(self.at.0),
            (t - 1.).max(self.at.1),
            (r + 1.).min(x2),
            (b + 1.).min(y2),
        ]
    }

    /// The ground's picture, in two pieces where the world's seam is in sight.
    fn ground(&self, sprite: &str) -> Vec<Draw> {
        let first = (self.wide - self.from.0).min(self.units.0);
        let mut pieces = vec![(self.from.0, 0, first)];
        if first < self.units.0 {
            pieces.push((0, first, self.units.0 - first));
        }
        let s = self.sharp;
        let draw = |(from, to, units): (i32, i32, i32)| {
            let (x, y) = self.device(f64::from(to), 0.);
            let (x2, y2) = self.device(f64::from(to + units), f64::from(self.units.1));
            Draw::Piece {
                x: x / s,
                y: y / s,
                w: (x2 - x) / s,
                h: (y2 - y) / s,
                sprite: sprite.into(),
                from: [from, self.from.1, units, self.units.1].map(|n| n as u32),
            }
        };
        pieces.into_iter().map(draw).collect()
    }
}

/// Whole device pixels to a unit, where that makes the map only a little smaller. Else the squares differ by a pixel.
fn even(scale: f64) -> f64 {
    let whole = (scale + 1e-6).floor();
    if whole >= 1. && whole / scale >= 0.88 {
        whole
    } else {
        scale
    }
}

/// What is kept of the pictures: the grounds last shown by their names, and the colours of the terrains.
#[derive(Default)]
pub(super) struct Kept {
    grounds: Vec<(String, std::rc::Rc<Sprite>)>,
    colors: Option<(String, [Rgb; 16])>,
}

/// So many grounds stay: an adapter may still ask for that of the frame before.
const KEPT: usize = 8;

fn rgb(color: &str) -> Rgb {
    let at = |i: usize| u8::from_str_radix(color.get(i..i + 2).unwrap_or("0"), 16).unwrap_or(0);
    [at(1), at(3), at(5)]
}

fn mixed(a: Rgb, b: Rgb, part: f64) -> Rgb {
    let one = |i: usize| f64::from(a[i]) * (1. - part) + f64::from(b[i]) * part;
    [0, 1, 2].map(|i| one(i).round() as u8)
}

fn light(c: Rgb) -> f64 {
    0.3 * f64::from(c[0]) + 0.59 * f64::from(c[1]) + 0.11 * f64::from(c[2])
}

/// A ground's colour as dark and calm as the original's are (grass `#395231`, plains `#5a5a29`, ocean `#39426b`), however
/// glaring a scenario's own pictures: the lighter it is the more it is darkened, so that ice is still lighter than sand.
fn muted(c: Rgb) -> Rgb {
    let was = light(c).max(1.);
    let to = if was > 56. {
        56. + (was - 56.) * 0.3
    } else {
        was
    };
    let grey = [was as u8; 3];
    mixed(c, grey, 0.45).map(|v| (f64::from(v) * to / was).round().min(255.) as u8)
}

/// Squares of a city's land, as far as its citizens work.
fn near_a_city() -> impl Iterator<Item = (i32, i32)> {
    let all = (-4..=4).flat_map(|dy: i32| (-4..=4).map(move |dx: i32| (dx, dy)));
    all.filter(|(dx, dy)| (dx + dy) % 2 == 0 && dx.abs() + dy.abs() <= 4)
        .filter(|(dx, dy)| dx.abs() != 4 && dy.abs() != 4)
}

struct Hash(u64);
impl Hash {
    fn add(&mut self, value: u64) {
        self.0 = (self.0 ^ value)
            .wrapping_mul(0x9e37_79b9_7f4a_7c15)
            .rotate_left(29);
    }
}

impl Client {
    // ---- where it is -------------------------------------------------------------------------------------------------

    /// A person's game on a stage with the side column has the map there.
    fn in_the_column(&self) -> Option<(f64, f64)> {
        if self.watching() || self.filming() || self.loaded.is_none() {
            return None;
        }
        self.side_x()?;
        // The city window hides the list; the map stays where it was.
        let usual = match self.own_list() {
            true => watch::LIST_OWN,
            false => chrome::SIDE_W,
        };
        let w = self.side_width(usual);
        Some((self.stage_w - w - 8., w))
    }

    /// Where the top bar ends: at the column with the map, else at the stage's edge.
    pub(super) fn band_end(&self) -> f64 {
        self.in_the_column().map_or(self.stage_w, |c| c.0 - 8.)
    }

    /// What is left of the column beside the map: its left and upper edge, width and height. In a person's game on a wide
    /// stage it begins below the small map. `None` without a column.
    pub(super) fn column_rest(&self) -> Option<Area> {
        let (x, w) = self.side()?;
        let top = match self.in_the_column() {
            Some(_) => {
                let (_, y, _, h) = self.overview_rect();
                y + h + GAP
            }
            None => self.frame_top(),
        };
        Some((x, top, w, FOOT - top))
    }

    /// Height of the panel with a map so wide, as the world's shape and the person want it.
    fn panel_height(&self, w: f64) -> f64 {
        if self.enhancements.overview_folded {
            return ROW + 2.;
        }
        let around = 2. * PAD + ROW;
        let column = FOOT - TOP;
        let shape = self.loaded.as_ref().map(|l| l.session.map_shape());
        let natural = shape.map_or(LEAST, |(w2, h, wraps)| {
            let wide = f64::from(w2) + f64::from(u8::from(!wraps));
            let sharp = self.stage_pixels;
            let room = ((w - 2. * PAD) * sharp).floor();
            (even(room / wide) * f64::from(h) + 1.).ceil() / sharp + 1.
        });
        let most = natural.min(column * MOST - around).max(LEAST);
        let own = f64::from(self.enhancements.overview_high);
        let high = if own > 0. {
            own.clamp(LEAST, most)
        } else {
            natural.min(column * USUAL - around).max(LEAST)
        };
        (high + around).ceil()
    }

    /// The panel `(x, y, w, h)` of the small map: at the top of the column; on a stage without one at the right of the top
    /// bar; in a watched game under the list of the civs, and nowhere on a narrow stage.
    pub(super) fn overview_rect(&self) -> Area {
        if self.alone() {
            return (0., -1000., 120., 120.);
        }
        if let Some((x, w)) = self.in_the_column() {
            return (x, TOP, w, self.panel_height(w));
        }
        if self.watching_map() {
            return self.watched_overview();
        }
        let h = self.band() - 8.;
        let w = h.min((self.stage_w * 0.16).floor());
        (self.stage_w - w - 6., TOP, w, h)
    }

    /// Whether the small map has its row of switches: where it stands in the column.
    fn has_row(&self) -> bool {
        self.in_the_column().is_some()
    }

    /// Where in its panel the map itself may be; `None` while it is folded.
    fn small_room(&self) -> Option<Area> {
        let (x, y, w, h) = self.overview_rect();
        let row = if self.has_row() { ROW } else { 0. };
        let folded = row > 0. && self.enhancements.overview_folded;
        (y > 0. && !folded).then_some((x + PAD, y + PAD, w - 2. * PAD, h - 2. * PAD - row))
    }

    /// The large map over the main one, as a box.
    pub(super) fn large_rect(&self) -> Area {
        let (x, y, w, h) = self.map_rect();
        (x, y, w + bars::BAR, h + bars::BAR)
    }

    fn large(&self) -> bool {
        matches!(self.modal, Some(Modal::Chart))
    }

    /// The unit in the middle of what the main map shows.
    fn seen_middle(&self) -> (f64, f64) {
        self.unit_at(self.anchor())
    }

    /// The unit of the small map that lies at a place of the main one.
    fn unit_at(&self, (x, y): (f64, f64)) -> (f64, f64) {
        (
            (x - self.pan.0) / (32. * self.zoom) + 1.,
            (y - self.pan.1) / (16. * self.zoom) + 0.5,
        )
    }

    fn scale_step(&self) -> usize {
        usize::from(self.enhancements.overview_scale).min(SCALES.len() - 1)
    }

    /// The large map begins with what is known, as large as there is room for it: how large, and what is in the middle.
    pub(super) fn known_part(&self, v: &HumanView) -> (f64, Option<(f64, f64)>) {
        let o = &v.observation;
        let (wide, cols) = (i32::from(o.w2), usize::from(o.w2 / 2).max(1));
        let (mut across, mut down) = (vec![false; cols], (i32::MAX, i32::MIN));
        let seen = (o.seen.iter().enumerate()).filter(|(_, t)| t.is_some());
        let seen = seen.map(|(i, _)| (i % cols, (i / cols) as i32));
        let towns = o
            .cities
            .iter()
            .map(|c| (usize::from(c.x / 2), i32::from(c.y)));
        for (col, row) in seen.chain(towns) {
            across[col.min(cols - 1)] = true;
            down = (down.0.min(row), down.1.max(row));
        }
        // On a round world it begins behind the widest gap that nobody has seen; else the edges are the ends.
        let known: Vec<i32> = (0..cols)
            .filter(|&c| across[c])
            .map(|c| 2 * c as i32)
            .collect();
        let (Some(&first), Some(&last)) = (known.first(), known.last()) else {
            return (1., None);
        };
        let (mut from, mut to) = (first, last);
        if o.wraps {
            let mut gap = first + wide - last;
            for two in known.windows(2).filter(|t| t[1] - t[0] > 2) {
                if two[1] - two[0] > gap {
                    gap = two[1] - two[0];
                    (from, to) = (two[1], two[0] + wide);
                }
            }
        }
        // With a little room around it: two squares on every side.
        let (w, h) = (
            f64::from(to - from + 3 + 8),
            f64::from(down.1 - down.0 + 1 + 4),
        );
        let (_, _, rw, rh) = self.large_room();
        let whole = (rw / (f64::from(wide) + 1.)).min(rh / f64::from(o.h));
        let factor = ((rw / w).min(rh / h) / whole).clamp(1., 4.);
        let middle = (
            f64::from(from + to + 3) / 2.,
            f64::from(down.0 + down.1 + 1) / 2.,
        );
        (factor, Some(middle))
    }

    /// Where in its box the large map may be.
    fn large_room(&self) -> Area {
        let (x, y, w, h) = self.large_rect();
        (x + 8., y + 8., w - 16., h - 16. - ROW)
    }

    /// The small map as it is now.
    pub(super) fn small_chart(&self, v: &HumanView) -> Option<Chart> {
        let room = self.small_room()?;
        let factor = match self.watching() {
            true => 1.,
            false => SCALES[self.scale_step()],
        };
        let middle = self.overview.held.unwrap_or_else(|| self.seen_middle());
        let o = &v.observation;
        Some(Chart::new(o, self.stage_pixels, room, factor, middle))
    }

    pub(super) fn large_chart(&self, v: &HumanView) -> Option<Chart> {
        if !self.large() {
            return None;
        }
        let room = self.large_room();
        let factor = self.overview.large.max(1.);
        let middle = self.overview.looked.unwrap_or_else(|| self.seen_middle());
        let o = &v.observation;
        Some(Chart::new(o, self.stage_pixels, room, factor, middle))
    }

    /// What of the small map can be taken hold of.
    pub(super) fn overview_hold(&self, v: &HumanView) -> Option<Area> {
        if !self.map_surface() {
            return None;
        }
        self.small_chart(v).map(|c| c.place())
    }

    /// The line below the small map, which can be dragged.
    pub(super) fn divide(&self) -> Option<Area> {
        let (x, w) = self.in_the_column()?;
        if !self.map_surface() || self.enhancements.overview_folded {
            return None;
        }
        let (_, y, _, h) = self.overview_rect();
        Some((x, y + h - 1., w, GAP + 1.))
    }

    /// The line dragged to this height, or the usual size again.
    pub(super) fn move_divide(&mut self, to: Option<f64>, done: bool) {
        if self.in_the_column().is_none() {
            return;
        }
        let around = 2. * PAD + ROW;
        let own = to.map(|y| (y - TOP - around).clamp(LEAST, 700.));
        self.enhancements.overview_high = own.map_or(0, |h| h as u16);
        if own.is_some() {
            // What is kept is what is seen.
            let high = self.overview_rect().3 - around;
            self.enhancements.overview_high = high as u16;
        }
        if done {
            self.keep_the_overview();
        }
    }

    fn keep_the_overview(&mut self) {
        // Best effort, as with the other switches.
        if let Err(why) = storage::save_enhancements(&self.saves, &self.enhancements) {
            self.status = format!("The choice is not kept: {why}.");
        }
    }

    // ---- what it shows -----------------------------------------------------------------------------------------------

    pub(super) fn overview_shows(&self, mark: Mark) -> bool {
        mark.usual() != (self.enhancements.overview_marks & mark.bit() != 0)
    }

    /// The marks there are in this game.
    fn marks_here(&self, v: &HumanView) -> impl Iterator<Item = Mark> {
        let goals = !v.objectives.is_empty();
        let all = MARKS.into_iter();
        all.filter(move |&m| m != Mark::Goals || goals)
    }

    /// The colour of each terrain of the map that is shown, by its own pictures.
    fn ground_colors(&self) -> [Rgb; 16] {
        let assets = self.assets_shown();
        let mut kept = self.overview.kept.borrow_mut();
        if let Some((of, colors)) = &kept.colors {
            if *of == assets {
                return *colors;
            }
        }
        let atlas = self.atlas();
        let mean = |t: usize| {
            let ground = atlas?.sprites.get(&format!("terrain-{t}-0"))?;
            // Woods and hills are a picture of their own over it.
            let over = atlas?.sprites.get(&format!("overlay-{t}-0"));
            let over = over.filter(|s| (s.w, s.h) == (ground.w, ground.h));
            let over = over.map_or(&[][..], |s| s.rgba.as_chunks::<4>().0);
            let mut sum = [0u64; 4];
            for (i, p) in ground.rgba.as_chunks::<4>().0.iter().enumerate() {
                let p = over.get(i).filter(|p| p[3] > 127).unwrap_or(p);
                if p[3] > 0 {
                    (0..3).for_each(|k| sum[k] += u64::from(p[k]));
                    sum[3] += 1;
                }
            }
            let all = sum[3].max(1);
            Some([0, 1, 2].map(|k| (sum[k] / all) as u8))
        };
        let colors = std::array::from_fn(|t| muted(mean(t).unwrap_or([0x50, 0x58, 0x40])));
        kept.colors = Some((assets, colors));
        colors
    }

    /// The name of the ground's picture as the civ knows the world now. It is made when it has changed.
    pub(super) fn ground_picture(&self, v: &HumanView) -> String {
        let o = &v.observation;
        let [borders, roads, finds] =
            [Mark::Borders, Mark::Roads, Mark::Finds].map(|m| self.overview_shows(m));
        let colors = self.ground_colors();
        let mut hash = Hash(u64::from(o.w2) << 32 | u64::from(o.h) << 8 | u64::from(o.wraps));
        hash.add(u64::from(borders) | u64::from(roads) << 1 | u64::from(finds) << 2);
        hash.add(self.map_shown as u64);
        for c in colors {
            hash.add(u64::from(c[0]) << 16 | u64::from(c[1]) << 8 | u64::from(c[2]));
        }
        for eight in o.seen.chunks(8) {
            let one = |t: &Option<engine::player::TileView>| {
                t.map_or(0xff, |t| {
                    t.terrain & 15
                        | u8::from(roads && t.road) << 4
                        | u8::from(roads && t.rail) << 5
                        | u8::from(finds && t.special) << 6
                })
            };
            let bytes = eight.iter().fold(0, |all, t| all << 8 | u64::from(one(t)));
            hash.add(bytes);
        }
        for c in o.cities.iter().filter(|_| borders) {
            hash.add(u64::from(c.x) << 24 | u64::from(c.y) << 8 | u64::from(c.owner));
        }
        let name = format!("{GROUND}{:016x}", hash.0);
        let mut kept = self.overview.kept.borrow_mut();
        if let Some(at) = kept.grounds.iter().position(|k| k.0 == name) {
            // The last of them is the one shown.
            let one = kept.grounds.remove(at);
            kept.grounds.push(one);
            return name;
        }
        let picture = self.ground_drawn(o, &colors, (borders, roads, finds));
        if kept.grounds.len() >= KEPT {
            kept.grounds.remove(0);
        }
        kept.grounds.push((name.clone(), picture.into()));
        name
    }

    fn ground_drawn(
        &self,
        o: &engine::player::Observation,
        colors: &[Rgb; 16],
        (borders, roads, finds): (bool, bool, bool),
    ) -> Sprite {
        let w = usize::from(o.w2) + usize::from(!o.wraps);
        let cols = usize::from(o.w2 / 2);
        let owners = if borders {
            self.land_of_cities(o)
        } else {
            BTreeMap::new()
        };
        let unknown = style::rgb(style::unknown());
        let mut rgba = [unknown[0], unknown[1], unknown[2], 255].repeat(w * usize::from(o.h));
        for (i, tile) in o.seen.iter().enumerate().take(cols * usize::from(o.h)) {
            let Some(tile) = tile else { continue };
            let y = i / cols;
            let x = i % cols * 2 + y % 2;
            let mut color = colors[usize::from(tile.terrain & 15)];
            if let Some(&owner) = owners.get(&i) {
                color = mixed(color, rgb(chrome::civ_color(owner)), 0.34);
            }
            if roads && tile.rail {
                color = mixed(color, [0xc8, 0xc0, 0xb0], 0.7);
            } else if roads && tile.road {
                color = mixed(color, [0xa8, 0x84, 0x50], 0.7);
            }
            if finds && self.find_at((x as u16, y as u16)).resource > 0 {
                color = mixed(color, [0xe8, 0xd0, 0x60], 0.75);
            }
            for half in 0..2 {
                let at = 4 * (y * w + (x + half) % w);
                rgba[at..at + 3].copy_from_slice(&color);
            }
        }
        Sprite {
            w: w as u32,
            h: u32::from(o.h),
            rgba,
        }
    }

    /// Whose city is nearest to each known square that its citizens could work, by the squares' numbers.
    fn land_of_cities(&self, o: &engine::player::Observation) -> BTreeMap<usize, u8> {
        let mut out: BTreeMap<usize, (i32, u8)> = BTreeMap::new();
        for c in &o.cities {
            for (dx, dy) in near_a_city() {
                let (mut x, y) = (i32::from(c.x) + dx, i32::from(c.y) + dy);
                if o.wraps {
                    x = x.rem_euclid(i32::from(o.w2));
                }
                if !(0..i32::from(o.w2)).contains(&x) || !(0..i32::from(o.h)).contains(&y) {
                    continue;
                }
                let at = y as usize * usize::from(o.w2 / 2) + x as usize / 2;
                let far = (dx.abs() + dy.abs(), c.owner);
                let nearest = out.entry(at).or_insert(far);
                *nearest = (*nearest).min(far);
            }
        }
        out.into_iter()
            .map(|(at, (_, owner))| (at, owner))
            .collect()
    }

    /// The pictures of this module, by their names.
    pub(super) fn overview_picture(&self, name: &str) -> Option<Cow<'static, Sprite>> {
        if let Some(shape) = shapes::picture(name) {
            return Some(Cow::Owned(shape));
        }
        if name.starts_with(GROUND) {
            let kept = self.overview.kept.borrow();
            let one = kept.grounds.iter().find(|k| k.0 == name)?;
            return Some(Cow::Owned(one.1.as_ref().clone()));
        }
        let mut parts = name.strip_prefix(SYMBOL)?.split('-');
        let (shape, size) = (parts.next()?, parts.next()?);
        let color = rgb(&format!("#{}", parts.next()?));
        let size: u32 = size.parse().ok()?;
        symbol(shape, size.clamp(8, 256), color).map(Cow::Owned)
    }

    fn goals<'a>(&self, v: &'a HumanView) -> BTreeSet<usize> {
        let own = |o: &'a engine::victory::CityObjective| o.city;
        v.objectives.iter().map(own).collect()
    }

    /// The civ's own capital; that of others is not known.
    fn own_capital(v: &HumanView) -> Option<usize> {
        let mut own = v.observation.city_economy.iter();
        own.find(|c| c.buildings[0] & 2 != 0).map(|c| c.index)
    }

    /// Ground, marks and the outline of what the main map shows.
    pub(super) fn chart_marks(&self, draws: &mut Vec<Draw>, v: &HumanView, chart: &Chart) {
        draws.extend(chart.ground(&self.ground_picture(v)));
        let o = &v.observation;
        let s = chart.scale;
        let goals = match self.overview_shows(Mark::Goals) {
            true => self.goals(v),
            false => BTreeSet::new(),
        };
        let capital = Self::own_capital(v);
        let towns: Vec<_> = o
            .cities
            .iter()
            .filter(|c| self.overview_shows(Mark::Towns) || goals.contains(&c.index))
            .filter_map(|c| {
                let least = if s >= 1.5 { 3. } else { 2. };
                let mut at = chart.mark(chart.pixels(c.x, c.y)?, (least, least));
                if capital == Some(c.index) {
                    at = chart.around(at);
                }
                Some((c, at))
            })
            .collect();
        // All edges first: none may lie on its neighbour. What counts has a bright line above it.
        if s >= 1.5 {
            for (_, at) in &towns {
                draws.push(chart.dot(chart.around(*at), EDGE, false));
            }
        }
        let counts = towns
            .iter()
            .filter(|(c, _)| s >= 1.5 && goals.contains(&c.index));
        for (_, at) in counts {
            let [l, t, r, _] = chart.around(*at);
            // Where the ground is light the city keeps its dark edge, and the line stands above that.
            let t = match style::now().light {
                true => (t - 1.).max(chart.at.1),
                false => t,
            };
            draws.push(chart.dot([l, t, r, t + 1.], style::goal(), false));
        }
        for (c, at) in &towns {
            draws.push(chart.dot(*at, chrome::civ_color(c.owner), false));
        }
        self.unit_marks(draws, v, chart);
        self.view_outline(draws, chart);
    }

    /// Flies (1) or swims (2), by the Rules; walks.
    fn domain(&self, kind: u8) -> u8 {
        let rules = self.loaded.as_ref().map(|l| &l.resources.rules);
        let domain = rules.and_then(|r| r.unit_domain(usize::from(kind)));
        domain.unwrap_or(0)
    }

    fn unit_marks(&self, draws: &mut Vec<Draw>, v: &HumanView, chart: &Chart) {
        let o = &v.observation;
        // The little one of a watched game has no switches and no room: it shows the cities, as the original's does.
        let room = !self.watching() || self.large();
        let (land, fleets) = (
            room && self.overview_shows(Mark::Troops),
            room && self.overview_shows(Mark::Fleets),
        );
        if land || fleets {
            let towns: BTreeSet<_> = (o.cities.iter())
                .filter(|_| self.overview_shows(Mark::Towns))
                .map(|c| (c.x, c.y))
                .collect();
            // One for a square: of those at war with us before the others, a ship before those it carries.
            let mut marks: BTreeMap<(u16, u16), (bool, u8, u8)> = BTreeMap::new();
            for u in &o.units {
                let domain = self.domain(u.type_id);
                if towns.contains(&(u.x, u.y)) || !(if domain == 0 { land } else { fleets }) {
                    continue;
                }
                let war = !self.watching() && u.owner != o.civ && Self::at_war_with(v, u.owner);
                let one = (war, domain, u.owner);
                let old = marks.entry((u.x, u.y)).or_insert(one);
                *old = (*old).max(one);
            }
            for ((x, y), (war, domain, owner)) in marks {
                let Some(at) = chart.pixels(x, y) else {
                    continue;
                };
                unit_mark(draws, chart, at, domain, chrome::civ_color(owner), war);
            }
        }
        // The unit in hand, whatever is switched off: in the colour of light, coming and going.
        let active = self.active.filter(|_| !self.watching());
        let active = active.and_then(|a| o.units.iter().find(|u| u.index == a.slot));
        if let Some(at) = active.and_then(|u| chart.pixels(u.x, u.y)) {
            let least = if chart.scale >= 1.5 { 3. } else { 2. };
            let at = chart.mark(at, (least, least));
            draws.push(chart.dot(chart.around(at), EDGE, true));
            draws.push(chart.dot(at, style::fixed::WHITE, true));
        }
    }

    /// A thin line around what the main map shows.
    fn view_outline(&self, draws: &mut Vec<Draw>, chart: &Chart) {
        let sides = self.outline(chart);
        // On a light ground a coloured line has a white one around it, or it is lost over the dark land.
        if style::now().light {
            for side in &sides {
                draws.push(chart.dot(chart.around(*side), style::fixed::WHITE, false));
            }
        }
        for side in sides {
            draws.push(chart.dot(side, style::outline(), false));
        }
    }

    /// Its sides in device pixels, as far as they lie on the map.
    pub(super) fn outline(&self, chart: &Chart) -> Vec<[f64; 4]> {
        let (x, y, w, h) = self.map_rect();
        let (from, to) = (self.unit_at((x, y)), self.unit_at((x + w, y + h)));
        let wide = f64::from(chart.wide);
        let (right, bottom) = chart.device(f64::from(chart.units.0), f64::from(chart.units.1));
        let (left, top) = chart.at;
        let shifts: &[f64] = match chart.wraps {
            true => &[-2., -1., 0., 1., 2.],
            false => &[0.],
        };
        let whole = chart.wraps && to.0 - from.0 >= wide;
        let mut out = Vec::new();
        for turn in shifts {
            let by = turn * wide - f64::from(chart.from.0);
            let (l, t) = chart.device(from.0 + by, from.1 - f64::from(chart.from.1));
            let (r, b) = chart.device(to.0 + by, to.1 - f64::from(chart.from.1));
            let (l, r) = if whole { (left, right) } else { (l, r) };
            let inside = |a: [f64; 4]| {
                let a = [
                    a[0].max(left),
                    a[1].max(top),
                    a[2].min(right),
                    a[3].min(bottom),
                ];
                (a[0] < a[2] && a[1] < a[3]).then_some(a)
            };
            let sides = [
                [l, t, r, t + 1.],
                [l, b - 1., r, b],
                [l, t, l + 1., b],
                [r - 1., t, r, b],
            ];
            out.extend(sides.into_iter().filter_map(inside));
            if whole {
                break;
            }
        }
        out
    }

    // ---- drawing -----------------------------------------------------------------------------------------------------

    /// The small map: its panel, the map and the row of switches.
    pub(super) fn overview_draw(&self, draws: &mut Vec<Draw>, v: &HumanView) {
        let (x, y, w, h) = self.overview_rect();
        if y < 0. {
            return;
        }
        if let Some((x, w)) = self.in_the_column() {
            // No stone up here: the panel is all there is, from the menus' line down.
            let from = (x - 8., chrome::MENU_H + 1.);
            let high = y + h + GAP / 2. - from.1;
            draws.push(rect(from.0, from.1, w + 16., high, style::inset()));
        }
        draws.push(rect(x, y, w, h, style::map_panel()));
        ledger::outline(draws, (x, y, w, h), style::map_line());
        if let Some(chart) = self.small_chart(v) {
            self.chart_marks(draws, v, &chart);
        }
        let keys = self.overview_buttons(v);
        if self.has_row() {
            draws.push(rect(x + 1., y + h - ROW, w - 2., 1., style::map_line()));
        }
        self.symbols_draw(draws, &keys);
    }

    /// The box with the large map, before a wide stage's centring as all boxes.
    pub(super) fn large_draw(&self, draws: &mut Vec<Draw>) -> bool {
        if !self.large() {
            return false;
        }
        let Some(v) = self.view() else { return false };
        let Some(chart) = self.large_chart(&v) else {
            return false;
        };
        let start = draws.len();
        let (x, y, w, h) = self.large_rect();
        draws.push(rect(x, y, w, h, style::map_panel()));
        ledger::outline(draws, (x, y, w, h), style::gold_dim());
        self.chart_marks(draws, &v, &chart);
        self.names_draw(draws, &v, &chart);
        draws.push(rect(x + 1., y + h - ROW, w - 2., 1., style::map_line()));
        draws.push(text(
            x + 12.,
            y + h - ROW + 6.,
            "A click shows the place · the wheel enlarges · Esc closes",
            style::TYPE_SMALL,
            style::text_dim(),
        ));
        self.symbols_draw(draws, &self.large_buttons());
        shift(&mut draws[start..], -self.dx());
        true
    }

    /// The cities' names where they have room: the capital's first, then those that count, then the largest.
    pub(super) fn names_draw(&self, draws: &mut Vec<Draw>, v: &HumanView, chart: &Chart) {
        if !self.overview_shows(Mark::Towns) {
            return;
        }
        let (goals, capital) = (self.goals(v), Self::own_capital(v));
        let size = style::TYPE_FINE;
        let high = f64::from(size) + 2.;
        let on_stage = |[l, t, r, b]: [f64; 4]| {
            let s = chart.sharp;
            (l / s, t / s, (r - l) / s, (b - t) / s)
        };
        let meets = |a: Area, b: Area| {
            a.0 < b.0 + b.2 && b.0 < a.0 + a.2 && a.1 < b.1 + b.3 && b.1 < a.1 + a.3
        };
        let mut towns: Vec<_> = (v.observation.cities.iter())
            .filter_map(|c| Some((c, on_stage(chart.pixels(c.x, c.y)?))))
            .collect();
        towns.sort_by_key(|(c, _)| {
            let (own, goal) = (Some(c.index) == capital, goals.contains(&c.index));
            (!own, !goal, std::cmp::Reverse(c.size), c.index)
        });
        let mut taken: Vec<Area> = towns.iter().map(|t| t.1).collect();
        let map = chart.place();
        for (c, (x, y, w, h)) in &towns {
            // A star before the name of one that counts.
            let star = if goals.contains(&c.index) && self.overview_shows(Mark::Goals) {
                13.
            } else {
                0.
            };
            let wide = ledger::width(&c.name, size) + star;
            let top = y + h / 2. - high / 2.;
            let places = [
                (x + w + 3., top),
                (x - wide - 3., top),
                (x + w / 2. - wide / 2., y - high - 1.),
                (x + w / 2. - wide / 2., y + h + 1.),
            ];
            let free = places.into_iter().find(|&(px, py)| {
                let inside = px >= map.0
                    && py >= map.1
                    && px + wide <= map.0 + map.2
                    && py + high <= map.1 + map.3;
                inside && !taken.iter().any(|t| meets((px, py, wide, high), *t))
            });
            let Some((px, py)) = free else { continue };
            taken.push((px, py, wide, high));
            if star > 0. {
                let s = chart.sharp;
                let side = (12. * s).floor();
                let near = |v: f64| (v * s).round() / s;
                draws.push(Draw::Sprite {
                    x: near(px - 1.),
                    y: near(py),
                    w: side / s,
                    h: side / s,
                    sprite: format!("{SYMBOL}star-{side}-{}", &style::on_map().goal[1..]),
                });
            }
            draws.push(Draw::Words {
                x: px + star,
                y: py,
                w: wide - star + 2.,
                size,
                edge: true,
                parts: vec![Part::new(c.name.clone(), watch::letters_on_map(c.owner))],
            });
        }
    }

    // ---- the row of switches -----------------------------------------------------------------------------------------

    /// The row's keys in this place, those of the map's size at its right end.
    fn row_of(&self, v: &HumanView, (x, y, w): (f64, f64, f64), large: bool) -> Vec<Button> {
        let mut left: Vec<Key> = self.marks_here(v).map(Key::Show).collect();
        let mut right = vec![Key::Less, Key::More, Key::Large];
        if !large {
            right.push(Key::Fold);
            if self.enhancements.overview_folded {
                left.clear();
                right = vec![Key::Large, Key::Fold];
            }
        }
        let maps = if self.maps() > 1 { 32. } else { 0. };
        let count = (left.len() + right.len()) as f64;
        let cell = ((w - 4. - maps) / count).floor().min(26.);
        let button = |key: Key, x: f64| Button {
            x,
            y,
            w: cell,
            h: ROW - 2.,
            label: self.key_words(key),
            action: Action::Overview(key),
        };
        let mut out = Vec::new();
        for (i, key) in left.into_iter().enumerate() {
            out.push(button(key, x + 2. + cell * i as f64));
        }
        let begin = x + w - 2. - cell * right.len() as f64;
        if maps > 0. {
            out.push(Button {
                x: begin - maps,
                y,
                w: maps,
                h: ROW - 2.,
                label: format!("{}/{}", self.map_shown + 1, self.maps()),
                action: Action::NextMap,
            });
        }
        for (i, key) in right.into_iter().enumerate() {
            out.push(button(key, begin + cell * i as f64));
        }
        out
    }

    /// The small map's keys. Without its row only the way to the large map, and that to the next map of several.
    pub(super) fn overview_buttons(&self, v: &HumanView) -> Vec<Button> {
        let (x, y, w, h) = self.overview_rect();
        if y < 0. {
            return Vec::new();
        }
        if self.has_row() {
            return self.row_of(v, (x, y + h - ROW + 1., w), false);
        }
        let mut out = Vec::new();
        if self.maps() > 1 {
            out.push(Button {
                x: x + 4.,
                y: y + 4.,
                w: 32.,
                h: 20.,
                label: format!("{}/{}", self.map_shown + 1, self.maps()),
                action: Action::NextMap,
            });
        }
        if !self.watching() {
            out.push(Button {
                x: x + w - 24.,
                y: y + h - 24.,
                w: 20.,
                h: 20.,
                label: self.key_words(Key::Large),
                action: Action::Overview(Key::Large),
            });
        }
        out
    }

    /// The large map's keys, where they stand on the stage.
    fn large_buttons(&self) -> Vec<Button> {
        let Some(v) = self.view() else {
            return Vec::new();
        };
        let (x, y, w, h) = self.large_rect();
        let wide = (w - 16.).min(330.);
        self.row_of(&v, (x + w - wide - 4., y + h - ROW + 1., wide), true)
    }

    /// The same before a wide stage's centring.
    pub(super) fn large_screen_buttons(&self) -> Vec<Button> {
        let mut out = self.large_buttons();
        out.iter_mut().for_each(|b| b.x -= self.dx());
        out
    }

    fn key_words(&self, key: Key) -> String {
        match key {
            Key::Show(mark) => {
                let now = if self.overview_shows(mark) {
                    "shown"
                } else {
                    "hidden"
                };
                format!("{}: {now}", mark.words())
            }
            Key::Less => "The world smaller [wheel]".into(),
            Key::More => "The world larger [wheel]".into(),
            Key::Large if self.large() => "Close the large map [Shift+W]".into(),
            Key::Large => "The world map, large [Shift+W]".into(),
            Key::Fold if self.enhancements.overview_folded => "Unfold the small map".into(),
            Key::Fold => "Fold the small map".into(),
        }
    }

    fn symbols_draw(&self, draws: &mut Vec<Draw>, keys: &[Button]) {
        for b in keys {
            let key = match b.action {
                Action::Overview(key) => key,
                _ => {
                    // The switch between the maps.
                    draws.push(rect(
                        b.x + 2.,
                        b.y + 3.,
                        b.w - 4.,
                        b.h - 6.,
                        style::map_line(),
                    ));
                    let x = b.x + (b.w - ledger::width(&b.label, style::TYPE_SMALL)) / 2.;
                    let y = b.y + b.h / 2. - 7.;
                    let size = style::TYPE_SMALL;
                    draws.push(text(x, y, &b.label, size, style::text_bright()));
                    continue;
                }
            };
            let (shape, on) = match key {
                Key::Show(mark) => (shape_of(mark), self.overview_shows(mark)),
                Key::Less => ("less", false),
                Key::More => ("more", false),
                Key::Large => ("large", self.large()),
                Key::Fold if self.enhancements.overview_folded => ("unfold", false),
                Key::Fold => ("fold", false),
            };
            let color = match (key, on) {
                (_, true) => &style::gold()[1..],
                (Key::Show(_), false) => &style::symbol_off()[1..],
                _ => &style::symbol()[1..],
            };
            let s = self.stage_pixels;
            let side = (b.w.min(b.h).min(20.) * s).floor();
            // On whole device pixels.
            let near = |v: f64| (v * s).round() / s;
            draws.push(Draw::Sprite {
                x: near(b.x + (b.w - side / s) / 2.),
                y: near(b.y + (b.h - side / s) / 2.),
                w: side / s,
                h: side / s,
                sprite: format!("{SYMBOL}{shape}-{side}-{color}"),
            });
        }
    }

    /// What the keys do, and on the large map whose each mark is, where the pointer rests.
    pub(super) fn overview_tips(&self, v: &HumanView) -> Vec<Tip> {
        if self.menu.is_some() || self.city_open || self.alone() || self.filming() {
            return Vec::new();
        }
        let keys = match (&self.modal, self.map_surface()) {
            (Some(Modal::Chart), _) => self.large_buttons(),
            (_, true) => self.overview_buttons(v),
            _ => return Vec::new(),
        };
        let tip = |(x, y, w, h): Area, line: &str| Tip {
            x,
            y,
            hw: w / 2.,
            hh: h / 2.,
            diamond: false,
            brief: false,
            draws: self.told_at(line, (x, y, w, h)),
            route: None,
        };
        let mut tips: Vec<Tip> = (keys.iter())
            .map(|b| {
                let words = match b.action {
                    Action::NextMap => "The next map [.]",
                    _ => &b.label,
                };
                tip((b.x, b.y, b.w, b.h), words)
            })
            .collect();
        if let Some(chart) = self.large_chart(v) {
            tips.extend(
                (self.marks_told(v, &chart).into_iter()).map(|(place, words)| tip(place, &words)),
            );
        }
        tips
    }

    /// Every mark on the large map with its words, the cities first.
    fn marks_told(&self, v: &HumanView, chart: &Chart) -> Vec<(Area, String)> {
        let o = &v.observation;
        let goals = self.overview_shows(Mark::Goals);
        let place = |x: u16, y: u16| {
            let at = chart.mark(chart.pixels(x, y)?, (7., 7.));
            let [l, t, r, b] = at.map(|v| v / chart.sharp);
            Some((l, t, r - l, b - t))
        };
        let mut out = Vec::new();
        let mut done = BTreeSet::new();
        for c in &o.cities {
            let counts = self.objective_words(v, c.index).filter(|_| goals);
            if !self.overview_shows(Mark::Towns) && counts.is_none() {
                continue;
            }
            let Some(at) = place(c.x, c.y) else { continue };
            done.insert((c.x, c.y));
            let mut words = format!("{} · size {} · {}", c.name, c.size, self.people(v, c.owner));
            words.extend(counts.map(|more| format!(" · {more}")));
            out.push((at, words));
        }
        for u in &o.units {
            let shown = match self.domain(u.type_id) {
                0 => self.overview_shows(Mark::Troops),
                _ => self.overview_shows(Mark::Fleets),
            };
            if !shown || !done.insert((u.x, u.y)) {
                continue;
            }
            let Some(at) = place(u.x, u.y) else { continue };
            let count = o.units.iter().filter(|w| (w.x, w.y) == (u.x, u.y)).count();
            let more = match count {
                1 => String::new(),
                n => format!(" and {} more", n - 1),
            };
            let name = self.item_name(u.type_id as i8);
            let whose = self.people(v, u.owner);
            out.push((at, format!("{}{more} · {whose}", name.trim())));
        }
        out
    }

    /// A line in its box, above or below a place, on the stage.
    pub(super) fn told_at(&self, line: &str, (x, y, w, h): Area) -> Vec<Draw> {
        let size = style::TYPE_SMALL;
        let wide = ledger::width(line, size).ceil() + 14.;
        let left = (x + w / 2. - wide / 2.).min(self.stage_w - wide - 4.);
        let left = left.max(4.);
        let top = if y + h + 28. < 768. {
            y + h + 4.
        } else {
            y - 26.
        };
        vec![
            rect(left - 1., top - 1., wide + 2., 24., style::gold()),
            rect(left, top, wide, 22., style::tip()),
            text(left + 7., top + 4., line, size, style::text_bright()),
        ]
    }

    // ---- what is done with it ----------------------------------------------------------------------------------------

    pub(super) fn overview_key(&mut self, key: Key) -> Result<(), String> {
        let large = self.large();
        match key {
            Key::Show(mark) => {
                self.enhancements.overview_marks ^= mark.bit();
                self.status = self.key_words(key);
                self.keep_the_overview();
            }
            Key::Less | Key::More => {
                self.scale_by(if key == Key::More { 1 } else { -1 }, large, None);
                if !large {
                    self.keep_the_overview();
                }
            }
            Key::Large if large => self.action(Action::Cancel)?,
            Key::Large => {
                let (factor, middle) = self.view().map_or((1., None), |v| self.known_part(&v));
                self.overview.large = factor;
                self.overview.begun = factor;
                self.overview.looked = middle;
                self.open(Modal::Chart);
                // Enter closes it.
                let keys = self.buttons();
                let large = |b: &Button| matches!(b.action, Action::Overview(Key::Large));
                self.focus_button = keys.iter().position(large).unwrap_or(0);
            }
            Key::Fold => {
                self.enhancements.overview_folded = !self.enhancements.overview_folded;
                self.keep_the_overview();
            }
        }
        Ok(())
    }

    /// So many steps larger; on the large map what is at that place stays there.
    fn scale_by(&mut self, by: i32, large: bool, at: Option<(f64, f64)>) {
        if !large {
            let step = self.scale_step() as i32 + by.signum();
            self.enhancements.overview_scale = step.clamp(0, SCALES.len() as i32 - 1) as u8;
            return;
        }
        let now = self.overview.large.max(1.);
        let other = match by > 0 {
            true => SCALES.into_iter().find(|s| *s > now + 0.01),
            // From what it began with all of it is one step away.
            false if now <= self.overview.begun + 0.01 => Some(1.),
            false => SCALES.into_iter().rev().find(|s| *s < now - 0.01),
        };
        let Some(v) = self.view() else { return };
        let held = |c: &Client| {
            let (chart, at) = (c.large_chart(&v)?, at?);
            let middle = (
                f64::from(chart.from.0) + f64::from(chart.units.0) / 2.,
                f64::from(chart.from.1) + f64::from(chart.units.1) / 2.,
            );
            let under = chart.under(at.0, at.1);
            Some((under.0 - middle.0, under.1 - middle.1, middle))
        };
        let before = held(self);
        self.overview.large = other.unwrap_or(now);
        if let (Some(a), Some(b)) = (before, held(self)) {
            self.overview.looked = Some((a.2 .0 + a.0 - b.0, a.2 .1 + a.1 - b.1));
        }
    }

    /// The wheel over the small map or on the large one.
    pub(super) fn overview_wheel(&mut self, x: f64, y: f64, delta: i32) -> bool {
        let Some(v) = self.view().filter(|_| delta != 0) else {
            return false;
        };
        if self.large() {
            self.scale_by(-delta, true, Some((x, y)));
            return true;
        }
        let on = |(ax, ay, w, h): Area| (ax..ax + w).contains(&x) && (ay..ay + h).contains(&y);
        if self.watching() || !self.overview_hold(&v).is_some_and(on) {
            return false;
        }
        self.scale_by(-delta, false, None);
        self.keep_the_overview();
        true
    }

    /// Keys while the large map is open.
    pub(super) fn large_key(&mut self, key: &str) -> Option<Result<(), String>> {
        let chart = self.view().and_then(|v| self.large_chart(&v))?;
        let by = match key {
            "Shift+w" | "Escape" => return Some(self.action(Action::Cancel)),
            "+" | "=" | "z" => return Some(self.overview_key(Key::More)),
            "-" | "x" => return Some(self.overview_key(Key::Less)),
            "ArrowLeft" => (-0.25, 0.),
            "ArrowRight" => (0.25, 0.),
            "ArrowUp" => (0., -0.25),
            "ArrowDown" => (0., 0.25),
            _ => return None,
        };
        let units = (f64::from(chart.units.0), f64::from(chart.units.1));
        self.overview.looked = Some((
            f64::from(chart.from.0) + units.0 * (0.5 + by.0),
            f64::from(chart.from.1) + units.1 * (0.5 + by.1),
        ));
        Some(Ok(()))
    }

    /// A click on the large map shows the place and closes it, one beside it only closes it. Nobody gets an order.
    pub(super) fn large_click(&mut self, x: f64, y: f64) -> bool {
        let Some(v) = self.view() else { return false };
        let Some(chart) = self.large_chart(&v) else {
            return false;
        };
        let inside = |(ax, ay, w, h): Area| (ax..ax + w).contains(&x) && (ay..ay + h).contains(&y);
        if inside(chart.place()) {
            self.show_square(&v, &chart, x, y);
        } else if inside(self.large_rect()) {
            return true;
        }
        self.modal = None;
        true
    }

    fn show_square(&mut self, v: &HumanView, chart: &Chart, x: f64, y: f64) {
        let at = chart.square(&v.observation, x, y);
        self.center_on(at.0, at.1);
        self.keep_near();
        self.status = "Map centred from the overview.".into();
    }

    /// A click on the small map centres the main one there; it never selects or orders anything. `false` when the place is
    /// not on it.
    pub(super) fn minimap_click(&mut self, x: f64, y: f64) -> bool {
        let Some(v) = self.view().filter(|_| self.map_surface()) else {
            return false;
        };
        let (px, py, w, h) = self.overview_rect();
        if !(px..px + w).contains(&x) || !(py..py + h).contains(&y) {
            return false;
        }
        let Some(chart) = self.small_chart(&v) else {
            return true;
        };
        let (ax, ay, w, h) = chart.place();
        if (ax..ax + w).contains(&x) && (ay..ay + h).contains(&y) {
            self.show_square(&v, &chart, x, y);
        }
        true
    }

    /// Centres the map on what the small one shows at a place, or at the nearest it has. The small map itself stays as it is
    /// until the hand lets go: else the place would run away under the pointer.
    pub(super) fn overview_to(&mut self, x: f64, y: f64) {
        let Some(v) = self.view() else { return };
        if self.overview.held.is_none() {
            self.overview.held = Some(self.seen_middle());
        }
        let Some(chart) = self.small_chart(&v) else {
            return;
        };
        let (u, row) = chart.under(x, y);
        let (ax, ay) = self.anchor();
        self.pan = (
            ax - (u - 1.) * 32. * self.zoom,
            ay - (row - 0.5) * 16. * self.zoom,
        );
    }
}

/// What the client keeps of the small and the large map for as long as it runs.
#[derive(Default)]
pub(super) struct Overview {
    kept: std::cell::RefCell<Kept>,
    /// What was in the middle when a drag on the small map began.
    pub held: Option<(f64, f64)>,
    /// How many times as large as whole the large map is drawn, how it began, and what it has in its middle.
    large: f64,
    begun: f64,
    looked: Option<(f64, f64)>,
}

/// A land unit is a small dot, a ship a triangle, an aircraft a cross, none larger than a city; at war with us it has a
/// bright ring.
fn unit_mark(
    draws: &mut Vec<Draw>,
    chart: &Chart,
    square: [f64; 4],
    domain: u8,
    color: &str,
    war: bool,
) {
    let side = square[3] - square[1];
    let side = if chart.scale >= 1.5 {
        side.max(3.)
    } else {
        side.max(1.)
    };
    let wide = match domain {
        0 => side,
        // So that every row is one wider at both ends.
        _ => (2. * (side / 2.).ceil() + 1.).min((square[2] - square[0]).max(side)),
    };
    let middle = (square[0] + square[2]) / 2.;
    let left = (middle - wide / 2.).round();
    let at = chart.mark([left, square[1], left + wide, square[1] + side], (1., 1.));
    if war {
        draws.push(chart.dot(chart.around(at), WAR, false));
        draws.push(chart.dot(at, EDGE, false));
    } else if chart.scale >= 1.5 {
        draws.push(chart.dot(chart.around(at), EDGE, false));
    }
    let [l, t, r, b] = at;
    if domain == 0 || b - t < 3. {
        draws.push(chart.dot(at, color, false));
        return;
    }
    if domain == 1 {
        let (x, y) = (((l + r) / 2.).floor(), ((t + b) / 2.).floor());
        draws.push(chart.dot([l, y, r, y + 1.], color, false));
        draws.push(chart.dot([x, t, x + 1., b], color, false));
        return;
    }
    let rows = b - t;
    for row in 0..rows as usize {
        let part = (row as f64 + 1.) / rows;
        let off = ((r - l) * (1. - part) / 2.).floor();
        let y = t + row as f64;
        draws.push(chart.dot([l + off, y, r - off, y + 1.], color, false));
    }
}

fn shape_of(mark: Mark) -> &'static str {
    match mark {
        Mark::Towns => "towns",
        Mark::Troops => "troops",
        Mark::Fleets => "fleets",
        Mark::Goals => "goals",
        Mark::Borders => "borders",
        Mark::Roads => "roads",
        Mark::Finds => "finds",
    }
}

/// Lines through these points, in a square of 20.
type Strokes = &'static [&'static [(f64, f64)]];

fn strokes(shape: &str) -> Option<Strokes> {
    Some(match shape {
        // Two houses.
        "towns" => &[
            &[
                (3., 16.),
                (3., 9.),
                (7., 5.),
                (11., 9.),
                (11., 16.),
                (3., 16.),
            ],
            &[(11., 16.), (17., 16.), (17., 10.), (14., 7.5), (11., 9.5)],
        ],
        // A shield.
        "troops" => &[&[
            (4., 4.),
            (16., 4.),
            (16., 10.),
            (13.5, 14.),
            (10., 16.8),
            (6.5, 14.),
            (4., 10.),
            (4., 4.),
        ]],
        // A ship under sail.
        "fleets" => &[
            &[(3., 13.), (17., 13.), (14.5, 16.8), (5.5, 16.8), (3., 13.)],
            &[(10., 13.), (10., 3.), (15.5, 10.), (10., 10.)],
        ],
        "goals" | "star" => &[&[
            (10., 2.8),
            (12.1, 7.6),
            (17.2, 8.1),
            (13.4, 11.6),
            (14.5, 16.7),
            (10., 14.),
            (5.5, 16.7),
            (6.6, 11.6),
            (2.8, 8.1),
            (7.9, 7.6),
            (10., 2.8),
        ]],
        // Two lands and the line between them.
        "borders" => &[
            &[(3., 4.), (17., 4.), (17., 16.), (3., 16.), (3., 4.)],
            &[(12., 4.), (9., 8.), (12., 12.), (9.5, 16.)],
        ],
        // A way into the distance.
        "roads" => &[
            &[(3.5, 17.), (8., 3.)],
            &[(16.5, 17.), (12., 3.)],
            &[(10., 15.5), (10., 12.5)],
            &[(10., 9.), (10., 6.5)],
        ],
        // A cut stone.
        "finds" => &[
            &[
                (6.5, 4.5),
                (13.5, 4.5),
                (17., 9.),
                (10., 16.8),
                (3., 9.),
                (6.5, 4.5),
            ],
            &[(3., 9.), (17., 9.)],
        ],
        "less" => &[&[(4.5, 10.), (15.5, 10.)]],
        "more" => &[&[(4.5, 10.), (15.5, 10.)], &[(10., 4.5), (10., 15.5)]],
        "large" => &[
            &[(11.5, 4.), (16., 4.), (16., 8.5)],
            &[(8.5, 16.), (4., 16.), (4., 11.5)],
            &[(16., 4.), (11.3, 8.7)],
            &[(4., 16.), (8.7, 11.3)],
        ],
        "fold" => &[&[(5., 12.5), (10., 7.5), (15., 12.5)]],
        "unfold" => &[&[(5., 7.5), (10., 12.5), (15., 7.5)]],
        _ => return None,
    })
}

/// How wide the symbols' lines are, in their square of 20.
const STROKE: f64 = 1.6;

/// A symbol of ours: its lines with soft edges, so many device pixels large.
fn symbol(shape: &str, size: u32, color: Rgb) -> Option<Sprite> {
    let strokes = strokes(shape)?;
    let k = f64::from(size) / 20.;
    let far = |p: (f64, f64), a: (f64, f64), b: (f64, f64)| {
        let d = (b.0 - a.0, b.1 - a.1);
        let along = (p.0 - a.0) * d.0 + (p.1 - a.1) * d.1;
        let t = (along / (d.0 * d.0 + d.1 * d.1).max(1e-9)).clamp(0., 1.);
        (p.0 - a.0 - d.0 * t).hypot(p.1 - a.1 - d.1 * t)
    };
    let half = (STROKE * k).max(1.2) / 2.;
    let mut rgba = Vec::with_capacity((size * size * 4) as usize);
    for y in 0..size {
        for x in 0..size {
            let p = ((f64::from(x) + 0.5) / k, (f64::from(y) + 0.5) / k);
            let lines = strokes.iter().flat_map(|s| s.windows(2));
            let near = lines
                .map(|l| far(p, l[0], l[1]) * k)
                .fold(f64::MAX, f64::min);
            let cover = (half + 0.5 - near).clamp(0., 1.);
            rgba.extend([color[0], color[1], color[2], (cover * 255.).round() as u8]);
        }
    }
    Some(Sprite {
        w: size,
        h: size,
        rgba,
    })
}
