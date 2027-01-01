//! A bot for each seat of a scenario, watched or played, from the start box to the legend.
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

fn own_civ(c: &Client) -> u8 {
    match &c.modal {
        Some(Modal::ScenarioStart(choice)) => choice.own_civ(),
        _ => panic!("no preflight: {}", c.status),
    }
}

/// Chooses to play this civ.
fn play_as(c: &mut Client, civ: u8) {
    let at = match &c.modal {
        Some(Modal::ScenarioStart(choice)) => {
            choice.preflight.civs.iter().position(|s| s.civ == civ)
        }
        _ => None,
    };
    c.action(Action::ScenarioCiv(at.unwrap())).unwrap();
}

fn shows(c: &Client, words: &str) -> bool {
    let draws = c.frame().draws;
    let texts = draws.iter().filter_map(|d| match d {
        Draw::Text { text, .. } => Some(text.as_str()),
        _ => None,
    });
    // A sentence may run over several lines.
    let texts: Vec<&str> = texts.collect();
    texts.join(" ").contains(words)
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
    assert!(shows(&c, "Anglo-Saxons") && !shows(&c, "Play alone"));
    c.action(Action::Seats(Choice::Civ(3))).unwrap();
    c.action(Action::Seats(Choice::Civ(7))).unwrap();
    let odd = LineUp::from(OriginalUnits1)
        .with(3, BuiltIn1)
        .with(7, BuiltIn1);
    assert_eq!(lineup(&c), odd);
    // The person's own place says so.
    assert!(shows(&c, "you") && shows(&c, "Done [Enter]") && !shows(&c, "Watch [Enter]"));
    c.action(Action::Seats(Choice::Civ(7))).unwrap();
    assert_eq!(lineup(&c), odd.with(7, BuiltIn2));
    c.action(Action::Seats(Choice::Civ(7))).unwrap();
    assert_eq!(lineup(&c), LineUp::from(OriginalUnits1).with(3, BuiltIn1));

    // Back keeps it, for playing and watching alike, and the first page names them.
    key(&mut c, "Enter");
    assert!(shows(&c, "Watch each side with its own AI"));
    assert!(shows(&c, "Play alone") && shows(&c, "Opponents Each its own AI"));
    assert!(shows(
        &c,
        "Against you: the original's AI; but Francs: ToTEngine's own AI."
    ));
    assert_no_overlaps(&c, "the first page with a mixture");
    // The opponents' button goes from a mixture to one for all, and then to the other.
    button(&mut c, "Opponents: each its own AI");
    assert_eq!(lineup(&c), OriginalUnits1.into());
    button(&mut c, "Opponents: the original's AI");
    assert_eq!(lineup(&c), BuiltIn1.into());
    button(&mut c, "Opponents: built-in");
    assert_eq!(lineup(&c), OriginalUnits1.into());
    button(&mut c, "Who plays whom");
    button(&mut c, "All: ToTEngine's own AI");
    assert_eq!(lineup(&c), BuiltIn1.into());
    // It is the same for the person who plays.
    let Some(Modal::ScenarioStart(choice)) = &c.modal else {
        panic!("{}", c.status);
    };
    assert_eq!(choice.policy, BuiltIn1);
    assert_eq!(choice.against(), BuiltIn1.into());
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
    c.action(Action::WatchScenario).unwrap();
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
    assert_eq!(lineup(&c), odd, "kept for this scenario");
    c.action(Action::Opponents).unwrap();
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
    c.start_box_page(brief::Page::Options);
    assert!(!c
        .buttons()
        .iter()
        .any(|b| b.label.contains("Who plays whom")));
    assert!(shows(
        &c,
        "Who plays whom cannot be chosen: only ToTEngine's own AI"
    ));
    c.start_box_page(brief::Page::Front);
    c.action(Action::Seats(Choice::Open)).unwrap();
    assert!(shows(&c, "Play alone"));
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
    // Nobody plays the person's own civ, so its character is not offered.
    let own = own_civ(&c);
    if has(own) {
        assert!(!shows(&c, "character"));
        c.action(Action::Seats(Choice::Characters)).unwrap();
        assert_eq!(lineup(&c), OriginalUnits1.into());
    }
    c.action(Action::Seats(Choice::Civ(own))).unwrap();
    assert!(shows(&c, "Watch [Enter]") && !shows(&c, "Done [Enter]"));
    assert_no_overlaps(&c, "who plays whom, with characters");
    assert!(shows(&c, "It is not the original's AI."));
    assert!(shows(&c, "the original's AI, and a plan of ours"));
    for civ in 1..8 {
        let round: &[AiPolicy] = match has(civ) {
            true => &[Character1, BuiltIn1, BuiltIn2, OriginalUnits1],
            false => &[BuiltIn1, BuiltIn2, OriginalUnits1],
        };
        for bot in round {
            // After the last of them the place is the person's again.
            if civ == own && *bot == OriginalUnits1 {
                c.action(Action::Seats(Choice::Civ(civ))).unwrap();
                assert!(shows(&c, "you"));
            }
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
    // The Carthaginians are whom one plays first, and have no character then.
    assert_eq!(own_civ(&c), 6);
    assert!(!shows(&c, "character"));
    c.action(Action::Seats(Choice::Civ(6))).unwrap();
    assert_no_overlaps(&c, "who plays whom in Hannibal");
    assert!(shows(&c, "ToTEngine's own army with the plan of the"));
    assert!(shows(&c, "It is not the original's AI."));
    assert!(!shows(&c, "a plan of ours"));
    button(&mut c, "◊ All characters");
    assert!(shows(&c, "◊ Carthaginians, our character"));
    assert_eq!(lineup(&c), LineUp::from(OriginalUnits1).with(6, Character1));
}

fn session(c: &Client) -> &HumanSession {
    &c.loaded.as_ref().unwrap().session
}

/// Rome against Carthage's character: chosen, begun, told of, saved, loaded, and there again the next time.
#[test]
fn a_person_plays_against_a_character() {
    let scratch = tempfile::tempdir().unwrap();
    let hannibal = "Scenario/Hannibal/Hannibal.scn";
    let Some(mut c) = start_box_of(hannibal, scratch.path()) else {
        return;
    };
    play_as(&mut c, 1);
    button(&mut c, "Who plays whom");
    button(&mut c, "◊ All characters");
    assert!(shows(&c, "◊ Carthaginians, our character") && shows(&c, "you"));
    assert_no_overlaps(&c, "who plays against Rome");
    key(&mut c, "Enter");
    let against = "Against you: the original's AI; but Carthaginians: a ToTEngine character.";
    assert!(shows(&c, against));
    key(&mut c, "Enter");
    assert!(c.loaded.is_some() && !c.watching(), "{}", c.status);
    assert!(
        c.status
            .contains("against ● the original's AI · ◊ a ToTEngine character"),
        "{}",
        c.status
    );
    let odd = LineUp::from(OriginalUnits1).with(6, Character1);
    assert_eq!(session(&c).seats(), odd);
    assert_eq!(session(&c).player_of(6), Some(Character1));
    let text = c.checkpoint().unwrap();
    let mark = session(&c).sheet_mark().unwrap();
    assert!(text.contains(&format!(
        "policy original-units-1,6=character-1 sheet {mark:016x}\n"
    )));
    assert_eq!(c.about_this_game().unwrap().opponents, odd.to_string());
    c.action(Action::Save).unwrap();
    c.save_game().unwrap();
    let name = c.last.as_ref().and_then(|l| l.save.clone()).unwrap();
    // Another program of the same saves.
    let mut later = seeded_client(c.home.clone(), scratch.path().join("saves"));
    later.load_game(&name).unwrap();
    assert_eq!(session(&later).seats(), odd);
    assert_eq!(later.checkpoint().unwrap(), text);
    later.pick_scenario(hannibal).unwrap();
    play_as(&mut later, 1);
    assert_eq!(lineup(&later), odd);
    // As Carthage its character is nobody's, and as Rome it is there again.
    play_as(&mut later, 6);
    assert_eq!(lineup(&later), OriginalUnits1.into());
    assert!(!shows(&later, "Against you"));
    play_as(&mut later, 1);
    assert_eq!(lineup(&later), odd);
    // The same for all is not kept, but forgets the mixture.
    button(&mut later, "Opponents: each its own AI");
    later.start_box_page(brief::Page::Front);
    later.action(Action::Accept).unwrap();
    assert_eq!(session(&later).seats(), OriginalUnits1.into());
    assert!(later.scenario_seats.is_empty());
}

/// The Foreign Minister says who plays whom he has met.
#[test]
fn the_minister_names_the_players() {
    let scratch = tempfile::tempdir().unwrap();
    let Some(mut c) = start_box(scratch.path()) else {
        return;
    };
    play_as(&mut c, 1);
    button(&mut c, "Who plays whom");
    c.action(Action::Seats(Choice::Civ(2))).unwrap();
    for _ in 0..2 {
        c.action(Action::Seats(Choice::Civ(5))).unwrap();
    }
    key(&mut c, "Enter");
    key(&mut c, "Enter");
    let odd = LineUp::from(OriginalUnits1)
        .with(2, BuiltIn1)
        .with(5, BuiltIn2);
    assert_eq!(session(&c).seats(), odd, "{}", c.status);
    let l = c.loaded.as_mut().unwrap();
    l.session.edit_world_for_tests(|w, _| {
        for civ in [2, 3, 5] {
            w.diplomacy[1][civ] |= 1;
            w.diplomacy[civ][1] |= 1;
        }
    });
    c.modal = None;
    c.open_minister();
    for words in [
        "○ ToTEngine's own AI",
        "● the original's AI",
        "□ ToTEngine's new AI",
    ] {
        assert!(shows(&c, words), "{words}");
    }
    // Only the original's receive anybody.
    assert!(shows(&c, "ToTEngine's own players receive no emissaries"));
    assert!(!shows(&c, "Against you"));
    // One for all is said once.
    c.pick_scenario(FILE).unwrap();
    c.action(Action::Opponents).unwrap();
    c.action(Action::Accept).unwrap();
    assert_eq!(session(&c).seats(), OriginalUnits1.into());
    c.modal = None;
    c.open_minister();
    assert!(shows(&c, "Against you: the original's AI."));
}

/// A line-up somebody has written into the file of choices is taken as far as the scenario has it.
#[test]
fn an_earlier_line_up_is_taken_as_far_as_it_goes() {
    let scratch = tempfile::tempdir().unwrap();
    let Some(mut c) = start_box(scratch.path()) else {
        return;
    };
    play_as(&mut c, 2);
    let Some(Modal::ScenarioStart(choice)) = &mut c.modal else {
        panic!("{}", c.status);
    };
    choice.take_seats(LineUp::from(Character1));
    assert_eq!(
        choice.against(),
        LineUp::from(OriginalUnits1).with(1, Character1)
    );
    // The person's own civ is none of the others.
    let others: Vec<u8> = choice.others().iter().map(|c| c.0).collect();
    assert_eq!(others, [1, 3, 4, 5, 6, 7]);
    // One for all is the button's.
    choice.take_seats(BuiltIn1.into());
    assert_eq!((choice.seats, choice.wants), (None, BuiltIn1));
    // As this side all are alike; as another they are not.
    choice.take_seats(LineUp::from(BuiltIn1).with(2, BuiltIn2));
    assert_eq!(choice.one_for_all(), Some(BuiltIn1));
    choice.civ = 0;
    assert_eq!(choice.one_for_all(), None);
    choice.take_seats(BuiltIn2.into());
    assert_eq!(choice.one_for_all(), Some(BuiltIn2));
    assert!(shows(&c, "Opponents ToTEngine's new AI"));
    let kept = |line: &str| vec![("a.scn".to_string(), line.to_string())];
    assert_eq!(storage::seats_of(&kept("nobody")), []);
    let one = LineUp::from(BuiltIn1);
    assert_eq!(
        storage::seats_of(&kept("builtin-1")),
        [("a.scn".to_string(), one)]
    );
    let many: Vec<_> = (0..80).flat_map(|_| kept("builtin-1")).collect();
    assert_eq!(storage::seats_of(&many).len(), storage::MOST_SEATS);
}

/// Every scenario of the installation has the page, or a sentence that says why it has none, with room for it.
#[test]
fn where_nobody_can_choose_it_says_why() {
    let Ok(home) = std::env::var("CIVTOT_HOME") else {
        return;
    };
    let scratch = tempfile::tempdir().unwrap();
    let mut said = 0;
    for path in crate::resources::list_scenarios(Path::new(&home)) {
        if !path.to_lowercase().ends_with(".scn") {
            continue;
        }
        let mut c = seeded_client(home.clone(), scratch.path().join("saves"));
        if c.pick_scenario(&path).is_err() {
            continue;
        }
        // On all its maps, and on the first alone.
        for _ in 0..2 {
            c.start_box_page(brief::Page::Options);
            let page = (c.buttons().iter()).any(|b| b.label.contains("Who plays whom"));
            let why = shows(&c, "Who plays whom cannot be chosen: ");
            assert_ne!(page, why, "{path}");
            assert_no_overlaps(&c, &path);
            if why {
                assert!(shows(&c, "can play against you here, for "), "{path}");
            }
            said += u32::from(why);
            if !c
                .buttons()
                .iter()
                .any(|b| matches!(b.action, Action::AllMaps))
            {
                break;
            }
            c.action(Action::AllMaps).unwrap();
        }
    }
    let midgard = Path::new(&home).join("Midgard/Midgard.SCN").is_file();
    assert!(said > 0 || !midgard);
}
