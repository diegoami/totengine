//! Warnings in time: what the next turn will bring the person's cities.
use super::*;
use engine::city_told::CityTold;
use engine::human::Notice;
use engine::warnings::Warning;

/// Answers whatever waits, the first that is offered.
fn answer(c: &mut Client) {
    for _ in 0..50 {
        if c.view().unwrap().decision.is_none() {
            break;
        }
        c.required();
        match c.modal {
            Some(Modal::Research) => research(c),
            _ => key(c, "Enter"),
        }
    }
    c.modal = None;
}

fn next_turn(c: &mut Client) {
    let turn = c.view().unwrap().observation.turn;
    c.modal = None;
    c.order(Command::EndTurn).unwrap();
    for _ in 0..40_000 {
        let v = c.view().unwrap();
        if v.decision.is_some() {
            answer(c);
        }
        if v.phase == Phase::Human && v.observation.turn != turn {
            break;
        }
        input(c, Input::Tick);
        c.hurry_move();
    }
    // An answer may give the word back to the others for a while.
    for _ in 0..40_000 {
        answer(c);
        let v = c.view().unwrap();
        if v.phase == Phase::Human && v.decision.is_none() {
            break;
        }
        c.advancing = true;
        input(c, Input::Tick);
    }
    let v = c.view().unwrap();
    assert!(
        v.observation.turn > turn && v.phase == Phase::Human,
        "{}",
        c.status
    );
}

/// Twelve turns of The Fall of Rome in which the person does nothing and the others play. That the warnings are exact where
/// nobody comes between is tested in `engine::warnings`.
#[test]
fn what_is_foretold_comes() {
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
    let (mut total, mut kept) = (0, 0);
    for _ in 0..12 {
        let session = &c.loaded.as_ref().unwrap().session;
        let before = c.checkpoint();
        let said = session.city_warnings();
        assert_eq!(c.checkpoint(), before);
        let riots: Vec<usize> = session
            .city_moods()
            .iter()
            .filter(|m| m.1)
            .map(|m| m.0)
            .collect();
        next_turn(&mut c);
        let v = c.view().unwrap();
        let mut came: Vec<(usize, Warning)> = Vec::new();
        for n in &v.notices {
            match n {
                Notice::City(k, CityTold::Hunger(_)) => came.push((*k, Warning::Starves)),
                Notice::City(k, CityTold::Disorder) if !riots.contains(k) => {
                    came.push((*k, Warning::Disorder))
                }
                Notice::City(k, CityTold::NeedsToGrow(i)) => {
                    came.push((*k, Warning::NeedsToGrow(*i)))
                }
                _ => {}
            }
        }
        let own = |k: usize| {
            let mut cities = v.observation.cities.iter();
            cities.any(|c| c.index == k && c.owner == v.observation.civ)
        };
        for &(k, w) in said.iter().filter(|w| own(w.0)) {
            total += 1;
            kept += usize::from(match w {
                Warning::StoresRunOut => {
                    let mut stores = 0;
                    let session = &mut c.loaded.as_mut().unwrap().session;
                    session.edit_world_for_tests(|w, _| stores = w.cities[k].food_box as i16);
                    stores < 0
                }
                Warning::NothingFollows(built) => v.notices.contains(&Notice::Production(k, built)),
                _ => came.contains(&(k, w)),
            });
        }
        // Hunger never comes unsaid.
        for one in came.iter().filter(|c| c.1 == Warning::Starves) {
            assert!(said.contains(one), "{one:?}: {said:?}");
        }
    }
    // The enemy may have come to a city's fields since, or left them.
    assert!(total >= 6 && kept * 4 >= total * 3, "{kept} of {total}");
}

/// The entries of a turn, by the words that they begin with.
fn entries(c: &Client) -> Vec<String> {
    c.chronicle
        .words_for_tests()
        .iter()
        .map(ToString::to_string)
        .collect()
}

#[test]
fn the_list_warns_once_a_turn_and_leads_to_the_city() {
    let f = Fixture::new();
    for on in [true, false] {
        let mut c = f.client();
        start(&mut c);
        founding(&mut c);
        c.modal = None;
        (c.city_open, c.options.warnings) = (false, on);
        let session = &mut c.loaded.as_mut().unwrap().session;
        session.edit_world_for_tests(|w, _| {
            // Nothing in the stores, and a square that gives no food.
            w.cities[0].food_box = -3i16 as u16;
            w.cities[0].size = 4;
        });
        let city = c.view().unwrap().observation.cities[0].clone();
        let before = c.checkpoint();
        c.chronicle = Default::default();
        c.warned = None;
        input(&mut c, Input::Focus { focused: true });
        let told = entries(&c);
        assert_eq!(!told.is_empty(), on, "{told:?}");
        assert_eq!(c.checkpoint(), before);
        if !on {
            continue;
        }
        let says = "Athena has no food left: next turn it starves";
        assert!(told.iter().any(|t| t.starts_with(says)), "{told:?}");
        let n = told.iter().position(|t| t.starts_with(says)).unwrap();
        assert_eq!(c.chronicle.places_for_tests()[n], Some((city.x, city.y)));
        assert!(c.notice_log.iter().any(|l| l.1.starts_with(says)));
        // Once.
        input(&mut c, Input::Focus { focused: true });
        assert_eq!(entries(&c).len(), told.len());
    }
}

/// The line at the bottom ends before the column at the right, which has words at that height too.
#[test]
fn the_bottom_line_ends_before_the_list() {
    let f = Fixture::new();
    let mut c = f.client();
    start(&mut c);
    c.modal = None;
    c.status = "A long word to the person. ".repeat(12);
    let side = c.side().unwrap().0;
    let draws = c.frame().draws;
    let line = draws.iter().find_map(|d| match d {
        Draw::Text {
            x, y, text, size, ..
        } if *y == 744. && *x == 30. => Some((text.clone(), x + ledger::width(text, *size))),
        _ => None,
    });
    let (words, end) = line.unwrap();
    assert!(words.ends_with('…') && end <= side, "{words} {end} {side}");
    assert!(end > side - 60., "{end} {side}");
}
