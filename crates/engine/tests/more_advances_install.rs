//! ToTPP's further advances (#974) in whole games of the computers, with the installed rules made longer: skips without
//! CIVTOT_HOME.
use engine::campaign::{AiPolicy, Campaign};
use engine::newgame::NewGameConfig;

/// The installation's rules with 160 advances: ten chains of six that begin with the original's first ones, a unit for
/// X68 and an improvement for X64.
fn longer(text: &str) -> tot_kit::Rules {
    let mut rules = tot_kit::parse_rules(&format!("{text}\r\n@COSMIC2\r\nNumberOfTechs, 160\r\n"));
    let mut more = |section: &str, row: &dyn Fn(usize) -> Vec<String>| {
        let section = rules.sections.get_mut(section).unwrap();
        section.rows.truncate(100);
        section.comments.truncate(100);
        for id in 100..160 {
            section.rows.push(row(id));
            section.comments.push(String::new());
        }
    };
    more("CIVILIZE", &|id| {
        let needs = match (id - 100) % 6 {
            0 => tot_kit::advance_id([1, 8, 47, 36, 64][(id - 100) / 6 % 5]),
            _ => tot_kit::advance_id(id - 1),
        };
        let row = [&format!("Colony {id}"), "6", "0", &needs, "nil", "0", "1"];
        row.map(String::from).to_vec()
    });
    more("CIVILIZE2", &|_| vec!["0".into()]);
    rules.sections.get_mut("UNITS").unwrap().rows[3][12] = "X68".into();
    rules.sections.get_mut("IMPROVE").unwrap().rows[3][3] = "X64".into();
    rules
}

#[test]
fn the_computers_learn_beyond_the_hundredth_advance() {
    let Some(home) = std::env::var_os("CIVTOT_HOME").map(std::path::PathBuf::from) else {
        eprintln!("skipping: CIVTOT_HOME not set");
        return;
    };
    let Ok(raw) = std::fs::read(home.join("Original/Rules.txt")) else {
        eprintln!("skipping: no Original rules");
        return;
    };
    let rules = longer(&tot_kit::latin1(&raw));
    assert_eq!(rules.advances(), 160);
    for policy in [AiPolicy::BuiltIn1, AiPolicy::OriginalUnits1] {
        let play = || {
            let mut game =
                Campaign::with_policy(NewGameConfig::default(), rules.clone(), policy).unwrap();
            game.advance(320).unwrap();
            game.game.world
        };
        let world = play();
        let knows = |id: usize| (1..8).any(|c| world.techs[c][id / 8] >> (id % 8) & 1 != 0);
        let further = (100..160).filter(|&id| knows(id)).count();
        let first = (0..100).filter(|&id| knows(id)).count();
        println!("{policy:?}: {first} of the first hundred, {further} beyond");
        assert!(further >= 10 && first >= 10, "{policy:?} {first} {further}");
        assert!((160..256).all(|id| !knows(id)));
        assert_eq!(world.checksum(), play().checksum());
    }
}
