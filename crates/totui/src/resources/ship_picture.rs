//! The picture of a spaceship, put together as the original's window does it (`civ2.bak` `0x4ade1a`): the Earth, a hull that
//! grows with the structurals, and the other parts at their places; what the hull does not carry yet is a shadow. After
//! the launch the engines burn (`0x4ad527`). The pictures are those of the installation's `ss.dll`, read with bounds;
//! without the file, or where one of them is missing, there is no picture.
use super::{child, contained, decode, read};
use image::{imageops, Rgba, RgbaImage};
use std::collections::BTreeMap;
use std::path::Path;

pub const SIZE: (u32, u32) = (640, 480);
const MOST_BYTES: usize = 8 * 1024 * 1024;
const EARTH: u32 = 499;
/// The first of the pictures with one to eight engines burning.
const FLAMES: u32 = 20_000;
/// The small parts of each kind, and their shadows: structurals, propulsion, fuel, habitation, life support, solar panels.
const SHEETS: [(u32, u32); 6] = [
    (491, 491),
    (441, 442),
    (455, 456),
    (470, 471),
    (480, 481),
    (490, 489),
];
/// The rows of the hull; the last that there are structurals for is drawn alone.
const HULL: std::ops::Range<usize> = 7..31;

/// Kind, how many of the kind it takes, number of the picture, place and size, and where it stands in the sheet of its
/// kind (`0x4adef5..0x4afbd0`), in the order in which they are drawn.
type Row = (usize, i16, u32, u32, u32, u32, u32, u32);
#[rustfmt::skip]
const ROWS: [Row; 88] = [
    (2, 6, 463, 178, 170, 43, 51, 516),
    (2, 6, 464, 393, 104, 61, 40, 560),
    (0, 7, 407, 479, 316, 58, 34, 68),
    (2, 2, 457, 478, 324, 25, 54, 146),
    (2, 2, 458, 506, 313, 38, 39, 172),
    (0, 9, 409, 482, 325, 66, 55, 127),
    (1, 2, 443, 479, 319, 77, 78, 105),
    (0, 0, 400, 312, 157, 253, 240, 0),
    (0, 1, 401, 312, 157, 253, 240, 0),
    (0, 2, 402, 312, 157, 253, 240, 0),
    (0, 3, 403, 312, 157, 253, 240, 0),
    (0, 4, 404, 312, 157, 253, 240, 0),
    (0, 6, 406, 312, 157, 253, 240, 0),
    (0, 8, 408, 312, 157, 253, 240, 0),
    (0, 10, 410, 312, 157, 253, 240, 0),
    (0, 12, 412, 312, 157, 253, 240, 0),
    (0, 14, 414, 311, 157, 254, 240, 0),
    (0, 16, 416, 311, 157, 254, 240, 0),
    (0, 18, 418, 311, 157, 254, 240, 0),
    (0, 20, 421, 311, 157, 254, 240, 0),
    (0, 22, 424, 311, 157, 277, 240, 0),
    (0, 23, 425, 187, 114, 401, 283, 0),
    (0, 24, 426, 187, 114, 401, 283, 0),
    (0, 25, 427, 186, 114, 402, 283, 0),
    (0, 26, 428, 186, 114, 402, 283, 0),
    (0, 27, 429, 187, 114, 401, 283, 0),
    (0, 28, 430, 187, 114, 401, 283, 0),
    (0, 30, 433, 187, 114, 401, 283, 0),
    (0, 32, 436, 187, 114, 401, 283, 0),
    (0, 36, 439, 187, 114, 401, 283, 0),
    (0, 38, 440, 186, 114, 402, 283, 0),
    (1, 6, 449, 442, 117, 33, 43, 462),
    (5, 4, 496, 398, 165, 48, 22, 400),
    (3, 3, 473, 381, 164, 62, 53, 210),
    (4, 4, 487, 453, 169, 48, 36, 360),
    (4, 3, 485, 480, 189, 50, 36, 259),
    (5, 4, 497, 429, 180, 71, 38, 449),
    (4, 1, 481, 508, 210, 43, 32, 48),
    (4, 2, 483, 529, 225, 55, 42, 150),
    (5, 2, 492, 431, 199, 74, 36, 151),
    (3, 2, 471, 431, 206, 69, 58, 74),
    (5, 2, 493, 458, 233, 80, 47, 226),
    (1, 6, 448, 178, 200, 62, 40, 399),
    (5, 3, 494, 300, 197, 18, 24, 307),
    (3, 4, 472, 310, 188, 65, 56, 144),
    (5, 1, 490, 339, 232, 37, 41, 1),
    (5, 3, 495, 300, 217, 73, 60, 326),
    (3, 1, 470, 356, 233, 72, 64, 1),
    (5, 1, 491, 350, 251, 111, 69, 39),
    (4, 4, 486, 265, 237, 49, 44, 310),
    (4, 3, 484, 287, 263, 52, 46, 206),
    (4, 1, 480, 311, 290, 46, 40, 1),
    (4, 2, 482, 328, 310, 57, 53, 92),
    (2, 8, 468, 526, 246, 81, 54, 820),
    (0, 33, 438, 587, 276, 21, 25, 721),
    (1, 8, 453, 582, 273, 47, 43, 645),
    (0, 31, 435, 528, 253, 48, 38, 642),
    (2, 7, 466, 503, 258, 77, 58, 683),
    (0, 29, 432, 557, 291, 25, 25, 579),
    (1, 7, 451, 552, 285, 47, 46, 546),
    (2, 5, 462, 497, 253, 78, 57, 437),
    (0, 21, 423, 552, 285, 24, 26, 524),
    (1, 5, 447, 548, 280, 49, 46, 349),
    (0, 19, 420, 496, 263, 52, 53, 441),
    (2, 1, 456, 474, 267, 75, 65, 70),
    (0, 11, 411, 463, 264, 66, 61, 194),
    (2, 3, 459, 462, 265, 77, 64, 211),
    (2, 1, 455, 444, 283, 68, 68, 1),
    (0, 5, 405, 484, 303, 66, 49, 1),
    (0, 13, 413, 507, 299, 32, 31, 261),
    (1, 1, 442, 516, 297, 47, 51, 57),
    (1, 3, 444, 505, 293, 55, 53, 183),
    (1, 1, 441, 479, 318, 51, 52, 1),
    (0, 19, 419, 446, 287, 44, 64, 396),
    (2, 5, 461, 428, 279, 66, 70, 370),
    (0, 21, 422, 465, 322, 29, 29, 494),
    (1, 5, 446, 461, 316, 52, 51, 296),
    (2, 7, 465, 413, 300, 60, 75, 622),
    (0, 31, 434, 414, 299, 36, 65, 605),
    (0, 29, 431, 445, 348, 29, 29, 549),
    (1, 7, 450, 441, 343, 49, 52, 496),
    (2, 8, 467, 392, 297, 58, 78, 761),
    (0, 33, 437, 421, 348, 28, 30, 691),
    (1, 8, 452, 416, 342, 50, 53, 594),
    (0, 15, 415, 465, 263, 67, 42, 294),
    (2, 4, 460, 463, 257, 80, 50, 289),
    (0, 17, 417, 513, 282, 33, 26, 362),
    (1, 4, 445, 507, 278, 56, 45, 239),
];

/// Where the flames of one to eight engines stand (`0x5d6ac0`).
const BURNING: [(u32, u32, u32, u32); 8] = [
    (497, 311, 88, 78),
    (483, 311, 109, 112),
    (483, 311, 109, 112),
    (483, 288, 115, 135),
    (477, 288, 143, 135),
    (186, 125, 434, 298),
    (186, 125, 448, 298),
    (186, 125, 452, 303),
];

/// The numbered pictures of a library: the resource kind `GIFS`.
pub(super) fn gifs(library: &[u8]) -> Option<BTreeMap<u32, &[u8]>> {
    let u16_at = |at: usize| {
        Some(u16::from_le_bytes(
            library.get(at..at + 2)?.try_into().ok()?,
        ))
    };
    let u32_at = |at: usize| {
        Some(u32::from_le_bytes(
            library.get(at..at + 4)?.try_into().ok()?,
        ))
    };
    let long = |at: usize| u32_at(at).map(|v| v as usize);
    let pe = long(60).filter(|&pe| pe < library.len())?;
    if library.get(pe..pe + 4)? != b"PE\0\0" {
        return None;
    }
    let sections = pe + 24 + usize::from(u16_at(pe + 20)?);
    let section = (0..usize::from(u16_at(pe + 6)?).min(96))
        .map(|i| sections + 40 * i)
        .find(|&s| library.get(s..s + 5) == Some(b".rsrc"))?;
    let (address, base) = (long(section + 12)?, long(section + 20)?);
    // The entries of a directory: a number or a name, and where it leads.
    let entries = |at: usize| -> Option<Vec<(u32, usize)>> {
        let head = base.checked_add(at)?;
        let n = usize::from(u16_at(head + 12)?) + usize::from(u16_at(head + 14)?);
        (0..n.min(4096))
            .map(|k| Some((u32_at(head + 16 + 8 * k)?, long(head + 20 + 8 * k)?)))
            .collect()
    };
    const DEEPER: usize = 1 << 31;
    let kinds = entries(0)?;
    let is_gifs = |id: u32| {
        let at = (id as usize & !DEEPER).checked_add(base)?;
        let letters = library.get(at + 2..at + 10)?;
        (id as usize & DEEPER != 0 && u16_at(at)? == 4 && letters == b"G\0I\0F\0S\0").then_some(())
    };
    let kind = kinds.into_iter().find(|k| is_gifs(k.0).is_some())?.1;
    let mut found = BTreeMap::new();
    for (id, at) in entries(kind & !DEEPER)? {
        // The first language.
        let Some(&(_, data)) = entries(at & !DEEPER)?.first() else {
            continue;
        };
        let place = base.checked_add(data)?;
        let from = long(place)?.checked_sub(address)?.checked_add(base)?;
        let to = from.checked_add(long(place + 4)?)?;
        found.insert(id, library.get(from..to)?);
    }
    Some(found)
}

/// A piece of a picture, without the colour that stands for nothing: that of the picture's last corner.
fn piece(from: &RgbaImage, (x, y, w, h): (u32, u32, u32, u32), nothing: Rgba<u8>) -> RgbaImage {
    let (x, y) = (x.min(from.width()), y.min(from.height()));
    let (w, h) = (w.min(from.width() - x), h.min(from.height() - y));
    let mut out = imageops::crop_imm(from, x, y, w, h).to_image();
    for pixel in out.pixels_mut().filter(|p| **p == nothing) {
        *pixel = Rgba([0; 4]);
    }
    out
}

/// The ship of `parts`, of which `carried` are held by its hull.
pub fn draw(
    library: &[u8],
    parts: [i16; 6],
    carried: [i32; 6],
    burning: bool,
) -> Option<RgbaImage> {
    let gifs = gifs(library)?;
    let mut pictures: BTreeMap<u32, RgbaImage> = BTreeMap::new();
    let mut picture = |id: u32| -> Option<RgbaImage> {
        if let Some(known) = pictures.get(&id) {
            return Some(known.clone());
        }
        let new = decode(gifs.get(&id)?).ok()?;
        pictures.insert(id, new.clone());
        Some(new)
    };
    let mut out = picture(EARTH).filter(|p| p.dimensions() == SIZE)?;
    let hull = HULL.rev().find(|&row| parts[0] >= ROWS[row].1)?;
    let hull_picture = picture(ROWS[hull].2)?;
    let nothing = *hull_picture.get_pixel(0, 0);
    for (n, &(kind, needed, _, x, y, w, h, left)) in ROWS.iter().enumerate() {
        let part = if HULL.contains(&n) {
            if n != hull {
                continue;
            }
            piece(&hull_picture, (x, y, w, h), nothing)
        } else if parts[kind] >= needed {
            let (whole, shadow) = SHEETS[kind];
            let held = kind == 0 || i32::from(needed) <= carried[kind];
            piece(
                &picture(if held { whole } else { shadow })?,
                (left, 1, w, h),
                nothing,
            )
        } else {
            continue;
        };
        imageops::overlay(&mut out, &part, x.into(), y.into());
    }
    let engines = usize::try_from(parts[1]).unwrap_or(0).min(BURNING.len());
    if let Some(row) = engines.checked_sub(1).filter(|_| burning) {
        let (x, y, w, h) = BURNING[row];
        let flames = piece(&picture(FLAMES + row as u32)?, (x, y, w, h), nothing);
        imageops::overlay(&mut out, &flames, x.into(), y.into());
    }
    Some(out)
}

/// The installation's library of these pictures.
pub fn library(home: &Path) -> Option<Vec<u8>> {
    let root = home.canonicalize().ok()?;
    let path = contained(&root, child(&root, "ss.dll").ok()??).ok()?;
    read(&path).ok().filter(|bytes| bytes.len() <= MOST_BYTES)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_damaged_library_has_no_picture() {
        let nothing =
            |bytes: &[u8]| draw(bytes, [3, 1, 1, 1, 1, 1], [3, 1, 1, 1, 1, 1], false).is_none();
        assert!(nothing(b"") && nothing(b"MZ") && nothing(&[0xff; 4096]));
        let mut head = vec![0; 512];
        head[60] = 64;
        head[64..68].copy_from_slice(b"PE\0\0");
        assert!(nothing(&head));
        (head[70], head[84]) = (1, 0);
        head[88..93].copy_from_slice(b".rsrc");
        // It leads out of the file, or to itself.
        for at in 0..512 {
            for value in [0xff, 0x80, 1] {
                let mut bytes = head.clone();
                bytes[at] = value;
                assert!(nothing(&bytes));
            }
        }
    }

    #[test]
    fn the_rows_fit_the_picture() {
        for (kind, needed, _, x, y, w, h, _) in ROWS {
            assert!(x + w <= SIZE.0 && y + h <= SIZE.1);
            assert!(needed <= engine::spaceship::LIMITS[kind]);
        }
    }

    #[test]
    fn installed_ships_grow_with_their_parts() {
        let Some(home) = std::env::var_os("CIVTOT_HOME") else {
            return;
        };
        let Some(library) = library(Path::new(&home)) else {
            return;
        };
        let ship =
            |parts: [i16; 6], carried, burning| draw(&library, parts, carried, burning).unwrap();
        let all = [39, 8, 8, 4, 4, 4];
        let whole = ship(all, all.map(i32::from), false);
        assert_eq!(whole.dimensions(), SIZE);
        assert!(whole.pixels().all(|p| p[3] == 255));
        // The stars stand where no part is.
        assert!(whole.get_pixel(5, 5).0[..3].iter().all(|&c| c < 80));
        let orange = |p: &Rgba<u8>| p[0] > 215 && (100..125).contains(&p[1]) && p[2] < 45;
        assert!(whole.pixels().filter(|p| orange(p)).count() < 50);
        assert_ne!(whole, ship(all, [39, 8, 8, 4, 4, 3], false), "a shadow");
        assert_ne!(whole, ship(all, all.map(i32::from), true), "it burns");
        for kind in 0..6 {
            let mut less = all;
            less[kind] -= 2;
            assert_ne!(whole, ship(less, all.map(i32::from), false), "{kind}");
        }
        let _ = ship([0; 6], [0; 6], true);
        for n in 0..=39 {
            let _ = ship([n, 8, 8, 4, 4, 4], [n.into(), 0, 0, 0, 0, 0], true);
        }
    }
}
