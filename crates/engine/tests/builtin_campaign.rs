use engine::campaign::{AiPolicy, Campaign};
use engine::newgame::NewGameConfig;
use engine::player::{Game, Player};
fn rules() -> tot_kit::Rules {
    tot_kit::parse_rules(&format!(
        "{}\n{}",
        include_str!("fixtures/campaign-rules.txt"),
        include_str!("fixtures/builtin-settings.txt")
    ))
}
#[test]
fn builtin_campaign_restores_policy_private_rng_and_order_replay() {
    let config = NewGameConfig {
        gameplay_seed: 7,
        world: engine::worldgen::WorldConfig {
            seed: 7,
            ..Default::default()
        },
        ..Default::default()
    };
    let mut full = Campaign::with_policy(config, rules(), AiPolicy::BuiltIn1).unwrap();
    full.advance(100).unwrap();
    assert!(full.game.log().contains("research "));
    assert!(full.game.log().contains("= founded"));
    let replay = Game::replay_generated(config, rules(), full.game.log()).unwrap();
    assert_eq!(replay.world.checksum(), full.game.world.checksum());
    let mut prefix = Campaign::with_policy(config, rules(), AiPolicy::BuiltIn1).unwrap();
    prefix.advance(37).unwrap();
    let saved = prefix.checkpoint();
    assert!(saved.starts_with("totengine-campaign 2\n"));
    assert!(saved.contains("\npolicy builtin-1\n"));
    let mut resumed = Campaign::restore(rules(), &saved).unwrap();
    assert_eq!(resumed.policy(), AiPolicy::BuiltIn1);
    resumed.advance(63).unwrap();
    assert_eq!(resumed.checkpoint(), full.checkpoint());
    assert!(Campaign::restore(
        rules(),
        &saved.replace("policy builtin-1", "policy builtin-2")
    )
    .is_err());
    assert!(
        Campaign::restore(rules(), &saved.replace("policy builtin-1", "policy ai-v1")).is_err()
    );
}
#[test]
fn builtin_research_cannot_read_foreign_knowledge_or_caches() {
    let rules = rules();
    let world = engine::newgame::generate(Default::default(), &rules).unwrap();
    let mut altered = world.clone();
    altered.techs[2] = [255; 32];
    altered.research[2].acquired = 90;
    altered.ai_state.reputation[2] = 9;
    altered.ai_state.city_landmasses[2] = [255; 256];
    altered.diplomacy[1][2] = 8192;
    let a = world.observe(&rules, 1, None);
    let b = altered.observe(&rules, 1, None);
    assert_eq!(a, b);
    let mut first = engine::ai::BuiltInAi::new(&rules, 19, 1).unwrap();
    let mut second = engine::ai::BuiltInAi::new(&rules, 19, 1).unwrap();
    assert_eq!(first.act(&a), second.act(&b));
}

fn tactical_observation() -> (tot_kit::Rules, engine::player::Observation) {
    use engine::player::{TileView, UnitView};
    let mut rules = rules();
    rules.sections.get_mut("UNITS").unwrap().rows[1][5] = "6a".into();
    let world = engine::newgame::generate(Default::default(), &rules).unwrap();
    let mut obs = world.observe(&rules, 1, None);
    obs.w2 = 14;
    obs.h = 10;
    obs.seen = vec![
        Some(TileView {
            terrain: 1,
            river: false,
            special: false,
            road: false,
            rail: false
        });
        70
    ];
    obs.research.target = Some(0);
    obs.research.available = vec![0];
    obs.units = vec![UnitView {
        index: 0,
        type_id: 1,
        owner: 1,
        x: 4,
        y: 4,
        moves_left: 3,
        veteran: false,
    }];
    obs.cities.clear();
    obs.city_economy.clear();
    (rules, obs)
}
#[test]
fn field_army_routes_to_and_attacks_a_visible_city_but_keeps_a_garrison() {
    use engine::player::{CityView, Order, OrderResult, UnitView};
    let (rules, mut obs) = tactical_observation();
    let city = CityView {
        index: 0,
        name: "Target".into(),
        owner: 2,
        x: 8,
        y: 4,
        size: 1,
        building: None,
        shield_box: None,
        output: None,
    };
    obs.cities.push(city.clone());
    obs.units.push(UnitView {
        index: 1,
        type_id: 2,
        owner: 2,
        x: 8,
        y: 4,
        moves_left: 0,
        veteran: false,
    });
    let mut ai = engine::ai::BuiltInAi::new(&rules, 7, 1).unwrap();
    assert_eq!(
        ai.act(&obs),
        Order::Move {
            unit: 0,
            to: (6, 4)
        }
    );
    obs.units[0].x = 6;
    obs.last_result = Some(OrderResult::Moved);
    assert_eq!(
        ai.act(&obs),
        Order::Move {
            unit: 0,
            to: (8, 4)
        }
    );
    let mut guarded = obs.clone();
    guarded.cities[0] = CityView {
        index: 1,
        owner: 1,
        x: 6,
        y: 4,
        ..city
    };
    let mut keeper = engine::ai::BuiltInAi::new(&rules, 7, 1).unwrap();
    assert_eq!(keeper.act(&guarded), Order::EndTurn);
}
#[test]
fn settler_keeps_its_route_after_deferring_a_poor_founding_site() {
    use engine::player::{Order, OrderResult};
    let (rules, mut obs) = tactical_observation();
    obs.units[0].type_id = 0;
    for tile in obs.seen.iter_mut().flatten() {
        tile.terrain = 0;
    }
    obs.seen[4 * 7 + 2].as_mut().unwrap().terrain = 4;
    obs.seen[4 * 7 + 4].as_mut().unwrap().terrain = 2;
    let mut ai = engine::ai::BuiltInAi::new(&rules, 7, 1).unwrap();
    assert_eq!(
        ai.act(&obs),
        Order::Move {
            unit: 0,
            to: (6, 4)
        }
    );
    obs.units[0].x = 6;
    obs.last_result = Some(OrderResult::Moved);
    assert_eq!(
        ai.act(&obs),
        Order::Move {
            unit: 0,
            to: (8, 4)
        }
    );
    obs.units[0].x = 8;
    obs.last_result = Some(OrderResult::Moved);
    assert_eq!(ai.act(&obs), Order::FoundCity { unit: 0 });
}

#[test]
fn army_occupies_a_cleared_city_and_transfers_its_economy() {
    use engine::player::{Order, OrderResult};
    let rules = rules();
    let mut w = engine::newgame::generate(Default::default(), &rules).unwrap();
    w.map.terrain.fill(1);
    w.map.visible.fill(255);
    let mut city = engine::boot(&engine::tests_support::synthetic_save(), 1).cities[0].clone();
    city.map_id = 0;
    city.city_id = 1;
    city.owner = 2;
    city.original_owner = 3;
    city.x = 8;
    city.y = 4;
    city.size = 3;
    city.buildings = [255; 5];
    city.shield_box = 30;
    let mut refuge = city.clone();
    refuge.city_id = 2;
    refuge.x = 12;
    refuge.size = 4;
    w.cities = vec![city, refuge];
    let mut army = w.units[0].clone();
    army.id = 1;
    army.type_id = 1;
    army.owner = 1;
    army.x = 6;
    army.y = 4;
    army.moves_left = 3;
    army.home = engine::NO_HOME;
    let mut defender = army.clone();
    defender.id = 2;
    defender.owner = 2;
    defender.x = 8;
    defender.home = 0;
    let mut displaced = defender.clone();
    displaced.id = 3;
    displaced.type_id = 2;
    displaced.x = 12;
    w.units = vec![army, defender, displaced].into();
    w.treasury[2] = 1000;
    w.treasury[1] = 20;
    w.refresh_city_statistics();
    let before = w.checksum();
    let occupy = Order::OccupyCity { unit: 0, city: 0 };
    assert_eq!(
        w.apply_order(&rules, None, 1, occupy),
        OrderResult::Rejected("city defended")
    );
    assert_eq!(
        w.checksum(),
        before,
        "rejected occupation must not spend moves/RNG"
    );
    assert_eq!(
        w.apply_order(&rules, None, 2, occupy),
        OrderResult::Rejected("not your unit")
    );
    assert_eq!(w.checksum(), before);
    w.units[1].id = 0; // the preceding battle has cleared the target
    let mut obs = w.observe(&rules, 1, None);
    obs.research.target = Some(0);
    obs.research.available = vec![0];
    let mut ai = engine::ai::BuiltInAi::new(&rules, 7, 1).unwrap();
    assert_eq!(ai.act(&obs), occupy);
    assert_eq!(
        w.apply_order(&rules, None, 1, occupy),
        OrderResult::Occupied {
            city: 0,
            razed: false
        }
    );
    assert_eq!((w.units[0].x, w.units[0].y), (8, 4));
    assert_eq!(
        (
            w.cities[0].owner,
            w.cities[0].original_owner,
            w.cities[0].size
        ),
        (1, 2, 2)
    );
    assert_eq!(w.cities[0].shield_box, 0);
    assert!([1, 4, 7, 11]
        .into_iter()
        .all(|i| !w.cities[0].has_building(i)));
    assert_eq!(w.treasury[1], 395);
    assert_eq!(w.treasury[2], 625);
    assert_eq!((w.city_counts[1], w.city_counts[2]), (1, 1));
    assert_eq!(
        w.units[2].home, 1,
        "lone defender at another city is rehomed"
    );
    assert!(w.units[2].id != 0);
    let tile = w.map.stored_index(8, 4).unwrap();
    assert_eq!(w.map.owner[tile], 1);
    assert_eq!(
        w.observe(&rules, 1, None)
            .cities
            .iter()
            .find(|c| c.index == 0)
            .unwrap()
            .owner,
        1
    );
}

#[test]
fn a_captured_city_raises_the_victims_partisans_around_it() {
    for refuge_exists in [true, false] {
        use engine::player::{Order, OrderResult};
        let rules = rules();
        let mut w = engine::newgame::generate(Default::default(), &rules).unwrap();
        w.map.terrain.fill(1);
        w.map.visible.fill(255);
        let mut city = engine::boot(&engine::tests_support::synthetic_save(), 1).cities[0].clone();
        city.map_id = 0;
        city.city_id = 1;
        city.owner = 2;
        city.original_owner = 3;
        city.x = 8;
        city.y = 4;
        city.size = 14;
        let mut refuge = city.clone();
        refuge.city_id = 2;
        refuge.x = 20;
        w.cities = if refuge_exists {
            vec![city, refuge]
        } else {
            vec![city]
        };
        let mut army = w.units[0].clone();
        army.id = 1;
        army.type_id = 1;
        army.owner = 1;
        army.x = 6;
        army.y = 4;
        army.moves_left = 3;
        army.home = engine::NO_HOME;
        w.units = vec![army].into();
        w.governments[2] = 6;
        w.governments[1] = 1;
        // Communism-like rules: advances 0xf, 0x11 and 0x23 and the victim's government 6.
        for id in [0xfu8, 0x11, 0x23] {
            w.techs[2][usize::from(id / 8)] |= 1 << (id % 8);
        }
        w.refresh_city_statistics();
        let occupy = Order::OccupyCity { unit: 0, city: 0 };
        assert!(matches!(
            w.apply_order(&rules, None, 1, occupy),
            OrderResult::Occupied { razed: false, .. }
        ));
        let partisans: Vec<_> = w
            .units
            .iter()
            .filter(|u| u.id != 0 && u.owner == 2 && u.type_id == 9)
            .collect();
        if !refuge_exists {
            assert!(partisans.is_empty(), "a civ with no city left raises none");
            continue;
        }
        assert!(!partisans.is_empty(), "the victim raises partisans");
        let mut tiles = std::collections::BTreeSet::new();
        for u in &partisans {
            let (dx, dy) = ((i32::from(u.x) - 8).abs(), (i32::from(u.y) - 4).abs());
            assert!(dx + dy <= 6 && (u.x, u.y) != (8, 4), "{:?}", (u.x, u.y));
            assert!(tiles.insert((u.x, u.y)), "one partisan to a tile");
        }
    }
}

/// The conquest advance (`0x53e702`) comes before the production part (`0x53e8b5`): a build the
/// captured city's technology unlocks for the captor is kept (milestone review #719, #720).
#[test]
fn a_captured_build_the_conquest_advance_unlocks_is_kept() {
    use engine::player::{Order, OrderResult};
    let text = format!(
        "{}\n{}",
        include_str!("fixtures/campaign-rules.txt").replace(
            "2, 0, 1, nil, 000000000000000",
            "2, 0, 1, T00, 000000000000000"
        ),
        include_str!("fixtures/builtin-settings.txt")
    );
    let rules = tot_kit::parse_rules(&text);
    let mut w = engine::newgame::generate(Default::default(), &rules).unwrap();
    w.map.terrain.fill(1);
    w.map.visible.fill(255);
    let mut city = engine::boot(&engine::tests_support::synthetic_save(), 1).cities[0].clone();
    city.map_id = 0;
    city.city_id = 1;
    city.owner = 2;
    city.original_owner = 3;
    city.x = 8;
    city.y = 4;
    city.size = 6;
    city.building = 2; // Guards, which now need advance T00
    let mut refuge = city.clone();
    refuge.city_id = 2;
    refuge.x = 20;
    w.cities = vec![city, refuge];
    let mut army = w.units[0].clone();
    army.id = 1;
    army.type_id = 1;
    army.owner = 1;
    army.x = 6;
    army.y = 4;
    army.moves_left = 3;
    army.home = engine::NO_HOME;
    w.units = vec![army].into();
    w.human_mask |= 1 << 1;
    w.governments[1] = 6;
    w.difficulty = 2;
    for block in w.techs.iter_mut() {
        block.fill(0);
    }
    w.techs[2][0] |= 1; // only the victim knows advance 0 (T00)
    w.refresh_city_statistics();
    assert!(!w.can_set_production(&rules, 1, 0, 2));
    let occupy = Order::OccupyCity { unit: 0, city: 0 };
    assert!(matches!(
        w.apply_order(&rules, None, 1, occupy),
        OrderResult::Occupied { razed: false, .. }
    ));
    assert!(w.techs[1][0] & 1 != 0, "the conqueror takes T00");
    assert_eq!(w.cities[0].owner, 1);
    assert_eq!(w.cities[0].building, 2, "Guards stay in production");
}

#[test]
fn a_human_captor_keeps_a_buildable_production_or_takes_a_defender() {
    use engine::player::{Order, OrderResult};
    let rules = rules();
    for (item, keeps) in [(2i8, true), (60i8, false)] {
        let mut w = engine::newgame::generate(Default::default(), &rules).unwrap();
        w.map.terrain.fill(1);
        w.map.visible.fill(255);
        let mut city = engine::boot(&engine::tests_support::synthetic_save(), 1).cities[0].clone();
        city.map_id = 0;
        city.city_id = 1;
        city.owner = 2;
        city.original_owner = 3;
        city.x = 8;
        city.y = 4;
        city.size = 6;
        city.building = item;
        let mut refuge = city.clone();
        refuge.city_id = 2;
        refuge.x = 20;
        w.cities = vec![city, refuge];
        let mut army = w.units[0].clone();
        army.id = 1;
        army.type_id = 1;
        army.owner = 1;
        army.x = 6;
        army.y = 4;
        army.moves_left = 3;
        army.home = engine::NO_HOME;
        w.units = vec![army].into();
        w.human_mask |= 1 << 1;
        w.governments[1] = 6;
        w.difficulty = 2;
        w.refresh_city_statistics();
        let occupy = Order::OccupyCity { unit: 0, city: 0 };
        assert!(matches!(
            w.apply_order(&rules, None, 1, occupy),
            OrderResult::Occupied { razed: false, .. }
        ));
        let c = &w.cities[0];
        assert_eq!(c.owner, 1);
        assert!(c.flags & 1 != 0, "a republic's capture starts in disorder");
        if keeps {
            assert_eq!(c.building, item);
        } else {
            assert!(
                c.building >= 0 && w.can_build_unit(&rules, 1, c.building as usize),
                "{}",
                c.building
            );
            assert_ne!(c.building, item);
        }
    }
}

#[test]
fn an_incited_city_goes_through_the_dispatcher_with_its_mode() {
    let rules = rules();
    for (size, choice, recapture) in [(5u16, 1, false), (1, 1, false), (5, 2, true)] {
        let mut w = engine::newgame::generate(Default::default(), &rules).unwrap();
        w.map.terrain.fill(1);
        w.map.visible.fill(255);
        let mut city = engine::boot(&engine::tests_support::synthetic_save(), 1).cities[0].clone();
        city.map_id = 0;
        city.city_id = 1;
        city.owner = 2;
        city.original_owner = if recapture { 1 } else { 3 };
        city.x = 8;
        city.y = 4;
        city.size = size;
        city.buildings = [255; 5];
        let mut refuge = city.clone();
        refuge.city_id = 2;
        refuge.x = 20;
        w.cities = vec![city, refuge];
        w.units.clear();
        w.refresh_city_statistics();
        let occupation = w.capture_for_incite(&rules, 0, 1, choice);
        let c = &w.cities[0];
        assert!(!occupation.razed, "an incited city is never razed");
        assert_eq!((c.owner, c.original_owner), (1, 2));
        assert_eq!(
            c.size,
            size.saturating_sub(u16::from(size > 1)),
            "size {size}"
        );
        // The four improvements go unless the thief counts as the old owner; no half-mask.
        for id in [1usize, 4, 7, 11] {
            assert_eq!(c.has_building(id), recapture, "improvement {id}");
        }
        assert!([2usize, 3, 5, 6].iter().all(|&id| c.has_building(id)));
    }
}

#[test]
fn a_civ_born_of_a_civil_war_gets_the_campaign_policy_player() {
    let config = NewGameConfig {
        gameplay_seed: 7,
        world: engine::worldgen::WorldConfig {
            seed: 7,
            ..Default::default()
        },
        ..Default::default()
    };
    for policy in [AiPolicy::AiV1, AiPolicy::BuiltIn1] {
        let mut c = Campaign::with_policy(config, rules(), policy).unwrap();
        let mut unit = c
            .game
            .world
            .units
            .iter()
            .find(|u| u.owner == 1)
            .unwrap()
            .clone();
        unit.owner = 7;
        unit.id = 9999;
        c.game.world.units.push(unit);
        assert!(c.game.players[7].is_none());
        c.advance(1).unwrap();
        assert!(c.game.players[7].is_some(), "{policy:?}");
    }
}

#[test]
fn losing_the_palace_city_splits_a_large_civ_in_a_civil_war() {
    use engine::player::{Order, OrderResult};
    let rules = rules();
    let mut w = engine::newgame::generate(Default::default(), &rules).unwrap();
    w.map.terrain.fill(1);
    w.map.visible.fill(255);
    // Two landmasses: the west (1) holds the Palace city, the east (2) three cities.
    for y in 0..w.map.stored_h {
        for x in 0..w.map.stored_w {
            w.map.landmass[y * w.map.stored_w + x] = if 2 * x < 20 { 1 } else { 2 };
        }
    }
    let template = engine::boot(&engine::tests_support::synthetic_save(), 1).cities[0].clone();
    let mut cities = Vec::new();
    for (k, (x, size)) in [(8u16, 6u16), (10, 3), (12, 3), (30, 3), (32, 3), (34, 3)]
        .into_iter()
        .enumerate()
    {
        let mut c = template.clone();
        c.map_id = 0;
        c.city_id = 1 + k as u32;
        c.owner = 2;
        c.original_owner = 2;
        c.x = x;
        c.y = 4;
        c.size = size;
        c.buildings = [0; 5];
        cities.push(c);
    }
    cities[0].buildings[0] |= 1 << 1; // the Palace
    w.cities = cities;
    let mut army = w.units[0].clone();
    army.id = 1;
    army.type_id = 1;
    army.owner = 1;
    army.x = 6;
    army.y = 4;
    army.moves_left = 3;
    army.home = engine::NO_HOME;
    // A tile of two civs holds two stacks: a unit of the civ at war homed to a rebel city and a third
    // civ's unit on the same tile (milestone review #719, #721).
    let mut rebel = army.clone();
    rebel.id = 2;
    rebel.owner = 2;
    rebel.x = 30;
    rebel.y = 4;
    rebel.home = 3;
    rebel.stack_pos = 0;
    let mut bystander = rebel.clone();
    bystander.id = 3;
    bystander.owner = 3;
    bystander.home = engine::NO_HOME;
    w.units = vec![army, rebel, bystander].into();
    w.treasury[2] = 1000;
    w.techs[2] = [0xff; 32];
    w.ai_state.power_reference = 1;
    w.ai_state.power_ranks[1] = 2;
    w.ai_state.power_ranks[2] = 5;
    w.refresh_city_statistics();
    assert!(w.city_counts[2] > 4);
    let occupy = Order::OccupyCity { unit: 0, city: 0 };
    assert!(matches!(
        w.apply_order(&rules, None, 1, occupy),
        OrderResult::Occupied { .. }
    ));
    // The new civ is the highest free slot and holds the east.
    let new = 7;
    assert!(
        w.ai_state.alive_mask & (1 << new) != 0,
        "the new civ is alive"
    );
    for k in 3..6 {
        assert_eq!(w.cities[k].owner & 15, new, "city {k} rebels");
    }
    for k in 1..3 {
        assert_eq!(w.cities[k].owner & 15, 2, "city {k} stays");
    }
    assert_eq!(
        w.cities[0].owner & 15,
        1,
        "the captured city goes to the captor"
    );
    assert_eq!(
        w.techs[usize::from(new)],
        [0xff; 32],
        "it inherits the technologies"
    );
    assert!(w.treasury[usize::from(new)] > 0);
    // Each civ has its one Palace again.
    let palaces = |civ: u16| {
        w.cities
            .iter()
            .filter(|c| c.owner & 15 == civ && c.has_building(1))
            .count()
    };
    assert_eq!((palaces(2), palaces(new)), (1, 1));
    assert_eq!(w.diplomacy[usize::from(new)][2] & 0x2001, 0x2001);
    // The civ creation (`0x488499`, slice A, with the alive bit clear: no start search, no units).
    let n = usize::from(new);
    for j in (1..8usize).filter(|&j| j != n) {
        let v = w.ai_state.attitudes[n][j];
        assert!((10..90).contains(&v), "attitude of the new civ to {j}: {v}");
        assert_eq!(w.ai_state.attitudes[j][n], v, "the attitudes are mirrored");
    }
    assert_eq!(
        usize::from(w.ai_state.leader_ids[n] as u16) % 7 + 1,
        n,
        "a leader of the new civ's own slot"
    );
    assert_eq!(w.diplomacy[n][3], 0, "no treaty with a civ it never met");
    assert_eq!(w.diplomacy[3][n], 0);
    assert!(
        w.units.iter().all(|u| u.owner != new as u8 || u.id != 0),
        "the war creates no unit of its own"
    );
    let owner_of = |id: u32| {
        w.units
            .iter()
            .find(|u| u.id == id)
            .map(|u| u.owner)
            .unwrap()
    };
    assert_eq!(
        owner_of(2),
        new as u8,
        "the unit homed to a rebel city follows it"
    );
    assert_eq!(
        owner_of(3),
        3,
        "a third civ's unit on the same tile stays its own"
    );
}

#[test]
fn size_one_occupation_destroys_city_routes_and_wonders_without_killing_attacker() {
    use engine::player::{Order, OrderResult};
    let rules = rules();
    let mut w = engine::newgame::generate(Default::default(), &rules).unwrap();
    w.map.terrain.fill(1);
    w.human_mask = 2;
    let mut city = engine::boot(&engine::tests_support::synthetic_save(), 1).cities[0].clone();
    city.map_id = 0;
    city.city_id = 1;
    city.owner = 2;
    city.original_owner = 2;
    city.x = 8;
    city.y = 4;
    city.size = 1;
    let mut other = city.clone();
    other.city_id = 2;
    other.x = 12;
    other.owner = 1;
    other.route_count = 1;
    other.route_partners[0] = 0;
    w.cities = vec![city, other];
    w.wonders[14] = 0;
    let mut army = w.units[0].clone();
    army.type_id = 1;
    army.owner = 1;
    army.x = 6;
    army.y = 4;
    army.moves_left = 3;
    army.home = engine::NO_HOME;
    w.units = vec![army].into();
    assert_eq!(
        w.apply_order(&rules, None, 1, Order::OccupyCity { unit: 0, city: 0 }),
        OrderResult::Occupied {
            city: 0,
            razed: true
        }
    );
    assert_eq!(w.cities[0].city_id, 0);
    assert_eq!(w.cities[1].route_count, 0);
    assert_eq!(w.wonders[14], -2);
    assert!(w.units[0].id != 0);
    assert_eq!((w.units[0].x, w.units[0].y), (8, 4));
    assert_eq!((w.city_counts[1], w.city_counts[2]), (1, 0));
}

/// The built-in AI's observation-limited paradrop (engine policy, after the
/// original's block `0x5115e7`; `docs/evidence/README.md` §AI Paradrop).
#[test]
fn builtin_paratrooper_drops_once_on_a_visible_empty_city_in_range() {
    use engine::player::{CityView, Order, UnitView};
    let (mut rules, mut obs) = tactical_observation();
    rules.sections.get_mut("UNITS").unwrap().rows[1][13] = "000000100000000".into();
    rules.sections.get_mut("COSMIC").unwrap().rows[19][0] = "2".into();
    let city = |index, owner, x| CityView {
        index,
        name: format!("City {index}"),
        owner,
        x,
        y: 4,
        size: 1,
        building: None,
        shield_box: None,
        output: None,
    };
    let unit = |index, owner, x, y| UnitView {
        index,
        type_id: 1,
        owner,
        x,
        y,
        moves_left: if owner == 1 { 3 } else { 0 },
        veteran: false,
    };
    obs.cities = vec![city(0, 1, 4), city(1, 2, 12), city(2, 2, 8)];
    let mut ai = engine::ai::BuiltInAi::new(&rules, 7, 1).unwrap();
    // The first foreign city is out of range (3 across the seam > 2), the second is
    // taken.
    let drop = Order::Paradrop {
        unit: 0,
        to: (8, 4),
        sure: false,
    };
    assert_eq!(ai.act(&obs), drop);
    // One attempt per unit and turn, whatever came of it.
    assert_ne!(ai.act(&obs), drop);
    obs.turn += 1;
    assert_eq!(ai.act(&obs), drop);
    // A visible unit on the city, an own unit next to it, or a unit that is
    // no paratrooper, keep the drop away.
    let mut held = obs.clone();
    held.turn += 1;
    held.units.push(unit(1, 2, 8, 4));
    let mut ai = engine::ai::BuiltInAi::new(&rules, 7, 1).unwrap();
    assert_ne!(ai.act(&held), drop);
    let mut next_door = obs.clone();
    next_door.turn += 1;
    next_door.units.push(unit(1, 1, 7, 5));
    let mut ai = engine::ai::BuiltInAi::new(&rules, 7, 1).unwrap();
    assert_ne!(ai.act(&next_door), drop);
    // ... but a neighbour beyond the paradrop range is not looked at.
    let mut far = obs.clone();
    far.turn += 1;
    far.units.push(unit(1, 1, 9, 5));
    let mut ai = engine::ai::BuiltInAi::new(&rules, 7, 1).unwrap();
    assert_eq!(ai.act(&far), drop);
    let mut plain = obs.clone();
    plain.turn += 1;
    plain.units[0].type_id = 0;
    let mut ai = engine::ai::BuiltInAi::new(&rules, 7, 1).unwrap();
    assert_ne!(ai.act(&plain), drop);
    // Not in a city of its own civ.
    let mut away = obs.clone();
    away.turn += 1;
    away.units[0].x = 6;
    away.units[0].y = 4;
    let mut ai = engine::ai::BuiltInAi::new(&rules, 7, 1).unwrap();
    assert_ne!(ai.act(&away), drop);
}

/// The authored rules with advances up to 70, so that slot 60 is Philosophy.
fn rules_with_philosophy() -> tot_kit::Rules {
    let mut rules = rules();
    let rows = &mut rules.sections.get_mut("CIVILIZE").unwrap().rows;
    for id in rows.len()..70 {
        rows.push(vec![
            format!("Advance {id}"),
            "1".into(),
            "0".into(),
            "nil".into(),
            "nil".into(),
            "0".into(),
            "1".into(),
        ]);
    }
    rules
}

/// The rules of rows 16 and 17 in whole rounds of every policy: the first civ with Philosophy learns
/// another advance besides, and a finished Palace is the only one of its civ.
#[test]
fn computers_get_philosophys_advance_and_keep_one_palace() {
    const PHILOSOPHY: usize = 60;
    for policy in ["builtin-1", "ai-v1", "original-units-1"] {
        let policy = AiPolicy::parse(policy).unwrap();
        for first in [true, false] {
            let mut c =
                Campaign::with_policy(Default::default(), rules_with_philosophy(), policy).unwrap();
            c.advance(100).unwrap();
            let w = &mut c.game.world;
            for known in &mut w.techs {
                known[PHILOSOPHY / 8] &= !(1 << (PHILOSOPHY % 8));
            }
            if !first {
                w.techs[7][PHILOSOPHY / 8] |= 1 << (PHILOSOPHY % 8);
            }
            let own = |w: &engine::WorldState, civ: u16| -> Vec<usize> {
                (0..w.cities.len())
                    .filter(|&k| w.cities[k].city_id != 0 && w.cities[k].owner & 15 == civ)
                    .collect()
            };
            let civ = (1..=5).max_by_key(|&civ| own(w, civ).len()).unwrap();
            let me = usize::from(civ);
            let cities = own(w, civ);
            assert!(cities.len() > 1, "{policy:?}");
            w.research[me].target = PHILOSOPHY as i16;
            w.research[me].progress = 30000;
            (w.governments[me], w.science_rates[me], w.tax_rates[me]) = (1, 6, 4);
            let acquired = w.research[me].acquired;
            let old = cities
                .iter()
                .copied()
                .find(|&k| w.cities[k].has_building(1));
            let old = old.expect("a capital");
            let new = cities.iter().copied().find(|&k| k != old).unwrap();
            w.cities[new].building = -1;
            w.cities[new].shield_box = 5000;
            w.cities[new].flags &= !1;
            // The round without the civ's own orders, which could turn to something else.
            let player = c.game.players[me].take();
            c.game.play_turn();
            c.game.players[me] = player;
            let w = &c.game.world;
            let palaces: Vec<_> = own(w, civ)
                .into_iter()
                .filter(|&k| w.cities[k].has_building(1))
                .collect();
            assert_eq!(palaces, [new], "{policy:?}");
            assert_eq!(w.capital_distance(new), 0);
            assert!(w.capital_distance(old) > 0, "{policy:?}");
            c.advance(2).unwrap();
            let w = &c.game.world;
            assert!(w.techs[me][PHILOSOPHY / 8] >> (PHILOSOPHY % 8) & 1 != 0);
            let learnt = w.research[me].acquired - acquired;
            assert_eq!(learnt, 1 + u8::from(first), "{policy:?} {first}");
            assert_eq!(w.free_research[me], 0);
        }
    }
}
