//! Great news: which has a box, with what picture, and that the others and the option keep it away.
use super::*;

/// The Fall of Rome as the West Romans, or nothing without an installation.
fn rome(scratch: &Path) -> Option<Client> {
    let home = std::env::var("CIVTOT_HOME").ok()?;
    let mut c = seeded_client(home, scratch.join("saves"));
    c.pick_scenario("FallRome/ROMFALL.scn").ok()?;
    key(&mut c, "Enter");
    while c.modal.is_some() {
        key(&mut c, "Enter");
    }
    // What was there at the start is no news.
    let v = c.whole_view()?;
    c.hear_great_news(&v);
    Some(c)
}

/// Changes the world as the others' turn does, and lets the client look at it.
fn happens(c: &mut Client, change: impl FnOnce(&mut engine::WorldState)) {
    let session = &mut c.loaded.as_mut().unwrap().session;
    session.edit_world_for_tests(|w, _| change(w));
    c.great.look_again();
    c.refresh();
    let v = c.whole_view().unwrap();
    c.hear_great_news(&v);
}

fn slot(c: &Client, name: &str) -> usize {
    let v = c.view().unwrap();
    let city = v.observation.cities.iter().find(|x| x.name == name);
    city.map(|x| x.index).unwrap()
}

fn news(c: &Client) -> (String, String) {
    let Some(Modal::Great(news)) = &c.modal else {
        panic!("no box: {}", c.status)
    };
    (news.title.clone(), news.lines.join(" "))
}

/// Of two cities lost at once one box tells, with the installation's picture of a siege; then of one that was won, where the
/// place can be shown.
#[test]
fn a_city_lost_or_taken_has_a_box_with_a_picture() {
    let scratch = tempfile::tempdir().unwrap();
    let Some(mut c) = rome(scratch.path()) else {
        return;
    };
    let (genua, pisa) = (slot(&c, "Genua"), slot(&c, "Carthago"));
    let v = c.view().unwrap();
    let theirs = v.observation.cities.iter();
    let theirs = theirs
        .clone()
        .find(|x| x.owner != v.observation.civ && x.owner != 0);
    let (theirs, whose) = theirs.map(|x| (x.index, x.owner)).unwrap();
    let name = v.observation.cities.iter().find(|x| x.index == theirs);
    let name = name.unwrap().name.clone();
    happens(&mut c, |w| {
        w.cities[genua].owner = u16::from(whose);
        w.cities[pisa].owner = u16::from(whose);
        w.cities[theirs].owner = u16::from(v.observation.civ);
    });
    let people = c.loaded.as_ref().unwrap().session.names_of(whose).plural;
    let (title, lines) = news(&c);
    assert_eq!(title, "We have lost 2 cities");
    for city in ["Genua", "Carthago"] {
        let line = format!("The {people} have taken {city}.");
        assert!(lines.contains(&line), "{lines}");
    }
    let picture = c.frame().draws.into_iter().find_map(|d| match d {
        Draw::Sprite { sprite, w, h, .. } if sprite.starts_with("news-") => Some((sprite, w, h)),
        _ => None,
    });
    assert_eq!(picture, Some(("news-70".into(), 508., 308.)));
    let shown = c.picture("news-70").unwrap();
    assert_eq!((shown.w, shown.h), (290, 176));
    let (x, y, w, h) = c.asking_rect_for_tests().unwrap();
    assert!(x >= 0. && y >= 0. && x + w <= 1024. && y + h <= 768.);
    // One place alone is offered to be shown.
    let labels = |c: &Client| c.buttons().into_iter().map(|b| b.label).collect::<Vec<_>>();
    assert!(!labels(&c).contains(&"Show the place".to_string()));
    key(&mut c, "Enter");
    let (title, lines) = news(&c);
    assert_eq!(title, "A city is ours");
    assert!(lines.starts_with(&format!("{name} is ours.")), "{lines}");
    button(&mut c, "Show the place");
    assert!(c.modal.is_none());
    let at = c.view().unwrap();
    let at = at.observation.cities.iter().find(|x| x.index == theirs);
    assert_eq!(c.inspect, at.map(|x| (x.x, x.y)));
    // A box can go by itself after a moment, and can send all of its kind away; the list has the news in any case.
    let again = |c: &mut Client| {
        let news = super::super::great::News::for_tests("A city is ours");
        c.open(Modal::Great(news));
    };
    c.options
        .set_great(super::super::options::GreatNews::Moment);
    again(&mut c);
    assert!(c.ticks());
    input(&mut c, Input::Tick);
    assert!(c.modal.is_some(), "it can be read first");
    c.great.a_moment_later();
    input(&mut c, Input::Tick);
    assert!(c.modal.is_none());
    again(&mut c);
    button(&mut c, "Do not show these again");
    assert!(c.modal.is_none() && !c.options.great_news);
    let kept = Client::with_fallback(String::new(), c.saves.clone(), None).options;
    assert!(!kept.great_news);
    c.options.set_great(super::super::options::GreatNews::Wait);
    // Nothing is told twice.
    c.great.look_again();
    let v = c.whole_view().unwrap();
    c.hear_great_news(&v);
    assert!(c.modal.is_none());
}

/// A wonder of one's own and one of the others', a people that ends, and one that breaks in two.
#[test]
fn wonders_and_the_fate_of_peoples_have_boxes() {
    let scratch = tempfile::tempdir().unwrap();
    let Some(mut c) = rome(scratch.path()) else {
        return;
    };
    let v = c.view().unwrap();
    let me = v.observation.civ;
    let roma = slot(&c, "Roma");
    let free = {
        let session = &mut c.loaded.as_mut().unwrap().session;
        let mut free = Vec::new();
        session.edit_world_for_tests(|w, _| {
            free = (0..28).filter(|&i| w.wonders[i] == -1).collect();
        });
        free
    };
    let theirs = v
        .observation
        .cities
        .iter()
        .find(|x| x.owner > 0 && x.owner != me);
    let theirs = theirs.unwrap();
    let theirs = (theirs.index, theirs.owner);
    happens(&mut c, |w| {
        w.wonders[free[0]] = roma as i16;
        w.wonders[free[1]] = theirs.0 as i16;
    });
    let (title, lines) = news(&c);
    assert_eq!(title, "A Wonder of the World");
    let wonder = |i: usize| c.item_name(-(i as i8 + 40));
    let people = c.loaded.as_ref().unwrap().session.names_of(theirs.1).plural;
    let own = format!("Roma has finished a great work: {}.", wonder(free[0]));
    let other = format!("The {people} have finished {} in ", wonder(free[1]));
    assert!(lines.contains(&own) && lines.contains(&other), "{lines}");
    let fireworks = |c: &Client| {
        let mut draws = c.frame().draws.into_iter();
        draws.any(|d| matches!(d, Draw::Sprite { sprite, .. } if sprite == "news-74"))
    };
    assert!(fireworks(&c));
    key(&mut c, "Enter");
    // A people that one has met is destroyed.
    let met = c.view().unwrap().contacts;
    let calleva = v.observation.cities.iter().find(|k| k.name == "Calleva");
    let near = calleva.unwrap().owner;
    let met = met.iter().map(|k| k.civilization);
    let end = { met }.find(|&k| k != 0 && k != near).unwrap();
    let name = c.loaded.as_ref().unwrap().session.names_of(end).plural;
    happens(&mut c, |w| {
        w.ai_state.alive_mask &= !(1 << end);
        for city in w.cities.iter_mut().filter(|k| k.owner == u16::from(end)) {
            city.city_id = 0;
        }
        w.units.retain(|u| u.owner != end);
    });
    let (title, lines) = news(&c);
    assert_eq!(
        (title.as_str(), lines),
        ("The end of a people", format!("The {name} are no more."))
    );
    key(&mut c, "Enter");
    assert!(c.modal.is_none());
    // Another breaks in two: somebody who was not there has cities of theirs.
    let v = c.view().unwrap();
    let mut cities = v.observation.cities.iter();
    // One in sight; of those in the fog nobody hears.
    let calleva = cities.find(|k| k.name == "Calleva").unwrap();
    let (old, at) = (calleva.owner, (calleva.x - 1, calleva.y - 1));
    assert_ne!(old, end);
    happens(&mut c, |w| {
        w.ai_state.alive_mask |= 1 << end;
        let scout = w.units.iter_mut().find(|u| u.id != 0 && u.owner == me);
        let scout = scout.unwrap();
        (scout.x, scout.y) = at;
        let theirs = w.cities.iter_mut();
        let theirs = theirs.filter(|k| k.city_id != 0 && k.owner == u16::from(old));
        theirs.for_each(|k| k.owner = u16::from(end));
    });
    let (title, lines) = news(&c);
    assert_eq!(title, "Civil war", "{lines}");
    let old = c.loaded.as_ref().unwrap().session.names_of(old).plural;
    assert!(
        lines.starts_with(&format!("The {old} are divided: the {name} ")),
        "{lines}"
    );
    let picture = c.frame().draws.into_iter();
    assert!({ picture }.any(|d| matches!(d, Draw::Sprite { sprite, .. } if sprite == "news-72")));
}

/// With the option off, nothing opens; the list tells it as always.
#[test]
fn a_game_option_turns_the_boxes_off() {
    let scratch = tempfile::tempdir().unwrap();
    let Some(mut c) = rome(scratch.path()) else {
        return;
    };
    key(&mut c, "Ctrl+o");
    let row = c.buttons().into_iter().map(|b| b.label);
    let row = row
        .into_iter()
        .find(|l| l.contains("Pictures for great news"));
    assert_eq!(row.as_deref(), Some("[x] Pictures for great news"));
    button(&mut c, "Pictures for great news");
    key(&mut c, "Escape");
    assert!(!c.options.great_news);
    let genua = slot(&c, "Genua");
    happens(&mut c, |w| w.cities[genua].owner = 2);
    assert!(c.modal.is_none());
    // Switched on again, what has been is not told any more.
    c.options.great_news = true;
    c.great.look_again();
    let v = c.whole_view().unwrap();
    c.hear_great_news(&v);
    assert!(c.modal.is_none());
}

/// Without an installation the box has its words and no picture.
#[test]
fn without_an_installation_the_box_has_words() {
    let f = Fixture::new();
    let mut c = f.client();
    start(&mut c);
    founding(&mut c);
    happens(&mut c, |w| w.cities[0].owner = 2);
    let (title, lines) = news(&c);
    assert_eq!(title, "We have lost a city");
    assert!(lines.contains("Athena"), "{lines}");
    let draws = c.frame().draws;
    assert!(!draws
        .iter()
        .any(|d| matches!(d, Draw::Sprite { sprite, .. } if sprite.starts_with("news-"))));
    key(&mut c, "Escape");
    assert!(!matches!(c.modal, Some(Modal::Great(_))));
}

/// A city that an older save does not have yet is not lost, nor is one of a later save news.
#[test]
fn a_loaded_save_is_no_news() {
    let f = Fixture::new();
    let mut c = f.client();
    start(&mut c);
    let save = |c: &mut Client, name: &str| {
        key(c, "Ctrl+s");
        edit(c, name);
        key(c, "Enter");
    };
    let load = |c: &mut Client, name: &str| {
        key(c, "Ctrl+l");
        edit(c, name);
        key(c, "Enter");
        assert!(c.status == format!("Loaded: {name}"), "{}", c.status);
    };
    if matches!(c.modal, Some(Modal::Research)) {
        key(&mut c, "Enter");
    }
    save(&mut c, "before");
    founding(&mut c);
    key(&mut c, "Escape");
    assert!(!c.city_open);
    save(&mut c, "after");
    let cities = |c: &Client| c.view().unwrap().cities.len();
    for (name, there) in [("before", 0), ("after", 1), ("before", 0)] {
        load(&mut c, name);
        assert_eq!(cities(&c), there);
        for _ in 0..3 {
            let v = c.whole_view().unwrap();
            c.hear_great_news(&v);
            assert!(!matches!(c.modal, Some(Modal::Great(_))), "{name}");
        }
    }
}
