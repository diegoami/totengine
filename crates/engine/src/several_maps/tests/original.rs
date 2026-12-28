//! The original's AI on each map of Midgard, beside a game whose only map that is.
use super::*;
use crate::campaign::AiPolicy;
use crate::player::Game;

/// Midgard with nobody but the units and cities of `map`, among all four maps and as the only one.
/// With `everybody` the others stay in the first.
fn games(map: usize, everybody: bool) -> Option<[Game; 2]> {
    let home = std::path::PathBuf::from(std::env::var_os("CIVTOT_HOME")?);
    let save = std::fs::read(home.join("Midgard/Midgard.SCN")).ok()?;
    let (mut all, ours, alone, its) = pair(map)?;
    if !everybody {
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
    for map in 0..4 {
        let here = |y: u16| map_of(y) == map;
        let units = w.units.iter().filter(|u| u.id != 0 && here(u.y)).count();
        let cities = (w.cities.iter()).filter(|c| c.city_id != 0 && here(c.y));
        eprintln!("map {map}: {units} units, {} cities", cities.count());
        assert!(units > 0);
    }
}
