//! What an attack is likely to come to (owner, 2026-12-31: as in later games of the series; the original has nothing like
//! it). With an own unit selected the panel stands beside an enemy's square on which the pointer rests or to which the keys
//! go, and in the box before a tired unit attacks. The figures are the engine's ([`engine::forecast`]), which tells no
//! more than the person can see.

use super::*;
use engine::forecast::{Contender, Forecast, Modifier, Odds, Why};

const WIDE: f64 = 320.;
const PAD: f64 = 12.;
const LINE: f64 = 18.;
const HEAD: f64 = 32.;
const BAR: (f64, f64) = (11., 58.);

/// The verdict in words and its colour.
fn verdict(chance: f64) -> (&'static str, &'static str) {
    match chance {
        c if c >= 0.95 => ("Victory is almost certain", style::better()),
        c if c >= 0.65 => ("Victory is likely", style::better()),
        c if c >= 0.45 => ("It can go either way", style::gold()),
        c if c >= 0.2 => ("Defeat is likely", style::worse()),
        _ => ("Defeat is almost certain", style::worse()),
    }
}

/// Under one chance in ten.
pub(super) fn hopeless(f: &Forecast) -> bool {
    matches!(f, Forecast::Known(o) if o.chance < 0.1)
}

/// No figure says that something is certain which is not.
fn in_per_cent(chance: f64) -> String {
    match (chance * 100.).round() {
        n if n >= 100. && chance < 1. => "over 99 %".into(),
        n if n <= 0. && chance > 0. => "under 1 %".into(),
        n => format!("{n} %"),
    }
}

fn name_of(why: Why) -> &'static str {
    match why {
        Why::Veteran => "veteran",
        Why::Paradropped => "dropped this turn",
        Why::Tired => "tired",
        Why::Partisans => "Partisans against the unarmed",
        Why::Barbarians => "barbarians",
        Why::GreatWall => "Great Wall",
        Why::Surprise => "surprise",
        Why::Difficulty => "level of the game",
        Why::Terrain => "terrain",
        Why::River => "river",
        Why::Fortified => "fortified",
        Why::Fortress => "fortress",
        Why::Walls => "city walls",
        Why::Interception => "interception",
        Why::Helicopter => "helicopter hunted",
        Why::Pikemen => "pikes against horse",
        Why::Aegis => "AEGIS",
        Why::CoastalFortress => "Coastal Fortress",
        Why::Sam => "SAM battery",
        Why::Sdi => "SDI Defense",
    }
}

pub(super) fn signed(m: &Modifier) -> String {
    let n = m.percent();
    let sign = if n < 0 { "−" } else { "+" };
    format!("{sign}{} % {}", n.abs(), name_of(m.why))
}

fn line(draws: &mut Vec<Draw>, x: f64, y: f64, w: f64, size: u32, part: Part) {
    draws.push(Draw::Words {
        x,
        y,
        w,
        size,
        edge: false,
        parts: vec![part],
    });
}

/// How high the panel's content is.
pub(super) fn height(f: &Forecast) -> f64 {
    match f {
        Forecast::Unknown => HEAD + LINE + PAD,
        Forecast::Known(o) => {
            let rows = o.modifiers.attack.len().max(o.modifiers.defense.len());
            let below = 1 + foot(o).len();
            HEAD + BAR.1 + 10. + LINE * (rows + below) as f64 + PAD
        }
    }
}

/// The verdict in one line, for a proposal's card ([`super::together`]).
pub(super) fn in_a_line(f: &Forecast) -> (String, &'static str) {
    match f {
        Forecast::Unknown => ("The defender is unknown".into(), style::warn()),
        Forecast::Known(o) => {
            let (words, color) = verdict(o.chance);
            (format!("{}: {words}", in_per_cent(o.chance)), color)
        }
    }
}

/// What stands below the figures of both.
fn foot(o: &Odds) -> Vec<String> {
    let mut out = Vec::new();
    if let Some(chance) = o.if_fortified {
        let figure = match in_per_cent(chance) {
            few if few.starts_with("under") => format!("Only {few}"),
            most => most.replace("over", "Over"),
        };
        out.push(format!("{figure} if it is fortified, which we cannot see."));
    }
    if o.stack > 0 {
        let units = if o.stack == 1 { "unit" } else { "units" };
        out.push(format!(
            "With it would fall the whole stack: {} more {units}.",
            o.stack
        ));
    }
    if o.scripts {
        out.push("The scenario's own rules may decide otherwise.".into());
    }
    out
}

impl Client {
    /// The panel for an attack of the selected unit on `at`.
    pub(super) fn forecast(&self, at: (u16, u16)) -> Option<Forecast> {
        if !self.options.battle_odds || self.watching() {
            return None;
        }
        let unit = self.active?;
        let session = &self.loaded.as_ref()?.session;
        (session.phase() == Phase::Human).then_some(())?;
        session.preview_battle(unit, self.there(at))
    }

    /// The panel's content at (`x`, `y`), so wide.
    pub(super) fn forecast_draw(
        &self,
        draws: &mut Vec<Draw>,
        f: &Forecast,
        (x, y, w): (f64, f64, f64),
    ) {
        let room = w - 2. * PAD;
        let left = x + PAD;
        let o = match f {
            Forecast::Unknown => {
                let head = Part::new("The defender is unknown", style::text_bright());
                line(draws, left, y + 8., room, style::TYPE_TITLE, head);
                let words = "Nobody can tell from outside who stands in the city.";
                let words = Part::new(words, style::text());
                line(draws, left, y + HEAD, room, style::TYPE_SMALL, words);
                return;
            }
            Forecast::Known(o) => o,
        };
        let (words, shade) = verdict(o.chance);
        let figure = in_per_cent(o.chance);
        let wide = style::letters_width(&figure, style::TYPE_TITLE) * 1.1;
        let bold = |words: &str, color: &str| Part {
            bold: true,
            ..Part::new(words, color)
        };
        let size = style::TYPE_TITLE;
        line(
            draws,
            left,
            y + 8.,
            room - wide - 8.,
            size,
            bold(words, shade),
        );
        line(
            draws,
            x + w - PAD - wide,
            y + 8.,
            wide,
            size,
            bold(&figure, shade),
        );
        let half = (room - 10.) / 2.;
        let top = y + HEAD;
        for (i, (who, keeps, modifiers)) in [
            (&o.attacker, o.chance >= 0.5, &o.modifiers.attack),
            (&o.defender, o.chance < 0.5, &o.modifiers.defense),
        ]
        .into_iter()
        .enumerate()
        {
            let x = left + i as f64 * (half + 10.);
            self.side_draw_odds(draws, who, keeps, (x, top, half));
            for (n, m) in modifiers.iter().enumerate() {
                // What helps the person is green, on either side.
                let good = (m.after > m.before) == (i == 0);
                let y = top + BAR.1 + 6. + n as f64 * LINE;
                let words = Part::new(
                    signed(m),
                    if good {
                        style::better()
                    } else {
                        style::worse()
                    },
                );
                line(draws, x, y, half, style::TYPE_SMALL, words);
            }
        }
        let rows = o.modifiers.attack.len().max(o.modifiers.defense.len());
        let mut y = top + BAR.1 + 10. + LINE * rows as f64;
        let keeps = |c: &Contender| c.keeps.round().max(1.);
        let ends = format!(
            "Left on the average: {} hit points if we win, {} if they do.",
            keeps(&o.attacker),
            keeps(&o.defender)
        );
        for words in std::iter::once(ends).chain(foot(o)) {
            let words = Part::new(words, style::text_dim());
            line(draws, left, y, room, style::TYPE_SMALL, words);
            y += LINE;
        }
    }

    /// One of the two: its health before, what is likely left of it, its name and strength.
    fn side_draw_odds(
        &self,
        draws: &mut Vec<Draw>,
        who: &Contender,
        wins: bool,
        (x, y, w): (f64, f64, f64),
    ) {
        let share = |points: f64| (points / f64::from(who.hit_points.max(1))).clamp(0., 1.);
        let (bw, bh) = BAR;
        draws.push(rect(x, y, bw, bh, style::inset()));
        let inner = bh - 2.;
        let now = inner * share(f64::from(who.now));
        draws.push(rect(
            x + 1.,
            y + 1. + inner - now,
            bw - 2.,
            now,
            style::loss(),
        ));
        let kept = if wins { inner * share(who.keeps) } else { 0. };
        draws.push(rect(
            x + 1.,
            y + 1. + inner - kept,
            bw - 2.,
            kept,
            style::move_ok(),
        ));
        let (x, w) = (x + bw + 7., w - bw - 7.);
        let own = self
            .whole_view()
            .is_some_and(|v| v.observation.civ == who.owner);
        let of = match own {
            true => "our".to_string(),
            false => self.civ_words(who.owner).1,
        };
        let name = self.item_name(who.kind as i8);
        let of = Part::new(of, style::text_dim());
        line(draws, x, y - 2., w, style::TYPE_SMALL, of);
        let name = Part {
            bold: true,
            ..Part::new(name, style::text_bright())
        };
        line(draws, x, y + 12., w, style::TYPE_BODY, name);
        // The Rules' own figures: a strength is kept in eighths of them.
        let strength = f64::from(who.strength) / 8.;
        let words = Part::new(format!("strength {strength:.1}"), style::text());
        line(draws, x, y + 30., w, style::TYPE_SMALL, words);
        let points = format!(
            "{} of {} HP, power {}",
            who.now, who.hit_points, who.firepower
        );
        let points = Part::new(points, style::text());
        line(draws, x, y + 45., w, style::TYPE_SMALL, points);
    }

    /// A place of this size near two squares and over neither: left and top.
    pub(super) fn beside(
        &self,
        from: (u16, u16),
        to: (u16, u16),
        (w, h): (f64, f64),
    ) -> (f64, f64) {
        let z = self.zoom;
        let b = self.middle(to);
        let down = f64::from(engine::several_maps::split(from).1 .1)
            - f64::from(engine::several_maps::split(to).1 .1);
        let a = (b.0 + self.across(from, to) * 32. * z, b.1 + down * 16. * z);
        let (mx, my, mw, mh) = self.map_rect();
        // Both units with their shields.
        let (left, right) = (a.0.min(b.0) - 34. * z, a.0.max(b.0) + 34. * z);
        let (top, bottom) = (a.1.min(b.1) - 50. * z, a.1.max(b.1) + 18. * z);
        let (cx, cy) = ((left + right) / 2. - w / 2., (top + bottom) / 2. - h / 2.);
        let places = |(mx, my, mw, mh): (f64, f64, f64, f64)| {
            let within = |x: f64, y: f64| {
                (
                    x.clamp(mx + 6., (mx + mw - w - 6.).max(mx + 6.)),
                    y.clamp(my + 6., (my + mh - h - 6.).max(my + 6.)),
                )
            };
            [
                within(right + 8., cy),
                within(left - 8. - w, cy),
                within(cx, bottom + 8.),
                within(cx, top - 8. - h),
            ]
        };
        let covers = |&(x, y): &(f64, f64)| {
            let across = (x + w).min(right) - x.max(left);
            let down = (y + h).min(bottom) - y.max(top);
            across.max(0.) * down.max(0.)
        };
        let least = |places: [(f64, f64); 4]| {
            let mut places = places.into_iter();
            let first = places.next().unwrap_or((mx, my));
            places.fold(first, |a, b| if covers(&b) < covers(&a) { b } else { a })
        };
        let on_the_map = least(places((mx, my, mw, mh)));
        if covers(&on_the_map) <= 0. {
            return on_the_map;
        }
        // Where the map is too small for that, over the bars around it rather than over the two.
        let top = chrome::MENU_H;
        least(places((0., top, self.stage_w, 768. - top)))
    }

    /// The panel alone, near the square `at`.
    fn forecast_panel(&self, v: &HumanView, at: (u16, u16), f: &Forecast) -> Vec<Draw> {
        let own = self.active.and_then(|a| {
            let u = v.observation.units.iter().find(|u| u.index == a.slot)?;
            Some((u.x, u.y))
        });
        let h = height(f);
        let (x, y) = self.beside(own.unwrap_or(at), at, (WIDE, h));
        let mut draws = vec![
            rect(x - 2., y - 2., WIDE + 4., h + 4., style::gold_dim()),
            rect(x, y, WIDE, h, style::tip()),
        ];
        self.forecast_draw(&mut draws, f, (x, y, WIDE));
        draws
    }

    /// The squares that the selected unit could attack, each with its panel.
    pub(super) fn forecast_tips(&self, v: &HumanView) -> Vec<Tip> {
        let mut tips = Vec::new();
        let shown = self.modal.is_none() && !self.city_open && self.menu.is_none();
        let Some(active) = self.active.filter(|_| shown && self.options.battle_odds) else {
            return tips;
        };
        let units = &v.observation.units;
        let Some(own) = units.iter().find(|u| u.index == active.slot) else {
            return tips;
        };
        let foe = |at: (u16, u16)| {
            units
                .iter()
                .any(|u| (u.x, u.y) == at && u.owner != own.owner)
                || (v.observation.cities.iter()).any(|c| (c.x, c.y) == at && c.owner != own.owner)
        };
        let wide = i32::from(v.observation.w2);
        for (dx, dy) in [
            (0, -2),
            (1, -1),
            (2, 0),
            (1, 1),
            (0, 2),
            (-1, 1),
            (-2, 0),
            (-1, -1),
        ] {
            let (mut x, y) = (i32::from(own.x) + dx, i32::from(own.y) + dy);
            if v.observation.wraps {
                x = x.rem_euclid(wide);
            }
            let (Ok(x), Ok(y)) = (u16::try_from(x), u16::try_from(y)) else {
                continue;
            };
            let at = (x, y);
            let (px, py) = self.middle(at);
            if !foe(at) || !self.in_view(px, py) {
                continue;
            }
            let Some(f) = self.forecast(at) else {
                continue;
            };
            let z = self.zoom;
            let draws = self.forecast_panel(v, at, &f);
            let area = |x, y, hw, hh, diamond, draws| Tip {
                brief: false,
                x,
                y,
                hw,
                hh,
                diamond,
                draws,
                route: None,
            };
            let (sx, sy) = (px - 18. * z, py - 44. * z);
            tips.push(area(sx, sy, 18. * z, 22. * z, false, draws.clone()));
            tips.push(area(px, py, 32. * z, 16. * z, true, draws));
        }
        tips
    }

    /// The panel for the square to which the keys have gone.
    pub(super) fn forecast_at_the_cursor(&self, draws: &mut Vec<Draw>, v: &HumanView) {
        let shown = !self.moving && self.modal.is_none() && !self.city_open;
        let Some(at) = self.inspect.filter(|_| shown && self.staging().is_none()) else {
            return;
        };
        if let Some(f) = self.forecast(at) {
            draws.extend(self.forecast_panel(v, at, &f));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_words_fit_the_chance() {
        assert_eq!(in_per_cent(0.734), "73 %");
        assert_eq!(in_per_cent(0.9999), "over 99 %");
        assert_eq!(in_per_cent(0.0001), "under 1 %");
        assert_eq!(
            (in_per_cent(1.), in_per_cent(0.)),
            ("100 %".into(), "0 %".into())
        );
        assert_eq!(verdict(0.7).0, "Victory is likely");
        assert_eq!(verdict(0.3).0, "Defeat is likely");
        let m = Modifier {
            why: Why::Terrain,
            before: 16,
            after: 24,
        };
        assert_eq!(signed(&m), "+50 % terrain");
        let less = Modifier { after: 8, ..m };
        assert_eq!(signed(&less), "−50 % terrain");
    }

    #[test]
    fn a_line_begins_with_a_large_letter() {
        let side = Contender {
            slot: 0,
            kind: 5,
            owner: 1,
            strength: 16,
            firepower: 1,
            hit_points: 10,
            now: 10,
            keeps: 4.,
        };
        for (chance, says) in [
            (0.001, "Only under 1 % if"),
            (0.999, "Over 99 % if"),
            (0.4, "40 % if"),
        ] {
            let odds = Odds {
                attacker: side.clone(),
                defender: side.clone(),
                modifiers: Default::default(),
                chance: 0.5,
                if_fortified: Some(chance),
                stack: 0,
                scripts: false,
            };
            assert!(foot(&odds)[0].starts_with(says), "{:?}", foot(&odds));
        }
    }
}
