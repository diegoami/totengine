//! One visual language for every screen (UI quality U1b, #282).
//!
//! Screens reference these tokens instead of literal colors, so panels,
//! buttons, tables and modals look identical across the map, city, reports,
//! Civilopedia and setup screens on both clients. The palette keeps the
//! faithful ToT parchment-on-olive tones and consolidates the near-duplicate
//! golds and text shades that had accumulated per screen. Chrome helpers own
//! the shared frames; screens keep their layout coordinates.
//!
//! Literal colors remain allowed only for **game-data** colors that are not
//! UI chrome: the civilization palette, terrain/rail/road accents and the
//! unit health-bar backing.
use super::{Draw, Part};

pub use super::schemes::*;

// Type ladder (#283): every text size is one of these five steps. Body copy
// is 16 at the 1024x768 logical stage; each step is a clear visual change,
// not a one-point nudge.
/// Screen titles (title bar, city name) and primary buttons.
pub const TYPE_DISPLAY: u32 = 24;
/// Dialog titles and section headings.
pub const TYPE_TITLE: u32 = 20;
/// Body text, buttons and list rows.
pub const TYPE_BODY: u32 = 16;
/// Secondary lines, table cells, hints and the status bar.
pub const TYPE_SMALL: u32 = 13;
/// Fine print: credits and compact badges.
pub const TYPE_FINE: u32 = 11;

/// Label size for a non-primary button `w` wide: body text when the label
/// fits, the small step when it would clip (report tabs, table headers).
/// Width is estimated from the bundled sans face (measured at about 0.54 em
/// per character for mixed-case labels with bracketed key hints).
pub fn button_label_size(label: &str, w: f64) -> u32 {
    let chars = label.chars().count() as f64;
    if chars * 0.54 * f64::from(TYPE_BODY) <= w - 10. {
        TYPE_BODY
    } else {
        TYPE_SMALL
    }
}

/// Widths of the letters from the space on in thousandths of the size, those of Times New Roman and Liberation Serif.
const LETTERS: [u16; 95] = [
    250, 333, 408, 500, 500, 833, 778, 180, 333, 333, 500, 564, 250, 333, 250, 278, 500, 500, 500,
    500, 500, 500, 500, 500, 500, 500, 278, 278, 564, 564, 564, 444, 921, 722, 667, 667, 722, 611,
    556, 722, 722, 333, 389, 722, 611, 889, 722, 722, 556, 722, 667, 556, 611, 722, 722, 944, 722,
    722, 611, 333, 278, 333, 469, 500, 333, 444, 500, 444, 500, 444, 333, 500, 500, 278, 278, 500,
    278, 778, 500, 500, 500, 500, 333, 389, 278, 500, 500, 722, 500, 500, 444, 480, 200, 480, 541,
];

/// How much wider than [`letters_width`] a line can come out in another face: DejaVu Serif, drawn as small as `face_scale`
/// has it, was measured at 1.04 to 1.11.
pub const WIDEST: f64 = 1.12;

/// How wide words are in the clients' serif face. Another face is drawn at about the same width
/// (`face_scale` of the clients).
pub fn letters_width(words: &str, size: u32) -> f64 {
    let one = |c: char| {
        let known = (c as usize).checked_sub(32).and_then(|i| LETTERS.get(i));
        f64::from(known.copied().unwrap_or(600))
    };
    words.chars().map(one).sum::<f64>() * f64::from(size) / 1000.
}

/// Breaks words of several colours into lines no wider than `room`, with some left for another face.
pub fn wrap_parts(parts: &[Part], size: u32, room: f64) -> Vec<Vec<Part>> {
    let room = room / 1.06;
    let mut lines: Vec<Vec<Part>> = vec![Vec::new()];
    let mut used = 0.;
    let add = |lines: &mut Vec<Vec<Part>>, piece: &str, part: &Part| {
        let Some(line) = lines.last_mut() else { return };
        match line.last_mut() {
            Some(last) if (&last.color, last.bold) == (&part.color, part.bold) => {
                last.text.push_str(piece);
            }
            _ => line.push(Part {
                text: piece.into(),
                ..part.clone()
            }),
        }
    };
    // A word may be of several parts ("Rome's"), so what may not be broken is gathered first.
    let mut word: Vec<(&str, &Part)> = Vec::new();
    let pieces = (parts.iter()).flat_map(|p| p.text.split_inclusive(' ').map(move |t| (t, p)));
    let mut pieces = pieces.peekable();
    while let Some((piece, part)) = pieces.next() {
        word.push((piece, part));
        if !piece.ends_with(' ') && pieces.peek().is_some() {
            continue;
        }
        let whole: f64 = word.iter().map(|w| letters_width(w.0, size)).sum();
        let bare: f64 = word
            .iter()
            .map(|w| letters_width(w.0.trim_end(), size))
            .sum();
        if used > 0. && used + bare > room {
            lines.push(Vec::new());
            used = 0.;
        }
        used += whole;
        for (piece, part) in word.drain(..) {
            add(&mut lines, piece, part);
        }
    }
    lines
}

fn rect(x: f64, y: f64, w: f64, h: f64, color: &str) -> Draw {
    Draw::Rect {
        x,
        y,
        w,
        h,
        color: color.into(),
    }
}

/// A colour as its red, green and blue.
pub fn rgb(color: &str) -> [u8; 3] {
    let at = |i: usize| u8::from_str_radix(color.get(i..i + 2).unwrap_or("0"), 16).unwrap_or(0);
    [at(1), at(3), at(5)]
}

/// A panel's ground: the stone of this name, or the scheme's colour for it.
pub fn stone((x, y, w, h): (f64, f64, f64, f64), name: &str) -> Draw {
    if now().stone {
        let sprite = name.into();
        return Draw::Tile { x, y, w, h, sprite };
    }
    let color = match name {
        "band" => raised(),
        "chrome" => quiet_key(),
        _ => plate(),
    };
    rect(x, y, w, h, color)
}

/// A large ground that is flat in every scheme but the one with stone everywhere.
pub fn ground(draws: &mut Vec<Draw>, place: (f64, f64, f64, f64), color: &str) {
    draws.push(rect(place.0, place.1, place.2, place.3, color));
    if now().all_stone {
        draws.push(stone(place, "panel-mid"));
    }
}

/// A line around a place, light above and dark below.
pub fn frame_line(draws: &mut Vec<Draw>, (x, y, w, h): (f64, f64, f64, f64)) {
    draws.push(rect(x, y, w, 1., band_edge()));
    draws.push(rect(x, y, 1., h, band_edge()));
    draws.push(rect(x, y + h - 1., w, 1., gold_dim()));
    draws.push(rect(x + w - 1., y, 1., h, gold_dim()));
}

/// A raised (`band` texture) or sunken (`panel-mid` texture) stone frame,
/// shared by the top band, the city panels and the dialogs (#439).
pub fn panel_frame(draws: &mut Vec<Draw>, x: f64, y: f64, w: f64, h: f64, raised: bool) {
    draws.push(rect(x, y, w, h, rim()));
    let place = (x + 2., y + 2., w - 4., h - 4.);
    draws.push(stone(place, if raised { "band" } else { "panel-mid" }));
    let light = if raised { band_light() } else { band_edge() };
    draws.push(rect(x + 2., y + 2., w - 4., 1., light));
    draws.push(rect(x + 2., y + 2., 1., h - 4., light));
    draws.push(rect(x + 2., y + h - 3., w - 4., 1., shadow()));
    draws.push(rect(x + w - 3., y + 2., 1., h - 4., shadow()));
}

/// The shared modal frame (#282, #439): with a game loaded, the original's
/// raised stone panel; otherwise the flat panel fill of the setup screen.
/// Screens pass their own geometry and draw titles and content on top.
pub fn modal(draws: &mut Vec<Draw>, x: f64, y: f64, w: f64, h: f64, stone: bool) {
    if stone {
        panel_frame(draws, x, y, w, h, true);
    } else {
        draws.push(rect(x, y, w, h, gold()));
        ground(draws, (x + 2., y + 2., w - 4., h - 4.), panel());
    }
}

/// The original's city population figure: 10,000 times the sum 1..size (size 1
/// is 10,000, 2 is 30,000, 3 is 60,000), not a linear per-citizen count. Native
/// evidence: `0x42fb9b` and `0x42fd7d`, executed for every size 0..127
/// (`docs/evidence/population-text.json`). The original shows 10,000 at size 0;
/// no live city has that size.
pub fn city_population(size: u16) -> u64 {
    let n = u64::from(size);
    n.saturating_mul(n + 1) / 2 * 10_000
}

/// A focused button gets a gold hairline so keyboard focus is always visible
/// alongside the fill change (#282); unfocused buttons keep the flat fill.
pub fn button(draws: &mut Vec<Draw>, x: f64, y: f64, w: f64, h: f64, fill: &str, focused: bool) {
    if focused {
        draws.push(rect(x, y, w, h, gold()));
        draws.push(rect(x + 1., y + 1., w - 2., h - 2., fill));
    } else {
        draws.push(rect(x, y, w, h, fill));
    }
}
