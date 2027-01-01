//! The Civilopedia's window: pictures, links from page to page, and the order of its lists.
use super::super::facts::{Bit, ADVANCE, GROUND, UNIT};
use super::*;

fn opened(f: &Fixture) -> Client {
    let mut c = f.client();
    start(&mut c);
    c.modal = None;
    c.action(Action::Pedia(0)).unwrap();
    c
}

fn page(c: &Client) -> (usize, usize, bool) {
    match &c.modal {
        Some(Modal::Pedia {
            section,
            selected,
            reading,
            ..
        }) => (*section, *selected, *reading),
        _ => panic!("{}", c.status),
    }
}

fn links(c: &Client) -> Vec<Button> {
    let all = c.buttons().into_iter();
    all.filter(|b| matches!(b.action, Action::PediaLink(..)))
        .collect()
}

/// A page whose advance names something, reached through the list.
fn a_page_with_links(c: &mut Client) {
    for _ in 0..100 {
        key(c, "Enter");
        if !links(c).is_empty() {
            return;
        }
        key(c, "Escape");
        key(c, "ArrowDown");
    }
    panic!("no page has a link");
}

/// The fixture's things need nothing: here unit 1 needs the second advance, and that one the first.
fn fixture() -> Fixture {
    let f = Fixture::new();
    let path = f.rules_root().join("Rules.txt");
    let rules = fs::read_to_string(&path).unwrap();
    assert!(rules.contains("Runners, nil, 0, 1., 0, 1a, 2d, 1h, 1f, 2, 0, 0, nil,"));
    let old = "Runners, nil, 0, 1., 0, 1a, 2d, 1h, 1f, 2, 0, 0, nil,";
    let names = tot_kit::parse_rules(&rules);
    let code = (names.section("CIVILIZE").unwrap().comments.iter())
        .map(|c| c.split_whitespace().next().unwrap_or("").to_string())
        .find(|c| !c.is_empty() && names.advance_slot(c).is_some());
    let new = old.replace(
        "0, nil,",
        &format!("0, {},", code.expect("an advance's name")),
    );
    fs::write(path, rules.replace(old, &new)).unwrap();
    f
}

#[test]
fn a_click_or_a_key_follows_a_link_and_comes_back() {
    let f = fixture();
    let mut c = opened(&f);
    let before = c.checkpoint();
    a_page_with_links(&mut c);
    let here = page(&c);
    let (width, one) = (c.dx(), links(&c).remove(0));
    let Action::PediaLink(section, id) = one.action else {
        panic!()
    };
    input(
        &mut c,
        Input::Click {
            x: one.x + 4. + width,
            y: one.y + 4.,
        },
    );
    let there = page(&c);
    assert!(there.2 && there.0 == section && there != here);
    let name = c.rules_entries(["ADVANCE", "IMPROVEMENT", "WONDER", "UNIT"][section]);
    let name = name.unwrap().into_iter().find(|e| e.0 == id).unwrap().1;
    assert!(texts_of(&c).contains(&name), "{name}");
    key(&mut c, "Escape");
    assert_eq!(page(&c), here);
    // By the keys: from the first button on Tab reaches the links after "Back".
    key(&mut c, "Tab");
    key(&mut c, "Tab");
    key(&mut c, "Enter");
    assert_eq!(page(&c), there);
    // And on from there: the unit needs that advance, which leads back to it.
    let back = links(&c)
        .into_iter()
        .position(|b| matches!(b.action, Action::PediaLink(s, _) if s == here.0));
    assert!(back.is_some(), "links lead both ways");
    key(&mut c, "Enter");
    assert_eq!(page(&c), here);
    // The frame still stands on the link; Esc goes on to the list.
    key(&mut c, "Escape");
    assert!(!page(&c).2, "the list again");
    key(&mut c, "Escape");
    assert!(c.modal.is_none());
    assert_eq!(c.checkpoint(), before);
}

#[test]
fn the_list_goes_by_the_alphabet_or_by_the_rules() {
    let f = Fixture::new();
    let mut c = opened(&f);
    button(&mut c, "Units");
    let rows = |c: &Client| -> Vec<String> {
        let names: Vec<String> = c
            .rules_entries(UNIT)
            .unwrap()
            .into_iter()
            .map(|e| e.1)
            .collect();
        let mut seen: Vec<(i64, i64, String)> = Vec::new();
        for d in c.frame().draws {
            if let Draw::Text {
                x, y, text, color, ..
            } = d
            {
                let row = x > ledger::LEFT + c.dx() && (190. ..620.).contains(&y);
                if row && color != style::letter_shadow() && names.contains(&text) {
                    seen.push((x as i64, y as i64, text));
                }
            }
        }
        seen.sort();
        seen.dedup();
        seen.into_iter().map(|s| s.2).collect()
    };
    let abc = rows(&c);
    assert!(abc.len() > 2, "{abc:?}");
    // "Unit 9" before "Unit 10".
    let at = |n: &str| abc.iter().position(|r| r == n);
    if let (Some(nine), Some(ten)) = (at("Unit 9"), at("Unit 10")) {
        assert!(nine < ten);
    }
    key(&mut c, "ArrowDown");
    let chosen = abc[1].clone();
    key(&mut c, "o");
    let by_rules = rows(&c);
    let rules: Vec<String> = c
        .rules_entries(UNIT)
        .unwrap()
        .into_iter()
        .map(|e| e.1)
        .collect();
    assert_eq!(by_rules, rules[..by_rules.len()]);
    assert_ne!(abc, by_rules);
    // The entry in hand is the same one.
    key(&mut c, "Enter");
    assert!(texts_of(&c).contains(&chosen));
    key(&mut c, "Escape");
    button(&mut c, "In alphabetical order [O]");
    assert_eq!(rows(&c), abc);
}

#[test]
fn a_click_in_the_list_opens_the_page() {
    let f = Fixture::new();
    let mut c = opened(&f);
    let (x, y) = (ledger::LEFT + 40. + c.dx(), 192. + 30. * 2. + 5.);
    input(&mut c, Input::Click { x, y });
    assert_eq!(page(&c), (0, 2, true));
    key(&mut c, "ArrowRight");
    assert_eq!(page(&c), (0, 3, true));
    key(&mut c, "ArrowLeft");
    key(&mut c, "Escape");
    // Beside the rows is nothing.
    let x = 90. + c.dx();
    input(&mut c, Input::Click { x, y: 640. });
    assert_eq!(page(&c), (0, 2, false));
}

/// With the installation: every page of every kind has its picture, stays in its window, and its links have pages.
#[test]
fn the_installed_pages_are_whole() {
    let Ok(home) = std::env::var("CIVTOT_HOME") else {
        return;
    };
    let scratch = tempfile::tempdir().unwrap();
    let mut c = seeded_client(home, scratch.path().join("saves"));
    if c.pick_scenario("FallRome/ROMFALL.scn").is_err() {
        return;
    }
    key(&mut c, "Enter");
    while c.modal.is_some() {
        match c.modal {
            Some(Modal::Research) => research(&mut c),
            _ => key(&mut c, "Enter"),
        }
    }
    c.action(Action::Pedia(0)).unwrap();
    let (x, y, w, h) = ledger::WINDOW;
    let (mut pages, mut linked) = (0, 0);
    for section in 0..7 {
        c.pedia_section(section);
        key(&mut c, "Enter");
        loop {
            let frame = c.frame();
            let start = frame
                .draws
                .iter()
                .rposition(|d| matches!(d, Draw::Text { text, size: style::TYPE_TITLE, .. } if text == "Civilopedia"));
            let dx = c.dx();
            let pictures = frame.draws[start.unwrap()..].iter().filter(
                |d| matches!(d, Draw::Sprite { sprite, .. } if !sprite.starts_with("backdrop-")),
            );
            let pictures = pictures.count();
            assert_eq!(
                pictures > 0,
                ![4, 6].contains(&section),
                "{:?} {:?}",
                page(&c),
                texts_of(&c)
            );
            for b in links(&c) {
                assert!(
                    b.x >= x && b.x + b.w <= x + w && b.y + b.h <= y + h,
                    "{}",
                    b.label
                );
                linked += 1;
            }
            for d in &frame.draws[start.unwrap()..] {
                if let Draw::Text {
                    x: at, text, size, ..
                } = d
                {
                    let end = at + style::letters_width(text, *size) - dx;
                    assert!(end <= x + w, "{text}");
                }
            }
            pages += 1;
            let was = page(&c);
            key(&mut c, "ArrowRight");
            if page(&c) == was {
                break;
            }
        }
        key(&mut c, "Escape");
    }
    assert!(pages > 150 && linked > 150, "{pages} {linked}");
}

/// What a unit can do stands there without an installation too, and what an advance ends.
#[test]
fn abilities_have_words_of_their_own() {
    let f = fixture();
    let mut c = opened(&f);
    let l = c.loaded.as_mut().unwrap();
    l.session.edit_rules_for_tests(|r| {
        // Flags are written from the last to the first.
        r.sections.get_mut("UNITS").unwrap().rows[1][13] = "000000001000001".into();
    });
    let page = c.facts(UNIT, 1);
    assert!(
        page.contains(&"Sees two squares far.".to_string()),
        "{page:?}"
    );
    assert!(page.contains(&"City walls do not help against it.".to_string()));
    assert!(page.iter().any(|l| l == "Goes by land."));
    assert!(c.facts(UNIT, 0).iter().any(|l| l.contains("Founds cities")));
    let needs = c.page_facts(UNIT, 1);
    let thing = needs.iter().flatten().find_map(|b| match b {
        Bit::Thing(ADVANCE, id, _) => Some(*id),
        _ => None,
    });
    let id = thing.expect("a link to the advance");
    let leads = c.page_facts(ADVANCE, id);
    let to = |b: &Bit| matches!(b, Bit::Thing(UNIT, 1, _));
    assert!(leads.iter().flatten().any(to));
    assert!(!c.page_facts(GROUND, 0).is_empty());
}

/// The menu has the seven parts as the original's, each opening there; one with nothing in it is greyed and says why.
#[test]
fn the_menu_has_the_parts() {
    let f = Fixture::new();
    let mut c = f.client();
    let last = |c: &Client| c.menu_items(6);
    assert!(last(&c).iter().all(|i| i.action.is_err()), "no game yet");
    start(&mut c);
    c.modal = None;
    let items = last(&c);
    assert_eq!(items.len(), 7);
    for (i, item) in items.into_iter().enumerate() {
        match item.action {
            Ok(action) => {
                c.action(action).unwrap();
                assert_eq!((page(&c).0, page(&c).2), (i, false), "{}", item.label);
                key(&mut c, "Escape");
                assert!(c.modal.is_none());
            }
            // Only the installation's text has governments and concepts.
            Err(_) => assert!([4, 6].contains(&i), "{}", item.label),
        }
    }
}
