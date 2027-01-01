//! The city's figures as rows of icons, in the order of the original's own rows (`0x4df300..0x4e0d20`, static): food, what is
//! eaten and what is left or lacking; trade and corruption; tax, luxury and science; shields for units, waste and what is
//! left. Its words are those of `Labels.txt` (64 to 75). And where each figure comes from, when the pointer rests on it.
use super::style;
use super::*;
use engine::city_sources::{CitySources, Parts, Why};

/// Drawn size of an icon: the original's 14x14 cells.
const ICON: f64 = 14.;
/// The room for the icons and their words in the panel, and the step from one row to the next.
const INSET: f64 = 10.;
const FIRST: f64 = 32.;
pub(super) const ROW: f64 = 37.;
/// The dark ground of each row, after the bars of `City.gif`.
fn grounds() -> [&'static str; 4] {
    [
        style::sum_food(),
        style::sum_trade(),
        style::sum_tax(),
        style::sum_shields(),
    ]
}

/// So many icons at one place of a row.
struct Group {
    sprite: &'static str,
    count: i32,
    /// Where the group stands: 0 at the left, 1 in the middle, 2 at the right.
    side: u8,
}

/// A place on the stage: left, top, width and height.
type Place = (f64, f64, f64, f64);
/// The words over a row of icons, each with whether it is bad news, and the icons.
type IconRow = (Vec<(String, bool)>, Vec<Group>);

/// The step between icons so that all of a row have room, whole ones for as long as they fit (`0x51b770`).
fn step_for(room: f64, count: i32) -> f64 {
    let full = ICON + 1.;
    match count {
        ..=1 => full,
        n => ((room - ICON) / f64::from(n - 1)).clamp(0.5, full),
    }
}

fn icons_draw(draws: &mut Vec<Draw>, (x, y, w): (f64, f64, f64), groups: &[Group]) {
    let shown = || groups.iter().filter(|g| g.count > 0);
    let all: i32 = shown().map(|g| g.count).sum();
    let gaps = 12. * (shown().count().max(1) - 1) as f64;
    // Each group ends with a whole icon.
    let ends = ICON * shown().count().max(1) as f64;
    let between = all - shown().count() as i32;
    let step = match between {
        ..=0 => ICON + 1.,
        n => ((w - gaps - ends) / f64::from(n)).clamp(0.5, ICON + 1.),
    };
    let wide = |g: &Group| ICON + step * f64::from(g.count - 1);
    let mut left = x;
    for g in shown() {
        let start = match g.side {
            0 => left,
            2 => x + w - wide(g),
            _ => {
                let after: f64 = shown().filter(|o| o.side > g.side).map(wide).sum();
                let most = x + w - after - if after > 0. { 12. } else { 0. } - wide(g);
                (x + (w - wide(g)) / 2.).clamp(left, most.max(left))
            }
        };
        for i in 0..g.count {
            draws.push(Draw::Sprite {
                x: start + step * f64::from(i),
                y,
                w: ICON,
                h: ICON,
                sprite: g.sprite.into(),
            });
        }
        left = start + wide(g) + 12.;
    }
}

/// A box filled with icons, `columns` to a line, as the original's food (`0x4e281d..0x4e2a2b`, static: a column for each
/// citizen and one more, and as many lines as the Rules have rows).
pub(super) fn box_draw(
    draws: &mut Vec<Draw>,
    (x, y, w, h): Place,
    (columns, lines): (i32, i32),
    filled: i32,
    sprite: &str,
) {
    draws.push(rect(x, y, w, h, style::gold_dim()));
    draws.push(rect(x + 1., y + 1., w - 2., h - 2., style::inset()));
    let (columns, lines) = (columns.max(1), lines.max(1));
    let (x, y, w, h) = (x + 4., y + 3., w - 8., h - 6.);
    let across = step_for(w, columns);
    let size = ICON.min(h);
    let down = match lines {
        1 => 0.,
        n => ((h - size) / f64::from(n - 1)).min(size + 1.),
    };
    for i in 0..filled.clamp(0, columns * lines) {
        draws.push(Draw::Sprite {
            x: x + across * f64::from(i % columns),
            y: (y + down * f64::from(i / columns)).round(),
            w: ICON,
            h: size,
            sprite: sprite.into(),
        });
    }
}

/// Lines, columns and how many shields an icon stands for, of a box for `cost` shields.
pub(super) fn shield_box(cost: i32) -> (i32, i32, i32) {
    const LINES: i32 = 5;
    const MOST: i32 = 250;
    let each = (cost + MOST - 1).max(1) / MOST;
    let icons = (cost + each - 1) / each;
    ((icons + LINES - 1) / LINES, LINES, each)
}

/// "+4" and "−3", with a true minus sign, as wide as the plus.
fn signed(n: i32) -> String {
    match n {
        ..0 => format!("−{}", n.unsigned_abs()),
        n => format!("+{n}"),
    }
}

fn many(n: i32, one: &str, more: &str) -> String {
    match n {
        1 => format!("1 {one}"),
        n => format!("{n} {more}"),
    }
}

impl Client {
    /// What the original writes at a figure, by the label's number.
    fn word(&self, label: usize, ours: &str) -> String {
        self.label(label, ours).trim().to_string()
    }

    pub(super) fn sources(&self) -> Option<CitySources> {
        self.loaded.as_ref()?.session.city_sources(self.city?)
    }

    /// The four rows in their panel, and below them the citizens' mood and what the buildings cost.
    pub(super) fn rows_draw(
        &self,
        draws: &mut Vec<Draw>,
        v: &HumanView,
        economy: &engine::player::CityEconomyView,
        sources: &CitySources,
    ) {
        let (px, py, pw, _) = city::RESOURCES;
        let (x, w) = (px + INSET, pw - 2. * INSET);
        let part = |parts: &Parts, why: &dyn Fn(&Why) -> bool| CitySources::part(parts, why);
        let eaten = -part(&sources.food, &|w| {
            matches!(w, Why::Citizens(_) | Why::Settlers(_))
        });
        let surplus = economy.food_surplus;
        let corruption = -part(&sources.trade, &|w| matches!(w, Why::Corruption { .. }));
        let trade = CitySources::sum(&sources.trade);
        let support = -part(&sources.shields, &|w| matches!(w, Why::Support(_)));
        let waste = -part(&sources.shields, &|w| matches!(w, Why::Waste { .. }));
        let net = economy.net_shields;
        let finance = economy.finance;
        let group = |sprite, count, side| Group {
            sprite,
            count,
            side,
        };
        let rates = v.rates.as_ref().map(|r| [r.tax, r.luxury, r.science]);
        let share = |word: String, rate: Option<u8>, n: i32| match rate {
            Some(rate) => format!("{word} {}%: {n}", u32::from(rate) * 10),
            None => format!("{word}: {n}"),
        };
        let rows: [IconRow; 4] = [
            (
                vec![
                    (
                        format!("{} {}", self.word(0x40, "Food"), surplus + eaten),
                        false,
                    ),
                    match surplus {
                        ..0 => (format!("{}: {}", self.word(0x4a, "Hunger"), -surplus), true),
                        n => (format!("{}: {n}", self.word(0x41, "Surplus")), false),
                    },
                ],
                vec![
                    group("sum-food", eaten.min(surplus + eaten), 0),
                    group("sum-food", surplus, 2),
                    group("sum-hunger", -surplus, 2),
                ],
            ),
            (
                vec![
                    (format!("{} {trade}", self.word(0x45, "Trade")), false),
                    (
                        format!("{}: {corruption}", self.word(0x46, "Corruption")),
                        false,
                    ),
                ],
                vec![
                    group("sum-trade", trade, 0),
                    group("sum-corruption", corruption, 2),
                ],
            ),
            (
                vec![
                    (
                        share(self.word(0x47, "Tax"), rates.map(|r| r[0]), finance.taxes),
                        false,
                    ),
                    (
                        share(
                            self.word(0x48, "Lux"),
                            rates.map(|r| r[1]),
                            finance.luxuries,
                        ),
                        false,
                    ),
                    (
                        share(self.word(0x49, "Sci"), rates.map(|r| r[2]), finance.science),
                        false,
                    ),
                ],
                vec![
                    group("sum-tax", finance.taxes, 0),
                    group("sum-luxury", finance.luxuries, 1),
                    group("sum-science", finance.science, 2),
                ],
            ),
            (
                vec![
                    (format!("{}: {support}", self.word(0xcc, "Support")), false),
                    (format!("{}: {waste}", self.word(0x43, "Waste")), false),
                    match net {
                        ..0 => (format!("{}: {}", self.word(0x4b, "Shortage"), -net), true),
                        n => (format!("{}: {n}", self.word(0x44, "Production")), false),
                    },
                ],
                vec![
                    group("sum-shield", support, 0),
                    group("sum-shortage", waste, 1),
                    group("sum-shield", net, 2),
                    group("sum-shortage", -net, 2),
                ],
            ),
        ];
        for (i, (words, groups)) in rows.iter().enumerate() {
            let y = py + FIRST + ROW * i as f64;
            draws.push(rect(x - 4., y + 15., w + 8., ICON + 4., grounds()[i]));
            let third = w / 3.;
            for (k, (words, bad)) in words.iter().enumerate() {
                let words = ledger::cut(words, style::TYPE_SMALL, third - 8.);
                let wide = ledger::width(&words, style::TYPE_SMALL);
                // The last at the right edge, one between them in the middle.
                let at = if k == 0 {
                    x
                } else if k + 1 == rows[i].0.len() {
                    x + w - wide
                } else {
                    x + (w - wide) / 2.
                };
                let color = if *bad {
                    style::warn()
                } else {
                    style::text_bright()
                };
                draws.push(text(at.round(), y, &words, style::TYPE_SMALL, color));
            }
            icons_draw(draws, (x, y + 17., w), groups);
        }
        let y = py + FIRST + ROW * 4. + 1.;
        let mood = format!("Happy {} · unhappy {}", economy.happy, economy.unhappy);
        draws.push(text(x, y, &mood, style::TYPE_SMALL, style::text_dim()));
        let upkeep = format!("Upkeep {} gold", economy.upkeep);
        let at = x + w - ledger::width(&upkeep, style::TYPE_SMALL);
        draws.push(text(
            at.round(),
            y,
            &upkeep,
            style::TYPE_SMALL,
            style::text_dim(),
        ));
    }

    /// One part of a figure in a sentence.
    fn why_words(&self, why: &Why) -> String {
        let names = |ids: &[u8]| {
            let names = ids.iter().map(|&id| self.item_name(-(id as i8)));
            names.collect::<Vec<_>>().join(", ")
        };
        let far = |distance: i32, halved: bool| {
            let far = match distance {
                0 => "in the capital".to_string(),
                32.. => "no capital, or far from it".into(),
                n => format!("{n} squares from the capital"),
            };
            match halved {
                true => format!("{far}; halved by the Courthouse or Palace"),
                false => far,
            }
        };
        match why {
            Why::Squares => "from the squares that are worked".into(),
            Why::Routes => "trade routes".into(),
            Why::Citizens(n) => format!("eaten by {}", many(*n, "citizen", "citizens")),
            Why::Settlers(n) => format!("eaten by {} of settlers", many(*n, "unit", "units")),
            Why::Corruption { distance, halved } => {
                format!("corruption: {}", far(*distance, *halved))
            }
            Why::Waste { distance, halved } => format!("waste: {}", far(*distance, *halved)),
            Why::Support(n) => format!("support of {}", many(*n, "unit", "units")),
            Why::Rate(n) => format!("{}% of the trade", n * 10),
            Why::Specialists(n) => many(*n, "specialist", "specialists"),
            Why::Buildings(ids) => names(ids),
            Why::Tithes => "tithes".into(),
            Why::Government => "lost under this government".into(),
            Why::Capitalization => "shields turned into gold".into(),
            Why::Scripts => "by the scenario".into(),
        }
    }

    /// "Food: +4" and below it what makes it up, one line for each part.
    fn source_lines(&self, title: &str, parts: &Parts) -> Vec<String> {
        let sum = CitySources::sum(parts);
        let mut lines = vec![format!("{title}: {sum}")];
        let line = |(why, n): &(Why, i32)| format!("{}  {}", signed(*n), self.why_words(why));
        lines.extend(parts.iter().map(line));
        if parts.is_empty() {
            lines.push("Nothing comes in.".into());
        }
        lines
    }

    /// Where each figure of the open city comes from.
    pub(super) fn city_tips(&self, v: &HumanView) -> Vec<Tip> {
        if self.modal.is_some() || self.menu.is_some() {
            return Vec::new();
        }
        let Some(city) = self.city else {
            return Vec::new();
        };
        let slot = city.slot;
        let economy = v.observation.city_economy.iter().find(|e| e.index == slot);
        let (Some(s), Some(economy)) = (self.sources(), economy) else {
            return Vec::new();
        };
        let (px, py, pw, _) = city::RESOURCES;
        let (x, w) = (px + INSET, pw - 2. * INSET);
        let mut areas: Vec<(Place, Vec<String>)> = Vec::new();
        let row = |i: usize| py + FIRST + ROW * i as f64;
        let food = self.source_lines("Food left over", &s.food);
        areas.push(((x, row(0), w, ROW - 1.), food));
        let trade = self.source_lines("Trade", &s.trade);
        areas.push(((x, row(1), w, ROW - 1.), trade));
        let third = w / 3.;
        for (i, (title, parts)) in [
            ("Gold from taxes", &s.taxes),
            ("Luxuries", &s.luxuries),
            ("Science", &s.science),
        ]
        .into_iter()
        .enumerate()
        {
            let area = (x + third * i as f64, row(2), third, ROW - 1.);
            areas.push((area, self.source_lines(title, parts)));
        }
        let shields = self.source_lines("Shields for production", &s.shields);
        areas.push(((x, row(3), w, ROW - 1.), shields));
        let info = v.city_info.iter().find(|d| d.index == slot);
        if let Some(info) = info {
            let mood = self.mood_lines(info);
            areas.push(((x, row(4), w / 2., 16.), mood.clone()));
            let (sx, sy, sw, sh) = city::STRIP;
            areas.push(((sx, sy, sw, sh), mood));
        }
        let mut upkeep = vec![format!("Upkeep of the buildings: {} gold", economy.upkeep)];
        let cost = |&(id, n): &(u8, i32)| format!("{n}  {}", self.item_name(-(id as i8)));
        // Two or three to a line, so that a large city's have room.
        let costs: Vec<String> = s.upkeep.iter().map(cost).collect();
        let per_line = costs.len().div_ceil(12).max(1);
        upkeep.extend(costs.chunks(per_line).map(|c| c.join(" · ")));
        areas.push(((x + w / 2., row(4), w / 2., 16.), upkeep));
        let dx = self.dx();
        let tip = |((x, y, w, h), lines): (Place, Vec<String>)| Tip {
            x: x + dx,
            y,
            hw: w / 2.,
            hh: h / 2.,
            diamond: false,
            brief: false,
            draws: tip_beside((x + dx, y, w, h), self.stage_w, &lines),
            route: None,
        };
        areas.into_iter().map(tip).collect()
    }

    /// How the mood comes about, step by step.
    fn mood_lines(&self, info: &engine::city_info::CityInfo) -> Vec<String> {
        let steps = [
            "to begin with",
            "after luxuries",
            "after buildings",
            "after military units",
            "after wonders",
        ];
        let line = |(i, (step, h)): (usize, (&str, &engine::happiness::Happiness))| {
            let same = i > 0 && info.happiness[i - 1] == *h;
            (!same).then(|| format!("{} happy, {} unhappy  {step}", h.happy, h.unhappy))
        };
        let steps = steps.into_iter().zip(&info.happiness).enumerate();
        std::iter::once("The mood of the citizens".to_string())
            .chain(steps.filter_map(line))
            .collect()
    }
}

/// A box of lines below its place, or above it, and whole on the stage.
fn tip_beside((x, y, w, h): Place, stage: f64, lines: &[String]) -> Vec<Draw> {
    const LINE: f64 = 17.;
    let size = style::TYPE_SMALL;
    let widest = lines.iter().map(|l| ledger::width(l, size));
    let wide = widest.fold(0., f64::max).ceil() + 16.;
    let tall = lines.len() as f64 * LINE + 11.;
    let left = (x + (w - wide) / 2.).min(stage - wide - 8.).max(8.);
    let top = match y + h + 4. + tall {
        end if end <= f64::from(HEIGHT) - 6. => y + h + 4.,
        _ => (y - tall - 4.).max(chrome::MENU_H + 4.),
    };
    let mut draws = vec![
        rect(left - 1., top - 1., wide + 2., tall + 2., style::gold()),
        rect(left, top, wide, tall, style::tip()),
    ];
    for (i, line) in lines.iter().enumerate() {
        let color = if i == 0 {
            style::text_bright()
        } else {
            style::text()
        };
        let y = top + 5. + LINE * i as f64;
        draws.push(text(left + 8., y, line, size, color));
    }
    draws
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn icons_stay_in_their_row_however_many() {
        for (a, b, c) in [(3, 0, 2), (0, 0, 0), (40, 12, 60), (300, 5, 200), (1, 1, 1)] {
            let group = |count, side| Group {
                sprite: "sum-food",
                count,
                side,
            };
            let mut draws = Vec::new();
            icons_draw(
                &mut draws,
                (10., 0., 600.),
                &[group(a, 0), group(b, 1), group(c, 2)],
            );
            assert_eq!(draws.len() as i32, a + b + c);
            let xs: Vec<f64> = draws
                .iter()
                .filter_map(|d| match d {
                    Draw::Sprite { x, .. } => Some(*x),
                    _ => None,
                })
                .collect();
            assert!(xs
                .iter()
                .all(|x| (10. ..=610. - ICON + 0.01).contains(&(x + 0.005))));
            // One group after the other, in their order.
            assert!(xs.is_sorted(), "{xs:?}");
        }
    }

    #[test]
    fn a_box_holds_all_shields_of_any_cost() {
        for cost in [1, 10, 40, 250, 251, 600, 990] {
            let (columns, lines, each) = shield_box(cost);
            assert!(columns * lines * each >= cost, "{cost}");
            assert!(columns <= 50);
        }
        assert_eq!(shield_box(40), (8, 5, 1));
    }
}
