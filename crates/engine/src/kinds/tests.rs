use super::*;
use crate::several_maps::map_of;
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
            // An ordinary further map is a world of its own, and not the first one in other colours.
            if kind == Kind::Extended {
                let sea = |t: &[u8]| t.iter().map(|t| t & 15 == 10).collect::<Vec<_>>();
                let (here, there) = w.map.terrain.split_at(w.map.surface());
                assert_ne!(sea(here), sea(there));
            }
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
        // Under the land of the surface is ground; under its sea water, but where a hall or a bridge was made.
        let under = |i: usize| w.map.terrain[2 * n + i] == 10;
        let sea = |i: &usize| w.map.terrain[*i] == 10;
        assert!((0..n).filter(|i| !sea(i)).all(|i| !under(i)));
        let (wet, all) = (0..n)
            .filter(sea)
            .fold((0, 0), |(a, b), i| (a + usize::from(under(i)), b + 1));
        assert!(2 * wet > all && wet < all, "{wet} of {all}");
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
        // Ours begins on the hall's first square. In the installed game it stands in the hall, one square on: it may have
        // moved, for that file was written in the first turn.
        let hall = (2 * n..3 * n).find(|&i| w.map.terrain[i] == GIANTS_GROUND);
        assert!(hall == Some(at) || std::ptr::eq(w, &saved));
        assert_eq!(w.transporters.len(), 1);
        let (x, y, map) = w.transporters[0].ends[0];
        assert_eq!((map, w.transporters[0].ends[1].2), (2, 0));
        for map in [0, 2] {
            let i = w.map.stored_index(x as u16, row_on(map, y as u16)).unwrap();
            assert_eq!(w.map.improvements[i] & 0x82, 0x82);
        }
    }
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

/// The installed events of a kind, as the clients read them.
fn events(kind: Kind) -> Option<crate::events::EventEngine> {
    let home = std::env::var_os("CIVTOT_HOME")?;
    let find = |folder: &std::path::Path, name: &str| {
        let mut all = std::fs::read_dir(folder).ok()?.flatten();
        let same = all.find(|f| f.file_name().to_string_lossy().eq_ignore_ascii_case(name));
        same.map(|f| f.path())
    };
    let file = find(&find(home.as_ref(), kind.folder())?, "Events.txt")?;
    let text = tot_kit::latin1(&std::fs::read(file).ok()?);
    let engine = crate::events::EventEngine::new(tot_kit::parse_events(&text).ok()?);
    let engine = engine.with_apart(tot_kit::parse_events_apart(&text).ok());
    Some(engine.with_original(tot_kit::parse_events_as_original(&text).ok()))
}

fn session(kind: Kind, seed: u32) -> Option<crate::human::HumanSession> {
    let (rules, events) = (installed(kind)?, events(kind));
    assert!(events.is_some(), "{kind:?}");
    let policy = crate::campaign::AiPolicy::OriginalUnits1;
    let made = crate::human::HumanSession::watch_generated_with_events(
        config(kind, seed, 7),
        rules,
        events,
        1,
        policy,
    );
    Some(made.unwrap())
}

/// The first ship: to Centaurus it lands colonists and the game goes on, home from Funestis it ends the game, and the siege engine
/// does by its event.
#[test]
fn the_first_ship_does_what_its_kind_says() {
    for kind in [Kind::Extended, Kind::ScienceFiction, Kind::Fantasy] {
        let Some(mut s) = session(kind, 4) else {
            eprintln!("skipping: CIVTOT_HOME unset");
            return;
        };
        assert!(s.has_ships(), "{kind:?}");
        let g = s.game_for_tests();
        // The landing place on Centaurus is made ready on turn 5.
        while g.world.turn < 7 {
            g.play_turn();
        }
        let on_second = |g: &crate::player::Game| {
            let of = g.world.units.iter().filter(|u| u.id != 0 && u.owner == 2);
            of.filter(|u| map_of(u.y) == 1).count()
        };
        let before = on_second(g);
        g.world.ai_state.ships[2].parts = [20, 3, 3, 2, 2, 1];
        g.world.launch_ship(2);
        g.world.ai_state.ships[2].arrival = g.world.year;
        let mut done = Vec::new();
        g.receive_a_ship(&mut done);
        let turn = g.world.turn - 1;
        g.after_round(turn);
        let landed = on_second(g) - before;
        let cause = g.ending().map(|e| e.cause);
        match kind {
            Kind::Extended => {
                assert_eq!(cause, None);
                assert!(g.world.game_over.is_none());
                assert!(landed >= 2, "{landed} units landed");
            }
            Kind::ScienceFiction => {
                assert!(done.is_empty());
                assert_eq!(cause, Some(crate::victory::Cause::RivalSpaceship));
            }
            _ => {
                assert!(!done.is_empty() && g.world.game_over.is_some());
            }
        }
    }
}

/// What the events of turns 1 and 2 give in a Fantasy game: a city style as an advance, and a second settler on the people's own
/// world. Of the ten places that the file names for it some lie off a smaller world, and the ground of others may be closed.
#[test]
fn the_peoples_of_a_fantasy_game_get_their_second_settler() {
    let mut without = 0;
    for seed in 1..=12 {
        let (Some(rules), events) = (installed(Kind::Fantasy), events(Kind::Fantasy)) else {
            eprintln!("skipping: CIVTOT_HOME unset");
            return;
        };
        let mut c = config(Kind::Fantasy, seed, 7);
        (c.world.width, c.world.height) = (100, 80);
        let policy = crate::campaign::AiPolicy::OriginalUnits1;
        let made =
            crate::human::HumanSession::watch_generated_with_events(c, rules, events, 1, policy);
        let mut s = made.unwrap();
        let g = s.game_for_tests();
        for (civ, advance) in [(3, 94), (4, 91), (5, 93)] {
            assert!(g.world.civ_has_tech(civ, advance), "civ {civ}");
        }
        while g.world.turn < 3 {
            g.play_turn();
        }
        for (civ, map) in [(3, 2), (4, 2), (5, 1), (7, 3)] {
            let w = &g.world;
            let there = |o: u8, y: u16| o == civ && map_of(y) == map;
            let lives = w.units.iter().any(|u| u.id != 0 && there(u.owner, u.y))
                || w.cities
                    .iter()
                    .any(|c| c.city_id != 0 && there(c.owner as u8 & 15, c.y));
            without += usize::from(!lives);
        }
    }
    assert!(without <= 6, "{without} of 48 have none");
}

/// What these events ask for that the engine does not do. The manual lists it.
#[test]
fn what_the_events_of_the_kinds_lack() {
    for (kind, lacks) in [
        (Kind::Extended, 2),
        (Kind::ScienceFiction, 2),
        // The third is a slip of its author: `who=Elves` stands before its FLAG, and the original passes it over too.
        (Kind::Fantasy, 3),
    ] {
        let Some(events) = events(kind) else {
            eprintln!("skipping: CIVTOT_HOME unset");
            return;
        };
        let gaps = crate::scenario::event_gaps_on(&events.file, true);
        assert_eq!(gaps.len(), lacks, "{kind:?}: {gaps:#?}");
    }
}

fn packed(rules: bool) -> crate::tribes::Pack {
    crate::tribes::Pack {
        mark: if rules { 0xfeed_0000_0000_0001 } else { 0 },
        name: crate::tribes::Name::new("My Mod: 2").unwrap(),
    }
}

#[test]
fn a_setup_line_names_the_modpack() {
    for (rules, mark) in [(true, "feed000000000001"), (false, "0000000000000000")] {
        let mut c = config(Kind::Original, 7, 5);
        c.options.pack = Some(packed(rules));
        let line = c.descriptor();
        assert!(
            line.contains(&format!(" pack={mark}:My%20Mod%3A%202")),
            "{line}"
        );
        assert_eq!(NewGameConfig::from_descriptor(&line), Ok(c));
    }
    for wrong in [
        "pack=",
        "pack=7:x",
        "pack=feed000000000001",
        "pack=feed000000000001:",
        "pack=feed00000000000x:y",
        "pack=+eed000000000001:y",
        // Rules of its own need their peoples, and have no later start.
        "pack=feed000000000001:x",
        "pack=feed000000000001:x tribes=1 start=1",
    ] {
        let line = format!("2 2 80 50 47 7 7 3 2 {wrong}");
        assert!(NewGameConfig::from_descriptor(&line).is_err(), "{line}");
    }
    let pictures = "2 2 80 50 47 7 7 3 2 pack=0000000000000000:x";
    assert!(NewGameConfig::from_descriptor(pictures).is_ok());
}

/// A modpack of pictures changes nothing in the world; one with rules begins as its `@INITIAL_SETTINGS` say, whatever its
/// terrains are called.
#[test]
fn a_modpack_begins_by_its_own_tables() {
    let Some(rules) = installed(Kind::Original) else {
        eprintln!("skipping: CIVTOT_HOME unset");
        return;
    };
    let mut c = config(Kind::Original, 3, 7);
    let plain = newgame::generate(c, &rules).unwrap();
    c.options.pack = Some(packed(false));
    assert_eq!(
        newgame::generate(c, &rules).unwrap().checksum(),
        plain.checksum()
    );

    c.options.pack = Some(packed(true));
    let other = tot_kit::emit_rules(&rules).replacen("Desert", "Arid", 1);
    let mut other = tot_kit::parse_rules(&other);
    assert!(!other.terrain_semantic_ok());
    let world = newgame::generate(c, &other).unwrap();
    assert_eq!(world.map.maps(), 1);
    assert_eq!(world.corrections & ALL_MAPS, 0);
    assert_eq!(world.map.terrain, plain.map.terrain);
    for civ in 1..8u8 {
        let first = world.units.iter().find(|u| u.owner == civ).unwrap();
        assert_eq!(first.type_id, 0);
    }

    // Everybody's first settler is the Engineers.
    let settings = other.sections.get_mut("INITIAL_SETTINGS").unwrap();
    for row in &mut settings.rows {
        row[1] = "1".into();
    }
    let world = newgame::generate(c, &other).unwrap();
    assert!(world.units.iter().all(|u| u.type_id == 1));
    // And what founds no city is refused, with its leader.
    other.sections.get_mut("INITIAL_SETTINGS").unwrap().rows[4][1] = "2".into();
    let why = newgame::generate(c, &other).unwrap_err();
    assert_eq!(why, "leader 4 begins with a unit that founds no cities");
    other.sections.get_mut("TERRAIN").unwrap().rows.truncate(10);
    let why = newgame::generate(c, &other).unwrap_err();
    assert_eq!(why, "its table @TERRAIN has 10 rows and needs 11");
}

/// Somebody has found five future advances: each round the Original game may end, as its one event says. A game that was begun
/// before these events were run goes on without them.
#[test]
fn a_standard_game_runs_its_events_if_it_asked_for_them() {
    let bit = crate::player::STANDARD_EVENTS;
    let mut rounds = std::collections::BTreeSet::new();
    for seed in 1..=6 {
        for asks in [true, false] {
            let Some(rules) = installed(Kind::Original) else {
                eprintln!("skipping: CIVTOT_HOME unset");
                return;
            };
            let events = events(Kind::Original);
            assert!(events.is_some());
            let c = config(Kind::Original, seed, 3);
            let policy = crate::campaign::AiPolicy::BuiltIn1;
            let made =
                crate::human::HumanSession::generated_with_events(c, rules, events, 1, policy);
            let mut s = made.unwrap();
            s.ask_corrections_but(if asks { 0 } else { bit }).unwrap();
            assert_eq!(s.corrections_in_force() & bit != 0, asks);
            let g = s.game_for_tests();
            assert_eq!(g.events.is_some(), asks);
            g.world.research[2].future = 4;
            let fired = |g: &mut crate::player::Game| {
                (1..=40).find(|_| {
                    let turn = g.world.turn;
                    g.play_turn();
                    g.after_round(turn);
                    g.world.game_over.is_some()
                })
            };
            g.play_turn();
            assert!(g.world.game_over.is_none(), "four are too few");
            g.world.research[2].future = 5;
            let round = fired(g);
            assert_eq!(round.is_some(), asks, "seed {seed}");
            if let Some(round) = round {
                rounds.insert(round);
                assert!(g.world.game_over.is_some_and(|o| o.endscreens));
            }
        }
    }
    // It is a matter of chance, one round in three.
    assert!(
        rounds.len() > 1 && rounds.iter().all(|&r| r < 25),
        "{rounds:?}"
    );
}
