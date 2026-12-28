//! The boxes of one question: no larger than their words, clear of the place in question.
use super::*;

fn box_of(c: &Client) -> (f64, f64, f64, f64) {
    c.asking_rect_for_tests().expect("a question's box")
}

#[test]
fn a_box_is_as_large_as_its_words_and_leaves_the_unit_in_sight() {
    let f = Fixture::new();
    let mut c = f.client();
    start(&mut c);
    c.stage_w = 1365.;
    let v = c.view().unwrap();
    let unit = v
        .observation
        .units
        .iter()
        .find(|u| u.owner == v.observation.civ);
    let (unit, me) = (unit.unwrap().clone(), v.units[0]);
    c.active = Some(me);
    let ask = |c: &mut Client, lines: usize| {
        c.open(Modal::Notice {
            title: "Message",
            lines: vec!["A line.".into(); lines],
        });
    };
    ask(&mut c, 1);
    let small = box_of(&c);
    ask(&mut c, 6);
    let tall = box_of(&c);
    assert!(small.3 < 130. && tall.3 > small.3 + 100. && tall.3 < 260.);
    // Wherever the unit is on the map, the box does not lie on it, and its answer lies in it.
    let (mx, my, mw, mh) = c.map_rect();
    for (fx, fy) in [
        (0.15, 0.85),
        (0.85, 0.85),
        (0.15, 0.2),
        (0.85, 0.2),
        (0.5, 0.5),
    ] {
        c.pan = (
            mx + mw * fx - f64::from(unit.x) * 32. * c.zoom,
            my + mh * fy - f64::from(unit.y) * 16. * c.zoom,
        );
        let (x, y, w, h) = box_of(&c);
        let (px, py) = (mx + mw * fx, my + mh * fy);
        let on = (x..x + w).contains(&px) && (y..y + h).contains(&py);
        assert!(!on, "{fx} {fy}: {:?}", (x, y, w, h));
        assert!(x >= mx && x + w <= mx + mw && y >= my && y + h <= my + mh);
        let buttons = c.buttons();
        assert_eq!(buttons.len(), 1, "a message has one answer");
        let b = &buttons[0];
        assert!(b.x >= x && b.x + b.w <= x + w && b.y > y && b.y + b.h <= y + h);
    }
    // Both keys close it, and a click on the answer.
    key(&mut c, "Escape");
    assert!(c.modal.is_none());
    ask(&mut c, 2);
    button(&mut c, "Close");
    assert!(c.modal.is_none());
}

#[test]
fn a_question_has_its_two_answers_and_names_in_colour() {
    let f = Fixture::new();
    let mut c = f.client();
    start(&mut c);
    founding(&mut c);
    let city = c.view().unwrap().observation.cities[0].clone();
    c.open(Modal::Quit);
    let actions: Vec<_> = c.buttons().into_iter().map(|b| b.action).collect();
    assert!(matches!(actions[..], [Action::Accept, Action::Cancel]));
    // Nothing here must be answered: no menu opens over it.
    key(&mut c, "F10");
    assert_eq!(c.menu, None);
    c.open(Modal::Notice {
        title: "Message",
        lines: vec![format!("They come for {} at dawn.", city.name)],
    });
    let own = super::super::watch::letters(city.owner);
    let named = c.frame().draws.into_iter().any(|d| {
        matches!(d, Draw::Words { parts, .. }
            if parts.iter().any(|p| p.text == city.name && p.color == own))
    });
    assert!(named);
}

/// Over a question that must be answered the Game menu opens, and no other; it is asked again after the save.
#[test]
fn the_game_menu_saves_over_a_question_that_must_be_answered() {
    let f = Fixture::new();
    let (mut c, unit, to) = rail_loop_scene(&f, false);
    c.order(Command::GoTo { unit, to }).unwrap();
    key(&mut c, "Enter");
    assert!(
        matches!(c.modal, Some(Modal::LongMove { .. })),
        "{}",
        c.status
    );
    save_from_menu(&mut c);
    edit(&mut c, "asked");
    key(&mut c, "Enter");
    assert!(
        matches!(c.modal, Some(Modal::LongMove { .. })),
        "{}",
        c.status
    );
}

/// Research put off with Escape stops the turn's end, which asks for it again and says why (Caesar's Gallic Wars).
#[test]
fn the_turn_does_not_end_over_a_choice_that_is_put_off() {
    let f = Fixture::new();
    let mut c = f.client();
    button(&mut c, "Start game");
    let turn = c.view().unwrap().observation.turn;
    for close in ["Escape", "Escape"] {
        assert!(matches!(c.modal, Some(Modal::Research)), "{}", c.status);
        key(&mut c, close);
        assert!(c.modal.is_none());
        key(&mut c, "Ctrl+n");
        let why = "The turn cannot end yet: choose what to research first.";
        assert_eq!(c.status, why);
    }
    assert_eq!(c.view().unwrap().observation.turn, turn);
    // An order says it in words too, and leaves the map in sight.
    key(&mut c, "Escape");
    let v = c.view().unwrap();
    let unit = v.units[0];
    let refused = c.order(Command::Fortify { unit }).unwrap_err();
    assert_eq!(refused, "No orders yet: choose what to research first.");
    assert!(c.modal.is_none());
    // Once it is chosen, the turn asks about the units that can still move.
    key(&mut c, "Ctrl+n");
    key(&mut c, "ArrowDown");
    key(&mut c, "Enter");
    assert!(c.view().unwrap().decision.is_none(), "{}", c.status);
    key(&mut c, "Ctrl+n");
    assert!(
        matches!(c.modal, Some(Modal::Confirm { .. })),
        "{}",
        c.status
    );
}

/// ToTPP's further grounds have their names in the panel, in the box at the pointer and in the status line.
#[test]
fn a_ground_past_the_eleventh_has_its_name() {
    let f = Fixture::new();
    let mut c = f.client();
    start(&mut c);
    let rules = &mut c.loaded.as_mut().unwrap().resources.rules;
    let table = rules.sections.get_mut("TERRAIN").unwrap();
    table.rows = (0..48).map(|i| vec![format!("Ground {i}")]).collect();
    let mut v = c.view().unwrap();
    let u = v
        .observation
        .units
        .iter()
        .find(|u| u.owner == v.observation.civ);
    let (x, y) = u.map(|u| (u.x, u.y)).unwrap();
    let at = usize::from(y) * (usize::from(v.observation.w2) / 2) + usize::from(x) / 2;
    v.observation.seen[at].as_mut().unwrap().terrain = 13;
    let tip = c.tip_lines(&v, x, y).unwrap();
    assert!(tip[0].starts_with("Ground 13 "), "{tip:?}");
    for moving in [true, false] {
        c.moving = moving;
        c.inspect = Some((x, y));
        let mut draws = Vec::new();
        c.info_panel_draw(&mut draws, &v, (0., 0., 900., 130.));
        let named = draws
            .iter()
            .any(|d| matches!(d, Draw::Text { text, .. } if text.contains("(Ground 13")));
        assert!(named, "moving: {moving}");
    }
}
