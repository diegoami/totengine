//! "Game Options": the box, and what each of its rows does.
use super::super::options::GameOption;
use super::*;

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
    key(&mut c, "Enter");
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
    let f = Fixture::new();
    for (fast, no_pause) in [(false, false), (true, false), (false, true), (true, true)] {
        let mut c = f.client();
        start(&mut c);
        founding(&mut c);
        (
            c.options.show_enemies,
            c.options.fast_slide,
            c.options.no_pause,
        ) = (true, fast, no_pause);
        let v = c.view().unwrap();
        let me = v.observation.cities[0].clone();
        let near = (me.x + 4, me.y);
        c.show_a_move_for_tests(0, near, (me.x + 2, me.y));
        assert_eq!(c.move_wait(), 30, "it slides");
        let (_, (dx, dy)) = c.sliding().unwrap();
        assert!(dx > 0. && dx <= 64. && dy == 0.);
        let (slide, rest) = c.shown_lengths_for_tests();
        assert_eq!(slide.as_millis() < 100, fast);
        assert_eq!(rest.is_zero(), no_pause);
        assert!(c.shows_a_move());
        c.hurry_move();
        assert!(!c.shows_a_move());
        assert_eq!((c.move_wait(), c.sliding()), (0, None));
    }
}
