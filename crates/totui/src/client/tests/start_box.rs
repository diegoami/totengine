//! The box before a scenario begins ([`brief`]), with the scenarios of the installation.
use super::*;
use crate::client::brief::Page;

const HANNIBAL: &str = "Scenario/Hannibal/Hannibal.scn";
const MIDGARD: &str = "Midgard/Midgard.SCN";

pub(super) fn box_of(saves: &Path, path: &str) -> Option<Client> {
    let home = std::env::var("CIVTOT_HOME").ok()?;
    if !Path::new(&home).join(path).is_file() {
        return None;
    }
    let mut c = seeded_client(home, saves.join("saves"));
    c.pick_scenario(path).unwrap();
    Some(c)
}

pub(super) fn choice(c: &Client) -> &scenario::ScenarioChoice {
    match &c.modal {
        Some(Modal::ScenarioStart(choice)) => choice,
        _ => panic!("no start box: {}", c.status),
    }
}

/// The words on the screen with their places, without those of the buttons.
fn words(c: &Client) -> Vec<(f64, f64, String, u32)> {
    let labels: Vec<String> = c.buttons().into_iter().map(|b| b.label).collect();
    let mut draws = Vec::new();
    c.scenario_draws(c.modal.as_ref().unwrap(), &mut draws);
    let words = draws.into_iter().filter_map(|d| match d {
        Draw::Text {
            x, y, text, size, ..
        } => Some((x, y, text, size)),
        _ => None,
    });
    words.filter(|w| !labels.contains(&w.2)).collect()
}

pub(super) fn says(c: &Client, what: &str) -> bool {
    words(c).iter().any(|w| w.2.contains(what))
}

/// On the first page, in windows of every shape: no words on others or outside their frame, nothing under the status line.
pub(super) fn assert_front(c: &Client, screen: &str) {
    // 1024 x 768, 1366 x 768, 1600 x 900, 1882 x 1063 and the widest.
    for (w, h) in [
        (1024, 768),
        (1366, 768),
        (1600, 900),
        (1882, 1063),
        (2560, 1080),
    ] {
        let screen = format!("{screen} at {w} x {h}");
        let stage = f64::from(stage_width(w, h));
        let sheet = c.front(choice(c), stage);
        let frames: Vec<(f64, f64, f64, f64)> = (sheet.draws.iter())
            .filter_map(|d| match d {
                Draw::Rect { x, y, w, h, .. } if *h >= 16. => Some((*x, *y, *w, *h)),
                _ => None,
            })
            .collect();
        let mut words: Vec<(f64, f64, f64, f64, &str)> = Vec::new();
        for d in &sheet.draws {
            match d {
                Draw::Text {
                    x, y, text, size, ..
                } => {
                    let wide = style::letters_width(text, *size) * 1.06;
                    words.push((*x, *y, wide, f64::from(*size), text));
                }
                Draw::Sprite { x, w, sprite, .. } => {
                    assert!(c.picture(sprite).is_some(), "{screen}: {sprite}");
                    for t in &words {
                        assert!(t.0 + t.2 <= x + w, "{screen}");
                    }
                }
                _ => {}
            }
        }
        for (n, t) in words.iter().enumerate() {
            let inside = |f: &&(f64, f64, f64, f64)| {
                f.0 <= t.0 && t.0 < f.0 + f.2 && f.1 <= t.1 && t.1 < f.1 + f.3
            };
            let least = |a: &&(f64, f64, f64, f64), b: &&(f64, f64, f64, f64)| {
                (a.2 * a.3).total_cmp(&(b.2 * b.3))
            };
            let f = frames.iter().filter(inside).min_by(least).unwrap();
            assert!(
                t.0 + t.2 <= f.0 + f.2 && t.1 + t.3 <= f.1 + f.3 && t.1 + t.3 <= 740.,
                "{screen}: {} leaves its frame",
                t.4
            );
            for q in &words[n + 1..] {
                let apart = t.0 + t.2 <= q.0 || q.0 + q.2 <= t.0;
                let apart = apart || t.1 + t.3 <= q.1 || q.1 + q.3 <= t.1;
                assert!(apart, "{screen}: {} on {}", t.4, q.4);
            }
        }
        for (n, b) in sheet.buttons.iter().enumerate() {
            assert!(b.x >= 0. && b.x + b.w <= stage && b.y + b.h <= 740.);
            for q in &sheet.buttons[n + 1..] {
                let apart = b.x + b.w <= q.x || q.x + q.w <= b.x;
                let apart = apart || b.y + b.h <= q.y || q.y + q.h <= b.y;
                assert!(apart, "{screen}: {} on {}", b.label, q.label);
            }
            // Words that are not its own do not stand on it.
            for t in &words {
                let apart = t.0 + t.2 <= b.x || b.x + b.w <= t.0;
                let apart = apart || t.1 + t.3 <= b.y || b.y + b.h <= t.1;
                let own = t.0 >= b.x && t.0 + t.2 <= b.x + b.w + 1.;
                let own = own && t.1 >= b.y && t.1 + t.3 <= b.y + b.h;
                assert!(apart || own, "{screen}: {} on {}", t.4, b.label);
            }
        }
    }
}

/// Nothing of the box stands on another part of it or outside.
pub(super) fn assert_room(c: &Client, screen: &str) {
    if choice(c).page == Page::Front {
        return assert_front(c, screen);
    }
    assert_no_overlaps(c, screen);
    let (left, wide) = choice(c).across();
    let (left, wide) = (left + 32., wide - 64.);
    let mut inside: Vec<(f64, f64, f64, f64, String)> = Vec::new();
    for (x, y, text, size) in words(c) {
        let (w, h) = (style::letters_width(&text, size), f64::from(size));
        assert!(
            x >= left && x + w <= left + wide + 20.,
            "{screen}: too wide: {text}"
        );
        inside.push((x, y, w, h, text));
    }
    let mut draws = Vec::new();
    c.scenario_draws(c.modal.as_ref().unwrap(), &mut draws);
    for d in draws {
        if let Draw::Sprite { x, y, w, h, sprite } = d {
            assert!(x >= left && x + w <= left + wide && c.picture(&sprite).is_some());
            inside.push((x, y, w, h, sprite));
        }
    }
    for b in c.buttons() {
        assert!(b.x >= left && b.x + b.w <= left + wide + 2. && b.y + b.h <= 650.);
        inside.push((b.x, b.y, b.w, b.h, b.label));
    }
    for (i, p) in inside.iter().enumerate() {
        for q in &inside[i + 1..] {
            let apart =
                p.0 + p.2 <= q.0 || q.0 + q.2 <= p.0 || p.1 + p.3 <= q.1 || q.1 + q.3 <= p.1;
            assert!(apart, "{screen}: {} on {}", p.4, q.4);
        }
    }
}

#[test]
fn the_scenario_its_authors_words_and_the_button_come_first() {
    let scratch = tempfile::tempdir().unwrap();
    let Some(mut c) = box_of(scratch.path(), HANNIBAL) else {
        return;
    };
    assert_eq!(choice(&c).title, "Hannibal");
    for what in [
        "Hannibal",
        "the greatest general in all of history",
        "its author made it for this side",
        "Take the cities in the order",
    ] {
        assert!(says(&c, what), "{what}");
    }
    for what in [
        "HASTRIGGERED",
        "xperimental",
        "preflight",
        ".scn",
        "MAKEAGG",
    ] {
        assert!(!says(&c, what), "{what}");
    }
    let framed = c.buttons().swap_remove(c.focus_button);
    assert_eq!(framed.label, "Play together [Enter]");
    // Another side: whom it was made for is still said.
    c.action(Action::ScenarioCiv(0)).unwrap();
    assert!(says(&c, "made it to be played as: Carthaginians"));
    c.action(Action::ScenarioCiv(3)).unwrap();

    // The other pages, and back with Enter and with Escape.
    button(&mut c, "What is different here");
    assert!(says(&c, HANNIBAL) && says(&c, "plays from the plans in the file"));
    assert!(!says(&c, "HASTRIGGERED"));
    key(&mut c, "Escape");
    assert_eq!(choice(&c).page, Page::Front);
    c.start_box_page(Page::Options);
    key(&mut c, "Enter");
    assert_eq!(choice(&c).page, Page::Front);
    assert!(c.loaded.is_none());
    // What the author wrote as a heading stands with the whole text.
    button(&mut c, "Read more");
    assert!(says(&c, "OVER THE ALPS"));
    key(&mut c, "Escape");
    button(&mut c, "Play alone");
    assert!(c.loaded.is_some() && c.status.starts_with("Hannibal: you play the Carthaginians"));
}

#[test]
fn a_long_introduction_is_read_to_its_end_and_again_in_the_game() {
    let scratch = tempfile::tempdir().unwrap();
    let Some(mut c) = box_of(scratch.path(), MIDGARD) else {
        return;
    };
    assert_eq!(choice(&c).title, "Midgard Scenario");
    // Its author names ways to win, which are events.
    assert!(says(&c, "No objectives are counted") && !says(&c, "nobody can win"));
    assert_eq!(
        words(&c).iter().filter(|w| w.2.contains("Hel 10")).count(),
        1
    );
    let last = "Don't rename your capital city";
    assert!(says(&c, "Volsang was frozen") && !says(&c, last));
    button(&mut c, "Read more");
    let mut seen = says(&c, last);
    while !matches!(choice(&c).page, Page::Front) {
        seen |= says(&c, last);
        assert_room(&c, "the whole text");
        key(&mut c, "Enter");
    }
    assert!(seen);
    key(&mut c, "Enter");
    assert!(c.loaded.is_some(), "{}", c.status);
    c.modal = None;
    let before = c.checkpoint();
    let about = |c: &mut Client| {
        c.action(Action::AboutScenario).unwrap();
        let mut all = String::new();
        while let Some(Modal::Reading(r)) = &c.modal {
            let page = r.page().unwrap();
            all += &format!("{}\n{}\n", page.title, page.lines.join("\n"));
            assert_no_overlaps(c, "about");
            key(c, "Enter");
        }
        all
    };
    let told = about(&mut c);
    assert!(told.starts_with("Midgard Scenario, page 1 of "), "{told}");
    assert!(told.contains("Volsang was frozen") && told.contains(last));
    assert_eq!(c.checkpoint(), before);
}

#[test]
fn a_game_that_is_no_scenario_has_nothing_to_tell() {
    let f = Fixture::new();
    let mut c = f.client();
    assert!(c.action(Action::AboutScenario).is_err());
    start(&mut c);
    let said = c.action(Action::AboutScenario);
    assert_eq!(said, Err("This game is not a scenario".into()));
}

/// An option changed by key stays under the frame, and changing the maps does not leave the page.
#[test]
fn options_keep_their_page_and_the_frame() {
    let scratch = tempfile::tempdir().unwrap();
    let Some(mut c) = box_of(scratch.path(), MIDGARD) else {
        return;
    };
    c.start_box_page(Page::Options);
    let maps = |c: &Client| c.buttons()[c.focus_button].label.clone();
    while !maps(&c).starts_with("Maps") {
        key(&mut c, "Tab");
    }
    assert_eq!(maps(&c), "Maps: all 4");
    key(&mut c, "Enter");
    assert_eq!(maps(&c), "Maps: only the first of 4");
    assert_eq!(choice(&c).page, Page::Options);
    assert!(!choice(&c).all_maps);
    key(&mut c, "Escape");
    // What is left out must be known before beginning.
    assert!(says(&c, "Only the first of 4 maps"));
    assert_room(&c, "first map alone");
    // Who plays whom comes back to where it was opened.
    if choice(&c).offers_original() {
        button(&mut c, "Who plays whom");
        assert_eq!(c.buttons()[c.focus_button].label, "Watch [Enter]");
        key(&mut c, "Escape");
        assert_eq!(choice(&c).page, Page::Options);
    }
}

/// The title picture stands beside the words, large on a page of its own, and nowhere when the box is gone.
#[test]
fn the_title_picture_is_shown_while_the_box_is_open() {
    let scratch = tempfile::tempdir().unwrap();
    let Some(mut c) = box_of(scratch.path(), HANNIBAL) else {
        return;
    };
    let shown = |c: &Client| {
        let draws = c.frame().draws.into_iter();
        let mut found = draws.filter_map(|d| match d {
            // What stands behind the box is another matter.
            Draw::Sprite { w, h, sprite, .. }
                if sprite.starts_with("title-") && !sprite.starts_with("title-back-") =>
            {
                Some((w, h, sprite))
            }
            _ => None,
        });
        found.next()
    };
    let (w, h, name) = shown(&c).unwrap();
    // The right 45 of a hundred of the head, which is a third of the window.
    assert_eq!((w, h), ((c.stage_w * 0.45).floor(), 256.));
    let small = c.picture(&name).unwrap().w;
    button(&mut c, "Larger");
    let (w, h, large) = shown(&c).unwrap();
    assert_eq!((w, h), (451., 437.));
    assert!(large != name && small >= 460 && c.picture(&large).unwrap().w >= 451);
    key(&mut c, "Enter");
    assert_eq!(choice(&c).page, Page::Front);
    // Another scenario's has another name, and one without a picture has none.
    if Path::new(&c.home).join(MIDGARD).is_file() {
        c.pick_scenario(MIDGARD).unwrap();
        assert!(shown(&c).is_none() && c.picture(&large).is_none());
        c.pick_scenario(HANNIBAL).unwrap();
    }
    assert!(c.picture(&large).is_some() && c.picture("title-x").is_none());
    button(&mut c, "Play alone");
    assert!(c.loaded.is_some() && c.picture(&large).is_none());
}

/// What the person has chosen is not said to be drawn by lot.
#[test]
fn a_chosen_file_of_events_is_named_as_chosen() {
    let scratch = tempfile::tempdir().unwrap();
    let Some(mut c) = box_of(scratch.path(), HANNIBAL) else {
        return;
    };
    let Some(Modal::ScenarioStart(choice)) = &mut c.modal else {
        panic!("{}", c.status);
    };
    let line = "The events of a new game are drawn by lot from 9 files, as in the original";
    choice.preflight.gaps.push(line.into());
    choice.lots = 9;
    let all = |c: &Client| {
        let words = words(c).into_iter().map(|w| w.2);
        words.collect::<Vec<_>>().join(" ")
    };
    assert!(all(&c).contains("drawn by lot from 9 files"));
    c.action(Action::NextEvents).unwrap();
    c.action(Action::NextEvents).unwrap();
    let said = all(&c);
    assert!(
        said.contains("Its events come from file 2 of 9") && !said.contains("are drawn by lot"),
        "{said}"
    );
    assert_room(&c, "chosen events");
}

/// Every scenario of the installation, on each page, with a game running and without.
#[test]
fn every_start_box_has_room() {
    let scratch = tempfile::tempdir().unwrap();
    let Some(mut c) = box_of(scratch.path(), HANNIBAL) else {
        return;
    };
    let home = c.home.clone();
    let files = crate::resources::list_scenarios(Path::new(&home));
    let mut seen = 0;
    for running in [false, true] {
        if running {
            c.pick_scenario(HANNIBAL).unwrap();
            key(&mut c, "Enter");
        }
        for path in files.iter().filter(|f| f.to_lowercase().ends_with(".scn")) {
            if c.pick_scenario(path).is_err() {
                continue;
            }
            seen += 1;
            assert_eq!(says(&c, "replaces the running game"), running);
            let options = choice(&c).options_for_tests();
            for page in [
                Page::Front,
                Page::Picture,
                Page::Words(0),
                Page::Manual(0),
                Page::Options,
                Page::Different(0),
            ] {
                if page == Page::Options && !options {
                    continue;
                }
                if page == Page::Manual(0) && choice(&c).manual.is_empty() {
                    continue;
                }
                c.start_box_page(page);
                for _ in 0..20 {
                    assert_room(&c, &format!("{path} {page:?}"));
                    if choice(&c).next_page() == Page::Front {
                        break;
                    }
                    let next = choice(&c).next_page();
                    c.start_box_page(next);
                }
            }
        }
    }
    assert!(seen > 8, "{seen}");
}

/// Every ReadMe of the installation is read, or it is of a kind that nobody here can read, and says so.
#[test]
fn installed_readmes_are_read() {
    let Ok(home) = std::env::var("CIVTOT_HOME") else {
        return;
    };
    let mut read = 0;
    for path in crate::resources::list_scenarios(Path::new(&home)) {
        for file in crate::resources::readme::beside(Path::new(&home), &path) {
            let Some(text) = file.text() else {
                let name = file.name.to_ascii_lowercase();
                assert!(
                    name.ends_with(".pdf") || name.ends_with(".docx"),
                    "{path}: {name}"
                );
                continue;
            };
            let field = text.iter().any(|p| p.contains("HYPERLINK \""));
            assert!(!field, "{path}: {} shows a field's instruction", file.name);
            let letters: Vec<char> = text.iter().flat_map(|p| p.chars()).collect();
            let odd = letters
                .iter()
                .filter(|c| c.is_control() || **c > '\u{2fff}')
                .count();
            assert!(
                letters.len() > 60 && odd == 0,
                "{path}: {} {odd} of {}",
                file.name,
                letters.len()
            );
            read += 1;
        }
    }
    assert!(read > 0);
    let above = crate::resources::readme::beside(Path::new(&home), "FallRome/SCN/ROMFALL_HUN.scn");
    let own = crate::resources::readme::beside(Path::new(&home), "FallRome/ROMFALL.scn");
    assert_eq!(above, own);
}

/// A partner takes precedence over the author's suggested side when the box opens.
#[test]
fn the_side_chosen_first_prefers_a_partner_to_the_authors_choice() {
    let Ok(home) = std::env::var("CIVTOT_HOME") else {
        return;
    };
    let scratch = tempfile::tempdir().unwrap();
    let mut c = seeded_client(home.clone(), scratch.path().join("saves"));
    for path in crate::resources::list_scenarios(Path::new(&home)) {
        if c.pick_scenario(&path).is_err() {
            continue;
        }
        let choice = choice(&c);
        let Some(civ) = choice.preflight.civs.get(choice.usual) else {
            continue;
        };
        let meant = choice.meant.is_empty() || choice.meant.iter().any(|m| m == civ.name.trim());
        assert!(meant, "{path}: {} of {:?}", civ.name, choice.meant);
        let first = choice
            .partners()
            .next()
            .map_or(choice.usual, |(seat, _)| seat);
        // A version made for one civ opens with that one, whoever else has a partner there.
        let version = choice.preflight.gaps.iter();
        let version = version.clone().any(|g| g.contains("the folder above"));
        let first = if version { choice.usual } else { first };
        assert_eq!(choice.civ, first, "{path}: side selected at startup");
        if path.ends_with("TotalWar_BR.scn") {
            assert_eq!(civ.name, "British");
        }
    }
}

/// The ReadMe is there before the game and in it.
#[test]
fn a_readme_is_read_in_the_start_box_and_during_the_game() {
    let scratch = tempfile::tempdir().unwrap();
    let Ok(home) = std::env::var("CIVTOT_HOME") else {
        return;
    };
    let mut c = seeded_client(home, scratch.path().join("saves"));
    if c.pick_scenario("FallRome/ROMFALL.scn").is_err() || choice(&c).manual.is_empty() {
        return;
    }
    button(&mut c, "The author's ReadMe");
    assert_eq!(choice(&c).page, Page::Manual(0));
    assert!(says(&c, "readme.txt, page 1 of") && says(&c, "ToTEngine needs nothing"));
    key(&mut c, "Enter");
    assert_eq!(choice(&c).page, Page::Manual(1));
    key(&mut c, "Escape");
    assert_eq!(choice(&c).page, Page::Front);
    button(&mut c, "Play alone");
    assert!(c.status.contains("and Read Me"), "{}", c.status);
    c.action(Action::ReadMe).unwrap();
    assert!(matches!(&c.modal, Some(Modal::Reading(r)) if r.first() && !r.last()));
}

/// What Windows writes between 0x80 and 0x9f is no control letter on the screen.
#[test]
fn quotation_marks_of_windows_are_shown() {
    let Draw::Text { text, .. } = super::text(0., 0., "\u{93}impassable\u{94} \u{96} é", 16, "")
    else {
        panic!();
    };
    assert_eq!(text, "“impassable” – é");
}

fn labels(c: &Client) -> Vec<String> {
    c.buttons().into_iter().map(|b| b.label).collect()
}

/// The level stands on the first page, the author's beforehand; a click takes the next, by hand or by key, and the game
/// begins at it.
#[test]
fn the_difficulty_is_chosen_on_the_first_page() {
    let scratch = tempfile::tempdir().unwrap();
    let Some(mut c) = box_of(scratch.path(), HANNIBAL) else {
        return;
    };
    let filed = choice(&c).difficulty.filed.unwrap();
    let names = choice(&c).difficulty.names.clone();
    let name = |d: u8| names[usize::from(d % 6)].clone();
    assert_eq!((name(0).as_str(), name(5).as_str()), ("Chieftain", "Deity"));
    let as_made = format!("Difficulty: {}", name(filed));
    assert!(labels(&c).contains(&as_made), "{:?}", labels(&c));
    assert!(says(&c, "Settings, as the author made them"));
    assert_room(&c, "difficulty");
    for step in 1..6 {
        button(&mut c, "Difficulty: ");
        assert_eq!(choice(&c).difficulty.chosen, Some((filed + step) % 6));
        let (now, his) = (name(filed + step), name(filed));
        let label = format!("Difficulty: {now}");
        assert!(labels(&c).contains(&label), "{:?}", labels(&c));
        assert!(says(&c, &format!("the author's: difficulty {his}")));
        // And the figure of the partner does not hold for it.
        let said = words(&c).into_iter().map(|w| w.2).collect::<Vec<_>>();
        assert!(said
            .join(" ")
            .contains(&format!("won on {his}; not measured on {now}")));
        assert_room(&c, "another difficulty");
    }
    button(&mut c, "Difficulty: ");
    assert_eq!(choice(&c).difficulty.chosen, None, "once round");
    // By the keyboard.
    while !matches!(c.buttons()[c.focus_button].action, Action::NextDifficulty) {
        key(&mut c, "Tab");
    }
    key(&mut c, "Enter");
    let chosen = (filed + 1) % 6;
    // The author's own levels are other files; both stand side by side and say what they are.
    c.start_box_page(Page::Options);
    let said = labels(&c).join("|");
    assert!(said.contains("Its author's level: "), "{said}");
    let own = format!("Difficulty: {} ▸", name(chosen));
    assert!(said.contains(&own), "{said}");
    assert!(says(&c, "How hard its author made it") && says(&c, "The game's own level"));
    assert_room(&c, "levels");
    let level = choice(&c).level;
    button(&mut c, "Its author's level: ");
    assert_ne!(choice(&c).level, level);
    assert_eq!(choice(&c).difficulty.chosen, Some(chosen));
    c.start_box_page(Page::Front);
    button(&mut c, "Play alone");
    let session = &c.loaded.as_ref().unwrap().session;
    assert_eq!(session.difficulty(), chosen);
    let word = format!("difficulty {}", name(chosen));
    assert!(c.status.contains(&word), "{}", c.status);
    // Saved and loaded, it is at that level.
    while c.modal.is_some() {
        match c.modal {
            Some(Modal::Research) => research(&mut c),
            _ => key(&mut c, "Enter"),
        }
    }
    key(&mut c, "Ctrl+s");
    edit(&mut c, "chosen");
    key(&mut c, "Enter");
    let home = std::env::var("CIVTOT_HOME").unwrap();
    let mut again = seeded_client(home, scratch.path().join("saves"));
    button(&mut again, "Load");
    button(&mut again, "chosen");
    if again.loaded.is_none() {
        key(&mut again, "Enter");
    }
    let session = &again.loaded.as_ref().expect("it loads").session;
    assert_eq!(session.difficulty(), chosen);
}

/// Watching has it too, and going back to a turn begins the same game again.
#[test]
fn a_scenario_is_watched_at_the_chosen_difficulty() {
    let scratch = tempfile::tempdir().unwrap();
    let Some(mut c) = box_of(scratch.path(), HANNIBAL) else {
        return;
    };
    button(&mut c, "Difficulty: ");
    let chosen = choice(&c).difficulty.chosen.unwrap();
    button(&mut c, "Watch the original's AI play every side");
    assert_eq!(c.loaded.as_ref().unwrap().session.difficulty(), chosen);
    c.begin_again().unwrap();
    assert_eq!(c.loaded.as_ref().unwrap().session.difficulty(), chosen);
}

/// A saved game goes on at its own level, and the box has nothing to choose.
#[test]
fn every_scenario_has_the_choice_and_no_saved_game() {
    let Ok(home) = std::env::var("CIVTOT_HOME") else {
        return;
    };
    let scratch = tempfile::tempdir().unwrap();
    let mut asked = 0;
    for path in crate::resources::list_scenarios(Path::new(&home)) {
        let mut c = seeded_client(home.clone(), scratch.path().join("saves"));
        if c.pick_scenario(&path).is_err() || !matches!(c.modal, Some(Modal::ScenarioStart(_))) {
            continue;
        }
        let has = labels(&c).iter().any(|l| l.starts_with("Difficulty: "));
        if path.to_lowercase().ends_with(".scn") {
            assert!(has, "{path}");
            assert_room(&c, &path);
            asked += 1;
        } else {
            let sav = std::fs::read(Path::new(&home).join(&path)).unwrap();
            let made =
                tot_kit::parse_sav(&sav).is_ok_and(|s| engine::scenario::is_scenario_file(&s));
            assert_eq!(has, made, "{path}");
        }
    }
    eprintln!("{asked} scenarios");
}

/// The barbarians' line does the same; the game says at which both it is played, among its author's words and at its end.
#[test]
fn the_barbarians_are_chosen_and_the_game_says_both() {
    let scratch = tempfile::tempdir().unwrap();
    let Some(mut c) = box_of(scratch.path(), HANNIBAL) else {
        return;
    };
    let filed = choice(&c).barbarians.filed.unwrap();
    let names = choice(&c).barbarians.names.clone();
    assert_eq!(names[3], "Raging Hordes");
    let of = |d: u8| names[usize::from(d % 4)].clone();
    let as_made = format!("Barbarians: {}", of(filed));
    assert!(labels(&c).contains(&as_made), "{:?}", labels(&c));
    for step in 1..4 {
        button(&mut c, "Barbarians: ");
        let chosen = Some((filed + step) % 4);
        assert_eq!(choice(&c).barbarians.chosen, chosen);
        let his = format!("the author's: barbarians {}", of(filed));
        assert!(says(&c, &his), "{his}");
        assert_room(&c, "other barbarians");
    }
    button(&mut c, "Barbarians: ");
    assert_eq!(choice(&c).barbarians.chosen, None);
    let hard = choice(&c).difficulty.now().unwrap().to_string();

    // As the author made it.
    let mut plain = box_of(scratch.path(), HANNIBAL).unwrap();
    button(&mut plain, "Play alone");
    let as_made = format!(
        "Difficulty {hard}, barbarians {}, as its author made it.",
        of(filed)
    );
    assert_eq!(plain.played_at(), Some(as_made));

    button(&mut c, "Barbarians: ");
    button(&mut c, "Play alone");
    let session = &c.loaded.as_ref().unwrap().session;
    assert_eq!(session.barbarian_level(), (filed + 1) % 4);
    assert!(c
        .status
        .contains(&format!(", barbarians {}", of(filed + 1))));
    let said = format!(
        "Difficulty {hard}, barbarians {} (its author's: {hard}, {}).",
        of(filed + 1),
        of(filed)
    );
    assert_eq!(c.played_at(), Some(said));
    // The longest names have room on the last screen.
    let long = "Difficulty Chieftain, barbarians Restless Tribes (its author's: Chieftain, Raging Hordes).";
    assert!(style::letters_width(long, style::TYPE_SMALL) <= 600.);
    c.modal = None;
    c.read_about().unwrap();
    assert!(texts_of(&c).join(" ").contains("(its author's: "));
}

/// The levels that the rules name for ToTPP are the author's meaning, and any other can be taken.
#[test]
fn the_levels_an_author_means_are_told() {
    let names = || {
        crate::client::levels::DIFFICULTIES
            .map(String::from)
            .to_vec()
    };
    let level =
        |meant| crate::client::levels::Level::of("Difficulty", names(), Some(3)).meant_for(meant);
    let mut l = level(Some(0b01_1000));
    assert_eq!((l.now(), l.his()), (Some("King"), None));
    l.next();
    let too = "difficulty King, and it is meant for this too";
    assert_eq!((l.now(), l.his()), (Some("Emperor"), Some(too.into())));
    l.next();
    assert_eq!(l.his().unwrap(), "difficulty King");
    assert!(l.meant_said().unwrap().contains("King, Emperor;"));
    assert_eq!(level(None).meant_said(), None);
    // A saved game is not asked.
    let mut save = crate::client::levels::Level::of("Difficulty", names(), None);
    save.next();
    assert_eq!((save.now(), save.his(), save.chosen), (None, None, None));
}

/// The leader has a page of its own: a man or a woman and the name, the file's beforehand. The title goes with it, in the
/// reports too, and the game keeps both through a save.
#[test]
fn the_leader_is_chosen_on_a_page_of_its_own() {
    let scratch = tempfile::tempdir().unwrap();
    let Some(mut c) = box_of(scratch.path(), HANNIBAL) else {
        return;
    };
    assert!(
        labels(&c).contains(&"You are: Hannibal (male)".to_string()),
        "{:?}",
        labels(&c)
    );
    button(&mut c, "You are: ");
    assert_eq!(choice(&c).page, Page::Leader);
    assert_eq!(c.entry, "Hannibal");
    assert_room(&c, "leader");
    assert!(labels(&c).contains(&"● Male".to_string()));
    button(&mut c, "Female");
    assert!(labels(&c).contains(&"● Female".to_string()));
    edit(&mut c, "Sophonisba");
    let called = words(&c).into_iter().find(|w| w.2.ends_with(" Sophonisba"));
    let called = called.expect("title and name").2;
    // Escape leaves it as it was.
    key(&mut c, "Escape");
    assert!(labels(&c).contains(&"You are: Hannibal (male)".to_string()));

    button(&mut c, "You are: ");
    edit(&mut c, "a name that is far too long for it");
    key(&mut c, "Enter");
    assert_eq!(choice(&c).page, Page::Leader, "{}", c.status);
    assert!(c.status.contains("23 characters"));
    button(&mut c, "Female");
    edit(&mut c, "Sophonisba");
    c.focus_the_answer();
    key(&mut c, "Enter");
    assert!(labels(&c).contains(&"You are: Sophonisba (female)".to_string()));
    assert_room(&c, "another leader");
    // Another side has its own; the way back begins with the file's again.
    let side = choice(&c).civ;
    c.action(Action::ScenarioCiv(0)).unwrap();
    assert!(!labels(&c).join("|").contains("Sophonisba"));
    c.action(Action::ScenarioCiv(side)).unwrap();
    button(&mut c, "You are: ");
    button(&mut c, "Female");
    edit(&mut c, "Sophonisba");
    c.focus_the_answer();
    key(&mut c, "Enter");
    button(&mut c, "Play alone");
    let ruler = called;
    let check = |c: &mut Client| {
        while c.modal.is_some() {
            match c.modal {
                Some(Modal::Research) => research(c),
                _ => key(c, "Enter"),
            }
        }
        ready(c);
        c.modal = None;
        let v = c.view().unwrap();
        let whole = (ruler.clone(), "Carthaginians".to_string());
        assert_eq!(c.whole_name(&v), Some(whole));
        c.action(Action::Report(ReportFamily::CityStatus)).unwrap();
        assert!(
            texts_of(c).iter().any(|t| t.contains(&ruler)),
            "{:?}",
            texts_of(c)
        );
        c.modal = None;
    };
    check(&mut c);
    key(&mut c, "Ctrl+s");
    edit(&mut c, "queen");
    key(&mut c, "Enter");
    let home = std::env::var("CIVTOT_HOME").unwrap();
    let mut again = seeded_client(home, scratch.path().join("saves"));
    button(&mut again, "Load");
    button(&mut again, "queen");
    if again.loaded.is_none() {
        key(&mut again, "Enter");
    }
    check(&mut again);
}

/// Taking all maps or the first alone reads the file again; the other choices stay.
#[test]
fn the_maps_leave_the_other_choices() {
    let scratch = tempfile::tempdir().unwrap();
    let Some(mut c) = box_of(scratch.path(), MIDGARD) else {
        return;
    };
    button(&mut c, "Difficulty: ");
    button(&mut c, "Barbarians: ");
    button(&mut c, "You are: ");
    edit(&mut c, "Ann");
    c.focus_the_answer();
    key(&mut c, "Enter");
    let chosen = |c: &Client| {
        let choice = choice(c);
        let levels = (choice.difficulty.chosen, choice.barbarians.chosen);
        (levels, choice.leader.chosen())
    };
    let before = chosen(&c);
    assert!(before.0 .0.is_some() && before.0 .1.is_some() && before.1 .1.is_some());
    c.action(Action::AllMaps).unwrap();
    assert_eq!(chosen(&c), before);
}

#[test]
fn a_woman_has_a_womans_title() {
    let scratch = tempfile::tempdir().unwrap();
    let Some(mut c) = box_of(scratch.path(), "FallRome/ROMFALL.scn") else {
        return;
    };
    c.open_leader();
    let called = |c: &Client| choice(c).leader.words(choice(c).civ, "Ann").1;
    let man = called(&c);
    button(&mut c, "Female");
    let woman = called(&c);
    assert!(man.ends_with(" Ann") && woman.ends_with(" Ann"));
    assert_ne!(man, woman);
    c.focus_the_answer();
    key(&mut c, "Enter");
    button(&mut c, "Play alone");
    let title = woman.strip_suffix(" Ann").unwrap();
    assert_eq!(c.ruler_title(&c.view().unwrap()), title);
}

/// The heads of the reports leave the number of their page its room.
#[test]
fn a_long_name_has_room_over_the_reports() {
    let scratch = tempfile::tempdir().unwrap();
    let Some(mut c) = box_of(scratch.path(), "FallRome/ROMFALL.scn") else {
        return;
    };
    c.open_leader();
    edit(&mut c, "WWWWWWWWWWWWWWWWWWWWWWW");
    c.focus_the_answer();
    key(&mut c, "Enter");
    assert_room(&c, "a wide name");
    button(&mut c, "Play alone");
    ready(&mut c);
    c.modal = None;
    c.action(Action::Report(ReportFamily::CityStatus)).unwrap();
    let head = texts_of(&c)
        .into_iter()
        .find(|t| t.starts_with("City Status · "));
    let head = head.unwrap();
    assert!(head.ends_with(" · West Romans"), "{head}");
}
