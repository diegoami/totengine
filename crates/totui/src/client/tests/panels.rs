//! The top bar: what its panels say, and that everything in them has its place in every scenario, state and size.
use super::super::panels::Panels;
use super::ten_windows::{apart, in_every_scenario, Place};
use super::*;
use crate::client::ledger;

fn draws_of(c: &Client) -> Vec<Draw> {
    let mut draws = Vec::new();
    c.panels_draw(&mut draws, &c.view().unwrap());
    draws
}

fn said(c: &Client) -> Vec<String> {
    let one = |d| match d {
        Draw::Text { text, .. } => Some(text),
        _ => None,
    };
    draws_of(c).into_iter().filter_map(one).collect()
}

/// What is told where the pointer rests at the middle of this place.
fn told(c: &Client, (x, y, w, h): Place) -> Vec<String> {
    let frame = c.frame();
    let tip = tip_at(&frame.tips, x + w / 2., y + h / 2.).expect("a tip");
    let one = |d: &Draw| match d {
        Draw::Text { text, .. } => Some(text.clone()),
        _ => None,
    };
    tip.draws.iter().filter_map(one).collect()
}

fn at_height(c: &mut Client, band: f64) {
    let to = Some(band + chrome::MENU_H + 4.);
    let border = Input::Border {
        side: false,
        to,
        done: true,
    };
    input(c, border);
    assert_eq!(c.band(), band);
}

/// Words and pictures lie in one panel each, and on nothing else; the keys lie on no other.
fn assert_sound(c: &Client, whose: &str) {
    let Panels {
        realm,
        unit,
        ground,
        crowd,
    } = c.panels();
    let panels = [realm, unit, ground, crowd];
    let overview = c.overview_rect();
    for (i, p) in panels.iter().enumerate() {
        assert!(p.0 >= 0. && p.0 + p.2 <= c.stage_w && p.2 > 40., "{whose}");
        assert!(p.1 + p.3 < chrome::MENU_H + c.band(), "{whose}");
        assert!(panels[i + 1..].iter().all(|q| apart(*p, *q)), "{whose}");
        assert!(apart(*p, overview) && p.0 + p.2 <= c.band_end(), "{whose}");
    }
    let mut things: Vec<(Place, String)> = Vec::new();
    for d in draws_of(c) {
        match d {
            Draw::Text {
                x, y, text, size, ..
            } => {
                assert!(!text.contains(['#', '\u{a0}']), "{whose}: {text}");
                assert!(!text.is_empty(), "{whose}: an empty line");
                let place = (x, y, ledger::width(&text, size), f64::from(size));
                things.push((place, text));
            }
            // The ground's picture consists of several, one on the other.
            Draw::Sprite { x, y, w, h, sprite } if sprite.starts_with("unit-") => {
                things.push(((x, y, w, h), sprite));
            }
            _ => (),
        }
    }
    let within = |a: Place, b: Place| {
        a.0 >= b.0 && a.1 >= b.1 && a.0 + a.2 <= b.0 + b.2 && a.1 + a.3 <= b.1 + b.3
    };
    for (i, (place, what)) in things.iter().enumerate() {
        let inside = panels.iter().any(|p| within(*place, *p));
        assert!(inside, "{whose}: {what} at {place:?} leaves its panel");
        for (other, that) in &things[i + 1..] {
            // The "+3" and the key's words have their own ground.
            assert!(
                apart(*place, *other),
                "{whose}: {what} {place:?} on {that} {other:?}"
            );
        }
    }
    let keys = c.panel_buttons(&c.view().unwrap());
    for (i, k) in keys.iter().enumerate() {
        let place = (k.x, k.y, k.w, k.h);
        let link = matches!(k.action, Action::PediaLink(..));
        let mut homes = if link { [unit, ground] } else { [crowd; 2] }.into_iter();
        assert!(homes.any(|p| within(place, p)), "{whose}: {}", k.label);
        let mut rest = keys[i + 1..].iter();
        assert!(rest.all(|q| apart(place, (q.x, q.y, q.w, q.h))), "{whose}");
    }
    let ends = |k: &&Button| {
        matches!(
            k.action,
            Action::End | Action::Choice | Action::Work | Action::Menu(0)
        )
    };
    let count = keys.iter().filter(ends).count();
    assert_eq!(count, 1, "{whose}: the key of the turn is always there");
    let (x, y, w, h) = c.panels().crowd;
    let cut = |(place, words): &(Place, String)| {
        words.ends_with('…') && within(*place, (x, y, w, h)) && c.stage_w > 1300.
    };
    assert!(!things.iter().any(cut), "{whose}: the key is cut");
}

/// Every state on every size.
fn look(c: &mut Client, whose: &str) {
    c.modal = None;
    c.city_open = false;
    let v = c.view().unwrap();
    let o = &v.observation;
    // The turns to the next advance are told from what the cities give now, as the Science Advisor tells them.
    let science = engine::human::trade(&c.all_of(&v)).1.science;
    if let Some(asked) = c.science_per_turn(&v) {
        assert_eq!(science, asked, "{whose}");
    }
    let own = |u: &&engine::player::UnitView| u.owner == o.civ;
    let stack = |u: &engine::player::UnitView| {
        let here = o.units.iter().filter(|q| (q.x, q.y) == (u.x, u.y));
        here.count()
    };
    let largest = o.units.iter().filter(own).max_by_key(|u| stack(u));
    let foreign = o.units.iter().filter(|u| !own(u)).max_by_key(|u| stack(u));
    let city = o.cities.iter().max_by_key(|c| c.name.len());
    let square = |known: bool| {
        let found = o.seen.iter().position(|t| t.is_some() == known);
        found.map(|i| paths::logical(o, i))
    };
    let places = [
        largest.map(|u| (u.x, u.y)),
        foreign.map(|u| (u.x, u.y)),
        city.map(|c| (c.x, c.y)),
        square(true),
        square(false),
    ];
    for stage in [1024., 1365., 1792.] {
        c.stage_w = stage;
        for band in [80., 90., 98., 118., 140., 180., 260.] {
            at_height(c, band);
            c.moving = true;
            assert_sound(c, &format!("{whose} {stage} {band} moving"));
            c.moving = false;
            for (n, at) in places.iter().enumerate() {
                if at.is_some() {
                    c.inspect = *at;
                    assert_sound(c, &format!("{whose} {stage} {band} place {n}"));
                }
            }
        }
    }
}

#[test]
fn everything_has_its_place_in_every_installed_scenario() {
    in_every_scenario(look);
}

/// Without an installation: a waiting choice, the play of the others, and the end of the game as well.
#[test]
fn everything_has_its_place_in_every_phase() {
    let f = Fixture::new();
    let mut c = f.client();
    start(&mut c);
    look(&mut c, "demo");
    key(&mut c, "b");
    assert!(c.view().unwrap().decision.is_some());
    c.modal = None;
    look(&mut c, "a choice");
    assert!(said(&c).contains(&"A choice waits for you".to_string()));
    let of = |b: &Button| !matches!(b.action, Action::Unit(_) | Action::PediaLink(..));
    let key_of = |c: &Client, v: &HumanView| {
        let mut all = c.panel_buttons(v).into_iter();
        all.find(of).unwrap()
    };
    let action = key_of(&c, &c.view().unwrap()).action;
    c.action(action).unwrap();
    assert!(matches!(c.modal, Some(Modal::Name)));
    // The words of the other phases, on the view as it would be.
    c.modal = None;
    c.stage_w = 1365.;
    at_height(&mut c, 140.);
    let mut v = c.view().unwrap();
    v.decision = None;
    for (phase, words) in [
        (Phase::Opponents, "Continue opponents"),
        (Phase::Eliminated, "Save, load or a new game"),
        (Phase::TurnLimit, "Save, load or a new game"),
        (Phase::GameOver, "Save, load or a new game"),
    ] {
        v.phase = phase;
        assert_eq!(key_of(&c, &v).label, words);
        let mut draws = Vec::new();
        c.panels_draw(&mut draws, &v);
        let has = |d: &Draw| matches!(d, Draw::Text { text, .. } if text == words);
        assert!(draws.iter().any(has), "{words}");
    }
}

/// The own unit's strength is that of the ground it stands on; its order, goal, load and ship are told, and its picture and
/// those of the others on the square can be clicked.
#[test]
fn the_unit_in_hand_is_told_whole() {
    let f = ship_fixture();
    let mut c = f.client();
    start(&mut c);
    c.stage_w = 1365.;
    let units = [
        (3, None, (0, 0), false),
        (0, None, (0, 0), true),
        (0, None, (0, 0), true),
        (0, None, (4, 0), false),
        (0, Some(2), (5, 1), false),
    ];
    let ((x, y), units) = sea_scene(&mut c, &[(4, 0), (5, 1)], &units);
    let [ship, first, _, ashore, foe] = units[..] else {
        panic!()
    };
    c.active = Some(ship);
    c.moving = true;
    let has = |c: &Client, words: &str| said(c).iter().any(|t| t.contains(words));
    assert!(has(&c, "Carries 2: "), "{:?}", said(&c));
    assert!(has(&c, "Ocean"));
    // Three units, a key for each own one.
    let keys = c.panel_buttons(&c.view().unwrap());
    let of = |e: Entity| {
        let mut all = keys.iter();
        all.find(|k| matches!(k.action, Action::Unit(u) if u == e))
    };
    let k = of(first).expect("a key").clone();
    let click = Input::Click {
        x: k.x + 5.,
        y: k.y + 5.,
    };
    input(&mut c, click);
    assert_eq!((c.active, c.moving), (Some(first), true));
    assert!(has(&c, "Aboard: "), "{:?}", said(&c));

    // A veteran, fortified: the figure on the bar, and its parts where the pointer rests.
    c.active = Some(ashore);
    let plain = |c: &Client| {
        let session = &c.loaded.as_ref().unwrap().session;
        let v = session.view();
        let s = session.stance(&v, ashore.slot).unwrap();
        (s.plain_defense, s.defense)
    };
    c.loaded
        .as_mut()
        .unwrap()
        .session
        .edit_world_for_tests(|w, _| {
            let u = &mut w.units[ashore.slot];
            (u.veteran, u.orders) = (true, engine::unit_orders::FORTIFIED);
        });
    c.refresh();
    let (by_the_rules, here) = plain(&c);
    assert!(here > by_the_rules);
    assert!(has(&c, " · veteran") && has(&c, "Fortified"));
    let value = f64::from(here) / 8.;
    let value = [format!("{value:.0}"), format!("{value:.1}")];
    assert!(value.iter().any(|v| said(&c).contains(v)), "{value:?}");
    let (ux, uy, uw, _) = c.panels().unit;
    let parts = told(&c, (ux + uw * 0.45, uy + 30., 4., 4.));
    assert!(parts[0].starts_with("Defence: "), "{parts:?}");
    for word in ["veteran", "fortified", "comes to "] {
        assert!(parts.iter().any(|p| p.contains(word)), "{word}: {parts:?}");
    }

    // On its way: where to, and how long.
    c.loaded
        .as_mut()
        .unwrap()
        .session
        .edit_world_for_tests(|w, _| {
            let u = &mut w.units[ashore.slot];
            (u.orders, u.goto) = (12, Some((x + 5, y + 1)));
        });
    c.refresh();
    let goal = format!("Go To ({}, {})", x + 5, y + 1);
    assert!(has(&c, &goal), "{:?}", said(&c));

    // A foreign one: whose it is, and that not everything is to be seen; no order, no home and no key.
    c.loaded
        .as_mut()
        .unwrap()
        .session
        .edit_world_for_tests(|w, _| {
            w.units[foe.slot].orders = engine::unit_orders::FORTIFIED;
        });
    c.refresh();
    let v = c.view().unwrap();
    let seen = v.observation.units.iter().find(|u| u.index == foe.slot);
    let seen = seen.expect("beside our own unit");
    (c.moving, c.inspect) = (false, Some((seen.x, seen.y)));
    let words = told(&c, c.panels().unit).join("|") + &said(&c).join("|");
    assert!(words.contains("Whether it is fortified cannot be seen"));
    for secret in ["Fortified", "from ", "no home", "o orders", "Go To"] {
        assert!(!words.contains(secret), "{secret}: {words}");
    }
    let keys = c.panel_buttons(&v);
    assert!(!keys.iter().any(|k| matches!(k.action, Action::Unit(_))));
}

/// The names of the unit and of the ground lead to their pages, and Esc comes back to the map.
#[test]
fn the_names_open_their_pages() {
    let f = Fixture::new();
    let mut c = f.client();
    start(&mut c);
    for at in 0..2 {
        let before = (c.active, c.moving, c.pan, c.checkpoint());
        let mut links = c.panel_buttons(&c.view().unwrap());
        links.retain(|k| matches!(k.action, Action::PediaLink(..)));
        let k = links.swap_remove(at);
        let name = k
            .label
            .strip_prefix("Civilopedia: ")
            .expect("a name")
            .to_string();
        assert!(said(&c).iter().any(|t| t.starts_with(&name)), "{name}");
        let (x, y) = (k.x + 5., k.y + 5.);
        input(&mut c, Input::Click { x, y });
        assert!(
            matches!(c.modal, Some(Modal::Pedia { reading: true, .. })),
            "{}",
            c.status
        );
        let page = serde_json::to_string(&c.frame().draws).unwrap();
        assert!(page.contains(&name), "{name}");
        key(&mut c, "Escape");
        assert!(c.modal.is_none());
        assert_eq!((c.active, c.moving, c.pan, c.checkpoint()), before);
    }
}

/// The scenario's objectives, the next better end and the turns left stand in the realm's panel, and in the low bar the unit's
/// figures are still there.
#[test]
fn the_realm_tells_how_the_scenario_stands() {
    let Ok(home) = std::env::var("CIVTOT_HOME") else {
        return;
    };
    let scratch = tempfile::tempdir().unwrap();
    let mut c = seeded_client(home, scratch.path().join("saves"));
    if c.pick_scenario("FallRome/ROMFALL.scn").is_err() {
        return;
    }
    key(&mut c, "Enter");
    c.stage_w = 1365.;
    let rule = c.counting_rule();
    let session = &c.loaded.as_ref().unwrap().session;
    let o = session.standing(rule).objectives.unwrap();
    let words = said(&c);
    let held = format!("Objectives: {} of {}", o.own, o.total);
    assert!(words.contains(&held), "{held}: {words:?}");
    let next = words.iter().find(|w| w.contains(" for ")).unwrap();
    assert!(next.ends_with(" turns left"), "{next}");
    let needs: i32 = next.split(' ').next().unwrap().parse().unwrap();
    assert!(needs > o.own && needs <= o.total);
    let gold = c.view().unwrap().observation.treasury;
    let gold = format!("{} gold · ", chrome::group_digits(gold as u64));
    for band in [80., 140.] {
        at_height(&mut c, band);
        let words = said(&c);
        assert!(words.iter().any(|w| w.starts_with(&gold)), "{words:?}");
        assert!(words.contains(&"10/10".to_string()), "{band}: {words:?}");
    }
}
