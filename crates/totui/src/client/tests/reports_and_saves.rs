//! "Autosave each turn" and "City Report Options".
use super::*;
use engine::city_told::CityTold;
use engine::human::Notice;

fn turns(c: &mut Client, n: usize) {
    for _ in 0..n {
        end_round(c);
    }
}

fn turn_of(c: &Client) -> i16 {
    c.view().unwrap().observation.turn
}

#[test]
fn each_turn_is_saved_in_two_files_of_its_own() {
    let f = Fixture::new();
    let mut c = f.client();
    start(&mut c);
    founding(&mut c);
    assert!(storage::list(&c.saves).is_empty(), "nothing has passed yet");
    key(&mut c, "Ctrl+s");
    edit(&mut c, "game");
    key(&mut c, "Enter");
    let mine = storage::load(&c.saves, "game").unwrap();
    turns(&mut c, 1);
    assert_eq!(storage::list(&c.saves), ["game", "game.auto"]);
    let first = storage::load(&c.saves, "game.auto").unwrap();
    turns(&mut c, 1);
    assert_eq!(storage::list(&c.saves), ["game", "game.auto", "game.auto2"]);
    assert_eq!(storage::load(&c.saves, "game.auto2").unwrap(), first);
    let turn = turn_of(&c);
    turns(&mut c, 2);
    assert_eq!(storage::list(&c.saves).len(), 3);
    assert_eq!(
        storage::load(&c.saves, "game").unwrap(),
        mine,
        "the person's own"
    );
    // Nobody can give such a name.
    assert!(storage::save(&c.saves, "x.auto", "text").is_err());
    assert!(storage::load(&c.saves, "../game.auto").is_err());
    // It is loaded like any other, and is not written again at once.
    let newest = storage::load(&c.saves, "game.auto").unwrap();
    let older = storage::load(&c.saves, "game.auto2").unwrap();
    key(&mut c, "Ctrl+l");
    edit(&mut c, "game.auto2");
    key(&mut c, "Enter");
    assert_eq!(turn_of(&c), turn + 1, "{}", c.status);
    key(&mut c, "c");
    assert_eq!(storage::load(&c.saves, "game.auto").unwrap(), newest);
    assert_eq!(storage::load(&c.saves, "game.auto2").unwrap(), older);
}

#[test]
fn autosave_can_be_switched_off() {
    let f = Fixture::new();
    let mut c = f.client();
    start(&mut c);
    founding(&mut c);
    c.action(Action::ToggleOption(
        crate::client::options::GameOption::Autosave,
    ))
    .unwrap();
    turns(&mut c, 2);
    assert!(storage::list(&c.saves).is_empty());
    let again = f.client();
    assert!(!again.options.autosave, "kept for the next time");
}

/// The private copy of the scenario goes with the save that drops out, but not from under a person's save.
#[test]
fn an_autosave_leaves_no_copies_behind() {
    let f = Fixture::new();
    let root = f.saves();
    let copies = || {
        let files = fs::read_dir(root.join(".scenario-inputs")).unwrap();
        files.count()
    };
    storage::save_scenario(&root, "mine", "one", b"scenario").unwrap();
    for text in ["one", "two", "three", "four"] {
        storage::autosave(&root, "Han nibal.", text, Some(b"scenario")).unwrap();
    }
    assert_eq!(
        storage::list(&root),
        ["Hannibal.auto", "Hannibal.auto2", "mine"]
    );
    assert_eq!(storage::load(&root, "Hannibal.auto").unwrap(), "four");
    assert_eq!(copies(), 3, "of one, three and four");
    assert!(storage::scenario_snapshot(&root, "one").unwrap().is_some());
}

#[test]
fn a_report_that_is_off_is_not_told() {
    let f = Fixture::new();
    let mut c = f.client();
    start(&mut c);
    founding(&mut c);
    let mut v = c.view().unwrap();
    let city = v.observation.cities[0].index;
    let all = [
        (0, Notice::City(city, CityTold::NeedsToGrow(9))),
        (
            1,
            Notice::Production(city, engine::production::Built::Improvement(4)),
        ),
        (4, Notice::City(city, CityTold::Disorder)),
        (5, Notice::City(city, CityTold::Restored)),
        (6, Notice::City(city, CityTold::KingsDay)),
        (6, Notice::City(city, CityTold::KingsDayOver)),
        (7, Notice::City(city, CityTold::FoodLow)),
        (8, Notice::Pollution(city)),
    ];
    let always = Notice::City(city, CityTold::Sold(4, 40));
    v.notices = all.iter().map(|n| n.1.clone()).collect();
    v.notices.push(always.clone());
    assert_eq!(c.wanted_reports(v.clone()).notices, v.notices);
    for bit in [0, 1, 4, 5, 6, 7, 8] {
        c.action(Action::ToggleReport(bit)).unwrap();
        let left = c.wanted_reports(v.clone()).notices;
        let mut wanted: Vec<_> = all.iter().filter(|n| n.0 != bit).collect();
        let mut wanted: Vec<_> = wanted.drain(..).map(|n| n.1.clone()).collect();
        wanted.push(always.clone());
        assert_eq!(left, wanted, "{bit}");
        c.action(Action::ToggleReport(bit)).unwrap();
    }
}

#[test]
fn the_options_bear_the_installs_names() {
    let f = Fixture::new();
    let mut c = f.client();
    start(&mut c);
    c.action(Action::CityReports).unwrap();
    let ours = "Tell of cities in disorder";
    assert!(c.buttons().iter().any(|b| b.label == format!("[x] {ours}")));
    button(&mut c, &format!("[x] {ours}"));
    assert!(c.buttons().iter().any(|b| b.label == format!("[ ] {ours}")));
    fs::write(
        f.rules_root().join("Original/Game.txt"),
        "@MESSAGEOPTIONS\n@checkbox\n@title=Select\n@options\nA.\nB.\nC.\nD.\nE.\nF.\nG.\nH.\nI.\nJ.\nK.\n\n",
    )
    .unwrap();
    let words: Vec<String> = c.report_options().into_iter().map(|o| o.1).collect();
    assert_eq!(
        words,
        ["A.", "B.", "C.", "E.", "F.", "G.", "H.", "I.", "J."]
    );
}
