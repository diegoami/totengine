//! The original's AI on each map of Midgard, beside a game whose only map that is.
use super::*;
use crate::campaign::AiPolicy;
use crate::player::Game;

/// Midgard with nobody but the units and cities of `map`, among all four maps and as the only one.
/// With `everybody` the others stay in the first.
fn games(map: usize, everybody: bool) -> Option<[Game; 2]> {
    let home = std::path::PathBuf::from(std::env::var_os("CIVTOT_HOME")?);
    let save = std::fs::read(home.join("Midgard/Midgard.SCN")).ok()?;
    let (mut all, mut ours, alone, its) = pair(map)?;
    if !everybody {
        // Nobody is to leave.
        ours.sections.remove("MAP_TRANSPORT_RELATIONSHIPS");
        for u in &mut all.units {
            u.id *= u32::from(map_of(u.y) == map);
        }
        for c in &mut all.cities {
            c.city_id *= u32::from(map_of(c.y) == map);
        }
        all.city_counts = alone.city_counts;
    }
    let fresh = crate::human::ScenarioStartMode::FreshTurn;
    Some([(all, ours), (alone, its)].map(|(mut world, rules)| {
        world.human_mask = 0;
        // Both by the rules of a game on all maps.
        world.corrections = ALL_MAPS;
        world.start_turn(&rules);
        // Raids land on the first map alone.
        world.seed_word = 0;
        let plain = midgard().unwrap().1;
        let mut game =
            Game::scenario_human_on("Midgard", &save, 5, plain, None, 1, false, fresh, false)
                .unwrap()
                .0;
        (game.world, game.rules) = (world, rules);
        game.end = crate::victory::EndState::new(&game.world, &game.rules);
        game.world.count_in_road_steps(&game.rules);
        game.rules.end_unit_table();
        for civ in game.world.living_civs() {
            let player = AiPolicy::OriginalUnits1.player_in(&game, 5, civ).unwrap();
            game.players[usize::from(civ)] = Some(player);
        }
        game
    }))
}

/// Units and cities, with the rows as `map` alone has them.
fn pieces(w: &WorldState, map: usize) -> Vec<String> {
    let units = (w.units.iter().enumerate()).filter(|(_, u)| u.id != 0);
    let units = units.map(|(i, u)| {
        assert_eq!(map_of(u.y), map, "gone: {i} {u:?}");
        let mut u = u.clone();
        u.y = without_map(u.y);
        u.goto = u.goto.map(|to| split(to).1);
        format!("{i} {u:?}")
    });
    let cities = (w.cities.iter().enumerate()).filter(|(_, c)| c.city_id != 0);
    let cities = cities.map(|(i, c)| {
        let mut c = c.clone();
        (c.y, c.map_id) = (without_map(c.y), 0);
        format!("{i} {c:?}")
    });
    units.chain(cities).collect()
}

/// With `original-units-1` in every seat both games go the same way.
#[test]
fn the_originals_ai_on_every_map_as_on_that_map_alone() {
    for map in 0..4 {
        let Some([mut all, mut alone]) = games(map, false) else {
            eprintln!("skipping: Midgard not installed");
            return;
        };
        for round in 0..40 {
            let logs = [all.log().len(), alone.log().len()];
            all.play_turn();
            alone.play_turn();
            let said = [(&all, logs[0]), (&alone, logs[1])].map(|(g, from)| {
                let lines = g.log()[from..]
                    .lines()
                    .filter(|l| !l.starts_with(['R', 'T']));
                lines
                    .map(|l| without_map_word(l).0.into_owned())
                    .collect::<Vec<_>>()
            });
            for (k, (a, b)) in said[0].iter().zip(&said[1]).enumerate() {
                assert_eq!(
                    a,
                    b,
                    "map {map}, round {round}, line {k}, before {:?}",
                    &said[0][k.saturating_sub(6)..k]
                );
            }
            let [a, b] = [(&all, map), (&alone, 0)].map(|(g, map)| pieces(&g.world, map));
            for (a, b) in a.iter().zip(&b) {
                assert_eq!(a, b, "map {map}, round {round}");
            }
            assert_eq!(a.len(), b.len());
        }
        let w = &all.world;
        eprintln!(
            "map {map}: {} units, {} cities",
            w.units.iter().filter(|u| u.id != 0).count(),
            w.cities.iter().filter(|c| c.city_id != 0).count()
        );
    }
}

/// Everybody on all four maps together: nothing is read before it is written, and each people lives on at home.
#[test]
fn the_originals_ai_on_all_maps_at_once() {
    let Some([mut game, _]) = games(0, true) else {
        eprintln!("skipping: Midgard not installed");
        return;
    };
    for _ in 0..40 {
        game.play_turn();
    }
    let w = &game.world;
    let tally = w.native_ai.as_ref().unwrap().tally;
    eprintln!("{tally:?}");
    assert_eq!(
        (tally.missing, tally.off_the_map, tally.production_refusals),
        (0, 0, 0)
    );
    assert!(tally.crossings > 5, "{}", tally.crossings);
    for map in 0..4 {
        let here = |y: u16| map_of(y) == map;
        let units = w.units.iter().filter(|u| u.id != 0 && here(u.y)).count();
        let cities = (w.cities.iter()).filter(|c| c.city_id != 0 && here(c.y));
        eprintln!("map {map}: {units} units, {} cities", cities.count());
        assert!(units > 0);
    }
}

/// A unit of any type does the same whether or not its own and other civs have cities and units on the other maps: the
/// original's loops over them pass by whoever is not on the current map.
#[test]
fn a_visit_knows_nothing_of_the_other_maps() {
    let Some([mut game, _]) = games(0, true) else {
        eprintln!("skipping: Midgard not installed");
        return;
    };
    for _ in 0..3 {
        game.play_turn();
    }
    // Nobody is to leave.
    (game.rules.sections).remove("MAP_TRANSPORT_RELATIONSHIPS");
    let (w, rules) = (&mut game.world, &game.rules);
    // Cities of every civ on every map, some with a unit in them.
    for map in 0..4 {
        for civ in 1..8u8 {
            let n = 37 * usize::from(civ) + 11;
            let at = tile(w, n, |w, at, i| map_of(at.1) == map && free_land(w, at, i));
            city(w, 200 + 8 * map + usize::from(civ), civ, at, 5);
            w.spawn_unit(rules, 2, civ, at.0, at.1);
        }
    }
    for civ in 1..8 {
        for other in 1..8 {
            // At war, and in contact.
            w.diplomacy[civ][other] = 0x2001 * u32::from(civ != other);
        }
    }
    let (mut done, mut moved) = (0, 0);
    for civ in 1..8u8 {
        let mut all = w.clone();
        all.start_turn(rules);
        all.run_unit_ai(rules, None, civ);
        for map in 0..4 {
            let own = |u: &&Unit| u.id != 0 && u.owner == civ && map_of(u.y) == map;
            let Some(slot) = all.units.iter().position(|u| own(&u)) else {
                continue;
            };
            for kind in 0..rules.unit_names().len() {
                // Every type with every other civ.
                if (kind + usize::from(civ)) % 2 != 0 || !all.orders_kind(rules, kind as u8) {
                    continue;
                }
                let mut one = all.clone();
                let u = &mut one.units[slot];
                (u.type_id, u.orders, u.goto) = (kind as u8, 0xff, None);
                u.moves_left = 9;
                one.native_ai.as_mut().unwrap().next_is_for_tests(slot);
                // A new unit takes a free slot; a changed count of slots would end the visit. So both have a free one,
                // and somebody of this map in the last.
                let home = &one.cities[200 + 8 * map + usize::from(civ)];
                let at = (home.x, home.y);
                let free = one.spawn_unit(rules, 2, civ, at.0, at.1).unwrap();
                while one.spawn_unit(rules, 2, civ, at.0, at.1) != Some(one.units.len() - 1) {}
                one.units[free].id = 0;
                // With cities of its own on this map, with those of others alone, or with none at all.
                let stage = kind / 2 % 3;
                for c in &mut one.cities {
                    let gone = stage == 2 || stage == 1 && c.owner & 15 == u16::from(civ);
                    c.city_id *= u32::from(!(gone && map_of(c.y) == map));
                }
                let mut lonely = one.clone();
                for u in &mut lonely.units {
                    u.id *= u32::from(map_of(u.y) == map);
                }
                for c in &mut lonely.cities {
                    c.city_id *= u32::from(map_of(c.y) == map);
                }
                let results = [&mut one, &mut lonely].map(|w| {
                    let said = w.run_unit_ai(rules, None, civ);
                    let on = |y: u16| map_of(y) == map;
                    let units = w.units.iter().filter(|u| u.id != 0 && on(u.y));
                    let mut units: Vec<_> = units.map(|u| format!("{u:?}")).collect();
                    // Where slots are free, a new unit takes one.
                    units.sort();
                    (format!("{said:?}"), units)
                });
                for (a, b) in results[0].1.iter().zip(&results[1].1) {
                    assert_eq!(a, b, "civ {civ}, map {map}, type {kind}");
                }
                assert_eq!(results[0].0, results[1].0);
                assert_eq!(results[0].1.len(), results[1].1.len());
                done += 1;
                let before = &all.units[slot];
                moved +=
                    usize::from((one.units[slot].x, one.units[slot].y) != (before.x, before.y));
            }
        }
    }
    eprintln!("{done} visits, {moved} of them moved");
    assert!(done > 1000 && moved > 400, "{done}, {moved}");
}

/// The cities of a civ have their turn map by map, from the last slot down on each (`0x470a95..0x470c90`).
#[test]
fn cities_take_turns_map_by_map() {
    let Some((mut w, rules, ..)) = pair(0) else {
        eprintln!("skipping: Midgard not installed");
        return;
    };
    for c in &mut w.cities {
        c.city_id = 0;
    }
    for (slot, map) in [(200, 1), (201, 0), (202, 2), (203, 0), (204, 1)] {
        let at = tile(&w, 40 * slot, |w, at, i| {
            map_of(at.1) == map && free_land(w, at, i)
        });
        city(&mut w, slot, 1, at, 3);
        w.cities[slot].food_box = 5000;
    }
    let mut sum = crate::turn::TurnSummary::default();
    w.civ_city_phases(&rules, 1, &mut Default::default(), &mut sum, false);
    assert_eq!(sum.grew, [203, 201, 204, 200, 202]);
}

/// A unit of a civ that means to expand is sent to the transporter near by, walks there and goes through; its orders end.
#[test]
fn a_transporter_is_found_and_taken() {
    let Some([mut game, _]) = games(0, true) else {
        eprintln!("skipping: Midgard not installed");
        return;
    };
    let rules = game.rules.clone();
    let w = &mut game.world;
    // The H Warrior: by transporters alone, not by itself.
    let kind = 2;
    assert!(rules.unit_map_field(kind, 4) != 0 && rules.unit_map_field(kind, 5) == 0);
    let mut taken = 0;
    for site in w.transporters.clone() {
        let (x, y, map) = site.ends[0];
        let (at, far) = ((x as u16, y as u16), site.far_end(map) as usize);
        assert_eq!(map, 0);
        let mut w = w.clone();
        w.start_turn(&rules);
        let Some(from) = w.offset_tile(at.0, at.1, 2, 2) else {
            continue;
        };
        let (Some(i), Some(j)) = (
            w.map.stored_index(from.0, from.1),
            w.map.stored_index(at.0, at.1),
        ) else {
            continue;
        };
        if w.map.landmass[i] != w.map.landmass[j]
            || w.map.terrain[i] == crate::movement::OCEAN_TERRAIN
            || w.map.improvements[j] & 0x82 != 0x82
        {
            continue;
        }
        let there = w.map.stored_index(at.0, row_on(far, at.1)).unwrap();
        let unit = w.spawn_unit(&rules, kind, 1, from.0, from.1).unwrap();
        (w.map.owner[i], w.map.owner[j]) = (1, 1);
        w.map.owner[there] = 0xF;
        w.run_unit_ai(&rules, None, 1);
        let begun = w.clone();
        let mut story = Vec::new();
        for _ in 0..8 {
            let ai = w.native_ai.as_mut().unwrap();
            ai.tables[1].policy = [crate::strategy_tables::EXPAND; 256];
            ai.next_is_for_tests(unit);
            w.units[unit].moves_left = 3;
            w.run_unit_ai(&rules, None, 1);
            let u = &w.units[unit];
            story.push(((u.x, u.y), u.orders, u.goto));
            if map_of(u.y) != 0 {
                break;
            }
        }
        eprintln!("{site:?} from {from:?}: {story:?}");
        // Sent there, it goes through the next time it is asked, not when chance has it.
        if let Some(k) = story.iter().position(|s| s.0 == at) {
            if let Some(next) = story.get(k + 1) {
                assert_eq!(next.0, (at.0, row_on(far, at.1)), "{site:?}");
            }
        }
        // Still under the Go To that led there it goes through as well, and the Go To is over.
        let mut under_way = begun;
        let u = &mut under_way.units[unit];
        (u.x, u.y, u.orders, u.goto) = (at.0, at.1, crate::goto::GOTO, Some(at));
        (u.moves_left, u.stack_pos) = (3, 0);
        let id = u.id;
        let ai = under_way.native_ai.as_mut().unwrap();
        ai.memory(unit, id).sent_on = 0;
        // Even one that was to stand fortified begins anew there.
        ai.memory(unit, id).flags |= crate::native_ai::FORTIFY;
        ai.next_is_for_tests(unit);
        under_way.run_unit_ai(&rules, None, 1);
        let u = &under_way.units[unit];
        assert_eq!((u.x, u.y), (at.0, row_on(far, at.1)));
        assert_eq!(u.orders, crate::unit_orders::FORTIFYING);
        if map_of(w.units[unit].y) == far {
            assert_eq!(split((w.units[unit].x, w.units[unit].y)), (far, at));
            // It digs in there, and its last Go To names the place on this map now.
            let u = &w.units[unit];
            assert_eq!(u.orders, crate::unit_orders::FORTIFYING);
            assert_eq!(u.goto, Some((at.0, row_on(far, at.1))));
            assert!(story[..story.len() - 1].iter().any(|s| s.2 == Some(at)));
            taken += 1;
        }
    }
    eprintln!("{taken} transporters taken");
    assert!(taken > 1);
}

/// No city builds what is barred from its map (`0x49ed9f`), whoever plays it; and a new Palace takes away only that of
/// its own map (`0x4c8cc6`).
#[test]
fn a_city_builds_only_what_its_map_lets_in_and_a_palace_counts_there() {
    let Some((mut w, rules, ..)) = pair(0) else {
        eprintln!("skipping: Midgard not installed");
        return;
    };
    w.techs[1] = [0xFF; 32];
    let cities: Vec<usize> = (0..4).map(|map| 200 + map).collect();
    for (map, &slot) in cities.iter().enumerate() {
        let at = tile(&w, 900, |w, at, i| {
            map_of(at.1) == map && free_land(w, at, i)
        });
        city(&mut w, slot, 1, at, 3);
        w.cities[slot].buildings[0] |= 2;
        let types = 0..rules.unit_names().len();
        let barred = |t: usize| rules.unit_map_field(t, 1) >> map & 1 != 0;
        let (mut may, mut may_not) = (0, 0);
        for t in types {
            let by_rules = w.can_build_unit(&rules, 1, t);
            let here = w.can_set_production(&rules, 1, slot, t as i8);
            assert_eq!(here, by_rules && !barred(t), "type {t} on map {map}");
            may += usize::from(here);
            may_not += usize::from(by_rules && barred(t));
        }
        assert!(
            may > 5 && (map == 0) == (may_not == 0),
            "map {map}: {may}, {may_not}"
        );
        assert!(!barred(w.initial_build(&rules, 1, at.1) as usize));
        assert!(w.can_build_by_rules(&rules, 1, slot, w.initial_build(&rules, 1, at.1)));
    }
    w.take_old_palaces(202);
    let palace = |slot: &usize| w.cities[*slot].buildings[0] & 2 != 0;
    let left: Vec<bool> = cities.iter().map(palace).collect();
    assert_eq!(left, [true, true, false, true]);
}

/// The seed of the resources is the one of the unit's map; Midgard's four differ.
#[test]
fn a_visit_has_the_seed_of_its_map() {
    let Some((w, rules, ..)) = pair(0) else {
        eprintln!("skipping: Midgard not installed");
        return;
    };
    let seeds = (0..4).map(|map| {
        let unit = w.units.iter().position(|u| u.id != 0 && map_of(u.y) == map);
        crate::native_ai::seed_for_tests(&rules, &w, unit.unwrap())
    });
    assert_eq!(seeds.collect::<Vec<_>>(), [44, 28, 60, 38]);
}

/// Who is on another map is nobody's nearest city, nor a bomber's target, even when there is no other.
#[test]
fn nobody_near_is_nobody_at_all() {
    use crate::ai_ferry::air::{AirBombInputs, AirCombatType};
    let Some((mut w, rules, ..)) = pair(0) else {
        eprintln!("skipping: Midgard not installed");
        return;
    };
    w.cities.iter_mut().for_each(|c| c.city_id = 0);
    w.units.iter_mut().for_each(|u| u.id = 0);
    w.human_mask = 0;
    w.diplomacy = Default::default();
    let on = |w: &WorldState, n: usize, map: usize| {
        tile(w, n, |w, at, i| map_of(at.1) == map && free_land(w, at, i))
    };
    let here = on(&w, 500, 0);
    let bomber = w.spawn_unit(&rules, 4, 1, here.0, here.1).unwrap();
    for map in [2, 0] {
        let mut w = w.clone();
        let (town, camp) = (on(&w, 600, map), on(&w, 700, map));
        city(&mut w, 200, 1, town, 3);
        let foe = w.spawn_unit(&rules, 2, 2, camp.0, camp.1).unwrap();
        let at = (i32::from(here.0), i32::from(here.1));
        let found = (map == 0).then_some(200);
        assert_eq!(w.unit_ai_nearest_city(at, None).0, found);
        assert_eq!(w.unit_ai_nearest_city(at, Some(1)).0, found);
        let sites = crate::site::SiteMap::from_world(&w);
        assert_eq!(sites.nearest_city(at.0, at.1).map(|c| c.0), found);
        let strong = AirCombatType {
            attack: 9,
            hp: 9,
            fp: 9,
            ..Default::default()
        };
        let bomb = w.air_bomb(
            &rules,
            bomber,
            &AirBombInputs {
                f58: 1,
                role: 3,
                type_arg: 4,
                at,
                types: vec![strong; 80],
                terrain_def: vec![1; 16],
                unit_bytes: vec![(0, 0xFF); w.units.len()],
            },
        );
        let target = bomb.frame[&0x54] as i32;
        assert_eq!(target, if map == 0 { foe as i32 } else { -1 }, "map {map}");
    }
}

/// An event opens and closes a way between the maps for a type (TRANSPORT), for whoever plays it.
#[test]
fn an_event_opens_a_way_and_closes_it() {
    use crate::events::Effect;
    let Some((mut w, rules, ..)) = pair(0) else {
        eprintln!("skipping: Midgard not installed");
        return;
    };
    w.start_turn(&rules);
    // The H Warrior crosses by transporters alone; the links 0, 1, 2 and 5 lead below.
    let (kind, name) = (2, rules.unit_names()[2].to_string());
    let deep = |w: &WorldState, at: (u16, u16), i: usize| {
        let below = w.map.stored_index(at.0, row_on(2, at.1));
        map_of(at.1) == 0 && free_land(w, at, i) && {
            below.is_some_and(|j| (1..5).contains(&w.map.terrain[j]) && w.map.improvements[j] == 0)
        }
    };
    let at = tile(&w, 40, deep);
    let unit = w.spawn_unit(&rules, kind, 1, at.0, at.1).unwrap();
    let change = |on: bool, w: &mut WorldState| {
        let effect = Effect::ChangeWays {
            unit_name: name.to_uppercase(),
            field: 5,
            link: 1,
            on,
        };
        w.apply_effect(&rules, &effect);
        w.ways_across(&rules, unit)
            .is_ok_and(|ways| ways.contains(&(2, true)))
    };
    let before = w.checksum();
    assert!(change(true, &mut w));
    assert_ne!(w.checksum(), before);
    assert!(!change(false, &mut w));
}

/// Who crosses by itself sees there what it sees at a step: a type that sees two squares, all of them.
#[test]
fn whoever_crosses_sees_as_far_as_ever() {
    let Some((w, rules, ..)) = pair(0) else {
        eprintln!("skipping: Midgard not installed");
        return;
    };
    let at = tile(&w, 300, |w, at, i| map_of(at.1) == 3 && free_land(w, at, i));
    let far = (at.0, row_on(0, without_map(at.1)));
    let sees = |sharp: bool| {
        let mut w = w.clone();
        let kind = (0..rules.unit_names().len()).find(|&t| {
            rules.unit_domain(t) == Some(1) && (rules.unit_flags(t).unwrap_or(0) & 1 != 0) == sharp
        });
        let unit = w.spawn_unit(&rules, kind.unwrap(), 7, at.0, at.1).unwrap();
        w.map.visible.fill(0);
        w.go_across_by_itself(&rules, 7, unit, 0);
        let seen = |(dx, dy): (i32, i32)| {
            let near = w.offset_tile(far.0, far.1, dx, dy).unwrap();
            w.map.visible[w.map.stored_index(near.0, near.1).unwrap()] >> 7 & 1 != 0
        };
        [(1, 1), (2, 2), (0, 4)].map(seen)
    };
    assert_eq!(
        (sees(false), sees(true)),
        ([true, false, false], [true, true, true])
    );
}

/// Settlers of a person build a transporter in four turns: it leads there and back, for good, until it is pillaged or a
/// city is founded on it. The computer's, sent by the same Rules, begin one by lot.
#[test]
fn a_transporter_is_built_used_and_lost() {
    use crate::terrain_work::TRANSPORTER;
    let Some((world, rules, ..)) = pair(0) else {
        eprintln!("skipping: Midgard not installed");
        return;
    };
    let mut w = world.clone();
    w.start_turn(&rules);
    let kind = 1;
    assert_eq!(
        rules.unit_map_field(kind, 3),
        1,
        "the Engineers build by link 0"
    );
    let deep = |w: &WorldState, at: (u16, u16), i: usize| {
        let below = w.map.stored_index(at.0, row_on(2, at.1)).unwrap();
        map_of(at.1) == 0
            && free_land(w, at, i)
            && w.map.improvements[i] == 0
            && (1..5).contains(&w.map.terrain[below])
            && w.map.improvements[below] == 0
    };
    let at = tile(&w, 40, deep);
    let far = (at.0, row_on(2, at.1));
    let unit = w.spawn_unit(&rules, kind, 1, at.0, at.1).unwrap();
    let menu = w.transporters_to_build(&rules, 1, unit).unwrap();
    let offered: Vec<_> = menu
        .iter()
        .map(|m| (m.map, m.open, m.kinds.clone()))
        .collect();
    assert_eq!(offered, [(2, true, vec![0])]);
    // Neither to another map nor by the common command of jobs.
    assert!(w.start_transporter(&rules, 1, unit, (1, 0)).is_err());
    assert!(w.start_transporter(&rules, 1, unit, (2, 1)).is_err());
    assert!(w.start_terrain_job(&rules, 1, unit, TRANSPORTER).is_err());
    assert_eq!(w.units[unit].orders, crate::unit_orders::NONE);
    let (before, count) = (w.checksum(), w.transporters.len());
    w.start_transporter(&rules, 1, unit, (2, 0)).unwrap();
    assert_ne!(w.checksum(), before);
    let mut turns = 1;
    while w.units[unit].orders == TRANSPORTER {
        w.work_terrain_job(&rules, unit, TRANSPORTER);
        turns += 1;
    }
    assert_eq!(turns, 2, "four turns of work, and Engineers do two in one");
    let marked = |w: &WorldState| {
        [at, far].map(|t| w.map.improvements[w.map.stored_index(t.0, t.1).unwrap()] & 0x82 == 0x82)
    };
    assert_eq!(
        (w.transporters.len(), marked(&w)),
        (count + 1, [true, true])
    );
    assert!(
        w.transporters_to_build(&rules, 1, unit).is_err(),
        "one is there"
    );

    // Whoever may use one goes there and back.
    let walker = w.spawn_unit(&rules, 2, 1, at.0, at.1).unwrap();
    w.units[walker].moves_left = 3;
    let here = w.map.stored_index(at.0, at.1).unwrap();
    w.map.owner[here] = 1;
    w.cross_to(&rules, 1, walker, 2).unwrap();
    assert_eq!((w.units[walker].x, w.units[walker].y), far);
    w.cross_to(&rules, 1, walker, 0).unwrap();

    let mut spoilt = w.clone();
    spoilt.pillage_by_itself(&rules, walker).unwrap();
    assert_eq!(marked(&spoilt), [false, false]);
    assert!(spoilt.ways_across(&rules, walker).is_err());
    // The next one takes the place of the lost record.
    spoilt.start_transporter(&rules, 1, unit, (2, 0)).unwrap();
    spoilt.work_terrain_job(&rules, unit, TRANSPORTER);
    assert_eq!(
        (spoilt.transporters.len(), marked(&spoilt)),
        (count + 1, [true, true])
    );

    let city = w.create_city(&rules, 1, at.0, at.1).unwrap();
    assert_eq!(marked(&w), [false, false]);
    assert_eq!(w.city_at(at.0, at.1), Some(city));
    let i = w.map.stored_index(at.0, at.1).unwrap();
    assert_eq!(w.map.improvements[i] & 0xC2, 2, "the city shows");
}

/// Nobody enters a village on ground that the Rules close (`0x5709c1`), not even who may stand there.
#[test]
fn closed_ground_has_no_village() {
    let Some((w, rules, ..)) = pair(0) else {
        eprintln!("skipping: Midgard not installed");
        return;
    };
    let (mut open, mut closed) = (0, 0);
    for i in 0..w.map.terrain.len() {
        let (row, n) = (i / w.map.stored_w, w.map.stored_h);
        let y = (row % n) as u16;
        let x = (2 * (i % w.map.stored_w)) as u16 + (y & 1);
        let at = (x, row_on(row / n, y));
        assert_eq!(w.map.stored_index(at.0, at.1), Some(i));
        if w.map.hut_at(at.0, at.1) {
            let shut = crate::terrain_work::impassable(&rules, w.map.ground(i));
            assert_eq!(w.village_at(&rules, at.0, at.1), !shut);
            open += usize::from(!shut);
            closed += usize::from(shut);
        }
    }
    println!("{open} villages, {closed} on closed ground");
    assert!(open > 20 && closed > 20);
}

/// Settlers whose home is on another map keep to its place on theirs: the original reads the city's x and y alone.
#[test]
fn settlers_with_a_home_on_another_map() {
    use crate::ai_ferry::settler::SettlerDestInputs;
    let Some((mut w, rules, ..)) = pair(0) else {
        eprintln!("skipping: Midgard not installed");
        return;
    };
    w.start_turn(&rules);
    let below = |c: &crate::City| c.city_id != 0 && map_of(c.y) == 2;
    let home = w.cities.iter().position(below).unwrap();
    let (x, y) = (w.cities[home].x, without_map(w.cities[home].y));
    let i = w.map.stored_index(x, y).unwrap();
    // Land above it, without a road, and one of the settlers there.
    w.map.terrain[i] = 1;
    w.map.improvements[i] = 0;
    let unit = w.spawn_unit(&rules, 71, 3, x, y).unwrap();
    w.units[unit].home = home as u16;
    w.units[unit].orders = crate::unit_orders::NONE;
    let nearest = (w.cities.iter())
        .position(|c| c.city_id != 0 && map_of(c.y) == 0)
        .unwrap();
    let inputs = SettlerDestInputs {
        role: 0x15,
        own_dist: 9,
        own_slot: nearest as i32,
        landmass: w.map.landmass[i].into(),
        f0: 0,
        f150: 0,
        f7c: 1,
        f4: 0,
        map: 0,
        uflags: 0,
        seed: 0,
        civ_byte: 0,
        terrain: Vec::new(),
        landing: [0; 16],
        ai_slots: Vec::new(),
        f128: 0,
        b0: 0,
        f158: 0,
        civ_word: 0,
        rotation: 0,
        city_table: [0; 21],
        lm_words: [0; 256],
        counts: [[0; 256]; 8],
    };
    let work = w.settler_city_work(&rules, unit, &inputs);
    assert_eq!(
        (work.stop, work.orders_write),
        ("51b11b", Some(5)),
        "a road here"
    );
}

/// Barbarians who can go to another map by themselves do, by lot, and end their turn there; the others and those whom
/// somebody bars stay.
#[test]
fn barbarians_go_to_another_map() {
    let Some((mut world, rules, ..)) = pair(0) else {
        eprintln!("skipping: Midgard not installed");
        return;
    };
    world.start_turn(&rules);
    // Before turn 150 it is one chance in 250 on the lowest level, later one in two.
    world.turn = 201;
    for u in &mut world.units {
        u.id = 0;
    }
    let walks = |t: &usize| {
        rules.unit_domain(*t) != Some(2)
            && rules.unit_hold(*t).unwrap_or(0) == 0
            && rules.unit_attack(*t).unwrap_or(0) > 0
    };
    let kinds = (0..rules.unit_names().len()).filter(walks);
    let (own, none): (Vec<usize>, Vec<usize>) =
        kinds.partition(|&t| rules.unit_map_field(t, 5) != 0);
    assert!(!own.is_empty() && !none.is_empty());
    let (mut crossed, mut stayed, mut barred) = (0, 0, 0);
    for (n, &kind) in own.iter().chain(&none).enumerate() {
        for k in 0..12u32 {
            let mut w = world.clone();
            w.rng = crate::rng::Lcg64::new(k + 1);
            let from = [0, 1, 3][k as usize % 3];
            let water = rules.unit_domain(kind) == Some(0) && from == 1;
            let place = |w: &WorldState, at: (u16, u16), i: usize| {
                map_of(at.1) == from && (water || free_land(w, at, i)) && at.0 > 9
            };
            let at = tile(&w, 30 + 7 * n, place);
            let Some(unit) = w.spawn_unit(&rules, kind, 0, at.0, at.1) else {
                continue;
            };
            w.units[unit].moves_left = 3;
            let before = w.clone();
            w.visit_barbarian(&rules, None, unit);
            let u = &w.units[unit];
            if u.id == 0 {
                continue;
            }
            if map_of(u.y) == from {
                stayed += 1;
                continue;
            }
            assert!(n < own.len(), "type {kind} has no way of its own");
            assert_eq!((u.x, without_map(u.y)), (at.0, without_map(at.1)));
            assert_eq!((u.orders, u.moves_left), (crate::unit_orders::NONE, 0));
            crossed += 1;
            // The same with somebody in the way.
            let there = (u.x, u.y);
            let mut w = before;
            w.spawn_unit(&rules, kind, 2, there.0, there.1).unwrap();
            w.visit_barbarian(&rules, None, unit);
            assert_ne!((w.units[unit].x, w.units[unit].y), there);
            barred += 1;
        }
    }
    println!("{crossed} crossed, {stayed} stayed, {barred} barred");
    assert!(crossed > 5 && stayed > 20 && barred > 5);
}

/// A game of the original's AI on all maps, so many turns old.
fn watched(seed: u64, turns: i16) -> Option<crate::human::HumanSession> {
    let home = std::path::PathBuf::from(std::env::var_os("CIVTOT_HOME")?);
    let read = |rel: &str| std::fs::read(home.join(rel)).ok();
    let (Some(save), Some(rules)) = (read("Midgard/Midgard.SCN"), read("Midgard/Rules.txt")) else {
        eprintln!("skipping: Midgard not installed");
        return None;
    };
    let input = crate::human::ScenarioInput {
        path: "Midgard/Midgard.SCN",
        snapshot: &save,
        rules: tot_kit::parse_rules(&String::from_utf8_lossy(&rules)),
        events: None,
    };
    let bot = AiPolicy::OriginalUnits1;
    let mut s =
        crate::human::HumanSession::watch_on_all_maps(input, 1, bot, None, seed, 0).unwrap();
    let last = s.view().observation.turn + turns;
    while s.view().observation.turn < last && s.advance(256) > 0 {}
    Some(s)
}

/// A computer's city with a Transporter that chooses what to build takes a unit out of one of its cities on another map,
/// and none by air from there.
#[test]
fn a_computers_city_fetches_a_unit_from_another_map() {
    use crate::city_transporter::{CITY_TRANSPORTED, TRANSPORTER};
    let (mut fetched, mut alone, mut by_air) = (0, 0, 0);
    for seed in [3, 4] {
        let Some(mut s) = watched(seed, 25) else {
            return;
        };
        let mut found = None;
        s.edit_world_for_tests(|w, r| found = Some((w.clone(), r.clone())));
        let (world, rules) = found.unwrap();
        let live = |c: &crate::City| c.city_id != 0;
        for city in (0..world.cities.len()).filter(|&c| live(&world.cities[c])) {
            let owner = world.cities[city].owner & 15;
            let here = world.cities[city].y;
            let other = (world.cities.iter())
                .position(|c| live(c) && c.owner & 15 != 0 && !same_map(c.y, here));
            let Some(other) = other else { continue };
            // The other city is the same civ's, with four units of every kind.
            let mut w = world.clone();
            let at = (w.cities[other].x, w.cities[other].y);
            for u in &mut w.units {
                u.id *= u32::from((u.x, u.y) != at);
            }
            w.cities[other].owner = owner;
            for role in 0..5 {
                let mut types = 0..rules.unit_names().len();
                let kind = types.find(|&t| rules.unit_role(t) == Some(role)).unwrap();
                for _ in 0..3 {
                    w.spawn_unit(&rules, kind, owner as u8, at.0, at.1).unwrap();
                }
            }
            let equip = |w: &mut WorldState, building: usize| {
                for c in [city, other] {
                    w.cities[c].buildings[building / 8] |= 1 << (building % 8);
                    w.cities[c].flags &= !(CITY_TRANSPORTED | crate::airdrop::CITY_AIRLIFTED);
                }
            };
            let there = |w: &WorldState| {
                w.units
                    .iter()
                    .filter(|u| u.id != 0 && (u.x, u.y) == at)
                    .count()
            };
            let ask = |w: &mut WorldState| {
                let (before, at_home) = (there(w), (w.cities[city].x, w.cities[city].y));
                w.ask_production_during(&rules, city, owner as u8);
                let came = |u: &&crate::Unit| u.id != 0 && (u.x, u.y) == at_home;
                (before - there(w), w.units.iter().filter(came).count())
            };
            let mut flown = w.clone();
            equip(&mut flown, crate::airdrop::AIRPORT);
            assert_eq!(ask(&mut flown).0, 0, "no airlift between maps");
            by_air += 1;
            let home = w
                .units
                .iter()
                .filter(|u| u.id != 0 && (u.x, u.y) == (w.cities[city].x, w.cities[city].y));
            let home = home.count();
            equip(&mut w, TRANSPORTER);
            let (left, now) = ask(&mut w);
            let marks = [city, other].map(|c| w.cities[c].flags & CITY_TRANSPORTED != 0);
            assert_eq!(marks, [left == 1; 2]);
            assert_eq!(now, home + left);
            if left == 0 {
                alone += 1;
                continue;
            }
            fetched += 1;
            assert_eq!(ask(&mut w).0, 0, "one a turn");
        }
    }
    println!("{fetched} fetched, {alone} not, {by_air} not by air");
    assert!(fetched > 5 && by_air > 10);
}
