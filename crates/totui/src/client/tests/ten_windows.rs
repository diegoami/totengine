//! The ten report windows: what they show, and that everything in them has its own place.
use super::*;
use crate::client::ledger::{self, Page, PAGES};

type Place = (f64, f64, f64, f64);

fn apart(a: Place, b: Place) -> bool {
    a.0 + a.2 <= b.0 + 0.5
        || b.0 + b.2 <= a.0 + 0.5
        || a.1 + a.3 <= b.1 + 0.5
        || b.1 + b.3 <= a.1 + 0.5
}

/// Every text in the open window stays in it and lies on no other text, no foreign button and no picture.
fn assert_places(c: &Client, whose: &str) {
    let dx = c.dx();
    let (x, y, w, h) = ledger::WINDOW;
    let window = (x + dx, y, w, h);
    let draws = c.frame().draws;
    let begins =
        |d: &Draw| matches!(d, Draw::Rect { x, y, w, h, .. } if (*x, *y, *w, *h) == window);
    let from = draws.iter().position(begins).expect("a report is open");
    let mut buttons = c.buttons();
    buttons.retain(|b| !matches!(b.action, Action::Menu(_)));
    let mut texts: Vec<(Place, String)> = Vec::new();
    let mut pictures = Vec::new();
    for d in &draws[from..] {
        match d {
            // The clients' own line at the bottom of the stage.
            Draw::Text { y, .. } if *y == 744. => (),
            // The menus over the window.
            Draw::Text { y, .. } if *y < chrome::MENU_H => (),
            Draw::Text { color, .. } if color == style::SHADOW => (),
            Draw::Text {
                x, y, text, size, ..
            } => {
                let s = f64::from(*size);
                let place = (*x, *y + s * 0.15, ledger::width(text, *size), s * 0.95);
                texts.push((place, text.clone()));
            }
            Draw::Sprite { x, y, w, h, sprite } if !sprite.starts_with("backdrop-") => {
                pictures.push(((*x, *y, *w, *h), sprite.clone()));
                assert!(c.picture(sprite).is_some(), "{whose}: no picture {sprite}");
            }
            _ => (),
        }
    }
    assert!(texts.len() > buttons.len(), "{whose}: only buttons");
    for (i, (place, words)) in texts.iter().enumerate() {
        let inside = place.0 >= window.0 + 4.
            && place.0 + place.2 <= window.0 + window.2 - 4.
            && place.1 >= window.1
            && place.1 + place.3 <= window.1 + window.3;
        assert!(inside, "{whose}: \"{words}\" leaves the window: {place:?}");
        for (other, said) in &texts[..i] {
            assert!(apart(*place, *other), "{whose}: \"{words}\" on \"{said}\"");
        }
        for (picture, name) in &pictures {
            assert!(apart(*place, *picture), "{whose}: \"{words}\" on {name}");
        }
        for b in &buttons {
            let all = (b.x, b.y, b.w, b.h);
            let own = *words == b.label && b.contains(place.0, place.1);
            let within = place.0 + place.2 <= b.x + b.w;
            assert!(
                own && within || !own && apart(*place, all),
                "{whose}: \"{words}\" and [{}]",
                b.label
            );
        }
    }
    for (i, b) in buttons.iter().enumerate() {
        for other in &buttons[..i] {
            let (one, two) = ((b.x, b.y, b.w, b.h), (other.x, other.y, other.w, other.h));
            assert!(
                apart(one, two),
                "{whose}: [{}] on [{}]",
                b.label,
                other.label
            );
        }
        let label = texts.iter().any(|t| t.1 == b.label);
        assert!(label, "{whose}: [{}] has no words", b.label);
    }
    for (p, name) in &pictures {
        let inside =
            p.0 >= window.0 && p.0 + p.2 <= window.0 + window.2 && p.1 + p.3 <= ledger::KEYS_Y;
        assert!(inside, "{whose}: {name} leaves the window");
    }
}

fn open_page(c: &mut Client, page: Page) {
    match page {
        Page::Foreign => c.open_minister(),
        Page::Science => c.open(Modal::Science),
        Page::Of(family) => {
            c.open(Modal::Report {
                family,
                sort: 0,
                descending: false,
                selected: 0,
            });
            c.report_select(0);
        }
    }
}

/// All ten, from the first page to the last, at the narrow stage and at a wide one.
fn assert_ten_windows(c: &mut Client, whose: &str) {
    for (key, _, page) in PAGES {
        for wide in [1024, 1792] {
            input(
                c,
                Input::Display {
                    width: wide,
                    fullscreen: false,
                },
            );
            open_page(c, page);
            for turn in 0..60 {
                assert_places(c, &format!("{whose}, {key}, {turn}, {wide}"));
                let before = serde_json::to_string(&c.frame().draws).unwrap();
                let _ = c.key("PageDown");
                if serde_json::to_string(&c.frame().draws).unwrap() == before {
                    break;
                }
            }
        }
    }
}

/// The scenarios of the installation, dealt out to as many threads as the machine has.
#[test]
fn the_ten_windows_fit_in_every_installed_scenario() {
    let Ok(home) = std::env::var("CIVTOT_HOME") else {
        return;
    };
    let files = crate::resources::list_scenarios(Path::new(&home));
    let files: Vec<_> = files
        .into_iter()
        .filter(|f| f.to_lowercase().ends_with(".scn"))
        .collect();
    let threads = std::thread::available_parallelism().map_or(1, |n| n.get());
    let opened = std::sync::atomic::AtomicUsize::new(0);
    std::thread::scope(|s| {
        for t in 0..threads {
            let (files, home, opened) = (&files, &home, &opened);
            s.spawn(move || {
                let scratch = tempfile::tempdir().unwrap();
                for path in files.iter().skip(t).step_by(threads) {
                    let mut c = seeded_client(home.clone(), scratch.path().join("saves"));
                    if c.pick_scenario(path).is_err() {
                        continue;
                    }
                    key(&mut c, "Enter");
                    if c.view().is_none() {
                        continue;
                    }
                    assert_ten_windows(&mut c, path);
                    opened.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                }
            });
        }
    });
    let opened = opened.into_inner();
    eprintln!("{opened} of {} scenarios", files.len());
    assert!(opened > files.len() / 2, "{opened} of {}", files.len());
}

/// Without an installation: the plain stone, no picture that is not there, and the same places.
#[test]
fn the_ten_windows_fit_without_an_installation() {
    let f = Fixture::new();
    let mut c = f.client();
    start(&mut c);
    founding(&mut c);
    assert_ten_windows(&mut c, "the open demo");
    let backdrop =
        |d: &Draw| matches!(d, Draw::Sprite { sprite, .. } if sprite.starts_with("backdrop-"));
    assert!(!c.frame().draws.iter().any(backdrop));
}

/// From each window every other can be had, by its tab and by its key.
#[test]
fn a_tab_or_a_key_leads_from_one_report_to_another() {
    let f = Fixture::new();
    let mut c = f.client();
    start(&mut c);
    founding(&mut c);
    key(&mut c, "F1");
    for (key_name, name, page) in PAGES.iter().chain(PAGES.iter().rev()) {
        button(&mut c, &format!("{key_name} {name}"));
        assert_eq!(c.page_open(), Some(*page), "{}", c.status);
        for (other, _, to) in PAGES {
            key(&mut c, other);
            assert_eq!(c.page_open(), Some(to), "{}", c.status);
        }
    }
}

/// Every advance a civ knows is on one of the pages.
#[test]
fn the_science_advisor_shows_all_advances_one_knows() {
    let Ok(home) = std::env::var("CIVTOT_HOME") else {
        return;
    };
    let scratch = tempfile::tempdir().unwrap();
    let mut c = seeded_client(home, scratch.path().join("saves"));
    if c.pick_scenario("FallRome/ROMFALL.scn").is_err() {
        return;
    }
    key(&mut c, "Enter");
    open_page(&mut c, Page::Science);
    let v = c.view().unwrap();
    let known = c.known_list(&v);
    assert!(known.len() > 40);
    let mut shown = std::collections::BTreeSet::new();
    for _ in 0..c.science_pages() {
        shown.extend(texts_of(&c));
        key(&mut c, "PageDown");
    }
    for t in known {
        let name = c.tech_name(t);
        assert!(shown.contains(&name), "{name}");
    }
}

/// Each window has the picture that the original opens it with.
#[test]
fn native_report_pictures() {
    let probe = include_str!("../../../../../docs/evidence/report-windows.json");
    let probe: serde_json::Value = serde_json::from_str(probe).unwrap();
    let names = [
        "city status",
        "defense",
        "intelligence",
        "attitude",
        "trade",
        "science",
        "wonders",
        "top five",
        "score",
        "demographics",
    ];
    for ((_, _, page), name) in PAGES.into_iter().zip(names) {
        let picture = &probe["windows"][name]["picture"];
        assert_eq!(*picture, page.number() + 49, "{name}");
    }
}
