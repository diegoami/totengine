use super::*;
use crate::several_maps::{map_of, without_map};
use crate::tribes::{Options, Player, Tribes};

/// The installation's Rules of a kind, if there is an installation.
pub(crate) fn installed(kind: Kind) -> Option<Rules> {
    let home = std::env::var_os("CIVTOT_HOME")?;
    let path = std::path::Path::new(&home);
    let folder = std::fs::read_dir(path).ok()?.flatten().find(|f| {
        f.file_name()
            .to_string_lossy()
            .eq_ignore_ascii_case(kind.folder())
    })?;
    let bytes = std::fs::read(folder.path().join("Rules.txt")).ok()?;
    Some(tot_kit::parse_rules(&tot_kit::latin1(&bytes)))
}

pub(crate) fn config(kind: Kind, seed: u32, civilizations: u8) -> NewGameConfig {
    NewGameConfig {
        world: WorldConfig {
            seed,
            ..Default::default()
        },
        gameplay_seed: seed,
        civilizations,
        options: Options {
            kind,
            barbarians: 2,
            tribes: Tribes::Rivals,
            ..Default::default()
        },
        ..Default::default()
    }
}

#[test]
fn a_setup_line_names_the_kind() {
    for kind in Kind::ALL {
        let c = config(kind, 7, 5);
        let line = c.descriptor();
        assert_eq!(line.contains(" kind="), kind != Kind::Original, "{line}");
        assert_eq!(NewGameConfig::from_descriptor(&line), Ok(c));
    }
    for wrong in [
        "kind=original",
        "kind=3",
        "kind=",
        "kind=scifi start=1",
        "kind=fantasy",
    ] {
        let line = format!("2 2 80 50 47 7 7 3 2 {wrong}");
        assert!(NewGameConfig::from_descriptor(&line).is_err(), "{line}");
    }
    assert!(
        NewGameConfig::from_descriptor("2 2 80 50 47 7 7 3 2 kind=extended tribes=1 start=1")
            .is_ok()
    );
}

/// Rules without what a kind reads are refused with what is missing.
#[test]
fn a_kind_needs_its_tables() {
    let rules = Rules::default();
    let why = newgame::generate(config(Kind::Fantasy, 1, 5), &rules).unwrap_err();
    assert!(why.contains("@SECONDARY_MAPS"), "{why}");
}

/// Who begins where, and that it is a game of several maps from the first turn.
#[test]
fn everybody_begins_on_the_map_of_the_leader() {
    for kind in [Kind::Extended, Kind::ScienceFiction, Kind::Fantasy] {
        let Some(rules) = installed(kind) else {
            eprintln!("skipping: CIVTOT_HOME unset");
            return;
        };
        let maps = if kind == Kind::Extended { 2 } else { 4 };
        let mut elsewhere = 0;
        for seed in 1..=12 {
            let w = newgame::generate(config(kind, seed, 7), &rules).unwrap();
            assert_eq!(w.map.maps(), maps);
            assert_eq!(w.map.terrain.len(), maps * w.map.surface());
            assert_eq!(w.game_mode, kind.family());
            for civ in 1..8u8 {
                let own: Vec<&Unit> = w.units.iter().filter(|u| u.owner == civ).collect();
                let [home, settler, _] = beginning(&rules, w.ai_state.leader_ids[usize::from(civ)]);
                assert!(!own.is_empty());
                for u in own {
                    assert_eq!((map_of(u.y), usize::from(u.type_id)), (home, settler));
                    let i = w.map.stored_index(u.x, u.y).unwrap();
                    assert_ne!(w.map.terrain[i], 10);
                    assert_eq!(w.map.owner[i], civ);
                }
                elsewhere += usize::from(home != 0);
            }
            let giants = w.units.iter().filter(|u| u.owner == 0).collect::<Vec<_>>();
            match kind {
                Kind::Fantasy => {
                    assert_eq!(giants.len(), 1);
                    assert_eq!((giants[0].type_id, map_of(giants[0].y)), (GIANT, 2));
                    for t in &w.transporters {
                        assert_eq!((t.ends[0].2, t.ends[1].2, t.tag), (2, 0, 2));
                    }
                    assert!(w.transporters.len() <= 1);
                }
                _ => assert!(giants.is_empty() && w.transporters.is_empty()),
            }
            // The same seed is the same world, and the first map is that of the Original game.
            let again = newgame::generate(config(kind, seed, 7), &rules).unwrap();
            assert_eq!(w.checksum(), again.checksum());
            let first = worldgen::generate(config(kind, seed, 7).world).unwrap();
            assert_eq!(w.map.terrain[..w.map.surface()], first.terrain[..]);
        }
        assert_eq!(elsewhere, if kind == Kind::Extended { 12 } else { 0 });
    }
}

/// With a people of colour 7 in play the original balances the starts of Centaurus alone; without one those of the Earth.
#[test]
fn only_the_last_map_is_balanced() {
    let Some(rules) = installed(Kind::Extended) else {
        eprintln!("skipping: CIVTOT_HOME unset");
        return;
    };
    let helped = |civilizations: u8| {
        (1..=20u32)
            .filter(|&seed| {
                let w = newgame::generate(config(Kind::Extended, seed, civilizations), &rules);
                w.unwrap().techs.iter().flatten().any(|&b| b != 0)
            })
            .count()
    };
    assert_eq!(helped(7), 0);
    assert!(helped(6) > 10);
}

/// The installed first turn of a Fantasy game: what it shows of the original's maps holds for ours.
#[test]
fn a_fantasy_world_is_like_the_installed_one() {
    let (Some(rules), Some(home)) = (installed(Kind::Fantasy), std::env::var_os("CIVTOT_HOME"))
    else {
        eprintln!("skipping: CIVTOT_HOME unset");
        return;
    };
    let bytes = std::fs::read(std::path::Path::new(&home).join("Fantasy/Ya_Auto.SAV")).unwrap();
    let saved = crate::several_maps::boot_all_maps(&tot_kit::parse_sav(&bytes).unwrap(), 1);
    let ours = newgame::generate(config(Kind::Fantasy, 3, 5), &rules).unwrap();
    for w in [&saved, &ours] {
        assert_eq!(w.map.maps(), 4);
        assert!(w.map.other_seeds.iter().all(|s| *s == w.map.resource_seed));
        let n = w.map.surface();
        // Under the sea of the surface lies open ground, and under its land the rock of the underworld.
        for i in 0..n {
            let sea = w.map.terrain[i] == 10;
            if sea {
                assert_eq!(w.map.terrain[2 * n + i], 10, "{i}");
            }
        }
        let grounds = |map: usize| {
            let mut seen: Vec<u8> = w.map.terrain[map * n..(map + 1) * n].to_vec();
            seen.sort_unstable();
            seen.dedup();
            seen
        };
        assert!(grounds(1)
            .iter()
            .all(|t| [0, 1, 3, 4, 5, 6, 8, 9, 10].contains(t)));
        assert!(
            grounds(3).iter().all(|t| [3, 4, 5, 10].contains(t)),
            "{:?}",
            grounds(3)
        );
        let giant = w.units.iter().find(|u| u.owner == 0 && u.id != 0).unwrap();
        assert_eq!((giant.type_id, map_of(giant.y)), (GIANT, GIANTS_MAP));
        let at = w.map.stored_index(giant.x, giant.y).unwrap();
        assert_eq!(w.map.terrain[at], GIANTS_GROUND);
        assert!(!w.map.terrain[2 * n..at].contains(&GIANTS_GROUND));
        assert_eq!(w.transporters.len(), 1);
        let (x, y, map) = w.transporters[0].ends[0];
        assert_eq!((map, w.transporters[0].ends[1].2), (2, 0));
        for map in [0, 2] {
            let i = w.map.stored_index(x as u16, row_on(map, y as u16)).unwrap();
            assert_eq!(w.map.improvements[i] & 0x82, 0x82);
        }
    }
    let _ = without_map(0);
}

/// A person's own people and the map it begins on.
#[test]
fn a_person_can_begin_on_centaurus() {
    let Some(rules) = installed(Kind::Extended) else {
        eprintln!("skipping: CIVTOT_HOME unset");
        return;
    };
    let mut c = config(Kind::Extended, 5, 4);
    c.options.tribes = Tribes::Player(Player::of(6));
    let w = newgame::generate_for(c, &rules, Some(7)).unwrap();
    let own: Vec<&Unit> = w.units.iter().filter(|u| u.owner == 7).collect();
    assert!(!own.is_empty() && own.iter().all(|u| map_of(u.y) == 1));
}
