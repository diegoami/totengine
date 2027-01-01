//! The picture of a watched game: the stage's cities and units in the strong colours of their
//! civs, one figure on a tile, the list of the civs, captions and cards.

use super::show::{ease, Beat, Fight, Piece, Town};
use super::*;

/// Under the list of events, which has more to read.
const HEAD_H: f64 = 38.;
const HEAD: u32 = 22;
/// The smallest letters of what is told.
const CAPTION_LEAST: u32 = 14;
const PLATE: u32 = 15;
/// A row of the list of the civs in the side column, and the line that has them all where there is no such column.
const ROW: f64 = 20.;
const LINE_H: f64 = 24.;
const LIST: u32 = 14;
/// A dark ground that lets most of the map through.
pub(super) const GLASS: &str = style::fixed::GLASS;

/// Strong and far apart; the barbarians black.
const COLORS: [&str; 8] = [
    "#161616", "#d81e1e", "#2f62e8", "#f07d12", "#1f9a3c", "#a13bd6", "#f2d21b", "#19b9c9",
];

pub(in crate::client) fn color(civ: u8) -> &'static str {
    COLORS[usize::from(civ.min(7))]
}

/// Letters of that colour on the map, in every scheme.
pub(in crate::client) fn letters_on_map(civ: u8) -> &'static str {
    style::on_map().civs[usize::from(civ.min(7))]
}

/// Letters of that colour on the scheme's grounds: the same colours, light or dark enough to read. The barbarians' are
/// grey.
pub(in crate::client) fn letters(civ: u8) -> &'static str {
    style::now().civs[usize::from(civ.min(7))]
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
pub(in crate::client) fn edge(civ: u8) -> &'static str {
    if civ == 0 {
        "#a8a8a8"
    } else {
        "#101010"
    }
}

/// Letters on that colour.
pub(in crate::client) fn ink(civ: u8) -> &'static str {
    match civ {
        3 | 6 | 7 => "#101010",
        _ => "#ffffff",
    }
}

/// A line's width in the client's serif face, near enough to place it.
fn width(line: &str, size: u32) -> f64 {
    line.chars().count() as f64 * f64::from(size) * 0.53
}

/// What words take in the line of the civs with the gap after them, in a wide face too: the desktop client counts whole
/// pixels for each letter.
fn in_line(words: &str) -> f64 {
    style::letters_width(words, LIST) * 1.08 + 0.45 * words.chars().count() as f64 + 5.
}

/// A name of no more than so many letters.
fn short(name: &str, keep: usize) -> String {
    if name.chars().count() <= keep {
        return name.into();
    }
    let cut: String = name.chars().take(keep.saturating_sub(1)).collect();
    cut.trim_end().to_string() + "…"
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
pub(in crate::client) fn plate_of(x: f64, y: f64, words: &str, size: u32) -> Plate {
    // With a little for a wider face.
    let long = style::letters_width(words, size) * 1.08;
    let (w, h) = (long + 12., f64::from(size) + 5.);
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
pub(in crate::client) fn plate(
    draws: &mut Vec<Draw>,
    x: f64,
    y: f64,
    civ: u8,
    words: &str,
    size: u32,
) {
    let (x, y, w, h) = plate_of(x, y, words, size);
    draws.push(rect(x - 1., y - 1., w + 2., h + 2., edge(civ)));
    draws.push(rect(x, y, w, h, color(civ)));
    draws.push(text(x + 6., y + 1., words, size, ink(civ)));
}

/// The mark of the side that a recorded game's orders play. Every desktop font has it (WGL4).
const PLAYED: &str = "▲";

/// A civ in the list: its number and name, its cities and its objectives.
type Row = (u8, String, usize, Option<i32>);

impl Client {
    /// The strip, the stage, the head line, the civs and what is told.
    pub(in crate::client) fn watch_draw(&self, draws: &mut Vec<Draw>, v: &HumanView) {
        let Some(w) = self.watch.as_ref().filter(|_| self.watching()) else {
            return;
        };
        let (mx, my, mw, mh) = self.map_rect();
        // The controls are below the scroll bar.
        let mh = if self.filming() { mh } else { mh + bars::BAR };
        self.stage_draw(draws, v, w);
        draws.push(Draw::MapEnd);
        if self.filming() {
            self.film_draw(draws, w);
            return;
        }
        let strip = self.strip_width();
        draws.push(rect(mx, my + mh, strip, chrome::STRIP_H, style::status()));
        draws.push(rect(mx, my + mh, strip, 1., style::gold_dim()));
        // On a narrow stage the head line goes over the list of events too.
        let mw = if self.side_x().is_none() { strip } else { mw };
        draws.push(rect(mx, my, mw, HEAD_H, style::status()));
        draws.push(rect(mx, my + HEAD_H, mw, 1., style::gold_dim()));
        let when = self.when_and_where(w);
        draws.push(text(mx + 12., my + 7., &when, HEAD, style::text_bright()));
        // Without the list, what is told stands in the head line, not on the map: beside the date, as large as there is room for.
        let after = mx + 12. + width(&when, HEAD) + 24.;
        let about = match &w.played {
            Some(played) => format!(
                "{PLAYED} {} · {} {}",
                played.how(),
                seats::sign(w.lineup.of(1)),
                bot_name(w.lineup.of(1))
            ),
            None => seats::who(&w.lineup),
        };
        let about = format!("{about} · seed {}", w.seed);
        let about_x = mx + mw - 12. - width(&about, style::TYPE_SMALL);
        let captions = w.told == Told::Captions;
        let told = (w.show.caption.as_ref().filter(|_| captions)).map(|(civ, line)| {
            let size = |room: f64| {
                (CAPTION_LEAST..=HEAD)
                    .rev()
                    .find(|&s| width(line, s) + 30. <= room)
            };
            let beside = size(about_x - 20. - after);
            let size = beside
                .or(size(mx + mw - 12. - after))
                .unwrap_or(CAPTION_LEAST);
            (*civ, line, size, beside.is_some())
        });
        if told.is_none_or(|t| t.3) {
            draws.push(text(
                about_x,
                my + 13.,
                &about,
                style::TYPE_SMALL,
                style::text_dim(),
            ));
        }
        if let Some((civ, line, size, _)) = told {
            draws.push(rect(after - 1., my + 8., 20., 22., edge(civ)));
            draws.push(rect(after, my + 9., 18., 20., color(civ)));
            let y = my + 7. + f64::from(HEAD - size) / 2.;
            draws.push(text(after + 28., y, line, size, style::gold()));
        }
        if self.civs_in_line() {
            let y = my + HEAD_H + 1.;
            draws.push(rect(mx, y, mw, LINE_H, style::inset()));
            self.civ_line_draw(draws, w, (mx + 6., y, mw - 12.));
        }
        if let Some((title, lines)) = w.show.card.as_ref().filter(|_| w.told != Told::Nothing) {
            self.card_draw(draws, title, lines, style::inset());
        }
    }

    /// The head line's date, and in a game on several maps the one on the screen.
    fn when_and_where(&self, w: &Watching) -> String {
        let when = w.show.head.when.clone();
        match self.map_title() {
            Some(map) => format!("{when} · {map}"),
            None => when,
        }
    }

    /// A film: the map to every edge of the window, and on it only what is wanted, on grounds the map shines through: the
    /// date with the civs at the top (L), what is told at the bottom (M).
    fn film_draw(&self, draws: &mut Vec<Draw>, w: &Watching) {
        let (mx, my, mw, mh) = self.map_rect();
        if w.list {
            let when = &self.when_and_where(w);
            let (x, y) = (mx + 10., my + 8.);
            let date = width(when, 17) + 14.;
            let keep = self.names_that_fit(w, mw - 20. - date);
            let wide = self.civ_line_width(w, keep);
            draws.push(rect(x, y, date + wide, LINE_H, GLASS));
            draws.push(text(x + 8., y + 2., when, 17, style::text_bright()));
            self.civ_line_draw(draws, w, (x + date, y, mw - 20. - date));
        }
        self.list_draw(draws);
        if w.told == Told::Nothing {
            return;
        }
        let caption = w.show.caption.as_ref();
        if let Some((civ, line)) = caption.filter(|_| w.told == Told::Captions) {
            let size = |s: &u32| width(line, *s) + 50. <= mw - 20.;
            let size = (CAPTION_LEAST..=20)
                .rev()
                .find(size)
                .unwrap_or(CAPTION_LEAST);
            let wide = width(line, size) + 44.;
            let (x, y) = (mx + (mw - wide) / 2., my + mh - 42.);
            draws.push(rect(x, y, wide, 32., GLASS));
            draws.push(rect(x + 9., y + 7., 18., 18., edge(*civ)));
            draws.push(rect(x + 10., y + 8., 16., 16., color(*civ)));
            let y = y + 5. + f64::from(20 - size) / 2.;
            draws.push(text(x + 36., y, line, size, style::text_bright()));
        }
        if let Some((title, lines)) = &w.show.card {
            self.card_draw(draws, title, lines, GLASS);
        }
    }

    fn card_draw(&self, draws: &mut Vec<Draw>, title: &str, lines: &[String], ground: &str) {
        let (mx, my, mut mw, mh) = self.map_rect();
        if self.filming() {
            mw = self.film_width();
        }
        // Beside the list, a scenario's words need no more room than to be read.
        let size = if self.list_shown() {
            16
        } else if lines.len() > 4 || ground == GLASS {
            18
        } else {
            22
        };
        let step = f64::from(size) * 1.45;
        let head = if title.is_empty() { 0. } else { 46. };
        let long = |l: &String| style::letters_width(l, size) * 1.08;
        let longest = lines.iter().map(long).fold(0., f64::max);
        let wide = (longest.max(width(title, 28)) + 64.).clamp(300., (mw - 40.).max(300.));
        let high = head + step * lines.len() as f64 + 40.;
        let (x, y) = (mx + (mw - wide) / 2., my + mh - high - 36.);
        if ground != GLASS {
            draws.push(rect(x - 2., y - 2., wide + 4., high + 4., style::gold()));
        }
        draws.push(rect(x, y, wide, high, ground));
        if !title.is_empty() {
            draws.push(text(x + 32., y + 18., title, 28, style::gold()));
        }
        for (i, line) in lines.iter().enumerate() {
            let y = y + 20. + head + i as f64 * step;
            draws.push(text(x + 32., y, line, size, style::text_bright()));
        }
    }

    /// What a film has of the window beside the list of events: there is the middle of its picture.
    pub(in crate::client) fn film_width(&self) -> f64 {
        self.list_rect().map_or(self.stage_w, |r| r.0 - 8.)
    }

    /// The civs stand in a line under the head line on a stage without the side column.
    fn civs_in_line(&self) -> bool {
        self.side_x().is_none() && self.watch.as_ref().is_some_and(|w| w.list)
    }

    /// Height of all that stands above the stage.
    pub(in crate::client) fn head_height(&self) -> f64 {
        if self.filming() {
            return 0.;
        }
        HEAD_H + if self.civs_in_line() { LINE_H } else { 0. }
    }

    /// Whether the civs' bots differ, so that each bears the sign of its own.
    fn signs(&self, w: &Watching, civ: u8) -> Option<&'static str> {
        if civ != 0 && w.played.as_ref().is_some_and(|p| p.civ == civ) {
            return Some(PLAYED);
        }
        let told_apart = w.played.is_some() || w.lineup.alike().is_none();
        (told_apart && civ != 0).then(|| seats::sign(w.lineup.of(civ)))
    }

    /// What stands in the line for a civ: its sign, its name, its cities and its objectives.
    fn line_words(&self, w: &Watching, row: &Row, keep: usize) -> [(String, &'static str); 4] {
        let (civ, name, cities, own) = row;
        let sign = match self.signs(w, *civ) {
            Some(PLAYED) => format!("{PLAYED} "),
            sign => sign.unwrap_or("").into(),
        };
        [
            (sign, style::gold()),
            (short(name, keep), style::text_bright()),
            (cities.to_string(), style::text_bright()),
            (
                own.map(|o| o.to_string()).unwrap_or_default(),
                style::gold(),
            ),
        ]
    }

    /// The line's width with names of so many letters.
    fn civ_line_width(&self, w: &Watching, keep: usize) -> f64 {
        let parts = |row| {
            self.line_words(w, row, keep)
                .into_iter()
                .filter(|p| !p.0.is_empty())
        };
        let row = |row| 28. + parts(row).map(|p| in_line(&p.0)).sum::<f64>();
        w.show.head.table.iter().map(row).sum()
    }

    /// Long names give way until the line fits.
    fn names_that_fit(&self, w: &Watching, room: f64) -> usize {
        let fits = |keep: &usize| self.civ_line_width(w, *keep) <= room;
        (4..=24).rev().find(fits).unwrap_or(4)
    }

    /// All civs in one line: colour, name, cities and objectives; the one followed is marked.
    fn civ_line_draw(
        &self,
        draws: &mut Vec<Draw>,
        w: &Watching,
        (mut x, y, room): (f64, f64, f64),
    ) {
        let keep = self.names_that_fit(w, room);
        for row in &w.show.head.table {
            let start = x;
            let mut parts = Vec::new();
            x += 24.;
            for (part, colour) in self.line_words(w, row, keep) {
                if !part.is_empty() {
                    let wide = in_line(&part);
                    parts.push(text(x, y + 4., &part, LIST, colour));
                    x += wide;
                }
            }
            x += 4.;
            if w.follow == Follow::Civ(row.0) {
                draws.push(rect(
                    start,
                    y + LINE_H - 3.,
                    x - start - 4.,
                    2.,
                    style::gold(),
                ));
            }
            draws.push(rect(start + 4., y + 5., 16., 14., edge(row.0)));
            draws.push(rect(start + 5., y + 6., 14., 12., color(row.0)));
            draws.extend(parts);
        }
    }

    /// Where the list of the civs ends in the side column.
    pub(in crate::client) fn roster_bottom(&self) -> f64 {
        let Some(w) = self.watch.as_ref().filter(|w| w.list) else {
            return self.frame_top();
        };
        let rows = w.show.head.table.len();
        self.frame_top() + 8. + ROW * (rows as f64 + 1.)
    }

    /// The list at the head of the side column: each civ with its colour, cities and objectives; the one followed is marked.
    pub(in crate::client) fn roster_draw(&self, draws: &mut Vec<Draw>, x: f64, y: f64) {
        let Some(w) = self.watch.as_ref().filter(|w| w.list) else {
            return;
        };
        let table = &w.show.head.table;
        let (cities, points) = (x + 152., x + 194.);
        let y = y + 4.;
        let fine = style::TYPE_FINE;
        draws.push(text(cities - 6., y + 4., "Cities", fine, style::text_dim()));
        if table.iter().any(|r| r.3.is_some()) {
            draws.push(text(
                points - 8.,
                y + 4.,
                "Object.",
                fine,
                style::text_dim(),
            ));
        }
        for (i, (civ, name, n, own)) in table.iter().enumerate() {
            let y = y + ROW * (i as f64 + 1.);
            if w.follow == Follow::Civ(*civ) {
                draws.push(rect(
                    x + 3.,
                    y,
                    chrome::SIDE_W - 6.,
                    ROW,
                    style::quiet_key(),
                ));
            }
            draws.push(rect(x + 8., y + 3., 16., 14., edge(*civ)));
            draws.push(rect(x + 9., y + 4., 14., 12., color(*civ)));
            let mut left = x + 30.;
            if let Some(sign) = self.signs(w, *civ) {
                draws.push(text(left, y + 2., sign, LIST, style::gold()));
                // The played side's mark is wider than the others.
                left += if sign == PLAYED { 20. } else { 16. };
            }
            let keep = ((cities - 8. - left) / width("x", LIST)) as usize;
            let name = short(name, keep);
            draws.push(text(left, y + 2., &name, LIST, style::text_bright()));
            draws.push(text(
                cities,
                y + 2.,
                &n.to_string(),
                LIST,
                style::text_bright(),
            ));
            if let Some(own) = own {
                draws.push(text(points, y + 2., &own.to_string(), LIST, style::gold()));
            }
        }
    }

    /// Where a place of the map is on the screen, when it is.
    fn spot(&self, v: &HumanView, at: (f64, f64)) -> Option<(f64, f64)> {
        let y = at.1 - f64::from(self.there((0, 0)).1);
        // Another map lies so far above or below that nothing of it comes into view.
        let px = self.pan.0 + at.0 * 32. * self.zoom;
        let py = self.pan.1 + y * 16. * self.zoom;
        let mut copies = self.copies(&v.observation, px).into_iter();
        copies.find(|&px| self.in_view(px, py)).map(|px| (px, py))
    }

    #[cfg(test)]
    pub(in crate::client) fn spot_for_tests(&self, at: (u16, u16)) -> Option<(f64, f64)> {
        self.spot(&self.view()?, (f64::from(at.0), f64::from(at.1)))
    }

    /// Where the list of events took the camera.
    pub(in crate::client) fn mark_draw(&self, draws: &mut Vec<Draw>, v: &HumanView) {
        let place_there = self.chronicle.looked_at().map(place);
        if let Some((x, y)) = place_there.and_then(|at| self.spot(v, at)) {
            let (hw, hh) = (40. * self.zoom, 21. * self.zoom);
            diamond(draws, x, y, hw + 2., hh + 2., style::fixed::BLACK, 6.);
            diamond(draws, x, y, hw, hh, style::fixed::WHITE, 3.);
        }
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
        self.mark_draw(draws, v);
        if let Some(f) = fight {
            let decided = matches!(beat, Some(Beat::Outcome(..)));
            self.fight_draw(draws, v, f, &mut taken, (decided, t));
        }
        if let Some(Beat::City(at, owner, _)) = beat {
            if let Some((x, y)) = self.spot(v, place(*at)) {
                let grow = 1. + 0.5 * (1. - ease(t.min(0.25) * 4.));
                let (hw, hh) = (50. * self.zoom * grow, 28. * self.zoom * grow);
                diamond(draws, x, y, hw + 3., hh + 2., style::fixed::BLACK, 7.);
                diamond(draws, x, y, hw, hh, color(owner.unwrap_or(0)), 5.);
            }
        }
    }

    fn town_draw(&self, draws: &mut Vec<Draw>, town: &Town, (x, y): (f64, f64), words: bool) {
        let z = self.zoom;
        diamond(draws, x, y, 33. * z, 17. * z, style::fixed::BLACK, 4.);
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
            draws.push(rect(x - 4., y - 6., 9., 9., style::fixed::BLACK));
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
        diamond(
            draws,
            there.0,
            there.1,
            37. * z,
            19. * z,
            style::fixed::BLACK,
            7.,
        );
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
            for (color, width) in [(style::fixed::BLACK, 11.), (style::fixed::WAY, 7.)] {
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
        let (mx, my, _, mh) = self.map_rect();
        let mw = self.strip_width();
        let mut out: Vec<Button> = Vec::new();
        let add = |out: &mut Vec<Button>, w: f64, label: String, action| {
            let x = out.last().map_or(mx + 6., |b| b.x + b.w + 5.);
            out.push(Button {
                x,
                y: my + mh + bars::BAR + 6.,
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
            add(&mut out, 87., label, Action::Watch(Key::Speed(speed)));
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
            (mw - 6. - 77. - 89. - (out.last().map_or(0., |b| b.x + b.w + 5. - mx))).max(146.);
        let wide = (width(&follow, style::TYPE_SMALL) + 22.).clamp(146., room);
        add(&mut out, wide, follow, Action::Watch(Key::Follow));
        add(&mut out, 72., "Film [H]".into(), Action::Watch(Key::Film));
        add(&mut out, 76., "Turn [G]".into(), Action::Watch(Key::GoTo));
        out
    }

    /// Well inside the map's window, clear of the head line.
    pub(in crate::client) fn comfortably_in_view(&self, at: (u16, u16), loose: bool) -> bool {
        let (map, (x, y)) = engine::several_maps::split(at);
        if map != self.map_shown {
            return false;
        }
        let Some(v) = self.view() else { return true };
        let (mx, my, mut mw, mh) = self.map_rect();
        if self.filming() {
            mw = self.film_width();
        }
        let px = self.pan.0 + f64::from(x) * 32. * self.zoom;
        let py = self.pan.1 + f64::from(y) * 16. * self.zoom;
        let (across, down) = if loose {
            (
                mx + mw * 0.08..mx + mw * 0.92,
                my + mh * 0.18..my + mh * 0.82,
            )
        } else {
            (
                mx + mw * 0.22..mx + mw * 0.78,
                my + mh * 0.24..my + mh * 0.72,
            )
        };
        down.contains(&py)
            && (self.copies(&v.observation, px).into_iter()).any(|px| across.contains(&px))
    }
}
