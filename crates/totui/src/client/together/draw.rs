//! What the program asks and proposes, for the panel at the right of the map ([`super::super::teller`]), an arrow on the map,
//! and the boxes for a remark and for how autoplay goes.
use super::super::shapes::Shape;
use super::*;
use crate::client::options::GreatNews;

const ARROW: &str = style::fixed::ARROW;
const ARROW_EDGE: &str = style::fixed::ARROW_EDGE;

/// The box "Configure autoplay": left, top, width, height before a wide stage's centring; and the small one behind "More".
const BOX: Area = (192., 60., 640., 664.);
const MORE: Area = (332., 250., 360., 236.);
type Area = (f64, f64, f64, f64);

/// What the panel says while nothing is being played: the program asks, or waits.
pub(in crate::client) enum Ask {
    /// An order that waits for a word, and why it is asked.
    Order(teller::Deed, Option<String>),
    /// What stands on the screen otherwise, and what the person can do.
    Words(String, String),
}

impl Client {
    /// How far the program plays by itself, in the words beside the switch.
    pub(in crate::client) fn how_far_words(&self) -> &'static str {
        let span = match &self.together {
            Some(t) if t.mode == Mode::PlaysOn => t.span,
            _ => self.stops.span,
        };
        match span {
            Span::Turn => "this turn",
            Span::Important => "until something important",
            Span::Always => "until I stop it",
        }
    }

    /// An order in the one form that the panel has for everybody's moves.
    pub(super) fn deed_of(&self, p: &Proposal) -> teller::Deed {
        let (w, v) = (&p.words, self.whole_view());
        let o = v.as_ref().map(|v| &v.observation);
        let unit = (o.zip(w.unit)).and_then(|(o, e)| o.units.iter().find(|u| u.index == e.slot));
        let name = unit.map(|u| self.item_name(u.type_id as i8));
        let place = |at: (u16, u16)| {
            v.as_ref()
                .map_or_else(String::new, |v| self.place_in_short(v, at))
        };
        let action = p.order["action"].as_str().unwrap_or("");
        let fights = w.matters.contains(&Matter::Attack);
        let goes = matches!(action, "move" | "goto");
        let what = match &name {
            Some(name) if fights => format!("{name} {}", teller::verb(name, "attack")),
            Some(name) if goes => format!("{name} {}", teller::verb(name, "move")),
            Some(name) => format!("{name}: {}", w.what),
            None => w.what.clone(),
        };
        let way = match (w.from, w.to) {
            (_, Some(to)) if fights => {
                // "attacks Anglo-Saxon: Archer": whom, and where.
                let foe = w.lines.iter().find_map(|l| l.strip_prefix("attacks "));
                let foe = foe.map_or_else(String::new, |f| f.replace(": ", " ") + ", ");
                format!("{foe}{}", place(to))
            }
            (Some(from), Some(to)) if goes && from != to => {
                format!("{} → {}", place(from), place(to))
            }
            _ => String::new(),
        };
        // Who and where stand in the picture and the line above already.
        let mut lines: Vec<String> = w
            .lines
            .iter()
            .skip(usize::from(name.is_some()))
            .cloned()
            .collect();
        if goes && !fights {
            lines.retain(|l| !l.starts_with("goes to "));
        }
        lines.retain(|l| !l.starts_with("attacks "));
        let mut lines: Vec<(String, &'static str)> =
            lines.into_iter().map(|l| (l, style::text())).collect();
        if let (Some(u), Some(v), true) = (unit, &v, goes && !fights) {
            let left = tips::moves_text(u.moves_left, v.observation.movement_parts);
            lines.push((format!("Movement left: {left}."), style::text_dim()));
        }
        if !w.why.is_empty() {
            lines.push((w.why.clone(), style::text_dim()));
        }
        // An order to a city: its name, then what it does.
        let town = (o.filter(|_| unit.is_none()))
            .and_then(|o| {
                let slot = p.order["city"].as_u64()? as usize;
                o.cities.iter().find(|c| c.index == slot)
            })
            .filter(|_| matches!(action, "sell" | "buy" | "build" | "work" | "specialist"));
        let (mut what, mut way) = (what, way);
        let mut heap = None;
        if let (Some(c), Some(first)) = (town, w.lines.first()) {
            let does = first.strip_prefix(&c.name).unwrap_or(first);
            let does = does.trim_start_matches([':', ' ']).to_string();
            let gold = first
                .strip_suffix(" gold")
                .and_then(|l| l.rsplit(' ').next());
            let gold: i64 = gold.and_then(|n| n.parse().ok()).unwrap_or(0);
            let sale = action == "sell";
            heap = Some(teller::Heap {
                sale,
                work: matches!(action, "work" | "specialist"),
                cities: BTreeSet::from([c.index]),
                gold: if sale { gold } else { -gold },
                bought: action == "buy",
                each: vec![first.clone()],
            });
            (what, way) = (c.name.clone(), does);
            lines.remove(0);
        }
        let rests = matches!(action, "fortify" | "sentry" | "wake" | "skip" | "unload");
        teller::Deed {
            civ: o.map_or(0, |o| o.civ),
            kind: unit.map(|u| u.type_id),
            what,
            way,
            lines,
            odds: w.chance.clone(),
            came: Vec::new(),
            from: w.from,
            to: w.to,
            turn: self.turn_now(),
            unit: unit.map(|u| u.index),
            heap,
            told: 0,
            worth: match name {
                _ if rests => teller::Worth::Nothing,
                // It may stand for many.
                None if town.is_some() => teller::Worth::Full,
                Some(_) => teller::Worth::Full,
                None => teller::Worth::Less,
            },
        }
    }

    /// What the panel says instead of the last move.
    pub(in crate::client) fn asks_now(&self) -> Option<Ask> {
        let t = self.together.as_ref()?;
        if let Some(p) = t.waiting.as_ref().filter(|_| !t.auto) {
            let mut deed = self.deed_of(p);
            if p.words.standard {
                let words = "The standard AI orders it.";
                deed.lines.push((words.into(), style::text_dim()));
            }
            return Some(Ask::Order(deed, t.stopped.clone()));
        }
        let say = |what: &str, line: &str| Some(Ask::Words(what.into(), line.into()));
        if let Some(d) = &t.drafting {
            let line = format!("{} orders so far. Nothing is done yet.", d.so_far());
            return say("It makes its plan …", &line);
        }
        if self.plan_waits() {
            let why = t.stopped.clone().map_or_else(String::new, |w| w + " ");
            let line = match self.plan_in_full() {
                true => "Nothing is done yet. A click on a row shows it, another takes the unit in hand.",
                false => "You look at the map. Nothing of the plan is done; what you order goes before it.",
            };
            return say("The plan of the day", &(why + line));
        }
        if t.mode == Mode::Asks && !self.plan_goes_on() && !self.something_plays() {
            return say("It thinks …", "");
        }
        None
    }

    /// The small keys below what is asked, the first one for what comes next.
    pub(in crate::client) fn asks_keys(&self) -> Vec<(String, Do)> {
        let Some(t) = self.together.as_ref().filter(|_| !self.looks_back()) else {
            return Vec::new();
        };
        let key = |words: &str, what| (words.to_string(), what);
        if let Some(p) = t.waiting.as_ref().filter(|_| !t.auto) {
            if p.ends_the_turn() {
                return vec![key("End turn", Do::Yes), key("Not yet", Do::No)];
            }
            let mut keys = vec![key("Yes", Do::Yes), key("No", Do::No)];
            if let Some(sort) = p.sort() {
                keys.push((format!("All {}", sort.name()), Do::YesToAll));
            }
            keys.push(key("I play", Do::ByHand));
            return keys;
        }
        if self.plan_waits() {
            let mut keys = vec![
                key("Do what is ticked", Do::Ticked),
                key("One by one", Do::OneByOne),
            ];
            if !self.plan_in_full() {
                keys[0] = key("Show the plan", Do::Plan);
            }
            keys.push(key("I play", Do::ByHand));
            return keys;
        }
        if t.mode == Mode::ByHand && self.glance().is_some_and(|v| v.phase == Phase::Human) {
            return vec![key("Let it propose", Do::GoOn)];
        }
        if self.plan_goes_on() && t.mode == Mode::Asks {
            return vec![key("The rest at once", Do::AtOnce)];
        }
        Vec::new()
    }

    /// The way of the unit in question, over the map's units and under its frame.
    pub(in crate::client) fn arrow_draw(&self, draws: &mut Vec<Draw>) {
        if self.staging().is_some() {
            return;
        }
        if self.looks_back() {
            return self.deed_draw(draws);
        }
        if self.plan_waits() && self.plan_arrows_shown() {
            return self.plan_arrows(draws);
        }
        let p = (self.together.as_ref()).and_then(|t| t.waiting.as_ref().filter(|_| !t.auto));
        match p {
            Some(p) => self.way_draw(draws, p.words.from, p.words.to, 1.),
            None => self.deed_draw(draws),
        }
    }

    /// An arrow, or a frame around a square where nothing goes; `thick` 1 is the ordinary one.
    pub(in crate::client) fn way_draw(
        &self,
        draws: &mut Vec<Draw>,
        from: Option<(u16, u16)>,
        to: Option<(u16, u16)>,
        thick: f64,
    ) {
        let z = self.zoom;
        let map = |at: (u16, u16)| engine::several_maps::split(at).0;
        let Some(to) = to.filter(|&at| map(at) == self.map_shown) else {
            // A city or a unit that stays: a frame around its square.
            if let Some(at) = from.filter(|&at| map(at) == self.map_shown) {
                let (x, y) = self.middle(at);
                for (color, more) in [(ARROW_EDGE, 2.), (ARROW, 0.)] {
                    draws.push(Draw::Cursor {
                        x,
                        y,
                        w: 64. * z + more,
                        h: 32. * z + more,
                        color: color.into(),
                        blink: false,
                    });
                }
            }
            return;
        };
        let Some(from) = from else { return };
        let b = self.middle(to);
        let down = f64::from(engine::several_maps::split(from).1 .1)
            - f64::from(engine::several_maps::split(to).1 .1);
        let a = (b.0 + self.across(from, to) * 32. * z, b.1 + down * 16. * z);
        let (dx, dy) = (b.0 - a.0, b.1 - a.1);
        let long = dx.hypot(dy);
        if long < 1. {
            return;
        }
        let (ux, uy) = (dx / long, dy / long);
        let point =
            |along: f64, aside: f64| (a.0 + ux * along - uy * aside, a.1 + uy * along + ux * aside);
        // From the unit's edge into the middle of the square it is to go to.
        let (begin, tip) = ((14. * z).min(long / 4.), long - 2. * z);
        let head = (16. * z).max(10.).min(long / 2.);
        let mut stroke = |from: (f64, f64), to: (f64, f64)| {
            for (color, width) in [(ARROW_EDGE, 7.), (ARROW, 4.)] {
                draws.push(Draw::Line {
                    x: from.0,
                    y: from.1,
                    x2: to.0,
                    y2: to.1,
                    color: color.into(),
                    width: (width * z).max(width * 0.75) * thick,
                });
            }
        };
        stroke(point(begin, 0.), point(tip, 0.));
        stroke(point(tip, 0.), point(tip - head, head * 0.6));
        stroke(point(tip, 0.), point(tip - head, -head * 0.6));
    }

    // The boxes.

    /// Rows of the box: each with its place, its words, its mark, what it does, and whether it is of use now.
    fn configure_rows(&self) -> Vec<(Area, String, Shape, Do, bool)> {
        let (x, y, w, _) = BOX;
        let radio = |on| if on { Shape::Chosen } else { Shape::Choice };
        let tick = |on| if on { Shape::Ticked } else { Shape::Unticked };
        let half = (w - 40.) / 2.;
        let mut out = Vec::new();
        for (i, span) in Span::ALL.into_iter().enumerate() {
            let place = (
                x + 20. + i as f64 * 200.,
                y + 74.,
                if i == 1 { 220. } else { 170. },
                24.,
            );
            let place = if i == 2 {
                (x + 20. + 430., place.1, 170., 24.)
            } else {
                place
            };
            let mark = radio(self.stops.span == span);
            out.push((place, span.name().into(), mark, Do::Far(span), true));
        }
        let useful = self.stops.span == Span::Important;
        for (i, m) in Matter::ALL.into_iter().enumerate() {
            let (column, row) = (i / 8, i % 8);
            let place = (
                x + 20. + column as f64 * half,
                y + 140. + row as f64 * 24.,
                half - 8.,
                23.,
            );
            let mark = tick(self.stops.stops(m));
            out.push((place, capital(m.name()), mark, Do::Stop(m), useful));
        }
        let wide = w - 40.;
        for (i, (words, on, what)) in [
            (
                "Each turn begins with the plan of the day",
                self.stops.list_first,
                Do::ListFirst,
            ),
            (
                "The program never sells a building",
                self.stops.never_sell,
                Do::NeverSell,
            ),
            (
                "A yes to a unit's step is one to its whole way today",
                self.stops.whole_way,
                Do::WholeWay,
            ),
        ]
        .into_iter()
        .enumerate()
        {
            out.push((
                (x + 20., y + 378. + i as f64 * 24., wide, 23.),
                words.into(),
                tick(on),
                what,
                true,
            ));
        }
        for (i, (words, how)) in [
            ("Show and wait", GreatNews::Wait),
            ("Show for a moment", GreatNews::Moment),
            ("Do not show", GreatNews::Not),
        ]
        .into_iter()
        .enumerate()
        {
            let place = (x + 20. + i as f64 * 200., y + 488., 190., 24.);
            out.push((
                place,
                words.into(),
                radio(self.options.great() == how),
                Do::Great(how),
                true,
            ));
        }
        out
    }

    pub(in crate::client) fn box_pace_track(&self) -> Option<Area> {
        let open = matches!(self.modal, Some(Modal::Together(Sheet::Configure)));
        open.then_some((BOX.0 + self.dx() + 30., BOX.1 + 560., 300., 16.))
    }

    fn more_rows(&self) -> Vec<(&'static str, Do)> {
        let mut out = vec![("Configure autoplay", Do::Configure)];
        match self.city_looked_at() {
            Some((_, false)) => out.push(("Leave this city to me", Do::LeaveCity)),
            Some((_, true)) => out.push(("Give this city back", Do::LeaveCity)),
            None => {}
        }
        if self.keeper.is_some() {
            out.push(("Write a remark", Do::Remark));
        }
        if self.together.is_some() {
            out.push(("Play without the program", Do::Off));
        }
        out
    }

    /// The buttons of an open box of this part.
    pub(in crate::client) fn sheet_buttons(&self) -> Option<Vec<Button>> {
        let Some(Modal::Together(sheet)) = &self.modal else {
            return None;
        };
        let button = |(x, y, w, h): Area, label: &str, action| Button {
            x,
            y,
            w,
            h,
            label: label.into(),
            action,
        };
        Some(match sheet {
            Sheet::Remark => vec![
                button((212., 292., 200., 36.), "Keep it [Enter]", Action::Accept),
                button((422., 292., 140., 36.), "Cancel [Esc]", Action::Cancel),
            ],
            Sheet::Configure => {
                let (x, y, w, h) = BOX;
                let rows = self.configure_rows().into_iter();
                let mut out: Vec<Button> = rows
                    .map(|(place, words, _, what, _)| button(place, &words, Action::Together(what)))
                    .collect();
                let usual = Action::Together(Do::Usual);
                out.push(button(
                    (x + w - 150., y + 112., 130., 22.),
                    "The usual ones",
                    usual,
                ));
                out.push(button(
                    (x + w - 130., y + h - 44., 110., 30.),
                    "Done [Esc]",
                    Action::Cancel,
                ));
                out
            }
            Sheet::More => {
                let (x, y, w, h) = MORE;
                let rows = self.more_rows().into_iter().enumerate();
                let mut out: Vec<Button> = rows
                    .map(|(i, (words, what))| {
                        let place = (x + 16., y + 46. + i as f64 * 34., w - 32., 28.);
                        button(place, words, Action::Together(what))
                    })
                    .collect();
                let messages = (x + 16., y + h - 42., 190., 28.);
                out.push(button(messages, &self.messages_words(), Action::Messages));
                out.push(button(
                    (x + w - 126., y + h - 42., 110., 28.),
                    "Close [Esc]",
                    Action::Cancel,
                ));
                out
            }
        })
    }

    /// The flat look of these boxes: their keys are drawn here.
    pub(in crate::client) fn draws_its_keys(&self) -> bool {
        matches!(
            self.modal,
            Some(Modal::Together(Sheet::Configure | Sheet::More))
        )
    }

    pub(in crate::client) fn sheet_draw(&self, draws: &mut Vec<Draw>) -> bool {
        let Some(Modal::Together(sheet)) = &self.modal else {
            return false;
        };
        let (bright, small) = (style::text_bright(), style::TYPE_SMALL);
        let flat = |draws: &mut Vec<Draw>, (x, y, w, h): Area| {
            draws.push(rect(x - 1., y - 1., w + 2., h + 2., style::board_rim()));
            draws.push(rect(x, y, w, h, style::board()));
        };
        let focus = self
            .buttons()
            .get(self.focus_button)
            .map(|b| (b.x - self.dx(), b.y));
        let key = |draws: &mut Vec<Draw>, b: &Button| {
            let lit = focus == Some((b.x, b.y));
            let ground = if lit {
                style::board_lit()
            } else {
                style::board_key()
            };
            draws.push(rect(b.x, b.y, b.w, b.h, ground));
            let wide = ledger::width(&b.label, small);
            let x = b.x + (b.w - wide) / 2.;
            draws.push(text(x, b.y + b.h / 2. - 8., &b.label, small, style::text()));
        };
        match sheet {
            Sheet::Remark => {
                style::modal(draws, 180., 150., 664., 196., true);
                draws.push(text(212., 166., "A remark", style::TYPE_TITLE, bright));
                let about = self.remark_is_about();
                let about = ledger::cut(&about, small, 600.);
                draws.push(text(212., 200., &about, small, style::text()));
            }
            Sheet::More => {
                flat(draws, MORE);
                draws.push(text(
                    MORE.0 + 16.,
                    MORE.1 + 12.,
                    "More",
                    style::TYPE_TITLE,
                    bright,
                ));
                for b in self.sheet_buttons().into_iter().flatten() {
                    key(draws, &b);
                }
            }
            Sheet::Configure => {
                let (x, y, w, _) = BOX;
                flat(draws, BOX);
                let title = "Configure autoplay";
                draws.push(text(x + 20., y + 12., title, style::TYPE_TITLE, bright));
                for (at, words) in [
                    (48., "How far it plays"),
                    (112., "Stop and ask me when …"),
                    (350., "How it plays"),
                    (462., "Pictures for great news: cities, wonders, peoples"),
                    (530., "How long each move stands"),
                ] {
                    draws.push(rect(x + 20., y + at - 5., w - 40., 1., style::seam()));
                    draws.push(text(x + 20., y + at, words, 15, style::gold()));
                }
                let lit = focus.unwrap_or_default();
                for ((rx, ry, rw, rh), words, mark, _, useful) in self.configure_rows() {
                    if lit == (rx, ry) {
                        draws.push(rect(rx - 2., ry, rw, rh, style::board_key()));
                    }
                    let ink = if useful {
                        style::text()
                    } else {
                        style::spent()
                    };
                    let shade = if useful {
                        style::cream()
                    } else {
                        style::spent()
                    };
                    let mut mark_at = Vec::new();
                    self.shape(&mut mark_at, mark, (rx + 2., ry + 4., 15., 15.), shade);
                    draws.append(&mut mark_at);
                    let words = ledger::cut(&words, small, rw - 24.);
                    draws.push(text(rx + 24., ry + 4., &words, small, ink));
                }
                if self.stops.span != Span::Important {
                    let words = "Only for \"Until something important\".";
                    draws.push(text(x + 220., y + 115., words, small, style::spent()));
                }
                // Before the centring, as all of it here.
                if let Some((px, py, pw, ph)) = self.box_pace_track() {
                    self.pace_draw(draws, (px - self.dx(), py, pw, ph), small);
                }
                let words = "For our moves and those of the others alike.";
                draws.push(text(x + 360., y + 560., words, small, style::text_dim()));
                for b in self.sheet_buttons().into_iter().flatten().rev().take(2) {
                    key(draws, &b);
                }
            }
        }
        true
    }

    /// The unit and the place that the person means: those of the proposal that stands there, else the unit in hand, else the
    /// square that is looked at.
    pub(super) fn remark_goes_to(&self) -> (Option<usize>, Option<(u16, u16)>) {
        let waiting = self.together.as_ref().and_then(|t| t.waiting.as_ref());
        if let Some(p) = waiting {
            return (p.words.unit.map(|u| u.slot), p.words.from);
        }
        if let Some(chosen) = self.plan_row_chosen().filter(|_| self.plan_open()) {
            return chosen;
        }
        match self.active.filter(|_| self.moving) {
            Some(unit) => (Some(unit.slot), self.stands_at(unit.slot)),
            None => (None, self.inspect.map(|at| self.there(at))),
        }
    }

    /// Turn, unit and place that go into the record with a remark.
    fn remark_is_about(&self) -> String {
        let Some(v) = self.whole_view() else {
            return String::new();
        };
        let mut parts = vec![format!("Turn {}", v.observation.turn)];
        let (unit, place) = self.remark_goes_to();
        let unit = unit.and_then(|slot| v.observation.units.iter().find(|u| u.index == slot));
        if let Some(u) = unit {
            parts.push(self.item_name(u.type_id as i8));
        }
        if let Some(at) = place {
            parts.push(self.place_words(&v, at));
        }
        if let Some(p) = self.together.as_ref().and_then(|t| t.waiting.as_ref()) {
            parts.push(format!("the proposal \"{}\"", p.words.what));
        }
        format!("It is kept with: {}.", parts.join(" · "))
    }
}
