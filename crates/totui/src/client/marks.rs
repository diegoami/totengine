//! Who is who on a person's own map: a city over its garrison with its size and a plate in its owner's colour, and on
//! every unit a shield in its civ's colour with the letter of its orders, its health and the unit behind it. The colours
//! are those of a watched game (owner, 2026-12-27: telling who is who comes first).

use super::watch::{color, edge, ink, plate};
use super::*;

/// The letters of a plate and a size box at the standard zoom.
const NAME: f64 = 14.;
const LETTER: f64 = 12.;
/// Smaller letters nobody could read (client policy).
pub(super) const LEAST: u32 = 5;
const SHIELD: (f64, f64) = (15., 21.);

/// The letter of an own unit's orders: that of the Rules' `@ORDERS`, whose rows are the orders from 1 on and Go To the
/// last; `-` for none.
fn letter(rules: Option<&tot_kit::Rules>, orders: u8) -> String {
    let row = match orders {
        1..=11 => usize::from(orders) - 1,
        order if order & 0x0f == 12 => 11,
        _ => return "-".into(),
    };
    let own = rules.and_then(|r| {
        let letter = r.section("ORDERS")?.rows.get(row)?.get(1)?.trim();
        letter.chars().next().map(|c| c.to_uppercase().to_string())
    });
    // Rules without them, as those of the open demo.
    own.unwrap_or_else(|| "FFSFRIMOPEJG"[row..=row].into())
}

/// Words in the middle of `x`.
fn centred(draws: &mut Vec<Draw>, x: f64, y: f64, words: &str, size: u32, color: &str) {
    let w = style::letters_width(words, size);
    draws.push(text(x - w / 2., y, words, size, color));
}

/// What a shield shows.
struct Shield<'a> {
    civ: u8,
    letter: &'a str,
    /// From 0 to 1, where it is known.
    health: Option<f64>,
    /// More units on the tile.
    stack: bool,
}

/// A shield with its upper left corner at (`x`, `y`), `m` of its standard size.
fn shield_draw(draws: &mut Vec<Draw>, x: f64, y: f64, m: f64, shield: &Shield) {
    let (w, h) = (SHIELD.0 * m, SHIELD.1 * m);
    // Straight sides, then narrower to the point.
    let body = |draws: &mut Vec<Draw>, x: f64, y: f64, over: f64, color: &str| {
        let straight = h * 0.62;
        let (w, x, y) = (w + 2. * over, x - over, y - over);
        draws.push(rect(x, y, w, straight + over, color));
        let steps = 4;
        let step = (h - straight + over) / f64::from(steps);
        for i in 0..steps {
            let inset = w * [0.06, 0.16, 0.28, 0.42][i as usize];
            let y = y + straight + over + step * f64::from(i);
            draws.push(rect(x + inset, y, w - 2. * inset, step, color));
        }
    };
    if shield.stack {
        let (x, y) = (x - 4. * m, y - 2. * m);
        body(draws, x, y, 1., edge(shield.civ));
        body(draws, x, y, 0., color(shield.civ));
    }
    body(draws, x, y, 1., edge(shield.civ));
    body(draws, x, y, 0., color(shield.civ));
    if let Some(health) = shield.health {
        let bar = 5. * m;
        draws.push(rect(x, y, w, bar, style::fixed::INSET));
        let colour = if health > 0.6 {
            style::on_map().move_ok
        } else if health > 0.3 {
            style::on_map().move_some
        } else {
            style::on_map().move_none
        };
        let full = (w - 2.) * health.clamp(0., 1.);
        draws.push(rect(x + 1., y + 1., full, bar - 2., colour));
    }
    let size = (LETTER * m).round() as u32;
    if size >= LEAST {
        let y = y + 5. * m;
        centred(draws, x + w / 2., y, shield.letter, size, ink(shield.civ));
    }
}

/// The sign of an objective at the right end of the city's plate, in gold whoever has the city.
fn sign_draw(draws: &mut Vec<Draw>, x: f64, y: f64, words: &str, sign: &str, size: u32) {
    let (left, top, w, h) = super::watch::plate_of(x, y, words, size);
    let (x, wide) = (left + w + 1., style::letters_width(sign, size) * 1.08 + 4.);
    draws.push(rect(x, top - 1., wide + 1., h + 2., style::fixed::INSET));
    draws.push(rect(x, top, wide, h, style::on_map().gold));
    draws.push(text(
        x + 2.,
        top + 1.,
        sign,
        size,
        style::on_map().on_primary,
    ));
}

impl Client {
    /// The cities and units of a person's own game, further ones first; then the cities' words over them all.
    pub(super) fn marks_draw(&self, draws: &mut Vec<Draw>, v: &HumanView) {
        let mut others;
        let v = match self.staging() {
            Some(slots) => {
                others = v.clone();
                others
                    .observation
                    .units
                    .retain(|u| !slots.contains(&u.index));
                &others
            }
            None => v,
        };
        let o = &v.observation;
        let z = self.zoom;
        // The marks shrink with a small map, as the original's do (`0x468100`).
        let m = z.min(1.);
        let place = |x: u16, y: u16| {
            let (px, py) = (
                self.pan.0 + f64::from(x) * 32. * z,
                self.pan.1 + f64::from(y) * 16. * z,
            );
            let there = self.copies(o, px).into_iter();
            there
                .filter(|&px| self.in_view(px, py))
                .map(|px| (px, py))
                .collect::<Vec<_>>()
        };
        for c in &o.cities {
            for (px, py) in place(c.x, c.y) {
                draws.push(Draw::Sprite {
                    x: px - 32. * z,
                    y: py - 34. * z,
                    w: 64. * z,
                    h: 48. * z,
                    sprite: self.city_sprite(c.owner, c.size, (c.x, c.y), c.size > 4),
                });
            }
        }
        let sliding = self.sliding();
        let slides = |u: &engine::player::UnitView| sliding.is_some_and(|s| s.0 == u.index);
        for u in self.display_units(v).into_iter().filter(|u| !slides(u)) {
            for at in place(u.x, u.y) {
                self.unit_draw(draws, v, u, at, m);
            }
        }
        // The square a shown unit goes to.
        for u in o
            .units
            .iter()
            .filter(|u| self.shown_unit() == Some(u.index))
        {
            for (x, y) in place(u.x, u.y) {
                draws.push(Draw::Cursor {
                    x,
                    y,
                    w: 64. * z,
                    h: 32. * z,
                    color: style::on_map().gold.into(),
                    blink: false,
                });
            }
        }
        // Over the others, on its way.
        for u in o.units.iter().filter(|u| slides(u)) {
            let (dx, dy) = sliding.map_or((0., 0.), |s| s.1);
            for (px, py) in place(u.x, u.y) {
                self.unit_draw(draws, v, u, (px + dx, py + dy), m);
            }
        }
        let name = (NAME * m).round() as u32;
        // As large as they are on the screen.
        if f64::from(name) * self.land < f64::from(LEAST) {
            for c in &o.cities {
                for (px, py) in place(c.x, c.y) {
                    draws.push(rect(px - 2., py - 2., 4., 4., color(c.owner)));
                }
            }
            return;
        }
        for c in &o.cities {
            // How many of the person's own units are in it; the others' garrisons are theirs to know.
            let inside =
                |u: &&engine::player::UnitView| u.owner == o.civ && (u.x, u.y) == (c.x, c.y);
            let units = o.units.iter().filter(inside).count();
            let words = match units {
                0 => c.name.clone(),
                n => format!("{} · {n}", c.name),
            };
            for (px, py) in place(c.x, c.y) {
                plate(draws, px, py + 13. * z, c.owner, &words, name);
                if let Some(sign) = self.objective_sign(v, c.index) {
                    sign_draw(draws, px, py + 13. * z, &words, &sign, name);
                }
                let (size, number) = ((LETTER * m).round() as u32, c.size.to_string());
                let w = style::letters_width(&number, size) + 6. * m;
                let h = f64::from(size) + 4. * m;
                let (x, y) = (px - 32. * z, py - 30. * z);
                draws.push(rect(x - 1., y - 1., w + 2., h + 2., edge(c.owner)));
                draws.push(rect(x, y, w, h, color(c.owner)));
                centred(draws, x + w / 2., y + m, &number, size, ink(c.owner));
            }
        }
    }

    /// A unit in a battle, with what is left of it.
    pub(super) fn fighter_draw(
        &self,
        draws: &mut Vec<Draw>,
        kind: u8,
        civ: u8,
        own: bool,
        health: f64,
        (px, py): (f64, f64),
    ) {
        let (z, m) = (self.zoom, self.zoom.min(1.));
        draws.push(Draw::Sprite {
            x: px - 32. * z,
            y: py - 48. * z,
            w: 64. * z,
            h: 64. * z,
            sprite: format!("unit-{kind}"),
        });
        let shield = Shield {
            civ,
            letter: if own { "-" } else { "" },
            health: Some(health),
            stack: false,
        };
        shield_draw(draws, px - 27. * z, py - 45. * z, m, &shield);
    }

    pub(super) fn unit_draw(
        &self,
        draws: &mut Vec<Draw>,
        v: &HumanView,
        u: &engine::player::UnitView,
        (px, py): (f64, f64),
        m: f64,
    ) {
        let (o, z) = (&v.observation, self.zoom);
        let selected = self.active.is_some_and(|e| e.slot == u.index);
        draws.push(Draw::UnitSprite {
            x: px - 32. * z,
            y: py - 48. * z,
            w: 64. * z,
            h: 64. * z,
            sprite: format!("unit-{}", u.type_id),
            unit: u.index,
            own: u.owner == o.civ,
            selected,
            moves_left: u.moves_left,
            blink: selected
                && self.moving
                && u.moves_left > 0
                && self.focused
                && self.modal.is_none()
                && v.phase == Phase::Human
                && v.decision.is_none(),
        });
        let orders = o.unit_orders.iter().find(|(slot, _)| *slot == u.index);
        // The palisade before a fortified unit (`0x537162`). The orders of others are not told here.
        let fortified = orders.is_some_and(|(_, order)| *order == engine::unit_orders::FORTIFIED);
        let there = |a: &atlas::Atlas| a.sprites.contains_key("fortify");
        if fortified && self.atlas().is_some_and(there) {
            draws.push(Draw::Sprite {
                x: px - 32. * z,
                y: py - 32. * z,
                w: 64. * z,
                h: 48. * z,
                sprite: "fortify".into(),
            });
        }
        let health = v.unit_health.iter().find(|(slot, ..)| *slot == u.index);
        let others = o.units.iter().filter(|w| (w.x, w.y) == (u.x, u.y));
        let rules = self.loaded.as_ref().map(|l| &l.resources.rules);
        let own = orders.map_or_else(String::new, |(_, order)| letter(rules, *order));
        let shield = Shield {
            civ: u.owner,
            letter: if v.automated.contains(&u.index) {
                // The original's shield has a `*` for the letter of the orders (`0x535fc3`).
                "*"
            } else {
                &own
            },
            health: health.map(|(_, hp, max)| f64::from(*hp) / f64::from((*max).max(1))),
            stack: others.count() > 1,
        };
        shield_draw(draws, px - 27. * z, py - 45. * z, m, &shield);
    }
}

#[cfg(test)]
mod tests {
    use super::letter;

    #[test]
    fn the_letters_are_those_of_the_rules() {
        let rules = tot_kit::parse_rules("@ORDERS\nFortify, V\nFortified, V\nSleep, s\n\n");
        let all = |rules| {
            [0xff, 1, 2, 3, 5, 12, 0x2c]
                .map(|o| letter(rules, o))
                .concat()
        };
        assert_eq!(all(Some(&rules)), "-VVSRGG");
        assert_eq!(all(None), "-FFSRGG");
    }
}
