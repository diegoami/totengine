//! City information is presentation state; inspecting it never issues an order.
use super::style;
use super::*;
use engine::{
    city_info::{CityImprovementInfo, CityInfo, CityUnitInfo},
    happiness::Happiness,
    human::CityRoute,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum CityPanel {
    Info,
    Support,
    Improvements,
    Happy,
}
impl CityPanel {
    pub(super) fn label(self) -> &'static str {
        match self {
            Self::Info => "Info",
            Self::Support => "Support",
            Self::Improvements => "Improvements",
            Self::Happy => "Happy",
        }
    }
}
/// Presentation order of a city panel list (#284). `Listed` is the engine's
/// order; numeric orders put the largest first; ties keep the listed order.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum CitySort {
    Listed,
    Name,
    Shields,
    Food,
    Upkeep,
}
impl CitySort {
    fn label(self) -> &'static str {
        match self {
            Self::Listed => "Sort: listed",
            Self::Name => "Sort: name",
            Self::Shields => "Sort: shields",
            Self::Food => "Sort: food",
            Self::Upkeep => "Sort: upkeep",
        }
    }
    /// The orders a panel offers; panels without a list offer none.
    pub(super) fn cycle(panel: CityPanel) -> &'static [CitySort] {
        match panel {
            CityPanel::Info => &[Self::Listed, Self::Name],
            CityPanel::Support => &[Self::Listed, Self::Name, Self::Shields, Self::Food],
            CityPanel::Improvements => &[Self::Listed, Self::Name, Self::Upkeep],
            CityPanel::Happy => &[],
        }
    }
}
/// Height of a row of the lists, and what the pane keeps free at its foot for the keys that leaf through them.
const UNIT_ROW: f64 = 34.;
const IMPROVEMENT_ROW: f64 = 31.;
const FOOT: f64 = 34.;
/// Below the heading.
const HEAD: f64 = 36.;
/// What a building adds to the defence of the city's units (`engine::combat`, #815), short enough to stand beside
/// the Sell button. The original's battle gives nothing in the city of record 0 (`0x541836`, `0x5418d3`).
fn defence_words(city: usize, improvement: u8) -> Option<&'static str> {
    match improvement {
        _ if city == 0 => None,
        28 => Some("2x vs ships"),
        27 => Some("2x vs aircraft"),
        17 => Some("2x vs missiles"),
        _ => None,
    }
}
/// Left edge and first text row inside the floating information pane
/// (decision 0009, #439); headings and list rows hang off these.
fn pane() -> (f64, f64, f64, f64) {
    super::city::INFO_PANE
}
/// The original's `Supplies: A, (B), C` line (`0x4e5d1e`): a commodity a route already
/// carries (a negative byte) is bracketed. Broken after a comma so it fits the pane.
fn trade_lines(label: &str, goods: [i8; 3], names: &[&str], room: f64) -> Vec<String> {
    let mut lines = vec![format!("{label}:")];
    for (i, &value) in goods.iter().enumerate() {
        let name = names
            .get(usize::from(value.unsigned_abs()))
            .copied()
            .unwrap_or("?");
        let mut word = if value < 0 {
            format!("({name})")
        } else {
            name.to_string()
        };
        if i + 1 < goods.len() {
            word.push(',');
        }
        let last = lines.last_mut().expect("starts with the label");
        if ledger::width(&format!("{last} {word}"), style::TYPE_SMALL) <= room {
            last.push(' ');
            last.push_str(&word);
        } else {
            lines.push(format!("  {word}"));
        }
    }
    lines
}
/// The original's route row (`0x4e628c`): `Rom Dye: +3` with the trade icon, or, for a food
/// route, `Rom Food Supplies: -1` with the food icon.
fn route_line(route: &CityRoute, names: &[&str]) -> (String, &'static str) {
    match route.commodity {
        Some(good) => {
            let name = names.get(usize::from(good)).copied().unwrap_or("?");
            (
                format!("{} {}: +{}", route.partner, short(name, 14), route.arrows),
                "yield-trade",
            )
        }
        None => (format!("{} Food Supplies: -1", route.partner), "yield-food"),
    }
}
fn short(value: &str, max: usize) -> String {
    let mut chars = value.chars();
    let mut s = chars.by_ref().take(max).collect::<String>();
    if chars.next().is_some() {
        s.push('…');
    }
    s
}

impl Client {
    fn unit_name(&self, type_id: u8) -> String {
        self.item_name(type_id as i8)
    }
    /// The goods and routes of the Info pane, a line each, with the icon behind a route's.
    fn trade_words(&self, v: &HumanView, d: &CityInfo) -> Vec<(String, Option<&'static str>)> {
        let routes = v.city_routes.iter().find(|(slot, _)| *slot == d.index);
        let routes = routes.map_or(&[][..], |(_, routes)| routes);
        let names = self.loaded.as_ref();
        let names = names.map(|l| l.resources.rules.caravan_commodities());
        let names = names.unwrap_or_default();
        let room = pane().2 - 16.;
        let goods = d.trade.into_iter().flat_map(|t| {
            let mut lines = trade_lines("Supplies", t.supply, &names, room);
            lines.extend(trade_lines("Demands", t.demand, &names, room));
            lines
        });
        let routes = routes.iter().map(|route| {
            let (line, icon) = route_line(route, &names);
            (line, Some(icon))
        });
        goods.map(|line| (line, None)).chain(routes).collect()
    }
    /// Where the list of the open pane begins, the height of a row and how many it has room for.
    fn rows_of(&self, v: &HumanView, d: &CityInfo) -> (f64, f64, usize) {
        let (_, py, _, ph) = pane();
        let (start, row) = match self.city_panel {
            CityPanel::Info => {
                let above = self.trade_words(v, d).len() as f64;
                (py + HEAD + 16. * above + 24., UNIT_ROW)
            }
            CityPanel::Support => (py + HEAD + 22., UNIT_ROW),
            CityPanel::Improvements | CityPanel::Happy => (py + HEAD, IMPROVEMENT_ROW),
        };
        let rows = ((py + ph - FOOT - start) / row).floor();
        (start, row, rows.max(1.) as usize)
    }
    /// A unit list in the panel's current order.
    pub(super) fn sorted_units<'a>(&self, units: &'a [CityUnitInfo]) -> Vec<&'a CityUnitInfo> {
        let mut out: Vec<&CityUnitInfo> = units.iter().collect();
        match self.city_panel_sort {
            CitySort::Name => out.sort_by_cached_key(|u| self.unit_name(u.type_id).to_lowercase()),
            CitySort::Shields => out.sort_by_key(|u| std::cmp::Reverse(u.shields.unwrap_or(0))),
            CitySort::Food => out.sort_by_key(|u| std::cmp::Reverse(u.food.unwrap_or(0))),
            CitySort::Listed | CitySort::Upkeep => (),
        }
        out
    }
    /// Improvements and wonders in the panel's current order.
    pub(super) fn sorted_improvements<'a>(&self, d: &'a CityInfo) -> Vec<&'a CityImprovementInfo> {
        let mut out: Vec<&CityImprovementInfo> = d.improvements.iter().collect();
        match self.city_panel_sort {
            CitySort::Name => {
                out.sort_by_cached_key(|i| self.item_name(-(i.id as i8)).to_lowercase())
            }
            CitySort::Upkeep => out.sort_by_key(|i| std::cmp::Reverse(i.upkeep)),
            _ => (),
        }
        out
    }
    pub(super) fn city_panel_sort_next(&mut self) {
        let orders = CitySort::cycle(self.city_panel);
        if let Some(at) = orders.iter().position(|o| *o == self.city_panel_sort) {
            self.city_panel_sort = orders[(at + 1) % orders.len()];
        } else if let Some(first) = orders.first() {
            self.city_panel_sort = *first;
        }
        self.city_panel_page = 0;
    }
    pub(super) fn city_panel_pages(&self) -> usize {
        let Some(v) = self.view() else { return 1 };
        let Some(d) = self
            .city
            .and_then(|c| v.city_info.iter().find(|d| d.index == c.slot))
        else {
            return 1;
        };
        let rows = self.rows_of(&v, d).2;
        let count = match self.city_panel {
            CityPanel::Info => d.present.len(),
            CityPanel::Support => d.supported.len(),
            CityPanel::Improvements => d.improvements.len(),
            CityPanel::Happy => 0,
        };
        count.div_ceil(rows).max(1)
    }
    pub(super) fn city_panel_buttons(&self) -> Vec<Button> {
        let mut b = Vec::new();
        let (px, py, pw, ph) = pane();
        if !CitySort::cycle(self.city_panel).is_empty() {
            b.push(Button {
                x: px + pw - 114.,
                y: py + 6.,
                w: 106.,
                h: 22.,
                label: self.city_panel_sort.label().into(),
                action: Action::CityPanelSort,
            });
        }
        let pages = self.city_panel_pages();
        if pages > 1 {
            b.push(Button {
                x: px + 8.,
                y: py + ph - 31.,
                w: 100.,
                h: 26.,
                label: "Previous list".into(),
                action: Action::CityPanelPage(-1),
            });
            b.push(Button {
                x: px + 116.,
                y: py + ph - 31.,
                w: 100.,
                h: 26.,
                label: "Next list".into(),
                action: Action::CityPanelPage(1),
            });
        }
        // A unit row's popup (#561): the Support list and the units present.
        if matches!(self.city_panel, CityPanel::Support | CityPanel::Info) {
            if let (Some(city), Some(v)) = (self.city, self.view()) {
                if let Some(d) = v.city_info.iter().find(|d| d.index == city.slot) {
                    let (start, step, rows) = self.rows_of(&v, d);
                    let units = match self.city_panel {
                        CityPanel::Info => &d.present,
                        _ => &d.supported,
                    };
                    let page = self.city_panel_page.min(pages - 1);
                    for (row, u) in self
                        .sorted_units(units)
                        .into_iter()
                        .skip(page * rows)
                        .take(rows)
                        .enumerate()
                    {
                        let Some(&unit) = v.units.iter().find(|e| e.slot == u.slot) else {
                            continue;
                        };
                        b.push(Button {
                            x: px + pw - 62.,
                            y: start + step * row as f64 + 2.,
                            w: 54.,
                            h: 24.,
                            label: "Unit…".into(),
                            action: Action::CityUnit(unit),
                        });
                    }
                }
            }
        }
        if self.city_panel == CityPanel::Improvements {
            if let (Some(city), Some(v)) = (self.city, self.view()) {
                if let Some(d) = v.city_info.iter().find(|d| d.index == city.slot) {
                    let (start, step, rows) = self.rows_of(&v, d);
                    let page = self.city_panel_page.min(pages - 1);
                    for (row, item) in self
                        .sorted_improvements(d)
                        .into_iter()
                        .skip(page * rows)
                        .take(rows)
                        .enumerate()
                    {
                        let saleable = v
                            .city_production
                            .iter()
                            .find(|p| p.index == city.slot)
                            .is_some_and(|p| {
                                p.improvements
                                    .iter()
                                    .any(|(id, q)| *id == item.id && q.is_ok())
                            });
                        if saleable {
                            b.push(Button {
                                x: px + pw - 74.,
                                y: start + step * row as f64 + 2.,
                                w: 66.,
                                h: 24.,
                                label: "Sell…".into(),
                                action: Action::InspectSale(city, item.id),
                            });
                        }
                    }
                }
            }
        }
        b
    }
    /// The page of units that is open, each with its picture, its name, where it is or comes from, its order, and what it
    /// costs this city.
    fn panel_units(&self, draws: &mut Vec<Draw>, v: &HumanView, d: &CityInfo, page: usize) {
        let here = self.city_panel == CityPanel::Info;
        let units = if here { &d.present } else { &d.supported };
        let (start, step, rows) = self.rows_of(v, d);
        let (px, _, pw, _) = pane();
        // A supported unit may be on another map.
        let whole = self.whole_view();
        let all = whole.as_ref().unwrap_or(v);
        let shown = self.sorted_units(units).into_iter();
        for (row, u) in shown.skip(page * rows).take(rows).enumerate() {
            let y = start + step * row as f64;
            let words = self.unit_words(all, u.slot).unwrap_or_default();
            let place = if here {
                words.from()
            } else {
                words.place.clone()
            };
            let line = format!("{place} · {}", words.order);
            // What it costs, at the right end of its name.
            let costs = [
                ("sum-shield", u.shields.unwrap_or(0)),
                ("sum-food", u.food.unwrap_or(0)),
            ];
            let mut right = px + pw - 68.;
            for (sprite, n) in costs {
                for _ in 0..n.clamp(0, 3) {
                    right -= 13.;
                    draws.push(Draw::Sprite {
                        x: right,
                        y: y + 1.,
                        w: 12.,
                        h: 12.,
                        sprite: sprite.into(),
                    });
                }
            }
            let title = ledger::cut(&words.title(), style::TYPE_SMALL, right - px - 50.);
            let room = pw - 8. - 68.;
            self.unit_row(draws, (px + 8., y), room, u.type_id, &title, &line);
        }
    }
    pub(super) fn city_panel_draw(&self, draws: &mut Vec<Draw>, v: &HumanView) {
        let Some(city) = self.city else { return };
        let Some(d) = v
            .city_info
            .iter()
            .find(|d| d.index == city.slot && d.city_id == city.id)
        else {
            return;
        };
        let (px, py, pw, ph) = pane();
        let x = px + 8.;
        let pages = self.city_panel_pages();
        let page = self.city_panel_page.min(pages - 1);
        let small = style::TYPE_SMALL;
        draws.push(text(
            x,
            py + 8.,
            self.city_panel.label(),
            style::TYPE_BODY,
            style::GOLD,
        ));
        draws.push(rect(x, py + 28., 40., 1., style::GOLD_DIM));
        let (start, step, rows) = self.rows_of(v, d);
        match self.city_panel {
            CityPanel::Info => {
                let mut y = py + HEAD;
                for (line, icon) in self.trade_words(v, d) {
                    draws.push(text(x, y, &line, small, style::TEXT_BRIGHT));
                    if let Some(icon) = icon {
                        draws.push(Draw::Sprite {
                            x: px + pw - 23.,
                            y,
                            w: 15.,
                            h: 15.,
                            sprite: icon.into(),
                        });
                    }
                    y += 16.;
                }
                let words = format!("Own units present: {}", d.present.len());
                let size = style::TYPE_BODY;
                draws.push(text(x, y + 1., &words, size, style::TEXT_BRIGHT));
                self.panel_units(draws, v, d, page);
                if d.present.is_empty() {
                    let words = "No own units here.";
                    draws.push(text(x, start, words, small, style::TEXT));
                }
            }
            CityPanel::Support => {
                let shields: i32 = d.supported.iter().filter_map(|u| u.shields).sum();
                let food: i32 = d.supported.iter().filter_map(|u| u.food).sum();
                let y = py + HEAD;
                let words = format!("Supported units: {}", d.supported.len());
                draws.push(text(x, y, &words, style::TYPE_BODY, style::TEXT));
                let words = format!("Shields {shields} · food {food}");
                let at = px + pw - 8. - ledger::width(&words, small);
                draws.push(text(at, y + 3., &words, small, style::TEXT));
                self.panel_units(draws, v, d, page);
                if d.supported.is_empty() {
                    let words = "No units supported here.";
                    draws.push(text(x, start, words, small, style::TEXT));
                }
            }
            CityPanel::Improvements => {
                let shown = self.sorted_improvements(d).into_iter();
                for (row, item) in shown.skip(page * rows).take(rows).enumerate() {
                    let y = start + step * row as f64;
                    let sprite = format!("improvement-{}", item.id);
                    if self.has_picture(&sprite) {
                        draws.push(Draw::Sprite {
                            x,
                            y: y + 3.,
                            w: 43.,
                            h: 24.,
                            sprite,
                        });
                    }
                    let name = self.item_name(-(item.id as i8));
                    let name = ledger::cut(&name, small, pw - 60. - 78.);
                    draws.push(text(x + 50., y, &name, small, style::TEXT_BRIGHT));
                    let status = match (item.wonder, item.active) {
                        (true, true) => "Wonder · active".into(),
                        (true, false) => "Wonder · expired".into(),
                        _ => format!("Upkeep: {}", item.upkeep),
                    };
                    let mut end = x + 50. + ledger::width(&status, small);
                    if !item.wonder {
                        draws.push(Draw::Sprite {
                            x: end + 2.,
                            y: y + 15.,
                            w: 12.,
                            h: 12.,
                            sprite: "sum-tax".into(),
                        });
                        end += 14.;
                    }
                    draws.push(text(x + 50., y + 14., &status, small, style::TEXT_DIM));
                    if let Some(words) = defence_words(d.index, item.id) {
                        draws.push(text(end + 6., y + 14., words, small, style::TEXT_DIM));
                    }
                }
                if d.improvements.is_empty() {
                    let words = "No improvements or wonders.";
                    draws.push(text(x, start, words, small, style::TEXT));
                }
            }
            CityPanel::Happy => self.mood_draw(draws, v, d),
        }
        if pages > 1 {
            let words = format!("List {} / {pages}", page + 1);
            let at = px + pw - 8. - ledger::width(&words, small);
            draws.push(text(at, py + ph - 26., &words, small, style::TEXT_DIM));
        }
    }
    /// The mood step by step, with a face for each citizen that works.
    fn mood_draw(&self, draws: &mut Vec<Draw>, v: &HumanView, d: &CityInfo) {
        const STEP: f64 = 46.;
        let (px, py, pw, ph) = pane();
        let (x, small) = (px + 8., style::TYPE_SMALL);
        let size = v.observation.cities.iter().find(|c| c.index == d.index);
        let size = size.map_or(0, |c| i32::from(c.size));
        let detail = v.city_citizens.iter().find(|c| c.index == d.index);
        let working = size - detail.map_or(0, |d| d.specialists.len() as i32);
        let age = engine::city_look::age_of_faces(&v.observation.techs);
        let mut row = 0;
        for (i, (label, stage)) in [
            "Base citizens",
            "Luxuries",
            "Buildings",
            "Military",
            "Wonders",
        ]
        .into_iter()
        .zip(d.happiness)
        .enumerate()
        {
            // The native Happy pane omits a stage whose counts did not change.
            if i > 0 && stage == d.happiness[i - 1] {
                continue;
            }
            let y = py + HEAD + STEP * f64::from(row);
            row += 1;
            draws.push(text(x, y, label, small, style::TEXT_BRIGHT));
            let words = format!(
                "Happy {} · unhappy {} · angry {}",
                stage.happy, stage.unhappy, stage.angry
            );
            draws.push(text(x + 100., y, &words, small, style::TEXT));
            let columns = city::face_columns(stage, working);
            let step = ((pw - 16. - 25.) / columns.len().max(1) as f64).min(25.);
            for (k, column) in columns.into_iter().enumerate() {
                let sprite = format!("face-{age}-{column}");
                if self.has_picture(&sprite) {
                    draws.push(Draw::Sprite {
                        x: x + step * k as f64,
                        y: y + 15.,
                        w: 25.,
                        h: 28.,
                        sprite,
                    });
                }
            }
        }
        let Happiness { happy, unhappy, .. } = d.happiness[4];
        let words = match unhappy > happy {
            true => "Unrest: disorder risk.",
            false => "No unrest. Steps that change nothing are left out.",
        };
        let color = if unhappy > happy {
            style::WARN
        } else {
            style::TEXT_DIM
        };
        draws.push(text(x, py + ph - 22., words, small, color));
    }
}

#[cfg(test)]
mod trade_line_tests {
    use super::{route_line, trade_lines, CityRoute};

    #[test]
    fn a_route_row_reads_as_the_originals() {
        let mut route = CityRoute {
            partner: "Rom".into(),
            commodity: Some(1),
            arrows: 3,
        };
        let row = |r: &CityRoute| route_line(r, &["Hides", "Dye"]);
        assert_eq!(row(&route), ("Rom Dye: +3".into(), "yield-trade"));
        route.commodity = Some(0);
        assert_eq!(row(&route).0, "Rom Hides: +3");
        (route.commodity, route.arrows) = (None, 0);
        assert_eq!(row(&route), ("Rom Food Supplies: -1".into(), "yield-food"));
    }

    #[test]
    fn a_used_commodity_is_bracketed_and_long_lists_wrap_after_commas() {
        let names = ["Hides", "Wool", "Uranium"];
        assert_eq!(
            trade_lines("Supplies", [0, -1, 2], &names, 160.),
            ["Supplies: Hides, (Wool),", "  Uranium"]
        );
        // Zero cannot be negated: the first commodity is never bracketed.
        assert_eq!(
            trade_lines("Demands", [0, 0, 0], &names, 190.),
            ["Demands: Hides, Hides, Hides"]
        );
    }
}
