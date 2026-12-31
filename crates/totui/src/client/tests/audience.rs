//! An audience that the person asks for: the button, the lines, the presents, the end, and a save in between.
use super::super::audience;
use super::*;
use engine::human::{About, AudienceChoice};

/// A game against the original's opponents in which the person knows civ 2, under the treaty `word`.
fn neighbours(f: &Fixture, word: u32) -> Client {
    let mut c = f.client();
    (c.civs, c.size, c.seed) = (4, 1, "5".into());
    button(&mut c, "Opponents: built-in");
    button(&mut c, "Start game");
    ready(&mut c);
    research(&mut c);
    founding(&mut c);
    // The opponents have moods once they have moved.
    end_round(&mut c);
    c.modal = None;
    let me = usize::from(c.view().unwrap().observation.civ);
    let session = &mut c.loaded.as_mut().unwrap().session;
    session.edit_world_for_tests(|w, _| {
        (w.diplomacy[me][2], w.diplomacy[2][me]) = (word, word);
        w.treasury[me] = 1000;
        w.ai_state.attitudes[2][me] = 10;
    });
    c
}

const PEACE: u32 = 1 | 4;

/// Sends the emissary and refuses whatever the civ wants first.
fn heard(c: &mut Client) {
    let may = c.loaded.as_ref().unwrap().session.audience(2);
    assert_eq!(may, Ok(()), "{:?}", c.view().unwrap().contacts);
    c.action(Action::Contacts).unwrap();
    button(c, "Send Emissary");
    for _ in 0..20 {
        match c.modal {
            Some(Modal::Emissary { .. }) => key(c, "Escape"),
            _ => break,
        }
    }
}

fn asked(c: &Client) -> &audience::AudienceBox {
    match &c.modal {
        Some(Modal::Audience(asked)) => asked,
        _ => panic!("{} {:?}", c.status, texts_of(c)),
    }
}

fn kinds(c: &Client) -> Vec<AudienceChoice> {
    match c.view().unwrap().decision {
        Some(Decision::Audience { choices, .. }) => choices,
        other => panic!("{other:?}"),
    }
}

fn say(c: &mut Client, line: AudienceChoice) {
    let at = kinds(c).iter().position(|k| *k == line).unwrap();
    c.action(Action::Say(at)).unwrap();
}

#[test]
fn an_emissary_is_sent_and_says_goodbye() {
    let f = Fixture::new();
    let mut c = neighbours(&f, PEACE);
    heard(&mut c);
    let entries = asked(&c).entries.clone();
    assert_eq!(entries[0], "That is all.");
    assert_eq!(entries.len(), kinds(&c).len());
    let said = texts_of(&c).join(" ");
    assert!(
        said.contains("speak") || said.contains("time"),
        "greeted: {said}"
    );
    assert!(said.contains("Our treasury has 1000 gold."), "{said}");
    assert!(entries.contains(&"We propose an alliance.".to_string()));
    assert!(!entries.contains(&"We propose peace.".to_string()));
    assert_no_overlaps(&c, "audience");
    // The arrows go round; the first line has the focus, and Escape says it.
    assert_eq!(c.focus_button, 0);
    key(&mut c, "ArrowUp");
    assert_eq!(c.focus_button, entries.len() - 1);
    key(&mut c, "ArrowDown");
    assert_eq!(c.focus_button, 0);
    key(&mut c, "Escape");
    assert!(c.view().unwrap().decision.is_none());
    assert!(
        matches!(c.modal, Some(Modal::Contacts | Modal::Reading(_))),
        "{}",
        c.status
    );
}

/// Their patience ends: what they say then is read, and the minister is there again.
#[test]
fn the_last_words_are_read() {
    let f = Fixture::new();
    let mut c = neighbours(&f, PEACE);
    heard(&mut c);
    let mut lines = 0;
    while matches!(c.modal, Some(Modal::Audience(_))) {
        lines += 1;
        assert!(lines < 20, "it has an end");
        say(&mut c, AudienceChoice::Line(5));
        while matches!(c.modal, Some(Modal::Emissary { .. })) {
            key(&mut c, "Escape");
        }
    }
    let Some(Modal::Reading(reading)) = &c.modal else {
        panic!("{}", c.status)
    };
    assert!(reading.page().unwrap().title.ends_with(" Emissary"));
    assert!(!reading.page().unwrap().lines.is_empty());
    key(&mut c, "Enter");
    assert!(matches!(c.modal, Some(Modal::Contacts)));
}

/// Gold: the sums, what is left of the treasury in the next question, and that the gift is gone in the end.
#[test]
fn a_present_of_gold_is_given() {
    let f = Fixture::new();
    let mut c = neighbours(&f, PEACE);
    heard(&mut c);
    say(&mut c, AudienceChoice::Line(8));
    assert_eq!(
        asked(&c).entries,
        ["Never mind.", "Knowledge", "Gold", "A military unit"]
    );
    say(&mut c, AudienceChoice::Line(2));
    let entries = asked(&c).entries.clone();
    let AudienceChoice::Gold(sum) = kinds(&c)[1] else {
        panic!()
    };
    assert_eq!(entries[1], format!("{sum} gold"));
    assert!(entries
        .last()
        .unwrap()
        .ends_with("1000 gold, all that we have"));
    say(&mut c, AudienceChoice::Gold(sum));
    let said = asked(&c).lines.join(" ");
    assert!(said.contains("accept your present"), "{said}");
    let left = format!("Our treasury has {} gold.", 1000 - sum);
    assert!(said.contains(&left), "{said}");
    key(&mut c, "Escape");
    assert_eq!(c.view().unwrap().observation.treasury, 1000 - sum);
}

/// A unit: first the city, then what stands in it.
#[test]
fn a_unit_is_chosen_by_its_city() {
    let f = Fixture::new();
    let mut c = neighbours(&f, PEACE);
    let v = c.view().unwrap();
    let city = v.cities[0];
    let town = v.observation.cities.iter().find(|t| t.index == city.slot);
    let at = town.map(|t| (t.x, t.y)).unwrap();
    let me = v.observation.civ;
    let session = &mut c.loaded.as_mut().unwrap().session;
    session.edit_world_for_tests(|w, _| {
        let mut guard = w.units[0].clone();
        (guard.id, guard.owner, guard.type_id, guard.veteran) = (950, me, 2, true);
        (guard.x, guard.y, guard.home) = (at.0, at.1, city.slot as u16);
        w.units.push(guard);
    });
    heard(&mut c);
    say(&mut c, AudienceChoice::Line(8));
    say(&mut c, AudienceChoice::Line(3));
    assert_eq!(asked(&c).title, "From which city shall the unit come?");
    assert!(asked(&c).entries[1].starts_with("Athena ("));
    // Whether they want one is theirs to say; the list by itself.
    let guard = c.view().unwrap().units.into_iter().find(|u| u.id == 950);
    let units = [AudienceChoice::Leave, AudienceChoice::Unit(guard.unwrap())];
    c.open_audience(1, 2, ("MILITARYUNIT", 0), &units);
    let name = format!("{} (veteran)", c.item_name(2));
    assert!(asked(&c).entries.contains(&name), "{:?}", asked(&c).entries);
}

#[test]
fn a_save_in_the_middle_comes_back_to_the_question() {
    let f = Fixture::new();
    let mut c = f.client();
    (c.civs, c.size, c.seed) = (4, 1, "5".into());
    button(&mut c, "Opponents: built-in");
    button(&mut c, "Start game");
    // Until the two have met; an edited world could not be restored.
    let mut met = None;
    for _ in 0..80 * 40 {
        if let Some(v) = c.view().filter(|v| v.phase == Phase::Human) {
            let session = &c.loaded.as_ref().unwrap().session;
            met = (2..8).find(|&civ| session.audience(civ).is_ok());
            if met.is_some() && v.decision.is_none() {
                break;
            }
        }
        match &c.modal {
            Some(Modal::Research) => research(&mut c),
            Some(_) => key(&mut c, "Enter"),
            None => match c.view().unwrap().phase {
                Phase::Opponents => input(&mut c, Input::Tick),
                _ => key(&mut c, "Ctrl+n"),
            },
        }
    }
    let civ = met.expect("somebody is met");
    c.modal = None;
    c.action(Action::SendEmissary(civ)).unwrap();
    for _ in 0..9 {
        if matches!(c.modal, Some(Modal::Audience(_))) {
            break;
        }
        key(&mut c, "Escape");
    }
    if !matches!(c.modal, Some(Modal::Audience(_))) {
        // It was not received, or there is war now: then its last words are read.
        assert!(matches!(c.modal, Some(Modal::Reading(_) | Modal::Contacts)));
        return;
    }
    let entries = asked(&c).entries.clone();
    save_from_menu(&mut c);
    edit(&mut c, "asked");
    key(&mut c, "Enter");
    assert_eq!(asked(&c).entries, entries, "still there after the save");
    let mut again = f.client();
    button(&mut again, "Load engine checkpoint");
    button(&mut again, "asked");
    if again.loaded.is_none() {
        key(&mut again, "Enter");
    }
    assert_eq!(asked(&again).entries, entries);
    key(&mut again, "Escape");
    assert!(again.view().unwrap().decision.is_none());
}

#[test]
fn the_lines_are_the_installs() {
    let f = Fixture::new();
    fs::write(
        f.rules_root().join("Original/Game.txt"),
        "@DIPLOMACYMENU\n\"Done.\"\n\"Ally.\"\n\"Peace.\"\n\"Present.\"\n\"Pay.\"\n\"Go home.\"\n\"Over.\"\n\"Deal.\"\n\"Gift.\"\n\n@GIFTMENU\n@title=%STRING0 Emissary\nPick:\n\nNo.\nWisdom.\nMoney.\nMen.\n\n@TECHGIFT2\nTeach us %STRING1?\n\n\"Sorry.\"\nGive %STRING1.\n\"What of %STRING2?\"\n\n",
    )
    .unwrap();
    let mut c = neighbours(&f, PEACE);
    heard(&mut c);
    let entries = asked(&c).entries.clone();
    assert_eq!(
        (entries[0].as_str(), entries[1].as_str()),
        ("Done.", "Ally.")
    );
    assert_eq!(entries.last().unwrap(), "Gift.");
    say(&mut c, AudienceChoice::Line(8));
    assert_eq!(asked(&c).entries, ["No.", "Wisdom.", "Money.", "Men."]);
    assert!(asked(&c).lines.contains(&"Pick:".to_string()));
    let two = [
        AudienceChoice::Leave,
        AudienceChoice::Advance(3),
        AudienceChoice::Advance(5),
    ];
    c.open_audience(1, 2, ("TECHGIFT2", 0), &two);
    let (first, second) = (c.tech_name(3), c.tech_name(5));
    assert_eq!(
        asked(&c).entries,
        [
            "Sorry.".to_string(),
            format!("Give {first}."),
            format!("What of {second}?")
        ]
    );
    assert_eq!(asked(&c).lines, [format!("Teach us {first}?")]);
}

#[test]
fn a_long_list_has_pages() {
    let f = Fixture::new();
    let mut c = neighbours(&f, PEACE);
    let gold = |n| AudienceChoice::Gold(n);
    let many: Vec<_> = (0..23).map(gold).collect();
    c.open_audience(1, 2, ("MONEYGIFT", 900), &many);
    let said = |c: &Client| -> Vec<usize> {
        let buttons = c.buttons().into_iter();
        let lines = buttons.filter_map(|b| match b.action {
            Action::Say(n) => Some(n),
            _ => None,
        });
        lines.collect()
    };
    assert_eq!(said(&c), (0..10).collect::<Vec<_>>());
    c.action(Action::Page(1)).unwrap();
    c.action(Action::Page(1)).unwrap();
    assert_eq!(said(&c), [20, 21, 22]);
    c.action(Action::Page(1)).unwrap();
    assert_eq!(said(&c), [20, 21, 22]);
    assert_no_overlaps(&c, "pages");
}

/// The older opponents have no such talks: the window says so and has no button that does nothing.
#[test]
fn other_games_say_why_there_is_no_emissary() {
    let f = Fixture::new();
    let mut c = f.client();
    start(&mut c);
    let session = &mut c.loaded.as_mut().unwrap().session;
    session.edit_world_for_tests(|w, _| w.diplomacy[1][2] = 1 | 0x2000);
    c.action(Action::Contacts).unwrap();
    let labels: Vec<_> = c.buttons().into_iter().map(|b| b.label).collect();
    assert!(!labels.contains(&"Send Emissary".to_string()));
    assert!(labels.contains(&"Offer Peace".to_string()));
    let said = texts_of(&c).join(" ");
    assert!(
        said.contains("neither send nor receive emissaries"),
        "{said}"
    );
    assert!(c.action(Action::SendEmissary(2)).is_err());
}

/// Proposals: the box without the exchange of maps, then all the others, with how one stands to them.
#[test]
fn a_war_is_proposed_against_one_of_the_others() {
    let f = Fixture::new();
    fs::write(
        f.rules_root().join("Original/Game.txt"),
        "@FAVORMENU\nPick:\n\nNo.\nTrade.\nFight.\nMaps.\n\n@MUSTATTACK\n\"Attack . . .\"\n\nNobody.\n\n",
    )
    .unwrap();
    let mut c = neighbours(&f, PEACE);
    heard(&mut c);
    assert!(asked(&c).entries.contains(&"We have a proposal...".into()));
    say(&mut c, AudienceChoice::Line(7));
    assert_eq!(asked(&c).entries, ["No.", "Trade.", "Fight."]);
    say(&mut c, AudienceChoice::Line(2));
    let entries = asked(&c).entries.clone();
    assert_eq!(entries[0], "Nobody.");
    assert_eq!(asked(&c).lines[0], "\"Attack . . .\"");
    let third = c.civ_words(3).0;
    assert!(
        entries.contains(&format!("{third} (not met)")),
        "{entries:?}"
    );
    assert!(!kinds(&c).contains(&AudienceChoice::Civ(2)));
    // "Nobody" goes back to the proposals.
    key(&mut c, "Escape");
    assert_eq!(asked(&c).entries, ["No.", "Trade.", "Fight."]);
    say(&mut c, AudienceChoice::Line(2));
    say(&mut c, AudienceChoice::Civ(3));
    // They answer: a price, or why not.
    let said = match &c.modal {
        Some(Modal::Emissary { question, .. }) => question.text.join(" "),
        _ => asked(&c).lines.join(" "),
    };
    assert!(said.contains(&third), "{said}");
}

#[test]
fn a_treaty_of_ones_own_stands_beside_the_enemy() {
    let f = Fixture::new();
    let mut c = neighbours(&f, PEACE);
    let me = usize::from(c.view().unwrap().observation.civ);
    let session = &mut c.loaded.as_mut().unwrap().session;
    session.edit_world_for_tests(|w, _| (w.diplomacy[me][3], w.diplomacy[3][me]) = (PEACE, PEACE));
    // Without the installation's box the lines are ours.
    let lines = [
        AudienceChoice::Leave,
        AudienceChoice::Line(1),
        AudienceChoice::Line(2),
    ];
    c.open_audience(1, 2, ("FAVORMENU", 40), &lines);
    assert_eq!(
        asked(&c).entries[1..],
        ["Let us exchange knowledge.", "Declare war on our enemy..."]
    );
    let two = [AudienceChoice::Leave, AudienceChoice::Civ(3)];
    c.open_audience(1, 2, ("MUSTATTACK", 40), &two);
    let third = c.civ_words(3).0;
    assert_eq!(
        asked(&c).entries,
        ["Never mind.".to_string(), format!("{third} (peace)")]
    );
    let said = asked(&c).lines.join(" ");
    assert_eq!(said, "Whom shall they attack? Our treasury has 40 gold.");
}

/// Who wants what of whom: the trap is that a war can cost two advances of ours.
#[test]
fn the_new_questions_name_the_right_things() {
    let f = Fixture::new();
    let c = neighbours(&f, PEACE);
    let about = About {
        civ: Some(3),
        advance: Some(3),
        offered: Some(5),
        rows: [0; 32],
        ..About::default()
    };
    let (first, second, third) = (c.tech_name(3), c.tech_name(5), c.civ_words(3).0);
    let cop = c.words(2, "CYBERCOP", 0, about);
    assert_eq!(cop.yes, format!("Teach them {first} and {second}."));
    assert!(
        cop.text[0].contains(&format!("attack {third}")),
        "{:?}",
        cop.text
    );
    let swap = c.words(2, "EXCHANGE1", 0, about);
    assert_eq!(swap.yes, format!("Exchange {first} for {second}."));
    let war = c.words(2, "MERCDECLARE", 0, about);
    let theirs = c.civ_words(2).0;
    assert_eq!(war.text[0], format!("{theirs} declare war on {third}."));
    assert_eq!(war.title, "Foreign Minister");
}

/// In the first turn nobody has a mood yet: that is no reason to say that there never will be a talk.
#[test]
fn the_first_turn_says_when_one_can_send() {
    let f = Fixture::new();
    let mut c = f.client();
    (c.civs, c.size, c.seed) = (4, 1, "5".into());
    button(&mut c, "Opponents: built-in");
    button(&mut c, "Start game");
    ready(&mut c);
    research(&mut c);
    founding(&mut c);
    c.modal = None;
    let session = &mut c.loaded.as_mut().unwrap().session;
    session.edit_world_for_tests(|w, _| (w.diplomacy[1][2], w.diplomacy[2][1]) = (PEACE, PEACE));
    c.action(Action::Contacts).unwrap();
    let said = texts_of(&c).join(" ");
    assert!(said.contains("moved for the first time"), "{said}");
    assert!(!said.contains("Send Emissary"));
}
