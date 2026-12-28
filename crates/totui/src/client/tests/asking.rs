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
