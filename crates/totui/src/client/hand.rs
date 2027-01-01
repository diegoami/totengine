//! The map moved with the pointer: dragged, turned over on the overview, zoomed where the pointer is.
//!
//! An adapter asks [`Hand::at`] what a press lies on. These inputs change what is seen and nothing else: they are taken at
//! any revision, and an adapter may show the picture moved before the answer comes ([`Hand::moved`]).

use super::bars::Bar;
use super::*;

/// So far a pressed pointer may tremble, in pixels of the stage, and it is still a click. `HAND_SLOP` in `play.js`.
pub const SLOP: f64 = 5.;
/// Stage pixels of map for one notch of the wheel with Shift, about what browsers make of one.
pub const WHEEL_PAN: f64 = 96.;
/// So much more than the window the picture has while the map is dragged, on every side: an adapter that moves the
/// picture by itself shows it before the next one is there.
pub(in crate::client) const REACH: f64 = 192.;

type Area = (f64, f64, f64, f64);

/// What a pressed button takes hold of.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Grip {
    Map,
    /// The selected unit, whose drag with the left button is the original's Go To.
    Unit,
    Overview,
    /// The scroll bar below the map, and that at its right.
    Across,
    Down,
    /// The border of the top bar, and that of the side bar.
    Band,
    Side,
    /// A slider or a scroll bar of ours, by its place among [`Hand::slides`].
    Slide(usize),
    /// The left edge of the plan of the day.
    List,
    /// The line below the small map in the side bar.
    Divide,
}

/// Where the map can be taken hold of. Only while it is on the screen.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Hand {
    /// Left, top, width and height of the map's window.
    pub map: Area,
    /// What lies over it.
    pub over: Vec<Area>,
    /// The selected unit: its picture, and half the width and height of its tile around a centre.
    pub unit: Vec<Area>,
    pub tile: Vec<Area>,
    /// The small map of the world, without its frame and its switches.
    pub overview: Option<Area>,
    /// How far the map can still move to the left (negative) and right; on a round world without an end.
    pub across: Option<(f64, f64)>,
    /// Up (negative) and down.
    pub down: (f64, f64),
    /// Left edge and width of a round world that fits whole: it turns in its place.
    pub whole: Option<(f64, f64)>,
    /// How far the hand has moved the map since the client began.
    pub moved: (f64, f64),
    /// The wheel zooms the map; else it belongs to an open list.
    pub wheel: bool,
    /// The scroll bars below and at the right.
    pub bars: [Option<Bar>; 2],
    /// The borders to drag, below the top bar and beside the side bar.
    pub borders: [Option<Area>; 2],
    /// The left edge of the plan of the day, where that stands beside the map.
    pub list_edge: Option<Area>,
    /// The line to drag below the small map.
    pub divide: Option<Area>,
    /// The sliders and scroll bars of ours, each dragged along its track.
    pub slides: Vec<super::teller::Slide>,
    /// Changes with everything that is done, but not with these inputs.
    pub scene: u64,
}

fn within(&(x, y, w, h): &Area, px: f64, py: f64) -> bool {
    (x..x + w).contains(&px) && (y..y + h).contains(&py)
}

impl Hand {
    pub fn at(&self, x: f64, y: f64) -> Option<Grip> {
        if let Some(n) = self.slides.iter().position(|s| within(&s.place, x, y)) {
            return Some(Grip::Slide(n));
        }
        if self.over.iter().any(|a| within(a, x, y)) {
            return None;
        }
        if self.overview.is_some_and(|a| within(&a, x, y)) {
            return Some(Grip::Overview);
        }
        if self.divide.is_some_and(|a| within(&a, x, y)) {
            return Some(Grip::Divide);
        }
        for (bar, grip) in self.bars.iter().zip([Grip::Across, Grip::Down]) {
            if bar.is_some_and(|b| within(&b.place, x, y)) {
                return Some(grip);
            }
        }
        for (border, grip) in self.borders.iter().zip([Grip::Band, Grip::Side]) {
            if border.is_some_and(|b| within(&b, x, y)) {
                return Some(grip);
            }
        }
        if self.list_edge.is_some_and(|b| within(&b, x, y)) {
            return Some(Grip::List);
        }
        if !within(&self.map, x, y) {
            return None;
        }
        let tile = |&(cx, cy, w, h): &Area| (x - cx).abs() / w + (y - cy).abs() / h <= 1.;
        let unit = self.unit.iter().any(|a| within(a, x, y)) || self.tile.iter().any(tile);
        Some(if unit { Grip::Unit } else { Grip::Map })
    }
}

/// What a left press is on its release, where it moved no map: a drag is never a click on the map.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Release {
    /// A click, or the original's Go To where the button was held still long enough.
    Still,
    /// Dragged from the selected unit: its Go To, however quick.
    GoTo,
    Nothing,
}

/// `unit`: the press was on the selected unit.
pub fn release(hand: Option<&Hand>, unit: bool, from: (f64, f64), to: (f64, f64)) -> Release {
    let on_map = matches!(
        hand.and_then(|h| h.at(to.0, to.1)),
        Some(Grip::Map | Grip::Unit)
    );
    if (to.0 - from.0).hypot(to.1 - from.1) <= SLOP {
        Release::Still
    } else if unit && on_map {
        Release::GoTo
    } else if unit || on_map {
        Release::Nothing
    } else {
        Release::Still
    }
}

/// A pressed button on its way, for an adapter with the client at hand; `play.js` has the same.
#[derive(Debug, Clone)]
pub struct Drag {
    from: (f64, f64),
    /// [`Hand::moved`] at the press.
    moved: (f64, f64),
    grip: Grip,
    /// Where the thumb is held, or how far from the border the pointer is.
    off: f64,
    /// It is more than a tremble.
    pub going: bool,
}

impl Drag {
    /// A press that may become one. With the left button none begins on the selected unit.
    pub fn begin(hand: &Hand, left: bool, x: f64, y: f64) -> Option<Self> {
        let mut grip = hand.at(x, y).filter(|&g| !left || g != Grip::Unit)?;
        if grip == Grip::Unit {
            grip = Grip::Map;
        }
        // The other buttons have the map and the overview alone.
        if !left && !matches!(grip, Grip::Map | Grip::Overview) {
            return None;
        }
        let off = match grip {
            Grip::Across => hand.bars[0].map_or(0., |b| b.grab(x, b.place.2)),
            Grip::Down => hand.bars[1].map_or(0., |b| b.grab(y, b.place.3)),
            Grip::Band => hand.borders[0].map_or(0., |b| y - b.1 - 8.),
            Grip::Side => hand.borders[1].map_or(0., |b| x - b.0 - 8.),
            Grip::List => hand.list_edge.map_or(0., |b| x - b.0 - 6.),
            Grip::Divide => hand.divide.map_or(0., |b| y - b.1),
            _ => 0.,
        };
        Some(Self {
            from: (x, y),
            moved: hand.moved,
            grip,
            off,
            // A scroll bar goes to where it is pressed at once.
            going: matches!(grip, Grip::Across | Grip::Down | Grip::Slide(_)),
        })
    }

    pub fn grip(&self) -> Grip {
        self.grip
    }

    /// The pointer is there now: whether it is more than a tremble, once and for all.
    pub fn going_to(&mut self, x: f64, y: f64) -> bool {
        self.going |= (x - self.from.0).hypot(y - self.from.1) > SLOP;
        self.going
    }

    /// The pointer is there now, for the last time if not `held`. Nothing while it only trembles.
    pub fn to(&mut self, hand: &Hand, x: f64, y: f64, held: bool) -> Option<Input> {
        let (dx, dy) = (x - self.from.0, y - self.from.1);
        if !self.going_to(x, y) {
            return None;
        }
        let done = !held;
        match self.grip {
            Grip::Overview => return Some(Input::Overview { x, y }),
            Grip::Across | Grip::Down => {
                let down = self.grip == Grip::Down;
                let to = if down { y } else { x } - self.off;
                return Some(Input::Scroll { down, to });
            }
            Grip::Band | Grip::Side => {
                let side = self.grip == Grip::Side;
                let to = Some(if side { x } else { y } - self.off);
                return Some(Input::Border { side, to, done });
            }
            Grip::Slide(n) => {
                let slide = hand.slides.get(n)?;
                let part = slide.part(x, y);
                let track = slide.track;
                return Some(Input::Slide { track, part });
            }
            Grip::List => {
                let to = Some(x - self.off);
                return Some(Input::ListEdge { to, done });
            }
            Grip::Divide => {
                let to = Some(y - self.off);
                return Some(Input::Divide { to, done });
            }
            Grip::Map | Grip::Unit => {}
        }
        Some(Input::Pan {
            dx: self.moved.0 + dx - hand.moved.0,
            dy: self.moved.1 + dy - hand.moved.1,
            held,
        })
    }
}

/// What the client keeps of it.
#[derive(Default)]
pub(super) struct Holding {
    /// A button is down and moves the map: the camera of a watched game waits for it.
    pub held: bool,
    moved: (f64, f64),
    looks: u64,
    /// How far a picture drawn while it is held reaches beyond its window; [`REACH`] for the browser.
    reach: f64,
    /// The last of these inputs, which an adapter may send twice.
    last: Option<(u64, Input)>,
}

impl Client {
    /// Takes an input that only looks elsewhere; false for any other.
    pub(super) fn look_elsewhere(&mut self, id: u64, input: &Input) -> Result<bool, String> {
        let numbers = match *input {
            Input::Pan { dx, dy, .. } => [dx, dy],
            Input::Zoom { x, y, .. } | Input::Overview { x, y } => [x, y],
            Input::Scroll { to, .. } => [to, 0.],
            Input::Border { to, .. } | Input::ListEdge { to, .. } | Input::Divide { to, .. } => {
                [to.unwrap_or(0.), 0.]
            }
            Input::Slide { part, .. } => [part, 0.],
            _ => {
                // Any other hand on the game: an adapter that went away left the map held.
                if matches!(input, Input::Click { .. } | Input::Key { .. }) {
                    self.holding.held = false;
                }
                if !matches!(input, Input::Tick) {
                    self.overview.held = None;
                }
                return Ok(false);
            }
        };
        if self
            .holding
            .last
            .as_ref()
            .is_some_and(|l| l.0 == id && l.1 == *input)
        {
            return Ok(true);
        }
        if numbers.iter().any(|n| !n.is_finite() || n.abs() > 1e6) {
            return Err("Invalid pointer position".into());
        }
        // A second click after this is no double click on what was there before.
        self.pending_city_click = None;
        self.holding.last = Some((id, input.clone()));
        self.holding.looks += 1;
        if !matches!(input, Input::Overview { .. }) {
            self.overview.held = None;
        }
        let hand = self.hand();
        match (input, hand) {
            (Input::Pan { dx, dy, held }, Some(hand)) => {
                self.holding.held = *held;
                self.pan_by((*dx, *dy), &hand);
            }
            (Input::Zoom { x, y, by }, Some(hand)) => {
                self.end_the_play();
                if hand.wheel && matches!(hand.at(*x, *y), Some(Grip::Map | Grip::Unit)) {
                    self.zoom_at((*x, *y), (*by).clamp(-16, 16));
                }
            }
            (Input::Overview { x, y }, Some(hand)) if hand.overview.is_some() => {
                self.end_the_play();
                self.holding.held = false;
                self.overview_to(*x, *y);
                self.pan = self.inside(self.pan);
                self.hand_moved_the_camera();
            }
            (Input::Scroll { to, .. }, Some(_)) if self.in_gallery() => self.cards_to(*to),
            (Input::Scroll { down, to }, Some(_)) => {
                self.end_the_play();
                self.holding.held = false;
                self.scroll_to(usize::from(*down), *to);
                self.hand_moved_the_camera();
            }
            (Input::Border { side, to, done }, Some(hand)) => {
                self.end_the_play();
                if hand.borders[usize::from(*side)].is_some() {
                    self.move_border(*side, *to, *done);
                    self.hand_moved_the_camera();
                }
            }
            (Input::Slide { track, part }, Some(_)) => self.slide_to(*track, *part),
            (Input::ListEdge { to, done }, Some(hand)) => {
                self.end_the_play();
                if hand.list_edge.is_some() {
                    self.move_list_edge(*to, *done);
                }
            }
            (Input::Divide { to, done }, Some(hand)) if hand.divide.is_some() => {
                self.end_the_play();
                self.move_divide(*to, *done);
            }
            _ => self.holding.held = false,
        }
        self.revision += 1;
        Ok(true)
    }

    pub(super) fn hand_moved(&self) -> (f64, f64) {
        self.holding.moved
    }

    pub(super) fn held(&self) -> bool {
        self.holding.held
    }

    /// The map is held: a picture drawn now reaches further than its window.
    pub(super) fn reach(&self) -> f64 {
        if self.holding.held {
            self.holding.reach
        } else {
            0.
        }
    }

    /// The adapter moves the picture by itself until the next is there.
    pub(super) fn draw_beyond(&mut self) {
        self.holding.reach = REACH;
    }

    fn pan_by(&mut self, (dx, dy): (f64, f64), hand: &Hand) {
        let before = self.pan;
        let dx = hand.across.map_or(dx, |(low, high)| dx.clamp(low, high));
        self.pan.0 += dx;
        self.pan.1 += dy.clamp(hand.down.0, hand.down.1);
        self.snap_pan();
        self.holding.moved.0 += self.pan.0 - before.0;
        self.holding.moved.1 += self.pan.1 - before.1;
        self.hand_moved_the_camera();
    }

    /// Nearer (positive) or further by so many steps; what is under the pointer stays there.
    fn zoom_at(&mut self, at: (f64, f64), by: i32) {
        if self.watching() {
            self.zoom_level(by, at);
        } else {
            self.zoom_to(self.level() + ZOOM_STEP * f64::from(by), at);
        }
        self.hand_moved_the_camera();
    }

    /// How large the map is drawn, 1 at the original's standard zoom, whatever the size of the window.
    pub(super) fn level(&self) -> f64 {
        self.zoom * self.land
    }

    /// Draws the map at that level; what is at this place stays there.
    pub(super) fn zoom_to(&mut self, level: f64, at: (f64, f64)) {
        self.scale_to(level.clamp(ZOOM_MAX_OUT, ZOOM_MAX_IN) / self.land, at);
    }

    fn scale_to(&mut self, zoom: f64, at: (f64, f64)) {
        let k = zoom / self.zoom;
        self.pan = (
            at.0 - (at.0 - self.pan.0) * k,
            at.1 - (at.1 - self.pan.1) * k,
        );
        self.zoom = zoom;
        self.keep_near();
    }

    /// The window has another size: the land in it keeps its own, and there is more of it or less.
    pub(super) fn set_land(&mut self, tall: f64) {
        let land = if tall.is_finite() {
            (tall / 768.).clamp(1., 16.)
        } else {
            1.
        };
        let k = self.land / land;
        self.land = land;
        // A watched game counts in device pixels, by its own report.
        if !self.watching() && (k - 1.).abs() > 1e-9 {
            self.scale_to(self.zoom * k, self.anchor());
        }
    }

    /// The camera is where the hand has put it.
    fn hand_moved_the_camera(&mut self) {
        self.has_looked();
        self.keep_near();
        self.stay_here();
    }

    /// On a round world the same picture, with the pan of the world's copy around the middle: only its neighbours to
    /// both sides are drawn ([`Self::copies`]).
    pub(super) fn keep_near(&mut self) {
        let Some(v) = self.view().filter(|v| v.observation.wraps) else {
            return;
        };
        let width = f64::from(v.observation.w2) * 32. * self.zoom;
        let (mx, _, mw, _) = self.map_rect();
        let middle = mx + mw / 2.;
        // Untouched where it is near already, or a rounding error creeps in.
        if !(middle - width..=middle).contains(&self.pan.0) {
            self.pan.0 = middle - (middle - self.pan.0).rem_euclid(width);
        }
    }

    /// The lowest and highest pan at which nothing beyond the world's end is seen, or at which the whole world is where it
    /// is smaller than the window. Across there is none on a round world.
    fn ends(&self, o: &engine::player::Observation) -> (Option<(f64, f64)>, (f64, f64)) {
        let (mx, my, mw, mh) = self.map_rect();
        let (w, h) = (32. * self.zoom, 16. * self.zoom);
        let (cols, rows) = (f64::from(o.w2), f64::from(o.h));
        let ends = |a: f64, b: f64| (a.min(b), a.max(b));
        let (across, down) = if self.watching() {
            // As its camera stops ([`Self::keep_on_map`]).
            let (right, bottom) = ((cols - 1.) * w, (rows - 1.) * h);
            let high = my + self.head_height();
            (ends(mx + mw - right, mx), ends(my + mh - bottom, high))
        } else {
            (
                ends(mx + mw - cols * w, mx + w),
                ends(my + mh - rows * h, my + h),
            )
        };
        ((!o.wraps).then_some(across), down)
    }

    fn inside(&self, (x, y): (f64, f64)) -> (f64, f64) {
        let Some(v) = self.view() else { return (x, y) };
        let (across, down) = self.ends(&v.observation);
        let x = across.map_or(x, |(low, high)| x.clamp(low, high));
        (x, y.clamp(down.0, down.1))
    }

    pub(super) fn hand(&self) -> Option<Hand> {
        if self.closed || self.city_open || self.menu.is_some() {
            return None;
        }
        if self.in_gallery() {
            // No map: a list to be drawn by its bar.
            let bar = self.card_bar()?;
            return Some(Hand {
                slides: Vec::new(),
                list_edge: None,
                map: (0., 0., 0., 0.),
                over: Vec::new(),
                unit: Vec::new(),
                tile: Vec::new(),
                overview: None,
                across: None,
                down: (0., 0.),
                whole: None,
                moved: self.holding.moved,
                wheel: false,
                bars: [None, Some(bar)],
                borders: [None, None],
                divide: None,
                scene: self.revision - self.holding.looks.min(self.revision),
            });
        }
        let v = self.view()?;
        let o = &v.observation;
        let map = self.map_rect();
        let mut over: Vec<Area> = self.box_rect().into_iter().collect();
        let buttons = self.buttons().into_iter();
        over.extend(buttons.map(|b| (b.x, b.y, b.w, b.h)));
        if self.notice_overlay() {
            over.push(self.notice_overlay_rect().1);
        }
        over.extend(self.dock_rect());
        over.extend(self.list_rect());
        // What touches neither the map nor the overview is nobody's business here.
        let small = self.overview_hold(&v);
        over.retain(|a| {
            let meets =
                |b: Area| a.0 < b.0 + b.2 && b.0 < a.0 + a.2 && a.1 < b.1 + b.3 && b.1 < a.1 + a.3;
            meets(map) || small.is_some_and(meets)
        });
        let (unit, tile) = self.gripped_unit(&v);
        let (across, down) = self.ends(o);
        // From wherever it is now it can go towards the world, never further away.
        let room = |(low, high): (f64, f64), at: f64| ((low - at).min(0.), (high - at).max(0.));
        let width = f64::from(o.w2) * 32. * self.zoom;
        let whole = (o.wraps && width < map.2).then_some((map.0 + (map.2 - width) / 2., width));
        Some(Hand {
            map,
            over,
            unit,
            tile,
            overview: small,
            across: across.map(|a| room(a, self.pan.0)),
            down: room(down, self.pan.1),
            whole,
            moved: self.holding.moved,
            bars: self.scroll_bars(o),
            borders: self.borders(),
            slides: self.sliders(),
            list_edge: self.list_edge(),
            divide: self.divide(),
            wheel: self.modal.is_none() || !self.wheel_pages(),
            scene: self.revision - self.holding.looks.min(self.revision),
        })
    }

    /// The selected unit's picture and its tile, while a drag from there would send it.
    fn gripped_unit(&self, v: &HumanView) -> (Vec<Area>, Vec<Area>) {
        let sends = self.moving
            && self.options.mouse_move
            && self.modal.is_none()
            && self.goto_pick.is_none()
            && self.paradrop_pick.is_none();
        let units = &v.observation.units;
        let Some(u) =
            (self.active.filter(|_| sends)).and_then(|a| units.iter().find(|u| u.index == a.slot))
        else {
            return Default::default();
        };
        let z = self.zoom;
        let py = self.pan.1 + f64::from(u.y) * 16. * z;
        let places = self.copies(&v.observation, self.pan.0 + f64::from(u.x) * 32. * z);
        let places = || places.iter().filter(|&&px| self.in_view(px, py));
        let name = format!("unit-{}", u.type_id);
        let picture = self.atlas().and_then(|a| a.sprites.get(&name));
        let filled = picture.and_then(|s| {
            let at = |i: usize| (i % s.w as usize, i / s.w as usize);
            let ink = s.rgba.as_chunks::<4>().0.iter().enumerate();
            let ink = ink.filter(|(_, p)| p[3] > 0).map(|(i, _)| at(i));
            let around = ink.fold(None, |a: Option<(usize, usize, usize, usize)>, (x, y)| {
                let a = a.unwrap_or((x, y, x, y));
                Some((a.0.min(x), a.1.min(y), a.2.max(x), a.3.max(y)))
            });
            let part = |n: usize, of: u32| n as f64 / f64::from(of);
            around.map(|a| {
                (
                    part(a.0, s.w),
                    part(a.1, s.h),
                    part(a.2 + 1 - a.0, s.w),
                    part(a.3 + 1 - a.1, s.h),
                )
            })
        });
        let size = 64. * z;
        let unit = filled.into_iter().flat_map(|(x, y, w, h)| {
            places().map(move |px| {
                (
                    px - size / 2. + x * size,
                    py - 48. * z + y * size,
                    w * size,
                    h * size,
                )
            })
        });
        let tile = places().map(|&px| (px, py, 32. * z, 16. * z));
        (unit.collect(), tile.collect())
    }
}
