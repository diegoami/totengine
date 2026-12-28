use super::*;
use crate::campaign::AiPolicy;
use crate::human::HumanSession;
use crate::lineup::LineUp;
use crate::newgame::{generate, NewGameConfig};
use crate::player::TileView;

const LEGION: u8 = 1;

/// Unit 1 attacks with 6 and defends with 1, unit 2 is as the fixture has it.
pub(super) fn rules() -> Rules {
    let mut rules = tot_kit::parse_rules(&format!(
        "{}\n{}",
        include_str!("../../../tests/fixtures/campaign-rules.txt"),
        include_str!("../../../tests/fixtures/builtin-settings.txt")
    ));
    rules.sections.get_mut("UNITS").unwrap().rows[1][5] = "6a".into();
    rules
}

pub(super) fn unit(index: usize, owner: u8, x: u16, y: u16) -> UnitView {
    UnitView {
        index,
        type_id: LEGION,
        owner,
        x,
        y,
        moves_left: if owner == 1 { 3 } else { 0 },
        veteran: false,
    }
}

pub(super) fn city(index: usize, owner: u8, x: u16, y: u16) -> CityView {
    CityView {
        index,
        name: String::new(),
        owner,
        x,
        y,
        size: 3,
        building: None,
        shield_box: None,
        output: None,
    }
}

/// Open land of 20 by 16, all of it known.
pub(super) fn field(rules: &Rules) -> Observation {
    let world = generate(Default::default(), rules).unwrap();
    let mut obs = world.observe(rules, 1, None);
    (obs.w2, obs.h, obs.wraps) = (40, 16, false);
    let land = TileView {
        terrain: 1,
        river: false,
        special: false,
        road: false,
        rail: false,
    };
    obs.seen = vec![Some(land); 20 * 16];
    obs.improvements = vec![0; 20 * 16];
    obs.research.target = Some(0);
    obs.research.available = vec![0];
    obs.units.clear();
    obs.unit_orders.clear();
    obs.cities.clear();
    obs.city_economy.clear();
    obs
}

pub(super) fn bot(rules: &Rules) -> BuiltIn2 {
    BuiltIn2::new(rules, 7, 1).unwrap()
}

#[test]
fn a_lone_guard_digs_in_and_stays() {
    let rules = rules();
    let mut obs = field(&rules);
    obs.cities = vec![city(0, 1, 10, 8)];
    obs.units = vec![unit(0, 1, 10, 8)];
    let mut ai = bot(&rules);
    assert_eq!(ai.act(&obs), Order::Fortify { unit: 0 });
    obs.unit_orders = vec![(0, 2)];
    obs.turn += 1;
    assert_eq!(ai.act(&obs), Order::EndTurn, "it is dug in already");
}

#[test]
fn a_threatened_city_calls_the_nearest_soldier() {
    let rules = rules();
    let mut obs = field(&rules);
    obs.cities = vec![city(0, 1, 10, 8)];
    obs.units = vec![
        unit(0, 1, 10, 8),
        unit(1, 1, 18, 8),
        unit(2, 1, 24, 8),
        unit(3, 2, 6, 6),
    ];
    obs.unit_orders = vec![(0, 2)];
    let mut ai = bot(&rules);
    let first = ai.act(&obs);
    assert!(
        matches!(first, Order::SetProduction { city: 0, .. }),
        "the city builds a guard too"
    );
    let Order::Move { unit, to } = ai.act(&obs) else {
        panic!("nobody comes")
    };
    assert_eq!(unit, 1);
    assert!(tiles::apart(&obs, to, (10, 8)) < tiles::apart(&obs, (18, 8), (10, 8)));
}

#[test]
fn an_attack_is_weighed_by_its_chance_and_by_what_falls() {
    let rules = rules();
    let mut obs = field(&rules);
    obs.units = vec![unit(0, 1, 10, 8), unit(1, 2, 12, 8)];
    let ai = bot(&rules);
    let even = ai.odds.chance(&obs, &obs.units[0], &obs.units[1], None);
    assert!((0.5..1.).contains(&even), "{even}");
    let mut held = obs.clone();
    held.cities = vec![city(5, 2, 12, 8)];
    let in_city = ai.odds.chance(&held, &held.units[0], &held.units[1], None);
    assert!(in_city < even);
    let worth = |obs: &Observation| {
        let at = obs.index(12, 8).unwrap();
        ai.worth(obs, &BuiltIn2::board(obs), &obs.units[0], at)
            .unwrap()
            .0
    };
    let one = worth(&obs);
    obs.units.push(unit(2, 2, 12, 8));
    assert!(worth(&obs) > one, "a stack in the open falls together");
}

#[test]
fn the_chance_is_that_of_the_battles_fought() {
    // 48 against 24 of strength, ten hit points each: counted from the engine's own round loop.
    let rules = rules();
    let mut obs = field(&rules);
    obs.units = vec![unit(0, 1, 10, 8), unit(1, 2, 12, 8)];
    let ai = bot(&rules);
    let (a, d) = (&obs.units[0], &obs.units[1]);
    let side = |strength: i32, k: &Kind| crate::combat::Fighter {
        strength,
        hp: k.hits,
        firepower: k.fire,
        damage: 0,
        wonder7: false,
    };
    let mut rand = crate::combat::CrtRand::new(1);
    let (attack, defense) = (
        ai.kind(a).attack * 8,
        ai.odds.strength(&obs, d, None, ai.kind(a)),
    );
    let won = (0..4000)
        .filter(|_| {
            let (a, d) = (side(attack, ai.kind(a)), side(defense, ai.kind(d)));
            crate::combat::resolve(&mut rand, a, d, false).attacker_won
        })
        .count();
    let chance = ai.odds.chance(&obs, a, d, None);
    assert!(
        (chance - won as f64 / 4000.).abs() < 0.03,
        "{chance} and {won}"
    );
}

#[test]
fn an_army_marches_on_the_nearest_city_and_takes_an_empty_one() {
    let rules = rules();
    let mut obs = field(&rules);
    obs.cities = vec![city(0, 2, 30, 8)];
    obs.units = vec![unit(0, 1, 10, 8)];
    let mut ai = bot(&rules);
    assert_eq!(
        ai.act(&obs),
        Order::Move {
            unit: 0,
            to: (12, 8)
        }
    );
    obs.units[0].x = 28;
    obs.turn += 1;
    assert_eq!(ai.act(&obs), Order::OccupyCity { unit: 0, city: 0 });
}

#[test]
fn it_is_for_watched_games_only_and_no_save_names_it() {
    assert!(AiPolicy::parse(POLICY).is_err());
    let line = LineUp::parse("builtin-1,3=builtin-2").unwrap();
    assert_eq!(line.of(3), AiPolicy::BuiltIn2);
    assert_eq!(line.to_string(), "builtin-1,3=builtin-2");
    let config = NewGameConfig::default();
    assert!(HumanSession::generated_with_policy(config, rules(), 1, AiPolicy::BuiltIn2).is_err());
}

#[test]
fn a_watched_game_of_it_is_the_same_twice() {
    let play = || {
        let bots = LineUp::from(AiPolicy::BuiltIn2);
        let mut s =
            HumanSession::watch_generated(NewGameConfig::default(), rules(), 1, bots).unwrap();
        for _ in 0..40 {
            s.advance(256);
        }
        s.order_log().to_string()
    };
    let log = play();
    assert!(log.contains("= fortified"));
    assert_eq!(log, play());
}

#[test]
fn it_buys_at_a_persons_price_and_conditions() {
    let rules = rules();
    let mut world = generate(Default::default(), &rules).unwrap();
    let settler = world
        .units
        .iter()
        .position(|u| u.id != 0 && u.owner == 1 && u.type_id == 0);
    let founded = world.apply_order(
        &rules,
        None,
        1,
        Order::FoundCity {
            unit: settler.unwrap(),
        },
    );
    let OrderResult::Founded(city) = founded else {
        panic!("{founded}")
    };
    world.treasury[1] = 5000;
    // What is in production, how much is stored, disorder, and an empty treasury.
    for (item, stored, disorder, gold) in [
        (LEGION as i8, 0, 0, 5000),
        (LEGION as i8, 7, 0, 5000),
        (LEGION as i8, 7, 1, 5000),
        (-2, 3, 1, 5000),
        (-39, 0, 0, 5000),
        (LEGION as i8, 200, 0, 5000),
        (LEGION as i8, 0, 0, 1),
    ] {
        let c = &mut world.cities[city];
        (c.building, c.shield_box, c.flags) = (item, stored, disorder);
        world.treasury[1] = gold;
        let (mut person, mut computer) = (world.clone(), world.clone());
        (person.human_mask, computer.human_mask) = (1 << 1, 0);
        let quote = person.quote_hurry(&rules, 1, city);
        assert_eq!(quote, computer.hurry_price(&rules, 1, city));
        let Ok(quote) = quote else { continue };
        let buys = Order::BuyProduction { city, quote };
        let results = [&mut person, &mut computer].map(|w| w.apply_order(&rules, None, 1, buys));
        assert_eq!(results[0], results[1]);
        assert_eq!(person.treasury, computer.treasury);
        assert_eq!(
            person.cities[city].shield_box,
            computer.cities[city].shield_box
        );
    }
}

#[test]
fn an_army_knows_no_way_to_another_map() {
    use crate::several_maps::row_on;
    let rules = rules();
    let mut obs = field(&rules);
    obs.seen = obs.seen.repeat(2);
    obs.improvements = vec![0; obs.seen.len()];
    let below = |y| row_on(1, y);
    assert_eq!(obs.index(4, below(2).into()), Some(20 * 16 + 2 * 20 + 2));
    assert_eq!(obs.beside((4, 15), (0, 2)), None);
    // The city stands on the second map: the soldier of that map marches, the one of the first does not.
    obs.cities = vec![city(0, 2, 30, below(8))];
    obs.units = vec![unit(0, 1, 10, 8), unit(1, 1, 10, below(8))];
    let mut ai = bot(&rules);
    assert_eq!(ai.act(&obs), Order::Fortify { unit: 0 });
    obs.units[0].moves_left = 0;
    let to = (12, below(8));
    assert_eq!(ai.act(&obs), Order::Move { unit: 1, to });
}

#[test]
fn a_soldier_with_no_way_nearer_does_not_step_to_and_fro() {
    let rules = rules();
    let mut bot = bot(&rules);
    let mut obs = field(&rules);
    obs.units = vec![unit(1, 1, 10, 6)];
    // As before a closed way: every tile is as near as the next.
    let mut far = vec![5; obs.seen.len()];
    let mut been = HashSet::new();
    for _ in 0..TRAIL {
        let u = obs.units[0].clone();
        assert!(been.insert((u.x, u.y)), "back at {:?}", (u.x, u.y));
        let to = bot.follow(&obs, &BuiltIn2::board(&obs), &u, &far).unwrap();
        bot.leave(&u);
        (obs.units[0].x, obs.units[0].y) = to;
    }
    // Back is allowed where it leads nearer.
    let left = *bot.trails[&1].back().unwrap();
    far[at(&obs, left).unwrap()] = 4;
    let to = bot.follow(&obs, &BuiltIn2::board(&obs), &obs.units[0], &far);
    assert_eq!(to, Some(left));
}

/// What the player sees closer: these cities have walls; in the open the stack falls together, or the defender alone.
pub(super) fn closer(walled: &[usize], dies_alone: bool) -> crate::player::Closer {
    crate::player::Closer {
        walled: walled.to_vec(),
        dies_alone,
        vital: Vec::new(),
        damage: vec![],
        objectives: vec![],
        hurry: vec![],
        sales: vec![],
        asks: vec![],
        friends: vec![],
    }
}

#[test]
fn where_only_the_defender_dies_a_stack_is_worth_no_more() {
    let rules = rules();
    let mut obs = field(&rules);
    obs.units = vec![unit(0, 1, 10, 8), unit(1, 2, 12, 8)];
    obs.closer = Some(closer(&[], true));
    let ai = bot(&rules);
    let worth = |obs: &Observation| {
        let at = obs.index(12, 8).unwrap();
        let b = BuiltIn2::board(obs);
        ai.worth(obs, &b, &obs.units[0], at).unwrap().0
    };
    let one = worth(&obs);
    obs.units.extend([unit(2, 2, 12, 8), unit(3, 2, 12, 8)]);
    assert_eq!(worth(&obs), one);
    obs.closer = Some(closer(&[], false));
    assert!(worth(&obs) > one);
}

#[test]
fn soldiers_are_chosen_by_the_garrison_they_will_meet() {
    let rules = rules();
    let mut obs = field(&rules);
    obs.cities = vec![city(0, 1, 10, 8), city(1, 2, 16, 8)];
    obs.units = vec![unit(0, 2, 16, 8)];
    obs.closer = Some(closer(&[1], false));
    let mut ai = bot(&rules);
    // Two that attack alike; the dearer one goes past walls.
    let t = usize::from(LEGION);
    let mut siege = ai.odds.kinds[t].clone();
    (siege.past_walls, siege.cost) = (true, siege.cost + 1);
    let plain = ai.odds.kinds[t].clone();
    let worth = |ai: &BuiltIn2, obs: &Observation, k: &Kind| {
        let targets = ai.targets(obs, &obs.cities[0]);
        assert_eq!(targets.len(), 1);
        ai.against(obs, k, &targets)
    };
    assert!(ai.targets(&obs, &obs.cities[0]).is_empty(), "none seen yet");
    ai.remember(&obs, &BuiltIn2::board(&obs));
    // It is remembered when it is out of sight.
    obs.units.clear();
    ai.remember(&obs, &BuiltIn2::board(&obs));
    assert!(worth(&ai, &obs, &siege) > worth(&ai, &obs, &plain));
    obs.closer = Some(closer(&[], false));
    assert!(worth(&ai, &obs, &siege) < worth(&ai, &obs, &plain));
    // A city of our own is no target any more.
    obs.cities[1].owner = 1;
    ai.remember(&obs, &BuiltIn2::board(&obs));
    assert!(ai.targets(&obs, &obs.cities[0]).is_empty());
}

#[test]
fn a_lost_attack_counts_where_others_stand_ready_to_follow() {
    let rules = rules();
    let mut obs = field(&rules);
    obs.cities = vec![city(0, 2, 12, 8)];
    obs.units = vec![unit(0, 2, 12, 8), unit(1, 1, 10, 8)];
    obs.closer = Some(closer(&[0], false));
    let ai = bot(&rules);
    let worth = |obs: &Observation| {
        let at = obs.index(12, 8).unwrap();
        let b = BuiltIn2::board(obs);
        ai.worth(obs, &b, &obs.units[1], at).unwrap()
    };
    let alone = worth(&obs);
    for i in 0..FOLLOWERS {
        assert_eq!(worth(&obs), alone, "{i} are too few");
        obs.units.push(unit(2 + i, 1, 10, 8));
    }
    let storm = worth(&obs);
    assert!(storm.0 > alone.0);
    assert_eq!(storm.1, alone.1, "its own chance is the same");
    obs.units[2].moves_left = 0;
    assert_eq!(worth(&obs), alone, "one of them cannot follow now");
}

#[test]
fn the_wear_of_a_battle_is_that_of_the_battles_fought() {
    let rules = rules();
    let ai = bot(&rules);
    let k = &ai.odds.kinds[usize::from(LEGION)];
    let (_, worn) = Odds::battle(k, k, 24, 48, (k.hits, k.hits));
    let side = |strength| crate::combat::Fighter {
        strength,
        hp: k.hits,
        firepower: k.fire,
        damage: 0,
        wonder7: false,
    };
    let mut rand = crate::combat::CrtRand::new(1);
    let mut sum = 0;
    for _ in 0..4000 {
        let r = crate::combat::resolve(&mut rand, side(24), side(48), false);
        if !r.attacker_won {
            sum += r.defender_damage;
        }
    }
    let fought = f64::from(sum) / f64::from(k.hits) / 4000.;
    assert!((worn - fought).abs() < 0.03, "{worn} and {fought}");
}

#[test]
fn the_defender_is_the_one_that_holds_best_in_the_end() {
    let rules = rules();
    let mut obs = field(&rules);
    obs.units = vec![unit(0, 1, 10, 8), unit(1, 2, 12, 8), unit(2, 2, 12, 8)];
    let odds = Odds::new(&rules);
    let holds = |obs: &Observation| odds.defender(obs, &obs.units[0], (12, 8)).map(|u| u.index);
    obs.units[1].veteran = true;
    assert_eq!(holds(&obs), Some(1));
    // The veteran is worn down.
    let mut closer = closer(&[], false);
    closer.damage = vec![(1, 5)];
    obs.closer = Some(closer);
    assert_eq!(holds(&obs), Some(2));
    assert_eq!(odds.defender(&obs, &obs.units[0], (14, 8)), None);
}

/// Over the seam it is a step where the world is round, and the whole width where it is flat.
#[test]
fn the_edges_of_a_map_meet_only_on_a_round_world() {
    let rules = rules();
    let mut obs = field(&rules);
    let (west, east) = ((0, 4), (obs.w2 - 2, 4));
    obs.wraps = true;
    assert_eq!(tiles::apart(&obs, west, east), 1);
    assert_eq!(obs.beside(west, (-2, 0)), Some(east));
    obs.wraps = false;
    assert!(tiles::apart(&obs, west, east) > 4);
    assert_eq!(obs.beside(west, (-2, 0)), None);
}
