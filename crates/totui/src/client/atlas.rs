use crate::resources::{Mask, Rect, Resources};
use std::collections::BTreeMap;

pub struct Sprite {
    pub w: u32,
    pub h: u32,
    pub rgba: Vec<u8>,
}
pub struct Atlas {
    pub sprites: BTreeMap<String, Sprite>,
}
/// Improvements 1..=39 and wonders 40..=67.
pub(super) const IMPROVEMENT_PICTURES: u32 = 68;
/// The first wonder's row in `@IMPROVE`.
const WONDERS_FROM: u32 = 40;
impl Atlas {
    pub fn load(resources: &Resources) -> Result<Self, String> {
        if resources.isotrident.is_some() {
            return super::isotrident::atlas(resources);
        }
        let mut sprites = BTreeMap::new();
        let mut add = |name: String, sheet: &str, rect: Rect, mask: Mask| -> Result<(), String> {
            let image = resources
                .crop(sheet, rect, mask)
                .map_err(|e| format!("unsupported Original atlas: {name}: {e}"))?;
            sprites.insert(
                name,
                Sprite {
                    w: image.width(),
                    h: image.height(),
                    rgba: image.into_raw(),
                },
            );
            Ok(())
        };
        for id in 0..11 {
            for v in 0..3 {
                add(
                    format!("terrain-{id}-{v}"),
                    "terrain1",
                    Rect {
                        x: 1 + v * 65,
                        y: 1 + id * 33,
                        w: 64,
                        h: 32,
                    },
                    Mask {
                        keyed: true,
                        ..Default::default()
                    },
                )?;
            }
        }
        // Rules with sixteen terrains, three rows each, have a sheet with pictures for the last five
        // (Hannibal's Appenines). The usual eleven are followed by other things there.
        let rows = resources.rules.section("TERRAIN").map(|s| &s.rows);
        let named = |id: u32| {
            let row = rows.filter(|r| r.len() >= 48)?.get(id as usize)?;
            Some(!row.first()?.trim().eq_ignore_ascii_case("not used"))
        };
        for id in (11..16).filter(|&id| named(id) == Some(true)) {
            for v in 0..3 {
                let rect = Rect {
                    x: 1 + v * 65,
                    y: 1 + id * 33,
                    w: 64,
                    h: 32,
                };
                let mask = Mask {
                    keyed: true,
                    ..Default::default()
                };
                add(format!("terrain-{id}-{v}"), "terrain1", rect, mask)?;
            }
        }
        for (name, row) in [("forest", 4), ("hills", 8), ("mountains", 6)] {
            for v in 0..8 {
                add(
                    format!("{name}-{v}"),
                    "terrain2",
                    Rect {
                        x: 1 + v * 65,
                        y: 1 + row * 33,
                        w: 64,
                        h: 32,
                    },
                    Mask {
                        keyed: true,
                        ..Default::default()
                    },
                )?;
            }
        }
        // The original's terrain-improvement overlays (#560/#568), measured
        // from the `Terrain1` sheet's grid (cell pitch 65 x 33, offset 1,1;
        // `docs/evidence/README.md` §Improvement overlays): the Roads and RRs
        // rows hold a hub (piece 0) and eight direction pieces (1 NE, 2 E,
        // 3 SE, 4 S, 5 SW, 6 W, 7 NW, 8 N), and the right column holds the
        // irrigation, farmland, mine and pollution pictures. Their magenta
        // key and the cell corners are transparent.
        for (prefix, y) in [("road", 364), ("rail", 397)] {
            for piece in 0..9 {
                add(
                    format!("{prefix}-{piece}"),
                    "terrain1",
                    Rect {
                        x: 1 + piece * 65,
                        y,
                        w: 64,
                        h: 32,
                    },
                    Mask {
                        keyed: true,
                        ..Default::default()
                    },
                )?;
            }
        }
        // The sixteen river cells of `Terrain2` (rows 2 and 3), indexed by
        // the diagonal neighbours they connect to (see `river_piece`).
        for index in 0..16 {
            add(
                format!("river-{index}"),
                "terrain2",
                Rect {
                    x: 1 + (index % 8) * 65,
                    y: 1 + (2 + index / 8) * 33,
                    w: 64,
                    h: 32,
                },
                Mask {
                    keyed: true,
                    ..Default::default()
                },
            )?;
        }
        // The fortress and the two airbase pictures of `Cities` (#568), labelled
        // FORTRESS, AIRBASE and AIRBASE (with an aircraft) on the sheet's last
        // row: 64 x 48 cells at x = 208, 273, 338 and y = 423 (the tile's
        // diamond is the lower 32 rows), like the city pictures.
        for (name, x) in [("fortress", 208), ("airbase-0", 273), ("airbase-1", 338)] {
            add(
                name.into(),
                "cities",
                Rect {
                    x,
                    y: 423,
                    w: 64,
                    h: 48,
                },
                Mask {
                    keyed: true,
                    ..Default::default()
                },
            )?;
        }
        // The four river mouths (`Terrain2`, row y = 331, cells 1 to 4 of the
        // sheet's "River Mouths" label): the river entering the ocean tile
        // toward NE, SE, SW and NW, measured by their pictures' centroids.
        for index in 0..4 {
            add(
                format!("mouth-{index}"),
                "terrain2",
                Rect {
                    x: 1 + index * 65,
                    y: 331,
                    w: 64,
                    h: 32,
                },
                Mask {
                    keyed: true,
                    ..Default::default()
                },
            )?;
        }
        // Ocean's coastline (#568): each water tile is four 32 x 16 diamonds
        // (up, down, left, right), each one of eight pictures chosen by the
        // three land/water neighbours beside it (see `coast_cells`). Cells
        // sit in `Terrain2`'s lower block, variant `v` at columns 2v and 2v+1
        // (pitch 33) and the up, down and left pictures in rows 3, 4 and 5
        // (pitch 17, from y = 378); right is row 5's second column.
        for (pos, row, extra) in [("u", 3, 0), ("d", 4, 0), ("l", 5, 0), ("r", 5, 1)] {
            for v in 0..8 {
                add(
                    format!("coast-{pos}-{v}"),
                    "terrain2",
                    Rect {
                        x: 1 + (2 * v + extra) * 33,
                        y: 378 + row * 17,
                        w: 32,
                        h: 16,
                    },
                    Mask {
                        keyed: true,
                        ..Default::default()
                    },
                )?;
            }
        }
        for (name, y) in [
            ("irrigation", 100),
            ("farmland", 133),
            ("mine", 166),
            ("pollution", 199),
        ] {
            add(
                name.into(),
                "terrain1",
                Rect {
                    x: 456,
                    y,
                    w: 64,
                    h: 32,
                },
                Mask {
                    keyed: true,
                    ..Default::default()
                },
            )?;
        }
        for id in 0..resources.rules.unit_names().len().min(80) as u32 {
            add(
                format!("unit-{id}"),
                "units",
                Rect {
                    x: 1 + (id % 9) * 65,
                    y: 1 + (id / 9) * 65,
                    w: 64,
                    h: 64,
                },
                Mask {
                    keyed: true,
                    unit: true,
                    ..Default::default()
                },
            )?;
        }
        // The five City Resources markers plus the support shield, from the
        // measured 20x20 `Icons.bmp` crops (docs/ui/asset-preview.js); the
        // original's research flask reuses `resource-science`.
        for (name, x, y) in [
            ("resource-food", 1, 224),
            ("resource-tax", 22, 245),
            ("resource-luxury", 1, 245),
            ("resource-science", 43, 245),
            ("resource-production", 22, 224),
            ("resource-support", 43, 203),
        ] {
            add(
                name.into(),
                "icons",
                Rect { x, y, w: 20, h: 20 },
                Mask {
                    keyed: true,
                    ..Default::default()
                },
            )?;
        }
        // The radius map's per-tile yields (#568): the 10x10 cells of food,
        // shields, trade and the "no output" marker the original draws
        // (`0x4de529..0x4de8c7`, sprite arrays `0x5ee0f0` and `0x5efac8`).
        for (name, x) in [
            ("yield-food", 49),
            ("yield-shield", 60),
            ("yield-trade", 71),
            ("yield-none", 82),
        ] {
            add(
                name.into(),
                "icons",
                Rect {
                    x,
                    y: 334,
                    w: 10,
                    h: 10,
                },
                Mask {
                    keyed: true,
                    ..Default::default()
                },
            )?;
        }
        // The improvement and wonder pictures (#568): 36x20 cells of `Icons.bmp` in `@IMPROVE` order with a one-pixel
        // magenta grid. The forty improvements stand eight to a row from (343, 1), the 28 wonders seven to a row
        // from (343, 106) (#885, static: `0x43c750..0x43c7ee`).
        for id in 1..IMPROVEMENT_PICTURES {
            let (at, row, top) = match id.checked_sub(WONDERS_FROM) {
                Some(wonder) => (wonder, 7, 106),
                None => (id, 8, 1),
            };
            add(
                format!("improvement-{id}"),
                "icons",
                Rect {
                    x: 343 + (at % row) * 37,
                    y: top + (at / row) * 21,
                    w: 36,
                    h: 20,
                },
                Mask::default(),
            )?;
        }
        for size in 0..2 {
            add(
                format!("city-{size}"),
                "cities",
                Rect {
                    x: 1 + size * 65,
                    y: 88,
                    w: 64,
                    h: 48,
                },
                Mask {
                    keyed: true,
                    ..Default::default()
                },
            )?;
        }
        // The city pictures by style and era (#567): the sheet's rows of 49 lines from y = 39
        // (the seventh, below the row numbers, from y = 347), four sizes per row. A sheet
        // without a row keeps the two pictures above.
        for row in 0..7 {
            let y = if row == 6 { 347 } else { 39 + row * 49 };
            for column in 0..4 {
                let _ = add(
                    format!("city-{row}-{column}"),
                    "cities",
                    Rect {
                        x: 1 + column * 65,
                        y,
                        w: 64,
                        h: 48,
                    },
                    Mask {
                        keyed: true,
                        ..Default::default()
                    },
                );
            }
        }
        for (name, sheet, rect) in [
            (
                "chrome",
                "dialog",
                Rect {
                    x: 1,
                    y: 1,
                    w: 92,
                    h: 92,
                },
            ),
            (
                "panel",
                "city",
                Rect {
                    x: 430,
                    y: 20,
                    w: 110,
                    h: 110,
                },
            ),
            // The top band (#439) uses the same stone at the capture's
            // measured dark tone, with a darker sunken info panel.
            (
                "band",
                "city",
                Rect {
                    x: 430,
                    y: 20,
                    w: 110,
                    h: 110,
                },
            ),
            (
                "panel-mid",
                "city",
                Rect {
                    x: 430,
                    y: 20,
                    w: 110,
                    h: 110,
                },
            ),
        ] {
            add(name.into(), sheet, rect, Mask::default())?;
        }
        // First-row People.bmp pictures, cut where the original cuts them (`0x43cc25`: 27 x 30
        // at x = 2 + 28 column, y = 6 + 31 row), so the key is the colour it takes. The sprite
        // keeps the clients' 27 x 32 box with a clear line above and below.
        for (role, column) in [(0, 2), (1, 4), (2, 9), (3, 10)] {
            let name = format!("citizen-{role}");
            let rect = Rect {
                x: 2 + column * 28,
                y: 6,
                w: 27,
                h: 30,
            };
            let mask = Mask {
                keyed: true,
                ..Default::default()
            };
            let picture = resources
                .crop("people", rect, mask)
                .map_err(|e| format!("unsupported Original atlas: {name}: {e}"))?;
            let mut boxed = image::RgbaImage::new(27, 32);
            image::imageops::replace(&mut boxed, &picture, 0, 1);
            sprites.insert(
                name,
                Sprite {
                    w: boxed.width(),
                    h: boxed.height(),
                    rgba: boxed.into_raw(),
                },
            );
        }
        // The reference capture (`docs/manual/screenshots/original/
        // moving-units.png`) shows a dark, visibly speckled band: a sampled
        // status-panel region averages ~60 grey with a standard deviation
        // around 20, while the info panel is just as dark. Keep the sheet's
        // variation, centred on a measured mid tone, so the texture matches
        // the capture and light text still reads.
        for (key, mid, contrast) in [("band", 62i32, 40i32), ("panel-mid", 58i32, 35)] {
            let sprite = sprites.get_mut(key).unwrap();
            let mut sum = 0u64;
            let mut n = 0u64;
            for pixel in sprite.rgba.as_chunks_mut::<4>().0 {
                for channel in &pixel[..3] {
                    sum += u64::from(*channel);
                    n += 1;
                }
            }
            let mean = sum
                .checked_div(n)
                .map_or(128, |v| v.min(i32::MAX as u64) as i32);
            for pixel in sprite.rgba.as_chunks_mut::<4>().0 {
                for channel in &mut pixel[..3] {
                    let v = mid + (i32::from(*channel) - mean) * contrast / 100;
                    *channel = v.clamp(0, 255) as u8;
                }
            }
        }
        for key in ["chrome", "panel"] {
            for pixel in sprites.get_mut(key).unwrap().rgba.as_chunks_mut::<4>().0 {
                for channel in &mut pixel[..3] {
                    *channel = (u16::from(*channel) * 45 / 100) as u8;
                }
            }
        }
        Ok(Self { sprites })
    }
}
