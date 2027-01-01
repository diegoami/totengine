//! A battle that a person sees while playing, and the step of an own unit.
use super::super::battles::{Play, Press};
use super::*;
use engine::fights::{Fight, Side};
use engine::player::OrderResult;
use std::sync::Arc;

/// The fixture's rules, whose unit 5 attacks as well as others defend.
pub(super) fn fixture() -> Fixture {
    let f = Fixture::new();
    let rules = f.rules_root().join("Rules.txt");
    let words = fs::read_to_string(&rules).unwrap();
    let new = words.replace("Unit 5, nil, 0, 1., 0, 1a", "Unit 5, nil, 0, 1., 0, 2a");
    assert_ne!(words, new);
    fs::write(rules, new).unwrap();
    f
}

/// Land all around, own units in the middle, and civ 2's one square to the east, at war.
pub(super) fn scene(c: &mut Client, own: &[u8], foes: &[u8]) -> ((u16, u16), Vec<Entity>) {
    start(c);
    let land: Vec<(i32, i32)> = (-5..=5)
        .flat_map(|y| (-8..=8).map(move |x| (x, y)))
        .filter(|(x, y)| (x + y) % 2 == 0)
        .collect();
    let mine = own.iter().map(|&kind| (kind, None, (0, 0), false));
    let theirs = foes.iter().map(|&kind| (kind, Some(2), (2, 0), false));
    let units: Vec<_> = mine.chain(theirs).collect();
    let (centre, placed) = sea_scene(c, &land, &units);
    let session = &mut c.loaded.as_mut().unwrap().session;
    session.edit_world_for_tests(|w, _| {
        w.diplomacy[1][2] = 0x2001;
        w.diplomacy[2][1] = 0x2001;
        // The rest of the person's units wait near by, so that the map stays where it is.
        let far = |u: &&mut engine::Unit| u.owner == 1 && (u.x, u.y) != centre;
        for u in w.units.iter_mut().filter(far) {
            (u.x, u.y) = (centre.0 - 4, centre.1);
        }
    });
    c.refresh();
    (c.active, c.moving) = (Some(placed[0]), true);
    c.center_on(centre.0, centre.1);
    (centre, placed)
}

/// Steps to the east, and agrees to the attack.
fn attack(c: &mut Client) {
    key(c, "6");
    for _ in 0..3 {
        if !matches!(c.modal, Some(Modal::Confirm { .. })) {
            break;
        }
        key(c, "Enter");
    }
    let result = c.view().unwrap().observation.last_result;
    assert!(
        matches!(result, Some(OrderResult::Attacked { .. })),
        "{}",
        c.status
    );
}

fn luck(c: &mut Client, seed: u32) {
    let session = &mut c.loaded.as_mut().unwrap().session;
    session.edit_world_for_tests(|w, _| w.combat_rng = engine::combat::CrtRand::new(seed));
}

pub(super) fn words(draws: &[Draw]) -> String {
    let line = |d: &Draw| match d {
        Draw::Words { parts, .. } => Some(parts.iter().map(|p| p.text.as_str()).collect()),
        _ => None,
    };
    let lines: Vec<String> = draws.iter().filter_map(line).collect();
    let words = lines.join(" ");
    words.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// The units in a picture, with the length of the bar of each.
fn bars(draws: &[Draw]) -> Vec<(String, f64, f64)> {
    let mut out: Vec<(String, f64, f64)> = Vec::new();
    let colours = [style::move_ok(), style::move_some(), style::move_none()];
    for d in draws {
        match d {
            Draw::Sprite { sprite, x, .. } if sprite.starts_with("unit-") => {
                out.push((sprite.clone(), *x, 0.));
            }
            Draw::Rect { w, color, .. } if colours.contains(&color.as_str()) => {
                if let Some(last) = out.last_mut() {
                    last.2 = *w;
                }
            }
            _ => {}
        }
    }
    out
}

fn bar_of(draws: &[Draw], kind: u8) -> Option<f64> {
    let name = format!("unit-{kind}");
    bars(draws).into_iter().find(|b| b.0 == name).map(|b| b.2)
}

fn blasts(draws: &[Draw]) -> usize {
    let blast =
        |d: &&Draw| matches!(d, Draw::Sprite { sprite, .. } if sprite.starts_with("blast-"));
    draws.iter().filter(blast).count()
}

/// Blow by blow the bar of whoever is hit grows shorter, the loser goes up, and then it is said what happened.
#[test]
fn an_own_attack_is_fought_on_the_screen_and_told() {
    let f = fixture();
    let (mut won, mut lost, mut promoted) = (0, 0, 0);
    for seed in 1..14 {
        let mut c = f.client();
        // The fixture's units look alike; the attacker is 5, the two in its way 3 and 4.
        scene(&mut c, &[5], &[3, 4]);
        luck(&mut c, seed);
        attack(&mut c);
        assert!(c.modal.is_none());
        let play = c.play_for_tests().expect("a battle");
        assert!(play.holds && !play.boxed);
        let [scene] = &play.scenes[..] else {
            panic!("{}", play.scenes.len())
        };
        // Neither stands in the picture below.
        let fighters =
            |d: &&Draw| matches!(d, Draw::UnitSprite { sprite, .. } if sprite == "unit-5");
        assert_eq!(scene.draws.iter().filter(fighters).count(), 0);
        let foe = bars(&scene.pictures[0].draws)
            .into_iter()
            .find(|b| b.0 != "unit-5")
            .unwrap()
            .0;
        let foe: u8 = foe["unit-".len()..].parse().unwrap();
        // It comes nearer first.
        let x = |n: usize| {
            let all = bars(&scene.pictures[n].draws);
            all.iter().find(|b| b.0 == "unit-5").unwrap().1
        };
        assert!(x(0) < x(5) && x(5) < x(10));
        // Then the bars, which never grow, and every shorter one has its explosion.
        let mut before = (f64::MAX, f64::MAX);
        let mut hits = 0;
        for p in &scene.pictures {
            let (a, d) = (bar_of(&p.draws, 5), bar_of(&p.draws, foe));
            for (now, old) in [(a, &mut before.0), (d, &mut before.1)] {
                if let Some(now) = now {
                    assert!(now <= *old);
                    if now < *old && *old != f64::MAX {
                        assert!(blasts(&p.draws) > 0);
                        hits += 1;
                    }
                    *old = now;
                }
            }
        }
        assert!(hits >= 5, "{hits}");
        // One is left in the last picture, and the pictures take no longer than the sound.
        let last = &scene.pictures.last().unwrap().draws;
        let result = c.view().unwrap().observation.last_result;
        let has_won = matches!(result, Some(OrderResult::Attacked { won: true }));
        assert_eq!(
            bar_of(last, 5).is_some(),
            has_won,
            "{:?} {:?}",
            bars(last),
            c.told_for_tests().1
        );
        assert_eq!(bar_of(last, foe).is_some(), !has_won);
        assert!(
            (600..=1600).contains(&play.scenes_ms()),
            "{}",
            play.scenes_ms()
        );
        // What happened stands in the panel, and not a word of it on the map.
        assert!(play.after.is_empty());
        assert!(scene.pictures.iter().all(|p| words(&p.draws).is_empty()));
        let told = c.told_for_tests().1;
        assert!(words(&c.frame().draws).contains("hit points left"));
        assert!(told.contains(" of 10 hit points left."), "{told}");
        if has_won {
            won += 1;
            assert!(told.starts_with("Our Unit 5 beats the "), "{told}");
            assert!(
                told.contains("With it falls the whole stack: Unit "),
                "{told}"
            );
        } else {
            lost += 1;
            assert!(told.starts_with("Our Unit 5 falls to the "), "{told}");
            assert!(!told.contains("stack"));
        }
        promoted += usize::from(told.contains(" is a veteran from now on."));
        // The messages of the turn keep it.
        let log = &c.notice_log;
        assert!(log.iter().any(|l| l.1 == told), "{log:?}");
        assert!(c.frame().play.is_some());
    }
    assert!(
        won > 1 && lost > 1 && promoted > 1,
        "{won} {lost} {promoted}"
    );
}

/// The game is the same one whether battles are shown, only told, or skipped.
#[test]
fn showing_a_battle_changes_nothing() {
    let f = fixture();
    let mut boards = Vec::new();
    for (battles, fast) in [(true, false), (true, true), (false, false)] {
        let mut c = f.client();
        scene(&mut c, &[5, 5], &[3, 4]);
        (c.options.battles, c.options.fast_slide) = (battles, fast);
        luck(&mut c, 9);
        attack(&mut c);
        // Without the pictures there is nothing that a key could be spent on.
        let play = c.play_for_tests();
        assert_eq!(play.is_some(), battles);
        if let Some(play) = play.filter(|_| fast) {
            assert!(play.scenes_ms() < 900);
        }
        assert!(c.told_for_tests().1.contains("hit points left"));
        let mut board = (0, 0);
        let session = &mut c.loaded.as_mut().unwrap().session;
        session.edit_world_for_tests(|w, _| board = (w.checksum(), w.combat_rng.draws()));
        boards.push((board, c.active, c.status.clone()));
    }
    assert_eq!(boards[0], boards[1]);
    assert_eq!(boards[0], boards[2]);
}

#[test]
fn a_key_skips_a_battle_and_is_no_order() {
    let f = fixture();
    let mut c = f.client();
    scene(&mut c, &[5], &[3]);
    luck(&mut c, 3);
    attack(&mut c);
    let play = c.play_for_tests().unwrap();
    let end = play.scenes_ms();
    for key in [None, Some("Escape"), Some("Enter"), Some(" ")] {
        assert_eq!(play.press(100, key), Press::Skips(end), "to what happened");
        assert_eq!(play.press(end, key), Press::Passes);
    }
    // Any other is an order as without the battle.
    assert_eq!(play.press(100, Some("8")), Press::Ends);
    // With a box behind it no key is an answer to what the person has not seen.
    let boxed = Play {
        boxed: true,
        stops: vec![end, end + 500],
        ..(*play).clone()
    };
    assert_eq!(boxed.press(100, Some("8")), Press::Skips(end));
    // The adapter tells nobody: the next input ends it.
    key(&mut c, "Shift+s");
    assert!(c.play_for_tests().is_none() && c.frame().play.is_none());
}

#[test]
fn a_box_that_the_battle_opens_comes_after_it() {
    let f = fixture();
    let mut c = f.client();
    let (at, placed) = scene(&mut c, &[5], &[3]);
    let fight = a_fight(&c, placed[0], at);
    c.open(Modal::Notice {
        title: "Scenario event",
        lines: vec!["Behind".into()],
    });
    let look = c.look_before();
    c.show_fights_for_tests(vec![fight.clone(), fight], look);
    let play = c.play_for_tests().unwrap();
    assert!(play.boxed && play.after.is_empty());
    assert_eq!(play.scenes.len(), 2);
    assert_eq!(play.stops.len(), 4, "each battle, and who is left");
    assert_eq!(*play.stops.last().unwrap(), play.whole_ms());
    let behind = |draws: &[Draw]| {
        (draws.iter()).any(|d| matches!(d, Draw::Text { text, .. } if text == "Behind"))
    };
    for scene in &play.scenes {
        assert!(!behind(&scene.draws));
        assert!(words(&scene.pictures.last().unwrap().draws).is_empty());
    }
    assert!(behind(&c.frame().draws), "the box is still there");
}

/// Civ 2's unit beats the person's.
fn a_fight(c: &Client, own: Entity, at: (u16, u16)) -> Fight {
    let v = c.view().unwrap();
    let foe = v.observation.units.iter().find(|u| u.owner == 2).unwrap();
    let side = |slot, id, kind, owner, at| Side {
        slot,
        id,
        kind,
        owner,
        at,
        hit_points: 10,
        damage: 0,
        stands: owner == 2,
    };
    Fight {
        attacker: side(foe.index, 0, foe.type_id, 2, (at.0 + 2, at.1)),
        defender: Some(side(usize::MAX, own.id, 5, 1, at)),
        at,
        blows: vec![engine::fights::Blow {
            attacker_hits: true,
            damage: 10,
        }],
        attacker_won: Some(true),
        left: 10,
        promoted: false,
        fell: vec![(5, 1), (4, 1), (4, 1)],
        hidden: false,
        nuclear: None,
    }
}

/// An attack on the person's unit is shown whatever the options say of moves, and the others wait for it.
#[test]
fn an_attack_on_the_person_is_shown_in_the_others_turn() {
    for show_enemies in [false, true] {
        let (mut seen, mut all) = (0, Vec::new());
        for seed in 1..5 {
            let f = fixture();
            let mut c = f.client();
            c.opponents = AiPolicy::OriginalUnits1;
            scene(&mut c, &[3], &[5, 5, 5]);
            c.options.show_enemies = show_enemies;
            luck(&mut c, seed);
            c.order(Command::EndTurn).unwrap();
            for _ in 0..3000 {
                if c.view().unwrap().phase != Phase::Opponents {
                    break;
                }
                input(&mut c, Input::Tick);
                c.hurry_move();
                let Some(play) = c.play_for_tests() else {
                    continue;
                };
                let told = [c.told_for_tests().1];
                assert!(
                    play.boxed && play.after.is_empty(),
                    "the next one waits for its end"
                );
                all.extend(told.clone());
                if told.iter().any(|t| t.contains("ur Unit 3")) {
                    seen += 1;
                    assert!(!texts_of(&c).is_empty());
                    let strip = |d: &Draw| matches!(d, Draw::Text { text, .. } if text.contains("Opponents are moving"));
                    assert!(!play.scenes[0].draws.iter().any(strip), "nothing covers it");
                }
            }
        }
        assert!(seen > 0, "{show_enemies}: {all:?}");
    }
}

#[test]
fn who_strikes_out_of_the_dark_is_not_shown_before() {
    let f = fixture();
    let mut c = f.client();
    let (at, placed) = scene(&mut c, &[5], &[3]);
    let fight = a_fight(&c, placed[0], at);
    let mut lengths = Vec::new();
    for hidden in [false, true] {
        let look = c.look_before();
        let fight = Fight {
            hidden,
            ..fight.clone()
        };
        c.show_fights_for_tests(vec![fight], look);
        let play = c.play_for_tests().unwrap();
        let first = bars(&play.scenes[0].pictures[0].draws);
        lengths.push((
            play.scenes_ms(),
            first.iter().find(|b| b.0 == "unit-3").unwrap().1,
        ));
    }
    assert!(lengths[1].0 < lengths[0].0 && lengths[1].1 < lengths[0].1);
}

/// A missile, a nuclear one, one that is turned back, and a battle that nobody won.
#[test]
fn other_ways_to_fight_are_shown_too() {
    let f = fixture();
    let mut c = f.client();
    let (at, placed) = scene(&mut c, &[5], &[3]);
    let fight = a_fight(&c, placed[0], at);
    let gone = Side {
        slot: usize::MAX,
        stands: false,
        ..fight.attacker.clone()
    };
    let strike = |worked| Fight {
        attacker: gone.clone(),
        defender: None,
        blows: Vec::new(),
        attacker_won: None,
        nuclear: Some(worked),
        fell: vec![(5, 1), (3, 2)],
        ..fight.clone()
    };
    let missile = Fight {
        attacker: gone.clone(),
        ..fight.clone()
    };
    let stand = Fight {
        attacker_won: None,
        fell: Vec::new(),
        ..fight.clone()
    };
    for (fight, says) in [
        (missile, "is used up."),
        // How many of the others' fell is theirs to know.
        (strike(true), "strikes. Destroyed: Unit 5."),
        (strike(false), "does not reach its target."),
        (stand, "both still stand."),
    ] {
        let look = c.look_before();
        c.show_fights_for_tests(vec![fight.clone()], look);
        let play = c.play_for_tests().unwrap();
        let told = c.told_for_tests().1;
        assert!(told.contains(says), "{told}");
        assert!(play.scenes_ms() > 200);
        let pictures = play.scenes.iter().flat_map(|s| &s.pictures);
        if fight.nuclear == Some(true) {
            // This installation has no Tiles.dll: a cloud of simple shapes.
            let largest = pictures.map(|p| p.draws.len()).max();
            assert!(largest >= Some(3));
        }
    }
}

/// An own unit slides to the next square, and a key then is the next order.
#[test]
fn an_own_step_slides() {
    let f = fixture();
    let mut lengths = Vec::new();
    for fast in [false, true] {
        let mut c = f.client();
        let (at, placed) = scene(&mut c, &[5], &[]);
        c.options.fast_slide = fast;
        key(&mut c, "4");
        assert_eq!(unit_tile(&c, placed[0]), Some((at.0 - 2, at.1)));
        let play = c.play_for_tests();
        let play =
            play.unwrap_or_else(|| panic!("a step: {} {:?}", c.status, c.view().unwrap().phase));
        assert!(!play.holds && !play.boxed && play.after.is_empty());
        assert_eq!(play.press(10, None), Press::Ends);
        assert_eq!(play.press(10, Some(" ")), Press::Ends);
        let xs: Vec<f64> = (play.scenes[0].pictures.iter())
            .map(|p| {
                let at = p.draws.iter().find_map(|d| match d {
                    Draw::UnitSprite { x, .. } => Some(*x),
                    _ => None,
                });
                at.unwrap()
            })
            .collect();
        assert!(xs.windows(2).all(|x| x[1] < x[0]) && xs.len() > 2, "{xs:?}");
        let slot = placed[0].slot;
        let there = |draws: &[Draw]| {
            (draws.iter()).any(|d| matches!(d, Draw::UnitSprite { unit, .. } if *unit == slot))
        };
        assert!(!there(&play.scenes[0].draws) && there(&c.frame().draws));
        lengths.push(play.whole_ms());
    }
    assert!(lengths[1] * 2 < lengths[0], "{lengths:?}");
}

/// Another size of the window does not begin the battle anew.
#[test]
fn a_battle_goes_on_in_a_window_of_another_size() {
    let f = fixture();
    let mut c = f.client();
    scene(&mut c, &[5], &[3]);
    attack(&mut c);
    let before: Arc<Play> = c.play_for_tests().unwrap();
    let input_ = Input::Display {
        width: 1500,
        fullscreen: false,
        tall: 768.,
    };
    input(&mut c, input_);
    let after = c.play_for_tests().unwrap();
    assert_eq!(after.serial, before.serial);
    assert!(after.clip.2 > before.clip.2);
    input(&mut c, Input::Focus { focused: true });
    assert_eq!(c.play_for_tests().unwrap().serial, before.serial);
}

/// While a battle goes on the list beside the map has nothing of its end, a promotion least of all.
#[test]
fn the_list_does_not_tell_the_end_before_the_battle_has() {
    let f = fixture();
    let mut promoted = 0;
    for seed in 1..14 {
        let mut c = f.client();
        scene(&mut c, &[5], &[3]);
        // The client gets to know the unit as a recruit.
        input(&mut c, Input::Focus { focused: true });
        luck(&mut c, seed);
        let before = words(&c.frame().draws);
        attack(&mut c);
        let play = c.play_for_tests().unwrap();
        let of = |draws: &[Draw], what: &str| words(draws).contains(what);
        let after = c.frame().draws;
        for told in ["is a veteran now", "hit points left"] {
            assert!(!of(&play.scenes[0].draws, told), "{before}");
        }
        assert!(of(&after, "hit points left"), "{}", words(&after));
        promoted += usize::from(of(&after, "is a veteran now"));
        // The list itself is whole again.
        let all = c.chronicle.words_for_tests().len();
        assert!((1..=2).contains(&all));
    }
    assert!(promoted > 1, "{promoted}");
}

/// The map in the hand, the wheel and a larger window: the battle stays with its square.
#[test]
fn a_battle_keeps_its_place_on_a_map_that_moves() {
    use super::hand::look;
    let f = fixture();
    let place = |c: &Client| {
        let play = c.play_for_tests().unwrap();
        // Whoever stands first in the first picture.
        let first = play.scenes[0].pictures[0].draws.iter();
        let (x, y, w, h) = first
            .filter_map(|d| match d {
                Draw::Sprite { x, y, w, h, sprite } if sprite.starts_with("unit-") => {
                    Some((*x, *y, *w, *h))
                }
                _ => None,
            })
            .next()
            .expect("a unit");
        // As the adapters draw it.
        let moved = c.frame().hand.unwrap().moved;
        let by = (moved.0 - play.moved.0, moved.1 - play.moved.1);
        (x + by.0, y + by.1, w, h)
    };
    for (width, tall) in [(1024, 768.), (1365, 768.), (1365, 1080.), (1792, 1440.)] {
        for level in [1., 0.5, 2.] {
            let mut c = f.client();
            let (at, _) = scene(&mut c, &[5], &[3]);
            let foe = (at.0 + 2, at.1);
            input(
                &mut c,
                Input::Display {
                    width,
                    fullscreen: false,
                    tall,
                },
            );
            c.zoom_to(level, c.anchor());
            c.center_on(at.0, at.1);
            attack(&mut c);
            let play = c.play_for_tests().unwrap();
            // Both fight on their squares, as large as on the map.
            let first = &play.scenes[0].pictures[0].draws;
            let size = 64. * c.zoom;
            let units = first.iter().filter_map(|d| match d {
                Draw::Sprite { x, w, sprite, .. } if sprite.starts_with("unit-") => Some((*x, *w)),
                _ => None,
            });
            let units: Vec<_> = units.collect();
            assert!(units.len() == 2 && units.iter().all(|u| (u.1 - size).abs() < 1e-9));
            let (foe_x, _) = c.middle(foe);
            assert!(units.iter().any(|u| (u.0 + size / 2. - foe_x).abs() < 1.));
            let plate = |c: &Client| {
                let (x, y, ..) = place(c);
                let (px, py) = c.middle(foe);
                (x - px, y - py)
            };
            let there = plate(&c);
            for (dx, held) in [(31., true), (-54., true), (0., false)] {
                look(&mut c, Input::Pan { dx, dy: 7., held });
                let now = plate(&c);
                let off = (now.0 - there.0).abs().max((now.1 - there.1).abs());
                assert!(off < 1e-6, "{width} {tall} {level}: {there:?} {now:?}");
            }
            // Drawn for another size of the map it would be wrong: it goes.
            let (x, y) = c.anchor();
            look(&mut c, Input::Zoom { x, y, by: 1 });
            assert!(c.play_for_tests().is_none() && c.frame().play.is_none());
        }
    }
}
