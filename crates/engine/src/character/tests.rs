use super::*;
use crate::campaign::{AiPolicy, Campaign};
use crate::human::{HumanSession, ScenarioInput};
use crate::lineup::LineUp;
use crate::native_ai::tests::{config, rules};
use crate::player::{Game, Observation, Order, OrderResult, Player};
use AiPolicy::{BuiltIn1, Character1, OriginalUnits1};

const HEAD: &str = "character-1\nscenario 0123456789abcdef\n";
const KEEN: Temper = Temper {
    attack: 1,
    expand: 1,
    civilize: -1,
};

fn sheet(lines: &str) -> Result<Sheet, String> {
    Sheet::parse(&format!("{HEAD}{lines}"))
}

#[test]
fn a_sheet_is_read_or_refused_with_its_line() {
    let s = sheet("\n# A remark.\n5 temper 1 1 -1 # and another\n").unwrap();
    assert_eq!(s.scenario, 0x0123_4567_89ab_cdef);
    assert_eq!(s.cast.of(5).temper, Some(KEEN));
    let with: Vec<u8> = (0..8).filter(|&c| s.cast.has(c)).collect();
    assert_eq!(with, [5]);
    assert_eq!(sheet("").unwrap().cast, Cast::default());
    // A game without settings keeps the fingerprint it had before there were any.
    assert_eq!(
        (Cast::default().digest(), s.cast.digest().is_some()),
        (None, true)
    );
    for (bad, why) in [
        ("0 temper 0 0 0", "line 3"),
        ("8 temper 0 0 0", "line 3"),
        ("x", "line 3"),
        ("1 temper 0 0", "no such setting"),
        ("1 temper 0 2 0", "line 3"),
        ("1 temper 0 0 0\n1 temper 0 0 0", "line 4"),
        ("1 mood 3", "no such setting"),
        ("1 purse", "no such setting"),
        ("1 purse -1", "line 3"),
        ("1 purse 30001", "line 3"),
        ("1 envoys 101", "line 3"),
        ("1 envoys x", "line 3"),
        ("1 pays 30001", "line 3"),
        ("1 sells", "no such setting"),
        ("1 sells 4 1", "line 3"),
        ("1 sells 35", "line 3"),
        ("1 road", "no such setting"),
        ("1 road 1 2 3 4 5 6 7 8 9", "no such setting"),
        ("1 road 3 255", "line 3"),
    ] {
        let told = sheet(bad).unwrap_err();
        assert!(told.contains(why), "{bad}: {told}");
    }
    for bad in [
        "",
        "original-units-1",
        "character-1",
        "character-1\nscenario 12",
    ] {
        assert!(Sheet::parse(bad).is_err(), "{bad}");
    }
}

#[test]
fn a_plan_is_read_from_its_lines() {
    let s = sheet("1 purse 300\n1 envoys 14\n2 envoys 100\n3 purse 30000").unwrap();
    let plan = |reserve, envoys| {
        Some(Plan {
            reserve,
            envoys,
            ..Plan::default()
        })
    };
    let read = [1, 2, 3, 4].map(|civ| s.cast.of(civ).plan);
    assert_eq!(read, [plan(300, 14), plan(0, 100), plan(30000, 0), None]);
    let s = sheet("1 pays 600\n1 sells 2 34").unwrap();
    let plan = s.cast.of(1).plan.unwrap();
    assert_eq!((plan.pays, plan.sells), (600, 1 << 2 | 1 << 34));
    let s = sheet("1 road 27 0 58").unwrap();
    assert_eq!(s.cast.of(1).plan.unwrap().cities(), [27, 0, 58]);
    assert_eq!(Plan::default().cities(), [0; 0]);
    // One of zeros is a plan and leaves no mark in the checksum; another does.
    let zeros = sheet("1 purse 0\n1 envoys 0").unwrap().cast;
    assert!(zeros.has(1) && zeros.digest().is_none());
    assert!(sheet("1 purse 1").unwrap().cast.digest().is_some());
    assert!(sheet("1 envoys 1").unwrap().cast.digest().is_some());
}

/// Ours are sound, each for another scenario, and hold numbers and remarks only.
#[test]
fn our_own_sheets_are_sound() {
    let mut seen = Vec::new();
    for text in SHEETS {
        let s = Sheet::parse(text).unwrap();
        assert_eq!(Sheet::shipped(s.scenario), Some(s));
        assert_ne!(s.cast, Cast::default());
        assert!(!seen.contains(&s.scenario));
        seen.push(s.scenario);
    }
    assert_eq!(Sheet::shipped(1), None);
    let two = ["1", "2"].map(|n| format!("character-1\nscenario {n:0>16}\n{n} purse 5"));
    let two: Vec<&str> = two.iter().map(String::as_str).collect();
    assert!(Sheet::among(&two, 2).unwrap().cast.has(2));
    assert_eq!(Sheet::among(&two, 3), None);
}

/// It is a policy of a scenario's seats, watched or played against, and of nothing else, and never goes by the original's name.
#[test]
fn only_a_scenarios_seat_takes_it() {
    let line = LineUp::parse("original-units-1,1=character-1,2=builtin-1").unwrap();
    assert_eq!((line.of(1), line.characters()), (Character1, 1 << 1));
    assert_eq!((line.others(), line.has_the_originals()), (1 << 2, true));
    assert_eq!(
        line.to_string(),
        "original-units-1,1=character-1,2=builtin-1"
    );
    assert!(LineUp::from(Character1).has_the_originals());
    assert_eq!(Character1.id(), "character-1");
    // The policy of a whole game is read with this; a line-up names one for a seat.
    assert!(AiPolicy::parse("character-1").is_err());
    assert!(Campaign::with_policy(config(1), rules(), Character1).is_err());
    let person = HumanSession::generated_with_policy(config(1), rules(), 1, Character1);
    assert!(person.is_err_and(|why| why.contains("only in scenarios")));
}

fn game(lineup: LineUp, cast: Cast) -> Game {
    let config = config(1);
    let mut game = Game::generated(config, rules()).unwrap();
    game.world.human_mask = 0;
    game.world.cast = cast.only(lineup.characters());
    if lineup.others() != 0 {
        game.world.others_play(lineup.others());
    }
    for civ in config.slots(&game.rules).unwrap() {
        let player = lineup.of(civ).player_in(&game, 1, civ).unwrap();
        game.players[usize::from(civ)] = Some(player);
    }
    game
}

/// An empty character plays the game of `original-units-1`: the same orders, the same world, the same draws. A
/// temper changes it, and one at a seat of `original-units-1` is not read.
#[test]
fn without_settings_it_is_the_same_game() {
    let play = |lineup: LineUp, cast: Cast| {
        let mut g = game(lineup, cast);
        for _ in 0..60 {
            g.play_turn();
        }
        (g.log().to_string(), g.world.checksum())
    };
    let plain = LineUp::from(OriginalUnits1);
    let wanted = play(plain, Cast::default());
    let keen = sheet("1 temper 1 1 -1\n2 temper 1 1 -1").unwrap().cast;
    assert!(play(plain, keen) == wanted);
    assert!(play(Character1.into(), Cast::default()) == wanted);
    assert!(play(plain.with(2, Character1), Cast::default()) == wanted);
    assert!(play(plain.with(2, Character1), keen).0 != wanted.0);
    // The layer of a plan of zeros is there and gives no order.
    let zeros = sheet("1 purse 0\n2 envoys 0\n3 envoys 0\n4 purse 0").unwrap();
    assert!(play(Character1.into(), zeros.cast) == wanted);
}

/// The temper stands in for the leader's row wherever a trait is asked for.
#[test]
fn a_temper_stands_in_for_the_leaders() {
    let rules = rules();
    let mut w = game(OriginalUnits1.into(), Cast::default()).world;
    let civ = usize::from(w.living_civs()[0]);
    let read = |w: &WorldState| {
        let research = crate::ai_research::ValueContext::from_world(w, &rules, civ as u8);
        let (attack, civilize) = w.leader_temper(&rules, civ);
        let expand = w.leader_expansion(&rules, civ);
        (attack, expand, civilize, research.unwrap().leader_modifier)
    };
    let leader = read(&w);
    for t in [
        KEEN,
        Temper {
            attack: -1,
            expand: 0,
            civilize: 1,
        },
    ] {
        w.cast.0[civ].temper = Some(t);
        let own = [t.attack, t.expand, t.civilize].map(i32::from);
        assert_eq!(read(&w), (own[0], own[1], own[2], t.civilize));
    }
    // Another civ keeps its leader's, and so does this one when a new tribe has taken the slot.
    let other = w.living_civs()[1];
    w.cast.0[civ].temper = None;
    w.cast.0[usize::from(other)].temper = Some(KEEN);
    assert_eq!(read(&w), leader);
}

#[test]
fn a_new_tribe_has_no_character() {
    let keen = sheet("1 temper 1 1 -1\n2 temper 1 1 -1").unwrap().cast;
    let mut g = game(Character1.into(), keen);
    let mut before = g.world.checksum();
    g.play_turn();
    assert!(g.world.cast.has(1) && g.world.cast.has(2));
    assert_ne!(std::mem::replace(&mut before, g.world.checksum()), before);
    g.world.ai_state.leader_ids[2] += 1;
    g.play_turn();
    assert!(g.world.cast.has(1) && !g.world.cast.has(2));
    // The checksum tells the settings apart.
    let mut other = g.world.clone();
    other.cast.forget(1);
    assert_ne!(g.world.checksum(), other.checksum());
}

/// The installed scenarios, if there are any: the empty character gives the orders of `original-units-1`. The first
/// rounds; `CHARACTER_ROUNDS` asks for more (204 play all four to their deadlines).
#[test]
fn an_empty_character_plays_the_scenarios_as_the_original_policy_does() {
    let Some(home) = std::env::var_os("CIVTOT_HOME").map(std::path::PathBuf::from) else {
        return;
    };
    let rounds = std::env::var("CHARACTER_ROUNDS").map_or(4, |r| r.parse().unwrap());
    let games: Vec<_> = [
        "FallRome/ROMFALL.scn",
        "Scenario/ToT_AE-1200BC/ae-1200b.scn",
        "Scenario/Hannibal/Hannibal.scn",
        "Scenario/ToT_Constantine/Const.scn",
    ]
    .iter()
    .map(|name| home.join(name))
    .filter(|path| path.is_file())
    .map(|path| std::thread::spawn(move || same_game(&path, rounds)))
    .collect();
    for game in games {
        game.join().unwrap();
    }
}

fn same_game(path: &std::path::Path, rounds: u32) {
    let bytes = std::fs::read(path).unwrap();
    let text = |name: &str| {
        let folder = std::fs::read_dir(path.parent().unwrap()).unwrap().flatten();
        let mut files = folder.map(|e| e.path());
        let is = |p: &std::path::PathBuf| p.file_name().unwrap().eq_ignore_ascii_case(name);
        files
            .find(is)
            .map(|p| tot_kit::latin1(&std::fs::read(p).unwrap()))
    };
    let rules = tot_kit::parse_rules(&text("Rules.txt").unwrap());
    let events = text("Events.txt").and_then(|t| tot_kit::parse_events(&t).ok());
    let saved = tot_kit::parse_sav(&bytes).unwrap();
    let empty = Sheet {
        scenario: scenario_key(&saved),
        cast: Cast::default(),
    };
    let zeros: String = (1..8)
        .map(|civ| format!("{civ} envoys 0\n{civ} purse 0\n"))
        .collect();
    let zeros = Sheet {
        cast: sheet(&zeros).unwrap().cast,
        ..empty
    };
    let begin = |bot: LineUp, sheet: Sheet| {
        let input = ScenarioInput {
            path: "scenario",
            snapshot: &bytes,
            rules: rules.clone(),
            events: events.clone().map(crate::events::EventEngine::new),
        };
        HumanSession::watch_scenario_with(input, 1, bot, Some(sheet), 3)
    };
    let wrong = Sheet {
        scenario: 0,
        ..empty
    };
    assert!(begin(Character1.into(), wrong).is_err());
    let mut games = [
        (LineUp::from(OriginalUnits1), empty),
        (Character1.into(), empty),
        (LineUp::from(OriginalUnits1).with(1, Character1), empty),
        (Character1.into(), zeros),
    ]
    .map(|(bot, sheet)| begin(bot, sheet).unwrap());
    let mut played = 0;
    while played < rounds {
        let ends_round = games[0].watched_mover().is_none();
        let done = games.each_mut().map(|g| g.advance(1));
        assert_eq!([done[0]; 4], done, "{path:?}");
        if done[0] == 0 {
            break;
        }
        if ends_round {
            played += 1;
            let marks = (games.each_ref())
                .map(|g| g.trace_for_tests())
                .map(|(log, sum)| (log.len(), sum));
            assert!(
                marks[1..].iter().all(|m| *m == marks[0]),
                "{path:?}, round {played}"
            );
        }
    }
    let logs = games.each_ref().map(|g| g.trace_for_tests().0);
    assert!(logs[1..].iter().all(|l| *l == logs[0]), "{path:?}");
    assert!(played > 0 && games[0].unported_reads() == 0);
}

/// A game that mixes them all: a character counts as one of the AI's own civs, not as another's.
#[test]
fn it_sits_beside_the_others() {
    let line = LineUp::from(OriginalUnits1)
        .with(1, Character1)
        .with(3, BuiltIn1);
    let keen = sheet("1 temper 1 1 -1").unwrap().cast;
    let mut g = game(line, keen);
    for _ in 0..40 {
        g.play_turn();
    }
    let ai = g.world.native_ai.as_ref().unwrap();
    assert_eq!(
        (ai.others, ai.civs >> 3 & 1, ai.civs >> 1 & 1),
        (1 << 3, 0, 1)
    );
    assert_eq!((ai.tally.missing, ai.tally.off_the_map), (0, 0));
}

/// What a plan reserves is not there for the ported purchases; a debt stays a debt.
#[test]
fn purchases_leave_the_reserve_alone() {
    let mut w = game(Character1.into(), sheet("1 purse 300").unwrap().cast).world;
    for (gold, left) in [(1000, 700), (300, 0), (299, 0), (0, 0), (-5, -5)] {
        w.treasury[1] = gold;
        w.treasury[2] = gold;
        assert_eq!((w.purse(1), w.purse(2)), (left, gold), "{gold}");
    }
}

/// The unit loop runs a civ's Diplomats, and leaves them out where a plan wants them. Its other units go on.
#[test]
fn the_unit_loop_leaves_out_the_plans_diplomats() {
    let (rules, envoy) = crate::native_ai::tests::with_envoy();
    let visited = |lines: &str| {
        let mut w = game(Character1.into(), sheet(lines).unwrap().cast).world;
        let (civ, mine) = (1, w.units.iter().position(|u| u.id != 0 && u.owner == 1));
        let mine = mine.unwrap();
        let mut second = w.units[mine].clone();
        second.id = w.units.iter().map(|u| u.id).max().unwrap() + 1;
        second.type_id = envoy;
        w.units.push(second);
        let slot = w.units.len() - 1;
        w.start_turn(&rules);
        assert!(w.units[slot].moves_left > 0 && w.units[mine].moves_left > 0);
        let mut seen = Vec::new();
        while let OrderResult::UnitAi { unit, .. } = w.run_unit_ai(&rules, None, civ) {
            seen.push(unit);
        }
        (seen.contains(&slot), seen.contains(&mine))
    };
    assert_eq!(visited("1 envoys 0"), (true, true));
    assert_eq!(visited("2 envoys 3"), (true, true));
    assert_eq!(visited("1 envoys 1"), (false, true));
}

/// Gives so many orders a turn, each to skip the first unit.
struct Skips(usize, i16, usize);

impl crate::skills::Skill for Skips {
    fn order(&mut self, obs: &Observation) -> Option<Order> {
        if self.1 != obs.turn {
            (self.1, self.2) = (obs.turn, self.0);
        }
        self.2 = self.2.checked_sub(1)?;
        Some(Order::SkipUnit { unit: 7 })
    }
}

/// Answers the end of the turn, and needs no economy.
struct Ends;

impl Player for Ends {
    fn act(&mut self, _: &Observation) -> Order {
        Order::EndTurn
    }
    fn reads_economy(&self, _: i16) -> bool {
        false
    }
    fn fresh(&self) -> Box<dyn Player> {
        Box::new(Ends)
    }
}

/// With a road the seat is `builtin-2`'s, without one the ported AI's.
#[test]
fn a_road_has_the_seat_played_by_our_own_army() {
    let plan = |lines: &str| sheet(lines).unwrap().cast.of(1).plan.unwrap();
    let army = |lines: &str| layer::army(&plan(lines), &rules(), 1, 1).unwrap();
    assert!(army("1 purse 1").is_none());
    assert!(army("1 road 3").unwrap().looks_closer());
}

/// The skills come first, one after the other, every turn anew; then the ported AI has the turn.
#[test]
fn the_layer_gives_its_orders_before_the_ported_ai() {
    let mut w = game(OriginalUnits1.into(), Cast::default()).world;
    let skips = |n| Box::new(Skips(n, i16::MIN, 0)) as Box<dyn crate::skills::Skill>;
    let mut layer = layer::Layer::new(vec![skips(2), skips(0), skips(1)], Box::new(Ends));
    let skip = Order::SkipUnit { unit: 7 };
    for _ in 0..2 {
        let obs = w.observe(&rules(), 1, None);
        // Only the skills read what the cities bring in.
        assert!(layer.reads_economy(obs.turn));
        let given: Vec<Order> = (0..5).map(|_| layer.act(&obs)).collect();
        assert_eq!(given[..3], [skip; 3]);
        assert_eq!(given[3..], [Order::EndTurn; 2]);
        assert!(!layer.reads_economy(obs.turn));
        w.turn += 1;
    }
    // A new tribe has the ported AI alone, and a layer without skills asks for nothing.
    let obs = w.observe(&rules(), 1, None);
    assert_eq!(layer.fresh().act(&obs), Order::EndTurn);
    assert!(!layer::Layer::new(Vec::new(), Box::new(Ends)).reads_economy(obs.turn));
}
