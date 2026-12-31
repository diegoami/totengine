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
