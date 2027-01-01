//! The map moved with the pointer: what a press takes hold of, how far it goes, and that nothing else comes of it.
use super::super::hand::{Drag, Grip, Hand, REACH, SLOP};
use super::*;

pub(super) fn look(c: &mut Client, i: Input) {
    // These have no receipt, so the numbers go on above the others'.
    let id = 1_000_000 + c.revision;
    c.input(c.revision, id, i).unwrap();
}

fn pan(c: &mut Client, dx: f64, dy: f64) {
    let held = false;
    look(c, Input::Pan { dx, dy, held });
}

pub(super) fn hand(c: &Client) -> Hand {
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

pub(super) fn flat(f: &Fixture) -> Client {
    let mut c = f.client();
    button(&mut c, "New game");
    c.wizard.as_mut().unwrap().chosen.features[1] = true;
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
    let (x, y, w, h) = hand(&c).overview.unwrap();
    assert_eq!(at(&c, (x + 1., y + 1.)), Some(Grip::Overview));
    assert_eq!(at(&c, (x + w / 2., y + h / 2.)), Some(Grip::Overview));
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
        c.center_on(o.w2 / 2, o.h / 2);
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
    let (x, y, w, h) = hand(&c).overview.unwrap();
    let (cx, cy, r) = (x + w / 2., y + h / 2., h / 2.);
    let mut drag = Drag::begin(&hand(&c), true, cx, cy).unwrap();
    let mut rows = Vec::new();
    for step in 1..=8 {
        // On beyond the map's edge.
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

/// The stage where a tile's middle is.
pub(super) fn on(c: &Client, at: (u16, u16)) -> (f64, f64) {
    (
        c.pan.0 + f64::from(at.0) * 32. * c.zoom,
        c.pan.1 + f64::from(at.1) * 16. * c.zoom,
    )
}

pub(super) fn middle(c: &Client, at: (u16, u16)) -> bool {
    let (x, y, w, h) = c.map_rect();
    let at = on(c, at);
    (at.0 - x - w / 2.).abs() <= 0.5 && (at.1 - y - h / 2.).abs() <= 0.5
}

#[test]
fn a_click_on_a_far_square_centres_it_and_the_unit_goes_on_waiting() {
    let f = Fixture::new();
    let mut c = f.client();
    start(&mut c);
    let unit = c.active_position().unwrap();
    let far = (unit.0 - 6, unit.1 - 4);
    let (x, y) = on(&c, far);
    let (before, active) = (c.checkpoint(), c.active);
    input(&mut c, Input::Click { x, y });
    assert!(middle(&c, far), "{}", c.status);
    assert!(c.moving && c.active == active && c.checkpoint() == before);
    // C brings back the unit that waits; viewing, the square that is marked.
    key(&mut c, "c");
    assert!(middle(&c, unit));
    key(&mut c, "v");
    let (x, y) = on(&c, far);
    let pan = c.pan;
    input(&mut c, Input::Click { x, y });
    assert_eq!(
        (c.pan, c.inspect),
        (pan, Some(far)),
        "viewing, it is marked"
    );
    key(&mut c, "c");
    assert!(middle(&c, far));
    // The keys that zoom keep the middle.
    for k in ["z", "x", "Shift+x", "Ctrl+z", "Ctrl+x", "Shift+z"] {
        key(&mut c, k);
        assert!(middle(&c, far), "{k}");
    }
}

#[test]
fn the_right_button_tells_of_a_square_and_the_middle_one_centres_it() {
    let f = Fixture::new();
    let mut c = f.client();
    build_pair(&mut c);
    let v = c.view().unwrap();
    let city = v.observation.cities[0].clone();
    let there = (city.x, city.y);
    let before = c.checkpoint();
    c.pan.0 += 70.;
    let (x, y) = on(&c, there);
    let (moving, inspect) = (c.moving, c.inspect);
    input(&mut c, Input::MiddleClick { x, y });
    assert!(middle(&c, there) && c.modal.is_none());
    assert_eq!((c.moving, c.inspect), (moving, inspect));
    let (x, y) = on(&c, there);
    input(&mut c, Input::RightClick { x, y });
    assert!(matches!(c.modal, Some(Modal::Square { at }) if at == there));
    assert!(!c.moving && c.inspect == Some(there) && middle(&c, there));
    let words = |c: &Client| {
        let texts = c.frame().draws.into_iter().filter_map(|d| match d {
            Draw::Text { text, .. } => Some(text),
            _ => None,
        });
        texts.collect::<Vec<_>>().join("\n")
    };
    let told = words(&c);
    for wanted in [
        "Athena · size",
        "from Athena",
        " move",
        "no orders",
        "Open city",
    ] {
        assert!(told.contains(wanted), "{wanted}: {told}");
    }
    // Nothing is drawn over a unit's picture and words.
    let draws = c.frame().draws;
    let inside = |i: usize, x: f64, y: f64| {
        let over = |d: &Draw| {
            matches!(d, Draw::Rect { x: a, y: b, w, h, .. } | Draw::Tile { x: a, y: b, w, h, .. }
            if (*a..a + w).contains(&x) && (*b..b + h).contains(&y))
        };
        draws[i + 1..].iter().any(over)
    };
    let mut seen = 0;
    for (i, d) in draws.iter().enumerate() {
        match d {
            Draw::Sprite { x, y, w, h, sprite } if *w == 38. && sprite.starts_with("unit-") => {
                assert!(!inside(i, x + w / 2., y + h / 2.));
                seen += 1;
            }
            Draw::Text { x, y, text, .. } if text.contains("from Athena") => {
                assert!(!inside(i, x + 4., y + 6.), "{text}");
            }
            _ => {}
        }
    }
    assert!(seen >= 2);
    // Every unit there once, with its picture, inside of the box and clear of the marked square.
    let units: Vec<_> = v
        .observation
        .units
        .iter()
        .filter(|u| (u.x, u.y) == there)
        .collect();
    let rows = |c: &Client| {
        let b = c.buttons().into_iter();
        b.filter(|b| matches!(b.action, Action::Unit(_))).count()
    };
    assert!(units.len() >= 2);
    assert_eq!(rows(&c), units.len().min(square::ROWS));
    for wide in [1024., 1365., 1792.] {
        c.stage_w = wide;
        let (bx, by, bw, bh) = c.box_rect().unwrap();
        for b in c.buttons() {
            assert!(b.x >= bx && b.x + b.w <= bx + bw && b.y >= by && b.y + b.h <= by + bh);
        }
        let (mx, my, mw, mh) = c.map_rect();
        assert!(bx + bw <= mx + mw && by >= my && by + bh <= my + mh);
    }
    c.stage_w = 1024.;
    // Another square at once, with nothing on it.
    let (mx, my, ..) = c.map_rect();
    input(
        &mut c,
        Input::RightClick {
            x: mx + 90.,
            y: my + 90.,
        },
    );
    assert!(matches!(c.modal, Some(Modal::Square { at }) if at != there));
    assert_eq!(rows(&c), 0);
    assert!(words(&c).contains("No unit is seen here."));
    // A click beside the box, Enter and Escape put it away and do nothing else.
    for way in 0..3 {
        c.modal = Some(Modal::Square { at: there });
        match way {
            0 => input(
                &mut c,
                Input::Click {
                    x: mx + 20.,
                    y: my + 20.,
                },
            ),
            1 => key(&mut c, "Escape"),
            _ => {
                c.focus_button = rows(&c);
                key(&mut c, "Enter");
            }
        }
        assert!(c.modal.is_none(), "{way}");
        assert_eq!(c.checkpoint(), before);
    }
    c.modal = Some(Modal::Square { at: there });
    let open = c.buttons().into_iter().find(|b| b.label == "Open city");
    let open = open.unwrap();
    input(
        &mut c,
        Input::Click {
            x: open.x + 5.,
            y: open.y + 5.,
        },
    );
    assert!(c.city_open && c.modal.is_none());
    assert_eq!(c.checkpoint(), before);
    // A question that waits is not put away.
    key(&mut c, "Escape");
    c.open(Modal::Quit);
    input(
        &mut c,
        Input::RightClick {
            x: mx + 90.,
            y: my + 90.,
        },
    );
    assert!(matches!(c.modal, Some(Modal::Quit)));
}

#[test]
fn a_larger_window_shows_more_land_at_the_same_size() {
    let f = Fixture::new();
    let mut c = f.client();
    unlisted(&mut c);
    start(&mut c);
    let at = c.active_position().unwrap();
    let show = |c: &mut Client, width, tall| {
        let id = c.receipts.len() as u64 + 1;
        let fullscreen = false;
        let i = Input::Display {
            width,
            fullscreen,
            tall,
        };
        c.input(c.revision, id, i).unwrap();
    };
    // Tiles across the map's window, and a tile's size on the screen.
    let measure = |c: &Client, tall: f64| {
        let (_, _, w, h) = c.map_rect();
        let on_screen = 64. * c.zoom * (tall / 768.).max(1.);
        (w / (64. * c.zoom), h / (32. * c.zoom), on_screen)
    };
    show(&mut c, 1024, 768.);
    let small = measure(&c, 768.);
    assert_eq!(small.2, 64.);
    for (width, tall) in [(1365, 1080.), (1365, 1440.), (1024, 2160.), (1792, 1080.)] {
        show(&mut c, width, tall);
        let large = measure(&c, tall);
        assert!((large.2 - 64.).abs() < 1e-9);
        assert!(large.1 > small.1 * tall / 768. * 0.99, "{large:?}");
        c.center();
        assert!(middle(&c, at));
        let (x, y) = on(&c, at);
        assert_eq!(hand(&c).at(x, y), Some(Grip::Unit));
        // Ground lies up to the window's edges on all sides where it is known; the levels stay the original's.
        for (k, level) in [
            ("Ctrl+z", 2.),
            ("Ctrl+x", 0.125),
            ("Shift+z", 1.),
            ("z", 1.125),
        ] {
            key(&mut c, k);
            assert!((c.level() - level).abs() < 1e-9, "{k}: {}", c.level());
        }
        key(&mut c, "Shift+z");
    }
    // A small window is not worse off than before.
    show(&mut c, 1024, 500.);
    assert_eq!((c.zoom, c.level()), (1., 1.));
}

#[test]
fn the_map_stays_while_the_next_unit_stands_well_inside_of_it() {
    let f = Fixture::new();
    let mut c = f.client();
    build_pair(&mut c);
    let ready = c.ready_units(&c.view().unwrap());
    let (a, b) = (ready[0], ready[1]);
    c.action(Action::Unit(a)).unwrap();
    pan(&mut c, 60., 40.);
    let before = c.pan;
    c.schedule_unit(Some(b), true);
    assert!(c.moving);
    assert_eq!(c.pan, before);
    // Beyond the edge, or close to it, the map goes there.
    let (mx, _, _, _) = c.map_rect();
    let at = c.active_position().unwrap();
    let dx = mx + 10. - on(&c, at).0;
    c.pan.0 += dx;
    c.schedule_unit(Some(a), true);
    let at = c.active_position().unwrap();
    assert!(middle(&c, at));
}

#[test]
fn a_drag_is_never_a_click_on_the_map() {
    use super::super::hand::{release, Release};
    let f = Fixture::new();
    let mut c = f.client();
    start(&mut c);
    let h = hand(&c);
    let u = on(&c, c.active_position().unwrap());
    let r = |unit, from, to| release(Some(&h), unit, from, to);
    assert_eq!(r(true, u, (u.0 + 3., u.1)), Release::Still);
    assert_eq!(r(true, u, (u.0 + 64., u.1)), Release::GoTo);
    assert_eq!(r(true, u, (u.0, 5.)), Release::Nothing, "on the menu bar");
    assert_eq!(r(false, (300., 5.), u), Release::Nothing, "from it");
    assert_eq!(r(false, (300., 5.), (320., 5.)), Release::Still);
    assert_eq!(release(None, false, u, (9., 9.)), Release::Still);
}
