//! The start screen, saving and loading: every state of them in its room, and what they do.
use super::*;
use crate::client::gallery::{Go, Sort, Stage};

const ROME: &str = "FallRome/ROMFALL.scn";
const WIDTHS: [u32; 3] = [1024, 1365, 1792];

type Place = (f64, f64, f64, f64);

fn home() -> Option<String> {
    let home = std::env::var("CIVTOT_HOME").ok()?;
    Path::new(&home).join(ROME).is_file().then_some(home)
}

fn apart(p: Place, q: Place) -> bool {
    p.0 + p.2 <= q.0 || q.0 + q.2 <= p.0 || p.1 + p.3 <= q.1 || q.1 + q.3 <= p.1
}

fn within(p: Place, q: Place) -> bool {
    p.0 >= q.0 && p.1 >= q.1 && p.0 + p.2 <= q.0 + q.2 && p.1 + p.3 <= q.1 + q.3
}

/// Everything of the screen has its own place on every stage, with letters as wide as those of DejaVu Serif come out.
fn laid_out(c: &mut Client, what: &str) {
    for width in WIDTHS {
        let id = c.receipts.len() as u64 + 1;
        let fullscreen = false;
        c.input(
            c.revision,
            id,
            Input::Display {
                width,
                fullscreen,
                tall: 768.,
            },
        )
        .unwrap();
        let what = format!("{what}, {width} wide");
        assert_no_overlaps(c, &what);
        let frame = c.frame();
        let stage = (0., 0., f64::from(width), 768.);
        let mut places: Vec<(Place, String)> = Vec::new();
        // A box over a game has the map behind it: it begins with its title.
        let title = |d: &Draw| matches!(d, Draw::Text { text, .. } if text.ends_with(" game"));
        let begins = match c.loaded {
            Some(_) => frame.draws.iter().position(title).unwrap(),
            None => 0,
        };
        for d in &frame.draws[begins..] {
            if let Draw::Text {
                x, y, text, size, ..
            } = d
            {
                if text.is_empty() {
                    continue;
                }
                let wide = style::letters_width(text, *size) * style::WIDEST;
                places.push(((*x, *y, wide, f64::from(*size)), text.clone()));
            }
        }
        let mut boxes: Vec<(Place, String)> = c
            .buttons()
            .into_iter()
            .map(|b| ((b.x, b.y, b.w, b.h), b.label))
            .collect();
        if let Some(e) = &frame.entry {
            let place = (e.x, e.y, e.w, e.h);
            for (b, label) in &boxes {
                assert!(apart(*b, place), "{what}: {label} on the field");
            }
            boxes.push((place, "the field".into()));
        }
        for (b, label) in &boxes {
            assert!(within(*b, stage), "{what}: {label} leaves the stage");
        }
        for (i, (p, text)) in places.iter().enumerate() {
            assert!(within(*p, stage), "{what}: {text} leaves the stage");
            for (q, other) in &places[i + 1..] {
                assert!(apart(*p, *q), "{what}: {text} on {other}");
            }
            for (b, label) in &boxes {
                let fits = apart(*p, *b) || within(*p, *b);
                assert!(fits, "{what}: {text} over the edge of {label}");
            }
        }
        // No button's words are missing, and each picture is there when it is asked for.
        for d in &frame.draws {
            if let Draw::Sprite { sprite, w, h, .. } = d {
                let ours = ["card", "hero", "head", "back", "box"];
                if width == WIDTHS[0]
                    && ours
                        .iter()
                        .any(|o| sprite.starts_with(&format!("title-{o}-")))
                {
                    let picture = c.picture(sprite).unwrap_or_else(|| panic!("{sprite}"));
                    assert!(f64::from(picture.w) <= w * 1.51 && f64::from(picture.h) <= h * 1.51);
                }
            }
        }
    }
}

fn labels(c: &Client) -> Vec<String> {
    c.buttons().into_iter().map(|b| b.label).collect()
}

fn cards(c: &Client) -> Vec<String> {
    let all = c.buttons().into_iter();
    let card = |b: &Button| matches!(b.action, Action::Gallery(Go::Card(_))) && b.y > 380.;
    all.filter(card).map(|b| b.label).collect()
}

/// All cards by their places in the catalogue, in the order in which one comes to them by scrolling down.
fn whole_list(c: &mut Client) -> Vec<usize> {
    let mut out = Vec::new();
    c.scroll_cards(0);
    loop {
        for b in c.buttons() {
            match b.action {
                Action::Gallery(Go::Card(n)) if b.y > 380. && !out.contains(&n) => out.push(n),
                _ => {}
            }
        }
        let row = c.card_row;
        c.scroll_cards(row + 1);
        if c.card_row == row {
            c.scroll_cards(0);
            return out;
        }
    }
}

fn focused(c: &Client) -> String {
    labels(c).swap_remove(c.focus_button)
}

fn shows(c: &Client, words: &str) -> bool {
    let has = |d: &Draw| matches!(d, Draw::Text { text, .. } if text.contains(words));
    c.frame().draws.iter().any(has)
}

fn typed(c: &mut Client, words: &str) {
    for letter in words.chars() {
        key(c, &letter.to_string());
    }
}

fn save_as(c: &mut Client, name: &str) {
    while matches!(c.modal, Some(Modal::Notice { .. } | Modal::Reading(_))) {
        key(c, "Enter");
    }
    key(c, "Ctrl+s");
    edit(c, name);
    key(c, "Enter");
    assert_eq!(c.status, format!("Game saved: {name}"));
}

/// An installation of ours with `many` scenarios; every third has a picture, of which one is spoilt.
fn many(f: &Fixture, many: usize) {
    let save = engine::tests_support::synthetic_save_bytes();
    for n in 0..many {
        let folder = f.rules_root().join(format!("Scenario/S{n:03}"));
        fs::create_dir_all(&folder).unwrap();
        fs::write(folder.join(format!("Quest{n:03}.scn")), &save).unwrap();
        // Else they would be copies of one another.
        fs::write(folder.join("Events.txt"), "@".repeat(n + 1)).unwrap();
        let picture = folder.join("Title.gif");
        match n {
            0 => fs::write(picture, b"GIF89a and no more").unwrap(),
            n if n % 3 == 0 => {
                let color = image::Rgba([n as u8, 90, 200, 255]);
                let whole = image::RgbaImage::from_pixel(300, 200, color);
                whole.save(picture).unwrap();
            }
            _ => {}
        }
    }
    // A saved game is no scenario.
    fs::write(f.rules_root().join("Scenario/S000/Old.sav"), &save).unwrap();
}

#[test]
fn without_an_installation_it_asks_for_the_folder() {
    let f = Fixture::new();
    many(&f, 2);
    let none = f.rules_root().join("empty");
    fs::create_dir(&none).unwrap();
    let saves = none.join("saves");
    let mut c = Client::with_fallback(String::new(), saves.clone(), None);
    laid_out(&mut c, "no installation");
    assert_eq!(focused(&c), "Start open demo");
    assert!(shows(&c, "Type the folder in which it is installed"));
    let field = c.entry_meta().unwrap();
    assert_eq!(field.id, "home");
    // A folder without the game says so and stays to be corrected.
    edit(&mut c, none.to_str().unwrap());
    key(&mut c, "Enter");
    assert!(
        c.status.starts_with("Test of Time is not in"),
        "{}",
        c.status
    );
    assert_eq!(c.entry_meta().unwrap().value, none.to_str().unwrap());
    laid_out(&mut c, "a wrong folder");
    // The right one, with the quotes that a copied path has.
    edit(&mut c, &format!(" \"{}\" ", f.rules_root().display()));
    key(&mut c, "Enter");
    assert!(c.entry_meta().is_none(), "{}", c.status);
    assert_eq!(cards(&c), ["Quest000", "Quest001"]);
    laid_out(&mut c, "the folder is found");
    // It is remembered.
    let again = Client::with_fallback(String::new(), saves, None);
    assert_eq!(cards(&again).len(), 2);
}

#[test]
fn an_installation_without_scenarios_offers_a_new_world() {
    let f = Fixture::new();
    let mut c = f.client();
    laid_out(&mut c, "no scenarios");
    assert_eq!(focused(&c), "Play");
    assert!(shows(&c, "has no scenarios yet"));
    key(&mut c, "Enter");
    assert!(matches!(c.modal, Some(Modal::Wizard)), "{}", c.status);
    key(&mut c, "Escape");
    assert!(c.in_gallery());
}

/// The bar beside the cards as an adapter sees it.
fn bar(c: &Client) -> Option<crate::client::bars::Bar> {
    c.frame().hand.and_then(|h| h.bars[1])
}

fn at_top(c: &Client) -> String {
    cards(c).swap_remove(0)
}

#[test]
fn a_long_list_has_a_scroll_bar_and_a_search() {
    use crate::client::hand::{Drag, Grip};
    let f = Fixture::new();
    many(&f, 123);
    let mut c = f.client();
    assert_eq!(cards(&c).len(), 10);
    laid_out(&mut c, "the first rows");
    // The wheel goes by one row, the keys by as many as are seen; at the ends they stay.
    let wheel = |c: &mut Client, delta| {
        let (x, y) = (300., 500.);
        input(c, Input::Wheel { x, y, delta });
    };
    wheel(&mut c, 1);
    assert_eq!(at_top(&c), "Quest005");
    key(&mut c, "PageDown");
    assert_eq!(at_top(&c), "Quest015");
    key(&mut c, "PageUp");
    key(&mut c, "PageUp");
    assert_eq!(at_top(&c), "Quest000");
    key(&mut c, "PageUp");
    wheel(&mut c, -1);
    assert_eq!(at_top(&c), "Quest000");
    for _ in 0..20 {
        key(&mut c, "PageDown");
    }
    let last = ["Quest115", "Quest116", "Quest117", "Quest118", "Quest119"];
    let last = last.into_iter().chain(["Quest120", "Quest121", "Quest122"]);
    assert_eq!(cards(&c), last.collect::<Vec<_>>());
    laid_out(&mut c, "the last rows");
    // Turned on at the end it has nothing to take back.
    for _ in 0..3 {
        wheel(&mut c, 1);
    }
    assert_eq!((at_top(&c).as_str(), c.card_row), ("Quest115", 23));
    wheel(&mut c, -1);
    assert_eq!(at_top(&c), "Quest110");
    wheel(&mut c, 1);

    // The thumb stands at the end now. Dragged to the top it shows the first again, and the middle in between.
    let end = bar(&c).unwrap();
    let (x, y, _, h) = end.place;
    assert!((end.from + end.long - y - h).abs() < 1. && end.long >= 28.);
    let drag = |c: &mut Client, to: f64| {
        let hand = c.frame().hand.unwrap();
        let held = hand.bars[1].unwrap();
        assert_eq!(hand.at(x + 3., held.from + 4.), Some(Grip::Down));
        let mut d = Drag::begin(&hand, true, x + 3., held.from + 4.).unwrap();
        let look = d.to(&hand, x + 3., to + 4., false).unwrap();
        input(c, look);
    };
    drag(&mut c, y - 50.);
    assert_eq!(at_top(&c), "Quest000");
    assert_eq!(bar(&c).unwrap().from, y);
    drag(&mut c, y + (h - end.long) / 2.);
    // 25 rows, of which two are seen: 23 steps.
    assert_eq!(at_top(&c), "Quest060");
    // Beside the bar and the cards nothing is held.
    assert_eq!(c.frame().hand.unwrap().at(600., 200.), None);

    // By the arrows: from the end of a row to the next, and the rows come along.
    key(&mut c, "Escape");
    assert_eq!((focused(&c).as_str(), c.card_row), ("Play", 0));
    while focused(&c) != "Quest009" {
        let way = if focused(&c) == "Play" {
            "ArrowDown"
        } else {
            "ArrowRight"
        };
        key(&mut c, way);
    }
    key(&mut c, "ArrowRight");
    assert_eq!(
        (focused(&c).as_str(), at_top(&c).as_str()),
        ("Quest010", "Quest005")
    );
    key(&mut c, "ArrowDown");
    assert_eq!(
        (focused(&c).as_str(), at_top(&c).as_str()),
        ("Quest015", "Quest010")
    );
    key(&mut c, "ArrowLeft");
    assert_eq!(
        (focused(&c).as_str(), at_top(&c).as_str()),
        ("Quest014", "Quest010")
    );
    for _ in 0..2 {
        key(&mut c, "ArrowUp");
    }
    assert_eq!(
        (focused(&c).as_str(), at_top(&c).as_str()),
        ("Quest004", "Quest000")
    );
    key(&mut c, "ArrowUp");
    assert!(!focused(&c).starts_with("Quest"), "out of the cards");
    // The frame stays on its card while that is seen.
    typed(&mut c, "quest");
    key(&mut c, "ArrowDown");
    key(&mut c, "ArrowRight");
    wheel(&mut c, 1);
    let now = |c: &Client| (focused(c), at_top(c));
    assert_eq!(now(&c), ("Quest006".into(), "Quest005".into()));
    wheel(&mut c, 1);
    assert_eq!(now(&c), ("Quest010".into(), "Quest010".into()));
    key(&mut c, "Escape");
    // A search by typing, in any case, by digits too; Enter opens what it finds.
    typed(&mut c, "quest");
    assert_eq!(cards(&c).len(), 10);
    for key_name in ["Digit0", "4", "Digit2"] {
        key(&mut c, key_name);
    }
    assert_eq!(cards(&c), ["Quest042"]);
    assert!(shows(&c, "Search: quest042"));
    assert_eq!(focused(&c), "Quest042");
    key(&mut c, "Shift+s");
    assert!(cards(&c).is_empty() && shows(&c, "No scenario has that"));
    laid_out(&mut c, "nothing found");
    key(&mut c, "Backspace");
    key(&mut c, "Enter");
    assert!(
        matches!(&c.modal, Some(Modal::ScenarioStart(s)) if s.title == "Quest042"),
        "{}",
        c.status
    );
    // Back to the same card, and Esc clears the search.
    key(&mut c, "Escape");
    assert_eq!((focused(&c).as_str(), cards(&c).len()), ("Quest042", 1));
    key(&mut c, "Escape");
    assert_eq!(cards(&c).len(), 10);
    // The spoilt picture leaves the card its quiet colours.
    let spoilt = c.frame().draws.into_iter().find_map(|d| match d {
        Draw::Sprite { sprite, .. } if sprite.starts_with("title-card-") => Some(sprite),
        _ => None,
    });
    assert_eq!(c.picture(&spoilt.unwrap()).unwrap().rgba, [0; 4]);
}

#[test]
fn the_arrows_reach_every_button() {
    let f = Fixture::new();
    many(&f, 9);
    let mut c = f.client();
    let mut seen = std::collections::BTreeSet::new();
    let ways = ["ArrowDown", "ArrowRight", "ArrowUp", "ArrowLeft"];
    // From each button that is reached, all four ways.
    let mut open = vec![c.focus_button];
    while let Some(at) = open.pop() {
        if !seen.insert(at) {
            continue;
        }
        for way in ways {
            c.focus_button = at;
            key(&mut c, way);
            open.push(c.focus_button);
        }
    }
    assert_eq!(
        seen.len(),
        c.buttons().len(),
        "{seen:?} of {:?}",
        labels(&c)
    );
    // Along a row it goes card by card.
    typed(&mut c, "quest");
    key(&mut c, "ArrowRight");
    assert_eq!(focused(&c), "Quest001");
    key(&mut c, "ArrowDown");
    assert_eq!(focused(&c), "Quest006");
}

#[test]
fn the_other_pages_and_boxes_have_room_and_lead_back() {
    let f = Fixture::new();
    let mut c = f.client();
    for (label, stage) in [("Options", Stage::Options), ("Watch", Stage::Watch)] {
        button(&mut c, label);
        assert_eq!(c.stage, stage);
        laid_out(&mut c, label);
        key(&mut c, "Escape");
        assert!(c.in_gallery());
        assert_eq!(focused(&c), "Play");
    }
    // A field on the page of options is typed into until Enter.
    button(&mut c, "Options");
    button(&mut c, "Generated seed");
    laid_out(&mut c, "a field is open");
    edit(&mut c, "12");
    key(&mut c, "Enter");
    assert!(c.entry_meta().is_none() && c.seed == "12" && c.loaded.is_none());
    for label in ["Enhancements…", "Sound and music…"] {
        button(&mut c, label);
        assert!(c.modal.is_some(), "{label}: {}", c.status);
        key(&mut c, "Escape");
        assert_eq!(c.stage, Stage::Options, "{label} leads back");
    }
    key(&mut c, "Escape");
    // Each box of a new game has a picture behind it.
    let mut pictures = std::collections::BTreeSet::new();
    key(&mut c, "Ctrl+n");
    laid_out(&mut c, "the page of a new game");
    let settings = |b: Button| matches!(b.action, Action::Setting(_)).then_some(b.action);
    let settings: Vec<Action> = c.buttons().into_iter().filter_map(settings).collect();
    assert_eq!(settings.len(), 10);
    let mut settings = settings.into_iter();
    loop {
        if c.new_page_open() {
            let Some(next) = settings.next() else {
                break;
            };
            c.action(next).unwrap();
        }
        let back = c.frame().draws.into_iter().find_map(|d| match d {
            Draw::Sprite { sprite, .. } if sprite.starts_with("title-back-") => Some(sprite),
            _ => None,
        });
        let back = back.expect("a picture behind the box");
        assert!(c.picture(&back).unwrap().w > 400);
        pictures.insert(back);
        let step = format!("{:?}", c.wizard.as_ref().unwrap().step());
        laid_out(&mut c, &step);
        key(&mut c, "Enter");
    }
    assert!(pictures.len() >= 4, "{pictures:?}");
}

#[test]
fn what_the_pointer_is_over_brightens() {
    let f = Fixture::new();
    many(&f, 3);
    let mut c = f.client();
    let frame = c.frame();
    assert_eq!(frame.lit.len(), c.buttons().len());
    for b in c.buttons() {
        let over = tip_at(&frame.lit, b.x + 5., b.y + 5.).unwrap();
        assert_eq!((over.x, over.y), (b.x, b.y));
        assert!(!over.draws.is_empty());
    }
    start(&mut c);
    assert!(c.frame().lit.is_empty());
    let js = include_str!("../play.js");
    assert!(js.contains("litUnder()") && js.contains("paintedFrame?.lit"));
}

#[test]
fn saving_proposes_a_name_and_loading_shows_the_newest_first() {
    let f = Fixture::new();
    let mut c = f.client();
    start(&mut c);
    key(&mut c, "Ctrl+s");
    let first = c.entry.clone();
    assert!(!first.is_empty() && c.entry_meta().unwrap().all);
    laid_out(&mut c, "the first save");
    key(&mut c, "Enter");
    assert_eq!(c.status, format!("Game saved: {first}"));
    // The name is taken now: another one is proposed, and the first is shown.
    key(&mut c, "Ctrl+s");
    assert_eq!(c.entry, format!("{first}-2"));
    assert!(shows(&c, "Saved already") && shows(&c, "just now"));
    key(&mut c, "Enter");
    for n in 0..12 {
        save_as(
            &mut c,
            &format!("one-with-a-rather-long-name-of-its-own-{n:02}"),
        );
    }
    key(&mut c, "Ctrl+s");
    laid_out(&mut c, "many saved games");
    key(&mut c, "Escape");
    let saved = c.checkpoint();

    // One of another version, one that is no saved game, and one of the days before the lists.
    let folder = f.saves();
    let text = fs::read_to_string(folder.join(format!("{first}.cth"))).unwrap();
    let ours = format!("engine {}", env!("CARGO_PKG_VERSION"));
    let older = text.replace(&ours, "engine 0.7.1");
    let later = |name: &str, text: &str, seconds: u64| {
        let path = folder.join(format!("{name}.cth"));
        fs::write(&path, text).unwrap();
        let when = std::time::SystemTime::now() + std::time::Duration::from_secs(seconds);
        let file = fs::File::options().write(true).open(path).unwrap();
        file.set_modified(when).unwrap();
    };
    later("plain", &text, 10);
    later("old", &older, 20);
    later("nonsense", "nothing", 30);
    let mut c = f.client();
    button(&mut c, "Load");
    laid_out(&mut c, "the list to load from");
    let offered = |c: &Client| {
        let slots = c.buttons().into_iter();
        let slots = slots.filter(|b| matches!(b.action, Action::Slot(_)));
        slots.map(|b| b.label).collect::<Vec<_>>()
    };
    assert_eq!(offered(&c)[0], "plain", "the newest that can go on");
    assert_eq!(offered(&c).len(), LOAD_ROWS - 2);
    assert_eq!(c.entry, "plain");
    assert!(shows(&c, "of version 0.7.1, cannot go on in this one"));
    assert!(shows(&c, "not a game of ToTEngine"));
    assert!(shows(&c, "A world of its own · "));
    // Its name by hand says the same and opens nothing.
    edit(&mut c, "old");
    key(&mut c, "Enter");
    assert!(c.status.contains("saved by version 0.7.1"), "{}", c.status);
    assert!(c.loaded.is_none() && matches!(c.modal, Some(Modal::Load)));
    button(&mut c, "plain");
    key(&mut c, "Enter");
    assert_eq!(c.checkpoint(), saved, "{}", c.status);
}

/// The words of the game left behind do not stay with the one that is loaded over it.
#[test]
fn a_game_loaded_over_another_begins_with_no_words_of_that_one() {
    let f = Fixture::new();
    let mut c = f.client();
    start(&mut c);
    save_as(&mut c, "one");
    let saved = c.checkpoint();
    let told = "told in the game left behind";
    c.notice_log.push((c.frame().turn.unwrap(), told.into()));
    (c.notice_unread, c.notice_turn) = (true, Some(9));
    (c.event_seen, c.warned) = (99, Some(99));
    c.load_game("one").unwrap();
    assert_eq!(c.checkpoint(), saved);
    assert!(c.notice_log.iter().all(|(_, words)| words != told));
    assert!(c.event_seen != 99 && c.warned != Some(99));
    assert!(c.notice_turn != Some(9));
}

#[test]
fn an_ordinary_game_goes_on_and_begins_anew() {
    let f = Fixture::new();
    let mut c = f.client();
    start(&mut c);
    // Not saved yet: it can only be begun anew.
    let mut d = f.client();
    assert_eq!(focused(&d), "Begin anew");
    assert!(shows(&d, "Last game") && shows(&d, "It was not saved"));
    laid_out(&mut d, "a last game without a save");
    key(&mut c, "Ctrl+s");
    key(&mut c, "Enter");
    let saved = c.checkpoint();
    let mut d = f.client();
    assert_eq!(labels(&d)[..2], ["Continue", "Begin anew"]);
    assert!(shows(&d, "Saved just now"));
    laid_out(&mut d, "a last game");
    key(&mut d, "Enter");
    assert_eq!(d.checkpoint(), saved, "{}", d.status);
    let mut d = f.client();
    button(&mut d, "Begin anew");
    assert!(matches!(d.modal, Some(Modal::Wizard)));
    // Its save has gone, or is of another version.
    let name = storage::last_game(&f.saves()).unwrap().save.unwrap();
    let path = f.saves().join(format!("{name}.cth"));
    let text = fs::read_to_string(&path).unwrap();
    let ours = format!("engine {}", env!("CARGO_PKG_VERSION"));
    fs::write(&path, text.replace(&ours, "engine 0.7.1")).unwrap();
    let mut d = f.client();
    assert_eq!(focused(&d), "Begin anew");
    assert!(shows(&d, "It was saved by version 0.7.1"));
    laid_out(&mut d, "a last game of another version");
    fs::remove_file(path).unwrap();
    assert_eq!(focused(&f.client()), "Begin anew");
    // What is written there by somebody else is nobody's last game.
    let file = f.rules_root().join("last-game.json");
    assert!(file.is_file());
    fs::write(file, "{").unwrap();
    assert_eq!(focused(&f.client()), "Play");
}

/// The game over leads back by one key, from its last screen and from the map behind it.
#[test]
fn after_the_end_one_key_leads_back() {
    let f = Fixture::new();
    let end = || {
        let mut c = f.client();
        start(&mut c);
        key(&mut c, "Ctrl+r");
        button(&mut c, "Yes");
        assert!(matches!(c.modal, Some(Modal::Ending(_))), "{}", c.status);
        c
    };
    let mut c = end();
    if let Some(Modal::Ending(screen)) = &mut c.modal {
        screen.keep = None;
    }
    key(&mut c, "Escape");
    assert!(c.in_gallery() && c.loaded.is_none(), "{}", c.status);
    let mut c = end();
    if let Some(Modal::Ending(screen)) = &mut c.modal {
        screen.keep = None;
    }
    key(&mut c, "Enter");
    assert!(c.loaded.is_some() && c.modal.is_none(), "{}", c.status);
    key(&mut c, "Escape");
    assert!(c.in_gallery() && c.loaded.is_none(), "{}", c.status);
}

#[test]
fn every_installed_scenario_has_a_card_a_page_and_a_place_as_the_last_game() {
    let Some(home) = home() else { return };
    let scratch = tempfile::tempdir().unwrap();
    let saves = scratch.path().join("saves");
    let mut c = seeded_client(home.clone(), saves.clone());
    laid_out(&mut c, "the installation");
    let all = c.catalogue();
    // However many there are, each has its card.
    let mut listed = whole_list(&mut c);
    listed.sort_unstable();
    assert!(listed.into_iter().eq(0..all.scenarios.len()));
    for (n, s) in all.scenarios.iter().enumerate() {
        c.go(Go::Card(n)).unwrap();
        let Some(Modal::ScenarioStart(choice)) = &c.modal else {
            panic!("{}: {}", s.title, c.status);
        };
        assert_eq!(choice.files.len() > 1, s.starts.len() > 1);
        // The card and the page say the same of it.
        let civs = choice.preflight.civs.iter().map(|c| c.name.trim());
        assert!(
            civs.eq(s.sides.iter().map(|n| n.trim())),
            "{}: {:?}",
            s.title,
            s.sides
        );
        let dates = s.dates.as_ref().map(|(_, span)| span.clone());
        assert_eq!(choice.date, dates, "{}", s.title);
        assert!(shows(&c, &s.title) || s.title.len() > 40, "{}", s.title);
        let partner = crate::programs::partner(s.path()).is_some();
        let first = match partner {
            true => "Play together [Enter]",
            false => "Play alone [Enter]",
        };
        assert_eq!(focused(&c), first, "{}", s.title);
        key(&mut c, "Escape");
        // As the last game, without a save, with one, and with objectives held.
        let about = storage::About {
            scenario: Some(s.path().into()),
            title: s.title.clone(),
            side: "The Most Serene Republic of Venice".into(),
            date: "September 1204 A.D.".into(),
            held: Some((12, 30)),
            opponents: String::new(),
            bytes: 0,
        };
        c.last = Some(storage::remember_game(&saves, about, None).unwrap());
        laid_out(&mut c, &format!("{} as the last game", s.title));
        assert!(shows(&c, "12 of 30 objectives held"));
        // Played last, its card comes first in its group; those with a partner stand before the others.
        let with =
            |s: &&crate::resources::gallery::Scenario| crate::programs::partner(s.path()).is_some();
        let at = if partner {
            0
        } else {
            all.scenarios.iter().filter(with).count()
        };
        assert_eq!(whole_list(&mut c)[at], n, "{}", s.title);
    }
}

/// The scenarios that one can play beside a program stand first, in a group of their own, and say how often it has won.
#[test]
fn the_cards_with_a_partner_are_a_group() {
    let Some(home) = home() else { return };
    let scratch = tempfile::tempdir().unwrap();
    let mut c = seeded_client(home, scratch.path().join("saves"));
    let all = c.catalogue();
    let partner = |title: &String| {
        let s = all.scenarios.iter().find(|s| s.title == *title).unwrap();
        crate::programs::partner(s.path())
    };
    let shown = cards(&c);
    let first = shown.iter().take_while(|t| partner(t).is_some()).count();
    assert!(first > 0 && first < shown.len());
    assert!(shown[first..].iter().all(|t| partner(t).is_none()));
    let badges = |c: &Client| {
        let words = texts_of(c).into_iter();
        words.filter(|w| w.starts_with("♦ ")).collect::<Vec<_>>()
    };
    // With the level, on a narrow card too.
    for (stage, begins) in [(1024., "♦ Won"), (1366., "♦ Partner won")] {
        c.stage_w = stage;
        let won = |title: &String| {
            let m = partner(title).unwrap().won().unwrap();
            let level = crate::programs::level(m.difficulty);
            format!("{begins} {} of {} on {level}", m.won, m.of)
        };
        let expected: Vec<String> = cards(&c)
            .iter()
            .filter(|t| partner(t).is_some())
            .map(won)
            .collect();
        assert_eq!(badges(&c), expected, "{stage}");
    }
    c.stage_w = 1024.;
    assert!(shows(&c, "Play with an AI partner") && shows(&c, "Other scenarios"));
    // Of the others alone there is one group, as before.
    typed(&mut c, &shown[first].to_lowercase());
    assert_eq!(badges(&c), [""; 0]);
    assert!(shows(&c, "Scenarios") && !shows(&c, "Play with an AI partner"));
}

/// Several versions have one card: it opens the one played last, and the page has all of them under Version.
#[test]
fn versions_are_chosen_on_the_page() {
    let f = Fixture::new();
    let mut save = engine::tests_support::synthetic_save_bytes();
    save[660] = 0x50;
    save.extend([0; 1453 + 60 + 100]);
    for folder in ["Seeds Assyrians", "Seeds Hittites", "Seeds Roving"] {
        let to = f.rules_root().join("Scenario").join(folder);
        fs::create_dir_all(&to).unwrap();
        fs::write(to.join("Seeds.scn"), &save).unwrap();
        fs::write(to.join("note.txt"), folder).unwrap();
    }
    let mut c = f.client();
    assert_eq!(cards(&c), ["Seeds"]);
    assert!(shows(&c, " · 3 versions"));
    laid_out(&mut c, "versions");
    let path = |c: &Client| match &c.modal {
        Some(Modal::ScenarioStart(choice)) => choice.path.clone(),
        _ => panic!("{}", c.status),
    };
    typed(&mut c, "hittites");
    key(&mut c, "Enter");
    assert_eq!(
        path(&c),
        "Scenario/Seeds Assyrians/Seeds.scn",
        "the first by its folder"
    );
    button(&mut c, "Version: Assyrians");
    laid_out(&mut c, "the versions");
    button(&mut c, "Hittites");
    assert_eq!(path(&c), "Scenario/Seeds Hittites/Seeds.scn");
    assert!(labels(&c)
        .iter()
        .any(|l| l.starts_with("Version: Hittites")));
    button(&mut c, "Play alone");
    assert!(c.loaded.is_some(), "{}", c.status);
    // Next time it is the first.
    let mut d = f.client();
    typed(&mut d, "seeds");
    key(&mut d, "Enter");
    assert_eq!(path(&d), "Scenario/Seeds Hittites/Seeds.scn");
}

/// What the original's AI won, where it was counted: quiet on the card, and an order of the cards.
#[test]
fn the_cards_say_what_the_standard_ai_wins() {
    let f = Fixture::new();
    let mut save = engine::tests_support::synthetic_save_bytes();
    save[660] = 0x50;
    save[680] = 1;
    save.extend([0; 1453 + 60 + 100]);
    for name in ["Draws", "Never", "Uncounted", "Wins"] {
        let to = f.rules_root().join("Scenario").join(name);
        fs::create_dir_all(&to).unwrap();
        fs::write(to.join(format!("{name}.scn")), &save).unwrap();
        fs::write(to.join("note.txt"), name.repeat(2)).unwrap();
    }
    let counted = |name: &str, won: u8, drawn: u8| {
        format!(
            r#"{{"scenario":"Scenario/{name}/{name}.scn","needed":32,"difficulty":5,"barbarians":3,
            "sides":[{{"civ":1,"won":{won},"drawn":{drawn},"of":12,"best":24}},{{"civ":2,"won":0,"drawn":0,"of":12,"best":3}}]}}"#
        )
    };
    let all = [
        counted("Draws", 0, 3),
        counted("Never", 0, 0),
        counted("Wins", 11, 1),
    ];
    let table = format!(
        r#"{{"build":"abc","day":"today","against":"original-units-1","scenarios":[{}]}}"#,
        all.join(",")
    );
    let mut c = f.client();
    assert!(
        !texts_of(&c).join("|").contains("Standard AI"),
        "nothing was counted"
    );
    crate::standard::made_up(&table);
    // In a narrow window the name of the best side has no room.
    assert!(shows(&c, "Standard AI: wins 11 of 12") && !shows(&c, " as "));
    c.stage_w = 1365.;
    for line in [
        "Standard AI as Testers: wins 11 of 12",
        // A longer result leaves out whose it is.
        "Best 24 of 32 points · 3 draws, 9 defeats",
        "Standard AI: best 24 of 32 points · defeat",
    ] {
        assert!(shows(&c, line), "{line}: {:?}", texts_of(&c));
    }
    let gold = |d: &Draw| matches!(d, Draw::Rect { y, h, color, .. } if *y > 392. && *h == 24. && color == style::primary());
    assert!(!c.frame().draws.iter().any(gold), "gold is for partners");
    laid_out(&mut c, "the standard AI on the cards");
    button(&mut c, "what the AI wins");
    assert_eq!(cards(&c), ["Wins", "Draws", "Never", "Uncounted"]);
    assert_eq!(f.client().card_sort, Sort::Wins, "kept");
    // Where another side decides, its victories are the person's defeats, and its defeats victories.
    let mut all = (*c.catalogue()).clone();
    for s in &mut all.scenarios {
        (s.decides, s.meant) = (Some(1), Some(2));
        s.sides = vec!["Testers".into(), "Others".into()];
        s.civs = vec![1, 2];
    }
    c.catalogue.replace(Some(std::rc::Rc::new(all)));
    // So it is where only the deciding side has an entry; one of its own is as it stands.
    let its = r#",{"civ":2,"won":0,"drawn":0,"of":12,"best":3}"#;
    assert!(table.contains(its));
    crate::standard::made_up(&table.replace(its, ""));
    for line in [
        "Standard AI as Others: wins 12 of 12",
        "Standard AI as Others: wins 9 of 12",
        "Standard AI as Others: 1 draw, 11 defeats",
    ] {
        assert!(shows(&c, line), "{line}: {:?}", texts_of(&c));
    }
    assert_eq!(cards(&c), ["Never", "Draws", "Wins", "Uncounted"]);
    // With partners: they stand before all others.
    let Some(home) = home() else { return };
    let scratch = tempfile::tempdir().unwrap();
    let mut c = seeded_client(home, scratch.path().join("saves"));
    button(&mut c, "what the AI wins");
    laid_out(&mut c, "by what the AI wins");
    let all = c.catalogue();
    let partner = |t: &String| {
        let s = all.scenarios.iter().find(|s| s.title == *t).unwrap();
        crate::programs::partner(s.path()).is_some()
    };
    let shown: Vec<bool> = cards(&c).iter().map(partner).collect();
    assert!(shown[0] && shown.is_sorted_by_key(|with| !with));
}

/// By the time in which they play, and by name: kept for the next time, and no group of partners.
#[test]
fn the_scenarios_are_sorted_by_date_and_by_name() {
    let Some(home) = home() else { return };
    let scratch = tempfile::tempdir().unwrap();
    let saves = scratch.path().join("saves");
    let mut c = seeded_client(home.clone(), saves.clone());
    // Before the first game one with a partner stands above.
    assert!(shows(&c, "Scenario") && labels(&c)[0] == "Play");
    let first = cards(&c);
    assert!(shows(&c, "Play with an AI partner") && shows(&c, "Sort:"));
    button(&mut c, "by date");
    assert!(focused(&c) == "by date, oldest first" && !shows(&c, "Play with an AI partner"));
    laid_out(&mut c, "by date");
    let all = c.catalogue();
    let order = |c: &mut Client| {
        // From the first to the last, by the arrows.
        let mut out = vec![at_top(c)];
        c.focus_button = c.buttons().iter().position(|b| b.y >= 392.).unwrap();
        loop {
            let now = focused(c);
            if out.last() != Some(&now) {
                out.push(now);
            }
            let row = c.card_row;
            key(c, "ArrowRight");
            if out.last() == Some(&focused(c)) && row == c.card_row {
                return out;
            }
        }
    };
    let dated = order(&mut c);
    assert_eq!(dated.len(), all.scenarios.len());
    let when = |title: &String| {
        all.scenarios
            .iter()
            .find(|s| s.title == *title)
            .unwrap()
            .when
    };
    let (known, none): (Vec<_>, Vec<_>) = dated.iter().partition(|t| when(t).is_some());
    assert_eq!(
        [known.clone(), none.clone()].concat(),
        dated.iter().collect::<Vec<_>>()
    );
    assert!(known.is_sorted_by_key(|t| when(t)));
    let place = |t: &str| dated.iter().position(|d| d == t);
    assert!(place("Hannibal") < place("Fall of the Roman Empire"));
    // Hel, Bor and the other months of Midgard are none of this world.
    if let Some(midgard) = place("Midgard Scenario") {
        assert!(none.contains(&&dated[midgard]));
        key(&mut c, "PageDown");
        assert!(shows(&c, "No date"));
    }
    // Once more, the other way round; who has no date stays at the end.
    button(&mut c, "by date");
    assert_eq!(c.card_sort.name(), Some("date-back"));
    assert!(labels(&c).contains(&"by date, newest first".to_string()));
    let back = order(&mut c);
    assert!(back[..known.len()].iter().rev().is_sorted_by_key(when));
    assert!(back[known.len()..].iter().eq(none.iter().copied()));
    // The next client begins so, and a search stays in it.
    let mut d = seeded_client(home.clone(), saves.clone());
    assert_eq!(at_top(&d), back[0]);
    button(&mut d, "by name");
    typed(&mut d, "rom");
    let found = cards(&d);
    assert!(
        found.len() > 1 && found.is_sorted_by_key(|t| t.to_lowercase()),
        "{found:?}"
    );
    laid_out(&mut d, "by name");
    let mut e = seeded_client(home, saves);
    assert_eq!(e.card_sort, Sort::Name);
    button(&mut e, "last played");
    assert_eq!(cards(&e), first);
}

/// The card speaks of the side with which the page opens, or opened without a partner.
#[test]
fn the_card_and_the_page_mean_the_same_side() {
    let Some(home) = home() else { return };
    let scratch = tempfile::tempdir().unwrap();
    let mut c = seeded_client(home, scratch.path().join("saves"));
    let all = c.catalogue();
    for s in &all.scenarios {
        c.pick_scenario(s.path()).unwrap();
        let Some(Modal::ScenarioStart(choice)) = &c.modal else {
            panic!("{}", c.status);
        };
        let usual = choice.preflight.civs[choice.usual].civ;
        assert_eq!(
            (s.meant, s.decides),
            (Some(usual), choice.decides),
            "{}",
            s.title
        );
    }
}

/// Before Christ a calendar of months says so, on the card and on the page; the game has it as the original.
#[test]
fn the_cards_say_before_christ() {
    let Some(home) = home() else { return };
    let scratch = tempfile::tempdir().unwrap();
    let mut c = seeded_client(home, scratch.path().join("saves"));
    c.stage_w = 1365.;
    typed(&mut c, "hannibal");
    if cards(&c).is_empty() {
        return;
    }
    assert!(shows(&c, "Oct 219 to Sept 202 B.C."));
    key(&mut c, "Enter");
    assert!(shows(&c, "Oct 219 to Sept 202 B.C."));
    button(&mut c, "Play alone");
    let v = c.view().unwrap();
    assert_eq!(c.date_label(&v.observation).as_deref(), Some("Oct 219"));
    assert_eq!(c.about_this_game().unwrap().date, "Oct 219 B.C.");
}

#[test]
fn a_scenario_begins_from_one_of_its_files_and_goes_on() {
    let Some(home) = home() else { return };
    let scratch = tempfile::tempdir().unwrap();
    let saves = scratch.path().join("saves");
    let mut c = seeded_client(home.clone(), saves.clone());
    typed(&mut c, "huns");
    typed(&mut c, " fall");
    assert_eq!(cards(&c), ["Fall of the Roman Empire"]);
    key(&mut c, "Enter");
    button(&mut c, "Start: ");
    laid_out(&mut c, "the starts of a scenario");
    button(&mut c, "Huns (SCN/ROMFALL_HUN)");
    let Some(Modal::ScenarioStart(choice)) = &c.modal else {
        panic!("{}", c.status);
    };
    assert_eq!(choice.path, "FallRome/SCN/ROMFALL_HUN.scn");
    assert!(
        choice.picture.is_some(),
        "the picture lies in the folder above"
    );
    assert!(shows(&c, "Fall of the Roman Empire"));
    key(&mut c, "Enter");
    assert!(c.loaded.is_some(), "{}", c.status);
    while matches!(c.modal, Some(Modal::Notice { .. } | Modal::Reading(_))) {
        key(&mut c, "Enter");
    }
    key(&mut c, "Ctrl+s");
    let name = c.entry.clone();
    assert!(name.contains("429"), "side and date: {name}");
    key(&mut c, "Enter");
    let saved = c.checkpoint();
    let mut d = seeded_client(home, saves);
    laid_out(&mut d, "Rome goes on");
    assert_eq!(focused(&d), "Continue");
    assert!(shows(&d, "Fall of the Roman Empire") && shows(&d, "Dec 429"));
    assert!(shows(&d, "objectives held"));
    assert_eq!(cards(&d)[0], "Fall of the Roman Empire");
    key(&mut d, "Ctrl+l");
    assert!(shows(&d, "Fall of the Roman Empire · "));
    laid_out(&mut d, "Rome in the list");
    key(&mut d, "Escape");
    button(&mut d, "Continue");
    assert_eq!(d.checkpoint(), saved, "{}", d.status);
    // Watched from the page for watching: the button for it is ready.
    d.open_start_screen().unwrap();
    button(&mut d, "Watch");
    key(&mut d, "Enter");
    assert!(shows(&d, "Choose a scenario to watch"));
    laid_out(&mut d, "a card to watch");
    key(&mut d, "Enter");
    assert!(focused(&d).starts_with("Watch"), "{}", focused(&d));
    key(&mut d, "Enter");
    assert!(d.watching(), "{}", d.status);
    d.remember_game(None);
    let last = storage::last_game(&d.saves).unwrap();
    assert_eq!(
        last.save.as_deref(),
        Some(name.as_str()),
        "a watched game is not played"
    );
}

/// A scenario begins against the original's AI; another choice is offered again next time, and Begin anew takes the
/// opponents of the game it repeats.
#[test]
fn a_scenario_begins_against_the_originals_ai_unless_chosen_otherwise() {
    use AiPolicy::{BuiltIn1, OriginalUnits1};
    let Some(home) = home() else { return };
    let scratch = tempfile::tempdir().unwrap();
    let saves = scratch.path().join("saves");
    let client = || seeded_client(home.clone(), saves.clone());
    let shown = |c: &Client| match &c.modal {
        Some(Modal::ScenarioStart(choice)) => choice.policy,
        _ => panic!("{}", c.status),
    };
    let played = |c: &Client| c.loaded.as_ref().unwrap().session.policy();
    let rome = |c: &mut Client| {
        typed(c, "fall");
        key(c, "Enter");
    };
    let mut c = client();
    rome(&mut c);
    assert_eq!(shown(&c), OriginalUnits1);
    assert!(shows_label(&c, "Opponents: The original's AI"));
    button(&mut c, "Play alone");
    assert_eq!(played(&c), OriginalUnits1, "{}", c.status);
    // Nothing was chosen, so nothing is remembered; a new world keeps the built-in ones.
    assert_eq!(client().scenario_opponents, None);
    assert_eq!(c.opponents, BuiltIn1);
    // The other choice, on another side too, holds for this game and the next.
    let mut c = client();
    rome(&mut c);
    button(&mut c, "Opponents: The original's AI");
    assert!(shows_label(&c, "Opponents: ToTEngine's own AI"));
    c.action(Action::ScenarioCiv(3)).unwrap();
    assert_eq!(shown(&c), BuiltIn1);
    // Looked at only: nothing is remembered yet.
    assert_eq!(client().scenario_opponents, None);
    c.start_box_page(brief::Page::Front);
    key(&mut c, "Enter");
    assert_eq!(played(&c), BuiltIn1, "{}", c.status);
    let mut c = client();
    assert_eq!(c.scenario_opponents, Some(BuiltIn1));
    typed(&mut c, "hannibal");
    key(&mut c, "Enter");
    assert_eq!(shown(&c), BuiltIn1);
    // Back to the original's for this one, by hand.
    button(&mut c, "Opponents: ToTEngine's own AI");
    assert!(shows_label(&c, "Opponents: The original's AI"));
    button(&mut c, "Play alone");
    assert_eq!(played(&c), OriginalUnits1, "{}", c.status);
    // Begin anew goes by the game, not by what was chosen last.
    let mut c = client();
    c.scenario_opponents = Some(BuiltIn1);
    button(&mut c, "Begin anew");
    assert_eq!(shown(&c), OriginalUnits1);
    // A name in the file that nobody could have chosen is none.
    assert_eq!(storage::opponents("builtin-2"), None);
    // Watching is as it was: the original's AI for all, unless chosen here.
    let mut c = client();
    c.scenario_opponents = Some(BuiltIn1);
    rome(&mut c);
    assert!(shows_label(&c, "Watch the original's AI play every side"));
    c.action(Action::ScenarioCiv(3)).unwrap();
    assert!(
        shows_label(&c, "Play with the standard AI")
            && shows_label(&c, "Watch the original's AI play every side")
    );
}

/// Where the original's AI cannot play, the page says so by itself, and only while it is wanted.
#[test]
fn a_page_says_why_the_originals_ai_does_not_play() {
    let Some(home) = home() else { return };
    let path = "Midgard/Midgard.SCN";
    if !Path::new(&home).join(path).is_file() {
        return;
    }
    let scratch = tempfile::tempdir().unwrap();
    let mut c = seeded_client(home, scratch.path().join("saves"));
    c.pick_scenario(path).unwrap();
    let says = |c: &Client| shows(c, "ToTEngine's own AI plays the others");
    assert!(!says(&c));
    // On the first of its maps alone.
    c.action(Action::AllMaps).unwrap();
    assert!(says(&c));
    laid_out(&mut c, "the original's AI cannot play");
    // On all of them it is back.
    c.action(Action::AllMaps).unwrap();
    assert!(!says(&c));
    assert!(
        matches!(&c.modal, Some(Modal::ScenarioStart(s)) if s.policy == AiPolicy::OriginalUnits1)
    );
}

fn shows_label(c: &Client, words: &str) -> bool {
    labels(c).iter().any(|l| l.contains(words))
}

/// During a game the list has the scenarios of the start screen, by their names and those played last first.
#[test]
fn the_list_during_a_game_has_names_and_no_files() {
    let f = Fixture::new();
    many(&f, 14);
    let mut c = f.client();
    // From the options it has the single files, saved games too.
    button(&mut c, "Open scenario (experimental)");
    assert!(labels(&c).contains(&"Scenario/S000/Old.sav".to_string()));
    key(&mut c, "Escape");
    key(&mut c, "Escape");
    start(&mut c);
    let about = storage::About {
        scenario: Some("Scenario/S007/Quest007.scn".into()),
        ..Default::default()
    };
    c.last = Some(storage::remember_game(&f.saves(), about, None).unwrap());
    c.modal = None;
    c.action(Action::Scenarios).unwrap();
    let rows = labels(&c);
    assert!(rows[0].starts_with("Quest007") && rows[1].starts_with("Quest000"));
    assert!(
        !rows.iter().any(|r| r.contains(".s") || r.contains('/')),
        "{rows:?}"
    );
    assert!(shows(&c, "14 scenarios"));
    c.action(Action::ScenarioPick("Scenario/S007/Quest007.scn".into()))
        .unwrap();
    assert!(matches!(c.modal, Some(Modal::ScenarioStart(_))));
    key(&mut c, "Escape");
    assert!(
        matches!(c.modal, Some(Modal::Scenarios)),
        "back to the list"
    );
}

/// No programmer's words on these pages.
#[test]
fn the_words_are_a_players() {
    let f = Fixture::new();
    many(&f, 2);
    let mut c = f.client();
    let plain = |c: &Client, options: bool| {
        for d in c.frame().draws {
            if let Draw::Text { text, .. } = d {
                let small = text.to_lowercase();
                for word in ["checkpoint", "engine", "preflight", "slot"] {
                    let own = small.replace("totengine", "").replace("tot engine", "");
                    assert!(!own.contains(word), "{text}");
                }
                assert!(options || !small.contains("seed"), "{text}");
            }
        }
    };
    plain(&c, false);
    for (label, options) in [("Watch", false), ("Options", true), ("Load", false)] {
        button(&mut c, label);
        plain(&c, options);
        key(&mut c, "Escape");
    }
    start(&mut c);
    key(&mut c, "Ctrl+s");
    plain(&c, false);
    key(&mut c, "Enter");
    key(&mut c, "Ctrl+l");
    plain(&c, false);
}

/// A scenario that somebody keeps in a folder and a file of other names, with another level written into it, has its partner and
/// the standard AI's figures on card and page, and the partner sits beside the person, after loading too.
#[test]
fn a_scenario_is_known_in_a_folder_of_any_name() {
    let Some(real) = home().map(PathBuf::from) else {
        return;
    };
    let scratch = tempfile::tempdir().unwrap();
    let folder = scratch.path().join("home/Scenario/My Rome");
    for (from, to) in [
        (real.join("Original"), scratch.path().join("home/Original")),
        (real.join("FallRome"), folder.clone()),
    ] {
        fs::create_dir_all(&to).unwrap();
        for e in fs::read_dir(from)
            .unwrap()
            .flatten()
            .filter(|e| e.path().is_file())
        {
            fs::copy(e.path(), to.join(e.file_name())).unwrap();
        }
    }
    let mut file = fs::read(folder.join("ROMFALL.scn")).unwrap();
    (file[684], file[685]) = (2, 1);
    fs::remove_file(folder.join("ROMFALL.scn")).unwrap();
    fs::write(folder.join("mine.scn"), file).unwrap();
    let path = "Scenario/My Rome/mine.scn";
    let counted: serde_json::Value =
        serde_json::from_str(include_str!("../../../../../docs/play/standard.json")).unwrap();
    crate::standard::made_up(&counted.to_string());

    let client = || {
        seeded_client(
            scratch.path().join("home").display().to_string(),
            scratch.path().join("saves"),
        )
    };
    let mut c = client();
    let all = c.catalogue();
    let card = &all.scenarios[all.of(path).expect("a card")];
    let rome = crate::programs::beside(ROME, 1).unwrap();
    assert_eq!(crate::client::gallery::partner_of(card), Some(rome));
    assert!(crate::standard::of(card.starts[0].which()).is_some());
    assert!(
        crate::standard::of(path).is_none(),
        "its path alone says nothing"
    );

    c.pick_scenario(path).unwrap();
    let Some(Modal::ScenarioStart(choice)) = &c.modal else {
        panic!("no page: {}", c.status);
    };
    assert_eq!(choice.partner(), Some(rome));
    assert!(crate::standard::of(choice.which()).is_some());
    assert!(labels(&c).iter().any(|l| l == "The standard AI's games"));
    let choice = choice.clone();
    c.start_scenario_with(&choice, Some(5)).unwrap();
    assert_eq!(c.program_here(), Some(rome));
    let text = c.checkpoint().unwrap();
    let origin = HumanSession::checkpoint_scenario(&text).unwrap();
    assert_eq!(origin.path, path);
    let mut again = client();
    again.restore_scenario(&origin, &text).unwrap();
    assert_eq!(again.program_here(), Some(rome));
}
