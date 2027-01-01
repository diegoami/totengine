//! Native SDL presentation: direct calls to the shared controller; no HTTP.
use super::battles::{Play, Press, LINGER};
use super::hand::{release, Drag, Grip, Release, WHEEL_PAN};
use super::{map_drag_press, stage_width, Client, Draw, Input, HEIGHT, WIDTH};
use sdl2::{
    event::{Event, WindowEvent},
    keyboard::{Keycode, Mod},
    pixels::{Color, PixelFormatEnum},
    rect::{FRect, Rect},
    render::BlendMode,
};
use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, Instant};

/// Input may continue within the received dialog/city, but must never follow a
/// queued navigation/close/load into a different city or a new map actor.
struct InputBatch {
    revision: u64,
    modal: u64,
    in_modal: bool,
    in_gallery: bool,
    in_a_plan: bool,
    city: Option<engine::human::Entity>,
}
impl InputBatch {
    fn new(client: &Client) -> Self {
        Self {
            revision: client.revision,
            modal: client.modal_id,
            in_modal: client.modal.is_some(),
            in_gallery: client.in_gallery(),
            in_a_plan: client.plan_open(),
            city: client
                .city
                .filter(|_| client.city_open && client.modal.is_none()),
        }
    }

    fn submit(
        &self,
        client: &mut Client,
        id: u64,
        mut revision: u64,
        input: Input,
    ) -> Result<(), String> {
        let same_dialog = self.in_modal && client.modal.is_some() && client.modal_id == self.modal;
        let same_city = self.city.is_some()
            && client.city_open
            && client.city == self.city
            && client.modal.is_none()
            && client.modal_id == self.modal;
        let valid_double = matches!(&input, Input::DoubleClick{x,y,first_click} if client.can_open_double_click(*first_click,*x,*y));
        // The rest of a double or triple click on a city that the first of them has opened: no click in its window.
        let rest_of_it = client.city_open && matches!(&input, Input::DoubleClick { .. });
        if revision != client.revision && !valid_double && !rest_of_it {
            // A later event is still newer intent when its gameplay revision
            // is stale. Cancel only the gesture; never rebase its map action.
            client.pending_city_click = None;
        }
        if valid_double
            || matches!(&input, Input::Focus { .. })
            || matches!(&input, Input::Key { key } if key == "Tab" || key == "ShiftTab")
            || (same_dialog && matches!(&input, Input::Key { .. } | Input::Edit { .. }))
            || (same_city && matches!(&input, Input::Key { .. }))
            // Letters typed quickly all belong to the search.
            || (self.in_gallery && client.in_gallery() && matches!(&input, Input::Key { .. }))
            || (client.plan_typing() && matches!(&input, Input::Key { .. }))
            || (self.in_a_plan && client.plan_open() && matches!(&input, Input::Wheel { .. }))
            // Wheel notches only scroll lists in the same dialog or city
            // window; several in one batch must all apply (#284).
            || ((same_dialog || same_city) && matches!(&input, Input::Wheel { .. }))
        {
            revision = client.revision;
        }
        client.input(revision, id, input)
    }
}
fn pointer_input(client: &Client, x: i32, y: i32, clicks: u8) -> Input {
    if clicks > 1 {
        if let Some(g) = client.pending_city_click {
            return Input::DoubleClick {
                x: f64::from(x),
                y: f64::from(y),
                first_click: g.first,
            };
        }
    }
    Input::Click {
        x: f64::from(x),
        y: f64::from(y),
    }
}
/// SDL reports wheel-away-from-the-user as positive y; the client scrolls
/// down (later rows) on a positive delta. "Flipped" is natural scrolling.
fn wheel_input(pointer: (i32, i32), y: i32, direction: sdl2::mouse::MouseWheelDirection) -> Input {
    let y = if direction == sdl2::mouse::MouseWheelDirection::Flipped {
        -y
    } else {
        y
    };
    Input::Wheel {
        x: f64::from(pointer.0),
        y: f64::from(pointer.1),
        delta: -y.signum(),
    }
}
/// What the wheel does over the map: `(zoom steps, the map moved by)`; nothing where it belongs to a list or lies beside.
/// `turned`: right and away from the player, with the parts of a notch that a touchpad gives. With Alt a wheel moves the map
/// up and down, with Shift to the side.
fn wheel_on_map(
    client: &Client,
    pointer: (i32, i32),
    turned: (f32, f32),
    shift: bool,
    alt: bool,
) -> Option<(f64, (f64, f64))> {
    let hand = client.hand()?;
    let grip = hand.at(f64::from(pointer.0), f64::from(pointer.1));
    if !hand.wheel || !matches!(grip, Some(Grip::Map | Grip::Unit)) {
        return None;
    }
    let (x, y) = (f64::from(turned.0), f64::from(turned.1));
    if alt {
        return Some((0., (0., y * WHEEL_PAN)));
    }
    if !shift && x.abs() <= y.abs() {
        return Some((y, (0., 0.)));
    }
    // A wheel has one way to turn, and with Shift it goes across, as everywhere.
    let (x, y) = if shift && x == 0. { (-y, 0.) } else { (x, y) };
    Some((0., (-x * WHEEL_PAN, y * WHEEL_PAN)))
}
/// How wide [`letters`] draws a text, in its pixels.
fn letters_wide(font: &fontdue::Font, text: &str, cut: f32) -> f32 {
    let advance = |c| font.metrics(c, cut).advance_width;
    text.chars().map(advance).sum()
}
fn color(s: &str) -> Color {
    let digits = s.trim_start_matches('#');
    let n = u32::from_str_radix(digits, 16).unwrap_or(0);
    // Eight digits end in how much covers what is below, as in the browser.
    let (n, cover) = if digits.len() == 8 {
        (n >> 8, n as u8)
    } else {
        (n, 255)
    };
    Color::RGBA((n >> 16) as u8, (n >> 8) as u8, n as u8, cover)
}
fn key(k: Keycode, shift: bool, ctrl: bool) -> Option<String> {
    if ctrl {
        if shift {
            return None;
        }
        return match k {
            Keycode::S => Some("Ctrl+s".into()),
            Keycode::L => Some("Ctrl+l".into()),
            Keycode::N => Some("Ctrl+n".into()),
            Keycode::Z => Some("Ctrl+z".into()),
            Keycode::X => Some("Ctrl+x".into()),
            Keycode::G => Some("Ctrl+g".into()),
            Keycode::R => Some("Ctrl+r".into()),
            Keycode::O => Some("Ctrl+o".into()),
            _ => None,
        };
    }
    // Without an open field there is no text input (it is switched off), so these go by the key: `?` stands over the slash
    // of English keyboards and over the `ß` of German ones.
    if k == Keycode::Question || shift && (k == Keycode::Slash || k.into_i32() == 0xDF) {
        return Some("?".into());
    }
    if shift {
        match k {
            Keycode::Z => return Some("Shift+z".into()),
            Keycode::X => return Some("Shift+x".into()),
            Keycode::T => return Some("Shift+t".into()),
            Keycode::C => return Some("Shift+c".into()),
            Keycode::R => return Some("Shift+r".into()),
            Keycode::D => return Some("Shift+d".into()),
            Keycode::P => return Some("Shift+p".into()),
            Keycode::S => return Some("Shift+s".into()),
            Keycode::M => return Some("Shift+m".into()),
            _ => (),
        }
    }
    let name = match k {
        Keycode::Return => "Enter",
        Keycode::Escape => "Escape",
        Keycode::F1 => "F1",
        Keycode::F2 => "F2",
        Keycode::F3 => "F3",
        Keycode::F4 => "F4",
        Keycode::F5 => "F5",
        Keycode::F6 => "F6",
        Keycode::F7 => "F7",
        Keycode::F8 => "F8",
        Keycode::F9 => "F9",
        Keycode::F10 => "F10",
        Keycode::F11 => "F11",
        Keycode::Tab => {
            if shift {
                "ShiftTab"
            } else {
                "Tab"
            }
        }
        Keycode::Backspace => "Backspace",
        Keycode::Home => "Home",
        Keycode::End => "End",
        Keycode::PageDown => "PageDown",
        Keycode::PageUp => "PageUp",
        Keycode::Left => "ArrowLeft",
        Keycode::Right => "ArrowRight",
        Keycode::Up => "ArrowUp",
        Keycode::Down => "ArrowDown",
        Keycode::Space => " ",
        Keycode::Plus | Keycode::Equals => "+",
        Keycode::Minus => "-",
        Keycode::Period => ".",
        Keycode::A => "a",
        Keycode::B => "b",
        Keycode::V => "v",
        Keycode::Z => "z",
        Keycode::X => "x",
        Keycode::F => "f",
        Keycode::R => "r",
        Keycode::C => "c",
        Keycode::O => "o",
        Keycode::M => "m",
        Keycode::N => "n",
        Keycode::E => "e",
        Keycode::W => "w",
        Keycode::S => "s",
        Keycode::L => "l",
        Keycode::H => "h",
        Keycode::K => "k",
        Keycode::G => "g",
        Keycode::I => "i",
        Keycode::P => "p",
        Keycode::T => "t",
        Keycode::Num1 => "Digit1",
        Keycode::Kp1 => "1",
        Keycode::Num2 => "Digit2",
        Keycode::Kp2 => "2",
        Keycode::Num3 => "Digit3",
        Keycode::Kp3 => "3",
        Keycode::Num4 => "Digit4",
        Keycode::Kp4 => "4",
        Keycode::Num6 => "Digit6",
        Keycode::Kp6 => "6",
        Keycode::Num7 => "Digit7",
        Keycode::Kp7 => "7",
        Keycode::Num8 => "Digit8",
        Keycode::Kp8 => "8",
        Keycode::Num9 => "Digit9",
        Keycode::Num0 => "Digit0",
        Keycode::Num5 => "Digit5",
        Keycode::Kp0 => "0",
        Keycode::Kp5 => "5",
        Keycode::KpMinus => "-",
        Keycode::KpPlus => "+",
        Keycode::Delete => "Delete",
        Keycode::F12 => "F12",
        Keycode::D => "d",
        Keycode::J => "j",
        Keycode::Q => "q",
        Keycode::U => "u",
        Keycode::Y => "y",
        Keycode::Kp9 => "9",
        _ => return None,
    };
    if shift && name.len() == 1 && name.as_bytes()[0].is_ascii_alphabetic() {
        // A scenario's scripts may listen to it.
        return Some(format!("Shift+{name}"));
    }
    Some(name.into())
}
fn font_path() -> PathBuf {
    if let Some(p) = std::env::var_os("TOTENGINE_FONT") {
        return p.into();
    }
    #[cfg(windows)]
    {
        let fonts =
            PathBuf::from(std::env::var_os("WINDIR").unwrap_or_else(|| "C:/Windows".into()))
                .join("Fonts");
        // The original draws a serif face (decision 0009); Times New Roman
        // ships with Windows. Fall back to the sans face only if it is absent.
        let serif = fonts.join("times.ttf");
        if serif.exists() {
            return serif;
        }
        fonts.join("arial.ttf")
    }
    #[cfg(not(windows))]
    {
        // The original's serif is Times New Roman (decision 0009). Prefer the
        // metric-compatible Liberation Serif, then DejaVu Serif, then the sans
        // face if neither is installed.
        for serif in [
            "/usr/share/fonts/truetype/liberation/LiberationSerif-Regular.ttf",
            "/usr/share/fonts/truetype/dejavu/DejaVuSerif.ttf",
        ] {
            let path = PathBuf::from(serif);
            if path.exists() {
                return path;
            }
        }
        PathBuf::from("/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf")
    }
}
/// How much smaller a face is drawn so that words keep to the places laid out for them. The layout counts on a letter of
/// about half its size in width, as in Times New Roman and Liberation Serif; DejaVu Serif is a quarter wider, and looks
/// as large when it is drawn smaller. `play.js` does the same.
fn face_scale(font: &fontdue::Font) -> f32 {
    let words = "The West Romans take Mogontiacum from the Francs 0123456789";
    let advance = |c| font.metrics(c, 100.).advance_width / 100.;
    let letter = words.chars().map(advance).sum::<f32>() / words.chars().count() as f32;
    (0.5 / letter).clamp(0.75, 1.)
}

/// Where each letter of a line begins. The layout of the library gives every letter whole pixels, always more than it
/// needs: a small line came out a seventh too wide and ran over what stands beside it.
fn letter_places(font: &fontdue::Font, cut: f32, line: impl Iterator<Item = char>) -> Vec<usize> {
    let mut pen = 0.;
    line.map(|c| {
        let m = font.metrics(c, cut);
        let at = (pen + m.xmin as f32).round().max(0.) as usize;
        pen += m.advance_width;
        at
    })
    .collect()
}

/// How far below its place the picture of a line begins, less than nothing for above it. The places are those of the
/// browser, where the letters hang from the top of their square ("top"); the library begins with the face's whole height
/// and a gap above. The middle of a smaller face stays where it is.
fn line_top(font: &fontdue::Font, size: f32, face: f32) -> f64 {
    let cut = size * face;
    let base = |m: fontdue::LineMetrics| cut * m.ascent / (m.ascent - m.descent);
    let base = font.horizontal_line_metrics(cut).map_or(cut * 0.8, base);
    f64::from((size - cut) / 2. + base - drawn_base(font, cut))
}

/// Where the letters stand in the picture that `ink` makes of a line.
fn drawn_base(font: &fontdue::Font, cut: f32) -> f32 {
    let mut glyphs = fontdue::layout::Layout::new(fontdue::layout::CoordinateSystem::PositiveYDown);
    glyphs.append(&[font], &fontdue::layout::TextStyle::new("H", cut, 0));
    let lines = glyphs.lines();
    lines
        .and_then(|l| l.first().map(|l| l.baseline_y))
        .unwrap_or(cut)
}

type LettersKey = (String, u32, String);

/// A line of letters: its width and height, and how much of each pixel is covered.
fn ink(font: &fontdue::Font, text: &str, cut: f32) -> (usize, usize, Vec<u8>) {
    let layout = fontdue::layout::TextStyle::new(text, cut, 0);
    let mut glyphs = fontdue::layout::Layout::new(fontdue::layout::CoordinateSystem::PositiveYDown);
    glyphs.reset(&fontdue::layout::LayoutSettings::default());
    glyphs.append(&[font], &layout);
    let places = letter_places(font, cut, glyphs.glyphs().iter().map(|g| g.parent));
    let ends = places.iter().zip(glyphs.glyphs());
    let w = ends.map(|(x, g)| x + g.width).max().unwrap_or(1).max(1);
    let h = glyphs.height().ceil().max(cut) as usize;
    let mut ink = vec![0u8; w * h];
    for (x, g) in places.iter().zip(glyphs.glyphs()) {
        let (m, bitmap) = font.rasterize_config(g.key);
        for (n, &cover) in bitmap.iter().enumerate() {
            let (px, py) = (x + n % m.width, g.y as usize + n / m.width);
            if px < w && py < h {
                // Letters reach under one another, and the empty edge of one leaves its neighbour as it is.
                let at = &mut ink[py * w + px];
                *at = cover.max(*at);
            }
        }
    }
    (w, h, ink)
}

/// Makes the picture of a text, if there is none yet. `scale`: device pixels to one of the size.
fn letters<'t>(
    cache: &mut BTreeMap<LettersKey, sdl2::render::Texture<'t>>,
    tc: &'t sdl2::render::TextureCreator<sdl2::video::WindowContext>,
    font: &fontdue::Font,
    scale: f32,
    key: &LettersKey,
) -> Result<(), String> {
    if cache.contains_key(key) {
        return Ok(());
    }
    let (text, size, s) = key;
    let cut = *size as f32 * scale;
    let (w, h, ink) = ink(font, text, cut);
    let c = color(s);
    let rgba: Vec<u8> = ink.iter().flat_map(|&a| [c.r, c.g, c.b, a]).collect();
    let mut t = tc
        .create_texture_static(PixelFormatEnum::RGBA32, w as u32, h as u32)
        .map_err(|e| e.to_string())?;
    t.set_blend_mode(BlendMode::Blend);
    t.update(None, &rgba, w * 4).map_err(|e| e.to_string())?;
    if cache.len() > 512 {
        cache.clear();
    }
    cache.insert(key.clone(), t);
    Ok(())
}

/// The place on whole device pixels; a little over, or a rounding error makes it one smaller.
fn to_device((x, y, w, h): (f64, f64, f64, f64), sharp: f32) -> FRect {
    let near = |v: f64| (v as f32 * sharp).round();
    let (left, top) = (near(x), near(y));
    let whole = |v: f32| (v + 0.01) / sharp;
    let (w, h) = (near(x + w) - left, near(y + h) - top);
    FRect::new(whole(left), whole(top), whole(w), whole(h))
}

/// A picture by its name, made once; `None` where there is none.
fn texture<'a, 't>(
    sprites: &'a mut BTreeMap<String, sdl2::render::Texture<'t>>,
    tc: &'t sdl2::render::TextureCreator<sdl2::video::WindowContext>,
    client: &Client,
    sprite: &str,
) -> Result<Option<&'a sdl2::render::Texture<'t>>, String> {
    if !sprites.contains_key(sprite) {
        if let Some(s) = client.picture(sprite) {
            let mut t = tc
                .create_texture_static(PixelFormatEnum::RGBA32, s.w, s.h)
                .map_err(|e| e.to_string())?;
            t.set_blend_mode(BlendMode::Blend);
            if sprite.starts_with(super::brief::TITLE) {
                t.set_scale_mode(sdl2::render::ScaleMode::Linear);
            }
            t.update(None, &s.rgba, s.w as usize * 4)
                .map_err(|e| e.to_string())?;
            sprites.insert(sprite.to_string(), t);
        }
    }
    Ok(sprites.get(sprite))
}

/// Half seconds since the window opened: with each the unit in hand comes or goes.
fn beat(began: Instant) -> u128 {
    began.elapsed().as_millis() / 500
}

/// What the picture on the screen shows, as far as anything but an animation can change it. Drawing takes a good part of a
/// processor, and most of the time a person only looks.
#[derive(Debug, Default)]
struct Shown {
    now: Option<(u64, u128, [bool; 2])>,
    /// Something stirred as it was drawn: how that ends is a picture too.
    stirred: bool,
}

impl Shown {
    /// Whether a new picture is due: something has stirred (an event, a hand, an animation), the game is another, a tip comes or
    /// goes, or the half second is over. What nobody has thought of is on the screen with the next of those.
    fn due(&mut self, stirs: bool, revision: u64, beat: u128, tip: [bool; 2]) -> bool {
        let now = Some((revision, beat, tip));
        let due = stirs || self.stirred || self.now != now;
        (self.now, self.stirred) = (now, stirs);
        due
    }
}

/// How often what waits for an order goes and comes.
fn blinked(began: Instant) -> bool {
    !beat(began).is_multiple_of(2)
}

/// Draws what a frame has, on the window or on a picture of the map.
struct Painter<'t> {
    tc: &'t sdl2::render::TextureCreator<sdl2::video::WindowContext>,
    font: fontdue::Font,
    face: f32,
    /// Device pixels to a pixel of the stage: letters are cut at that size, or they blur.
    sharp: f32,
    began: Instant,
    /// Nothing blinks: a picture that stays.
    still: bool,
    sprites: BTreeMap<String, sdl2::render::Texture<'t>>,
    texts: BTreeMap<LettersKey, sdl2::render::Texture<'t>>,
}

/// An area from one whole pixel of the window to another: each of its edges goes to the nearest, so that what is one wide
/// on the stage is never lost between two. A little is added against the rounding on the way.
fn on_pixels((x, y, w, h): (f64, f64, f64, f64), sharp: f64) -> (f32, f32, f32, f32) {
    let edge = |v: f64| (v.trunc() * sharp).round();
    let side = |from: f64, long: f64| {
        let (a, b) = (edge(from), edge(from.trunc() + long.trunc()));
        let long = if long >= 1. { (b - a).max(1.) } else { 0. };
        (((a + 0.01) / sharp) as f32, ((long + 0.01) / sharp) as f32)
    };
    let ((x, w), (y, h)) = (side(x, w), side(y, h));
    (x, y, w, h)
}

impl Painter<'_> {
    fn paint(
        &mut self,
        canvas: &mut sdl2::render::WindowCanvas,
        client: &Client,
        draw: Draw,
    ) -> Result<(), String> {
        let (tc, face, sharp, began, still) =
            (self.tc, self.face, self.sharp, self.began, self.still);
        let (sprites, texts, font) = (&mut self.sprites, &mut self.texts, &self.font);
        if matches!(&draw, Draw::UnitSprite { blink: true, .. }) && !still && blinked(began) {
            return Ok(());
        }
        match draw {
            Draw::Rect {
                x,
                y,
                w,
                h,
                color: s,
            } => {
                canvas.set_draw_color(color(&s));
                let (x, y, w, h) = on_pixels((x, y, w, h), f64::from(sharp));
                canvas.fill_frect(sdl2::rect::FRect::new(x, y, w, h))?;
            }
            Draw::Cursor {
                x,
                y,
                w,
                h,
                color: s,
                blink,
            } => {
                if !blink || beat(began).is_multiple_of(2) {
                    canvas.set_draw_color(color(&s));
                    let points = [
                        (x - w / 2., y),
                        (x, y - h / 2.),
                        (x + w / 2., y),
                        (x, y + h / 2.),
                        (x - w / 2., y),
                    ];
                    for pair in points.windows(2) {
                        canvas.draw_line(
                            (pair[0].0 as i32, pair[0].1 as i32),
                            (pair[1].0 as i32, pair[1].1 as i32),
                        )?;
                    }
                }
            }
            Draw::Dot {
                x,
                y,
                w,
                h,
                color: s,
                blink,
            } => {
                if !blink || still || !blinked(began) {
                    canvas.set_draw_color(color(&s));
                    canvas.fill_frect(to_device((x, y, w, h), sharp))?;
                }
            }
            Draw::Piece {
                x,
                y,
                w,
                h,
                sprite,
                from: [left, top, wide, high],
            } => {
                if let Some(t) = texture(sprites, tc, client, &sprite)? {
                    let from = Rect::new(left as i32, top as i32, wide, high);
                    canvas.copy_f(t, from, to_device((x, y, w, h), sharp))?;
                }
            }
            Draw::Map { x, y, w, h } => {
                canvas.set_clip_rect(Rect::new(x as i32, y as i32, w as u32, h as u32));
            }
            Draw::MapEnd => canvas.set_clip_rect(None),
            Draw::Line {
                x,
                y,
                x2,
                y2,
                color: s,
                width,
            } => {
                canvas.set_draw_color(color(&s));
                for n in 0..(width.ceil() as i32).max(1) {
                    canvas.draw_line((x as i32, y as i32 + n), (x2 as i32, y2 as i32 + n))?;
                }
            }
            Draw::Tile { x, y, w, h, sprite } => {
                if !sprites.contains_key(&sprite) {
                    if let Some(s) = client.picture(&sprite) {
                        let mut t = tc
                            .create_texture_static(PixelFormatEnum::RGBA32, s.w, s.h)
                            .map_err(|e| e.to_string())?;
                        t.set_blend_mode(BlendMode::Blend);
                        t.update(None, &s.rgba, s.w as usize * 4)
                            .map_err(|e| e.to_string())?;
                        sprites.insert(sprite.clone(), t);
                    }
                }
                if let Some(t) = sprites.get(&sprite) {
                    let q = t.query();
                    let clip = canvas.clip_rect();
                    canvas.set_clip_rect(Rect::new(x as i32, y as i32, w as u32, h as u32));
                    let mut yy = 0;
                    while yy < h as u32 {
                        let mut xx = 0;
                        while xx < w as u32 {
                            // A little over, or a seam shows where the stage is enlarged.
                            canvas.copy_f(
                                t,
                                None,
                                FRect::new(
                                    x as f32 + xx as f32,
                                    y as f32 + yy as f32,
                                    q.width as f32 + 0.75,
                                    q.height as f32 + 0.75,
                                ),
                            )?;
                            xx += q.width;
                        }
                        yy += q.height;
                    }
                    canvas.set_clip_rect(clip);
                }
            }
            Draw::Sprite { x, y, w, h, sprite }
            | Draw::UnitSprite {
                x, y, w, h, sprite, ..
            } => {
                if let Some(t) = texture(sprites, tc, client, &sprite)? {
                    // What is meant for a whole device pixel must not fall short of it by a
                    // rounding error, or a seam shows between two tiles.
                    let near = |v: f64| {
                        let device = v as f32 * sharp;
                        let whole = device.round();
                        if (device - whole).abs() < 0.05 {
                            (whole + 0.01) / sharp
                        } else {
                            v as f32
                        }
                    };
                    canvas.copy_f(t, None, FRect::new(near(x), near(y), near(w), near(h)))?;
                }
            }
            Draw::Words {
                x,
                y,
                w,
                size,
                edge,
                parts,
            } => {
                let wide = |t: &str| letters_wide(font, t, size as f32 * face * sharp) / sharp;
                let all: f32 = parts.iter().map(|p| wide(&p.text)).sum();
                // Narrower where the face is wider than its room.
                let narrow = (w as f32 / all.max(1.)).min(1.);
                let y = y + line_top(font, size as f32, face);
                let whole = |v: f32| (v * sharp).round() / sharp;
                // The edges first: none may lie on its neighbour's letters.
                for dark in [true, false] {
                    if dark && !edge {
                        continue;
                    }
                    let mut at = x as f32;
                    for p in &parts {
                        let color = if dark {
                            super::style::fixed::LETTER_EDGE
                        } else {
                            p.color.as_str()
                        };
                        let key = (p.text.clone(), size, color.to_string());
                        letters(texts, tc, font, face * sharp, &key)?;
                        let next = at + wide(&p.text) * narrow;
                        if let Some(t) = texts.get(&key) {
                            let q = t.query();
                            let (tw, th) =
                                (q.width as f32 / sharp * narrow, q.height as f32 / sharp);
                            let places: &[(f32, f32)] = match (dark, p.bold) {
                                (true, _) => &[(-1., 0.), (1., 0.), (0., -1.), (0., 1.)],
                                (false, true) => &[(0., 0.), (0.6, 0.)],
                                (false, false) => &[(0., 0.)],
                            };
                            for (dx, dy) in places {
                                let (tx, ty) = (whole(at) + dx, whole(y as f32) + dy);
                                canvas.copy_f(t, None, FRect::new(tx, ty, tw, th))?;
                            }
                        }
                        at = next;
                    }
                }
            }
            Draw::Text {
                x,
                y,
                text,
                color: s,
                size,
            } => {
                let cache_key = (text, size, s);
                letters(texts, tc, font, face * sharp, &cache_key)?;
                if let Some(t) = texts.get(&cache_key) {
                    let q = t.query();
                    // On whole device pixels.
                    let whole = |v: f64| ((v as f32 * sharp).round() + 0.01) / sharp;
                    // A hair too small, and a column goes missing: the upright of a plus, which is then a minus.
                    let stage = f64::from(sharp);
                    let (w, h) = (stage_of(q.width, stage), stage_of(q.height, stage));
                    // The middle of the line stays where it is.
                    let y = y + line_top(font, size as f32, face);
                    canvas.copy_f(t, None, FRect::new(whole(x), whole(y), w, h))?;
                }
            }
        }
        Ok(())
    }
}

/// The map as it was drawn once, for as long as it is only dragged: to move one picture is much cheaper than to draw its
/// thousands anew. `play.js` does the same.
struct Layer<'t> {
    picture: sdl2::render::Texture<'t>,
    /// All that lies around the map, where nothing lies over it: then only the overview and the scroll bars change.
    around: Option<sdl2::render::Texture<'t>>,
    /// What it shows: another scene, size or place of the map's window makes it useless.
    of: LayerKey,
    /// Its first device pixel on the stage, and how far the hand had moved the map then.
    origin: (i32, i32),
    moved: (f64, f64),
}
type LayerKey = (u64, u64, u32, String, [i32; 4]);

/// The same draw, that much to the left and up.
fn moved(mut draw: Draw, by: (f64, f64)) -> Draw {
    match &mut draw {
        Draw::Tile { x, y, .. }
        | Draw::Rect { x, y, .. }
        | Draw::Text { x, y, .. }
        | Draw::Words { x, y, .. }
        | Draw::Sprite { x, y, .. }
        | Draw::UnitSprite { x, y, .. }
        | Draw::Piece { x, y, .. }
        | Draw::Dot { x, y, .. }
        | Draw::Cursor { x, y, .. }
        | Draw::Map { x, y, .. } => (*x, *y) = (*x - by.0, *y - by.1),
        Draw::Line { x, y, x2, y2, .. } => {
            (*x, *y) = (*x - by.0, *y - by.1);
            (*x2, *y2) = (*x2 - by.0, *y2 - by.1);
        }
        Draw::MapEnd => {}
    }
    draw
}

/// Where in a layer the map's window begins, in device pixels, when the hand has moved the map on by so much; nothing
/// where the layer ends before the window does.
fn layer_window(
    origin: (i32, i32),
    size: (u32, u32),
    window: (i32, i32, u32, u32),
    by: (f64, f64),
) -> Option<(i32, i32)> {
    let x = window.0 - origin.0 - by.0.round() as i32;
    let y = window.1 - origin.1 - by.1.round() as i32;
    let inside = |at: i32, long: u32, all: u32| at >= 0 && at as u32 + long <= all;
    (inside(x, window.2, size.0) && inside(y, window.3, size.1)).then_some((x, y))
}

fn stage_of(device: u32, sharp: f64) -> f32 {
    ((f64::from(device) + 0.01) / sharp) as f32
}

/// Draws onto a picture as on the stage, without what blinks.
fn onto<'t>(
    canvas: &mut sdl2::render::WindowCanvas,
    picture: &mut sdl2::render::Texture<'t>,
    painter: &mut Painter<'t>,
    client: &Client,
    draws: Vec<Draw>,
) -> Result<(), String> {
    let mut done = Ok(());
    painter.still = true;
    let there = canvas.with_texture_canvas(picture, |canvas| {
        canvas.set_draw_color(color(super::style::inset()));
        canvas.clear();
        done = canvas.set_scale(painter.sharp, painter.sharp);
        for draw in draws {
            if done.is_ok() && !matches!(draw, Draw::Map { .. } | Draw::MapEnd) {
                done = painter.paint(canvas, client, draw);
            }
        }
    });
    painter.still = false;
    there.map_err(|e| e.to_string())?;
    done
}

/// The dragged map: its picture where the hand has it now, made anew only when it shows something else or ends too soon.
fn drag_map<'t>(
    canvas: &mut sdl2::render::WindowCanvas,
    painter: &mut Painter<'t>,
    layer: &mut Option<Layer<'t>>,
    client: &Client,
    (assets, hand): (&str, &super::hand::Hand),
    (before, inside, after): (Vec<Draw>, Vec<Draw>, Vec<Draw>),
) -> Result<(), String> {
    let sharp = f64::from(painter.sharp);
    let device = |v: f64| (v * sharp).round() as i32;
    let (x, y, w, h) = match hand.map {
        // A film's map has no frame around it.
        (x, y, w, h) if x > 0. => (x + 1., y + 2., w - 2., h - 3.),
        whole => whole,
    };
    let window = (
        device(x),
        device(y),
        (device(x + w) - device(x)) as u32,
        (device(y + h) - device(y)) as u32,
    );
    let place = [window.0, window.1, window.2 as i32, window.3 as i32];
    let of = (
        hand.scene,
        client.zoom.to_bits(),
        painter.sharp.to_bits(),
        assets.to_string(),
        place,
    );
    let reach = (super::hand::REACH * sharp).round() as i32;
    let by = |l: &Layer| {
        let (dx, dy) = (hand.moved.0 - l.moved.0, hand.moved.1 - l.moved.1);
        (dx * sharp, dy * sharp)
    };
    // A round world that fits whole goes round in its place.
    let whole = hand.whole.map(|(left, wide)| (left, wide * sharp));
    let at = |l: &Layer| {
        let size = l.picture.query();
        let mut by = by(l);
        if let Some((_, wide)) = whole {
            by.0 = 0.;
            debug_assert!(wide > 0.);
        }
        layer_window(l.origin, (size.width, size.height), window, by)
    };
    let calm = !client.watching()
        && hand.over.is_empty()
        && client
            .view()
            .is_some_and(|v| v.phase == engine::human::Phase::Human);
    let usable = layer.as_ref().filter(|l| l.of == of && at(l).is_some());
    if usable.is_none() {
        let size = (window.2 + 2 * reach as u32, window.3 + 2 * reach as u32);
        // What lies around the map stays as long as nothing but its place changes.
        let old = layer.take();
        let kept = old.as_ref().is_some_and(|l| l.of == of);
        let (old, kept) = old.map_or((None, None), |l| {
            (Some(l.picture), l.around.filter(|_| kept))
        });
        let same = |p: &sdl2::render::Texture| {
            let q = p.query();
            (q.width, q.height) == size
        };
        let mut picture = match old.filter(same) {
            Some(picture) => picture,
            None => (painter.tc)
                .create_texture_target(PixelFormatEnum::ARGB8888, size.0, size.1)
                .map_err(|e| e.to_string())?,
        };
        picture.set_blend_mode(BlendMode::None);
        let whole_stage = (device(client.stage_w) as u32, device(768.) as u32);
        let around = if kept.is_some() && calm {
            kept
        } else if calm {
            let (w, h) = whole_stage;
            let around = (painter.tc).create_texture_target(PixelFormatEnum::ARGB8888, w, h);
            let mut around = around.map_err(|e| e.to_string())?;
            around.set_blend_mode(BlendMode::None);
            let draws = before.iter().chain(&after).cloned().collect();
            onto(canvas, &mut around, painter, client, draws)?;
            Some(around)
        } else {
            None
        };
        let origin = (window.0 - reach, window.1 - reach);
        let shift = (f64::from(origin.0) / sharp, f64::from(origin.1) / sharp);
        let inside = inside.into_iter().map(|d| moved(d, shift));
        onto(canvas, &mut picture, painter, client, inside.collect())?;
        let moved = hand.moved;
        *layer = Some(Layer {
            picture,
            around,
            of,
            origin,
            moved,
        });
    }
    let Some(l) = layer.as_ref() else {
        return Ok(());
    };
    let Some(at) = at(l) else { return Ok(()) };
    // What is seen beside the map: its picture, or anew.
    let mut above = Vec::new();
    match &l.around {
        Some(around) => {
            let q = around.query();
            let dst = FRect::new(0., 0., stage_of(q.width, sharp), stage_of(q.height, sharp));
            canvas.copy_f(around, None, dst)?;
            if let Some(v) = client.view() {
                client.bars_draw(&mut above, &v);
                if hand.overview.is_some() {
                    client.overview_draw(&mut above, &v);
                }
            }
        }
        None => {
            for draw in before {
                painter.paint(canvas, client, draw)?;
            }
            above = after;
        }
    }
    // A little more, or a rounding error makes the copy one pixel smaller and slow.
    let stage = |v: i32| ((f64::from(v) + 0.01) / sharp) as f32;
    let copy = |canvas: &mut sdl2::render::WindowCanvas, from: i32, to: i32, wide: u32| {
        let src = Rect::new(from, at.1, wide, window.3);
        let dst = FRect::new(
            stage(to),
            stage(window.1),
            stage(wide as i32),
            stage(window.3 as i32),
        );
        canvas.copy_f(&l.picture, src, dst)
    };
    let Some((left, wide)) = whole else {
        copy(canvas, at.0, window.0, window.2)?;
        return above
            .into_iter()
            .try_for_each(|d| painter.paint(canvas, client, d));
    };
    // Its two parts: what has gone out at one side stands at the other.
    let (left, wide) = (device(left), wide.round() as i32);
    let gone = (by(l).0.round() as i32).rem_euclid(wide);
    let first = left - l.origin.0;
    for (from, to, part) in [
        (first, left + gone, wide - gone),
        (first + wide - gone, left, gone),
    ] {
        if part > 0 {
            copy(canvas, from, to, part as u32)?;
        }
    }
    above
        .into_iter()
        .try_for_each(|d| painter.paint(canvas, client, d))
}

/// So long after a battle was skipped its keys are still those of a person who means the battle; `play.js` has the same.
const PLAY_GRACE: Duration = Duration::from_millis(300);

/// The battle or step that goes on by itself.
#[derive(Default)]
struct Playing {
    now: Option<(Arc<Play>, Instant)>,
    /// The number of the last one that is over.
    over: u64,
    skipped: Option<Instant>,
    /// How long the pointer has kept the words of this one.
    lent: Duration,
}
impl Playing {
    /// The words under the pointer stay: the clock stands still for the time since the last look.
    fn linger(&mut self, pointer: Option<(f64, f64)>, since: Duration) {
        let held = |(play, ms): (&Arc<Play>, u32)| pointer.is_some_and(|at| play.is_held(ms, at));
        if self.lent < Duration::from_millis(LINGER.into()) && self.gone().is_some_and(held) {
            self.lent += since;
            if let Some(n) = &mut self.now {
                n.1 += since;
            }
        }
    }
    /// Each is played once, however often its frame comes.
    fn take(&mut self, play: Option<Arc<Play>>, gone: u32) {
        let play = play.filter(|p| p.serial != self.over);
        let same = |p: &Arc<Play>| self.now.as_ref().is_some_and(|n| n.0.serial == p.serial);
        if !play.as_ref().is_some_and(same) {
            self.lent = Duration::ZERO;
        }
        self.now = play.map(|play| match &self.now {
            Some((old, begun)) if old.serial == play.serial => (play, *begun),
            _ => {
                let gone = Duration::from_millis(gone.into());
                let now = Instant::now();
                (play, now.checked_sub(gone).unwrap_or(now))
            }
        });
    }
    fn gone(&self) -> Option<(&Arc<Play>, u32)> {
        let (play, begun) = self.now.as_ref()?;
        let gone = u32::try_from(begun.elapsed().as_millis()).unwrap_or(u32::MAX);
        Some((play, gone))
    }
    fn in_a_scene(&self) -> bool {
        self.gone().is_some_and(|(p, ms)| ms < p.scenes_ms())
    }
    /// How far the hand has moved the map since the pictures were made.
    fn shift(&self, hand: Option<&super::hand::Hand>) -> Option<(f64, f64)> {
        let (play, hand) = (&self.now.as_ref()?.0, hand?);
        Some((hand.moved.0 - play.moved.0, hand.moved.1 - play.moved.1))
    }
    fn holds(&self) -> bool {
        self.in_a_scene() && self.now.as_ref().is_some_and(|n| n.0.holds)
    }
    fn end(&mut self) {
        if let Some((play, _)) = self.now.take() {
            self.over = play.serial;
        }
    }
    /// Whether a key, or a click (`None`), is spent on the battle.
    fn press(&mut self, key: Option<&str>) -> bool {
        let skips = key.is_none_or(|k| matches!(k, "Escape" | "Enter" | " "));
        if skips && self.skipped.is_some_and(|at| at.elapsed() < PLAY_GRACE) {
            return true;
        }
        let Some((play, ms)) = self.gone() else {
            return false;
        };
        match play.press(ms, key) {
            Press::Passes => false,
            Press::Ends => {
                self.end();
                false
            }
            Press::Skips(to) => {
                let to = Duration::from_millis(to.into());
                let now = Instant::now();
                self.skipped = Some(now);
                if let Some(n) = &mut self.now {
                    n.1 = now.checked_sub(to).unwrap_or(now);
                }
                true
            }
        }
    }
}

/// So many pictures are kept as textures; the next frame makes those it needs anew.
const PICTURES_KEPT: usize = 8192;

/// The default window size (#281): the largest of 2×, 1.5× or 1× of the
/// logical 1024×768 stage that fits about 80% of the display, or a fitted
/// fallback on screens smaller than the stage. Never below the logical size.
fn default_window_size(screen: (u32, u32)) -> (u32, u32) {
    let (w, h) = (f64::from(screen.0), f64::from(screen.1));
    for factor in [2.0, 1.5, 1.0] {
        let (sw, sh) = (f64::from(WIDTH) * factor, f64::from(HEIGHT) * factor);
        if sw <= w * 0.8 && sh <= h * 0.8 {
            return (sw as u32, sh as u32);
        }
    }
    // Screens smaller than the logical stage: fit 80% and let SDL letterbox.
    (
        ((w * 0.8) as u32).max(WIDTH),
        ((h * 0.8) as u32).max(HEIGHT),
    )
}

pub fn run(mut client: Client) -> Result<(), String> {
    let font = fontdue::Font::from_bytes(
        std::fs::read(font_path()).map_err(|e| {
            format!("System font missing: {e}. Set TOTENGINE_FONT to an owned TTF file.")
        })?,
        fontdue::FontSettings::default(),
    )
    .map_err(str::to_owned)?;
    let face = face_scale(&font);
    let animation_start = Instant::now();
    let sdl = sdl2::init()?;
    let video = sdl.video()?;
    // Comfortable default size from the primary display (#281); freely
    // resizable afterwards, with SDL logical-size mouse mapping unchanged.
    let (default_w, default_h) = video
        .display_bounds(0)
        .map(|b| (b.width(), b.height()))
        .map_or((WIDTH, HEIGHT), default_window_size);
    let window = video
        .window("ToT Engine", default_w, default_h)
        .resizable()
        .allow_highdpi()
        .position_centered()
        .build()
        .map_err(|e| e.to_string())?;
    let mut canvas = window
        .into_canvas()
        .software()
        .build()
        .map_err(|e| e.to_string())?;
    canvas.set_blend_mode(BlendMode::Blend);
    canvas
        .set_logical_size(WIDTH, HEIGHT)
        .map_err(|e| e.to_string())?;
    let tc = canvas.texture_creator();
    let mut painter = Painter {
        tc: &tc,
        font,
        face,
        sharp: 1.,
        began: animation_start,
        still: false,
        sprites: BTreeMap::new(),
        texts: BTreeMap::new(),
    };
    let mut layer: Option<Layer> = None;
    client.draw_beyond();
    let mut assets = String::new();
    let mut pump = sdl.event_pump()?;
    let mut speaker = super::speaker::Speaker::new(&sdl);
    let mut id = 0u64;
    let mut painted_revision = None;
    let mut editor = super::editor::Editor::default();
    // SDL2 0.38 wheel events carry no position; the last motion event's
    // position is already on the logical stage (#292), so remember it.
    let mut pointer = (0i32, 0i32);
    // A left press acts on its release, as the original's click handler
    // `0x40e3b6` does; Shift down at the press or a 400 ms hold makes it the
    // map drag (#623, `map_drag_press`). The press: when, Shift, clicks.
    let mut shift_held = false;
    // And where, and whether on the selected unit.
    type Press = (Instant, bool, u8, (f64, f64), bool);
    let mut press: Option<Press> = None;
    // The map or the overview in the hand, and the button that holds it.
    let mut drag: Option<(Drag, sdl2::mouse::MouseButton)> = None;
    // Parts of a wheel's notch that a touchpad gives.
    let mut turned = 0f64;
    let mouse = sdl.mouse();
    // Where the system has no such pointer the usual one stays.
    let shapes = [
        sdl2::mouse::SystemCursor::Arrow,
        sdl2::mouse::SystemCursor::Hand,
        sdl2::mouse::SystemCursor::SizeNS,
        sdl2::mouse::SystemCursor::SizeWE,
    ]
    .map(|shape| sdl2::mouse::Cursor::from_system(shape).ok());
    let (mut shown_shape, mut captured) = (0, false);
    // What the pointer was over at this place and revision.
    let (mut pointed, mut under) = (None, None);
    let mut playing = Playing::default();
    let mut last_look = Instant::now();
    // The press was one on a battle.
    let mut press_skips = false;
    // Map tooltips (#284) show once the pointer has rested this long; any
    // click or key restarts the wait, so a tip never hides what was clicked.
    let mut rested_since = Instant::now();
    let mut pointer_inside = false;
    // The stage width and full-screen state last reported to the client
    // (#321): the logical stage widens with the window, 768 high.
    let mut display = (WIDTH, false, 768.);
    let mut shown_now = Shown::default();
    'running: loop {
        let begun = Instant::now();
        let mut stirs = false;
        {
            let (w, h) = canvas.window().size();
            let fullscreen = canvas.window().fullscreen_state() != sdl2::video::FullscreenType::Off;
            let width = stage_width(w, h);
            let tall = f64::from(HEIGHT) * f64::from(w) / f64::from(width);
            let now = (width, fullscreen, tall.min(f64::from(h)));
            if now != display {
                display = now;
                stirs = true;
                canvas
                    .set_logical_size(now.0, HEIGHT)
                    .map_err(|e| e.to_string())?;
                id += 1;
                let _ = client.input(
                    client.revision,
                    id,
                    Input::Display {
                        width: now.0,
                        fullscreen: now.1,
                        tall: now.2,
                    },
                );
            }
        }
        {
            let (w, h) = canvas.output_size().map_err(|e| e.to_string())?;
            let now = (w as f32 / display.0 as f32).min(h as f32 / HEIGHT as f32);
            if now > 0. && (now - painter.sharp).abs() > 1e-4 {
                painter.sharp = now;
                painter.texts.clear();
                id += 1;
                let height = (now * HEIGHT as f32).round() as u32;
                let revision = client.revision;
                let _ = client.input(revision, id, Input::Pixels { height });
            }
        }
        // A whole picture is made once for each pass, further down: it takes longer than all else here.
        let before = client.entry_meta();
        if let Some(entry) = &before {
            editor.sync(entry);
        }
        let batch = InputBatch::new(&client);
        let batch_revision = batch.revision;
        let original_field = before.as_ref().map(|e| e.id.clone());
        if before.is_some() {
            video.text_input().start()
        } else {
            video.text_input().stop()
        }
        // What only moves the picture is sent once for all events that wait, after them: it makes no input stale then.
        let mut looks = Vec::new();
        let (mut steps, mut by) = (0f64, (0f64, 0f64));
        let alt = (sdl.keyboard().mod_state()).intersects(Mod::LALTMOD | Mod::RALTMOD);
        for event in pump.poll_iter() {
            stirs = true;
            if matches!(
                event,
                Event::KeyDown { .. } | Event::MouseButtonDown { .. } | Event::MouseWheel { .. }
            ) {
                rested_since = Instant::now();
            }
            if let Event::Window { win_event, .. } = &event {
                match win_event {
                    WindowEvent::Enter => pointer_inside = true,
                    WindowEvent::Leave => pointer_inside = false,
                    _ => (),
                }
            }
            if matches!(event, Event::KeyDown { .. }) {
                if let Some(path) = std::env::var_os("TOTENGINE_CLIENT_TRACE") {
                    use std::io::Write;
                    if let Ok(mut log) = std::fs::OpenOptions::new()
                        .append(true)
                        .create(true)
                        .open(PathBuf::from(path).with_extension("keys.log"))
                    {
                        let _ = writeln!(
                            log,
                            "{event:?}; field={original_field:?}; batch={batch_revision}"
                        );
                    }
                }
            }
            match &event {
                Event::KeyDown {
                    keycode: Some(Keycode::LShift | Keycode::RShift),
                    ..
                } => shift_held = true,
                Event::KeyUp {
                    keycode: Some(Keycode::LShift | Keycode::RShift),
                    ..
                }
                | Event::Window {
                    win_event: WindowEvent::FocusLost,
                    ..
                } => shift_held = false,
                _ => (),
            }
            let mut revision = batch_revision;
            let input = match event {
                Event::Quit { .. }
                | Event::Window {
                    win_event: WindowEvent::Close,
                    ..
                } => break 'running,
                Event::Window {
                    win_event: WindowEvent::FocusLost,
                    ..
                } => Some(Input::Focus { focused: false }),
                Event::Window {
                    win_event: WindowEvent::FocusGained,
                    ..
                } => Some(Input::Focus { focused: true }),
                Event::MouseButtonDown {
                    x, y, mouse_btn, ..
                } if drag.is_none()
                    && matches!(
                        mouse_btn,
                        sdl2::mouse::MouseButton::Right | sdl2::mouse::MouseButton::Middle
                    ) =>
                {
                    pointer = (x, y);
                    // On a battle it only skips that.
                    let spent = playing.holds() && playing.press(None);
                    let hand = client.hand().filter(|_| !spent);
                    let taken =
                        hand.and_then(|h| Drag::begin(&h, false, f64::from(x), f64::from(y)));
                    drag = taken.map(|d| (d, mouse_btn));
                    // The press of the left button, if there was one, is no click any more.
                    if drag.is_some() {
                        press = None;
                    }
                    None
                }
                Event::MouseButtonUp {
                    x, y, mouse_btn, ..
                } if drag.as_ref().is_some_and(|d| d.1 == mouse_btn)
                    && (mouse_btn != sdl2::mouse::MouseButton::Left
                        || drag
                            .as_mut()
                            .is_some_and(|d| d.0.going_to(f64::from(x), f64::from(y)))) =>
                {
                    pointer = (x, y);
                    press = None;
                    let (x, y) = (f64::from(x), f64::from(y));
                    match (drag.take(), client.hand()) {
                        (Some((d, _)), Some(hand)) if d.clone().going_to(x, y) => {
                            looks.extend(d.clone().to(&hand, x, y, false));
                            None
                        }
                        (Some(_), Some(hand)) if hand.at(x, y) == Some(Grip::Overview) => None,
                        (Some(_), Some(_)) if mouse_btn == sdl2::mouse::MouseButton::Right => {
                            Some(Input::RightClick { x, y })
                        }
                        (Some(_), Some(_)) => Some(Input::MiddleClick { x, y }),
                        _ => None,
                    }
                }
                Event::MouseButtonDown {
                    x,
                    y,
                    mouse_btn: sdl2::mouse::MouseButton::Left,
                    clicks,
                    ..
                } if drag.is_none() => {
                    // With set_logical_size, SDL's renderer event watch has
                    // already mapped these onto the logical 1024x768 stage
                    // (scale, letterbox and high-DPI). Mapping them again
                    // double-scaled every click at non-1x sizes (#292).
                    pointer = (x, y);
                    // On a battle it only skips that: no click and no drag.
                    press_skips = playing.holds();
                    let hand = client.hand();
                    let at = (f64::from(x), f64::from(y));
                    let grip = hand.as_ref().and_then(|h| h.at(at.0, at.1));
                    let unit = grip == Some(Grip::Unit);
                    press = Some((Instant::now(), shift_held, clicks, at, unit));
                    let taken =
                        hand.and_then(|h| Drag::begin(&h, true, f64::from(x), f64::from(y)));
                    drag = taken.map(|d| (d, sdl2::mouse::MouseButton::Left));
                    if press_skips {
                        drag = None;
                    }
                    // A press on a border is no click.
                    if matches!(
                        grip,
                        Some(Grip::Band | Grip::Side | Grip::List | Grip::Divide)
                    ) {
                        press = None;
                    }
                    if clicks == 2 && !press_skips && grip == Some(Grip::Divide) {
                        drag = None;
                        let (to, done) = (None, true);
                        looks.push(Input::Divide { to, done });
                    }
                    // A double click on a border gives the bar its usual size back.
                    if clicks == 2 && !press_skips && matches!(grip, Some(Grip::Band | Grip::Side))
                    {
                        drag = None;
                        looks.push(Input::Border {
                            side: grip == Some(Grip::Side),
                            to: None,
                            done: true,
                        });
                    }
                    if clicks == 2 && !press_skips && grip == Some(Grip::List) {
                        drag = None;
                        looks.push(Input::ListEdge {
                            to: None,
                            done: true,
                        });
                    }
                    None
                }
                Event::MouseButtonUp {
                    x,
                    y,
                    mouse_btn: sdl2::mouse::MouseButton::Left,
                    ..
                } => {
                    drag = None;
                    press.take().and_then(|(at, shift, clicks, from, unit)| {
                        pointer = (x, y);
                        let to = (f64::from(x), f64::from(y));
                        if press_skips {
                            return Some(Input::Click { x: to.0, y: to.1 });
                        }
                        match release(client.hand().as_ref(), unit, from, to) {
                            Release::Still => (),
                            Release::GoTo => return Some(Input::Drag { x: to.0, y: to.1 }),
                            Release::Nothing => return None,
                        }
                        let held = u64::try_from(at.elapsed().as_millis()).unwrap_or(u64::MAX);
                        Some(if map_drag_press(shift, held, clicks) {
                            Input::Drag { x: to.0, y: to.1 }
                        } else {
                            pointer_input(&client, x, y, clicks)
                        })
                    })
                }
                Event::MouseMotion { x, y, .. } => {
                    if (x, y) != pointer {
                        rested_since = Instant::now();
                    }
                    pointer = (x, y);
                    pointer_inside = true;
                    None
                }
                Event::MouseWheel {
                    direction,
                    precise_x,
                    precise_y,
                    ..
                } if wheel_on_map(&client, pointer, (precise_x, precise_y), shift_held, alt)
                    .is_some()
                    && !playing.holds() =>
                {
                    let way = if direction == sdl2::mouse::MouseWheelDirection::Flipped {
                        -1.
                    } else {
                        1.
                    };
                    let turned = (precise_x * way, precise_y * way);
                    if let Some((zoom, (dx, dy))) =
                        wheel_on_map(&client, pointer, turned, shift_held, alt)
                    {
                        steps += zoom;
                        by = (by.0 + dx, by.1 + dy);
                    }
                    None
                }
                Event::MouseWheel { y, direction, .. } if y != 0 => {
                    Some(wheel_input(pointer, y, direction))
                }
                Event::TextInput { text, .. } => {
                    let entry = client
                        .entry_meta()
                        .filter(|e| Some(&e.id) == original_field.as_ref());
                    match entry {
                        Some(mut e) => {
                            editor.insert(&text);
                            e.value = editor.value.clone();
                            revision = client.revision;
                            Some(Input::Edit {
                                field: e.id,
                                value: e.value,
                            })
                        }
                        None => None,
                    }
                }
                Event::KeyDown {
                    keycode: Some(k),
                    keymod,
                    repeat,
                    ..
                } => {
                    let entry = client
                        .entry_meta()
                        .filter(|e| Some(&e.id) == original_field.as_ref());
                    if let Some(mut entry) = entry {
                        let ctrl = keymod.intersects(
                            Mod::LCTRLMOD | Mod::RCTRLMOD | Mod::LGUIMOD | Mod::RGUIMOD,
                        );
                        let shift = keymod.intersects(Mod::LSHIFTMOD | Mod::RSHIFTMOD);
                        let changed = if ctrl && k == Keycode::A {
                            editor.key(super::editor::Key::All, false);
                            false
                        } else if ctrl && k == Keycode::V && client.focused {
                            if let Ok(text) = video.clipboard().clipboard_text() {
                                editor.insert(&text);
                                true
                            } else {
                                false
                            }
                        } else if ctrl && (k == Keycode::C || k == Keycode::X) && client.focused {
                            let _ = video.clipboard().set_clipboard_text(&editor.selected());
                            if k == Keycode::X {
                                editor.insert("");
                                true
                            } else {
                                false
                            }
                        } else {
                            let edit_key = match k {
                                Keycode::Left => Some(super::editor::Key::Left),
                                Keycode::Right => Some(super::editor::Key::Right),
                                Keycode::Home => Some(super::editor::Key::Home),
                                Keycode::End => Some(super::editor::Key::End),
                                Keycode::Backspace => Some(super::editor::Key::Backspace),
                                Keycode::Delete => Some(super::editor::Key::Delete),
                                _ => None,
                            };
                            edit_key.is_some_and(|k| editor.key(k, shift))
                        };
                        if changed {
                            entry.value = editor.value.clone();
                            revision = client.revision;
                            Some(Input::Edit {
                                field: entry.id,
                                value: entry.value,
                            })
                        } else if !repeat {
                            key(k, shift, ctrl)
                                .filter(|s| {
                                    matches!(s.as_str(), "Enter" | "Escape" | "Tab" | "ShiftTab")
                                })
                                .map(|key| Input::Key { key })
                        } else {
                            None
                        }
                    } else if !repeat
                        && k == Keycode::Return
                        && keymod.intersects(Mod::LALTMOD | Mod::RALTMOD)
                    {
                        // Full screen toggle (#321).
                        Some(Input::Key {
                            key: "Alt+Enter".into(),
                        })
                    } else if !repeat && !keymod.intersects(Mod::LALTMOD | Mod::RALTMOD) {
                        key(
                            k,
                            keymod.intersects(Mod::LSHIFTMOD | Mod::RSHIFTMOD),
                            keymod.intersects(
                                Mod::LCTRLMOD | Mod::RCTRLMOD | Mod::LGUIMOD | Mod::RGUIMOD,
                            ),
                        )
                        .map(|key| Input::Key { key })
                    } else {
                        None
                    }
                }
                _ => None,
            };
            let spent = match &input {
                Some(Input::Key { key }) => playing.press(Some(key)),
                Some(
                    Input::Click { .. }
                    | Input::DoubleClick { .. }
                    | Input::Drag { .. }
                    | Input::RightClick { .. }
                    | Input::MiddleClick { .. },
                ) => playing.press(None) || std::mem::take(&mut press_skips),
                _ => false,
            };
            if let Some(input) = input.filter(|_| !spent) {
                id += 1;
                let _ = batch.submit(&mut client, id, revision, input);
            }
        }
        if let Some((d, button)) = &mut drag {
            match client.hand() {
                // Without the focus no button is known to be held.
                Some(hand) if client.focused => {
                    let (x, y) = (f64::from(pointer.0), f64::from(pointer.1));
                    looks.extend(d.to(&hand, x, y, true));
                    // One's own unit is where it goes: its way is not waited for.
                    if d.going && playing.in_a_scene() && !playing.holds() {
                        playing.end();
                    }
                    if d.going && *button == sdl2::mouse::MouseButton::Left {
                        press = None;
                    }
                }
                _ => {
                    let (dx, dy, held) = (0., 0., false);
                    looks.extend(d.going.then_some(Input::Pan { dx, dy, held }));
                    drag = None;
                }
            }
        }
        if by != (0., 0.) {
            let held = drag.is_some();
            looks.push(Input::Pan {
                dx: by.0,
                dy: by.1,
                held,
            });
        }
        turned += steps;
        if turned.abs() >= 1. {
            looks.push(Input::Zoom {
                x: f64::from(pointer.0),
                y: f64::from(pointer.1),
                by: turned.trunc() as i32,
            });
            turned = turned.fract();
        }
        for look in looks {
            id += 1;
            let _ = client.input(client.revision, id, look);
        }
        // A bar follows the pointer as a border does; only the map lies in a hand.
        let going = drag.as_ref().filter(|d| d.0.going).map(|d| d.0.grip());
        let over = (pointer.0, pointer.1, client.revision);
        if going.is_none() && pointed != Some(over) {
            pointed = Some(over);
            let (x, y) = (f64::from(pointer.0), f64::from(pointer.1));
            under = client.hand().and_then(|h| h.at(x, y));
        }
        let shape = match going.or(under) {
            Some(Grip::Band | Grip::Divide) => 2,
            Some(Grip::Side | Grip::List) => 3,
            Some(Grip::Map | Grip::Overview) if going.is_some() => 1,
            _ => 0,
        };
        let shows_hand = going.is_some();
        if shape != shown_shape {
            shown_shape = shape;
            if let Some(cursor) = &shapes[shape] {
                cursor.set();
            }
        }
        if shows_hand != captured {
            captured = shows_hand;
            // Beyond the window's edge the hand still holds the map.
            mouse.capture(captured);
        }
        // What the events have brought is played before the others go on.
        match client.playing() {
            Some((play, gone)) => playing.take(Some(play), gone),
            None => playing.take(None, 0),
        }
        if playing.now.is_some() {
            // Its words go along with a dragged map.
            let (dx, dy) = playing.shift(client.hand().as_ref()).unwrap_or_default();
            let at = (f64::from(pointer.0) - dx, f64::from(pointer.1) - dy);
            playing.linger(pointer_inside.then_some(at), last_look.elapsed());
        }
        last_look = Instant::now();
        if client.ticks() && !playing.in_a_scene() {
            id += 1;
            let _ = client.input(client.revision, id, Input::Tick);
        }
        if client.closed {
            break;
        }
        // Something moves by itself, or a button is held.
        stirs |= client.ticks() || playing.now.is_some() || client.shows_a_move();
        stirs |= drag.is_some() || press.is_some();
        let rested = rested_since.elapsed().as_millis();
        let tip = [
            super::TIP_DELAY_MS,
            super::TIP_DELAY_MS + super::TIP_STAYS_MS,
        ];
        let tip = tip.map(|after| rested >= after);
        if !shown_now.due(stirs, client.revision, beat(animation_start), tip) {
            std::thread::sleep(Duration::from_millis(16));
            continue;
        }
        let mut frame = client.frame();
        playing.take(frame.play.clone(), frame.gone);
        let why = speaker.hear(&frame.sounds, frame.drums.as_ref(), frame.volume, |name| {
            client.sound(name)
        });
        if let Some(why) = why {
            client.sound_fails(&why);
        }
        let over = speaker.music(frame.music.as_ref(), frame.music_volume, |name| {
            client.music(name)
        });
        match over {
            Some(Ok((serial, failed))) => {
                id += 1;
                let _ = client.input(frame.revision, id, Input::MusicOver { serial, failed });
            }
            Some(Err(why)) => client.sound_fails(&why),
            None => (),
        }
        // Apply the player's full-screen choice (#321); the next pass reports
        // the window's actual state back to the client.
        if frame.fullscreen != display.1 {
            let _ = canvas.window_mut().set_fullscreen(if frame.fullscreen {
                sdl2::video::FullscreenType::Desktop
            } else {
                sdl2::video::FullscreenType::Off
            });
        }
        if frame.assets != assets {
            assets = frame.assets.clone();
            painter.sprites.clear();
        }
        // Large, and of one box alone.
        let shown = |name: &str| {
            let is = |d: &Draw| matches!(d, Draw::Sprite { sprite, .. } if sprite == name);
            !name.starts_with(super::brief::TITLE) || frame.draws.iter().any(is)
        };
        painter.sprites.retain(|name: &String, _| shown(name));
        canvas.set_draw_color(Color::RGB(22, 28, 21));
        canvas.clear();
        let paint_trace = std::env::var_os("TOTENGINE_CLIENT_TRACE")
            .filter(|_| painted_revision != Some(frame.revision))
            .and_then(|p| {
                serde_json::to_vec(&frame)
                    .ok()
                    .map(|data| (PathBuf::from(p).with_extension("painted.json"), data))
            });
        let revision = frame.revision;
        let shows = playing.gone().and_then(|(play, ms)| {
            let (under, over) = play.at(ms)?;
            Some((under.map(<[Draw]>::to_vec), over.to_vec(), play.clip))
        });
        let (under, over, clip) = shows.map_or((None, Vec::new(), None), |s| (s.0, s.1, Some(s.2)));
        let in_a_scene = under.is_some();
        let mut draws = super::atlas::together(under.unwrap_or(std::mem::take(&mut frame.draws)));
        if pointer_inside
            && !in_a_scene
            && client.focused
            && (rested_since.elapsed().as_millis() >= super::TIP_DELAY_MS
                // The way of a unit that is dragged to where it shall go.
                || press.is_some_and(|p| p.4))
        {
            if let Some(tip) =
                super::tip_at(&frame.tips, f64::from(pointer.0), f64::from(pointer.1))
            {
                let gone = super::TIP_DELAY_MS + super::TIP_STAYS_MS;
                if !tip.brief || rested_since.elapsed().as_millis() < gone {
                    draws.extend(super::tip_draws(&frame.route, tip));
                }
            }
        }
        if pointer_inside && !in_a_scene && client.focused {
            let (x, y) = (f64::from(pointer.0), f64::from(pointer.1));
            if let Some(lit) = super::tip_at(&frame.lit, x, y) {
                draws.extend(lit.draws.iter().cloned());
            }
        }
        // While only the hand moves the map, the picture of it that is there moves.
        let map = draws.iter().position(|d| matches!(d, Draw::Map { .. }));
        let end = draws.iter().position(|d| matches!(d, Draw::MapEnd));
        let dragged =
            !in_a_scene && (drag.as_ref()).is_some_and(|d| d.0.going && d.0.grip() == Grip::Map);
        // What a battle has come to goes along with its square.
        let shift = playing.shift(frame.hand.as_ref()).filter(|_| !in_a_scene);
        if let (Some(from), Some(to), Some(hand), true) = (map, end, &frame.hand, dragged) {
            let inside: Vec<_> = draws.drain(from..=to).collect();
            let rest = draws.split_off(from);
            let all = (draws, inside, rest);
            let shown = (frame.assets.as_str(), hand);
            drag_map(&mut canvas, &mut painter, &mut layer, &client, shown, all)?;
            draws = Vec::new();
        } else {
            layer = None;
        }
        for draw in draws {
            painter.paint(&mut canvas, &client, draw)?;
        }
        if let Some((x, y, w, h)) = clip {
            canvas.set_clip_rect(Rect::new(x as i32, y as i32, w as u32, h as u32));
            let (dx, dy) = shift.unwrap_or_default();
            for draw in over {
                painter.paint(&mut canvas, &client, moved(draw, (-dx, -dy)))?;
            }
            canvas.set_clip_rect(None);
        }
        if let Some(entry) = client.entry_meta() {
            if entry.id == editor.field && client.focused {
                let cut = super::style::TYPE_TITLE as f32 * face * painter.sharp;
                let reach = |to: usize| {
                    let wide = letters_wide(&painter.font, &editor.value[..to], cut);
                    (wide / painter.sharp).min((entry.w - 16.) as f32)
                };
                let offset = reach(editor.cursor);
                let marked = editor.range();
                if !marked.is_empty() {
                    let (from, to) = (reach(marked.start), reach(marked.end));
                    canvas.set_draw_color(color(super::style::marked()));
                    let (x, y) = (entry.x as i32 + 7 + from as i32, entry.y as i32 + 5);
                    let (w, h) = ((to - from).max(1.) as u32, entry.h as u32 - 10);
                    canvas.fill_rect(Rect::new(x, y, w, h))?;
                }
                canvas.set_draw_color(Color::RGB(250, 235, 170));
                let x = entry.x as i32 + 7 + offset as i32;
                canvas.draw_line(
                    (x, entry.y as i32 + 6),
                    (x, entry.y as i32 + entry.h as i32 - 6),
                )?;
            }
        }
        canvas.present();
        // Pictures put together for tiles that have changed or are out of sight.
        if painter.sprites.len() > PICTURES_KEPT {
            painter.sprites.clear();
        }
        if let Some((path, data)) = paint_trace {
            let _ = std::fs::write(path, data);
        }
        painted_revision = Some(revision);
        // While the map is dragged the time that the drawing took counts: it has to keep up with the hand.
        let rest = Duration::from_millis(16);
        std::thread::sleep(if shows_hand {
            rest.saturating_sub(begun.elapsed())
        } else {
            rest
        });
    }
    client.closes();
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The same picture is not drawn twice; whatever can change it brings a new one.
    #[test]
    fn a_picture_is_drawn_when_something_has_changed() {
        let mut shown = Shown::default();
        let (before, after) = ([false, false], [true, false]);
        assert!(shown.due(false, 1, 0, before), "the first one");
        assert!(!shown.due(false, 1, 0, before));
        assert!(
            shown.due(true, 1, 0, before),
            "an event, a hand, an animation"
        );
        assert!(shown.due(false, 1, 0, before), "how it has ended");
        assert!(!shown.due(false, 1, 0, before), "it is over");
        assert!(shown.due(false, 2, 0, before), "the game");
        assert!(shown.due(false, 2, 1, before), "the unit in hand blinks");
        assert!(shown.due(false, 2, 1, after), "a tip comes");
        assert!(shown.due(false, 2, 1, [true, true]), "and goes");
        assert!(!shown.due(false, 2, 1, [true, true]));
    }

    /// What is one wide on the stage is at least one pixel in every window, and areas side by side leave no gap.
    #[test]
    fn a_thin_line_is_on_the_screen_at_every_size() {
        for sharp in [1., 1063. / 768., 900. / 768., 1.05, 0.9, 2.] {
            let device = |v: f32| (f64::from(v) * sharp).floor() as i32;
            for at in 0..400 {
                let at = f64::from(at) + 0.4;
                let (x, _, w, h) = on_pixels((at, 7., 1., 30.), sharp);
                assert!(device(w) >= 1 && device(h) >= 1, "{at} at {sharp}");
                let (next, ..) = on_pixels((at + 1., 7., 1., 30.), sharp);
                assert!(
                    sharp < 1. || device(x) + device(w) == device(next),
                    "{at} at {sharp}"
                );
            }
            assert_eq!(device(on_pixels((3., 3., 0., 5.), sharp).2), 0);
        }
    }

    /// A line is as wide as its letters are, at the smallest size too.
    #[test]
    fn small_lines_keep_to_their_width() {
        for path in [
            "/usr/share/fonts/truetype/liberation/LiberationSerif-Regular.ttf",
            "/usr/share/fonts/truetype/dejavu/DejaVuSerif.ttf",
        ] {
            let Ok(bytes) = std::fs::read(path) else {
                continue;
            };
            let font = fontdue::Font::from_bytes(bytes, Default::default()).unwrap();
            let line =
                "The year is 1200 B.C. The place is the Ancient Middle East. It's a time when";
            for size in [13, 16, 24] {
                let cut = size as f32 * face_scale(&font);
                let places = letter_places(&font, cut, line.chars());
                assert!(places.is_sorted());
                let last = font.metrics('n', cut).advance_width;
                let wide = *places.last().unwrap() as f64 + f64::from(last);
                // Never wider than with whole pixels, for which the windows were laid out before.
                let whole: f32 = line
                    .chars()
                    .map(|c| font.metrics(c, cut).advance_width.ceil())
                    .sum();
                assert!(
                    wide <= f64::from(whole),
                    "{path} at {size}: {wide} for {whole}"
                );
                let laid = super::super::style::letters_width(line, size);
                assert!(
                    wide <= laid * super::super::style::WIDEST,
                    "{path} at {size}: {wide} for {laid}"
                );
            }
        }
    }

    /// A dragged map's picture is moved by whole device pixels, and made anew before its end is seen.
    #[test]
    fn the_picture_of_a_dragged_map_moves_until_its_end_is_near() {
        let (origin, size, window) = ((-172, 30), (1484, 1084), (20, 222, 1100, 700));
        let at = |x, y| layer_window(origin, size, window, (x, y));
        assert_eq!(at(0., 0.), Some((192, 192)));
        assert_eq!(at(50.4, -20.6), Some((142, 213)));
        assert_eq!(at(192., 192.), Some((0, 0)));
        assert_eq!(at(-192., -192.), Some((384, 384)));
        for beyond in [(193., 0.), (0., 193.), (-193., 0.), (0., -193.)] {
            assert_eq!(at(beyond.0, beyond.1), None);
        }
    }

    /// The cursor stands behind the letters as they are drawn, whatever the face and the window.
    #[test]
    fn a_text_is_as_wide_as_its_picture() {
        for file in [
            "liberation/LiberationSerif-Regular",
            "dejavu/DejaVuSerif",
            "dejavu/DejaVuSans",
        ] {
            let path = format!("/usr/share/fonts/truetype/{file}.ttf");
            let Ok(bytes) = std::fs::read(&path) else {
                eprintln!("skipping: {path} is not installed");
                continue;
            };
            let font = fontdue::Font::from_bytes(bytes, Default::default()).unwrap();
            let face = face_scale(&font);
            for sharp in [0.8, 1., 1.37, 2.] {
                let cut = super::super::style::TYPE_TITLE as f32 * face * sharp;
                let text = "/home/owner/CIVTOT";
                for end in 1..=text.len() {
                    // Where the layout puts the letter that would come next.
                    let more = format!("{}|", &text[..end]);
                    let next = letter_places(&font, cut, more.chars())[end] as f32;
                    let next = next - font.metrics('|', cut).xmin as f32;
                    let wide = letters_wide(&font, &text[..end], cut);
                    assert!(
                        (wide - next).abs() <= 1.,
                        "{file} {sharp} {more}: {wide} {next}"
                    );
                }
            }
        }
    }

    #[test]
    fn the_wheel_over_the_map_zooms_and_with_shift_it_moves() {
        use super::super::tests;
        let f = tests::Fixture::new();
        let mut c = f.client();
        tests::start(&mut c);
        let wheel = |c: &Client, turned, shift| wheel_on_map(c, (100, 600), turned, shift, false);
        assert_eq!(wheel(&c, (0., 1.), false), Some((1., (0., 0.))));
        assert!(wheel(&c, (0.1, -0.4), false).is_some_and(|w| w.0 < 0.));
        // Across with one wheel, both ways with two fingers.
        assert_eq!(wheel(&c, (0., -1.), true), Some((0., (-WHEEL_PAN, 0.))));
        assert_eq!(
            wheel(&c, (0.5, 0.25), true),
            Some((0., (-WHEEL_PAN / 2., WHEEL_PAN / 4.)))
        );
        assert_eq!(wheel(&c, (1., 0.), false), Some((0., (-WHEEL_PAN, 0.))));
        assert_eq!(wheel_on_map(&c, (100, 5), (0., 1.), false, false), None);
        let up = wheel_on_map(&c, (100, 600), (0., 1.), false, true);
        assert_eq!(up, Some((0., (0., WHEEL_PAN))), "with Alt");
        c.action(super::super::Action::Load).unwrap();
        assert_eq!(wheel(&c, (0., 1.), false), None, "the list's");
    }

    /// A frame that comes again does not begin its battle anew, and a skipped one leaves its keys alone for a moment.
    #[test]
    fn a_battle_is_played_once() {
        use super::{Play, Playing};
        use std::sync::Arc;
        let picture = |ms| super::super::battles::Picture {
            ms,
            draws: Vec::new(),
            held: Some((10., 10., 50., 50.)),
        };
        let scene = super::super::battles::Scene {
            draws: Vec::new(),
            pictures: vec![picture(60_000)],
        };
        let play = |serial, holds| {
            Some(Arc::new(Play {
                serial,
                clip: (0., 0., 9., 9.),
                moved: (0., 0.),
                scenes: vec![scene.clone()],
                after: vec![picture(60_000)],
                stops: vec![60_000],
                holds,
                boxed: false,
            }))
        };
        let mut now = Playing::default();
        assert!(!now.press(Some("Enter")));
        now.take(play(1, true), 0);
        assert!(now.in_a_scene() && now.holds());
        assert!(now.press(None), "a click skips it");
        assert!(!now.in_a_scene() && now.press(Some(" ")), "pressed twice");
        assert!(!now.press(Some("b")));
        now.take(play(1, true), 0);
        assert!(!now.in_a_scene(), "the same frame again");
        now.take(play(2, true), 0);
        assert!(!now.press(Some("b")), "an order");
        now.take(play(2, true), 0);
        assert!(now.gone().is_none());
        // One that has gone on for a while, and a step, which no click is spent on.
        now.take(play(3, false), 59_000);
        assert!(now.gone().unwrap().1 >= 59_000 && !now.holds());
        now.skipped = None;
        assert!(!now.press(None) && now.gone().is_none());
        now.take(None, 0);
        assert!(now.gone().is_none());
        // Under the pointer the words stay, for a while.
        let second = Duration::from_secs(1);
        now.take(play(4, true), 59_000);
        now.linger(Some((20., 20.)), second);
        assert!(now.gone().unwrap().1 < 58_900);
        now.linger(Some((70., 20.)), second);
        now.linger(None, second);
        assert!(now.gone().unwrap().1 >= 57_900);
        (0..20).for_each(|_| now.linger(Some((20., 20.)), second));
        assert_eq!(now.lent, 8 * second);
        now.take(play(5, true), 0);
        assert!(now.lent.is_zero());
    }

    /// A line stands where the browser puts it: the first and the last row of an H drawn at 100 by Chromium (measured on
    /// its canvas, "top"), give or take the one pixel by which the two draw an edge.
    #[test]
    fn a_line_stands_where_the_browser_puts_it() {
        for (file, seen) in [
            (
                "liberation/LiberationSerif-Regular",
                [(13, 101, 109), (16, 101, 111), (20, 102, 114)],
            ),
            (
                "dejavu/DejaVuSerif",
                [(13, 100, 109), (16, 100, 111), (20, 100, 114)],
            ),
        ] {
            let path = format!("/usr/share/fonts/truetype/{file}.ttf");
            let Ok(bytes) = std::fs::read(&path) else {
                eprintln!("skipping: {path} is not installed");
                continue;
            };
            let font = fontdue::Font::from_bytes(bytes, Default::default()).unwrap();
            for (size, first, last) in seen {
                let (w, h, cover) = ink(&font, "H", size as f32);
                let row = |y: &usize| cover[y * w..(y + 1) * w].iter().any(|&c| c > 100);
                let top = (100. + line_top(&font, size as f32, 1.)).round() as i32;
                let rows: Vec<i32> = (0..h).filter(row).map(|y| top + y as i32).collect();
                let off = (rows[0] - first, rows[rows.len() - 1] - last);
                assert!(
                    off.0.abs() <= 1 && off.1.abs() <= 1,
                    "{file} {size}: {off:?}"
                );
            }
        }
    }

    /// No letter takes ink from the one before it: a `j` reaches under a `b`.
    #[test]
    fn letters_leave_their_neighbours_whole() {
        for path in [
            "/usr/share/fonts/truetype/liberation/LiberationSerif-Regular.ttf",
            "/usr/share/fonts/truetype/dejavu/DejaVuSerif.ttf",
        ] {
            let Ok(bytes) = std::fs::read(path) else {
                continue;
            };
            let font = fontdue::Font::from_bytes(bytes, Default::default()).unwrap();
            for size in [13, 16, 24] {
                let cut = size as f32 * face_scale(&font);
                let line = "Objective moves just now";
                let mut before = ink(&font, "O", cut);
                for end in 2..=line.len() {
                    let now = ink(&font, &line[..end], cut);
                    for (at, &cover) in before.2.iter().enumerate() {
                        let (x, y) = (at % before.0, at / before.0);
                        assert!(now.2[y * now.0 + x] >= cover, "{path}: {}", &line[..end]);
                    }
                    before = now;
                }
            }
        }
    }

    #[test]
    fn a_wide_face_is_drawn_smaller() {
        for (file, low, high) in [
            ("liberation/LiberationSerif-Regular", 1., 1.),
            ("dejavu/DejaVuSerif", 0.84, 0.9),
        ] {
            let path = format!("/usr/share/fonts/truetype/{file}.ttf");
            let Ok(bytes) = std::fs::read(&path) else {
                eprintln!("skipping: {path} is not installed");
                continue;
            };
            let font = fontdue::Font::from_bytes(bytes, Default::default()).unwrap();
            let scale = face_scale(&font);
            assert!((low..=high).contains(&scale), "{file}: {scale}");
        }
    }

    #[test]
    fn wheel_away_scrolls_up_natural_scrolling_flips_and_keeps_the_pointer() {
        use sdl2::mouse::MouseWheelDirection::{Flipped, Normal};
        assert_eq!(
            wheel_input((800, 300), 1, Normal),
            Input::Wheel {
                x: 800.,
                y: 300.,
                delta: -1
            }
        );
        assert!(matches!(
            wheel_input((0, 0), -3, Normal),
            Input::Wheel { delta: 1, .. }
        ));
        assert!(matches!(
            wheel_input((0, 0), 2, Flipped),
            Input::Wheel { delta: 1, .. }
        ));
    }

    #[test]
    fn default_window_size_picks_the_largest_comfortable_scale() {
        // 4K: 2x of the logical stage fits 80% of the display.
        assert_eq!(default_window_size((3840, 2160)), (2048, 1536));
        // 1440p: 2x is too tall for 80%, 1.5x fits exactly.
        assert_eq!(default_window_size((2560, 1440)), (1536, 1152));
        // 1080p: 1.5x fits 80% (1536x1152 <= 1536x864 is false for height,
        // so the largest fitting factor is 1x).
        assert_eq!(default_window_size((1920, 1080)), (1024, 768));
        // Exactly the logical size: 1x fits.
        assert_eq!(default_window_size((1280, 1024)), (1024, 768));
        // Smaller than the stage: never below the logical size.
        assert_eq!(default_window_size((800, 600)), (1024, 768));
    }
    /// Letters that come in one batch, while a picture was made, all reach the search; what follows Enter does not go on to
    /// a screen that nobody has seen.
    #[test]
    fn letters_in_one_sdl_batch_all_reach_the_search() {
        let f = super::super::tests::Fixture::new();
        let mut c = f.client();
        let batch = InputBatch::new(&c);
        let revision = c.revision;
        let keys = ["f", "a", "l", "x", "Backspace", "l"];
        for (n, key) in keys.into_iter().enumerate() {
            let key = Input::Key { key: key.into() };
            batch.submit(&mut c, 500 + n as u64, revision, key).unwrap();
        }
        assert_eq!(c.search, "fall");
        for (n, key) in ["Ctrl+n", "Enter"].into_iter().enumerate() {
            let key = Input::Key { key: key.into() };
            let _ = batch.submit(&mut c, 600 + n as u64, revision, key);
        }
        assert!(matches!(c.modal, Some(super::super::Modal::Wizard)));
        let step = c.wizard.as_ref().unwrap().step();
        assert_eq!(format!("{step:?}"), "Page", "still the page");
    }

    #[test]
    fn city_keys_in_one_sdl_batch_are_preserved_without_crossing_workspace() {
        let fixture = super::super::tests::Fixture::new();
        let mut client = fixture.client();
        super::super::tests::start(&mut client);
        super::super::tests::founding(&mut client);
        client.action(super::super::Action::OpenCity).unwrap();
        // Locate a worked tile, then queue two arrows and Space before polling.
        let tile = client.view().unwrap().city_citizens[0]
            .radius
            .iter()
            .take(20)
            .position(|t| t.worked)
            .unwrap() as u8;
        client.city_tile = (tile + 19) % 21;
        let sdl = sdl2::init().unwrap();
        let events = sdl.event().unwrap();
        let mut pump = sdl.event_pump().unwrap();
        let batch = InputBatch::new(&client);
        for code in [Keycode::Right, Keycode::Right, Keycode::Space] {
            events
                .push_event(Event::KeyDown {
                    timestamp: 0,
                    window_id: 0,
                    keycode: Some(code),
                    scancode: None,
                    keymod: Mod::NOMOD,
                    repeat: false,
                })
                .unwrap();
        }
        let mut id = 1000;
        let mut consumed = 0;
        for event in pump.poll_iter() {
            if let Event::KeyDown {
                keycode: Some(code),
                ..
            } = event
            {
                id += 1;
                batch
                    .submit(
                        &mut client,
                        id,
                        batch.revision,
                        Input::Key {
                            key: key(code, false, false).unwrap(),
                        },
                    )
                    .unwrap();
                consumed += 1;
            }
        }
        assert_eq!(consumed, 3);
        assert_eq!(client.city_tile, tile);
        assert!(!client.view().unwrap().city_citizens[0].radius[tile as usize].worked);
        let changed = client.checkpoint().unwrap();
        batch
            .submit(
                &mut client,
                1004,
                batch.revision,
                Input::Key {
                    key: "Escape".into(),
                },
            )
            .unwrap();
        assert!(!client.city_open);
        assert!(batch
            .submit(
                &mut client,
                1005,
                batch.revision,
                Input::Key { key: "6".into() }
            )
            .is_err());
        assert_eq!(changed, client.checkpoint().unwrap());
        // Two native mouse-downs may arrive before the next painted frame.
        // Rebase only the second half of the same validated own-city gesture.
        let f2 = super::super::tests::Fixture::new();
        let mut client = f2.client();
        super::super::tests::start(&mut client);
        super::super::tests::founding(&mut client);
        let c = client.view().unwrap().observation.cities[0].clone();
        client.pan = (380. - f64::from(c.x) * 32., 390. - f64::from(c.y) * 16.);
        let before = client.checkpoint().unwrap();
        for clicks in [1, 2, 3] {
            events
                .push_event(Event::MouseButtonDown {
                    timestamp: 0,
                    window_id: 0,
                    which: 0,
                    mouse_btn: sdl2::mouse::MouseButton::Left,
                    clicks,
                    x: 380,
                    y: 370,
                })
                .unwrap();
        }
        let batch = InputBatch::new(&client);
        let mut id = 5000;
        for event in pump.poll_iter() {
            if let Event::MouseButtonDown { x, y, clicks, .. } = event {
                let input = pointer_input(&client, x, y, clicks);
                id += 1;
                let result = batch.submit(&mut client, id, batch.revision, input);
                assert_eq!(result.is_ok(), clicks == 1, "the first opens the city");
            }
        }
        assert!(client.city_open);
        // Nor is a third in a batch of its own a click in the city's window.
        let third = pointer_input(&client, 380, 370, 3);
        assert!(matches!(third, Input::DoubleClick { .. }));
        let later = InputBatch::new(&client);
        later
            .submit(&mut client, 5100, later.revision, third)
            .unwrap();
        assert!(client.city_open);
        assert_eq!(before, client.checkpoint().unwrap());
        assert!(batch
            .submit(
                &mut client,
                5004,
                batch.revision,
                Input::Key { key: "6".into() }
            )
            .is_err());
        assert_eq!(before, client.checkpoint().unwrap());
        // Poll real SDL events for each invalidation route too: direct shared
        // inputs alone do not exercise the received batch revision.
        client
            .input(
                client.revision,
                6000,
                Input::Key {
                    key: "Escape".into(),
                },
            )
            .unwrap();
        let mouse = |x, clicks| Event::MouseButtonDown {
            timestamp: 0,
            window_id: 0,
            which: 0,
            mouse_btn: sdl2::mouse::MouseButton::Left,
            clicks,
            x,
            y: 370,
        };
        let mut id = 6000;
        for middle in [
            mouse(480, 2),
            Event::KeyDown {
                timestamp: 0,
                window_id: 0,
                keycode: Some(Keycode::V),
                scancode: None,
                keymod: Mod::NOMOD,
                repeat: false,
            },
            mouse(480, 1),
        ] {
            if client.city_open {
                id += 1;
                let key = "Escape".into();
                client
                    .input(client.revision, id, Input::Key { key })
                    .unwrap();
            }
            let batch = InputBatch::new(&client);
            for event in [mouse(380, 1), middle, mouse(380, 3)] {
                events.push_event(event).unwrap();
            }
            let mut count = 0;
            for event in pump.poll_iter() {
                let input = match event {
                    Event::MouseButtonDown { x, y, clicks, .. } => {
                        pointer_input(&client, x, y, clicks)
                    }
                    Event::KeyDown {
                        keycode: Some(k), ..
                    } => Input::Key {
                        key: key(k, false, false).unwrap(),
                    },
                    _ => continue,
                };
                id += 1;
                let result = batch.submit(&mut client, id, batch.revision, input);
                if count == 0 {
                    result.unwrap();
                } else {
                    assert!(result.is_err());
                }
                count += 1;
            }
            assert_eq!(count, 3);
            assert!(client.city_open, "by the first click alone");
            assert_eq!(before, client.checkpoint().unwrap());
        }
    }

    /// #803: the numeric pad's 6 as SDL sends it steps from one zone of control to
    /// another, and the window shows why it is refused.
    #[test]
    fn a_keypad_step_between_zones_of_control_shows_the_reason() {
        use super::super::tests;
        let f = tests::Fixture::new();
        let mut client = f.client();
        tests::start(&mut client);
        let (at, unit) = tests::zone_scene(&mut client);
        // SDL itself starts in one test only (it is bound to one thread); the
        // event is what its queue delivers.
        let batch = InputBatch::new(&client);
        let event = Event::KeyDown {
            timestamp: 0,
            window_id: 0,
            keycode: Some(Keycode::Kp6),
            scancode: None,
            keymod: Mod::NOMOD,
            repeat: false,
        };
        let Event::KeyDown {
            keycode: Some(code),
            ..
        } = event
        else {
            unreachable!()
        };
        let key = key(code, false, false).unwrap();
        // The refusal is the answer to this input.
        let _ = batch.submit(&mut client, 9100, batch.revision, Input::Key { key });
        let line = "A unit may not step from one square next to a rival's unit";
        tests::assert_zone_box(&client, at, unit, line);
    }

    /// Row 14: Return and Escape as SDL sends them answer "Continue moving unit?".
    #[test]
    fn sdl_keys_answer_a_long_go_to() {
        use super::super::tests;
        let f = tests::Fixture::new();
        let (mut client, unit, to) = tests::rail_loop_scene(&f, false);
        client
            .order(engine::human::Command::GoTo { unit, to })
            .unwrap();
        for (id, code, asked) in [
            (9100, Keycode::Return, true),
            (9101, Keycode::Escape, false),
        ] {
            tests::assert_long_move_box(&client, unit, tests::LONG_MOVE_OURS);
            let key = key(code, false, false).unwrap();
            let batch = InputBatch::new(&client);
            batch
                .submit(&mut client, id, batch.revision, Input::Key { key })
                .unwrap();
            assert_eq!(client.long_move().is_some(), asked);
        }
        assert!(client.modal.is_none(), "{}", client.status);
    }

    /// #23: Ctrl+N, Enter and Escape as SDL sends them end a polluted turn, show its one news
    /// box and close it.
    #[test]
    fn sdl_keys_end_a_polluted_turn_and_show_its_news() {
        use super::super::tests;
        let f = tests::Fixture::new();
        let mut client = f.client();
        tests::start(&mut client);
        tests::unlisted(&mut client);
        tests::dirty_scene(&mut client, 16);
        let turn = client.view().unwrap().observation.turn;
        let press = |client: &mut Client, id: u64, code: Keycode, ctrl: bool| {
            let key = key(code, false, ctrl).unwrap();
            let batch = InputBatch::new(client);
            let _ = batch.submit(client, id, batch.revision, Input::Key { key });
        };
        press(&mut client, 9100, Keycode::N, true);
        for id in 9101..11000 {
            let turned = client.view().unwrap().observation.turn > turn;
            if turned && client.modal.is_some() {
                break;
            }
            if client.modal.is_some() {
                press(&mut client, id, Keycode::Return, false);
            } else {
                let batch = InputBatch::new(&client);
                let _ = batch.submit(&mut client, id, batch.revision, Input::Tick);
            }
        }
        let news = tests::news_box(&client);
        assert!(news.contains(&"The Nuclear Plant in Athena has melted down.".into()));
        press(&mut client, 11001, Keycode::Escape, false);
        assert!(client.modal.is_none(), "{}", client.status);
    }

    #[test]
    fn stale_city_gesture_halves_and_newer_intent_cannot_repair_a_batch() {
        use super::super::{tests, Action};
        let f = tests::Fixture::new();
        let mut client = f.client();
        tests::build_pair(&mut client);
        let city = client.view().unwrap().observation.cities[0].clone();
        let units = client.view().unwrap().units;
        for &u in &units {
            client.action(Action::Unit(u)).unwrap();
            let (dx, dy) = tests::land_step(&client, u);
            client.step(dx, dy).unwrap();
        }
        tests::end_round(&mut client);
        assert!(client.view().unwrap().city_info[0].present.is_empty());
        client.pan = (
            380. - f64::from(city.x) * 32.,
            390. - f64::from(city.y) * 16.,
        );
        let actor = units[0];
        let mut id = 8000;
        for intent in [
            Input::DoubleClick {
                x: 480.,
                y: 370.,
                first_click: 0,
            },
            Input::Key { key: "v".into() },
            Input::Key { key: "6".into() },
            Input::Click { x: 444., y: 390. },
        ] {
            client.city_open = false;
            client.action(Action::Unit(actor)).unwrap();
            client.pan = (
                380. - f64::from(city.x) * 32.,
                390. - f64::from(city.y) * 16.,
            );
            // Viewing: beside a waiting unit the click would be its step into the city.
            client.moving = false;
            let v = client.view().unwrap();
            assert!(v
                .observation
                .units
                .iter()
                .any(|u| u.index == actor.slot && u.moves_left > 0));
            let before = client.checkpoint().unwrap();
            let batch = InputBatch::new(&client);
            id += 1;
            let first = id;
            let click = pointer_input(&client, 380, 370, 1);
            batch
                .submit(&mut client, id, batch.revision, click)
                .unwrap();
            assert_eq!(client.frame().city_click, Some(first));
            let intent = if matches!(intent, Input::DoubleClick { .. }) {
                pointer_input(&client, 480, 370, 2)
            } else {
                intent
            };
            id += 1;
            assert!(batch
                .submit(&mut client, id, batch.revision, intent)
                .is_err());
            id += 1;
            let third = pointer_input(&client, 380, 370, 3);
            assert!(batch
                .submit(&mut client, id, batch.revision, third)
                .is_err());
            assert!(client.city_open, "by the first click alone");
            assert_eq!(client.active, Some(actor));
            assert!(!client.moving, "stale V did not change mode");
            assert_eq!(
                before,
                client.checkpoint().unwrap(),
                "stale movement/click cannot spend a ready unit"
            );
        }
        // An ordinary double click opens it as well.
        client.city_open = false;
        client.moving = false;
        let batch = InputBatch::new(&client);
        let before = client.checkpoint().unwrap();
        for clicks in [1, 2] {
            id += 1;
            let click = pointer_input(&client, 380, 370, clicks);
            let _ = batch.submit(&mut client, id, batch.revision, click);
        }
        assert!(client.city_open);
        assert_eq!(before, client.checkpoint().unwrap());
    }

    #[test]
    fn original_keys_and_modifiers_are_preserved() {
        assert_eq!(key(Keycode::Period, false, false).as_deref(), Some("."));
        assert_eq!(key(Keycode::Slash, true, false).as_deref(), Some("?"));
        assert_eq!(key(Keycode::Slash, false, false), None);
        for (k, want) in [
            (Keycode::A, "a"),
            (Keycode::B, "b"),
            (Keycode::V, "v"),
            (Keycode::Kp8, "8"),
        ] {
            assert_eq!(key(k, false, false).as_deref(), Some(want));
        }
        assert_eq!(key(Keycode::N, false, true).as_deref(), Some("Ctrl+n"));
        assert_eq!(key(Keycode::S, false, true).as_deref(), Some("Ctrl+s"));
        assert_eq!(key(Keycode::L, false, true).as_deref(), Some("Ctrl+l"));
        assert_eq!(key(Keycode::R, false, true).as_deref(), Some("Ctrl+r"));
        assert_eq!(key(Keycode::Z, true, false).as_deref(), Some("Shift+z"));
        assert_eq!(key(Keycode::X, true, false).as_deref(), Some("Shift+x"));
        assert_eq!(key(Keycode::Z, false, true).as_deref(), Some("Ctrl+z"));
        assert_eq!(key(Keycode::X, false, true).as_deref(), Some("Ctrl+x"));
        assert_eq!(key(Keycode::G, false, true).as_deref(), Some("Ctrl+g"));
        assert_eq!(key(Keycode::T, true, false).as_deref(), Some("Shift+t"));
        assert_eq!(key(Keycode::C, true, false).as_deref(), Some("Shift+c"));
        assert_eq!(key(Keycode::T, false, false).as_deref(), Some("t"));
        assert_eq!(key(Keycode::R, true, false).as_deref(), Some("Shift+r"));
        assert_eq!(key(Keycode::D, true, false).as_deref(), Some("Shift+d"));
        assert_eq!(key(Keycode::P, true, false).as_deref(), Some("Shift+p"));
        assert_eq!(key(Keycode::H, false, false).as_deref(), Some("h"));
        assert_eq!(key(Keycode::N, false, false).as_deref(), Some("n"));
        assert_eq!(key(Keycode::End, false, false).as_deref(), Some("End"));
        assert_eq!(key(Keycode::F6, false, false).as_deref(), Some("F6"));
        for (k, want) in [
            (Keycode::F1, "F1"),
            (Keycode::F2, "F2"),
            (Keycode::F3, "F3"),
            (Keycode::F5, "F5"),
            (Keycode::F8, "F8"),
            (Keycode::F9, "F9"),
            (Keycode::F11, "F11"),
            (Keycode::K, "k"),
        ] {
            assert_eq!(key(k, false, false).as_deref(), Some(want));
        }
        // Nothing of the game's own, but a scenario's scripts may listen.
        assert_eq!(key(Keycode::Q, false, false).as_deref(), Some("q"));
        assert_eq!(key(Keycode::B, true, false).as_deref(), Some("Shift+b"));
        assert_eq!(key(Keycode::B, false, true), None);
        assert_eq!(key(Keycode::S, true, true), None);
    }
}
