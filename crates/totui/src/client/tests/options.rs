//! "Game Options": the box, and what each of its rows does.
use super::super::options::GameOption;
use super::*;
use engine::city_told::CityTold;
use engine::human::Notice;

/// The box, framed on the row of an option.
fn frame(c: &mut Client, option: GameOption) {
    let at = c.buttons();
    let at = at
        .iter()
        .position(|b| matches!(b.action, Action::ToggleOption(o) if o == option));
    c.focus_button = at.expect("its row");
}

#[test]
fn the_box_has_the_originals_rows_and_tells_what_they_do() {
    let f = Fixture::new();
    fs::write(
        f.rules_root().join("Original/Game.txt"),
        "@GAMEOPTIONS\n@checkbox\n@options\nNoise\nTunes\nStay.\nKeep.\nA\nB\nC\nD\nE\nMouse\nClose\n\n",
    )
    .unwrap();
    let mut c = f.client();
    start(&mut c);
    c.modal = None;
    c.action(Action::Options).unwrap();
    let labels: Vec<String> = c.buttons().into_iter().map(|b| b.label).collect();
    for row in [
        "[x] Noise",
        "[x] Tunes",
        "[x] Stay",
        "[x] Keep",
        "[x] Mouse",
        "[x] Close",
    ] {
        assert!(labels.contains(&row.to_string()), "{row}: {labels:?}");
    }
    assert_no_overlaps(&c, "options");
    frame(&mut c, GameOption::WaitAtEnd);
    assert!(texts_of(&c)
        .iter()
        .any(|t| t.contains("the turn ends by itself")));
    button(&mut c, "[x] Stay");
    assert!(!c.options.wait_at_end);
    assert_eq!(c.status, "Stay: off.");
    button(&mut c, "[x] Mouse");
    assert!(texts_of(&c)
        .iter()
        .any(|t| t.contains("or a drag, moves it")));
    // Kept for the next client.
    assert!(!f.client().options.wait_at_end);
}

/// Without waiting the turn ends after the last unit's order, but not by itself where no unit had one.
#[test]
fn the_turn_ends_by_itself_after_the_last_unit() {
    for wait in [true, false] {
        let f = Fixture::new();
        let mut c = f.client();
        start(&mut c);
        founding(&mut c);
        c.options.wait_at_end = wait;
        let turn = |c: &Client| c.view().unwrap().observation.turn;
        let first = turn(&c);
        // The founders had their order; whoever is left skips the turn.
        for _ in 0..20 {
            let order = if c.moving { " " } else { "c" };
            key(&mut c, order);
            if !c.moving {
                break;
            }
        }
        key(&mut c, "c");
        let ended = c.view().unwrap().phase != Phase::Human || turn(&c) > first;
        assert_eq!(ended, !wait, "{}", c.status);
        if wait {
            continue;
        }
        // The next turn: a box that is open holds it, and an idle turn waits.
        ready(&mut c);
        while matches!(c.modal, Some(Modal::Research)) {
            research(&mut c);
        }
        let next = turn(&c);
        c.modal = None;
        c.moving = false;
        c.ordered_on = None;
        input(&mut c, Input::Focus { focused: true });
        assert_eq!((turn(&c), c.view().unwrap().phase), (next, Phase::Human));
    }
}

/// The others' moves in sight are shown one by one, the map goes there, and the game is the same one as without.
#[test]
fn enemy_moves_are_shown_one_after_the_other() {
    let Ok(home) = std::env::var("CIVTOT_HOME") else {
        return;
    };
    let scratch = tempfile::tempdir().unwrap();
    let mut c = seeded_client(home, scratch.path().join("saves"));
    if c.pick_scenario("FallRome/ROMFALL.scn").is_err() {
        return;
    }
    button(&mut c, "Play alone");
    while c.modal.is_some() {
        match c.modal {
            Some(Modal::Research) => research(&mut c),
            _ => key(&mut c, "Enter"),
        }
    }
    key(&mut c, "Ctrl+s");
    edit(&mut c, "same");
    key(&mut c, "Enter");
    let mut boards = Vec::new();
    for show in [false, true] {
        c.modal = None;
        c.options.show_enemies = show;
        c.order(Command::EndTurn).unwrap();
        let mut shown = Vec::new();
        for _ in 0..20_000 {
            if c.view().unwrap().phase != Phase::Opponents {
                break;
            }
            input(&mut c, Input::Tick);
            if let Some((slot, at)) = c.hurry_move() {
                assert!(show);
                let v = c.view().unwrap();
                let unit = v
                    .observation
                    .units
                    .iter()
                    .find(|u| u.index == slot)
                    .unwrap();
                assert_eq!((unit.x, unit.y), at);
                assert_ne!(unit.owner, v.observation.civ);
                assert!(c.comfortably_in_view(at, true), "the map goes there");
                let draws = c.frame().draws;
                assert!(draws
                    .iter()
                    .any(|d| matches!(d, Draw::Cursor { blink: false, .. })));
                assert!(!texts_of(&c)
                    .iter()
                    .any(|t| t.contains("Opponents are moving")));
                shown.push(slot);
            }
        }
        assert_eq!(!shown.is_empty(), show);
        assert!(c.shown_move.is_none());
        let mut board = 0;
        let session = &mut c.loaded.as_mut().unwrap().session;
        session.edit_world_for_tests(|w, _| board = w.checksum());
        boards.push(board);
        // Again from the same moment.
        c.modal = None;
        key(&mut c, "Ctrl+l");
        edit(&mut c, "same");
        key(&mut c, "Enter");
    }
    assert_eq!(boards[0], boards[1]);
}

#[test]
fn a_shown_unit_slides_and_rests_as_chosen() {
    let f = super::battles::fixture();
    for (fast, no_pause) in [(false, false), (true, false), (false, true), (true, true)] {
        let mut c = f.client();
        let (at, _) = super::battles::scene(&mut c, &[5], &[3]);
        (
            c.options.show_enemies,
            c.options.fast_slide,
            c.options.no_pause,
        ) = (true, fast, no_pause);
        let v = c.view().unwrap();
        let other = v.observation.units.iter().find(|u| u.owner == 2).unwrap();
        c.show_a_move_for_tests(other.index, (at.0 + 4, at.1), (at.0 + 2, at.1));
        assert_eq!(c.move_wait(), 30, "it slides");
        let (_, (dx, dy)) = c.sliding().unwrap();
        assert!(dx > 0. && dx <= 64. && dy == 0.);
        // How long it stands is the pace's; the original's row "No pause" takes that away.
        let (slide, _) = c.shown_lengths_for_tests();
        assert_eq!(slide.as_millis() < 100, fast);
        assert_eq!(c.told_for_tests().0.is_zero(), no_pause);
        assert!(c.shows_a_move());
        c.hurry_move();
        assert!(!c.shows_a_move());
        assert_eq!((c.move_wait(), c.sliding()), (0, None));
    }
}

fn lesson(c: &Client) -> Option<String> {
    match &c.modal {
        Some(Modal::Reading(r)) => r.page().map(|p| p.title.clone()),
        _ => None,
    }
}

/// The lessons come when they are of use, once, in the installation's words or ours; and none without the option.
#[test]
fn lessons_are_given_once() {
    let f = Fixture::new();
    let mut c = f.client();
    start(&mut c);
    founding(&mut c);
    assert_eq!(lesson(&c), None, "off as before");

    fs::write(
        f.rules_root().join("Original/Tutorial.txt"),
        "@FIRSTPRODUCT\n@width=400\n@title=Lesson of the city\nBuild\nwisely.\n^\n^Always.\n\n",
    )
    .unwrap();
    let mut c = f.client();
    c.options.tutorial = true;
    button(&mut c, "Start game");
    // Before the first choice of an advance; after it the choice is there again.
    assert_eq!(lesson(&c).as_deref(), Some("Advances"));
    key(&mut c, "Enter");
    assert!(matches!(c.modal, Some(Modal::Research)), "{}", c.status);
    research(&mut c);
    assert_eq!(lesson(&c).as_deref(), Some("Your first city"));
    assert_no_overlaps(&c, "lesson");
    key(&mut c, "Enter");
    assert_eq!(lesson(&c), None);
    founding(&mut c);
    key(&mut c, "c");
    assert_eq!(lesson(&c).as_deref(), Some("Lesson of the city"));
    assert!(texts_of(&c).join(" ").contains("wisely."));
    key(&mut c, "Enter");
    key(&mut c, "c");
    assert_eq!(lesson(&c), None, "told once");
}

/// What the person has, their news and the turn bring the others.
#[test]
fn every_lesson_has_its_moment() {
    let f = Fixture::new();
    let mut c = f.client();
    start(&mut c);
    founding(&mut c);
    c.options.tutorial = true;
    c.teach();
    c.modal = None;
    let v = c.view().unwrap();
    let city = v.cities[0].slot;
    let due = |c: &Client, v: &HumanView| c.lesson_due_for_tests(v);
    let news = |notice: Notice| {
        let mut v = v.clone();
        v.notices = vec![notice];
        v
    };
    for (id, key) in [
        (71, "REPUBLIC"),
        (67, "RAILROADS"),
        (84, "TRADE"),
        (88, "WRITING"),
    ] {
        assert_eq!(due(&c, &news(Notice::Discovery(id))), Some(key));
    }
    assert_eq!(due(&c, &news(Notice::Discovery(3))), None);
    let told = |t| news(Notice::City(city, t));
    assert_eq!(due(&c, &told(CityTold::Disorder)), Some("DISORDER"));
    assert_eq!(due(&c, &told(CityTold::NeedsToGrow(9))), Some("AQUEDUCT"));
    assert_eq!(due(&c, &told(CityTold::NeedsToGrow(23))), None);
    let at = |turn: i16, size: u16| {
        let mut v = v.clone();
        v.observation.turn = turn;
        v.observation.cities[0].size = size;
        v
    };
    for (turn, key) in [(20, "HELP1"), (40, "HELP2"), (60, "HELP1"), (80, "HELP2")] {
        assert_eq!(due(&c, &at(turn, 1)), Some(key));
    }
    assert_eq!(due(&c, &at(35, 3)), Some("ONECITY"));
    assert_eq!((due(&c, &at(35, 2)), due(&c, &at(36, 3))), (None, None));
    let mut free = v.clone();
    free.observation.government = 5;
    assert_eq!(due(&c, &free), Some("DEMOCRATS"));
    c.city_open = true;
    c.city = Some(v.cities[0]);
    assert_eq!(due(&c, &at(5, 4)), Some("CITYSTUFF"));
    assert_eq!(due(&c, &at(5, 3)), None);
}

/// Each new advance opens its page, over the choice of the next one, and closing it goes back.
#[test]
fn new_advances_open_their_page() {
    let Ok(home) = std::env::var("CIVTOT_HOME") else {
        return;
    };
    for on in [false, true] {
        let scratch = tempfile::tempdir().unwrap();
        let mut c = seeded_client(home.clone(), scratch.path().join("saves"));
        start(&mut c);
        founding(&mut c);
        c.options.pedia_for_advances = on;
        c.modal = None;
        key(&mut c, "c");
        assert!(c.modal.is_none(), "nothing is new");
        let me = usize::from(c.view().unwrap().observation.civ);
        let grant = |c: &mut Client, n: usize| {
            let session = &mut c.loaded.as_mut().unwrap().session;
            session.edit_world_for_tests(|w, _| w.techs[me][n / 8] |= 1 << (n % 8));
        };
        grant(&mut c, 71);
        grant(&mut c, 84);
        key(&mut c, "c");
        for advance in [71, 84].into_iter().filter(|_| on) {
            let name = c.tech_name(advance);
            assert!(matches!(c.modal, Some(Modal::Pedia { .. })), "{}", c.status);
            assert!(texts_of(&c).iter().any(|t| t.contains(&name)), "{name}");
            assert!(c.buttons().iter().any(|b| b.label == "Close [Enter]"));
            key(&mut c, "Escape");
        }
        assert!(c.modal.is_none(), "{on}");
    }
}

/// Whoever is fortified or sleeps still has movement, but does not hold the turn; a unit that waits for an order does, in
/// view mode too; and an order of another turn ends none.
#[test]
fn only_a_unit_that_waits_for_an_order_holds_the_turn() {
    let f = Fixture::new();
    let mut c = f.client();
    start(&mut c);
    founding(&mut c);
    c.options.wait_at_end = false;
    let turn = c.view().unwrap().observation.turn;
    let me = c.view().unwrap().observation.civ;
    let at = c.view().unwrap().observation.cities[0].clone();
    let orders = |c: &mut Client, order: u8| {
        let session = &mut c.loaded.as_mut().unwrap().session;
        session.edit_world_for_tests(|w, _| {
            w.units.retain(|u| u.id != 990);
            let mut guard = w.units[0].clone();
            (guard.id, guard.owner, guard.type_id) = (990, me, 2);
            (guard.x, guard.y, guard.orders, guard.moves_left) = (at.x, at.y, order, 3);
            w.units.push(guard);
        });
    };
    let playing = |c: &Client| {
        let v = c.view().unwrap();
        v.phase == Phase::Human && v.observation.turn == turn
    };
    orders(&mut c, 0xff);
    (c.ordered_on, c.moving) = (Some(turn), false);
    c.end_the_turn_by_itself();
    assert!(playing(&c), "it waits for an order");
    orders(&mut c, engine::unit_orders::FORTIFIED);
    (c.ordered_on, c.moving) = (Some(turn - 1), false);
    c.end_the_turn_by_itself();
    assert!(playing(&c), "that was another turn");
    c.ordered_on = Some(turn);
    c.end_the_turn_by_itself();
    assert!(!playing(&c), "{}", c.status);
}
