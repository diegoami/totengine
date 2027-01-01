//! Playing against the original's AI (row 9): the choice of the opponents, the emissary's questions and the news
//! of the other civs' moves.
use super::super::emissary::{DISPATCH_TITLE, OUR_WORDS};
use super::*;
use engine::human::{About, Deed, Dispatch, PactNews, Side, Work};

#[path = "../../../../engine/tests/pilot/mod.rs"]
mod pilot;

const LABEL: &str = "Opponents: the original's AI";
const ONE_MAP: &str = "Opponents: the original's AI";

fn policy(c: &Client) -> String {
    let text = c.checkpoint().unwrap();
    let line = text.lines().find(|l| l.starts_with("policy ")).unwrap();
    line.into()
}

pub(super) fn small(f: &Fixture, seed: &str) -> Client {
    let mut c = f.client();
    (c.civs, c.size, c.seed) = (4, 1, seed.into());
    button(&mut c, "Opponents: built-in");
    button(&mut c, "Start game");
    assert!(c.loaded.is_some(), "{}", c.status);
    c
}

/// End turns, taking the first of every choice, until an emissary asks. Each unit stays where it is.
fn until_asked(c: &mut Client, turns: usize) -> bool {
    for _ in 0..turns * 40 {
        match &c.modal {
            Some(Modal::Emissary { .. }) => return true,
            Some(Modal::Research) => research(c),
            Some(_) => key(c, "Enter"),
            None => match c.view().unwrap().phase {
                Phase::Opponents => input(c, Input::Tick),
                Phase::Human => key(c, "Ctrl+n"),
                _ => return false,
            },
        }
    }
    false
}

#[test]
fn the_original_ai_is_the_usual_opponent_and_another_is_chosen_for_one_game() {
    let f = Fixture::new();
    // As a player has it, without what these tests choose for themselves.
    let client = || {
        let mut c = Client::new(f.rules_root().to_str().unwrap().into(), f.saves());
        c.seed = "7".into();
        c
    };
    let mut c = client();
    button(&mut c, "Options");
    assert!(has_text(&c, LABEL));
    assert_no_overlaps(&c, "setup");
    start(&mut c);
    assert_eq!(policy(&c), "policy original-units-1");

    let mut c = client();
    button(&mut c, LABEL);
    assert!(!has_text(&c, LABEL));
    button(&mut c, "Opponents: built-in");
    button(&mut c, LABEL);
    button(&mut c, "Start game");
    assert_eq!(policy(&c), "policy builtin-1");
    assert!(c.status.contains("ToTEngine's own AI"), "{}", c.status);
    // The next game of the same client and that of a new one begin with the original's AI again.
    assert_eq!(c.opponents, AiPolicy::OriginalUnits1);
    let mut c = client();
    button(&mut c, "Options");
    assert!(has_text(&c, LABEL));
}

/// How much of a round is played in one tick is a matter of the machine's speed, and none of the game's.
#[test]
fn a_round_in_small_pieces_is_the_same_round() {
    let f = Fixture::new();
    let round = |at_once| {
        let mut c = small(&f, "13");
        c.at_once = at_once;
        let (mut ticks, first) = (0, c.view().unwrap().observation.turn);
        while c.view().unwrap().observation.turn < first + 12 {
            match &c.modal {
                Some(Modal::Research) => research(&mut c),
                Some(_) => key(&mut c, "Enter"),
                None if c.view().unwrap().phase == Phase::Opponents => {
                    input(&mut c, Input::Tick);
                    ticks += 1;
                }
                None => key(&mut c, "Ctrl+n"),
            }
        }
        (c.checkpoint().unwrap(), ticks)
    };
    let (whole, few) = round(std::time::Duration::MAX);
    let (pieces, many) = round(std::time::Duration::ZERO);
    assert_eq!(whole, pieces);
    assert!(many > few, "{many} ticks and {few}");
}

#[test]
fn the_box_of_the_competition_offers_it_too() {
    let f = Fixture::new();
    let mut c = f.client();
    c.civs = 3;
    button(&mut c, "New game");
    let opponents = Action::Setting(crate::client::setup::Setting::Opponents);
    c.action(opponents).unwrap();
    assert!(has_text(&c, "ToTEngine's own AI is the easier one"));
    assert_no_overlaps(&c, "competition");
    // By the keyboard: the button after the box's own.
    for _ in 0..12 {
        let b = &c.buttons()[c.focus_button];
        if matches!(b.action, Action::Opponents) {
            break;
        }
        key(&mut c, "Tab");
    }
    key(&mut c, "Enter");
    assert!(has_text(&c, LABEL));
    for _ in 0..20 {
        if c.wizard.is_none() {
            break;
        }
        button(&mut c, "[Enter]");
    }
    assert_eq!(policy(&c), "policy original-units-1");
    assert_eq!(c.opponents, AiPolicy::OriginalUnits1);
}

/// On the page of a new game the original's AI plays unless another is chosen; that choice is kept, and "All as usual" ends it.
#[test]
fn a_choice_of_opponents_is_kept_with_the_page() {
    let f = Fixture::new();
    let client = || Client::new(f.rules_root().to_str().unwrap().into(), f.saves());
    let open = |c: &mut Client| {
        c.action(Action::NewGameBoxes).unwrap();
        c.wizard.as_ref().unwrap().opponents()
    };
    let mut c = client();
    assert_eq!(open(&mut c), AiPolicy::OriginalUnits1);
    c.action(Action::Opponents).unwrap();
    c.action(Action::Accept).unwrap();
    assert_eq!(policy(&c), "policy builtin-1");
    let mut c = client();
    assert_eq!(open(&mut c), AiPolicy::BuiltIn1);
    c.action(Action::UsualSettings).unwrap();
    let usual = c.wizard.as_ref().unwrap().opponents();
    assert_eq!(usual, AiPolicy::OriginalUnits1);
    c.action(Action::Accept).unwrap();
    assert_eq!(policy(&c), "policy original-units-1");
    assert_eq!(open(&mut client()), AiPolicy::OriginalUnits1);
}

#[test]
fn an_emissary_asks_and_the_game_goes_on_with_the_answer() {
    let f = Fixture::new();
    let mut c = small(&f, "5");
    assert!(until_asked(&mut c, 80), "{}", c.status);
    assert!(
        has_text(&c, "wishes to speak with you"),
        "{:?}",
        texts_of(&c)
    );
    assert!(has_text(&c, "Emissary"));
    assert_no_overlaps(&c, "emissary");
    // Saved with the question open, it opens with it.
    save_from_menu(&mut c);
    edit(&mut c, "asked");
    key(&mut c, "Enter");
    let saved = c.checkpoint().unwrap();
    assert!(
        matches!(c.modal, Some(Modal::Emissary { .. })),
        "{}",
        c.status
    );
    let mut again = f.client();
    button(&mut again, "Load");
    button(&mut again, "asked");
    if again.loaded.is_none() {
        key(&mut again, "Enter");
    }
    assert!(
        matches!(again.modal, Some(Modal::Emissary { .. })),
        "{}",
        again.status
    );
    assert_eq!(again.checkpoint().unwrap(), saved);
    // No by Esc, yes by its button.
    key(&mut again, "Escape");
    assert!(again.checkpoint().unwrap().contains(" no\n"));
    button(&mut c, "Yes, I will grant an audience.");
    assert!(c.checkpoint().unwrap().contains(" yes\n"));
    // He goes on, or the round does.
    while c.modal.is_none() && c.view().unwrap().phase == Phase::Opponents {
        input(&mut c, Input::Tick);
    }
    assert!(c.modal.is_some() || c.view().unwrap().phase == Phase::Human);
}

/// An exchange with a choice: the list of what the person may take, and the row chosen is the advance learnt.
#[test]
fn the_advance_of_an_exchange_is_taken_from_a_list() {
    let f = Fixture::new();
    let rules =
        tot_kit::parse_rules(&fs::read_to_string(f.rules_root().join("Rules.txt")).unwrap());
    let mut found = false;
    for seed in ["5", "6", "10", "20"] {
        let mut c = small(&f, seed);
        // Somebody plays the client's own game up to the choice.
        let session = &mut c.loaded.as_mut().unwrap().session;
        let mut pilot = pilot::Pilot::new(&rules, 1, |_, _| true);
        while !found && session.view().observation.turn < 220 {
            match session.phase() {
                Phase::Opponents => assert!(session.advance(64) > 0),
                Phase::Human => {
                    let asked = session.view().decision;
                    found = matches!(asked, Some(Decision::Emissary { key: "LEARN", .. }));
                    if !found {
                        pilot.step(session);
                    }
                }
                _ => break,
            }
        }
        if !found {
            continue;
        }
        c.required();
        let Some(Modal::Learn { items }) = &c.modal else {
            unreachable!()
        };
        let items = items.clone();
        assert!(items.len() > 1);
        assert_no_overlaps(&c, "learn");
        assert!(has_text(&c, "Choose an advance"));
        // It must be one: Esc leaves the list.
        key(&mut c, "Escape");
        assert!(matches!(c.modal, Some(Modal::Learn { .. })));
        let last = *items.last().unwrap();
        let knows = |c: &Client| {
            let known = c.view().unwrap().observation.techs;
            known[usize::from(last) / 8] >> (last % 8) & 1 != 0
        };
        assert!(!knows(&c));
        for _ in 1..items.len() {
            key(&mut c, "ArrowDown");
        }
        assert_eq!(c.choice, Some(i32::from(last)));
        key(&mut c, "Enter");
        assert!(!matches!(&c.modal, Some(Modal::Learn { items: now }) if *now == items));
        while !knows(&c) && c.view().unwrap().decision.is_some() {
            key(&mut c, "Escape");
        }
        assert!(knows(&c), "{}", c.status);
        break;
    }
    assert!(found);
}

pub(super) fn has_text(c: &Client, wanted: &str) -> bool {
    texts_of(c).iter().any(|t| t.contains(wanted))
}

/// Every box a talk may show, and whether it asks.
const BOXES: [(&str, bool); 155] = [
    ("INTRUDER", false),
    ("INTRUDERS", false),
    ("VIOLATOR", true),
    ("VIOLATORS", true),
    ("WITHDRAWN", false),
    ("WITHDRAWN1", false),
    ("SENATESCANDAL", false),
    ("VIOLATE", false),
    ("ADMIRECITY", false),
    ("NEARCITY", false),
    ("PLEASECITY", false),
    ("PLEASECITIES", false),
    ("TERMS", false),
    ("EMISSARY", true),
    ("TRIBUTE0", true),
    ("TRIBUTE1", true),
    ("TRIBUTE3", true),
    ("TRIBUTE8", true),
    ("GRANTCEASE", true),
    ("WALLCEASE", true),
    ("PROPOSECEASE", true),
    ("GIVECASH", true),
    ("PROPOSEPEACE", true),
    ("CASHFORPEACE", true),
    ("PROVOKE0", false),
    ("PROVOKE1", false),
    ("PROVOKE2", false),
    ("REJECT0", false),
    ("RID0", false),
    ("ACCURSEDWALL", false),
    ("ACCURSEDUN", false),
    ("CONTINUEWAR", false),
    ("NOPEACE", false),
    ("TREATY", false),
    ("CEASEFIRE", false),
    ("WORTHLESS", false),
    ("WALLOVERPEACE", false),
    ("WALLOVERCEASE", false),
    ("UNOVERPEACE", false),
    ("UNOVERCEASE", false),
    ("OVERRULEPEACE", false),
    ("OVERRULECEASE", false),
    ("SENATEPEACE", false),
    ("SENATECEASE", false),
    ("CONTINUEHAWKS", false),
    ("CONTINUEUN", false),
    ("CEASEEXPIRE", false),
    ("AMBASSADORS", false),
    ("WELCOME", false),
    ("ATTITUDE", false),
    ("ATTITUDEPEACE", false),
    ("NOTORIOUSBIG", false),
    ("YOURNUKES1", false),
    ("YOURNUKES2", false),
    ("EMISSARYFORCE", false),
    ("TRIBUTE9", true),
    ("TAKECIV0", true),
    ("TAKECIV1", true),
    ("TAKECIV2", true),
    ("TAKECIV8", true),
    ("TAKECIV9", true),
    ("OVERABARREL", true),
    ("EXCHANGE0", true),
    ("EXCHANGEOTHER", true),
    ("EXCHANGEPETTY", false),
    ("LEARN", true),
    ("LEARNED", false),
    ("CANCELTREATY0", true),
    ("CANCELTREATY1", true),
    ("CANCELTREATY2", true),
    ("BEGONE0", false),
    ("BEGONE1", false),
    ("CANCELALLIANCE0", false),
    ("ACTIVATEALLY", false),
    ("PROPOSEALLIANCE", true),
    ("PERHAPSSOLIDARITY", true),
    ("PERHAPSDIDNTPROVE", false),
    ("ALLIANCE", false),
    ("GIVECIV", true),
    ("GROVEL", true),
    ("WELCOMEALLY", false),
    ("ATTITUDEALLY", false),
    ("ALLYPLEA", false),
    ("ALLYBRAG", false),
    ("DEMANDHELP", true),
    ("HELPBONUS", true),
    ("DIDNTHELP", false),
    ("HELPME", true),
    ("HELPME2", true),
    ("HELPMEINSTEAD", true),
    ("HELPMEINSTEAD2", true),
    ("CRUSADE", true),
    ("JIHAD", true),
    ("WELCOMEPEACE", false),
    ("PERHAPSSECRET0", true),
    ("PERHAPSSECRET1", true),
    ("PERHAPSTHROWIN0", true),
    ("PERHAPSTHROWIN1", true),
    ("SELLTECH2", true),
    ("EXCHANGE1", true),
    ("SELLTECH", true),
    ("MERCENARY", true),
    ("ETERNALALLIES", true),
    ("CYBERCOP", true),
    ("HOWDY", false),
    ("HOWDYPEACE", false),
    ("HOWDYALLY", false),
    ("DOODY", false),
    ("DOODYALLY", false),
    ("OUTAHERE", false),
    ("OUTAHEREALLY", false),
    ("PATIENCE", false),
    ("PATIENCEALLY", false),
    ("PEACENOBETRAY", false),
    ("PEACENODISLIKE", false),
    ("PEACENOPATIENCE", false),
    ("PEACENOWINNING", false),
    ("ALLIANCENOBETRAY", false),
    ("ALLIANCENODISLIKE", false),
    ("ALLIANCENOPATIENCE", false),
    ("ALLIANCENOSMALL", false),
    ("ALLIANCENOTHANKS", false),
    ("ALLIANCENOWINNING", false),
    ("NOBETRAYWEAK", false),
    ("PERHAPSBYE", false),
    ("PERHAPSTHANKSANYWAY", false),
    ("APOLOGIZE", false),
    ("NOVIOLATORS", false),
    ("GIVEMORE", false),
    ("GIVEMOREALLY", false),
    ("GIVEMORECIV", false),
    ("EXCHANGEGIFT2", false),
    ("SYMPATHY", false),
    ("FEEBLE", false),
    ("FEEBLEALLY", false),
    ("TAUNTALLY", false),
    ("CANCELALLY", false),
    ("KNOWNO", false),
    ("WASTING", false),
    ("ACCEPT", false),
    ("MILITARYNONE", false),
    ("MILITARYNO", false),
    ("BREAKTHROUGH", false),
    ("NOCONTACT", false),
    ("ATWAR", false),
    ("HELLNOWEWONTGO", false),
    ("UNFORTUNATE", false),
    ("MERCDECLARE", false),
    ("MERCBETRAY", false),
    ("MERCBETRAYALLY", false),
    ("NOEXCHANGEMAD", false),
    ("NOEXCHANGEMEDIUM", false),
    ("NOEXCHANGENOW", false),
    ("NOEXCHANGEWONDER", false),
    ("EXCHANGEGIFT", false),
];

/// A civ of the game with a name, not the person's.
fn other(c: &Client) -> u8 {
    let s = &c.loaded.as_ref().unwrap().session;
    let own = s.view().observation.civ;
    let named = |k: &u8| *k != own && !s.names_of(*k).plural.starts_with("Civilization");
    (1..8).find(named).unwrap_or(if own == 2 { 1 } else { 2 })
}

fn check_boxes(c: &Client, native: bool) {
    let civ = other(c);
    let about = About {
        civ: Some(civ),
        advance: Some(1),
        offered: Some(2),
        rows: About::list(&[1, 2]),
        ..About::default()
    };
    for (key, asks) in BOXES {
        let w = c.words(civ, key, 150, about);
        let all = [
            w.text.join(" "),
            w.yes.clone(),
            w.no.clone(),
            w.title.clone(),
        ]
        .join("|");
        assert!(!w.text.join("").is_empty() && !w.title.is_empty(), "{key}");
        assert!(
            !all.contains('%') && !all.contains("from of") && !all.contains("the Civ"),
            "{key}: {all}"
        );
        assert_eq!(!w.yes.is_empty() && !w.no.is_empty(), asks, "{key}: {all}");
        if key.starts_with("TRIBUTE") {
            assert!(w.yes.contains("150"), "{key}: {all}");
        }
        if native && !OUR_WORDS.contains(&key) {
            let file = c.game_box(key).unwrap_or_else(|| panic!("no @{key}"));
            assert_eq!(file.options.len(), if asks { 2 } else { 0 }, "{key}");
        }
    }
    let yes = |key| c.words(civ, key, 150, about).yes;
    if native {
        // Which row says yes differs from box to box (read in the original's code).
        assert!(
            yes("PROPOSEPEACE").starts_with("\"Yes"),
            "{}",
            yes("PROPOSEPEACE")
        );
        assert!(yes("WALLCEASE").contains("accept") && yes("GRANTCEASE").contains("accept"));
        assert_eq!(yes("GIVECASH"), "Sign cease fire");
        assert_eq!(yes("CASHFORPEACE"), "Sign peace treaty");
        assert!(yes("EMISSARY").contains("grant an audience"));
        assert!(yes("PROPOSEALLIANCE").starts_with("\"Yes"));
        assert!(yes("DEMANDHELP").starts_with("\"Yes"));
        assert!(yes("EXCHANGE0").contains("exchange knowledge"));
        assert_eq!(yes("GROVEL"), "Sign cease fire");
    }
}

/// The demand that the troops leave: Esc is no answer, for a no is a war; and a lone envoy may be sent home, attacked or left.
#[test]
fn a_war_is_not_declared_with_escape() {
    let f = Fixture::new();
    let mut c = small(&f, "5");
    let civ = other(&c);
    if matches!(c.modal, Some(Modal::Research)) {
        research(&mut c);
    }
    let unit = c.view().unwrap().units[0];
    founding(&mut c);
    let session = &c.loaded.as_ref().unwrap().session;
    let city = (0..40).find(|&k| session.city_place(k).is_some());
    let city = city.expect("a city");
    let at = session.city_place(city).unwrap();
    let about = About {
        city: Some(city as u16),
        ..About::default()
    };
    c.pan = (-9000., -9000.);
    c.open_emissary(7, civ, "VIOLATOR", 0, about);
    // The map shows the city, and the box does not lie on it.
    let (x, y) = engine::several_maps::split(at).1;
    let (x, y) = (
        c.pan.0 + f64::from(x) * 32. * c.zoom,
        c.pan.1 + f64::from(y) * 16. * c.zoom,
    );
    let (left, top, wide, high) = c.asked_rect().unwrap();
    assert!(c.in_sight(x, y), "{x} {y}");
    assert!(!((left..left + wide).contains(&x) && (top..top + high).contains(&y)));
    // The Game menu, with which one saves before the answer, opens with the mouse too.
    let game = c
        .buttons()
        .into_iter()
        .find(|b| matches!(b.action, Action::Menu(0)));
    let game = game.unwrap();
    for open in [Some(0), None] {
        input(
            &mut c,
            Input::Click {
                x: game.x + 5.,
                y: game.y + 5.,
            },
        );
        assert_eq!(c.menu, open);
    }
    let labels = |c: &Client| -> Vec<String> { c.buttons().into_iter().map(|b| b.label).collect() };
    let shown = labels(&c);
    let at = |word: &str| shown.iter().position(|l| l.contains(word));
    assert!(at("Withdraw").unwrap() < at("War").unwrap(), "{shown:?}");
    assert!(has_text(&c, "If you withdraw them"));
    assert!(!c.waits_first().contains("Esc"));
    key(&mut c, "Escape");
    assert!(matches!(c.modal, Some(Modal::Emissary { war: true, .. })));
    assert!(c.status.contains("it is war"), "{}", c.status);

    c.modal = Some(Modal::Envoy {
        unit,
        to: (1, 1),
        question: ending::Question {
            title: "Diplomat".into(),
            text: Vec::new(),
            no: "Leave it.".into(),
            yes: "Send it home.".into(),
        },
        attack: "Attack it. (Incident)".into(),
    });
    let shown = labels(&c);
    for wanted in ["Send it home.", "Attack it. (Incident)", "Leave it."] {
        assert!(shown.iter().any(|l| l == wanted), "{shown:?}");
    }
    assert_no_overlaps(&c, "envoy");
    key(&mut c, "Escape");
    assert!(c.modal.is_none());
    c.status = engine::player::OrderResult::EnvoySentHome.to_string();
    assert_eq!(c.feedback(), "Their envoy is sent home.");
}

#[test]
fn every_box_has_words_without_an_installations_texts() {
    let f = Fixture::new();
    let c = small(&f, "5");
    check_boxes(&c, false);
}

#[test]
fn every_box_has_the_installations_words() {
    let Ok(home) = std::env::var("CIVTOT_HOME") else {
        eprintln!("skipping: CIVTOT_HOME unset");
        return;
    };
    let scratch = tempfile::tempdir().unwrap();
    let mut c = seeded_client(home, scratch.path().join("saves"));
    button(&mut c, "New game");
    for _ in 0..20 {
        if c.wizard.is_some() {
            key(&mut c, "Enter");
        }
    }
    assert!(c.loaded.is_some(), "{}", c.status);
    check_boxes(&c, true);
    let w = c.words(other(&c), "EMISSARY", 0, About::default());
    let names = c.loaded.as_ref().unwrap().session.names_of(other(&c));
    let said = w.text.join(" ");
    assert!(
        said.contains(&format!("from {} of the {}", names.leader, names.plural)),
        "{said}"
    );
}

/// Every kind of news has words, filled in, and those a player needs to know what happened to them.
fn check_news(c: &Client, native: bool) {
    let v = c.view().unwrap();
    let (me, civ) = (v.observation.civ, other(c));
    let third = (1..8).find(|&k| k != me && k != civ).unwrap();
    let session = &c.loaded.as_ref().unwrap().session;
    let (own, them) = (session.names_of(me), session.names_of(civ));
    let sparta = || String::from("Sparta");
    let wonder = |work, city| Dispatch::Wonder {
        civ,
        wonder: 3,
        work,
        city,
    };
    let (library, own_unit) = (c.item_name(-43), c.item_name(2));
    let mut news = vec![
        (
            Dispatch::Revolt {
                civ,
                city: sparta(),
            },
            vec!["Sparta", &own.plural, &them.adjective],
        ),
        (
            Dispatch::Embassy {
                civ,
                city: sparta(),
            },
            vec!["Sparta", &them.plural, "embassy"],
        ),
        (
            Dispatch::Investigated {
                civ,
                city: sparta(),
            },
            vec!["Sparta", &them.plural],
        ),
        (
            Dispatch::NukeStopped {
                civ,
                city: sparta(),
            },
            vec!["Sparta", &them.plural, "nuclear"],
        ),
        (
            Dispatch::WonderLost { civ, wonder: 3 },
            vec![&library, "lost"],
        ),
        (
            Dispatch::Partisans { city: sparta() },
            vec!["Sparta", "artisans"],
        ),
        (
            Dispatch::EnvoyExpelled {
                civ,
                kind: 46,
                at: (60, 40),
            },
            vec![&them.plural],
        ),
        (
            Dispatch::Gone {
                town: Some(sparta()),
                at: (60, 40),
                lost: vec![2],
            },
            vec!["Sparta", "Lost with", &own_unit],
        ),
        (
            Dispatch::Gone {
                town: None,
                at: (60, 40),
                lost: vec![2],
            },
            vec!["no longer", &own_unit],
        ),
        (
            Dispatch::Pillaged { civ, at: (60, 40) },
            vec![&them.adjective, "pillage"],
        ),
        (
            Dispatch::TradeEnded {
                city: sparta(),
                with: "Argos".into(),
            },
            vec!["Sparta", "Argos"],
        ),
        (wonder(Work::Begun, None), vec![&them.plural, &library]),
        (wonder(Work::GivenUp, None), vec![&them.plural, &library]),
        (
            wonder(Work::Built, Some(sparta())),
            vec!["Sparta", &them.adjective, &library],
        ),
        (
            Dispatch::CapitalMoved {
                civ,
                city: sparta(),
            },
            vec!["Sparta", &them.adjective],
        ),
        (
            Dispatch::CivDestroyed { civ, by: None },
            vec![&them.adjective],
        ),
        (
            Dispatch::CivDestroyed {
                civ: third,
                by: Some(civ),
            },
            vec![&them.plural, "destroyed"],
        ),
        (
            Dispatch::CivilWar { civ, rebels: third },
            vec![&them.adjective],
        ),
    ];
    let (gardens, advance) = (c.item_name(-41), c.tech_name(5));
    news.push((
        wonder(Work::ChangedFrom(1), None),
        vec![&them.plural, &gardens, &library],
    ));
    news.push((
        Dispatch::AdvanceTaken { civ, advance: 5 },
        vec![&them.plural, &advance],
    ));
    for side in [Side::AllyWon, Side::AllyLost, Side::Others] {
        let taken = Dispatch::CityTaken {
            civ,
            from: third,
            city: sparta(),
            side,
        };
        news.push((taken, vec!["Sparta", &them.plural]));
    }
    for pact in [
        PactNews::Peace,
        PactNews::Alliance,
        PactNews::War,
        PactNews::PeaceBroken,
        PactNews::AllianceEnded,
        PactNews::WarOver,
    ] {
        news.push((
            Dispatch::Pact {
                civ,
                other: third,
                pact,
            },
            vec![&them.plural],
        ));
    }
    let mut sections = std::collections::BTreeSet::new();
    for (n, wanted) in &news {
        let (who, text) = c.dispatch_text(&v, n);
        assert_eq!(who, None);
        assert!(!text.contains(['%', '^', '\n']), "{text}");
        for word in wanted {
            assert!(text.contains(word), "{text}\n{word}");
        }
        let section = crate::tidings::section(n);
        let again = matches!(
            n,
            Dispatch::CivDestroyed { by: None, .. } | Dispatch::Gone { town: None, .. }
        );
        assert!(again || sections.insert(section), "{section}");
        // The installation has a box for each but these.
        let known = c.game_box(section).is_some_and(|b| !b.text.is_empty());
        let ours = ["GONE", "PILLAGED", "TRADEENDED"].contains(&section);
        assert_eq!(known, native && !ours, "{section}");
    }
}

#[test]
fn every_kind_of_news_has_words() {
    let f = Fixture::new();
    check_news(&small(&f, "5"), false);
}

#[test]
fn every_kind_of_news_has_the_installations_words() {
    let Ok(home) = std::env::var("CIVTOT_HOME") else {
        eprintln!("skipping: CIVTOT_HOME unset");
        return;
    };
    let scratch = tempfile::tempdir().unwrap();
    let mut c = seeded_client(home, scratch.path().join("saves"));
    button(&mut c, "New game");
    for _ in 0..20 {
        if c.wizard.is_some() {
            key(&mut c, "Enter");
        }
    }
    check_news(&c, true);
}

#[test]
fn the_news_names_attacks_captures_and_broken_treaties() {
    let f = Fixture::new();
    let mut c = small(&f, "5");
    ready(&mut c);
    research(&mut c);
    founding(&mut c);
    let v = c.view().unwrap();
    let home = v.observation.cities.iter().find(|h| h.owner == 1).unwrap();
    let (at, civ) = ((home.x, home.y), 2);
    let news = [
        Dispatch::SneakAttack {
            civ,
            broke_cease_fire: true,
        },
        Dispatch::Attacked {
            civ,
            kind: Some(2),
            at,
            lost: vec![1, 1],
            won: true,
        },
        Dispatch::Attacked {
            civ,
            kind: Some(2),
            at,
            lost: vec![],
            won: false,
        },
        Dispatch::Attacked {
            civ: 0,
            kind: None,
            at: (at.0 + 20, at.1),
            lost: vec![1],
            won: true,
        },
        Dispatch::CityLost {
            civ,
            name: "Sparta".into(),
            at,
            gold: 12,
            razed: false,
        },
        Dispatch::CityLost {
            civ: 0,
            name: "Argos".into(),
            at,
            gold: 0,
            razed: true,
        },
        Dispatch::Mission {
            civ,
            city: "Athena".into(),
            deed: Deed::Stole { advance: 1 },
        },
        Dispatch::Bribed { civ, kind: 2, at },
        Dispatch::Spoke {
            civ,
            key: "RID0",
            gold: 0,
            about: About::default(),
        },
        Dispatch::Spoke {
            civ,
            key: "CEASEEXPIRE",
            gold: 0,
            about: About::default(),
        },
    ];
    let mut told = v.clone();
    told.dispatch_serial = c.dispatch_seen + news.len() as u64;
    told.dispatches = news.to_vec();
    c.hear_dispatches(&told);
    let lines: Vec<String> = c.dispatches.iter().map(|(_, t)| t.clone()).collect();
    for (line, wanted) in lines.iter().zip([
        "have broken the cease-fire!",
        "attacked in Athena. We lost: ",
        "attacked in Athena and lost.",
        "Barbarians attacked at (",
        "capture Sparta. 12 gold pieces plundered.",
        "Barbarians destroy Argos.",
        " stole ",
        " bribed by ",
        "This is war!",
        "Our cease-fire with ",
    ]) {
        assert!(line.contains(wanted), "{line}\n{wanted}");
    }
    assert!(lines[8].contains("Emissary: ") && !lines[9].contains("Emissary"));
    // One look tells it once: the log has each line, the box closes for good.
    c.hear_dispatches(&told);
    assert_eq!(c.dispatches.len(), news.len());
    c.open_dispatches(&v);
    assert!(matches!(c.modal, Some(Modal::Notice { title, .. }) if title == DISPATCH_TITLE));
    assert!(has_text(&c, "capture Sparta"));
    assert!(c.dispatches.is_empty());
    assert!(c
        .notice_log
        .iter()
        .any(|(_, l)| l.contains("capture Sparta")));
}

/// A scenario's preflight offers the original's AI where it can play, chosen by a click and never beforehand;
/// where it cannot, there is no button and the reason stands among the gaps.
#[test]
fn a_scenario_offers_the_original_ai_only_where_it_can_play() {
    let Some(home) = std::env::var_os("CIVTOT_HOME").map(std::path::PathBuf::from) else {
        return;
    };
    let f = Fixture::new();
    let client = || Client::new(home.display().to_string(), f.0.join("scenario-saves"));
    let offered = |c: &mut Client| {
        c.start_box_page(brief::Page::Options);
        let is = |b: &Button| matches!(b.action, Action::Opponents);
        let offered = c.buttons().iter().any(is);
        // Who plays now is named with what is different.
        c.start_box_page(brief::Page::Different(0));
        offered
    };
    // On all the maps it plays, by itself; not on the first alone.
    for path in ["Midgard/Midgard.SCN", "Scenario/china/Warring States.scn"] {
        if home.join(path).is_file() {
            let mut c = client();
            c.pick_scenario(path).unwrap();
            assert!(
                offered(&mut c) && has_text(&c, "opponents: original-units-1"),
                "{path}"
            );
            assert_no_overlaps(&c, "preflight of several maps");
        }
    }
    for path in ["Midgard/Midgard.SCN", "Scenario/Hannibal/Ha_Auto.SAV"] {
        if !home.join(path).is_file() {
            continue;
        }
        let mut c = client();
        c.pick_scenario(path).unwrap();
        if path.starts_with("Midgard") {
            c.action(Action::AllMaps).unwrap();
        }
        assert!(!offered(&mut c), "{path}");
        let said = has_text(&c, "the original's cannot play here");
        assert!(said, "{path}");
        c.action(Action::Opponents).unwrap();
        let Some(Modal::ScenarioStart(choice)) = &c.modal else {
            panic!("preflight");
        };
        assert_ne!(choice.policy, AiPolicy::OriginalUnits1, "{path}");
    }
    // Four road steps to a move are no obstacle.
    let path = "Scenario/ToT_AE-1200BC/ae-1200b.scn";
    if home.join(path).is_file() {
        let mut c = client();
        c.pick_scenario(path).unwrap();
        assert!(offered(&mut c), "{path}");
    }
    // A save goes on in its round, for the player who made it and nobody else.
    let path = "Scenario/FallRome/429dec.sav";
    if home.join(path).is_file() {
        let mut c = client();
        c.pick_scenario(path).unwrap();
        assert!(offered(&mut c), "{path}");
        c.action(Action::Opponents).unwrap();
        c.action(Action::ScenarioCiv(1)).unwrap();
        assert!(!offered(&mut c) && has_text(&c, "opponents: builtin-1"));
        // Back at a seat where it can play, what was chosen holds again.
        c.action(Action::ScenarioCiv(0)).unwrap();
        button(&mut c, "Play alone");
        assert_eq!(policy(&c), "policy original-units-1", "{}", c.status);
    }
    let path = "Scenario/Hannibal/Hannibal.scn";
    if !home.join(path).is_file() {
        return;
    }
    let mut c = client();
    c.pick_scenario(path).unwrap();
    assert!(offered(&mut c) && has_text(&c, "opponents: original-units-1"));
    assert_no_overlaps(&c, "preflight");
    button(&mut c, "Opponents: the original's AI");
    assert!(has_text(&c, "Opponents: built-in"));
    button(&mut c, "Opponents: built-in");
    assert!(has_text(&c, ONE_MAP) && !has_text(&c, "(experimental)"));
    c.start_box_page(brief::Page::Different(0));
    assert!(has_text(&c, "opponents: original-units-1"));
    // The gap that says the engine's AI plays is gone.
    assert!(!has_text(&c, "ToTEngine's own AI") && has_text(&c, "plans in the file"));
    // The other way into a game keeps its own choice.
    assert_eq!(c.opponents, client().opponents);
    button(&mut c, "Play alone");
    assert_eq!(policy(&c), "policy original-units-1");
    assert!(
        c.status.contains("against the original's AI"),
        "{}",
        c.status
    );

    let text = c.checkpoint().unwrap();
    let view = c.view().unwrap().clone();
    let mut again = client();
    let origin = HumanSession::checkpoint_scenario(&text).unwrap();
    again.restore_scenario(&origin, &text).unwrap();
    assert_eq!(policy(&again), "policy original-units-1");
    assert_eq!(again.view().unwrap(), view);

    // Its rules have a twelfth terrain; without a picture the browser's page would stop there.
    let loaded = c.loaded.as_ref().unwrap();
    assert!((0..3).all(|v| loaded
        .atlas
        .sprites
        .contains_key(&format!("terrain-11-{v}"))));

    // And so begins the next one.
    c.pick_scenario(path).unwrap();
    c.start_box_page(brief::Page::Different(0));
    assert!(has_text(&c, "opponents: original-units-1"));
}

/// A game saved against the original's AI by a build in which it played differently is refused in words a person
/// understands; the running game stays.
#[test]
fn a_save_from_another_build_of_the_original_ai_is_refused_plainly() {
    let f = Fixture::new();
    let mut c = small(&f, "13");
    assert!(until_asked(&mut c, 60));
    let text = c.checkpoint().unwrap();
    let line = |name: &str| {
        text.lines()
            .find(|l| l.starts_with(name))
            .unwrap()
            .to_string()
    };
    let world = text.lines().nth(7).unwrap();
    for (i, old) in [
        text.replacen(world, &format!("{world}0"), 1),
        text.replacen(&line("engine "), "engine 0.1.0", 1),
    ]
    .iter()
    .enumerate()
    {
        let name = format!("old-{i}");
        storage::save(&c.saves, &name, old).unwrap();
        c.modal = Some(Modal::Load);
        c.entry = name;
        key(&mut c, "Enter");
        let Some(Modal::Notice { title, lines }) = &c.modal else {
            panic!("{}", c.status);
        };
        assert!(
            *title == "Saved game" && lines.join(" ").contains("cannot be continued"),
            "{lines:?}"
        );
        assert_eq!(c.checkpoint().unwrap(), text);
        key(&mut c, "Enter");
    }
}
