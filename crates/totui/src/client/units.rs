//! A unit in words: its name, its order, its home and its moves, never the program's number for it.
use super::*;

/// What one reads of an own unit in a list, beside its picture.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(super) struct UnitWords {
    pub name: String,
    pub veteran: bool,
    /// The order as the panel words it, in small letters; "no orders" without one.
    pub order: String,
    /// The home city's name; `None` for a unit that no city supports.
    pub home: Option<String>,
    /// Moves left, and hit points where some are lost.
    pub moves: String,
    /// Where it stands: a city's name, or its square.
    pub place: String,
}

impl UnitWords {
    /// "Veteran Legion".
    pub(super) fn title(&self) -> String {
        match self.veteran {
            true => format!("{} (veteran)", self.name),
            false => self.name.clone(),
        }
    }

    pub(super) fn from(&self) -> String {
        match &self.home {
            Some(home) => format!("from {home}"),
            None => "no home city".into(),
        }
    }
}

/// Where the words of a row begin, behind its picture.
pub(super) const NAME: f64 = 44.;
const ROW: f64 = 38.;
/// The rows of the list of a square's units, and of every other list of choices.
pub(super) const STACK_ROWS: usize = 9;

impl Client {
    /// So many choices stand on a page of the open list.
    pub(super) fn rows_to_a_page(&self) -> usize {
        match self.modal {
            Some(Modal::Units { .. }) => STACK_ROWS,
            _ => 12,
        }
    }

    /// The units of a square to choose from, a key for each, and the keys of the pages.
    pub(super) fn stack_buttons(&self) -> Vec<Button> {
        let choices = self.current_choices();
        let all = choices.len();
        let shown = choices.into_iter().skip(self.page * STACK_ROWS);
        let row = |(row, (id, title)): (usize, (i32, String))| {
            let mark = if self.choice == Some(id) {
                "●"
            } else {
                "○"
            };
            Button {
                x: 212.,
                y: 170. + ROW * row as f64,
                w: 600.,
                h: ROW - 2.,
                label: ledger::cut(&format!("{mark} {title}"), style::TYPE_BODY, 300.),
                action: Action::Choose(id),
            }
        };
        let mut out: Vec<Button> = shown.take(STACK_ROWS).enumerate().map(row).collect();
        if all > STACK_ROWS {
            for (x, label, by) in [(212., "Previous", -1), (352., "Next page", 1)] {
                out.push(Button {
                    x,
                    y: 529.,
                    w: 120.,
                    h: 28.,
                    label: label.into(),
                    action: Action::Page(by),
                });
            }
        }
        out
    }

    /// Beside each key's name: the picture, the home and the order, and the moves.
    pub(super) fn stack_draws(&self, draws: &mut Vec<Draw>, v: &HumanView) {
        let (small, all) = (style::TYPE_SMALL, self.current_choices());
        let words = format!("{} units", all.len());
        let x = 812. - ledger::width(&words, small);
        draws.push(text(x, 131., &words, small, style::text_dim()));
        let shown = all.iter().skip(self.page * STACK_ROWS).take(STACK_ROWS);
        for (row, (slot, _)) in shown.enumerate() {
            let y = 170. + ROW * row as f64;
            let slot = *slot as usize;
            let unit = v.observation.units.iter().find(|u| u.index == slot);
            let (Some(unit), Some(words)) = (unit, self.unit_words(v, slot)) else {
                continue;
            };
            let sprite = format!("unit-{}", unit.type_id);
            if self.has_picture(&sprite) {
                draws.push(Draw::Sprite {
                    x: 215.,
                    y,
                    w: 36.,
                    h: 36.,
                    sprite,
                });
            }
            let line = format!("{} · {}", words.from(), words.order);
            let line = ledger::cut(&line, small, 280.);
            draws.push(text(212. + NAME, y + 21., &line, small, style::text_dim()));
            let moves = ledger::cut(&words.moves, small, 240.);
            let x = 804. - ledger::width(&moves, small);
            draws.push(text(x.round(), y + 11., &moves, small, style::text()));
        }
    }

    /// The own unit in `slot`; `None` for one that is not there or not ours.
    pub(super) fn unit_words(&self, v: &HumanView, slot: usize) -> Option<UnitWords> {
        let o = &v.observation;
        let u = (o.units.iter()).find(|u| u.index == slot && u.owner == o.civ)?;
        let order = o.unit_orders.iter().find(|(s, _)| *s == slot);
        let order = match order.map(|(_, order)| chrome::order_text(*order)) {
            None | Some("NONE" | "\u{2014}") => "no orders".into(),
            Some(words) => words.to_lowercase(),
        };
        let city = |slot: usize| o.cities.iter().find(|c| c.index == slot);
        let home = v.unit_homes.iter().find(|(s, _)| *s == slot);
        let home = home.and_then(|h| h.1);
        // A game on several maps shows the cities of one at a time.
        let elsewhere = || {
            let all = self.whole_view()?.observation.cities;
            all.into_iter().find(|c| Some(c.index) == home)
        };
        let home = home.and_then(|slot| city(slot).cloned().or_else(elsewhere));
        let here = o.cities.iter().find(|c| (c.x, c.y) == (u.x, u.y));
        let moves = tips::moves_text(u.moves_left, o.movement_parts);
        let mut moves = match moves.as_str() {
            "0" => "no moves left".to_string(),
            "1" => "1 move".into(),
            n => format!("{n} moves"),
        };
        let health = v.unit_health.iter().find(|(s, ..)| *s == slot);
        if let Some((_, hp, max)) = health.filter(|h| h.1 < h.2) {
            moves += &format!(", {hp} of {max} hit points");
        }
        let (_, (x, y)) = engine::several_maps::split((u.x, u.y));
        Some(UnitWords {
            // "Auto Settlers", as the original's panel says it.
            name: format!(
                "{}{}",
                chrome::auto(v, slot),
                self.item_name(u.type_id as i8).trim()
            ),
            veteran: u.veteran,
            order,
            home: home.map(|c| c.name),
            moves,
            place: here.map_or_else(|| format!("at {x}, {y}"), |c| format!("in {}", c.name)),
        })
    }

    /// Picture, name and one line of a unit, as the city's window and the lists show it.
    pub(super) fn unit_row(
        &self,
        draws: &mut Vec<Draw>,
        (x, y): (f64, f64),
        room: f64,
        kind: u8,
        title: &str,
        line: &str,
    ) {
        let sprite = format!("unit-{kind}");
        if self.has_picture(&sprite) {
            draws.push(Draw::Sprite {
                x,
                y: y - 2.,
                w: 32.,
                h: 32.,
                sprite,
            });
        }
        for (dy, words, size, color) in [
            (0., title, style::TYPE_SMALL, style::text_bright()),
            (15., line, style::TYPE_SMALL, style::text_dim()),
        ] {
            let words = ledger::cut(words, size, room - 38.);
            draws.push(text(x + 38., y + dy, &words, size, color));
        }
    }
}
