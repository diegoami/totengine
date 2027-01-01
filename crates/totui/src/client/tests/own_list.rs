//! The list of events in a person's own game: what the seat saw and heard, nothing it could not, in place of the boxes
//! that ask nothing.
use super::super::watch::LIST_OWN;
use super::*;
use engine::human::{Dispatch, Notice, Seen, Sight};

fn entries(c: &Client) -> Vec<String> {
    c.chronicle.words_for_tests()
}

fn seen(at: (u16, u16), attacker: (u8, u8), defender: (u8, u8), won: bool) -> Seen {
    Seen {
        turn: 1,
        after: 0,
        sight: Sight::Battle {
            attacker,
            defender,
            from: at,
            at,
            won,
            fell: usize::from(won),
        },
    }
}

#[test]
fn fights_cities_and_news_of_the_others_stand_once_in_order() {
    let f = Fixture::new();
    let mut c = f.client();
    start(&mut c);
    founding(&mut c);
    c.chronicle = Default::default();
    let mut v = c.view().unwrap();
    let (me, city) = (v.observation.civ, v.observation.cities[0].clone());
    let foe = if me == 2 { 3 } else { 2 };
    let at = (city.x, city.y);
    v.sights = vec![
        seen(at, (foe, 2), (me, 2), false),
        seen(at, (foe, 2), (me, 2), true),
        Seen {
            turn: 1,
            after: 1,
            sight: Sight::City {
                name: city.name.clone(),
                at,
                from: Some(me),
                to: Some(foe),
            },
        },
    ];
    v.sight_serial = 3;
    v.dispatches = vec![Dispatch::Spoke {
        civ: foe,
        key: "GREETINGS",
        gold: 0,
        about: Default::default(),
    }];
    v.dispatch_serial = c.dispatch_listed + 1;
    c.sight_seen = 0;
    // Not before they have done with moving.
    v.phase = Phase::Opponents;
    c.list_the_others_moves(&v);
    assert!(entries(&c).is_empty());
    v.phase = Phase::Human;
    c.list_the_others_moves(&v);
    let there = entries(&c);
    assert_eq!(there.len(), 4, "{there:?}");
    // The attacker takes the city, so the two attacks are his.
    assert!(there[0].contains(" after 2 attacks"), "{there:?}");
    assert!(
        there[2].contains(" take") && there[2].contains(&city.name),
        "{there:?}"
    );
    assert!(
        there[3].ends_with(": 1 city lost, 1 unit fell"),
        "{there:?}"
    );
    // The log has them in words, and the same view brings nothing twice.
    assert!(c.notice_log.iter().any(|(_, l)| *l == there[2]));
    c.list_the_others_moves(&v);
    assert_eq!(entries(&c).len(), 4);

    // The original's own words for a lost city take the place of ours.
    v.sights.clear();
    v.sights.push(Seen {
        turn: 1,
        after: 1,
        sight: Sight::City {
            name: city.name.clone(),
            at,
            from: Some(me),
            to: Some(foe),
        },
    });
    v.sight_serial += 1;
    v.dispatches = vec![Dispatch::CityLost {
        civ: foe,
        name: city.name.clone(),
        at,
        gold: 77,
        razed: false,
    }];
    v.dispatch_serial += 1;
    c.list_the_others_moves(&v);
    let there = entries(&c);
    assert_eq!(there.len(), 5, "{there:?}");
    assert!(there[4].contains("77") && there[4].contains(&city.name));
}

#[test]
fn a_question_in_between_is_not_the_end_of_the_losses() {
    let f = Fixture::new();
    let mut c = f.client();
    start(&mut c);
    founding(&mut c);
    c.chronicle = Default::default();
    let mut v = c.view().unwrap();
    let me = v.observation.civ;
    let foe = if me == 2 { 3 } else { 2 };
    let at = (v.observation.cities[0].x, v.observation.cities[0].y);
    v.sights = vec![seen(at, (foe, 2), (me, 2), true)];
    (v.sight_serial, c.sight_seen) = (1, 0);
    v.decision = Some(Decision::Ransom {
        id: 9,
        city: v.cities[0],
        gold: 100,
    });
    c.list_the_others_moves(&v);
    assert_eq!(entries(&c).len(), 1);
    v.decision = None;
    v.sights.push(seen(at, (foe, 2), (me, 2), true));
    v.sight_serial = 2;
    c.list_the_others_moves(&v);
    let there = entries(&c);
    assert!(
        there.last().unwrap().ends_with(": 2 units fell"),
        "{there:?}"
    );
}

/// What only tells opens no box; what asks does; and without the list the boxes are there as before.
#[test]
fn the_turns_news_is_listed_and_opens_no_box() {
    let f = Fixture::new();
    let mut c = f.client();
    start(&mut c);
    dirty_scene(&mut c, 16);
    dirty_turn(&mut c);
    assert!(c.modal.is_none(), "{:?}", c.status);
    let there = entries(&c);
    let ours = [
        "The world has warmed: coasts turn to swamp and jungle, other land dries out.",
        "The land near Athena is polluted.",
        "The Nuclear Plant in Athena has melted down.",
    ];
    let told: Vec<_> = there
        .iter()
        .filter(|l| ours.contains(&l.as_str()))
        .collect();
    assert_eq!(told, ours, "{there:?}");
    assert!(c.dispatches.is_empty() && c.news.is_empty());

    c.action(Action::Events).unwrap();
    assert!(!c.list_shown() && c.list_rect_for_tests().is_none());
    assert!(storage::load_enhancements(&f.saves()).hide_events);
    c.stage_w = 1365.;
    assert_eq!(c.side().map(|s| s.1), Some(chrome::SIDE_W));
    c.action(Action::Events).unwrap();
    assert_eq!(c.side().map(|s| s.1), Some(LIST_OWN));
}

#[test]
fn growth_is_one_entry_and_other_news_leads_to_its_city() {
    let f = Fixture::new();
    let mut c = f.client();
    start(&mut c);
    founding(&mut c);
    c.chronicle = Default::default();
    let mut v = c.view().unwrap();
    let city = v.observation.cities[0].clone();
    v.observation.cities = (0..5)
        .map(|k| engine::player::CityView {
            index: city.index + k,
            name: format!("Town{k}"),
            ..city.clone()
        })
        .collect();
    let id = city.index;
    v.notices = vec![
        Notice::Grew(id),
        Notice::CityDestroyed(id + 1),
        Notice::Grew(id + 2),
        Notice::Grew(id + 3),
        Notice::Grew(id + 4),
    ];
    let lines: Vec<String> = (v.notices.iter()).map(|n| c.notice_text(&v, n)).collect();
    c.list_news(&v, &lines);
    assert_eq!(
        entries(&c),
        ["Town1 was lost", "Town0, Town2, Town3 and 1 more grew"]
    );
    v.notices = vec![Notice::Grew(id), Notice::Grew(id + 1)];
    c.list_news(&v, &vec![String::new(); 2]);
    assert_eq!(entries(&c)[2], "Town0 and Town1 grew");
}

/// A scenario's long message is cut in the list; a click opens all of it and goes to the city that it names.
#[test]
fn a_click_opens_a_long_message_whole() {
    let f = Fixture::new();
    let mut c = f.client();
    start(&mut c);
    founding(&mut c);
    c.chronicle = Default::default();
    let v = c.view().unwrap();
    let city = v.observation.cities[0].clone();
    let words = format!(
        "Riders come from the east and ask for shelter in {}. {} They will not go.",
        city.name,
        "Nobody knows who sent them, or why. ".repeat(8)
    );
    c.list_event(&v, "A short word.");
    c.list_event(&v, &words);
    c.pan.0 += 5000.;
    let before = c.checkpoint().unwrap();
    let (x, y, _, h) = c.list_rect_for_tests().unwrap();
    // The lowest entry is the newest.
    input(
        &mut c,
        Input::Click {
            x: x + 60.,
            y: y + h - 20.,
        },
    );
    let Some(Modal::Reading(reading)) = &c.modal else {
        panic!("{}", c.status);
    };
    let page = reading.page().unwrap();
    assert!(page.title.ends_with(" · message 2 of 2"), "{}", page.title);
    let lines = &page.lines;
    assert!(lines.join(" ").ends_with("They will not go."), "{lines:?}");
    key(&mut c, "ArrowLeft");
    assert_eq!(page_of(&c).1, "A short word.");
    key(&mut c, "Escape");
    assert_eq!(c.chronicle.looked_at(), None, "a key takes the mark away");
    let px = c.pan.0 + f64::from(city.x) * 32. * c.zoom;
    let (mx, _, mw, _) = c.map_rect();
    let there = c.copies(&v.observation, px).into_iter();
    assert!(there.into_iter().any(|px| (mx..mx + mw).contains(&px)));
    // A short one has nothing more to open.
    input(
        &mut c,
        Input::Click {
            x: x + 60.,
            y: y + h - 20. - 60.,
        },
    );
    assert!(c.modal.is_none(), "{}", c.status);
    assert_eq!(c.checkpoint().unwrap(), before, "presentation only");
}

/// Fall of Rome, one turn: the list names each city that was lost while the others moved, whoever they are.
#[test]
fn the_list_accounts_for_every_lost_city_of_fall_of_rome() {
    every_lost_city_is_told(AiPolicy::BuiltIn1, |name| {
        format!(" take {name} from the West Romans")
    });
}

/// The original's AI tells the plunder as well.
#[test]
fn the_list_accounts_for_every_city_lost_to_the_originals_ai() {
    every_lost_city_is_told(AiPolicy::OriginalUnits1, |name| {
        format!(" capture {name}. ")
    });
}

fn every_lost_city_is_told(opponents: AiPolicy, told_so: impl Fn(&str) -> String) {
    let file = "FallRome/ROMFALL.scn";
    let Some(home) = std::env::var_os("CIVTOT_HOME") else {
        eprintln!("skipping: CIVTOT_HOME unset");
        return;
    };
    let home = std::path::PathBuf::from(home);
    if !home.join(file).is_file() {
        eprintln!("skipping: no FallRome scenario");
        return;
    }
    let scratch = tempfile::tempdir().unwrap();
    let home = home.to_string_lossy().into_owned();
    let mut c = Client::with_fallback(home, scratch.path().join("saves"), None);
    c.seed = "3".into();
    c.scenario_opponents = Some(opponents);
    c.pick_scenario(file).unwrap();
    button(&mut c, "Play alone");
    // The box with the great news is to be there however long the machine takes.
    c.options.set_great(crate::client::options::GreatNews::Wait);
    assert!(c.loaded.is_some() && c.modal.is_none(), "{}", c.status);
    let own = |c: &Client| -> std::collections::BTreeSet<String> {
        let o = c.view().unwrap().observation;
        let own = o.cities.into_iter().filter(|k| k.owner == o.civ);
        own.map(|k| k.name).collect()
    };
    let before = own(&c);
    c.chronicle = Default::default();
    key(&mut c, "Ctrl+n");
    key(&mut c, "Enter");
    for _ in 0..4000 {
        let v = c.view().unwrap();
        if v.decision.is_some() {
            // The barbarians' demand is still a box, and the answer is "Do your worst!".
            assert!(
                matches!(c.modal, Some(Modal::Ransom { .. })),
                "{}",
                c.status
            );
            key(&mut c, "Enter");
        } else if v.phase == Phase::Human {
            break;
        } else {
            input(&mut c, Input::Tick);
        }
    }
    let after = own(&c);
    let lost: Vec<_> = before.difference(&after).collect();
    // One box tells of them all, or of the first five; the rest opens none.
    let boxed = great_lines(&c).join(" ");
    let named = lost.iter().filter(|name| boxed.contains(**name)).count();
    assert_eq!(named, lost.len().min(5), "{boxed}");
    while c.modal.is_some() {
        assert!(matches!(c.modal, Some(Modal::Great(_))), "{}", c.status);
        key(&mut c, "Enter");
    }
    let there = entries(&c);
    assert!(
        !lost.is_empty(),
        "a turn in which nothing falls shows nothing"
    );
    for name in &lost {
        let told = there.iter().filter(|l| l.contains(&told_so(name)));
        assert_eq!(told.count(), 1, "{name}: {there:#?}");
    }
    let sum = there
        .iter()
        .filter(|l| l.contains("lost,") || l.ends_with("lost"));
    let words = format!("{} cit", lost.len());
    assert!(sum.into_iter().any(|l| l.contains(&words)), "{there:#?}");
}

/// The title and the first line of the page that is read.
fn page_of(c: &Client) -> (String, String) {
    let Some(Modal::Reading(reading)) = &c.modal else {
        panic!("nothing is read: {}", c.status);
    };
    let page = reading.page().unwrap();
    (page.title.clone(), page.lines[0].clone())
}

/// A scenario that has just begun and has told `texts`, with its first choice open.
fn begun(f: &Fixture, texts: &[&str]) -> Client {
    let mut c = f.client();
    button(&mut c, "Start game");
    assert!(matches!(c.modal, Some(Modal::Research)), "{}", c.status);
    c.chronicle = Default::default();
    let v = c.view().unwrap();
    for text in texts {
        c.list_event(&v, text);
    }
    c.opening = true;
    c.read_the_opening(&v);
    c
}

/// The opening's texts come once, all of them, before the first choice; its buttons stay at one place.
#[test]
fn a_long_opening_is_read_before_the_first_choice() {
    let f = Fixture::new();
    let long = "The tribes gather beyond the river. ".repeat(6);
    let endless = "Nobody knows what they will do next. ".repeat(40);
    let mut c = begun(&f, &["To the players.", &long, &endless]);
    let before = c.checkpoint().unwrap();
    let labels = |c: &Client| -> Vec<String> {
        let all = c.buttons().into_iter();
        all.map(|b| b.label).collect()
    };
    assert!(page_of(&c).0.ends_with(" · message 1 of 3"));
    assert_eq!(labels(&c), ["Next [Enter]", "Close [Esc]"]);
    let foot = c.buttons()[0].y;
    key(&mut c, "Enter");
    assert!(page_of(&c).1.starts_with("The tribes gather"));
    assert_eq!(labels(&c), ["Next [Enter]", "Back [←]", "Close [Esc]"]);
    assert_eq!(c.buttons()[0].y, foot);
    // By the button too, from the keyboard.
    key(&mut c, "Tab");
    key(&mut c, "Enter");
    assert!(page_of(&c).0.ends_with("1 of 3"));
    button(&mut c, "Next");
    // One that is too long for the box has all its words on several pages.
    let mut words = String::new();
    let mut pages = 0;
    loop {
        key(&mut c, "Enter");
        let Some(Modal::Reading(reading)) = &c.modal else {
            break;
        };
        let page = reading.page().unwrap();
        pages += 1;
        let title = format!("message 3 of 3, page {pages} of 2");
        assert!(page.title.ends_with(&title), "{}", page.title);
        words += &(page.lines.join(" ") + " ");
    }
    assert_eq!((pages, words.trim_end()), (2, endless.trim_end()));
    assert!(matches!(c.modal, Some(Modal::Research)), "{}", c.status);
    // Once is enough.
    let v = c.view().unwrap();
    c.read_the_opening(&v);
    assert!(matches!(c.modal, Some(Modal::Research)));
    assert_eq!(c.checkpoint().unwrap(), before, "presentation only");

    let mut c = begun(&f, &[&long]);
    assert!(!page_of(&c).0.contains("message"));
    assert_eq!(labels(&c), ["Close [Enter]"]);
    key(&mut c, "Escape");
    assert!(matches!(c.modal, Some(Modal::Research)), "the choice comes");
}

/// What the list has room for opens nothing, nor does a game without the list.
#[test]
fn a_short_opening_stays_in_the_list() {
    let f = Fixture::new();
    let c = begun(&f, &["To the players.", "The tribes gather."]);
    assert!(matches!(c.modal, Some(Modal::Research)));
    assert!(!c.opening);
    let mut c = f.client();
    unlisted(&mut c);
    button(&mut c, "Start game");
    let v = c.view().unwrap();
    c.list_event(&v, &"The tribes gather beyond the river. ".repeat(6));
    c.opening = true;
    c.read_the_opening(&v);
    assert!(matches!(c.modal, Some(Modal::Research)));
}

/// An entry that is cut says that there is more, inside the column; one that opens nothing does not.
#[test]
fn a_cut_entry_says_that_there_is_more() {
    let f = Fixture::new();
    let mut c = f.client();
    start(&mut c);
    c.chronicle = Default::default();
    let v = c.view().unwrap();
    c.list_event(&v, "A short word.");
    c.list_event(&v, &"The tribes gather beyond the river. ".repeat(6));
    let (x, _, w, _) = c.list_rect_for_tests().unwrap();
    let mut draws = Vec::new();
    c.list_draw(&mut draws);
    let more: Vec<_> = (draws.iter())
        .filter_map(|d| match d {
            Draw::Words { x, parts, .. } if parts.iter().any(|p| p.text == "more") => {
                Some((*x, parts.clone()))
            }
            _ => None,
        })
        .collect();
    let [(from, parts)] = &more[..] else {
        panic!("{more:?}");
    };
    let last = parts.last().unwrap();
    assert_eq!(
        (last.text.as_str(), last.color.as_str()),
        ("more", style::gold())
    );
    let long: f64 = (parts.iter())
        .map(|p| style::letters_width(&p.text, 15))
        .sum();
    assert!(from + long * 1.06 <= x + w - 8., "{parts:?}");
    assert!(
        long * 1.06 > 60.,
        "only as many words go as must: {parts:?}"
    );
}
