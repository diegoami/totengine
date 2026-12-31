//! A bot for each seat of a watched scenario, from the start box to the legend.
use super::super::seats::Choice;
use super::*;
use engine::lineup::LineUp;
use AiPolicy::{BuiltIn1, BuiltIn2, Character1, OriginalUnits1};

const FILE: &str = "FallRome/ROMFALL.scn";

fn start_box(saves: &Path) -> Option<Client> {
    start_box_of(FILE, saves)
}

fn start_box_of(file: &str, saves: &Path) -> Option<Client> {
    let home = std::env::var("CIVTOT_HOME").ok()?;
    if !Path::new(&home).join(file).is_file() {
        return None;
    }
    let mut c = seeded_client(home, saves.join("saves"));
    c.pick_scenario(file).unwrap();
    Some(c)
}

fn lineup(c: &Client) -> LineUp {
    match &c.modal {
        Some(Modal::ScenarioStart(choice)) => choice.lineup(),
        _ => panic!("no preflight: {}", c.status),
    }
}

fn shows(c: &Client, words: &str) -> bool {
    let draws = c.frame().draws;
    let mut texts = draws.iter().filter_map(|d| match d {
        Draw::Text { text, .. } => Some(text.as_str()),
        _ => None,
    });
    texts.any(|t| t.contains(words))
}

#[test]
fn each_civ_gets_its_own_bot_in_the_start_box() {
    let scratch = tempfile::tempdir().unwrap();
    let Some(mut c) = start_box(scratch.path()) else {
        return;
    };
    // The original's for all, until somebody changes it.
    assert_eq!(lineup(&c), OriginalUnits1.into());
    assert_no_overlaps(&c, "start box");
    button(&mut c, "Who plays whom");
    assert_no_overlaps(&c, "who plays whom");
    assert!(shows(&c, "Anglo-Saxons") && !shows(&c, "Begin"));
    c.action(Action::Seats(Choice::Civ(3))).unwrap();
    c.action(Action::Seats(Choice::Civ(7))).unwrap();
    let odd = LineUp::from(OriginalUnits1)
        .with(3, BuiltIn1)
        .with(7, BuiltIn1);
    assert_eq!(lineup(&c), odd);
    c.action(Action::Seats(Choice::Civ(7))).unwrap();
    assert_eq!(lineup(&c), odd.with(7, BuiltIn2));
    c.action(Action::Seats(Choice::Civ(7))).unwrap();
    assert_eq!(lineup(&c), LineUp::from(OriginalUnits1).with(3, BuiltIn1));

    // Back keeps it; the person's own opponents are one policy, and choosing them chooses for all.
    key(&mut c, "Escape");
    key(&mut c, "Escape");
    assert!(shows(&c, "Watch: each civ with its own bot"));
    assert!(shows(&c, "Begin"));
    button(&mut c, "Opponents: the original's AI");
    assert_eq!(lineup(&c), BuiltIn1.into());
    button(&mut c, "Opponents: built-in");
    assert_eq!(lineup(&c), OriginalUnits1.into());
    button(&mut c, "Who plays whom");
    button(&mut c, "All: ToTEngine's own AI");
    assert_eq!(lineup(&c), BuiltIn1.into());
    // A person who plays is not touched by any of this.
    let Some(Modal::ScenarioStart(choice)) = &c.modal else {
        panic!("{}", c.status);
    };
    assert_eq!(choice.policy, OriginalUnits1);
}

#[test]
fn a_mixed_game_is_watched_with_signs_in_the_legend() {
    let scratch = tempfile::tempdir().unwrap();
    let Some(mut c) = start_box(scratch.path()) else {
        return;
    };
    button(&mut c, "Who plays whom");
    c.action(Action::Seats(Choice::Civ(3))).unwrap();
    c.seed = "7".into();
    key(&mut c, "Enter");
    assert!(c.watching(), "{}", c.status);
    let bots = "● the original's AI · ○ ToTEngine's own AI";
    assert!(c.status.contains(bots) && c.status.contains("seed 7"));
    assert!(shows(&c, bots));
    let session = &c.loaded.as_ref().unwrap().session;
    let odd = LineUp::from(OriginalUnits1).with(3, BuiltIn1);
    assert_eq!(session.lineup(), Some(odd));
    let signs = |c: &Client, sign: &str| {
        let draws = c.frame().draws;
        let is = |d: &&Draw| matches!(d, Draw::Text { text, .. } if text == sign);
        draws.iter().filter(is).count()
    };
    assert_eq!((signs(&c, "●"), signs(&c, "○")), (6, 1));

    // One bot for all: no signs.
    c.pick_scenario(FILE).unwrap();
    c.action(Action::WatchScenario).unwrap();
    assert!(c.status.contains("the original's AI plays every civ"));
    assert_eq!((signs(&c, "●"), signs(&c, "○")), (0, 0));
}

/// A save is the original's AI's to go on with from one seat only: another seat has no page, and loses the choices.
#[test]
fn a_seat_without_the_originals_ai_has_no_page() {
    let scratch = tempfile::tempdir().unwrap();
    let Some(mut c) = start_box(scratch.path()) else {
        return;
    };
    let save = "Scenario/FallRome/429dec.sav";
    if !Path::new(&c.home).join(save).is_file() {
        return;
    }
    c.pick_scenario(save).unwrap();
    c.action(Action::Seats(Choice::Civ(3))).unwrap();
    assert!(lineup(&c).alike().is_none());
    c.action(Action::ScenarioCiv(1)).unwrap();
    assert_eq!(lineup(&c), BuiltIn1.into());
    assert!(!shows(&c, "Who plays whom"));
    c.action(Action::Seats(Choice::Open)).unwrap();
    assert!(shows(&c, "Begin"));
}

/// The same page for a new world, from the setup screen; the open demo has it too.
#[test]
fn a_new_world_is_watched_with_a_bot_for_each_seat() {
    let f = Fixture::new();
    let mut c = f.client();
    (c.civs, c.size, c.seed) = (4, 2, "5".into());
    assert_no_overlaps(&c, "setup");
    button(&mut c, "Who plays whom when watched");
    assert_no_overlaps(&c, "who plays whom");
    assert!(shows(&c, "Civilization 4") && !shows(&c, "Civilization 5"));
    // It begins with the opponents chosen on the screen.
    assert_eq!(c.world_lineup(), BuiltIn1.into());
    c.action(Action::Seats(Choice::Civ(2))).unwrap();
    key(&mut c, "Escape");
    assert!(c.modal.is_none() && c.loaded.is_none());
    assert!(shows(&c, "Watch: each civ with its own bot"));
    // Choosing the opponents chooses for all again.
    button(&mut c, "Opponents: ");
    assert_eq!(c.world_lineup(), OriginalUnits1.into());
    button(&mut c, "Who plays whom when watched");
    c.action(Action::Seats(Choice::Civ(3))).unwrap();
    // A seat beyond the civs there will be does not make it a mixed game.
    c.action(Action::Seats(Choice::Civ(7))).unwrap();
    let odd = LineUp::from(OriginalUnits1).with(3, BuiltIn1);
    assert_eq!(c.world_lineup(), odd);
    key(&mut c, "Enter");
    assert!(c.watching() && c.modal.is_none(), "{}", c.status);
    let bots = "● the original's AI · ○ ToTEngine's own AI";
    assert!(c.status.contains(bots) && c.status.contains("seed 5"));
    assert_eq!(c.loaded.as_ref().unwrap().session.lineup(), Some(odd));
    // For one game only.
    assert!(c.world_seats.is_none());
}

/// A character is offered where a sheet has one, under its own name and sign, and nowhere else. The first
/// is West Rome's.
#[test]
fn a_character_is_a_bot_of_its_own() {
    let scratch = tempfile::tempdir().unwrap();
    let Some(mut c) = start_box(scratch.path()) else {
        return;
    };
    let characters: u8 = 1 << 1;
    match &c.modal {
        Some(Modal::ScenarioStart(choice)) => assert_eq!(choice.characters, characters),
        _ => panic!("{}", c.status),
    }
    let has = |civ: u8| characters >> civ & 1 != 0;
    let with = (1..8).find(|&civ| has(civ)).unwrap();
    // The original's AI plays them all until somebody chooses a character.
    assert_eq!(lineup(&c), OriginalUnits1.into());
    button(&mut c, "Who plays whom");
    assert_no_overlaps(&c, "who plays whom, with characters");
    assert!(shows(&c, "It is not the original's AI."));
    assert!(shows(&c, "the original's AI, and a plan of ours"));
    for civ in 1..8 {
        let round: &[AiPolicy] = match has(civ) {
            true => &[Character1, BuiltIn1, BuiltIn2, OriginalUnits1],
            false => &[BuiltIn1, BuiltIn2, OriginalUnits1],
        };
        for bot in round {
            c.action(Action::Seats(Choice::Civ(civ))).unwrap();
            assert_eq!(lineup(&c).of(civ), *bot, "civ {civ}");
        }
    }
    button(&mut c, "◊ All characters");
    for civ in 1..8 {
        let bot = if has(civ) { Character1 } else { OriginalUnits1 };
        assert_eq!(lineup(&c).of(civ), bot);
    }
    assert!(shows(&c, "◊ West Romans, our character"));
    // One of them, watched.
    button(&mut c, "All: the original's AI");
    c.action(Action::Seats(Choice::Civ(with))).unwrap();
    c.seed = "7".into();
    key(&mut c, "Enter");
    assert!(c.watching(), "{}", c.status);
    let bots = "● the original's AI · ◊ a ToTEngine character";
    assert!(c.status.contains(bots) && shows(&c, bots), "{}", c.status);
    let odd = LineUp::from(OriginalUnits1).with(with, Character1);
    assert_eq!(c.loaded.as_ref().unwrap().session.lineup(), Some(odd));
}

/// A scenario without a sheet of ours has no such bot.
#[test]
fn no_character_without_a_sheet() {
    let scratch = tempfile::tempdir().unwrap();
    let Some(mut c) = start_box_of("Scenario/ToT_Constantine/Const.scn", scratch.path()) else {
        return;
    };
    button(&mut c, "Who plays whom");
    assert!(!shows(&c, "character"));
    c.action(Action::Seats(Choice::Characters)).unwrap();
    assert_eq!(lineup(&c), OriginalUnits1.into());
}

/// Hannibal has one, for the Carthaginians alone: ToTEngine's own army with the author's plan.
#[test]
fn hannibal_has_a_character() {
    let scratch = tempfile::tempdir().unwrap();
    let Some(mut c) = start_box_of("Scenario/Hannibal/Hannibal.scn", scratch.path()) else {
        return;
    };
    button(&mut c, "Who plays whom");
    assert_no_overlaps(&c, "who plays whom in Hannibal");
    assert!(shows(&c, "ToTEngine's own army with the plan of the"));
    assert!(shows(&c, "It is not the original's AI."));
    assert!(!shows(&c, "a plan of ours"));
    button(&mut c, "◊ All characters");
    assert!(shows(&c, "◊ Carthaginians, our character"));
    assert_eq!(lineup(&c), LineUp::from(OriginalUnits1).with(6, Character1));
}
