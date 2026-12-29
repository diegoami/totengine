use super::*;
use crate::ai::AiV1;
use crate::campaign::{AiPolicy, Campaign};
use crate::newgame::NewGameConfig;
use crate::player::{Game, Player};
use crate::victory::Cause;

const CAMPAIGN: &str = include_str!("../../tests/fixtures/campaign-rules.txt");

/// Twenty-one leaders, leader `i` of colour `colour(i)`, male and female names, trait by `i`.
fn leaders(colour: impl Fn(usize) -> usize) -> String {
    let mut text = String::from("\n@LEADERS\n");
    for i in 0..21 {
        text.push_str(&format!(
            "Man {i}, Woman {i}, {}, {}, 0, People {i}, Own {i}, 0, 0, {}\n",
            i % 2,
            colour(i),
            i % 3,
        ));
    }
    text
}

fn rules_with(extra: &str) -> Rules {
    tot_kit::parse_rules(&format!("{CAMPAIGN}{extra}"))
}

pub(crate) fn rules() -> Rules {
    rules_with(&leaders(|i| i % 7 + 1))
}

fn config(civilizations: u8) -> NewGameConfig {
    NewGameConfig {
        civilizations,
        gameplay_seed: 7,
        world: crate::worldgen::WorldConfig {
            seed: 7,
            ..Default::default()
        },
        ..NewGameConfig::default()
    }
}

pub(crate) fn game(civilizations: u8, rules: Rules) -> Game {
    let mut g = Game::generated(config(civilizations), rules).unwrap();
    for civ in 1..=civilizations {
        g.players[usize::from(civ)] = Some(Box::new(AiV1::new(&g.rules, 7, civ)));
    }
    g
}

/// The civ loses every unit and city, without anybody noticing yet.
pub(crate) fn wipe(g: &mut Game, civ: u8) {
    for u in g.world.units.iter_mut().filter(|u| u.owner == civ) {
        u.id = 0;
    }
    for c in g.world.cities.iter_mut() {
        if c.owner & 15 == u16::from(civ) {
            c.city_id = 0;
        }
    }
}

fn units_of(g: &Game, civ: u8) -> Vec<&Unit> {
    g.world
        .units
        .iter()
        .filter(|u| u.id != 0 && u.owner == civ)
        .collect()
}

#[test]
fn a_destroyed_tribe_is_restarted_in_its_slot() {
    let mut g = game(3, rules());
    let taken = g.world.ai_state.leader_ids[2];
    g.world.diplomacy[1][2] = 0x2005;
    g.world.diplomacy[2][1] = 0x2005;
    g.world.treasury[2] = 90;
    g.world.governments[2] = 4;
    g.world.research[2].progress = 17;
    g.world.techs[2] = [0xff; 32];
    g.world.free_research[2] = 5;
    g.world.ai_state.city_landmasses[2][3] = 1;
    g.world.ai_state.landmass_flags[2][3] = 1;
    g.world.tax_rates[2] = 0;
    g.world.ai_state.alive_mask &= !0b100;
    g.world.ai_state.reputation[2] = 3;
    g.world.ai_state.leader_ids = [0, 0, 1, 2, 0, 0, 0, 0];
    g.world.map.visible.iter_mut().for_each(|t| *t |= 0b100);
    g.world.map.known_improvements[1]
        .iter_mut()
        .for_each(|t| *t = 3);
    wipe(&mut g, 2);
    let tiles = g.world.map.visible.len();
    g.check_endings();

    assert_eq!(g.world.living_civs(), [1, 2, 3]);
    assert_eq!(g.ending(), None);
    let units = units_of(&g, 2);
    assert_eq!(units.len(), 1, "one unit before turn 20");
    let u = units[0];
    assert_eq!(g.rules.unit_role(usize::from(u.type_id)), Some(5));
    assert_eq!((u.home, u.damage, u.veteran), (crate::NO_HOME, 0, false));
    assert!(u.moves_left > 0);
    // The record is the initializer's.
    assert_eq!(
        g.world.diplomacy[1][2], 0,
        "no contact or treaty carries over"
    );
    assert_eq!(g.world.diplomacy[2][1], 0);
    assert_eq!(g.world.treasury[2], 0);
    assert_eq!(g.world.governments[2], 1);
    // As at the start of a game one advance is counted, and none known (`0x5f68b8 = 1`).
    let record = tot_kit::ResearchState {
        acquired: 1,
        ..Default::default()
    };
    assert_eq!(g.world.research[2], record);
    assert_eq!(g.world.techs[2], [0; 32]);
    assert_eq!(g.world.free_research[2], 0);
    assert_eq!(g.world.ai_state.city_landmasses[2], [0; 256]);
    assert_eq!(g.world.ai_state.landmass_flags[2], [0; 256]);
    assert_eq!(g.world.ai_state.reputation[2], 0);
    assert!(g.world.ai_state.attitudes[1][2] >= 10);
    assert_eq!(
        g.world.ai_state.attitudes[1][2],
        g.world.ai_state.attitudes[2][1]
    );
    assert!(g.world.ai_state.alive_mask & 0b100 != 0);
    // A new leader of the slot's colour (2), not the one the game began with, and its rates.
    let leader = g.world.ai_state.leader_ids[2];
    assert_eq!(leader % 7 + 1, 2);
    assert_ne!(leader, taken);
    assert_eq!(g.world.science_rates[2], (leader % 3 + 3) as u8);
    assert_eq!(g.world.tax_rates[2], 9 - g.world.science_rates[2]);
    // The map is hidden but for the start, and nothing is remembered.
    let seen = g
        .world
        .map
        .visible
        .iter()
        .filter(|&&t| t & 0b100 != 0)
        .count();
    assert!(seen > 0 && seen <= 21 && seen < tiles, "{seen}");
    assert!(g.world.map.known_improvements[1].iter().all(|&t| t == 0));
    assert!(g.players[2].is_none(), "the old tribe's plans go with it");
    assert_eq!(g.restarts(2), 1);
    assert_eq!(g.restarts(1), 0);
    // A generated game keeps its labels.
    assert_eq!(g.world.civ_name(2), "Civilization 2");
}

#[test]
fn other_civs_forget_the_old_tribes_cities_knowledge() {
    let mut g = game(2, rules());
    let settler = g.world.units.iter().position(|u| u.owner == 1).unwrap();
    let city = g.world.found_city(&g.rules, settler).unwrap();
    g.world.cities[city].known_to |= 0b100;
    g.end.standing_for_tests(0b110);
    wipe(&mut g, 2);
    g.check_endings();
    assert_eq!(g.world.cities[city].known_to & 0b100, 0);
}

#[test]
fn a_named_game_takes_the_new_leaders_names() {
    let mut g = game(2, rules());
    for c in &mut g.world.civs {
        c.plural = format!("Scenario people {}", c.id);
    }
    wipe(&mut g, 2);
    g.check_endings();
    let leader = g.world.ai_state.leader_ids[2];
    let civ = g.world.civs.iter().find(|c| c.id == 2).unwrap();
    assert_eq!(civ.plural, format!("People {leader}"));
    let female = g.world.ai_state.civ_flags[2] & 0x200 != 0;
    let who = if female { "Woman" } else { "Man" };
    assert_eq!(
        civ.names,
        [
            format!("{who} {leader}"),
            format!("People {leader}"),
            format!("Own {leader}")
        ]
    );
}

#[test]
fn the_no_restart_bit_keeps_the_slot_dead() {
    let mut g = game(3, rules());
    g.world.game_flags |= 0x100;
    wipe(&mut g, 2);
    g.check_endings();
    assert_eq!(g.world.living_civs(), [1, 3]);
    assert_eq!(g.world.ai_state.alive_mask & 0b100, 0);
    assert!(g.players[2].is_some(), "no new tribe, nothing to replace");
    assert_eq!(g.restarts(2), 0);
    assert_eq!(g.ending(), None, "two civilizations are left");
}

#[test]
fn a_failed_restart_then_counts_for_conquest() {
    let mut g = game(2, rules());
    g.world.game_flags |= 0x100;
    wipe(&mut g, 2);
    g.check_endings();
    let ending = g.ending().unwrap();
    assert_eq!((ending.cause, ending.civ), (Cause::Conquest, Some(1)));
}

#[test]
fn no_tribe_starts_after_the_turn_limit() {
    // `350 - 35 * difficulty` is 280 at difficulty 2.
    for (turn, restarted) in [(280, true), (281, false)] {
        let mut g = game(2, rules());
        g.world.turn = turn;
        wipe(&mut g, 2);
        g.check_endings();
        assert_eq!(g.restarts(2) == 1, restarted, "turn {turn}");
        assert_eq!(g.ending().is_none(), restarted);
    }
}

#[test]
fn a_late_tribe_gets_more_units_where_no_human_sees() {
    let extra = format!(
        "{}\n@INITIAL_SETTINGS\n{}",
        leaders(|i| i % 7 + 1),
        "0, 0, 2\n".repeat(21)
    );
    for (turn, expected) in [(20, vec![0]), (21, vec![0, 0]), (41, vec![0, 0, 2])] {
        let mut g = game(2, rules_with(&extra));
        g.world.turn = turn;
        wipe(&mut g, 2);
        g.check_endings();
        let mut kinds: Vec<u8> = units_of(&g, 2).iter().map(|u| u.type_id).collect();
        kinds.sort_unstable();
        assert_eq!(kinds, expected, "turn {turn}");
    }
}

#[test]
fn a_slot_without_a_leader_stays_dead() {
    // Every leader has colour 1: civ 2 has none.
    let mut g = game(3, rules_with(&leaders(|_| 1)));
    wipe(&mut g, 2);
    g.check_endings();
    assert_eq!(g.world.living_civs(), [1, 3]);
    assert_eq!(g.restarts(2), 0);
}

#[test]
fn a_leader_used_before_fails_the_restart() {
    // All three leaders of colour 2 have been used 200 times: the roll `rand() % 201` is not 0.
    let mut g = game(2, rules());
    for l in [1, 8, 15] {
        for _ in 0..200 {
            g.end.mark_leader_for_tests(l);
        }
    }
    wipe(&mut g, 2);
    g.check_endings();
    assert_eq!(g.restarts(2), 0);
    assert_eq!(g.ending().unwrap().cause, Cause::Conquest);
}

#[test]
fn no_start_position_keeps_the_slot_dead() {
    let mut g = game(2, rules());
    g.world.map.terrain.iter_mut().for_each(|t| *t = 10);
    wipe(&mut g, 2);
    g.check_endings();
    assert_eq!(g.restarts(2), 0);
    assert_eq!(g.ending().unwrap().cause, Cause::Conquest);
}

#[test]
fn the_human_is_never_restarted() {
    let mut g = game(3, rules());
    g.world.human_mask = 0b100;
    g.world.map.visible.iter_mut().for_each(|t| *t |= 0b100);
    wipe(&mut g, 2);
    g.check_endings();
    assert_eq!(g.ending().unwrap().cause, Cause::Defeat);
    assert_eq!(g.world.living_civs(), [1, 3]);
    assert!(
        g.world.map.visible.iter().all(|&t| t & 0b100 != 0),
        "the human keeps the map"
    );
}

#[test]
fn the_barbarians_are_never_restarted() {
    let mut g = game(2, rules());
    let before = g.world.checksum();
    let mut uses = [0; LEADERS];
    assert!(!restart(&mut g.world, &g.rules, 0, &mut uses));
    assert_eq!(uses, [0; LEADERS]);
    assert_eq!(g.world.living_civs(), [1, 2]);
    assert_eq!(g.world.checksum(), before);
}

#[test]
fn two_destructions_in_one_round_both_restart() {
    let mut g = game(3, rules());
    wipe(&mut g, 2);
    wipe(&mut g, 3);
    g.check_endings();
    assert_eq!(g.world.living_civs(), [1, 2, 3]);
    assert_eq!((g.restarts(2), g.restarts(3)), (1, 1));
    assert_eq!(g.ending(), None);
    let at: Vec<(u16, u16)> = [2, 3]
        .iter()
        .flat_map(|&c| units_of(&g, c).into_iter().map(|u| (u.x, u.y)))
        .collect();
    assert_ne!(at[0], at[1]);
}

#[test]
fn two_destructions_with_no_restart_are_a_conquest() {
    let mut g = game(3, rules());
    g.world.game_flags |= 0x100;
    wipe(&mut g, 2);
    wipe(&mut g, 3);
    g.check_endings();
    let ending = g.ending().unwrap();
    assert_eq!((ending.cause, ending.civ), (Cause::Conquest, Some(1)));
}

#[test]
fn one_restart_and_one_failure_leave_the_game_on() {
    // Civ 3 has no leader of its colour; civ 2 has.
    let mut g = game(3, rules_with(&leaders(|i| 1 + i % 2)));
    wipe(&mut g, 2);
    wipe(&mut g, 3);
    g.check_endings();
    assert_eq!(g.world.living_civs(), [1, 2]);
    assert_eq!(g.ending(), None);
}

#[test]
fn boot_counts_one_leader_per_civ() {
    let g = game(2, rules());
    let mut world = g.world.clone();
    world.ai_state.leader_ids = [0, 7, 15, 0, 0, 0, 0, 0];
    let uses = initial_uses(&world, &g.rules, 0b110);
    let taken: Vec<usize> = (0..LEADERS).filter(|&l| uses[l] != 0).collect();
    // Leader 7 is of colour 1 and leader 15 of colour 2.
    assert_eq!(taken, [7, 15]);
    // A leader of another colour: the first of the civ's own.
    world.ai_state.leader_ids = [0, 1, 0, 0, 0, 0, 0, 0];
    let uses = initial_uses(&world, &g.rules, 0b110);
    let taken: Vec<usize> = (0..LEADERS).filter(|&l| uses[l] != 0).collect();
    assert_eq!(taken, [0, 1]);
}

#[test]
fn rules_without_leaders_give_each_civ_three() {
    let rows = leader_rows(&rules_with(""));
    for civ in 1..=7i16 {
        assert_eq!(rows.iter().filter(|r| r.colour == civ).count(), 3);
    }
}

/// The destruction comes through orders, so a replay of the log meets it again.
#[test]
fn an_order_log_replays_the_restart() {
    let mut g = game(2, rules());
    let settler = g.world.units.iter().position(|u| u.owner == 2).unwrap();
    let unit_id = g.world.units[settler].id;
    let cfg = config(2);
    g.world.begin_civ_turn(&g.rules, 2);
    g.submit(2, crate::player::Order::Disband { unit: settler });
    assert!(g.world.units[settler].id != unit_id);
    assert_eq!(g.restarts(2), 1);
    g.close_turn();
    let replayed = Game::replay_generated(cfg, rules(), g.log()).unwrap();
    assert_eq!(replayed.world.checksum(), g.world.checksum());
    assert_eq!(replayed.restarts(2), 1);
}

/// An AI-only campaign in which a tribe is destroyed in play and restarted, and its checkpoint.
/// The units hit hard and defend weakly, so that a tribe falls early.
#[test]
fn a_campaign_with_a_restart_replays() {
    let settings = include_str!("../../tests/fixtures/builtin-settings.txt");
    let settings = settings.split("@LEADERS").next().unwrap();
    let fierce = format!(
        "{}{}{settings}",
        CAMPAIGN.replace("1a, 2d", "9a, 1d"),
        leaders(|i| i % 7 + 1)
    );
    let rules = || tot_kit::parse_rules(&fierce);
    let mut cfg = config(7);
    cfg.world.width = 32;
    cfg.world.height = 24;
    cfg.world.land_percent = 70;
    cfg.world.seed = 1;
    cfg.gameplay_seed = 1;
    let mut campaign = Campaign::with_policy(cfg, rules(), AiPolicy::BuiltIn1).unwrap();
    let restarts = |c: &Campaign| (1..8).map(|civ| c.game.restarts(civ)).sum::<u8>();
    while restarts(&campaign) == 0 {
        assert!(campaign.rounds() < 80, "no tribe fell");
        campaign.advance(1).unwrap();
    }
    let civ = (1..8).find(|&c| campaign.game.restarts(c) != 0).unwrap();
    assert!(campaign.game.world.living_civs().contains(&civ));
    assert!(
        campaign.game.players[usize::from(civ)].is_some(),
        "the new tribe has a player"
    );
    // On into the new tribe's life, which includes its own end in this setup.
    campaign.advance(10).unwrap();
    let text = campaign.checkpoint();
    let restored = Campaign::restore(rules(), &text).unwrap();
    assert_eq!(restored.checkpoint(), text);
    assert_eq!(restarts(&restored), restarts(&campaign));
}

/// The restart of civ 2 from the start of a two-civ game, after `prepare`.
fn restarted_after(rules: Rules, prepare: impl FnOnce(&mut Game)) -> Game {
    let mut g = game(2, rules);
    wipe(&mut g, 2);
    prepare(&mut g);
    g.check_endings();
    g
}

fn settings(row: &str) -> Rules {
    rules_with(&format!(
        "{}\n@INITIAL_SETTINGS\n{}",
        leaders(|i| i % 7 + 1),
        format!("{row}\n").repeat(21)
    ))
}

#[test]
fn the_settings_name_the_units_and_only_buildable_ones_come() {
    let kinds = |g: &Game| {
        let mut k: Vec<u8> = units_of(g, 2).iter().map(|u| u.type_id).collect();
        k.sort_unstable();
        k
    };
    // Without the section the second type is 3, which these rules let nobody build.
    for r in [rules(), settings("0, 0, 3")] {
        assert_eq!(kinds(&restarted_after(r, |g| g.world.turn = 41)), [0, 0]);
    }
    let g = restarted_after(settings("0, 1, 2"), |g| g.world.turn = 1);
    assert_eq!(kinds(&g), [1]);
    // A tribe without a settler is still a tribe: no conquest.
    assert_eq!(g.restarts(2), 1);
    assert_eq!(g.ending(), None);
}

#[test]
fn the_old_tribes_other_units_go_first() {
    let mut g = game(2, rules());
    let settler = g.world.units.iter().position(|u| u.owner == 2).unwrap();
    let mut runner = g.world.units[settler].clone();
    runner.type_id = 1;
    runner.id = 0;
    g.world.allocate_unit(&g.rules, runner);
    g.world.units[settler].id = 0;
    g.check_endings();
    let kinds: Vec<u8> = units_of(&g, 2).iter().map(|u| u.type_id).collect();
    assert_eq!(kinds, [0]);
}

#[test]
fn barbarians_at_the_start_are_removed() {
    let first = restarted_after(rules(), |g| g.world.turn = 5);
    let at = (units_of(&first, 2)[0].x, units_of(&first, 2)[0].y);
    let g = restarted_after(rules(), |g| {
        g.world.turn = 5;
        let mut raider = g.world.units.iter().find(|u| u.owner == 1).unwrap().clone();
        (raider.owner, raider.id, raider.x, raider.y) = (0, 0, at.0, at.1);
        g.world.allocate_unit(&g.rules, raider);
    });
    assert_eq!((units_of(&g, 2)[0].x, units_of(&g, 2)[0].y), at);
    assert!(units_of(&g, 0).is_empty());
}

#[test]
fn at_turn_zero_the_start_keeps_away_from_units() {
    let start = |g: &Game| (units_of(g, 2)[0].x, units_of(g, 2)[0].y);
    let first = restarted_after(rules(), |g| g.world.turn = 0);
    let at = start(&first);
    let g = restarted_after(rules(), |g| {
        g.world.turn = 0;
        for u in g.world.units.iter_mut().filter(|u| u.owner == 1) {
            (u.x, u.y) = at;
        }
    });
    assert_ne!(start(&g), at);
}

#[test]
fn late_in_the_game_a_tribe_needs_a_landmass_without_cities() {
    let found = |turn| {
        let g = restarted_after(rules(), |g| {
            let settler = g.world.units.iter().position(|u| u.owner == 1).unwrap();
            g.world.found_city(&g.rules, settler).unwrap();
            g.world.map.landmass.iter_mut().for_each(|l| *l = 1);
            g.world.difficulty = 0;
            g.world.turn = turn;
        });
        g.restarts(2)
    };
    assert_eq!((found(150), found(210)), (1, 0));
}

#[test]
fn a_flat_map_keeps_the_start_off_its_edges() {
    for seed in 0..24 {
        let g = restarted_after(rules(), |g| {
            g.world.turn = 5;
            g.world.game_flags |= 0x8000;
            g.world.combat_rng = crate::combat::CrtRand::new(seed * 97 + 1);
        });
        if let Some(u) = units_of(&g, 2).first() {
            let height = g.world.map.stored_h as u16;
            assert!((8..height - 8).contains(&u.y), "seed {seed}: {}", u.y);
        }
    }
}

#[test]
fn a_female_leader_gives_her_own_name() {
    let mut female = 0;
    for seed in 0..8 {
        let g = restarted_after(rules(), |g| {
            g.world.combat_rng = crate::combat::CrtRand::new(seed * 97 + 1);
            for c in &mut g.world.civs {
                c.plural = format!("Scenario people {}", c.id);
            }
        });
        let flag = g.world.ai_state.civ_flags[2] & 0x200 != 0;
        female += u32::from(flag);
        let civ = g.world.civs.iter().find(|c| c.id == 2).unwrap();
        assert_eq!(civ.names[0].starts_with("Woman"), flag, "seed {seed}");
    }
    assert!(female > 0 && female < 8, "{female}");
}

#[test]
fn a_tribe_refused_at_the_end_keeps_its_old_leader_and_counts_the_pick() {
    let mut g = game(2, rules());
    g.world.ai_state.leader_ids[2] = 1;
    g.world.turn = 281;
    wipe(&mut g, 2);
    for u in g.world.units.iter_mut().filter(|u| u.owner == 2) {
        u.id = 0;
    }
    let mut uses = [0; LEADERS];
    assert!(!restart(&mut g.world, &g.rules, 2, &mut uses));
    assert_eq!(g.world.ai_state.leader_ids[2], 1);
    assert_eq!(uses.iter().sum::<u8>(), 1);
}

#[test]
fn a_tribe_starts_with_what_a_human_knows() {
    let g = restarted_after(rules(), |g| {
        g.world.human_mask = 0b010;
        g.world.difficulty = 5;
        g.world.turn = 100;
        g.world.techs[1][0] = 0xff;
        g.world.techs[1][1] = 0xff;
    });
    assert_eq!(g.restarts(2), 1);
    let known = g.world.techs[2];
    assert!(known[0] != 0 || known[1] != 0, "nothing granted");
    assert!(known[2..].iter().all(|&b| b == 0));
}

#[test]
fn a_civil_war_takes_a_leader() {
    let mut g = game(2, rules());
    g.world.ai_state.leader_ids[2] = 15;
    let before = g.end.leader_uses_for_tests(15);
    g.end.standing_for_tests(0b010);
    g.check_endings();
    assert_eq!(g.end.leader_uses_for_tests(15), before + 1);
}

#[test]
fn a_restarted_tribe_can_be_destroyed_and_restarted_again() {
    let mut g = restarted_after(rules(), |_| ());
    wipe(&mut g, 2);
    g.check_endings();
    assert_eq!(g.restarts(2), 2);
}

#[test]
fn the_leader_table_needs_all_its_rows() {
    let rows = leader_rows(&rules());
    assert_eq!((rows[0].female, rows[1].female), (false, true));
    let short = rules_with("\n@LEADERS\nMan, Woman, 1, 5, 0, People, Own, 0, 0, 2\n");
    let rows = leader_rows(&short);
    assert_eq!((rows[0].colour, rows[0].names[2].as_str()), (1, ""));
}

#[test]
fn the_landmass_tables_count_open_ground_and_cities() {
    let mut g = game(2, rules());
    g.world.map.landmass.iter_mut().for_each(|l| *l = 1);
    g.world.map.terrain.iter_mut().for_each(|t| *t = 10);
    for (tile, terrain) in [1, 2, 3, 0].into_iter().enumerate() {
        g.world.map.terrain[tile] = terrain;
    }
    let settler = g.world.units.iter().position(|u| u.owner == 1).unwrap();
    g.world
        .map
        .terrain
        .iter_mut()
        .enumerate()
        .for_each(|(i, t)| {
            if i >= 4 {
                *t = 10;
            }
        });
    let u = &g.world.units[settler];
    let at = g.world.map.stored_index(u.x, u.y).unwrap();
    g.world.map.terrain[at] = 2;
    g.world.found_city(&g.rules, settler).unwrap();
    // The words are counted when the map is made and never again.
    let made = g.world.map.fertile_land.clone();
    assert!(made.iter().any(|&n| n > 0));
    assert_eq!(landmass_tables(&g.world).0, made);
    g.world.map.fertile_land.clear();
    let (fertile, cities) = landmass_tables(&g.world);
    let open = g
        .world
        .map
        .terrain
        .iter()
        .filter(|&&t| matches!(t, 1 | 2))
        .count();
    assert_eq!(fertile[1] as usize, open);
    assert_eq!(cities[1], 1);
}

/// Rules every policy accepts: the built-in one reads its leader and technology tables.
fn all_policy_rules() -> Rules {
    let settings = include_str!("../../tests/fixtures/builtin-settings.txt");
    let settings = settings.split("@LEADERS").next().unwrap();
    tot_kit::parse_rules(&format!("{CAMPAIGN}{}{settings}", leaders(|i| i % 7 + 1)))
}

fn policies(rules: &Rules, civ: u8) -> [Box<dyn Player>; 4] {
    [
        Box::new(crate::player::RandomPlayer::new(7, civ)),
        Box::new(crate::ai::AiV0::new(rules, 7, civ)),
        Box::new(AiV1::new(rules, 7, civ)),
        Box::new(crate::ai::BuiltInAi::new(rules, 7, civ).unwrap()),
    ]
}

#[test]
fn the_plain_game_loop_seats_the_new_tribes_player() {
    let mut g = game(3, rules());
    for civ in 1..=7 {
        g.players[usize::from(civ)] = Some(Box::new(AiV1::new(&g.rules, 7, civ)));
    }
    wipe(&mut g, 2);
    g.check_endings();
    for _ in 0..3 {
        g.play_turn();
    }
    assert!(g.players[2].is_some());
    assert!(g
        .world
        .cities
        .iter()
        .any(|c| c.city_id != 0 && c.owner & 15 == 2));
}

#[test]
fn a_fresh_player_of_every_policy_repeats_a_new_one() {
    for kind in 0..4 {
        let mut g = game(2, all_policy_rules());
        let mut used = policies(&g.rules, 1).into_iter().nth(kind).unwrap();
        // Give the old player a life to forget.
        g.world.begin_civ_turn(&g.rules, 1);
        for _ in 0..12 {
            let obs = g.world.observe(&g.rules, 1, None);
            let order = used.act(&obs);
            g.submit(1, order);
        }
        let mut heir = used.fresh();
        let mut new = policies(&g.rules, 1).into_iter().nth(kind).unwrap();
        g.world.turn += 1;
        g.world.begin_civ_turn(&g.rules, 1);
        for step in 0..12 {
            let obs = g.world.observe(&g.rules, 1, None);
            let order = heir.act(&obs);
            assert_eq!(order, new.act(&obs), "policy {kind}, step {step}");
            g.submit(1, order);
        }
    }
}

#[test]
fn a_slot_that_never_had_a_player_gets_none() {
    let mut g = game(3, rules());
    g.players[2] = None;
    wipe(&mut g, 2);
    g.check_endings();
    assert_eq!(g.restarts(2), 1);
    g.play_turn();
    assert!(g.players[2].is_none());
}

/// Disbands everything it has, once; its heir only ends turns.
struct Quitter(bool);

impl Player for Quitter {
    fn act(&mut self, obs: &crate::player::Observation) -> crate::player::Order {
        match obs.units.iter().find(|u| u.owner == obs.civ) {
            Some(u) if self.0 => crate::player::Order::Disband { unit: u.index },
            _ => crate::player::Order::EndTurn,
        }
    }

    fn fresh(&self) -> Box<dyn Player> {
        Box::new(Quitter(false))
    }
}

#[test]
fn a_tribe_lost_on_its_own_turn_is_seated_next_round_and_replays() {
    let mut g = game(2, rules());
    g.players[2] = Some(Box::new(Quitter(true)));
    g.play_turn();
    assert_eq!(g.restarts(2), 1);
    assert!(g.players[2].is_none(), "not before the next round");
    g.play_turn();
    assert!(g.players[2].is_some());
    assert_eq!(units_of(&g, 2).len(), 1, "the heir keeps its unit");
    g.play_turn();
    let replayed = Game::replay_generated(config(2), rules(), g.log()).unwrap();
    assert_eq!(replayed.world.checksum(), g.world.checksum());
    assert_eq!(replayed.restarts(2), 1);
}

/// Attacks once, then ends its turns.
struct Raider(crate::player::Order);

impl Player for Raider {
    fn act(&mut self, _: &crate::player::Observation) -> crate::player::Order {
        std::mem::replace(&mut self.0, crate::player::Order::EndTurn)
    }

    fn fresh(&self) -> Box<dyn Player> {
        unreachable!()
    }
}

/// The orders civ `civ` gave, from the log.
fn orders_of(g: &Game, civ: u8) -> Vec<&str> {
    g.log()
        .lines()
        .filter(|l| l.starts_with("T ") && l.contains(&format!(" C {civ} ")))
        .collect()
}

/// #762: a civ destroyed for good by an earlier civ of the round gets no turn.
#[test]
fn a_civ_destroyed_before_its_turn_gives_no_orders() {
    // Keep the fixture's strong conventional attacker below the missile threshold.
    let fierce = tot_kit::parse_rules(&format!(
        "{}{}",
        CAMPAIGN.replace("1a, 2d", "98a, 1d"),
        leaders(|i| i % 7 + 1)
    ));
    let mut g = game(3, fierce);
    g.world.game_flags |= 0x100;
    let role = |g: &Game, u: &Unit| g.rules.unit_role(usize::from(u.type_id));
    let find = |g: &Game, civ: u8, settler: bool| {
        (0..g.world.units.len())
            .find(|&i| {
                let u = &g.world.units[i];
                u.id != 0 && u.owner == civ && (role(g, u) == Some(5)) == settler
            })
            .unwrap()
    };
    let settler = find(&g, 2, true);
    // Civ 2 keeps a second unit far from the fight; civ 1's soldier stands beside the settler.
    let guard = (0..64)
        .find(|&t| g.rules.unit_role(t).is_some_and(|r| r != 5))
        .unwrap() as u8;
    let mut far = g.world.units[settler].clone();
    far.type_id = guard;
    let at = (g.world.units[settler].x, g.world.units[settler].y);
    far.x = (at.0 + 20) % (2 * g.world.map.stored_w as u16);
    let tile = g.world.map.stored_index(far.x, far.y).unwrap();
    g.world.map.terrain[tile] = 2;
    g.world.allocate_unit(&g.rules.clone(), far).unwrap();
    let mut soldier = g.world.units[find(&g, 1, true)].clone();
    soldier.type_id = guard;
    soldier.x = at.0 - 2;
    soldier.y = at.1;
    soldier.moves_left = 3;
    let tile = g.world.map.stored_index(soldier.x, soldier.y).unwrap();
    g.world.map.terrain[tile] = 2;
    let unit = g.world.allocate_unit(&g.rules.clone(), soldier).unwrap();
    g.players[1] = Some(Box::new(Raider(crate::player::Order::MoveSure {
        unit,
        to: at,
    })));
    g.play_turn();
    assert!(g.log().contains("= attack won"), "{}", g.log());
    assert!(!g.world.civ_alive(2));
    assert_eq!(orders_of(&g, 2), Vec::<&str>::new());
    assert!(!orders_of(&g, 3).is_empty(), "the round goes on");
    assert!(g.world.game_over.is_none());
}

/// #762: a civ that destroys itself for good ends its turn there.
#[test]
fn a_civ_destroyed_by_its_own_order_gives_no_more() {
    let mut g = game(3, rules());
    g.world.game_flags |= 0x100;
    let unit = (0..g.world.units.len())
        .find(|&i| g.world.units[i].id != 0 && g.world.units[i].owner == 2)
        .unwrap();
    assert_eq!(units_of(&g, 2).len(), 1);
    g.players[2] = Some(Box::new(Raider(crate::player::Order::Disband { unit })));
    g.play_turn();
    assert_eq!(orders_of(&g, 2).len(), 1, "{}", g.log());
    assert!(!orders_of(&g, 3).is_empty());
    g.play_turn();
    assert_eq!(orders_of(&g, 2).len(), 1);
}

/// Rules whose settlers are boats that sink on the open sea: a Go To can lose a human's last
/// unit during the turn-start order pass.
fn boat_rules() -> Rules {
    let campaign = CAMPAIGN
        .replacen(
            "Pioneers, nil, 0, 1., 0, 1a, 2d, 1h, 1f, 2, 0, 5, nil, 000000000000000",
            "Pioneers, nil, 2, 1., 0, 1a, 2d, 1h, 1f, 2, 0, 5, nil, 000000000100000",
            1,
        )
        .replacen("@COSMIC\n3\n2\n", "@COSMIC\n3\n1\n", 1);
    assert_ne!(campaign, CAMPAIGN);
    tot_kit::parse_rules(&format!("{campaign}{}", leaders(|i| i % 7 + 1)))
}

/// A game whose every unit is such a boat, on the open sea near its start.
fn boats(config: NewGameConfig, human: u8) -> Game {
    let mut g = Game::generated_human(config, rules(), human).unwrap();
    g.rules = boat_rules();
    let open = |g: &Game, x: u16, y: u16| {
        let ocean = |x: i32, y: i32| {
            u16::try_from(x)
                .ok()
                .zip(u16::try_from(y).ok())
                .and_then(|(x, y)| g.world.map.stored_index(x, y))
                .is_some_and(|t| g.world.map.terrain[t] & 15 == 10)
        };
        ocean(x.into(), y.into())
            && crate::movement::NEIGHBOURS
                .iter()
                .all(|&(dx, dy)| ocean(i32::from(x) + dx, i32::from(y) + dy))
    };
    for i in 0..g.world.units.len() {
        let (x, y) = (g.world.units[i].x, g.world.units[i].y);
        let at = (0..g.world.map.stored_h as u16)
            .flat_map(|y| (0..g.world.map.stored_w as u16).map(move |x| (2 * x + y % 2, y)))
            .filter(|&(x, y)| open(&g, x, y))
            .filter(|&at| g.world.units.iter().all(|u| (u.x, u.y) != at))
            .min_by_key(|at| at.0.abs_diff(x) + at.1.abs_diff(y));
        if let Some(at) = at {
            (g.world.units[i].x, g.world.units[i].y) = at;
        }
    }
    g
}

fn replayed(start: Game, log: &str) -> Result<Game, String> {
    Game::replay_records(start, log.lines().enumerate().skip(3), |_| {})
}

/// Sends every idle unit to a tile drawn from a counter, then ends the turn.
struct Wanderer(u32, i16);

impl Player for Wanderer {
    fn act(&mut self, obs: &crate::player::Observation) -> crate::player::Order {
        use crate::player::Order;
        let own = obs.units.iter().filter(|u| u.owner == obs.civ);
        self.1 = if self.1 / 100 == obs.turn {
            self.1 + 1
        } else {
            obs.turn * 100
        };
        match own.clone().nth(0) {
            Some(u) if self.1 % 100 < 6 => {
                self.0 = self.0.wrapping_mul(1_103_515_245).wrapping_add(12_345);
                let y = (self.0 >> 8) % 50;
                let x = 2 * ((self.0 >> 18) % 40) + y % 2;
                Order::GoTo {
                    unit: u.index,
                    to: (x as u16, y as u16),
                }
            }
            _ => Order::EndTurn,
        }
    }
    fn fresh(&self) -> Box<dyn Player> {
        Box::new(Wanderer(self.0 ^ 0x55, 0))
    }
}

/// #764: the turn-start order pass itself can lose a civ's last units. It then gives no order,
/// and the log still replays, since the loss has a line of its own.
#[test]
fn a_civ_lost_at_its_turn_start_gives_no_orders_and_replays() {
    let mut losses = 0;
    for seed in 1..=8 {
        let mut cfg = config(3);
        (cfg.world.seed, cfg.gameplay_seed) = (seed, seed);
        cfg.world.land_percent = 25;
        let human = (seed % 3 + 1) as u8;
        let mut g = boats(cfg, human);
        for civ in 1..=3u8 {
            g.players[usize::from(civ)] = Some(Box::new(Wanderer(seed * 7 + u32::from(civ), 0)));
        }
        for _ in 0..12 {
            g.play_turn();
        }
        let line = |l: &&str| l.starts_with("Q ") && l.ends_with(" lost-at-start");
        if let Some(at) = g.log().lines().position(|l| line(&l)) {
            losses += 1;
            let after = g.log().lines().skip(at + 1);
            let own = format!(" C {human} ");
            assert_eq!(after.filter(|l| l.contains(&own)).count(), 0, "{}", g.log());
            assert_eq!(g.ending().map(|e| e.cause), Some(Cause::Defeat));
        }
        let r = replayed(boats(cfg, human), g.log()).unwrap();
        assert_eq!(r.log(), g.log());
        assert_eq!(r.world.checksum(), g.world.checksum());
        assert_eq!(r.ending(), g.ending());
    }
    assert!(losses > 0, "no seed lost a civ at its turn start");
}
/// Wiped out by an event (`0x4bc2d3`), a tribe has an heir like one that fell in war; a new one lives in the slot, with
/// nothing of the old one's.
#[test]
fn a_tribe_wiped_out_by_an_event_is_restarted_too() {
    let mut g = game(3, rules());
    let old: Vec<u32> = units_of(&g, 2).iter().map(|u| u.id).collect();
    g.world.wipe_out(2);
    assert!(units_of(&g, 2).is_empty() && g.world.ai_state.alive_mask & 4 == 0);
    g.check_endings();
    assert_eq!(g.restarts(2), 1);
    assert!(g.world.ai_state.alive_mask & 4 != 0);
    assert!(!old.is_empty() && !units_of(&g, 2).is_empty());
}
