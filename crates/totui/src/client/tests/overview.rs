//! The map of the whole known world: what of it is drawn and what is not, where a click lands, and its place.
use super::super::hand::{Drag, Grip};
use super::super::overview::WAR;
use super::super::overview::{Chart, Key, Mark, EDGE, GAP, GROUND, MARKS, ROW, TOP};
use super::hand::{flat, hand, look};
use super::*;
use engine::player::{CityView, TileView, UnitView};
use std::collections::BTreeSet;

type Dot = (f64, f64, f64, f64, String, bool);

/// Device pixels to one of the stage that windows have: 1366x768, 2000x1170, a dense display, a small window.
const SHARP: [f64; 5] = [1., 1170. / 768., 1.25, 2., 0.8];

fn city(index: usize, owner: u8, (x, y): (u16, u16)) -> CityView {
    CityView {
        index,
        name: format!("City {index}"),
        owner,
        x,
        y,
        size: 3,
        building: None,
        shield_box: None,
        output: None,
    }
}

fn unit(index: usize, kind: usize, owner: u8, (x, y): (u16, u16)) -> UnitView {
    UnitView {
        index,
        type_id: kind as u8,
        owner,
        x,
        y,
        moves_left: 0,
        veteran: false,
    }
}

/// A world all known, without anybody in it.
fn bare(c: &Client) -> HumanView {
    let mut v = c.view().unwrap();
    let o = &mut v.observation;
    o.cities.clear();
    o.units.clear();
    o.city_economy.clear();
    v.objectives.clear();
    let ground = |i: usize| TileView {
        terrain: (i % 11) as u8,
        river: false,
        special: false,
        road: i.is_multiple_of(3),
        rail: i.is_multiple_of(7),
    };
    o.seen = (0..o.seen.len()).map(|i| Some(ground(i))).collect();
    v
}

/// The fixture's map with the person's own unit out of hand.
fn wide(f: &Fixture) -> Client {
    let mut c = f.client();
    start(&mut c);
    c.stage_w = 1365.;
    c.active = None;
    c
}

fn dots(draws: &[Draw]) -> Vec<Dot> {
    let one = |d: &Draw| match d {
        Draw::Dot {
            x,
            y,
            w,
            h,
            color,
            blink,
        } => Some((*x, *y, *w, *h, color.clone(), *blink)),
        _ => None,
    };
    draws.iter().filter_map(one).collect()
}

fn marks(c: &Client, v: &HumanView, chart: &Chart) -> Vec<Dot> {
    let mut draws = Vec::new();
    c.chart_marks(&mut draws, v, chart);
    dots(&draws)
}

fn of_color<'a>(all: &'a [Dot], color: &str) -> Vec<&'a Dot> {
    all.iter().filter(|d| d.4 == color).collect()
}

fn only(c: &mut Client, marks: &[Mark]) {
    for m in MARKS {
        if c.overview_shows(m) != marks.contains(&m) {
            c.action(Action::Overview(Key::Show(m))).unwrap();
        }
        assert_eq!(c.overview_shows(m), marks.contains(&m));
    }
}

/// The square in the middle of the main map.
fn centre(c: &Client) -> (u16, u16) {
    let v = c.view().unwrap();
    let (x, y) = c.anchor();
    let u = (x - c.pan.0) / (32. * c.zoom);
    let row = ((y - c.pan.1) / (16. * c.zoom)).round();
    let wide = f64::from(v.observation.w2);
    let u = if v.observation.wraps {
        u.rem_euclid(wide)
    } else {
        u
    };
    (u.round() as u16 % v.observation.w2, row as u16)
}

/// A kind of unit that walks, flies or swims.
fn kind(c: &Client, domain: u8) -> usize {
    let rules = &c.loaded.as_ref().unwrap().resources.rules;
    let mut all = 0..rules.unit_names().len();
    all.find(|&i| rules.unit_domain(i) == Some(domain)).unwrap()
}

#[test]
fn a_city_is_one_square_in_its_owners_colour() {
    let f = Fixture::new();
    let mut c = wide(&f);
    let mut v = bare(&c);
    let places = [(6, 4), (11, 7), (20, 10), (31, 15)];
    v.observation.cities = (0..4).map(|i| city(i, i as u8 + 1, places[i])).collect();
    only(&mut c, &[Mark::Towns]);
    for sharp in SHARP {
        c.stage_pixels = sharp;
        let chart = c.small_chart(&v).unwrap();
        let all = marks(&c, &v, &chart);
        for (i, at) in places.iter().enumerate() {
            let own = of_color(&all, chrome::civ_color(i as u8 + 1));
            let &[d] = own.as_slice() else {
                panic!("{sharp}: {own:?}")
            };
            let [l, t, r, b] = chart.pixels(at.0, at.1).unwrap();
            let (w, h) = (r - l, b - t);
            // One square, or the least that can be seen.
            let least = if chart.scale >= 1.5 { 3. } else { 2. };
            assert!((d.2 * sharp - w.max(least)).abs() < 1e-6, "{sharp}: {d:?}");
            assert!((d.3 * sharp - h.max(least)).abs() < 1e-6, "{sharp}: {d:?}");
            let over = |at: f64, from: f64, to: f64| at > from - 2. && at < to + 2.;
            assert!(over(d.0 * sharp, l, r) && over(d.1 * sharp, t, b));
        }
    }
    // Nothing of them when they are off.
    only(&mut c, &[]);
    let chart = c.small_chart(&v).unwrap();
    let all = marks(&c, &v, &chart);
    assert!((1..5).all(|i| of_color(&all, chrome::civ_color(i)).is_empty()));
}

#[test]
fn squares_lie_on_whole_pixels_beside_each_other() {
    let f = Fixture::new();
    for round in [true, false] {
        let mut c = if round { wide(&f) } else { flat(&f) };
        c.stage_w = 1365.;
        let v = bare(&c);
        let o = &v.observation;
        for sharp in SHARP {
            c.stage_pixels = sharp;
            for scale in 0..6 {
                c.enhancements.overview_scale = scale;
                let chart = c.small_chart(&v).unwrap();
                let mut covered = BTreeSet::new();
                for y in 0..o.h {
                    for x in (y % 2..o.w2).step_by(2) {
                        let Some([l, t, r, b]) = chart.pixels(x, y) else {
                            continue;
                        };
                        assert!([l, t, r, b].iter().all(|v| v.fract() == 0.), "{sharp}");
                        for py in t as i32..b as i32 {
                            for px in l as i32..r as i32 {
                                assert!(covered.insert((px, py)), "{sharp}: {x},{y} twice");
                            }
                        }
                    }
                }
                let (x, y, w, h) = chart.place();
                let device = [x, y, w, h].map(|v| v * sharp);
                assert!(device.iter().all(|v| (v - v.round()).abs() < 1e-6));
                // No seam: all of it, but for the half squares at the ends of every other row.
                let all = (device[2].round() * device[3].round()) as usize;
                let missing = all - covered.len();
                assert!(missing as f64 <= device[3] * (chart.scale + 1.), "{sharp}");
                // The ground's pieces fill the same place.
                let mut draws = Vec::new();
                c.chart_marks(&mut draws, &v, &chart);
                let pieces: Vec<_> = (draws.iter())
                    .filter_map(|d| match d {
                        Draw::Piece {
                            x, y, w, h, from, ..
                        } => Some(((*x, *y, *w, *h), *from)),
                        _ => None,
                    })
                    .collect();
                assert!(pieces.len() == 1 || round && pieces.len() == 2);
                let long: f64 = pieces.iter().map(|p| p.0 .2).sum();
                assert!((long - w).abs() < 1e-6 && (pieces[0].0 .0 - x).abs() < 1e-6);
                let units: u32 = pieces.iter().map(|p| p.1[2]).sum();
                assert_eq!(units as i32, chart.units.0);
                assert!(pieces.iter().all(|p| p.1[3] as i32 == chart.units.1));
            }
        }
    }
}

/// The world's whole width is in sight, and as large as it fits.
#[test]
fn the_whole_world_is_in_the_map() {
    let f = Fixture::new();
    for round in [true, false] {
        let mut c = if round { wide(&f) } else { flat(&f) };
        let v = c.view().unwrap();
        let o = &v.observation;
        for stage in [1024., 1228., 1365., 1792.] {
            c.stage_w = stage;
            let chart = c.small_chart(&v).unwrap();
            assert_eq!(chart.units.1, i32::from(o.h));
            assert_eq!(chart.units.0, i32::from(o.w2) + i32::from(!round));
            let inside = (0..o.h).all(|y| {
                (y % 2..o.w2)
                    .step_by(2)
                    .all(|x| chart.pixels(x, y).is_some())
            });
            assert!(inside);
            let (x, y, w, h) = chart.place();
            let (px, py, pw, ph) = c.overview_rect();
            assert!(x >= px && y >= py && x + w <= px + pw && y + h <= py + ph);
            let shape = c.loaded.as_ref().unwrap().session.map_shape();
            assert_eq!(shape, (o.w2, o.h, o.wraps));
        }
    }
}

/// The ground's picture with these switches, as the adapters get it.
fn picture(c: &Client, v: &HumanView) -> atlas::Sprite {
    let name = c.ground_picture(v);
    assert!(name.starts_with(GROUND));
    c.picture(&name).unwrap().into_owned()
}

#[test]
fn no_switch_shows_what_is_not_known() {
    let f = Fixture::new();
    let mut c = wide(&f);
    let mut v = bare(&c);
    let w2 = usize::from(v.observation.w2);
    // Every other square is not known; cities stand among them.
    for i in (0..v.observation.seen.len()).step_by(2) {
        v.observation.seen[i] = None;
    }
    v.observation.cities = vec![city(0, 2, (8, 6)), city(1, 3, (0, 10))];
    let mut pictures = BTreeSet::new();
    for switches in 0..1u16 << MARKS.len() {
        c.enhancements.overview_marks = switches;
        let sprite = picture(&c, &v);
        pictures.insert(c.ground_picture(&v));
        assert_eq!((sprite.w as usize, sprite.h), (w2, v.observation.h.into()));
        for (i, tile) in v.observation.seen.iter().enumerate() {
            let (x, y) = (i % (w2 / 2) * 2 + i / (w2 / 2) % 2, i / (w2 / 2));
            for half in [x, (x + 1) % w2] {
                let at = 4 * (y * w2 + half);
                let unknown = sprite.rgba[at..at + 3] == style::rgb(style::unknown());
                assert_eq!(unknown, tile.is_none(), "{switches}: {x},{y}");
            }
        }
    }
    // Land, roads and resources each make another one.
    assert_eq!(pictures.len(), 8);
    // In the game itself no mark stands where the civ's view has nothing.
    let v = c.view().unwrap();
    for switches in [0, 2, 127] {
        c.enhancements.overview_marks = switches;
        let chart = c.small_chart(&v).unwrap();
        let of = |owner: u8| {
            let o = &v.observation;
            o.cities.iter().any(|t| t.owner == owner) || o.units.iter().any(|u| u.owner == owner)
        };
        let all = marks(&c, &v, &chart);
        for civ in (1..8).filter(|&civ| !of(civ)) {
            assert!(of_color(&all, chrome::civ_color(civ)).is_empty(), "{civ}");
        }
    }
}

#[test]
fn the_ground_is_drawn_anew_only_when_it_changes() {
    let f = Fixture::new();
    let mut c = wide(&f);
    let mut v = bare(&c);
    let first = c.ground_picture(&v);
    c.pan.0 += 300.;
    c.zoom = 0.5;
    v.observation.units.push(unit(0, 0, 1, (4, 4)));
    assert_eq!(c.ground_picture(&v), first);
    // A road is none of its business until roads are on.
    v.observation.seen[5].as_mut().unwrap().road ^= true;
    v.observation.seen[5].as_mut().unwrap().rail = false;
    assert_eq!(c.ground_picture(&v), first);
    v.observation.seen[5] = None;
    let second = c.ground_picture(&v);
    assert_ne!(second, first);
    // The one before is still there for a page that asks late.
    assert!(c.picture(&first).is_some() && c.picture(&second).is_some());
    assert!(c.picture("overview-ground-0").is_none());
    assert!(c.picture("overview-symbol-nothing-20-ffffff").is_none());
}

#[test]
fn units_are_there_when_asked_for_and_never_larger_than_a_city() {
    let f = Fixture::new();
    // The fixture's rules have neither ships nor aircraft.
    let rules = f.0.join("Rules.txt");
    let mut text = fs::read_to_string(&rules).unwrap();
    for (name, domain) in [("Unit 3", 1), ("Unit 4", 2)] {
        let (old, new) = (
            format!("{name}, nil, 0,"),
            format!("{name}, nil, {domain},"),
        );
        assert!(text.contains(&old));
        text = text.replace(&old, &new);
    }
    fs::write(&rules, text).unwrap();
    let mut c = wide(&f);
    let mut v = bare(&c);
    let kinds = [0, 1, 2].map(|d| kind(&c, d));
    let own = v.observation.civ;
    let (friend, foe) = (if own == 5 { 6 } else { 5 }, 0);
    let o = &mut v.observation;
    o.units = vec![
        unit(0, kinds[0], friend, (4, 4)),
        unit(1, kinds[1], friend, (12, 6)),
        unit(2, kinds[2], friend, (20, 8)),
        // Two on one square, one at war with everybody.
        unit(3, kinds[0], friend, (28, 10)),
        unit(4, kinds[0], foe, (28, 10)),
    ];
    for sharp in [1., 2.] {
        c.stage_pixels = sharp;
        let chart = c.small_chart(&v).unwrap();
        // Whose middle lies in this square.
        let there = |c: &Client, (x, y): (u16, u16)| {
            let [l, t, r, b] = chart.pixels(x, y).unwrap().map(|v| v / sharp);
            let all = marks(c, &v, &chart).into_iter();
            let inside = |d: &Dot| {
                let (x, y) = (d.0 + d.2 / 2., d.1 + d.3 / 2.);
                l <= x && x <= r && t - 1. <= y && y <= b + 1.
            };
            let all = all
                .filter(inside)
                .filter(|d| d.4 != style::white() || d.2 < 10.);
            all.collect::<Vec<_>>()
        };
        only(&mut c, &[]);
        for u in &v.observation.units {
            assert!(there(&c, (u.x, u.y)).is_empty(), "nothing is asked for");
        }
        only(&mut c, &[Mark::Troops]);
        assert!(!there(&c, (4, 4)).is_empty() && there(&c, (12, 6)).is_empty());
        assert!(there(&c, (20, 8)).is_empty());
        only(&mut c, &[Mark::Fleets]);
        assert!(there(&c, (4, 4)).is_empty());
        assert!(!there(&c, (12, 6)).is_empty() && !there(&c, (20, 8)).is_empty());
        only(&mut c, &[Mark::Fleets, Mark::Troops]);
        for at in [(4, 4), (12, 6), (20, 8)] {
            let own = there(&c, at);
            let own = of_color(&own, chrome::civ_color(friend));
            assert!(!own.is_empty());
            let [l, t, r, b] = chart.pixels(at.0, at.1).unwrap();
            let (wide, high) = ((r - l).max(3.) / sharp, (b - t).max(3.) / sharp);
            assert!(own.iter().all(|d| d.2 <= wide + 1e-6 && d.3 <= high + 1e-6));
            assert!(of_color(&there(&c, at), WAR).is_empty(), "no war with them");
        }
        // One mark, that of the enemy, in its ring.
        let both = there(&c, (28, 10));
        assert!(of_color(&both, chrome::civ_color(friend)).is_empty());
        assert_eq!(of_color(&both, chrome::civ_color(foe)).len(), 1);
        assert_eq!(of_color(&both, WAR).len(), 1);
    }
}

#[test]
fn the_unit_in_hand_blinks_whatever_is_off() {
    let f = Fixture::new();
    let mut c = f.client();
    start(&mut c);
    for stage in [1024., 1365.] {
        c.stage_w = stage;
        only(&mut c, &[]);
        let v = c.view().unwrap();
        let chart = c.small_chart(&v).unwrap();
        let blinks = |c: &Client| {
            let all = marks(c, &v, &chart);
            all.into_iter().filter(|d| d.5).collect::<Vec<_>>()
        };
        let all = blinks(&c);
        assert_eq!(of_color(&all, style::white()).len(), 1);
        assert_eq!(of_color(&all, EDGE).len(), 1);
        let active = c.active.take();
        assert!(blinks(&c).is_empty());
        c.active = active;
    }
}

#[test]
fn what_counts_and_the_capital_stand_out() {
    let f = Fixture::new();
    let mut c = wide(&f);
    c.stage_pixels = 2.;
    let mut v = bare(&c);
    v.observation.cities = vec![city(0, 2, (8, 6)), city(1, 2, (20, 10))];
    only(&mut c, &[Mark::Towns, Mark::Goals]);
    let keys = |c: &Client, v: &HumanView| {
        let keys = c.overview_buttons(v).into_iter().map(|b| b.action);
        keys.filter(|a| matches!(a, Action::Overview(Key::Show(Mark::Goals))))
            .count()
    };
    let chart = c.small_chart(&v).unwrap();
    assert!(of_color(&marks(&c, &v, &chart), style::goal()).is_empty());
    assert_eq!(keys(&c, &v), 0, "no switch where nothing counts");
    v.objectives = vec![engine::victory::CityObjective {
        city: 1,
        worth: 1,
        wonders: 0,
    }];
    assert_eq!(keys(&c, &v), 1);
    let all = marks(&c, &v, &chart);
    let goal = of_color(&all, style::goal());
    assert_eq!(goal.len(), 1);
    let [l, _, r, _] = chart.pixels(20, 10).unwrap();
    assert!(goal[0].0 * 2. < l && (goal[0].0 + goal[0].2) * 2. > r);
    // It is there also where the other cities are not.
    only(&mut c, &[Mark::Goals]);
    let all = marks(&c, &v, &chart);
    assert_eq!(of_color(&all, chrome::civ_color(2)).len(), 1);
    // The own capital is a little larger than another city.
    let mut c = f.client();
    start(&mut c);
    only(&mut c, &[Mark::Towns]);
    founding(&mut c);
    c.active = None;
    c.stage_w = 1365.;
    c.stage_pixels = 2.;
    c.modal = None;
    let mut v = c.view().unwrap();
    let first = v.observation.cities[0].clone();
    let chart = c.small_chart(&v).unwrap();
    let size = |c: &Client, v: &HumanView| {
        let all = marks(c, v, &chart);
        of_color(&all, chrome::civ_color(first.owner))[0].2
    };
    let large = size(&c, &v);
    assert!(v.observation.city_economy[0].buildings[0] & 2 != 0);
    v.observation.city_economy[0].buildings = [0; 5];
    assert!(
        (large - size(&c, &v) - 1.).abs() < 1e-6,
        "two device pixels"
    );
}

#[test]
fn the_outline_is_what_the_main_map_shows() {
    let f = Fixture::new();
    for round in [true, false] {
        let mut c = if round { wide(&f) } else { flat(&f) };
        c.stage_w = 1365.;
        c.stage_pixels = 2.;
        let v = c.view().unwrap();
        let o = &v.observation;
        for zoom in [0.5, 1., 1.5] {
            c.zoom = zoom;
            for at in [(o.w2 / 2, o.h / 2), (2, 2), (o.w2 - 2, o.h - 2)] {
                c.center_on(at.0, at.1);
                c.keep_near();
                let chart = c.small_chart(&v).unwrap();
                let all = c.outline(&chart);
                let (left, right) = all
                    .iter()
                    .fold((f64::MAX, f64::MIN), |a, s| (a.0.min(s[0]), a.1.max(s[2])));
                let (top, bottom) = all
                    .iter()
                    .fold((f64::MAX, f64::MIN), |a, s| (a.0.min(s[1]), a.1.max(s[3])));
                // What the line goes around, in squares, against what the main map has room for.
                let (x, y, w, h) = c.map_rect();
                let (px, py, pw, ph) = chart.place();
                let units = |v: f64| v * chart.scale;
                let first = (x - c.pan.0) / (32. * zoom) + 1. - f64::from(chart.from.0);
                let first = if round {
                    first.rem_euclid(f64::from(o.w2))
                } else {
                    first
                };
                let wide = w / (32. * zoom);
                let (from, to) = (px * 2. + units(first), px * 2. + units(first + wide));
                let whole = (px * 2., (px + pw) * 2.);
                if !round || to <= whole.1 {
                    assert!((left - from.max(whole.0)).abs() <= 1., "{zoom} {at:?}");
                    assert!((right - to.min(whole.1)).abs() <= 1., "{zoom} {at:?}");
                }
                let row = (y - c.pan.1) / (16. * zoom) + 0.5;
                let (from, to) = (row, row + h / (16. * zoom));
                let (from, to) = (py * 2. + units(from), py * 2. + units(to));
                assert!((top - from.max(py * 2.)).abs() <= 1., "{zoom} {at:?}");
                assert!((bottom - to.min((py + ph) * 2.)).abs() <= 1.);
                assert!(all.iter().all(|s| s[2] - s[0] == 1. || s[3] - s[1] == 1.));
            }
        }
    }
}

#[test]
fn a_click_lands_on_the_square_under_it() {
    let f = Fixture::new();
    for round in [true, false] {
        let mut c = if round { wide(&f) } else { flat(&f) };
        c.stage_w = 1365.;
        c.stage_pixels = 2.;
        let o = c.view().unwrap().observation;
        let before = (c.checkpoint(), c.active, c.inspect, c.moving);
        for y in [0, 1, 2, 7, o.h / 2, o.h - 2, o.h - 1] {
            let odd = y % 2;
            for x in [odd, odd + 2, o.w2 / 2 / 2 * 2 + odd, o.w2 - 2 + odd] {
                let v = c.view().unwrap();
                // Its first and its last pixel, and the middle. A round world turns with every click.
                for end in 0..3 {
                    let chart = c.small_chart(&v).unwrap();
                    let [l, t, r, b] = chart.pixels(x, y).unwrap();
                    let (px, py) = [
                        (l + 0.2, t + 0.2),
                        (r - 0.2, b - 0.2),
                        ((l + r) / 2., (t + b) / 2.),
                    ][end];
                    let (px, py) = (px / 2., py / 2.);
                    assert_eq!(chart.square(&o, px, py), (x, y));
                    input(&mut c, Input::Click { x: px, y: py });
                    assert_eq!(centre(&c), (x, y), "{round}");
                }
            }
        }
        assert_eq!(
            (c.checkpoint(), c.active, c.inspect, c.moving),
            before,
            "nobody has got an order"
        );
    }
}

#[test]
fn a_round_world_has_the_view_in_its_middle() {
    let f = Fixture::new();
    let mut c = wide(&f);
    let o = c.view().unwrap().observation;
    assert!(o.wraps);
    for x in (0..o.w2).step_by(6) {
        c.center_on(x, 10);
        c.keep_near();
        let v = c.view().unwrap();
        let chart = c.small_chart(&v).unwrap();
        let (px, _, pw, _) = chart.place();
        let [l, _, r, _] = chart.pixels(x, 10).unwrap();
        assert!(((l + r) / 2. - (px + pw / 2.)).abs() <= 2. * chart.scale);
    }
    // While the hand moves it the map stays as it is, or the place would run away under the pointer.
    c.center_on(0, 10);
    c.keep_near();
    let v = c.view().unwrap();
    let still = c.small_chart(&v).unwrap();
    let (x, y, w, h) = hand(&c).overview.unwrap();
    let mut d = Drag::begin(&hand(&c), true, x + w / 2., y + h / 2.).unwrap();
    for step in 1..6 {
        let to = (x + w / 2. + f64::from(step) * 8., y + h / 2.);
        let i = d.to(&hand(&c), to.0, to.1, step < 5).unwrap();
        look(&mut c, i);
        assert_eq!(c.small_chart(&v).unwrap(), still);
        let (u, _) = still.under(to.0, to.1);
        let seen = (c.anchor().0 - c.pan.0) / (32. * c.zoom) + 1.;
        let wide = f64::from(o.w2);
        let off = (seen - u + wide / 2.).rem_euclid(wide) - wide / 2.;
        assert!(off.abs() < 1.5, "{seen} {u}");
    }
    key(&mut c, "c");
    assert_ne!(c.small_chart(&v).unwrap(), still, "let go");
}

/// Keys of the row lie in the panel, on no other and not on the map.
fn sound(c: &Client, what: &str) {
    let v = c.view().unwrap();
    let (x, y, w, h) = c.overview_rect();
    assert!(
        y >= chrome::MENU_H && x + w <= c.stage_w && y + h < 760.,
        "{what}"
    );
    let keys = c.overview_buttons(&v);
    for (i, k) in keys.iter().enumerate() {
        assert!(k.x >= x && k.x + k.w <= x + w, "{what}: {}", k.label);
        assert!(k.y >= y && k.y + k.h <= y + h, "{what}: {}", k.label);
        assert!(k.w >= 15. && k.h >= 18., "{what}: {} {}", k.label, k.w);
        for q in &keys[i + 1..] {
            assert!(k.x + k.w <= q.x + 1e-6 || q.x + q.w <= k.x + 1e-6, "{what}");
        }
    }
    let Some(rest) = c.column_rest() else { return };
    if c.band_end() < c.stage_w {
        assert_eq!(rest.1, y + h + GAP, "{what}");
        assert_eq!((rest.0, rest.2), (x, w), "{what}");
        assert!(c.band_end() <= x && c.map_rect().0 + c.map_rect().2 <= x);
        // Something is left below it.
        assert!(rest.3 > 150., "{what}: {rest:?}");
    } else {
        assert_eq!(rest.1, c.frame_top(), "{what}");
    }
}

#[test]
fn it_has_its_place_on_every_stage() {
    let f = Fixture::new();
    for round in [true, false] {
        let mut c = if round { f.client() } else { flat(&f) };
        if round {
            start(&mut c);
        }
        for stage in [1024., 1228., 1271., 1272., 1312., 1366., 1792.] {
            c.stage_w = stage;
            for listed in [true, false] {
                c.enhancements.hide_events = !listed;
                for folded in [false, true] {
                    c.enhancements.overview_folded = folded;
                    sound(&c, &format!("{round} {stage} {listed} {folded}"));
                    let v = c.view().unwrap();
                    let column = stage >= chrome::WIDE_MIN;
                    assert_eq!(c.small_chart(&v).is_none(), column && folded);
                    assert_eq!(c.overview_rect().1, TOP);
                    if column && folded {
                        assert!(c.overview_rect().3 <= ROW + 2.);
                        assert!(hand(&c).overview.is_none() && hand(&c).divide.is_none());
                    }
                }
                c.enhancements.overview_folded = false;
            }
        }
        // Not where the map is alone.
        c.action(Action::Alone).unwrap();
        assert!(hand(&c).overview.is_none() && c.column_rest().is_none());
        c.action(Action::Alone).unwrap();
    }
}

#[test]
fn the_line_below_it_is_dragged_and_kept() {
    let f = Fixture::new();
    let mut c = wide(&f);
    let usual = c.overview_rect().3;
    let (x, y, w, h) = hand(&c).divide.unwrap();
    let at = (x + w / 2., y + h / 2.);
    assert_eq!(hand(&c).at(at.0, at.1), Some(Grip::Divide));
    assert!(Drag::begin(&hand(&c), false, at.0, at.1).is_none());
    let mut d = Drag::begin(&hand(&c), true, at.0, at.1).unwrap();
    let before = (c.checkpoint(), c.band(), c.side(), c.pan);
    let i = d.to(&hand(&c), at.0, at.1 - 30., false).unwrap();
    assert!(matches!(i, Input::Divide { done: true, .. }));
    look(&mut c, i);
    let small = c.overview_rect().3;
    assert!((usual - small - 30.).abs() <= 2., "{usual} {small}");
    assert_eq!((c.checkpoint(), c.band(), c.side(), c.pan), before);
    // The next client begins with it.
    let mut d = f.client();
    start(&mut d);
    d.stage_w = 1365.;
    assert_eq!(d.overview_rect().3, small);
    for to in [-500., 5000.] {
        let (to, done) = (Some(to), true);
        look(&mut c, Input::Divide { to, done });
        sound(&c, "at its end");
        let v = c.view().unwrap();
        assert!(c.small_chart(&v).is_some());
    }
    let (to, done) = (None, true);
    look(&mut c, Input::Divide { to, done });
    assert_eq!(c.overview_rect().3, usual);
}

#[test]
fn the_choices_are_kept() {
    let f = Fixture::new();
    let mut c = wide(&f);
    only(&mut c, &[Mark::Troops, Mark::Roads]);
    c.action(Action::Overview(Key::More)).unwrap();
    c.action(Action::Overview(Key::Fold)).unwrap();
    let d = wide(&f);
    for m in MARKS {
        let on = matches!(m, Mark::Troops | Mark::Roads);
        assert_eq!(d.overview_shows(m), on);
    }
    assert_eq!(d.enhancements.overview_scale, 1);
    assert!(d.enhancements.overview_folded);
}

#[test]
fn a_click_on_a_switch_is_none_on_the_map() {
    let f = Fixture::new();
    let mut c = wide(&f);
    let before = (c.checkpoint(), c.pan, c.inspect);
    let v = c.view().unwrap();
    for b in c.overview_buttons(&v) {
        let Action::Overview(what) = b.action else {
            continue;
        };
        let (x, y) = (b.x + b.w / 2., b.y + b.h / 2.);
        let frame = c.frame();
        assert!(tip_at(&frame.tips, x, y).is_some(), "{}: no tip", b.label);
        let was = c.enhancements.clone();
        input(&mut c, Input::Click { x, y });
        match what {
            Key::Large => {
                assert!(matches!(c.modal, Some(Modal::Chart)));
                key(&mut c, "Escape");
            }
            Key::Less => assert_eq!(c.enhancements, was, "it is whole already"),
            _ => assert_ne!(c.enhancements, was),
        }
        assert!(c.modal.is_none());
        assert_eq!((c.checkpoint(), c.pan, c.inspect), before);
        c.enhancements = was;
    }
}

#[test]
fn the_wheel_over_it_enlarges_the_world() {
    let f = Fixture::new();
    let mut c = wide(&f);
    let (x, y, w, h) = hand(&c).overview.unwrap();
    let (x, y) = (x + w / 2., y + h / 2.);
    let scale = |c: &Client| c.small_chart(&c.view().unwrap()).unwrap().scale;
    let (whole, zoom) = (scale(&c), c.zoom);
    let up = Input::Wheel { x, y, delta: -1 };
    input(&mut c, up.clone());
    assert!(scale(&c) > whole);
    for _ in 0..9 {
        input(&mut c, up.clone());
    }
    let v = c.view().unwrap();
    let chart = c.small_chart(&v).unwrap();
    assert!(chart.units.0 < i32::from(v.observation.w2), "a part of it");
    for _ in 0..9 {
        input(&mut c, Input::Wheel { x, y, delta: 1 });
    }
    assert_eq!((scale(&c), c.zoom), (whole, zoom));
}

#[test]
fn the_large_map_opens_shows_names_and_closes() {
    let f = Fixture::new();
    let mut c = f.client();
    start(&mut c);
    founding(&mut c);
    c.modal = None;
    let town = c.view().unwrap().observation.cities[0].clone();
    for stage in [1024., 1365., 1792.] {
        c.stage_w = stage;
        let before = (c.checkpoint(), c.active, c.pan);
        key(&mut c, "Shift+w");
        assert!(matches!(c.modal, Some(Modal::Chart)));
        // It lies over the main map and leaves the rest alone.
        let (x, y, w, h) = c.large_rect();
        let map = c.map_rect();
        assert!(x >= map.0 && y >= map.1 && x + w <= map.0 + map.2 + super::super::bars::BAR);
        assert!(hand(&c).overview.is_none() && hand(&c).at(x + w / 2., y + 20.).is_none());
        let frame = c.frame();
        let named = |d: &Draw| match d {
            Draw::Words { parts, x: at, .. } => parts[0].text == town.name && *at >= x,
            _ => false,
        };
        assert!(frame.draws.iter().any(named), "{stage}: the city's name");
        for b in c.buttons() {
            assert!(b.x >= x && b.x + b.w <= x + w && b.y >= y && b.y + b.h <= y + h);
        }
        let v = c.view().unwrap();
        let chart = c.large_chart(&v).unwrap();
        let [l, t, r, b] = chart.pixels(town.x, town.y).unwrap();
        let tip = tip_at(&frame.tips, (l + r) / 2., (t + b) / 2.).expect("a tip");
        let told = tip.draws.iter().any(
            |d| matches!(d, Draw::Text { text, .. } if text.contains(&town.name) && text.contains("yours")),
        );
        assert!(told);
        key(&mut c, "Shift+w");
        assert!(c.modal.is_none());
        assert_eq!((c.checkpoint(), c.active, c.pan), before);
        key(&mut c, "Shift+w");
        key(&mut c, "Escape");
        assert!(c.modal.is_none() && !c.city_open);
        // A click shows the place and closes; on a switch it does not.
        key(&mut c, "Shift+w");
        let v = c.view().unwrap();
        let switch = c.buttons().into_iter().next().unwrap();
        for _ in 0..2 {
            let (x, y) = (switch.x + 5., switch.y + 5.);
            input(&mut c, Input::Click { x, y });
            assert!(matches!(c.modal, Some(Modal::Chart)));
        }
        // All of the world, for a place nobody has seen.
        key(&mut c, "-");
        let chart = c.large_chart(&v).unwrap();
        let at = (5, 7);
        let [l, t, r, b] = chart.pixels(at.0, at.1).unwrap();
        let (x, y) = ((l + r) / 2., (t + b) / 2.);
        input(&mut c, Input::Click { x, y });
        assert!(c.modal.is_none());
        assert_eq!(centre(&c), at);
        assert_eq!((c.checkpoint(), c.active), (before.0, before.1));
    }
}

#[test]
fn the_large_map_is_enlarged_where_the_pointer_is() {
    let f = Fixture::new();
    for round in [true, false] {
        let mut c = if round { wide(&f) } else { flat(&f) };
        c.stage_w = 1365.;
        let v = c.view().unwrap();
        c.center_on(v.observation.w2 / 2, v.observation.h / 2);
        key(&mut c, "Shift+w");
        let chart = c.large_chart(&v).unwrap();
        let (x, y, w, h) = chart.place();
        let (x, y) = (x + w * 0.6, y + h * 0.45);
        let mut was = chart.under(x, y);
        for _ in 0..3 {
            input(&mut c, Input::Wheel { x, y, delta: -1 });
            let now = c.large_chart(&v).unwrap().under(x, y);
            let wide = f64::from(v.observation.w2);
            let off = (now.0 - was.0 + wide / 2.).rem_euclid(wide) - wide / 2.;
            // Where the world ends the map cannot go on.
            let at = c.large_chart(&v).unwrap();
            let o = &v.observation;
            let free = |from: i32, units: i32, all: u16| from > 0 && from + units < i32::from(all);
            let across = o.wraps || free(at.from.0, at.units.0, o.w2);
            assert!(!across || off.abs() <= 1.5, "{was:?} {now:?}");
            let down = free(at.from.1, at.units.1, o.h);
            assert!(!down || (now.1 - was.1).abs() <= 1.5, "{was:?} {now:?}");
            was = now;
        }
        let chart = c.large_chart(&v).unwrap();
        key(&mut c, "ArrowUp");
        assert!(c.large_chart(&v).unwrap().from.1 < chart.from.1);
    }
}

/// In a crowd of cities some names are left out, and none lies on another or on a city.
#[test]
fn names_have_room_or_are_left_out() {
    let f = Fixture::new();
    let mut c = wide(&f);
    let mut v = bare(&c);
    let places = (0..40).map(|i| (4 + i % 8 * 2, 6 + i / 8 * 2));
    v.observation.cities = (places.enumerate())
        .map(|(i, at)| city(i, 1 + i as u8 % 7, at))
        .collect();
    v.observation.cities.push(city(40, 3, (60, 20)));
    c.open(Modal::Chart);
    let chart = c.large_chart(&v).unwrap();
    let mut draws = Vec::new();
    c.names_draw(&mut draws, &v, &chart);
    let names: Vec<_> = (draws.iter())
        .filter_map(|d| match d {
            Draw::Words {
                x,
                y,
                w,
                size,
                parts,
                ..
            } => Some((
                parts[0].text.clone(),
                [*x, *y, x + w - 2., y + f64::from(*size)],
            )),
            _ => None,
        })
        .collect();
    assert!(names.len() > 5 && names.len() < 41, "{}", names.len());
    assert!(names.iter().any(|n| n.0 == "City 40"), "it has room");
    let meet =
        |a: &[f64; 4], b: &[f64; 4]| a[0] < b[2] && b[0] < a[2] && a[1] < b[3] && b[1] < a[3];
    for (i, (name, at)) in names.iter().enumerate() {
        for (other, q) in &names[i + 1..] {
            assert!(!meet(at, q), "{name} on {other}");
        }
        for t in &v.observation.cities {
            let square = chart.pixels(t.x, t.y).unwrap();
            assert!(!meet(at, &square), "{name} on {}", t.name);
        }
    }
}

#[test]
fn the_menu_has_it_with_its_key() {
    let f = Fixture::new();
    let mut c = wide(&f);
    let m = chrome::MENUS.iter().position(|m| *m == "World").unwrap();
    let items = c.menu_items(m);
    let row = items.iter().position(|i| i.label == "World Map").unwrap();
    assert_eq!(items[row].key, "Shift+W");
    let letters: Vec<_> = (items.iter())
        .filter_map(|i| i.label.to_lowercase().chars().nth(i.letter?))
        .collect();
    let all: BTreeSet<_> = letters.iter().collect();
    assert_eq!(all.len(), letters.len(), "each picks one entry");
    c.menu_item(m, row).unwrap();
    assert!(matches!(c.modal, Some(Modal::Chart)));
}

#[test]
fn a_game_on_several_maps_shows_the_one_in_sight() {
    let f = Fixture::new();
    let Some(mut c) = maps::midgard(f.saves(), 1) else {
        return;
    };
    for stage in [1024., 1365.] {
        c.stage_w = stage;
        let mut seen = BTreeSet::new();
        for _ in 0..c.maps() {
            sound(&c, "on several maps");
            let v = c.view().unwrap();
            let o = &v.observation;
            let shape = c.loaded.as_ref().unwrap().session.map_shape();
            assert_eq!(shape, (o.w2, o.h, o.wraps));
            let button = c.overview_buttons(&v);
            let mut next = button
                .iter()
                .filter(|b| matches!(b.action, Action::NextMap));
            let next = next.next().expect("the way to the next map");
            assert!(next.label.starts_with(&format!("{}/", c.map_shown + 1)));
            seen.insert(c.ground_picture(&v));
            // No town but those of this map.
            only(&mut c, &[Mark::Towns]);
            let active = c.active.take();
            let chart = c.small_chart(&v).unwrap();
            let all = marks(&c, &v, &chart);
            for civ in 0..8 {
                let towns = (v.observation.cities.iter())
                    .filter(|t| t.owner == civ)
                    .count();
                assert!(of_color(&all, chrome::civ_color(civ)).len() <= towns);
            }
            c.active = active;
            let (x, y) = (next.x + 5., next.y + 5.);
            input(&mut c, Input::Click { x, y });
        }
        assert_eq!(seen.len(), c.maps(), "each has its own ground");
        assert_eq!(c.map_shown, 0);
    }
}

/// A key that stands high in the column, under the folded map, has its words all the same.
#[test]
fn the_keys_below_the_folded_map_are_drawn() {
    let Ok(home) = std::env::var("CIVTOT_HOME") else {
        return;
    };
    let scratch = tempfile::tempdir().unwrap();
    let mut c = seeded_client(home, scratch.path().join("saves"));
    if c.pick_scenario("FallRome/ROMFALL.scn").is_err() {
        return;
    }
    button(&mut c, "Play alone");
    c.stage_w = 1365.;
    for folded in [false, true] {
        c.enhancements.overview_folded = folded;
        let keys = c.teller_buttons();
        assert!(!keys.is_empty() && keys[0].x > c.band_end());
        assert_eq!(keys[0].y < chrome::MENU_H + c.band(), folded);
        let draws = c.frame().draws;
        // Those with words; the others are drawn as shapes.
        let links = c.panel_parts().unwrap().links.1;
        for k in keys.into_iter().filter(|k| k.y >= links) {
            let said = |d: &Draw| matches!(d, Draw::Text { text, .. } if *text == k.label);
            assert!(draws.iter().any(said), "{folded}: {}", k.label);
        }
    }
}

fn rome(saves: PathBuf) -> Option<Client> {
    let home = std::env::var("CIVTOT_HOME").ok()?;
    let mut c = seeded_client(home, saves);
    c.pick_scenario("FallRome/ROMFALL.scn").ok()?;
    button(&mut c, "Play alone");
    Some(c)
}

/// The top bar beside the map has less room: at the two usual sizes of a window nothing in it is cut all the same.
#[test]
fn nothing_in_the_top_bar_is_cut_beside_the_map() {
    let scratch = tempfile::tempdir().unwrap();
    let Some(mut c) = rome(scratch.path().join("saves")) else {
        return;
    };
    for stage in [1312., 1366.] {
        c.stage_w = stage;
        let (mut names, mut smallest) = (BTreeSet::new(), u32::MAX);
        for d in c.frame().draws {
            let Draw::Text {
                x, y, text, size, ..
            } = d
            else {
                continue;
            };
            if y < chrome::MENU_H || y > chrome::MENU_H + c.band() || x > c.band_end() {
                continue;
            }
            assert!(!text.contains('…'), "{stage}: {text}");
            if ["Attack", "Defence", "Moves", "Health", "Firepower"].contains(&text.as_str()) {
                smallest = smallest.min(size);
            }
            names.insert(text);
        }
        assert_eq!(smallest, style::TYPE_FINE, "{stage}: a name is pressed");
        let all = [names.iter().any(|n| n.starts_with("Tax 70"))]
            .into_iter()
            .chain([names.iter().any(|n| n.contains("111 turns"))]);
        assert!(all.into_iter().all(|there| there), "{stage}: {names:?}");
    }
}

/// The large map begins with what is known, filling its room one way; minus shows the whole world.
#[test]
fn the_large_map_begins_with_what_is_known() {
    let scratch = tempfile::tempdir().unwrap();
    let Some(mut c) = rome(scratch.path().join("saves")) else {
        return;
    };
    for stage in [1312., 1366.] {
        c.stage_w = stage;
        let size = |c: &Client| {
            let draws = c.frame().draws.into_iter();
            let play = |d| match d {
                Draw::Text { text, size, .. } if text.starts_with("Plan of the day") => Some(size),
                _ => None,
            };
            draws.filter_map(play).next().expect("a link of the panel")
        };
        let before = size(&c);
        key(&mut c, "Shift+w");
        assert_eq!(size(&c), before);
        let v = c.view().unwrap();
        let o = &v.observation;
        let chart = c.large_chart(&v).unwrap();
        for (i, tile) in o.seen.iter().enumerate() {
            let cols = usize::from(o.w2 / 2);
            let (x, y) = (i % cols * 2 + i / cols % 2, i / cols);
            let inside = chart.pixels(x as u16, y as u16).is_some();
            assert!(inside || tile.is_none(), "{x},{y} is known");
        }
        // The names stand with a star where the city counts.
        let stars = (c.frame().draws.iter())
            .filter(|d| matches!(d, Draw::Sprite { sprite, .. } if sprite.contains("-star-")))
            .count();
        assert!(stars > 10 && stars <= v.objectives.len());
        // What stands beside it stays: the keys of the column and the row below the small map.
        let draws = c.frame().draws;
        let words = |w: &str| {
            let said = |d: &&Draw| matches!(d, Draw::Text { text, .. } if text.starts_with(w));
            draws.iter().filter(said).count()
        };
        assert_eq!(words("More"), 1);
        assert!(words("Plan of the day") >= 1);
        let folds =
            |d: &&Draw| matches!(d, Draw::Sprite { sprite, .. } if sprite.contains("-fold-"));
        assert_eq!(draws.iter().filter(folds).count(), 1);
        key(&mut c, "-");
        let whole = c.large_chart(&v).unwrap();
        assert_eq!(
            whole.units,
            (i32::from(o.w2) + i32::from(!o.wraps), i32::from(o.h))
        );
        assert!(whole.scale < chart.scale);
        key(&mut c, "Escape");
    }
}

/// On a round world what is known may lie on both sides of the seam.
#[test]
fn what_is_known_is_found_across_the_seam() {
    let f = Fixture::new();
    let mut c = wide(&f);
    let mut v = bare(&c);
    let cols = usize::from(v.observation.w2 / 2);
    for (i, tile) in v.observation.seen.iter_mut().enumerate() {
        let (col, row) = (i % cols, i / cols);
        if !((col < 3 || col >= cols - 3) && (10..14).contains(&row)) {
            *tile = None;
        }
    }
    let (factor, middle) = c.known_part(&v);
    let (u, row) = middle.unwrap();
    let wide = f64::from(v.observation.w2);
    let off = (u + wide / 2.).rem_euclid(wide) - wide / 2.;
    assert!(off.abs() <= 2. && (row - 12.).abs() <= 1., "{u} {row}");
    assert!(factor > 2.);
    // Nothing known, or all of it: the whole world.
    assert!((c.known_part(&bare(&c)).0 - 1.).abs() < 0.2);
    v.observation.seen.fill(None);
    assert_eq!(c.known_part(&v), (1., None));
    c.modal = None;
}

/// What the small map costs in a large world, for a person who asks: run with `--release --ignored --nocapture`.
#[test]
#[ignore = "a measurement, not a check"]
fn what_it_costs() {
    let Ok(home) = std::env::var("CIVTOT_HOME") else {
        return;
    };
    let scratch = tempfile::tempdir().unwrap();
    let mut c = seeded_client(home, scratch.path().join("saves"));
    c.pick_scenario("FallRome/ROMFALL.scn").unwrap();
    button(&mut c, "Play alone");
    c.stage_w = 1365.;
    c.stage_pixels = 1.5;
    let time = |what: &str, f: &mut dyn FnMut()| {
        let mut all: Vec<_> = (0..40)
            .map(|_| {
                let begun = std::time::Instant::now();
                f();
                begun.elapsed().as_secs_f64() * 1000.
            })
            .collect();
        all.sort_by(f64::total_cmp);
        println!(
            "{what}: {:.3} ms (half are faster), {:.3} at most",
            all[20], all[39]
        );
    };
    for (what, marks) in [("as usual", 0), ("everything on", 127 ^ 0b1101)] {
        c.enhancements.overview_marks = marks;
        let v = c.view().unwrap();
        println!("{what}: {} squares", v.observation.seen.len());
        time("  the view itself", &mut || drop(c.view()));
        time("  a whole frame", &mut || drop(c.frame()));
        time("  the small map in it", &mut || {
            c.overview_draw(&mut Vec::new(), &v);
        });
        time("  a ground that has changed", &mut || {
            c.overview = Default::default();
            c.ground_picture(&v);
        });
        let mut draws = Vec::new();
        c.overview_draw(&mut draws, &v);
        let bytes = serde_json::to_vec(&draws).unwrap().len();
        let frame = serde_json::to_vec(&c.frame()).unwrap().len();
        println!(
            "  {} draws, {bytes} bytes of a frame's {frame}",
            draws.len()
        );
    }
    c.enhancements.overview_folded = true;
    time("folded, a whole frame", &mut || drop(c.frame()));
}
