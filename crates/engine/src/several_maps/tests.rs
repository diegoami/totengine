use super::*;

mod original;

/// The small map of the tests three times.
fn tall() -> MapState {
    let mut w = crate::boot(&crate::tests_support::synthetic_save(), 0);
    let n = w.map.surface();
    let one = w.map.clone();
    for _ in 0..2 {
        w.map.append(one.clone());
    }
    assert_eq!((w.map.maps(), w.map.terrain.len()), (3, 3 * n));
    w.map
}

#[test]
fn every_tile_has_one_place_and_no_neighbour_on_another_map() {
    let map = tall();
    let (width, height) = (2 * map.stored_w as i32, map.stored_h as u16);
    let mut found = 0;
    for i in 0..map.terrain.len() {
        let (x, y) = map.place(i);
        assert_eq!(map.stored_index(x, y), Some(i));
        assert_eq!(map_of(y), i / map.surface());
        assert_eq!((x + y) & 1, 0, "a tile's x and y are both even or both odd");
        for (dx, dy) in crate::movement::NEIGHBOURS {
            let (nx, ny) = ((i32::from(x) + dx).rem_euclid(width), i32::from(y) + dy);
            let there = u16::try_from(ny)
                .ok()
                .and_then(|ny| map.stored_index(nx as u16, ny));
            let row = i32::from(without_map(y)) + dy;
            assert_eq!(there.is_some(), (0..i32::from(height)).contains(&row));
            if let Some(j) = there {
                assert_eq!(
                    j / map.surface(),
                    i / map.surface(),
                    "({x}, {y}) + ({dx}, {dy})"
                );
                found += 1;
            }
        }
    }
    assert!(found > map.terrain.len());
    // What is off the board at a negative row stays there.
    assert_eq!((row_on(1, 5), row_on(2, 65436)), (ROWS_APART + 5, 65436));
    // Whoever holds the tiles in a list of its own finds the same.
    for y in 0..5 * ROWS_APART {
        let mine = tile_index(width, height.into(), map.terrain.len(), 3, y.into());
        assert_eq!(mine, map.stored_index(3, y), "{y}");
    }
    // The rows between two maps, and after the last, do not exist.
    for y in [
        height,
        ROWS_APART - 1,
        ROWS_APART + height,
        3 * ROWS_APART,
        u16::MAX,
    ] {
        assert_eq!(map.stored_index(0, y), None, "{y}");
    }
}

/// The file as if `map` were its only one, with that map's seed and terrains.
fn only(
    sav: &tot_kit::SaveFile,
    rules: &tot_kit::Rules,
    map: usize,
) -> (WorldState, tot_kit::Rules) {
    let mut alone = sav.clone();
    alone.maps = vec![sav.maps[map].clone()];
    for u in &mut alone.units {
        u.raw[4] = if usize::from(u.map_id()) == map { 0 } else { 1 };
    }
    for c in &mut alone.cities {
        c.raw[4] = if usize::from(c.map_id()) == map { 0 } else { 1 };
    }
    let mut alone = crate::boot(&alone, 1);
    alone.map.resource_seed = sav.maps[map].seed;
    // With this map's terrains as the only ones.
    let mut its = rules.clone();
    if map > 0 {
        let rows = its.section(&format!("TERRAIN{map}")).unwrap().rows.clone();
        its.sections.get_mut("TERRAIN").unwrap().rows = rows;
    }
    (alone, its)
}

/// Whoever stands on a later map finds what it would find were that map alone in the world.
#[test]
fn each_map_is_what_it_is_alone() {
    let Some(home) = std::env::var_os("CIVTOT_HOME").map(std::path::PathBuf::from) else {
        eprintln!("skipping: no installation");
        return;
    };
    let read = |rel: &str| std::fs::read(home.join(rel)).ok();
    let (Some(bytes), Some(rules)) = (read("Midgard/Midgard.SCN"), read("Midgard/Rules.txt"))
    else {
        eprintln!("skipping: Midgard not installed");
        return;
    };
    let rules = tot_kit::parse_rules(&String::from_utf8_lossy(&rules));
    let sav = tot_kit::parse_sav(&bytes).unwrap();
    let all = boot_all_maps(&sav, 1);
    let (width, height) = (all.logical_width(), all.map.stored_h as i32);
    for map in 0..4 {
        let (alone, its) = only(&sav, &rules, map);
        let ours = {
            let mut ours = rules.clone();
            add_ground(&mut ours);
            ours
        };
        assert_eq!(
            crate::terrain_work::closed_terrains(&ours, map),
            crate::terrain_work::closed_terrains(&its, 0)
        );
        let closed = crate::terrain_work::closed_terrains(&its, 0);
        assert_eq!(closed, [0, 1 << 6, 1, 0][map], "map {map}");
        assert_eq!(
            crate::terrain_work::terrain_rows_from(&ours, ground_of(row_on(map, 9))),
            crate::terrain_work::terrain_rows(&its)
        );
        use crate::pollution::impassable_land;
        assert_eq!(
            impassable_land(&ours, row_on(map, 9)),
            impassable_land(&its, 9)
        );
        let mut villages = 0;
        for i in 0..alone.map.terrain.len() {
            let (x, y) = alone.map.place(i);
            let (far, j) = (
                row_on(map, y),
                all.map.stored_index(x, row_on(map, y)).unwrap(),
            );
            let ground = [all.map.ground(j), alone.map.ground(i)];
            assert_eq!(
                ours.terrain_move_cost(ground[0]),
                its.terrain_move_cost(ground[1])
            );
            assert_eq!(
                ours.terrain_defense(ground[0]),
                its.terrain_defense(ground[1])
            );
            assert_eq!(all.map.hut_at(x, far), alone.map.hut_at(x, y));
            villages += usize::from(alone.map.hut_at(x, y));
            let byte = alone.map.terrain[i];
            assert_eq!(
                all.map.special_at(byte, x.into(), far.into()),
                alone.map.special_at(byte, x.into(), y.into())
            );
        }
        assert!(villages > 0, "map {map}");
        // A step of each unit to each side.
        for (k, u) in alone.units.iter().enumerate().filter(|(_, u)| u.id != 0) {
            for (dx, dy) in crate::movement::NEIGHBOURS {
                let Some(to) = alone.offset_tile(u.x, u.y, dx, dy) else {
                    continue;
                };
                let far = (to.0, row_on(map, to.1));
                assert_eq!(all.step_cost(&ours, k, far), alone.step_cost(&its, k, to));
                assert_eq!(all.closed_to(&ours, k, far), alone.closed_to(&its, k, to));
            }
        }
        let here = |y: i32| y + map as i32 * i32::from(ROWS_APART);
        let sites = [&all, &alone].map(crate::site::SiteMap::from_world);
        for y in -2..height + 2 {
            for x in (y & 1..width).step_by(2) {
                let t = if y < 0 { y } else { here(y) };
                assert_eq!(all.index(x, t).is_some(), alone.index(x, y).is_some());
                assert_eq!(all.on_map(x, t), alone.on_map(x, y));
                assert_eq!(all.is_ocean_tile(x, t), alone.is_ocean_tile(x, y));
                assert_eq!(sites[0].inside(x, t), sites[1].inside(x, y));
                assert_eq!(sites[0].record(x, t, 0), sites[1].record(x, y, 0));
                assert_eq!(sites[0].city_owner(x, t, 0), sites[1].city_owner(x, y, 0));
                assert_eq!(sites[0].unit_owner(x, t, 0), sites[1].unit_owner(x, y, 0));
                let head = [(&all, t), (&alone, y)].map(|(w, y)| w.head_of((x, y)).map(|u| u.id));
                assert_eq!(head[0], head[1], "({x}, {y}) on map {map}");
                let city = [(&all, t), (&alone, y)].map(|(w, y)| w.any_city((x, y)));
                assert_eq!(city[0], city[1]);
            }
        }
        // What a civ sees of this map is what it would see there.
        for civ in 0..8 {
            let sees = |w: &WorldState, rules: &tot_kit::Rules| {
                let mut w = w.clone();
                w.reveal(rules, civ);
                w.observe(rules, civ, None)
            };
            let (one, mine) = (sees(&all, &ours).on_map(map), sees(&alone, &its).on_map(0));
            assert_eq!((one.w2, one.h), (mine.w2, mine.h));
            assert_eq!(one.seen, mine.seen, "civ {civ}, map {map}");
            assert_eq!(one.improvements, mine.improvements);
            assert_eq!((one.units, one.cities), (mine.units, mine.cities));
        }
        use crate::region::RegionCache;
        let regions = [(&all, &ours, map), (&alone, &its, 0)]
            .map(|(w, r, map)| RegionCache::lazy().get(w, r, map).cloned().unwrap());
        // A walk builds the part of its map alone, the same as when all are built.
        let whole = all.build_region_maps(&ours, &mut Default::default());
        let blocks = regions[1].land.len();
        let mine = map * blocks..(map + 1) * blocks;
        assert!(regions[1]
            .land
            .iter()
            .chain(&regions[1].sea)
            .any(|&b| b != 0));
        assert_eq!(regions[0].land[mine.clone()], regions[1].land);
        assert_eq!(regions[0].sea[mine.clone()], regions[1].sea);
        assert_eq!(whole.land[mine.clone()], regions[1].land);
        assert_eq!(whole.sea[mine], regions[1].sea);
        for (i, city) in alone
            .cities
            .iter()
            .enumerate()
            .filter(|(_, c)| c.city_id != 0)
        {
            assert_eq!(
                all.city_output(&ours, i),
                alone.city_output(&its, i),
                "{}",
                city.name
            );
        }
    }
}

/// A game takes the other maps in before its first turn, and only where somebody lives there.
#[test]
fn a_game_on_all_maps() {
    use crate::human::ScenarioStartMode::FreshTurn;
    use crate::player::Game;
    let Some(home) = std::env::var_os("CIVTOT_HOME").map(std::path::PathBuf::from) else {
        eprintln!("skipping: no installation");
        return;
    };
    let game = |file: &str, rules: &str, maps: bool| {
        let rules = std::fs::read(home.join(rules)).ok()?;
        let rules = tot_kit::parse_rules(&String::from_utf8_lossy(&rules));
        let save = std::fs::read(home.join(file)).ok()?;
        Some(
            Game::scenario_human_on(file, &save, 3, rules, None, 1, true, FreshTurn, maps)
                .map(|g| g.0),
        )
    };
    let midgard = |maps: bool| game("Midgard/Midgard.SCN", "Midgard/Rules.txt", maps);
    let (Some(first), Some(all)) = (midgard(false), midgard(true)) else {
        eprintln!("skipping: Midgard not installed");
        return;
    };
    let (first, mut all) = (first.unwrap(), all.unwrap());
    let alive = |g: &Game| (1..8).filter(|&c| g.world.civ_alive(c)).count();
    assert_eq!((first.world.map.maps(), alive(&first)), (1, 3));
    assert_eq!((all.world.map.maps(), alive(&all)), (4, 7));
    assert_eq!(
        (first.world.corrections, all.world.corrections),
        (0, ALL_MAPS)
    );
    // The third map's ground 0 is closed by its own table.
    let closed = |g: &Game| crate::terrain_work::closed_terrains(&g.rules, 2);
    assert_eq!((closed(&first), closed(&all)), (0, 1));
    let far = |u: &&Unit| u.id != 0 && map_of(u.y) > 0 && u.y < 4 * ROWS_APART;
    let far: Vec<_> = all.world.units.iter().filter(far).collect();
    assert_eq!(far.len(), 19);
    assert!(far.iter().any(|u| u.moves_left > 0));
    assert!(all.world.join_maps().is_err(), "once");
    // It is no correction that a game could ask for later.
    let mut first = first;
    assert!(first.correct(1, ALL_MAPS).is_err());
    let rome = game(
        "Scenario/FallRome/ROMFALL.scn",
        "Scenario/FallRome/Rules.txt",
        true,
    );
    assert!(rome.is_none_or(|rome| rome.is_err()));
}

fn midgard() -> Option<(tot_kit::SaveFile, tot_kit::Rules)> {
    let home = std::path::PathBuf::from(std::env::var_os("CIVTOT_HOME")?);
    let read = |rel: &str| std::fs::read(home.join(rel)).ok();
    let rules = tot_kit::parse_rules(&String::from_utf8_lossy(&read("Midgard/Rules.txt")?));
    Some((
        tot_kit::parse_sav(&read("Midgard/Midgard.SCN")?).unwrap(),
        rules,
    ))
}

/// A table of terrains in which the food says which row it is.
fn grounds_table(map: &str, grounds: usize) -> String {
    let row = |i: usize| format!("G{i},1,2,{i},0,0,no,0,0,0,no,0,0,0,no,no\n");
    let rows: String = (0..3 * grounds).map(row).collect();
    format!("@TERRAIN{map}\n{rows}\n")
}

/// Where the resources stand in tables of eleven and of sixteen grounds, alone and on several maps with either; and in the
/// games that began before.
#[test]
fn resources_follow_the_grounds_of_their_map() {
    let mut world = crate::boot(&crate::tests_support::synthetic_save(), 1);
    let food = |world: &crate::WorldState, rules: &tot_kit::Rules, resource, ground| {
        rules.terrain_yield(world.resource_row(rules, resource, ground), 0)
    };
    for bit in [0, SIXTEEN_GROUNDS] {
        world.corrections = bit;
        for grounds in [11, 16] {
            let rules = tot_kit::parse_rules(&grounds_table("", grounds));
            assert_eq!(any_sixteen(&rules, 1), grounds == 16);
            let apart = if bit == 0 { 11 } else { grounds };
            for (resource, ground) in [(0, 10), (1, 0), (1, 10), (2, 3)] {
                let row = (resource * apart + ground) as i32;
                assert_eq!(
                    food(&world, &rules, resource, ground),
                    Some(row),
                    "{grounds}"
                );
            }
        }
    }
    let four = [("", 16), ("1", 16), ("2", 11), ("3", 11)];
    let mut rules = tot_kit::parse_rules(&four.map(|(map, n)| grounds_table(map, n)).concat());
    add_ground(&mut rules);
    let old = rules.clone();
    add_sixteen_grounds(&mut rules);
    for (map, (_, grounds)) in four.into_iter().enumerate() {
        for (resource, ground) in [(0, 9), (1, 9), (2, 10), (2, grounds - 1)] {
            let row = Some((resource * grounds + ground) as i32);
            let place = ground_row(map) + ground;
            assert_eq!(food(&world, &rules, resource, place), row, "map {map}");
        }
    }
    // Before, the other maps had 33 rows.
    world.corrections = 0;
    for (ground, row) in [(10, Some(32)), (11, None)] {
        assert_eq!(food(&world, &old, 2, ground_row(1) + ground), row);
    }
    let eleven = [("", 11), ("1", 16)]
        .map(|(map, n)| grounds_table(map, n))
        .concat();
    let eleven = tot_kit::parse_rules(&eleven);
    assert_eq!([1, 2].map(|maps| any_sixteen(&eleven, maps)), [false, true]);
}

/// Fourteen grounds, as the Korean War Redux has them, are read so where `@COSMIC2` says it, and by eleven in games that began
/// before; Vietnam has fourteen on its third map alone.
#[test]
fn resources_are_read_by_twelve_to_fifteen_grounds_too() {
    use crate::happiness::MOOD_AS_ORIGINAL;
    let asked = "@COSMIC2\nNumberOfTerrainTypes, 14\n";
    let rules = tot_kit::parse_rules(&(grounds_table("", 14) + asked));
    let mut world = crate::boot(&crate::tests_support::synthetic_save(), 1);
    assert!(any_sixteen(&rules, 1));
    for (corrections, rows) in [
        (0, [17, 28]),
        (SIXTEEN_GROUNDS, [17, 28]),
        (SIXTEEN_GROUNDS | MOOD_AS_ORIGINAL, [20, 34]),
    ] {
        world.corrections = corrections;
        assert_eq!([1, 2].map(|r| world.resource_row(&rules, r, 6)), rows);
    }
    let silent = tot_kit::parse_rules(&grounds_table("", 14));
    assert!(!any_sixteen(&silent, 1));
    assert_eq!(world.resource_row(&silent, 1, 6), 17);
    let tables = [("", 16), ("1", 16), ("2", 14), ("3", 11)].map(|(map, n)| grounds_table(map, n));
    let maps = "@COSMIC2\nNumberOfTerrainTypes, 16,16,14,11\n";
    let mut four = tot_kit::parse_rules(&(tables.concat() + maps));
    add_sixteen_grounds(&mut four);
    let row = |map| world.resource_row(&four, 2, ground_row(map) + 6) - ground_row(map);
    assert_eq!([0, 1, 2, 3].map(row), [38, 38, 34, 28]);
}

/// What the cities of Hannibal brought in is stored in its file. Its rules have sixteen grounds, and read so ours bring in the
/// same, every one.
#[test]
fn hannibals_cities_bring_in_what_its_file_says() {
    let home = std::env::var_os("CIVTOT_HOME").map(std::path::PathBuf::from);
    let read = |rel: &str| std::fs::read(home.as_ref()?.join("Scenario/Hannibal").join(rel)).ok();
    let (Some(rules), Some(file)) = (read("Rules.txt"), read("Hannibal.scn")) else {
        eprintln!("skipping: Hannibal not installed");
        return;
    };
    let rules = tot_kit::parse_rules(&String::from_utf8_lossy(&rules));
    let sav = tot_kit::parse_sav(&file).unwrap();
    let mut world = crate::boot(&sav, 1);
    let mut same = |bit: u64| {
        world.corrections = bit;
        let mut same = [0; 4];
        for (i, stored) in sav.cities.iter().enumerate() {
            let ours = world.city_output(&rules, i);
            let trade = i16::from_le_bytes([stored.raw[80], stored.raw[81]]);
            let stored = [
                stored.raw[82].into(),
                stored.raw[83].into(),
                i32::from(trade),
            ];
            let agree = [ours.food, ours.shields, ours.trade];
            same[3] += 1;
            for k in 0..3 {
                same[k] += i32::from(agree[k] == stored[k]);
            }
        }
        same
    };
    assert_eq!(
        (same(0), same(SIXTEEN_GROUNDS)),
        ([52, 78, 64, 102], [102; 4])
    );
}

/// The search for a road's end (`0x48c9c5`), with a net of roads and railroads laid over every map.
#[test]
fn roads_lead_on_every_map_as_on_that_map_alone() {
    let Some((sav, rules)) = midgard() else {
        eprintln!("skipping: Midgard not installed");
        return;
    };
    let mut ours = rules.clone();
    add_ground(&mut ours);
    for map in 0..4 {
        let (mut alone, its) = only(&sav, &rules, map);
        let mut all = boot_all_maps(&sav, 1);
        for i in 0..alone.map.terrain.len() {
            let (x, y) = alone.map.place(i);
            let j = all.map.stored_index(x, row_on(map, y)).unwrap();
            let (road, rail) = (i % 41 != 0, i % 17 != 0 && i % 41 != 0);
            (alone.map.road[i], alone.map.rail[i]) = (road, rail);
            (all.map.road[j], all.map.rail[j]) = (road, rail);
            let bits = (0x10 * u8::from(road)) | (0x20 * u8::from(rail));
            alone.map.improvements[i] |= bits;
            all.map.improvements[j] |= bits;
        }
        let mut answers = [0; 3];
        let land: Vec<_> = (0..alone.map.terrain.len())
            .filter(|&i| alone.map.terrain[i] != crate::movement::OCEAN_TERRAIN)
            .map(|i| alone.map.place(i))
            .collect();
        for (n, &from) in land.iter().enumerate().step_by(7) {
            let to = land[(n + 1 + n % 60) % land.len()];
            let far = |(x, y): (u16, u16)| (x, row_on(map, y));
            let one = alone.road_connection(&its, 1, from, to);
            assert_eq!(
                all.road_connection(&ours, 1, far(from), far(to)),
                one,
                "{from:?}, {to:?}, map {map}"
            );
            answers[one as usize] += 1;
            // Never to the same place on another map.
            let other = (to.0, row_on((map + 1) % 4, to.1));
            assert_eq!(all.road_connection(&ours, 1, far(from), other), 0);
        }
        eprintln!("map {map}: {answers:?}");
        assert!(answers.iter().all(|&n| n > 0), "map {map}: {answers:?}");
    }
}

/// Barbarians on every map do what they would do with that map alone.
#[test]
fn barbarians_march_on_every_map_as_on_that_map_alone() {
    let Some((sav, rules)) = midgard() else {
        eprintln!("skipping: Midgard not installed");
        return;
    };
    let mut ours = rules.clone();
    add_ground(&mut ours);
    for map in 0..4 {
        let (mut alone, its) = only(&sav, &rules, map);
        let mut all = boot_all_maps(&sav, 1);
        (alone.turn, all.turn) = (30, 30);
        let open = |i: usize| {
            let (x, y) = alone.map.place(i);
            let ground = alone.map.ground(i);
            alone.map.terrain[i] != crate::movement::OCEAN_TERRAIN
                && !crate::terrain_work::impassable(&its, ground)
                && alone.city_at(x, y).is_none()
                && !alone
                    .units
                    .iter()
                    .any(|u| u.id != 0 && (u.x, u.y) == (x, y))
        };
        let places: Vec<_> = (0..alone.map.terrain.len())
            .filter(|&i| i % 97 == 0 && open(i))
            .map(|i| alone.map.place(i))
            .take(12)
            .collect();
        let mut troop = Vec::new();
        for &(x, y) in &places {
            // In the same slot in both: the rules count with it.
            let mut unit = {
                let mut w = alone.clone();
                let made = w.spawn_unit(&its, 2, 0, x, y).unwrap();
                w.units[made].clone()
            };
            unit.id = 9000 + troop.len() as u32;
            let one = alone.units.len();
            assert_eq!(one, all.units.len());
            alone.units.push(unit.clone());
            (unit.x, unit.y) = (x, row_on(map, y));
            all.units.push(unit);
            let same = one;
            troop.push((one, same));
        }
        let mut steps = 0;
        for _ in 0..6 {
            alone.start_turn(&its);
            all.start_turn(&ours);
            for &(unit, same) in &troop {
                for _ in 0..3 {
                    if alone.units[unit].id == 0 || alone.units[unit].moves_left == 0 {
                        break;
                    }
                    let before = (alone.units[unit].x, alone.units[unit].y);
                    alone.visit_barbarian(&its, None, unit);
                    all.visit_barbarian(&ours, None, same);
                    let (a, b) = (&alone.units[unit], &all.units[same]);
                    assert_eq!(
                        (a.id != 0, a.x, row_on(map, a.y), a.moves_left, a.orders),
                        (b.id != 0, b.x, b.y, b.moves_left, b.orders),
                        "unit {unit} from {before:?}, map {map}"
                    );
                    steps += usize::from(before != (a.x, a.y));
                }
            }
        }
        eprintln!("map {map}: {} barbarians, {steps} steps", troop.len());
        assert!(steps > 5, "map {map}");
    }
}

/// Midgard on all maps, and as if `map` were its only one, each with its rules.
fn pair(map: usize) -> Option<(WorldState, tot_kit::Rules, WorldState, tot_kit::Rules)> {
    let (sav, rules) = midgard()?;
    let (alone, its) = only(&sav, &rules, map);
    let mut ours = rules;
    add_ground(&mut ours);
    Some((boot_all_maps(&sav, 1), ours, alone, its))
}

/// A tile of the map that the test likes, the `n`th of them.
fn tile(
    w: &WorldState,
    n: usize,
    mut good: impl FnMut(&WorldState, (u16, u16), usize) -> bool,
) -> (u16, u16) {
    let tiles: Vec<_> = (0..w.map.terrain.len())
        .filter(|&i| good(w, w.map.place(i), i))
        .collect();
    w.map.place(tiles[n % tiles.len()])
}

fn free_land(w: &WorldState, at: (u16, u16), i: usize) -> bool {
    // (0 is closed on the third map.)
    (1..5).contains(&w.map.terrain[i])
        && w.map.improvements[i] == 0
        && !w.units.iter().any(|u| u.id != 0 && (u.x, u.y) == at)
        && w.nearest_city(at.0, at.1).is_none_or(|(_, d)| d > 4)
}

/// A copy of the first live city, put at `at` for `civ` in the slot `slot`.
fn city(w: &mut WorldState, slot: usize, civ: u8, at: (u16, u16), size: u16) {
    let mut c = w.cities[0].clone();
    (c.city_id, c.map_id, c.x, c.y, c.size) = (500 + slot as u32, 0, at.0, at.1, size);
    (c.owner, c.original_owner, c.buildings) = (civ.into(), civ, [0; 5]);
    while w.cities.len() <= slot {
        let mut dead = c.clone();
        dead.city_id = 0;
        w.cities.push(dead);
    }
    w.cities[slot] = c;
    let i = w.map.stored_index(at.0, at.1).unwrap();
    (w.map.improvements[i], w.map.owner[i]) = (2, civ);
    w.city_counts[usize::from(civ)] += 1;
}

/// The way of a march, its cost and every answer of the search (`0x48d7..`), and the regions' long way.
#[test]
fn routes_cost_on_every_map_what_they_cost_on_that_map_alone() {
    use crate::pathfinder::{PathCache, Route};
    let mut all_ways = 0;
    for map in 0..4 {
        let Some((all, ours, alone, its)) = pair(map) else {
            eprintln!("skipping: Midgard not installed");
            return;
        };
        let land: Vec<_> = (0..alone.map.terrain.len())
            .filter(|&i| alone.map.terrain[i] != crate::movement::OCEAN_TERRAIN)
            .map(|i| alone.map.place(i))
            .collect();
        let mut ways = 0;
        for (n, &from) in land.iter().enumerate().step_by(7) {
            let to = land[(n + 1 + n % 90) % land.len()];
            let ask = |w: &WorldState, rules: &tot_kit::Rules, m: usize| {
                let far = |(x, y): (u16, u16)| (x, row_on(m, y));
                let route = Route {
                    type_id: 2,
                    civ: Some(1),
                    from: far(from),
                    to: far(to),
                    budget: 60,
                    by_steps: false,
                    roads_only: false,
                };
                let mut cache = PathCache::default();
                let answer = w.route_search(rules, &mut cache, &route);
                (answer.direction, answer.cost)
            };
            let one = ask(&alone, &its, 0);
            assert_eq!(ask(&all, &ours, map), one, "{from:?} to {to:?}, map {map}");
            ways += usize::from(one.0 >= 0 && one.1 > 0);
        }
        assert!(ways > 2, "map {map}: {ways}");
        all_ways += ways;
    }
    eprintln!("{all_ways} ways");
    assert!(all_ways > 100);
}

/// Paradrops: a computer's choice, and who may go how far.
#[test]
fn paradrops_on_every_map_as_on_that_map_alone() {
    let mut found = 0;
    for map in 0..4 {
        let Some((mut all, mut ours, mut alone, mut its)) = pair(map) else {
            eprintln!("skipping: Midgard not installed");
            return;
        };
        // Type 2 with the paratroopers' flag; the two civs are at war.
        for rules in [&mut ours, &mut its] {
            rules.sections.get_mut("UNITS").unwrap().rows[2][13] = "000000100000000".into();
            assert_eq!(rules.unit_flags(2), Some(crate::airdrop::FLAG_PARATROOPER));
        }
        for w in [&mut all, &mut alone] {
            (w.diplomacy[1][3], w.diplomacy[3][1]) = (0x2001, 0x2001);
        }
        for n in 0..12 {
            let at = tile(&alone, 40 * n + 7, free_land);
            let foe = alone.offset_tile(at.0, at.1, 4, 0).unwrap_or(at);
            let mut slots = [0; 2];
            for (k, (w, rules, m)) in [(&mut all, &ours, map), (&mut alone, &its, 0)]
                .into_iter()
                .enumerate()
            {
                city(w, 200, 1, (at.0, row_on(m, at.1)), 5);
                city(w, 201, 3, (foe.0, row_on(m, foe.1)), 5);
                slots[k] = w.spawn_unit(rules, 2, 1, at.0, row_on(m, at.1)).unwrap();
                w.units[slots[k]].moves_left = 9;
            }
            assert_eq!(all.paradrop_range(&ours), alone.paradrop_range(&its));
            let one = alone.ai_paradrop_target(&its, slots[1]);
            let far = one.map(|(x, y)| (x, row_on(map, y)));
            assert_eq!(
                all.ai_paradrop_target(&ours, slots[0]),
                far,
                "{at:?}, map {map}"
            );
            found += usize::from(one.is_some());
            (all.units[slots[0]].id, alone.units[slots[1]].id) = (0, 0);
        }
    }
    eprintln!("{found} targets");
    assert!(found > 5);
}

/// A city is taken: the partisans, the loot, the buildings and the new Palace are what they would be there alone.
#[test]
fn cities_fall_on_every_map_as_on_that_map_alone() {
    let mut partisans = 0;
    for map in 0..4 {
        let Some((mut all, ours, mut alone, its)) = pair(map) else {
            eprintln!("skipping: Midgard not installed");
            return;
        };
        let at = tile(&alone, 300, free_land);
        let next = tile(&alone, 900, free_land);
        let mut after = Vec::new();
        for (w, rules, m) in [(&mut all, &ours, map), (&mut alone, &its, 0)] {
            for u in &mut w.units {
                u.id = 0;
            }
            for c in &mut w.cities {
                c.city_id = 0;
            }
            // Civ 2 with communism and Guerrilla Warfare loses the first of two cities, the capital.
            city(w, 200, 2, (at.0, row_on(m, at.1)), 12);
            city(w, 201, 2, (next.0, row_on(m, next.1)), 14);
            w.cities[200].buildings[0] |= 2;
            w.governments[2] = 3;
            w.techs[2] = [0xFF; 32];
            (w.treasury[2], w.city_counts[2]) = (4000, 2);
            let before: Vec<bool> = w.units.iter().map(|u| u.id != 0).collect();
            let taken = w.capture_for_incite(rules, 200, 1, 0);
            let born: Vec<_> = (w.units.iter().enumerate())
                .filter(|(k, u)| u.id != 0 && !before.get(*k).copied().unwrap_or(false))
                .map(|(_, u)| (u.type_id, u.owner, u.x, without_map(u.y), map_of(u.y) == m))
                .collect();
            let c = &w.cities[201];
            after.push((
                born,
                taken.plunder,
                w.treasury,
                c.buildings,
                w.combat_rng.draws(),
            ));
        }
        assert_eq!(after[0], after[1], "map {map}");
        assert!(after[0].0.iter().all(|u| u.4));
        partisans += after[0].0.len();
    }
    eprintln!("{partisans} partisans");
    assert!(partisans > 4);
}

/// A capital on another map counts by its coordinates alone (`0x4c1530`), and so do a caravan's miles
/// (`0x4338a8..0x433dfb`); nobody's nearest city, home or next capital is on another map.
#[test]
fn what_reaches_from_map_to_map() {
    let Some((mut w, rules, ..)) = pair(0) else {
        eprintln!("skipping: Midgard not installed");
        return;
    };
    let land =
        |w: &WorldState, at: (u16, u16), i: usize| i < w.map.surface() && free_land(w, at, i);
    let home = tile(&w, 300, land);
    let miles = |w: &WorldState, a: (u16, u16), b: (u16, u16)| {
        let (a, b) = ([a.0.into(), a.1.into()], [b.0.into(), b.1.into()]);
        crate::placement::diamond_distance(w.logical_width(), false, a[0], a[1], b[0], b[1])
    };
    let next = tile(&w, 0, |w, at, i| {
        land(w, at, i) && (5..12).contains(&miles(w, home, at))
    });
    let civ = 1;
    for c in &mut w.cities {
        c.city_id = 0;
    }
    city(&mut w, 200, civ, home, 8);
    let near = miles(&w, home, next);
    assert!((1..16).contains(&near), "{near}");
    let there = (next.0, row_on(2, next.1));
    city(&mut w, 201, civ, there, 8);
    w.cities[201].buildings[0] |= 2;
    assert_eq!(w.capital_search(200), (near, Some(201)));
    let revenue = |w: &WorldState| {
        let delivery = crate::trade_route::Delivery {
            civ,
            unit_type: 48,
            commodity: 3,
            connection: 0,
            research_cost: 30_000,
            flags: 0,
        };
        [(200, 201), (201, 200)].map(|(home, dest)| {
            crate::trade_route::route_revenue(w, &rules, &delivery, home, dest, &mut || 0)
        })
    };
    (w.cities[200].route_trade, w.cities[201].route_trade) = (20, 20);
    // Two landmasses either way, so only the miles could differ.
    let far = revenue(&w);
    let mut one = w.clone();
    (one.cities[201].x, one.cities[201].y) = next;
    let i = one.map.stored_index(next.0, next.1).unwrap();
    one.map.landmass[i] = 63;
    assert_eq!(revenue(&one), far);
    assert!(far[0] > 0 && far[1] > 0);
    // Their own map only.
    assert_eq!(w.nearest_city(next.0, next.1).map(|c| c.0), Some(200));
    assert_eq!(w.nearest_city(there.0, there.1).map(|c| c.0), Some(201));
    let empty = (next.0, row_on(3, next.1));
    assert_eq!(w.nearest_city(empty.0, empty.1), None);
    assert_eq!(w.nearest_own_city(civ, empty.0, empty.1), None);
    assert_eq!(w.nearest_city_of(empty, &[civ]), None);
    assert_eq!(
        w.unit_ai_nearest_city((empty.0.into(), empty.1.into()), None)
            .0,
        None
    );
    assert_eq!(
        (w.central_city_on(civ, 0), w.central_city_on(civ, 2)),
        (Some(200), Some(201))
    );
    assert_eq!(w.central_city_on(civ, 1), None);
}

/// Pollution counts on its own map, and only the map that has too much of it warms.
#[test]
fn every_map_warms_by_itself() {
    for map in 0..4 {
        let Some((mut all, _, mut alone, _)) = pair(map) else {
            eprintln!("skipping: Midgard not installed");
            return;
        };
        let watch = crate::pollution::Watch {
            civ: 1,
            quiet: false,
        };
        assert_eq!(all.warming.maps.len(), 4);
        for w in [&mut all, &mut alone] {
            w.warming.live = Default::default();
            w.warming.maps.fill(Default::default());
        }
        all.count_pollution(30, row_on(map, 5));
        alone.count_pollution(30, 5);
        let mut warmed = 0;
        for _ in 0..40 {
            let before = all.map.terrain.clone();
            let (_, drawn) = all.global_warming(watch);
            let (steps, one) = alone.global_warming(watch);
            let far: Vec<_> = one.iter().map(|&(x, y)| (x, row_on(map, y))).collect();
            assert_eq!(drawn, far, "map {map}");
            warmed += usize::from(steps[0].warmed.is_some());
            let surface = all.map.surface();
            for (i, (a, b)) in before.iter().zip(&all.map.terrain).enumerate() {
                assert!(a == b || i / surface == map);
            }
            let mine = map * surface..(map + 1) * surface;
            assert_eq!(all.map.terrain[mine], alone.map.terrain);
        }
        assert!(warmed > 0, "map {map}");
    }
}

/// CREATEUNIT, CHANGETERRAIN, MOVEUNIT and UNITKILLED name a map.
#[test]
fn events_name_a_map() {
    use crate::effects::Applied;
    use crate::events::{Ctx, EventEngine};
    let Some((mut all, ours, ..)) = pair(0) else {
        eprintln!("skipping: Midgard not installed");
        return;
    };
    let engine = |text: &str| EventEngine::new(tot_kit::parse_events(text).unwrap());
    let place = |w: &WorldState, map: usize| {
        let good = |w: &WorldState, at: (u16, u16), i: usize| {
            // Free on the first map as well, where a game on that one alone puts it.
            let first = i % w.map.surface();
            i / w.map.surface() == map
                && free_land(w, at, i)
                && free_land(w, w.map.place(first), first)
        };
        tile(w, 50, good)
    };
    let unit = ours.unit_names()[2].trim().to_string();
    let owner = all.civ_name(3);
    let battle = |map: i32| Ctx {
        map,
        ..Default::default()
    };
    for map in 1..3 {
        let at = place(&all, map);
        let plain = without_map(at.1);
        let file = format!(
            "@IF\nUNITKILLED\nunit=ANYUNIT\nattacker=ANYBODY\ndefender=ANYBODY\nmap={map}\n@THEN\nCREATEUNIT\nowner={owner}\nunit={unit}\n\
             veteran=no\nhomecity=none\nlocations\n{},{plain},{map}\nendlocations\n@ENDIF\n",
            at.0
        );
        let mut events = engine(&file);
        for other in (0..4).filter(|&m| m != map as i32) {
            assert!(all
                .fire_event(&ours, &mut events, "UNITKILLED", &battle(other))
                .is_empty());
        }
        let done = all.fire_event(&ours, &mut events, "UNITKILLED", &battle(map as i32));
        let [(_, Applied::Created { at: made, .. })] = done.as_slice() else {
            panic!("{done:?}");
        };
        assert_eq!(*made, at);
        // A game on the first map alone takes the place there, or nowhere, as it always has.
        let (sav, _) = midgard().unwrap();
        let mut old = crate::boot(&sav, 1);
        // (Civ 3 has nobody on the first map.)
        let file = file.replace(&format!("map={map}\n"), "");
        let mut events = engine(&file.replace(&owner, &old.civ_name(2)));
        let done = old.fire_event(&ours, &mut events, "UNITKILLED", &battle(0));
        let [(_, Applied::Created { at: made, .. })] = done.as_slice() else {
            panic!("{done:?}");
        };
        assert_eq!(*made, (at.0, plain));
        // The units of that map alone go, to a place on it.
        let file = format!(
            "@IF\nUNITKILLED\nunit=ANYUNIT\nattacker=ANYBODY\ndefender=ANYBODY\n@THEN\nMOVEUNIT\nunit=ANYUNIT\nowner={owner}\nmap={map}\n\
             maprect\n0,0,121,0,121,162,0,162\nmoveto\n60,60\nnumbertomove=ALL\n@ENDIF\n"
        );
        for u in &mut all.units {
            (u.goto, u.orders) = (None, 0xFF);
        }
        all.corrections |= crate::air::SENT_UNITS;
        all.fire_event(&ours, &mut engine(&file), "UNITKILLED", &battle(3));
        let sent: Vec<_> = all
            .units
            .iter()
            .filter(|u| u.id != 0 && u.goto.is_some())
            .collect();
        assert!(!sent.is_empty());
        for u in sent {
            assert_eq!((map_of(u.y), u.goto), (map, Some((60, row_on(map, 60)))));
        }
        for u in &mut all.units {
            (u.goto, u.orders) = (None, 0xFF);
        }
        // Its ground alone changes.
        let before = all.map.terrain.clone();
        let file = format!(
            "@IF\nUNITKILLED\nunit=ANYUNIT\nattacker=ANYBODY\ndefender=ANYBODY\n@THEN\nCHANGETERRAIN\nterraintype=4\nmap={map}\nmaprect\n\
             10,10,20,10,20,20,10,20\n@ENDIF\n"
        );
        let done = all.fire_event(&ours, &mut engine(&file), "UNITKILLED", &battle(0));
        assert!(
            matches!(done[0].1, Applied::Terrain { tiles, .. } if tiles > 50),
            "{done:?}"
        );
        let mut changed = 0;
        for (i, (a, b)) in before.iter().zip(&all.map.terrain).enumerate() {
            assert!(a == b || i / all.map.surface() == map);
            changed += usize::from(a != b);
        }
        assert!(changed > 20);
    }
}

/// A capital falls and the empire splits: on every map as on that map alone, and nothing on the others changes hands.
#[test]
fn a_civil_war_stays_on_its_map() {
    for map in 0..4 {
        let Some((mut all, ours, mut alone, its)) = pair(map) else {
            eprintln!("skipping: Midgard not installed");
            return;
        };
        let places: Vec<_> = (0..7)
            .map(|n| tile(&alone, 40 + 170 * n, free_land))
            .collect();
        let mut after = Vec::new();
        for (w, rules, m) in [(&mut all, &ours, map), (&mut alone, &its, 0)] {
            for c in &mut w.cities {
                c.city_id = 0;
            }
            for u in &mut w.units {
                u.id = 0;
            }
            w.city_counts = [0; 8];
            for (k, &(x, y)) in places.iter().enumerate() {
                city(w, 200 + k, 2, (x, row_on(m, y)), 8);
                let unit = w.spawn_unit(rules, 2, 2, x, row_on(m, y)).unwrap();
                w.units[unit].home = crate::NO_HOME;
            }
            w.cities[200].buildings[0] |= 2;
            // One city more on another map.
            if w.map.maps() > 1 {
                let other = (map + 1) % 4;
                let good = |w: &WorldState, at: (u16, u16), i: usize| {
                    i / w.map.surface() == other && free_land(w, at, i)
                };
                let at = tile(w, 60, good);
                city(w, 210, 2, at, 8);
            }
            w.city_counts[2] = 7;
            w.ai_state.population[2] = 56;
            assert!(w.run_civil_war(2));
            let owners: Vec<u16> = (200..207).map(|k| w.cities[k].owner).collect();
            let palaces: Vec<bool> = (200..207).map(|k| w.cities[k].has_building(1)).collect();
            let units: Vec<_> = (w.units.iter().filter(|u| u.id != 0))
                .map(|u| (u.owner, u.x, without_map(u.y)))
                .collect();
            after.push((owners, palaces, units));
        }
        assert_eq!(after[0], after[1], "map {map}");
        assert!(after[0].0.iter().any(|&o| o != 2) && after[0].0.contains(&2));
        assert_eq!(all.cities[210].owner, 2);
    }
}

/// The maps of CREATEUNIT's places are read since games go on all maps. Older saved games of such a scenario have the
/// fingerprint of the events without them, and load.
#[test]
fn older_saves_know_the_events_without_the_maps_of_places() {
    use crate::events::EventEngine;
    let file = |place: &str| {
        let text = format!(
            "@IF\nTURN\nturn=5\n@THEN\nCREATEUNIT\nowner=Reds\nunit=Warriors\nveteran=no\nhomecity=none\nlocations\n{place}\nendlocations\n@ENDIF\n"
        );
        tot_kit::parse_events(&text).unwrap()
    };
    let mark = |place: &str| EventEngine::new(file(place)).initializer_fingerprint();
    assert_ne!(file("5,7,2"), file("5,7"));
    assert_eq!(mark("5,7,2"), mark("5,7"));
    assert_ne!(mark("5,7,2"), mark("5,9,2"));
}

/// Raids look at the first map's cities alone (`0x46ebf3` compares with 0), and nobody is flown to another map
/// (`0x54a700`).
#[test]
fn raids_and_airlifts_know_one_map() {
    let Some((mut w, rules, ..)) = pair(0) else {
        eprintln!("skipping: Midgard not installed");
        return;
    };
    for c in &mut w.cities {
        c.city_id = 0;
    }
    let on = |map: usize| {
        move |w: &WorldState, at: (u16, u16), i: usize| {
            i / w.map.surface() == map && free_land(w, at, i)
        }
    };
    let places = [(0, 100), (0, 400), (2, 100), (2, 300)].map(|(map, n)| tile(&w, n, on(map)));
    for (k, at) in places.into_iter().enumerate() {
        city(&mut w, 200 + k, 1, at, 10);
        w.cities[200 + k].buildings[crate::airdrop::AIRPORT / 8] |=
            1 << (crate::airdrop::AIRPORT % 8);
    }
    for (city, others) in [(200, [201]), (201, [200]), (202, [203]), (203, [202])] {
        let at = (w.cities[city].x, w.cities[city].y);
        let unit = w.spawn_unit(&rules, 2, 1, at.0, at.1).unwrap();
        w.units[unit].moves_left = 9;
        assert_eq!(w.airlift_destinations(&rules, unit), Ok(others.to_vec()));
        w.units[unit].id = 0;
    }
    // The person's rich cities, on the first map and elsewhere.
    (w.human_mask, w.treasury[1], w.turn, w.seed_word) = (2, 30_000, 201, 3);
    w.ai_state.population[1] = 10;
    let raids = |w: &WorldState| {
        let mut landed = 0;
        for seed in 0..600 {
            let mut w = w.clone();
            w.combat_rng = crate::combat::CrtRand::new(seed);
            for unit in w.barbarian_arrivals(&rules) {
                assert_eq!(map_of(w.units[unit].y), 0);
                landed += 1;
            }
        }
        landed
    };
    let some = raids(&w);
    (w.cities[200].city_id, w.cities[201].city_id) = (0, 0);
    let none = raids(&w);
    eprintln!("{some} raiders, without a city on the first map {none}");
    assert!(some > 20 && none == 0);
}

/// A civ that loses its capital builds the next one on the same map or not at all (`0x53ccd4`).
#[test]
fn the_next_capital_is_on_the_same_map() {
    for (map, moves) in [(0, true), (2, false)] {
        let Some((mut w, rules, ..)) = pair(0) else {
            eprintln!("skipping: Midgard not installed");
            return;
        };
        for c in &mut w.cities {
            c.city_id = 0;
        }
        let on = |map: usize| {
            move |w: &WorldState, at: (u16, u16), i: usize| {
                i / w.map.surface() == map && free_land(w, at, i)
            }
        };
        let (at, next) = (tile(&w, 300, on(0)), tile(&w, 600, on(map)));
        // (Slot 0 is never chosen, and the smallest gap would do.)
        city(&mut w, 200, 2, at, 12);
        city(&mut w, 201, 2, next, 14);
        w.cities[200].buildings[0] |= 2;
        (w.treasury[2], w.city_counts[2]) = (20_000, 2);
        w.capture_for_incite(&rules, 200, 1, 0);
        assert_eq!(w.cities[201].has_building(1), moves, "map {map}");
    }
}

/// What a client gets for one map has plain places alone, and a place goes there and back.
#[test]
fn a_client_sees_one_map_with_plain_places() {
    use crate::human::{HumanSession, ScenarioInput};
    let Some(home) = std::env::var_os("CIVTOT_HOME").map(std::path::PathBuf::from) else {
        eprintln!("skipping: no installation");
        return;
    };
    let Some((_, rules)) = midgard() else {
        eprintln!("skipping: Midgard not installed");
        return;
    };
    let save = std::fs::read(home.join("Midgard/Midgard.SCN")).unwrap();
    let mut cities = 0;
    for human in 1..8 {
        let input = ScenarioInput {
            path: "Midgard",
            snapshot: &save,
            rules: rules.clone(),
            events: None,
        };
        let policy = crate::campaign::AiPolicy::BuiltIn1;
        let resources = "totengine-scenario-dependencies 1\n";
        let s = HumanSession::scenario_on_all_maps(input, human, policy, 3, resources).unwrap();
        assert_eq!(s.maps(), 4);
        let view = s.view();
        let height = view.observation.h;
        let mut units = 0;
        for map in 0..4 {
            let one = view.on_map(map);
            units += one.observation.units.len();
            for u in &one.observation.units {
                assert!(u.y < height);
                let i =
                    usize::from(u.y) * usize::from(one.observation.w2 / 2) + usize::from(u.x / 2);
                assert!(one.observation.seen[i].is_some());
            }
            for tile in one.city_citizens.iter().flat_map(|c| &c.radius) {
                assert!(tile.position.is_none_or(|at| at.1 < height));
            }
            for city in &one.city_info {
                assert!(city
                    .supported
                    .iter()
                    .chain(&city.present)
                    .all(|u| u.position.1 < height));
                cities += usize::from(!city.present.is_empty());
            }
            let everybody = (view.units.clone(), view.cities.clone());
            assert_eq!((one.units, one.cities), everybody);
        }
        assert_eq!(units, view.observation.units.len());
    }
    assert!(cities > 0);
    for map in 0..4 {
        assert_eq!(split(place_on(map, (12, 30))), (map, (12, 30)));
    }
}

/// The preflight of a game on all maps offers everybody and leaves nobody out; Warring States is offered too, and says on
/// its first map alone that this is not how it was meant.
#[test]
fn a_preflight_on_all_maps() {
    use crate::scenario::{has_all_maps, preflight_on};
    let Some(home) = std::env::var_os("CIVTOT_HOME").map(std::path::PathBuf::from) else {
        eprintln!("skipping: no installation");
        return;
    };
    let load = |file: &str, lua: bool, all: bool| {
        let folder = home.join(file).parent().unwrap().to_path_buf();
        let save = std::fs::read(home.join(file)).ok()?;
        let rules = std::fs::read(folder.join("Rules.txt")).ok()?;
        let rules = tot_kit::parse_rules(&String::from_utf8_lossy(&rules));
        let events = std::fs::read(folder.join("Events.txt")).ok();
        let events = events.map(|text| tot_kit::parse_events(&tot_kit::latin1(&text)).unwrap());
        let sav = tot_kit::parse_sav(&save).unwrap();
        let found = preflight_on(&save, &rules, events.as_ref(), false, lua, all);
        Some((has_all_maps(&sav), found))
    };
    let midgard = |all: bool| load("Midgard/Midgard.SCN", false, all);
    let (Some((yes, first)), Some((_, all))) = (midgard(false), midgard(true)) else {
        eprintln!("skipping: Midgard not installed");
        return;
    };
    let (first, all) = (first.unwrap(), all.unwrap());
    assert!(yes);
    assert_eq!((first.civs.len(), all.civs.len()), (3, 7));
    let left_out = |gaps: &[String]| {
        gaps.iter()
            .any(|g| g.contains("left out") || g.contains("maps other than 0"))
    };
    assert!(
        left_out(&first.gaps) && !left_out(&all.gaps),
        "{:?}",
        all.gaps
    );
    assert!(all.gaps[0].starts_with("Played on all 4 maps. "));
    // Both ways to another map are there (#1000).
    let told = &all.gaps[0];
    assert!(
        !told.contains("Not there") && told.contains("passages") && told.contains("Transporter"),
        "{told}"
    );
    if let Some((yes, found)) = load("Scenario/china/Warring States.scn", true, true) {
        let meant = |gaps: &[String]| !gaps.iter().any(|g| g.contains("as it was meant"));
        assert!(yes && meant(&found.unwrap().gaps));
        let (_, first) = load("Scenario/china/Warring States.scn", true, false).unwrap();
        assert!(!meant(&first.unwrap().gaps));
    }
    if let Some((yes, found)) = load("Scenario/FallRome/ROMFALL.scn", false, true) {
        assert!(!yes && found.is_err());
    }
}

/// A game on all maps that plays itself, looked at from a civ of another map.
#[test]
fn a_watched_game_on_all_maps() {
    use crate::human::{HumanSession, ScenarioInput};
    let Some(home) = std::env::var_os("CIVTOT_HOME").map(std::path::PathBuf::from) else {
        eprintln!("skipping: no installation");
        return;
    };
    let Some((_, rules)) = midgard() else {
        eprintln!("skipping: Midgard not installed");
        return;
    };
    let save = std::fs::read(home.join("Midgard/Midgard.SCN")).unwrap();
    let watch = |lineup: &str| {
        let input = ScenarioInput {
            path: "Midgard",
            snapshot: &save,
            rules: rules.clone(),
            events: None,
        };
        let lineup = crate::lineup::LineUp::parse(lineup).unwrap();
        HumanSession::watch_on_all_maps(input, 7, lineup, None, 3, 0)
    };
    let mut s = watch("builtin-1").unwrap();
    assert_eq!((s.maps(), s.watched_civs().len()), (4, 7));
    assert!(s.order_log().lines().nth(1).unwrap().ends_with(" all-maps"));
    let first = s.view().observation.turn;
    while s.view().observation.turn < first + 5 && s.advance(512) > 0 {}
    assert!(s.view().observation.turn >= first + 5);
    assert!(watch("original-units-1").is_ok());
}
