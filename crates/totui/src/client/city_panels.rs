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
const ROWS: usize = 5;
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
fn trade_lines(label: &str, goods: [i8; 3], names: &[&str]) -> Vec<String> {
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
        if last.chars().count() + 1 + word.chars().count() <= TRADE_LINE {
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
/// Characters of `TYPE_SMALL` text that fit across the information pane.
const TRADE_LINE: usize = 30;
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
        self.loaded
            .as_ref()
            .and_then(|l| {
                l.resources
                    .rules
                    .unit_names()
                    .get(type_id as usize)
                    .map(ToString::to_string)
            })
            .unwrap_or_else(|| format!("Unit {type_id}"))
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
        let count = match self.city_panel {
            CityPanel::Info => d.present.len(),
            CityPanel::Support => d.supported.len(),
            CityPanel::Improvements => d.improvements.len(),
            CityPanel::Happy => 0,
        };
        count
            .div_ceil(if self.city_panel == CityPanel::Info {
                4
            } else {
                ROWS
            })
            .max(1)
    }
    pub(super) fn city_panel_buttons(&self) -> Vec<Button> {
        let mut b = Vec::new();
        let (px, py, pw, _ph) = pane();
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
                y: py + 306.,
                w: 100.,
                h: 26.,
                label: "Previous list".into(),
                action: Action::CityPanelPage(-1),
            });
            b.push(Button {
                x: px + 116.,
                y: py + 306.,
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
                    let info = self.city_panel == CityPanel::Info;
                    let (units, rows) = if info {
                        (&d.present, 4)
                    } else {
                        (&d.supported, ROWS)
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
                        let (y, h) = if info {
                            (py + 221. + row as f64 * 22., 19.)
                        } else {
                            (py + 92. + row as f64 * 38., 24.)
                        };
                        b.push(Button {
                            x: px + pw - 62.,
                            y,
                            w: 54.,
                            h,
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
                    let page = self.city_panel_page.min(pages - 1);
                    for (row, item) in self
                        .sorted_improvements(d)
                        .into_iter()
                        .skip(page * ROWS)
                        .take(ROWS)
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
                                y: py + 54. + row as f64 * 46.,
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
    fn panel_units(
        &self,
        draws: &mut Vec<Draw>,
        units: &[CityUnitInfo],
        start: f64,
        page: usize,
        info: bool,
    ) {
        let rows = if info { 4 } else { ROWS };
        for (row, u) in self
            .sorted_units(units)
            .into_iter()
            .skip(page * rows)
            .take(rows)
            .enumerate()
        {
            let (px, _, _, _) = pane();
            let y = start + row as f64 * if info { 22. } else { 38. };
            let name = self.unit_name(u.type_id);
            if !info {
                draws.push(Draw::Sprite {
                    x: px + 2.,
                    y: y - 4.,
                    w: 32.,
                    h: 24.,
                    sprite: format!("unit-{}", u.type_id),
                });
            }
            draws.push(text(
                if info { px + 8. } else { px + 40. },
                y,
                &format!("{} #{}", short(&name, 18), u.slot),
                style::TYPE_SMALL,
                style::TEXT,
            ));
            if !info {
                draws.push(text(
                    px + 40.,
                    y + 17.,
                    &format!(
                        "Shields {} · food {}",
                        u.shields.unwrap_or(0),
                        u.food.unwrap_or(0)
                    ),
                    style::TYPE_SMALL,
                    style::TEXT_DIM,
                ));
            }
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
        let (px, py, pw, _ph) = pane();
        let x = px + 8.;
        let pages = self.city_panel_pages();
        let page = self.city_panel_page.min(pages - 1);
        draws.push(text(
            x,
            py + 8.,
            self.city_panel.label(),
            style::TYPE_BODY,
            style::GOLD,
        ));
        draws.push(rect(x, py + 28., 40., 1., style::GOLD_DIM));
        match self.city_panel {
            CityPanel::Info => {
                let Some(detail) = v.city_citizens.iter().find(|d| d.index == city.slot) else {
                    return;
                };
                let t = &detail.radius[self.city_tile as usize];
                let mut y = py + 36.;
                let routes = v
                    .city_routes
                    .iter()
                    .find(|(slot, _)| *slot == city.slot)
                    .map_or(&[][..], |(_, routes)| routes);
                let names = self
                    .loaded
                    .as_ref()
                    .map(|l| l.resources.rules.caravan_commodities())
                    .unwrap_or_default();
                // With routes the rows close up, to stay above the units present.
                let (gap, step) = if routes.is_empty() {
                    (4., 18.)
                } else {
                    (2., 16.)
                };
                if let Some(trade) = d.trade {
                    for line in trade_lines("Supplies", trade.supply, &names)
                        .into_iter()
                        .chain(trade_lines("Demands", trade.demand, &names))
                    {
                        draws.push(text(x, y, &line, style::TYPE_SMALL, style::TEXT_BRIGHT));
                        y += 16.;
                    }
                    y += gap;
                }
                for route in routes {
                    let (line, icon) = route_line(route, &names);
                    draws.push(text(x, y, &line, style::TYPE_SMALL, style::TEXT_BRIGHT));
                    draws.push(Draw::Sprite {
                        x: px + pw - 23.,
                        y,
                        w: 15.,
                        h: 15.,
                        sprite: icon.into(),
                    });
                    y += 16.;
                }
                if !routes.is_empty() {
                    y += gap;
                }
                let lines = [
                    // Its own text: the client route checks look for it.
                    format!("Tile {}", self.city_tile),
                    format!("Food {} · shields {}", t.yields[0], t.yields[1]),
                    format!(
                        "Trade {} · {}",
                        t.yields[2],
                        if t.worked {
                            "worked"
                        } else if t.available {
                            "available"
                        } else {
                            "unavailable"
                        }
                    ),
                ];
                let at = t
                    .position
                    .map_or_else(|| "off map".into(), |(x, y)| format!("at {x}, {y}"));
                draws.push(text(x + 80., y, &at, style::TYPE_SMALL, style::TEXT));
                for line in &lines {
                    draws.push(text(x, y, line, style::TYPE_SMALL, style::TEXT));
                    y += step;
                }
                if routes.is_empty() || y + 34. <= py + 202. {
                    draws.push(text(
                        x,
                        y + 2.,
                        "Arrows select; Space edits.",
                        style::TYPE_SMALL,
                        style::TEXT,
                    ));
                    draws.push(text(
                        x,
                        y + 18.,
                        "Edits commit immediately.",
                        style::TYPE_SMALL,
                        style::GOLD,
                    ));
                }
                draws.push(text(
                    x,
                    py + 202.,
                    &format!("Own units present: {}", d.present.len()),
                    style::TYPE_BODY,
                    style::TEXT_BRIGHT,
                ));
                self.panel_units(draws, &d.present, py + 224., page, true);
                if d.present.is_empty() {
                    draws.push(text(
                        x,
                        py + 224.,
                        "No own units here.",
                        style::TYPE_SMALL,
                        style::TEXT,
                    ));
                }
            }
            CityPanel::Support => {
                let shields: i32 = d.supported.iter().filter_map(|u| u.shields).sum();
                let food: i32 = d.supported.iter().filter_map(|u| u.food).sum();
                draws.push(text(
                    x,
                    py + 40.,
                    &format!("Supported units: {}", d.supported.len()),
                    style::TYPE_BODY,
                    style::TEXT,
                ));
                draws.push(text(
                    x,
                    py + 62.,
                    &format!("Shields {shields} · food {food}"),
                    style::TYPE_BODY,
                    style::TEXT,
                ));
                self.panel_units(draws, &d.supported, py + 92., page, false);
                if d.supported.is_empty() {
                    draws.push(text(
                        x,
                        py + 92.,
                        "No units supported here.",
                        style::TYPE_SMALL,
                        style::TEXT,
                    ));
                }
                draws.push(text(
                    x,
                    py + 282.,
                    "Activate or disband with Unit…",
                    style::TYPE_SMALL,
                    style::TEXT_DIM,
                ));
            }
            CityPanel::Improvements => {
                for (row, item) in self
                    .sorted_improvements(d)
                    .into_iter()
                    .skip(page * ROWS)
                    .take(ROWS)
                    .enumerate()
                {
                    let y = py + 42. + row as f64 * 46.;
                    draws.push(Draw::Sprite {
                        x,
                        y: y + 4.,
                        w: 36.,
                        h: 20.,
                        sprite: format!("improvement-{}", item.id),
                    });
                    draws.push(text(
                        x + 42.,
                        y,
                        &short(&self.item_name(-(item.id as i8)), 22),
                        style::TYPE_SMALL,
                        style::TEXT,
                    ));
                    let status = if item.wonder {
                        if item.active {
                            "Wonder · active".into()
                        } else {
                            "Wonder · expired".into()
                        }
                    } else {
                        format!("Upkeep: {} gold", item.upkeep)
                    };
                    draws.push(text(
                        x + 42.,
                        y + 17.,
                        &status,
                        style::TYPE_SMALL,
                        style::TEXT_DIM,
                    ));
                    if let Some(words) = defence_words(d.index, item.id) {
                        draws.push(text(
                            x + 42.,
                            y + 31.,
                            words,
                            style::TYPE_SMALL,
                            style::TEXT_DIM,
                        ));
                    }
                }
                if d.improvements.is_empty() {
                    draws.push(text(
                        x,
                        py + 42.,
                        "No improvements or wonders.",
                        style::TYPE_SMALL,
                        style::TEXT,
                    ));
                }
                draws.push(text(
                    x,
                    py + 282.,
                    "Sale requires confirmation.",
                    style::TYPE_SMALL,
                    style::TEXT_DIM,
                ));
            }
            CityPanel::Happy => {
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
                    let y = py + 40. + row as f64 * 44.;
                    row += 1;
                    draws.push(text(x, y, label, style::TYPE_BODY, style::TEXT_BRIGHT));
                    draws.push(text(
                        x,
                        y + 18.,
                        &format!(
                            "Happy {} · unhappy {} · angry {}",
                            stage.happy, stage.unhappy, stage.angry
                        ),
                        style::TYPE_SMALL,
                        style::TEXT,
                    ));
                }
                let Happiness { happy, unhappy, .. } = d.happiness[4];
                draws.push(text(
                    x,
                    py + 268.,
                    if unhappy > happy {
                        "Unrest: disorder risk"
                    } else {
                        "Final mood stable"
                    },
                    style::TYPE_SMALL,
                    style::WARN,
                ));
                draws.push(text(
                    x,
                    py + 290.,
                    "Unchanged stages are omitted.",
                    style::TYPE_SMALL,
                    style::TEXT_DIM,
                ));
            }
        }
        if pages > 1 {
            draws.push(text(
                x,
                py + 334.,
                &format!("List {} / {pages}", page + 1),
                style::TYPE_SMALL,
                style::TEXT_DIM,
            ));
        }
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
            trade_lines("Supplies", [0, -1, 2], &names),
            ["Supplies: Hides, (Wool),", "  Uranium"]
        );
        // Zero cannot be negated: the first commodity is never bracketed.
        assert_eq!(
            trade_lines("Demands", [0, 0, 0], &names),
            ["Demands: Hides, Hides, Hides"]
        );
    }
}
