//! Scroll bars, borders that can be dragged, and the map alone.
use super::super::bars::{BAND, BAR, MAP_LEAST};
use super::super::hand::{Drag, Grip};
use super::hand::{flat, hand, look, middle, on};
use super::*;

fn resize(c: &mut Client, side: bool, to: Option<f64>) {
    let done = true;
    look(c, Input::Border { side, to, done });
}

/// Texts and their room: left, top, width, height.
fn texts(c: &Client) -> Vec<(String, (f64, f64, f64, f64))> {
    let draws = c.frame().draws.into_iter();
    let one = |d| match d {
        Draw::Text {
            x, y, text, size, ..
        } => {
            let wide = style::letters_width(&text, size);
            Some((text, (x, y, wide, f64::from(size))))
        }
        _ => None,
    };
    draws.filter_map(one).collect()
}

fn meet(a: (f64, f64, f64, f64), b: (f64, f64, f64, f64)) -> bool {
    a.0 < b.0 + b.2 && b.0 < a.0 + a.2 && a.1 < b.1 + b.3 && b.1 < a.1 + a.3
}

/// Everything in the bars has its place at this size: no text on another, none over the edge.
fn sound(c: &Client, what: &str) {
    let end = chrome::MENU_H + c.band();
    let all = texts(c);
    // Beside it the column has lines at the same height.
    let band: Vec<_> = (all.iter())
        .filter(|(_, r)| r.1 >= chrome::MENU_H && r.1 < end && r.0 < c.band_end())
        .collect();
    assert!(band.len() >= 5, "{what}: {band:?}");
    for (i, (s, r)) in band.iter().enumerate() {
        assert!(r.1 + r.3 <= end - 4., "{what}: {s} at {r:?} of {end}");
        assert!(r.0 + r.2 <= c.band_end() - 8., "{what}: {s} at {r:?}");
        for (t, q) in &band[i + 1..] {
            assert!(!meet(*r, *q), "{what}: {s} {r:?} on {t} {q:?}");
        }
    }
    let buttons = c.buttons();
    let (mx, my, mw, mh) = c.map_rect();
    assert!(mw >= MAP_LEAST && mh >= 200., "{what}: {mw} {mh}");
    let map = (mx, my, mw + BAR, mh + BAR);
    for (i, b) in buttons.iter().enumerate() {
        let r = (b.x, b.y, b.w, b.h);
        assert!(!meet(r, map), "{what}: {} on the map", b.label);
        assert!(b.x >= 0. && b.x + b.w <= c.stage_w && b.y + b.h <= 768.);
        for q in &buttons[i + 1..] {
            assert!(!meet(r, (q.x, q.y, q.w, q.h)), "{what}: {}", b.label);
        }
    }
    if let Some((x, w)) = c.side() {
        assert!(x >= mx + mw + BAR && x + w <= c.stage_w, "{what}");
    }
}

#[test]
fn nothing_overlaps_or_is_cut_at_any_size_of_the_bars() {
    let f = Fixture::new();
    let mut c = f.client();
    build_pair(&mut c);
    for stage in [1024., 1228., 1365., 1792.] {
        c.stage_w = stage;
        for listed in [true, false] {
            c.enhancements.hide_events = !listed;
            for band in (60..=290).step_by(10) {
                resize(&mut c, false, Some(f64::from(band) + chrome::MENU_H + 4.));
                let side = [0., 200., 320., 500., 900.][band as usize / 10 % 5];
                resize(&mut c, true, Some(stage - 8. - side));
                for state in 0..3 {
                    c.moving = state == 0;
                    c.advancing = state == 2;
                    sound(&c, &format!("{stage} {listed} {band} {side} {state}"));
                }
            }
        }
    }
}

#[test]
fn a_border_is_dragged_kept_and_put_back() {
    let f = Fixture::new();
    let mut c = f.client();
    start(&mut c);
    let before = c.checkpoint();
    let (top, side) = (c.band(), c.side().unwrap().1);
    let at = c.active_position().unwrap();
    c.center_on(at.0, at.1);
    for (grip, is_side) in [(Grip::Band, false), (Grip::Side, true)] {
        let b = hand(&c).borders[usize::from(is_side)].unwrap();
        let (x, y) = (b.0 + b.2 / 2., b.1 + b.3 / 2.);
        assert_eq!(hand(&c).at(x, y), Some(grip));
        // Only the left button has it.
        assert!(Drag::begin(&hand(&c), false, x, y).is_none());
        let mut d = Drag::begin(&hand(&c), true, x, y).unwrap();
        assert_eq!(d.to(&hand(&c), x + 2., y + 2., true), None);
        for (n, held) in [(20., true), (40., false)] {
            let i = d.to(&hand(&c), x - n, y + n, held).unwrap();
            look(&mut c, i);
            assert!(middle(&c, at), "what was in the middle stays there");
        }
    }
    assert_eq!((c.band(), c.side().unwrap().1), (top + 40., side + 40.));
    assert_eq!(c.checkpoint(), before);
    // The next client begins with them.
    let mut d = f.client();
    start(&mut d);
    assert_eq!((d.band(), d.side().unwrap().1), (top + 40., side + 40.));
    // Never past what is sensible, and back at a double click.
    for y in [-500., 5000.] {
        resize(&mut c, false, Some(y));
        assert!((BAND.0..=BAND.1).contains(&c.band()));
    }
    resize(&mut c, false, None);
    resize(&mut c, true, None);
    assert_eq!((c.band(), c.side().unwrap().1), (top, side));
    // The city window leaves a low bar's lines whole: the bar has its usual size meanwhile.
    resize(&mut c, false, Some(100.));
    assert!(c.band() < chrome::BAND_H);
    founding(&mut c);
    open_city(&mut c);
    assert_eq!(c.band(), chrome::BAND_H);
    assert!(c.frame().hand.is_none());
}

#[test]
fn the_scroll_bars_show_and_choose_the_part_of_the_world() {
    let f = Fixture::new();
    for round in [true, false] {
        let mut c = if round {
            let mut c = f.client();
            start(&mut c);
            c
        } else {
            flat(&f)
        };
        c.zoom_to(1.5, c.anchor());
        let o = c.view().unwrap().observation;
        c.center_on(o.w2 / 2, o.h / 2);
        let was = c.checkpoint();
        for axis in 0..2 {
            let bar = |c: &Client| hand(c).bars[axis].unwrap();
            let b = bar(&c);
            let (start, track) = [(b.place.0, b.place.2), (b.place.1, b.place.3)][axis];
            assert_eq!(b.round, round && axis == 0);
            // Half way through the world its middle is seen.
            let half = b.from + b.long / 2. - start - track / 2.;
            assert!(half.abs() < track * 0.03, "{half}");
            let across = |along: f64| match axis {
                0 => (along, b.place.1 + 5.),
                _ => (b.place.0 + 5., along),
            };
            let grip = [Grip::Across, Grip::Down][axis];
            let (x, y) = across(b.from + 6.);
            assert_eq!(hand(&c).at(x, y), Some(grip));
            // Held at its place the thumb does not jump, and follows the pointer.
            let mut d = Drag::begin(&hand(&c), true, x, y).unwrap();
            for by in [0., 30., -25.] {
                let (x, y) = across(b.from + 6. + by);
                let i = d.to(&hand(&c), x, y, true).unwrap();
                look(&mut c, i);
                assert!((bar(&c).from - b.from - by).abs() < 1.5, "{axis} {by}");
            }
            // Past the end: round, or it stops.
            let (x, y) = across(start + track + 40.);
            let i = d.to(&hand(&c), x, y, true).unwrap();
            look(&mut c, i);
            let from = bar(&c).from;
            if b.round {
                assert!((from - start - 34.).abs() < 1.5, "{from}");
            } else {
                assert!((from + b.long - start - track).abs() < 1.5, "{from}");
                let room = [hand(&c).across.map(|a| a.0), Some(hand(&c).down.0)][axis];
                assert!(room.unwrap().abs() <= 1., "{room:?}");
            }
            // A press beside the thumb brings its middle there.
            let there = start + track * 0.3;
            let (x, y) = across(there);
            let mut d = Drag::begin(&hand(&c), true, x, y).unwrap();
            let i = d.to(&hand(&c), x, y, false).unwrap();
            look(&mut c, i);
            let b = bar(&c);
            assert!((b.from + b.long / 2. - there).abs() < 1.5);
        }
        assert_eq!(c.checkpoint(), was);
        // The whole world in the window: nothing to drag.
        look(
            &mut c,
            Input::Zoom {
                x: 300.,
                y: 400.,
                by: -16,
            },
        );
        for bar in hand(&c).bars {
            let b = bar.unwrap();
            assert!((b.long - b.place.2.max(b.place.3)).abs() < 1e-6);
        }
    }
}

#[test]
fn the_map_alone_keeps_what_a_player_needs() {
    let f = Fixture::new();
    let mut c = f.client();
    build_pair(&mut c);
    let before = c.checkpoint();
    let small = c.map_rect();
    for stage in [1024., 1365., 1792.] {
        c.stage_w = stage;
        c.moving = true;
        let at = c.active_position().unwrap();
        c.action(Action::Center).unwrap();
        key(&mut c, "Shift+h");
        assert!(c.alone() && middle(&c, at));
        let (x, y, w, h) = c.map_rect();
        assert_eq!((x, y, w), (0., chrome::MENU_H, stage - BAR));
        assert!(h > small.3 + 100.);
        assert!(hand(&c).overview.is_none() && hand(&c).borders == [None, None]);
        let (px, py) = on(&c, at);
        assert_eq!(hand(&c).at(px, py), Some(Grip::Unit));
        let says = |c: &Client, s: &str| texts(c).iter().any(|t| t.0.contains(s));
        c.moving = true;
        assert!(says(&c, "moves"), "the unit that waits");
        c.moving = false;
        assert!(says(&c, "Viewing"));
        let units = std::mem::take(&mut c.enhancements.order_strip);
        for strip in [false, true] {
            c.enhancements.order_strip = strip;
            let all: Vec<_> = texts(&c).into_iter().filter(|t| t.1 .1 >= 738.).collect();
            assert!(all.len() >= 4);
            for (i, (s, r)) in all.iter().enumerate() {
                assert!(r.0 + r.2 <= stage, "{s}");
                assert!(all[i + 1..].iter().all(|q| !meet(*r, q.1)), "{s}");
            }
            for b in c.buttons() {
                let map = c.map_rect();
                assert!(!meet((b.x, b.y, b.w, b.h), map), "{}", b.label);
            }
        }
        c.enhancements.order_strip = units;
        // Dialogs and the city window come and go over it.
        key(&mut c, "?");
        key(&mut c, "Escape");
        open_city(&mut c);
        assert!(!c.alone());
        key(&mut c, "Escape");
        assert!(c.alone());
        button(&mut c, "Bring the Bars Back");
        assert!(!c.alone() && c.side().is_some() == (stage > 0.));
    }
    assert_eq!(c.checkpoint(), before);
    // The end of the turn is there when nothing can move any more.
    key(&mut c, "Shift+h");
    for u in c.ready_units(&c.view().unwrap()) {
        c.action(Action::Unit(u)).unwrap();
        key(&mut c, " ");
    }
    if !c.can_still_move(&c.view().unwrap()) {
        assert!(c.buttons().iter().any(|b| matches!(b.action, Action::End)));
    }
}
