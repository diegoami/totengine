//! The frame that all ten reports share: a wide window with one row of tabs, the original's own dark picture behind the
//! rows ([`crate::resources::backdrops`]), and light letters with a shadow on it, as the original draws them. Every line is
//! cut to the room it has, so nothing leaves its place whatever a scenario's author calls his cities and units.
use super::*;

/// x, y, width and height, before a wide stage's centring.
pub(super) const WINDOW: (f64, f64, f64, f64) = (62., 105., 900., 620.);
pub(super) const LEFT: f64 = 84.;
pub(super) const WIDE: f64 = 856.;
pub(super) const TITLE_Y: f64 = 125.;
pub(super) const PICTURE_Y: f64 = 150.;
pub(super) const PICTURE_SIZE: (f64, f64) = (WIDE, 518.);
const TABS_Y: f64 = 154.;
const TAB_H: f64 = 26.;
pub(super) const HEAD_Y: f64 = 185.;
pub(super) const ROW_Y: f64 = 213.;
pub(super) const ROWS_END: f64 = 610.;
pub(super) const FOOT_Y: f64 = 614.;
pub(super) const FOOT_STEP: f64 = 17.;
pub(super) const KEYS_Y: f64 = 676.;

/// The ten reports.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Page {
    Foreign,
    Science,
    Of(ReportFamily),
}

pub(super) const PAGES: [(&str, &str, Page); 10] = [
    ("F1", "Cities", Page::Of(ReportFamily::CityStatus)),
    ("F2", "Defense", Page::Of(ReportFamily::Defense)),
    ("F3", "Foreign", Page::Foreign),
    ("F4", "Attitude", Page::Of(ReportFamily::Attitude)),
    ("F5", "Trade", Page::Of(ReportFamily::Trade)),
    ("F6", "Science", Page::Science),
    ("F7", "Wonders", Page::Of(ReportFamily::Wonders)),
    ("F8", "Top five", Page::Of(ReportFamily::RankedCities)),
    ("F9", "Score", Page::Of(ReportFamily::Score)),
    ("F11", "Demog.", Page::Of(ReportFamily::Demographics)),
];

impl Page {
    /// The number the original opens the window with; its picture is 49 above it (*native*, `tools/report_windows_check.py`
    /// `windows`). Its Foreign Minister is a plain box; ours has the picture of its intelligence report.
    pub(super) fn number(self) -> u32 {
        match self {
            Page::Of(ReportFamily::CityStatus) => 1,
            Page::Of(ReportFamily::Defense) => 2,
            Page::Foreign => 3,
            Page::Of(ReportFamily::Attitude) => 4,
            Page::Of(ReportFamily::Trade) => 5,
            Page::Science => 6,
            Page::Of(ReportFamily::Wonders) => 7,
            Page::Of(ReportFamily::RankedCities) => 8,
            Page::Of(ReportFamily::Demographics) => 9,
            Page::Of(ReportFamily::Score) => 10,
        }
    }

    /// Its title in `Labels.txt`, and ours.
    fn title(self) -> (usize, &'static str) {
        match self {
            Page::Of(ReportFamily::CityStatus) => (0x14e, "City Status"),
            Page::Of(ReportFamily::Defense) => (0x14f, "Defense Minister"),
            // The label there goes on with "Intelligence Report".
            Page::Foreign => (usize::MAX, "Foreign Minister"),
            Page::Of(ReportFamily::Attitude) => (0x151, "Attitude Advisor"),
            Page::Of(ReportFamily::Trade) => (0x152, "Trade Advisor"),
            Page::Science => (0x153, "Science Advisor"),
            Page::Of(ReportFamily::Wonders) => (0x154, "Wonders of the World"),
            Page::Of(ReportFamily::RankedCities) => (0x155, "Top Five Cities"),
            Page::Of(ReportFamily::Demographics) => (0x156, "Demographics"),
            Page::Of(ReportFamily::Score) => (0x157, "Civilization Score"),
        }
    }

    pub(super) fn of(modal: &Modal) -> Option<Self> {
        match modal {
            Modal::Science => Some(Page::Science),
            Modal::Contacts => Some(Page::Foreign),
            Modal::Report { family, .. } => Some(Page::Of(*family)),
            _ => None,
        }
    }

    pub(super) fn action(self) -> Action {
        match self {
            Page::Foreign => Action::Contacts,
            Page::Science => Action::Science,
            Page::Of(family) => Action::ReportFamily(family),
        }
    }
}

/// What the words take at most, in the wider of the clients' faces too: the desktop client rounds each letter up to a whole
/// pixel, which is half a one on average.
pub(super) fn width(words: &str, size: u32) -> f64 {
    let rounded = 0.5 * words.chars().count() as f64;
    style::letters_width(words, size) * 1.02 + rounded
}

/// The words, cut where they do not fit.
pub(super) fn cut(words: &str, size: u32, room: f64) -> String {
    if width(words, size) <= room {
        return words.into();
    }
    let mut out: String = words.into();
    while !out.is_empty() && width(&out, size) + width("…", size) > room {
        out.pop();
    }
    out.trim_end().to_string() + "…"
}

/// Letters with a shadow, no wider than `room`.
pub(super) fn say(
    draws: &mut Vec<Draw>,
    at: (f64, f64),
    s: &str,
    size: u32,
    color: &str,
    room: f64,
) {
    let s = cut(s, size, room);
    if s.is_empty() || s == "…" {
        return;
    }
    draws.push(text(at.0 + 1., at.1 + 1., &s, size, style::letter_shadow()));
    draws.push(text(at.0, at.1, &s, size, color));
}

/// The same with its middle at `x`.
pub(super) fn say_centred(draws: &mut Vec<Draw>, y: f64, s: &str, size: u32, color: &str) {
    let s = cut(s, size, WIDE - 20.);
    let x = LEFT + (WIDE - width(&s, size)) / 2.;
    say(draws, (x.round(), y), &s, size, color, WIDE);
}

/// A line around a place.
pub(super) fn outline(draws: &mut Vec<Draw>, (x, y, w, h): (f64, f64, f64, f64), color: &str) {
    draws.push(rect(x, y, w, 1., color));
    draws.push(rect(x, y + h - 1., w, 1., color));
    draws.push(rect(x, y, 1., h, color));
    draws.push(rect(x + w - 1., y, 1., h, color));
}

/// The letters of the rows. Words that have no room so are smaller, and cut only then.
pub(super) const ROWS: u32 = style::TYPE_BODY;

#[derive(Debug, Clone)]
pub(super) enum Look {
    /// Struck through, in the first colour, by a line of the second.
    Struck(String, u32, [&'static str; 2]),
    Words(String, u32, &'static str),
    Picture(String, f64, f64),
}

/// Something in a cell: how far from the cell's left edge and from the middle of its row.
#[derive(Debug, Clone)]
pub(super) struct Piece {
    pub dx: f64,
    pub dy: f64,
    pub look: Look,
}

pub(super) type Cell = Vec<Piece>;

pub(super) fn words_at(dx: f64, dy: f64, s: &str, size: u32, color: &'static str) -> Piece {
    let look = Look::Words(s.into(), size, color);
    Piece { dx, dy, look }
}

pub(super) fn picture_at(dx: f64, dy: f64, sprite: &str, w: f64, h: f64) -> Piece {
    let look = Look::Picture(sprite.into(), w, h);
    Piece { dx, dy, look }
}

pub(super) fn cell(s: &str) -> Cell {
    vec![words_at(0., 0., s, ROWS, style::text())]
}

/// Its words.
#[cfg(test)]
pub(super) fn said(cell: &Cell) -> String {
    let words = cell.iter().filter_map(|p| match &p.look {
        Look::Words(s, ..) | Look::Struck(s, ..) => Some(s.as_str()),
        Look::Picture(..) => None,
    });
    words.collect::<Vec<_>>().join(" ")
}

/// A figure with its picture behind it.
pub(super) fn figure(s: &str, sprite: &str) -> Cell {
    let dx = width(s, ROWS) + 3.;
    let mut out = cell(s);
    out.push(picture_at(dx, 0., sprite, 13., 13.));
    out
}

/// The size in which the words have room, if a smaller step helps.
pub(super) fn fitting(s: &str, size: u32, room: f64) -> u32 {
    if size > style::TYPE_SMALL && width(s, size) > room {
        style::TYPE_SMALL
    } else {
        size
    }
}

/// Draws a cell of a row whose middle is at `y`, in `room`.
pub(super) fn draw_cell(draws: &mut Vec<Draw>, x: f64, y: f64, room: f64, cell: &Cell) {
    for p in cell {
        match &p.look {
            Look::Words(s, size, color) => {
                let size = fitting(s, *size, room - p.dx);
                let top = y + p.dy - f64::from(size) * 0.6;
                say(draws, (x + p.dx, top.round()), s, size, color, room - p.dx);
            }
            Look::Struck(s, size, [color, line]) => {
                let size = fitting(s, *size, room - p.dx);
                let top = y + p.dy - f64::from(size) * 0.6;
                say(draws, (x + p.dx, top.round()), s, size, color, room - p.dx);
                let wide = style::letters_width(&cut(s, size, room - p.dx), size);
                draws.push(rect(x + p.dx, (y + p.dy).round(), wide, 2., line));
            }
            Look::Picture(sprite, w, h) if p.dx + w <= room => draws.push(Draw::Sprite {
                x: x + p.dx,
                y: (y + p.dy - h / 2.).round(),
                w: *w,
                h: *h,
                sprite: sprite.clone(),
            }),
            Look::Picture(..) => (),
        }
    }
}

/// Whether the rows of a report lead to cities.
pub(super) fn has_cities(family: ReportFamily) -> bool {
    use ReportFamily::{Defense, Demographics, Score};
    !matches!(family, Defense | Score | Demographics)
}

impl Client {
    pub(super) fn page_open(&self) -> Option<Page> {
        self.modal.as_ref().and_then(Page::of)
    }

    pub(super) fn has_picture(&self, name: &str) -> bool {
        self.atlas().is_some_and(|a| a.sprites.contains_key(name))
    }

    /// The tabs and the two buttons that all have.
    pub(super) fn ledger_buttons(&self, page: Page) -> Vec<Button> {
        let step = WIDE / PAGES.len() as f64;
        let button = |x, y, w, h, label: String, action| Button {
            x,
            y,
            w,
            h,
            label,
            action,
        };
        PAGES
            .iter()
            .enumerate()
            .map(|(i, (key, name, to))| {
                let x = LEFT + i as f64 * step;
                button(
                    x,
                    TABS_Y,
                    step - 4.,
                    TAB_H,
                    format!("{key} {name}"),
                    to.action(),
                )
            })
            .chain([button(
                LEFT,
                KEYS_Y,
                240.,
                36.,
                match page {
                    Page::Of(family) if has_cities(family) => "Open city [Enter]".into(),
                    _ => "Close [Enter]".into(),
                },
                Action::Accept,
            )])
            .collect()
    }

    pub(super) fn ledger_close(&self) -> Button {
        Button {
            x: LEFT + WIDE - 240.,
            y: KEYS_Y,
            w: 240.,
            h: 36.,
            label: "Close [Esc]".into(),
            action: Action::Cancel,
        }
    }

    /// The window's ground: the picture, the title with the ruler and the date, and the tab one is on.
    pub(super) fn ledger_draws(&self, page: Page, draws: &mut Vec<Draw>) {
        let number = page.number();
        if self
            .atlas()
            .is_some_and(|a| a.backdrops.contains_key(&number))
        {
            draws.push(Draw::Sprite {
                x: LEFT,
                y: PICTURE_Y,
                w: PICTURE_SIZE.0,
                h: PICTURE_SIZE.1,
                sprite: format!("{}{number}", atlas::BACKDROP),
            });
            outline(
                draws,
                (LEFT - 1., PICTURE_Y - 1., WIDE + 2., PICTURE_SIZE.1 + 2.),
                style::gold_dim(),
            );
        }
        let (label, ours) = page.title();
        let title = capitals(&self.label(label, ours));
        let v = self.view();
        let date = v.as_ref().and_then(|v| self.date_label(&v.observation));
        let title = date.map_or(title.clone(), |date| format!("{title} · {date}"));
        let whose = v.as_ref().and_then(|v| self.whole_name(v));
        // The place in the list stands at the right.
        let room = WIDE - 190.;
        let whole = whose.and_then(|(ruler, people)| {
            [
                format!("{title} · {ruler} of the {people}"),
                format!("{title} · {ruler}"),
                format!("{title} · {people}"),
            ]
            .into_iter()
            .find(|t| width(t, style::TYPE_TITLE) <= room)
        });
        let title = cut(&whole.unwrap_or(title), style::TYPE_TITLE, room);
        draws.push(text(
            LEFT,
            TITLE_Y,
            &title,
            style::TYPE_TITLE,
            style::text_bright(),
        ));
        let step = WIDE / PAGES.len() as f64;
        if let Some(i) = PAGES.iter().position(|p| p.2 == page) {
            let x = LEFT + i as f64 * step;
            draws.push(rect(x, TABS_Y + TAB_H, step - 4., 2., style::gold()));
        }
    }
}

/// "CITY STATUS" as a title among ours; what is not all capitals stays as it is.
pub(super) fn capitals(s: &str) -> String {
    if s.chars().any(char::is_lowercase) {
        return s.trim().into();
    }
    let word = |w: &str| {
        let mut letters = w.chars();
        let first = letters.next().into_iter();
        let rest = letters.as_str().to_lowercase();
        match w {
            "OF" | "THE" => w.to_lowercase(),
            _ => first.chain(rest.chars()).collect(),
        }
    };
    s.split_whitespace().map(word).collect::<Vec<_>>().join(" ")
}
