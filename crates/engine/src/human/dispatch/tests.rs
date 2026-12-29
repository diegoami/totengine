use super::*;
use crate::campaign::AiPolicy;
use crate::newgame::NewGameConfig;
use crate::unit_orders::NONE;
use crate::{City, WorldState};

const ME: u8 = 1;
const FOE: u8 = 2;
const THIRD: u8 = 3;
const EMBASSY_WITH: u32 = 0x81;

fn rules() -> tot_kit::Rules {
    tot_kit::parse_rules(&format!(
        "{}\n{}",
        include_str!("../../../tests/fixtures/campaign-rules.txt"),
        include_str!("../../../tests/fixtures/builtin-settings.txt")
    ))
}

fn city(slot: usize, owner: u8, at: (u16, u16)) -> City {
    let mut city = crate::boot(&crate::tests_support::synthetic_save(), 1).cities[0].clone();
    (city.owner, city.original_owner) = (u16::from(owner), owner);
    (city.x, city.y, city.map_id) = (at.0, at.1, 0);
    (city.city_id, city.name) = (100 + slot as u32, format!("Town {slot}"));
    (city.route_count, city.route_partners) = (0, [-1; 3]);
    (city.building, city.buildings) = (2, Default::default());
    city
}

/// Open grassland. Towns 0 and 1 are the person's, 2 and 3 the foe's, 4 the third civ's; a unit of each stands in its first.
fn game() -> Box<Game> {
    let config = NewGameConfig {
        civilizations: 4,
        ..Default::default()
    };
    let session =
        HumanSession::generated_with_policy(config, rules(), ME, AiPolicy::OriginalUnits1);
    let mut game = session.unwrap().game;
    let w = &mut game.world;
    w.map.terrain.fill(2);
    w.map.improvements.fill(0);
    w.wonders = [-1; 28];
    w.diplomacy = [[0x2001; 8]; 8];
    let towns = [
        (ME, 10, 10),
        (ME, 20, 10),
        (FOE, 10, 20),
        (FOE, 20, 20),
        (THIRD, 30, 20),
    ];
    let towns = towns.iter().enumerate();
    w.cities = towns
        .map(|(k, &(owner, x, y))| city(k, owner, (x, y)))
        .collect();
    let blank = w.units[0].clone();
    w.units = [(ME, 10, 10), (FOE, 10, 20), (THIRD, 30, 20)]
        .iter()
        .enumerate()
        .map(|(k, &(owner, x, y))| crate::Unit {
            id: 500 + k as u32,
            type_id: 2,
            owner,
            x,
            y,
            orders: NONE,
            ..blank.clone()
        })
        .collect();
    game
}

fn g_with(slot: usize, item: i8) -> Box<Game> {
    let mut g = game();
    g.world.cities[slot].building = item;
    g
}

/// What the person hears of a move of `FOE`'s that changes the world so.
fn told(game: &mut Game, change: impl FnOnce(&mut WorldState)) -> Vec<Dispatch> {
    let watch = Watch::new(game, ME, FOE);
    change(&mut game.world);
    let mut rumours = Rumours::default();
    let world = watch
        .before
        .of_the_world(game, ME, FOE, false, &mut rumours);
    let mut out = watch.report(game, ME, FOE);
    out.extend(world);
    out
}

fn deed_done(w: &mut WorldState, detail: Detail) {
    let new = || Box::new(crate::native_ai::NativeAi::new(1));
    w.native_ai
        .get_or_insert_with(new)
        .deeds
        .push((FOE, 1, detail));
}

fn town(slot: usize) -> String {
    format!("Town {slot}")
}

/// A unit that is suddenly the acting civ's was bribed; one that went over with its city is told with it.
#[test]
fn a_bribed_unit_is_told_unless_it_went_with_a_city() {
    let bribed = Dispatch::Bribed {
        civ: FOE,
        kind: 2,
        at: (10, 10),
    };
    let bought = |w: &mut WorldState| w.units[0].owner = FOE;
    assert_eq!(told(&mut game(), bought), [bribed]);
    // Nobody's doing but the acting civ's.
    assert_eq!(told(&mut game(), |w| w.units[0].owner = THIRD), []);
    let news = told(&mut game(), |w| {
        bought(w);
        w.cities[0].owner = u16::from(FOE);
    });
    assert!(matches!(news[..], [Dispatch::CityLost { .. }]), "{news:?}");
}

/// `@CIVILWAR`: the city was bought. The loss alone would not say why the garrison did not fight.
#[test]
fn an_incited_city_says_that_it_was_bought() {
    let incited = Detail::Incited {
        paid: 300,
        escaped: false,
    };
    let news = told(&mut game(), |w| {
        deed_done(w, incited);
        w.cities[1].owner = u16::from(FOE);
    });
    let revolt = Dispatch::Revolt {
        civ: FOE,
        city: town(1),
    };
    assert_eq!(news[0], revolt);
    assert!(
        matches!(
            &news[1..],
            [Dispatch::CityLost {
                gold: 0,
                razed: false,
                ..
            }]
        ),
        "{news:?}"
    );
    // By storm nobody speaks of a revolt.
    let news = told(&mut game(), |w| w.cities[1].owner = u16::from(FOE));
    assert!(matches!(news[..], [Dispatch::CityLost { .. }]), "{news:?}");
}

#[test]
fn an_embassy_is_told_when_it_is_new() {
    let embassy = Dispatch::Embassy {
        civ: FOE,
        city: town(1),
    };
    let set = |w: &mut WorldState| w.diplomacy[usize::from(FOE)][usize::from(ME)] |= 0x80;
    let done = |w: &mut WorldState| {
        deed_done(w, Detail::None);
        set(w);
    };
    assert_eq!(told(&mut game(), done), [embassy]);
    let mut old = game();
    set(&mut old.world);
    let looked = Dispatch::Investigated {
        civ: FOE,
        city: town(1),
    };
    assert_eq!(told(&mut old, done), [looked]);
}

#[test]
fn a_fallen_city_takes_wonders_and_an_advance_with_it_and_raises_partisans() {
    let mut g = game();
    g.world.wonders[5] = 1;
    g.world.wonders[6] = 0;
    g.world.techs[usize::from(ME)][1] = 0b110;
    g.world.techs[usize::from(FOE)][1] = 0b010;
    let news = told(&mut g, |w| {
        w.cities[1].owner = u16::from(FOE);
        // The third is nothing the person knows.
        w.techs[usize::from(FOE)][1] = 0b1110;
        let rebel = w.units[0].clone();
        w.units.push(crate::Unit {
            id: 900,
            type_id: 9,
            ..rebel
        });
    });
    let expected = [
        Dispatch::WonderLost {
            civ: FOE,
            wonder: 5,
        },
        Dispatch::CityLost {
            civ: FOE,
            name: town(1),
            at: (20, 10),
            gold: 0,
            razed: false,
        },
        Dispatch::AdvanceTaken {
            civ: FOE,
            advance: 10,
        },
        Dispatch::Partisans { city: town(1) },
    ];
    assert_eq!(news, expected);
    // The Partisans were there before the first city falls.
    let news = told(&mut g, |w| w.cities[0].owner = u16::from(FOE));
    assert!(
        !news.iter().any(|n| matches!(n, Dispatch::Partisans { .. })),
        "{news:?}"
    );
}

/// Who is missing after another civ's order was not always attacked by it.
#[test]
fn units_that_nobody_fought_are_not_called_attacked() {
    let mut g = game();
    let mine = g.world.units[0].clone();
    assert_eq!(mine.owner, ME);
    let slot = |g: &Game, n: usize| {
        (g.world.cities.iter().enumerate())
            .filter(|(_, c)| c.city_id != 0 && c.owner & 15 == u16::from(ME))
            .nth(n)
            .unwrap()
            .0
    };
    let home = slot(&g, 0);
    let (x, y) = (g.world.cities[home].x, g.world.cities[home].y);
    let away = (x + 12, y);
    (g.world.units[0].x, g.world.units[0].y) = away;
    g.world.units[0].home = home as u16;
    let name = g.world.cities[home].name.clone();
    let kind = mine.type_id;
    let fall = |news: Vec<Dispatch>| -> Vec<Dispatch> {
        let of_units =
            |d: &Dispatch| matches!(d, Dispatch::Attacked { .. } | Dispatch::Gone { .. });
        news.into_iter().filter(of_units).collect()
    };
    let gone = |town: Option<String>, at| Dispatch::Gone {
        town,
        at,
        lost: vec![kind],
    };
    let before = g.world.clone();
    let news = told(&mut g, |w| {
        w.cities[home].owner = u16::from(FOE);
        w.units[0].id = 0;
    });
    assert_eq!(fall(news), [gone(Some(name), (x, y))], "with its home");
    g.world = before.clone();
    let news = told(&mut g, |w| w.units[0].id = 0);
    assert_eq!(fall(news), [gone(None, away)], "a script took it");
    // In the area of a nuclear missile it was attacked, though the blow fell beside it.
    g.world = before;
    let nuclear = (0..80).find(|&k| g.rules.unit_attack(k).is_some_and(|a| a >= NUCLEAR));
    let nuclear = nuclear.map(|k| k as u8).unwrap_or_else(|| {
        g.rules.sections.get_mut("UNITS").unwrap().rows[7][5] = "99a".into();
        7
    });
    let news = told(&mut g, |w| {
        deed_done(w, Detail::Declined);
        let ai = w.native_ai.as_mut().unwrap();
        ai.deeds.clear();
        ai.blows.push(crate::native_ai::parley::Blow {
            civ: FOE,
            kind: nuclear,
            rival: ME,
            at: (away.0 + 2, away.1),
            won: true,
        });
        w.units[0].id = 0;
    });
    let struck = |d: &Dispatch| matches!(d, Dispatch::Attacked { kind: Some(k), at, lost, .. } if *k == nuclear && *at == away && *lost == [kind]);
    assert!(fall(news).iter().any(struck));
}

#[test]
fn a_missile_shot_down_is_no_ordinary_attack() {
    let mut g = game();
    let blow = |kind: u8, won: bool| crate::native_ai::parley::Blow {
        civ: FOE,
        kind,
        rival: ME,
        at: (20, 10),
        won,
    };
    let nuclear = (0..80).find(|&k| g.rules.unit_attack(k).is_some_and(|a| a >= NUCLEAR));
    let nuclear = nuclear.map(|k| k as u8).unwrap_or_else(|| {
        g.rules.sections.get_mut("UNITS").unwrap().rows[7][5] = "99a".into();
        7
    });
    let mut strike = |kind: u8, won: bool| {
        told(&mut g, |w| {
            deed_done(w, Detail::Declined);
            w.native_ai.as_mut().unwrap().deeds.clear();
            w.native_ai.as_mut().unwrap().blows.push(blow(kind, won));
        })
    };
    let stopped = Dispatch::NukeStopped {
        civ: FOE,
        city: town(1),
    };
    assert_eq!(strike(nuclear, false), [stopped]);
    assert!(matches!(
        strike(nuclear, true)[..],
        [Dispatch::Attacked { won: true, .. }]
    ));
    assert!(matches!(
        strike(2, false)[..],
        [Dispatch::Attacked { won: false, .. }]
    ));
}

#[test]
fn an_envoy_sent_home_is_told() {
    let mut g = game();
    g.rules.sections.get_mut("UNITS").unwrap().rows[7][11] = "6".into();
    let envoy = 7;
    assert_eq!(g.rules.unit_role(7), Some(6));
    (g.world.units[0].type_id, g.world.units[0].x) = (envoy, 14);
    let home = Dispatch::EnvoyExpelled {
        civ: FOE,
        kind: envoy,
        at: (14, 10),
    };
    assert_eq!(told(&mut g, |w| w.units[0].x = 10), [home]);
    assert_eq!(told(&mut g, |_| ()), [], "it stays where it is");
    g.world.units[0].type_id = 2;
    assert_eq!(told(&mut g, |w| w.units[0].x = 14), []);
}

#[test]
fn pillage_and_the_end_of_trade_are_told_though_the_original_is_silent() {
    let mut g = game();
    let i = g.world.map.stored_index(22, 10).unwrap();
    let j = g.world.map.stored_index(18, 10).unwrap();
    (g.world.map.improvements[i], g.world.map.road[j]) = (4, true);
    g.world.cities[0].route_count = 2;
    g.world.cities[0].route_partners = [2, 4, -1];
    let mut raid = g;
    let news = told(&mut raid, |w| {
        (w.units[1].x, w.units[1].y) = (22, 10);
        w.map.improvements[i] = 0;
        // Nobody of theirs stands here.
        w.map.road[j] = false;
    });
    assert_eq!(
        news,
        [Dispatch::Pillaged {
            civ: FOE,
            at: (22, 10)
        }]
    );
    let news = told(&mut raid, |w| {
        w.cities[0].route_count = 1;
        w.cities[0].route_partners = [4, -1, -1];
    });
    let ended = Dispatch::TradeEnded {
        city: town(0),
        with: town(2),
    };
    assert_eq!(news, [ended]);
}

#[test]
fn treaties_of_others_are_heard_of_through_an_embassy() {
    let (a, b) = (usize::from(FOE), usize::from(THIRD));
    let set =
        |word: u32| move |w: &mut WorldState| (w.diplomacy[a][b], w.diplomacy[b][a]) = (word, word);
    let news = |before: u32, now: u32| {
        let mut g = game();
        set(before)(&mut g.world);
        assert_eq!(told(&mut g, set(now)), [], "nobody told us");
        set(before)(&mut g.world);
        g.world.diplomacy[usize::from(ME)][b] |= EMBASSY_WITH;
        let mut news = told(&mut g, set(now));
        assert_eq!(news.len(), 1, "{before:x} {now:x}");
        match news.remove(0) {
            Dispatch::Pact {
                civ: FOE,
                other: THIRD,
                pact,
            } => pact,
            other => panic!("{other:?}"),
        }
    };
    assert_eq!(news(0x2001, 0x0005), PactNews::Peace);
    assert_eq!(news(0x0005, 0x000d), PactNews::Alliance);
    assert_eq!(news(0x000d, 0x0005), PactNews::AllianceEnded);
    assert_eq!(news(0x0005, 0x2001), PactNews::PeaceBroken);
    assert_eq!(news(0x0001, 0x2001), PactNews::War);
    assert_eq!(news(0x2001, 0x0001), PactNews::WarOver);
    // Marco Polo's Embassy tells as well.
    let mut g = game();
    g.world.wonders[9] = 0;
    assert_eq!(told(&mut g, set(5)).len(), 1);
}

#[test]
fn a_conquest_among_others_is_told_to_an_ally_and_to_an_embassy() {
    let taken = |word: u32, with: u8| {
        let mut g = game();
        g.world.diplomacy[usize::from(ME)][usize::from(with)] = word;
        let news = told(&mut g, |w| w.cities[4].owner = u16::from(FOE));
        news.into_iter().find_map(|n| match n {
            Dispatch::CityTaken {
                civ: FOE,
                from: THIRD,
                side,
                ..
            } => Some(side),
            _ => None,
        })
    };
    assert_eq!(taken(0x2001, FOE), None);
    assert_eq!(taken(EMBASSY_WITH, FOE), Some(Side::Others));
    assert_eq!(taken(EMBASSY_WITH, THIRD), Some(Side::Others));
    assert_eq!(taken(9, FOE), Some(Side::AllyWon));
    assert_eq!(taken(9, THIRD), Some(Side::AllyLost));
}

#[test]
fn wonders_of_others_are_told_from_begin_to_end() {
    let mut g = game();
    let mut rumours = Rumours::default();
    let mut hear = |change: &dyn Fn(&mut WorldState)| -> Vec<(u8, Work)> {
        let before = Before::new(&g, ME);
        change(&mut g.world);
        let news = before.of_the_world(&g, ME, FOE, true, &mut rumours);
        let told = news.into_iter().map(|n| match n {
            Dispatch::Wonder {
                civ: FOE,
                wonder,
                work,
                ..
            } => (wonder, work),
            other => panic!("{other:?}"),
        });
        told.collect()
    };
    let build = |slot: usize, item: i8| move |w: &mut WorldState| w.cities[slot].building = item;
    assert_eq!(hear(&build(2, -43)), [(3, Work::Begun)]);
    // A second city at the same work is no news, nor is its leaving it.
    assert_eq!(hear(&build(3, -43)), []);
    assert_eq!(hear(&build(3, 2)), []);
    assert_eq!(hear(&build(2, -45)), [(5, Work::ChangedFrom(3))]);
    assert_eq!(hear(&build(2, 2)), [(5, Work::GivenUp)]);
    // Each wonder is begun once and given up once.
    assert_eq!(hear(&build(2, -43)), []);
    assert_eq!(hear(&build(2, 2)), [(3, Work::GivenUp)]);
    assert_eq!(hear(&build(2, -43)), []);
    assert_eq!(hear(&build(2, 2)), []);
    assert_eq!(hear(&build(2, -43)), []);
    // Begun where nobody saw it; another city that joins is no news.
    hear(&|w| w.cities[3].building = 2);
    let before = Before::new(&g_with(3, -47), ME);
    let mut joined = g_with(3, -47);
    joined.world.cities[2].building = -47;
    let news = before.of_the_world(&joined, ME, FOE, true, &mut Rumours::default());
    assert_eq!(news, []);
    let built = |w: &mut WorldState| (w.wonders[3], w.cities[2].building) = (2, 2);
    assert_eq!(hear(&built), [(3, Work::Built)]);
}

#[test]
fn a_moved_capital_an_end_and_a_civil_war_are_told_to_everybody() {
    let palace = |w: &mut WorldState, slot: usize| w.cities[slot].buildings[0] |= 1 << 1;
    let capital = |old: bool| {
        let mut g = game();
        if old {
            palace(&mut g.world, 2);
        }
        let before = Before::new(&g, ME);
        g.world.cities[2].buildings[0] = 0;
        palace(&mut g.world, 3);
        before.of_the_world(&g, ME, FOE, true, &mut Rumours::default())
    };
    let moved = Dispatch::CapitalMoved {
        civ: FOE,
        city: town(3),
    };
    assert_eq!(capital(true), [moved]);
    assert_eq!(capital(false), []);

    let news = told(&mut game(), |w| {
        w.cities[4].city_id = 0;
        w.units[2].id = 0;
    });
    let end = Dispatch::CivDestroyed {
        civ: THIRD,
        by: Some(FOE),
    };
    assert_eq!(news, [end]);

    let mut g = game();
    let news = told(&mut g, |w| w.cities[3].owner = 5);
    let split = Dispatch::CivilWar {
        civ: FOE,
        rebels: 5,
    };
    assert_eq!(news, [split]);
}
