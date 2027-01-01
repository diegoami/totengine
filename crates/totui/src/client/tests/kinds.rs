//! New games of the original's other kinds, from the page to the saved game.
use super::maps::{has, lacking, quiet};
use super::*;
use engine::kinds::Kind;

fn installed(saves: PathBuf) -> Option<Client> {
    let Ok(home) = std::env::var("CIVTOT_HOME") else {
        eprintln!("skipping: CIVTOT_HOME unset");
        return None;
    };
    let mut c = seeded_client(home, saves);
    c.civs = 7;
    Some(c)
}

fn begin(c: &mut Client, kind: Kind, tribe: usize) {
    c.action(Action::NewGameBoxes).unwrap();
    c.action(Action::Kind(kind)).unwrap();
    let w = c.wizard.as_mut().unwrap();
    assert_eq!(w.kind, kind);
    w.chosen.tribe = tribe;
    c.action(Action::Accept).unwrap();
    assert!(c.loaded.is_some(), "{}", c.status);
    quiet(c);
}

/// Ends turns, with the answers that are proposed.
fn rounds(c: &mut Client, count: i16) {
    let until = c.view().unwrap().observation.turn + count;
    for _ in 0..400 {
        if c.view().unwrap().observation.turn >= until {
            return quiet(c);
        }
        quiet(c);
        key(c, "Ctrl+n");
    }
    panic!("the rounds do not end: {}", c.status);
}

/// Without the folders of the other kinds there is no choice, and no card.
#[test]
fn an_ordinary_installation_has_one_kind() {
    let f = Fixture::new();
    let mut c = f.client();
    c.action(Action::NewGameBoxes).unwrap();
    assert_eq!(c.wizard.as_ref().unwrap().kinds, [Kind::Original]);
    assert!(c
        .buttons()
        .iter()
        .all(|b| !matches!(b.action, Action::Kind(_))));
    // Nor is one begun that is not there.
    c.action(Action::Kind(Kind::Fantasy)).unwrap();
    assert_eq!(c.wizard.as_ref().unwrap().kind, Kind::Original);
}

#[test]
fn the_page_has_a_card_for_each_kind() {
    let scratch = tempfile::tempdir().unwrap();
    let Some(mut c) = installed(scratch.path().join("saves")) else {
        return;
    };
    c.action(Action::NewGameBoxes).unwrap();
    for width in [1024., 1366., 1700.] {
        c.stage_w = width;
        for kind in Kind::ALL {
            c.action(Action::Kind(kind)).unwrap();
            assert_no_overlaps(&c, kind.word());
            let buttons = c.buttons();
            let cards = buttons
                .iter()
                .filter(|b| matches!(b.action, Action::Kind(_)));
            assert_eq!(cards.count(), 4);
            for b in &buttons {
                let inside = b.x >= 0. && b.x + b.w <= width && b.y + b.h <= 740.;
                assert!(inside, "{} at {width}", b.label);
            }
            let pictures = c.frame().draws.into_iter().filter_map(|d| match d {
                Draw::Sprite { sprite, .. } => Some(sprite),
                _ => None,
            });
            for name in pictures {
                let picture = c.picture(&name);
                assert!(picture.is_some_and(|p| p.w > 1), "{name}");
            }
            // The two kinds of other families have no accelerated start, and the extended game keeps its ships.
            assert_eq!(has(&c, "Begins in"), kind.family() == 0);
            c.action(Action::Setting(setup::Setting::Rules)).unwrap();
            let bloodlust = c.buttons().iter().any(|b| b.label.contains("Bloodlust"));
            assert_eq!(bloodlust, kind != Kind::Extended);
            key(&mut c, "Escape");
        }
    }
    assert!(has(&c, "Octobai of the Infidels"));
    // The kind is remembered with the other choices.
    c.action(Action::Accept).unwrap();
    let mut again = installed(scratch.path().join("saves")).unwrap();
    again.action(Action::NewGameBoxes).unwrap();
    assert_eq!(again.wizard.as_ref().unwrap().kind, Kind::Fantasy);
}

/// A game of each kind is played, saved and loaded to the same board, in the client that saved it, in a fresh one and in one that
/// plays another kind.
#[test]
fn a_game_of_each_kind_is_saved_and_goes_on() {
    let scratch = tempfile::tempdir().unwrap();
    for (kind, tribe, map) in [
        // Gazpichi, a people of Centaurus.
        (Kind::Extended, 6, 1),
        (Kind::ScienceFiction, 1, 0),
        (Kind::Fantasy, 4, 0),
    ] {
        let saves = scratch.path().join(kind.word());
        let Some(mut c) = installed(saves.clone()) else {
            return;
        };
        begin(&mut c, kind, tribe);
        assert_eq!(c.maps(), if kind == Kind::Extended { 2 } else { 4 });
        assert_eq!(c.map_shown, map, "{kind:?}");
        assert_eq!(lacking(&c), [""; 0]);
        rounds(&mut c, 6);
        assert_eq!(lacking(&c), [""; 0]);
        let board = c.checkpoint().unwrap();
        assert!(board.contains(&format!("kind={}", kind.word())));
        assert!(
            board.contains(" opening-events\n"),
            "the events of turn 1 have run"
        );
        key(&mut c, "Ctrl+s");
        edit(&mut c, "mine");
        key(&mut c, "Enter");
        rounds(&mut c, 2);
        assert_ne!(c.checkpoint().unwrap(), board);
        c.load_game("mine").unwrap();
        assert_eq!(c.checkpoint().unwrap(), board);
        let mut fresh = installed(saves.clone()).unwrap();
        fresh.load_game("mine").unwrap();
        assert_eq!(fresh.checkpoint().unwrap(), board);
        assert_eq!(fresh.maps(), c.maps());
        assert_eq!(lacking(&fresh), [""; 0]);
        let mut other = installed(saves).unwrap();
        button(&mut other, "Start game");
        other.load_game("mine").unwrap();
        assert_eq!(other.checkpoint().unwrap(), board);
        // And on it goes.
        rounds(&mut fresh, 1);
    }
}
