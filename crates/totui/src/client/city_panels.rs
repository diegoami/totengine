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
/// The same where a wide stage's column has more of them than fit otherwise: a line each.
const IMPROVEMENT_LINE: f64 = 22.;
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
/// A list of the city window: what it shows, where, and its open page.
#[derive(Clone, Copy)]
struct List {
    panel: CityPanel,
    place: (f64, f64, f64, f64),
    /// Where the rows begin, the height of one, and how many a page has.
    start: f64,
    step: f64,
    rows: usize,
    page: usize,
    pages: usize,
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
    pub(super) fn unit_name(&self, type_id: u8) -> String {
        self.item_name(type_id as i8)
    }
    /// The goods and routes of the Info pane, a line each, with the icon behind a route's.
    fn trade_words(&self, v: &HumanView, d: &CityInfo) -> Vec<(String, Option<&'static str>)> {
        let routes = v.city_routes.iter().find(|(slot, _)| *slot == d.index);
        let routes = routes.map_or(&[][..], |(_, routes)| routes);
        let names = self.loaded.as_ref();
        let names = names.map(|l| l.resources.rules.caravan_commodities());
        let names = names.unwrap_or_default();
        let room = city::INFO_PANE.2 - 16.;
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
    /// The panel in the pane: a wide stage has the improvements beside it at all times.
    pub(super) fn open_panel(&self) -> CityPanel {
        match self.city_panel {
            CityPanel::Improvements if self.wide_city() => CityPanel::Info,
            panel => panel,
        }
    }
    /// The open city's list in the pane, or that of a wide stage's own column for the improvements.
    fn list(&self, v: &HumanView, d: &CityInfo, column: bool) -> Option<List> {
        let (panel, place) = match column {
            true => (CityPanel::Improvements, self.works_pane()?),
            false => (self.open_panel(), self.info_pane()),
        };
        let (_, py, _, ph) = place;
        let (start, count) = match panel {
            CityPanel::Info => {
                let above = self.trade_words(v, d).len() as f64;
                (py + HEAD + 16. * above + 24., d.present.len())
            }
            CityPanel::Support => (py + HEAD + 22., d.supported.len()),
            CityPanel::Improvements => (py + HEAD, d.improvements.len()),
            CityPanel::Happy => (py + HEAD, 0),
        };
        let room = py + ph - start;
        let step = match panel {
            CityPanel::Info | CityPanel::Support => UNIT_ROW,
            _ if column && count as f64 * IMPROVEMENT_ROW > room - 6. => IMPROVEMENT_LINE,
            _ => IMPROVEMENT_ROW,
        };
        // The keys that leaf need their place only when there is something to leaf through.
        let foot = if count as f64 * step > room - 6. {
            FOOT
        } else {
            6.
        };
        let rows = ((room - foot) / step).floor().max(1.) as usize;
        let pages = count.div_ceil(rows).max(1);
        let page = match column {
            true => self.works_page,
            false => self.city_panel_page,
        };
        Some(List {
            panel,
            place,
            start,
            step,
            rows,
            page: page.min(pages - 1),
            pages,
        })
    }
    fn lists(&self, v: &HumanView, d: &CityInfo) -> impl Iterator<Item = List> {
        [self.list(v, d, false), self.list(v, d, true)]
            .into_iter()
            .flatten()
    }
    fn sort_of(&self, column: bool) -> CitySort {
        match column {
            true => self.works_sort,
            false => self.city_panel_sort,
        }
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
        match self.sort_of(self.wide_city()) {
            CitySort::Name => {
                out.sort_by_cached_key(|i| self.item_name(-(i.id as i8)).to_lowercase())
            }
            CitySort::Upkeep => out.sort_by_key(|i| std::cmp::Reverse(i.upkeep)),
            _ => (),
        }
        out
    }
    pub(super) fn city_panel_sort_next(&mut self, column: bool) {
        let panel = match column {
            true => CityPanel::Improvements,
            false => self.open_panel(),
        };
        let orders = CitySort::cycle(panel);
        let now = self.sort_of(column);
        let next = match orders.iter().position(|o| *o == now) {
            Some(at) => orders.get((at + 1) % orders.len()),
            None => orders.first(),
        };
        let next = next.copied().unwrap_or(now);
        match column {
            true => (self.works_sort, self.works_page) = (next, 0),
            false => (self.city_panel_sort, self.city_panel_page) = (next, 0),
        }
    }
    /// The lists of a newly shown city begin at their first page.
    pub(super) fn first_city_pages(&mut self) {
        (self.city_panel_page, self.works_page) = (0, 0);
    }
    pub(super) fn city_panel_leaf(&mut self, column: bool, by: i32) {
        let leaf = |list: List| {
            let to = list.page.saturating_add_signed(by as isize);
            to.min(list.pages - 1)
        };
        let page = self.with_city(|v, d| self.list(v, d, column).map(leaf));
        match (page.flatten(), column) {
            (Some(page), true) => self.works_page = page,
            (Some(page), false) => self.city_panel_page = page,
            (None, _) => (),
        }
    }
    fn with_city<T>(&self, look: impl FnOnce(&HumanView, &CityInfo) -> T) -> Option<T> {
        let (city, v) = (self.city?, self.view()?);
        let d = v.city_info.iter().find(|d| d.index == city.slot)?;
        Some(look(&v, d))
    }
    #[cfg(test)]
    pub(super) fn city_panel_pages(&self) -> usize {
        let pages = self.with_city(|v, d| self.list(v, d, false).map(|l| l.pages));
        pages.flatten().unwrap_or(1)
    }
    pub(super) fn city_panel_buttons(&self) -> Vec<Button> {
        let buttons = self.with_city(|v, d| {
            let lists = self.lists(v, d);
            lists.flat_map(|l| self.list_buttons(v, d, l)).collect()
        });
        buttons.unwrap_or_default()
    }
    fn list_buttons(&self, v: &HumanView, d: &CityInfo, list: List) -> Vec<Button> {
        let mut b = Vec::new();
        let mut add = |x, y, w, h, label: &str, action| {
            b.push(Button {
                x,
                y,
                w,
                h,
                label: label.into(),
                action,
            })
        };
        let (px, py, pw, ph) = list.place;
        let column = list.place.0 > city::INFO_PANE.0;
        if !CitySort::cycle(list.panel).is_empty() {
            let label = self.sort_of(column).label();
            let action = Action::CityPanelSort(column);
            add(px + pw - 114., py + 6., 106., 22., label, action);
        }
        if list.pages > 1 {
            let y = py + ph - 31.;
            for (x, label, by) in [(8., "Previous page", -1), (116., "Next page", 1)] {
                add(
                    px + x,
                    y,
                    100.,
                    26.,
                    label,
                    Action::CityPanelPage(column, by),
                );
            }
        }
        let first = list.page * list.rows;
        let row_y = |row: usize| list.start + list.step * row as f64;
        let units = match list.panel {
            CityPanel::Info => &d.present[..],
            CityPanel::Support => &d.supported[..],
            _ => &[],
        };
        // A unit row's popup (#561): the Support list and the units present.
        let units = self.sorted_units(units).into_iter();
        for (row, u) in units.skip(first).take(list.rows).enumerate() {
            let Some(&unit) = v.units.iter().find(|e| e.slot == u.slot) else {
                continue;
            };
            let y = row_y(row) + 2.;
            let action = Action::CityUnit(unit);
            add(px + pw - 62., y, 54., 24., "Unit…", action);
        }
        if let (CityPanel::Improvements, Some(city)) = (list.panel, self.city) {
            let own = v.city_production.iter().find(|p| p.index == city.slot);
            let saleable = |id: u8| {
                let mut quotes = own.into_iter().flat_map(|p| &p.improvements);
                quotes.any(|(i, q)| *i == id && q.is_ok())
            };
            let items = self.sorted_improvements(d).into_iter();
            for (row, item) in items.skip(first).take(list.rows).enumerate() {
                if saleable(item.id) {
                    let line = list.step < IMPROVEMENT_ROW;
                    let (down, h) = if line { (1., 20.) } else { (2., 24.) };
                    let action = Action::InspectSale(city, item.id);
                    add(px + pw - 74., row_y(row) + down, 66., h, "Sell…", action);
                }
            }
        }
        b
    }
    /// The page of units that is open, each with its picture, its name, where it is or comes from, its order, and what it
    /// costs this city.
    fn panel_units(&self, draws: &mut Vec<Draw>, v: &HumanView, d: &CityInfo, list: List) {
        let here = list.panel == CityPanel::Info;
        let units = if here { &d.present } else { &d.supported };
        let (px, _, pw, _) = list.place;
        // A supported unit may be on another map.
        let whole = self.whole_view();
        let all = whole.as_ref().unwrap_or(v);
        let shown = self.sorted_units(units).into_iter();
        for (row, u) in shown
            .skip(list.page * list.rows)
            .take(list.rows)
            .enumerate()
        {
            let y = list.start + list.step * row as f64;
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
        for list in self.lists(v, d) {
            self.panel_list_draw(draws, v, d, list);
        }
    }
    fn panel_list_draw(&self, draws: &mut Vec<Draw>, v: &HumanView, d: &CityInfo, list: List) {
        let (px, py, pw, ph) = list.place;
        let x = px + 8.;
        let (page, pages) = (list.page, list.pages);
        let small = style::TYPE_SMALL;
        draws.push(text(
            x,
            py + 8.,
            list.panel.label(),
            style::TYPE_BODY,
            style::gold(),
        ));
        draws.push(rect(x, py + 28., 40., 1., style::gold_dim()));
        let start = list.start;
        match list.panel {
            CityPanel::Info => {
                let mut y = py + HEAD;
                for (line, icon) in self.trade_words(v, d) {
                    draws.push(text(x, y, &line, small, style::text_bright()));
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
                draws.push(text(x, y + 1., &words, size, style::text_bright()));
                self.panel_units(draws, v, d, list);
                if d.present.is_empty() {
                    let words = "No own units here.";
                    draws.push(text(x, start, words, small, style::text()));
                }
            }
            CityPanel::Support => {
                let shields: i32 = d.supported.iter().filter_map(|u| u.shields).sum();
                let food: i32 = d.supported.iter().filter_map(|u| u.food).sum();
                let y = py + HEAD;
                let words = format!("Supported units: {}", d.supported.len());
                draws.push(text(x, y, &words, style::TYPE_BODY, style::text()));
                let words = format!("Shields {shields} · food {food}");
                let at = px + pw - 8. - ledger::width(&words, small);
                draws.push(text(at, y + 3., &words, small, style::text()));
                self.panel_units(draws, v, d, list);
                if d.supported.is_empty() {
                    let words = "No units supported here.";
                    draws.push(text(x, start, words, small, style::text()));
                }
            }
            CityPanel::Improvements => {
                let shown = self.sorted_improvements(d).into_iter();
                for (row, item) in shown.skip(page * list.rows).take(list.rows).enumerate() {
                    self.improvement_row(draws, d, item, (x, start + list.step * row as f64, list));
                }
                if d.improvements.is_empty() {
                    let words = "No improvements or wonders.";
                    draws.push(text(x, start, words, small, style::text()));
                }
            }
            CityPanel::Happy => self.mood_draw(draws, v, d),
        }
        if pages > 1 {
            let words = format!("Page {} of {pages}", page + 1);
            let at = px + pw - 8. - ledger::width(&words, small);
            draws.push(text(at, py + ph - 26., &words, small, style::text_dim()));
        }
    }
    /// An improvement: its picture, its name, what it costs a turn, and what it does for the defence; in the narrow rows of
    /// a full column on one line.
    fn improvement_row(
        &self,
        draws: &mut Vec<Draw>,
        d: &CityInfo,
        item: &CityImprovementInfo,
        (x, y, list): (f64, f64, List),
    ) {
        let small = style::TYPE_SMALL;
        let line = list.step < IMPROVEMENT_ROW;
        let sprite = format!("improvement-{}", item.id);
        if self.has_picture(&sprite) {
            let (w, h, down) = if line { (36., 20., 1.) } else { (43., 24., 3.) };
            draws.push(Draw::Sprite {
                x,
                y: y + down,
                w,
                h,
                sprite,
            });
        }
        let end = list.place.0 + list.place.2 - 78.;
        let (from, down) = if line { (x + 42., 4.) } else { (x + 50., 0.) };
        let coin = |draws: &mut Vec<Draw>, x: f64, y: f64| {
            draws.push(Draw::Sprite {
                x,
                y,
                w: 12.,
                h: 12.,
                sprite: "sum-tax".into(),
            })
        };
        let name = self.item_name(-(item.id as i8));
        if line {
            let status = match (item.wonder, item.active) {
                (true, true) => "Wonder".into(),
                (true, false) => "expired".into(),
                _ => item.upkeep.to_string(),
            };
            let paid = !item.wonder;
            let right = end - if paid { 14. } else { 0. };
            let at = right - ledger::width(&status, small);
            draws.push(text(at, y + down, &status, small, style::text_dim()));
            if paid {
                coin(draws, right + 2., y + down + 1.);
            }
            let name = ledger::cut(&name, small, at - 6. - from);
            draws.push(text(from, y + down, &name, small, style::text_bright()));
            return;
        }
        let name = ledger::cut(&name, small, end - from);
        draws.push(text(from, y, &name, small, style::text_bright()));
        let status = match (item.wonder, item.active) {
            (true, true) => "Wonder · active".into(),
            (true, false) => "Wonder · expired".into(),
            _ => format!("Upkeep: {}", item.upkeep),
        };
        let mut end = from + ledger::width(&status, small);
        if !item.wonder {
            coin(draws, end + 2., y + 15.);
            end += 14.;
        }
        draws.push(text(from, y + 14., &status, small, style::text_dim()));
        if let Some(words) = defence_words(d.index, item.id) {
            draws.push(text(end + 6., y + 14., words, small, style::text_dim()));
        }
    }
    /// The mood step by step, with a face for each citizen that works.
    fn mood_draw(&self, draws: &mut Vec<Draw>, v: &HumanView, d: &CityInfo) {
        const STEP: f64 = 46.;
        let (px, py, pw, ph) = self.info_pane();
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
            draws.push(text(x, y, label, small, style::text_bright()));
            let words = format!(
                "Happy {} · unhappy {} · angry {}",
                stage.happy, stage.unhappy, stage.angry
            );
            draws.push(text(x + 100., y, &words, small, style::text()));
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
            style::warn()
        } else {
            style::text_dim()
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
