//! The first page of a scenario ([`front`]): what it offers first, for which side, and what it says of a program.
use super::start_box::{assert_front, box_of, choice, says};
use super::*;
use crate::client::brief::Page;
use crate::client::front::Way;
use crate::programs::{all, Program};

const ROME: &str = "FallRome/ROMFALL.scn";
const HANNIBAL: &str = "Scenario/Hannibal/Hannibal.scn";

fn focused(c: &Client) -> String {
    c.buttons()[c.focus_button].label.clone()
}

fn labels(c: &Client) -> Vec<String> {
    c.buttons().into_iter().map(|b| b.label).collect()
}

/// All words of the page, also those that run over several lines.
fn told(c: &Client) -> String {
    let draws = c.front(choice(c), c.stage_w).draws.into_iter();
    let words = draws.filter_map(|d| match d {
        Draw::Text { text, .. } => Some(text),
        _ => None,
    });
    words.collect::<Vec<_>>().join(" ")
}

fn has(c: &Client, label: &str) -> bool {
    labels(c).iter().any(|l| l == label)
}

/// A scenario of our own under the name of one in the table; the second side is the person's in its file.
fn named_as(f: &Fixture, path: &str) -> Client {
    let file = f.rules_root().join(path);
    fs::create_dir_all(file.parent().unwrap()).unwrap();
    let mut save = engine::tests_support::synthetic_save_bytes();
    save[660] = 0x50;
    (save[680], save[687]) = (2, 1 << 2);
    save.extend([0; 1453 + 60 + 100]);
    fs::write(file, save).unwrap();
    let mut c = f.client();
    c.pick_scenario(path).unwrap();
    c
}

#[test]
fn the_side_with_a_partner_opens_and_enter_plays_with_it() {
    let scratch = tempfile::tempdir().unwrap();
    for (path, side, another) in [
        (ROME, "West Romans", "Huns"),
        (HANNIBAL, "Carthaginians", "Romans"),
    ] {
        let Some(mut c) = box_of(scratch.path(), path) else {
            continue;
        };
        let partner = crate::programs::partner(path).unwrap();
        let civ = |c: &Client| choice(c).preflight.civs[choice(c).civ].clone();
        assert_eq!(
            (civ(&c).civ, civ(&c).name.trim()),
            (partner.civ, side),
            "{path}"
        );
        assert_eq!(focused(&c), "Play together [Enter]");
        assert_eq!(choice(&c).first_way(), Way::Together);
        assert!(has(&c, &format!("{side} ♦")) && has(&c, "Play alone") && has(&c, "Watch"));
        let m = partner.won().unwrap();
        assert!(says(&c, &format!("{} of {}", m.won, m.of)));
        assert!(says(&c, "test games won on"));
        // How it was measured stands with the partner, and not here.
        let page = told(&c);
        for hidden in [&m.seeds, &m.build, &m.day] {
            assert!(!page.contains(hidden.as_str()), "{hidden}");
        }
        button(&mut c, "About the partner and its plan");
        let about = texts_of(&c).join(" ");
        for there in [&m.seeds, &m.build, &m.day] {
            assert!(about.contains(there.as_str()), "{there}");
        }
        key(&mut c, "Escape");
        assert_eq!(choice(&c).page, Page::Front);

        let chosen = |c: &Client, name: &str| {
            let frame = c.buttons().into_iter().find(|b| b.label == name).unwrap();
            let gold = |d: &Draw| matches!(d, Draw::Rect { x, y, color, .. } if (*x, *y) == (frame.x, frame.y) && color == style::gold());
            c.front(choice(c), c.stage_w).draws.iter().any(gold)
        };
        assert!(chosen(&c, &format!("{side} ♦")) && !chosen(&c, another));
        // A side that nobody knows: one line says who has one, and Enter plays alone.
        button(&mut c, another);
        assert_eq!(focused(&c), "Play alone [Enter]");
        assert_eq!(choice(&c).first_way(), Way::Alone);
        let line = format!("No partner for the {another} yet. One knows the {side}.");
        assert!(told(&c).contains(&line), "{}", told(&c));
        assert!(!says(&c, &format!("{} of {}", m.won, m.of)));
        assert!(!has(&c, "Play together [Enter]"));
        assert_front(&c, "a side without a partner");
        button(&mut c, &format!("Choose the {side}"));
        assert_eq!(civ(&c).civ, partner.civ);
        assert!(has(&c, "Play together [Enter]"));
    }
}

/// The command line takes the side it always took, and sits nobody beside the person.
#[test]
fn the_side_of_the_command_line_is_the_files() {
    let f = Fixture::new();
    let c = named_as(&f, ROME);
    let of = |n: usize| choice(&c).preflight.civs[n].civ;
    assert_eq!(of(choice(&c).civ), 1, "the page opens with the partner's");
    assert_eq!(of(choice(&c).usual), 2);
    assert_eq!(focused(&c), "Play together [Enter]");
    let mut words = vec![format!("--play={ROME}").into()];
    let asked = crate::client::start::watch_of(&mut words).unwrap().unwrap();
    let mut c = f.client();
    c.watch_from_command(&asked).unwrap();
    assert!(c.together.is_none(), "{}", c.status);
    assert_eq!(c.view().unwrap().observation.civ, 2);
}

/// What is otherwise than in the test games is said beside their figure.
#[test]
fn the_figure_says_what_it_does_not_hold_for() {
    let scratch = tempfile::tempdir().unwrap();
    let Some(mut c) = box_of(scratch.path(), ROME) else {
        return;
    };
    button(&mut c, "Opponents: ");
    assert!(told(&c).contains("won on Deity; not measured against these opponents"));
    assert_front(&c, "the longest words on the cards");
    button(&mut c, "Opponents: ");
    assert!(told(&c).contains("test games won on Deity"));
    button(&mut c, "Barbarians: ");
    assert!(told(&c).contains("won on Deity; not measured with Villages Only"));
    button(&mut c, "Difficulty: ");
    assert!(told(&c).contains("won on Deity; not measured with these settings"));
    let his = "Settings · the author's: difficulty Deity, barbarians Raging Hordes";
    assert!(says(&c, his));
    assert_front(&c, "other settings");
}

/// A partner that was measured on another level than the author's: the page opens at the partner's and says so. One click
/// takes the author's, and what the person has chosen stays, whatever side is looked at. The file is given another level here.
#[test]
fn the_page_opens_at_the_partners_level() {
    let scratch = tempfile::tempdir().unwrap();
    let Some(mut c) = box_of(scratch.path(), ROME) else {
        return;
    };
    let side = |c: &mut Client, civ: u8| {
        let all = &choice(c).preflight.civs;
        let n = all.iter().position(|s| s.civ == civ).unwrap();
        c.action(Action::ScenarioCiv(n)).unwrap();
    };
    let now = |c: &Client| choice(c).difficulty.now().unwrap().to_string();
    if let Some(Modal::ScenarioStart(choice)) = &mut c.modal {
        choice.difficulty.filed = Some(2);
    }
    side(&mut c, 1);
    assert_eq!(now(&c), "Deity");
    let head = "Settings · Deity as in the partner's test games; the author's: difficulty Prince";
    assert!(says(&c, head) && told(&c).contains("test games won on Deity"));
    assert_front(&c, "the partner's level");
    side(&mut c, 3);
    assert_eq!(now(&c), "Prince", "nobody is measured there");
    assert!(says(&c, "Settings, as the author made them"));
    side(&mut c, 1);
    button(&mut c, "Difficulty: ");
    assert_eq!(now(&c), "Prince");
    assert!(told(&c).contains("won on Deity; not measured on Prince"));
    side(&mut c, 3);
    side(&mut c, 1);
    assert_eq!(now(&c), "Prince", "it was the person's choice");
    button(&mut c, "Difficulty: ");
    assert_eq!(now(&c), "King");
    assert!(says(&c, "Settings · the author's: difficulty Prince"));
}

/// Each way begins at once.
#[test]
fn every_way_begins_by_its_own_button() {
    let scratch = tempfile::tempdir().unwrap();
    for (label, beside, asks) in [
        ("Play alone", false, false),
        ("Play together [Enter]", true, true),
        ("Watch", true, false),
    ] {
        let Some(mut c) = box_of(scratch.path(), ROME) else {
            return;
        };
        let b = c.buttons().into_iter().find(|b| b.label == label).unwrap();
        input(
            &mut c,
            Input::Click {
                x: b.x + 4.,
                y: b.y + 4.,
            },
        );
        assert!(c.loaded.is_some(), "{label}: {}", c.status);
        assert!(!c.watching(), "{label}: a game that one can take over");
        assert!(!matches!(c.modal, Some(Modal::ScenarioStart(_))));
        assert_eq!(c.together.is_some(), beside, "{label}: {}", c.status);
        let looks_on = c.status.starts_with("The program plays, and you look on");
        assert_eq!(beside && !looks_on, asks, "{label}: {}", c.status);
    }
}

/// Only who has won is offered as a partner. The others keep their page, with their record.
#[test]
fn a_program_that_never_won_has_no_card() {
    // It is the newest measurement that counts, and being able to sit there is not enough.
    let mut p: Program = all().iter().find(|p| p.id == "rome").unwrap().clone();
    assert!(p.is_partner());
    let won = p.measured[0].won;
    p.measured[0].idle = Some([won, p.measured[0].of]);
    assert!(!p.is_partner(), "nothing is won by its orders");
    p.measured[0].idle = Some([1, p.measured[0].of]);
    assert!(p.is_partner());
    p.measured[0].won = 0;
    assert!(p.plays_with_me() && !p.is_partner());
    p.measured.clear();
    assert!(!p.is_partner());

    let f = Fixture::new();
    for (path, record, more) in [
        (
            "Scenario/Ancient Empires 3500 BC (Assyrians)/AE-3500B.SCN",
            "A program for the Assyrians has won 0 of 24 test games.",
            "It has never won.",
        ),
        (
            "Scenario/ALEXANDR/Alexandr.scn",
            "A program for the Macedonians has no measured victory.",
            "It has never won: 7 to 10",
        ),
    ] {
        let mut c = named_as(&f, path);
        assert_eq!(focused(&c), "Play alone [Enter]", "{path}");
        let page = told(&c);
        assert!(page.contains(record), "{page}");
        assert!(!page.contains("partner") && !page.contains('♦'), "{page}");
        assert!(crate::programs::partner(path).is_none());
        assert_front(&c, path);
        button(&mut c, "About the program that knows it");
        assert!(texts_of(&c).join(" ").contains(more), "{path}");
        assert!(!has(&c, "Play with it") && has(&c, "Read its plan"));
    }

    let revolution = "Scenario/INDEPEND/independ.scn";
    let has_partner =
        |civ| crate::programs::beside(revolution, civ).is_some_and(Program::is_partner);
    assert!(has_partner(3) && has_partner(5) && has_partner(6));
    // The Iroquois win as often when they only end their turns.
    assert!(!has_partner(7));

    if let Some(mut c) = box_of(&f.saves(), revolution) {
        assert_eq!(
            choice(&c).partner().map(|p| p.civ),
            Some(5),
            "the best first"
        );
        button(&mut c, "French ♦");
        assert_eq!(choice(&c).partner().map(|p| p.civ), Some(3));
        assert_eq!(focused(&c), "Play together [Enter]");
        // The standard AI wins with the British on Chieftain alone: the page goes to that level, and back with another side.
        button(&mut c, "British ♦");
        assert_eq!(choice(&c).partner().map(|p| p.civ), Some(6));
        assert_eq!(choice(&c).difficulty.chosen, Some(0));
        let seat = "Iroquois and Allies";
        assert!(has(&c, seat));
        button(&mut c, seat);
        assert!(choice(&c).partner().is_none());
        assert_eq!(focused(&c), "Play alone [Enter]");
        let page = told(&c);
        assert!(
            page.contains(&format!("No partner for the {seat} yet")),
            "{page}"
        );
    }
}

/// No program, no word of one; and without a picture the head is as high as its words.
#[test]
fn a_scenario_that_nobody_knows_is_played_alone() {
    let f = Fixture::new();
    let c = named_as(&f, "Scenario/Own/Own.scn");
    assert_eq!(focused(&c), "Play alone [Enter]");
    let page = told(&c);
    for word in ["partner", "program", "♦"] {
        assert!(!page.contains(word), "{page}");
    }
    assert!(has(&c, "Watch") && !says(&c, "Larger"));
    let cards = c.buttons().into_iter().filter(|b| b.h == 40.).count();
    assert_eq!(cards, 3, "alone, with the standard AI, to watch");
    assert!(
        page.contains("Nobody has counted how it fares with this side")
            && page.contains("sees the whole board")
    );
    assert!(c.buttons()[0].y < 370., "no hole above");
    assert_front(&c, "nobody knows it");
}

#[test]
fn the_arrows_reach_every_button_of_the_page() {
    let scratch = tempfile::tempdir().unwrap();
    let Some(mut c) = box_of(scratch.path(), ROME) else {
        return;
    };
    c.stage_w = 1365.;
    let many = c.buttons().len();
    let mut seen = std::collections::BTreeSet::from([c.focus_button]);
    let mut open = vec![c.focus_button];
    while let Some(from) = open.pop() {
        for arrow in ["ArrowLeft", "ArrowRight", "ArrowUp", "ArrowDown"] {
            c.focus_button = from;
            key(&mut c, arrow);
            if seen.insert(c.focus_button) {
                open.push(c.focus_button);
            }
        }
    }
    assert_eq!(seen.len(), many);
}

/// Two lines of the author's words; the way to the rest is there when there is a rest.
#[test]
fn a_long_text_goes_on_behind_read_more() {
    use crate::resources::intro::Paragraph;
    let f = Fixture::new();
    let mut c = named_as(&f, "Scenario/Own/Own.scn");
    let mut tells = |words: &str| {
        let Some(Modal::ScenarioStart(choice)) = &mut c.modal else {
            panic!("no page");
        };
        choice.intro = vec![Paragraph {
            text: words.into(),
            centred: false,
        }];
        (told(&c), has(&c, "Read more"))
    };
    let (page, more) = tells("A short tale.");
    assert!(page.contains("A short tale.") && !more, "{page}");
    let (page, more) = tells(&format!(
        "It begins, {} and ends.",
        "and goes on, ".repeat(60)
    ));
    assert!(more && page.contains("It begins, and goes on,"));
    assert!(page.contains(" …") && !page.contains("and ends."), "{page}");
}

/// Where the AI has led the person's own seat that is the figure, and nothing is said of a computer's side.
#[test]
fn the_figure_of_the_persons_seat_comes_first() {
    let f = Fixture::new();
    let path = "Scenario/Own/Own.scn";
    crate::standard::made_up(&format!(
        r#"{{"build":"abc1234","day":"1 May 2027","against":"original-units-1","scenarios":[{{
        "scenario":"{path}","needed":32,"difficulty":2,"barbarians":2,"seat":"person",
        "sides":[{{"civ":2,"won":0,"drawn":7,"of":8,"points":[null,15,20]}}]}},{{
        "scenario":"{path}","needed":32,"difficulty":5,"barbarians":2,"sides":[{{"civ":2,"won":9,"of":12}}]}}]}}"#
    ));
    let c = named_as(&f, path);
    let page = told(&c);
    assert!(
        page.contains(
            "In your seat on Prince: 7 draws, 1 defeat in 8 games, 15 to 20 of 32 points."
        ),
        "{page}"
    );
    assert!(!page.contains("As a computer's side"), "{page}");
    assert_front(&c, "the person's seat");
}

/// A program for several sides has a row for each, and the page takes the figures of the side chosen: a victory is a partner, more
/// points than the standard AI a card of its own without gold, and no more than that is nothing.
#[test]
fn a_program_has_the_figures_of_each_side() {
    use crate::programs::{made_up, Points};
    let f = Fixture::new();
    let path = "Scenario/Own/Own.scn";
    let rome = all().iter().find(|p| p.id == "rome").unwrap().clone();
    let row = |civ: u8, side: &str, won, points| {
        let mut p = rome.clone();
        (p.id, p.scenario, p.mark) = (format!("own-{civ}"), path.into(), None);
        (p.civ, p.side) = (civ, side.into());
        p.measured.truncate(1);
        let m = &mut p.measured[0];
        (m.won, m.of, m.difficulty, m.points) = (won, 24, 2, points);
        p
    };
    let points = |mean, standard| {
        Some(Points {
            mean,
            standard,
            needed: 30,
        })
    };
    made_up(vec![
        row(1, "Testers", 0, points(19.04, 12.)),
        row(2, "Others", 12, points(25., 12.)),
    ]);
    let mut c = named_as(&f, path);
    let side = |c: &Client| choice(c).preflight.civs[choice(c).civ].civ;
    assert_eq!(side(&c), 2, "the page opens with the partner's");
    assert!(told(&c).contains("12 of 24") && has(&c, "Play together [Enter]"));
    let marked = |sign: &str| labels(&c).iter().filter(|l| l.ends_with(sign)).count();
    assert_eq!((marked(" ♦"), marked(" ◇")), (1, 1), "{:?}", labels(&c));
    assert!(told(&c).contains("◇ a better AI"));
    c.action(Action::ScenarioCiv(0)).unwrap();
    assert_eq!(side(&c), 1);
    let said = "It has not won in 24 test games on Prince; 19 points on average, the standard AI 12, 30 are needed.";
    assert!(told(&c).contains(said), "{}", told(&c));
    assert!(!told(&c).contains("12 of 24") && focused(&c) == "Play alone [Enter]");
    assert!(has(&c, "Play together") && !has(&c, "Play with the standard AI"));
    assert_eq!(choice(&c).difficulty.level(), Some(2), "its level");
    assert_front(&c, "a program that has not won");
    made_up(vec![row(1, "Testers", 0, points(12., 12.))]);
    let mut c = named_as(&f, path);
    c.action(Action::ScenarioCiv(0)).unwrap();
    assert!(!told(&c).contains("on average") && !has(&c, "Play together"));
    // Gold begins at half of all tests under the same conditions. Below that a victory is said, with what the standard AI won,
    // and whether an order is needed for it.
    let mut few = row(2, "Others", 11, points(19., 12.));
    (few.measured[0].standard_won, few.measured[0].idle) = (Some(0), Some([9, 24]));
    made_up(vec![few.clone()]);
    let mut c = named_as(&f, path);
    c.action(Action::ScenarioCiv(1)).unwrap();
    let said = "It won 11 of 24 test games on Prince, the standard AI 0; 19 points on average, 30 are needed. It wins as often without an order.";
    assert!(told(&c).contains(said), "{}", told(&c));
    assert!(has(&c, "Play together") && !has(&c, "Play together [Enter]"));
    assert_front(&c, "a program that wins seldom");
    few.measured.push(few.measured[0].clone());
    few.measured[1].won = 13;
    assert!(
        !few.is_partner() && few.better().is_some(),
        "24 of 48, and 18 of 48 without an order"
    );
    for m in &mut few.measured {
        m.idle = Some([8, 24]);
    }
    assert!(few.is_partner() && few.better().is_none(), "24 of 48");
    few.measured[0].idle = Some([9, 24]);
    // The standard AI itself may have a row.
    few.measured.truncate(1);
    few.module = "standard".into();
    made_up(vec![few]);
    let mut c = named_as(&f, path);
    c.action(Action::ScenarioCiv(1)).unwrap();
    assert!(has(&c, "Play with the standard AI") && told(&c).contains("It won 11 of 24"));
}

/// The card of the side chosen, and the page about the count.
#[test]
fn the_page_says_what_the_standard_ai_does_with_a_side() {
    let f = Fixture::new();
    let path = "Scenario/Own/Own.scn";
    let c = named_as(&f, path);
    assert!(!told(&c).contains("standard AI never") && !has(&c, "The standard AI's games"));
    let hard = choice(&c).difficulty.level().unwrap();
    let wild = choice(&c).barbarians.level().unwrap();
    crate::standard::made_up(&format!(
        r#"{{"build":"abc1234","day":"1 May 2027","against":"original-units-1","scenarios":[{{
        "scenario":"{path}","needed":32,"difficulty":{hard},"barbarians":{wild},"sides":[
        {{"civ":1,"won":11,"drawn":0,"of":12,"best":40}},{{"civ":2,"won":0,"drawn":0,"of":12,"best":24}}]}}]}}"#
    ));
    let mut c = named_as(&f, path);
    let side = |c: &Client| choice(c).preflight.civs[choice(c).civ].civ;
    assert_eq!(side(&c), 2);
    // On the card that seats it beside the person, whose seat has none of a computer's advantages.
    let level = crate::programs::level(hard);
    let there = "in your seat, without a computer's advantages, nobody has counted";
    let never = format!(
        "As a computer's side on {level}: 12 defeats in 12 games, best 24 of 32 points; {there}"
    );
    assert!(told(&c).contains(&never), "{}", told(&c));
    assert!(told(&c).contains("The standard AI (the original's) plays every side"));
    assert_front(&c, "the standard AI");
    c.action(Action::ScenarioCiv(0)).unwrap();
    let wins = format!("As a computer's side on {level}: 11 victories, 1 defeat in 12 games, best 40 of 32 points; {there}");
    assert!(told(&c).contains(&wins));
    button(&mut c, "Difficulty: ");
    assert!(
        told(&c).contains(&wins),
        "the level of the count, whatever is chosen"
    );
    // Day and build stand with the whole count alone.
    assert!(!told(&c).contains("abc1234") && !told(&c).contains("1 May"));
    button(&mut c, "The standard AI's games");
    let page = texts_of(&c).join(" ");
    for there in [
        "abc1234",
        "1 May 2027",
        "Testers",
        "11",
        "32 points are a marginal victory",
        "A computer's side",
    ] {
        assert!(page.contains(there), "{there}: {page}");
    }
    super::start_box::assert_room(&c, "the standard AI's games");
    key(&mut c, "Escape");
    assert_eq!(choice(&c).page, Page::Front);

    // A side with a partner has its figure, and the others have the count.
    let scratch = tempfile::tempdir().unwrap();
    let Some(mut c) = box_of(scratch.path(), ROME) else {
        return;
    };
    crate::standard::made_up(&format!(
        r#"{{"build":"b","day":"d","against":"original-units-1","scenarios":[{{"scenario":"{ROME}","needed":55,
        "difficulty":5,"barbarians":3,"sides":[{{"civ":1,"won":1,"of":12}}]}}]}}"#
    ));
    assert!(!told(&c).contains("As a computer's side"));
    assert!(!told(&c).contains("decide for all"));
    button(&mut c, "Huns");
    // Eleven defeats of the West Romans, whose objectives decide.
    assert!(
        told(&c).contains("As a computer's side on Deity: 11 victories, 1 defeat in 12 games; ")
    );
    let who = "The objectives of the West Romans decide for all: their defeat is your victory.";
    assert!(told(&c).contains(who), "{}", told(&c));
    assert_front(&c, "Rome with the count");
}
