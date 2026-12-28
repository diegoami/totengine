//! Midgard on all its maps. No client offers such a game yet, so the tests ask for its start box themselves.
use super::*;
use engine::several_maps::{place_on, split};

const MIDGARD: &str = "Midgard/Midgard.SCN";

/// The start box on all maps, with this civ chosen.
fn start_box(saves: PathBuf, civ: u8) -> Option<Client> {
    let home = std::env::var("CIVTOT_HOME").ok()?;
    if !Path::new(&home).join(MIDGARD).is_file() {
        eprintln!("skipping: Midgard not installed");
        return None;
    }
    let mut c = seeded_client(home, saves);
    c.pick_scenario_on(MIDGARD, true).unwrap();
    let Some(Modal::ScenarioStart(choice)) = &mut c.modal else {
        panic!("no start box: {}", c.status);
    };
    assert_eq!(choice.preflight.civs.len(), 7);
    let seats = &choice.preflight.civs;
    choice.civ = seats.iter().position(|s| s.civ == civ).unwrap();
    Some(c)
}

/// Midgard played by this civ, with what it begins with answered.
fn midgard(saves: PathBuf, civ: u8) -> Option<Client> {
    let mut c = start_box(saves, civ)?;
    c.action(Action::Accept).unwrap();
    quiet(&mut c);
    assert_eq!(c.maps(), 4, "{}", c.status);
    Some(c)
}

/// Answers what is asked, until the map is free.
fn quiet(c: &mut Client) {
    for _ in 0..40 {
        if c.view().unwrap().phase == Phase::Opponents {
            c.advancing = true;
            input(c, Input::Tick);
            continue;
        }
        if c.modal.is_none() {
            return;
        }
        if let Some((id, _)) = c.current_choices().first().cloned() {
            c.choice = Some(id);
        }
        key(c, "Enter");
    }
    panic!("still asked: {}", c.status);
}

fn texts(c: &Client) -> Vec<String> {
    let texts = c.frame().draws.into_iter().filter_map(|d| match d {
        Draw::Text { text, .. } => Some(text),
        _ => None,
    });
    texts.collect()
}

fn has(c: &Client, words: &str) -> bool {
    texts(c).iter().any(|t| t.contains(words))
}

/// The pictures that the frame names and the atlas lacks. A tile's layers may be left out ([`atlas::Atlas::picture`]).
fn lacking(c: &Client) -> Vec<String> {
    let atlas = c.atlas().unwrap();
    let names = c.frame().draws.into_iter().filter_map(|d| match d {
        Draw::Sprite { sprite, .. } | Draw::Tile { sprite, .. } => Some(sprite),
        _ => None,
    });
    names.filter(|n| atlas.picture(n).is_none()).collect()
}

/// Every civ begins where it lives, with the pictures of the fantasy game and of that map; one key goes round the maps.
#[test]
fn a_person_looks_at_one_map_at_a_time() {
    let scratch = tempfile::tempdir().unwrap();
    for (civ, home) in [(1, 0), (3, 2), (5, 1), (7, 3)] {
        let Some(mut c) = midgard(scratch.path().join("saves"), civ) else {
            return;
        };
        assert_eq!(c.map_shown, home, "civ {civ}");
        let names = [
            "Surface World",
            "Undersea World",
            "Underworld",
            "Cloud World",
        ];
        let mut marks = std::collections::BTreeSet::new();
        for i in 0..4 {
            let map = (home + i) % 4;
            assert_eq!(c.map_shown, map);
            assert!(has(&c, names[map]), "{:?}", texts(&c));
            assert!(has(&c, &format!("{}/4", map + 1)));
            assert_eq!(lacking(&c), Vec::<String>::new(), "map {map}");
            marks.insert(c.frame().assets);
            if map > 0 {
                assert!(std::ptr::eq(c.atlas().unwrap(), c.atlas_of(map)));
            }
            let v = c.view().unwrap();
            assert!(v.observation.units.iter().all(|u| u.y < v.observation.h));
            if i % 2 == 0 {
                key(&mut c, ".");
            } else {
                button(&mut c, &format!("{}/4", map + 1));
            }
        }
        assert_eq!((marks.len(), c.map_shown), (4, home));
        let l = c.loaded.as_ref().unwrap();
        let from = |key: &str| l.resources.sources[key].relative.to_lowercase();
        assert_eq!(from("terrain1"), "midgard/terrain1.bmp");
        assert_eq!(from("terrain3"), "midgard/terrain3.bmp");
        for key in ["terrain2", "terrain4", "terrain7", "units", "cities"] {
            assert!(from(key).starts_with("fantasy/"), "{key}: {}", from(key));
        }
        // The same picture's name shows another ground on each map.
        let ground = |atlas: &Atlas| atlas.sprites["terrain-0-0"].rgba.clone();
        assert_ne!(ground(&l.atlas), ground(c.atlas_of(1)));
        assert_ne!(ground(c.atlas_of(1)), ground(c.atlas_of(2)));
    }
}

/// Orders go to the map on the screen, by key and by click; what is on another map comes into sight when it is chosen.
#[test]
fn orders_are_for_the_map_in_sight() {
    let scratch = tempfile::tempdir().unwrap();
    let Some(mut c) = midgard(scratch.path().join("saves"), 3) else {
        return;
    };
    assert_eq!(c.map_shown, 2);
    let unit = c.active.unwrap();
    let place = |c: &Client| {
        let v = c.whole_view().unwrap();
        let u = (v.observation.units.iter()).find(|u| u.index == unit.slot);
        u.map(|u| (u.x, u.y)).unwrap()
    };
    let from = place(&c);
    assert_eq!(split(from).0, 2);
    assert_eq!(c.active_position(), Some(split(from).1));
    // Looking elsewhere: the unit takes no steps, a click only looks, V goes back to it.
    c.moving = true;
    key(&mut c, ".");
    assert!(!c.moving);
    assert_eq!((c.active, c.active_position()), (Some(unit), None));
    // Its people are counted, and the turn is not over, though none of them is in sight.
    assert!(
        has(&c, "1C 1U") && !has(&c, "End of Turn"),
        "{:?}",
        texts(&c)
    );
    assert!(!c.buttons().iter().any(|b| matches!(b.action, Action::End)));
    let known = c
        .view()
        .unwrap()
        .observation
        .seen
        .iter()
        .position(|t| t.is_some());
    assert_eq!(known, None, "the clouds are not known");
    key(&mut c, "c");
    assert_eq!(c.map_shown, 2);
    // Chosen in a list while another map is in sight.
    c.show_map(0);
    c.action(Action::Unit(unit)).unwrap();
    assert_eq!(c.map_shown, 2);
    // A Go To to a tile beside it, as the picker orders it.
    let (x, y) = split(from).1;
    let near = [(1, 1), (1, -1), (-1, 1), (-1, -1)].map(|(dx, dy)| {
        let at = (i32::from(x) + dx, i32::from(y) + dy);
        (at.0 as u16, at.1 as u16)
    });
    let gone = near.into_iter().find(|&to| {
        c.active = Some(unit);
        c.modal = None;
        c.order(Command::GoTo { unit, to }).is_ok() && place(&c) == place_on(2, to)
    });
    let to = gone.expect("a tile beside it is open");
    assert!(c
        .checkpoint()
        .unwrap()
        .contains(&format!(" {} {} @2\n", to.0, to.1)));
    // Saved and loaded: on that map again, and the same game.
    c.modal = None;
    let text = c.checkpoint().unwrap();
    c.action(Action::Save).unwrap();
    c.entry = "below".into();
    key(&mut c, "Enter");
    c.show_map(0);
    c.action(Action::Load).unwrap();
    c.entry = "below".into();
    key(&mut c, "Enter");
    assert_eq!(c.checkpoint().unwrap(), text, "{}", c.status);
    assert_eq!((c.maps(), c.map_shown), (4, 2), "{}", c.status);
}

/// The window of a city of another map, found by its name.
#[test]
fn a_city_of_another_map_opens_there() {
    let scratch = tempfile::tempdir().unwrap();
    for (civ, map) in [(4, 2), (5, 1), (7, 3)] {
        let Some(mut c) = midgard(scratch.path().join("saves"), civ) else {
            return;
        };
        if c.whole_view().unwrap().cities.is_empty() {
            continue;
        }
        c.show_map((map + 1) % 4);
        c.action(Action::City).unwrap();
        assert!(c.city_open, "{}", c.status);
        assert_eq!(c.map_shown, map);
        assert_eq!(lacking(&c), Vec::<String>::new());
        c.city_open = false;
        c.show_map((map + 1) % 4);
        c.action(Action::OpenCity).unwrap();
        assert_eq!(c.map_shown, map);
        let v = c.view().unwrap();
        let city = c.city.unwrap();
        let tiles = &v
            .city_citizens
            .iter()
            .find(|k| k.index == city.slot)
            .unwrap()
            .radius;
        assert!(tiles
            .iter()
            .filter_map(|t| t.position)
            .all(|at| at.1 < v.observation.h));
        c.action(Action::CloseCity).unwrap();
        c.show_map((map + 1) % 4);
        c.action(Action::FindCity).unwrap();
        c.choice = Some(city.slot as i32);
        key(&mut c, "Enter");
        assert_eq!(c.map_shown, map, "{}", c.status);
    }
}

/// `n` asks to which map, or says why there is no way; the unit then stands there, in sight.
#[test]
fn a_unit_crosses_to_another_map() {
    let scratch = tempfile::tempdir().unwrap();
    let (mut crossed, mut refused) = (0, 0);
    for civ in 1..8 {
        let Some(mut c) = midgard(scratch.path().join("saves"), civ) else {
            return;
        };
        for unit in c.whole_view().unwrap().units {
            c.active = Some(unit);
            c.center();
            let from = c.map_shown;
            key(&mut c, "n");
            let Some(Modal::Crossing { ways, .. }) = c.modal.clone() else {
                assert!(!c.status.is_empty());
                refused += 1;
                continue;
            };
            let open = ways.iter().find(|w| w.1).unwrap().0;
            assert!(has(&c, "Destination Map"));
            assert!(has(&c, &c.map_name(open)), "{:?}", texts(&c));
            c.choice = Some(open as i32);
            key(&mut c, "Enter");
            let v = c.whole_view().unwrap();
            let u = v.observation.units.iter().find(|u| u.index == unit.slot);
            assert_eq!(split((u.unwrap().x, u.unwrap().y)).0, open, "{}", c.status);
            assert_ne!(open, from);
            assert!(has(
                &c,
                &format!("The unit is in the {} now.", c.map_name(open))
            ));
            crossed += 1;
            break;
        }
    }
    assert!(refused > 0);
    assert!(crossed > 0, "nobody of Midgard has a way at the start");
}

/// The page passes on only the keys it lists; `n` it had.
#[test]
fn the_page_passes_the_keys_on() {
    let js = include_str!("../play.js");
    let letters = js.split("(!editing && /^[").nth(1).unwrap();
    let letters = letters.split("]$/").next().unwrap();
    assert!(letters.contains('.') && letters.contains('n'), "{letters}");
}

/// A game on one map has neither key, button nor menu entry, and its title says nothing of maps.
#[test]
fn one_map_needs_no_switch() {
    let f = Fixture::new();
    let mut c = f.client();
    start(&mut c);
    c.modal = None;
    let before = (c.frame().assets, c.status.clone());
    key(&mut c, ".");
    key(&mut c, "n");
    assert_eq!((c.frame().assets, c.status.clone()), before);
    assert!(!c.buttons().iter().any(|b| b.label.ends_with("/1")));
    let entries = |m| {
        c.menu_items(m)
            .into_iter()
            .map(|i| i.label)
            .collect::<Vec<_>>()
    };
    assert!(!entries(2).contains(&"Next Map".to_string()));
    assert!(!entries(3).iter().any(|l| l.contains("Another World")));
    assert!(c.map_title().is_none());
}

/// A watched game takes the camera to the map of each scene, and says in its head line which one that is.
#[test]
fn a_watched_scene_is_shown_on_its_map() {
    let scratch = tempfile::tempdir().unwrap();
    let Some(mut c) = start_box(scratch.path().join("saves"), 1) else {
        return;
    };
    c.action(Action::WatchScenario).unwrap();
    assert!(c.watching(), "{}", c.status);
    assert_eq!(c.maps(), 4);
    assert!(has(&c, "Surface World"));
    // The stage has everybody, and the picture only those of its map.
    let pieces = c.stage_for_tests();
    let far = pieces.iter().copied().find(|at| split(*at).0 == 3);
    let far = far.expect("somebody lives in the clouds");
    let near = pieces.iter().copied().find(|at| split(*at).0 == 0).unwrap();
    c.look_at_for_tests(near);
    assert!(c.spot_for_tests(near).is_some() && c.spot_for_tests(far).is_none());
    c.look_at_for_tests(far);
    assert_eq!(c.map_shown, 3);
    let head = |c: &Client| texts(c).iter().any(|t| t.ends_with(" · Cloud World"));
    assert!(head(&c), "{:?}", texts(&c));
    assert!(c.spot_for_tests(near).is_none() && c.spot_for_tests(far).is_some());
    assert_eq!(lacking(&c), Vec::<String>::new());
    // The same place on two maps is two places.
    let above = place_on(0, split(far).1);
    // A scene on another map takes the picture there, at once.
    c.action(Action::Watch(watch::Key::Told)).unwrap();
    for (at, map) in [(near, 0), (far, 3), (above, 0), (far, 3)] {
        c.tell_for_tests(at, "Here it is.");
        input(&mut c, Input::Tick);
        assert_eq!(c.map_shown, map);
        assert!(c.spot_for_tests(at).is_some());
        assert!(has(&c, "Here it is."));
        c.watch_hurry_for_tests();
        input(&mut c, Input::Tick);
    }
}

/// The list of events in a person's own game knows the cities of all maps; a click goes to the one of the entry.
#[test]
fn an_entry_of_the_list_leads_to_its_map() {
    let scratch = tempfile::tempdir().unwrap();
    let Some(mut c) = midgard(scratch.path().join("saves"), 5) else {
        return;
    };
    let v = c.whole_view().unwrap();
    let city = v.observation.cities.iter().find(|k| k.owner == 5).unwrap();
    let (name, at) = (city.name.clone(), (city.x, city.y));
    assert_eq!(split(at).0, 1);
    c.show_map(0);
    assert_eq!(
        c.named_place_for_tests(&format!("All look at {name}.")),
        Some(at)
    );
    c.open_entry_for_tests(at);
    assert_eq!(c.map_shown, 1);
}
