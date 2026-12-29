//! Games with more than a hundred advances, as ToTPP allows them, and rules that ask for one that nobody has the name of.
use super::*;
use crate::newgame::NewGameConfig;
use crate::research::MORE_ADVANCES;
use tot_kit::advance_id;

/// The fixture's rules with a full table: `count` advances in as many rows and more, X64 to X68 one after another, a unit
/// (2) for X68, an improvement (5) for X65, the first wonder until X64.
fn rules(count: usize, change: impl Fn(&mut Rules)) -> Rules {
    let mut rules = tot_kit::parse_rules(&format!(
        "{}\n{}\n@COSMIC2\nNumberOfTechs, {count}\n",
        include_str!("../../tests/fixtures/campaign-rules.txt"),
        include_str!("../../tests/fixtures/builtin-settings.txt")
    ));
    let advances = rules.sections.get_mut("CIVILIZE").unwrap();
    (advances.rows, advances.comments) = (Vec::new(), Vec::new());
    for id in 0..count + 20 {
        let needs = match id {
            101..=104 => advance_id(id - 1),
            _ => "nil".into(),
        };
        let row = [&format!("Advance {id}"), "3", "0", &needs, "nil", "0", "1"];
        advances.rows.push(row.map(String::from).to_vec());
        advances.comments.push(String::new());
    }
    let mut set = |section: &str, row: usize, field: usize, id: usize| {
        let rows = &mut rules.sections.get_mut(section).unwrap().rows;
        rows[row][field] = advance_id(id);
    };
    set("UNITS", 2, 12, 104);
    set("IMPROVE", 5, 3, 101);
    set("ENDWONDER", 0, 0, 100);
    change(&mut rules);
    rules
}

fn begin(rules: Rules, unwanted: u64) -> HumanSession {
    let mut s = HumanSession::generated(NewGameConfig::default(), rules, 1).unwrap();
    s.ask_corrections_but(unwanted).unwrap();
    s
}

fn order(s: &mut HumanSession, command: Command) -> Result<(), &'static str> {
    let request = Request {
        civ: 1,
        revision: s.view().revision,
        id: s.next_request_id()?,
        command,
    };
    s.submit(request).map(|_| ())
}

fn learn(s: &mut HumanSession, advance: usize) -> Result<(), &'static str> {
    let Some(Decision::Research { id, .. }) = s.view().decision else {
        return Err("no question");
    };
    order(
        s,
        Command::Research {
            decision: id,
            advance,
        },
    )
}

#[test]
fn a_person_learns_beyond_the_hundredth_advance() {
    let mut s = begin(rules(160, |_| {}), 0);
    assert!(s.corrections_in_force() & MORE_ADVANCES != 0);
    let Some(Decision::Research { available, .. }) = s.view().decision else {
        panic!("a project to choose")
    };
    let offered = |id: usize| available.contains(&id);
    // The list leaves out some, as on every level but the first; none that waits for another, and none beyond the last.
    assert!(
        (105..160).filter(|&id| offered(id)).count() > 30,
        "{available:?}"
    );
    assert!(!(101..=104).any(offered) && !(160..180).any(offered));
    let first = *available.iter().find(|&&id| id > 104).unwrap();
    learn(&mut s, first).unwrap();
    let text = s.checkpoint("x");
    let mut s = HumanSession::restore(rules(160, |_| {}), "x", &text).unwrap();
    assert_eq!(s.checkpoint("x"), text);
    let unit = s.view().units[0];
    order(&mut s, Command::BeginFound { unit }).unwrap();
    let Some(Decision::Founding { id, .. }) = s.view().decision else {
        panic!("a city to name")
    };
    let name = crate::player::CityName::new("Cape").unwrap();
    order(&mut s, Command::NameCity { decision: id, name }).unwrap();
    let of = rules(160, |_| {});
    let world = &mut s.game.world;
    let city = world.cities.iter().position(|c| c.owner == 1).unwrap();
    assert_eq!(world.research[1].target, first as i16);
    world.research[1].progress = 30_000;
    assert_eq!(world.add_research(&of, 1, 1), Some(first));
    assert!(world.knows_advance_native(1, first) && !world.knows_advance_native(2, first));
    // What waits for one of them.
    let can = |w: &crate::WorldState| {
        [
            w.can_build_unit(&of, 1, 2),
            w.knows(&of, 1, of.improvement_prereq_raw(5)),
        ]
    };
    let mut old = world.clone();
    old.corrections &= !MORE_ADVANCES;
    assert_eq!(can(world), [false, false]);
    world.wonders[0] = city as i16;
    assert!(world.has_active_wonder(&of, 1, 0));
    for id in 100..=104 {
        assert!(world.goal_is_valid(&of, 1, id), "{id}");
        assert!(world.grant_advance_with_rules(&of, 1, id), "{id}");
    }
    assert_eq!(can(world), [true, true]);
    assert!(!world.has_active_wonder(&of, 1, 0));
    // Taken again with all that rests on it, and the last goes first.
    let gone = world.lose_advance(&of, 1, 100, true);
    assert_eq!((gone.len(), gone.last()), (5, Some(&100)));
    assert!(!old.goal_is_valid(&of, 1, 100) && old.advances(&of) == 100);
    assert!(old
        .human_research_candidates(&of, 1)
        .iter()
        .all(|&id| id < 100));
}

/// What is known beyond the hundredth is part of the fingerprint, and nothing is where nobody knows any.
#[test]
fn the_fingerprint_covers_them() {
    let mut world = begin(rules(253, |_| {}), 0).game.world;
    let before = world.checksum();
    assert!(world.grant_advance(3, 252));
    let after = world.checksum();
    world.techs[3][31] = 0;
    world.research[3].acquired -= 1;
    assert_ne!(after, before);
    assert_eq!(world.checksum(), before);
    assert!(!world.grant_advance(3, 253));
}

/// Native (`tools/totpp_techs_check.py`): an unknown name is an advance that all have, for an improvement and in the tree.
/// The original refuses a unit for it, ToTPP does not.
#[test]
fn a_name_of_no_advance_is_none_that_is_missing() {
    let unknown = |count: usize| {
        rules(count, |r| {
            let mut set = |section: &str, row: usize, field: usize| {
                r.sections.get_mut(section).unwrap().rows[row][field] = "Zzz".into();
            };
            set("UNITS", 2, 12);
            set("IMPROVE", 5, 3);
            set("CIVILIZE", 7, 3);
            set("ENDWONDER", 0, 0);
        })
    };
    for (count, unwanted, expected) in [
        (100, 0, [true, true, false, true]),
        (160, 0, [true, true, true, true]),
        (100, MORE_ADVANCES, [false, false, false, true]),
    ] {
        let of = unknown(count);
        let world = begin(of.clone(), unwanted).game.world;
        let got = [
            world.goal_is_valid(&of, 1, 7),
            world.knows(&of, 1, of.improvement_prereq_raw(5)),
            world.can_build_unit(&of, 1, 2),
            of.wonder_expiry(0).is_none(),
        ];
        assert_eq!(got, expected, "{count} {unwanted}");
        // Our own bots think the same of the unit.
        let bot = crate::ai::AiV0::new(&of, 1, 1);
        assert_eq!(
            bot.buildable(&world.observe(&of, 1, None), 0, 2),
            expected[2]
        );
    }
    // Ordinary rules ask for nothing.
    let plain = rules(100, |r| {
        r.sections.get_mut("UNITS").unwrap().rows[2][12] = "nil".into();
        r.sections.get_mut("IMPROVE").unwrap().rows[5][3] = "nil".into();
        for row in &mut r.sections.get_mut("CIVILIZE").unwrap().rows {
            row[3] = "nil".into();
        }
    });
    assert_eq!(begin(plain, 0).corrections_in_force() & MORE_ADVANCES, 0);
}
