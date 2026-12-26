//! The start of a game in the installation's own save of turn 1: each civ's advances are its distance from
//! the best start, by the original's score of the place its Settlers still stand on.
use std::path::PathBuf;

#[test]
fn a_saved_first_turn_has_the_advances_of_its_starts() {
    let Some(home) = std::env::var_os("CIVTOT_HOME").map(PathBuf::from) else {
        return;
    };
    let save = tot_kit::parse_sav_file(&home.join("Original/Ca_Auto2.SAV")).unwrap();
    let w = engine::boot(&save, 1);
    assert_eq!((w.turn, w.difficulty, w.human_mask), (1, 4, 0b10));
    let starts = w.start_scores();
    let best = starts.iter().flatten().map(|s| s.score).max().unwrap();
    let found: Vec<_> = (1..8)
        .filter_map(|civ| {
            let start = starts[civ]?;
            let known: u32 = w.techs[civ].iter().map(|b| b.count_ones()).sum();
            assert_eq!(known as i32, best - start.score, "civ {civ}");
            assert_eq!((w.research[civ].acquired, w.treasury[civ]), (1, 0));
            Some((civ, start.score, known))
        })
        .collect();
    // Civ 1 is the person.
    assert_eq!(
        found,
        [(1, 4, 3), (2, 5, 2), (3, 6, 1), (5, 7, 0), (6, 4, 3)]
    );
}
