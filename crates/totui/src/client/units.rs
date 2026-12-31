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

impl Client {
    /// The own unit in `slot`; `None` for one that is not there or not ours.
    pub(super) fn unit_words(&self, v: &HumanView, slot: usize) -> Option<UnitWords> {
        let o = &v.observation;
        let u = (o.units.iter()).find(|u| u.index == slot && u.owner == o.civ)?;
        let order = o.unit_orders.iter().find(|(s, _)| *s == slot);
        let order = match order.map(|(_, order)| chrome::order_text(*order)) {
            None | Some("NONE" | "\u{2014}") => "no orders".into(),
            Some(words) => words.to_lowercase(),
        };
        let order = match v.automated.contains(&slot) {
            true => "automated".into(),
            false => order,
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
            name: self.item_name(u.type_id as i8).trim().into(),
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
            (0., title, style::TYPE_SMALL, style::TEXT_BRIGHT),
            (15., line, style::TYPE_SMALL, style::TEXT_DIM),
        ] {
            let words = ledger::cut(words, size, room - 38.);
            draws.push(text(x + 38., y + dy, &words, size, color));
        }
    }
}
