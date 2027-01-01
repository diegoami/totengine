use super::*;
use crate::campaign::{AiPolicy, Campaign};
use crate::human::{Command, Decision, HumanSession, Phase, Request};
use crate::player::Game;
use crate::victory::Cause;
use crate::worldgen::{Shape, WorldConfig};

const CAMPAIGN: &str = include_str!("../../tests/fixtures/campaign-rules.txt");
const SETTINGS: &str = include_str!("../../tests/fixtures/builtin-settings.txt");

/// Twenty-one leaders: leader `i` of colour `i % 7 + 1`, city style `i % 4`, female by default
/// when `i` is odd.
pub(crate) fn rules() -> Rules {
    let mut text = String::from("\n@LEADERS\n");
    for i in 0..21 {
        text.push_str(&format!(
            "Man {i}, Woman {i}, {}, {}, {}, People {i}, Own {i}, 0, 0, {}\n",
            i % 2,
            i % 7 + 1,
            i % 4,
            i % 3,
        ));
    }
    // The built-in AI's settings, with this leader table in place of theirs.
    let settings = SETTINGS.split("@LEADERS").next().unwrap();
    tot_kit::parse_rules(&format!("{CAMPAIGN}\n{settings}{text}"))
}

pub(crate) fn config(options: Options) -> NewGameConfig {
    NewGameConfig {
        civilizations: 3,
        gameplay_seed: 7,
        world: WorldConfig {
            seed: 7,
            ..WorldConfig::default()
        },
        options,
        ..NewGameConfig::default()
    }
}

pub(crate) fn player(leader: u8) -> Options {
    Options {
        bloodlust: false,
        barbarians: 2,
        shape: Default::default(),
        tribes: Tribes::Player(Player {
            leader,
            female: true,
            style: Some(3),
            name: Some(Name::new("Ann of 100% Fame").unwrap()),
            ..Player::of(leader)
        }),
        ..Options::default()
    }
}

#[test]
fn a_game_without_choices_keeps_the_version_one_descriptor() {
    let c = config(Options::default());
    assert_eq!(c.descriptor(), "1 2 80 50 47 7 7 3 2");
    assert_eq!(NewGameConfig::from_descriptor(&c.descriptor()).unwrap(), c);
}

#[test]
fn choices_give_a_canonical_version_two_descriptor() {
    let c = config(player(9));
    let text = c.descriptor();
    assert_eq!(
        text,
        "2 2 80 50 47 7 7 3 2 barbarians=2 tribe=9 female=1 style=3 name=Ann%20of%20100%25%20Fame"
    );
    assert_eq!(NewGameConfig::from_descriptor(&text).unwrap(), c);
    let rivals = config(Options {
        bloodlust: false,
        barbarians: 0,
        shape: Default::default(),
        tribes: Tribes::Rivals,
        ..Options::default()
    });
    assert_eq!(rivals.descriptor(), "2 2 80 50 47 7 7 3 2 tribes=1");
    assert_eq!(
        NewGameConfig::from_descriptor(&rivals.descriptor()).unwrap(),
        rivals
    );
    for bad in [
        "2 2 80 50 47 7 7 3 2",
        "2 2 80 50 47 7 7 3 2 barbarians=0",
        "2 2 80 50 47 7 7 3 2 barbarians=4",
        "2 2 80 50 47 7 7 3 2 tribe=21",
        "2 2 80 50 47 7 7 3 2 tribe=1 style=4",
        "2 2 80 50 47 7 7 3 2 female=1",
        "2 2 80 50 47 7 7 3 2 tribe=1 female=0",
        "2 2 80 50 47 7 7 3 2 tribes=1 barbarians=1",
        "2 2 80 50 47 7 7 3 2 barbarians=1 barbarians=1",
        "2 2 80 50 47 7 7 3 2 tribe=1 name=%20",
        "2 2 80 50 47 7 7 3 2 tribe=1 name=abcdefghijklmnopqrstuvwx",
        "2 2 80 50 47 7 7 3 2 colour=1",
        "1 2 80 50 47 7 7 3 2 barbarians=1",
    ] {
        assert!(NewGameConfig::from_descriptor(bad).is_err(), "{bad}");
    }
}

#[test]
fn the_default_game_has_no_tribe_and_no_barbarians() {
    let g = Game::generated(config(Options::default()), rules()).unwrap();
    assert_eq!(g.world.seed_word, 0);
    // Every civ has a leader of its colour, whose traits the original's AI reads; the names stay labels.
    let rows = leader_rows(&g.rules);
    for civ in 1..=3 {
        let leader = g.world.ai_state.leader_ids[civ] as usize;
        assert_eq!(rows[leader].colour, civ as i16);
    }
    assert_eq!(g.world.ai_state.leader_ids[4..], [0; 4]);
    assert!(g.world.civs.iter().all(|c| c.style.is_none()));
    assert_eq!(g.world.civ_name(2), "Civilization 2");
    assert_eq!(g.world.city_row(2), None);
}

#[test]
fn every_rival_gets_a_tribe_of_its_slot() {
    let rules = rules();
    for seed in 0..20 {
        let mut c = config(Options {
            bloodlust: false,
            barbarians: 1,
            shape: Default::default(),
            tribes: Tribes::Rivals,
            ..Options::default()
        });
        c.gameplay_seed = seed;
        c.civilizations = 7;
        let g = Game::generated(c, rules.clone()).unwrap();
        assert_eq!(g.world.seed_word, 1);
        for civ in &g.world.civs {
            let leader = g.world.ai_state.leader_ids[usize::from(civ.id)] as usize;
            assert_eq!(leader % 7 + 1, usize::from(civ.id));
            assert_eq!(civ.plural, format!("People {leader}"));
            assert_eq!(civ.style, Some((leader % 4) as u8));
            let female = g.world.ai_state.civ_flags[usize::from(civ.id)] & 0x200 != 0;
            let who = if female { "Woman" } else { "Man" };
            assert_eq!(civ.names[0], format!("{who} {leader}"));
        }
        assert_eq!(g.world.civs.len(), 7);
    }
}

#[test]
fn rivals_vary_with_the_seed_and_sometimes_change_gender() {
    let rules = rules();
    let mut leaders = std::collections::BTreeSet::new();
    let mut flipped = 0;
    let mut pairs = 0;
    for seed in 0..60 {
        let mut c = config(Options {
            bloodlust: false,
            barbarians: 0,
            shape: Default::default(),
            tribes: Tribes::Rivals,
            ..Options::default()
        });
        c.gameplay_seed = seed;
        let g = Game::generated(c, rules.clone()).unwrap();
        let leader = g.world.ai_state.leader_ids[1] as usize;
        leaders.insert(leader);
        let female = g.world.ai_state.civ_flags[1] & 0x200 != 0;
        flipped += usize::from(female != (leader % 2 == 1));
        pairs += 1;
    }
    assert_eq!(leaders, [0, 7, 14].into());
    assert!(flipped > pairs / 6 && flipped < pairs / 2, "{flipped}");
}

#[test]
fn the_players_tribe_takes_its_slot_and_rivals_take_the_others() {
    let rules = rules();
    // Leader 9 has colour 3, outside slots 1..3 only by chance of the rival draw.
    let c = config(player(9));
    assert_eq!(c.tribe_slot(&rules), Some(3));
    let mut seen = std::collections::BTreeSet::new();
    for seed in 0..30 {
        let mut c = c;
        c.gameplay_seed = seed;
        let slots = c.slots(&rules).unwrap();
        assert_eq!(slots.len(), 3);
        assert!(slots.contains(&3));
        seen.extend(slots);
    }
    assert_eq!(seen, (1..8).collect());
    let g = Game::generated(c, rules.clone()).unwrap();
    let me = g.world.civs.iter().find(|e| e.id == 3).unwrap();
    assert_eq!(me.names, ["Ann of 100% Fame", "People 9", "Own 9"]);
    assert_eq!(me.style, Some(3));
    assert_eq!(g.world.ai_state.leader_ids[3], 9);
    assert_ne!(g.world.ai_state.civ_flags[3] & 0x200, 0);
    assert_eq!(g.world.ai_state.alive_mask.count_ones(), 3);
    for u in &g.world.units {
        assert_ne!(g.world.ai_state.alive_mask >> u.owner & 1, 0);
    }
}

#[test]
fn the_defaults_of_a_chosen_tribe_are_the_leaders() {
    let c = config(Options {
        bloodlust: false,
        barbarians: 0,
        shape: Default::default(),
        tribes: Tribes::Player(Player::of(6)),
        ..Options::default()
    });
    let g = Game::generated(c, rules()).unwrap();
    let me = g.world.civs.iter().find(|e| e.id == 7).unwrap();
    assert_eq!((me.names[0].as_str(), me.style), ("Man 6", Some(2)));
    assert_eq!(g.world.ai_state.civ_flags[7] & 0x200, 0);
}

#[test]
fn tribes_need_the_leader_table() {
    let rules = tot_kit::parse_rules(CAMPAIGN);
    assert!(tribes(&rules).is_empty());
    assert!(Game::generated(config(player(1)), rules).is_err());
}

/// The people, the adjective and the titles of the player's own: said, written only when chosen, and kept in a save. The
/// cities are named as the leader's row has them, and the world is the same but for the names.
#[test]
fn a_people_of_ones_own() {
    let plain = config(player(9));
    assert!(!plain.descriptor().contains("people") && !plain.descriptor().contains("titles"));
    let mut c = plain;
    let Tribes::Player(p) = &mut c.options.tribes else {
        panic!()
    };
    p.people = Some(Name::new("Sea, Folk").unwrap());
    p.adjective = Some(Name::new("Salty").unwrap());
    p.titles[2] = Some(Name::new("Old Man, King").unwrap());
    p.titles[6] = Some(Name::new("Speaker").unwrap());
    let line = c.descriptor();
    let words = " people=Sea%2C%20Folk adjective=Salty titles=,,Old%20Man%2C%20King,,,,Speaker";
    assert!(line.contains(words), "{line}");
    assert_eq!(NewGameConfig::from_descriptor(&line).unwrap(), c);
    for wrong in [
        "titles=,,,,,,",
        "titles=King",
        "titles=,,,,,,,a",
        "people=",
        "titles=,,a%0A,,,,",
    ] {
        let other = line.replace("titles=,,Old%20Man%2C%20King,,,,Speaker", wrong);
        assert!(NewGameConfig::from_descriptor(&other).is_err(), "{wrong}");
    }

    let rules = rules();
    let mut s = HumanSession::generated(c, rules.clone(), 3).unwrap();
    let names = s.names_of(3);
    assert_eq!(
        (names.plural.as_str(), names.adjective.as_str()),
        ("Sea, Folk", "Salty")
    );
    assert_eq!(names.leader, "Ann of 100% Fame");
    let title = |s: &HumanSession, civ, g| s.own_title(civ, g).map(String::from);
    assert_eq!(title(&s, 3, 2).as_deref(), Some("Old Man, King"));
    assert_eq!((title(&s, 3, 1), title(&s, 2, 2)), (None, None));
    let founded = |s: &mut HumanSession| {
        let world = &mut s.game_mut().world;
        world.next_city_name(&rules, 3)
    };
    let mut other = HumanSession::generated(plain, rules.clone(), 3).unwrap();
    assert_eq!(founded(&mut s), founded(&mut other));

    let s = HumanSession::generated(c, rules.clone(), 3).unwrap();
    let back = HumanSession::restore(rules, "x", &s.checkpoint("x")).unwrap();
    assert_eq!(back.names_of(3), s.names_of(3));
    assert_eq!(title(&back, 3, 6).as_deref(), Some("Speaker"));
}

/// The chosen leader takes the place of the drawn one (`0x489034`); who is left to the lot gets whom he would have got.
#[test]
fn opponents_are_chosen_for_their_slots() {
    let rules = rules();
    let lot = config(player(9));
    let given = |rivals: &[Option<u8>]| {
        let mut c = lot;
        let Tribes::Player(p) = &mut c.options.tribes else {
            panic!()
        };
        p.rivals[..rivals.len()].copy_from_slice(rivals);
        c
    };
    let leaders = |c| {
        let g = Game::generated(c, rules.clone())?;
        let world = g.world;
        let slots = c.slots(&rules).unwrap();
        let of = |&s: &u8| world.ai_state.leader_ids[usize::from(s)] as u8;
        let names = (1..8).filter_map(|s| world.civs.iter().find(|e| e.id == s));
        let names: Vec<String> = names.map(|e| e.names[1].clone()).collect();
        Ok::<_, String>((slots.iter().map(of).collect::<Vec<u8>>(), names))
    };
    let slots = lot.slots(&rules).unwrap();
    let list = lot.opponents(&rules).unwrap();
    let of: Vec<u8> = list.iter().map(|o| o.0).collect();
    assert_eq!(
        of,
        slots.into_iter().filter(|&s| s != 3).collect::<Vec<_>>()
    );
    let ids: Vec<u8> = list[1].1.iter().map(|t| t.leader).collect();
    assert_eq!(ids, [list[1].0 - 1, list[1].0 + 6, list[1].0 + 13]);

    let (drawn, _) = leaders(lot).unwrap();
    let at = |slot: u8| {
        let slots = lot.slots(&rules).unwrap();
        slots.iter().position(|&s| s == slot).unwrap()
    };
    for &leader in &ids {
        let c = given(&[None, Some(leader)]);
        let (now, names) = leaders(c).unwrap();
        let mut want = drawn.clone();
        want[at(list[1].0)] = leader;
        assert_eq!(now, want);
        assert!(names.contains(&format!("People {leader}")), "{names:?}");
        let line = c.descriptor();
        assert!(line.contains(&format!(" rivals=-,{leader}")), "{line}");
        assert_eq!(NewGameConfig::from_descriptor(&line).unwrap(), c);
        for wrong in [
            "rivals=-",
            "rivals=,1",
            "rivals=1,-",
            "rivals=1,2,3,4,5,6,7",
            "rivals=21",
        ] {
            let other = line.replace(&format!("rivals=-,{leader}"), wrong);
            assert!(NewGameConfig::from_descriptor(&other).is_err(), "{wrong}");
        }
    }
    assert!(!lot.descriptor().contains("rivals"));
    // The one after a chosen one is who he was, whatever the lot.
    for seed in 0..12 {
        let mut lot = lot;
        lot.gameplay_seed = seed;
        let (slots, first) = (
            lot.slots(&rules).unwrap(),
            lot.opponents(&rules).unwrap()[0].clone(),
        );
        let last = slots.iter().rposition(|&s| s != 3).unwrap();
        let mut c = given(&[Some(first.1[0].leader)]);
        c.gameplay_seed = seed;
        assert_eq!(leaders(c).unwrap().0[last], leaders(lot).unwrap().0[last]);
    }
    // One of another slot, and one more than there are.
    assert!(leaders(given(&[Some(ids[0])])).is_err());
    assert!(leaders(given(&[None, None, Some(1)])).is_err());
    assert!(config(Options::default()).opponents(&rules).is_err());
}

#[test]
fn a_tribe_session_replays_from_its_checkpoint() {
    let rules = rules();
    let c = config(player(9));
    for wrong in 1..8 {
        if wrong != 3 {
            assert!(HumanSession::generated(c, rules.clone(), wrong).is_err());
        }
    }
    let mut s = HumanSession::generated(c, rules.clone(), 3).unwrap();
    s.advance(10_000);
    let text = s.checkpoint("x");
    assert!(text.contains(&format!("setup {}\nhuman 3\n", c.descriptor())));
    let restored = HumanSession::restore(rules, "x", &text).unwrap();
    assert_eq!(restored.checkpoint("x"), text);
    assert_eq!(restored.score_names().0, "Ann of 100% Fame");
    assert_eq!(restored.score_names().1, "People 9");
}

#[test]
fn a_tribe_campaign_replays_and_differs_from_the_plain_one() {
    let rules = rules();
    let c = config(Options {
        bloodlust: false,
        barbarians: 3,
        shape: Default::default(),
        tribes: Tribes::Rivals,
        ..Options::default()
    });
    let mut a = Campaign::with_policy(c, rules.clone(), AiPolicy::BuiltIn1).unwrap();
    a.advance(5).unwrap();
    let b = Campaign::restore(rules.clone(), &a.checkpoint()).unwrap();
    assert_eq!(b.checkpoint(), a.checkpoint());
    let plain =
        Campaign::with_policy(config(Options::default()), rules, AiPolicy::BuiltIn1).unwrap();
    assert!(!plain.checkpoint().contains("tribes"));
}

#[test]
fn a_restarted_tribe_takes_a_name_no_living_tribe_has() {
    let rules = rules();
    let c = config(player(9));
    let mut g = Game::generated(c, rules.clone()).unwrap();
    let victim = c
        .slots(&rules)
        .unwrap()
        .into_iter()
        .find(|&s| s != 3)
        .unwrap();
    let old = g.world.civ_name(victim);
    for u in g.world.units.iter_mut().filter(|u| u.owner == victim) {
        u.id = 0;
    }
    g.world.ai_state.alive_mask &= !(1 << victim);
    let mut uses = crate::restart::initial_uses(&g.world, &g.rules, 1 << victim | 1 << 3);
    assert!(crate::restart::restart(
        &mut g.world,
        &rules,
        victim,
        &mut uses
    ));
    let new = g.world.civs.iter().find(|e| e.id == victim).unwrap();
    assert_ne!(new.plural, old);
    let leader = g.world.ai_state.leader_ids[usize::from(victim)] as usize;
    assert_eq!(new.style, Some((leader % 4) as u8));
    assert_eq!(leader % 7 + 1, usize::from(victim));
    let living: Vec<_> = g.world.civs.iter().filter(|e| e.id != victim).collect();
    assert!(living.iter().all(|e| e.plural != new.plural));
}

#[test]
fn a_new_civ_takes_its_leaders_name_or_the_label_of_its_slot() {
    let rules = rules();
    for (options, named) in [(player(9), true), (Options::default(), false)] {
        let mut g = Game::generated(config(options), rules.clone()).unwrap();
        g.world.civs.retain(|c| c.id != 6);
        g.world.ai_state.leader_ids[6] = 12;
        name_new_civ(&mut g.world, &rules, 6);
        let wanted = if named { "People 12" } else { "Civilization 6" };
        assert_eq!(g.world.civ_name(6), wanted);
        // The list stays in slot order.
        assert!(g.world.civs.windows(2).all(|w| w[0].id < w[1].id));
        // An entry the slot already has is left alone without tribes.
        let before = g.world.civs.clone().len();
        name_new_civ(&mut g.world, &rules, 6);
        assert_eq!(g.world.civs.len(), before);
    }
}

#[test]
fn the_city_row_follows_the_style_and_then_the_eras() {
    const AUTOMOBILE: usize = 5;
    const ELECTRONICS: usize = 24;
    const INDUSTRIALIZATION: usize = 37;
    const INVENTION: usize = 38;
    let mut g = Game::generated(config(player(9)), rules()).unwrap();
    assert_eq!(g.world.city_row(3), Some(3));
    let learn = |g: &mut Game, a: usize| g.world.techs[3][a / 8] |= 1 << (a % 8);
    learn(&mut g, INVENTION);
    assert_eq!(g.world.city_row(3), Some(6));
    learn(&mut g, INDUSTRIALIZATION);
    assert_eq!(g.world.city_row(3), Some(4));
    learn(&mut g, AUTOMOBILE);
    assert_eq!(g.world.city_row(3), Some(4));
    learn(&mut g, ELECTRONICS);
    assert_eq!(g.world.city_row(3), Some(5));
}

/// The log of a game without choices: its setup line keeps version 1 and the rules fingerprint has not
/// moved. The initial state did twice: with the original's site values and leaders (goal row 3), and with what
/// the civs start with (row 22).
#[test]
fn a_default_game_is_the_same_as_before_the_choices() {
    let rules = tot_kit::parse_rules(CAMPAIGN);
    let g = Game::generated(config(Options::default()), rules).unwrap();
    assert_eq!(
        g.log(),
        "totengine-generated-orderlog 1\nsetup 1 2 80 50 47 7 7 3 2\n\
         rules 9535 1ccad4603a4ff062 initial 41c28e0b60df581a\n"
    );
}

#[test]
fn barbarian_activity_reaches_the_world() {
    let rules = rules();
    for (level, arrive) in [(0, false), (3, true)] {
        let mut g = Game::generated(
            config(Options {
                bloodlust: false,
                barbarians: level,
                shape: Default::default(),
                tribes: Tribes::None,
                ..Options::default()
            }),
            rules.clone(),
        )
        .unwrap();
        let mut created = 0;
        for turn in 1..400 {
            g.world.turn = turn;
            created += g.world.barbarian_arrivals(&rules).len();
        }
        assert_eq!(created > 0, arrive, "level {level}: {created}");
    }
}

/// Give civ 2 eight cities and capture its capital for civ 1, which starts a civil war; returns
/// the new civ's slot.
fn start_civil_war(w: &mut crate::WorldState, rules: &Rules) -> u8 {
    let sites: Vec<(u16, u16)> = (0..w.map.stored_h as u16)
        .flat_map(|y| (0..w.map.stored_w as u16).map(move |x| (2 * x + (y & 1), y)))
        .filter(|&(x, y)| w.map.terrain_at(x, y) != Some(10))
        .step_by(37)
        .take(8)
        .collect();
    for &(x, y) in &sites {
        w.create_city(rules, 2, x, y).unwrap();
    }
    w.refresh_city_statistics();
    w.ai_state.power_ranks = [0, 1, 7, 3, 4, 5, 6, 0];
    w.ai_state.power_reference = 1;
    let capital = w
        .cities
        .iter()
        .position(|c| c.has_building(crate::founding::PALACE))
        .unwrap();
    let alive = w.ai_state.alive_mask;
    let ctx = w.capture_context(2);
    w.capital_phase(rules, capital, 1, 0, &ctx);
    let born = w.ai_state.alive_mask & !alive;
    assert_eq!(born.count_ones(), 1, "a civil war");
    born.trailing_zeros() as u8
}

#[test]
fn a_civil_war_names_the_new_civ_after_its_leader() {
    let rules = rules();
    let c = config(Options {
        bloodlust: false,
        tribes: Tribes::Rivals,
        ..Options::default()
    });
    let mut g = Game::generated(c, rules.clone()).unwrap();
    let new = start_civil_war(&mut g.world, &rules);
    let w = &g.world;
    let leader = w.ai_state.leader_ids[usize::from(new)] as usize;
    assert_eq!(w.civ_name(new), format!("People {leader}"));
    assert!(w
        .civs
        .iter()
        .filter(|c| c.id != new)
        .all(|c| c.plural != w.civ_name(new)));
}

/// #771: without tribes the new civ is labelled like the others, and can be a contact.
#[test]
fn a_civil_war_without_tribes_labels_the_new_civ() {
    let rules = rules();
    let mut s = HumanSession::generated(config(Options::default()), rules.clone(), 1).unwrap();
    settle(&mut s);
    let mut new = 0;
    s.edit_world_for_tests(|w, _| {
        new = start_civil_war(w, &rules);
        w.diplomacy[1][usize::from(new)] |= 1;
    });
    assert!(new > 3, "a slot the game started without: {new}");
    let label = format!("Civilization {new}");
    let (name, names, ordered) = peek(&mut s, |w| {
        let entry = w.civs.iter().find(|e| e.id == new).unwrap();
        (
            w.civ_name(new),
            entry.names.clone(),
            w.civs.windows(2).all(|p| p[0].id < p[1].id),
        )
    });
    assert_eq!(
        (name.as_str(), names),
        (label.as_str(), vec![label.clone()])
    );
    assert!(ordered);
    let contacts = s.view().contacts;
    assert!(
        contacts
            .iter()
            .any(|k| k.civilization == new && k.name == label),
        "{contacts:?}"
    );
}

/// A damaged setup with more civilizations than slots is refused, not drawn for ever.
#[test]
fn too_many_civilizations_are_refused_and_never_hang() {
    let (done, wait) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let rules = rules();
        let good = config(player(9));
        let checkpoint = HumanSession::generated(good, rules.clone(), 3)
            .unwrap()
            .checkpoint("x");
        for civilizations in [8, 255, 0, 1] {
            let mut c = good;
            c.civilizations = civilizations;
            let read = NewGameConfig::from_descriptor(&c.descriptor()).unwrap();
            assert!(c.slots(&rules).is_err());
            assert!(HumanSession::generated(read, rules.clone(), 3).is_err());
            assert!(Game::generated_human(read, rules.clone(), 3).is_err());
            let damaged = checkpoint.replace(&good.descriptor(), &c.descriptor());
            assert_ne!(damaged, checkpoint);
            let why = HumanSession::restore(rules.clone(), "x", &damaged)
                .err()
                .unwrap();
            assert!(why.contains("2..7 civilizations"), "{why}");
        }
        done.send(()).unwrap();
    });
    wait.recv_timeout(std::time::Duration::from_secs(60))
        .expect("the slot draw did not end");
}

/// 23 characters, as the original's one byte per letter allows.
#[test]
fn a_leader_name_is_counted_in_characters() {
    let name = "é".repeat(23);
    assert_eq!(Name::new(&name).unwrap().as_str(), name);
    assert!(Name::new(&"é".repeat(24)).is_err());
    for bad in ["Ann\n", "A\u{7f}nn", "\u{85}", "", "  "] {
        assert!(Name::new(bad).is_err(), "{bad:?}");
    }
    let mut c = config(player(9));
    let Tribes::Player(mut p) = c.options.tribes else {
        unreachable!()
    };
    p.name = Some(Name::new(&name).unwrap());
    c.options.tribes = Tribes::Player(p);
    assert_eq!(NewGameConfig::from_descriptor(&c.descriptor()).unwrap(), c);
}

/// A new civ between two others takes its place in the list, with and without tribes.
#[test]
fn a_new_civ_keeps_the_civilizations_in_slot_order() {
    let rules = rules();
    for tribes in [Tribes::None, Tribes::Rivals] {
        let c = config(Options {
            bloodlust: false,
            tribes,
            ..Options::default()
        });
        let mut w = Game::generated(c, rules.clone()).unwrap().world;
        w.civs.retain(|e| e.id != 2);
        name_new_civ(&mut w, &rules, 2);
        let ids: Vec<u8> = w.civs.iter().map(|e| e.id).collect();
        assert_eq!(ids, [1, 2, 3], "{tribes:?}");
        assert!(!w.civ_name(2).is_empty());
    }
}

#[test]
fn world_shape_words_round_trip_and_the_neutral_setting_adds_none() {
    let c = config(Options {
        bloodlust: false,
        shape: Shape {
            form: -1,
            climate: 1,
            temperature: -1,
            age: 1,
            ..Shape::default()
        },
        ..Options::default()
    });
    let text = c.descriptor();
    assert_eq!(
        text,
        "2 2 80 50 47 7 7 3 2 form=-1 climate=1 temperature=-1 age=1"
    );
    assert_eq!(NewGameConfig::from_descriptor(&text).unwrap(), c);
    for bad in ["form=2", "form=0", "age=-2", "climate=x"] {
        let text = format!("2 2 80 50 47 7 7 3 2 {bad}");
        assert!(NewGameConfig::from_descriptor(&text).is_err(), "{bad}");
    }
    let g = Game::generated(c, rules()).unwrap();
    let plain = Game::generated(config(Options::default()), rules()).unwrap();
    assert_ne!(g.world.map.terrain, plain.world.map.terrain);
}

/// The open demo's table has one colour for every leader.
#[test]
fn a_table_of_one_colour_gives_each_slot_three_leaders() {
    let mut text = String::from("\n@LEADERS\n");
    for i in 0..21 {
        text.push_str(&format!(
            "Man {i}, Woman {i}, 0, 1, 0, People {i}, Own {i}, 0, 0, 0\n"
        ));
    }
    let rules = tot_kit::parse_rules(&format!("{CAMPAIGN}{text}"));
    let list = tribes(&rules);
    assert!(list
        .iter()
        .enumerate()
        .all(|(i, t)| usize::from(t.slot) == i % 7 + 1));
    let g = Game::generated(config(player(1)), rules).unwrap();
    assert!(g.world.civs.iter().all(|c| c.style.is_some()));
}

/// The player's tribe in `slot` (leader `slot - 1` has that colour), default look.
fn seated(slot: u8, civilizations: u8, seed: u32) -> NewGameConfig {
    let mut c = config(Options {
        bloodlust: false,
        tribes: Tribes::Player(Player::of(slot - 1)),
        ..Options::default()
    });
    c.civilizations = civilizations;
    c.gameplay_seed = seed;
    c
}

fn send(s: &mut HumanSession, command: Command) {
    let view = s.view();
    s.submit(Request {
        civ: view.observation.civ,
        revision: view.revision,
        id: s.next_request_id().unwrap(),
        command,
    })
    .unwrap();
}

/// Answer the research choices, then run the opponents until the human or the end.
fn settle(s: &mut HumanSession) {
    for _ in 0..4000 {
        if s.phase() == Phase::Opponents {
            assert!(s.advance(64) > 0);
        } else if let Some(Decision::Research { id, available, .. }) = s.view().decision {
            send(
                s,
                Command::Research {
                    decision: id,
                    advance: available[0],
                },
            );
        } else {
            return;
        }
    }
    panic!("the opponents never returned control");
}

fn peek<T>(s: &mut HumanSession, read: impl FnOnce(&crate::WorldState) -> T) -> T {
    let mut out = None;
    s.edit_world_for_tests(|w, _| out = Some(read(w)));
    out.unwrap()
}

#[test]
fn a_human_in_any_slot_plays_saves_and_replays_with_gaps_between_the_civs() {
    let rules = rules();
    for slot in 1..=7u8 {
        for civilizations in [2, 3, 7] {
            let c = seated(slot, civilizations, 11 + u32::from(slot));
            let slots = c.slots(&rules).unwrap();
            assert!(slots.contains(&slot));
            let mut s =
                HumanSession::generated_with_policy(c, rules.clone(), slot, AiPolicy::BuiltIn1)
                    .unwrap();
            settle(&mut s);
            for _ in 0..4 {
                assert_eq!(s.phase(), Phase::Human, "slot {slot} of {slots:?}");
                send(&mut s, Command::EndTurn);
                settle(&mut s);
            }
            assert_eq!(s.view().observation.turn, 5, "slot {slot} of {slots:?}");
            let checkpoint = s.checkpoint("x");
            let restored = HumanSession::restore(rules.clone(), "x", &checkpoint).unwrap();
            assert_eq!(restored.view(), s.view());
            assert_eq!(restored.checkpoint("x"), checkpoint);
            // Every civ of the game is still in it, and each rival has moved its own units.
            let (alive, moved) = peek(&mut s, |w| {
                let moved: Vec<u8> = slots
                    .iter()
                    .copied()
                    .filter(|&c| {
                        w.cities.iter().any(|k| k.owner == u16::from(c))
                            || w.units.iter().any(|u| u.owner == c && u.moved)
                    })
                    .collect();
                (w.living_civs(), moved)
            });
            assert_eq!(alive, slots, "slot {slot}");
            assert!(
                slots
                    .iter()
                    .filter(|&&c| c != slot)
                    .all(|c| moved.contains(c)),
                "slot {slot}: {slots:?} moved {moved:?}"
            );
        }
    }
}

#[test]
fn every_ending_and_a_restart_work_from_a_later_slot() {
    let rules = rules();
    for slot in [1, 4, 7] {
        let start = || {
            let c = seated(slot, 3, 5);
            let mut s =
                HumanSession::generated_with_policy(c, rules.clone(), slot, AiPolicy::BuiltIn1)
                    .unwrap();
            settle(&mut s);
            (s, c.slots(&rules).unwrap())
        };
        let remove = |w: &mut crate::WorldState, civ: u8| {
            for u in w.units.iter_mut().filter(|u| u.owner == civ) {
                u.id = 0;
            }
            for k in w.cities.iter_mut().filter(|k| k.owner == u16::from(civ)) {
                k.city_id = 0;
            }
        };
        let cause = |s: &HumanSession| s.view().ending.map(|e| e.cause);

        let (mut s, _) = start();
        send(&mut s, Command::Retire);
        assert_eq!(cause(&s), Some(Cause::Retired));
        let checkpoint = s.checkpoint("x");
        let restored = HumanSession::restore(rules.clone(), "x", &checkpoint).unwrap();
        assert_eq!(restored.view(), s.view());

        // Rivals die with no restart: a conquest.
        let (mut s, slots) = start();
        s.edit_world_for_tests(|w, _| {
            w.game_flags |= 0x100;
            for &civ in slots.iter().filter(|&&c| c != slot) {
                remove(w, civ);
            }
        });
        send(&mut s, Command::EndTurn);
        settle(&mut s);
        assert_eq!(cause(&s), Some(Cause::Conquest), "slot {slot}");

        // The human dies: a defeat. Every code path that kills is followed by
        // `check_endings`, which this calls as they do.
        let mut g = Game::generated_human(seated(slot, 3, 5), rules.clone(), slot).unwrap();
        remove(&mut g.world, slot);
        g.check_endings();
        let report = g.ending().map(|e| e.cause);
        assert_eq!(report, Some(Cause::Defeat), "slot {slot}");

        // A rival dies and a new tribe of its slot takes over, under another name.
        let (mut s, slots) = start();
        let rival = *slots.iter().find(|&&c| c != slot).unwrap();
        let old = peek(&mut s, |w| w.civ_name(rival));
        s.edit_world_for_tests(|w, _| remove(w, rival));
        for _ in 0..3 {
            send(&mut s, Command::EndTurn);
            settle(&mut s);
        }
        assert_eq!(cause(&s), None);
        let (alive, name, leader, others) = peek(&mut s, |w| {
            let others: Vec<String> = w
                .living_civs()
                .into_iter()
                .filter(|&c| c != rival)
                .map(|c| w.civ_name(c))
                .collect();
            (
                w.living_civs(),
                w.civ_name(rival),
                w.ai_state.leader_ids[usize::from(rival)],
                others,
            )
        });
        assert_eq!(alive, slots, "slot {slot}");
        assert_ne!(name, old);
        assert_eq!(leader % 7 + 1, i16::from(rival));
        assert!(!others.contains(&name));
    }
}

#[test]
fn a_campaign_with_gaps_between_its_civs_resumes_equally() {
    let rules = rules();
    for slot in [5, 7] {
        let c = seated(slot, 3, 9);
        let mut a = Campaign::with_policy(c, rules.clone(), AiPolicy::BuiltIn1).unwrap();
        a.advance(6).unwrap();
        let saved = a.checkpoint();
        let mut b = Campaign::restore(rules.clone(), &saved).unwrap();
        a.advance(3).unwrap();
        b.advance(3).unwrap();
        assert_eq!(a.checkpoint(), b.checkpoint());
    }
}

/// A tribe that takes a dead one's place names its cities from the first again.
#[test]
fn a_new_tribe_names_from_the_first() {
    let c = config(player(9));
    let mut g = Game::generated(c, rules()).unwrap();
    let victim = *c
        .slots(&rules())
        .unwrap()
        .iter()
        .find(|&&s| s != 3)
        .unwrap();
    for u in g.world.units.iter_mut().filter(|u| u.owner == victim) {
        u.id = 0;
    }
    g.world.ai_state.alive_mask &= !(1 << victim);
    g.world.name_counters = [7; 21];
    let mut uses = [0; LEADERS];
    let rules = rules();
    assert!(crate::restart::restart(
        &mut g.world,
        &rules,
        victim,
        &mut uses
    ));
    let leader = g.world.ai_state.leader_ids[usize::from(victim)] as usize;
    let mut left = [7; 21];
    left[leader] = 0;
    assert_eq!(g.world.name_counters, left);
}

/// The custom features are words of the setup line and bits of the options, each alone; a save has them again.
#[test]
fn the_custom_features_are_bits_of_the_options() {
    let with = |change: fn(&mut Options)| {
        let mut options = Options::default();
        change(&mut options);
        config(options)
    };
    for (c, word, flags) in [
        (with(|_| {}), "", 0x10),
        (with(|o| o.simple_combat = true), " combat=simple", 0),
        (with(|o| o.shape.flat = true), " world=flat", 0x8010),
        (with(|o| o.no_restart = true), " restart=0", 0x110),
        (with(|o| o.bloodlust = true), " race=0", 0x90),
        (with(|o| o.start = 1), " start=1", 0x10),
        (with(|o| o.start = 2), " start=2", 0x10),
    ] {
        let line = c.descriptor();
        assert!(line.ends_with(&format!(" 3 2{word}")), "{line}");
        assert_eq!(NewGameConfig::from_descriptor(&line).unwrap(), c);
        let mut s = HumanSession::generated_with_policy(c, rules(), 1, AiPolicy::BuiltIn1).unwrap();
        assert_eq!(s.game_mut().world.game_flags, flags);
        s.ask_corrections().unwrap();
        // The gunpowder of the later landings goes with every one of them.
        assert_eq!(s.game_mut().world.game_flags, flags | 1);
        let flat = s.corrections_in_force() & crate::movement::FLAT_EDGES != 0;
        assert_eq!(flat, flags & 0x8000 != 0);
        let text = s.checkpoint("x");
        let mut again = HumanSession::restore_with(rules(), "x", &text, None).unwrap();
        assert_eq!(again.game_mut().world.game_flags, flags | 1);
        assert_eq!(again.checkpoint("x"), text);
    }
    let all = with(|o| {
        (o.simple_combat, o.shape.flat) = (true, true);
        (o.no_restart, o.bloodlust) = (true, true);
    });
    let line = all.descriptor();
    assert!(
        line.ends_with(" race=0 combat=simple world=flat restart=0"),
        "{line}"
    );
    assert_eq!(NewGameConfig::from_descriptor(&line).unwrap(), all);
    for wrong in [
        "combat=hard",
        "world=round",
        "restart=1",
        "start=0",
        "start=3",
    ] {
        assert!(NewGameConfig::from_descriptor(&format!("2 2 80 50 47 7 7 3 2 {wrong}")).is_err());
    }
}
