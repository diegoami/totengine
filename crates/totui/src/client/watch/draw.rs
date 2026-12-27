//! The picture of a watched game: the stage's cities and units in the strong colours of their
//! civs, one figure on a tile, a legend, captions and cards.

use super::show::{ease, Beat, Fight, Piece, Town};
use super::*;

const HEAD_H: f64 = 38.;
const HEAD: u32 = 22;
const CAPTION: u32 = 27;
const PLATE: u32 = 15;
const SIGN: f64 = 22.;
const ROW: f64 = 24.;

/// Strong and far apart; the barbarians black.
const COLORS: [&str; 8] = [
    "#161616", "#d81e1e", "#2f62e8", "#f07d12", "#1f9a3c", "#a13bd6", "#f2d21b", "#19b9c9",
];

pub(super) fn color(civ: u8) -> &'static str {
    COLORS[usize::from(civ.min(7))]
}

fn place((x, y): (u16, u16)) -> (f64, f64) {
    (f64::from(x), f64::from(y))
}

/// Side by side with one civ's units on so many tiles is an army, drawn as one.
const PACKED: usize = 5;

/// The armies among the stacks in the open, each as its tiles, front row first.
fn armies(stacks: &BTreeMap<(u16, u16), Vec<&Piece>>) -> Vec<Vec<(u16, u16)>> {
    let owner = |at: &(u16, u16)| stacks.get(at).and_then(|s| s.first()).map(|p| p.owner);
    let mut left: std::collections::BTreeSet<(u16, u16)> = stacks.keys().copied().collect();
    let mut out = Vec::new();
    while let Some(first) = left.pop_first() {
        let mut army = vec![first];
        let mut next = 0;
        while let Some(&(y, x)) = army.get(next) {
            next += 1;
            let beside = |o: &&(u16, u16)| {
                let (dy, dx) = (o.0.abs_diff(y), o.1.abs_diff(x));
                dx + dy == 2 && owner(o) == owner(&first)
            };
            let more: Vec<_> = left.iter().filter(beside).copied().collect();
            for at in more {
                left.remove(&at);
                army.push(at);
            }
        }
        if army.len() >= PACKED {
            army.sort_unstable();
            out.push(army);
        }
    }
    out
}

/// The line around a plate; the barbarians' black needs a light one.
fn edge(civ: u8) -> &'static str {
    if civ == 0 {
        "#a8a8a8"
    } else {
        "#101010"
    }
}

/// Letters on that colour.
fn ink(civ: u8) -> &'static str {
    match civ {
        3 | 6 | 7 => "#101010",
        _ => "#ffffff",
    }
}

/// A line's width in the client's serif face, near enough to place it.
fn width(line: &str, size: u32) -> f64 {
    line.chars().count() as f64 * f64::from(size) * 0.53
}

fn diamond(draws: &mut Vec<Draw>, x: f64, y: f64, hw: f64, hh: f64, color: &str, width: f64) {
    for (ax, ay, bx, by) in [
        (-hw, 0., 0., -hh),
        (0., -hh, hw, 0.),
        (hw, 0., 0., hh),
        (0., hh, -hw, 0.),
    ] {
        draws.push(Draw::Line {
            x: x + ax,
            y: y + ay,
            x2: x + bx,
            y2: y + by,
            color: color.into(),
            width,
        });
    }
}

/// The place of a plate: left, top, width and height.
type Plate = (f64, f64, f64, f64);

/// The plate for words with their middle at `x`.
pub(super) fn plate_of(x: f64, y: f64, words: &str, size: u32) -> Plate {
    let (w, h) = (width(words, size) + 12., f64::from(size) + 5.);
    ((x - w / 2.).round(), y, w, h)
}

/// Moves a plate up or down until it covers none of the others.
pub(super) fn clear_of(taken: &[Plate], (x, mut y, w, h): Plate, up: bool) -> f64 {
    // Each move passes at least one of them for good.
    for _ in 0..=taken.len() {
        let hit = taken.iter().find(|t| {
            x < t.0 + t.2 + 2. && t.0 < x + w + 2. && y < t.1 + t.3 + 2. && t.1 < y + h + 2.
        });
        match hit {
            Some(t) if up => y = t.1 - h - 3.,
            Some(t) => y = t.1 + t.3 + 3.,
            None => break,
        }
    }
    y
}

/// Words on a plate of a civ's colour, their middle at `x`.
fn plate(draws: &mut Vec<Draw>, x: f64, y: f64, civ: u8, words: &str, size: u32) {
    let (x, y, w, h) = plate_of(x, y, words, size);
    draws.push(rect(x - 1., y - 1., w + 2., h + 2., edge(civ)));
    draws.push(rect(x, y, w, h, color(civ)));
    draws.push(text(x + 6., y + 1., words, size, ink(civ)));
}

impl Client {
    /// The strip, the stage, the head line, the legend and what is told.
    pub(in crate::client) fn watch_draw(&self, draws: &mut Vec<Draw>, v: &HumanView) {
        let Some(w) = self.watch.as_ref().filter(|_| self.watching()) else {
            return;
        };
        let (mx, my, mw, mh) = self.map_rect();
        self.stage_draw(draws, v, w);
        if !self.filming() {
            draws.push(rect(mx, my + mh, mw, chrome::STRIP_H, style::STATUS_BG));
            draws.push(rect(mx, my + mh, mw, 1., style::GOLD_DIM));
        }
        draws.push(rect(mx, my, mw, HEAD_H, style::STATUS_BG));
        draws.push(rect(mx, my + HEAD_H, mw, 1., style::GOLD_DIM));
        let head = &w.show.head;
        draws.push(text(
            mx + 12.,
            my + 7.,
            &head.when,
            HEAD,
            style::TEXT_BRIGHT,
        ));
        let about = format!("{} · seed {}", seats::who(&w.lineup), w.seed);
        let x = mx + mw - 12. - width(&about, style::TYPE_SMALL);
        draws.push(text(
            x,
            my + 13.,
            &about,
            style::TYPE_SMALL,
            style::TEXT_DIM,
        ));
        self.legend_draw(draws, w);
        if let Some((civ, line)) = &w.show.caption {
            let wide = width(line, CAPTION) + 58.;
            let x = (mx + (mw - wide) / 2.).max(mx);
            // Below, or above when the map's end leaves the action down there.
            let low = w.show.focus().and_then(|at| self.spot(v, place(at)));
            let high = low.is_some_and(|(_, py)| py > my + mh * 0.74);
            let y = if high {
                my + HEAD_H + 12.
            } else {
                my + mh - 66.
            };
            let x = if high { x.max(mx + mw - wide - 12.) } else { x };
            draws.push(rect(x - 2., y - 2., wide + 4., 52., "#101010"));
            draws.push(rect(x, y, wide, 48., style::INSET));
            draws.push(rect(x, y, 22., 48., color(*civ)));
            draws.push(text(x + 38., y + 9., line, CAPTION, style::TEXT_BRIGHT));
        }
        if let Some((title, lines)) = &w.show.card {
            self.card_draw(draws, title, lines);
        }
    }

    fn card_draw(&self, draws: &mut Vec<Draw>, title: &str, lines: &[String]) {
        let (mx, my, mw, mh) = self.map_rect();
        let size = if lines.len() > 4 { 20 } else { 24 };
        let step = f64::from(size) * 1.45;
        let head = if title.is_empty() { 0. } else { 46. };
        let longest = lines.iter().map(|l| width(l, size)).fold(0., f64::max);
        let wide = (longest.max(width(title, 28)) + 64.).clamp(420., mw - 40.);
        let high = head + step * lines.len() as f64 + 40.;
        let (x, y) = (mx + (mw - wide) / 2., my + mh - high - 36.);
        draws.push(rect(x - 2., y - 2., wide + 4., high + 4., style::GOLD));
        draws.push(rect(x, y, wide, high, style::INSET));
        if !title.is_empty() {
            draws.push(text(x + 32., y + 18., title, 28, style::GOLD));
        }
        for (i, line) in lines.iter().enumerate() {
            let y = y + 20. + head + i as f64 * step;
            draws.push(text(x + 32., y, line, size, style::TEXT_BRIGHT));
        }
    }

    /// Each civ with its colour, cities and objectives; the one followed is marked.
    fn legend_draw(&self, draws: &mut Vec<Draw>, w: &Watching) {
        let (mx, my, ..) = self.map_rect();
        let table = &w.show.head.table;
        let counts = table.iter().any(|r| r.3.is_some());
        let names = table.iter().map(|r| width(&r.1, 17)).fold(60., f64::max);
        let (cities, points) = (names + 52., names + 118.);
        let wide = if counts { points + 84. } else { cities + 58. };
        // In a game of several bots each civ bears the sign of its own.
        let mixed = w.lineup.alike().is_none();
        let signs = if mixed { SIGN } else { 0. };
        let (cities, points, wide) = (cities + signs, points + signs, wide + signs);
        let (x, y) = (mx + 8., my + HEAD_H + 9.);
        draws.push(rect(
            x,
            y,
            wide,
            ROW * (table.len() as f64 + 1.) + 6.,
            "#1c211b",
        ));
        let small = style::TYPE_SMALL;
        draws.push(text(x + cities, y + 6., "Cities", small, style::TEXT_DIM));
        if counts {
            draws.push(text(
                x + points,
                y + 6.,
                "Objectives",
                small,
                style::TEXT_DIM,
            ));
        }
        for (i, (civ, name, n, own)) in table.iter().enumerate() {
            let y = y + ROW * (i as f64 + 1.) + 2.;
            if w.follow == Follow::Civ(*civ) {
                draws.push(rect(x, y - 1., wide, ROW, style::BUTTON));
            }
            draws.push(rect(x + 8., y + 2., 20., 16., edge(*civ)));
            draws.push(rect(x + 9., y + 3., 18., 14., color(*civ)));
            draws.push(text(x + 38. + signs, y + 1., name, 17, style::TEXT_BRIGHT));
            if mixed && *civ != 0 {
                let sign = seats::sign(w.lineup.of(*civ));
                draws.push(text(x + 38., y + 1., sign, 17, style::GOLD));
            }
            draws.push(text(
                x + cities,
                y + 1.,
                &n.to_string(),
                17,
                style::TEXT_BRIGHT,
            ));
            if let Some(own) = own {
                draws.push(text(x + points, y + 1., &own.to_string(), 17, style::GOLD));
            }
        }
    }

    /// Where a place of the map is on the screen, when it is.
    fn spot(&self, v: &HumanView, at: (f64, f64)) -> Option<(f64, f64)> {
        let px = self.pan.0 + at.0 * 32. * self.zoom;
        let py = self.pan.1 + at.1 * 16. * self.zoom;
        let mut copies = self.copies(&v.observation, px).into_iter();
        copies.find(|&px| self.in_view(px, py)).map(|px| (px, py))
    }

    #[cfg(test)]
    pub(super) fn spot_for_tests(&self, at: (u16, u16)) -> Option<(f64, f64)> {
        self.spot(&self.view()?, (f64::from(at.0), f64::from(at.1)))
    }

    fn stage_draw(&self, draws: &mut Vec<Draw>, v: &HumanView, w: &Watching) {
        let show = &w.show;
        let (beat, t) = match show.beat(w.clock) {
            Some((beat, t)) => (Some(beat), t),
            None => (None, 0.),
        };
        let fight = match beat {
            Some(Beat::Attack(f) | Beat::Outcome(f, _)) => Some(f),
            _ => None,
        };
        // Small maps keep the marks and lose the words.
        let words = self.zoom >= 0.6;
        // Garrisons: a city shows how many units it holds, not the units.
        let mut stacks: BTreeMap<(u16, u16), Vec<&Piece>> = BTreeMap::new();
        for p in &show.pieces {
            stacks.entry((p.at.1, p.at.0)).or_default().push(p);
        }
        let mut names = Vec::new();
        for town in &show.towns {
            let Some((x, y)) = self.spot(v, place(town.at)) else {
                continue;
            };
            let inside = stacks.remove(&(town.at.1, town.at.0));
            let units = inside.map_or(0, |s| s.len());
            self.town_draw(draws, town, (x, y), words);
            names.push((town, units, (x, y)));
        }
        let marching = |slot: usize| match beat {
            Some(Beat::March(ways)) => ways.iter().find(|w| w.0 == slot),
            _ => None,
        };
        let mut walkers = Vec::new();
        for stack in stacks.values_mut() {
            stack.retain(|p| match marching(p.slot) {
                Some(way) => {
                    walkers.push((*p, *way));
                    false
                }
                None => true,
            });
            stack.sort_by_key(|p| p.place);
        }
        stacks.retain(|_, stack| !stack.is_empty());
        for army in armies(&stacks) {
            self.army_draw(draws, v, &army, &mut stacks, words);
        }
        for ((ty, tx), stack) in stacks {
            let Some(top) = stack.first() else { continue };
            if let Some(at) = self.spot(v, place((tx, ty))) {
                self.piece_draw(draws, top.kind, top.owner, stack.len(), at, words);
            }
        }
        // Units that march out of a city were not on the map before.
        if let Some(Beat::March(ways)) = beat {
            for way in ways {
                let piece = show.pieces.iter().find(|p| p.slot == way.0);
                if let Some(p) = piece.filter(|_| !walkers.iter().any(|w| w.1 .0 == way.0)) {
                    walkers.push((p, *way));
                }
            }
        }
        for (piece, (_, from, to)) in walkers {
            let (a, b) = (place(from), place(to));
            let t = ease(t);
            let at = if (a.0 - b.0).abs() > 40. {
                b
            } else {
                (a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t)
            };
            if let Some(at) = self.spot(v, at) {
                self.piece_draw(draws, piece.kind, piece.owner, 1, at, words);
            }
        }
        // Names lie over the figures, which would hide them.
        let mut taken = Vec::new();
        for (town, units, (x, y)) in names.into_iter().filter(|_| words) {
            let line = match units {
                0 => town.name.clone(),
                n => format!("{} · {n}", town.name),
            };
            let y = y + 14. * self.zoom;
            plate(draws, x, y, town.owner, &line, PLATE);
            taken.push(plate_of(x, y, &line, PLATE));
        }
        if let Some(f) = fight {
            let decided = matches!(beat, Some(Beat::Outcome(..)));
            self.fight_draw(draws, v, f, &mut taken, (decided, t));
        }
        if let Some(Beat::City(at, owner, _)) = beat {
            if let Some((x, y)) = self.spot(v, place(*at)) {
                let grow = 1. + 0.5 * (1. - ease(t.min(0.25) * 4.));
                let (hw, hh) = (50. * self.zoom * grow, 28. * self.zoom * grow);
                diamond(draws, x, y, hw + 3., hh + 2., "#101010", 7.);
                diamond(draws, x, y, hw, hh, color(owner.unwrap_or(0)), 5.);
            }
        }
    }

    fn town_draw(&self, draws: &mut Vec<Draw>, town: &Town, (x, y): (f64, f64), words: bool) {
        let z = self.zoom;
        diamond(draws, x, y, 33. * z, 17. * z, "#101010", 4.);
        diamond(draws, x, y, 31. * z, 15.5 * z, color(town.owner), 3.);
        draws.push(Draw::Sprite {
            x: x - 32. * z,
            y: y - 34. * z,
            w: 64. * z,
            h: 48. * z,
            sprite: self.city_sprite(town.owner, town.size, town.at, town.size > 4),
        });
        if !words {
            draws.push(rect(x - 4., y - 4., 8., 8., color(town.owner)));
        }
    }

    /// Many tiles full of one civ's units: its ground in the civ's colour, every other figure or
    /// fewer, and one large number for all of them.
    fn army_draw(
        &self,
        draws: &mut Vec<Draw>,
        v: &HumanView,
        army: &[(u16, u16)],
        stacks: &mut BTreeMap<(u16, u16), Vec<&Piece>>,
        words: bool,
    ) {
        if !words {
            return;
        }
        let z = self.zoom;
        let mut count = 0;
        let mut owner = 0;
        let mut figures: Vec<((u16, u16), u8)> = Vec::new();
        for at in army {
            let Some(stack) = stacks.remove(at) else {
                continue;
            };
            count += stack.len();
            let Some(top) = stack.first() else { continue };
            owner = top.owner;
            if let Some((x, y)) = self.spot(v, (f64::from(at.1), f64::from(at.0))) {
                diamond(draws, x, y, 29. * z, 14.5 * z, color(owner), 3.);
            }
            // Two tiles apart, so that no figure stands on another.
            let clear = figures.iter().all(|((y, x), _)| {
                let (dy, dx) = (at.0.abs_diff(*y), at.1.abs_diff(*x));
                dy >= 4 || dx >= 4
            });
            if clear {
                figures.push((*at, top.kind));
            }
        }
        for ((y, x), kind) in &figures {
            if let Some(at) = self.spot(v, (f64::from(*x), f64::from(*y))) {
                self.figure(draws, *kind, at);
            }
        }
        let n = army.len() as f64;
        let middle = army.iter().fold((0., 0.), |sum, (y, x)| {
            (sum.0 + f64::from(*x) / n, sum.1 + f64::from(*y) / n)
        });
        if let Some((x, y)) = self.spot(v, middle) {
            let line = format!("{count} units");
            plate(draws, x, y - 16., owner, &line, 20);
        }
    }

    /// One figure with its civ's shield; the shield bears the number of units on the tile.
    fn piece_draw(
        &self,
        draws: &mut Vec<Draw>,
        kind: u8,
        owner: u8,
        count: usize,
        (x, y): (f64, f64),
        words: bool,
    ) {
        let z = self.zoom;
        if !words {
            draws.push(rect(x - 4., y - 6., 9., 9., "#101010"));
            draws.push(rect(x - 3., y - 5., 7., 7., color(owner)));
            return;
        }
        diamond(draws, x, y, 20. * z, 10. * z, color(owner), 3.);
        self.figure(draws, kind, (x, y));
        let number = if count > 1 {
            count.to_string()
        } else {
            String::new()
        };
        let (w, h) = (if count > 9 { 26. } else { 19. }, 21.);
        let (sx, sy) = (x - 26. * z, y - 42. * z);
        draws.push(rect(sx - 1., sy - 1., w + 2., h + 2., edge(owner)));
        draws.push(rect(sx, sy, w, h, color(owner)));
        draws.push(text(sx + 5., sy + 2., &number, PLATE, ink(owner)));
    }

    fn figure(&self, draws: &mut Vec<Draw>, kind: u8, (x, y): (f64, f64)) {
        let z = self.zoom;
        draws.push(Draw::Sprite {
            x: x - 32. * z,
            y: y - 48. * z,
            w: 64. * z,
            h: 64. * z,
            sprite: format!("unit-{kind}"),
        });
    }

    /// Attacker and defender side by side with their names, the arrow between them, and in the end
    /// a cross over the one who falls.
    /// The plates in `taken` stay readable.
    fn fight_draw(
        &self,
        draws: &mut Vec<Draw>,
        v: &HumanView,
        f: &Fight,
        taken: &mut Vec<Plate>,
        (decided, t): (bool, f64),
    ) {
        let Some(there) = self.spot(v, place(f.at)) else {
            return;
        };
        let from = self.spot(v, place(f.from)).unwrap_or(there);
        let z = self.zoom;
        diamond(draws, there.0, there.1, 37. * z, 19. * z, "#101010", 7.);
        diamond(
            draws,
            there.0,
            there.1,
            37. * z,
            19. * z,
            color(f.attacker.0),
            4.,
        );
        // The attacker leans forward and back until it is decided.
        let lean = if decided {
            0.
        } else {
            0.35 * (t * std::f64::consts::PI * 3.).sin().abs()
        };
        let at = (
            from.0 + (there.0 - from.0) * lean,
            from.1 + (there.1 - from.1) * lean,
        );
        let show_loser = !decided || t < 0.5;
        if show_loser || !f.won {
            self.figure(draws, f.defender.1, there);
        }
        if show_loser || f.won {
            self.figure(draws, f.attacker.1, at);
        }
        let name = |civ: u8| self.civ_words(civ).1;
        // The upper one's name above it, the lower one's below: neither hides the other.
        let above = |p: (f64, f64)| (p.0, p.1 - 66. * z);
        let below = |p: (f64, f64)| (p.0, p.1 + 18. * z);
        let (a, d) = if from.1 <= there.1 {
            (above(from), below(there))
        } else {
            (below(from), above(there))
        };
        let attacker_up = from.1 <= there.1;
        for (civ, at, up) in [
            (f.attacker.0, a, attacker_up),
            (f.defender.0, d, !attacker_up),
        ] {
            let words = name(civ);
            let place = plate_of(at.0, at.1, &words, 17);
            let y = clear_of(taken, place, up);
            plate(draws, at.0, y, civ, &words, 17);
            taken.push((place.0, y, place.2, place.3));
        }
        if decided && show_loser {
            let (x, y) = if f.won { there } else { at };
            let (r, y) = (20. * z, y - 16. * z);
            for (color, width) in [("#101010", 11.), ("#ff2a1a", 7.)] {
                for (dx, dy) in [(r, r), (r, -r)] {
                    draws.push(Draw::Line {
                        x: x - dx,
                        y: y - dy,
                        x2: x + dx,
                        y2: y + dy,
                        color: color.into(),
                        width,
                    });
                }
            }
        }
    }

    /// The control strip under the map.
    pub(in crate::client) fn watch_buttons(&self) -> Vec<Button> {
        let shown = self.watching() && !self.filming();
        let Some(w) = self.watch.as_ref().filter(|_| shown) else {
            return Vec::new();
        };
        let (mx, my, mw, mh) = self.map_rect();
        let mut out: Vec<Button> = Vec::new();
        let add = |out: &mut Vec<Button>, w: f64, label: String, action| {
            let x = out.last().map_or(mx + 6., |b| b.x + b.w + 5.);
            out.push(Button {
                x,
                y: my + mh + 6.,
                w,
                h: 34.,
                label,
                action,
            });
        };
        let pause = if w.paused {
            "Play [Space]"
        } else {
            "Pause [Space]"
        };
        add(&mut out, 108., pause.into(), Action::Watch(Key::Pause));
        add(&mut out, 70., "Step [S]".into(), Action::Watch(Key::Step));
        for (n, (speed, name)) in Speed::ALL.into_iter().enumerate() {
            let mark = if speed == w.speed { "● " } else { "" };
            let label = format!("{mark}{name} [{}]", n + 1);
            add(&mut out, 92., label, Action::Watch(Key::Speed(speed)));
        }
        let from = self.loaded.as_ref().and_then(|l| {
            let civ = l.session.watched_from()?;
            Some(l.session.watched_name(civ))
        });
        let from = from.unwrap_or_else(|| "Whole map".into());
        add(
            &mut out,
            124.,
            format!("{from} [V]"),
            Action::Watch(Key::View),
        );
        let follow = format!("Follow {} [F]", self.followed());
        // A long name ("Khaarov Commonwealth") makes the button wider, up to what the last one leaves.
        let room =
            (mw - 6. - 5. - 72. - (out.last().map_or(0., |b| b.x + b.w + 5. - mx))).max(156.);
        let wide = (width(&follow, style::TYPE_SMALL) + 22.).clamp(156., room);
        add(&mut out, wide, follow, Action::Watch(Key::Follow));
        add(&mut out, 72., "Film [H]".into(), Action::Watch(Key::Film));
        out
    }

    /// Well inside the map's window, clear of the head line, the legend and the caption.
    pub(super) fn comfortably_in_view(&self, (x, y): (u16, u16), loose: bool) -> bool {
        let Some(v) = self.view() else { return true };
        let (mx, my, mw, mh) = self.map_rect();
        let px = self.pan.0 + f64::from(x) * 32. * self.zoom;
        let py = self.pan.1 + f64::from(y) * 16. * self.zoom;
        let (across, down) = if loose {
            (
                mx + mw * 0.12..mx + mw * 0.92,
                my + mh * 0.18..my + mh * 0.68,
            )
        } else {
            (
                mx + mw * 0.3..mx + mw * 0.75,
                my + mh * 0.24..my + mh * 0.58,
            )
        };
        down.contains(&py)
            && (self.copies(&v.observation, px).into_iter()).any(|px| across.contains(&px))
    }
}
