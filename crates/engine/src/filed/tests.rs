use super::*;
use crate::native_ai::parley::whole::TALKS;

const RULES: &str = "@COSMIC\n3 ; road\n2 ; trireme\n2 ; food each citizen eats\n\
10 ; rows in food box\n10 ; rows in shield box\n1 ; settlers eat (low)\n2 ; settlers eat (high)\n\
@UNITS\nSettlers, nil, 0, 1., 0, 0a, 1d, 1h, 1f, 3, 0, 5, nil, 000000000000000\n\
Warriors, nil, 0, 1., 0, 1a, 1d, 1h, 1f, 1, 0, 1, nil, 000000000000000\n\
@TERRAIN\nDesert, 1, 1, 0, 1, 0\nGrassland, 1, 1, 2, 0, 0\n\
@UNITS_ADVANCED\n00000001, 00000010, 5, 0, 0, 100, 10000000\n\
@MAP_TRANSPORT_RELATIONSHIPS\n1,2\n0,1\n1,1\n";

/// A scenario that has just begun, with its first map a second time below and civ 1 a person's; `people` is what its file
/// counts for the civs 1 and 2.
fn game(maps: usize, masks: &[[u16; 4]], people: [i16; 2]) -> Game {
    let save = crate::tests_support::synthetic_save_bytes();
    let mut game = Game::new("t.sav", &save, 5, tot_kit::parse_rules(RULES), None).unwrap();
    let surface = game.world.map.terrain.clone();
    for _ in 1..maps {
        game.world.map.terrain.extend(surface.clone());
    }
    game.opening = true;
    game.world.human_mask = 2;
    game.filed_transports = masks.to_vec();
    (game.world.cities[0].owner, game.world.cities[0].size) = (1, 6);
    game.world.cities[0].city_id = 3;
    for city in game.world.cities.iter_mut().skip(1) {
        (city.owner, city.size) = (2, 4);
    }
    game.world.ai_state.population[1..3].copy_from_slice(&people);
    game
}

fn asks(game: &Game) -> bool {
    game.useful_corrections() & AS_FILED != 0
}

fn masks(rules: &Rules, id: usize) -> [u16; 3] {
    [3, 4, 5].map(|field| rules.unit_map_field(id, field))
}

/// The file's masks are the game's, whether the Rules have a row for the type or not, and the rest of the row stays.
#[test]
fn units_cross_as_the_file_has_it() {
    let filed = [[9, 1, 2, 0], [0, 0, 2, 0], [0, 0, 2, 0]];
    let mut game = game(2, &filed, [6, 0]);
    let lines = tot_kit::emit_rules(&game.rules);
    assert!(asks(&game));
    game.correct(1, AS_FILED).unwrap();
    assert_eq!(
        [masks(&game.rules, 0), masks(&game.rules, 1)],
        [[1, 2, 0], [0, 2, 0]]
    );
    let whole = |id| {
        let r = &game.rules;
        (
            r.unit_civ_mask(id),
            r.unit_map_field(id, 1),
            r.unit_min_bribe(id),
            r.unit_advanced_flags(id),
        )
    };
    assert_eq!((whole(0), whole(1)), ((1, 2, 5, 128), (255, 0, 0, 0)));
    // There are two types, and a saved game knows its Rules by the file's own lines.
    assert_eq!(game.rules.section("UNITS_ADVANCED").unwrap().rows.len(), 2);
    assert_eq!(tot_kit::emit_rules(&game.rules), lines);
    assert_eq!(game.rules_news, 0xff);
    assert!(!asks(&game));
}

/// Nothing is asked for where nobody would go another way: on one map, by links to maps that are not there or that lead
/// nowhere, for types that the Rules do not have, or with the same masks; nor once the game has begun.
#[test]
fn only_what_makes_a_difference_is_asked_for() {
    let same = [0, 0, 0, 4];
    let cases: [(usize, &[[u16; 4]], bool); 7] = [
        (2, &[same], false),
        (2, &[same, [0, 0, 2, 0]], true),
        (1, &[same, [0, 0, 2, 0]], false),
        (2, &[same, [0, 0, 1, 0]], false),
        (3, &[same, [0, 0, 1, 0]], true),
        (2, &[same, [7, 0, 4, 0]], false),
        (2, &[same, [0; 4], [0, 0, 2, 0]], false),
    ];
    for (maps, filed, asked) in cases {
        let mut game = game(maps, filed, [6, 0]);
        assert_eq!(asks(&game), asked, "{maps} {filed:?}");
        game.opening = false;
        assert!(!asks(&game));
        assert!(game.correct(1, AS_FILED).is_err());
        assert!(game.correct(1, TALKS).is_ok());
    }
}

/// The person's people are counted when the game begins, nobody else's: a civ of the computer's counts its own in its turn.
#[test]
fn the_persons_people_are_counted() {
    for (filed, asked) in [(1, true), (6, false)] {
        let mut game = game(1, &[], [filed, 1]);
        assert_eq!(asks(&game), asked);
        let correction = if asked { AS_FILED } else { TALKS };
        game.correct(1, correction).unwrap();
        assert_eq!(game.world.ai_state.population[1..3], [6, 1]);
    }
    // A city that is gone, and one off the map, count for nothing.
    let mut game = game(1, &[], [6, 1]);
    let city = game.world.cities[0].clone();
    let mut gone = city.clone();
    gone.city_id = 0;
    let mut off = city;
    off.x = 1000;
    game.world.cities.extend([gone, off]);
    assert!(!asks(&game));
}

/// When the author's next Rules come, they get the file's masks too, also where a table is taken whole.
#[test]
fn the_next_rules_keep_the_files_masks() {
    let mut game = game(2, &[[0, 0, 2, 0], [0, 0, 2, 0]], [6, 0]);
    game.correct(1, AS_FILED).unwrap();
    let old = tot_kit::parse_rules(RULES);
    let more = "10000000\n11111111, 0, 7, 0, 0, 0, 0\n";
    let new = tot_kit::parse_rules(&RULES.replace("10000000\n", more));
    game.change_rules(&old, &new);
    assert_eq!(
        [masks(&game.rules, 0), masks(&game.rules, 1)],
        [[0, 2, 0]; 2]
    );
    assert_eq!(game.rules.unit_min_bribe(1), 7);
}
