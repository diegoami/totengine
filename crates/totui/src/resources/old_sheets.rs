//! The picture sheets beside an older edition's scenario, with their cells where Test of Time has them.
//!
//! Both kinds are 640 x 480 with the same green and purple lines, but not the same cells (looked at on the installed
//! sheets, and the table of cuts in OpenCiv2 Cleanroom, P03):
//!
//! * `Terrain1`: one picture for a kind of ground; in the places of the second and the third stand resources.
//! * `Units`: cells of 64 x 48 every 49 lines, not 64 x 64 every 65. The tile's diamond is the lower half of both.
//! * `Icons`: no empty place before the first building and no "Transporter", so the buildings stand one or two places
//!   earlier; the large resource icons are missing.
//! * `City` and `Dialog` are another edition's windows: today's are used. `Terrain2`, `Cities` and `People` fit.
use super::{Rect, RgbaImage};
use image::imageops::{crop_imm, replace};

/// Buildings of today before "Transporter", which is number 35.
const TRANSPORTER: u32 = 35;
const BUILDINGS: u32 = 40;

fn copy(from: &RgbaImage, r: Rect, to: &mut RgbaImage, x: u32, y: u32) {
    replace(
        to,
        &crop_imm(from, r.x, r.y, r.w, r.h).to_image(),
        x.into(),
        y.into(),
    );
}

/// `sheet` as Test of Time has it. `today` is Test of Time's own sheet of that name, which some need.
pub(super) fn modern(key: &str, sheet: &RgbaImage, today: Option<&RgbaImage>) -> RgbaImage {
    let mut new = sheet.clone();
    match key {
        "terrain1" => {
            for kind in 0..11 {
                let (y, w, h) = (1 + 33 * kind, 64, 32);
                for x in [66, 131] {
                    copy(sheet, Rect { x: 1, y, w, h }, &mut new, x, y);
                }
            }
        }
        "units" if sheet.height() < 586 => {
            let rows = (sheet.height().saturating_sub(1) / 49).min(7);
            // Purple is left out of a unit's picture wherever it stands.
            new = RgbaImage::from_pixel(sheet.width(), 1 + 65 * 9, image::Rgba([255, 0, 255, 255]));
            for (row, column) in (0..rows).flat_map(|r| (0..9).map(move |c| (r, c))) {
                let x = 1 + 65 * column;
                let cell = Rect {
                    x,
                    y: 1 + 49 * row,
                    w: 64,
                    h: 48,
                };
                copy(sheet, cell, &mut new, x, 17 + 65 * row);
            }
        }
        "icons" => {
            let Some(today) = today else {
                return new;
            };
            new = today.clone();
            let place = |n: u32| (343 + 37 * (n % 8), 1 + 21 * (n / 8));
            for id in (1..BUILDINGS).filter(|&id| id != TRANSPORTER) {
                let old = if id < TRANSPORTER { id - 1 } else { id - 2 };
                let ((x, y), (to_x, to_y)) = (place(old), place(id));
                copy(sheet, Rect { x, y, w: 36, h: 20 }, &mut new, to_x, to_y);
            }
            for wonder in 0..28 {
                let (x, y) = (343 + 37 * (wonder % 7), 106 + 21 * (wonder / 7));
                copy(sheet, Rect { x, y, w: 36, h: 20 }, &mut new, x, y);
            }
        }
        "city" | "dialog" => {
            if let Some(today) = today {
                new = today.clone();
            }
        }
        _ => (),
    }
    new
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::Rgba;

    /// Every pixel says where it stands.
    fn sheet(height: u32, mark: u8) -> RgbaImage {
        RgbaImage::from_fn(640, height, |x, y| {
            Rgba([
                (x % 251) as u8,
                (y % 241) as u8,
                (x / 251 * 4 + y / 241) as u8,
                mark,
            ])
        })
    }

    #[test]
    fn every_old_cell_is_where_the_atlas_looks_for_it() {
        let (old, today) = (sheet(480, 1), sheet(480, 2));
        let look = |key: &str| modern(key, &old, Some(&today));
        let ground = look("terrain1");
        for (x, from) in [(1, 1), (66, 1), (131, 1), (196, 196), (456, 456)] {
            for (dx, y) in [(0, 1), (63, 32), (5, 331), (63, 362)] {
                assert_eq!(ground.get_pixel(x + dx, y), old.get_pixel(from + dx, y));
            }
            // Not the row of roads below the grounds.
            assert_eq!(ground.get_pixel(x, 364), old.get_pixel(x, 364));
        }

        let units = look("units");
        assert_eq!(units.dimensions(), (640, 586));
        for id in 0..63 {
            let (column, row) = (id % 9, id / 9);
            let cell = |x: u32, y: u32| units.get_pixel(1 + 65 * column + x, 1 + 65 * row + y);
            let from = |x: u32, y: u32| old.get_pixel(1 + 65 * column + x, 1 + 49 * row + y);
            assert_eq!(
                (cell(0, 16), cell(63, 63)),
                (from(0, 0), from(63, 47)),
                "{id}"
            );
            assert_eq!(
                (cell(0, 0).0, cell(63, 15).0),
                ([255, 0, 255, 255], [255, 0, 255, 255])
            );
        }
        assert_eq!(units.get_pixel(1, 1 + 65 * 7 + 16).0, [255, 0, 255, 255]);
        // A sheet that has today's size is taken as today's.
        let tall = sheet(586, 1);
        assert_eq!(modern("units", &tall, None), tall);

        let icons = look("icons");
        let place = |n: u32| (343 + 37 * (n % 8), 1 + 21 * (n / 8));
        for (id, n) in [(1, 0), (8, 7), (9, 8), (34, 33), (36, 34), (39, 37)] {
            let ((x, y), (a, b)) = (place(id), place(n));
            assert_eq!(icons.get_pixel(x, y), old.get_pixel(a, b), "{id}");
            assert_eq!(
                icons.get_pixel(x + 35, y + 19),
                old.get_pixel(a + 35, b + 19),
                "{id}"
            );
        }
        for (x, y) in [place(0), place(35), (1, 224), (49, 334)] {
            assert_eq!(icons.get_pixel(x, y), today.get_pixel(x, y));
        }
        for (x, y) in [(343, 106), (565, 106), (343, 169), (600, 188)] {
            assert_eq!(icons.get_pixel(x, y), old.get_pixel(x, y));
        }
        assert_eq!(
            (look("city"), look("dialog")),
            (today.clone(), today.clone())
        );
        for same in ["terrain2", "cities", "people"] {
            assert_eq!(look(same), old);
        }
        assert_eq!(modern("icons", &old, None), old);
    }
}
