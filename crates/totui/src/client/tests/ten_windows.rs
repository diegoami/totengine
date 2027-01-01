//! The ten report windows: what they show, and that everything in them has its own place.
use super::*;
use crate::client::ledger::{self, Page, PAGES};

pub(super) type Place = (f64, f64, f64, f64);

pub(super) fn apart(a: Place, b: Place) -> bool {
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
            Draw::Text { color, .. } if color == style::letter_shadow() => (),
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

fn assert_all_pages(c: &mut Client, whose: &str) {
    for turn in 0..60 {
        assert_places(c, &format!("{whose}, {turn}"));
        let before = serde_json::to_string(&c.frame().draws).unwrap();
        let _ = c.key("PageDown");
        if serde_json::to_string(&c.frame().draws).unwrap() == before {
            break;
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
                    tall: 768.,
                },
            );
            c.second_page = false;
            open_page(c, page);
            assert_all_pages(c, &format!("{whose}, {key}, {wide}"));
            let _ = c.key("v");
            if c.second_page {
                assert_all_pages(c, &format!("{whose}, {key}, the other page, {wide}"));
            }
        }
    }
}

/// Begins every scenario of the installation and looks at it, dealt out to as many threads as the machine has.
pub(super) fn in_every_scenario(look: impl Fn(&mut Client, &str) + Sync) {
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
            let (files, home, opened, look) = (&files, &home, &opened, &look);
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
                    look(&mut c, path);
                    opened.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                }
            });
        }
    });
    let opened = opened.into_inner();
    eprintln!("{opened} of {} scenarios", files.len());
    assert!(opened > files.len() / 2, "{opened} of {}", files.len());
}

#[test]
fn the_ten_windows_fit_in_every_installed_scenario() {
    in_every_scenario(assert_ten_windows);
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

/// The Fall of Rome as the West Romans, or nothing without an installation.
fn rome(scratch: &Path) -> Option<Client> {
    let home = std::env::var("CIVTOT_HOME").ok()?;
    let mut c = seeded_client(home, scratch.join("saves"));
    c.pick_scenario("FallRome/ROMFALL.scn").ok()?;
    key(&mut c, "Enter");
    c.view()?;
    Some(c)
}

/// A face for every citizen, happy ones first; and the kinds of buildings cost together what the cities pay.
#[test]
fn the_faces_and_the_upkeep_add_up() {
    let scratch = tempfile::tempdir().unwrap();
    let Some(c) = rome(scratch.path()) else {
        return;
    };
    let faces = c.report_table(ReportFamily::Attitude).unwrap();
    assert!(faces.rows.len() > 40);
    for row in &faces.rows {
        let size: usize = ledger::said(&row.cells[1]).parse().unwrap();
        let names: Vec<_> = row.cells[2]
            .iter()
            .filter_map(|p| match &p.look {
                ledger::Look::Picture(name, ..) => Some(name.as_str()),
                _ => None,
            })
            .collect();
        assert_eq!(names.len(), size, "{}", ledger::said(&row.cells[0]));
        let happy: usize = ledger::said(&row.cells[3]).parse().unwrap();
        let column = |n: &str| n.rsplit('-').next().unwrap().parse::<u8>().unwrap();
        assert_eq!(names.iter().filter(|n| column(n) < 2).count(), happy);
        assert!(names.is_sorted_by_key(|n| column(n) / 2));
    }
    let l = c.loaded.as_ref().unwrap();
    let engine::human::Report::Trade { totals, upkeep, .. } =
        l.session.any_report(ReportFamily::Trade)
    else {
        panic!("the trade report")
    };
    assert!(upkeep.len() > 10 && upkeep.iter().all(|u| u.each > 0));
    let sum: i32 = upkeep.iter().map(|u| u.count * u.each).sum();
    assert_eq!(sum, totals.upkeep);
    // And each cost stands there whole, however long the building's name is.
    let trade = c.report_table(ReportFamily::Trade).unwrap();
    for (u, (_, _, room, cell)) in upkeep.iter().zip(&trade.side[1..]) {
        let words = ledger::said(cell);
        assert!(
            words.ends_with(&format!(" ({})", u.count * u.each)),
            "{words}"
        );
        assert_eq!(ledger::cut(&words, style::TYPE_SMALL, room - 34.), words);
    }
}

/// Another civ's losses stand on the page as long as an embassy tells of them, and no longer.
#[test]
fn the_losses_of_others_need_an_embassy() {
    let scratch = tempfile::tempdir().unwrap();
    let Some(mut c) = rome(scratch.path()) else {
        return;
    };
    let own = c.view().unwrap().observation.civ;
    let session = &mut c.loaded.as_mut().unwrap().session;
    let known = session.foreign_report().civs.into_iter();
    let known: Vec<u8> = known.filter(|k| k.known.is_some()).map(|k| k.civ).collect();
    let other = *known.first().expect("an embassy at the start");
    session.edit_world_for_tests(|w, _| {
        w.ai_state.casualties[usize::from(own)][2] = 3;
        w.ai_state.casualties[usize::from(other)][4] = 7;
    });
    let losses = session.losses();
    assert_eq!(losses.civs[0], own);
    assert_eq!(losses.rows.len(), 2);
    assert_eq!((losses.rows[0].0, losses.rows[0].1[0]), (2, 3));
    c.action(Action::Report(ReportFamily::Defense)).unwrap();
    key(&mut c, "v");
    assert!(texts_of(&c).contains(&"7".to_string()));
    assert_places(&c, "the losses");
    let session = &mut c.loaded.as_mut().unwrap().session;
    session.edit_world_for_tests(|w, _| {
        for words in &mut w.diplomacy {
            words.iter_mut().for_each(|w| *w &= !0x80);
        }
        w.wonders[9] = -1;
        w.wonders[24] = -1;
    });
    let losses = session.losses();
    assert_eq!((losses.civs.len(), losses.rows.len()), (1, 1));
    key(&mut c, "v");
    assert!(!c.second_page);
}

/// The Fall of Rome at its start: the fifth of the top five is the smaller city with a wonder, and the score window says how
/// the objectives stand.
#[test]
fn the_first_five_and_the_objectives_of_rome() {
    let scratch = tempfile::tempdir().unwrap();
    let Some(mut c) = rome(scratch.path()) else {
        return;
    };
    c.action(Action::Report(ReportFamily::RankedCities))
        .unwrap();
    let five = c.report_table(ReportFamily::RankedCities).unwrap();
    let names = five.rows.iter().map(|r| ledger::said(&r.cells[1]));
    let names: Vec<String> = names.collect();
    assert_eq!(
        names,
        [
            "Roma",
            "Carthago",
            "Constantinople",
            "Memphis",
            "Mediolanum"
        ]
    );
    assert_eq!(ledger::said(&five.rows[4].cells[3]), "10");
    // Enter opens a city of one's own; another's has nothing to open.
    assert!(five.rows[0].city.is_some() && five.rows[2].city.is_none());
    key(&mut c, "Enter");
    assert!(c.city_open);
    key(&mut c, "Escape");
    key(&mut c, "F9");
    let said = texts_of(&c);
    for line in [
        "Total Objectives: 100",
        "West Roman Objectives: 35",
        "West Roman Decisive Victory: 42",
        "West Roman Marginal Victory: 37",
        "West Roman Marginal Defeat: 31",
        "West Roman Decisive Defeat: 26",
        "West Roman Stalemate",
    ] {
        assert!(said.contains(&line.to_string()), "{line}: {said:?}");
    }
    // On the other page nobody's gold is told without an embassy.
    key(&mut c, "v");
    let known = c.loaded.as_ref().unwrap().session.foreign_report().civs;
    let known = 1 + known.iter().filter(|k| k.known.is_some()).count();
    let all = c.report_table(ReportFamily::Score).unwrap();
    let told = all.rows.iter().filter(|r| ledger::said(&r.cells[4]) != "–");
    assert_eq!(told.count(), known);
    assert!(all.rows.len() > known);
    key(&mut c, "Enter");
    assert!(c.modal.is_none());
}

/// A lost wonder is told apart from those of a red civ, and of any other: dim, struck through, and without a frame in
/// anybody's colour. West Rome is red, and the Great Library is lost from the start.
#[test]
fn a_lost_wonder_looks_like_nobodys() {
    let scratch = tempfile::tempdir().unwrap();
    let Some(mut c) = rome(scratch.path()) else {
        return;
    };
    let own = c.view().unwrap().observation.civ;
    assert_eq!(watch::color(own), watch::color(1), "the red one");
    let table = c.report_table(ReportFamily::Wonders).unwrap();
    let (mut lost, mut mine) = (0, 0);
    for row in &table.rows {
        let frame = row.frame.unwrap();
        match &row.cells[0][0].look {
            ledger::Look::Struck(name, _, [letters, _]) => {
                assert_eq!(name, "Great Library");
                assert!((0..8).all(|k| *letters != watch::letters(k) && frame != watch::color(k)));
                lost += 1;
            }
            ledger::Look::Words(_, _, letters) if frame == watch::color(own) => {
                assert_eq!(*letters, watch::letters(own));
                mine += 1;
            }
            _ => (),
        }
    }
    assert!(lost == 1 && mine > 3, "{lost} {mine}");
    c.action(Action::Report(ReportFamily::Wonders)).unwrap();
    assert_places(&c, "a lost wonder");
}

/// A leader has the title of the own row in `@LEADERS` before that of the government: the Huns' is a warlord, and West
/// Rome's an emperor, both under a monarchy. The Constantine scenario's file has titles of its own.
#[test]
fn leaders_have_the_titles_of_their_own_rows() {
    let scratch = tempfile::tempdir().unwrap();
    let Some(mut c) = rome(scratch.path()) else {
        return;
    };
    c.open_minister();
    let said = texts_of(&c);
    for leader in [
        "Warlord Rugila of the Huns",
        "King Hengist of the Anglo-Saxons",
    ] {
        assert!(said.contains(&leader.to_string()), "{leader}: {said:?}");
    }
    assert_eq!(c.ruler_title(&c.view().unwrap()), "Emperor");
    let rules = c.loaded.as_ref().unwrap().session.rules_in_force();
    let title = |leader, government| leader::titles(rules, leader, government).unwrap()[0].clone();
    assert_eq!(title(Some(13), 2), "Warlord");
    assert_eq!(title(Some(13), 1), title(None, 1));
    let home = std::env::var("CIVTOT_HOME").unwrap();
    let file = Path::new(&home).join("Scenario/ToT_Constantine/Const.scn");
    if let Ok(file) = fs::read(file) {
        assert_eq!(leader::stored_titles(&file)[1][2], "Caesar");
    }
}

/// A choice that waits, here the first advance, keeps no report closed, and is still there afterwards.
#[test]
fn reports_open_while_a_choice_waits() {
    let f = Fixture::new();
    let mut c = f.client();
    button(&mut c, "Start game");
    let waits = |c: &Client| c.view().is_some_and(|v| v.decision.is_some());
    assert!(waits(&c), "{}", c.status);
    key(&mut c, "Escape");
    assert!(c.modal.is_none() && waits(&c), "{}", c.status);
    for menu in [4, 5] {
        for (row, item) in c.menu_items(menu).into_iter().enumerate() {
            let Ok(Action::Report(family)) = item.action else {
                continue;
            };
            menu_entry(&mut c, menu, row);
            assert!(
                matches!(c.modal, Some(Modal::Report { family: open, .. }) if open == family),
                "{family:?}: {}",
                c.status
            );
            key(&mut c, "Escape");
            assert!(c.modal.is_none() && waits(&c), "{family:?}: {}", c.status);
        }
    }
}

/// The Fall of Rome as it begins, for the West Romans: what the original's own sums make of the file, once the player's
/// cities have been worked. The scenario's opening events draw lots, so the seed is given: with 7 nobody appears, with 5 a
/// warlord of the Francs, who stands on a square that would be counted.
#[test]
fn demographics_of_the_fall_of_rome() {
    use engine::demographics::Line;
    let Ok(home) = std::env::var("CIVTOT_HOME") else {
        return;
    };
    let home = std::path::Path::new(&home);
    let loaded = crate::resources::Resources::load_scenario(home, "FallRome/ROMFALL.scn");
    let Ok((resources, files)) = loaded else {
        return;
    };
    let identity = resources.scenario_identity();
    let policy = engine::campaign::AiPolicy::OriginalUnits1;
    for (seed, appear, squares) in [(7, 0, 1004), (5, 1, 1003)] {
        let session = crate::seat::begin(&resources, &files, 1, policy, seed, &identity).unwrap();
        assert_eq!(session.view().event_texts.len(), appear, "seed {seed}");
        let report = session.any_report(engine::human::ReportFamily::Demographics);
        let engine::human::Report::Demographics(shown) = report else {
            panic!()
        };
        let of = |line| shown.iter().find(|s| s.line == line).unwrap();
        let (land, productivity) = (of(Line::Land), of(Line::Productivity));
        assert_eq!((land.own, land.rank), (squares, 2), "seed {seed}");
        assert_eq!((productivity.own, productivity.rank), (52, 2));
    }
}
