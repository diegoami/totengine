//! The dark pictures behind the reports: the resources 50 to 59 of the installation's `Tiles.dll`. The original opens each
//! report with a number and loads the picture 49 above it (`civ2.bak` `0x420eec`; *native*,
//! `docs/evidence/report-windows.json`). The file is read with bounds; without it, or where a picture is missing or
//! damaged, the report stands on the plain stone.
use super::{decode, ship_picture::gifs};
use image::{imageops, RgbaImage};
use std::collections::BTreeMap;
use std::sync::Arc;

/// The pictures as they lie in the file, by the number of their report.
pub type Backdrops = BTreeMap<u32, Arc<[u8]>>;

const BEFORE_THE_FIRST: u32 = 49;
/// The cloud of a nuclear missile, eleven pictures in two rows of the resource 85.
const CLOUD: u32 = 85 - BEFORE_THE_FIRST;
pub const CLOUDS: u32 = 11;
/// The dark rosette of the resource 90, which lies behind our Civilopedia.
pub const CIVILOPEDIA: u32 = 90 - BEFORE_THE_FIRST;
const REPORTS: std::ops::RangeInclusive<u32> = 1..=10;
/// The pictures of the boxes with great news, two of each for the ages before and after Electricity: a city taken 70, disorder
/// 72, a celebration 74, a new city 76 (`0x4c558f` with its callers; static).
pub const NEWS: std::ops::RangeInclusive<u32> = 70..=77;
/// The largest side of a picture here; those of the game are 601 x 425 at most.
const LARGEST: u32 = 2048;
/// How bright a picture may be on the whole, for light letters on it. Most of the game's are darker as they are.
const BRIGHTEST: u64 = 40;
/// Lights above this are drawn together, or small letters on them are hard to read.
const GLARE: u64 = 52;

pub fn of(library: &[u8]) -> Backdrops {
    let Some(found) = gifs(library) else {
        return Backdrops::new();
    };
    let one = |n: u32| Some((n, Arc::from(*found.get(&(n + BEFORE_THE_FIRST))?)));
    let news = |n: u32| Some((n, Arc::from(*found.get(&n)?)));
    REPORTS
        .chain([CLOUD, CIVILOPEDIA])
        .filter_map(one)
        .chain(NEWS.filter_map(news))
        .collect()
}

/// A picture as it is, for a box of its own.
pub fn whole(gif: &[u8]) -> Option<RgbaImage> {
    let picture = decode(gif).ok()?;
    let (w, h) = picture.dimensions();
    (w >= 16 && h >= 16 && w.max(h) <= LARGEST).then_some(picture)
}

/// The middle of the picture in the shape of `room`, no brighter than letters allow.
pub fn draw(gif: &[u8], room: (f64, f64)) -> Option<RgbaImage> {
    let whole = decode(gif).ok()?;
    let (w, h) = whole.dimensions();
    if w < 16 || h < 16 || w.max(h) > LARGEST {
        return None;
    }
    let shape = room.0 / room.1;
    let wide = (f64::from(h) * shape).round().clamp(1., f64::from(w)) as u32;
    let high = (f64::from(w) / shape).round().clamp(1., f64::from(h)) as u32;
    let mut out = imageops::crop_imm(&whole, (w - wide) / 2, (h - high) / 2, wide, high).to_image();
    let light = |p: &image::Rgba<u8>| p.0[..3].iter().map(|&c| u64::from(c)).sum::<u64>() / 3;
    let mean = out.pixels().map(light).sum::<u64>() / u64::from(wide * high);
    for p in out.pixels_mut() {
        let bright = light(p);
        let scaled = bright * BRIGHTEST / mean.max(BRIGHTEST);
        let calm = scaled.min(GLARE + scaled.saturating_sub(GLARE) / 4);
        for c in &mut p.0[..3] {
            *c = (u64::from(*c) * calm / bright.max(1)) as u8;
        }
        p[3] = 255;
    }
    Some(out)
}

pub fn has_clouds(pictures: &Backdrops) -> bool {
    pictures.contains_key(&CLOUD)
}

/// One picture of the cloud; the purple around it and the green lines of the sheet are none.
pub fn cloud(pictures: &Backdrops, n: u32) -> Option<RgbaImage> {
    let sheet = decode(pictures.get(&CLOUD)?).ok()?;
    let (x, y) = (1 + n % 6 * 92, 1 + n / 6 * 73);
    if n >= CLOUDS || sheet.width() < x + 91 || sheet.height() < y + 72 {
        return None;
    }
    let mut out = imageops::crop_imm(&sheet, x, y, 91, 72).to_image();
    for p in out.pixels_mut() {
        if matches!(p.0, [255, 0, 255, _] | [0, 255, 0, _]) {
            p.0 = [0; 4];
        }
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_damaged_library_gives_no_pictures() {
        assert!(of(b"").is_empty());
        assert!(of(&[0xff; 4096]).is_empty());
        assert!(draw(b"GIF89a", (600., 400.)).is_none());
        let Some(home) = std::env::var_os("CIVTOT_HOME") else {
            return;
        };
        let whole = std::fs::read(std::path::Path::new(&home).join("Tiles.dll")).unwrap();
        assert_eq!(of(&whole).len(), 20);
        assert!(has_clouds(&of(&whole)));
        for n in 0..CLOUDS {
            let cloud = cloud(&of(&whole), n).unwrap();
            let there = cloud.pixels().filter(|p| p[3] != 0).count();
            assert!((100..6000).contains(&there), "{n}: {there}");
        }
        assert!(cloud(&of(&whole), CLOUDS).is_none());
        // Cut short anywhere, and with every byte of its directories spoilt in turn: an answer, never a panic.
        for end in (0..whole.len()).step_by(whole.len() / 200) {
            let _ = of(&whole[..end]);
        }
        let start = whole.windows(5).position(|w| w == b".rsrc").unwrap();
        let mut spoilt = whole.clone();
        for at in start..start + 40 {
            spoilt[at] ^= 0xff;
            let _ = of(&spoilt);
            spoilt[at] ^= 0xff;
        }
    }

    #[test]
    fn the_pictures_have_the_shape_of_their_window_and_are_dark() {
        let Some(home) = std::env::var_os("CIVTOT_HOME") else {
            return;
        };
        let whole = std::fs::read(std::path::Path::new(&home).join("Tiles.dll")).unwrap();
        for (_, gif) in of(&whole).iter().filter(|p| REPORTS.contains(p.0)) {
            let picture = draw(gif, (856., 518.)).unwrap();
            let (w, h) = picture.dimensions();
            assert!((f64::from(w) / f64::from(h) - 856. / 518.).abs() < 0.01);
            let all: u64 = picture
                .pixels()
                .map(|p| u64::from(p[0]) + u64::from(p[1]) + u64::from(p[2]))
                .sum();
            assert!(all / 3 / u64::from(w * h) <= BRIGHTEST);
        }
    }
}
