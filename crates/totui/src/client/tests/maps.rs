//! Midgard on all its maps.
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
    c.pick_scenario(MIDGARD).unwrap();
    let Some(Modal::ScenarioStart(choice)) = &mut c.modal else {
        panic!("no start box: {}", c.status);
    };
    assert_eq!(choice.preflight.civs.len(), 7);
    let seats = &choice.preflight.civs;
    choice.civ = seats.iter().position(|s| s.civ == civ).unwrap();
    Some(c)
}

/// Midgard played by this civ, with what it begins with answered.
pub(super) fn midgard(saves: PathBuf, civ: u8) -> Option<Client> {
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
            assert!(c.asks(), "one of the small boxes");
            assert_eq!(c.choice, Some(open as i32), "the only way is chosen");
            assert_eq!(
                c.buttons()
                    .iter()
                    .filter(|b| matches!(b.action, Action::Choose(_)))
                    .count(),
                1
            );
            assert!(has(&c, &c.map_name(open)), "{:?}", texts(&c));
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
    assert!(!entries(3).iter().any(|l| l.contains("Transporter")));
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

/// The start box offers all maps and has chosen them; a click takes the first alone, with the civs that live there.
#[test]
fn the_start_box_offers_all_maps() {
    let scratch = tempfile::tempdir().unwrap();
    let Some(mut c) = start_box(scratch.path().join("saves"), 2) else {
        return;
    };
    let civs = |c: &Client| match &c.modal {
        Some(Modal::ScenarioStart(s)) => (s.preflight.civs.len(), s.preflight.civs[s.civ].civ),
        _ => panic!("no start box"),
    };
    assert_eq!(civs(&c), (7, 2));
    c.start_box_page(brief::Page::Different(0));
    assert!(has(&c, "Played on all 4 maps"), "{:?}", texts(&c));
    button(&mut c, "Maps: all 4");
    assert_eq!(civs(&c), (3, 2));
    button(&mut c, "Maps: only the first of 4");
    assert_eq!(civs(&c), (7, 2));
    // Who lives elsewhere is not there on the first map.
    button(&mut c, "○ Merfolk");
    assert_eq!(civs(&c).1, 5);
    button(&mut c, "Maps: all 4");
    assert_eq!(civs(&c).0, 3);
    button(&mut c, "Begin");
    quiet(&mut c);
    assert_eq!(c.maps(), 1);
    // A scenario whose people live on one map has no such choice.
    c.pick_scenario("FallRome/ROMFALL.scn").unwrap();
    c.start_box_page(brief::Page::Options);
    assert!(!c.buttons().iter().any(|b| b.label.starts_with("Maps:")));
}

/// A person's game goes on for turns among opponents on all maps, and is the same when it is loaded.
#[test]
fn opponents_play_on_all_maps_against_a_person() {
    let scratch = tempfile::tempdir().unwrap();
    let Some(mut c) = midgard(scratch.path().join("saves"), 5) else {
        return;
    };
    let first = c.view().unwrap().observation.turn;
    for _ in 0..6 {
        key(&mut c, "Ctrl+n");
        if c.modal.is_some() {
            key(&mut c, "Enter");
        }
        quiet(&mut c);
    }
    let turn = c.view().unwrap().observation.turn;
    assert_eq!(turn, first + 6, "{}", c.status);
    let l = c.loaded.as_mut().unwrap();
    let mut abroad = 0;
    l.session.edit_world_for_tests(|w, _| {
        let units = w.units.iter().filter(|u| u.id != 0 && u.owner != 5);
        abroad = units.filter(|u| split((u.x, u.y)).0 > 0).count();
    });
    assert!(abroad > 4, "the others live on their maps: {abroad}");
    let text = c.checkpoint().unwrap();
    let origin = HumanSession::checkpoint_scenario(&text).unwrap();
    let mut again = seeded_client(c.home.clone(), scratch.path().join("saves"));
    again.restore_scenario(&origin, &text).unwrap();
    assert_eq!(again.checkpoint().unwrap(), text);
}

/// The original's AI is offered as an opponent on all maps, and such a game is the same when it is loaded.
#[test]
fn the_originals_ai_plays_on_all_maps() {
    let scratch = tempfile::tempdir().unwrap();
    let Ok(home) = std::env::var("CIVTOT_HOME") else {
        return;
    };
    for (file, maps) in [("Scenario/china/Warring States.scn", 2), (MIDGARD, 4)] {
        if !Path::new(&home).join(file).is_file() {
            continue;
        }
        let mut c = seeded_client(home.clone(), scratch.path().join("saves"));
        c.pick_scenario(file).unwrap();
        let Some(Modal::ScenarioStart(choice)) = &mut c.modal else {
            panic!("no start box");
        };
        assert!(choice.all_maps && choice.offers_original());
        assert_eq!(choice.policy, AiPolicy::BuiltIn1, "never by itself");
        choice.policy = AiPolicy::OriginalUnits1;
        c.action(Action::Accept).unwrap();
        quiet(&mut c);
        assert_eq!(c.maps(), maps, "{}", c.status);
        let first = c.view().unwrap().observation.turn;
        for _ in 0..12 {
            key(&mut c, "Ctrl+n");
            for _ in 0..8 {
                if c.modal.is_some() {
                    key(&mut c, "Enter");
                }
                quiet(&mut c);
            }
            if c.view().unwrap().observation.turn > first {
                break;
            }
        }
        let turn = c.view().unwrap().observation.turn;
        assert!(turn > first, "{:?} {}", texts(&c), c.status);
        let log = c.loaded.as_ref().unwrap().session.order_log();
        let visits = log.lines().filter(|l| l.contains("unit-ai")).count();
        assert!(visits > 10, "{visits}");
        let text = c.checkpoint().unwrap();
        let origin = HumanSession::checkpoint_scenario(&text).unwrap();
        let mut again = seeded_client(c.home.clone(), scratch.path().join("saves"));
        again.restore_scenario(&origin, &text).unwrap();
        assert_eq!(again.checkpoint().unwrap(), text);
    }
}

/// A save the original made of such a game goes on, on all maps as well.
#[test]
fn a_save_of_the_original_goes_on_on_all_maps() {
    let scratch = tempfile::tempdir().unwrap();
    for file in ["Midgard/Oc_Auto.SAV", "Fantasy/Ya_Auto.SAV"] {
        let Ok(home) = std::env::var("CIVTOT_HOME") else {
            return;
        };
        if !Path::new(&home).join(file).is_file() {
            continue;
        }
        let mut c = seeded_client(home, scratch.path().join("saves"));
        c.pick_scenario(file).unwrap();
        println!("{file}: {:?}", texts(&c));
        c.action(Action::Accept).unwrap();
        quiet(&mut c);
        assert_eq!(c.maps(), 4, "{}", c.status);
        assert_eq!(lacking(&c), Vec::<String>::new());
        let first = c.view().unwrap().observation.turn;
        for _ in 0..3 {
            key(&mut c, "Ctrl+n");
            if c.modal.is_some() {
                key(&mut c, "Enter");
            }
            quiet(&mut c);
        }
        assert_eq!(
            c.view().unwrap().observation.turn,
            first + 3,
            "{}",
            c.status
        );
    }
}

/// `q` asks where a passage shall lead, or says why none can be built; the unit then works at it. A passage in sight has
/// one of the original's pictures, and the line of its tile a word.
#[test]
fn a_transporter_is_built_by_key() {
    let scratch = tempfile::tempdir().unwrap();
    let (mut begun, mut refused, mut seen) = (0, 0, 0);
    for civ in 1..8 {
        let Some(mut c) = midgard(scratch.path().join("saves"), civ) else {
            return;
        };
        let labels: Vec<String> = c.menu_items(3).into_iter().map(|i| i.label).collect();
        let airbase = labels.iter().position(|l| l.contains("Airbas")).unwrap();
        assert_eq!(labels[airbase + 1], "Build Transporter");
        seen += (c.frame().draws.iter())
            .filter(
                |d| matches!(d, Draw::Sprite { sprite, .. } if sprite.starts_with("transporter-")),
            )
            .count();
        for unit in c.whole_view().unwrap().units {
            c.active = Some(unit);
            c.center();
            key(&mut c, "q");
            let Some(Modal::Transporter { entries, .. }) = c.modal.clone() else {
                assert!(!c.status.is_empty());
                refused += 1;
                continue;
            };
            assert!(has(&c, "Transporter Destination"));
            assert!(c.asks(), "one of the small boxes");
            assert_eq!(c.choice, Some(entries[0].0), "the only way is chosen");
            assert!(has(&c, &entries[0].1), "{:?}", texts(&c));
            key(&mut c, "Enter");
            assert!(c.modal.is_none(), "{}", c.status);
            let saved = c.checkpoint().unwrap();
            assert!(saved.contains(&format!(" transporter {} ", unit.slot)));
            begun += 1;
            break;
        }
    }
    println!("{begun} begun, {refused} refused, {seen} seen");
    assert!(begun > 0 && refused > 0);
}

/// `g` names the map of a city that is not on the one shown and sends the unit to the city's map; "Pick on map" takes a
/// tile of whatever map is shown.
#[test]
fn a_go_to_leads_to_another_map() {
    use engine::human::{GotoList, GotoOffer};
    let scratch = tempfile::tempdir().unwrap();
    let mut gone = [0, 0];
    for civ in 1..8 {
        let Some(mut c) = midgard(scratch.path().join("saves"), civ) else {
            return;
        };
        let home = |c: &Client, unit: engine::human::Entity| {
            let v = c.whole_view().unwrap();
            let mut units = v.observation.units.iter();
            split(
                units
                    .find(|u| u.index == unit.slot)
                    .map(|u| (u.x, u.y))
                    .unwrap(),
            )
        };
        for (n, unit) in c.whole_view().unwrap().units.into_iter().enumerate() {
            let (from, at) = home(&c, unit);
            // The place of the unit on the other maps, for whoever has a way there.
            for map in (0..4).filter(|&m| m != from) {
                let by_list = n % 2;
                if by_list == 1 {
                    // As if a city of the person's stood there.
                    let v = c.whole_view().unwrap();
                    let Some(info) = v.city_info.first() else {
                        continue;
                    };
                    let city = engine::human::Entity {
                        slot: info.index,
                        id: info.city_id,
                    };
                    let offer = GotoOffer {
                        city,
                        at: place_on(map, at),
                        marks: Default::default(),
                    };
                    let list = GotoList {
                        offers: vec![offer],
                        show_all: false,
                    };
                    c.show_map(from);
                    c.open(Modal::GoTo { unit, list });
                    let (slot, label) = c.current_choices()[0].clone();
                    assert!(
                        label.ends_with(&format!(" — {}", c.map_name(map))),
                        "{label}"
                    );
                    c.choice = Some(slot);
                    key(&mut c, "Enter");
                } else {
                    c.goto_pick = Some(unit);
                    c.show_map(map);
                    assert_eq!(c.goto_pick, Some(unit), "the map may be changed meanwhile");
                    c.goto_pick = None;
                    c.status = c
                        .order(Command::GoTo { unit, to: at })
                        .map_or_else(|why| why, |()| c.status.clone());
                }
                let order = format!(" goto {} ", unit.slot);
                let saved = c.checkpoint().unwrap();
                let line = saved.lines().rfind(|l| l.contains(&order));
                let there = |l: &str| match map {
                    0 => !l.contains('@'),
                    _ => l.contains(&format!("@{map}")),
                };
                if line.is_some_and(there) {
                    gone[by_list] += 1;
                    let waits = home(&c, c.active.unwrap());
                    assert_eq!(
                        c.map_shown, waits.0,
                        "the map with the unit in hand is in sight"
                    );
                    break;
                }
                assert_eq!(home(&c, unit), (from, at), "{}", c.status);
                c.modal = None;
            }
        }
    }
    println!("{} by a tile, {} by the list", gone[0], gone[1]);
    assert!(gone[0] > 0 && gone[1] > 0);
}

/// In a city `n` asks for a city on another map, or says by the building's own name why there is none.
#[test]
fn a_city_sends_a_unit_to_another_map() {
    let scratch = tempfile::tempdir().unwrap();
    let mut told = 0;
    for civ in 1..8 {
        let Some(mut c) = midgard(scratch.path().join("saves"), civ) else {
            return;
        };
        let v = c.whole_view().unwrap();
        let home = v
            .observation
            .cities
            .iter()
            .find(|c| c.owner == civ)
            .cloned();
        let Some(home) = home else {
            continue;
        };
        let stands = |e: &&engine::human::Entity| {
            let mut units = v.observation.units.iter();
            units.any(|u| u.index == e.slot && (u.x, u.y) == (home.x, home.y))
        };
        let Some(&unit) = v.units.iter().find(stands) else {
            continue;
        };
        c.active = Some(unit);
        c.center();
        key(&mut c, "n");
        assert!(c.modal.is_none());
        assert!(c.status.contains("Astral Portal"), "{}", c.status);
        told += 1;
        // The box as it is where both cities have one.
        let city = engine::human::Entity {
            slot: home.index,
            id: v
                .city_info
                .iter()
                .find(|c| c.index == home.index)
                .unwrap()
                .city_id,
        };
        let cities = vec![(city, "Asgard — Cloud World".to_string())];
        c.open(Modal::CityTransport { unit, cities });
        assert!(
            has(&c, "Select Target City For Transport"),
            "{:?}",
            texts(&c)
        );
        assert!(has(&c, "Asgard — Cloud World"));
        c.choice = Some(city.slot as i32);
        key(&mut c, "Enter");
        assert!(c.modal.is_none());
        assert!(!c.checkpoint().unwrap().contains(" transport "), "refused");
    }
    assert!(told > 0);
}
