//! What the right button tells of a square: its ground, its city and every unit on it that the person sees, own ones to
//! be taken in hand at a click.
use super::tips::moves_text;
use super::*;

const WIDE: f64 = 430.;
const ROW: f64 = 40.;
const HEAD: f64 = 58.;
const FOOT: f64 = 52.;
/// So many units on a page.
pub(super) const ROWS: usize = 8;

/// A line of the box: a unit, its two lines of words, and the entity where it can be chosen.
struct Row {
    kind: u8,
    owner: u8,
    name: String,
    about: String,
    own: Option<Entity>,
}

impl Client {
    /// The right button on a square: marked, in the middle and told. Units are no longer moved by the next key.
    pub(super) fn right_click(&mut self, x: f64, y: f64) -> Result<(), String> {
        let Some(at) = self.pointed_at(x, y) else {
            return Ok(());
        };
        self.modal = None;
        self.moving = false;
        self.inspect = Some(at);
        self.center_on(at.0, at.1);
        self.stay_here();
        self.page = 0;
        self.open(Modal::Square { at });
        self.status = self.square_words(at);
        Ok(())
    }

    /// The middle button: the square into the middle, and nothing else.
    pub(super) fn middle_click(&mut self, x: f64, y: f64) {
        if let Some(at) = self.pointed_at(x, y) {
            self.center_on(at.0, at.1);
            self.stay_here();
        }
    }

    /// The square under the pointer, where the map is free and no question waits before it.
    fn pointed_at(&self, x: f64, y: f64) -> Option<(u16, u16)> {
        if !matches!(self.modal, None | Some(Modal::Square { .. })) {
            return None;
        }
        self.hand()?
            .at(x, y)
            .filter(|&g| g != hand::Grip::Overview)?;
        self.square_under(&self.view()?, x, y)
    }

    fn square_rows(&self, at: (u16, u16)) -> Vec<Row> {
        let Some(v) = self.view() else {
            return Vec::new();
        };
        let o = &v.observation;
        let place = |slot: usize| {
            let found = v.unit_stack.iter().find(|s| s.0 == slot);
            found.map_or(u16::MAX, |s| s.1)
        };
        let mut units: Vec<_> = o.units.iter().filter(|u| (u.x, u.y) == at).collect();
        units.sort_by_key(|u| (place(u.index), u.index));
        let row = |u: &engine::player::UnitView| {
            let vet = if u.veteran { ", veteran" } else { "" };
            let name = format!(
                "{}{}{vet}",
                chrome::auto(&v, u.index),
                self.item_name(u.type_id as i8)
            );
            let health = v.unit_health.iter().find(|h| h.0 == u.index);
            let health = health.map(|h| format!("{}/{} hp", h.1, h.2));
            let mut about = Vec::new();
            if u.owner == o.civ {
                let orders = o.unit_orders.iter().find(|(slot, _)| *slot == u.index);
                about.push(match orders.map_or(0xff, |o| o.1) {
                    0xff => "no order".to_string(),
                    order => chrome::order_text(order).to_string(),
                });
                let home = v
                    .unit_homes
                    .iter()
                    .find(|h| h.0 == u.index)
                    .and_then(|h| h.1);
                let home = home.and_then(|c| o.cities.iter().find(|w| w.index == c));
                about.push(home.map_or("no home".into(), |c| format!("from {}", c.name)));
                about.push(format!(
                    "moves {}",
                    moves_text(u.moves_left, o.movement_parts)
                ));
            } else {
                about.push(self.people(u.owner));
            }
            about.extend(health);
            let own = v.units.iter().find(|e| e.slot == u.index);
            Row {
                kind: u.type_id,
                owner: u.owner,
                name,
                about: about.join(" · "),
                own: own
                    .copied()
                    .filter(|_| u.owner == o.civ && !self.watching()),
            }
        };
        units.into_iter().map(row).collect()
    }

    fn people(&self, civ: u8) -> String {
        if civ == 0 {
            return "Barbarians".into();
        }
        let names = self.loaded.as_ref().map(|l| l.session.names_of(civ).plural);
        let names = names.filter(|n| !n.is_empty());
        names.unwrap_or_else(|| format!("Civilization {civ}"))
    }

    pub(super) fn square_pages(&self, at: (u16, u16)) -> usize {
        self.square_rows(at).len().div_ceil(ROWS).max(1)
    }

    /// At the right of the map, so that the marked square in its middle stays in sight as far as there is room.
    pub(super) fn square_rect(&self, at: (u16, u16)) -> (f64, f64, f64, f64) {
        let rows = self.square_rows(at).len().clamp(1, ROWS);
        let high = HEAD + ROW * rows as f64 + FOOT;
        let (mx, my, mw, mh) = self.map_rect();
        let x = mx + mw - WIDE - 10.;
        (x.max(4.), (my + mh - high - 10.).max(my + 6.), WIDE, high)
    }

    fn square_page(&self, at: (u16, u16)) -> impl Iterator<Item = (usize, Row)> {
        let rows = self.square_rows(at).into_iter();
        rows.skip(self.page * ROWS).take(ROWS).enumerate()
    }

    /// Before a wide stage's centring, as all boxes.
    pub(super) fn square_draw(&self, draws: &mut Vec<Draw>) -> bool {
        let Some(Modal::Square { at }) = self.modal else {
            return false;
        };
        let (x, y, w, h) = self.square_rect(at);
        let x = x - self.dx();
        style::modal(draws, x, y, w, h, true);
        let words = self.square_words(at);
        // Short enough for the box, whatever roads and names it has.
        let fits = |s: &str, size| style::letters_width(s, size) <= w - 32.;
        let size = [style::TYPE_BODY, style::TYPE_SMALL, style::TYPE_FINE];
        let size = size.into_iter().find(|&s| fits(&words, s));
        let size = size.unwrap_or(style::TYPE_FINE);
        draws.push(text(x + 16., y + 10., &words, size, style::TEXT_BRIGHT));
        let town = self.view().and_then(|v| {
            let c = v.observation.cities.iter().find(|c| (c.x, c.y) == at)?;
            Some(format!(
                "{} · size {} · {}",
                c.name,
                c.size,
                self.people(c.owner)
            ))
        });
        let town = town.unwrap_or_else(|| match self.square_rows(at).len() {
            0 => "No unit is seen here.".into(),
            1 => "One unit".into(),
            n => format!("{n} units"),
        });
        draws.push(text(
            x + 16.,
            y + 32.,
            &town,
            style::TYPE_SMALL,
            style::TEXT,
        ));
        // The focus counts the rows that are keys.
        let mut keys = 0;
        for (i, row) in self.square_page(at) {
            let y = y + HEAD + ROW * i as f64;
            if row.own.is_some() {
                draws.push(rect(x + 12., y, w - 24., ROW - 4., style::BUTTON));
                keys += 1;
                if self.focus_button + 1 == keys {
                    for (rx, ry, rw, rh) in [
                        (x + 12., y, w - 24., 1.),
                        (x + 12., y + ROW - 5., w - 24., 1.),
                        (x + 12., y, 1., ROW - 4.),
                        (x + w - 13., y, 1., ROW - 4.),
                    ] {
                        draws.push(rect(rx, ry, rw, rh, style::GOLD));
                    }
                }
            }
            draws.push(rect(x + 14., y + 2., 4., ROW - 8., watch::color(row.owner)));
            draws.push(Draw::Sprite {
                x: x + 22.,
                y: y - 1.,
                w: 38.,
                h: 38.,
                sprite: format!("unit-{}", row.kind),
            });
            draws.push(text(
                x + 68.,
                y + 2.,
                &row.name,
                style::TYPE_BODY,
                style::TEXT_BRIGHT,
            ));
            draws.push(text(
                x + 68.,
                y + 20.,
                &row.about,
                style::TYPE_FINE,
                style::TEXT,
            ));
        }
        true
    }

    /// The rows of own units first, in the order of the page's rows: Tab goes through them.
    pub(super) fn square_buttons(&self, at: (u16, u16)) -> Vec<Button> {
        let (x, y, w, h) = self.square_rect(at);
        let x = x - self.dx();
        let mut out: Vec<_> = (self.square_page(at))
            .filter_map(|(i, row)| {
                Some(Button {
                    x: x + 12.,
                    y: y + HEAD + ROW * i as f64,
                    w: w - 24.,
                    h: ROW - 4.,
                    label: row.name,
                    action: Action::Unit(row.own?),
                })
            })
            .collect();
        let foot = y + h - FOOT + 10.;
        let mut add = |x, w, label: &str, action| {
            out.push(Button {
                x,
                y: foot,
                w,
                h: 32.,
                label: label.into(),
                action,
            });
        };
        add(x + 12., 110., "Close [Esc]", Action::Cancel);
        let own = self.view().is_some_and(|v| {
            let mut own = v.observation.cities.iter();
            let city = own.find(|c| (c.x, c.y) == at && c.owner == v.observation.civ);
            city.is_some_and(|c| v.cities.iter().any(|e| e.slot == c.index))
        });
        if own && !self.watching() {
            add(x + 130., 100., "Open city", Action::OpenCityAt(at));
        }
        if self.square_pages(at) > 1 {
            add(x + 238., 86., "Previous", Action::Page(-1));
            add(x + 332., 86., "Next", Action::Page(1));
        }
        out
    }
}
