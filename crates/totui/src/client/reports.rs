//! Own-civilization reports (#201/#202): City status (F1), Defense (F2) and
//! Trade (F5), shared by both adapters. Rows come from the engine's immutable
//! report views; sorting, selection and paging are presentation only, and
//! opening a report never submits a command. An own-city row drills into the
//! city workspace and Esc returns to the same report, sort and selection.
use super::ledger::{self, cell, figure, picture_at, words_at, Cell};
use super::style;
use super::*;
use engine::human::{Report, ReportFamily};

/// A sort value: numbers compare numerically, text case-insensitively.
type SortKey = (i64, String);

#[derive(Default)]
pub(super) struct TableRow {
    pub cells: Vec<Cell>,
    pub keys: Vec<SortKey>,
    pub city: Option<Entity>,
    /// The whole row in the colour of a warning.
    pub warn: bool,
    /// A line around the row in this colour, as the original has it of the wonders.
    pub frame: Option<&'static str>,
    /// The heading over this row and its neighbours while the rows stand in their first order.
    pub group: Option<String>,
    /// Such a heading itself: nothing to select.
    pub heading: bool,
}

pub(super) struct Table {
    pub headers: Vec<String>,
    /// Left edge and width of each column, relative to the table origin.
    pub columns: Vec<(f64, f64)>,
    pub row_h: f64,
    pub rows: Vec<TableRow>,
    pub footer: Vec<String>,
    /// What stands beside the rows on every page: from the left, the middle of its line, its room.
    pub side: Vec<(f64, f64, f64, Cell)>,
}

impl Table {
    fn width(&self) -> f64 {
        self.columns.last().map_or(0., |c| c.0 + c.1)
    }

    fn per_page(&self) -> usize {
        (((ledger::ROWS_END - ledger::ROW_Y) / self.row_h) as usize).max(1)
    }

    /// The nearest row to `at` that is no heading, further on in the direction `by` if it can be.
    fn settle(&self, at: usize, by: isize) -> usize {
        let good = |i: &usize| self.rows.get(*i).is_some_and(|r| !r.heading);
        let at = at.min(self.rows.len().saturating_sub(1));
        let down = || (at..self.rows.len()).find(good);
        let up = || (0..=at).rev().find(good);
        let found = if by < 0 {
            up().or_else(down)
        } else {
            down().or_else(up)
        };
        found.unwrap_or(0)
    }
}

fn layout(widths: &[f64]) -> Vec<(f64, f64)> {
    let mut x = 0.;
    widths
        .iter()
        .map(|w| {
            let c = (x, *w);
            x += w;
            c
        })
        .collect()
}

fn heads(names: &[&str]) -> Vec<String> {
    names.iter().map(|n| n.to_string()).collect()
}

fn text_key(s: &str) -> SortKey {
    (0, s.to_lowercase())
}

fn num_key(n: i64) -> SortKey {
    (n, String::new())
}

fn number(n: impl std::fmt::Display) -> Cell {
    cell(&n.to_string())
}

/// Stable sort by one column; equal keys keep their ascending city-slot order.
pub(super) fn sort_table(t: &mut Table, sort: usize, descending: bool) {
    let col = sort.min(t.headers.len().saturating_sub(1));
    t.rows.sort_by(|a, b| {
        let o = a.keys[col].cmp(&b.keys[col]);
        if descending {
            o.reverse()
        } else {
            o
        }
    });
    if col > 0 {
        return;
    }
    let mut last = None;
    let mut with = Vec::new();
    for row in std::mem::take(&mut t.rows) {
        if row.group.is_some() && row.group != last {
            last = row.group.clone();
            with.push(TableRow {
                group: last.clone(),
                heading: true,
                ..Default::default()
            });
        }
        with.push(row);
    }
    t.rows = with;
}

impl Client {
    /// The units lost in battle in one line, the most first.
    pub(super) fn casualties_said(&self, lost: &[(u8, u8)]) -> String {
        let mut lost = lost.to_vec();
        lost.sort_by_key(|&(kind, n)| (std::cmp::Reverse(n), kind));
        let all: u32 = lost.iter().map(|t| u32::from(t.1)).sum();
        if all == 0 {
            return "Lost in battle: nobody.".into();
        }
        let mut said = format!("Lost in battle: {all} units: ");
        for (i, &(kind, n)) in lost.iter().enumerate() {
            let next = format!(
                "{}{n} {}",
                if i > 0 { ", " } else { "" },
                self.item_name(kind as i8)
            );
            if said.len() + next.len() > 100 {
                return said + " …";
            }
            said += &next;
        }
        said + "."
    }

    pub(super) fn report_table(&self, family: ReportFamily) -> Option<Table> {
        let l = self.loaded.as_ref()?;
        let own = self.view().map(|v| v.observation.civ).unwrap_or(0);
        let report = l.session.any_report(family);
        let cities = self.view().map(|v| v.cities.clone()).unwrap_or_default();
        // By name, as the original has them.
        let whose = |civ: u8| {
            let name = l.session.names_of(civ).plural;
            match civ == own {
                true => format!("{name} (you)"),
                false => name,
            }
        };
        Some(match report {
            Report::CityStatus(rows) => self.city_status(rows),
            Report::Defense(_) if self.second_page => self.losses_table(),
            Report::Defense(rows) => self.defense_table(rows),
            Report::Trade { rows, .. } if self.second_page => self.goods_table(rows),
            Report::Trade {
                rows,
                totals,
                upkeep,
            } => self.trade_table(rows, &totals, &upkeep),
            Report::Attitude(rows) => self.attitude_table(rows),
            // Asked of the world, never of one civ.
            Report::Wonders(_) => return None,
            Report::WorldWonders(rows) => self.world_wonders(rows, own, &cities),
            Report::RankedCities(rows) => Table {
                headers: heads(&["Rank", "City", "Civ", "Size", "Wonders"]),
                columns: layout(&[70., 270., 276., 100., 140.]),
                row_h: 26.,
                footer: vec![
                    "The world's five largest cities. Public in the original: foreign cities are listed too.".into(),
                    "No drill-down here; open your own cities from City status.".into(),
                ],
                side: Vec::new(),
                rows: rows
                    .into_iter()
                    .map(|r| {
                        let civ = whose(r.civ);
                        TableRow {
                            cells: vec![
                                number(r.rank),
                                cell(&r.name),
                                cell(&civ),
                                number(r.size),
                                number(r.wonders),
                            ],
                            keys: vec![
                                num_key(i64::from(r.rank)),
                                text_key(&r.name),
                                text_key(&civ),
                                num_key(i64::from(r.size)),
                                num_key(i64::from(r.wonders)),
                            ],
                            city: None,
                            warn: false,
                            ..Default::default()
                        }
                    })
                    .collect(),
            },
            Report::Score { rows, scenario } => Table {
                headers: heads(&["Civ", "Score", "Adv", "Pop", "Gold"]),
                columns: layout(&[316., 130., 120., 140., 150.]),
                row_h: 26.,
                footer: vec![
                    if scenario {
                        "Scenario objectives mode: scores count scenario objectives and wonders.".into()
                    } else {
                        "Standard score = 3×advances + 8×population + treasury÷32 (the engine's native power score).".into()
                    },
                    "Shown for every living civilization, as in the original score report.".into(),
                ],
                side: Vec::new(),
                rows: rows
                    .into_iter()
                    .map(|r| {
                        let civ = whose(r.civ);
                        TableRow {
                            cells: vec![
                                cell(&civ),
                                number(r.score),
                                number(r.advances),
                                number(r.population),
                                number(r.treasury),
                            ],
                            keys: vec![
                                text_key(&civ),
                                num_key(i64::from(r.score)),
                                num_key(i64::from(r.advances)),
                                num_key(i64::from(r.population)),
                                num_key(i64::from(r.treasury)),
                            ],
                            city: None,
                            warn: false,
                            ..Default::default()
                        }
                    })
                    .collect(),
            },
            Report::Demographics(rows) => Table {
                headers: heads(&["Category", "You", "Best", "Best civ", "Rank"]),
                columns: layout(&[226., 160., 160., 220., 90.]),
                row_h: 26.,
                footer: vec![
                    "Your value, the best living civilization's value and your rank among them.".into(),
                    "Categories and layout are ours; the original F11 was only inspected at a coarse level.".into(),
                ],
                side: Vec::new(),
                rows: rows
                    .into_iter()
                    .map(|r| {
                        let best_civ = whose(r.best_civ);
                        TableRow {
                            cells: vec![
                                cell(r.category),
                                number(r.own),
                                number(r.best),
                                cell(&best_civ),
                                cell(&format!("#{}", r.rank)),
                            ],
                            keys: vec![
                                text_key(r.category),
                                num_key(r.own),
                                num_key(r.best),
                                text_key(&best_civ),
                                num_key(i64::from(r.rank)),
                            ],
                            city: None,
                            warn: false,
                            ..Default::default()
                        }
                    })
                    .collect(),
            },
        })
    }

    /// The table with the modal's sort applied (ties keep ascending slot order).
    pub(super) fn sorted_report(
        &self,
        family: ReportFamily,
        sort: usize,
        descending: bool,
    ) -> Option<Table> {
        let mut t = self.report_table(family)?;
        sort_table(&mut t, sort, descending);
        Some(t)
    }

    pub(super) fn open_report(&mut self, family: ReportFamily) -> Result<(), String> {
        let v = self.view().ok_or("Start a game first")?;
        if v.phase != Phase::Human {
            return Err("Wait for your turn".into());
        }
        if v.decision.is_some() {
            return Err("Resolve the required choice first".into());
        }
        self.second_page = false;
        self.open(Modal::Report {
            family,
            sort: 0,
            descending: false,
            selected: 0,
        });
        self.report_select(0);
        self.status = "Report: Up/Down select, S sorts, Enter opens a city, Esc closes.".into();
        Ok(())
    }

    /// The open report's table as it is sorted.
    fn open_table(&self) -> Option<Table> {
        let Some(Modal::Report {
            family,
            sort,
            descending,
            ..
        }) = &self.modal
        else {
            return None;
        };
        self.sorted_report(*family, *sort, *descending)
    }

    pub(super) fn report_select(&mut self, delta: isize) {
        let Some(table) = self.open_table() else {
            return;
        };
        if let Some(Modal::Report { selected, .. }) = &mut self.modal {
            let at = selected.saturating_add_signed(delta);
            *selected = table.settle(at, delta);
        }
    }

    pub(super) fn report_sort(&mut self, column: Option<usize>) {
        let Some(Modal::Report {
            family,
            sort,
            descending,
            ..
        }) = self.modal.clone()
        else {
            return;
        };
        let columns = self.report_table(family).map_or(1, |t| t.headers.len());
        let (sort, descending) = match column {
            // A header click: the same column flips direction.
            Some(c) if c == sort => (c, !descending),
            Some(c) => (c.min(columns - 1), false),
            // `S`: next column.
            None => ((sort + 1) % columns, false),
        };
        self.modal = Some(Modal::Report {
            family,
            sort,
            descending,
            selected: 0,
        });
        self.report_select(0);
    }

    /// What the button to a report's other page says, in the original's words, if it has one.
    fn other_page(&self, family: ReportFamily) -> Option<String> {
        let (first, second) = match family {
            ReportFamily::Defense => ((0x158, "Statistics"), (0x159, "Casualties")),
            ReportFamily::Trade => ((0x16c, "City Trade"), (0x16f, "Supply and Demand")),
            _ => return None,
        };
        let (label, ours) = if self.second_page { first } else { second };
        Some(self.label(label, ours).trim().to_string())
    }

    pub(super) fn report_turn(&mut self) {
        let Some(Modal::Report { family, .. }) = &self.modal else {
            return;
        };
        let family = *family;
        if self.other_page(family).is_none() {
            return;
        }
        self.second_page = !self.second_page;
        self.modal = Some(Modal::Report {
            family,
            sort: 0,
            descending: false,
            selected: 0,
        });
        self.report_select(0);
    }

    /// A tab, or its key: from one report to another.
    pub(super) fn report_family(&mut self, family: ReportFamily) -> Result<(), String> {
        match self.page_open() {
            Some(_) => self.open_report(family),
            None => Ok(()),
        }
    }

    /// A click on a row opens its city, as in the original; a row without one is only selected.
    pub(super) fn report_click(&mut self, x: f64, y: f64) -> Result<(), String> {
        let Some(table) = self.open_table() else {
            return Ok(());
        };
        let across = ledger::LEFT..ledger::LEFT + table.width();
        if !across.contains(&x) || y < ledger::ROW_Y {
            return Ok(());
        }
        let (row, pages) = (
            ((y - ledger::ROW_Y) / table.row_h) as usize,
            table.per_page(),
        );
        let Some(Modal::Report { selected, .. }) = &mut self.modal else {
            return Ok(());
        };
        let index = *selected / pages * pages + row;
        let hit = table.rows.get(index).filter(|r| row < pages && !r.heading);
        let Some(hit) = hit else { return Ok(()) };
        *selected = index;
        match hit.city {
            Some(_) => self.report_open_city(),
            None => Ok(()),
        }
    }

    /// Enter on a city row: open the workspace; `Esc` there returns here.
    pub(super) fn report_open_city(&mut self) -> Result<(), String> {
        let Some(
            modal @ Modal::Report {
                family,
                sort,
                descending,
                selected,
            },
        ) = self.modal.clone()
        else {
            return Err("No report".into());
        };
        let table = self
            .sorted_report(family, sort, descending)
            .ok_or("No running game")?;
        let city = table
            .rows
            .get(selected)
            .ok_or("Select a row first")?
            .city
            .ok_or("This report row has no city to open")?;
        self.city = Some(city);
        self.action(Action::OpenCity)?;
        self.report_return = Some(modal);
        self.modal = None;
        self.status = "City from report. Esc returns to the report.".into();
        Ok(())
    }

    /// Esc/close in the city workspace: reopen the report we came from.
    pub(super) fn report_return_after_city(&mut self) {
        if let Some(modal) = self.report_return.take() {
            self.open(modal);
        }
    }

    /// The headers of the columns; a click sorts by one.
    pub(super) fn report_buttons(&self) -> Vec<Button> {
        let Some(Modal::Report {
            family,
            sort,
            descending,
            ..
        }) = &self.modal
        else {
            return Vec::new();
        };
        let Some(t) = self.report_table(*family) else {
            return Vec::new();
        };
        let sorted = (*sort).min(t.headers.len() - 1);
        let mark = if *descending { " v" } else { " ^" };
        let header = |(c, (h, (x, w))): (usize, (&String, &(f64, f64)))| {
            let mark = if c == sorted { mark } else { "" };
            let room = w - 12. - ledger::width(mark, style::TYPE_SMALL);
            Button {
                x: ledger::LEFT + x,
                y: ledger::HEAD_Y,
                w: w - 2.,
                h: 24.,
                label: ledger::cut(h, style::TYPE_SMALL, room) + mark,
                action: Action::ReportSort(c),
            }
        };
        let headers = t.headers.iter().zip(&t.columns).enumerate().map(header);
        let turn = self.other_page(*family).map(|label| Button {
            x: ledger::LEFT + ledger::WIDE / 2. - 130.,
            y: ledger::KEYS_Y,
            w: 260.,
            h: 36.,
            label: format!("{label} [V]"),
            action: Action::ReportTurn,
        });
        headers.chain(turn).collect()
    }

    pub(super) fn report_draws(&self, draws: &mut Vec<Draw>) {
        let Some(Modal::Report { selected, .. }) = &self.modal else {
            return;
        };
        let Some(t) = self.open_table() else {
            return;
        };
        let (left, per_page) = (ledger::LEFT, t.per_page());
        let (page, pages) = (selected / per_page, t.rows.len().div_ceil(per_page).max(1));
        if t.rows.is_empty() {
            let (y, s) = (ledger::ROW_Y + 12., "Nothing to report yet.");
            ledger::say_centred(draws, y, s, style::TYPE_BODY, style::TEXT_BRIGHT);
        }
        let shown = t
            .rows
            .iter()
            .enumerate()
            .skip(page * per_page)
            .take(per_page);
        for (i, row) in shown {
            let top = ledger::ROW_Y + (i - page * per_page) as f64 * t.row_h;
            let middle = top + t.row_h / 2.;
            if row.heading {
                let words = row.group.as_deref().unwrap_or_default();
                let (y, size) = (middle - 10., style::TYPE_BODY);
                ledger::say_centred(draws, y, words, size, style::TEXT_BRIGHT);
                continue;
            }
            let place = (left, top + 1., t.width(), t.row_h - 2.);
            if let Some(color) = row.frame {
                ledger::outline(draws, place, color);
            }
            if i == *selected {
                let inside = (place.0 + 1., place.1 + 1., place.2 - 2., place.3 - 2.);
                ledger::outline(draws, inside, style::TEXT_BRIGHT);
            }
            for (cell, (x, w)) in row.cells.iter().zip(&t.columns) {
                let mut cell = cell.clone();
                if row.warn {
                    for piece in &mut cell {
                        if let ledger::Look::Words(_, _, color) = &mut piece.look {
                            *color = style::WARN;
                        }
                    }
                }
                ledger::draw_cell(draws, left + x + 6., middle, w - 10., &cell);
            }
        }
        for (x, y, room, cell) in &t.side {
            ledger::draw_cell(draws, left + x, *y, *room, cell);
        }
        for (i, line) in t.footer.iter().enumerate() {
            let at = (left + 6., ledger::FOOT_Y + i as f64 * ledger::FOOT_STEP);
            let room = ledger::WIDE - 12.;
            ledger::say(draws, at, line, style::TYPE_SMALL, style::TEXT_DIM, room);
        }
        let all = t.rows.iter().filter(|r| !r.heading).count();
        let before = t.rows.iter().take(selected + 1);
        let here = before.filter(|r| !r.heading).count();
        let words = format!("Row {here}/{all} · page {}/{pages}", page + 1);
        let x = left + ledger::WIDE - ledger::width(&words, style::TYPE_SMALL);
        draws.push(text(x, 131., &words, style::TYPE_SMALL, style::TEXT));
    }

    /// Keys that exist only inside a report; `None` leaves the key to the generic code.
    pub(super) fn report_key(&mut self, key: &str) -> Option<Result<(), String>> {
        let here = self.page_open()?;
        if let Some((_, _, to)) = ledger::PAGES.iter().find(|p| p.0 == key) {
            return Some(self.action(to.action()));
        }
        if !matches!(here, ledger::Page::Of(_)) {
            return None;
        }
        let page = self.open_table().map_or(1, |t| t.per_page()) as isize;
        match key {
            "ArrowDown" => self.report_select(1),
            "ArrowUp" => self.report_select(-1),
            "PageDown" => self.report_select(page),
            "PageUp" => self.report_select(-page),
            "s" => self.report_sort(None),
            "v" => self.report_turn(),
            _ => return None,
        }
        Some(Ok(()))
    }

    /// The city itself, as it stands on the map.
    fn city_cell(&self, slot: usize, name: &str) -> Cell {
        let v = self.view();
        let city = v
            .as_ref()
            .and_then(|v| v.observation.cities.iter().find(|c| c.index == slot));
        let mut out = vec![words_at(58., 0., name, style::TYPE_SMALL, style::TEXT)];
        if let Some(c) = city {
            let sprite = self.city_sprite(c.owner, c.size, (c.x, c.y), c.size > 7);
            out.push(picture_at(0., 0., &sprite, 48., 36.));
        }
        out
    }

    /// What is in production: its picture and its name. Units and wonders in the colours the original gives them.
    fn item_cell(&self, item: i8) -> (Cell, String) {
        let name = self.item_name(item);
        let (sprite, w, h, color) = match engine::scripts::unit_in_item(item) {
            Some(unit) => (format!("unit-{unit}"), 34., 34., "#e8b4a0"),
            None => {
                let id = -i32::from(item);
                let color = if id > 38 { "#a8c8ff" } else { style::TEXT };
                (format!("improvement-{id}"), 36., 20., color)
            }
        };
        let mut out = vec![words_at(42., 0., &name, style::TYPE_SMALL, color)];
        if self.has_picture(&sprite) {
            out.push(picture_at(18. - w / 2., 0., &sprite, w, h));
        }
        (out, name)
    }

    fn city_status(&self, rows: Vec<engine::human::CityStatusRow>) -> Table {
        let one = |r: engine::human::CityStatusRow| {
            let (build, name) = self.item_cell(r.item);
            let required = r.required.map_or("–".into(), |n| n.to_string());
            let turns = r.turns.map_or("–".into(), |n| n.to_string());
            TableRow {
                cells: vec![
                    self.city_cell(r.city.slot, &r.name),
                    number(r.size),
                    figure(&format!("{:+}", r.food_surplus), "yield-food"),
                    figure(&r.shields.to_string(), "yield-shield"),
                    figure(&r.trade.to_string(), "yield-trade"),
                    number(r.science),
                    number(r.taxes),
                    number(r.luxuries),
                    build,
                    cell(&format!("{}/{required}", r.stored)),
                    cell(&turns),
                ],
                keys: vec![
                    text_key(&r.name),
                    num_key(i64::from(r.size)),
                    num_key(i64::from(r.food_surplus)),
                    num_key(i64::from(r.shields)),
                    num_key(i64::from(r.trade)),
                    num_key(i64::from(r.science)),
                    num_key(i64::from(r.taxes)),
                    num_key(i64::from(r.luxuries)),
                    text_key(&name),
                    num_key(i64::from(r.stored)),
                    num_key(r.turns.map_or(i64::MAX, i64::from)),
                ],
                city: Some(r.city),
                warn: r.disorder,
                ..Default::default()
            }
        };
        Table {
            headers: heads(&[
                "City", "Size", "Food", "Shields", "Trade", "Sci", "Tax", "Lux", "Building",
                "Progress", "Turns",
            ]),
            columns: layout(&[186., 46., 58., 66., 62., 46., 46., 46., 172., 76., 52.]),
            row_h: 39.,
            footer: vec![
                "Food is what is left over. Orange rows are in disorder. A click or Enter opens the city.".into(),
            ],
            side: Vec::new(),
            rows: rows.into_iter().map(one).collect(),
        }
    }

    fn unit_cell(&self, kind: u8) -> (Cell, String) {
        let name = self.item_name(kind as i8);
        let mut out = vec![words_at(48., 0., &name, style::TYPE_SMALL, style::TEXT)];
        let sprite = format!("unit-{kind}");
        if self.has_picture(&sprite) {
            out.push(picture_at(2., 0., &sprite, 38., 38.));
        }
        (out, name)
    }

    /// The original's words for what a unit can do, in its order (`0x425349..0x42556b`).
    fn abilities(&self, r: &engine::human::DefenseRow) -> Vec<String> {
        const AIR: u8 = 1;
        let mut out = Vec::new();
        if r.hold > 0 {
            out.push(format!("{} {}", self.label(0x15c, "Carry"), r.hold));
        }
        if r.flags & 0x10 != 0 {
            out.push(self.label(0x15e, "Air to Air"));
        } else if r.domain == AIR {
            out.push(self.label(0x15d, "Air"));
        }
        for (bit, label, ours) in [
            (0x1, 0x15f, "See 2"),
            (0x2, 0x160, "Ign. ZOC"),
            (0x40, 0x161, "Ign. Walls"),
            (0x4, 0x162, "Amphibious"),
            (0x8, 0x163, "Carry Missiles"),
            (0x80, 0x164, "Carry Air"),
            (0x100, 0x165, "Paradrop"),
            (0x200, 0x166, "All as Road"),
            (0x400, 0x167, "x2 vs. Horse"),
            (0x2000, 0x168, "x2 vs. Air"),
            (0x20, 0x169, "Coastal"),
            (0x800, 0x16a, "Fundamentalism only"),
            (0x4000, 0x16b, "Subs"),
        ] {
            if r.flags & bit != 0 {
                out.push(self.label(label, ours));
            }
        }
        out
    }

    fn support_line(&self) -> String {
        let Some(l) = &self.loaded else {
            return String::new();
        };
        let support = l.session.defense_support();
        format!(
            "Support: {} units are homed in {} cities ({} shields a turn); {} have no home city.",
            support.homed,
            support.cities.iter().filter(|c| c.units > 0).count(),
            support.shields,
            support.homeless
        )
    }

    fn own_losses(&self) -> String {
        let lost = self.loaded.as_ref().map(|l| l.session.casualties());
        self.casualties_said(&lost.unwrap_or_default())
    }

    fn defense_table(&self, rows: Vec<engine::human::DefenseRow>) -> Table {
        const ABLE: f64 = 300.;
        let one = |r: engine::human::DefenseRow| {
            let (unit, name) = self.unit_cell(r.unit_type);
            let abilities = self.abilities(&r);
            let mut lines: Vec<String> = vec![String::new()];
            for (i, word) in abilities.iter().enumerate() {
                let word = match i + 1 < abilities.len() {
                    true => format!("{word}, "),
                    false => word.clone(),
                };
                let last = lines.last().map_or("", String::as_str);
                if ledger::width(&(last.to_string() + &word), style::TYPE_SMALL) > ABLE - 10. {
                    lines.push(String::new());
                }
                if let Some(last) = lines.last_mut() {
                    *last += &word;
                }
            }
            lines.truncate(2);
            let top = if lines.len() > 1 { -8. } else { 0. };
            let line = |(i, l): (usize, &String)| {
                words_at(
                    0.,
                    top + 16. * i as f64,
                    l.trim_end(),
                    style::TYPE_SMALL,
                    "#a8c8ff",
                )
            };
            let able: Cell = lines.iter().enumerate().map(line).collect();
            let count = |n: u32, color| match n {
                0 => cell("–"),
                n => vec![words_at(0., 0., &n.to_string(), style::TYPE_BODY, color)],
            };
            TableRow {
                cells: vec![
                    unit,
                    number(r.attack),
                    number(r.defense),
                    number(r.moves),
                    number(r.hits),
                    number(r.firepower),
                    count(r.active, "#a8c8ff"),
                    count(r.building, "#e8b4a0"),
                    able,
                ],
                keys: vec![
                    text_key(&name),
                    num_key(i64::from(r.attack)),
                    num_key(i64::from(r.defense)),
                    num_key(i64::from(r.moves)),
                    num_key(i64::from(r.hits)),
                    num_key(i64::from(r.firepower)),
                    num_key(i64::from(r.active)),
                    num_key(i64::from(r.building)),
                    text_key(&abilities.join(", ")),
                ],
                ..Default::default()
            }
        };
        Table {
            headers: heads(&[
                "Unit", "Att", "Def", "Move", "Hits", "Fire", "Active", "In prod.", "Abilities",
            ]),
            columns: layout(&[216., 44., 44., 50., 44., 44., 56., 58., ABLE]),
            row_h: 39.,
            rows: rows.into_iter().map(one).collect(),
            footer: vec![
                "The figures are those of the rules; in production counts your cities that build the kind.".into(),
                self.support_line(),
                self.own_losses(),
            ],
            side: Vec::new(),
        }
    }

    /// The losses in battle by the kind of unit: one's own, and those of the civs that one has an embassy with.
    fn losses_table(&self) -> Table {
        let losses = self.loaded.as_ref().map(|l| l.session.losses());
        let losses = losses.unwrap_or(engine::human::Losses {
            civs: Vec::new(),
            rows: Vec::new(),
        });
        let people = |civ: &u8| match &self.loaded {
            Some(l) => l.session.names_of(*civ).plural,
            None => String::new(),
        };
        let one = |(kind, lost): (u8, Vec<u8>)| {
            let (unit, name) = self.unit_cell(kind);
            let figure = |(n, civ): (&u8, &u8)| match n {
                0 => Cell::new(),
                n => {
                    let color = watch::letters(*civ);
                    vec![words_at(0., 0., &n.to_string(), style::TYPE_BODY, color)]
                }
            };
            let figures = lost.iter().zip(&losses.civs).map(figure);
            let keys = lost.iter().map(|&n| num_key(n.into()));
            TableRow {
                cells: std::iter::once(unit).chain(figures).collect(),
                keys: std::iter::once(text_key(&name)).chain(keys).collect(),
                ..Default::default()
            }
        };
        let each = (ledger::WIDE - 216.) / losses.civs.len().max(6) as f64;
        let widths: Vec<f64> = std::iter::once(216.)
            .chain(losses.civs.iter().map(|_| each))
            .collect();
        Table {
            headers: std::iter::once("Unit".to_string())
                .chain(losses.civs.iter().map(people))
                .collect(),
            columns: layout(&widths),
            row_h: 39.,
            rows: losses.rows.clone().into_iter().map(one).collect(),
            footer: vec![
                "Units lost in battle, your own first; of the others an embassy tells.".into(),
                self.own_losses(),
            ],
            side: Vec::new(),
        }
    }

    /// Whose faces a civ's citizens have: 0 ancient, 1 renaissance, 2 industrial, 3 modern (`0x43ab23`).
    fn age_of_faces(techs: &[u8]) -> u8 {
        let knows = |a: usize| techs.get(a / 8).is_some_and(|b| b >> (a % 8) & 1 != 0);
        match () {
            _ if knows(24) && knows(5) => 3,
            _ if knows(37) => 2,
            _ if knows(38) && knows(60) => 1,
            _ => 0,
        }
    }

    fn attitude_table(&self, rows: Vec<engine::human::AttitudeRow>) -> Table {
        const FACES: f64 = 432.;
        let age = self
            .view()
            .map_or(0, |v| Self::age_of_faces(&v.observation.techs));
        let drawn = self.has_picture("face-0-0");
        let one = |r: engine::human::AttitudeRow| {
            // Men and women by turns through the happy, the content and the unhappy, then the specialists (`0x423f69`).
            let mut columns = Vec::new();
            for (n, first) in [(r.happy, 0), (r.content, 2), (r.unhappy, 4)] {
                for _ in 0..n {
                    columns.push(first + columns.len() % 2);
                }
            }
            for (n, column) in [
                (r.entertainers, 8),
                (r.tax_collectors, 9),
                (r.scientists, 10),
            ] {
                columns.extend(std::iter::repeat_n(column, n.max(0) as usize));
            }
            let step = (FACES - 40.) / (columns.len().max(2) - 1) as f64;
            let step = step.min(28.);
            let face = |(i, column): (usize, &usize)| {
                let sprite = format!("face-{age}-{column}");
                picture_at((i as f64 * step).floor(), 0., &sprite, 27., 30.)
            };
            let faces: Cell = match drawn {
                true => columns.iter().enumerate().map(face).collect(),
                false => cell("(faces come from your installation)"),
            };
            let special = r.entertainers + r.tax_collectors + r.scientists;
            let mut city = self.city_cell(r.city.slot, &r.name);
            // Gold where the city could celebrate, as in the original (`0x424638..0x424695`).
            if r.unhappy == 0 && i32::from(r.size) - r.happy <= i32::from(r.size) / 2 {
                for piece in &mut city {
                    if let ledger::Look::Words(_, _, color) = &mut piece.look {
                        *color = style::GOLD;
                    }
                }
            }
            TableRow {
                cells: vec![
                    city,
                    number(r.size),
                    faces,
                    number(r.happy),
                    number(r.content),
                    number(r.unhappy),
                    number(special),
                ],
                keys: vec![
                    text_key(&r.name),
                    num_key(i64::from(r.size)),
                    num_key(i64::from(r.happy - r.unhappy)),
                    num_key(i64::from(r.happy)),
                    num_key(i64::from(r.content)),
                    num_key(i64::from(r.unhappy)),
                    num_key(i64::from(special)),
                ],
                city: Some(r.city),
                warn: r.disorder,
                ..Default::default()
            }
        };
        Table {
            headers: heads(&[
                "City", "Size", "Citizens", "Happy", "Cont.", "Unh.", "Spec.",
            ]),
            columns: layout(&[186., 46., FACES, 58., 44., 44., 46.]),
            row_h: 39.,
            rows: rows.into_iter().map(one).collect(),
            footer: vec![
                "Happy, content and unhappy citizens, then entertainers, tax collectors and scientists (Spec.).".into(),
                "Gold: most are happy and nobody is unhappy. Orange: in disorder.".into(),
            ],
            side: Vec::new(),
        }
    }

    fn trade_table(
        &self,
        rows: Vec<engine::human::TradeRow>,
        totals: &engine::human::TradeTotals,
        upkeep: &[engine::human::UpkeepRow],
    ) -> Table {
        const SIDE: f64 = 474.;
        const DOWN: usize = 19;
        let one = |r: engine::human::TradeRow| TableRow {
            cells: vec![
                self.city_cell(r.city.slot, &r.name),
                number(r.trade),
                number(r.taxes),
                number(r.science),
                number(r.luxuries),
                number(r.upkeep),
            ],
            keys: vec![
                text_key(&r.name),
                num_key(i64::from(r.trade)),
                num_key(i64::from(r.taxes)),
                num_key(i64::from(r.science)),
                num_key(i64::from(r.luxuries)),
                num_key(i64::from(r.upkeep)),
            ],
            city: Some(r.city),
            ..Default::default()
        };
        // Beside the cities each kind of building that costs something: how many, and what all of them cost.
        let room = (ledger::WIDE - SIDE) / 2.;
        let head = self.label(0x16d, "Maintenance Costs");
        let head = vec![words_at(
            0.,
            0.,
            &head,
            style::TYPE_BODY,
            style::TEXT_BRIGHT,
        )];
        let mut side = vec![(SIDE, ledger::HEAD_Y + 12., 2. * room - 8., head)];
        for (i, u) in upkeep.iter().take(2 * DOWN).enumerate() {
            let sprite = format!("improvement-{}", u.improvement);
            let name = self.item_name(-(u.improvement as i8));
            let words = format!("{} {name} ({})", u.count, u.count * u.each);
            let mut kind = vec![words_at(34., 0., &words, style::TYPE_SMALL, style::TEXT)];
            if self.has_picture(&sprite) {
                kind.push(picture_at(0., 0., &sprite, 29., 16.));
            }
            let x = SIDE + (i / DOWN) as f64 * room;
            let y = ledger::ROW_Y + 11. + (i % DOWN) as f64 * 20.5;
            side.push((x, y, room - 6., kind));
        }
        let v = self.view();
        let cost = v.and_then(|v| v.observation.research.cost).unwrap_or(0);
        let every = match (cost, totals.science) {
            (1.., 1..) => {
                let n = (cost + totals.science - 1) / totals.science;
                let (what, turns) = (
                    self.label(0x170, "Discoveries Every"),
                    self.label(0x171, "Turns"),
                );
                format!(" · {what} {n} {turns}")
            }
            _ => String::new(),
        };
        Table {
            headers: heads(&["City", "Trade", "Tax", "Sci", "Lux", "Upkeep"]),
            columns: layout(&[186., 56., 52., 52., 52., 64.]),
            row_h: 39.,
            rows: rows.into_iter().map(one).collect(),
            footer: vec![
                format!(
                    "Total: taxes +{} · upkeep −{} · net {:+} per turn · science {} · luxury {}{every}",
                    totals.taxes,
                    totals.upkeep,
                    totals.net(),
                    totals.science,
                    totals.luxuries
                ),
                format!(
                    "Treasury {}. Taxes are credited only outside Anarchy and disorder.",
                    totals.treasury
                ),
            ],
            side,
        }
    }

    /// What each city supplies and demands. What a route carries already stands in brackets, as in the city.
    fn goods_table(&self, rows: Vec<engine::human::TradeRow>) -> Table {
        let known = rows.iter().any(|r| r.goods.is_some());
        let rules = self.loaded.as_ref().map(|l| &l.resources.rules);
        let names = rules.map(|r| r.caravan_commodities()).unwrap_or_default();
        let said = |goods: [i8; 3]| {
            let name = |&n: &i8| {
                let name = names
                    .get(usize::from(n.unsigned_abs()))
                    .copied()
                    .unwrap_or("?");
                match n < 0 {
                    true => format!("({name})"),
                    false => name.to_string(),
                }
            };
            goods.iter().map(name).collect::<Vec<_>>().join(", ")
        };
        let one = |r: engine::human::TradeRow| {
            let supply = r.goods.map_or(String::new(), |g| said(g.supply));
            let demand = r.goods.map_or(String::new(), |g| said(g.demand));
            TableRow {
                cells: vec![
                    self.city_cell(r.city.slot, &r.name),
                    cell(&supply),
                    cell(&demand),
                ],
                keys: vec![text_key(&r.name), text_key(&supply), text_key(&demand)],
                city: Some(r.city),
                ..Default::default()
            }
        };
        Table {
            headers: heads(&["City", "Supplies", "Demands"]),
            columns: layout(&[216., 320., 320.]),
            row_h: 39.,
            rows: rows.into_iter().map(one).collect(),
            footer: vec![match known {
                true => "In brackets what a trade route carries already.".into(),
                false => "What your cities supply and demand is known with Trade.".into(),
            }],
            side: Vec::new(),
        }
    }

    /// The four headings of `Game.txt` `@WONDERS`; seven wonders stand under each (`0x427fb1`, `0x4281c2`).
    fn wonder_age(&self, age: usize) -> String {
        let ours = ["Ancient", "Renaissance", "Industrial", "Modern"];
        let native = self
            .game_box("WONDERS")
            .and_then(|b| b.text.get(age).cloned());
        let native = native.filter(|n| !n.trim().is_empty());
        native.unwrap_or_else(|| format!("{} Wonders", ours[age.min(3)]))
    }

    fn world_wonders(
        &self,
        rows: Vec<engine::human::WorldWonderRow>,
        own: u8,
        cities: &[Entity],
    ) -> Table {
        let people = |civ: u8| match self.loaded.as_ref() {
            Some(l) => l.session.names_of(civ).plural,
            None => String::new(),
        };
        let one = |r: engine::human::WorldWonderRow| {
            let id = usize::from(r.wonder);
            let name = self.item_name(-(r.wonder as i8 + 40));
            // One that is lost has the barbarians' red (`0x4282ce`).
            let (city, civ, letters, color) = match &r.city {
                Some((_, city, civ)) => {
                    let mut people = people(*civ);
                    if *civ == own {
                        people += " (you)";
                    }
                    let letters = watch::letters(*civ);
                    (city.clone(), people, letters, watch::color(*civ))
                }
                None => {
                    let lost = self.label(0xac, "Lost");
                    (lost, String::new(), LOST, LOST)
                }
            };
            let said = |s: &str| vec![words_at(0., 0., s, style::TYPE_BODY, letters)];
            let mut wonder = vec![words_at(66., 0., &name, style::TYPE_BODY, letters)];
            let sprite = format!("improvement-{}", id + 40);
            if self.has_picture(&sprite) {
                wonder.push(picture_at(4., 0., &sprite, 54., 30.));
            }
            let mine = r.city.as_ref().filter(|c| c.2 == own);
            TableRow {
                cells: vec![wonder, said(&city), said(&civ)],
                keys: vec![num_key(id as i64), text_key(&city), text_key(&civ)],
                city: mine.and_then(|c| cities.iter().find(|e| e.slot == c.0).copied()),
                frame: Some(color),
                group: Some(self.wonder_age(id / 7)),
                ..Default::default()
            }
        };
        Table {
            headers: heads(&["Wonder", "City", "Civilization"]),
            columns: layout(&[400., 220., 236.]),
            row_h: 39.,
            footer: vec![match rows.is_empty() {
                true => self.label(0x125, "None yet"),
                false => {
                    "All wonders that stand or stood. A click or Enter opens a city of your own."
                        .into()
                }
            }],
            side: Vec::new(),
            rows: rows.into_iter().map(one).collect(),
        }
    }
}

/// The red of what is lost.
const LOST: &str = "#ff6a5a";
