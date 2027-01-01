//! "Let the AI play", and the list that is closed, a strip, or sized.
use super::*;

/// Lets time pass while the program plays, until it waits for the person, a list stands there, or `enough`.
fn plays_until(c: &mut Client, enough: impl Fn(&Client) -> bool) {
    for _ in 0..400_000 {
        if enough(c) {
            return;
        }
        if let Some(t) = &mut c.together {
            // Nobody reads here.
            t.boxed = t.boxed.map(|b| b - Duration::from_secs(9));
        }
        c.shown_move = None;
        // Each wait is over as soon as it has begun.
        c.teller.hurry_up();
        send(c, Input::Tick);
    }
    let t = c.together.as_ref().map(|t| {
        (
            t.mode,
            t.auto,
            t.untold,
            t.asked.is_some(),
            t.waiting.is_some(),
        )
    });
    let keys: Vec<_> = c.buttons().into_iter().map(|b| b.label).collect();
    panic!(
        "it never ends: {}; turn {}, {t:?}, a box: {}, a city: {}, {keys:?}",
        c.status,
        turn(c),
        c.modal.is_some(),
        c.city_open
    );
}

#[derive(Debug, Clone, Copy)]
enum From {
    List,
    Closed,
    Drafting,
    Proposal,
    ByHand,
}

fn into_state(c: &mut Client, from: From) {
    // What the game asks as a turn begins comes first.
    until_it_asks(c);
    while waiting(c).asked.is_some() {
        yes(c);
        until_it_asks(c);
    }
    if let From::List | From::Closed = from {
        if !c.plan_open() {
            until_it_asks(c);
            key(c, "Shift+l");
        }
        assert!(until_the_plan(c));
        if let From::Closed = from {
            press(c, "×");
            assert!(c.plan_waits() && !c.plan_open());
        }
        return;
    }
    until_it_asks(c);
    match from {
        From::Drafting => {
            key(c, "Shift+l");
            assert!(c.program_drafts());
        }
        From::ByHand => {
            press(c, "I play");
            assert!(!c.program_leads());
        }
        _ => {}
    }
}

/// Each of the three choices begins with a click on a key that is always there, and goes as far as it says.
fn each_choice(seed: u64, from: From) {
    let scratch = tempfile::tempdir().unwrap();
    let Some(mut c) = rome(scratch.path(), seed, true) else {
        return;
    };
    c.stops.pace = teller::Pace::AT_ONCE;
    into_state(&mut c, from);
    let day = turn(&c);
    let_play(&mut c, Span::Turn);
    assert!(c.program_plays_on(), "{from:?}: {}", c.status);
    let begun = session(&c).inputs();
    plays_until(&mut c, |c| !c.program_plays_on());
    assert!(c.proposes_the_end(), "{from:?}: {}", c.status);
    assert_eq!(turn(&c), day);
    assert!(session(&c).inputs() > begun + 20, "{from:?}");
    assert!(card(&c).iter().any(|w| w.contains("All of this turn")));
    // Once more there is nothing left, and the turn does not end by it.
    let_play(&mut c, Span::Turn);
    assert!(!c.program_plays_on() && c.proposes_the_end());
    yes(&mut c);

    into_state(&mut c, from);
    let day = turn(&c);
    for m in Matter::ALL {
        if c.stops.stops(m) != (m == Matter::EndOfTurn) {
            c.stops.flip(m);
        }
    }
    let_play(&mut c, Span::Important);
    plays_until(&mut c, |c| !c.program_plays_on());
    assert!(c.proposes_the_end() && turn(&c) == day, "{from:?}");
    yes(&mut c);

    into_state(&mut c, from);
    let day = turn(&c);
    // All of it is ticked, and nothing stops it all the same.
    let_play(&mut c, Span::Always);
    plays_until(&mut c, |c| {
        let human = c.view().unwrap().phase == Phase::Human;
        turn(c) == day + 1 && c.modal.is_none() && human && seat::asked(session(c)).is_none()
    });
    assert!(c.program_plays_on(), "{from:?}: {}", c.status);
    press(&mut c, "AI plays for me");
    assert!(!c.program_leads() && !c.program_plays_on());
    // What was chosen last is the first thing to choose, also in the next game.
    assert_eq!(Stops::load(&c.saves).span, Span::Always);
    press(&mut c, "AI plays for me");
    assert!(c.program_plays_on() && c.together.as_ref().unwrap().span == Span::Always);
    // The record says from where to where nobody was asked, and plays to the same board.
    key(&mut c, "v");
    let r = record(&c);
    let alone = r["together"]["plays_on"].as_array().unwrap();
    let hows: Vec<&str> = alone.iter().map(|p| p["how"].as_str().unwrap()).collect();
    let always = "until stopped";
    let all = ["this turn", "until something important", always, always];
    assert_eq!(hows, all);
    for p in alone {
        assert!(p["to_order"].as_u64() >= p["from_order"].as_u64(), "{p}");
    }
    while session(&c).phase() != Phase::Human {
        send(&mut c, Input::Tick);
    }
    let r = record(&c).to_string();
    assert_eq!(replayed(&r), session(&c).board());
}

#[test]
fn it_is_let_play_from_the_list() {
    each_choice(26220, From::List);
}

#[test]
fn it_is_let_play_from_a_list_that_is_closed() {
    each_choice(26221, From::Closed);
}

#[test]
fn it_is_let_play_while_it_makes_its_plan() {
    each_choice(26222, From::Drafting);
}

#[test]
fn it_is_let_play_from_a_proposal() {
    each_choice(26223, From::Proposal);
}

#[test]
fn it_is_let_play_as_the_person_plays() {
    each_choice(26224, From::ByHand);
}

/// The ways in from a scenario's page: together, the program waits with its list; to watch, it plays. The words of the
/// scenario's author are no move of the others.
#[test]
fn the_scenarios_page_leads_into_the_panel() {
    let Some(home) = home() else { return };
    for (way, plays) in [("Play together", false), ("Watch", true)] {
        let scratch = tempfile::tempdir().unwrap();
        let mut c = Client::with_fallback(home.clone(), scratch.path().join("saves"), None);
        c.pick_scenario(ROME).unwrap();
        press(&mut c, way);
        assert!(c.together.is_some(), "{way}: {}", c.status);
        assert_eq!(c.program_plays_on(), plays, "{way}");
        if !plays {
            while !until_the_plan(&mut c) {
                yes(&mut c);
            }
            assert!(c.plan_open() && !c.something_plays());
        }
    }
}

/// The person has said No to what is to be learned, and the game's own box asks: the word can be given back over it.
#[test]
fn a_question_can_be_given_back() {
    let scratch = tempfile::tempdir().unwrap();
    let Some(mut c) = rome(scratch.path(), 26238, true) else {
        return;
    };
    until_it_asks(&mut c);
    for _ in 0..3000 {
        if waiting(&c).asked.is_some() {
            break;
        }
        yes(&mut c);
        until_it_asks(&mut c);
    }
    assert!(waiting(&c).asked.is_some(), "nothing is asked");
    for way in ["Let it propose", "j", "AI plays for me", "Shift+j"] {
        c.together_does(Do::ByHand).unwrap();
        assert!(c.modal.is_some() && !c.program_leads(), "{way}");
        // Nothing else of the panel gets through.
        key(&mut c, "Shift+l");
        assert!(c.modal.is_some() && !c.program_leads());
        match way {
            "j" | "Shift+j" => key(&mut c, way),
            _ => {
                let all = c.panel_keys();
                let b = all.iter().find(|b| b.label == way).expect(way);
                let (x, y) = (b.x + 5., b.y + 5.);
                send(&mut c, Input::Click { x, y });
            }
        }
        assert!(
            c.modal.is_none() && c.program_leads(),
            "{way}: {}",
            c.status
        );
        assert_eq!(c.program_plays_on(), way != "j" && way != "Let it propose");
        if !c.program_plays_on() {
            until_it_asks(&mut c);
            assert!(waiting(&c).asked.is_some(), "{way}: the program is asked");
        }
    }
}

/// Nobody sits beside the person yet: the key is there, and brings the program.
#[test]
fn it_is_let_play_where_nobody_sits_yet() {
    let scratch = tempfile::tempdir().unwrap();
    let Some(mut c) = rome(scratch.path(), 26225, false) else {
        return;
    };
    while c.modal.is_some() {
        key(&mut c, "Escape");
    }
    press(&mut c, "Configure autoplay");
    press(&mut c, "Done");
    assert!(c.together.is_none(), "only the box was opened");
    let_play(&mut c, Span::Turn);
    assert!(c.program_plays_on());
}

/// Nothing is asked and nothing is stopped: it is the program's own game, order for order, and the record plays it again.
#[test]
fn until_it_is_stopped_it_plays_its_own_game() {
    let scratch = tempfile::tempdir().unwrap();
    let Some(mut c) = rome_with_plans(scratch.path(), 26226) else {
        return;
    };
    // From the list, as the person begins it.
    assert!(until_the_plan(&mut c));
    let last = turn(&c) + 4;
    c.stops.pace = teller::Pace::AT_ONCE;
    let_play(&mut c, Span::Always);
    // To the first order of that turn, which is not given any more.
    plays_until(&mut c, |c| turn(c) == last);
    key(&mut c, "v");
    while !until_the_plan(&mut c) {
        yes(&mut c);
    }
    let r = record(&c);
    let (orders, board, _) = own_game(26226, last);
    let mine = plain(&r);
    let same = mine.iter().zip(&orders).take_while(|(a, b)| a == b).count();
    assert_eq!((same, mine.len()), (orders.len(), orders.len()));
    assert_eq!(session(&c).board(), board);
    assert_eq!(replayed(&r.to_string()), board);
}

/// What has no tick is not done by a program that is let play from the list either.
#[test]
fn what_is_not_ticked_is_left_alone_as_it_plays() {
    let scratch = tempfile::tempdir().unwrap();
    let Some(mut c) = rome_with_plans(scratch.path(), 26227) else {
        return;
    };
    assert!(until_the_plan(&mut c));
    let plan = c.together.as_mut().unwrap().plan.as_mut().unwrap();
    let (n, row) = plan.of(plan::Group::Moves).next().unwrap();
    let plan::Whom::Unit(unit) = row.whom else {
        panic!("a unit's row");
    };
    plan.tick(n);
    c.stops.pace = teller::Pace::AT_ONCE;
    let_play(&mut c, Span::Turn);
    plays_until(&mut c, |c| !c.program_plays_on());
    let r = record(&c);
    let orders = r["orders"].as_array().unwrap();
    assert!(orders.iter().all(|o| o["unit"] != unit.slot));
    let refused = r["together"]["refused"].as_array().unwrap();
    assert!(refused.iter().any(|r| r["answer"] == "not ticked"));
}

/// A key or a click on the map stops it. What only moves the map, the speeds and the remark do not.
#[test]
fn moving_the_map_does_not_stop_it() {
    let scratch = tempfile::tempdir().unwrap();
    let Some(mut c) = rome_with_plans(scratch.path(), 26228) else {
        return;
    };
    c.stage_w = 1366.;
    // Time goes by in this test.
    c.teller.hurry = false;
    assert!(until_the_plan(&mut c));
    let_play(&mut c, Span::Always);
    for _ in 0..5 {
        send(&mut c, Input::Tick);
    }
    assert!(c.modal.is_none());
    let pan = c.pan;
    let bar = c.hand().unwrap().bars[1].unwrap();
    send(
        &mut c,
        Input::Scroll {
            down: true,
            to: bar.place.1,
        },
    );
    assert!(c.looks_around() && c.pan != pan);
    let (x, y, w, h) = c.hand().unwrap().overview.unwrap();
    let (x, y) = (x + w / 2., y + h / 2.);
    send(&mut c, Input::Overview { x: x + 4., y });
    send(&mut c, Input::Click { x, y });
    let pan = c.pan;
    for _ in 0..30 {
        send(&mut c, Input::Tick);
    }
    assert_eq!(c.pan, pan, "the map stays where the person looks");
    assert!(c.program_plays_on(), "{}", c.status);
    key(&mut c, "4");
    assert!(c.program_plays_on() && c.slides_fast());
    let slider = c.hand().unwrap().slides[0];
    let (x, y, w, h) = slider.place;
    let mut drag = hand::Drag::begin(&c.hand().unwrap(), true, x + w - 1., y + h / 2.).unwrap();
    let fifth = x + slider.spare + (w - 2. * slider.spare) / 5.;
    let input = drag.to(&c.hand().unwrap(), fifth, y, false).unwrap();
    send(&mut c, input);
    assert_eq!((c.pace().name(), c.program_plays_on()), ("Slow", true));
    press(&mut c, "Remark");
    assert!(matches!(c.modal, Some(Modal::Together(Sheet::Remark))));
    let inputs = session(&c).inputs();
    send(&mut c, Input::Tick);
    assert_eq!(session(&c).inputs(), inputs, "it waits for the remark");
    key(&mut c, "Escape");
    assert!(c.program_plays_on());
    // The map.
    let (x, y, w, h) = c.map_rect();
    let input = Input::Click {
        x: x + w / 2.,
        y: y + h / 2.,
    };
    send(&mut c, input);
    assert!(!c.program_plays_on() && c.program_leads());
    assert_eq!(
        session(&c).inputs(),
        inputs,
        "the click has only stopped it"
    );
    // A yes now is one to this order, and not to all that was ticked before it was let play.
    assert!(c.plan().is_some_and(|p| p.doing && p.halted));
    for _ in 0..3 {
        until_it_asks(&mut c);
        let before = session(&c).inputs();
        assert!(!c.proposes_the_end(), "there is more to ask");
        yes(&mut c);
        until_it_asks(&mut c);
        let given = session(&c).inputs() - before;
        assert!(given <= 2, "{given} orders for one yes");
    }
    // And a key has only stopped it too: this one would begin a plan.
    until_it_asks(&mut c);
    let_play(&mut c, Span::Always);
    key(&mut c, "Shift+l");
    assert!(!c.program_plays_on() && !c.program_drafts() && !c.plan_waits());
    // The person goes on in any way.
    until_it_asks(&mut c);
    key(&mut c, "Shift+l");
    assert!(until_the_plan(&mut c));
    let_play(&mut c, Span::Always);
    key(&mut c, "Escape");
    assert!(!c.program_leads());
    // And a box that only tells something leaves the key that stops it.
    let_play(&mut c, Span::Always);
    c.open(Modal::Notice {
        title: "News",
        lines: vec!["Something has happened.".into()],
    });
    let (x, y, ..) = c.panel_parts().unwrap().switch.unwrap();
    let (x, y) = (x + 20., y + 15.);
    send(&mut c, Input::Click { x, y });
    assert!(c.modal.is_none() && !c.program_leads());
}

/// The list goes out of sight, is a strip, and comes back as it was; nothing is done by that.
#[test]
fn the_list_can_be_put_away_and_sized() {
    let scratch = tempfile::tempdir().unwrap();
    let Some(mut c) = rome_with_plans(scratch.path(), 26229) else {
        return;
    };
    c.stage_w = 1366.;
    assert!(until_the_plan(&mut c));
    let inputs = session(&c).inputs();
    // It begins short: who rests is one closed heading each, and everybody is counted.
    let plan = c.plan().unwrap();
    for group in plan::Group::ALL {
        assert_eq!(plan.folded.contains(&group), group.rests(), "{group:?}");
        let units = plan.of(group).filter(|r| r.1.arm.is_some()).count();
        let said: usize = (plan.arms(group).0.split(", "))
            .filter_map(|w| w.split(' ').next()?.parse::<usize>().ok())
            .sum();
        assert_eq!(said, units);
    }
    assert!(plan.stay() > 50);
    let lines = plan.lines();
    let resting = |l: &&plan::Line| matches!(l, plan::Line::Row(n) if plan.rows[*n].group.rests());
    assert_eq!(lines.iter().filter(resting).count(), 0);

    c.plan_scroll(7);
    let as_it_was = |c: &Client| {
        let plan = c.plan().unwrap();
        (plan.first, plan.folded.clone(), plan.ticked())
    };
    let was = as_it_was(&c);
    let wide = c.map_rect().2;
    for (put, back) in [
        ("»", "«"),
        ("×", "Plan of the day"),
        ("", "Plan of the day"),
    ] {
        match put {
            "" => key(&mut c, "Escape"),
            label => press(&mut c, label),
        }
        assert!(c.plan_waits() && !c.plan_open());
        assert!(c.map_rect().2 > wide + 200.);
        assert!(!c.program_ticks(), "nobody has anything to do");
        for _ in 0..20 {
            send(&mut c, Input::Tick);
        }
        for k in ["Enter", "Escape"] {
            key(&mut c, k);
            assert!(c.plan_waits() && !c.plan_open() && !c.program_plays_on());
        }
        press(&mut c, back);
        assert!(c.plan_open());
        assert_eq!(as_it_was(&c), was);
        assert_eq!(c.map_rect().2, wide);
    }
    assert_eq!(session(&c).inputs(), inputs, "nothing has been done");

    // Its left edge.
    let edge = c.hand().unwrap().list_edge.unwrap();
    let (x, y) = (edge.0 + 3., edge.1 + 90.);
    assert_eq!(c.hand().unwrap().at(x, y), Some(hand::Grip::List));
    let mut drag = hand::Drag::begin(&c.hand().unwrap(), true, x, y).unwrap();
    let input = drag.to(&c.hand().unwrap(), x + 60., y, false).unwrap();
    send(&mut c, input);
    assert_eq!(c.map_rect().2, wide + 60.);
    // A width of a file that is too small for its rows.
    let list = std::mem::replace(&mut c.enhancements.list, 40);
    assert!(c.plan_width() >= 290.);
    c.enhancements.list = list;
    let kept = storage::load_enhancements(&c.saves).list;
    assert_eq!(f64::from(kept) + 6., c.plan_width());
    for (to, least) in [(5., bars::MAP_LEAST), (1360., bars::MAP_LEAST)] {
        send(
            &mut c,
            Input::ListEdge {
                to: Some(to),
                done: true,
            },
        );
        assert!(c.map_rect().2 >= least && c.plan_width() >= 290.);
    }
    send(
        &mut c,
        Input::ListEdge {
            to: None,
            done: true,
        },
    );
    assert_eq!(c.map_rect().2, wide);
    // With a unit in hand Escape puts that down and leaves the list.
    let unit = c.ready_units(&c.view().unwrap())[0];
    (c.active, c.moving) = (Some(unit), true);
    key(&mut c, "Escape");
    assert!(c.plan_waits() && c.program_leads());
    // The turn can be ended with the list out of sight; the plan is void then.
    if c.plan_open() {
        key(&mut c, "Escape");
    }
    key(&mut c, "Ctrl+n");
    while c.modal.is_some() && c.view().unwrap().phase == Phase::Human {
        key(&mut c, "Enter");
    }
    assert!(!c.plan_waits());
}

/// No key lies on another, in every state and at every size, and map and list stay usable.
#[test]
fn nothing_overlaps_beside_the_list() {
    let scratch = tempfile::tempdir().unwrap();
    let Some(mut c) = rome_with_plans(scratch.path(), 26230) else {
        return;
    };
    assert!(until_the_plan(&mut c));
    let sound = |c: &mut Client, what: &str| {
        for stage in [1024., 1228., 1313., 1366., 1792.] {
            for (side, list) in [(0, 0), (900, 290), (180, 900)] {
                c.stage_w = stage;
                (c.enhancements.side, c.enhancements.list) = (side, list);
                let what = format!("{what} {stage} {side} {list}");
                let buttons = c.buttons();
                for (n, a) in buttons.iter().enumerate() {
                    assert!(a.x >= 0. && a.x + a.w <= stage, "{what}: {}", a.label);
                    assert!(a.y + a.h <= 768., "{what}: {}", a.label);
                    for b in &buttons[n + 1..] {
                        let across = a.x < b.x + b.w && b.x < a.x + a.w;
                        let down = a.y < b.y + b.h && b.y < a.y + a.h;
                        assert!(!(across && down), "{what}: {} on {}", a.label, b.label);
                    }
                }
                let (x, _, w, _) = c.map_rect();
                let end = x + w + bars::BAR + c.plan_width();
                let side = c.side().map_or(stage, |s| s.0);
                assert!(end <= side, "{what}: {end} {side}");
                if stage >= 1228. {
                    assert!(w >= bars::MAP_LEAST, "{what}: the map has {w}");
                }
                if let Some(p) = c.panel_parts() {
                    let (x, y, w, h) = p.whole;
                    // One below the other, down to the end of the panel.
                    let list = p.list.unwrap_or((x, p.now.1 + p.now.3, w, 0.));
                    for (above, below) in [(p.keys, p.now), (p.now, list), (list, p.links)] {
                        assert!(
                            above.1 + above.3 <= below.1 + 0.01,
                            "{what}: {above:?} {below:?}"
                        );
                    }
                    for b in c.teller_buttons() {
                        assert!(b.x >= x && b.x + b.w <= x + w, "{what}: {}", b.label);
                        assert!(b.y >= y && b.y + b.h <= y + h, "{what}: {}", b.label);
                    }
                }
            }
        }
        c.stage_w = 1366.;
        (c.enhancements.side, c.enhancements.list) = (0, 0);
    };
    sound(&mut c, "list");
    let town = c.plan().unwrap().of(plan::Group::Cities).next().unwrap().0;
    c.choose_row(town);
    sound(&mut c, "list and city");
    c.together_does(Do::More).unwrap();
    sound(&mut c, "more");
    press(&mut c, "Configure autoplay");
    sound(&mut c, "configure");
    key(&mut c, "Escape");
    press(&mut c, "»");
    sound(&mut c, "strip");
    press(&mut c, "«");
    press(&mut c, "×");
    sound(&mut c, "closed");
    c.together_does(Do::OneByOne).unwrap();
    until_it_asks(&mut c);
    sound(&mut c, "proposal");
    let_play(&mut c, Span::Always);
    sound(&mut c, "playing");
    press(&mut c, "AI plays for me");
    sound(&mut c, "by hand");
}

/// What is near a city of ours is within two steps of it.
#[test]
fn only_what_is_near_a_city_threatens_it() {
    let scratch = tempfile::tempdir().unwrap();
    let Some(c) = rome(scratch.path(), 26231, false) else {
        return;
    };
    let v = c.whole_view().unwrap();
    let o = &v.observation;
    let city = o.cities.iter().find(|c| c.owner == o.civ).unwrap();
    assert!(c.beside_a_city(&v, (city.x, city.y + 4)));
    let far = (0..o.h).flat_map(|y| (0..o.w2).map(move |x| (x, y)));
    let far = far.filter(|at| (at.0 + at.1) % 2 == 0 && !c.beside_a_city(&v, *at));
    for (x, y) in far.take(4000) {
        let near = |c: &&engine::player::CityView| {
            c.owner == o.civ && (c.x.abs_diff(x) + c.y.abs_diff(y)) / 2 <= 2
        };
        assert!(!o.cities.iter().any(|c| near(&c)), "{x} {y}");
    }
}

/// How often "until something important" stops as it comes, for the choice of what is important. It proves nothing and prints:
/// cargo test --release -p totui --lib -- --ignored --nocapture how_often
#[test]
#[ignore = "a measurement, about a minute"]
fn how_often_something_important_comes() {
    let scratch = tempfile::tempdir().unwrap();
    let mut c = rome(scratch.path(), 26241, true).unwrap();
    c.stops.pace = teller::Pace::AT_ONCE;
    until_it_asks(&mut c);
    let begun = turn(&c);
    let mut stops = 0;
    while turn(&c) < begun + 25 {
        let_play(&mut c, Span::Important);
        plays_until(&mut c, |c| !c.program_plays_on());
        until_it_asks(&mut c);
        stops += 1;
        let t = c.together.as_ref().unwrap();
        eprintln!("turn {}: {:?}", turn(&c), t.stopped);
    }
    eprintln!("{stops} stops in 25 turns");
}

/// A city is in danger when more enemies who can attack stand near than it has guards. That stops a program once, and only
/// one that is to go on until something important.
#[test]
fn a_city_in_danger_stops_it_once() {
    let scratch = tempfile::tempdir().unwrap();
    let Some(mut c) = rome(scratch.path(), 26232, true) else {
        return;
    };
    until_it_asks(&mut c);
    let v = c.whole_view().unwrap();
    let calm = c.in_danger(&v);
    let o = &v.observation;
    let rules = session(&c).rules_in_force();
    let guards = |city: &engine::player::CityView| {
        let here = |u: &&engine::player::UnitView| {
            u.owner == o.civ && (u.x, u.y) == (city.x, city.y) && words::guards(rules, u)
        };
        o.units.iter().filter(here).count()
    };
    let near = |city: &engine::player::CityView| {
        let near = |u: &&engine::player::UnitView| {
            let steps = (u.x.abs_diff(city.x) + u.y.abs_diff(city.y)) / 2;
            u.owner != o.civ && steps <= 3
        };
        o.units.iter().filter(near).count()
    };
    let own = o.cities.iter().filter(|c| c.owner == o.civ);
    let city = own
        .filter(|c| !calm.contains(&c.index) && guards(c) > 0 && near(c) == 0)
        .min_by_key(|c| guards(c));
    let city = city.expect("a quiet city").clone();
    let needed = guards(&city);
    let foes: Vec<usize> = (o.units.iter())
        .filter(|u| u.owner != o.civ && Client::at_war_with(&v, u.owner))
        .filter(|u| rules.unit_attack(usize::from(u.type_id)).unwrap_or(0) > 0)
        .filter(|u| rules.unit_domain(usize::from(u.type_id)) == Some(0))
        .map(|u| u.index)
        .take(needed + 1)
        .collect();
    assert_eq!(foes.len(), needed + 1);
    let come = |c: &mut Client, who: &[usize]| {
        let l = c.loaded.as_mut().unwrap();
        l.session.edit_world_for_tests(|w, _| {
            for &slot in who {
                (w.units[slot].x, w.units[slot].y) = (city.x, city.y + 2);
            }
        });
        c.refresh();
    };
    let t = c.together.as_mut().unwrap();
    (t.mode, t.span) = (Mode::PlaysOn, Span::Important);
    come(&mut c, &foes[..needed]);
    c.look_out_for_enemies();
    assert!(c.program_plays_on(), "as many as it has guards");
    come(&mut c, &foes);
    c.together.as_mut().unwrap().span = Span::Always;
    c.look_out_for_enemies();
    assert!(c.program_plays_on(), "nothing stops this one");
    let t = c.together.as_mut().unwrap();
    (t.span, t.danger) = (Span::Important, BTreeMap::new());
    c.look_out_for_enemies();
    let t = c.together.as_mut().unwrap();
    assert!(t.mode == Mode::Asks && t.stopped.as_ref().unwrap().contains("in danger"));
    t.mode = Mode::PlaysOn;
    c.look_out_for_enemies();
    assert!(c.program_plays_on(), "it has been said");
}

/// Who lets it go on at a talk leaves this turn's talks to it. A step into a war is asked all the same.
#[test]
fn a_talk_is_asked_once_a_turn() {
    let scratch = tempfile::tempdir().unwrap();
    let Some(mut c) = rome(scratch.path(), 26233, true) else {
        return;
    };
    until_it_asks(&mut c);
    let mut words = Words {
        matters: BTreeSet::from([Matter::Treaty]),
        ..Words::default()
    };
    let stops = |c: &Client, words: &Words| c.what_stops(Span::Important, words);
    assert_eq!(stops(&c, &words), Some(Matter::Treaty));
    let waiting = c.together.as_mut().unwrap().waiting.as_mut().unwrap();
    waiting.words = words.clone();
    let_play(&mut c, Span::Important);
    assert_eq!(c.what_stops(Span::Important, &words), None);
    words.unit = c.whole_view().unwrap().units.first().copied();
    assert_eq!(stops(&c, &words), Some(Matter::Treaty));
    c.together.as_mut().unwrap().talks = Some(-1);
    words.unit = None;
    assert_eq!(stops(&c, &words), Some(Matter::Treaty), "another turn");
}

/// An attack says its chance before it is fought, the very figure of the card that asks; then what came of it, in the same
/// place. Each move of ours and theirs stands for the time of the pace.
#[test]
fn an_attack_is_told_with_its_chance_before_it_is_fought() {
    let scratch = tempfile::tempdir().unwrap();
    // The same game twice: once it asks, once it plays.
    let Some(mut asks) = rome(scratch.path(), 26234, true) else {
        return;
    };
    until_it_asks(&mut asks);
    while !waiting(&asks).words.matters.contains(&Matter::Attack) {
        assert!(!asks.proposes_the_end(), "a seed without an attack");
        yes(&mut asks);
        until_it_asks(&mut asks);
    }
    let asked = waiting(&asks).words.chance.clone().expect("a chance");
    let order = waiting(&asks).order.clone();

    let other = tempfile::tempdir().unwrap();
    let mut c = rome(other.path(), 26234, true).unwrap();
    until_it_asks(&mut c);
    (c.teller.hurry, c.stops.pace) = (false, teller::Pace::default());
    let_play(&mut c, Span::Turn);
    let attack = |c: &Client| {
        let t = c.together.as_ref().unwrap();
        t.auto && t.waiting.as_ref().is_some_and(|p| p.order == order)
    };
    for _ in 0..200_000 {
        if attack(&c) {
            break;
        }
        // Only the attack is waited for.
        c.teller.hurry_up();
        send(&mut c, Input::Tick);
    }
    assert!(attack(&c));
    let (wait, came) = c.told_for_tests();
    assert_eq!((wait.as_millis(), came.as_str()), (1800, ""));
    let told = c.last_deed().unwrap();
    assert_eq!(told.odds.as_ref(), Some(&asked));
    let inputs = session(&c).inputs();
    for _ in 0..20 {
        send(&mut c, Input::Tick);
    }
    assert_eq!(session(&c).inputs(), inputs, "it stands to be read");
    c.teller.hurry_up();
    send(&mut c, Input::Tick);
    assert!(session(&c).inputs() > inputs);
    let (wait, came) = c.told_for_tests();
    assert_eq!(wait.as_millis(), 1800);
    assert!(came.contains("hit points left"), "{came}");
    assert_eq!(c.last_deed().unwrap().odds.as_ref(), Some(&asked));
}

/// Orders of one kind in a row stand together, with each of them behind a click, and so do the steps of one unit. Every
/// single one is given all the same.
#[test]
fn what_belongs_together_is_told_once() {
    let scratch = tempfile::tempdir().unwrap();
    let Some(mut c) = rome(scratch.path(), 26237, true) else {
        return;
    };
    until_it_asks(&mut c);
    (c.teller.hurry, c.stops.pace) = (false, teller::Pace::default());
    let_play(&mut c, Span::Turn);
    let (mut sales, mut steps, mut read) = (None, 0, false);
    while c.program_plays_on() {
        // As long as a heap stands to be read, more of its kind comes to it, and what comes after them waits untold.
        if !read && c.heap_is_open() {
            c.teller.paused = true;
            for _ in 0..20_000 {
                assert!(c.heap_is_open(), "another move is told over the heap");
                if c.together.as_ref().is_some_and(|t| t.untold) {
                    break;
                }
                send(&mut c, Input::Tick);
            }
            assert!(c.together.as_ref().is_some_and(|t| t.untold && t.auto));
            (read, c.teller.paused) = (true, false);
        }
        if let Some(d) = c.last_deed() {
            if let Some(h) = d.heap.as_ref().filter(|h| h.sale) {
                let mut built = d.clone();
                built.heap.as_mut().unwrap().sale = false;
                assert!(c.heaps(d) && !c.heaps(&built), "what is built has its own");
                if sales.is_none() || h.each.len() > 1 {
                    sales = Some((h.each.len(), h.cities.len(), h.gold, d.what.clone()));
                }
            }
            let far = |(a, b): ((u16, u16), (u16, u16))| a.0.abs_diff(b.0) + a.1.abs_diff(b.1) > 2;
            steps += usize::from(d.unit.is_some() && d.from.zip(d.to).is_some_and(far));
        }
        c.shown_move = None;
        c.teller.hurry_up();
        send(&mut c, Input::Tick);
    }
    assert!(read, "no heap was held");
    let r = record(&c);
    let orders = r["orders"].as_array().unwrap();
    let sold = orders.iter().filter(|o| o["action"] == "sell").count();
    let (each, cities, gold, words) = sales.expect("sales");
    assert!(
        sold > 10 && each <= sold && each * 2 > sold,
        "{each} of {sold}"
    );
    assert!(
        words.starts_with(&format!("Sells in {cities} cities, +")),
        "{words}"
    );
    assert!(gold > 500, "{gold}");
    assert!(steps > 0, "a way of several steps is one deed");
    let moves = orders.iter().filter(|o| o["action"] == "move").count();
    let told = c.chronicle.words_for_tests();
    let ways = told.iter().filter(|w| w.contains(" → ")).count();
    assert!(ways > 0 && ways < moves, "{ways} entries for {moves} steps");
    assert_eq!(told.iter().filter(|w| w.starts_with("Sells in")).count(), 1);
    // The list opens them, one by one.
    let (x, y, w, h) = c.panel_parts().unwrap().list.unwrap();
    for _ in 0..400 {
        send(
            &mut c,
            Input::Wheel {
                x: x + w / 2.,
                y: y + h / 2.,
                delta: -1,
            },
        );
    }
    let mut opened = false;
    for _ in 0..400 {
        for at in 0..(h as usize / 9) {
            if let Some(Modal::Reading(_)) = &c.modal {
                opened = true;
                break;
            }
            let (x, y) = (x + 40., y + at as f64 * 9.);
            send(&mut c, Input::Click { x, y });
        }
        if opened {
            break;
        }
        send(
            &mut c,
            Input::Wheel {
                x: x + w / 2.,
                y: y + h / 2.,
                delta: 1,
            },
        );
    }
    assert!(opened, "no entry opens");
}

/// What one presses stands still while the words change: the recorder over a move, a question and an attack, before and after the
/// fight, and the answers over all questions. An answer that comes before anybody can have read the question is none.
#[test]
fn nothing_that_is_pressed_moves() {
    let scratch = tempfile::tempdir().unwrap();
    let Some(mut c) = rome(scratch.path(), 26234, true) else {
        return;
    };
    c.stage_w = 1366.;
    let place = |c: &Client, label: &str| {
        let all = c.teller_buttons().into_iter();
        let mut all = all.filter(|b| b.label == label);
        all.next().map(|b| (b.x as i32, b.y as i32))
    };
    let (mut recorder, mut answers, mut heights) =
        (BTreeSet::new(), BTreeSet::new(), BTreeSet::new());
    let mut look = |c: &Client, asks: bool| {
        recorder.insert(place(c, "Play or pause").expect("the recorder"));
        let p = c.panel_parts().unwrap();
        heights.insert(p.now.3 as i32);
        assert!(p.now.3 <= p.whole.3 / 2. + 0.5, "{:?}", p.now);
        if asks {
            answers.insert((place(c, "Yes").unwrap().1, place(c, "No").unwrap().1));
        }
    };
    until_it_asks(&mut c);
    look(&c, true);
    // Too soon for a hand that meant the one before.
    let button = c
        .teller_buttons()
        .into_iter()
        .find(|b| b.label == "Yes")
        .unwrap();
    let (x, y) = (button.x + 5., button.y + 5.);
    let (inputs, number) = (session(&c).inputs(), waiting(&c).number);
    // A fifth of a second: for a key that is long enough.
    let since = Instant::now() - Duration::from_millis(200);
    c.together.as_mut().unwrap().waiting.as_mut().unwrap().since = since;
    assert!(
        c.clicked_too_soon(&Action::Together(Do::No))
            && !c.clicked_too_soon(&Action::Together(Do::ByHand))
    );
    send(&mut c, Input::Click { x, y });
    assert_eq!((session(&c).inputs(), waiting(&c).number), (inputs, number));
    press(&mut c, "Yes");
    until_it_asks(&mut c);
    assert!(waiting(&c).number > number, "later it is a yes");
    while !waiting(&c).words.matters.contains(&Matter::Attack) {
        assert!(!c.proposes_the_end(), "a seed without an attack");
        look(&c, true);
        yes(&mut c);
        until_it_asks(&mut c);
    }
    look(&c, true);
    // And so while it plays.
    (c.teller.hurry, c.stops.pace) = (false, teller::Pace::default());
    let_play(&mut c, Span::Turn);
    let (mut fights, mut moves) = (0, 0);
    while c.program_plays_on() && (fights < 3 || moves < 20) {
        look(&c, false);
        if let Some(d) = c.last_deed() {
            fights += usize::from(!d.came.is_empty());
            moves += usize::from(d.odds.is_none());
        }
        c.shown_move = None;
        c.teller.hurry_up();
        send(&mut c, Input::Tick);
    }
    assert!(fights > 0 && moves > 0, "{fights} {moves}");
    assert_eq!(recorder.len(), 1, "{recorder:?}");
    assert_eq!(answers.len(), 1, "{answers:?}");
    assert!(heights.len() > 1, "the words do change: {heights:?}");
}

/// The card keeps the lines of a move in the dark scheme's colours and shows them in those of the scheme that is on.
#[test]
fn the_lines_of_a_move_can_be_read_in_a_light_scheme() {
    let scratch = tempfile::tempdir().unwrap();
    let Some(mut c) = rome(scratch.path(), 26234, true) else {
        return;
    };
    c.enhancements.colours = "Parchment".into();
    until_it_asks(&mut c);
    let find = |c: &mut Client| {
        let all = c.frame().draws.into_iter().filter_map(|d| match d {
            Draw::Words { parts, .. } => Some(parts),
            _ => None,
        });
        let mut all = all.flatten();
        let left = all.find(|p| p.text.starts_with("Movement left"));
        left.map(|p| p.color)
    };
    c.stage_w = 1366.;
    (c.teller.hurry, c.stops.pace) = (false, teller::Pace::default());
    let_play(&mut c, Span::Turn);
    let mut ink = None;
    while c.program_plays_on() && ink.is_none() {
        ink = find(&mut c);
        c.shown_move = None;
        c.teller.hurry_up();
        send(&mut c, Input::Tick);
    }
    let ink = ink.expect("a unit that moves");
    let parchment = (crate::client::schemes::SCHEMES.iter()).find(|s| s.name == "Parchment");
    assert_eq!(ink, parchment.unwrap().text_dim);
}

/// Under a tall card little is left for the list: then its newest entry is cut and says so, and a click opens it. As long as
/// something has happened the list does not say that nothing has.
#[test]
fn the_newest_message_is_there_under_a_tall_card() {
    let scratch = tempfile::tempdir().unwrap();
    let Some(mut c) = rome(scratch.path(), 26235, true) else {
        return;
    };
    c.stage_w = 1366.;
    until_it_asks(&mut c);
    let words = "The Roman Horse Archer beside Sirmium has won the battle with the Anglo-Saxon Archer and has three of ten hit points left, and with it fell the Settlers of the same square";
    let t = c.together.as_mut().unwrap();
    let w = &mut t.waiting.as_mut().unwrap().words;
    w.lines.extend((0..12).map(|n| {
        format!("A line of the card, number {n}, which is long enough for a second one of its own")
    }));
    let v = c.view().unwrap();
    // The first of its turn, so that the heading wants room too.
    c.chronicle = Default::default();
    c.list_event(&v, words);
    let said = |c: &Client| {
        let mut draws = Vec::new();
        c.list_draw(&mut draws);
        c.teller_draw(&mut draws);
        let all = draws.into_iter().filter_map(|d| match d {
            Draw::Words { parts, .. } => {
                Some(parts.into_iter().map(|p| p.text).collect::<String>())
            }
            Draw::Text { text, .. } => Some(text),
            _ => None,
        });
        all.collect::<Vec<_>>().join("|")
    };
    c.revision += 1;
    let mut low = 0;
    for (stage, side, folded) in [
        (1366., 0, false),
        (1366., 0, true),
        (1500., 340, false),
        (1600., 380, false),
        (1792., 420, false),
    ] {
        // The wider the column, the higher the small map in it, and the lower the panel.
        (c.stage_w, c.enhancements.side) = (stage, side);
        c.enhancements.overview_folded = folded;
        c.revision += 1;
        let p = c.panel_parts().unwrap();
        // The heading, three lines and what is between them want more.
        low += usize::from(p.list.is_some_and(|l| l.3 < 92.));
        let card = said(&c);
        assert!(p.now.3 <= 230., "{p:?}");
        assert!(
            card.contains("…|"),
            "the card says that there is more: {card}"
        );
        assert!(
            card.contains("The Roman Horse") && !card.contains("Nothing has happened"),
            "{stage}: {card}"
        );
    }
    assert!(low > 0, "no panel was low enough");
    (c.stage_w, c.enhancements.side) = (1366., 0);
    c.enhancements.overview_folded = false;
    let opens = |c: &mut Client| {
        let (x, y, w, _) = c.panel_parts().unwrap().list.unwrap();
        for at in 0..12 {
            if c.modal.is_none() {
                let (x, y) = (x + w / 2., y + f64::from(at) * 8.);
                send(c, Input::Click { x, y });
            }
        }
        matches!(c.modal, Some(Modal::Reading(_)))
    };
    assert!(opens(&mut c), "a click opens all of it");
    // So it is with a move, which has no other words than those of its line.
    c.modal = None;
    let mut deed = c.deed_of(waiting(&c));
    (deed.worth, deed.way, deed.heap) = (teller::Worth::Full, words.into(), None);
    c.chronicle = Default::default();
    c.list_the_deed(&deed);
    c.revision += 1;
    assert!(opens(&mut c), "nor is a move lost");
}

/// Standing still, the next move comes for a key; the moves before are only looked at.
#[test]
fn it_goes_step_by_step_and_looks_back() {
    let scratch = tempfile::tempdir().unwrap();
    let Some(mut c) = rome(scratch.path(), 26235, true) else {
        return;
    };
    until_it_asks(&mut c);
    (c.teller.hurry, c.stops.pace) = (false, teller::Pace::AT_ONCE);
    let_play(&mut c, Span::Turn);
    key(&mut c, " ");
    assert!(c.stands_still() && c.program_plays_on());
    let what = |c: &Client| card(c).join(" ");
    let mut told = Vec::new();
    for _ in 0..4 {
        let before = session(&c).inputs();
        for _ in 0..30 {
            send(&mut c, Input::Tick);
        }
        assert_eq!(session(&c).inputs(), before, "nothing comes by itself");
        key(&mut c, " ");
        for _ in 0..3000 {
            send(&mut c, Input::Tick);
            std::thread::sleep(Duration::from_micros(100));
        }
        told.push(what(&c));
    }
    told.dedup();
    assert!(told.len() >= 3, "{told:?}");
    let inputs = session(&c).inputs();
    key(&mut c, "Backspace");
    assert!(c.looks_back() && what(&c).contains("1 move back"));
    key(&mut c, "Backspace");
    assert!(what(&c).contains("2 moves back"));
    key(&mut c, " ");
    key(&mut c, " ");
    assert!(!c.looks_back() && c.stands_still());
    assert_eq!(session(&c).inputs(), inputs, "only looked at");
    key(&mut c, "Enter");
    assert!(!c.stands_still() && c.program_plays_on());
}

/// The pace is nothing to the game: the same orders, the same board.
#[test]
fn a_pace_changes_nothing() {
    let mut games = Vec::new();
    for pace in [teller::Pace::default(), teller::Pace::AT_ONCE] {
        let scratch = tempfile::tempdir().unwrap();
        let Some(mut c) = rome(scratch.path(), 26236, true) else {
            return;
        };
        until_it_asks(&mut c);
        (c.teller.hurry, c.stops.pace) = (false, pace);
        let last = turn(&c) + 2;
        let_play(&mut c, Span::Always);
        plays_until(&mut c, |c| turn(c) == last);
        c.teller.hurry = true;
        key(&mut c, "v");
        until_it_asks(&mut c);
        games.push((plain(&record(&c)), session(&c).board()));
    }
    assert!(games[0].0.len() > 100);
    assert_eq!(games[0], games[1]);
}

/// How long the first five turns are on the screen at each pace: what each move stands, and the pictures of steps and fights;
/// not what the machine needs besides. It prints and proves nothing:
/// TOTENGINE_PACE=1 cargo test --release -p totui --lib -- --ignored --nocapture how_long_turns_last
#[test]
#[ignore = "a measurement, some minutes"]
fn how_long_turns_last() {
    let only = std::env::var("TOTENGINE_PACE").map(|n| n.parse::<u8>().unwrap());
    for n in (0..6u8).filter(|n| only.as_ref().is_ok_and(|o| o == n) || only.is_err()) {
        let scratch = tempfile::tempdir().unwrap();
        let mut c = rome(scratch.path(), 26242, true).unwrap();
        until_it_asks(&mut c);
        (c.teller.hurry, c.stops.pace) = (false, teller::Pace::from(n));
        let begun = turn(&c);
        let_play(&mut c, Span::Always);
        let (mut times, mut ours) = (vec![0u128; 6], vec![0u128; 6]);
        let mut play = None;
        while turn(&c) < begun + 5 {
            let day = usize::try_from(turn(&c) - begun).unwrap();
            let own = c.view().unwrap().phase == Phase::Human;
            let mut passed = c.teller.pass_for_tests().as_millis();
            if c.shown_move.is_some() {
                passed += c.shown_lengths_for_tests().0.as_millis();
                c.shown_move = None;
            }
            if let Some(p) = c.play_for_tests().filter(|p| play != Some(p.serial)) {
                play = Some(p.serial);
                passed += u128::from(p.scenes_ms());
            }
            if let Some(t) = &mut c.together {
                t.boxed = t.boxed.map(|b| b - Duration::from_secs(9));
            }
            times[day] += passed;
            ours[day] += if own { passed } else { 0 };
            send(&mut c, Input::Tick);
        }
        let all: Vec<String> = (times.iter().zip(&ours).take(5))
            .map(|(t, o)| format!("{} s ({} ours)", t / 1000, o / 1000))
            .collect();
        eprintln!("{}: {}", teller::Pace::from(n).name(), all.join(", "));
    }
}

/// How the standard AI fares in a standard game when it sees the whole board and when it sees what the person sees. It proves
/// nothing and prints: TOTENGINE_TURNS=150 cargo test --release -p totui --lib -- --ignored --nocapture with_the_seats_sight
#[test]
#[ignore = "a measurement, many minutes"]
fn how_it_fares_with_the_seats_sight() {
    let turns: i16 = std::env::var("TOTENGINE_TURNS").map_or(150, |n| n.parse().unwrap());
    let only: Option<u64> = std::env::var("TOTENGINE_SEED")
        .ok()
        .map(|n| n.parse().unwrap());
    for seed in only.map_or(vec![1, 2], |n| vec![n]) {
        for blind in [true, false] {
            let scratch = tempfile::tempdir().unwrap();
            let home = home().expect("CIVTOT_HOME");
            let mut c = Client::with_fallback(home, scratch.path().join("saves"), None);
            (c.seed, c.opponents) = (seed.to_string(), AiPolicy::OriginalUnits1);
            c.action(Action::Start).unwrap();
            c.stops.pace = teller::Pace::AT_ONCE;
            // Such a box goes after some seconds, and none pass here.
            c.options.set_great(crate::client::options::GreatNews::Not);
            c.modal = None;
            c.together_does(Do::Switch).unwrap();
            assert!(c.status.contains("only what you see"), "{}", c.status);
            if !blind {
                let t = c.together.as_mut().unwrap();
                (t.adviser, t.dawn.1) = Default::default();
            }
            let_play(&mut c, Span::Always);
            let since = Instant::now();
            plays_until(&mut c, |c| {
                turn(c) >= turns || c.view().unwrap().phase == Phase::GameOver
            });
            let v = c.view().unwrap();
            let o = &v.observation;
            let own = o.cities.iter().filter(|k| k.owner == o.civ);
            let (cities, people): (Vec<_>, Vec<_>) = own.map(|k| ((), u32::from(k.size))).unzip();
            let units = o.units.iter().filter(|u| u.owner == o.civ).count();
            let wise: u32 = o.techs.iter().map(|b| b.count_ones()).sum();
            eprintln!(
                "seed {seed}, {}: turn {}, {} cities of {} citizens, {wise} advances, {units} units, {} gold, {} s",
                if blind { "the seat's sight" } else { "the whole board" },
                o.turn, cities.len(), people.iter().sum::<u32>(), o.treasury, since.elapsed().as_secs()
            );
        }
    }
}
