use super::Draw;
use crate::resources::{Mask, Rect, Resources};
use image::RgbaImage;
use std::borrow::Cow;
use std::collections::BTreeMap;

#[derive(Clone)]
pub struct Sprite {
    pub w: u32,
    pub h: u32,
    pub rgba: Vec<u8>,
}
pub struct Atlas {
    pub sprites: BTreeMap<String, Sprite>,
    /// The terrains with a picture over their ground, as `overlay-<terrain>-<n>`, and how many there are.
    pub(super) overlays: BTreeMap<u8, u32>,
    /// The pictures behind the reports, drawn from the file when they are asked for.
    pub(super) backdrops: crate::resources::backdrops::Backdrops,
}

/// The upper left corners of a tile's quarters, by the neighbour they lie towards: north-east, south-east, south-west,
/// north-west.
const QUARTERS: [(u32, u32); 4] = [(32, 0), (32, 16), (0, 16), (0, 0)];

/// The soft edges between two kinds of ground, as the original puts them together when it loads its sheets (static
/// `0x43b13a..0x43b33d`, native `tools/ground_edges_check.py`). `Terrain1` has a mask with black dots along the diamond's
/// sides ("Dither"), a picture for the unexplored ("Blank") and one that land shows towards the sea. A ground's own
/// picture is seen where the mask is black: `edge-<ground>-<quarter>`. ToTPP does the same for its
/// sixteen terrains, whose cells stand that much lower (`TOTPP.dll` `0x1001cf0a`).
///
/// Sheets without these cells have no soft edges.
fn edges(
    cut: impl Fn(Rect, Mask) -> Result<RgbaImage, String>,
    grounds: u32,
    sprites: &mut BTreeMap<String, Sprite>,
) -> Result<(), String> {
    let cell = |x, y, keyed| {
        let rect = Rect { x, y, w: 64, h: 32 };
        let mask = Mask {
            keyed,
            ..Default::default()
        };
        cut(rect, mask)
    };
    let y = grounds * 33 + 84;
    let Ok(mask) = cell(1, y, false) else {
        return Ok(());
    };
    let colours: Vec<u16> = mask
        .pixels()
        .map(|p| engine::palette::rgb555(p[0], p[1], p[2]))
        .collect();
    // The original's pictures begin and end in each row with the first and the last pixel that has not the colour of the
    // cell's corner. Beyond them the mask covers nothing, so what a ground has outside the diamond is seen too.
    let dots: Vec<bool> = colours
        .chunks(64)
        .flat_map(|row| {
            let painted = |c: &u16| *c != colours[0];
            let from = row.iter().position(painted).unwrap_or(64);
            let to = row.iter().rposition(painted).map_or(0, |last| last + 1);
            let seen = move |(x, c): (usize, &u16)| *c == 0 || x < from || x >= to;
            row.iter().enumerate().map(seen)
        })
        .collect();
    let seen_through = |ground: &[u8]| -> Vec<u8> {
        let pixels = ground.as_chunks::<4>().0.iter().zip(&dots);
        pixels
            .flat_map(|(p, dot)| if *dot && p[3] != 0 { *p } else { [0; 4] })
            .collect()
    };
    let mut kinds = vec![(SEA.to_string(), cell(196, y, true)?.into_raw())];
    kinds.extend((0..16).filter(|&id| id != 10).filter_map(|id| {
        let ground = sprites.get(&format!("terrain-{id}-0"))?;
        Some((id.to_string(), ground.rgba.clone()))
    }));
    for (kind, ground) in kinds {
        let rgba = seen_through(&ground);
        for (k, (left, top)) in QUARTERS.into_iter().enumerate() {
            let row = |y: u32| (((top + y) * 64 + left) * 4) as usize;
            let quarter = (0..16).flat_map(|y| rgba[row(y)..row(y) + 128].to_vec());
            let sprite = Sprite {
                w: 32,
                h: 16,
                rgba: quarter.collect(),
            };
            sprites.insert(format!("edge-{kind}-{k}"), sprite);
        }
    }
    // The unexplored covers a tile's edge after everything on it: one picture for all its quarters.
    let dark = seen_through(&cell(131, y, true)?.into_raw());
    for quarters in 1..16 {
        let mut rgba = dark.clone();
        for (i, p) in rgba.as_chunks_mut::<4>().0.iter_mut().enumerate() {
            let at = (i as u32 % 64 / 32 * 32, i as u32 / 64 / 16 * 16);
            let k = QUARTERS.iter().position(|q| *q == at).unwrap_or(0);
            if quarters >> k & 1 == 0 {
                *p = [0; 4];
            }
        }
        sprites.insert(format!("dark-{quarters}"), Sprite { w: 64, h: 32, rgba });
    }
    Ok(())
}

/// Several sheets have the numbers 1 to 4 in light blue in the lower left corner of the river mouths' cells. In the original
/// the tile drawn next covers them; here the known map may end there.
fn clear_label(mouth: &mut Sprite) {
    let (w, h) = (mouth.w as i32, mouth.h as i32);
    for (i, p) in mouth.rgba.as_chunks_mut::<4>().0.iter_mut().enumerate() {
        let (x, y) = (i as i32 % w, i as i32 / w);
        let outside = (2 * x + 1 - w).abs() * h + (2 * y + 1 - h).abs() * w > w * h;
        if outside && p[..3] == [0, 255, 255] {
            *p = [0; 4];
        }
    }
}

/// What land shows towards the sea has a picture of its own.
pub(super) const SEA: &str = "s";

/// Where the pictures over the ground (woods, hills, mountains) stand on the `Terrain2` sheet: 1, 3 or 16 of them,
/// 32, 48 or 64 pixels high. The original has its three at fixed places; ToTPP reads others from the Rules'
/// `@OVERLAYS` (static, `TOTPP.dll` `0x10016037`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Overlay {
    count: u32,
    height: u32,
    y: u32,
}

impl Overlay {
    /// The pictures' rows, eight to a row, with the line below each.
    fn end(self) -> u32 {
        self.y + if self.count == 16 { 2 } else { 1 } * (self.height + 1)
    }

    fn cell(self, n: u32) -> Rect {
        Rect {
            x: 1 + n % 8 * 65,
            y: self.y + n / 8 * (self.height + 1),
            w: 64,
            h: self.height,
        }
    }
}

/// How many terrains these Rules have ([`tot_kit::Rules::grounds_in`]).
fn terrains(rules: &tot_kit::Rules) -> u32 {
    let rows = rules.section("TERRAIN").map_or(0, |s| s.rows.len());
    rules.grounds_in(rows, 0) as u32
}

fn overlays(rules: &tot_kit::Rules) -> BTreeMap<u8, Overlay> {
    let Some(section) = rules.section("OVERLAYS") else {
        let usual = |y| Overlay {
            count: 16,
            height: 32,
            y,
        };
        return [(3, usual(133)), (4, usual(265)), (5, usual(199))].into();
    };
    // ToTPP takes a terrain's number, its abbreviation (the comment of its row) or its name.
    let named = |key: &str| {
        let ground = rules.section("TERRAIN")?;
        (0..terrains(rules) as usize).find(|&t| {
            let is = |name: Option<&String>| {
                name.is_some_and(|n| {
                    n.trim()
                        .trim_start_matches(';')
                        .trim()
                        .eq_ignore_ascii_case(key)
                })
            };
            key.parse() == Ok(t)
                || is(ground.comments.get(t))
                || is(ground.rows.get(t).and_then(|r| r.first()))
        })
    };
    let read = |row: &Vec<String>| {
        let terrain = named(row.first()?.trim())?;
        let number = |k: usize| row.get(k)?.trim().parse::<u32>().ok();
        let count = number(1).filter(|n| [1, 3, 16].contains(n));
        let height = number(2).filter(|n| [32, 48, 64].contains(n));
        let overlay = Overlay {
            count: count.unwrap_or(1),
            height: height.unwrap_or(32),
            y: number(3)?,
        };
        Some((terrain as u8, overlay))
    };
    section.rows.iter().filter_map(read).collect()
}
/// The name of a picture behind a report begins so, its number follows.
pub(super) const BACKDROP: &str = "backdrop-";
/// And of one that stands in a box with great news, by its number in `Tiles.dll`.
pub(super) const NEWS: &str = "news-";
/// Improvements 1..=39 and wonders 40..=67.
pub(super) const IMPROVEMENT_PICTURES: u32 = 68;
/// The first wonder's row in `@IMPROVE`.
const WONDERS_FROM: u32 = 40;
impl Atlas {
    /// The pictures of a game, and those beside the words of its scripts.
    pub fn load(resources: &Resources) -> Result<Self, String> {
        let mut atlas = Self::of_the_game(resources)?;
        for (file, image) in &resources.told_pictures {
            let (w, h) = image.dimensions();
            let rgba = image.as_raw().clone();
            atlas.sprites.insert(told_name(file), Sprite { w, h, rgba });
        }
        Ok(atlas)
    }

    fn of_the_game(resources: &Resources) -> Result<Self, String> {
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
        // Rules with more terrains, three rows each, have a sheet with pictures for those after the eleventh
        // (Hannibal's Appenines, the towns and river beds of the Spanish Civil War). The usual eleven are followed by other things there.
        let rows = resources.rules.section("TERRAIN").map(|s| &s.rows);
        let named = |id: u32| {
            let row = rows?.get(id as usize)?;
            Some(!row.first()?.trim().eq_ignore_ascii_case("not used"))
        };
        let count = terrains(&resources.rules);
        for id in (11..count).filter(|&id| named(id) == Some(true)) {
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
        // The fourth and fifth picture of each ground are its two resources (`0x43aea0..0x43aef6`). A sheet that ends
        // before them has none.
        for id in (0..count).filter(|&id| id < 11 || named(id) == Some(true)) {
            for n in 1..=2 {
                let rect = Rect {
                    x: 1 + (2 + n) * 65,
                    y: 1 + id * 33,
                    w: 64,
                    h: 32,
                };
                let mask = Mask {
                    keyed: true,
                    ..Default::default()
                };
                let _ = add(format!("special-{id}-{n}"), "terrain1", rect, mask);
            }
        }
        let overlays = overlays(&resources.rules);
        for (terrain, overlay) in &overlays {
            for n in 0..overlay.count {
                // A tall picture's lower corners are the sheet's purple. The tiles drawn after it cover them in the
                // original; here the known map may end there.
                let mask = Mask {
                    keyed: true,
                    unit: true,
                    ..Default::default()
                };
                let name = format!("overlay-{terrain}-{n}");
                add(name, "terrain2", overlay.cell(n), mask)?;
            }
        }
        // The river mouths follow the overlay furthest down the sheet, the coastline 98 pixels below them (static,
        // `TOTPP.dll` `0x1001637d` and `0x100163b5`; the original's own places come out the same).
        let mouths = (overlays.values().max_by_key(|o| o.y)).map_or(133, |o| o.end());
        // The original's terrain-improvement overlays (#560/#568), measured
        // from the `Terrain1` sheet's grid (cell pitch 65 x 33, offset 1,1;
        // `docs/evidence/README.md` §Improvement overlays): the Roads and RRs
        // rows hold a hub (piece 0) and eight direction pieces (1 NE, 2 E,
        // 3 SE, 4 S, 5 SW, 6 W, 7 NW, 8 N), and the right column holds the
        // irrigation, farmland, mine and pollution pictures. Their magenta
        // key and the cell corners are transparent.
        let roads = 1 + terrains(&resources.rules) * 33;
        for (prefix, y) in [("road", roads), ("rail", roads + 33)] {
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
        // The fortified unit's palisade, the fortress and the two airbase pictures of `Cities` (#568), labelled
        // FORTIFY, FORTRESS, AIRBASE and AIRBASE (with an aircraft) on the sheet's last
        // row: 64 x 48 cells at x = 208, 273, 338 and y = 423 (the tile's
        // diamond is the lower 32 rows), like the city pictures.
        for (name, x) in [
            ("fortify", 143),
            ("fortress", 208),
            ("airbase-0", 273),
            ("airbase-1", 338),
        ] {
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
        // Behind them the three transporters (the loader `0x43dcd5`), by the kind of each. A scenario's own sheet may end
        // before: then there is a mark in their place.
        for (name, x) in [
            ("transporter-0", 403),
            ("transporter-1", 468),
            ("transporter-2", 533),
        ] {
            let cell = Rect {
                x,
                y: 423,
                w: 64,
                h: 48,
            };
            let mask = Mask {
                keyed: true,
                ..Default::default()
            };
            if resources.crop("cities", cell, mask).is_ok() {
                add(name.into(), "cities", cell, mask)?;
            }
        }
        // The four river mouths (`Terrain2`, cells 1 to 4 of the row at y = 331 with the
        // sheet's "River Mouths" label): the river entering the ocean tile
        // toward NE, SE, SW and NW, measured by their pictures' centroids.
        for index in 0..4 {
            add(
                format!("mouth-{index}"),
                "terrain2",
                Rect {
                    x: 1 + index * 65,
                    y: mouths,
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
        // (pitch 17, from y = 378, 47 below the mouths); right is row 5's second column.
        for (pos, row, extra) in [("u", 3, 0), ("d", 4, 0), ("l", 5, 0), ("r", 5, 1)] {
            for v in 0..8 {
                add(
                    format!("coast-{pos}-{v}"),
                    "terrain2",
                    Rect {
                        x: 1 + (2 * v + extra) * 33,
                        y: mouths + 47 + row * 17,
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
            // Of some grassland, and what nobody has entered yet (`0x43afb0..0x43b005`).
            ("shield", 232),
            ("village", 265),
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
        // Eighty in the original; ToTPP's sheets go on with more rows of nine.
        let sheet = resources.sheets.get("units").map_or(0, |s| s.height());
        let drawn = |id: &u32| *id < 80 || sheet > 10 * 65 && (id / 9 + 1) * 65 <= sheet;
        for id in (0..resources.rules.unit_names().len() as u32).filter(drawn) {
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
        // The 14x14 cells of the city window's rows (`0x4df300..0x4e0d20`): what lacks or is lost in the first line of the
        // sheet, then what comes in. A scenario's own sheet may end before them.
        for (i, name) in [
            "hunger",
            "shortage",
            "corruption",
            "food",
            "shield",
            "trade",
            "luxury",
            "tax",
            "science",
        ]
        .into_iter()
        .enumerate()
        {
            let i = i as u32;
            let (x, y) = (1 + 15 * (i % 3), 290 + 15 * (i / 3));
            let mask = Mask {
                keyed: true,
                ..Default::default()
            };
            let rect = Rect { x, y, w: 14, h: 14 };
            let _ = add(format!("sum-{name}"), "icons", rect, mask);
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
        // The explosion of a battle, one picture after the other.
        for n in 0..super::battles::BLASTS {
            let (x, y) = (1 + 33 * n, 356);
            let rect = Rect { x, y, w: 32, h: 32 };
            let mask = Mask {
                keyed: true,
                ..Default::default()
            };
            let _ = add(format!("blast-{n}"), "icons", rect, mask);
        }
        // The advances' icons by kind and age (`0x43c7f1..0x43c897`), and all faces of `People`, a row for each age
        // (`0x43cc25`). A scenario's own sheets may end before them.
        for (kind, epoch) in (0..5).flat_map(|k| (0..4).map(move |e| (k, e))) {
            let (x, y) = (343 + 37 * kind, 211 + 21 * epoch);
            let rect = Rect { x, y, w: 36, h: 20 };
            let _ = add(
                format!("advance-{kind}-{epoch}"),
                "icons",
                rect,
                Mask::default(),
            );
        }
        for (age, column) in (0..4).flat_map(|a| (0..11).map(move |c| (a, c))) {
            let (x, y) = (2 + 28 * column, 6 + 31 * age);
            let rect = Rect { x, y, w: 27, h: 30 };
            let mask = Mask {
                keyed: true,
                ..Default::default()
            };
            let _ = add(format!("face-{age}-{column}"), "people", rect, mask);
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
            for column in 0..8 {
                // The walled ones stand on the right half of the sheet, behind the styles' names.
                let (kind, x) = match column {
                    0..4 => ("city", 1 + 65 * column),
                    _ => ("city-walled", 334 + 65 * (column - 4)),
                };
                let _ = add(
                    format!("{kind}-{row}-{}", column % 4),
                    "cities",
                    Rect { x, y, w: 64, h: 48 },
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
        for index in 0..4 {
            if let Some(mouth) = sprites.get_mut(&format!("mouth-{index}")) {
                clear_label(mouth);
            }
        }
        let cut = |rect, mask| resources.crop("terrain1", rect, mask);
        edges(cut, terrains(&resources.rules), &mut sprites)?;
        let overlays = overlays.into_iter().map(|(t, o)| (t, o.count)).collect();
        Ok(Self {
            sprites,
            overlays,
            backdrops: resources.backdrops.clone(),
        })
    }
}

/// The name of a picture beside a script's words: letters and digits, whatever its path is.
fn told_name(file: &str) -> String {
    let mark = file.bytes().fold(0xcbf2_9ce4_8422_2325_u64, |h, b| {
        (h ^ u64::from(b)).wrapping_mul(0x0000_0100_0000_01b3)
    });
    format!("told-{mark:016x}")
}

/// The name of the picture a script wants.
pub(super) fn told_picture(picture: &engine::scripts::ScriptPicture) -> String {
    let name = told_name(&engine::scripts::plain(&picture.file));
    match picture.part {
        Some([x, y, w, h]) => format!("{name}@{x}.{y}.{w}.{h}"),
        None => name,
    }
}

impl Atlas {
    pub(super) fn has_clouds(&self) -> bool {
        crate::resources::backdrops::has_clouds(&self.backdrops)
    }

    /// `x.y.w.h` of a picture.
    fn part(&self, whole: &str, part: &str) -> Option<Sprite> {
        let whole = self.sprites.get(whole)?;
        let numbers: Option<Vec<usize>> = part.split('.').map(|n| n.parse().ok()).collect();
        let [x, y, w, h] = numbers?[..] else {
            return None;
        };
        let (right, bottom) = (x.checked_add(w)?, y.checked_add(h)?);
        if w == 0 || h == 0 || right > whole.w as usize || bottom > whole.h as usize {
            return None;
        }
        let row = |y: usize| &whole.rgba[4 * (y * whole.w as usize + x)..][..4 * w];
        Some(Sprite {
            w: w as u32,
            h: h as u32,
            rgba: (y..bottom).flat_map(row).copied().collect(),
        })
    }

    /// A picture by its name. `terrain-2-1~3...s` is the ground `terrain-2-1` with the edges `edge-3-0` and `edge-s-3`
    /// on it, a place for each quarter: put together once and drawn as one picture. `terrain-2-1+river-3+road-1` are the
    /// pictures of a tile one over the other ([`together`]); those that the sheets lack are left out.
    pub fn picture(&self, name: &str) -> Option<Cow<'_, Sprite>> {
        if let Some(report) = name.strip_prefix(BACKDROP) {
            let gif = self.backdrops.get(&report.parse().ok()?)?;
            let picture = crate::resources::backdrops::draw(gif, super::ledger::PICTURE_SIZE)?;
            return Some(Cow::Owned(Sprite {
                w: picture.width(),
                h: picture.height(),
                rgba: picture.into_raw(),
            }));
        }
        if let Some(news) = name.strip_prefix(NEWS) {
            let gif = self.backdrops.get(&news.parse().ok()?)?;
            let picture = crate::resources::backdrops::whole(gif)?;
            return Some(Cow::Owned(Sprite {
                w: picture.width(),
                h: picture.height(),
                rgba: picture.into_raw(),
            }));
        }
        if let Some(n) = name.strip_prefix("cloud-") {
            let picture = crate::resources::backdrops::cloud(&self.backdrops, n.parse().ok()?)?;
            return Some(Cow::Owned(Sprite {
                w: picture.width(),
                h: picture.height(),
                rgba: picture.into_raw(),
            }));
        }
        if let Some((whole, part)) = name.split_once('@') {
            return self.part(whole, part).map(Cow::Owned);
        }
        if name.contains('+') {
            let mut layers = name.split('+').filter_map(|layer| self.picture(layer));
            let mut out = layers.next()?.into_owned();
            for layer in layers.filter(|l| (l.w, l.h) == (out.w, out.h)) {
                let over = layer.rgba.as_chunks::<4>().0;
                for (under, p) in out.rgba.as_chunks_mut::<4>().0.iter_mut().zip(over) {
                    if p[3] != 0 {
                        *under = *p;
                    }
                }
            }
            return Some(Cow::Owned(out));
        }
        let Some((ground, corners)) = name.split_once('~') else {
            return self.sprites.get(name).map(Cow::Borrowed);
        };
        let mut out = self.sprites.get(ground)?.clone();
        for (k, kind) in corners.split('.').enumerate().take(4) {
            let Some(edge) = self.sprites.get(&format!("edge-{kind}-{k}")) else {
                continue;
            };
            let (left, top) = QUARTERS[k];
            for (i, p) in edge.rgba.as_chunks::<4>().0.iter().enumerate() {
                let (x, y) = (left + i as u32 % edge.w, top + i as u32 / edge.w);
                let at = ((y * out.w + x) * 4) as usize;
                if let Some(under) = out.rgba.get_mut(at..at + 4).filter(|_| p[3] != 0) {
                    under.copy_from_slice(p);
                }
            }
        }
        Some(Cow::Owned(out))
    }

    /// Whether these sheets have soft edges.
    pub(super) fn soft_edges(&self) -> bool {
        self.sprites.contains_key("dark-1")
    }

    /// The picture over the ground of `terrain`, and its height: of sixteen the one for `joined`, the neighbours of
    /// the same terrain (north-east 1, south-east 2, south-west 4, north-west 8), of three the one for the
    /// ground's own `variant`.
    pub(super) fn overlay(
        &self,
        terrain: u8,
        joined: usize,
        variant: u32,
    ) -> Option<(String, f64)> {
        let n = match self.overlays.get(&terrain)? {
            16 => joined as u32,
            3 => variant,
            _ => 0,
        };
        let name = format!("overlay-{terrain}-{n}");
        let height = f64::from(self.sprites.get(&name)?.h);
        Some((name, height))
    }
}

/// The pictures of a tile that lie on each other, 64 x 32 without half-transparent pixels, drawn as one: a map has
/// several to a tile, and one drawn picture costs what the next does. `play.js` does the same for the browser.
#[cfg_attr(not(feature = "desktop"), allow(dead_code))]
pub(super) fn together(draws: Vec<Draw>) -> Vec<Draw> {
    const TILE_PICTURES: [&str; 14] = [
        "terrain",
        "overlay",
        "river",
        "mouth",
        "road",
        "rail",
        "irrigation",
        "farmland",
        "mine",
        "pollution",
        "special",
        "shield",
        "village",
        "dark",
    ];
    let mut out: Vec<Draw> = Vec::with_capacity(draws.len());
    // Whether the last sprite is a tile's picture.
    let mut open = false;
    for draw in draws {
        let Draw::Sprite { x, y, w, h, sprite } = &draw else {
            out.push(draw);
            continue;
        };
        let kind = sprite.split('-').next().unwrap_or_default();
        let on_a_tile = *w == 2. * *h && TILE_PICTURES.contains(&kind);
        if let (
            true,
            true,
            Some(Draw::Sprite {
                x: x0,
                y: y0,
                w: w0,
                h: h0,
                sprite: under,
            }),
        ) = (open, on_a_tile, out.last_mut())
        {
            if (&*x0, &*y0, &*w0, &*h0) == (x, y, w, h) {
                under.push('+');
                under.push_str(sprite);
                continue;
            }
        }
        open = on_a_tile;
        out.push(draw);
    }
    out
}

/// Which of its three pictures a tile's ground has (static, `0x4655ed`, table `0x5d4898`).
pub(super) fn ground_variant(x: u16, y: u16) -> u32 {
    const TABLE: [u32; 16] = [0, 1, 2, 1, 0, 1, 2, 2, 1, 2, 0, 1, 2, 0, 0, 1];
    TABLE[usize::from((x ^ y).wrapping_add(x >> 1) & 15)]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::client::Edges;
    use crate::resources::{crop, decode};
    use engine::palette::rgb555;
    use engine::player::TileView;
    use sha2::{Digest, Sha256};

    const VECTORS: &str = include_str!("../../../../docs/evidence/ground-edges-vectors.txt");

    /// A sheet's grounds and edges, or `None` without the installation.
    fn cut(folder: &str, grounds: u32) -> Option<Atlas> {
        let home = std::env::var("CIVTOT_HOME").ok()?;
        let folder = std::path::Path::new(&home).join(folder.replace('_', " "));
        let folder = match folder.is_dir() {
            true => folder,
            // Names that have an underscore of their own.
            false => std::path::Path::new(&home).join(folder.to_str()?.replace("ToT ", "ToT_")),
        };
        let sheet = std::fs::read_dir(folder).ok()?.flatten().find(|f| {
            f.file_name()
                .to_string_lossy()
                .eq_ignore_ascii_case("terrain1.bmp")
        })?;
        let sheet = decode(&std::fs::read(sheet.path()).unwrap()).unwrap();
        let mut sprites = BTreeMap::new();
        for (id, v) in (0..grounds).flat_map(|id| (0..3).map(move |v| (id, v))) {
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
            let image = crop(&sheet, rect, mask).unwrap();
            let sprite = Sprite {
                w: 64,
                h: 32,
                rgba: image.into_raw(),
            };
            sprites.insert(format!("terrain-{id}-{v}"), sprite);
        }
        edges(|rect, mask| crop(&sheet, rect, mask), grounds, &mut sprites).unwrap();
        let overlays = BTreeMap::new();
        Some(Atlas {
            sprites,
            overlays,
            backdrops: Default::default(),
        })
    }

    /// What the probe hashes: the pictures one over the other on a surface of `0x1234`, in 15-bit colour.
    fn hash(atlas: &Atlas, names: &[String]) -> String {
        let mut surface = vec![0x1234u16; 64 * 32];
        for name in names {
            let picture = atlas.picture(name).unwrap();
            assert_eq!((picture.w, picture.h), (64, 32), "{name}");
            for (under, p) in surface.iter_mut().zip(picture.rgba.as_chunks::<4>().0) {
                if p[3] != 0 {
                    *under = rgb555(p[0], p[1], p[2]);
                }
            }
        }
        let bytes: Vec<u8> = surface.iter().flat_map(|p| p.to_le_bytes()).collect();
        format!("{:x}", Sha256::digest(&bytes))[..16].to_string()
    }

    /// `docs/evidence/ground-edges-vectors.txt` (`tools/ground_edges_check.py`): which edges a tile has, and with the
    /// installation every pixel of the ground, its edges and the unexplored over them, as civ2.bak paints them.
    #[test]
    fn native_ground_edges_vectors() {
        let (mut tiles, mut compared, mut soft) = (0, 0, 0);
        let mut atlas: Option<(&str, Option<Atlas>)> = None;
        for line in VECTORS.lines().filter(|l| l.starts_with("tile: ")) {
            let f: Vec<&str> = line.split(' ').collect();
            let pair = |s: &str, by| -> (i32, i32) {
                let (a, b) = s.split_once(by).unwrap();
                (a.parse().unwrap(), b.parse().unwrap())
            };
            let ((w2, h), at) = (pair(f[2], 'x'), pair(f[4], ','));
            let level: f64 = f[5].parse().unwrap();
            let seen: Vec<Option<TileView>> = f[6]
                .chars()
                .zip(f[7].chars())
                .map(|(ground, unseen)| {
                    (unseen == '0').then(|| TileView {
                        terrain: ground.to_digit(16).unwrap() as u8,
                        river: false,
                        special: false,
                        road: false,
                        rail: false,
                    })
                })
                .collect();
            let grid = (w2 as u16, h as u16, f[3] == "0");
            let terrain: u8 = f[9].parse().unwrap();
            let got = Edges::of(grid, &seen, at.0, at.1, terrain, level);
            // Client policy: the ground of a tile nobody has seen is not told. The original puts it under the
            // unexplored's dots, which cover it, but for the one level that has these edges and not those.
            let hidden = Edges::of(grid, &seen, at.0, at.1, terrain, 0.).dark;
            let kinds: Vec<&str> = (f[11].split('.').enumerate())
                .map(|(k, kind)| if hidden >> k & 1 != 0 { "" } else { kind })
                .collect();
            let kinds = kinds.join(".");
            let ground = match kinds.as_str() {
                "..." => String::new(),
                kinds => format!("~{kinds}"),
            };
            let want = (ground, f[12].parse::<usize>().unwrap());
            assert_eq!((got.ground.clone(), got.dark), want, "{line}");
            tiles += 1;
            soft += usize::from(!got.ground.is_empty());
            if atlas.as_ref().is_none_or(|a| a.0 != f[1]) {
                atlas = Some((f[1], cut(f[1], 11)));
            }
            let Some((_, Some(atlas))) = &atlas else {
                continue;
            };
            let mut names = Vec::new();
            if terrain != 10 {
                let variant = ground_variant(at.0 as u16, at.1 as u16);
                assert_eq!(variant.to_string(), f[10], "{line}");
                // With the grounds of the unseen neighbours, as the original paints them.
                names.push(format!("terrain-{terrain}-{variant}~{}", f[11]));
            }
            names.extend((got.dark != 0).then(|| format!("dark-{}", got.dark)));
            assert_eq!(hash(atlas, &names), f[13], "{line}");
            compared += 1;
        }
        assert!(tiles == 480 && soft > 200, "{tiles} {soft}");
        let installed = std::env::var("CIVTOT_HOME").is_ok();
        assert!(compared == 480 || !installed, "{compared}");
    }

    #[test]
    fn a_river_mouths_label_is_cleared_and_its_water_stays() {
        let blue = [0, 255, 255, 255];
        let mut mouth = Sprite {
            w: 64,
            h: 32,
            rgba: [blue; 64 * 32].concat(),
        };
        mouth.rgba[4 * (64 * 30 + 3)..][..4].copy_from_slice(&[9, 9, 9, 255]);
        clear_label(&mut mouth);
        let at = |x: usize, y: usize| &mouth.rgba[4 * (64 * y + x)..][..4];
        assert_eq!([at(0, 31), at(63, 0), at(8, 27)], [[0; 4]; 3]);
        assert_eq!([at(32, 16), at(1, 15), at(31, 31)], [blue; 3]);
        assert_eq!(at(3, 30), [9, 9, 9, 255]);
    }

    /// Tile pictures on the same place become one, in their order; anything between them, beside them or of another kind
    /// keeps them apart. The pictures are laid over each other, and what the sheets lack is left out.
    #[test]
    fn the_pictures_of_a_tile_are_drawn_as_one() {
        let on = |x: f64, h: f64, name: &str| Draw::Sprite {
            x,
            y: 5.,
            w: 64.,
            h,
            sprite: name.into(),
        };
        let line = || Draw::Line {
            x: 0.,
            y: 0.,
            x2: 1.,
            y2: 1.,
            color: "#fff".into(),
            width: 1.,
        };
        let draws = vec![
            on(0., 32., "terrain-9-0"),
            on(0., 32., "river-3"),
            on(0., 32., "road-1"),
            on(0., 32., "dark-1"),
            on(64., 32., "terrain-1-0"),
            on(64., 48., "overlay-1-0"),
            on(64., 32., "road-1"),
            line(),
            on(64., 32., "road-2"),
            on(64., 32., "city-1"),
            on(64., 32., "dark-3"),
        ];
        let names: Vec<_> = together(draws)
            .into_iter()
            .filter_map(|d| match d {
                Draw::Sprite { sprite, .. } => Some(sprite),
                _ => None,
            })
            .collect();
        let want = [
            "terrain-9-0+river-3+road-1+dark-1",
            "terrain-1-0",
            "overlay-1-0",
            "road-1",
            "road-2",
            "city-1",
            "dark-3",
        ];
        assert_eq!(names, want);

        let plain = |colour: [u8; 4], from: usize| Sprite {
            w: 64,
            h: 32,
            rgba: (0..64 * 32)
                .flat_map(|i| if i % 64 >= from { colour } else { [0; 4] })
                .collect(),
        };
        let sprites = BTreeMap::from([
            ("river-3".to_string(), plain([1, 1, 1, 255], 0)),
            ("road-1".to_string(), plain([2, 2, 2, 255], 32)),
            ("dark-3".to_string(), plain([3, 3, 3, 255], 48)),
        ]);
        let overlays = BTreeMap::new();
        let atlas = Atlas {
            sprites,
            overlays,
            backdrops: Default::default(),
        };
        // These sheets have no ground 9.
        let tile = atlas.picture("terrain-9-0+river-3+road-1+dark-3").unwrap();
        let at = |x: usize| tile.rgba[4 * x];
        assert_eq!((tile.w, tile.h), (64, 32));
        assert_eq!([at(31), at(32), at(47), at(48)], [1, 2, 2, 3]);
        assert!(atlas.picture("terrain-9-0+road-7").is_none());
    }

    /// The same for the two installed sheets of sixteen grounds, whose cells stand where ToTPP reads them.
    #[test]
    fn native_edges_of_sixteen_grounds() {
        let mut compared = 0;
        let mut atlas: Option<(&str, Option<Atlas>)> = None;
        for line in VECTORS.lines().filter(|l| l.starts_with("sixteen: ")) {
            let f: Vec<&str> = line.split(' ').collect();
            if atlas.as_ref().is_none_or(|a| a.0 != f[1]) {
                atlas = Some((f[1], cut(f[1], 16)));
            }
            let Some((_, Some(atlas))) = &atlas else {
                continue;
            };
            let mut names = vec![format!("terrain-{}-{}~{}", f[2], f[3], f[4])];
            names.extend((f[5] != "0").then(|| format!("dark-{}", f[5])));
            assert_eq!(hash(atlas, &names), f[7], "{line}");
            compared += 1;
        }
        assert!(compared == 120 || std::env::var("CIVTOT_HOME").is_err());
    }
}
