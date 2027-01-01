//! Keys and switches drawn by us and not by a font: each is a picture of its own in the size the screen has, so that it is
//! crisp in both clients. A name says all of it: `overview-shape-KIND-WIDTH-HEIGHT-COLOUR`, in device pixels. It begins as
//! those of the small map do, whose pictures are made on demand in the same way.
use super::atlas::Sprite;
use super::*;

const NAME: &str = "overview-shape-";
/// What is drawn on a full ground.
const INK: [u8; 3] = [0x17, 0x20, 0x15];
/// So many samples a pixel, across and down.
const FINE: u32 = 4;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Shape {
    On,
    Off,
    Play,
    Pause,
    Back,
    Next,
    Gear,
    Knob,
    Ticked,
    Unticked,
    Chosen,
    Choice,
}

const SHAPES: [(Shape, &str); 12] = [
    (Shape::On, "on"),
    (Shape::Off, "off"),
    (Shape::Play, "play"),
    (Shape::Pause, "pause"),
    (Shape::Back, "back"),
    (Shape::Next, "next"),
    (Shape::Gear, "gear"),
    (Shape::Knob, "knob"),
    (Shape::Ticked, "ticked"),
    (Shape::Unticked, "unticked"),
    (Shape::Chosen, "chosen"),
    (Shape::Choice, "choice"),
];

/// A triangle that points to the right, its back at `x` and its middle at `y`, so long and so high.
fn points_right(p: (f64, f64), (x, y): (f64, f64), long: f64, high: f64) -> bool {
    let along = (p.0 - x) / long;
    (0. ..=1.).contains(&along) && (p.1 - y).abs() <= high / 2. * (1. - along)
}

fn within(p: (f64, f64), x: std::ops::Range<f64>, y: std::ops::Range<f64>) -> bool {
    x.contains(&p.0) && y.contains(&p.1)
}

/// How far from the line between two places.
fn off_line(p: (f64, f64), a: (f64, f64), b: (f64, f64)) -> f64 {
    let d = (b.0 - a.0, b.1 - a.1);
    let t = ((p.0 - a.0) * d.0 + (p.1 - a.1) * d.1) / (d.0 * d.0 + d.1 * d.1);
    let t = t.clamp(0., 1.);
    (p.0 - a.0 - d.0 * t).hypot(p.1 - a.1 - d.1 * t)
}

impl Shape {
    /// What is at a place, where the picture is `wide` wide and 1 high: nothing, its colour, or what is drawn on that.
    fn at(self, p: (f64, f64), wide: f64) -> Option<bool> {
        let middle = (wide / 2., 0.5);
        let far = (p.0 - middle.0).hypot(p.1 - middle.1);
        let some = |there: bool| there.then_some(false);
        match self {
            Self::On | Self::Off => {
                let pill = off_line(p, (0.5, 0.5), (wide - 0.5, 0.5)) <= 0.5;
                let x = if self == Self::On { wide - 0.5 } else { 0.5 };
                let knob = (p.0 - x).hypot(p.1 - 0.5) <= 0.36;
                pill.then_some(knob)
            }
            Self::Play => (far <= 0.5).then(|| points_right(p, (0.37, 0.5), 0.36, 0.42)),
            Self::Pause => (far <= 0.5)
                .then(|| within(p, 0.33..0.45, 0.29..0.71) || within(p, 0.55..0.67, 0.29..0.71)),
            Self::Next => {
                some(points_right(p, (0.18, 0.5), 0.5, 0.64) || within(p, 0.7..0.82, 0.18..0.82))
            }
            Self::Back => Self::Next.at((wide - p.0, p.1), wide),
            Self::Gear => {
                let angle = (p.1 - 0.5).atan2(p.0 - middle.0) * 8. / std::f64::consts::TAU;
                let tooth = (angle - angle.round()).abs() < 0.27;
                let rim = if tooth { 0.48 } else { 0.35 };
                some((0.15..rim).contains(&far))
            }
            Self::Knob => some(far <= 0.5),
            Self::Ticked | Self::Unticked => {
                let edge = !within(p, 0.1..0.9, 0.1..0.9);
                let tick = off_line(p, (0.24, 0.52), (0.43, 0.72)) < 0.075
                    || off_line(p, (0.43, 0.72), (0.77, 0.29)) < 0.075;
                some(edge || self == Self::Ticked && tick)
            }
            Self::Chosen | Self::Choice => {
                some((0.4..0.5).contains(&far) || self == Self::Chosen && far < 0.25)
            }
        }
    }
}

/// The picture of that name, if it is one of these.
pub(super) fn picture(name: &str) -> Option<Sprite> {
    let mut parts = name.strip_prefix(NAME)?.split('-');
    let kind = parts.next()?;
    let (shape, _) = SHAPES.iter().find(|s| s.1 == kind)?;
    let mut size = || Some(parts.next()?.parse::<u32>().ok()?.clamp(4, 512));
    let (w, h) = (size()?, size()?);
    let hex = parts.next()?;
    let channel = |i: usize| u8::from_str_radix(hex.get(i..i + 2)?, 16).ok();
    let color = [channel(0)?, channel(2)?, channel(4)?];
    let wide = f64::from(w) / f64::from(h);
    let mut rgba = Vec::with_capacity((w * h * 4) as usize);
    for y in 0..h {
        for x in 0..w {
            let (mut ground, mut ink) = (0, 0);
            for i in 0..FINE * FINE {
                let part = |n: u32| (f64::from(n) + 0.5) / f64::from(FINE);
                let p = (
                    (f64::from(x) + part(i % FINE)) / f64::from(h),
                    (f64::from(y) + part(i / FINE)) / f64::from(h),
                );
                match shape.at(p, wide) {
                    Some(true) => ink += 1,
                    Some(false) => ground += 1,
                    None => {}
                }
            }
            let all = ground + ink;
            for c in 0..3 {
                let sum = u32::from(color[c]) * ground + u32::from(INK[c]) * ink;
                rgba.push((sum / all.max(1)) as u8);
            }
            rgba.push((all * 255 / (FINE * FINE)) as u8);
        }
    }
    Some(Sprite { w, h, rgba })
}

impl Client {
    /// Draws one there, on whole device pixels.
    pub(super) fn shape(
        &self,
        draws: &mut Vec<Draw>,
        shape: Shape,
        (x, y, w, h): (f64, f64, f64, f64),
        color: &str,
    ) {
        let s = self.stage_pixels;
        let near = |v: f64| (v * s).round();
        let name = SHAPES.iter().find(|k| k.0 == shape).map_or("", |k| k.1);
        let (pw, ph) = (near(w).max(4.), near(h).max(4.));
        draws.push(Draw::Sprite {
            x: near(x) / s,
            y: near(y) / s,
            w: pw / s,
            h: ph / s,
            sprite: format!("{NAME}{name}-{pw}-{ph}-{}", color.trim_start_matches('#')),
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_shape_has_a_picture_of_its_own() {
        let mut seen: Vec<Vec<u8>> = Vec::new();
        for (_, name) in SHAPES {
            let p = picture(&format!("{NAME}{name}-30-30-d9b85a")).expect(name);
            assert_eq!((p.w, p.h, p.rgba.len()), (30, 30, 3600), "{name}");
            let full = p.rgba.as_chunks::<4>().0.iter().filter(|c| c[3] == 255);
            assert!(full.count() > 20, "{name}");
            // Not a square without corners: something of it is seen through.
            assert!(
                p.rgba.as_chunks::<4>().0.iter().any(|c| c[3] == 0),
                "{name}"
            );
            assert!(!seen.contains(&p.rgba), "{name}");
            seen.push(p.rgba);
        }
        for bad in [
            "overview-shape-play",
            "overview-shape-play-9-9-zz",
            "unit-3",
            "overview-shape-moon-9-9-ffffff",
        ] {
            assert!(picture(bad).is_none(), "{bad}");
        }
    }
}
