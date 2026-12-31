//! The map moved with the pointer: what a press takes hold of, how far it goes, and that nothing else comes of it.
use super::super::hand::{Drag, Grip, Hand, REACH, SLOP};
use super::*;

fn look(c: &mut Client, i: Input) {
    // These have no receipt, so the numbers go on above the others'.
    let id = 1_000_000 + c.revision;
    c.input(c.revision, id, i).unwrap();
}

fn pan(c: &mut Client, dx: f64, dy: f64) {
    let held = false;
    look(c, Input::Pan { dx, dy, held });
}

fn hand(c: &Client) -> Hand {
    c.frame().hand.expect("the map is on the screen")
}

/// A place of the map under the pointer, in tiles and their parts.
fn under(c: &Client, (x, y): (f64, f64)) -> (f64, f64) {
    (
        (x - c.pan.0) / (32. * c.zoom),
        (y - c.pan.1) / (16. * c.zoom),
    )
}

fn near(a: (f64, f64), b: (f64, f64)) -> bool {
    (a.0 - b.0).abs() < 0.05 && (a.1 - b.1).abs() < 0.05
}

/// A free place of the map, away from the selected unit in its middle.
fn free(c: &Client) -> (f64, f64) {
    let (x, y, _, h) = c.map_rect();
    (x + 60., y + h - 60.)
}

/// Large, and with its middle in the middle, so that there is room on all sides.
fn roomy(c: &mut Client) {
    let o = c.view().unwrap().observation;
    c.zoom = ZOOM_MAX_IN;
    c.center_on(o.w2 / 2, o.h / 2);
}

/// All that a drag must leave as it is.
fn state(c: &Client) -> impl PartialEq + std::fmt::Debug {
    (
        c.checkpoint(),
        c.active,
        c.inspect,
        c.moving,
        c.modal.is_some(),
        c.status.clone(),
        c.receipts.len(),
    )
}

fn flat(f: &Fixture) -> Client {
    let mut c = f.client();
    button(&mut c, "New game");
    c.wizard.as_mut().unwrap().features[1] = true;
    for _ in 0..20 {
        if c.wizard.is_some() {
            key(&mut c, "Enter");
        }
    }
    research(&mut c);
    assert!(!c.view().unwrap().observation.wraps, "{}", c.status);
    c
}

#[test]
fn a_press_takes_hold_of_the_map_the_unit_or_the_overview() {
    let f = Fixture::new();
    let mut c = f.client();
    start(&mut c);
    let unit = c.active_position().unwrap();
    let on = |c: &Client| {
        let (x, y) = (f64::from(unit.0) * 32., f64::from(unit.1) * 16.);
        (c.pan.0 + x * c.zoom, c.pan.1 + y * c.zoom)
    };
    let at = |c: &Client, p: (f64, f64)| hand(c).at(p.0, p.1);
    let left = |c: &Client, p: (f64, f64)| Drag::begin(&hand(c), true, p.0, p.1).is_some();
    let other = |c: &Client, p: (f64, f64)| Drag::begin(&hand(c), false, p.0, p.1).is_some();
    for by in [0, -4, -1, 9] {
        look(
            &mut c,
            Input::Zoom {
                x: 380.,
                y: 390.,
                by,
            },
        );
        let (x, y) = on(&c);
        assert_eq!(at(&c, (x, y)), Some(Grip::Unit), "{}", c.zoom);
        assert_eq!(at(&c, (x + 30. * c.zoom, y)), Some(Grip::Unit));
        assert_eq!(at(&c, (x + 40. * c.zoom, y)), Some(Grip::Map));
        assert!(!left(&c, (x, y)) && other(&c, (x, y)));
    }
    let place = free(&c);
    assert_eq!(at(&c, place), Some(Grip::Map));
    assert!(left(&c, place) && other(&c, place));
    let (cx, cy, r) = hand(&c).overview.unwrap();
    assert_eq!(at(&c, (cx + r / 2., cy)), Some(Grip::Overview));
    for b in c.buttons() {
        assert_eq!(at(&c, (b.x + 2., b.y + 2.)), None, "{}", b.label);
    }
    // Where a drag would send nothing, the unit is a place of the map like any other.
    c.options.mouse_move = false;
    assert_eq!(at(&c, on(&c)), Some(Grip::Map));
    c.options.mouse_move = true;
    c.moving = false;
    assert_eq!(at(&c, on(&c)), Some(Grip::Map), "Viewing Pieces");
    c.moving = true;
    c.goto_pick = c.active;
    assert_eq!(at(&c, on(&c)), Some(Grip::Map), "a place is looked for");
    c.goto_pick = None;
    // Not under an open menu, nor under a city.
    c.menu = Some(0);
    assert!(c.frame().hand.is_none());
    c.menu = None;
    founding(&mut c);
    c.modal = None;
    c.city_open = true;
    assert!(c.frame().hand.is_none());
    let before = c.pan;
    pan(&mut c, 50., 50.);
    assert_eq!(c.pan, before);
}

#[test]
fn a_drag_moves_the_map_and_nothing_else() {
    let f = Fixture::new();
    let mut c = f.client();
    start(&mut c);
    roomy(&mut c);
    let (from, to) = (free(&c), (420., 300.));
    let (was, tile) = (state(&c), under(&c, from));
    let mut drag = Drag::begin(&hand(&c), true, from.0, from.1).unwrap();
    // The hand trembles.
    let h = hand(&c);
    for (dx, dy) in [(3., 0.), (-2., 3.), (0., SLOP)] {
        assert_eq!(drag.to(&h, from.0 + dx, from.1 + dy, true), None);
    }
    for step in 1..=10 {
        let part = f64::from(step) / 10.;
        let at = (
            from.0 + (to.0 - from.0) * part,
            from.1 + (to.1 - from.1) * part,
        );
        let i = drag.to(&hand(&c), at.0, at.1, step < 10).unwrap();
        look(&mut c, i);
        assert_eq!(c.held(), step < 10);
        // Within half a pixel: pictures lie on whole ones.
        assert!(near(under(&c, at), tile), "{step}");
    }
    assert_eq!(state(&c), was);
    // Back where it was, though it trembles no longer.
    let i = drag.to(&hand(&c), from.0, from.1, false).unwrap();
    look(&mut c, i);
    assert!(near(under(&c, from), tile));
    // Neither is it a click on the way to a double click.
    founding(&mut c);
    let city = c.view().unwrap().observation.cities[0].clone();
    c.center_on(city.x, city.y);
    let (x, y) = c.anchor();
    input(&mut c, Input::Click { x, y });
    assert!(c.frame().city_click.is_some());
    pan(&mut c, 40., 0.);
    assert!(c.frame().city_click.is_none());
}

#[test]
fn these_inputs_are_taken_at_any_revision_once_each_and_make_no_scene() {
    let f = Fixture::new();
    let mut c = f.client();
    start(&mut c);
    let (before, scene) = (c.pan, hand(&c).scene);
    let i = Input::Pan {
        dx: 40.,
        dy: 0.,
        held: true,
    };
    c.input(0, 77, i.clone()).unwrap();
    c.input(0, 77, i).unwrap();
    assert_eq!(c.pan, (before.0 + 40., before.1));
    assert_eq!(hand(&c).moved, (40., 0.));
    assert_eq!(hand(&c).scene, scene);
    // Left held by a page that is gone: the next hand on the game lets go.
    key(&mut c, "v");
    assert!(!c.held() && hand(&c).scene > scene);
    for bad in [f64::NAN, f64::INFINITY] {
        let i = Input::Pan {
            dx: bad,
            dy: 0.,
            held: false,
        };
        assert!(c.input(c.revision, 78, i).is_err());
    }
    assert!(c.pan.0.is_finite());
}

#[test]
fn a_round_world_goes_round_and_ends_at_its_poles() {
    let f = Fixture::new();
    let mut c = f.client();
    start(&mut c);
    unlisted(&mut c);
    let o = c.view().unwrap().observation;
    assert!(o.wraps && hand(&c).across.is_none());
    let units = |c: &Client| -> Vec<(i64, i64)> {
        let draws = c.frame().draws.into_iter();
        let at = draws.filter_map(|d| match d {
            Draw::UnitSprite { x, y, .. } => Some((x.round() as i64, y.round() as i64)),
            _ => None,
        });
        at.collect()
    };
    for by in [0, -5, 13] {
        look(
            &mut c,
            Input::Zoom {
                x: 380.,
                y: 390.,
                by,
            },
        );
        c.center();
        let width = f64::from(o.w2) * 32. * c.zoom;
        let was = units(&c);
        assert!(!was.is_empty());
        for way in [1., -1.] {
            // Three times round, in uneven steps.
            for _ in 0..30 {
                pan(&mut c, way * width / 10., 0.);
            }
            assert_eq!(units(&c), was, "{way} at {}", c.zoom);
        }
        // Far up and far down the world stays in the window, or fills it.
        let (_, my, _, mh) = c.map_rect();
        for way in [1., -1.] {
            pan(&mut c, 0., way * 1e5);
            let top = c.pan.1 - 16. * c.zoom;
            let bottom = c.pan.1 + f64::from(o.h) * 16. * c.zoom;
            let fits = bottom - top <= mh;
            assert!(if fits { top >= my - 1. } else { top <= my + 1. });
            assert!(if fits {
                bottom <= my + mh + 17. * c.zoom
            } else {
                bottom >= my + mh - 1.
            });
            let room = hand(&c).down;
            let at_end = if way > 0. { room.1 } else { room.0 };
            assert!(at_end.abs() <= 1., "{room:?}");
        }
    }
    // Small enough to fit whole it turns in its place.
    look(
        &mut c,
        Input::Zoom {
            x: 380.,
            y: 390.,
            by: -16,
        },
    );
    let (left, width) = hand(&c).whole.unwrap();
    assert!((width - f64::from(o.w2) * 4.).abs() < 1e-9 && left > c.map_rect().0);
}

#[test]
fn a_flat_world_stops_at_its_edges() {
    let f = Fixture::new();
    let mut c = flat(&f);
    let o = c.view().unwrap().observation;
    let (mx, _, mw, _) = c.map_rect();
    for by in [0, -2, 6] {
        look(
            &mut c,
            Input::Zoom {
                x: 380.,
                y: 390.,
                by,
            },
        );
        pan(&mut c, 1e5, 0.);
        assert!((c.pan.0 - 32. * c.zoom - mx).abs() <= 1., "{:?}", c.pan);
        pan(&mut c, -1e5, 0.);
        let end = c.pan.0 + f64::from(o.w2) * 32. * c.zoom;
        assert!((end - mx - mw).abs() <= 1., "{end}");
    }
    // A corner that was put in the middle is not pulled away; from there it goes only towards the world.
    c.center_on(0, 0);
    let before = c.pan;
    pan(&mut c, 30., 30.);
    assert_eq!(c.pan, before);
    pan(&mut c, -30., -30.);
    assert_eq!(c.pan, (before.0 - 30., before.1 - 30.));
}

#[test]
fn the_wheel_zooms_where_the_pointer_is() {
    let f = Fixture::new();
    let mut c = f.client();
    start(&mut c);
    let (was, at) = (state(&c), free(&c));
    let tile = under(&c, at);
    for by in [1, 3, -1, -8, 2] {
        let before = c.zoom;
        look(
            &mut c,
            Input::Zoom {
                x: at.0,
                y: at.1,
                by,
            },
        );
        let wanted = (before + 0.125 * f64::from(by)).clamp(ZOOM_MAX_OUT, ZOOM_MAX_IN);
        assert_eq!(c.zoom, wanted);
        let (now, width) = (under(&c, at), f64::from(c.view().unwrap().observation.w2));
        // The same place, or its copy a world further on.
        let round = (now.0 - tile.0).rem_euclid(width);
        assert!(round.min(width - round) < 1e-6 && (now.1 - tile.1).abs() < 1e-6);
    }
    assert_eq!(state(&c), was);
    // Not beside the map.
    let zoom = c.zoom;
    look(
        &mut c,
        Input::Zoom {
            x: 380.,
            y: 40.,
            by: 1,
        },
    );
    assert_eq!(c.zoom, zoom);
    // In a box with a list the wheel is the list's, as before; a mere message leaves it to the map.
    key(&mut c, "Ctrl+l");
    assert!(!hand(&c).wheel);
    key(&mut c, "Escape");
    c.open(Modal::Quit);
    assert!(hand(&c).wheel);
}

#[test]
fn a_drag_on_the_overview_takes_the_view_along() {
    let f = Fixture::new();
    let mut c = f.client();
    start(&mut c);
    roomy(&mut c);
    let was = state(&c);
    let (cx, cy, r) = hand(&c).overview.unwrap();
    let mut drag = Drag::begin(&hand(&c), true, cx, cy).unwrap();
    let mut rows = Vec::new();
    for step in 1..=8 {
        // On beyond the disc's edge.
        let y = cy + r * f64::from(step) / 4.;
        let i = drag.to(&hand(&c), cx, y, true).unwrap();
        assert!(matches!(i, Input::Overview { .. }));
        look(&mut c, i);
        rows.push(under(&c, c.anchor()).1);
    }
    assert!(rows[0] < rows[1] && rows.is_sorted(), "{rows:?}");
    assert_eq!(rows[4], rows[7], "it stops at the pole");
    assert!(hand(&c).down.0.abs() <= 1.);
    assert_eq!(state(&c), was);
}

#[test]
fn the_map_moves_while_a_choice_waits() {
    let f = Fixture::new();
    let mut c = f.client();
    button(&mut c, "Start game");
    assert!(matches!(c.modal, Some(Modal::Research)));
    roomy(&mut c);
    for wide in [1024., 1365., 1792.] {
        c.stage_w = wide;
        let h = hand(&c);
        let (was, pan_was) = (state(&c), c.pan);
        // Under the box there is nothing to take hold of, on all sides of it there is.
        let (x, y, w, _) = c.box_rect().unwrap();
        assert_eq!(h.at(x + w / 2., y + 200.), None);
        assert_eq!(h.at(x + 5., y + 200.), None);
        assert_eq!(h.at(x - 5., y + 200.), Some(Grip::Map));
        assert!(h.unit.is_empty() && h.overview.is_none());
        pan(&mut c, 25., 10.);
        assert_ne!(c.pan, pan_was);
        assert_eq!(state(&c), was);
    }
    // And in inspection, after Escape.
    key(&mut c, "Escape");
    assert!(c.modal.is_none() && c.view().unwrap().decision.is_some());
    let before = c.pan;
    pan(&mut c, 25., 10.);
    assert_eq!(c.pan, (before.0 + 25., before.1 + 10.));
}

#[test]
fn what_moves_with_the_map_is_marked_and_reaches_beyond_while_it_is_held() {
    let f = Fixture::new();
    let mut c = f.client();
    start(&mut c);
    let marked = |c: &Client| {
        let draws = c.frame().draws;
        let find = |end: bool| {
            let mark = |d: &&Draw| match d {
                Draw::Map { .. } => !end,
                Draw::MapEnd => end,
                _ => false,
            };
            assert_eq!(draws.iter().filter(mark).count(), 1);
            draws.iter().position(|d| mark(&d)).unwrap()
        };
        let inside = find(false)..find(true);
        for (i, d) in draws.iter().enumerate() {
            let unit = matches!(d, Draw::UnitSprite { .. } | Draw::Cursor { .. });
            assert!(!unit || inside.contains(&i), "{i} {inside:?}");
        }
        inside.len()
    };
    // The unit stands just beyond the window's edge.
    let at = c.active_position().unwrap();
    let (mx, ..) = c.map_rect();
    c.pan.0 = mx - 150. - f64::from(at.0) * 32.;
    let away = marked(&c);
    let i = |held| Input::Pan {
        dx: 0.,
        dy: 0.,
        held,
    };
    look(&mut c, i(true));
    assert_eq!(marked(&c), away, "the desktop draws each picture anew");
    c.draw_beyond();
    assert!(marked(&c) > away);
    look(&mut c, i(false));
    assert_eq!(marked(&c), away);
}

#[test]
fn the_page_has_the_same_measures() {
    let script = include_str!("../play.js");
    assert!(script.contains(&format!("const HAND_SLOP = {SLOP},")));
    assert!(script.contains(&format!("const HAND_REACH = {REACH};")));
}

/// Midgard's second world, under its own sky.
#[test]
fn every_map_of_a_game_on_several_moves() {
    let f = Fixture::new();
    let Some(mut c) = maps::midgard(f.saves(), 1) else {
        return;
    };
    for map in 0..c.maps() {
        assert_eq!(c.map_shown, map);
        let (before, was) = (c.pan, state(&c));
        pan(&mut c, 33., 0.);
        assert_eq!(c.pan.0.round(), before.0.round() + 33., "map {map}");
        assert_eq!(state(&c), was);
        assert_eq!(c.map_shown, map);
        c.action(Action::NextMap).unwrap();
    }
}
