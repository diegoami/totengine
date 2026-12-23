//! Independent adapter for the separately licensed Freeciv artwork pack.
use super::{Atlas, Sprite};
use crate::resources::Resources;
use image::{imageops, Rgba, RgbaImage};
use std::collections::BTreeMap;

fn named(r: &Resources, tag: &str) -> Result<RgbaImage, String> {
    let s = r
        .isotrident
        .as_ref()
        .and_then(|m| m.get(tag))
        .ok_or_else(|| format!("Isotrident sprite missing: {tag}"))?;
    let [x, y, w, h] = s.rect;
    Ok(imageops::crop_imm(&r.sheets[&s.sheet], x, y, w, h).to_image())
}
/// Deterministic fallback stone for the shared band/dialog keys the Freeciv
/// pack does not supply (a flat colour would break the material language, and
/// a missing key breaks the browser renderer).
fn stone(base: u8, seed: u32) -> RgbaImage {
    RgbaImage::from_fn(64, 64, |x, y| {
        let n = (x.wrapping_mul(7) ^ y.wrapping_mul(13) ^ seed) % 19;
        let v = (i32::from(base) + n as i32 - 9).clamp(0, 255) as u8;
        Rgba([v, v, v.saturating_sub(2), 255])
    })
}

/// Authored fallback markers for the measured Original resource crops.
fn resource_icon(kind: u8) -> RgbaImage {
    let mut image = RgbaImage::new(20, 20);
    let mut put = |x: u32, y: u32, c: [u8; 4]| image.put_pixel(x, y, Rgba(c));
    match kind {
        // Food: a green sheaf.
        0 => {
            for y in 5..14 {
                put(7, y, [95, 160, 60, 255]);
                put(12, y, [95, 160, 60, 255]);
            }
            for x in 5..16 {
                put(x, 14, [95, 160, 60, 255]);
            }
        }
        // Taxes: a gold coin.
        1 => {
            for y in 3..17 {
                for x in 3..17 {
                    let edge = !(4..16).contains(&x) || !(4..16).contains(&y);
                    put(
                        x,
                        y,
                        if edge {
                            [232, 200, 90, 255]
                        } else {
                            [160, 125, 35, 255]
                        },
                    );
                }
            }
        }
        // Luxury: a purple cup.
        2 => {
            for y in 4..12 {
                for x in 5..15 {
                    put(x, y, [198, 138, 221, 255]);
                }
            }
            for x in 8..12 {
                put(x, 12, [143, 90, 168, 255]);
            }
        }
        // Science: a blue flask.
        3 => {
            for y in 3..9 {
                put(9, y, [210, 230, 240, 255]);
                put(10, y, [210, 230, 240, 255]);
            }
            for y in 9..17 {
                for x in 5..15 {
                    put(x, y, [60, 130, 190, 255]);
                }
            }
        }
        // Support/Production: a grey shield.
        _ => {
            for y in 3..13 {
                let inset = if y < 6 { 3 } else { 3 + (y - 6) / 3 };
                for x in inset..20 - inset {
                    put(x, y, [185, 184, 176, 255]);
                }
            }
        }
    }
    image
}

/// Authored 10x10 fallback for the radius map's yield crops: a wheat ear, a
/// shield, a trade arrow and a cross for "no output", each with a dark rim so
/// overlapping icons stay countable.
fn yield_icon(kind: u8) -> RgbaImage {
    const SHAPES: [[&str; 10]; 4] = [
        [
            "..........",
            "..##..##..",
            "..######..",
            "...####...",
            "..######..",
            "...####...",
            "....##....",
            "....##....",
            "..######..",
            "..........",
        ],
        [
            "..........",
            ".########.",
            ".########.",
            ".########.",
            ".########.",
            "..######..",
            "..######..",
            "...####...",
            "....##....",
            "..........",
        ],
        [
            "..........",
            "..####....",
            ".##..##...",
            ".##...##..",
            "......##..",
            "...##.##..",
            "....####..",
            ".....###..",
            "...#####..",
            "..........",
        ],
        [
            "..........",
            ".##....##.",
            "..##..##..",
            "...####...",
            "....##....",
            "...####...",
            "..##..##..",
            ".##....##.",
            "..........",
            "..........",
        ],
    ];
    let color = [
        [236, 196, 60, 255],
        [90, 120, 230, 255],
        [240, 140, 30, 255],
        [200, 60, 60, 255],
    ][usize::from(kind)];
    let shape = SHAPES[usize::from(kind)];
    let on = |x: i32, y: i32| {
        (0..10).contains(&x)
            && (0..10).contains(&y)
            && shape[y as usize].as_bytes()[x as usize] == b'#'
    };
    RgbaImage::from_fn(10, 10, |x, y| {
        let (x, y) = (x as i32, y as i32);
        if on(x, y) {
            Rgba(color)
        } else if on(x - 1, y) || on(x + 1, y) || on(x, y - 1) || on(x, y + 1) {
            Rgba([10, 10, 10, 255])
        } else {
            Rgba([0, 0, 0, 0])
        }
    })
}

/// Authored 36x20 fallback for an improvement or wonder picture: a framed
/// plate with a plain building, wonders framed in gold, the colour set by the
/// number so neighbouring rows differ.
fn improvement_picture(id: u32) -> RgbaImage {
    let hue = [
        [120, 90, 70],
        [70, 110, 90],
        [80, 90, 130],
        [125, 110, 60],
        [105, 75, 110],
    ][id as usize % 5];
    let frame = if id >= 40 {
        [212, 176, 90, 255]
    } else {
        [150, 150, 140, 255]
    };
    RgbaImage::from_fn(36, 20, |x, y| {
        let roof = (4..9).contains(&y) && x.abs_diff(18) <= (y - 4) * 3;
        let body = (9..17).contains(&y) && (8..29).contains(&x) && x % 5 != 0;
        Rgba(if x == 0 || y == 0 || x == 35 || y == 19 {
            frame
        } else if roof || body {
            [222, 214, 190, 255]
        } else {
            [hue[0], hue[1], hue[2], 255]
        })
    })
}

fn sprite(image: RgbaImage) -> Sprite {
    Sprite {
        w: image.width(),
        h: image.height(),
        rgba: image.into_raw(),
    }
}
fn normalize(name: &str) -> String {
    name.chars()
        .filter(|c| c.is_ascii_alphanumeric())
        .flat_map(char::to_lowercase)
        .collect()
}
fn unit_tag(name: &str) -> String {
    // Rules IDs are never Freeciv sprite positions. Match semantic labels, with
    // explicit aliases for the authored campaign fixture and common ToT labels.
    let name = normalize(name);
    let tag = match name.as_str() {
        "pioneers" => "settlers",
        "runners" | "scouts" => "explorer",
        "guards" => "phalanx",
        "legion" | "legions" => "legion",
        "mechinf" | "mechanizedinfantry" => "mech_inf",
        "alpinetroops" => "alpine_troops",
        "elephant" => "elephants",
        "stealthfighter" | "stlthftr" => "stealth_fighter",
        "stealthbomber" | "stlthbmbr" => "stealth_bomber",
        "aegiscruiser" => "aegis_cruiser",
        "cruisemsl" | "cruisemissile" => "cruise_missile",
        "nuclearmsl" | "nuclearmissile" => "nuclear",
        "partisans" => "partisan",
        other => other,
    };
    format!("u.{tag}_Idle")
}

pub(super) fn atlas(r: &Resources) -> Result<Atlas, String> {
    let mut sprites = BTreeMap::new();
    for (id, tag) in [
        "desert",
        "plains",
        "grassland",
        "forest",
        "hills",
        "mountains",
        "tundra",
        "arctic",
        "swamp",
        "jungle",
    ]
    .iter()
    .enumerate()
    {
        let image = named(r, &format!("t.l0.{tag}1"))?;
        for v in 0..3 {
            sprites.insert(format!("terrain-{id}-{v}"), sprite(image.clone()));
        }
    }
    // The initial fallback uses open-water cells. Coast matching is a separate
    // presentation refinement; gameplay still uses the engine's actual map.
    let mut water = RgbaImage::new(64, 32);
    for (tag, x, y) in [("u", 0, 0), ("r", 32, 0), ("l", 0, 16), ("d", 32, 16)] {
        imageops::overlay(
            &mut water,
            &named(r, &format!("t.l0.coast_cell_{tag}000"))?,
            x,
            y,
        );
    }
    for (x, y, p) in water.enumerate_pixels_mut() {
        if ((f64::from(x) + 0.5 - 32.) / 32.).abs() + ((f64::from(y) + 0.5 - 16.) / 16.).abs() > 1.
        {
            p[3] = 0;
        }
    }
    for v in 0..3 {
        sprites.insert(format!("terrain-10-{v}"), sprite(water.clone()));
    }
    // Isotrident's base terrain already contains these features.
    for name in ["forest", "hills", "mountains"] {
        for v in 0..8 {
            sprites.insert(format!("{name}-{v}"), sprite(RgbaImage::new(64, 32)));
        }
    }
    for (id, name) in r.rules.unit_names().iter().take(80).enumerate() {
        let mut image = RgbaImage::new(64, 64);
        if let Ok(source) = named(r, &unit_tag(name)) {
            let scaled = imageops::resize(&source, 48, 48, imageops::FilterType::Nearest);
            imageops::overlay(&mut image, &scaled, 8, 12);
        } else {
            // Visible neutral marker for an unsupported custom unit, rather
            // than silently presenting another named unit's artwork.
            for y in 20..58 {
                for x in 14..50 {
                    let edge =
                        x == 14 || x == 49 || y == 20 || y == 57 || x == y - 6 || x + y == 70;
                    image.put_pixel(
                        x,
                        y,
                        Rgba(if edge {
                            [235, 211, 127, 255]
                        } else {
                            [45, 45, 45, 255]
                        }),
                    );
                }
            }
        }
        sprites.insert(format!("unit-{id}"), sprite(image));
    }
    for (id, tag) in [(0, "city.european_city_0"), (1, "city.european_city_2")] {
        sprites.insert(format!("city-{id}"), sprite(named(r, tag)?));
    }
    for (role, tag) in [
        (0, "citizen.content_0"),
        (1, "specialist.entertainer_0"),
        (2, "specialist.taxman_0"),
        (3, "specialist.scientist_0"),
    ] {
        sprites.insert(
            format!("citizen-{role}"),
            sprite(imageops::resize(
                &named(r, tag)?,
                27,
                32,
                imageops::FilterType::Nearest,
            )),
        );
    }
    for key in ["chrome", "panel"] {
        sprites.insert(
            key.into(),
            sprite(RgbaImage::from_pixel(8, 8, Rgba([39, 46, 40, 255]))),
        );
    }
    // The map frame, its sunken info panel and the dialogs use these keys on
    // every loaded screen; the Freeciv pack has no equivalent stone, so the
    // adapter authors the same dark speckled material.
    sprites.insert("band".into(), sprite(stone(62, 0x51f3)));
    sprites.insert("panel-mid".into(), sprite(stone(58, 0x9a27)));
    for (kind, key) in [
        (0, "resource-food"),
        (1, "resource-tax"),
        (2, "resource-luxury"),
        (3, "resource-science"),
        (4, "resource-production"),
        (5, "resource-support"),
    ] {
        sprites.insert(key.into(), sprite(resource_icon(kind)));
    }
    for (kind, key) in ["yield-food", "yield-shield", "yield-trade", "yield-none"]
        .into_iter()
        .enumerate()
    {
        sprites.insert(key.into(), sprite(yield_icon(kind as u8)));
    }
    for id in 1..super::atlas::IMPROVEMENT_PICTURES {
        sprites.insert(format!("improvement-{id}"), sprite(improvement_picture(id)));
    }
    Ok(Atlas { sprites })
}
