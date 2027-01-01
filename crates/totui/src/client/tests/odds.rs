//! An attack goes ahead at once but where the original asks, and the panel that says what it would come to.
use super::battles::{fixture, scene, words};
use super::*;
use engine::forecast::Forecast;
use engine::player::OrderResult;

fn attacked(c: &Client) -> bool {
    let result = c.view().unwrap().observation.last_result;
    matches!(result, Some(OrderResult::Attacked { .. }))
}

fn left(c: &mut Client, unit: Entity, parts: u32) {
    let session = &mut c.loaded.as_mut().unwrap().session;
    session.edit_world_for_tests(|w, _| w.units[unit.slot].moves_left = parts);
    c.refresh();
}

#[test]
fn an_attack_needs_no_confirmation() {
    let f = fixture();
    let mut c = f.client();
    scene(&mut c, &[5], &[3]);
    key(&mut c, "6");
    assert!(c.modal.is_none() && attacked(&c), "{}", c.status);
    // The old way, for whoever wants it.
    let mut c = f.client();
    scene(&mut c, &[5], &[3]);
    c.options.ask_attacks = true;
    key(&mut c, "6");
    assert!(matches!(c.modal, Some(Modal::Confirm { .. })) && !attacked(&c));
    key(&mut c, "Enter");
    assert!(attacked(&c));
}

/// The rectangle of the first thing drawn in a panel, and whether it covers a unit of the two.
fn covers(c: &Client, at: (u16, u16), (x, y, w, h): (f64, f64, f64, f64)) -> bool {
    [at, (at.0 + 2, at.1)].iter().any(|&at| {
        let (px, py) = c.middle(at);
        let z = c.zoom;
        let across = x < px + 20. * z && x + w > px - 32. * z;
        across && y < py + 10. * z && y + h > py - 48. * z
    })
}

/// A tired unit is asked for in the original's words, in a small box beside it.
#[test]
fn a_tired_unit_and_a_treaty_ask_as_the_original_does() {
    let f = fixture();
    fs::write(
        f.rules_root().join("Original/Game.txt"),
        "@FATIGUE\n@title=Fatigue\nThese men are tired, Sire.  If we force\nthem to attack this turn, they will fight at\n%NUMBER0/%NUMBER1 strength.\n\n\"Charge!\"\n\"Then let them rest.\"\n\n\
         @ANNOYPEACE\n@width=320\n@title=Foreign Minister\nWe have signed a peace treaty with the %STRING1!\n\nCancel action.\nBreak treaty.\n\n",
    )
    .unwrap();
    let mut c = f.client();
    let (at, placed) = scene(&mut c, &[5], &[3]);
    left(&mut c, placed[0], 1);
    key(&mut c, "6");
    assert!(!attacked(&c));
    let rect = c.asking_rect_for_tests().unwrap();
    assert!(rect.2 <= 360. && !covers(&c, at, rect), "{rect:?}");
    let seen = texts_of(&c).join(" ");
    assert!(seen.contains("Fatigue") && seen.contains("they will fight at 1/3"));
    assert!(!seen.contains("Confirm"), "{seen}");
    // With what it would come to, and nothing runs out of the box.
    assert!(seen.contains("tired") && seen.contains("Defeat"), "{seen}");
    // What lies in the box: the panel at the right of the map has words of its own.
    let (x, w) = (rect.0, rect.2);
    for d in c.frame().draws {
        if let Draw::Words {
            x: at, y, w: wide, ..
        } = d
        {
            let inside = (x..x + w).contains(&at) && (rect.1..rect.1 + rect.3).contains(&y);
            if inside && !c.on_the_panel(at, y) {
                assert!(at + wide <= x + w);
            }
        }
    }
    let labels: Vec<_> = c.buttons().into_iter().map(|b| b.label).collect();
    assert_eq!(labels, ["Charge! [Enter]", "Then let them rest. [Esc]"]);
    assert_no_overlaps(&c, "a tired unit");
    key(&mut c, "Escape");
    assert!(c.modal.is_none() && !attacked(&c));
    key(&mut c, "6");
    key(&mut c, "Enter");
    assert!(attacked(&c));

    let mut c = f.client();
    scene(&mut c, &[5], &[3]);
    let session = &mut c.loaded.as_mut().unwrap().session;
    session.edit_world_for_tests(|w, _| {
        w.diplomacy[1][2] = 5;
        w.diplomacy[2][1] = 5;
    });
    key(&mut c, "6");
    assert!(
        matches!(c.modal, Some(Modal::Confirm { .. })),
        "{}",
        c.status
    );
    let seen = texts_of(&c).join(" ");
    assert!(seen.contains("Foreign Minister") && seen.contains("signed a peace treaty with the"));
    let labels: Vec<_> = c.buttons().into_iter().map(|b| b.label).collect();
    assert_eq!(labels, ["Break treaty. [Enter]", "Cancel action. [Esc]"]);
}

/// The panel lies on the enemy's square for the pointer, and on the screen where the keys have gone to it.
#[test]
fn the_odds_stand_beside_the_enemy() {
    let f = fixture();
    let mut c = f.client();
    let (at, placed) = scene(&mut c, &[5], &[3, 4]);
    let foe = (at.0 + 2, at.1);
    let Some(Forecast::Known(odds)) = c.forecast(foe) else {
        panic!("no odds")
    };
    let frame = c.frame();
    let (px, py) = c.middle(foe);
    let tip = crate::client::tip_at(&frame.tips, px, py).expect("a panel");
    let told = words(&tip.draws);
    let chance = format!("{} %", (odds.chance * 100.).round());
    for part in [
        chance.as_str(),
        "strength 2.0",
        "our Unit 5",
        "Unit 4 strength 2.0",
        "10 of 10 HP, power 1",
        "if it is fortified, which we cannot see",
        "the whole stack: 1 more unit.",
    ] {
        assert!(told.contains(part), "{part}: {told}");
    }
    let Some(Draw::Rect { x, y, w, h, .. }) = tip.draws.first() else {
        panic!()
    };
    assert!(!covers(&c, at, (*x, *y, *w, *h)));
    let (mx, my, mw, mh) = c.map_rect();
    assert!(*x >= mx && *y >= my && x + w <= mx + mw && y + h <= my + mh);
    // None elsewhere, and none on the frame itself.
    let (ox, oy) = c.middle((at.0, at.1 + 4));
    assert!(crate::client::tip_at(&frame.tips, ox, oy).is_none());
    assert!(!words(&frame.draws).contains("strength"));
    // By the keys.
    (c.moving, c.inspect) = (false, Some(foe));
    assert!(words(&c.frame().draws).contains(&chance));
    c.inspect = Some(at);
    assert!(!words(&c.frame().draws).contains("strength"));
    // Asking has cost nothing, and the unit can still attack.
    c.moving = true;
    assert_eq!(c.active, Some(placed[0]));
    // Switched off.
    c.options.battle_odds = false;
    c.enhancements.hide_path = true;
    assert!(c.forecast(foe).is_none() && on_the_map(&c).is_empty());
    (c.moving, c.inspect) = (false, Some(foe));
    assert!(!words(&c.frame().draws).contains("strength"));
}

/// Nothing is said of who stands in a foreign city, or whether anybody does.
#[test]
fn a_city_keeps_its_garrison_to_itself() {
    let f = fixture();
    let mut c = f.client();
    start(&mut c);
    founding(&mut c);
    c.modal = None;
    let mut told = Vec::new();
    let city = c.view().unwrap().observation.cities[0].clone();
    for garrison in [true, false] {
        let session = &mut c.loaded.as_mut().unwrap().session;
        let mut own = 0;
        session.edit_world_for_tests(|w, rules| {
            w.cities[0].owner = 2;
            own = w.units.iter().position(|u| u.id != 0).unwrap();
            let parts = w.movement_allowance(rules, 5, 1, 0);
            let u = &mut w.units[own];
            (u.type_id, u.owner, u.moves_left) = (5, 1, parts);
            (u.x, u.y) = (city.x - 2, city.y);
            w.units.retain(|u| u.owner == 1);
            own = w.units.iter().position(|u| u.type_id == 5).unwrap();
            if garrison {
                let mut foe = w.units[own].clone();
                (foe.id, foe.owner, foe.x, foe.y) = (900, 2, city.x, city.y);
                w.units.push(foe);
            }
        });
        c.refresh();
        let v = c.view().unwrap();
        c.active = v.units.iter().copied().find(|e| e.slot == own);
        c.center_on(city.x, city.y);
        assert_eq!(c.forecast((city.x, city.y)), Some(Forecast::Unknown));
        let (px, py) = c.middle((city.x, city.y));
        let frame = c.frame();
        let tip = crate::client::tip_at(&frame.tips, px, py).expect("a panel");
        told.push(words(&tip.draws));
    }
    assert!(told[0].starts_with("The defender is unknown"), "{told:?}");
    assert_eq!(told[0], told[1]);
}

/// Whatever the size of the window and the map, and however near its edge the two stand.
#[test]
fn the_odds_and_the_question_never_cover_the_two() {
    let f = fixture();
    for (width, tall) in [(1024, 768.), (1365, 768.), (1365, 1080.), (1792, 1440.)] {
        for level in [0.5, 1., 2.] {
            for (dx, dy) in [
                (0., 0.),
                (-0.4, -0.35),
                (0.4, 0.4),
                (-0.4, 0.4),
                (0.38, -0.35),
            ] {
                let mut c = f.client();
                let (at, placed) = scene(&mut c, &[5], &[3]);
                let fullscreen = false;
                let i = Input::Display {
                    width,
                    fullscreen,
                    tall,
                };
                input(&mut c, i);
                c.zoom_to(level, c.anchor());
                c.center_on(at.0, at.1);
                let (_, _, mw, mh) = c.map_rect();
                c.pan = (c.pan.0 + dx * mw, c.pan.1 + dy * mh);
                let foe = (at.0 + 2, at.1);
                let said = format!("{width} {tall} {level} {dx} {dy}");
                let (px, py) = c.middle(foe);
                let tips = c.frame().tips;
                let tip = crate::client::tip_at(&tips, px, py).expect("a panel");
                let Some(Draw::Rect { x, y, w, h, .. }) = tip.draws.first() else {
                    panic!()
                };
                let panel = (*x, *y, *w, *h);
                assert!(!covers(&c, at, panel), "{said}: {panel:?}");
                assert!(panel.0 >= 0. && panel.0 + panel.2 <= c.stage_w && panel.1 >= 0.);
                assert!(panel.1 + panel.3 <= 768., "{said}: {panel:?}");
                // The question before a tired unit attacks.
                left(&mut c, placed[0], 1);
                c.moving = true;
                key(&mut c, "6");
                let rect = c.asking_rect_for_tests().expect("it is asked");
                assert!(!covers(&c, at, rect), "{said}: {rect:?}");
                assert!(rect.0 >= 0. && rect.0 + rect.2 <= c.stage_w && rect.1 + rect.3 <= 768.);
            }
        }
    }
}
