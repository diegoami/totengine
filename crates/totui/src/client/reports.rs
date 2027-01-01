//! Own-civilization reports (#201/#202): City status (F1), Defense (F2) and
//! Trade (F5), shared by both adapters. Rows come from the engine's immutable
//! report views; sorting, selection and paging are presentation only, and
//! opening a report never submits a command. An own-city row drills into the
//! city workspace and Esc returns to the same report, sort and selection.
use super::ledger::{self, cell, figure, picture_at, words_at, Cell, Look, Piece};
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
    if t.rows.is_empty() {
        return;
    }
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
            Report::RankedCities(rows) => self.top_five(rows, &whose),
            Report::Score { .. } if !self.second_page => self.own_score(),
            Report::Score { rows, .. } => self.powers(rows, &whose),
            Report::Demographics(rows) => self.demographics(&rows, &whose),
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
        // An open choice, as of the next advance, is no reason to refuse: a report only shows.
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
            Some(c) => (c.min(columns.saturating_sub(1)), false),
            // `S`: next column.
            None => ((sort + 1) % columns.max(1), false),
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
            ReportFamily::Score => ((usize::MAX, "Own Score"), (usize::MAX, "All Civilizations")),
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
        self.focus_button = self.buttons().len().saturating_sub(2);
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
        let sorted = (*sort).min(t.headers.len().saturating_sub(1));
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
        if t.rows.is_empty() && t.side.is_empty() {
            let (y, s) = (ledger::ROW_Y + 12., "Nothing to report yet.");
            ledger::say_centred(draws, y, s, style::TYPE_BODY, style::text_bright());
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
                ledger::say_centred(draws, y, words, size, style::text_bright());
                continue;
            }
            let place = (left, top + 1., t.width(), t.row_h - 2.);
            if let Some(color) = row.frame {
                ledger::outline(draws, place, color);
            }
            if i == *selected {
                let inside = (place.0 + 1., place.1 + 1., place.2 - 2., place.3 - 2.);
                ledger::outline(draws, inside, style::text_bright());
            }
            for (cell, (x, w)) in row.cells.iter().zip(&t.columns) {
                let mut cell = cell.clone();
                if row.warn {
                    for piece in &mut cell {
                        if let ledger::Look::Words(_, _, color) = &mut piece.look {
                            *color = style::warn();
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
            ledger::say(draws, at, line, style::TYPE_SMALL, style::text_dim(), room);
        }
        let all = t.rows.iter().filter(|r| !r.heading).count();
        let before = t.rows.iter().take(selected + 1);
        let here = before.filter(|r| !r.heading).count();
        if all == 0 {
            return;
        }
        let words = format!("Row {here}/{all} · page {}/{pages}", page + 1);
        let x = left + ledger::WIDE - ledger::width(&words, style::TYPE_SMALL);
        draws.push(text(x, 131., &words, style::TYPE_SMALL, style::text()));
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
        let mut out = vec![words_at(54., 0., name, ledger::ROWS, style::text())];
        if let Some(c) = city {
            let sprite = self.city_sprite(c.owner, c.size, (c.x, c.y), c.size > 7);
            out.push(picture_at(0., 0., &sprite, 48., 36.));
        }
        out
    }

    /// The same with what the city counts for, where objectives decide.
    fn counting_city_cell(&self, slot: usize, name: &str) -> Cell {
        let mut out = self.city_cell(slot, name);
        let words = self.view().and_then(|v| self.objective_words(&v, slot));
        if let Some(words) = words {
            out[0].dy = -8.;
            out.push(words_at(54., 9., &words, style::TYPE_SMALL, style::gold()));
        }
        out
    }

    /// What is in production: its picture and its name. Units and wonders in the colours the original gives them.
    fn item_cell(&self, item: i8) -> (Cell, String) {
        let name = self.item_name(item);
        let (sprite, w, h, color) = match engine::scripts::unit_in_item(item) {
            Some(unit) => (format!("unit-{unit}"), 34., 34., style::building()),
            None => {
                let id = -i32::from(item);
                let color = if id > 38 {
                    style::active()
                } else {
                    style::text()
                };
                (format!("improvement-{id}"), 36., 20., color)
            }
        };
        let mut out = vec![words_at(40., 0., &name, ledger::ROWS, color)];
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
                    self.counting_city_cell(r.city.slot, &r.name),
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
        let mut out = vec![words_at(46., 0., &name, ledger::ROWS, style::text())];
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
                if ledger::width(&(last.to_string() + &word), ledger::ROWS) > ABLE - 10. {
                    lines.push(String::new());
                }
                if let Some(last) = lines.last_mut() {
                    *last += &word;
                }
            }
            lines.truncate(2);
            let top = if lines.len() > 1 { -9. } else { 0. };
            let line = |(i, l): (usize, &String)| {
                words_at(
                    0.,
                    top + 18. * i as f64,
                    l.trim_end(),
                    ledger::ROWS,
                    style::active(),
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
                    count(r.active, style::active()),
                    count(r.building, style::building()),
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

    /// The faces of a city's citizens in `room`: men and women by turns through the happy, the content and the unhappy, then
    /// the specialists (`0x423f69`). Nothing where the pictures are missing.
    fn faces(
        &self,
        age: u8,
        [happy, content, unhappy]: [i32; 3],
        special: [i32; 3],
        room: f64,
    ) -> Cell {
        if !self.has_picture("face-0-0") {
            return Cell::new();
        }
        let columns = face_columns([happy, content, unhappy], special);
        let step = (room - 40.) / (columns.len().max(2) - 1) as f64;
        let step = step.min(28.);
        let face = |(i, column): (usize, &usize)| {
            let sprite = format!("face-{age}-{column}");
            picture_at((i as f64 * step).floor(), 0., &sprite, 27., 30.)
        };
        columns.iter().enumerate().map(face).collect()
    }

    fn attitude_table(&self, rows: Vec<engine::human::AttitudeRow>) -> Table {
        const FACES: f64 = 432.;
        let age = self
            .view()
            .map_or(0, |v| engine::city_look::age_of_faces(&v.observation.techs));
        let one = |r: engine::human::AttitudeRow| {
            let specialists = [r.entertainers, r.tax_collectors, r.scientists];
            let moods = [r.happy, r.content, r.unhappy];
            let mut faces = self.faces(age, moods, specialists, FACES);
            if faces.is_empty() {
                faces = cell("(faces come from your installation)");
            }
            let special = r.entertainers + r.tax_collectors + r.scientists;
            let mut city = self.city_cell(r.city.slot, &r.name);
            // Gold where the city could celebrate, as in the original (`0x424638..0x424695`).
            if r.unhappy == 0 && i32::from(r.size) - r.happy <= i32::from(r.size) / 2 {
                for piece in &mut city {
                    if let ledger::Look::Words(_, _, color) = &mut piece.look {
                        *color = style::gold();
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
                number(r.taxes),
                number(r.science),
                number(r.luxuries),
                number(r.trade),
                number(r.upkeep),
            ],
            keys: vec![
                text_key(&r.name),
                num_key(i64::from(r.taxes)),
                num_key(i64::from(r.science)),
                num_key(i64::from(r.luxuries)),
                num_key(i64::from(r.trade)),
                num_key(i64::from(r.upkeep)),
            ],
            city: Some(r.city),
            ..Default::default()
        };
        // Beside the cities each kind of building that costs something: how many, and what all of them cost.
        let across = if upkeep.len() > DOWN { 2. } else { 1. };
        let room = (ledger::WIDE - SIDE) / across;
        let head = self.label(0x16d, "Maintenance Costs");
        let head = vec![words_at(
            0.,
            0.,
            &head,
            style::TYPE_BODY,
            style::text_bright(),
        )];
        let mut side = vec![(SIDE, ledger::HEAD_Y + 12., ledger::WIDE - SIDE - 8., head)];
        for (i, u) in upkeep.iter().take(2 * DOWN).enumerate() {
            let sprite = format!("improvement-{}", u.improvement);
            let name = self.item_name(-(u.improvement as i8));
            // A long name gives way to the figure, never the other way round.
            let cost = format!(" ({})", u.count * u.each);
            let whole = format!("{} {name}{cost}", u.count);
            let small = ledger::fitting(&whole, ledger::ROWS, room - 40.);
            let left = room - 6. - 34. - ledger::width(&cost, small);
            let words = ledger::cut(&format!("{} {name}", u.count), small, left) + &cost;
            let mut kind = vec![words_at(34., 0., &words, small, style::text())];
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
            headers: heads(&["City", "Tax", "Sci", "Lux", "Trade", "Upkeep"]),
            columns: layout(&[186., 52., 52., 52., 56., 64.]),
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

    /// The five cities that count most (`0x42954b`), with their citizens and their wonders.
    fn top_five(
        &self,
        rows: Vec<engine::human::RankedCityRow>,
        whose: &dyn Fn(u8) -> String,
    ) -> Table {
        const FACES: f64 = 240.;
        const WONDERS: f64 = 172.;
        let own = self.view().map(|v| v.observation.civ);
        let cities = self.view().map(|v| v.cities).unwrap_or_default();
        let one = |r: engine::human::RankedCityRow| {
            let letters = watch::letters(r.civ);
            let sprite = self.city_sprite(r.civ, r.size, r.at, r.size > 7);
            let city = vec![
                picture_at(0., 0., &sprite, 64., 48.),
                words_at(72., 0., &r.name, style::TYPE_BODY, letters),
            ];
            let civ = whose(r.civ);
            let special: i32 = r.specialists.iter().sum();
            let content = (i32::from(r.size) - r.happy - r.unhappy - special).max(0);
            let moods = [r.happy, content, r.unhappy];
            let mut faces = self.faces(r.faces, moods, r.specialists, FACES);
            if faces.is_empty() {
                faces = cell(&format!("{} happy, {} unhappy", r.happy, r.unhappy));
            }
            // As large as there is room for all of them.
            let (w, h, across) = match r.wonders.len() {
                0..=6 => (50., 28., 3),
                7..=15 => (29., 16., 5),
                _ => (15., 8., 9),
            };
            let down = r.wonders.len().div_ceil(across) as f64;
            let wonder = |(i, id): (usize, &u8)| {
                let x = (i % across) as f64 * (w + 3.);
                let y = ((i / across) as f64 - (down - 1.) / 2.) * (h + 3.);
                picture_at(x, y, &format!("improvement-{}", id + 40), w, h)
            };
            let mut wonders: Cell = r.wonders.iter().enumerate().map(wonder).collect();
            if !self.has_picture("improvement-40") && !wonders.is_empty() {
                wonders = number(r.wonders.len());
            }
            let mine = own == Some(r.civ);
            let entity = cities.iter().find(|e| mine && e.slot == r.slot);
            TableRow {
                cells: vec![
                    vec![words_at(
                        4.,
                        0.,
                        &format!("{}.", r.rank),
                        style::TYPE_BODY,
                        letters,
                    )],
                    city,
                    vec![words_at(0., 0., &civ, style::TYPE_BODY, letters)],
                    vec![words_at(
                        0.,
                        0.,
                        &r.size.to_string(),
                        style::TYPE_BODY,
                        letters,
                    )],
                    faces,
                    wonders,
                ],
                keys: vec![
                    num_key(i64::from(r.rank)),
                    text_key(&r.name),
                    text_key(&civ),
                    num_key(i64::from(r.size)),
                    num_key(i64::from(r.happy - r.unhappy)),
                    num_key(r.wonders.len() as i64),
                ],
                city: entity.copied(),
                frame: Some(watch::color(r.civ)),
                ..Default::default()
            }
        };
        Table {
            headers: heads(&["No.", "City", "Civilization", "Size", "Citizens", "Wonders"]),
            columns: layout(&[44., 200., 154., 46., FACES, WONDERS]),
            row_h: 78.,
            rows: rows.into_iter().map(one).collect(),
            footer: vec![
                "A city counts its size, more with happy and less with unhappy citizens, and ten for each wonder.".into(),
                "The cities of all are listed, as in the original. A click or Enter opens one of your own.".into(),
            ],
            side: Vec::new(),
        }
    }

    /// The person's own score (`0x42b78e`): what makes it up, or by objectives where those decide.
    fn own_score(&self) -> Table {
        const LINE: f64 = 24.;
        let mut side: Vec<(f64, f64, f64, Cell)> = Vec::new();
        let (left, room) = (24., ledger::WIDE - 48.);
        let mut y = ledger::HEAD_Y + 16.;
        let say = |side: &mut Vec<_>, y: f64, words: &str, size: u32, color: &'static str| {
            let words = ledger::cut(words, size, room);
            let x = left + (room - ledger::width(&words, size)) / 2.;
            side.push((
                x.round(),
                y,
                room,
                vec![words_at(0., 0., &words, size, color)],
            ));
        };
        let standing = self
            .loaded
            .as_ref()
            .map(|l| l.session.standing(result::installed_rule(&self.home)));
        let mut footer = Vec::new();
        if let Some(standing) = standing {
            let score = &standing.score;
            let scenario = self
                .loaded
                .as_ref()
                .is_some_and(|l| l.session.scenario_origin().is_some());
            if standing.complete {
                let words = self.label(0x1c9, "SCORING COMPLETE");
                say(
                    &mut side,
                    y + 40.,
                    &words,
                    style::TYPE_TITLE,
                    style::text_bright(),
                );
            } else if let Some(o) = &standing.objectives {
                for (kind, words) in self.score_by_objectives(o) {
                    let (size, color, step) = match kind {
                        0 => (style::TYPE_BODY, style::text(), LINE),
                        1 => (style::TYPE_BODY, style::active(), LINE),
                        _ => (style::TYPE_TITLE, style::gold(), 34.),
                    };
                    y += step;
                    say(&mut side, y, &words, size, color);
                    // A little apart from what stands above.
                    if kind == 2 {
                        y += 8.;
                    }
                }
            } else {
                y = self.score_people(&mut side, left, room);
                for (words, value) in self.score_parts(score) {
                    y += LINE;
                    let color = if value < 0 {
                        style::warn()
                    } else {
                        style::text()
                    };
                    say(
                        &mut side,
                        y,
                        &format!("{words}: {value}"),
                        style::TYPE_BODY,
                        color,
                    );
                }
            }
            if !standing.complete {
                let (label, ours) = match score.is_bonus() {
                    true => (0x198, "Bonus Score"),
                    false => (0x197, "Total Score"),
                };
                let mut words = format!("{}: {}", self.label(label, ours), score.final_score());
                if scenario {
                    words += &format!("   {}", self.label(0x1a2, "SCENARIO"));
                }
                say(
                    &mut side,
                    y + 36.,
                    &words,
                    style::TYPE_TITLE,
                    style::text_bright(),
                );
            }
            footer.push("The score as it stands now. The other page compares all civilizations by their power.".into());
        }
        Table {
            headers: Vec::new(),
            columns: Vec::new(),
            row_h: LINE,
            rows: Vec::new(),
            footer,
            side,
        }
    }

    /// All civs in play by the power that the computer players weigh. What makes it up is told where the original would tell
    /// it: of oneself, and where one has an embassy.
    fn powers(&self, rows: Vec<engine::human::ScoreRow>, whose: &dyn Fn(u8) -> String) -> Table {
        let own = self.view().map(|v| v.observation.civ);
        let known = self
            .loaded
            .as_ref()
            .map(|l| l.session.foreign_report().civs);
        let known = known.unwrap_or_default();
        let rule = engine::victory::ObjectiveCountRule::Original;
        let session = self.loaded.as_ref().map(|l| &l.session);
        let by_objectives = session.is_some_and(|s| s.standing(rule).objectives.is_some());
        let one = |r: engine::human::ScoreRow| {
            let told =
                own == Some(r.civ) || known.iter().any(|c| c.civ == r.civ && c.known.is_some());
            let civ = whose(r.civ);
            let said = |s: &str, color| vec![words_at(0., 0., s, style::TYPE_BODY, color)];
            let figure = |n: i32| match told {
                true => said(&n.to_string(), style::text()),
                false => said("–", style::text_dim()),
            };
            let key = |n: i32| num_key(if told { n.into() } else { i64::MIN });
            let figures = [r.score, r.advances, r.population, r.treasury];
            let name = said(&civ, watch::letters(r.civ));
            TableRow {
                cells: std::iter::once(name).chain(figures.map(figure)).collect(),
                keys: std::iter::once(text_key(&civ))
                    .chain(figures.map(key))
                    .collect(),
                ..Default::default()
            }
        };
        Table {
            headers: heads(&["Civilization", "Power", "Advances", "Population", "Gold"]),
            columns: layout(&[316., 130., 130., 140., 140.]),
            row_h: 30.,
            rows: rows.into_iter().map(one).collect(),
            footer: vec![
                match by_objectives {
                    true => "Two for each objective: so the computer players weigh each other.".into(),
                    false => "Standard score = 3×advances + 8×population + treasury÷32, by which the computer players weigh each other.".into(),
                },
                "The figures of others are known through an embassy. This page is ours; the original shows your own score alone.".into(),
            ],
            side: Vec::new(),
        }
    }

    /// All citizens city by city and the own wonders, down to where the figures begin.
    fn score_people(&self, side: &mut Vec<(f64, f64, f64, Cell)>, left: f64, room: f64) -> f64 {
        const STEP: f64 = 20.;
        const DOWN: f64 = 20.;
        const LINES: usize = 5;
        let Some(l) = &self.loaded else {
            return ledger::ROW_Y;
        };
        let mut y = ledger::HEAD_Y + 18.;
        let age = self
            .view()
            .map_or(0, |v| engine::city_look::age_of_faces(&v.observation.techs));
        if self.has_picture("face-0-0") {
            let Report::Attitude(cities) = l.session.any_report(ReportFamily::Attitude) else {
                return y;
            };
            let all = cities.iter().flat_map(|r| {
                let specialists = [r.entertainers, r.tax_collectors, r.scientists];
                face_columns([r.happy, r.content, r.unhappy], specialists)
            });
            let across = ((room - 40.) / STEP) as usize;
            let all: Vec<usize> = all.collect();
            for line in all.chunks(across).take(LINES) {
                let face = |(i, column): (usize, &usize)| {
                    let sprite = format!("face-{age}-{column}");
                    picture_at(i as f64 * STEP, 0., &sprite, 27., 30.)
                };
                side.push((left, y, room, line.iter().enumerate().map(face).collect()));
                y += DOWN;
            }
            y += 14.;
        }
        let own = self.view().map(|v| v.observation.civ);
        let Report::WorldWonders(wonders) = l.session.any_report(ReportFamily::Wonders) else {
            return y;
        };
        let mine = wonders
            .iter()
            .filter(|w| w.city.as_ref().map(|c| c.2) == own);
        let mine: Vec<_> = mine.collect();
        const EACH: f64 = 200.;
        for line in mine.chunks(4) {
            for (i, w) in line.iter().enumerate() {
                let name = self.item_name(-(w.wonder as i8 + 40));
                let sprite = format!("improvement-{}", w.wonder + 40);
                let mut cell = vec![words_at(42., 0., &name, style::TYPE_SMALL, style::text())];
                if self.has_picture(&sprite) {
                    cell.push(picture_at(0., 0., &sprite, 36., 20.));
                }
                side.push((left + i as f64 * EACH, y, EACH - 6., cell));
            }
            y += 23.;
        }
        y
    }

    /// The thirteen lines of the original (`0x429d77`): the own figure, the rank, and whose the best is where an embassy tells.
    fn demographics(
        &self,
        rows: &[engine::demographics::Shown; 13],
        whose: &dyn Fn(u8) -> String,
    ) -> Table {
        use engine::demographics::Line;
        const RANKS: [&str; 8] = ["1st", "2nd", "3rd", "4th", "5th", "6th", "7th", "8th"];
        let ours = [
            "Approval Rating:",
            "Population:",
            "GNP:",
            "Mfg. Goods:",
            "Land Area:",
            "Literacy:",
            "Disease:",
            "Pollution:",
            "Life Expectancy:",
            "Family Size:",
            "Military Service:",
            "Annual Income:",
            "Productivity:",
        ];
        let digits = |n: i32, zeros: &str| match n {
            0 => "0".to_string(),
            n => {
                let sign = if n < 0 { "-" } else { "" };
                let whole = format!("{}{zeros}", n.unsigned_abs()).parse().unwrap_or(0);
                format!("{sign}{}", chrome::group_digits(whole))
            }
        };
        let label = |index: usize, ours: &str| self.label(index, ours).trim().to_string();
        // What stands behind a figure; the best one's is shorter, as in the original.
        let worded = |line: Line, n: i32, best: bool| match line {
            Line::Approval | Line::Literacy | Line::Disease => format!("{n}%"),
            Line::Population => digits(n, "0000"),
            Line::Gnp if best => format!("{}M$", digits(n, "")),
            Line::Gnp => format!("{} {} $", digits(n, ""), label(0x188, "million")),
            Line::Goods => format!("{} {}", digits(n, ""), label(0x182, "Mtons")),
            Line::Land => format!("{} {}", digits(n, "000"), label(0x183, "sq. miles")),
            Line::Pollution => format!("{} {}", digits(n, "0"), label(0x184, "tons")),
            Line::LifeExpectancy | Line::MilitaryService => {
                format!("{n} {}", label(0x185, "years"))
            }
            Line::FamilySize if best => format!("{n} {}", label(0x187, "children")),
            Line::FamilySize => {
                let sign = if n < 0 { "-" } else { "" };
                let n = n.unsigned_abs();
                format!("{sign}{}.{} {}", n / 10, n % 10, label(0x187, "children"))
            }
            Line::Income => format!("{} $ {}", digits(n, ""), label(0x189, "per capita")),
            Line::Productivity => digits(n, ""),
        };
        let own = self.view().map(|v| v.observation.civ).unwrap_or(0);
        let one = |(i, r): (usize, &engine::demographics::Shown)| {
            let name = label(0x175 + i, ours[i]);
            let rank = usize::from(r.rank);
            let first = rank == 1;
            let place = label(0x189 + rank, RANKS[rank.clamp(1, 8) - 1]);
            let (best, color, by) = match r.best {
                Some((civ, n)) => {
                    let words = format!("{}: {}", whose(civ), worded(r.line, n, true));
                    (words, watch::letters(civ), i64::from(civ))
                }
                None if first => (String::new(), style::text(), 0),
                None => (label(0x91, "No Embassy"), style::text_dim(), 8),
            };
            let said = |s: &str, color| vec![words_at(0., 0., s, style::TYPE_BODY, color)];
            TableRow {
                cells: vec![
                    said(name.trim_end_matches(':'), style::text_bright()),
                    said(&worded(r.line, r.own, false), watch::letters(own)),
                    said(&place, if first { style::gold() } else { style::text() }),
                    said(&best, color),
                ],
                keys: vec![
                    num_key(i as i64),
                    num_key(i64::from(r.own)),
                    num_key(i64::from(r.rank)),
                    num_key(by),
                ],
                ..Default::default()
            }
        };
        Table {
            headers: heads(&["Category", "You", "Rank", "The best"]),
            columns: layout(&[226., 236., 74., 320.]),
            row_h: 30.,
            rows: rows.iter().enumerate().map(one).collect(),
            footer: vec![
                "Your rank among the civilizations in play. Whose the best is, an embassy there tells.".into(),
            ],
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
                    (lost, String::new(), style::lost(), style::gold_dim())
                }
            };
            let said = |s: &str| vec![words_at(0., 0., s, style::TYPE_BODY, letters)];
            // The original has the lost in the barbarians' red (`0x4282ce`), which may be somebody's own colour here.
            let mut wonder = match r.city {
                Some(_) => vec![words_at(66., 0., &name, style::TYPE_BODY, letters)],
                None => {
                    let look = Look::Struck(
                        name.clone(),
                        style::TYPE_BODY,
                        [style::gone(), style::lost()],
                    );
                    vec![Piece {
                        dx: 66.,
                        dy: 0.,
                        look,
                    }]
                }
            };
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

/// The place of each face in its row of the sheet.
fn face_columns(moods: [i32; 3], specialists: [i32; 3]) -> Vec<usize> {
    let mut columns = Vec::new();
    for (n, first) in moods.into_iter().zip([0, 2, 4]) {
        for _ in 0..n {
            columns.push(first + columns.len() % 2);
        }
    }
    for (n, column) in specialists.into_iter().zip([8, 9, 10]) {
        columns.extend(std::iter::repeat_n(column, n.max(0) as usize));
    }
    columns
}
