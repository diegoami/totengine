//! A person's spaceship from the finished part to the end of the game (#97), through a session's own commands.
use super::*;
use crate::spaceship::{News, BEGUN, FIRST, LAUNCHED, SPACESHIP};
use crate::tests_support::ship_save as save;
use crate::victory::Cause;

fn word(save: &mut [u8], at: usize, value: i16) {
    save[at..at + 2].copy_from_slice(&value.to_le_bytes());
}

fn rules() -> Rules {
    tot_kit::parse_rules(&format!(
        "{}\n{}",
        include_str!("../../tests/fixtures/campaign-rules.txt"),
        include_str!("../../tests/fixtures/builtin-settings.txt")
    ))
}

fn begin(save: &[u8], corrected: bool) -> HumanSession {
    let policy = crate::campaign::AiPolicy::AiV1;
    let mut s = HumanSession::scenario("ship.sav", save, rules(), None, 1, policy, 9).unwrap();
    let without = if corrected { 0 } else { SPACESHIP };
    // The fixture's mass/thrust paradigm is below the original's least, which would leave no ship a chance.
    s.ask_corrections_but(without | crate::odd_rules::ODD_RULES)
        .unwrap();
    project(&mut s);
    let unit = s.view().units[0];
    send(&mut s, Command::BeginFound { unit }).unwrap();
    let Some(Decision::Founding { id, .. }) = s.view().decision else {
        panic!("a city to name")
    };
    let name = crate::player::CityName::new("Cape").unwrap();
    send(&mut s, Command::NameCity { decision: id, name }).unwrap();
    s
}

fn send(s: &mut HumanSession, command: Command) -> Result<Option<OrderResult>, &'static str> {
    let request = Request {
        civ: 1,
        revision: s.view().revision,
        id: s.next_request_id()?,
        command,
    };
    s.submit(request).map(|r| r.result)
}

/// To the person's next turn; a project is chosen as it comes, a question about the ship is left.
fn turn(s: &mut HumanSession) {
    send(s, Command::EndTurn).unwrap();
    while s.phase() == Phase::Opponents {
        s.advance(64);
    }
    project(s);
}

fn project(s: &mut HumanSession) {
    while let Some(Decision::Research { id, available, .. }) = s.view().decision {
        let advance = available[0];
        send(
            s,
            Command::Research {
                decision: id,
                advance,
            },
        )
        .unwrap();
    }
}

/// The person's first city has a part of the row ready next turn.
fn build(s: &mut HumanSession, row: i8) {
    let city = s
        .view()
        .observation
        .cities
        .iter()
        .find(|c| c.owner == 1)
        .unwrap()
        .index;
    let id = s.game.world.cities[city].city_id;
    let city = Entity { slot: city, id };
    if s.game.world.cities[city.slot].building != -row {
        send(s, Command::Production { city, item: -row }).unwrap();
    }
    let quote = s
        .game
        .world
        .quote_hurry(&s.game.rules, 1, city.slot)
        .unwrap();
    send(s, Command::Buy { city, quote }).unwrap();
    turn(s);
}

fn again(s: &HumanSession, save: &[u8]) -> HumanSession {
    let text = s.checkpoint("x");
    let loaded = HumanSession::restore_with(rules(), "x", &text, Some((save, None))).unwrap();
    assert_eq!((loaded.view(), loaded.checkpoint("x")), (s.view(), text));
    assert_eq!(loaded.game.world.checksum(), s.game.world.checksum());
    loaded
}

#[test]
fn a_ship_is_built_launched_and_ends_the_game() {
    let save = save([19, 1, 0, 1, 1, 1], 1990);
    let mut s = begin(&save, true);
    project(&mut s);
    assert!(s.has_ships() && s.corrections_in_force() & SPACESHIP != 0);
    // A structural is one at once; what a component is, the person says.
    build(&mut s, 36);
    assert_eq!(
        (s.ship().parts, s.view().decision),
        ([20, 1, 0, 1, 1, 1], None)
    );
    // The launch: no part can follow it, and it cannot be done twice.
    let expected = s.ship_figures();
    assert!(expected.chance > 0);
    assert_eq!(
        send(&mut s, Command::LaunchShip),
        Ok(Some(OrderResult::ShipLaunched))
    );
    assert_eq!(s.ship().flags & (BEGUN | LAUNCHED), BEGUN | LAUNCHED);
    let arrival = s.ship().arrival;
    assert_eq!(i32::from(arrival), expected.arrival);
    assert!(arrival > s.game.world.year + 1, "a flight of some years");
    assert_eq!(s.ship_news(), [News::Launched { civ: 1, arrival }]);
    assert!(send(&mut s, Command::LaunchShip).is_err());
    let city = s
        .game
        .world
        .cities
        .iter()
        .position(|c| c.owner == 1)
        .unwrap();
    assert!(!s.game.world.can_set_production(&s.game.rules, 1, city, -36));
    // From now on a turn is a year.
    let year = s.game.world.year;
    turn(&mut s);
    assert_eq!(s.game.world.year, year + 1);
    while s.view().game_over.is_none() {
        assert!(s.game.world.year < arrival);
        turn(&mut s);
    }
    assert_eq!(s.game.world.year, arrival);
    let ending = s.game.ending().unwrap();
    assert_eq!((ending.cause, ending.civ), (Cause::Spaceship, Some(1)));
    assert!(ending.may_play_on());
    let score = ending.score.unwrap();
    assert_eq!((score.citizens, score.ship), (expected.chance, 0));
    assert_eq!(s.ship().flags & FIRST, FIRST);
    assert_eq!(s.ship_news().last(), Some(&News::Arrived { civ: 1 }));
    again(&s, &save);
}

/// Without the correction a part is what it was in older games, and no ship of a file is looked at.
#[test]
fn an_older_game_has_no_ships() {
    let save = save([39, 8, 8, 4, 4, 4], 1990);
    let mut s = begin(&save, false);
    project(&mut s);
    assert!(!s.has_ships() && send(&mut s, Command::LaunchShip).is_err());
    let new = begin(&save, true);
    assert_ne!(s.game.world.checksum(), new.game.world.checksum());
    // The ship of the file is whole: a city that has another structural ready keeps it.
    let mut new = new;
    project(&mut new);
    let city = new
        .game
        .world
        .cities
        .iter()
        .position(|c| c.owner == 1)
        .unwrap();
    build(&mut new, 36);
    let stored = new.game.world.cities[city].shield_box;
    assert!(stored >= 30, "{stored}");
    assert_eq!(new.ship().parts, [39, 8, 8, 4, 4, 4]);
}

/// Nobody may build a part before Apollo stands, before our era, or where the game leaves the race out.
#[test]
fn a_part_needs_apollo_and_the_race() {
    let offers = |change: &dyn Fn(&mut Vec<u8>)| {
        let mut bytes = save([0; 6], 1990);
        change(&mut bytes);
        let s = begin(&bytes, true);
        let world = &s.game.world;
        let city = world.cities.iter().position(|c| c.owner == 1).unwrap();
        world.has_ships() && world.can_set_production(&s.game.rules, 1, city, -38)
    };
    assert!(offers(&|_| {}));
    assert!(!offers(&|b| word(b, 956, -1)));
    assert!(offers(&|b| word(b, 956, -2)), "it stood once");
    assert!(!offers(&|b| word(b, 670, -500)));
    let race = 652;
    assert!(!offers(&|b| b[race] |= 0x80));
    // Nor when the race is left out later, or with an answer that does not fit the part.
    let mut world = begin(&save([1; 6], 1990), true).game.world;
    assert!(world.may_build_ship(1));
    world.ship_parts_owed = vec![1];
    assert!(world.choose_ship_part(&rules(), 1, 3).is_err());
    assert!(world.choose_ship_part(&rules(), 1, 1).is_ok());
    world.game_flags |= 0x80;
    assert!(!world.may_build_ship(1));
}

/// The capital falls: a ship under way returns, one in building is lost with the parts that wait for a choice.
#[test]
fn the_capital_takes_the_ship_with_it() {
    for (flags, news) in [
        (BEGUN, Some(News::Destroyed { civ: 1 })),
        (BEGUN | LAUNCHED, Some(News::Returns { civ: 1 })),
        (0, None),
    ] {
        let mut s = begin(&save([5, 1, 1, 1, 1, 1], 1990), true);
        let world = &mut s.game.world;
        world.ai_state.ships[1].flags = flags;
        world.ship_parts_owed = vec![1];
        world.ship_falls_with_the_capital(1);
        assert_eq!(world.ship(1), &tot_kit::SavedShip::default());
        assert!(world.ship_parts_owed.is_empty());
        assert_eq!(world.ship_news, news.into_iter().collect::<Vec<_>>());
    }
}

/// ALPHACENTAURIARRIVAL takes up the first ship, by its civ and its size, and the game goes on; a later ship is only told of.
#[test]
fn a_scenario_goes_on_after_the_arrival() {
    let event = |size: &str| {
        let text = format!(
            "@BEGINEVENTS\n@IF\nALPHACENTAURIARRIVAL\nrace=ANYBODY\nsize={size}\n@THEN\nCHANGEMONEY\nreceiver=TRIGGERATTACKER\namount=77\n@ENDIF\n@ENDEVENTS\n"
        );
        crate::events::EventEngine::new(tot_kit::parse_events(&text).unwrap())
    };
    for (size, taken) in [("ANYSIZE", true), ("1", true), ("3", false)] {
        let save = save([20, 3, 3, 2, 1, 1], 1990);
        let events = event(size);
        let policy = crate::campaign::AiPolicy::AiV1;
        let mut s =
            HumanSession::scenario("ship.sav", &save, rules(), Some(events), 1, policy, 9).unwrap();
        s.ask_corrections().unwrap();
        let g = &mut s.game;
        g.world.launch_ship(1);
        g.world.ai_state.ships[1].arrival = g.world.year;
        let (gold, mut done) = (g.world.treasury[1], Vec::new());
        g.receive_a_ship(&mut done);
        assert_eq!(done.len(), usize::from(taken), "{size}");
        assert_eq!(
            g.world.treasury[1] - gold,
            if taken { 77 } else { 0 },
            "{size}"
        );
        g.after_round(g.world.turn - 1);
        assert_eq!(
            g.ending().map(|e| e.cause),
            (!taken).then_some(Cause::Spaceship),
            "{size}"
        );
        // Another civ's comes later.
        g.world.ai_state.ships[2].flags = BEGUN | LAUNCHED;
        g.receive_a_ship(&mut done);
        assert_eq!(done.len(), usize::from(taken));
        assert_eq!(g.world.ship(2).flags & FIRST, 0);
        assert_eq!(g.world.ship_news.last(), Some(&News::Arrived { civ: 2 }));
    }
}

/// A computer's city that a file has at work on parts: they join its ship, and it goes when the original's rule says so.
#[test]
fn a_computer_finishes_what_its_file_began() {
    let mut s = begin(&save([0; 6], 1990), true);
    let rules = rules();
    let world = &mut s.game.world;
    let city = world.cities.iter().position(|c| c.owner == 1).unwrap();
    world.cities[city].owner = 2;
    for (row, flags) in [(38, BEGUN), (36, BEGUN | LAUNCHED), (36, BEGUN | LAUNCHED)] {
        if row == 36 && flags & !world.ship(2).flags != 0 {
            world.ai_state.ships[2].parts = [38, 8, 8, 2, 1, 1];
        }
        world.cities[city].building = -row;
        world.cities[city].shield_box = 900;
        world.cities[city].flags &= !1;
        let built = world.production_step(&rules, city);
        assert_eq!(
            built,
            Some(crate::production::Built::Improvement(row as u8))
        );
        assert_eq!(world.ship(2).flags & (BEGUN | LAUNCHED), flags, "{row}");
    }
    assert_eq!(world.ship(2).parts, [39, 8, 8, 2, 1, 1]);
    assert_eq!(world.ship_news.len(), 1);
}

/// The original's AI builds ships too ([`crate::spaceship::COMPUTERS_SHIPS`]): a new game asks for it, and its checkpoint
/// is played to the same place.
#[test]
fn computers_ships_are_in_the_checkpoint() {
    use crate::spaceship::COMPUTERS_SHIPS;
    let mut save = save([19, 1, 0, 1, 1, 1], 1990);
    let block = tot_kit::OFF_CIV_PROPS + 2 * 3348;
    save[block + 10..block + 14].copy_from_slice(&30_000i32.to_le_bytes());
    save[block + 0xafe] = BEGUN;
    save[660] |= 0xc0; // a scenario at its start
    word(&mut save, block + 0xb06, 14);
    let policy = crate::campaign::AiPolicy::OriginalUnits1;
    let mut s = HumanSession::scenario("ship.sav", &save, rules(), None, 1, policy, 9).unwrap();
    s.ask_corrections_but(0).unwrap();
    assert_eq!(s.corrections_in_force() & COMPUTERS_SHIPS, COMPUTERS_SHIPS);
    project(&mut s);
    for _ in 0..25 {
        turn(&mut s);
    }
    // The file's ship; this civ has no city to go on with it.
    assert_eq!(
        (s.game.world.ship(2).flags, s.game.world.ship(2).parts),
        (BEGUN, [14, 0, 0, 0, 0, 0])
    );
    again(&s, &save);
}

/// The original's "Bloodlust (No spaceships allowed)": in the setup line only when it is chosen, kept by a checkpoint, and
/// neither a person nor a computer's file at work gets a part.
#[test]
fn a_new_game_without_the_race_has_no_ships() {
    use crate::newgame::NewGameConfig;
    let usual = NewGameConfig::default();
    let mut without = usual;
    without.options.bloodlust = true;
    assert_eq!(usual.descriptor(), "1 2 80 50 47 1 1 5 2");
    assert_eq!(without.descriptor(), "2 2 80 50 47 1 1 5 2 race=0");
    let read = NewGameConfig::from_descriptor;
    assert_eq!(read(&without.descriptor()), Ok(without));
    for wrong in ["race=1", "race=", "race=0 race=0"] {
        assert!(
            read(&format!("2 2 80 50 47 1 1 5 2 {wrong}")).is_err(),
            "{wrong}"
        );
    }
    for (config, race) in [(usual, true), (without, false)] {
        let mut s = HumanSession::generated(config, rules(), 1).unwrap();
        s.ask_corrections().unwrap();
        let text = s.checkpoint("x");
        assert_eq!(text.contains("race=0"), !race);
        let mut s = HumanSession::restore(rules(), "x", &text).unwrap();
        assert_eq!(s.checkpoint("x"), text);
        assert_eq!(s.leaves_the_race_out(), !race);
        project(&mut s);
        let unit = s.view().units[0];
        send(&mut s, Command::BeginFound { unit }).unwrap();
        let Some(Decision::Founding { id, .. }) = s.view().decision else {
            panic!("a city to name")
        };
        let name = crate::player::CityName::new("Cape").unwrap();
        send(&mut s, Command::NameCity { decision: id, name }).unwrap();
        let rules = rules();
        let world = &mut s.game.world;
        (world.wonders[25], world.year) = (0, 1990);
        let city = world.cities.iter().position(|c| c.owner == 1).unwrap();
        for row in [36, 37, 38] {
            assert_eq!(
                world.can_set_production(&rules, 1, city, -row),
                race,
                "{row}"
            );
        }
        for human in [true, false] {
            world.human_mask = u8::from(human) << 1;
            world.cities[city].building = -36;
            world.cities[city].shield_box = 900;
            world.cities[city].flags &= !1;
            world.production_step(&rules, city);
        }
        assert_eq!(world.ship_begun(1), race);
    }
}
