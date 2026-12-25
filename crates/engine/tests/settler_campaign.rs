use engine::campaign::{AiPolicy, Campaign};
use engine::newgame::NewGameConfig;
use engine::player::{Game, Order, OrderResult};
use engine::worldgen::WorldConfig;
use tot_kit::Rules;

fn rules() -> Rules {
    let text = concat!(
        include_str!("fixtures/campaign-rules.txt"),
        "\n",
        include_str!("fixtures/builtin-settings.txt")
    );
    // Give small cities room to receive settlers before requiring buildings.
    let text = text.replace(
        "16 ; authored empire setting\n1\n1\n",
        "16 ; authored empire setting\n7\n12\n",
    );
    tot_kit::parse_rules(&text)
}

fn config(seed: u32) -> NewGameConfig {
    NewGameConfig {
        world: WorldConfig {
            width: 40,
            height: 30,
            seed,
            ..Default::default()
        },
        gameplay_seed: seed,
        civilizations: 4,
        difficulty: (seed % 6) as u8,
        ..Default::default()
    }
}

#[test]
fn settler_policy_develops_and_replays_generated_campaigns() {
    let policy = AiPolicy::parse("settler-1").unwrap();
    let games: Vec<_> = (1..=6)
        .map(|seed| {
            std::thread::spawn(move || {
                let setup = config(seed);
                let mut campaign = Campaign::with_policy(setup, rules(), policy).unwrap();
                campaign.advance(60).unwrap();
                let checkpoint = campaign.checkpoint();
                campaign.advance(60).unwrap();
                let log = campaign.game.log();
                let count = |prefix| {
                    log.lines()
                        .filter_map(|line| line.split_once(" = "))
                        .filter(|(_, result)| result.starts_with(prefix))
                        .count()
                };
                let counts = (count("founded "), count("joined "), count("job-started"));
                assert!(
                    counts.0 >= usize::from(setup.civilizations),
                    "seed {seed}: {counts:?}"
                );
                let worked = campaign
                    .game
                    .world
                    .map
                    .improvements
                    .iter()
                    .filter(|&&bits| bits & 0x1c != 0)
                    .count();
                let replay = Game::replay_generated(setup, rules(), log).unwrap();
                assert_eq!(campaign.game.world.checksum(), replay.world.checksum());
                if seed == 1 {
                    let mut resumed = Campaign::restore(rules(), &checkpoint).unwrap();
                    assert_eq!(resumed.policy(), policy);
                    resumed.advance(60).unwrap();
                    assert_eq!(resumed.checkpoint(), campaign.checkpoint());
                }
                (seed, counts, worked)
            })
        })
        .collect();
    let counts: Vec<_> = games.into_iter().map(|game| game.join().unwrap()).collect();
    eprintln!("seed, (founding, joining, terrain work), improved tiles: {counts:?}");
    assert!(counts.iter().any(|(_, (_, joins, _), _)| *joins > 0));
    assert!(counts
        .iter()
        .any(|(_, (_, _, jobs), worked)| *jobs > 0 && *worked > 0));
}

#[test]
fn joining_validates_ownership_location_and_growth_before_consuming_the_settler() {
    let rules = rules();
    let mut world = engine::newgame::generate(config(3), &rules).unwrap();
    let founder = 0;
    let owner = world.units[founder].owner;
    let city = world.found_city(&rules, founder).unwrap();

    let mut settler = world.units[founder].clone();
    settler.id = 900;
    (settler.x, settler.y) = (world.cities[city].x, world.cities[city].y);
    settler.moves_left = 3;
    let unit = world.units.len();
    world.units.push(settler);
    let order = Order::JoinCity { unit, city };

    let rival = world.units.iter().find(|u| u.owner != owner).unwrap().owner;
    assert_eq!(
        world.apply_order(&rules, None, rival, order),
        OrderResult::Rejected("not your unit")
    );
    let x = world.units[unit].x;
    world.units[unit].x = (x + 2) % config(3).world.width;
    assert_eq!(
        world.apply_order(&rules, None, owner, order),
        OrderResult::Rejected("settler is not in this city")
    );
    world.units[unit].x = x;

    let limit = world
        .city_growth_context(&rules, city)
        .unwrap()
        .aqueduct_limit;
    world.cities[city].size = u16::from(limit);
    assert_eq!(
        world.apply_order(&rules, None, owner, order),
        OrderResult::Rejected("city cannot grow")
    );
    assert_eq!(world.cities[city].size, u16::from(limit));
    assert_eq!(world.units[unit].id, 900);

    world.cities[city].size = 1;
    assert_eq!(
        world.apply_order(&rules, None, owner, order),
        OrderResult::Joined(city)
    );
    assert_eq!(world.cities[city].size, 2);
    assert_eq!(world.units[unit].id, 0);
    assert_eq!(
        world.apply_order(&rules, None, owner, order),
        OrderResult::Rejected("not your unit")
    );
}
