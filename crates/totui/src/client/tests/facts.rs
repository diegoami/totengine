//! The list of what a city builds, the question before shields are lost, and the Civilopedia by the Rules in force.
use super::*;

fn city(f: &Fixture) -> (Client, Entity) {
    let mut c = f.client();
    start(&mut c);
    founding(&mut c);
    let city = c.view().unwrap().cities[0];
    (c, city)
}

fn shown(c: &Client, words: &str) -> bool {
    texts_of(c).iter().any(|t| t.contains(words))
}

/// A unit's row says what it can do, every row in how many turns it is there.
#[test]
fn the_list_has_turns_and_figures() {
    let f = Fixture::new();
    let (mut c, city) = city(&f);
    c.action(Action::Production(city)).unwrap();
    let rows = c.current_choices();
    let v = c.view().unwrap();
    let net = v.city_production[0].net_shields;
    let l = c.loaded.as_ref().unwrap();
    let rules = l.session.rules_in_force().clone();
    let mut units = 0;
    for (row, &(item, _)) in rows.iter().enumerate() {
        let quote = l.session.preview_production(city, item as i8).unwrap();
        let Some(cost) = quote.target_cost else {
            continue;
        };
        let left = i32::from(cost) - i32::from(quote.retained);
        let turns = (left.max(1) + net.max(1) - 1) / net.max(1);
        // The words of the row itself, on its page.
        c.page = row / crate::client::production::PAGE;
        let place = c.buttons().into_iter();
        let place = place
            .into_iter()
            .find(|b| matches!(b.action, Action::Choose(id) if id == item))
            .unwrap();
        let words: Vec<String> = c
            .frame()
            .draws
            .into_iter()
            .filter_map(|d| match d {
                Draw::Text { x, y, text, .. } if place.contains(x, y) => Some(text),
                _ => None,
            })
            .collect();
        let turns = crate::client::figures::turns(turns as u32);
        assert!(words.contains(&turns), "{words:?}");
        assert!(words.contains(&format!("{cost} shields")), "{words:?}");
        if item >= 0 {
            units += 1;
            let id = item as usize;
            let figures = format!(
                "ADM {}/{}",
                rules.unit_attack(id).unwrap(),
                rules.unit_defense(id).unwrap()
            );
            assert!(words.iter().any(|w| w.starts_with(&figures)), "{words:?}");
        }
    }
    assert!(units > 0);
}

/// Another kind of thing costs shields: that is asked. "Continue" goes back to the list, and nothing has changed.
#[test]
fn a_change_that_costs_shields_is_asked_for() {
    let f = Fixture::new();
    let (mut c, city) = city(&f);
    let session = &mut c.loaded.as_mut().unwrap().session;
    session.edit_world_for_tests(|w, _| (w.difficulty, w.cities[0].shield_box) = (2, 300));
    let v = c.view().unwrap();
    let now = v.city_production[0].item;
    c.action(Action::Production(city)).unwrap();
    let rows = c.current_choices();
    let other = rows.iter().find(|r| (r.0 < 0) != (now < 0)).unwrap().0;
    let same = rows.iter().find(|r| (r.0 < 0) == (now < 0)).unwrap().0;
    let quote = |c: &Client, item: i32| {
        let l = c.loaded.as_ref().unwrap();
        l.session.preview_production(city, item as i8).unwrap()
    };
    assert_eq!(quote(&c, same).retained, 300);
    let kept = quote(&c, other).retained;
    assert!(kept < 300, "{now} {other} {:?} {rows:?}", quote(&c, other));
    let before = c.checkpoint().unwrap();
    c.action(Action::Choose(other)).unwrap();
    c.action(Action::Accept).unwrap();
    assert!(matches!(c.modal, Some(Modal::Switch { .. })));
    assert!(shown(&c, &format!("{} of 300 shields", 300 - kept)));
    key(&mut c, "Escape");
    assert!(matches!(c.modal, Some(Modal::Production { .. })));
    assert_eq!(c.choice, Some(other));
    assert_eq!(c.checkpoint().unwrap(), before);
    // City Report Options can switch the question off.
    let mut other_game = f.client();
    other_game.options.silent = 1 << 9;
    start(&mut other_game);
    founding(&mut other_game);
    let session = &mut other_game.loaded.as_mut().unwrap().session;
    session.edit_world_for_tests(|w, _| (w.difficulty, w.cities[0].shield_box) = (2, 300));
    let there = other_game.view().unwrap().cities[0];
    other_game.action(Action::Production(there)).unwrap();
    other_game.action(Action::Choose(other)).unwrap();
    other_game.action(Action::Accept).unwrap();
    assert!(other_game.modal.is_none(), "{}", other_game.status);
    c.action(Action::Accept).unwrap();
    // The change has the focus.
    key(&mut c, "Enter");
    assert!(c.modal.is_none(), "{}", c.status);
    let after = c.view().unwrap().city_production[0].clone();
    assert_eq!((i32::from(after.item), after.stored), (other, kept));
}

#[test]
fn the_question_is_in_the_installs_words() {
    let f = Fixture::new();
    fs::write(
        f.rules_root().join("Original/Game.txt"),
        "@PRODCHANGE\n@title=Change\n@default=1\nIt costs %NUMBER0%%.\n\nKeep %STRING0.\nTake %STRING1 for %NUMBER0%%.\n\n",
    )
    .unwrap();
    let (mut c, city) = city(&f);
    let session = &mut c.loaded.as_mut().unwrap().session;
    session.edit_world_for_tests(|w, _| (w.difficulty, w.cities[0].shield_box) = (2, 300));
    let now = c.view().unwrap().city_production[0].item;
    c.action(Action::Production(city)).unwrap();
    let rows = c.current_choices();
    let (other, name) = rows.into_iter().find(|r| (r.0 < 0) != (now < 0)).unwrap();
    c.action(Action::Choose(other)).unwrap();
    c.action(Action::Accept).unwrap();
    let Some(Modal::Switch { question, .. }) = &c.modal else {
        panic!("{}", c.status)
    };
    assert_eq!(question.text[0], "It costs 1%.");
    assert_eq!(question.no, format!("Keep {}.", c.item_name(now)));
    assert_eq!(question.yes, format!("Take {name} for 1%."));
}

const WORDS: &str =
    "@PEDIACIVFACTS\n^One.\n^Two.\n\n@PEDIAUNITFACTS\n^Sees far.\n^Slips by.\n^Lands.\n\n\
@;Palace\n@PEDIAIMPROVE1\nKeeps the city\ngood by 50%%.\n\n@PEDIAIMPROVE2\n";

#[test]
fn the_words_of_effects_are_read() {
    let words = super::super::facts::words_of(WORDS);
    assert_eq!(words["PEDIAIMPROVE1"], ["Keeps the city", "good by 50%."]);
    assert_eq!(words["PEDIAUNITFACTS"][1], "Slips by.");
    assert!(words["PEDIAIMPROVE2"].is_empty());
}

/// A page has the names and figures of the Rules in force, then the effect in the installation's words.
#[test]
fn the_pages_have_the_figures_of_the_rules() {
    let f = Fixture::new();
    fs::write(f.rules_root().join("Original/PEDIA.TXT"), WORDS).unwrap();
    let mut c = f.client();
    start(&mut c);
    c.action(Action::Pedia(0)).unwrap();
    let l = c.loaded.as_mut().unwrap();
    l.session.edit_rules_for_tests(|r| {
        r.sections.get_mut("UNITS").unwrap().rows[1][12] = "T07".into();
    });
    let rules = l.session.rules_in_force().clone();
    let units = c.rules_entries("UNIT").unwrap();
    let (id, name) = units[0].clone();
    assert_eq!(name, rules.unit_names()[id].trim());
    let page = c.facts("UNIT", id);
    let attack = rules.unit_attack(id).unwrap();
    let cost = rules.unit_cost(id).unwrap() * rules.cosmic_row(4).unwrap();
    assert!(
        page[0].starts_with(&format!("Attack {attack} ")),
        "{page:?}"
    );
    assert_eq!(page[1], format!("Cost {cost} shields."));
    let page = c.facts("IMPROVEMENT", 1);
    assert_eq!(page.last().unwrap(), "Keeps the city good by 50%.");
    // What an advance allows says in turn that it needs it.
    let mut allowed = 0;
    for (unit, name) in units {
        let Some(needs) = rules
            .unit_prereq_raw(unit)
            .and_then(|p| rules.advance_slot(p))
        else {
            continue;
        };
        allowed += 1;
        let page = c.facts("ADVANCE", needs).join(" ");
        assert!(page.contains(&name), "{name}: {page}");
        let advance = rules.tech_defs()[needs].name.trim().to_string();
        assert_eq!(c.facts("UNIT", unit)[2], format!("Needs {advance}."));
    }
    assert!(allowed > 0, "{:?}", rules.unit_prereq_raw(1));
    for (ground, _) in c.rules_entries("TERRAIN_AND_RESOURCE").unwrap() {
        let food = rules.terrain_yield(ground, 0).unwrap();
        let page = c.facts("TERRAIN_AND_RESOURCE", ground);
        assert!(page[0].starts_with(&format!("Yields food {food},")));
    }
}

/// The author's own files come first, and a box they lack is the game's own.
#[test]
fn installed_hannibal_speaks_for_itself() {
    let Ok(home) = std::env::var("CIVTOT_HOME") else {
        return;
    };
    let mut c = Client::new(home, std::env::temp_dir());
    start(&mut c);
    let file = "Scenario/Hannibal/Hannibal.scn";
    let l = c.loaded.as_mut().unwrap();
    l.resources.profile = format!("{}{file}", crate::resources::SCENARIO_PROFILE);
    c.read_pedia_words();
    let words = c.pedia_words["PEDIAIMPROVE67"].join(" ");
    assert!(words.contains("scholars of Rome"), "{words}");
    let own = fs::read(Path::new(c.home.trim()).join("Scenario/Hannibal/game.txt")).unwrap();
    let own = tot_kit::latin1(&own).replace('\r', "");
    let root = fs::read(Path::new(c.home.trim()).join("Original/Game.txt"));
    let root = root.or_else(|_| fs::read(Path::new(c.home.trim()).join("Game.txt")));
    let root = tot_kit::latin1(&root.unwrap()).replace('\r', "");
    let lacking = root
        .lines()
        .filter_map(|l| l.strip_prefix('@'))
        .filter(|k| k.len() > 3 && k.chars().all(|c| c.is_ascii_uppercase()))
        .find(|k| !own.contains(&format!("@{k}\n")));
    if let Some(key) = lacking {
        assert!(c.game_box(key).is_some(), "{key}");
    }
}

/// A name that no advance has: the page of the improvement says what the city may do, in a new game and in an older one.
#[test]
fn a_name_of_no_advance_is_not_what_keeps_an_improvement() {
    let f = Fixture::new();
    let mut rules = tot_kit::parse_rules(&format!(
        "{}\n{}",
        include_str!("../../../../engine/tests/fixtures/campaign-rules.txt"),
        include_str!("../../../../engine/tests/fixtures/builtin-settings.txt")
    ));
    let table = rules.sections.get_mut("CIVILIZE").unwrap();
    let row = |id: usize| {
        let name = format!("Advance {id}");
        [&name, "3", "0", "nil", "nil", "0", "1"]
            .map(String::from)
            .to_vec()
    };
    table.rows = (0..100).map(row).collect();
    table.comments = vec![String::new(); 100];
    for section in ["UNITS", "IMPROVE", "ENDWONDER"] {
        let column = match section {
            "UNITS" => 12,
            "IMPROVE" => 3,
            _ => 0,
        };
        for row in &mut rules.sections.get_mut(section).unwrap().rows {
            row[column] = "nil".into();
        }
    }
    rules.sections.get_mut("UNITS").unwrap().rows[2][12] = "Zzz".into();
    rules.sections.get_mut("IMPROVE").unwrap().rows[5][3] = "Zzz".into();
    for (correct, words) in [(true, "Needs no advance."), (false, "Cannot be built.")] {
        let mut c = f.client();
        start(&mut c);
        let config = engine::newgame::NewGameConfig::default();
        let mut session = HumanSession::generated(config, rules.clone(), 1).unwrap();
        if correct {
            session.ask_corrections().unwrap();
        }
        c.loaded.as_mut().unwrap().session = session;
        let says = |section, id| c.facts(section, id).contains(&words.to_string());
        assert!(says("IMPROVEMENT", 5), "{:?}", c.facts("IMPROVEMENT", 5));
        // A unit is refused for it, as by the original without ToTPP's rules.
        let unit = c.facts("UNIT", 2);
        assert!(unit.contains(&"Cannot be built.".to_string()), "{unit:?}");
        let entries = c.rules_entries("IMPROVEMENT").unwrap();
        assert_eq!(entries.iter().any(|e| e.0 == 5), correct);
    }
}
